import React from 'react';

export function BezelCard({
  children,
  className = '',
  innerClassName = '',
}: {
  children: React.ReactNode;
  className?: string;
  innerClassName?: string;
}) {
  return (
    <div className={`bezel-outer ${className}`}>
      <div className={`bezel-inner ${innerClassName}`}>{children}</div>
    </div>
  );
}

export function StudioToggle({
  checked,
  onChange,
  label,
  description,
}: {
  checked: boolean;
  onChange: (next: boolean) => void;
  label: string;
  description?: string;
}) {
  return (
    <div className="flex items-center justify-between gap-4 py-2.5">
      <div className="min-w-0">
        <div className="text-[13px] font-semibold text-[#F4F4F6]">{label}</div>
        {description && <div className="text-[11px] text-[#8E92A4] mt-0.5 leading-snug">{description}</div>}
      </div>
      <button
        type="button"
        role="switch"
        aria-checked={checked}
        onClick={() => onChange(!checked)}
        className={`relative inline-flex h-6 w-11 shrink-0 items-center rounded-full p-0.5 transition-all duration-300 ease-spring focus:outline-none focus-visible:ring-2 focus-visible:ring-[#FF6B2C] ${
          checked
            ? 'bg-[#FF6B2C] shadow-[0_0_16px_rgba(255,107,44,0.45)]'
            : 'bg-[#1D212E] border border-white/10'
        }`}
      >
        <span
          className={`inline-block h-5 w-5 rounded-full bg-white shadow-md transition-transform duration-300 ease-spring ${
            checked ? 'translate-x-5' : 'translate-x-0'
          }`}
        />
      </button>
    </div>
  );
}

export function StudioSlider({
  label,
  value,
  min,
  max,
  step = 1,
  suffix = '',
  onChange,
}: {
  label: string;
  value: number;
  min: number;
  max: number;
  step?: number;
  suffix?: string;
  onChange: (val: number) => void;
}) {
  return (
    <div className="py-2">
      <div className="flex items-center justify-between text-xs mb-1.5">
        <span className="font-medium text-[#9399AD]">{label}</span>
        <span className="font-mono font-bold text-[#F4F4F6] tabular-nums">
          {step < 1 ? value.toFixed(1) : value}
          {suffix}
        </span>
      </div>
      <input
        type="range"
        min={min}
        max={max}
        step={step}
        value={value}
        onChange={(e) => onChange(parseFloat(e.target.value))}
        className="w-full h-1.5 rounded-full appearance-none cursor-pointer bg-[#1D212E] accent-[#FF6B2C]"
      />
    </div>
  );
}
