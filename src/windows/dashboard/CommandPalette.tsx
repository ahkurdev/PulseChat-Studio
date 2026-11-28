import { useEffect, useMemo, useState } from 'react';
import { MagnifyingGlass } from '@phosphor-icons/react';
import { useStudioStore } from '@/store/studioStore';
import { OVERLAY_THEMES } from '@/types/chat';

interface CommandItem {
  id: string;
  label: string;
  hint: string;
  run: () => void;
}

export function CommandPalette() {
  const open = useStudioStore((s) => s.commandPaletteOpen);
  const setOpen = useStudioStore((s) => s.setCommandPaletteOpen);
  const settings = useStudioStore((s) => s.settings);
  const updateSetting = useStudioStore((s) => s.updateSetting);
  const setActiveView = useStudioStore((s) => s.setActiveView);
  const clearMessages = useStudioStore((s) => s.clearMessages);

  const [query, setQuery] = useState('');

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'k') {
        e.preventDefault();
        setOpen(!open);
      } else if (e.key === 'Escape' && open) {
        setOpen(false);
      }
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [open, setOpen]);

  const commands: CommandItem[] = useMemo(() => {
    return [
      {
        id: 'lock',
        label: settings.isLocked ? 'Unlock Overlay Position' : 'Lock Overlay (Click-Through)',
        hint: 'Ctrl+Shift+L',
        run: () => updateSetting('isLocked', !settings.isLocked),
      },
      {
        id: 'stream',
        label: settings.streamMode ? 'Show Overlay (Exit Stream Mode)' : 'Hide Overlay (Stream Mode)',
        hint: 'F9',
        run: () => updateSetting('streamMode', !settings.streamMode),
      },
      {
        id: 'obs',
        label: settings.obsServerEnabled ? 'Stop OBS Browser Server' : 'Start OBS Browser Server',
        hint: `:${settings.obsServerPort}`,
        run: () => updateSetting('obsServerEnabled', !settings.obsServerEnabled),
      },
      {
        id: 'clear',
        label: 'Clear Chat Feed & Overlay',
        hint: 'Ctrl+Shift+C',
        run: () => clearMessages(),
      },
      { id: 'nav-cmd', label: 'Go to Command Deck', hint: 'View', run: () => setActiveView('command') },
      { id: 'nav-rules', label: 'Go to Visual Rule Builder', hint: 'View', run: () => setActiveView('rules') },
      { id: 'nav-stats', label: 'Go to SQLite Analytics', hint: 'View', run: () => setActiveView('stats') },
      { id: 'nav-set', label: 'Go to Settings', hint: 'View', run: () => setActiveView('settings') },
      ...OVERLAY_THEMES.map((t) => ({
        id: `theme-${t.id}`,
        label: `Switch Overlay Theme: ${t.label} (${t.id})`,
        hint: 'Theme',
        run: () => updateSetting('overlayTheme', t.id),
      })),
    ];
  }, [settings, updateSetting, setActiveView, clearMessages]);

  if (!open) return null;

  const filtered = commands.filter((c) =>
    c.label.toLowerCase().includes(query.trim().toLowerCase()),
  );

  return (
    <div
      className="fixed inset-0 z-50 bg-black/70 backdrop-blur-md flex items-start justify-center pt-24 px-4"
      onClick={() => setOpen(false)}
    >
      <div
        className="w-full max-w-lg bezel-outer"
        onClick={(e) => e.stopPropagation()}
      >
        <div className="bezel-inner overflow-hidden">
          <div className="flex items-center gap-2.5 px-4 py-3 border-b border-white/[0.07]">
            <MagnifyingGlass size={16} className="text-[#FF6B2C]" />
            <input
              autoFocus
              type="text"
              value={query}
              onChange={(e) => setQuery(e.target.value)}
              placeholder="Type a command, theme, or view…"
              className="flex-1 bg-transparent text-sm text-white placeholder-[#585E72] focus:outline-none"
            />
            <span className="font-mono text-[10px] px-2 py-0.5 rounded bg-[#1D212E] text-[#8E92A4]">
              ESC
            </span>
          </div>
          <div className="max-h-80 overflow-y-auto p-2 space-y-1">
            {filtered.map((cmd) => (
              <button
                key={cmd.id}
                type="button"
                onClick={() => {
                  cmd.run();
                  setOpen(false);
                  setQuery('');
                }}
                className="w-full flex items-center justify-between px-3 py-2.5 rounded-xl text-left text-xs font-semibold text-[#E4E7F0] hover:bg-[#FF6B2C]/15 hover:text-white transition-colors"
              >
                <span>{cmd.label}</span>
                <span className="font-mono text-[10px] text-[#8E92A4]">{cmd.hint}</span>
              </button>
            ))}
            {filtered.length === 0 && (
              <div className="py-8 text-center text-xs text-[#585E72]">No matching commands</div>
            )}
          </div>
        </div>
      </div>
    </div>
  );
}
