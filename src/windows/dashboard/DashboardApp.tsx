import { useEffect, useState } from 'react';
import {
  Broadcast,
  ChartBar,
  Command,
  Eye,
  EyeSlash,
  GearSix,
  Lock,
  LockOpen,
  SlidersHorizontal,
} from '@phosphor-icons/react';
import { DashboardView, useStudioStore } from '@/store/studioStore';
import { getCopy } from '@/i18n/translations';
import { PlatformDock } from './PlatformDock';
import { VirtualizedChatFeed } from './VirtualizedChatFeed';
import { LivePreviewPanel } from './LivePreviewPanel';
import { RuleBuilderView } from './RuleBuilderView';
import { StatisticsView } from './StatisticsView';
import { SettingsView } from './SettingsView';
import { CommandPalette } from './CommandPalette';
import { PulseChatLogo } from '@/components/PulseChatLogo';
import { SplashScreen } from '@/components/SplashScreen';

export function DashboardApp() {
  const init = useStudioStore((s) => s.init);
  const initialized = useStudioStore((s) => s.initialized);
  const settings = useStudioStore((s) => s.settings);
  const activeView = useStudioStore((s) => s.activeView);
  const setActiveView = useStudioStore((s) => s.setActiveView);
  const updateSetting = useStudioStore((s) => s.updateSetting);
  const setCommandPaletteOpen = useStudioStore((s) => s.setCommandPaletteOpen);

  // Startup author splash screen (shown once when opening the application)
  const [showSplash, setShowSplash] = useState(true);
  // Mobile/compact sub-tab inside Command Deck
  const [compactTab, setCompactTab] = useState<'feed' | 'connect' | 'preview'>('feed');

  useEffect(() => {
    let cancelled = false;
    let unlisten: (() => void) | undefined;
    init().then((fn) => {
      if (cancelled) {
        fn();
      } else {
        unlisten = fn;
      }
    });
    return () => {
      cancelled = true;
      unlisten?.();
    };
  }, [init]);

  const copy = getCopy(settings.language);

  const navItems: { id: DashboardView; label: string; icon: JSX.Element }[] = [
    { id: 'command', label: copy.navCommand, icon: <Broadcast size={18} /> },
    { id: 'rules', label: copy.navRules, icon: <SlidersHorizontal size={18} /> },
    { id: 'stats', label: copy.navStats, icon: <ChartBar size={18} /> },
    { id: 'settings', label: copy.navSettings, icon: <GearSix size={18} /> },
  ];

  return (
    <div className="relative h-screen w-screen overflow-hidden bg-[#070709] text-[#F4F4F6] flex flex-col">
      {/* Subtle fixed ambient studio glow + grain */}
      <div
        className="pointer-events-none fixed inset-0 z-0"
        style={{
          background:
            'radial-gradient(circle at 88% 8%, rgba(255, 107, 44, 0.09), transparent 38%), radial-gradient(circle at 10% 90%, rgba(37, 244, 238, 0.05), transparent 42%)',
        }}
      />
      <div className="studio-grain" />

      {/* Top Studio Telemetry Header */}
      <header className="relative z-10 shrink-0 px-4 py-2.5 border-b border-white/[0.06] bg-[#0B0C11]/90 backdrop-blur-md flex items-center justify-between gap-3">
        <div className="flex items-center gap-3 min-w-0">
          <PulseChatLogo
            size={36}
            className="shrink-0 drop-shadow-[0_0_16px_rgba(255,107,44,0.38)]"
          />
          <div className="min-w-0">
            <div className="flex items-center gap-2">
              <h1 className="text-sm font-extrabold tracking-tight text-white truncate">
                PulseChat Studio
              </h1>
              <span className="hidden sm:inline-block font-mono text-[9px] font-bold uppercase px-1.5 py-0.5 rounded bg-white/[0.06] text-[#9399AD]">
                RUST v2.0
              </span>
              <span className="hidden md:inline-block font-mono text-[9px] font-semibold px-1.5 py-0.5 rounded bg-[#FF6B2C]/10 border border-[#FF6B2C]/25 text-[#FFB347]">
                by ahkurdev
              </span>
            </div>
            <p className="hidden sm:block text-[10px] text-[#8E92A4] truncate">{copy.appTagline}</p>
          </div>
        </div>

        <div className="flex items-center gap-2">
          <button
            type="button"
            onClick={() => updateSetting('isLocked', !settings.isLocked)}
            className={`inline-flex items-center gap-1.5 px-3 py-1.5 rounded-full text-[11px] font-bold transition-all duration-300 ease-spring ${
              settings.isLocked
                ? 'bg-[#2EE59D]/15 text-[#2EE59D] border border-[#2EE59D]/30'
                : 'bg-[#FF6B2C]/15 text-[#FFB347] border border-[#FF6B2C]/35'
            }`}
          >
            {settings.isLocked ? <Lock size={13} /> : <LockOpen size={13} />}
            <span className="hidden md:inline">
              {settings.isLocked ? copy.lockOverlay : copy.unlockOverlay}
            </span>
          </button>

          <button
            type="button"
            onClick={() => updateSetting('streamMode', !settings.streamMode)}
            className={`inline-flex items-center gap-1.5 px-3 py-1.5 rounded-full text-[11px] font-bold transition-all ${
              settings.streamMode
                ? 'bg-rose-500/20 text-rose-300 border border-rose-500/35'
                : 'bg-[#151822] text-[#9399AD] hover:text-white border border-white/[0.06]'
            }`}
          >
            {settings.streamMode ? <EyeSlash size={13} /> : <Eye size={13} />}
            <span className="hidden lg:inline">
              {settings.streamMode ? copy.streamModeOn : copy.streamModeOff}
            </span>
          </button>

          <button
            type="button"
            onClick={() => setCommandPaletteOpen(true)}
            className="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-full bg-[#141722] hover:bg-[#1D2130] border border-white/[0.08] text-[11px] font-semibold text-[#D5D8E3]"
          >
            <Command size={13} className="text-[#FF6B2C]" />
            <span className="hidden sm:inline">{copy.commandPaletteHint}</span>
            <kbd className="font-mono text-[10px] text-[#8E92A4] bg-[#090A0F] px-1.5 py-0.5 rounded">
              Ctrl+K
            </kbd>
          </button>
        </div>
      </header>

      {/* Main Adaptive Workspace */}
      <div className="relative z-10 flex-1 flex min-h-0 overflow-hidden">
        {/* Left Navigation Rail (Desktop / Tablet) */}
        <aside className="hidden sm:flex flex-col items-center gap-2 w-16 py-3 border-r border-white/[0.06] bg-[#0A0B10]">
          {navItems.map((item) => (
            <button
              key={item.id}
              type="button"
              title={item.label}
              onClick={() => setActiveView(item.id)}
              className={`w-11 h-11 rounded-2xl flex items-center justify-center transition-all duration-300 ease-spring ${
                activeView === item.id
                  ? 'bg-[#FF6B2C] text-[#070709] shadow-[0_0_20px_rgba(255,107,44,0.4)]'
                  : 'text-[#8E92A4] hover:text-white hover:bg-white/[0.05]'
              }`}
            >
              {item.icon}
            </button>
          ))}
        </aside>

        {/* Active View Content */}
        <main className="flex-1 min-w-0 min-h-0 flex flex-col overflow-hidden">
          {activeView === 'command' ? (
            <>
              {/* Compact viewport switcher (< 780px) */}
              <div className="md:hidden px-3 pt-2.5 flex gap-1.5 shrink-0">
                {(
                  [
                    ['feed', copy.liveChatFeed],
                    ['connect', copy.platformsTitle],
                    ['preview', copy.livePreview],
                  ] as const
                ).map(([id, label]) => (
                  <button
                    key={id}
                    type="button"
                    onClick={() => setCompactTab(id)}
                    className={`flex-1 py-2 rounded-xl text-[11px] font-bold transition-all ${
                      compactTab === id
                        ? 'bg-[#FF6B2C] text-[#070709]'
                        : 'bg-[#12151F] text-[#9399AD]'
                    }`}
                  >
                    {label}
                  </button>
                ))}
              </div>

              {/* Adaptive 3-Pane (Wide >=1180) / 2-Pane (780-1179) / 1-Pane (<780) */}
              <div className="flex-1 min-h-0 p-3 grid grid-cols-1 md:grid-cols-[310px_1fr] xl:grid-cols-[310px_1fr_340px] gap-3 overflow-hidden">
                <section
                  className={`min-h-0 overflow-y-auto pr-0.5 ${
                    compactTab === 'connect' ? 'block' : 'hidden md:block'
                  }`}
                >
                  <PlatformDock />
                </section>

                <section
                  className={`min-h-0 h-full ${
                    compactTab === 'feed' ? 'block' : 'hidden md:block'
                  }`}
                >
                  <VirtualizedChatFeed />
                </section>

                <section
                  className={`min-h-0 overflow-y-auto pr-0.5 ${
                    compactTab === 'preview' ? 'block' : 'hidden xl:block'
                  }`}
                >
                  <LivePreviewPanel />
                </section>
              </div>
            </>
          ) : (
            <div className="flex-1 overflow-y-auto p-4 sm:p-6">
              {activeView === 'rules' && <RuleBuilderView />}
              {activeView === 'stats' && <StatisticsView />}
              {activeView === 'settings' && <SettingsView />}
            </div>
          )}
        </main>
      </div>

      {/* Mobile Bottom Nav (< 640px) */}
      <nav className="sm:hidden relative z-10 shrink-0 border-t border-white/[0.06] bg-[#0B0C11] px-2 py-1.5 flex items-center justify-around">
        {navItems.map((item) => (
          <button
            key={item.id}
            type="button"
            onClick={() => setActiveView(item.id)}
            className={`flex flex-col items-center gap-0.5 px-3 py-1 rounded-xl text-[10px] font-bold ${
              activeView === item.id ? 'text-[#FF6B2C]' : 'text-[#8E92A4]'
            }`}
          >
            {item.icon}
            <span>{item.label}</span>
          </button>
        ))}
      </nav>

      <CommandPalette />
      {showSplash && (
        <SplashScreen ready={initialized} onComplete={() => setShowSplash(false)} />
      )}
    </div>
  );
}
