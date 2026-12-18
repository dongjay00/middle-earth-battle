// Shapes and anchor points shared with the web frames (src/ui/CardFrame.tsx), in the same units:
// cards 150×210, board tokens 112×140, hero medallions 170×170, power coins 78×78, locations 96×116.
import { Skia } from '@shopify/react-native-skia';
import type { CardType } from '../game/shared';

/** Exported frame PNGs carry this much transparent margin (units) on every side: see web src/ui/AppExport.tsx. */
export const PAD = 12;

const path = (d: string) => Skia.Path.MakeFromSVGString(d)!;

export const CARD_W = 150, CARD_H = 210;
export const WINDOW: Record<CardType, ReturnType<typeof path>> = {
  unit: path('M15 113V50C15 25 42 13 75 13C108 13 135 25 135 50V113Z'),
  spell: path('M27 13H123Q124 24 135 25V101Q124 102 123 113H27Q26 102 15 101V25Q26 24 27 13Z'),
  location: path('M15 63C15 32 42 13 75 13C108 13 135 32 135 63C135 94 108 113 75 113C42 113 15 94 15 63Z'),
};
/** Baseline of the curved name ribbon. */
export const NAME_PATH = path('M10 125C45 119.5 105 119.5 140 125');

export const TOKEN_W = 112, TOKEN_H = 140;
export const TOKEN = {
  arch: path('M8 132V48C8 22 30 8 56 8C82 8 104 22 104 48V132Z'),
  guard: path('M7 9H105V66C105 101 84 121 56 133C28 121 7 101 7 66Z'),
};

export const HERO_SIZE = 170;
export const HERO_PORTRAIT = Skia.PathBuilder.Make().addCircle(85, 85, 68).detach();
export const POWER_SIZE = 78;
export const POWER_PORTRAIT = Skia.PathBuilder.Make().addCircle(39, 39, 31).detach();
export const LOC_W = 96, LOC_H = 116;
export const LOC_OVAL = path('M48 6C72 6 90 28 90 58C90 88 72 110 48 110C24 110 6 88 6 58C6 28 24 6 48 6Z');

/** CSS-like object-position ('center 30%', '50% 20%') → focal fractions. */
export function focal(pos?: string): [number, number] {
  const parts = (pos ?? 'center 30%').split(/\s+/);
  const f = (s: string | undefined, d: number) => {
    if (!s) return d;
    if (s === 'center') return 0.5;
    if (s === 'top' || s === 'left') return 0;
    if (s === 'bottom' || s === 'right') return 1;
    const n = parseFloat(s);
    return Number.isFinite(n) ? n / 100 : d;
  };
  return [f(parts[0], 0.5), f(parts[1], 0.3)];
}
