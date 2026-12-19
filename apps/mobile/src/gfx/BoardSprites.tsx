// Battlefield pieces, each drawn in its own unit box with the origin at its centre.
import { memo } from 'react';
import {
  Circle, Group, Image, Path, RadialGradient, Skia, vec, BlurMask, ColorMatrix,
} from '@shopify/react-native-skia';
import { card, hero, artKeyOfCard, artKeyOfHero, isMono, type Unit, type Faction } from '../game/shared';
import { useSkImage, artMod, uiMod } from './images';
import { Art } from './Art';
import { Num, Txt } from './text';
import { Baked } from './bake';
import { HERO_PORTRAIT, HERO_SIZE, PAD, POWER_SIZE, TOKEN, TOKEN_H, TOKEN_W, LOC_OVAL, LOC_W, LOC_H } from './geometry';

const padded = (w: number, h: number) => ({ x: -PAD, y: -PAD, width: w + PAD * 2, height: h + PAD * 2 });

// ── unit token (112×140) ─────────────────────────────────────
export const unitFrameKey = (u: Unit) => {
  const c = card(u.cardId);
  return `token_${c.faction}_${c.rarity}${u.keywords.includes('guard') ? '_guard' : ''}`;
};
export const UnitSprite = memo(function UnitSprite({ u, ready, targetable, aimed }: {
  u: Unit; ready?: boolean; targetable?: boolean; aimed?: boolean;
}) {
  const c = card(u.cardId);
  const guard = u.keywords.includes('guard');
  const shape = guard ? TOKEN.guard : TOKEN.arch;
  const frame = useSkImage(uiMod(unitFrameKey(u)));
  const art = useSkImage(artMod(artKeyOfCard(u.cardId)));
  const atkColor = u.atk > (c.attack ?? 0) ? '#9dffab' : u.atk < (c.attack ?? 0) ? '#ffb6a6' : '#fff';
  const hpColor = u.hp < u.maxHp ? '#ff9a88' : u.maxHp > (c.health ?? 0) ? '#9dffab' : '#fff';
  const stealth = u.keywords.includes('stealth');
  const ward = u.keywords.includes('ward');
  const glow = aimed ? '#ffd76a' : targetable ? '#ff5a3a' : ready ? '#7dff8a' : null;
  const asleep = u.sleeping && !u.keywords.includes('charge') && !u.keywords.includes('rush');
  const faceKey = `${unitKey(u)}|${asleep ? 1 : 0}`;
  const face = (
    <Group>
      <Group clip={shape} opacity={stealth ? 0.6 : 1}>
        <Art image={art} x={0} y={0} width={TOKEN_W} height={TOKEN_H} pos={c.artPos} mono={isMono(artKeyOfCard(u.cardId))} />
        {u.stunned && <Path path={shape} color="#6ab6ff" opacity={0.35} />}
      </Group>
      {frame && <Image image={frame} {...padded(TOKEN_W, TOKEN_H)} fit="fill" />}
      {ward && <Path path={shape} color="#ffe9a0" style="stroke" strokeWidth={4} opacity={0.85}><BlurMask blur={4} style="solid" /></Path>}
      {u.stunned && <Txt x={0} y={58} centerY text="기절" size={16} width={TOKEN_W} weight={800} color="#dff1ff" stroke={{ color: '#0a2a4a', width: 3 }} />}
      {asleep && <Txt x={60} y={30} centerY text="z z" size={14} width={40} weight={800} color="#f3e8c8" stroke={{ color: '#000a', width: 2.5 }} />}
      <Num cx={12} cy={126.5} value={u.atk} size={17} color={atkColor} />
      <Num cx={100} cy={123} value={Math.max(0, u.hp)} size={17} color={hpColor} />
    </Group>
  );
  return (
    <Group transform={[{ translateX: -TOKEN_W / 2 }, { translateY: -TOKEN_H / 2 }]}>
      {/* contact shadow on the mat, and the ready/target glow: blurred once, reused (see bake.tsx) */}
      <Baked id={`ushadow${guard ? 'g' : 'a'}`} make={() => ({ x: -24, y: -24, w: TOKEN_W + 48, h: TOKEN_H + 48, element:
        <Path path={shape} color="#000" opacity={0.75} transform={[{ translateY: 7 }]}><BlurMask blur={7} style="normal" /></Path> })} />
      {glow && <Baked id={`uglow${guard ? 'g' : 'a'}${glow}`} make={() => ({ x: -24, y: -24, w: TOKEN_W + 48, h: TOKEN_H + 48, element:
        <Path path={shape} color={glow} style="stroke" strokeWidth={9} opacity={0.9}><BlurMask blur={8} style="normal" /></Path> })} />}
      {frame && art
        ? <Baked id={`unit:${faceKey}`} make={() => ({ x: -PAD - 6, y: -PAD - 6, w: TOKEN_W + PAD * 2 + 12, h: TOKEN_H + PAD * 2 + 12, element: face })} fallback={face} />
        : face}
    </Group>
  );
}, (a, b) => a.ready === b.ready && a.targetable === b.targetable && a.aimed === b.aimed && unitKey(a.u) === unitKey(b.u));

