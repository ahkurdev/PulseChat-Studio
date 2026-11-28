import React from 'react';
import { AppSettings, ChatMessage, EmoteSpan, OverlayTheme, safeHttpsUrl } from '@/types/chat';
import { PLATFORM_META, PlatformGlyph } from './PlatformIcons';

interface ChatMessageCardProps {
  msg: ChatMessage;
  settings: AppSettings;
  burstMode?: boolean;
  isPinned?: boolean;
  isExiting?: boolean;
}

interface ThemePreset {
  lightText: boolean;
  nameColor: (accent: string) => string;
  bodyColor: string;
  outerStyle?: (accent: string, isSpecial: boolean, rounding: number) => React.CSSProperties;
  cardStyle: (
    accent: string,
    isSpecial: boolean,
    bgOpacity: number,
    blurPx: number,
    rounding: number,
  ) => React.CSSProperties;
  avatarRadius: string;
  useSideBarOnly?: boolean;
  useMonoMeta?: boolean;
}

const THEME_PRESETS: Record<Exclude<OverlayTheme, 'obsidian-glass'>, ThemePreset> = {
  'minimal-broadcast': {
    lightText: false,
    nameColor: () => '#F4F4F6',
    bodyColor: '#E2E5EE',
    avatarRadius: 'rounded-lg',
    useSideBarOnly: true,
    cardStyle: (_accent, isSpecial, bgOpacity, blurPx, rounding) => ({
      background: isSpecial
        ? `rgba(22, 18, 28, ${Math.max(bgOpacity, 0.58)})`
        : `rgba(8, 9, 13, ${Math.max(bgOpacity, 0.52)})`,
      borderRadius: `${Math.min(rounding, 10)}px`,
      backdropFilter: blurPx > 0 ? `blur(${blurPx}px)` : undefined,
      boxShadow: 'inset 0 1px 0 rgba(255,255,255,0.05)',
    }),
  },
  'cyber-telemetry': {
    lightText: false,
    nameColor: (accent) => accent,
    bodyColor: '#ECEFF7',
    avatarRadius: 'rounded-md',
    useMonoMeta: true,
    cardStyle: (accent, _isSpecial, bgOpacity, blurPx, rounding) => ({
      background: `rgba(8, 10, 18, ${Math.max(bgOpacity, 0.68)})`,
      borderRadius: `${rounding}px`,
      border: `1px solid ${accent}88`,
      boxShadow: `0 0 18px ${accent}33, inset 0 1px 0 rgba(255,255,255,0.08)`,
      backdropFilter: blurPx > 0 ? `blur(${blurPx}px)` : undefined,
    }),
  },
  'editorial-bubble': {
    lightText: true,
    nameColor: () => '#0B0C10',
    bodyColor: '#232634',
    avatarRadius: 'rounded-full',
    cardStyle: (accent, _isSpecial, bgOpacity, _blurPx, rounding) => ({
      background: `rgba(249, 249, 251, ${Math.max(bgOpacity, 0.9)})`,
      borderRadius: `${Math.max(rounding, 16)}px`,
      border: '1px solid rgba(15, 23, 42, 0.08)',
      boxShadow: `0 8px 26px rgba(0, 0, 0, 0.22), inset 4px 0 0 ${accent}`,
    }),
  },
  'arcade-hud': {
    lightText: false,
    nameColor: () => '#FFE5A3',
    bodyColor: '#F7EEDC',
    avatarRadius: 'rounded-sm',
    useMonoMeta: true,
    cardStyle: (accent, isSpecial, bgOpacity, _blurPx, rounding) => ({
      background: `rgba(14, 12, 9, ${Math.max(bgOpacity, 0.8)})`,
      borderRadius: `${Math.min(rounding, 6)}px`,
      border: `2px solid ${accent}`,
      boxShadow: isSpecial
        ? `0 0 22px ${accent}55, inset 4px 0 0 ${accent}`
        : `0 4px 16px rgba(0,0,0,0.45), inset 4px 0 0 ${accent}`,
    }),
  },
  'midnight-frost': {
    lightText: false,
    nameColor: () => '#E0F2FE',
    bodyColor: '#DCE8F5',
    avatarRadius: 'rounded-xl',
    cardStyle: (accent, isSpecial, bgOpacity, blurPx, rounding) => ({
      background: isSpecial
        ? `linear-gradient(135deg, rgba(59, 130, 246, 0.25), rgba(12, 18, 32, ${Math.max(bgOpacity, 0.65)}))`
        : `linear-gradient(180deg, rgba(24, 34, 56, ${Math.max(bgOpacity, 0.62)}), rgba(10, 14, 24, ${Math.max(bgOpacity, 0.72)}))`,
      borderRadius: `${rounding}px`,
      border: '1px solid rgba(147, 197, 253, 0.26)',
      boxShadow: `inset 0 1px 0 rgba(255,255,255,0.2), 0 8px 24px rgba(2, 6, 23, 0.5), inset 3px 0 0 ${accent}`,
      backdropFilter: `blur(${Math.max(blurPx, 12)}px)`,
    }),
  },
  'sakura-bloom': {
    lightText: false,
    nameColor: () => '#FFE4E8',
    bodyColor: '#F8DCE2',
    avatarRadius: 'rounded-full',
    cardStyle: (_accent, isSpecial, bgOpacity, blurPx, rounding) => ({
      background: isSpecial
        ? `linear-gradient(120deg, rgba(251, 113, 133, 0.34), rgba(34, 15, 26, ${Math.max(bgOpacity, 0.72)}))`
        : `linear-gradient(120deg, rgba(42, 18, 32, ${Math.max(bgOpacity, 0.72)}), rgba(24, 12, 22, ${Math.max(bgOpacity, 0.78)}))`,
      borderRadius: `${Math.max(rounding, 14)}px`,
      border: '1px solid rgba(251, 113, 133, 0.32)',
      boxShadow: '0 8px 26px rgba(244, 63, 94, 0.16), inset 0 1px 0 rgba(255, 228, 230, 0.12)',
      backdropFilter: blurPx > 0 ? `blur(${blurPx}px)` : undefined,
    }),
  },
  'emerald-matrix': {
    lightText: false,
    nameColor: () => '#34D399',
    bodyColor: '#D1FAE5',
    avatarRadius: 'rounded-sm',
    useMonoMeta: true,
    cardStyle: (_accent, isSpecial, bgOpacity, _blurPx, rounding) => ({
      background: `rgba(3, 12, 8, ${Math.max(bgOpacity, 0.84)})`,
      borderRadius: `${Math.min(rounding, 6)}px`,
      border: `1px solid ${isSpecial ? '#00FF9C' : 'rgba(16, 185, 129, 0.38)'}`,
      boxShadow: isSpecial
        ? '0 0 20px rgba(0, 255, 156, 0.28), inset 3px 0 0 #00FF9C'
        : '0 4px 16px rgba(0, 0, 0, 0.6), inset 3px 0 0 #10B981',
    }),
  },
  'sunset-vapor': {
    lightText: false,
    nameColor: () => '#FDE68A',
    bodyColor: '#F3E8FF',
    avatarRadius: 'rounded-xl',
    outerStyle: (_accent, _isSpecial, rounding) => ({
      borderRadius: `${rounding + 2}px`,
      padding: '1.5px',
      background: 'linear-gradient(135deg, #FF4D8D, #FF9E2C, #7C3AED)',
      boxShadow: '0 8px 26px rgba(124, 58, 237, 0.25)',
    }),
    cardStyle: (_accent, _isSpecial, bgOpacity, blurPx, rounding) => ({
      background: `linear-gradient(135deg, rgba(28, 14, 48, ${Math.max(bgOpacity, 0.82)}), rgba(16, 10, 32, ${Math.max(bgOpacity, 0.88)}))`,
      borderRadius: `${rounding}px`,
      backdropFilter: blurPx > 0 ? `blur(${blurPx}px)` : undefined,
    }),
  },
  'monochrome-ink': {
    lightText: true,
    nameColor: () => '#09090B',
    bodyColor: '#18181B',
    avatarRadius: 'rounded-none',
    useMonoMeta: true,
    cardStyle: (_accent, isSpecial, bgOpacity, _blurPx, _rounding) => ({
      background: isSpecial
        ? `rgba(254, 240, 138, ${Math.max(bgOpacity, 0.94)})`
        : `rgba(246, 243, 236, ${Math.max(bgOpacity, 0.94)})`,
      borderRadius: '4px',
      border: '2px solid #09090B',
      boxShadow: '4px 4px 0 #09090B',
    }),
  },
  'gold-prestige': {
    lightText: false,
    nameColor: () => '#FDE68A',
    bodyColor: '#F5F0E1',
    avatarRadius: 'rounded-xl',
    outerStyle: (_accent, _isSpecial, rounding) => ({
      borderRadius: `${rounding + 2}px`,
      padding: '1.5px',
      background: 'linear-gradient(135deg, #F59E0B, #FEF08A, #B45309)',
      boxShadow: '0 10px 28px rgba(245, 158, 11, 0.2)',
    }),
    cardStyle: (_accent, _isSpecial, bgOpacity, blurPx, rounding) => ({
      background: `linear-gradient(145deg, rgba(20, 17, 12, ${Math.max(bgOpacity, 0.88)}), rgba(10, 9, 7, ${Math.max(bgOpacity, 0.92)}))`,
      borderRadius: `${rounding}px`,
      backdropFilter: blurPx > 0 ? `blur(${blurPx}px)` : undefined,
    }),
  },
  'crimson-esports': {
    lightText: false,
    nameColor: () => '#FFFFFF',
    bodyColor: '#E5E7EB',
    avatarRadius: 'rounded-md',
    cardStyle: (accent, _isSpecial, bgOpacity, _blurPx, rounding) => ({
      background: `linear-gradient(100deg, rgba(255, 42, 75, 0.24), rgba(12, 12, 16, ${Math.max(bgOpacity, 0.85)}) 52%)`,
      borderRadius: `${Math.min(rounding, 8)}px`,
      borderTop: '2px solid #FF2A4B',
      borderRight: '1px solid rgba(255,255,255,0.08)',
      borderBottom: '1px solid rgba(255,255,255,0.08)',
      borderLeft: `4px solid ${accent}`,
      boxShadow: '0 10px 24px rgba(0, 0, 0, 0.5)',
    }),
  },
  'pastel-cloud': {
    lightText: true,
    nameColor: () => '#4C1D95',
    bodyColor: '#3B2F5E',
    avatarRadius: 'rounded-full',
    cardStyle: (_accent, isSpecial, bgOpacity, _blurPx, rounding) => ({
      background: isSpecial
        ? `linear-gradient(120deg, rgba(253, 230, 250, ${Math.max(bgOpacity, 0.92)}), rgba(224, 231, 255, ${Math.max(bgOpacity, 0.92)}))`
        : `rgba(243, 238, 255, ${Math.max(bgOpacity, 0.92)})`,
      borderRadius: `${Math.max(rounding, 18)}px`,
      border: '1px solid rgba(167, 139, 250, 0.35)',
      boxShadow: '0 8px 24px rgba(109, 40, 217, 0.14)',
    }),
  },
  'tactical-ops': {
    lightText: false,
    nameColor: () => '#BEF264',
    bodyColor: '#DCE2D5',
    avatarRadius: 'rounded-sm',
    useMonoMeta: true,
    cardStyle: (_accent, isSpecial, bgOpacity, _blurPx, _rounding) => ({
      background: `rgba(17, 22, 18, ${Math.max(bgOpacity, 0.86)})`,
      borderRadius: '3px',
      border: `1px solid ${isSpecial ? '#FACC15' : 'rgba(132, 204, 22, 0.35)'}`,
      boxShadow: 'inset 3px 0 0 #84CC16, 0 6px 18px rgba(0,0,0,0.48)',
    }),
  },
  'royal-amethyst': {
    lightText: false,
    nameColor: () => '#E9D5FF',
    bodyColor: '#DDD6FE',
    avatarRadius: 'rounded-xl',
    cardStyle: (accent, isSpecial, bgOpacity, blurPx, rounding) => ({
      background: isSpecial
        ? `linear-gradient(125deg, rgba(168, 85, 247, 0.34), rgba(19, 13, 36, ${Math.max(bgOpacity, 0.82)}))`
        : `linear-gradient(135deg, rgba(24, 16, 48, ${Math.max(bgOpacity, 0.78)}), rgba(14, 10, 28, ${Math.max(bgOpacity, 0.84)}))`,
      borderRadius: `${rounding}px`,
      border: '1px solid rgba(192, 132, 252, 0.32)',
      boxShadow: `0 8px 26px rgba(147, 51, 234, 0.2), inset 3px 0 0 ${accent}`,
      backdropFilter: blurPx > 0 ? `blur(${blurPx}px)` : undefined,
    }),
  },
};

