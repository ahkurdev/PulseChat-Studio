import { useId } from 'react';

interface PulseChatLogoProps {
  size?: number;
  animated?: boolean;
  className?: string;
}

/**
 * Brand mark for PulseChat Studio (by ahkurdev).
 * Anodized obsidian squircle housing a sculpted amber-gold broadcast bubble,
 * live waveform pulse, and emerald telemetry beacon.
 */
export function PulseChatLogo({
  size = 36,
  animated = false,
  className = '',
}: PulseChatLogoProps) {
  const uid = useId().replace(/:/g, '');
  const chassisId = `pc-chassis-${uid}`;
  const rimId = `pc-rim-${uid}`;
  const emberId = `pc-ember-${uid}`;
  const bubbleId = `pc-bubble-${uid}`;
  const sheenId = `pc-sheen-${uid}`;
  const beaconId = `pc-beacon-${uid}`;

  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 512 512"
      fill="none"
      xmlns="http://www.w3.org/2000/svg"
      className={className}
      aria-hidden="true"
    >
      <defs>
        <linearGradient id={chassisId} x1="16" y1="16" x2="496" y2="496" gradientUnits="userSpaceOnUse">
          <stop offset="0%" stopColor="#1A1E2C" />
          <stop offset="50%" stopColor="#0B0D14" />
          <stop offset="100%" stopColor="#06070B" />
        </linearGradient>
        <linearGradient id={rimId} x1="16" y1="16" x2="496" y2="496" gradientUnits="userSpaceOnUse">
          <stop offset="0%" stopColor="#FFFFFF" stopOpacity="0.3" />
          <stop offset="50%" stopColor="#A5AFCD" stopOpacity="0.14" />
          <stop offset="100%" stopColor="#FF8741" stopOpacity="0.34" />
        </linearGradient>
        <radialGradient id={emberId} cx="50%" cy="48%" r="45%">
          <stop offset="0%" stopColor="#FF6B2C" stopOpacity="0.34" />
          <stop offset="100%" stopColor="#FF6B2C" stopOpacity="0" />
        </radialGradient>
        <linearGradient id={bubbleId} x1="112" y1="398" x2="400" y2="124" gradientUnits="userSpaceOnUse">
          <stop offset="0%" stopColor="#FF4122" />
          <stop offset="52%" stopColor="#FF762A" />
          <stop offset="100%" stopColor="#FFC652" />
        </linearGradient>
        <linearGradient id={sheenId} x1="256" y1="124" x2="256" y2="275" gradientUnits="userSpaceOnUse">
          <stop offset="0%" stopColor="#FFFFFF" stopOpacity="0.22" />
          <stop offset="100%" stopColor="#FFFFFF" stopOpacity="0" />
        </linearGradient>
        <radialGradient id={beaconId} cx="38%" cy="35%" r="65%">
          <stop offset="0%" stopColor="#7BFFCA" />
          <stop offset="55%" stopColor="#2EE59D" />
          <stop offset="100%" stopColor="#0EA86E" />
        </radialGradient>
      </defs>

      <rect
        x="16"
        y="16"
        width="480"
        height="480"
        rx="108"
        fill={`url(#${chassisId})`}
        stroke={`url(#${rimId})`}
        strokeWidth="5"
      />
      <circle cx="256" cy="248" r="210" fill={`url(#${emberId})`} />

      <path
        d="M168 124H344A56 56 0 0 1 400 180V304A56 56 0 0 1 344 360H218C186 360 154 387 128 396Q113 401 115 384C117 366 112 342 112 304V180A56 56 0 0 1 168 124Z"
        fill={`url(#${bubbleId})`}
      />
      <path
        d="M168 124H344A56 56 0 0 1 400 180V265H112V180A56 56 0 0 1 168 124Z"
        fill={`url(#${sheenId})`}
      />

      <polyline
        points="148,240 180,240 198,270 228,172 262,306 296,198 318,240 364,240"
        stroke="#FFFFFF"
        strokeWidth="20"
        strokeLinecap="round"
        strokeLinejoin="round"
        className={animated ? 'pulsechat-logo-wave' : undefined}
      />

      <circle cx="386" cy="138" r="28" fill="#0A0C12" />
      <circle
        cx="386"
        cy="138"
        r="16.5"
        fill={`url(#${beaconId})`}
        className={animated ? 'pulsechat-logo-beacon' : undefined}
      />
      <circle cx="381" cy="133" r="4" fill="#E6FFF5" fillOpacity="0.82" />
    </svg>
  );
}
