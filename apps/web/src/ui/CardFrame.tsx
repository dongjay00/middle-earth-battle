// Ornamental SVG card frames, stat badges and shared gradients.
import { useId } from 'react';
import type { CardType, Faction, Rarity } from '@meb/core/engine/types';

const rr = (x: number, y: number, w: number, h: number, r: number) =>
  `M${x + r} ${y}H${x + w - r}Q${x + w} ${y} ${x + w} ${y + r}V${y + h - r}Q${x + w} ${y + h} ${x + w - r} ${y + h}H${x + r}Q${x} ${y + h} ${x} ${y + h - r}V${y + r}Q${x} ${y} ${x + r} ${y}Z`;

/** Art window shapes (card coordinates 150×210). Also used as CSS clip-paths. */
export const WINDOW: Record<CardType, string> = {
  unit: 'M15 113V50C15 25 42 13 75 13C108 13 135 25 135 50V113Z',
  spell: 'M27 13H123Q124 24 135 25V101Q124 102 123 113H27Q26 102 15 101V25Q26 24 27 13Z',
  location: 'M15 63C15 32 42 13 75 13C108 13 135 32 135 63C135 94 108 113 75 113C42 113 15 94 15 63Z',
};
/** Unit token shapes (token coordinates 112×140). */
export const TOKEN = {
  arch: 'M8 132V48C8 22 30 8 56 8C82 8 104 22 104 48V132Z',
  guard: 'M7 9H105V66C105 101 84 121 56 133C28 121 7 101 7 66Z',
};

export const metalId = (f: Faction, r?: Rarity) => (r === 'legendary' ? 'mt-legend' : `mt-${f}`);
const ENAMEL: Record<Faction, [string, string]> = {
  gondor: ['#2f4a6a', '#14202f'],
  elves: ['#3f6434', '#182a14'],
  mordor: ['#7a1d14', '#2a0705'],
  isengard: ['#4a4d53', '#1a1b1e'],
  neutral: ['#6e4a22', '#2c1a08'],
  shadow: ['#4a2d66', '#1a0f26'],
  dwarves: ['#2c4a5e', '#0f1e28'],
  shire: ['#5a7a2e', '#22340e'],
};

