export type Platform = 'youtube' | 'tiktok' | 'twitch' | 'kick';

export type EventType = 'chat' | 'gift' | 'donation' | 'superchat' | 'cheers' | 'subscription';

export type ConnectionStatus = 'idle' | 'connecting' | 'connected' | 'reconnecting' | 'error';

export type OverlayTheme =
  | 'obsidian-glass'
  | 'minimal-broadcast'
  | 'cyber-telemetry'
  | 'editorial-bubble'
  | 'arcade-hud'
  | 'midnight-frost'
  | 'sakura-bloom'
  | 'emerald-matrix'
  | 'sunset-vapor'
  | 'monochrome-ink'
  | 'gold-prestige'
  | 'crimson-esports'
  | 'pastel-cloud'
  | 'tactical-ops'
  | 'royal-amethyst';

export const OVERLAY_THEMES: { id: OverlayTheme; label: string; swatch: string }[] = [
  { id: 'obsidian-glass', label: 'Obsidian', swatch: '#FF6B2C' },
  { id: 'minimal-broadcast', label: 'Minimal', swatch: '#94A3B8' },
  { id: 'cyber-telemetry', label: 'Cyber', swatch: '#00E5FF' },
  { id: 'editorial-bubble', label: 'Editorial', swatch: '#F8FAFC' },
  { id: 'arcade-hud', label: 'Arcade', swatch: '#FACC15' },
  { id: 'midnight-frost', label: 'Frost', swatch: '#60A5FA' },
  { id: 'sakura-bloom', label: 'Sakura', swatch: '#FB7185' },
  { id: 'emerald-matrix', label: 'Matrix', swatch: '#00FF9C' },
  { id: 'sunset-vapor', label: 'Vapor', swatch: '#F472B6' },
  { id: 'monochrome-ink', label: 'Ink Paper', swatch: '#E7E5E4' },
  { id: 'gold-prestige', label: 'Prestige', swatch: '#FBBF24' },
  { id: 'crimson-esports', label: 'Esports', swatch: '#FF2A4B' },
  { id: 'pastel-cloud', label: 'Pastel', swatch: '#C4B5FD' },
  { id: 'tactical-ops', label: 'Tactical', swatch: '#84CC16' },
  { id: 'royal-amethyst', label: 'Amethyst', swatch: '#A855F7' },
];

export type ChatAlign = 'bottom-left' | 'bottom-right' | 'top-left' | 'top-right';

export type YouTubeMode = 'scrape' | 'apikey';

export interface EmoteSpan {
  id: string;
  name: string;
  url: string;
  start: number;
  end: number;
}

export interface ChatExtras {
  level?: number;
  giftName?: string;
  giftCount?: number;
  diamondCount?: number;
  followerCount?: number;
  amountDisplay?: string;
  amountNumeric?: number;
  bits?: number;
  eventName?: string;
  highlightColor?: string;
  pinnedSeconds?: number;
}

export interface ChatMessage {
  id: string;
  platform: Platform;
  username: string;
  avatar: string;
  message: string;
  timestamp: number;
  badges: string[];
  color: string;
  isModerator: boolean;
  isSubscriber: boolean;
  isVerified: boolean;
  isBroadcaster: boolean;
  eventType: EventType;
  emotes: EmoteSpan[];
  extra?: ChatExtras;
}

export interface ConnectorTelemetry {
  connector: string;
  status: ConnectionStatus;
  target: string;
  latencyMs?: number | null;
  attempt: number;
  maxAttempts: number;
  errorMessage?: string | null;
}

export interface AutomationRule {
  id: string;
  name: string;
  enabled: boolean;
  platform?: Platform | null;
  eventType?: EventType | null;
  keywordRegex?: string | null;
  minAmount?: number | null;
  requireModOrSub: boolean;
  highlightColor?: string | null;
  pinSeconds?: number | null;
  playSound: boolean;
  speakTts: boolean;
}

export interface AppSettings {
  language: 'id' | 'en' | string;
  youtubeMode: YouTubeMode;
  savedChannels: Record<string, string>;
  streamMode: boolean;

  isLocked: boolean;
  overlayTheme: OverlayTheme;
  opacity: number;
  scale: number;
  maxChats: number;
  chatFadeDuration: number;
  chatAlign: ChatAlign;
  chatWidth: number;

  messageBgOpacity: number;
  messageBlur: number;
  messageRounding: number;
  showPlatformIcon: boolean;
  showPlatformTag: boolean;
  showAvatar: boolean;
  fontSize: number;
  reduceMotion: boolean;

