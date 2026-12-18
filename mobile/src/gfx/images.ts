// Decoded Skia images, shared by every sprite. Battles preload what they need so nothing pops in mid-animation.
import { useEffect, useState } from 'react';
import { Skia, type SkImage } from '@shopify/react-native-skia';
import { Asset } from 'expo-asset';
import { ART, TEX, UI } from '../assets/registry';

const cache = new Map<number, SkImage>();
const pending = new Map<number, Promise<SkImage | null>>();

export function loadModule(mod: number | undefined): Promise<SkImage | null> {
  if (mod === undefined) return Promise.resolve(null);
  const hit = cache.get(mod);
  if (hit) return Promise.resolve(hit);
  let p = pending.get(mod);
  if (!p) {
    p = (async () => {
      try {
        const [asset] = await Asset.loadAsync(mod);
        const data = await Skia.Data.fromURI(asset.localUri ?? asset.uri);
        const img = Skia.Image.MakeImageFromEncoded(data);
        if (img) cache.set(mod, img);
        return img;
      } catch {
        return null;
      } finally {
        pending.delete(mod);
      }
    })();
    pending.set(mod, p);
  }
  return p;
}

export const artMod = (key: string) => ART[key] ?? ART['hope_spark'];
export const uiMod = (key: string) => UI[key];
export const texMod = (key: string) => TEX[key];

export function peek(mod: number | undefined) {
  return mod === undefined ? null : cache.get(mod) ?? null;
}

/** Image for a module; null until decoded (preloaded images are available on the first render). */
export function useSkImage(mod: number | undefined): SkImage | null {
  const [img, setImg] = useState<SkImage | null>(() => peek(mod));
  useEffect(() => {
    let live = true;
    const now = peek(mod);
    if (now) { setImg(now); return; }
    loadModule(mod).then((i) => { if (live) setImg(i); });
    return () => { live = false; };
  }, [mod]);
  return img;
}

export const preload = (mods: (number | undefined)[]) => Promise.all(mods.map(loadModule));
