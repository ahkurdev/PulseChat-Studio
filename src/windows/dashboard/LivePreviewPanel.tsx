import { useState } from 'react';
import { Copy, Check, Eye, Lock, LockOpen, ArrowsClockwise } from '@phosphor-icons/react';
import { PreviewBackdrop, useStudioStore } from '@/store/studioStore';
import { getCopy } from '@/i18n/translations';
import { ChatAlign, ChatMessage, EventType, OVERLAY_THEMES, Platform } from '@/types/chat';
import { ChatMessageCard } from '@/components/ChatMessageCard';
import { StudioSlider } from '@/components/StudioControls';

const BACKDROPS: { id: PreviewBackdrop; label: string; style: React.CSSProperties }[] = [
  {
    id: 'game-dark',
    label: 'Dark Game',
    style: { background: 'radial-gradient(circle at 30% 30%, #1c2333, #07080d)' },
  },
  {
    id: 'game-bright',
    label: 'Bright Snow',
    style: { background: 'linear-gradient(135deg, #d7e2ec 0%, #eef4f9 100%)' },
  },
  {
    id: 'neon',
    label: 'Neon City',
    style: { background: 'linear-gradient(135deg, #1b0c2e 0%, #092130 100%)' },
  },
  {
    id: 'checker',
    label: 'Alpha',
    style: {
      backgroundColor: '#12141c',
      backgroundImage:
        'linear-gradient(45deg, #1c1f2b 25%, transparent 25%), linear-gradient(-45deg, #1c1f2b 25%, transparent 25%), linear-gradient(45deg, transparent 75%, #1c1f2b 75%), linear-gradient(-45deg, transparent 75%, #1c1f2b 75%)',
      backgroundSize: '16px 16px',
      backgroundPosition: '0 0, 0 8px, 8px -8px, -8px 0px',
    },
  },
];

const SAMPLE_PREVIEW: ChatMessage[] = [
  {
    id: 'prev-1',
    platform: 'twitch',
    username: 'xX_NightOwl_Xx',
    avatar: '',
    message: 'Clutch terakhir tadi gila sih, 120fps smooth banget!',
    timestamp: Date.now() - 4000,
    badges: ['moderator'],
    color: '#9146FF',
    isModerator: true,
    isSubscriber: true,
    isVerified: false,
    isBroadcaster: false,
    eventType: 'chat',
    emotes: [],
  },
  {
    id: 'prev-2',
    platform: 'tiktok',
    username: 'ulfa.gg',
    avatar: '',
    message: 'Sent Galaxy Combo',
    timestamp: Date.now() - 1000,
    badges: [],
    color: '#FE2C55',
    isModerator: false,
    isSubscriber: true,
    isVerified: false,
    isBroadcaster: false,
    eventType: 'gift',
    emotes: [],
    extra: { level: 28, giftName: 'Galaxy', giftCount: 2, diamondCount: 2000 },
  },
];

