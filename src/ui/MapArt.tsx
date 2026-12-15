// Antique map of north-western Middle-earth.
// Geography: "Sketch Map of Middle-earth" by Ian Alexander (CC BY-SA 4.0, Wikimedia Commons),
// restyled into public/art/map_base.jpg (labels removed, peaks/forests redrawn).
// This component adds Korean labels and decoration; the result is exported to public/art/map_world.jpg
// via the `#mapexport` route so the story screen only needs to show one image.
import { memo } from 'react';

const INK = '#3a2610';
const PAPER = '#ecdcb6';
const RED = '#4a1208';

function Compass({ x, y }: { x: number; y: number }) {
  const pts = (r1: number, r2: number, n: number, rot = 0) => {
    let d = '';
    for (let i = 0; i < n * 2; i++) {
      const r = i % 2 ? r2 : r1; const a = (Math.PI / n) * i - Math.PI / 2 + rot;
      d += `${i ? 'L' : 'M'}${(Math.cos(a) * r).toFixed(1)} ${(Math.sin(a) * r).toFixed(1)}`;
    }
    return d + 'Z';
  };
  return (
    <g transform={`translate(${x} ${y})`} stroke={INK} strokeWidth="1">
      <circle r="62" fill={PAPER} fillOpacity=".55" />
      <circle r="56" fill="none" strokeDasharray="1.5 3.5" />
      <circle r="48" fill="none" opacity=".6" />
      <path d={pts(44, 10, 8, Math.PI / 8)} fill={PAPER} />
      <path d={pts(58, 12, 4)} fill={PAPER} />
      {[0, 1, 2, 3].map((i) => <path key={i} d="M0 -58L6 -12L0 0Z" fill={INK} transform={`rotate(${i * 90})`} />)}
      <circle r="5" fill={PAPER} /><circle r="2" fill={INK} />
      <text y="-70" textAnchor="middle" fontSize="18" fill={INK} stroke="none" fontFamily="Cinzel" fontWeight="700">N</text>
      <path d="M0 -84l-5 6h10z" fill="#8e1b17" stroke="none" />
    </g>
  );
}

function Cartouche({ x, y }: { x: number; y: number }) {
  return (
    <g transform={`translate(${x} ${y})`}>
      <path d="M-150 -40H150Q160 -40 162 -30Q176 0 162 30Q160 40 150 40H-150Q-160 40 -162 30Q-176 0 -162 -30Q-160 -40 -150 -40Z" fill="#efe0bd" stroke={INK} strokeWidth="1.6" />
      <path d="M-142 -32H142Q152 -32 154 -24Q164 0 154 24Q152 32 142 32H-142Q-152 32 -154 24Q-164 0 -154 -24Q-152 -32 -142 -32Z" fill="none" stroke={INK} strokeWidth=".7" />
      <path d="M-176 0Q-196 -14 -214 -4Q-200 0 -214 4Q-196 14 -176 0Z M176 0Q196 -14 214 -4Q200 0 214 4Q196 14 176 0Z" fill={INK} opacity=".8" />
      <text y="-4" textAnchor="middle" fontFamily="'Nanum Myeongjo', serif" fontWeight="800" fontSize="24" letterSpacing="8" fill={INK}>가운데땅 서북부</text>
      <text y="20" textAnchor="middle" fontFamily="Cinzel, serif" fontSize="11" letterSpacing="5" fill={INK} opacity=".8">THE WESTLANDS · THIRD AGE</text>
    </g>
  );
}

function Ship({ x, y }: { x: number; y: number }) {
  return (
    <g transform={`translate(${x} ${y})`} fill={PAPER} stroke={INK} strokeWidth="1.1" strokeLinejoin="round">
      <path d="M-26 6Q0 18 26 6L22 14Q0 22 -22 14Z" />
      <path d="M0 6V-34M-12 6V-20" fill="none" />
      <path d="M2 -32Q20 -18 2 -2Z" /><path d="M-10 -19Q4 -10 -10 2Z" /><path d="M0 -34l8 3l-8 3" />
      <path d="M-34 18q6 -4 12 0q6 4 12 0M10 20q6 -4 12 0q6 4 12 0" fill="none" opacity=".6" />
    </g>
  );
}