/** Everything a unit token shows; snapshots are fresh objects every event, so compare by value. */
const unitKey = (u: Unit) => `${u.cardId}|${u.atk}|${u.hp}|${u.maxHp}|${[...u.keywords].sort().join(',')}|${u.stunned ? 1 : 0}|${u.sleeping ? 1 : 0}`;

// ── hero medallion (170×170) ────────────────────────────────
export const HeroSprite = memo(function HeroSprite({ heroId, side, hp, maxHp, armor, corruption = 0, targetable, aimed }: {
  heroId: string; side: 'me' | 'foe'; hp: number; maxHp: number; armor: number; corruption?: number; targetable?: boolean; aimed?: boolean;
}) {
  const h = hero(heroId);
  const frame = useSkImage(uiMod(`hero_${h.faction}_${side}`));
  const key = artKeyOfHero(heroId);
  const art = useSkImage(artMod(key));
  const glow = aimed ? '#ffd76a' : targetable ? '#ff5a3a' : null;
  const face = (
    <Group>
      <Group clip={HERO_PORTRAIT}>
        <Art image={art} x={17} y={17} width={136} height={136} pos={h.artPos ?? 'center 25%'} mono={isMono(key)} />
        {/* inner shadow of the medallion */}
        <Circle cx={85} cy={85} r={74} color="#000" style="stroke" strokeWidth={14} opacity={0.6}><BlurMask blur={8} style="normal" /></Circle>
      </Group>
      {frame && <Image image={frame} {...padded(HERO_SIZE, HERO_SIZE)} fit="fill" />}
      <Txt x={15} y={side === 'me' ? 10 : 160} centerY text={h.name} size={13} width={140} weight={800} color="#f6e8c2"
        stroke={{ color: '#000a', width: 2.2 }} letterSpacing={0.6} />
      <Num cx={150} cy={135} value={hp} size={22} color={hp < maxHp ? '#ffd3cc' : '#fff'} />
      {armor > 0 && <ArmorBadge x={20} y={132} value={armor} />}
      {corruption > 0 && <CorruptionRing value={corruption} />}
    </Group>
  );
  return (
    <Group transform={[{ translateX: -HERO_SIZE / 2 }, { translateY: -HERO_SIZE / 2 }]}>
      <Baked id="hshadow" make={() => ({ x: -20, y: -14, w: 210, h: 214, element:
        <Circle cx={85} cy={92} r={76} color="#000" opacity={0.7}><BlurMask blur={10} style="normal" /></Circle> })} />
      {glow && <Baked id={`hglow${glow}`} make={() => ({ x: -24, y: -24, w: 218, h: 218, element:
        <Circle cx={85} cy={85} r={80} color={glow} style="stroke" strokeWidth={10}><BlurMask blur={10} style="normal" /></Circle> })} />}
      {frame && art
        ? <Baked id={`hero:${heroId}:${side}:${hp}:${maxHp}:${armor}:${corruption}`} make={() => ({ x: -PAD - 10, y: -PAD - 10, w: HERO_SIZE + PAD * 2 + 20, h: HERO_SIZE + PAD * 2 + 20, element: face })} fallback={face} />
        : face}
    </Group>
  );
});

