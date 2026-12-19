// A full card in card units (150×210, origin top-left). Layers, bottom to top, as on the web:
// vellum → illustration (clipped to the art window) → metal frame → faction watermark → text and numbers.
import { memo } from 'react';
import { Group, Image, RoundedRect, Shadow } from '@shopify/react-native-skia';
import { Baked } from './bake';
import { card, artKeyOfCard, isMono, TRIBE_NAME, TYPE_NAME, FACTION_NAME, KEYWORDS } from '../game/shared';
import { useSkImage, artMod, uiMod } from './images';
import { Art } from './Art';
import { Num, Txt } from './text';
import { CARD_H, CARD_W, PAD, WINDOW } from './geometry';

export const cardFrameKey = (cardId: string) => {
  const c = card(cardId);
  return `frame_${c.type}_${c.faction}_${c.rarity}`;
};
/** Every image a card needs (for preloading). */
export const cardImageMods = (cardId: string) => {
  const c = card(cardId);
  return [uiMod(cardFrameKey(cardId)), uiMod(`vellum_${c.faction}`), uiMod(`emblem_${c.faction}`), artMod(artKeyOfCard(cardId))];
};

const FULL = { x: -PAD, y: -PAD, width: CARD_W + PAD * 2, height: CARD_H + PAD * 2 };

export const CardSprite = memo(function CardSprite({ cardId, cost, dim, shadow = true, bake = true }: {
  cardId: string; cost?: number; dim?: boolean; shadow?: boolean;
  /** Draw the finished card from a cached image (battle: dozens of text runs per card per frame otherwise). */
  bake?: boolean;
}) {
  const c = card(cardId);
  const vellum = useSkImage(uiMod(`vellum_${c.faction}`));
  const frame = useSkImage(uiMod(cardFrameKey(cardId)));
  const emblem = useSkImage(uiMod(`emblem_${c.faction}`));
  const art = useSkImage(artMod(artKeyOfCard(cardId)));
  const shown = cost ?? c.cost;
  const costColor = shown < c.cost ? '#9dffab' : shown > c.cost ? '#ffab9d' : '#fff';
  const plaque = c.type === 'unit' ? (c.tribe ? TRIBE_NAME[c.tribe] : FACTION_NAME[c.faction]) : TYPE_NAME[c.type];
  const nameSize = c.name.length > 9 ? 10 : c.name.length > 7 ? 11 : 12.5;
  const es = 44 / 100; // emblem drawn 44 units wide (PNG is 100 + padding)
  const face = (
    <Group>
      {vellum && <Image image={vellum} {...FULL} fit="fill" />}
      <Group clip={WINDOW[c.type]}>
        <Art image={art} x={15} y={13} width={120} height={100} pos={c.artPos} mono={isMono(artKeyOfCard(cardId))} />
      </Group>
      {frame && <Image image={frame} {...FULL} fit="fill" />}
      {emblem && <Image image={emblem} x={75 - 50 * es - PAD * es} y={143 - PAD * es} width={(100 + PAD * 2) * es} height={(100 + PAD * 2) * es} fit="fill" opacity={0.1} />}
      <Txt x={8} y={121} centerY text={c.name} size={nameSize} width={134} weight={800} color="#f6e8c2"
        stroke={{ color: '#000a', width: 1.8 }} letterSpacing={0.5} />
      <Txt x={16} y={166} centerY text={c.text} size={9.4} width={118} lineHeight={1.25} color="#241608" bold={KEYWORDS} />
      <Txt x={45} y={200.5} centerY text={plaque} size={7.2} width={60} weight={700} color="#e8d6a8" letterSpacing={1} />
      <Num cx={16} cy={17.5} value={shown} size={18} color={costColor} />
      {c.type === 'unit' && <Num cx={16} cy={194.5} value={c.attack ?? 0} size={17} />}
      {c.type === 'unit' && <Num cx={134} cy={192} value={c.health ?? 0} size={17} />}
      {c.type === 'location' && <Num cx={134} cy={194.5} value={c.duration ?? 0} size={15} />}
    </Group>
  );
  return (
    <Group opacity={dim ? 0.55 : 1}>
      {shadow && <Baked id="cshadow" make={() => ({ x: -20, y: -16, w: CARD_W + 40, h: CARD_H + 44, element:
        <RoundedRect x={4} y={6} width={CARD_W - 8} height={CARD_H - 6} r={10} color="#000"><Shadow dx={0} dy={5} blur={7} color="#000c" shadowOnly /></RoundedRect> })} />}
      {bake && vellum && frame && emblem && art
        ? <Baked id={`card:${cardId}:${shown}`} make={() => ({ x: -PAD - 4, y: -PAD - 4, w: CARD_W + PAD * 2 + 8, h: CARD_H + PAD * 2 + 8, element: face })} fallback={face} />
        : face}
    </Group>
  );
});