/** Gradients shared by every card; rendered once at the app root. */
export function SvgDefs() {
  const metal = (id: string, stops: [number, string][]) => (
    <linearGradient id={id} x1="0" y1="0" x2="0.35" y2="1">
      {stops.map(([o, c], i) => <stop key={i} offset={o} stopColor={c} />)}
    </linearGradient>
  );
  return (
    <svg width="0" height="0" style={{ position: 'absolute' }} aria-hidden>
      <defs>
        {metal('mt-gondor', [[0, '#ffffff'], [0.18, '#c9d0d9'], [0.45, '#7d8794'], [0.55, '#e9edf2'], [0.8, '#6b7480'], [1, '#353b44']])}
        {metal('mt-elves', [[0, '#fff6d2'], [0.2, '#e6c873'], [0.45, '#9c7a2e'], [0.55, '#f3dc96'], [0.8, '#8a6a24'], [1, '#4a360e']])}
        {metal('mt-mordor', [[0, '#8a4a36'], [0.2, '#4a1c12'], [0.45, '#1e0a06'], [0.55, '#5a2216'], [0.8, '#1a0704'], [1, '#0a0302']])}
        {metal('mt-isengard', [[0, '#e4e6e9'], [0.2, '#9a9ea5'], [0.45, '#4e5258'], [0.55, '#b4b8be'], [0.8, '#3b3e43'], [1, '#1c1d20']])}
        {metal('mt-neutral', [[0, '#f6dcae'], [0.2, '#c89356'], [0.45, '#7a4e20'], [0.55, '#dcae6e'], [0.8, '#6a4018'], [1, '#341e08']])}
        {metal('mt-shadow', [[0, '#d9c4ee'], [0.2, '#8c6aae'], [0.45, '#3e2658'], [0.55, '#9a7cbc'], [0.8, '#2e1a44'], [1, '#140a20']])}
        {metal('mt-dwarves', [[0, '#fff0c8'], [0.2, '#d8a050'], [0.45, '#7a4a18'], [0.55, '#e8b86a'], [0.8, '#6a3a10'], [1, '#2e1604']])}
        {metal('mt-shire', [[0, '#fbe6c2'], [0.2, '#c8915a'], [0.45, '#7a5230'], [0.55, '#dcae78'], [0.8, '#6a4424'], [1, '#2e1c0c']])}
        {metal('mt-legend', [[0, '#fffbe0'], [0.18, '#f6d77a'], [0.42, '#b47a1c'], [0.55, '#ffe9a6'], [0.8, '#a06a14'], [1, '#4a2c04']])}
        {metal('mt-stone', [[0, '#d9d4c8'], [0.3, '#9a948a'], [0.6, '#6a655c'], [1, '#2e2b26']])}
        {(Object.keys(ENAMEL) as Faction[]).map((f) => (
          <linearGradient key={f} id={`en-${f}`} x1="0" y1="0" x2="0" y2="1">
            <stop offset="0" stopColor={ENAMEL[f][0]} /><stop offset="1" stopColor={ENAMEL[f][1]} />
          </linearGradient>
        ))}
        <radialGradient id="gem-hope" cx="0.45" cy="0.35" r="0.7">
          <stop offset="0" stopColor="#ffffff" /><stop offset="0.3" stopColor="#bfe3ff" /><stop offset="0.75" stopColor="#2f6fb5" /><stop offset="1" stopColor="#0f2a4d" />
        </radialGradient>
        <radialGradient id="gem-atk" cx="0.4" cy="0.35" r="0.75">
          <stop offset="0" stopColor="#fff1b8" /><stop offset="0.45" stopColor="#e0a838" /><stop offset="1" stopColor="#6a3c08" />
        </radialGradient>
        <radialGradient id="gem-hp" cx="0.4" cy="0.3" r="0.8">
          <stop offset="0" stopColor="#ff9a88" /><stop offset="0.45" stopColor="#b3261e" /><stop offset="1" stopColor="#3a0604" />
        </radialGradient>
        <radialGradient id="gem-time" cx="0.4" cy="0.35" r="0.8">
          <stop offset="0" stopColor="#d6ffe0" /><stop offset="0.45" stopColor="#3f9a5a" /><stop offset="1" stopColor="#0d2a16" />
        </radialGradient>
        {(['common', 'rare', 'epic', 'legendary'] as Rarity[]).map((r) => {
          const c = { common: ['#ffffff', '#8a8a8a'], rare: ['#d6ecff', '#1f63b8'], epic: ['#f3dcff', '#7a2cc0'], legendary: ['#fff3c4', '#e0780c'] }[r];
          return (
            <radialGradient key={r} id={`rar-${r}`} cx="0.4" cy="0.3" r="0.8">
              <stop offset="0" stopColor={c[0]} /><stop offset="1" stopColor={c[1]} />
            </radialGradient>
          );
        })}
        <linearGradient id="vellum-box" x1="0" y1="0" x2="0" y2="1">
          <stop offset="0" stopColor="#fbf3dc" stopOpacity=".75" /><stop offset="1" stopColor="#e9d6a8" stopOpacity=".55" />
        </linearGradient>
        <filter id="inset-shadow" x="-10%" y="-10%" width="120%" height="120%">
          <feGaussianBlur stdDeviation="2.2" />
        </filter>
      </defs>
    </svg>
  );
}

/** A filigree flourish placed in a card corner (drawn for the top-left, mirrored for others). */
const CORNER = 'M2 20C2 9 9 2 20 2C16 5 13 8 12 12C8 13 5 16 2 20ZM8 8C10 6 13 5 16 5M5 16C6 13 7 11 9 9';

interface FrameProps {
  type: CardType; faction: Faction; rarity: Rarity; name: string;
  cost: number; costCls?: string; attack?: number; health?: number; duration?: number; plaque: string;
}