  maxMessages: number;
  dashboardMaxMessages: number;
  duplicateFilter: boolean;
  duplicateFilterWindow: number;
  floodProtection: boolean;
  floodMaxPerSecond: number;
  floodExemptPaidEvents: boolean;
  blacklistWords: string;
  hiddenUsers: string[];
  hideLinks: boolean;
  hideAllCaps: boolean;
  hideBots: boolean;

  soundEnabled: boolean;
  soundVolume: number;
  customSoundPath: string;
  ttsEnabled: boolean;
  ttsVoice: string;
  ttsVolume: number;
  ttsRate: number;
  ttsReadChat: boolean;
  ttsReadEvents: boolean;

  obsServerEnabled: boolean;
  obsServerPort: number;
  obsAllowLan: boolean;
  obsAuthToken: string;

  hotkeyStreamMode: string;
  hotkeyLockOverlay: string;
  hotkeyClearChat: string;

  rules: AutomationRule[];
}

export interface OverlayBounds {
  x: number;
  y: number;
  width: number;
  height: number;
  monitorId?: string | null;
}

export interface TopUserStat {
  platform: Platform;
  username: string;
  count: number;
}

export interface TimelineBucket {
  minuteTs: number;
  count: number;
}

export interface StatsSummary {
  windowMinutes: number;
  totalMessages: number;
  mpm: number;
  uniqueUsers: number;
  platformCounts: Record<string, number>;
  eventCounts: Record<string, number>;
  totalDiamonds: number;
  totalBits: number;
  topUsers: TopUserStat[];
  timeline: TimelineBucket[];
}

export interface ObsStatus {
  running: boolean;
  url: string;
  clients: number;
  error?: string | null;
}

export interface InitialStateDto {
  settings: AppSettings;
  overlayBounds: OverlayBounds;
  telemetry: ConnectorTelemetry[];
  recentMessages: ChatMessage[];
  obsStatus: ObsStatus;
  hasYoutubeApiKey: boolean;
  voices: string[];
}

export type CoreEvent =
  | { kind: 'chatMessage'; payload: ChatMessage }
  | { kind: 'pinMessage'; payload: { message: ChatMessage; durationSecs: number } }
  | { kind: 'clearMessages' }
  | { kind: 'statusUpdate'; payload: ConnectorTelemetry }
  | { kind: 'settingsUpdated'; payload: AppSettings }
  | { kind: 'overlayBoundsUpdated'; payload: OverlayBounds }
  | { kind: 'streamModeChanged'; payload: boolean }
  | { kind: 'obsServerStatus'; payload: ObsStatus }
  | { kind: 'ttsQueueUpdated'; payload: { pending: number; speaking: boolean } };

export const DEFAULT_SETTINGS: AppSettings = {
  language: 'id',
  youtubeMode: 'scrape',
  savedChannels: {},
  streamMode: false,
  isLocked: false,
  overlayTheme: 'obsidian-glass',
  opacity: 100,
  scale: 1.0,
  maxChats: 8,
  chatFadeDuration: 14,
  chatAlign: 'bottom-left',
  chatWidth: 420,
  messageBgOpacity: 72,
  messageBlur: 10,
  messageRounding: 14,
  showPlatformIcon: true,
  showPlatformTag: true,
  showAvatar: true,
  fontSize: 13.5,
  reduceMotion: false,
  maxMessages: 1000,
  dashboardMaxMessages: 250,
  duplicateFilter: true,
  duplicateFilterWindow: 4,
  floodProtection: true,
  floodMaxPerSecond: 6,
  floodExemptPaidEvents: true,
  blacklistWords: '',
  hiddenUsers: [],
  hideLinks: false,
  hideAllCaps: false,
  hideBots: false,
  soundEnabled: false,
  soundVolume: 75,
  customSoundPath: '',
  ttsEnabled: false,
  ttsVoice: '',
  ttsVolume: 80,
  ttsRate: 1.0,
  ttsReadChat: false,
  ttsReadEvents: true,
  obsServerEnabled: false,
  obsServerPort: 3000,
  obsAllowLan: false,
  obsAuthToken: '',
  hotkeyStreamMode: 'F9',
  hotkeyLockOverlay: 'CommandOrControl+Shift+L',
  hotkeyClearChat: 'CommandOrControl+Shift+C',
  rules: [],
};

export function safeHttpsUrl(raw?: string | null): string {
  if (!raw) return '';
  const trimmed = raw.trim();
  if (!trimmed.toLowerCase().startsWith('https://')) return '';
  try {
    const parsed = new URL(trimmed);
    return parsed.protocol === 'https:' ? parsed.toString() : '';
  } catch {
    return '';
  }
}
