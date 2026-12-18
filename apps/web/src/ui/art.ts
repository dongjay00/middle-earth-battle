import { CARDS, HEROES } from '@meb/core/engine/ops';

export interface Credit { title: string; artist: string; license: string; source: string; mono?: boolean; }
let CREDITS: Record<string, Credit> = {};

export async function loadCredits() {
  try {
    const r = await fetch('./art/credits.json');
    CREDITS = await r.json();
  } catch { CREDITS = {}; }
  return CREDITS;
}
export const credits = () => CREDITS;

export const artUrl = (key: string) => `./art/${key}.jpg`;
export const cardArt = (cardId: string) => artUrl(CARDS[cardId]?.art ?? cardId);
export const heroArt = (heroId: string) => artUrl(HEROES[heroId]?.art ?? 'hero_' + heroId);
/** Engravings/line art blend into parchment; colour paintings keep their colour. */
export const isMono = (key: string) => !!CREDITS[key]?.mono;
export const cardArtKey = (cardId: string) => CARDS[cardId]?.art ?? cardId;

/** Preload a list of images so the battle never pops in. */
export function preload(keys: string[]) {
  return Promise.all(keys.map((k) => new Promise<void>((res) => {
    const i = new Image(); i.onload = () => res(); i.onerror = () => res(); i.src = artUrl(k);
  })));
}