/** The full frame overlay; the art and the rules text sit underneath/above it in HTML. */
export function CardFrame({ type, faction, rarity, name, cost, costCls, attack, health, duration, plaque }: FrameProps) {
  const uid = useId().replace(/:/g, '');
  const metal = `url(#${metalId(faction, rarity)})`;
  const ink = '#1a1008';
  const win = WINDOW[type];
  const longName = name.length > 7;
  return (
    <svg className="card-frame" viewBox="0 0 150 210" overflow="visible">
      {/* outer metal frame with an inner gilt line */}
      <path d={rr(0.5, 0.5, 149, 209, 11) + rr(6.5, 6.5, 137, 197, 6)} fillRule="evenodd" fill={metal} stroke={ink} strokeWidth="1" />
      <path d={rr(6.5, 6.5, 137, 197, 6)} fill="none" stroke={ink} strokeWidth="1.2" />
      <path d={rr(3.4, 3.4, 143.2, 203.2, 9)} fill="none" stroke="#fff" strokeOpacity=".35" strokeWidth=".6" />
      {/* corner filigree */}
      {[[0, 0, 1, 1], [150, 0, -1, 1], [0, 210, 1, -1], [150, 210, -1, -1]].map(([x, y, sx, sy], i) => (
        <g key={i} transform={`translate(${x} ${y}) scale(${sx} ${sy})`}>
          <path d={CORNER} fill={metal} stroke={ink} strokeWidth=".8" />
        </g>
      ))}
      {/* art window rim */}
      <path d={win} fill="none" stroke={ink} strokeWidth="5" />
      <path d={win} fill="none" stroke={metal} strokeWidth="3.4" />
      <path d={win} fill="none" stroke={ink} strokeWidth=".7" transform="translate(0 0)" />
      {type === 'unit' && (
        <g transform="translate(75 13)">
          <path d="M-9 -1L0 -8L9 -1L0 6Z" fill={metal} stroke={ink} strokeWidth=".9" />
          <circle r="2.6" fill={`url(#rar-${rarity})`} stroke={ink} strokeWidth=".6" />
        </g>
      )}
      {type === 'spell' && [[27, 13], [123, 13], [27, 113], [123, 113]].map(([x, y], i) => (
        <circle key={i} cx={x} cy={y} r="3" fill={metal} stroke={ink} strokeWidth=".7" />
      ))}
      {type === 'location' && (
        <g fill={metal} stroke={ink} strokeWidth=".8">
          <path d="M8 63l7-5v10z" /><path d="M142 63l-7-5v10z" />
        </g>
      )}

      {/* rules text plate */}
      <rect x="12.5" y="137" width="125" height="55" rx="3" fill="url(#vellum-box)" stroke="#5a3a14" strokeOpacity=".45" strokeWidth=".7" />
      <path d="M40 140.5H110" stroke="#5a3a14" strokeOpacity=".35" strokeWidth=".5" />

      {/* name ribbon */}
      <g>
        <path d="M-3 119L9 116V134L-3 137L2 128Z" fill={`url(#en-${faction})`} stroke={ink} strokeWidth=".8" />
        <path d="M-3 119L9 116V134L-3 137L2 128Z" fill="#000" opacity=".35" />
        <path d="M153 119L141 116V134L153 137L148 128Z" fill={`url(#en-${faction})`} stroke={ink} strokeWidth=".8" />
        <path d="M153 119L141 116V134L153 137L148 128Z" fill="#000" opacity=".35" />
        <path d="M5 114C42 108 108 108 145 114V132C108 126 42 126 5 132Z" fill={`url(#en-${faction})`} stroke={ink} strokeWidth="1" />
        <path d="M7 116.5C42 110.8 108 110.8 143 116.5" fill="none" stroke={metal} strokeWidth=".9" />
        <path d="M7 129.6C42 123.9 108 123.9 143 129.6" fill="none" stroke={metal} strokeWidth=".9" />
        <path id={`np${uid}`} d="M10 125C45 119.5 105 119.5 140 125" fill="none" />
        <text className="card-name-svg" fontSize={longName ? 11 : 12.5}>
          <textPath href={`#np${uid}`} startOffset="50%" textAnchor="middle" {...(name.length > 9 ? { textLength: 118, lengthAdjust: 'spacingAndGlyphs' } : {})}>{name}</textPath>
        </text>
      </g>
      {/* rarity jewel */}
      <g transform="translate(75 133)">
        <path d="M0 -6.5L6.5 0L0 6.5L-6.5 0Z" fill={metal} stroke={ink} strokeWidth=".8" />
        <path d="M0 -4L4 0L0 4L-4 0Z" fill={`url(#rar-${rarity})`} />
      </g>

      {/* type / tribe plaque */}
      <path d="M48 195H102L108 200.5L102 206H48L42 200.5Z" fill={`url(#en-${faction})`} stroke={ink} strokeWidth=".7" />
      <text x="75" y="203" className="card-plaque-svg" textAnchor="middle">{plaque}</text>

      {/* cost */}
      <CostGem x={16} y={17} value={cost} cls={costCls} metal={metal} />
      {type === 'unit' && <AtkBadge x={16} y={194} value={attack ?? 0} metal={metal} />}
      {type === 'unit' && <HpBadge x={134} y={192} value={health ?? 0} metal={metal} />}
      {type === 'location' && <TimeBadge x={134} y={194} value={duration ?? 0} metal={metal} />}
    </svg>
  );
}