export function LivePreviewPanel() {
  const settings = useStudioStore((s) => s.settings);
  const messages = useStudioStore((s) => s.messages);
  const obsStatus = useStudioStore((s) => s.obsStatus);
  const previewBackdrop = useStudioStore((s) => s.previewBackdrop);
  const setPreviewBackdrop = useStudioStore((s) => s.setPreviewBackdrop);
  const updateSetting = useStudioStore((s) => s.updateSetting);
  const injectLocalPreviewMessage = useStudioStore((s) => s.injectLocalPreviewMessage);
  const copy = getCopy(settings.language);

  const [copiedObs, setCopiedObs] = useState(false);
  const [replayNonce, setReplayNonce] = useState(0);

  const previewList = (messages.length > 0 ? messages : SAMPLE_PREVIEW).slice(-2);
  const activeBackdrop =
    BACKDROPS.find((b) => b.id === previewBackdrop)?.style ?? BACKDROPS[0].style;

  const isTop = settings.chatAlign.startsWith('top');
  const isRight = settings.chatAlign.endsWith('right');

  const injectSample = (eventType: EventType, platform: Platform) => {
    const sample: ChatMessage = {
      id: `test-${Date.now()}-${Math.random().toString(36).slice(2, 6)}`,
      platform,
      username:
        eventType === 'superchat'
          ? 'SultanYT'
          : eventType === 'gift'
            ? 'RzyLive'
            : eventType === 'cheers'
              ? 'TwitchMod'
              : 'ViewerPro',
      avatar: '',
      message:
        eventType === 'superchat'
          ? 'Keep grinding bang, overlay-nya keren parah!'
          : eventType === 'gift'
            ? 'Sent Lion Gift'
            : eventType === 'cheers'
              ? 'Cheer1000 GGWP!'
              : 'Tes pesan live preview muncul dari samping!',
      timestamp: Date.now(),
      badges: eventType === 'cheers' ? ['moderator'] : [],
      color: '#FF6B2C',
      isModerator: eventType === 'cheers',
      isSubscriber: true,
      isVerified: false,
      isBroadcaster: false,
      eventType,
      emotes: [],
      extra:
        eventType === 'superchat'
          ? { amountDisplay: 'Rp100.000', amountNumeric: 100000 }
          : eventType === 'gift'
            ? { level: 34, giftName: 'Lion', giftCount: 1, diamondCount: 5000 }
            : eventType === 'cheers'
              ? { bits: 1000, amountNumeric: 1000 }
              : undefined,
    };
    injectLocalPreviewMessage(sample);
  };

  const handleCopyObs = () => {
    const url = obsStatus.url || `http://127.0.0.1:${settings.obsServerPort}/overlay`;
    navigator.clipboard?.writeText(url);
    setCopiedObs(true);
    setTimeout(() => setCopiedObs(false), 1800);
  };

  return (
    <div className="space-y-3">
      {/* Live Overlay Stage — fixed height prevents panel from stretching vertically */}
      <div className="bezel-outer">
        <div className="bezel-inner p-3.5 space-y-2.5">
          <div className="flex items-center justify-between gap-2">
            <div className="flex items-center gap-1.5">
              <Eye size={15} className="text-[#FF6B2C]" />
              <span className="text-xs font-bold text-[#F4F4F6]">{copy.livePreview}</span>
            </div>
            <div className="flex items-center gap-1">
              <button
                type="button"
                title="Replay slide-in animation"
                onClick={() => setReplayNonce((n) => n + 1)}
                className="p-1 rounded-full bg-[#1A1D28] text-[#9399AD] hover:text-white transition-colors"
              >
                <ArrowsClockwise size={12} />
              </button>
              {BACKDROPS.map((b) => (
                <button
                  key={b.id}
                  type="button"
                  onClick={() => setPreviewBackdrop(b.id)}
                  className={`px-2 py-0.5 rounded-full text-[10px] font-bold transition-all ${
                    previewBackdrop === b.id
                      ? 'bg-[#FF6B2C] text-[#070709]'
                      : 'bg-[#1A1D28] text-[#8E92A4] hover:text-white'
                  }`}
                >
                  {b.label}
                </button>
              ))}
            </div>
          </div>

          <div
            className={`relative rounded-xl overflow-hidden border border-white/[0.08] p-3 h-[220px] flex flex-col ${
              isTop ? 'justify-start' : 'justify-end'
            } ${isRight ? 'items-end' : 'items-start'}`}
            style={activeBackdrop}
          >
            <div
              className="w-full space-y-2 transition-all duration-300 ease-spring"
              style={{
                maxWidth: `${Math.min(100, Math.round((settings.chatWidth / 420) * 100))}%`,
                opacity: settings.opacity / 100,
                transform: `scale(${Math.min(1, Math.max(0.6, settings.scale * 0.86))})`,
                transformOrigin: `${isTop ? 'top' : 'bottom'} ${isRight ? 'right' : 'left'}`,
              }}
            >
              {previewList.map((m) => (
                <ChatMessageCard
                  key={`${m.id}-${settings.chatAlign}-${replayNonce}`}
                  msg={m}
                  settings={settings}
                />
              ))}
            </div>
          </div>

          <div className="grid grid-cols-4 gap-1.5">
            <button
              type="button"
              onClick={() => injectSample('chat', 'kick')}
              className="py-1.5 rounded-lg bg-[#181B25] hover:bg-[#222636] text-[10px] font-bold text-[#D5D8E3] transition-colors"
            >
              {copy.testChat}
            </button>
            <button
              type="button"
              onClick={() => injectSample('gift', 'tiktok')}
              className="py-1.5 rounded-lg bg-[#FE2C55]/15 hover:bg-[#FE2C55]/25 text-[10px] font-bold text-[#FF7B95] transition-colors"
            >
              {copy.testGift}
            </button>
            <button
              type="button"
              onClick={() => injectSample('superchat', 'youtube')}
              className="py-1.5 rounded-lg bg-amber-500/15 hover:bg-amber-500/25 text-[10px] font-bold text-amber-300 transition-colors"
            >
              {copy.testSuperchat}
            </button>
            <button
              type="button"
              onClick={() => injectSample('cheers', 'twitch')}
              className="py-1.5 rounded-lg bg-[#9146FF]/15 hover:bg-[#9146FF]/25 text-[10px] font-bold text-[#C79BFF] transition-colors"
            >
              {copy.testCheers}
            </button>
          </div>
        </div>
      </div>

      {/* Quick Overlay Tuner */}
      <div className="rounded-2xl bg-[#10121A] border border-white/[0.06] p-3.5 space-y-2.5">
        <button
          type="button"
          onClick={() => updateSetting('isLocked', !settings.isLocked)}
          className={`w-full flex items-center justify-between px-3.5 py-2.5 rounded-xl text-xs font-bold transition-all duration-300 ease-spring ${
            settings.isLocked
              ? 'bg-[#2EE59D]/15 text-[#2EE59D] border border-[#2EE59D]/30'
              : 'bg-[#FF6B2C]/15 text-[#FFB347] border border-[#FF6B2C]/35'
          }`}
        >
          <span className="flex items-center gap-2">
            {settings.isLocked ? <Lock size={15} weight="bold" /> : <LockOpen size={15} weight="bold" />}
            {settings.isLocked ? copy.lockOverlay : copy.unlockOverlay}
          </span>
          <span className="font-mono text-[10px] opacity-80">Ctrl+Shift+L</span>
        </button>

        <div>
          <div className="flex items-center justify-between mb-1.5">
            <span className="text-[10px] font-bold uppercase tracking-[0.12em] text-[#585E72]">
              {copy.themeLabel}
            </span>
            <span className="font-mono text-[10px] text-[#9399AD] tabular-nums">
              {OVERLAY_THEMES.length} themes
            </span>
          </div>
          <div className="grid grid-cols-3 gap-1.5 max-h-[144px] overflow-y-auto pr-1">
            {OVERLAY_THEMES.map((t) => (
              <button
                key={t.id}
                type="button"
                onClick={() => updateSetting('overlayTheme', t.id)}
                className={`flex items-center gap-1.5 py-1.5 px-2 rounded-lg text-[11px] font-bold transition-all truncate ${
                  settings.overlayTheme === t.id
                    ? 'bg-[#FF6B2C] text-[#070709]'
                    : 'bg-[#171A24] text-[#9399AD] hover:text-white'
                }`}
              >
                <span
                  className="w-2 h-2 rounded-full shrink-0 ring-1 ring-black/20"
                  style={{ background: t.swatch }}
                />
                <span className="truncate">{t.label}</span>
              </button>
            ))}
          </div>
        </div>

        <div>
          <div className="text-[10px] font-bold uppercase tracking-[0.12em] text-[#585E72] mb-1.5">
            {copy.alignLabel}
          </div>
          <div className="grid grid-cols-4 gap-1 bg-[#08090D] p-1 rounded-xl border border-white/[0.05]">
            {(
              [
                ['top-left', 'TL'],
                ['top-right', 'TR'],
                ['bottom-left', 'BL'],
                ['bottom-right', 'BR'],
              ] as [ChatAlign, string][]
            ).map(([val, lbl]) => (
              <button
                key={val}
                type="button"
                onClick={() => updateSetting('chatAlign', val)}
                className={`py-1 rounded-lg text-[10px] font-mono font-bold transition-all ${
                  settings.chatAlign === val
                    ? 'bg-[#1D212E] text-[#FF6B2C]'
                    : 'text-[#8E92A4] hover:text-white'
                }`}
              >
                {lbl}
              </button>
            ))}
          </div>
        </div>

        <StudioSlider
          label={copy.widthLabel}
          value={settings.chatWidth}
          min={260}
          max={720}
          step={10}
          suffix="px"
          onChange={(v) => updateSetting('chatWidth', v)}
        />
        <StudioSlider
          label={copy.opacityLabel}
          value={settings.opacity}
          min={15}
          max={100}
          suffix="%"
          onChange={(v) => updateSetting('opacity', v)}
        />
        <StudioSlider
          label={copy.scaleLabel}
          value={settings.scale}
          min={0.6}
          max={1.8}
          step={0.1}
          suffix="x"
          onChange={(v) => updateSetting('scale', v)}
        />
      </div>

      {/* OBS Quick Card */}
      <div className="rounded-2xl bg-[#10121A] border border-white/[0.06] p-3.5 space-y-2">
        <div className="flex items-center justify-between">
          <span className="text-xs font-bold text-[#F4F4F6]">{copy.obsTitle}</span>
          <button
            type="button"
            onClick={() => updateSetting('obsServerEnabled', !settings.obsServerEnabled)}
            className={`px-2.5 py-0.5 rounded-full text-[10px] font-bold ${
              obsStatus.running
                ? 'bg-[#2EE59D]/15 text-[#2EE59D] border border-[#2EE59D]/30'
                : 'bg-[#1D212E] text-[#8E92A4]'
            }`}
          >
            {obsStatus.running ? `${copy.obsRunning} (${obsStatus.clients})` : copy.obsStopped}
          </button>
        </div>

        <div className="flex items-center gap-2">
          <code className="flex-1 truncate rounded-lg bg-[#08090D] border border-white/[0.06] px-2.5 py-1.5 font-mono text-[11px] text-[#9399AD]">
            {obsStatus.url || `http://127.0.0.1:${settings.obsServerPort}/overlay`}
          </code>
          <button
            type="button"
            onClick={handleCopyObs}
            className="inline-flex items-center gap-1 px-2.5 py-1.5 rounded-lg bg-[#1A1D28] hover:bg-[#252A3A] text-[11px] font-bold text-white transition-colors shrink-0"
          >
            {copiedObs ? <Check size={13} className="text-[#2EE59D]" /> : <Copy size={13} />}
            {copiedObs ? copy.obsCopied : 'Copy'}
          </button>
        </div>
      </div>
    </div>
  );
}
