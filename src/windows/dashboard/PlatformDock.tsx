import { useEffect, useState } from 'react';
import { Play, Stop, Lightning, WarningCircle } from '@phosphor-icons/react';
import { useStudioStore } from '@/store/studioStore';
import { connectPlatform, disconnectPlatform } from '@/services/tauriBridge';
import { getCopy } from '@/i18n/translations';
import { PLATFORM_META, PlatformGlyph } from '@/components/PlatformIcons';
import { Platform } from '@/types/chat';

const PLATFORMS: {
  id: Platform;
  placeholder: string;
  helperId: string;
  helperEn: string;
}[] = [
  {
    id: 'twitch',
    placeholder: 'e.g. xqc',
    helperId: 'Nama channel Twitch (tanpa #)',
    helperEn: 'Twitch channel name',
  },
  {
    id: 'youtube',
    placeholder: 'URL / @handle / Video ID',
    helperId: 'Link live, @handle, atau Video ID',
    helperEn: 'Live URL, @handle, or Video ID',
  },
  {
    id: 'tiktok',
    placeholder: '@username',
    helperId: 'Username TikTok yang sedang live',
    helperEn: 'Live TikTok @username',
  },
  {
    id: 'kick',
    placeholder: 'channel slug (mis. xqc)',
    helperId: 'Bagian setelah kick.com/',
    helperEn: 'Slug after kick.com/',
  },
];

