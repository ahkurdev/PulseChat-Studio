import { create } from 'zustand';
import {
  AppSettings,
  ChatMessage,
  ConnectorTelemetry,
  CoreEvent,
  DEFAULT_SETTINGS,
  ObsStatus,
  OverlayBounds,
} from '@/types/chat';
import {
  clearAllMessages,
  fetchInitialState,
  saveOverlayBounds,
  saveSettings,
  subscribeCoreEvents,
} from '@/services/tauriBridge';

export type DashboardView = 'command' | 'rules' | 'stats' | 'settings';
export type PreviewBackdrop = 'game-dark' | 'game-bright' | 'neon' | 'checker';

interface StudioStore {
  initialized: boolean;
  settings: AppSettings;
  overlayBounds: OverlayBounds;
  telemetry: Record<string, ConnectorTelemetry>;
  messages: ChatMessage[];
  pinnedMessage: { message: ChatMessage; expiresAt: number } | null;
  obsStatus: ObsStatus;
  hasYoutubeApiKey: boolean;
  voices: string[];
  ttsStatus: { pending: number; speaking: boolean };
  activeView: DashboardView;
  commandPaletteOpen: boolean;
  previewBackdrop: PreviewBackdrop;

  init: () => Promise<() => void>;
  setActiveView: (view: DashboardView) => void;
  setCommandPaletteOpen: (open: boolean) => void;
  setPreviewBackdrop: (bg: PreviewBackdrop) => void;
  updateSetting: <K extends keyof AppSettings>(key: K, value: AppSettings[K]) => Promise<void>;
  replaceSettings: (next: AppSettings) => Promise<void>;
  setOverlayBounds: (bounds: OverlayBounds, applyWindow?: boolean) => Promise<void>;
  injectLocalPreviewMessage: (msg: ChatMessage) => void;
  clearMessages: () => Promise<void>;
  applyCoreEvent: (evt: CoreEvent) => void;
}

const DEFAULT_TELEMETRY: Record<string, ConnectorTelemetry> = {
  mock: { connector: 'mock', status: 'idle', target: '', attempt: 0, maxAttempts: 8 },
  twitch: { connector: 'twitch', status: 'idle', target: '', attempt: 0, maxAttempts: 8 },
  youtube: { connector: 'youtube', status: 'idle', target: '', attempt: 0, maxAttempts: 8 },
  tiktok: { connector: 'tiktok', status: 'idle', target: '', attempt: 0, maxAttempts: 8 },
  kick: { connector: 'kick', status: 'idle', target: '', attempt: 0, maxAttempts: 8 },
};

let activeUnlisten: (() => void) | null = null;

function clearActiveUnlisten() {
  if (activeUnlisten) {
    activeUnlisten();
    activeUnlisten = null;
  }
}

export const useStudioStore = create<StudioStore>((set, get) => ({
  initialized: false,
  settings: DEFAULT_SETTINGS,
  overlayBounds: { x: 36, y: 36, width: 440, height: 680 },
  telemetry: DEFAULT_TELEMETRY,
  messages: [],
  pinnedMessage: null,
  obsStatus: { running: false, url: '', clients: 0 },
  hasYoutubeApiKey: false,
  voices: [],
  ttsStatus: { pending: 0, speaking: false },
  activeView: 'command',
  commandPaletteOpen: false,
  previewBackdrop: 'game-dark',

  init: async () => {
    clearActiveUnlisten();

    const dto = await fetchInitialState();
    const map: Record<string, ConnectorTelemetry> = { ...DEFAULT_TELEMETRY };
    dto.telemetry.forEach((t) => {
      map[t.connector] = t;
    });
    set((state) => {
      const seen = new Set<string>();
      const merged: ChatMessage[] = [];
      for (const m of [...dto.recentMessages, ...state.messages]) {
        if (!seen.has(m.id)) {
          seen.add(m.id);
          merged.push(m);
        }
      }
      const cap = dto.settings.dashboardMaxMessages || 250;
      return {
        initialized: true,
        settings: { ...DEFAULT_SETTINGS, ...dto.settings },
        overlayBounds: dto.overlayBounds,
        telemetry: map,
        messages: merged.length > cap ? merged.slice(-cap) : merged,
        obsStatus: dto.obsStatus,
        hasYoutubeApiKey: dto.hasYoutubeApiKey,
        voices: dto.voices,
      };
    });

    const unlisten = await subscribeCoreEvents((evt) => {
      get().applyCoreEvent(evt);
    });
    clearActiveUnlisten();
    activeUnlisten = unlisten;
    return () => {
      unlisten();
      if (activeUnlisten === unlisten) {
        activeUnlisten = null;
      }
    };
  },

  setActiveView: (activeView) => set({ activeView }),
  setCommandPaletteOpen: (commandPaletteOpen) => set({ commandPaletteOpen }),
  setPreviewBackdrop: (previewBackdrop) => set({ previewBackdrop }),

  updateSetting: async (key, value) => {
    const next = { ...get().settings, [key]: value };
    set({ settings: next });
    const saved = await saveSettings(next);
    set({ settings: saved });
  },

  replaceSettings: async (next) => {
    set({ settings: next });
    const saved = await saveSettings(next);
    set({ settings: saved });
  },

  setOverlayBounds: async (bounds, applyWindow = false) => {
    set({ overlayBounds: bounds });
    await saveOverlayBounds(bounds, applyWindow);
  },

  injectLocalPreviewMessage: (msg) => {
    set((state) => {
      const cap = state.settings.dashboardMaxMessages || 250;
      const next = [...state.messages, msg];
      return { messages: next.length > cap ? next.slice(-cap) : next };
    });
  },

  clearMessages: async () => {
    set({ messages: [], pinnedMessage: null });
    await clearAllMessages();
  },

  applyCoreEvent: (evt) => {
    switch (evt.kind) {
      case 'chatMessage': {
        set((state) => {
          if (state.messages.some((m) => m.id === evt.payload.id)) {
            return state;
          }
          const cap = state.settings.dashboardMaxMessages || 250;
          const next = [...state.messages, evt.payload];
          return { messages: next.length > cap ? next.slice(-cap) : next };
        });
        break;
      }
      case 'pinMessage': {
        set({
          pinnedMessage: {
            message: evt.payload.message,
            expiresAt: Date.now() + evt.payload.durationSecs * 1000,
          },
        });
        break;
      }
      case 'clearMessages': {
        set({ messages: [], pinnedMessage: null });
        break;
      }
      case 'statusUpdate': {
        set((state) => ({
          telemetry: { ...state.telemetry, [evt.payload.connector]: evt.payload },
        }));
        break;
      }
      case 'settingsUpdated': {
        set({ settings: { ...DEFAULT_SETTINGS, ...evt.payload } });
        break;
      }
      case 'overlayBoundsUpdated': {
        set({ overlayBounds: evt.payload });
        break;
      }
      case 'streamModeChanged': {
        set((state) => ({
          settings: { ...state.settings, streamMode: evt.payload },
        }));
        break;
      }
      case 'obsServerStatus': {
        set({ obsStatus: evt.payload });
        break;
      }
      case 'ttsQueueUpdated': {
        set({ ttsStatus: evt.payload });
        break;
      }
    }
  },
}));
