/** @type {import('tailwindcss').Config} */
export default {
  content: ['./index.html', './overlay.html', './src/**/*.{ts,tsx}'],
  theme: {
    extend: {
      fontFamily: {
        sans: ['"Plus Jakarta Sans"', 'system-ui', 'sans-serif'],
        mono: ['"JetBrains Mono"', 'ui-monospace', 'monospace'],
      },
      colors: {
        obsidian: {
          950: '#070709',
          900: '#0C0D12',
          850: '#11131B',
          800: '#161923',
          750: '#1D212E',
        },
        studio: {
          amber: '#FF6B2C',
          gold: '#FFB347',
          cyan: '#25F4EE',
          crimson: '#FF2E54',
          emerald: '#2EE59D',
        },
        platform: {
          tiktok: '#FE2C55',
          youtube: '#FF1E39',
          twitch: '#9146FF',
          kick: '#53FC18',
        },
      },
      transitionTimingFunction: {
        spring: 'cubic-bezier(0.22, 1, 0.36, 1)',
      },
    },
  },
  plugins: [],
};