function renderMessageWithEmotes(text: string, emotes: EmoteSpan[]): React.ReactNode {
  if (!emotes || emotes.length === 0) {
    return text;
  }
  const chars = Array.from(text);
  const sorted = [...emotes].sort((a, b) => a.start - b.start);
  const nodes: React.ReactNode[] = [];
  let cursor = 0;

  for (let i = 0; i < sorted.length; i++) {
    const emote = sorted[i];
    if (emote.start < cursor || emote.end >= chars.length) continue;
    if (emote.start > cursor) {
      nodes.push(chars.slice(cursor, emote.start).join(''));
    }
    const safeUrl = safeHttpsUrl(emote.url);
    if (safeUrl) {
      nodes.push(
        <img
          key={`${emote.id}-${emote.start}`}
          src={safeUrl}
          alt={emote.name}
          title={emote.name}
          className="inline-block h-[1.35em] w-auto align-middle mx-0.5 select-none"
          loading="lazy"
        />,
      );
    } else {
      nodes.push(chars.slice(emote.start, emote.end + 1).join(''));
    }
    cursor = emote.end + 1;
  }

  if (cursor < chars.length) {
    nodes.push(chars.slice(cursor).join(''));
  }
  return nodes;
}

export const ChatMessageCard = React.memo(function ChatMessageCard({
  msg,
  settings,
  burstMode = false,
  isPinned = false,
  isExiting = false,
}: ChatMessageCardProps) {
  const meta = PLATFORM_META[msg.platform] ?? {
    label: msg.platform,
    accent: '#FF6B2C',
    accentEnd: '#FFB347',
    darkTagText: false,
  };

  const accent = msg.extra?.highlightColor || meta.accent;
  const isSpecial = msg.eventType !== 'chat';
  const bgOpacity = Math.max(0.08, Math.min(1, settings.messageBgOpacity / 100));
  const blurPx = settings.messageBlur;
  const rounding = settings.messageRounding;
  const isRightAligned = settings.chatAlign.endsWith('right');

  const animClass = settings.reduceMotion
    ? ''
    : isExiting
      ? isRightAligned
        ? 'animate-chat-exit-right'
        : 'animate-chat-exit-left'
      : burstMode
        ? isRightAligned
          ? 'animate-chat-burst-right'
          : 'animate-chat-burst-left'
        : isRightAligned
          ? 'animate-chat-right'
          : 'animate-chat-left';

  const avatarUrl = safeHttpsUrl(msg.avatar);
  const theme = settings.overlayTheme;

  const eventLabel =
    msg.eventType === 'superchat'
      ? `SUPERCHAT${msg.extra?.amountDisplay ? ` • ${msg.extra.amountDisplay}` : ''}`
      : msg.eventType === 'gift'
        ? `GIFT${msg.extra?.giftName ? ` • ${msg.extra.giftCount && msg.extra.giftCount > 1 ? `${msg.extra.giftCount}x ` : ''}${msg.extra.giftName}` : ''}`
        : msg.eventType === 'cheers'
          ? `CHEERS${msg.extra?.bits ? ` • ${msg.extra.bits} BITS` : ''}`
          : msg.eventType === 'subscription'
            ? 'SUBSCRIBER'
            : msg.eventType === 'donation'
              ? `DONATION${msg.extra?.amountDisplay ? ` • ${msg.extra.amountDisplay}` : ''}`
              : '';

  const renderAvatar = (sizeClass: string, radiusClass: string) => {
    if (!settings.showAvatar) return null;
    if (avatarUrl) {
      return (
        <img
          src={avatarUrl}
          alt=""
          className={`${sizeClass} ${radiusClass} object-cover shrink-0 ring-1 ring-white/15`}
        />
      );
    }
    return (
      <div
        className={`${sizeClass} ${radiusClass} shrink-0 flex items-center justify-center text-xs font-bold`}
        style={{
          background: `linear-gradient(135deg, ${accent}, ${meta.accentEnd})`,
          color: meta.darkTagText && !msg.extra?.highlightColor ? '#070709' : '#FFFFFF',
        }}
      >
        {settings.showPlatformIcon ? (
          <PlatformGlyph platform={msg.platform} size={14} />
        ) : (
          (msg.username || '?').charAt(0).toUpperCase()
        )}
      </div>
    );
  };

  const renderHeader = (nameColor: string, lightText: boolean, monoMeta = false) => (
    <div className="flex items-center gap-1.5 flex-wrap leading-none">
      {settings.showPlatformIcon && (!settings.showAvatar || avatarUrl) && (
        <span style={{ color: accent }} className="inline-flex items-center">
          <PlatformGlyph platform={msg.platform} size={12} />
        </span>
      )}
      {settings.showPlatformTag && (
        <span
          className={`text-[9px] font-extrabold uppercase tracking-[0.08em] px-1.5 py-[2px] rounded ${monoMeta ? 'font-mono' : ''}`}
          style={{
            background: `linear-gradient(135deg, ${meta.accent}, ${meta.accentEnd})`,
            color: meta.darkTagText ? '#070709' : '#FFFFFF',
          }}
        >
          {meta.label}
        </span>
      )}
      {isPinned && (
        <span className="text-[9px] font-extrabold uppercase tracking-[0.08em] px-1.5 py-[2px] rounded bg-[#FF6B2C]/25 text-[#FFB347] border border-[#FF6B2C]/40">
          PINNED
        </span>
      )}
      {msg.isBroadcaster && (
        <span className="text-[9px] font-bold uppercase px-1.5 py-[2px] rounded bg-rose-500/20 text-rose-400 border border-rose-400/30">
          HOST
        </span>
      )}
      {msg.isModerator && (
        <span className="text-[9px] font-bold uppercase px-1.5 py-[2px] rounded bg-emerald-500/20 text-emerald-400 border border-emerald-400/30">
          MOD
        </span>
      )}
      {msg.isSubscriber && (
        <span className="text-[9px] font-bold uppercase px-1.5 py-[2px] rounded bg-amber-500/20 text-amber-400 border border-amber-400/30">
          SUB
        </span>
      )}
      {msg.extra?.level && msg.extra.level > 0 && (
        <span
          className={`text-[9px] font-mono font-bold px-1.5 py-[2px] rounded-full tabular-nums ${
            lightText ? 'bg-black/10 text-black/80' : 'bg-white/10 text-white/90'
          }`}
        >
          Lv.{msg.extra.level}
        </span>
      )}
      {eventLabel && (
        <span
          className="text-[9px] font-extrabold uppercase tracking-[0.06em] px-1.5 py-[2px] rounded"
          style={{
            background: `${accent}2E`,
            color: lightText ? '#11131B' : '#FFF4E6',
            border: `1px solid ${accent}66`,
          }}
        >
          {eventLabel}
        </span>
      )}
      <span
        className={`font-bold text-[13px] truncate max-w-[200px] ${monoMeta ? 'font-mono' : ''}`}
        style={{ color: nameColor }}
      >
        {msg.username}
      </span>
    </div>
  );

  const renderBodyText = (textColor: string) => (
    <div
      className="mt-1.5 leading-[1.42] wrap-anywhere"
      style={{
        fontSize: `${settings.fontSize}px`,
        color: textColor,
      }}
    >
      {renderMessageWithEmotes(msg.message, msg.emotes)}
      {msg.platform === 'tiktok' && msg.extra?.diamondCount && msg.extra.diamondCount > 0 ? (
        <span className="ml-1.5 font-mono text-[11px] font-bold text-[#25F4EE] tabular-nums">
          +{msg.extra.diamondCount} 💎
        </span>
      ) : null}
    </div>
  );

  if (theme !== 'obsidian-glass' && theme in THEME_PRESETS) {
    const preset = THEME_PRESETS[theme as Exclude<OverlayTheme, 'obsidian-glass'>];
    const innerCard = (
      <div
        className={`w-full flex items-start gap-2.5 px-3.5 py-2.5 ${preset.outerStyle ? '' : animClass}`}
        style={preset.cardStyle(accent, isSpecial, bgOpacity, blurPx, rounding)}
      >
        {preset.useSideBarOnly ? (
          <span className="w-[3px] self-stretch rounded-full shrink-0" style={{ background: accent }} />
        ) : (
          renderAvatar('w-8 h-8', preset.avatarRadius)
        )}
        <div className="min-w-0 flex-1">
          {renderHeader(preset.nameColor(accent), preset.lightText, preset.useMonoMeta)}
          {renderBodyText(preset.bodyColor)}
        </div>
      </div>
    );

    if (preset.outerStyle) {
      return (
        <div className={`w-full ${animClass}`} style={preset.outerStyle(accent, isSpecial, rounding)}>
          {innerCard}
        </div>
      );
    }
    return innerCard;
  }

  // Default: obsidian-glass (Machined Double-Bezel Studio Card)
  return (
    <div
      className={`w-full ${animClass} p-[3px]`}
      style={{
        borderRadius: `${rounding + 3}px`,
        background: isSpecial
          ? `linear-gradient(135deg, ${accent}66, rgba(255,255,255,0.08))`
          : 'linear-gradient(180deg, rgba(255,255,255,0.11), rgba(255,255,255,0.03))',
        boxShadow: isSpecial
          ? `0 12px 32px rgba(0,0,0,0.55), 0 0 24px ${accent}33`
          : '0 10px 28px rgba(0,0,0,0.48)',
      }}
    >
      <div
        className="flex items-start gap-3 px-3.5 py-2.5"
        style={{
          borderRadius: `${rounding}px`,
          background: isSpecial
            ? `linear-gradient(100deg, ${accent}26, rgba(11, 13, 20, ${bgOpacity}))`
            : `rgba(11, 13, 20, ${bgOpacity})`,
          boxShadow: `inset 3px 0 0 ${accent}, inset 0 1px 0 rgba(255,255,255,0.07)`,
          backdropFilter: blurPx > 0 ? `blur(${blurPx}px)` : undefined,
        }}
      >
        {renderAvatar('w-8 h-8', 'rounded-xl')}
        <div className="min-w-0 flex-1">
          {renderHeader('#F4F4F6', false)}
          {renderBodyText('#E4E7F0')}
        </div>
      </div>
    </div>
  );
});
