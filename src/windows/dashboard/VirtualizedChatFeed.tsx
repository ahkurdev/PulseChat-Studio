import { useEffect, useMemo, useRef, useState } from 'react';
import { useVirtualizer } from '@tanstack/react-virtual';
import {
  ArrowDown,
  Broom,
  MagnifyingGlass,
  PushPin,
  SpeakerHigh,
  EyeSlash,
  Broadcast,
} from '@phosphor-icons/react';
import { useStudioStore } from '@/store/studioStore';
import { getCopy } from '@/i18n/translations';
import { ChatMessage, Platform, safeHttpsUrl } from '@/types/chat';
import { PLATFORM_META, PlatformGlyph } from '@/components/PlatformIcons';
import { connectPlatform, pinChatMessage, speakTtsText } from '@/services/tauriBridge';

export function VirtualizedChatFeed() {
  const settings = useStudioStore((s) => s.settings);
  const messages = useStudioStore((s) => s.messages);
  const clearMessages = useStudioStore((s) => s.clearMessages);
  const updateSetting = useStudioStore((s) => s.updateSetting);
  const copy = getCopy(settings.language);

  const [search, setSearch] = useState('');
  const [platformFilter, setPlatformFilter] = useState<'all' | Platform>('all');
  const [autoFollow, setAutoFollow] = useState(true);
  const [unseenCount, setUnseenCount] = useState(0);

  const parentRef = useRef<HTMLDivElement>(null);
  const prevLenRef = useRef(0);

  const filtered = useMemo(() => {
    const q = search.trim().toLowerCase();
    return messages.filter((m) => {
      if (platformFilter !== 'all' && m.platform !== platformFilter) return false;
      if (!q) return true;
      return (
        m.username.toLowerCase().includes(q) || m.message.toLowerCase().includes(q)
      );
    });
  }, [messages, search, platformFilter]);

  const virtualizer = useVirtualizer({
    count: filtered.length,
    getScrollElement: () => parentRef.current,
    estimateSize: () => 76,
    overscan: 10,
  });

  useEffect(() => {
    const added = filtered.length - prevLenRef.current;
    prevLenRef.current = filtered.length;
    if (added > 0 && filtered.length > 0) {
      if (autoFollow) {
        virtualizer.scrollToIndex(filtered.length - 1, { align: 'end' });
        setUnseenCount(0);
      } else {
        setUnseenCount((n) => n + added);
      }
    }
  }, [filtered.length, autoFollow, virtualizer]);

  const handleScroll = () => {
    const el = parentRef.current;
    if (!el) return;
    const distanceFromBottom = el.scrollHeight - el.scrollTop - el.clientHeight;
    const nearBottom = distanceFromBottom < 60;
    if (nearBottom !== autoFollow) {
      setAutoFollow(nearBottom);
      if (nearBottom) setUnseenCount(0);
    }
  };

  const handleHideUser = async (msg: ChatMessage) => {
    const key = `${msg.platform}:${msg.username.toLowerCase()}`;
    if (!settings.hiddenUsers.includes(key)) {
      await updateSetting('hiddenUsers', [...settings.hiddenUsers, key]);
    }
  };

  return (
    <div className="bezel-outer h-full flex flex-col min-h-0">
      <div className="bezel-inner flex-1 flex flex-col min-h-0 overflow-hidden">
        {/* Feed Header */}
        <div className="px-4 py-3 border-b border-white/[0.06] flex flex-wrap items-center justify-between gap-2.5">
          <div className="flex items-center gap-2.5">
            <h2 className="text-sm font-bold text-[#F4F4F6] tracking-tight">{copy.liveChatFeed}</h2>
            <span className="px-2 py-0.5 rounded-full text-[11px] font-mono font-bold bg-[#1D212E] text-[#9399AD] tabular-nums">
              {filtered.length}
            </span>
          </div>

          <div className="flex items-center gap-1.5 flex-wrap">
            <div className="relative">
              <MagnifyingGlass
                size={13}
                className="absolute left-2.5 top-1/2 -translate-y-1/2 text-[#585E72]"
              />
              <input
                type="text"
                value={search}
                onChange={(e) => setSearch(e.target.value)}
                placeholder="Filter…"
                className="w-36 sm:w-44 pl-7 pr-2.5 py-1 rounded-full bg-[#08090D] border border-white/[0.07] text-xs text-white placeholder-[#585E72] focus:outline-none focus:border-[#FF6B2C]/60"
              />
            </div>

            <div className="flex items-center gap-1 bg-[#08090D] p-0.5 rounded-full border border-white/[0.06]">
              {(['all', 'twitch', 'youtube', 'tiktok', 'kick'] as const).map((p) => (
                <button
                  key={p}
                  type="button"
                  onClick={() => setPlatformFilter(p)}
                  className={`px-2 py-1 rounded-full text-[10px] font-bold uppercase transition-all ${
                    platformFilter === p
                      ? 'bg-[#FF6B2C] text-[#070709]'
                      : 'text-[#8E92A4] hover:text-white'
                  }`}
                >
                  {p === 'all' ? 'All' : p.slice(0, 2)}
                </button>
              ))}
            </div>

            <button
              type="button"
              onClick={() => {
                setAutoFollow(true);
                setUnseenCount(0);
                if (filtered.length > 0) {
                  virtualizer.scrollToIndex(filtered.length - 1, { align: 'end' });
                }
              }}
              className={`px-2.5 py-1 rounded-full text-[11px] font-bold transition-all ${
                autoFollow
                  ? 'bg-[#2EE59D]/15 text-[#2EE59D] border border-[#2EE59D]/30'
                  : 'bg-[#171A24] text-[#8E92A4] hover:text-white'
              }`}
            >
              {copy.autoScroll}
            </button>

            {messages.length > 0 && (
              <button
                type="button"
                onClick={clearMessages}
                className="inline-flex items-center gap-1 px-2.5 py-1 rounded-full text-[11px] font-bold bg-[#171A24] text-[#9399AD] hover:bg-rose-500/15 hover:text-rose-300 transition-colors"
              >
                <Broom size={13} />
                {copy.clearChat}
              </button>
            )}
          </div>
        </div>

        {/* Feed Body */}
        <div
          ref={parentRef}
          onScroll={handleScroll}
          className="relative flex-1 overflow-y-auto px-3.5 py-3"
        >
          {filtered.length === 0 ? (
            <div className="h-full min-h-[280px] flex flex-col items-center justify-center text-center px-6">
              <div className="w-14 h-14 rounded-2xl bg-[#FF6B2C]/10 border border-[#FF6B2C]/25 flex items-center justify-center text-[#FF6B2C] mb-4">
                <Broadcast size={28} weight="duotone" />
              </div>
              <h3 className="text-base font-bold text-[#F4F4F6]">{copy.emptyTitle}</h3>
              <p className="text-xs text-[#8E92A4] max-w-sm mt-1.5 leading-relaxed">
                {copy.emptySubtitle}
              </p>
              <button
                type="button"
                onClick={() => connectPlatform('mock', 'events')}
                className="mt-4 px-5 py-2 rounded-full bg-[#FF6B2C] text-[#070709] text-xs font-extrabold shadow-[0_0_24px_rgba(255,107,44,0.4)] hover:brightness-110 transition-all active:scale-[0.97]"
              >
                {copy.demoStart}
              </button>
            </div>
          ) : (
            <div
              style={{
                height: `${virtualizer.getTotalSize()}px`,
                width: '100%',
                position: 'relative',
              }}
            >
              {virtualizer.getVirtualItems().map((vRow) => {
                const msg = filtered[vRow.index];
                const meta = PLATFORM_META[msg.platform];
                const avatar = safeHttpsUrl(msg.avatar);
                const timeStr = new Date(msg.timestamp).toLocaleTimeString([], {
                  hour: '2-digit',
                  minute: '2-digit',
                  second: '2-digit',
                });

                return (
                  <div
                    key={msg.id}
                    data-index={vRow.index}
                    ref={virtualizer.measureElement}
                    style={{
                      position: 'absolute',
                      top: 0,
                      left: 0,
                      width: '100%',
                      transform: `translateY(${vRow.start}px)`,
                    }}
                    className="pb-2"
                  >
                    <div
                      className="group rounded-2xl bg-[#161924]/90 hover:bg-[#1B1F2D] border border-white/[0.05] px-3.5 py-2.5 flex items-start gap-3 transition-colors"
                      style={{ borderLeft: `3px solid ${meta.accent}` }}
                    >
                      {avatar ? (
                        <img
                          src={avatar}
                          alt=""
                          className="w-8 h-8 rounded-xl object-cover shrink-0 mt-0.5"
                        />
                      ) : (
                        <div
                          className="w-8 h-8 rounded-xl shrink-0 mt-0.5 flex items-center justify-center"
                          style={{
                            background: `${meta.accent}22`,
                            color: meta.accent,
                          }}
                        >
                          <PlatformGlyph platform={msg.platform} size={15} />
                        </div>
                      )}

                      <div className="min-w-0 flex-1">
                        <div className="flex items-center justify-between gap-2">
                          <div className="flex items-center gap-1.5 flex-wrap min-w-0">
                            <span className="font-mono text-[10px] text-[#585E72] tabular-nums">
                              {timeStr}
                            </span>
                            <span
                              className="text-[9px] font-extrabold uppercase px-1.5 py-[1px] rounded"
                              style={{
                                background: meta.accent,
                                color: meta.darkTagText ? '#070709' : '#FFFFFF',
                              }}
                            >
                              {meta.label}
                            </span>
                            {msg.eventType !== 'chat' && (
                              <span className="text-[9px] font-extrabold uppercase px-1.5 py-[1px] rounded bg-[#FF6B2C]/20 text-[#FFB347] border border-[#FF6B2C]/40">
                                {msg.eventType}
                              </span>
                            )}
                            <span
                              className="text-[13px] font-bold truncate max-w-[180px]"
                              style={{ color: msg.color || '#F4F4F6' }}
                            >
                              {msg.username}
                            </span>
                          </div>

                          {/* 1-click Moderation Bar */}
                          <div className="opacity-0 group-hover:opacity-100 flex items-center gap-1 transition-opacity shrink-0">
                            <button
                              type="button"
                              title={copy.pinToOverlay}
                              onClick={() => pinChatMessage(msg, 15)}
                              className="p-1.5 rounded-lg bg-[#0B0C10] text-[#9399AD] hover:text-[#FFB347] transition-colors"
                            >
                              <PushPin size={13} />
                            </button>
                            <button
                              type="button"
                              title={copy.readTts}
                              onClick={() => speakTtsText(`${msg.username}: ${msg.message}`, true)}
                              className="p-1.5 rounded-lg bg-[#0B0C10] text-[#9399AD] hover:text-[#2EE59D] transition-colors"
                            >
                              <SpeakerHigh size={13} />
                            </button>
                            <button
                              type="button"
                              title={copy.blockUser}
                              onClick={() => handleHideUser(msg)}
                              className="p-1.5 rounded-lg bg-[#0B0C10] text-[#9399AD] hover:text-rose-400 transition-colors"
                            >
                              <EyeSlash size={13} />
                            </button>
                          </div>
                        </div>

                        <p className="text-[13px] text-[#E4E7F0] break-words mt-1 leading-snug">
                          {msg.message}
                        </p>
                      </div>
                    </div>
                  </div>
                );
              })}
            </div>
          )}

          {!autoFollow && unseenCount > 0 && (
            <button
              type="button"
              onClick={() => {
                setAutoFollow(true);
                setUnseenCount(0);
                virtualizer.scrollToIndex(filtered.length - 1, { align: 'end' });
              }}
              className="sticky bottom-3 left-1/2 -translate-x-1/2 inline-flex items-center gap-1.5 px-4 py-1.5 rounded-full bg-[#FF6B2C] text-[#070709] text-xs font-extrabold shadow-xl hover:brightness-110"
            >
              <ArrowDown size={13} weight="bold" />
              {unseenCount} {copy.jumpLatest}
            </button>
          )}
        </div>
      </div>
    </div>
  );
}