function MapArtInner() {
  type O = { italic?: boolean; sp?: number; op?: number; color?: string; rot?: number; w?: number };
  const T = (x: number, y: number, t: string, size = 20, o: O = {}) => (
    <text x={x} y={y} fontSize={size} fontStyle={o.italic ? 'italic' : 'normal'} letterSpacing={o.sp ?? 2} fontWeight={o.w ?? 800}
      opacity={o.op ?? 0.9} fill={o.color ?? INK} transform={o.rot ? `rotate(${o.rot} ${x} ${y})` : undefined}>{t}</text>
  );
  const town = (x: number, y: number) => (
    <g transform={`translate(${x} ${y})`} stroke={INK} strokeWidth="1.2" fill={PAPER}><circle r="5" /><circle r="1.8" fill={INK} /></g>
  );
  const tower = (x: number, y: number, dark = false) => (
    <path d={`M${x - 4} ${y}v-24l4 -8l4 8v24zM${x - 10} ${y}h20`} stroke={INK} strokeWidth="1.3" fill={dark ? '#5a3a2a' : PAPER} />
  );
  return (
    <svg className="map-art" viewBox="0 0 1600 900" preserveAspectRatio="none">
      <defs>
        <filter id="edge"><feTurbulence type="fractalNoise" baseFrequency="0.02" numOctaves="4" seed="2" result="n" /><feDisplacementMap in="SourceGraphic" in2="n" scale="38" /></filter>
        <mask id="deckle"><rect x="30" y="28" width="1540" height="844" rx="10" fill="#fff" filter="url(#edge)" /></mask>
        <radialGradient id="mapburn" cx="50%" cy="50%" r="70%"><stop offset="62%" stopColor="#0000" /><stop offset="90%" stopColor="#6b4214aa" /><stop offset="100%" stopColor="#2a1606" /></radialGradient>
        <linearGradient id="fold-v" x1="0" x2="1"><stop offset="0" stopColor="#000" stopOpacity="0" /><stop offset=".48" stopColor="#5a3a14" stopOpacity=".16" /><stop offset=".5" stopColor="#fff" stopOpacity=".25" /><stop offset=".52" stopColor="#000" stopOpacity="0" /></linearGradient>
        <linearGradient id="fold-h" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stopColor="#000" stopOpacity="0" /><stop offset=".48" stopColor="#5a3a14" stopOpacity=".16" /><stop offset=".5" stopColor="#fff" stopOpacity=".25" /><stop offset=".52" stopColor="#000" stopOpacity="0" /></linearGradient>
        <radialGradient id="emberglow" cx="50%" cy="50%" r="50%"><stop offset="0" stopColor="#ff5a1f" stopOpacity=".5" /><stop offset="1" stopColor="#ff5a1f" stopOpacity="0" /></radialGradient>
        <radialGradient id="mordorwash" cx="50%" cy="50%" r="50%"><stop offset="0" stopColor="#5a1a10" stopOpacity=".35" /><stop offset="1" stopColor="#5a1a10" stopOpacity="0" /></radialGradient>
      </defs>
      <rect width="1600" height="900" fill="#1e1208" />
      <g mask="url(#deckle)">
        <image href="./art/map_base.jpg" x="0" y="0" width="1600" height="900" preserveAspectRatio="none" />
        <ellipse cx="1260" cy="700" rx="230" ry="150" fill="url(#mordorwash)" style={{ mixBlendMode: 'multiply' }} />
        <ellipse cx="1195" cy="686" rx="70" ry="50" fill="url(#emberglow)" />

        {/* Mount Doom */}
        <g transform="translate(1195 690)" stroke={INK} strokeWidth="1.6" strokeLinejoin="round">
          <path d="M-26 8L-6 -22L6 -22L26 8Z" fill="#c9a77a" />
          <path d="M-6 -22q4 6 12 0" fill="#7a1d14" />
          <path d="M0 -24q8 -16 -2 -30q14 8 10 30" fill="none" stroke="#8e1b17" strokeWidth="1.8" />
        </g>
        {tower(1234, 672, true)}
        {tower(1078, 730)}
        <path d="M1126 626h18v-16h-18z M1129 610v-5h4v5M1137 610v-5h4v5" stroke={INK} strokeWidth="1.2" fill={PAPER} />
        {town(396, 224)}{town(520, 219)}{town(272, 224)}{town(797, 221)}{town(1123, 138)}{town(827, 617)}{town(715, 545)}
        <Ship x={150} y={600} />

        <g fontFamily="'Nanum Myeongjo', serif" textAnchor="middle" style={{ paintOrder: 'stroke', stroke: '#ecdcb6', strokeWidth: 4, strokeLinejoin: 'round' }}>
          {T(396, 258, '샤 이 어', 26, { sp: 6 })}
          {T(272, 250, '회색 항구', 13)}
          {T(520, 244, '브리', 14)}
          {T(560, 410, '에 리 아 도 르', 32, { sp: 16, op: 0.75 })}
          {T(170, 262, '린 돈', 22, { italic: true, sp: 8, op: 0.8 })}
          {T(797, 245, '깊은골', 16)}
          {T(708, 330, '안 개 산 맥', 19, { italic: true, sp: 8, rot: -68 })}
          {T(1036, 200, '어 둠 숲', 32, { italic: true, sp: 10 })}
          {T(1172, 160, '호수마을', 13)}
          {T(851, 418, '로리엔', 15)}
          {T(808, 520, '팡고른', 14, { italic: true })}
          {T(700, 566, '아이센가드', 13)}
          {T(900, 546, '로  한', 38, { sp: 14 })}
          {T(827, 640, '에도라스', 13)}
          {T(640, 470, '던랜드', 15, { italic: true, op: 0.75 })}
          {T(790, 716, '에레드 님라이스', 14, { italic: true, sp: 4, op: 0.75 })}
          {T(915, 800, '곤  도  르', 38, { sp: 14 })}
          {T(1330, 812, '모 르 도 르', 42, { sp: 14, color: RED })}
          {T(1234, 694, '바랏두르', 13, { color: RED })}
          {T(1198, 722, '운명의 산', 14, { color: RED })}
          {T(1420, 320, '룬', 30, { italic: true, sp: 10, op: 0.75 })}
          {T(1520, 420, '룬 내해', 15, { italic: true })}
          {T(1230, 420, '로바니온', 18, { italic: true, sp: 6, op: 0.6 })}
          {T(120, 560, '대  해', 30, { italic: true, sp: 12 })}
          {T(650, 860, '벨팔라스 만', 16, { italic: true, sp: 4, op: 0.8 })}
          {T(1010, 84, '회색 산맥', 13, { italic: true, sp: 4, op: 0.8 })}
        </g>

        <Cartouche x={340} y={812} />
        <Compass x={1494} y={172} />
        <g transform="translate(1250 860)" stroke={INK} fill={PAPER} strokeWidth="1">
          {[0, 1, 2, 3].map((i) => <rect key={i} x={i * 30} y="0" width="30" height="6" fill={i % 2 ? INK : PAPER} />)}
          <text x="60" y="-6" textAnchor="middle" fontSize="11" fill={INK} stroke="none" fontFamily="'Nanum Myeongjo', serif">100 리그</text>
        </g>
        <text x="1560" y="888" textAnchor="end" fontSize="9" fill={INK} opacity=".6" fontFamily="Cinzel, serif">after “Sketch Map of Middle-earth”, Ian Alexander, CC BY-SA 4.0</text>

        <rect x="503" width="60" height="900" fill="url(#fold-v)" />
        <rect x="1036" width="60" height="900" fill="url(#fold-v)" />
        <rect y="420" width="1600" height="60" fill="url(#fold-h)" />
        <rect width="1600" height="900" fill="url(#mapburn)" />
      </g>
    </svg>
  );
}
export const MapArt = memo(MapArtInner);