export function PlatformDock() {
  const settings = useStudioStore((s) => s.settings);
  const telemetry = useStudioStore((s) => s.telemetry);
  const copy = getCopy(settings.language);

  const [inputs, setInputs] = useState<Record<Platform, string>>({
    twitch: '',
    youtube: '',
    tiktok: '',
    kick: '',
  });
  const [simMode, setSimMode] = useState<'normal' | 'events' | 'storm' | 'security-probe'>('events');
  const [localError, setLocalError] = useState<Record<string, string>>({});

  useEffect(() => {
    const saved = settings.savedChannels || {};
    setInputs((prev) => ({
      twitch: saved.twitch || prev.twitch,
      youtube: saved.youtube || prev.youtube,
      tiktok: saved.tiktok || prev.tiktok,
      kick: saved.kick || prev.kick,
    }));
  }, [settings.savedChannels]);

  const handleToggle = async (platform: string, target: string) => {
    const status = telemetry[platform]?.status ?? 'idle';
    if (status === 'connected' || status === 'connecting' || status === 'reconnecting') {
      await disconnectPlatform(platform);
      setLocalError((prev) => ({ ...prev, [platform]: '' }));
      return;
    }
    if (platform !== 'mock' && !target.trim()) return;
    setLocalError((prev) => ({ ...prev, [platform]: '' }));
    try {
      await connectPlatform(platform, target.trim());
    } catch (e) {
      setLocalError((prev) => ({
        ...prev,
        [platform]: e instanceof Error ? e.message : String(e),
      }));
    }
  };

  const mockStatus = telemetry.mock?.status ?? 'idle';
  const mockActive = mockStatus === 'connected' || mockStatus === 'connecting';

  return (
    <div className="space-y-3">
      {/* Studio Simulator Card */}
      <div className="bezel-outer">
        <div className="bezel-inner p-3.5 space-y-2.5">
          <div className="flex items-center justify-between gap-2">
            <div className="flex items-center gap-2">
              <span className="w-7 h-7 rounded-xl bg-[#FF6B2C]/15 border border-[#FF6B2C]/30 flex items-center justify-center text-[#FF6B2C]">
                <Lightning size={15} weight="fill" />
              </span>
              <div>
                <div className="text-xs font-bold text-[#F4F4F6] tracking-tight">{copy.demoTitle}</div>
                <div className="text-[10px] text-[#8E92A4]">Offline test & stress suite</div>
              </div>
            </div>
            <button
              type="button"
              onClick={() => handleToggle('mock', simMode)}
              className={`inline-flex items-center gap-1.5 px-3 py-1.5 rounded-full text-[11px] font-bold transition-all duration-300 ease-spring active:scale-[0.97] ${
                mockActive
                  ? 'bg-rose-500/15 text-rose-300 border border-rose-500/30 hover:bg-rose-500/25'
                  : 'bg-[#FF6B2C] text-[#070709] shadow-[0_0_20px_rgba(255,107,44,0.4)] hover:brightness-110'
              }`}
            >
              {mockActive ? <Stop size={12} weight="fill" /> : <Play size={12} weight="fill" />}
              {mockActive ? copy.demoStop : copy.demoStart}
            </button>
          </div>

          <div className="grid grid-cols-4 gap-1 bg-[#090A0F] p-1 rounded-xl border border-white/[0.05]">
            {(
              [
                ['events', 'Events'],
                ['normal', 'Chat'],
                ['storm', '20/s'],
                ['security-probe', 'XSS'],
              ] as const
            ).map(([id, label]) => (
              <button
                key={id}
                type="button"
                onClick={() => setSimMode(id)}
                className={`py-1 rounded-lg text-[10px] font-bold transition-all ${
                  simMode === id
                    ? 'bg-[#1D212E] text-white shadow'
                    : 'text-[#8E92A4] hover:text-white'
                }`}
              >
                {label}
              </button>
            ))}
          </div>
        </div>
      </div>

      {/* Platform Feed Cards */}
      <div className="text-[10px] font-bold uppercase tracking-[0.14em] text-[#585E72] px-1 pt-1">
        {copy.platformsTitle}
      </div>

      {PLATFORMS.map((p) => {
        const meta = PLATFORM_META[p.id];
        const t = telemetry[p.id];
        const status = t?.status ?? 'idle';
        const isLive = status === 'connected';
        const isBusy = status === 'connecting' || status === 'reconnecting';
        const err = localError[p.id] || t?.errorMessage;

        const statusText =
          status === 'connected'
            ? `${copy.live}${t?.latencyMs ? ` • ${t.latencyMs}ms` : ''}`
            : status === 'connecting'
              ? copy.connecting
              : status === 'reconnecting'
                ? `${copy.reconnecting} ${t.attempt}/${t.maxAttempts}`
                : status === 'error'
                  ? copy.error
                  : copy.offline;

        return (
          <div
            key={p.id}
            className="rounded-2xl bg-[#10121A] border border-white/[0.06] p-3.5 space-y-2.5 transition-colors hover:border-white/[0.11]"
          >
            <div className="flex items-center justify-between gap-2">
              <div className="flex items-center gap-2.5 min-w-0">
                <span
                  className="w-7 h-7 rounded-xl flex items-center justify-center shrink-0"
                  style={{
                    background: `${meta.accent}1F`,
                    color: meta.accent,
                    border: `1px solid ${meta.accent}44`,
                  }}
                >
                  <PlatformGlyph platform={p.id} size={15} />
                </span>
                <div className="min-w-0">
                  <div className="text-[13px] font-bold text-[#F4F4F6] leading-tight">{meta.label}</div>
                  <div className="flex items-center gap-1.5 mt-0.5">
                    <span
                      className={`w-1.5 h-1.5 rounded-full ${isLive ? 'animate-pulse' : ''}`}
                      style={{
                        background: isLive
                          ? '#2EE59D'
                          : isBusy
                            ? '#FFB347'
                            : status === 'error'
                              ? '#FF2E54'
                              : '#4B5166',
                      }}
                    />
                    <span className="font-mono text-[10px] text-[#8E92A4] tabular-nums truncate">
                      {statusText}
                    </span>
                  </div>
                </div>
              </div>

              <button
                type="button"
                onClick={() => handleToggle(p.id, inputs[p.id])}
                disabled={!isLive && !isBusy && !inputs[p.id].trim()}
                className={`px-3 py-1.5 rounded-full text-[11px] font-bold transition-all duration-300 ease-spring active:scale-[0.97] shrink-0 ${
                  isLive || isBusy
                    ? 'bg-rose-500/15 text-rose-300 border border-rose-500/30 hover:bg-rose-500/25'
                    : !inputs[p.id].trim()
                      ? 'bg-[#171A24] text-[#585E72] cursor-not-allowed'
                      : 'text-[#070709] hover:brightness-110'
                }`}
                style={
                  !isLive && !isBusy && inputs[p.id].trim()
                    ? {
                        background: meta.accent,
                        color: meta.darkTagText ? '#070709' : '#FFFFFF',
                        boxShadow: `0 4px 16px ${meta.accent}40`,
                      }
                    : undefined
                }
              >
                {isLive || isBusy ? copy.disconnect : copy.connect}
              </button>
            </div>

            <input
              type="text"
              value={inputs[p.id]}
              disabled={isLive || isBusy}
              placeholder={p.placeholder}
              onChange={(e) => setInputs((prev) => ({ ...prev, [p.id]: e.target.value }))}
              onKeyDown={(e) => {
                if (e.key === 'Enter' && inputs[p.id].trim()) {
                  handleToggle(p.id, inputs[p.id]);
                }
              }}
              className="w-full rounded-xl bg-[#08090D] border border-white/[0.07] px-3 py-2 text-xs text-[#F4F4F6] placeholder-[#4E5468] focus:outline-none focus:border-[#FF6B2C]/70 disabled:opacity-50 font-mono"
            />

            {err ? (
              <div className="flex items-start gap-1.5 text-[11px] text-rose-300 bg-rose-500/10 border border-rose-500/20 rounded-xl px-2.5 py-1.5">
                <WarningCircle size={14} className="shrink-0 mt-0.5" />
                <span className="break-words">{err}</span>
              </div>
            ) : (
              <div className="text-[10px] text-[#585E72]">
                {settings.language === 'en' ? p.helperEn : p.helperId}
              </div>
            )}
          </div>
        );
      })}
    </div>
  );
}
