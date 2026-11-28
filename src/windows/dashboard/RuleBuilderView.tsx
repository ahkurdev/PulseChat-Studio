import { Plus, Trash, Sparkle } from '@phosphor-icons/react';
import { useStudioStore } from '@/store/studioStore';
import { getCopy } from '@/i18n/translations';
import { AutomationRule, EventType, Platform } from '@/types/chat';
import { StudioToggle } from '@/components/StudioControls';

export function RuleBuilderView() {
  const settings = useStudioStore((s) => s.settings);
  const updateSetting = useStudioStore((s) => s.updateSetting);
  const copy = getCopy(settings.language);

  const addRule = () => {
    const newRule: AutomationRule = {
      id: `rule-${Date.now()}`,
      name: `Rule #${settings.rules.length + 1}`,
      enabled: true,
      platform: null,
      eventType: 'superchat',
      keywordRegex: '',
      minAmount: null,
      requireModOrSub: false,
      highlightColor: '#FFB347',
      pinSeconds: 15,
      playSound: true,
      speakTts: false,
    };
    updateSetting('rules', [...settings.rules, newRule]);
  };

  const patchRule = (id: string, patch: Partial<AutomationRule>) => {
    updateSetting(
      'rules',
      settings.rules.map((r) => (r.id === id ? { ...r, ...patch } : r)),
    );
  };

  const removeRule = (id: string) => {
    updateSetting(
      'rules',
      settings.rules.filter((r) => r.id !== id),
    );
  };

  return (
    <div className="space-y-4 max-w-4xl mx-auto">
      <div className="flex items-center justify-between gap-3">
        <div>
          <h2 className="text-lg font-bold text-white tracking-tight">{copy.rulesTitle}</h2>
          <p className="text-xs text-[#8E92A4] mt-0.5">
            Otomatis sorot kartu, pin ke overlay, bunyikan chime, atau bacakan TTS saat kondisi terpenuhi.
          </p>
        </div>
        <button
          type="button"
          onClick={addRule}
          className="inline-flex items-center gap-1.5 px-4 py-2 rounded-full bg-[#FF6B2C] text-[#070709] text-xs font-extrabold shadow-[0_0_20px_rgba(255,107,44,0.35)] hover:brightness-110 transition-all"
        >
          <Plus size={14} weight="bold" />
          {copy.addRule}
        </button>
      </div>

      {settings.rules.length === 0 ? (
        <div className="bezel-outer">
          <div className="bezel-inner p-10 text-center">
            <Sparkle size={28} className="text-[#FF6B2C] mx-auto mb-3" />
            <p className="text-xs text-[#9399AD] max-w-md mx-auto leading-relaxed">{copy.noRules}</p>
          </div>
        </div>
      ) : (
        <div className="space-y-3">
          {settings.rules.map((rule) => (
            <div key={rule.id} className="bezel-outer">
              <div className="bezel-inner p-4 space-y-3">
                <div className="flex items-center justify-between gap-3">
                  <input
                    type="text"
                    value={rule.name}
                    onChange={(e) => patchRule(rule.id, { name: e.target.value })}
                    className="bg-transparent text-sm font-bold text-white border-b border-transparent focus:border-[#FF6B2C] focus:outline-none"
                  />
                  <div className="flex items-center gap-3">
                    <StudioToggle
                      checked={rule.enabled}
                      onChange={(enabled) => patchRule(rule.id, { enabled })}
                      label=""
                    />
                    <button
                      type="button"
                      onClick={() => removeRule(rule.id)}
                      className="p-2 rounded-xl bg-rose-500/10 text-rose-300 hover:bg-rose-500/20 transition-colors"
                    >
                      <Trash size={14} />
                    </button>
                  </div>
                </div>

                {/* IF section */}
                <div className="grid grid-cols-1 md:grid-cols-4 gap-2.5 bg-[#090A0F] p-3 rounded-xl border border-white/[0.05]">
                  <div>
                    <label className="block text-[10px] font-bold uppercase tracking-wider text-[#585E72] mb-1">
                      IF Platform
                    </label>
                    <select
                      value={rule.platform ?? ''}
                      onChange={(e) =>
                        patchRule(rule.id, {
                          platform: (e.target.value || null) as Platform | null,
                        })
                      }
                      className="w-full rounded-lg bg-[#141722] border border-white/10 px-2.5 py-1.5 text-xs text-white"
                    >
                      <option value="">Any Platform</option>
                      <option value="twitch">Twitch</option>
                      <option value="youtube">YouTube</option>
                      <option value="tiktok">TikTok</option>
                      <option value="kick">Kick</option>
                    </select>
                  </div>

                  <div>
                    <label className="block text-[10px] font-bold uppercase tracking-wider text-[#585E72] mb-1">
                      IF Event
                    </label>
                    <select
                      value={rule.eventType ?? ''}
                      onChange={(e) =>
                        patchRule(rule.id, {
                          eventType: (e.target.value || null) as EventType | null,
                        })
                      }
                      className="w-full rounded-lg bg-[#141722] border border-white/10 px-2.5 py-1.5 text-xs text-white"
                    >
                      <option value="">Any Event</option>
                      <option value="chat">Chat</option>
                      <option value="superchat">Superchat</option>
                      <option value="gift">Gift</option>
                      <option value="cheers">Cheers</option>
                      <option value="subscription">Subscription</option>
                    </select>
                  </div>

                  <div>
                    <label className="block text-[10px] font-bold uppercase tracking-wider text-[#585E72] mb-1">
                      Min Amount / Bits
                    </label>
                    <input
                      type="number"
                      min={0}
                      placeholder="Optional"
                      value={rule.minAmount ?? ''}
                      onChange={(e) =>
                        patchRule(rule.id, {
                          minAmount: e.target.value ? parseFloat(e.target.value) : null,
                        })
                      }
                      className="w-full rounded-lg bg-[#141722] border border-white/10 px-2.5 py-1.5 text-xs text-white font-mono"
                    />
                  </div>

                  <div>
                    <label className="block text-[10px] font-bold uppercase tracking-wider text-[#585E72] mb-1">
                      Keyword / Regex
                    </label>
                    <input
                      type="text"
                      placeholder="e.g. !question|gg"
                      value={rule.keywordRegex ?? ''}
                      onChange={(e) => patchRule(rule.id, { keywordRegex: e.target.value })}
                      className="w-full rounded-lg bg-[#141722] border border-white/10 px-2.5 py-1.5 text-xs text-white font-mono"
                    />
                  </div>
                </div>

                {/* THEN section */}
                <div className="flex flex-wrap items-center gap-4 px-1 pt-1 text-xs">
                  <label className="flex items-center gap-2 text-[#9399AD]">
                    <span>Highlight:</span>
                    <input
                      type="color"
                      value={rule.highlightColor || '#FFB347'}
                      onChange={(e) => patchRule(rule.id, { highlightColor: e.target.value })}
                      className="w-7 h-6 rounded bg-transparent border-0 cursor-pointer"
                    />
                  </label>
                  <label className="flex items-center gap-2 text-[#9399AD]">
                    <span>Pin (s):</span>
                    <input
                      type="number"
                      min={0}
                      max={120}
                      value={rule.pinSeconds ?? 0}
                      onChange={(e) => {
                        const v = parseInt(e.target.value, 10);
                        patchRule(rule.id, { pinSeconds: Number.isNaN(v) || v <= 0 ? null : v });
                      }}
                      className="w-16 rounded-lg bg-[#090A0F] border border-white/10 px-2 py-1 text-xs text-white font-mono"
                    />
                  </label>
                  <label className="inline-flex items-center gap-1.5 cursor-pointer text-[#E4E7F0]">
                    <input
                      type="checkbox"
                      checked={rule.playSound}
                      onChange={(e) => patchRule(rule.id, { playSound: e.target.checked })}
                      className="accent-[#FF6B2C]"
                    />
                    Play SFX
                  </label>
                  <label className="inline-flex items-center gap-1.5 cursor-pointer text-[#E4E7F0]">
                    <input
                      type="checkbox"
                      checked={rule.speakTts}
                      onChange={(e) => patchRule(rule.id, { speakTts: e.target.checked })}
                      className="accent-[#FF6B2C]"
                    />
                    Speak TTS
                  </label>
                </div>
              </div>
            </div>
          ))}
        </div>
      )}
    </div>
  );
}
