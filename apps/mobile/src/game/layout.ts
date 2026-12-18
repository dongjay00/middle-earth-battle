// Board layout in design units. The canvas is always 400 units tall; its width follows the device
// (≈866 on a 19.5:9 phone, ≈600 on a 4:3 tablet), so nothing is letterboxed and nothing is shrunk to fit a PC layout.
import type { PlayerId } from './shared';

export const H = 400;
/** Size of pieces, as scale factors of their native unit boxes. */
export const S = {
  unit: 0.6,      // 112×140 → 67×84 (stats stay legible on a phone)
  hero: 0.5,      // 170 → 85
  power: 0.52,    // 78 → 41
  hand: 0.56,     // card 150×210 → 84×118
  drag: 0.62,
  preview: 1.5,   // 225×315
  back: 0.36,
  deck: 0.4,
  loc: 0.48,
};

export interface Layout {
  W: number;
  matL: number; matR: number; matT: number; matB: number;
  boardCx: number;
  rowY: [number, number];
  heroPos: [{ x: number; y: number }, { x: number; y: number }];
  powerPos: [{ x: number; y: number }, { x: number; y: number }];
  locPos: [{ x: number; y: number }, { x: number; y: number }];
  deckPos: [{ x: number; y: number }, { x: number; y: number }];
  hopePos: [{ x: number; y: number }, { x: number; y: number }];
  endBtn: { x: number; y: number; w: number; h: number };
  menuBtn: { x: number; y: number; w: number; h: number };
  unitStep: number;
}

/** W is the full canvas width; insetL/insetR keep play pieces clear of the camera cut-out and home indicator. */
export function makeLayout(W: number, insetL = 0, insetR = 0): Layout {
  const matL = 30 + insetL, matR = W - 118 - insetR, matT = 100, matB = 282;
  const boardCx = (matL + matR) / 2;
  const cx = boardCx;
  return {
    W, matL, matR, matT, matB, boardCx,
    // [player 0 (me), player 1 (foe)]
    rowY: [236, 146],
    heroPos: [{ x: cx, y: 318 }, { x: cx, y: 50 }],
    powerPos: [{ x: cx + 74, y: 322 }, { x: cx + 74, y: 46 }],
    locPos: [{ x: cx - 80, y: 320 }, { x: cx - 80, y: 48 }],
    deckPos: [{ x: W - 56 - insetR, y: 288 }, { x: W - 56 - insetR, y: 96 }],
    hopePos: [{ x: 14 + insetL, y: 380 }, { x: W - 250 - insetR, y: 22 }],
    endBtn: { x: W - 106 - insetR, y: 172, w: 96, h: 40 },
    menuBtn: { x: 10 + insetL, y: 10, w: 56, h: 26 },
    unitStep: Math.min(76, (matR - matL - 16) / 7),
  };
}

export function unitXY(L: Layout, p: PlayerId, i: number, n: number, gapAt: number | null = null) {
  // with a gap (where a dragged card would land) the row spreads as if it had n+1 units
  const count = gapAt === null ? n : n + 1;
  const slot = gapAt !== null && i >= gapAt ? i + 1 : i;
  return { x: L.boardCx + (slot - (count - 1) / 2) * L.unitStep, y: L.rowY[p] };
}

/** Board index a card dropped at x would be inserted at. */
export function insertIndex(L: Layout, x: number, n: number) {
  for (let i = 0; i < n; i++) if (x < L.boardCx + (i - (n - 1) / 2) * L.unitStep) return i;
  return n;
}

/** My hand: a gentle fan along the bottom edge, mostly below the screen; the focused card rises. */
export function handXY(L: Layout, i: number, n: number) {
  const span = Math.min(L.W * 0.5, 70 * n);
  const step = n > 1 ? Math.min(62, span / (n - 1)) : 0;
  const off = i - (n - 1) / 2;
  return { x: L.boardCx + 40 + off * step, y: H + 8 + Math.abs(off) * Math.abs(off) * 1.6, r: off * 3.2 };
}
export function foeHandXY(L: Layout, i: number, n: number) {
  const off = i - (n - 1) / 2;
  return { x: L.matL + 120 + off * 22, y: -8 + Math.abs(off) * 0.8, r: 180 - off * 4 };
}
