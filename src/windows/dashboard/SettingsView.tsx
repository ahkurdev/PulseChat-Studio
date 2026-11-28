import { useState } from 'react';
import {
  GearSix,
  GridFour,
  Sparkle,
  Funnel,
  SpeakerHigh,
  Keyboard,
  MagnifyingGlass,
  DownloadSimple,
  UploadSimple,
} from '@phosphor-icons/react';
import { useStudioStore } from '@/store/studioStore';
import { getCopy } from '@/i18n/translations';
import {
  clearTts,
  saveYoutubeApiKey,
  skipTts,
  speakTtsText,
  triggerTestSound,
} from '@/services/tauriBridge';
import { StudioSlider, StudioToggle } from '@/components/StudioControls';
import { PulseChatLogo } from '@/components/PulseChatLogo';
import { AppSettings } from '@/types/chat';

type Category = 'general' | 'overlay' | 'appearance' | 'filters' | 'audio' | 'hotkeys';

export function SettingsView() {
  const settings = useStudioStore((s) => s.settings);
  const hasYoutubeApiKey = useStudioStore((s) => s.hasYoutubeApiKey);
  const voices = useStudioStore((s) => s.voices);
  const ttsStatus = useStudioStore((s) => s.ttsStatus);
  const updateSetting = useStudioStore((s) => s.updateSetting);
  const replaceSettings = useStudioStore((s) => s.replaceSettings);
  const copy = getCopy(settings.language);

  const [category, setCategory] = useState<Category>('general');
  const [search, setSearch] = useState('');
  const [ytKeyDraft, setYtKeyDraft] = useState('');
  const [ytSavedBanner, setYtSavedBanner] = useState(hasYoutubeApiKey);

  const cats: { id: Category; label: string; icon: JSX.Element }[] = [
    { id: 'general', label: copy.settingsCategories.general, icon: <GearSix size={15} /> },
    { id: 'overlay', label: copy.settingsCategories.overlay, icon: <GridFour size={15} /> },
    { id: 'appearance', label: copy.settingsCategories.appearance, icon: <Sparkle size={15} /> },
    { id: 'filters', label: copy.settingsCategories.filters, icon: <Funnel size={15} /> },
    { id: 'audio', label: copy.settingsCategories.audio, icon: <SpeakerHigh size={15} /> },
    { id: 'hotkeys', label: copy.settingsCategories.hotkeys, icon: <Keyboard size={15} /> },
  ];

  const handleExportJson = () => {
    const blob = new Blob([JSON.stringify(settings, null, 2)], { type: 'application/json' });
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = 'pulsechat-studio-settings.json';
    a.click();
    URL.revokeObjectURL(url);
  };

  const handleImportJson = () => {
    const input = document.createElement('input');
    input.type = 'file';
    input.accept = '.json';
    input.onchange = async () => {
      try {
        const text = (await input.files?.[0]?.text()) || '{}';
        const parsed = JSON.parse(text) as Partial<AppSettings>;
        const merged: AppSettings = { ...settings, ...parsed };
        await replaceSettings(merged);
      } catch {
        alert('Invalid settings JSON file');
      }
    };
    input.click();
  };

  const handleSaveYtKey = async () => {
    const ok = await saveYoutubeApiKey(ytKeyDraft);
    setYtSavedBanner(ok);
    setYtKeyDraft('');
  };

  const matchesSearch = (text: string) =>
    !search.trim() || text.toLowerCase().includes(search.trim().toLowerCase());

  return (
    <div className="max-w-5xl mx-auto grid grid-cols-1 md:grid-cols-[230px_1fr] gap-4">
      {/* Category Rail */}
      <div className="bezel-outer h-fit">
        <div className="bezel-inner p-3 space-y-1">
          {cats.map((c) => (
            <button
              key={c.id}
              type="button"
              onClick={() => setCategory(c.id)}
              className={`w-full flex items-center gap-2.5 px-3 py-2.5 rounded-xl text-xs font-bold transition-all ${
                category === c.id
                  ? 'bg-[#FF6B2C] text-[#070709] shadow'
                  : 'text-[#9399AD] hover:text-white hover:bg-white/[0.04]'
              }`}
            >
              {c.icon}
              {c.label}
            </button>
          ))}
          <div className="pt-3 mt-3 border-t border-white/[0.06] grid grid-cols-2 gap-1.5">
            <button
              type="button"
              onClick={handleExportJson}
              className="flex items-center justify-center gap-1 py-2 rounded-xl bg-[#090A0F] border border-white/10 text-[11px] font-bold text-[#D5D8E3] hover:text-white"
            >
              <DownloadSimple size={13} />
              Export
            </button>
            <button
              type="button"
              onClick={handleImportJson}
              className="flex items-center justify-center gap-1 py-2 rounded-xl bg-[#090A0F] border border-white/10 text-[11px] font-bold text-[#D5D8E3] hover:text-white"
            >
              <UploadSimple size={13} />
              Import
            </button>
          </div>
          <div className="pt-3 mt-3 border-t border-white/[0.06] flex items-center gap-2.5 px-1">
            <PulseChatLogo size={28} className="shrink-0" />
            <div className="min-w-0">
              <p className="text-[11px] font-bold text-white truncate">PulseChat Studio</p>
              <p className="font-mono text-[10px] text-[#8E92A4] truncate">
                v2.0.0 • by <span className="text-[#FFB347] font-semibold">ahkurdev</span>
              </p>
            </div>
          </div>
        </div>
      </div>

      {/* Category Panel */}
      <div className="bezel-outer">
        <div className="bezel-inner p-5 space-y-4">
          <div className="flex flex-wrap items-center justify-between gap-3 pb-3 border-b border-white/[0.06]">
            <h2 className="text-base font-bold text-white">
              {cats.find((c) => c.id === category)?.label}
            </h2>
            <div className="relative">
              <MagnifyingGlass
                size={13}
                className="absolute left-3 top-1/2 -translate-y-1/2 text-[#585E72]"
              />
              <input
                type="text"
                value={search}
                onChange={(e) => setSearch(e.target.value)}
                placeholder="Search setting…"
                className="w-52 pl-8 pr-3 py-1.5 rounded-full bg-[#090A0F] border border-white/[0.07] text-xs text-white placeholder-[#585E72] focus:outline-none focus:border-[#FF6B2C]"
              />
            </div>
          </div>

          {category === 'general' && (
            <div className="space-y-3 divide-y divide-white/[0.05]">
              {matchesSearch('Language Bahasa') && (
                <div className="flex items-center justify-between py-2">
                  <span className="text-[13px] font-semibold text-[#F4F4F6]">Language / Bahasa</span>
                  <select
                    value={settings.language}
                    onChange={(e) => updateSetting('language', e.target.value)}
                    className="rounded-xl bg-[#090A0F] border border-white/10 px-3 py-1.5 text-xs text-white"
                  >
                    <option value="id">Bahasa Indonesia</option>
                    <option value="en">English</option>
                  </select>
                </div>
              )}

              {matchesSearch('YouTube Mode API Key') && (
                <div className="pt-3 space-y-2.5">
                  <div className="flex items-center justify-between">
                    <span className="text-[13px] font-semibold text-[#F4F4F6]">YouTube Mode</span>
                    <select
                      value={settings.youtubeMode}
                      onChange={(e) =>
                        updateSetting('youtubeMode', e.target.value as 'scrape' | 'apikey')
                      }
                      className="rounded-xl bg-[#090A0F] border border-white/10 px-3 py-1.5 text-xs text-white"
                    >
                      <option value="scrape">InnerTube Scrape (No Key)</option>
                      <option value="apikey">YouTube Data API v3</option>
                    </select>
                  </div>
                  <div className="flex items-center gap-2">
                    <input
                      type="password"
                      value={ytKeyDraft}
                      onChange={(e) => setYtKeyDraft(e.target.value)}
                      placeholder={
                        ytSavedBanner
                          ? 'Saved securely in Windows Credential Manager'
                          : 'Paste AIzaSy... API key'
                      }
                      className="flex-1 rounded-xl bg-[#090A0F] border border-white/10 px-3 py-2 text-xs text-white font-mono"
                    />
                    <button
                      type="button"
                      onClick={handleSaveYtKey}
                      className="px-3.5 py-2 rounded-xl bg-[#FF6B2C] text-[#070709] text-xs font-bold"
                    >
                      Save Key
                    </button>
                  </div>
                </div>
              )}

              {matchesSearch('OBS Server Port LAN Token') && (
                <div className="pt-3 space-y-2">
                  <StudioToggle
                    checked={settings.obsServerEnabled}
                    onChange={(v) => updateSetting('obsServerEnabled', v)}
                    label="OBS Browser Source Server"
                    description="Live Axum HTTP/WebSocket server serving the shared overlay bundle"
                  />
                  <div className="grid grid-cols-1 sm:grid-cols-2 gap-3 pt-1">
                    <div>
                      <label className="block text-xs text-[#9399AD] mb-1">Port (1024–65535)</label>
                      <input
                        type="number"
                        min={1024}
                        max={65535}
                        value={settings.obsServerPort}
                        onChange={(e) => {
                          const v = parseInt(e.target.value, 10);
                          if (!Number.isNaN(v)) updateSetting('obsServerPort', v);
                        }}
                        className="w-full rounded-xl bg-[#090A0F] border border-white/10 px-3 py-2 text-xs text-white font-mono"
                      />
                    </div>
                    <div>
                      <label className="block text-xs text-[#9399AD] mb-1">
                        Optional Auth Token
                      </label>
                      <input
                        type="password"
                        value={settings.obsAuthToken}
                        placeholder="Blank = localhost open"
                        onChange={(e) => updateSetting('obsAuthToken', e.target.value)}
                        className="w-full rounded-xl bg-[#090A0F] border border-white/10 px-3 py-2 text-xs text-white font-mono"
                      />
                    </div>
                  </div>
                  <StudioToggle
                    checked={settings.obsAllowLan}
                    onChange={(v) => updateSetting('obsAllowLan', v)}
                    label="Allow LAN Access (0.0.0.0)"
                    description="Enable only for dual-PC streaming; defaults safely to 127.0.0.1"
                  />
                </div>
              )}
            </div>
          )}

          {category === 'overlay' && (
            <div className="space-y-1 divide-y divide-white/[0.05]">
              <StudioToggle
                checked={settings.isLocked}
                onChange={(v) => updateSetting('isLocked', v)}
                label="Lock Position (Click-Through)"
              />
              <StudioToggle
                checked={settings.streamMode}
                onChange={(v) => updateSetting('streamMode', v)}
                label="Stream Mode (Hide Overlay)"
              />
              <StudioSlider
                label="Max Visible Chats"
                value={settings.maxChats}
                min={1}
                max={20}
                onChange={(v) => updateSetting('maxChats', v)}
              />
              <StudioSlider
                label="Fade Hold Duration"
                value={settings.chatFadeDuration}
                min={3}
                max={120}
                suffix="s"
                onChange={(v) => updateSetting('chatFadeDuration', v)}
              />
              <StudioSlider
                label="Chat Feed Width"
                value={settings.chatWidth}
                min={240}
                max={800}
                step={10}
                suffix="px"
                onChange={(v) => updateSetting('chatWidth', v)}
              />
              <StudioSlider
                label="Global Opacity"
                value={settings.opacity}
                min={10}
                max={100}
                suffix="%"
                onChange={(v) => updateSetting('opacity', v)}
              />
              <StudioSlider
                label="Global Scale"
                value={settings.scale}
                min={0.5}
                max={2.0}
                step={0.1}
                suffix="x"
                onChange={(v) => updateSetting('scale', v)}
              />
            </div>
          )}

          {category === 'appearance' && (
            <div className="space-y-1 divide-y divide-white/[0.05]">
              <StudioSlider
                label="Card Background Opacity"
                value={settings.messageBgOpacity}
                min={5}
                max={100}
                suffix="%"
                onChange={(v) => updateSetting('messageBgOpacity', v)}
              />
              <StudioSlider
                label="Backdrop Blur"
                value={settings.messageBlur}
                min={0}
                max={24}
                suffix="px"
                onChange={(v) => updateSetting('messageBlur', v)}
              />
              <StudioSlider
                label="Corner Radius"
                value={settings.messageRounding}
                min={0}
                max={24}
                suffix="px"
                onChange={(v) => updateSetting('messageRounding', v)}
              />
              <StudioSlider
                label="Font Size"
                value={settings.fontSize}
                min={10}
                max={24}
                step={0.5}
                suffix="px"
                onChange={(v) => updateSetting('fontSize', v)}
              />
              <StudioToggle
                checked={settings.showAvatar}
                onChange={(v) => updateSetting('showAvatar', v)}
                label="Show User Avatars"
              />
              <StudioToggle
                checked={settings.showPlatformIcon}
                onChange={(v) => updateSetting('showPlatformIcon', v)}
                label="Show Platform Icon"
              />
              <StudioToggle
                checked={settings.showPlatformTag}
                onChange={(v) => updateSetting('showPlatformTag', v)}
                label="Show Platform Tag"
              />
              <StudioToggle
                checked={settings.reduceMotion}
                onChange={(v) => updateSetting('reduceMotion', v)}
                label="Reduce Motion (Disable Slide Animations)"
              />
            </div>
          )}

          {category === 'filters' && (
            <div className="space-y-2 divide-y divide-white/[0.05]">
              <StudioToggle
                checked={settings.duplicateFilter}
                onChange={(v) => updateSetting('duplicateFilter', v)}
                label="Ring-Buffer Duplicate Filter"
                description="Catches repeated messages per user inside the time window"
              />
              <StudioSlider
                label="Duplicate Window"
                value={settings.duplicateFilterWindow}
                min={1}
                max={30}
                suffix="s"
                onChange={(v) => updateSetting('duplicateFilterWindow', v)}
              />
              <StudioToggle
                checked={settings.floodProtection}
                onChange={(v) => updateSetting('floodProtection', v)}
                label="Flood Protection"
              />
              <StudioSlider
                label="Max Messages / Second per User"
                value={settings.floodMaxPerSecond}
                min={1}
                max={30}
                onChange={(v) => updateSetting('floodMaxPerSecond', v)}
              />
              <StudioToggle
                checked={settings.floodExemptPaidEvents}
                onChange={(v) => updateSetting('floodExemptPaidEvents', v)}
                label="Exempt Superchat / Gifts / Cheers from Flood Filter"
              />
              <StudioToggle
                checked={settings.hideLinks}
                onChange={(v) => updateSetting('hideLinks', v)}
                label="Hide URLs & Domains"
              />
              <StudioToggle
                checked={settings.hideAllCaps}
                onChange={(v) => updateSetting('hideAllCaps', v)}
                label="Hide ALL CAPS Spam"
              />
              <StudioToggle
                checked={settings.hideBots}
                onChange={(v) => updateSetting('hideBots', v)}
                label="Hide Common Chat Bots"
              />
              <div className="pt-3">
                <label className="block text-xs font-semibold text-[#F4F4F6] mb-1.5">
                  Blacklist Words (comma-separated)
                </label>
                <input
                  type="text"
                  value={settings.blacklistWords}
                  placeholder="spamword1, spamword2"
                  onChange={(e) => updateSetting('blacklistWords', e.target.value)}
                  className="w-full rounded-xl bg-[#090A0F] border border-white/10 px-3 py-2 text-xs text-white font-mono"
                />
              </div>
            </div>
          )}

          {category === 'audio' && (
            <div className="space-y-3 divide-y divide-white/[0.05]">
              <div>
                <StudioToggle
                  checked={settings.soundEnabled}
                  onChange={(v) => updateSetting('soundEnabled', v)}
                  label="Enable Notification Chimes (Native Rust Audio)"
                />
                <StudioSlider
                  label="SFX Volume"
                  value={settings.soundVolume}
                  min={0}
                  max={100}
                  suffix="%"
                  onChange={(v) => updateSetting('soundVolume', v)}
                />
                <div className="flex items-center gap-2 pt-1">
                  <button
                    type="button"
                    onClick={() => triggerTestSound('superchat')}
                    className="px-3 py-1.5 rounded-full bg-[#1D212E] hover:bg-[#282D3E] text-xs font-bold text-white"
                  >
                    Test Superchat Chime
                  </button>
                  <button
                    type="button"
                    onClick={() => triggerTestSound('gift')}
                    className="px-3 py-1.5 rounded-full bg-[#1D212E] hover:bg-[#282D3E] text-xs font-bold text-white"
                  >
                    Test Gift Chime
                  </button>
                </div>
              </div>

              <div className="pt-3 space-y-2">
                <StudioToggle
                  checked={settings.ttsEnabled}
                  onChange={(v) => updateSetting('ttsEnabled', v)}
                  label="Enable Priority TTS Queue"
                  description={`Queue status: ${ttsStatus.speaking ? 'Speaking' : 'Idle'} (${ttsStatus.pending} waiting)`}
                />
                <StudioToggle
                  checked={settings.ttsReadEvents}
                  onChange={(v) => updateSetting('ttsReadEvents', v)}
                  label="Read Paid Events (Superchat / Gift / Cheers)"
                />
                <StudioToggle
                  checked={settings.ttsReadChat}
                  onChange={(v) => updateSetting('ttsReadChat', v)}
                  label="Read Normal Chat Messages"
                />
                <div className="flex items-center justify-between py-1">
                  <span className="text-xs font-medium text-[#9399AD]">System Voice</span>
                  <select
                    value={settings.ttsVoice}
                    onChange={(e) => updateSetting('ttsVoice', e.target.value)}
                    className="max-w-[260px] rounded-xl bg-[#090A0F] border border-white/10 px-3 py-1.5 text-xs text-white"
                  >
                    <option value="">System Default</option>
                    {voices.map((v) => (
                      <option key={v} value={v}>
                        {v}
                      </option>
                    ))}
                  </select>
                </div>
                <StudioSlider
                  label="TTS Volume"
                  value={settings.ttsVolume}
                  min={0}
                  max={100}
                  suffix="%"
                  onChange={(v) => updateSetting('ttsVolume', v)}
                />
                <StudioSlider
                  label="TTS Rate"
                  value={settings.ttsRate}
                  min={0.5}
                  max={2.0}
                  step={0.1}
                  suffix="x"
                  onChange={(v) => updateSetting('ttsRate', v)}
                />
                <div className="flex items-center gap-2 pt-1">
                  <button
                    type="button"
                    onClick={() => speakTtsText('PulseChat Studio audio test ready', true)}
                    className="px-3 py-1.5 rounded-full bg-[#FF6B2C] text-[#070709] text-xs font-bold"
                  >
                    Test TTS
                  </button>
                  <button
                    type="button"
                    onClick={() => skipTts()}
                    className="px-3 py-1.5 rounded-full bg-[#1D212E] text-xs font-bold text-white"
                  >
                    {copy.ttsSkip}
                  </button>
                  <button
                    type="button"
                    onClick={() => clearTts()}
                    className="px-3 py-1.5 rounded-full bg-[#1D212E] text-xs font-bold text-white"
                  >
                    {copy.ttsClear}
                  </button>
                </div>
              </div>
            </div>
          )}

          {category === 'hotkeys' && (
            <div className="space-y-3">
              {[
                ['hotkeyStreamMode', 'Toggle Stream Mode (Hide/Show Overlay)'] as const,
                ['hotkeyLockOverlay', 'Toggle Lock / Click-Through Overlay'] as const,
                ['hotkeyClearChat', 'Clear Chat & Overlay'] as const,
              ].map(([key, label]) => (
                <div
                  key={key}
                  className="flex flex-col sm:flex-row sm:items-center justify-between gap-2 py-2 border-b border-white/[0.05]"
                >
                  <span className="text-xs font-semibold text-[#F4F4F6]">{label}</span>
                  <input
                    type="text"
                    value={settings[key]}
                    onChange={(e) => updateSetting(key, e.target.value)}
                    className="w-56 rounded-xl bg-[#090A0F] border border-white/10 px-3 py-1.5 text-xs text-white font-mono"
                  />
                </div>
              ))}
            </div>
          )}
        </div>
      </div>
    </div>
  );
}