const star8 = (r1: number, r2: number) => {
  let d = '';
  for (let i = 0; i < 16; i++) {
    const r = i % 2 ? r2 : r1; const a = (Math.PI / 8) * i - Math.PI / 2;
    d += `${i ? 'L' : 'M'}${(Math.cos(a) * r).toFixed(2)} ${(Math.sin(a) * r).toFixed(2)}`;
  }
  return d + 'Z';
};
const STAR = star8(15, 7.5);

export function CostGem({ x, y, value, cls = '', metal }: { x: number; y: number; value: number; cls?: string; metal: string }) {
  return (
    <g transform={`translate(${x} ${y})`} className={`gem-cost ${cls}`}>
      <circle r="15.5" fill={metal} stroke="#1a1008" strokeWidth="1" />
      <circle r="12.2" fill="#0b1626" stroke="#1a1008" strokeWidth=".8" />
      <path d={STAR} fill="url(#gem-hope)" stroke="#e8f4ff" strokeWidth=".6" transform="scale(.82)" />
      <text className="stat-num" y="6.2" fontSize="18" textAnchor="middle">{value}</text>
    </g>
  );
}
export function AtkBadge({ x, y, value, metal, cls = '' }: { x: number; y: number; value: number; metal: string; cls?: string }) {
  return (
    <g transform={`translate(${x} ${y})`} className={cls}>
      <path d="M-15 0L-8 -13L8 -13L15 0L8 13L-8 13Z" fill={metal} stroke="#1a1008" strokeWidth="1" />
      <path d="M-11.5 0L-6 -10H6L11.5 0L6 10H-6Z" fill="url(#gem-atk)" stroke="#1a1008" strokeWidth=".6" />
      <path d="M-7 7L7 -7M5 -9L9 -5M-9 5L-5 9" stroke="#5a3408" strokeOpacity=".45" strokeWidth="1.6" />
      <text className="stat-num" y="6" fontSize="17" textAnchor="middle">{value}</text>
    </g>
  );
}
export function HpBadge({ x, y, value, metal, cls = '' }: { x: number; y: number; value: number; metal: string; cls?: string }) {
  return (
    <g transform={`translate(${x} ${y})`} className={cls}>
      <path d="M-15 -15H15V-2C15 8 8 14 0 18C-8 14 -15 8 -15 -2Z" fill={metal} stroke="#1a1008" strokeWidth="1" />
      <path d="M-11.5 -11.5H11.5V-2C11.5 6 6 10.8 0 14C-6 10.8 -11.5 6 -11.5 -2Z" fill="url(#gem-hp)" stroke="#1a1008" strokeWidth=".6" />
      <text className="stat-num" y="5" fontSize="17" textAnchor="middle">{value}</text>
    </g>
  );
}
function TimeBadge({ x, y, value, metal }: { x: number; y: number; value: number; metal: string }) {
  return (
    <g transform={`translate(${x} ${y})`}>
      <circle r="14" fill={metal} stroke="#1a1008" strokeWidth="1" />
      <circle r="10.8" fill="url(#gem-time)" stroke="#1a1008" strokeWidth=".6" />
      <path d="M-5 -7H5L0 0L5 7H-5L0 0Z" fill="none" stroke="#d6ffe0" strokeOpacity=".35" strokeWidth="1.2" />
      <text className="stat-num" y="5.5" fontSize="15" textAnchor="middle">{value}</text>
    </g>
  );
}

