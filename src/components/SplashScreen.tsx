import { useCallback, useEffect, useRef, useState } from 'react';
import { PulseChatLogo } from './PulseChatLogo';

interface SplashScreenProps {
  ready: boolean;
  onComplete: () => void;
}

const BOOT_PHASES = [
  'Initializing SQLite & Event Bus…',
  'Binding Multi-Platform Connectors…',
  'Calibrating Overlay Engine…',
  'Broadcast Studio Ready',
] as const;

const MIN_DISPLAY_MS = 1850;
const MAX_WAIT_MS = 2600;
const EXIT_DURATION_MS = 380;

export function SplashScreen({ ready, onComplete }: SplashScreenProps) {
  const [minElapsed, setMinElapsed] = useState(false);
  const [forceReady, setForceReady] = useState(false);
  const [exiting, setExiting] = useState(false);
  const [phaseIdx, setPhaseIdx] = useState(0);
  const [progress, setProgress] = useState(14);
  const completedRef = useRef(false);

  const triggerExit = useCallback(() => {
    if (completedRef.current) return;
    completedRef.current = true;
    setProgress(100);
    setPhaseIdx(BOOT_PHASES.length - 1);
    setExiting(true);
    window.setTimeout(onComplete, EXIT_DURATION_MS);
  }, [onComplete]);

  useEffect(() => {
    const p1 = window.setTimeout(() => {
      setPhaseIdx(1);
      setProgress(48);
    }, 420);
    const p2 = window.setTimeout(() => {
      setPhaseIdx(2);
      setProgress(78);
    }, 960);
    const p3 = window.setTimeout(() => {
      setPhaseIdx(3);
      setProgress(100);
    }, 1520);
    const minTimer = window.setTimeout(() => setMinElapsed(true), MIN_DISPLAY_MS);
    const maxTimer = window.setTimeout(() => setForceReady(true), MAX_WAIT_MS);

    return () => {
      window.clearTimeout(p1);
      window.clearTimeout(p2);
      window.clearTimeout(p3);
      window.clearTimeout(minTimer);
      window.clearTimeout(maxTimer);
    };
  }, []);

  useEffect(() => {
    if ((minElapsed && ready) || forceReady) {
      triggerExit();
    }
  }, [minElapsed, ready, forceReady, triggerExit]);

  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.ctrlKey || e.metaKey || e.altKey) return;
      if (e.key === 'Escape' || e.key === 'Enter' || e.key === ' ') {
        e.preventDefault();
        triggerExit();
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [triggerExit]);

  return (
    <div
      data-testid="splash-screen"
      role="dialog"
      aria-label="PulseChat Studio Startup Splash"
      className={`fixed inset-0 z-50 flex flex-col items-center justify-center bg-[#070709] select-none overflow-hidden transition-all duration-[380ms] ease-out ${
        exiting ? 'opacity-0 scale-[1.03] pointer-events-none' : 'opacity-100 scale-100'
      }`}
    >
      {/* Ambient studio spotlight & technical grid */}
      <div
        className="pointer-events-none absolute inset-0"
        style={{
          background:
            'radial-gradient(circle at 50% 42%, rgba(255, 107, 44, 0.16), transparent 46%), radial-gradient(circle at 75% 80%, rgba(37, 244, 238, 0.08), transparent 42%)',
        }}
      />
      <div
        className="pointer-events-none absolute inset-0 opacity-25"
        style={{
          backgroundImage:
            'linear-gradient(to right, rgba(255,255,255,0.03) 1px, transparent 1px), linear-gradient(to bottom, rgba(255,255,255,0.03) 1px, transparent 1px)',
          backgroundSize: '40px 40px',
          maskImage: 'radial-gradient(circle at 50% 48%, black 22%, transparent 72%)',
        }}
      />

      {/* Main splash stage */}
      <div className="relative z-10 flex flex-col items-center px-6 text-center splash-stage-enter">
        {/* Orbital aperture ring + logo mark */}
        <div className="relative flex items-center justify-center">
          <div className="absolute -inset-4 rounded-[38px] border border-[#FF6B2C]/25 splash-ring-pulse" />
          <div className="absolute -inset-8 rounded-full border border-dashed border-white/[0.08] splash-ring-orbit" />
          <div className="relative rounded-[28px] shadow-[0_24px_70px_rgba(0,0,0,0.75),0_0_48px_rgba(255,107,44,0.28)]">
            <PulseChatLogo size={108} animated />
          </div>
        </div>

        {/* Two-tone wordmark */}
        <div className="mt-7 flex items-baseline justify-center gap-2.5 text-3xl sm:text-4xl font-extrabold tracking-tight">
          <span className="text-white">PulseChat</span>
          <span className="bg-gradient-to-r from-[#FF6B2C] to-[#FFB347] bg-clip-text text-transparent">
            Studio
          </span>
        </div>

        <p className="mt-1.5 font-mono text-[11px] uppercase tracking-[0.26em] text-[#8E92A4]">
          RUST BROADCAST ENGINE • v2.0
        </p>

        {/* Author signature badge */}
        <div className="mt-6 inline-flex items-center gap-2.5 px-4 py-2 rounded-full bg-[#10121B]/95 border border-white/10 shadow-[0_10px_32px_rgba(0,0,0,0.6),0_0_24px_rgba(255,107,44,0.12)]">
          <span className="relative flex h-2.5 w-2.5">
            <span className="animate-ping absolute inline-flex h-full w-full rounded-full bg-[#2EE59D] opacity-75" />
            <span className="relative inline-flex rounded-full h-2.5 w-2.5 bg-[#2EE59D]" />
          </span>
          <span className="font-mono text-[10px] uppercase tracking-[0.22em] text-[#8E92A4]">
            Author
          </span>
          <span className="h-3 w-px bg-white/15" />
          <span
            data-testid="splash-author"
            className="font-mono text-sm font-bold tracking-wide bg-gradient-to-r from-white via-[#FFE1CE] to-[#FF6B2C] bg-clip-text text-transparent"
          >
            ahkurdev
          </span>
        </div>

        {/* Telemetry boot bar */}
        <div className="mt-8 w-64 sm:w-72">
          <div className="h-1.5 w-full overflow-hidden rounded-full bg-white/[0.07] border border-white/[0.05]">
            <div
              className="h-full rounded-full bg-gradient-to-r from-[#FF4524] via-[#FF7A2F] to-[#2EE59D] transition-all duration-500 ease-out"
              style={{ width: `${progress}%` }}
            />
          </div>
          <div className="mt-2.5 flex items-center justify-between text-[11px]">
            <span className="font-mono text-[#9399AD] truncate">{BOOT_PHASES[phaseIdx]}</span>
            <span className="font-mono font-bold text-[#FFB347] tabular-nums">{progress}%</span>
          </div>
        </div>

        <button
          type="button"
          onClick={triggerExit}
          className="mt-6 px-3.5 py-1.5 rounded-full text-[11px] font-semibold text-[#8E92A4] hover:text-white bg-white/[0.03] hover:bg-white/[0.08] border border-white/[0.06] transition-colors"
        >
          Skip Intro
        </button>
      </div>
    </div>
  );
}