/** 타락: a violet arc creeping round the medallion (full circle = the Ring takes its bearer), with the count. */
function CorruptionRing({ value }: { value: number }) {
  const frac = Math.min(1, value / 10);
  const arc = Skia.PathBuilder.Make().addArc(Skia.XYWHRect(85 - 84, 85 - 84, 168, 168), -90, 360 * frac).detach();
  return (
    <Group>
      <Path path={arc} color="#b070ff" style="stroke" strokeWidth={10} strokeCap="round" opacity={0.3} />
      <Path path={arc} color="#d8b4ff" style="stroke" strokeWidth={3.2} strokeCap="round" />
      <Circle cx={22} cy={40} r={15} color="#2a0f40" />
      <Circle cx={22} cy={40} r={15} color="#b070ff" style="stroke" strokeWidth={2} />
      <Num cx={22} cy={40.5} value={value} size={15} color="#e8d4ff" />
    </Group>
  );
}

const ARMOR = Skia.Path.MakeFromSVGString('M0 -16L14 -10V0C14 9 8 14 0 18C-8 14 -14 9 -14 0V-10Z')!;
const ARMOR_IN = Skia.Path.MakeFromSVGString('M0 -11L9 -7V0C9 6 5 10 0 13C-5 10 -9 6 -9 0V-7Z')!;
function ArmorBadge({ x, y, value }: { x: number; y: number; value: number }) {
  return (
    <Group transform={[{ translateX: x }, { translateY: y }, { scale: 1.3 }]}>
      <Path path={ARMOR} color="#000" opacity={0.55} transform={[{ translateY: 2 }]} />
      <Path path={ARMOR} color="#b4b8be" />
      <Path path={ARMOR} color="#1a1008" style="stroke" strokeWidth={1} />
      <Path path={ARMOR_IN} color="#5a5e66" />
      <Num cx={0} cy={1} value={value} size={13} />
    </Group>
  );
}

// ── hero power coin (78×78) ─────────────────────────────────
export const PowerSprite = memo(function PowerSprite({ faction, cost, name, used, usable }: {
  faction: Faction; cost: number; name: string; used: boolean; usable: boolean;
}) {
  const frame = useSkImage(uiMod(`power_${faction}`));
  const emblem = useSkImage(uiMod(`emblem_${faction}`));
  const es = 0.42;
  const face = (
    <Group>
      <Circle cx={39} cy={39} r={31}>
        <RadialGradient c={vec(33, 30)} r={40} colors={used ? ['#4a4038', '#141008'] : ['#6b4a22', '#1a0e04']} />
      </Circle>
      {emblem && !used && (
        <Image image={emblem} x={39 - (50 + PAD) * es} y={39 - (50 + PAD) * es} width={(100 + PAD * 2) * es} height={(100 + PAD * 2) * es} fit="fill">
          <ColorMatrix matrix={[0, 0, 0, 0, 0.95, 0, 0, 0, 0, 0.8, 0, 0, 0, 0, 0.45, 0, 0, 0, 1, 0]} />
        </Image>
      )}
      {used && <Txt x={9} y={39} centerY text="사용함" size={11} width={60} weight={800} color="#b8a888" />}
      {frame && <Image image={frame} {...padded(POWER_SIZE, POWER_SIZE)} fit="fill" />}
      <Txt x={4} y={78} centerY text={name} size={8.5} width={70} weight={800} color="#f6e8c2" stroke={{ color: '#000a', width: 1.6 }} />
      <Num cx={39} cy={1.5} value={cost} size={15} />
    </Group>
  );
  return (
    <Group transform={[{ translateX: -POWER_SIZE / 2 }, { translateY: -POWER_SIZE / 2 }]}>
      <Baked id="pshadow" make={() => ({ x: -16, y: -12, w: 110, h: 110, element:
        <Circle cx={39} cy={43} r={36} color="#000" opacity={0.65}><BlurMask blur={6} style="normal" /></Circle> })} />
      {usable && <Baked id="pglow" make={() => ({ x: -20, y: -20, w: 118, h: 118, element:
        <Circle cx={39} cy={39} r={37} color="#7dff8a" style="stroke" strokeWidth={6}><BlurMask blur={7} style="normal" /></Circle> })} />}
      {frame && emblem
        ? <Baked id={`power:${faction}:${cost}:${name}:${used ? 1 : 0}`} make={() => ({ x: -PAD - 6, y: -PAD - 10, w: POWER_SIZE + PAD * 2 + 12, h: POWER_SIZE + PAD * 2 + 22, element: face })} fallback={face} />
        : face}
    </Group>
  );
});