/** Frame overlay for a unit token on the battlefield (112×140). */
export function TokenFrame({ faction, rarity, guard, atk, hp, atkCls, hpCls }: {
  faction: Faction; rarity: Rarity; guard: boolean; atk: number; hp: number; atkCls: string; hpCls: string;
}) {
  const metal = `url(#${metalId(faction, rarity)})`;
  const shape = guard ? TOKEN.guard : TOKEN.arch;
  return (
    <svg className="token-frame" viewBox="0 0 112 140" overflow="visible">
      {guard && <path d={shape} fill="none" stroke="#1a1008" strokeWidth="14" />}
      {guard && <path d={shape} fill="none" stroke="url(#mt-stone)" strokeWidth="11" />}
      <path d={shape} fill="none" stroke="#1a1008" strokeWidth="6.5" />
      <path d={shape} fill="none" stroke={metal} strokeWidth="4.6" />
      <path d={shape} fill="none" stroke="#1a1008" strokeWidth=".8" />
      {guard && [[14, 16], [98, 16], [14, 60], [98, 60]].map(([x, y], i) => <circle key={i} cx={x} cy={y} r="2.2" fill="#d9d4c8" stroke="#1a1008" strokeWidth=".6" />)}
      {!guard && (
        <g transform="translate(56 8)">
          <path d="M-8 -1L0 -8L8 -1L0 6Z" fill={metal} stroke="#1a1008" strokeWidth=".9" />
          <circle r="2.4" fill={`url(#rar-${rarity})`} />
        </g>
      )}
      <AtkBadge x={12} y={126} value={atk} metal={metal} cls={atkCls} />
      <HpBadge x={100} y={123} value={hp} metal={metal} cls={hpCls} />
    </svg>
  );
}

// ═══════════════════════════════════════════════════════════
//  Battlefield furniture: hero portrait, hero power, location, card back
// ═══════════════════════════════════════════════════════════
const ringStuds = (n: number, r: number, cx: number, cy: number) =>
  Array.from({ length: n }, (_, i) => {
    const a = (Math.PI * 2 * i) / n - Math.PI / 2;
    return [cx + Math.cos(a) * r, cy + Math.sin(a) * r] as const;
  });

/** Ornate ring around a hero portrait (170×170 box, portrait r≈66). */
export function HeroFrame({ faction, name, hp, maxHp, armor, side }: {
  faction: Faction; name: string; hp: number; maxHp: number; armor: number; side: 'me' | 'foe';
}) {
  const metal = `url(#${metalId(faction)})`;
  const ink = '#1a1008';
  return (
    <svg className="hero-frame" viewBox="0 0 170 170" overflow="visible">
      <circle cx="85" cy="85" r="74" fill="none" stroke={ink} strokeWidth="15" />
      <circle cx="85" cy="85" r="74" fill="none" stroke={metal} strokeWidth="12" />
      <circle cx="85" cy="85" r="80" fill="none" stroke={ink} strokeWidth="1.2" />
      <circle cx="85" cy="85" r="68" fill="none" stroke={ink} strokeWidth="1.4" />
      <circle cx="85" cy="85" r="74" fill="none" stroke="#fff" strokeOpacity=".25" strokeWidth=".8" strokeDasharray="1 5" />
      {ringStuds(12, 74, 85, 85).map(([x, y], i) => (
        <circle key={i} cx={x} cy={y} r={i % 3 === 0 ? 3.4 : 2.2} fill={metal} stroke={ink} strokeWidth=".8" />
      ))}
      {/* crest */}
      {side === 'foe' && <g transform="translate(85 9)">
        <path d="M-16 6L0 -10L16 6L0 14Z" fill={metal} stroke={ink} strokeWidth="1.2" />
        <path d="M-9 4L0 -5L9 4L0 9Z" fill={`url(#en-${faction})`} stroke={ink} strokeWidth=".8" />
      </g>}
      {/* name ribbon */}
      <g transform={`translate(85 ${side === 'me' ? 10 : 160})`}>
        <path d="M-74 -9L-62 -12V12L-74 9L-69 0Z" fill={`url(#en-${faction})`} stroke={ink} strokeWidth="1" />
        <path d="M74 -9L62 -12V12L74 9L69 0Z" fill={`url(#en-${faction})`} stroke={ink} strokeWidth="1" />
        <path d="M-74 -9L-62 -12V12L-74 9L-69 0Z M74 -9L62 -12V12L74 9L69 0Z" fill="#000" opacity=".35" />
        <path d="M-64 -12Q0 -18 64 -12V10Q0 4 -64 10Z" fill={`url(#en-${faction})`} stroke={ink} strokeWidth="1.2" />
        <path d="M-62 -9.5Q0 -15.5 62 -9.5" fill="none" stroke={metal} strokeWidth="1" />
        <path d="M-62 7.5Q0 1.5 62 7.5" fill="none" stroke={metal} strokeWidth="1" />
        <text y="2.5" textAnchor="middle" className="hero-name-svg" {...(name.length > 7 ? { textLength: 112, lengthAdjust: 'spacingAndGlyphs' } : {})}>{name}</text>
      </g>
      <g transform={`translate(150 132) scale(1.45)`} className={hp < maxHp ? 'down' : ''}>
        <path d="M-15 -15H15V-2C15 8 8 14 0 18C-8 14 -15 8 -15 -2Z" fill={metal} stroke={ink} strokeWidth="1" />
        <path d="M-11.5 -11.5H11.5V-2C11.5 6 6 10.8 0 14C-6 10.8 -11.5 6 -11.5 -2Z" fill="url(#gem-hp)" stroke={ink} strokeWidth=".6" />
        <text className="stat-num" y="5" fontSize="15" textAnchor="middle">{hp}</text>
      </g>
      {armor > 0 && (
        <g transform={`translate(20 132) scale(1.3)`} className="hero-armor-svg">
          <path d="M0 -16L14 -10V0C14 9 8 14 0 18C-8 14 -14 9 -14 0V-10Z" fill="url(#mt-isengard)" stroke={ink} strokeWidth="1" />
          <path d="M0 -11L9 -7V0C9 6 5 10 0 13C-5 10 -9 6 -9 0V-7Z" fill="#5a5e66" stroke={ink} strokeWidth=".6" />
          <text className="stat-num" y="5" fontSize="14" textAnchor="middle">{armor}</text>
        </g>
      )}
    </svg>
  );
}

