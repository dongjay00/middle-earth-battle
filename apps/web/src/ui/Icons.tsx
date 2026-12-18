import type { Faction } from '@meb/core/engine/types';

export function Emblem({ faction, size = 40, color = 'currentColor' }: { faction: Faction; size?: number; color?: string }) {
  const s = { width: size, height: size };
  switch (faction) {
    case 'gondor':
      return (
        <svg viewBox="0 0 100 100" style={s}><g fill={color}>
          {[[50, 8], [36, 14], [64, 14], [26, 24], [74, 24], [42, 22], [58, 22]].map(([x, y], i) => (
            <path key={i} d={`M${x} ${y - 4}l1.2 2.8 3 .2-2.3 2 .8 3-2.7-1.6-2.7 1.6.8-3-2.3-2 3-.2z`} />))}
          <path d="M49 92V52c-6-4-14-4-22-10 8 2 14 3 20 5-6-6-14-9-18-16 6 5 12 8 18 11-3-7-8-12-9-20 5 7 8 13 10 19 0-7 1-13 3-19 1 7 1 13 0 19 2-6 6-12 10-19-1 8-5 13-8 20 6-3 12-6 18-11-4 7-12 10-18 16 6-2 12-3 20-5-8 6-16 6-22 10v40z" />
          <path d="M38 92h24" stroke={color} strokeWidth="3" />
        </g></svg>
      );
    case 'elves':
      return (
        <svg viewBox="0 0 100 100" style={s}><g fill={color}>
          <path d="M50 4l6 34 34-6-28 18 28 18-34-6-6 34-6-34-34 6 28-18L10 32l34 6z" opacity=".95" />
          <circle cx="50" cy="50" r="7" fill="none" stroke={color} strokeWidth="3" />
        </g></svg>
      );
    case 'mordor':
      return (
        <svg viewBox="0 0 100 100" style={s}><g fill={color}>
          <path d="M6 50C22 24 78 24 94 50 78 76 22 76 6 50z" fill="none" stroke={color} strokeWidth="5" />
          <path d="M50 26c6 8 6 40 0 48-6-8-6-40 0-48z" />
          <path d="M20 22c6 4 9 9 10 14M80 22c-6 4-9 9-10 14M30 82c4-4 6-7 6-10M70 82c-4-4-6-7-6-10" stroke={color} strokeWidth="3" fill="none" />
        </g></svg>
      );
    case 'isengard':
      return (
        <svg viewBox="0 0 100 100" style={s}><g fill={color}>
          <path d="M36 90c-8-6-12-18-12-30l-2-22c0-4 6-4 6 0l2 18 2-34c0-5 7-5 7 0l1 30 2-36c0-5 7-5 7 0l1 36 3-32c0-5 7-5 7 0l-1 34 4-22c1-4 7-3 6 1l-4 30c-2 14-6 24-14 30z" />
        </g></svg>
      );
    case 'dwarves':
      return (
        <svg viewBox="0 0 100 100" style={s}><g fill={color}>
          <path d="M18 18h64v14H58v8h-16v-8H18z" />
          <path d="M44 40h12v44h-12z" />
          <path d="M14 70h72l-8 14H22z" opacity=".85" />
          <path d="M30 60h40v10H30z" />
        </g></svg>
      );
    case 'shire':
      return (
        <svg viewBox="0 0 100 100" style={s}><g fill={color}>
          <path d="M50 10C26 10 10 30 10 56v30h80V56C90 30 74 10 50 10zm0 10c19 0 30 16 30 36v22H20V56c0-20 11-36 30-36z" />
          <circle cx="50" cy="56" r="5" />
          <path d="M50 20v58M20 56h60" stroke={color} strokeWidth="2.5" opacity=".5" />
        </g></svg>
      );
    case 'shadow':
      return (
        <svg viewBox="0 0 100 100" style={s}><g fill={color}>
          <path d="M50 6c10 18 30 26 26 52-3 20-18 32-26 36-8-4-23-16-26-36C20 32 40 24 50 6zm0 30c-6 10-14 16-12 28 2 10 8 15 12 17 4-2 10-7 12-17 2-12-6-18-12-28z" />
        </g></svg>
      );
    default:
      return (
        <svg viewBox="0 0 100 100" style={s}><g fill={color}>
          <path d="M50 6C30 26 22 46 26 66c3 14 12 22 24 26 12-4 21-12 24-26 4-20-4-40-24-60zm-2 20v62M48 44l-12-8M48 58l14-10M48 72l-14-8" stroke={color} strokeWidth="0" />
          <path d="M50 22v68M50 42l-12-9M50 56l14-10M50 70l-13-8" stroke="#00000055" strokeWidth="3" fill="none" />
        </g></svg>
      );
  }
}

export const SwordIcon = ({ size = 28 }) => (
  <svg viewBox="0 0 64 64" width={size} height={size}>
    <path d="M50 4h10v10L28 46l-10-10z" fill="#d8d2c4" stroke="#2a1f12" strokeWidth="3" />
    <path d="M14 34l16 16-5 5-16-16z" fill="#8a6a2c" stroke="#2a1f12" strokeWidth="3" />
    <path d="M12 48l4 4-8 8-4-4z" fill="#5a3b1a" stroke="#2a1f12" strokeWidth="3" />
  </svg>
);

export const ShieldIcon = ({ size = 28 }) => (
  <svg viewBox="0 0 64 64" width={size} height={size}>
    <path d="M32 4l24 8v18c0 16-10 26-24 30C18 56 8 46 8 30V12z" fill="#8f1d1d" stroke="#2a1010" strokeWidth="3" />
  </svg>
);

export const HopeGem = ({ filled, size = 22 }: { filled: boolean; size?: number }) => (
  <svg viewBox="0 0 40 40" width={size} height={size}>
    <defs>
      <radialGradient id="hg" cx="50%" cy="40%" r="60%">
        <stop offset="0%" stopColor="#ffffff" />
        <stop offset="45%" stopColor="#bfe3ff" />
        <stop offset="100%" stopColor="#3d7fc0" />
      </radialGradient>
    </defs>
    <path d="M20 2l5 13 13 5-13 5-5 13-5-13-13-5 13-5z" fill={filled ? 'url(#hg)' : '#1d2a38'} stroke={filled ? '#e8f4ff' : '#4a5d72'} strokeWidth="1.5" />
  </svg>
);

export const KwIcon = ({ kw }: { kw: string }) => {
  const m: Record<string, string> = { guard: '🛡', ward: '✧', stealth: '☾', poison: '☠', charge: '⚡', rush: '➶' };
  return <span>{m[kw] ?? ''}</span>;
};
