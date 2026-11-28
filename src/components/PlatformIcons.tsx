import { Platform } from '@/types/chat';

export const PLATFORM_META: Record<
  Platform,
  { label: string; accent: string; accentEnd: string; darkTagText: boolean }
> = {
  tiktok: { label: 'TikTok', accent: '#FE2C55', accentEnd: '#25F4EE', darkTagText: false },
  youtube: { label: 'YouTube', accent: '#FF1E39', accentEnd: '#FF4D4D', darkTagText: false },
  twitch: { label: 'Twitch', accent: '#9146FF', accentEnd: '#B983FF', darkTagText: false },
  kick: { label: 'Kick', accent: '#53FC18', accentEnd: '#8CFF66', darkTagText: true },
};

export function PlatformGlyph({ platform, size = 14 }: { platform: Platform; size?: number }) {
  switch (platform) {
    case 'tiktok':
      return (
        <svg width={size} height={size} viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
          <path d="M16.6 5.82s.51.5 0 0A4.28 4.28 0 0 1 15.54 3h-3.09v12.4a2.59 2.59 0 0 1-2.59 2.5c-1.42 0-2.6-1.16-2.6-2.6c0-1.72 1.66-3.01 3.37-2.48V9.66c-3.45-.46-6.47 2.22-6.47 5.64c0 3.33 2.76 5.7 5.69 5.7c3.14 0 5.69-2.55 5.69-5.7V9.01a7.35 7.35 0 0 0 4.3 1.38V7.3s-1.88.09-3.24-1.48" />
        </svg>
      );
    case 'youtube':
      return (
        <svg width={size} height={size} viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
          <path d="M21.58 7.19a2.75 2.75 0 0 0-1.94-1.94C17.93 4.75 12 4.75 12 4.75s-5.93 0-7.64.5a2.75 2.75 0 0 0-1.94 1.94C1.92 8.9 1.92 12 1.92 12s0 3.1.5 4.81a2.75 2.75 0 0 0 1.94 1.94c1.71.5 7.64.5 7.64.5s5.93 0 7.64-.5a2.75 2.75 0 0 0 1.94-1.94c.5-1.71.5-4.81.5-4.81s0-3.1-.5-4.81M9.92 15.11V8.89L15.32 12z" />
        </svg>
      );
    case 'twitch':
      return (
        <svg width={size} height={size} viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
          <path d="M4.265 3L3 6.236v13.223h4.502V21l2.531.85l2.392-2.391h3.658l4.923-4.924V3H4.265zm15.052 10.691l-2.813 2.814h-4.502l-2.391 2.391v-2.391H5.813V4.688h13.504v9.003zm-2.812-5.767v4.923h-1.688V7.924h1.688zm-4.502 0v4.923h-1.688V7.924h1.688z" />
        </svg>
      );
    case 'kick':
      return (
        <svg width={size} height={size} viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
          <path d="M4 3h5v5h2V6h2V4h7v5h-2v2h-2v2h2v2h2v6h-7v-2h-2v-2H9v4H4V3z" />
        </svg>
      );
  }
}