// ── location (96×116) ───────────────────────────────────────
export const LocationSprite = memo(function LocationSprite({ cardId, turns }: { cardId: string; turns: number }) {
  const c = card(cardId);
  const frame = useSkImage(uiMod(`location_${c.faction}`));
  const art = useSkImage(artMod(artKeyOfCard(cardId)));
  return (
    <Group transform={[{ translateX: -LOC_W / 2 }, { translateY: -LOC_H / 2 }]}>
      <Baked id="lshadow" make={() => ({ x: -18, y: -18, w: LOC_W + 36, h: LOC_H + 40, element:
        <Path path={LOC_OVAL} color="#000" opacity={0.6} transform={[{ translateY: 5 }]}><BlurMask blur={6} style="normal" /></Path> })} />
      <Group clip={LOC_OVAL}>
        <Art image={art} x={0} y={0} width={LOC_W} height={LOC_H} pos={c.artPos} mono={isMono(artKeyOfCard(cardId))} />
      </Group>
      {frame && <Image image={frame} {...padded(LOC_W, LOC_H)} fit="fill" />}
      <Num cx={84} cy={14.5} value={turns} size={12} />
    </Group>
  );
});

// ── card back (150×210) ─────────────────────────────────────
export const CardBackSprite = memo(function CardBackSprite() {
  const img = useSkImage(uiMod('card_back'));
  return img ? <Image image={img} x={-75 - PAD} y={-105 - PAD} width={150 + PAD * 2} height={210 + PAD * 2} fit="fill" /> : null;
});

// ── hope gem ────────────────────────────────────────────────
const star8 = (r1: number, r2: number) => {
  const p = Skia.PathBuilder.Make();
  for (let i = 0; i < 16; i++) {
    const r = i % 2 ? r2 : r1; const a = (Math.PI / 8) * i - Math.PI / 2;
    if (i === 0) p.moveTo(Math.cos(a) * r, Math.sin(a) * r); else p.lineTo(Math.cos(a) * r, Math.sin(a) * r);
  }
  p.close();
  return p.detach();
};
const STAR = star8(10, 5);
export function HopeGem({ x, y, lit, open, size = 1 }: { x: number; y: number; lit: boolean; open: boolean; size?: number }) {
  return (
    <Group transform={[{ translateX: x }, { translateY: y }, { scale: size }]} opacity={lit ? 1 : open ? 0.45 : 0.16}>
      {lit && <Baked id="gemglow" make={() => ({ x: -22, y: -22, w: 44, h: 44, element:
        <Circle cx={0} cy={0} r={9} color="#7fc3ff" opacity={0.6}><BlurMask blur={6} style="normal" /></Circle> })} />}
      <Path path={STAR}>
        <RadialGradient c={vec(-2, -3)} r={12} colors={lit ? ['#ffffff', '#bfe3ff', '#2f6fb5', '#0f2a4d'] : ['#7a8898', '#2a3440']} />
      </Path>
      <Path path={STAR} color="#e8f4ff" style="stroke" strokeWidth={0.6} opacity={0.7} />
    </Group>
  );
}