/** Hero power coin (78×78). */
export function PowerFrame({ faction, cost, name }: { faction: Faction; cost: number; name: string }) {
  const metal = `url(#${metalId(faction)})`;
  const ink = '#1a1008';
  return (
    <svg className="power-frame" viewBox="0 0 78 78" overflow="visible">
      <circle cx="39" cy="39" r="35" fill="none" stroke={ink} strokeWidth="9" />
      <circle cx="39" cy="39" r="35" fill="none" stroke={metal} strokeWidth="6.5" />
      <circle cx="39" cy="39" r="31" fill="none" stroke={ink} strokeWidth="1" />
      {ringStuds(8, 35, 39, 39).map(([x, y], i) => <circle key={i} cx={x} cy={y} r="1.6" fill="#fff" fillOpacity=".55" />)}
      <g transform="translate(39 76)">
        <path d="M-34 -7Q0 -12 34 -7V6Q0 1 -34 6Z" fill={`url(#en-${faction})`} stroke={ink} strokeWidth=".9" />
        <text y="2.2" textAnchor="middle" className="power-name-svg" {...(name.length > 6 ? { textLength: 62, lengthAdjust: 'spacingAndGlyphs' } : {})}>{name}</text>
      </g>
      <CostGem x={39} y={1} value={cost} metal={metal} />
    </svg>
  );
}

/** Oval frame around the active location (96×116). */
export function LocationFrame({ faction, turns }: { faction: Faction; turns: number }) {
  const metal = `url(#${metalId(faction)})`;
  const ink = '#1a1008';
  const oval = 'M48 6C72 6 90 28 90 58C90 88 72 110 48 110C24 110 6 88 6 58C6 28 24 6 48 6Z';
  return (
    <svg className="loc-frame" viewBox="0 0 96 116" overflow="visible">
      <path d={oval} fill="none" stroke={ink} strokeWidth="9" />
      <path d={oval} fill="none" stroke={metal} strokeWidth="6.4" />
      <path d={oval} fill="none" stroke={ink} strokeWidth=".8" />
      <g transform="translate(84 14) scale(.8)">
        <circle r="14" fill={metal} stroke={ink} strokeWidth="1" />
        <circle r="10.8" fill="url(#gem-time)" stroke={ink} strokeWidth=".6" />
        <text className="stat-num" y="5.5" fontSize="15" textAnchor="middle">{turns}</text>
      </g>
    </svg>
  );
}
