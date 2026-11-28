import { invoke } from '@tauri-apps/api/core';
import { listen, UnlistenFn } from '@tauri-apps/api/event';
import {
  AppSettings,
  ChatMessage,
  CoreEvent,
  DEFAULT_SETTINGS,
  EventType,
  InitialStateDto,
  OverlayBounds,
  StatsSummary,
} from '@/types/chat';

export function isTauriRuntime(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;
}

export async function fetchInitialState(): Promise<InitialStateDto> {
  if (!isTauriRuntime()) {
    return {
      settings: DEFAULT_SETTINGS,
      overlayBounds: { x: 36, y: 36, width: 440, height: 680 },
      telemetry: [
        { connector: 'mock', status: 'idle', target: '', attempt: 0, maxAttempts: 8 },
        { connector: 'twitch', status: 'idle', target: '', attempt: 0, maxAttempts: 8 },
        { connector: 'youtube', status: 'idle', target: '', attempt: 0, maxAttempts: 8 },
        { connector: 'tiktok', status: 'idle', target: '', attempt: 0, maxAttempts: 8 },
        { connector: 'kick', status: 'idle', target: '', attempt: 0, maxAttempts: 8 },
      ],
      recentMessages: [],
      obsStatus: { running: false, url: '', clients: 0 },
      hasYoutubeApiKey: false,
      voices: [],
    };
  }
  return invoke<InitialStateDto>('get_initial_state');
}

export async function saveSettings(newSettings: AppSettings): Promise<AppSettings> {
  if (!isTauriRuntime()) return newSettings;
  return invoke<AppSettings>('update_settings', { newSettings });
}

export async function saveYoutubeApiKey(apiKey: string): Promise<boolean> {
  if (!isTauriRuntime()) return apiKey.trim().length > 0;
  return invoke<boolean>('set_youtube_api_key', { apiKey });
}

export async function saveOverlayBounds(
  bounds: OverlayBounds,
  applyWindow = false,
): Promise<OverlayBounds> {
  if (!isTauriRuntime()) return bounds;
  return invoke<OverlayBounds>('update_overlay_bounds', { bounds, applyWindow });
}

export async function connectPlatform(platform: string, target: string): Promise<void> {
  if (!isTauriRuntime()) return;
  await invoke('connect_platform', { platform, target });
}

export async function disconnectPlatform(platform: string): Promise<void> {
  if (!isTauriRuntime()) return;
  await invoke('disconnect_platform', { platform });
}

export async function clearAllMessages(): Promise<void> {
  if (!isTauriRuntime()) return;
  await invoke('clear_messages');
}

export async function pinChatMessage(message: ChatMessage, durationSecs = 15): Promise<void> {
  if (!isTauriRuntime()) return;
  await invoke('pin_message', { message, durationSecs });
}

export async function triggerTestSound(eventType: EventType): Promise<void> {
  if (!isTauriRuntime()) return;
  await invoke('test_sound', { eventType });
}

export async function speakTtsText(text: string, priority = false): Promise<void> {
  if (!isTauriRuntime()) return;
  await invoke('speak_text', { text, priority });
}

export async function skipTts(): Promise<void> {
  if (!isTauriRuntime()) return;
  await invoke('skip_tts');
}

export async function clearTts(): Promise<void> {
  if (!isTauriRuntime()) return;
  await invoke('clear_tts');
}

export async function fetchStats(windowMinutes: number): Promise<StatsSummary> {
  if (!isTauriRuntime()) {
    return {
      windowMinutes,
      totalMessages: 0,
      mpm: 0,
      uniqueUsers: 0,
      platformCounts: {},
      eventCounts: {},
      totalDiamonds: 0,
      totalBits: 0,
      topUsers: [],
      timeline: [],
    };
  }
  return invoke<StatsSummary>('get_stats', { windowMinutes });
}

export async function exportChatData(
  format: 'csv' | 'json',
  windowMinutes: number,
): Promise<string> {
  if (!isTauriRuntime()) return format === 'json' ? '[]' : 'timestamp,platform,username,message,eventType';
  return invoke<string>('export_chat_data', { format, windowMinutes });
}

export async function subscribeCoreEvents(
  handler: (event: CoreEvent) => void,
): Promise<UnlistenFn> {
  if (!isTauriRuntime()) {
    return () => {};
  }
  return listen<CoreEvent>('pulsechat://event', (event) => {
    handler(event.payload);
  });
}
