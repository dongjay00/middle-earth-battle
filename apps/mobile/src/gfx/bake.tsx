// Baking: draw something expensive (blurs, shadows, the whole static board) once into an image, then draw that
// image every frame instead. Blur filters are re-evaluated on every frame a canvas redraws, and the battle canvas
// redraws on every frame anything animates, so un-baked blurs were the main cause of dropped frames.
//
// Baked elements are drawn by a separate offscreen renderer: they must not use hooks (pass decoded images in).
import { useEffect, useReducer, type ReactElement } from 'react';
import { PixelRatio } from 'react-native';
import { drawAsImage, Group, Image, type SkImage } from '@shopify/react-native-skia';

const cache = new Map<string, SkImage | 'pending'>();
/** Least-recently-used images beyond this count are dropped (units re-bake on every stat change). */
const MAX_IMAGES = 64;
function touch(key: string, v: SkImage | 'pending') { cache.delete(key); cache.set(key, v); }
function evict() {
  for (const [k, v] of cache) {
    if (cache.size <= MAX_IMAGES) break;
    if (v !== 'pending') { cache.delete(k); specs.delete(k); }
  }
}
const listeners = new Set<() => void>();

/** Pixels per design unit for baked art: sharp on any phone (design units are ~1pt). */
export const BAKE_DENSITY = Math.min(4, Math.max(2, PixelRatio.get()));

export interface BakeSpec { element: ReactElement; x: number; y: number; w: number; h: number; density?: number }

/** The baked image for `key`, or null on the first frames while it is being drawn. */
export function useBaked(key: string, make: () => BakeSpec): { img: SkImage | null; spec: BakeSpec | null } {
  const [, tick] = useReducer((n: number) => n + 1, 0);
  useEffect(() => { listeners.add(tick); return () => { listeners.delete(tick); }; }, []);
  // start baking after the frame is committed (render functions must stay pure); runs after every render so an
  // image that was evicted while on screen is simply baked again
  useEffect(() => {
    if (cache.has(key)) return;
    cache.set(key, 'pending');
    const spec = make();
    specs.set(key, spec);
    const d = spec.density ?? BAKE_DENSITY;
    drawAsImage(
      <Group transform={[{ scale: d }, { translateX: -spec.x }, { translateY: -spec.y }]}>{spec.element}</Group>,
      { width: Math.ceil(spec.w * d), height: Math.ceil(spec.h * d) },
    ).then((img) => {
      // a raster copy is safe to draw from any canvas/context (the offscreen surface may be GPU-backed)
      const ready = img ? img.makeNonTextureImage() ?? img : null;
      if (ready) { touch(key, ready); evict(); listeners.forEach((f) => f()); } else cache.delete(key);
    }).catch(() => cache.delete(key));
  });
  const hit = cache.get(key);
  if (hit && hit !== 'pending') { touch(key, hit); return { img: hit, spec: specs.get(key) ?? null }; }
  return { img: null, spec: null };
}
const specs = new Map<string, BakeSpec>();

/** Draws a baked element in place (same coordinates as if it were drawn live). */
export function Baked({ id, make, opacity, fallback = null }: { id: string; make: () => BakeSpec; opacity?: number; fallback?: ReactElement | null }) {
  const { img, spec } = useBaked(id, make);
  if (!img || !spec) return fallback;
  return <Image image={img} x={spec.x} y={spec.y} width={spec.w} height={spec.h} fit="fill" opacity={opacity} />;
}
