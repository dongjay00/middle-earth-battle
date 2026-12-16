// 대열 (formation) cards: units whose effect depends on where they are placed on the board.
import type { CardDef, EffectCtx, Unit } from './types';
import { CARDS, buff, giveKeyword, heal, unitRef, dealDamage, draw, tribeOf, emit } from './ops';

function def(c: Omit<CardDef, 'positional'>) {
  CARDS[c.id] = { ...c, positional: true } as CardDef;
}

/** The friendly units directly left and right of this one. */
export function sides(ctx: EffectCtx): Unit[] {
  const u = ctx.self;
  if (!u) return [];
  const b = ctx.s.players[u.owner].board;
  const i = b.indexOf(u);
  if (i < 0) return [];
  return [b[i - 1], b[i + 1]].filter(Boolean) as Unit[];
}
/** Both neighbours exist: the unit was placed between two allies. */
const between = (ctx: EffectCtx) => sides(ctx).length === 2;
/** Leftmost or rightmost slot of its row. */
const onEdge = (ctx: EffectCtx) => {
  const u = ctx.self!;
  const b = ctx.s.players[u.owner].board;
  const i = b.indexOf(u);
  return i === 0 || i === b.length - 1;
};
/** Neighbours of the slot a dead unit left behind (the units that closed the gap). */
const formerSides = (ctx: EffectCtx): Unit[] => {
  if (ctx.pos === undefined) return [];
  const b = ctx.s.players[ctx.me].board;
  return [b[ctx.pos - 1], b[ctx.pos]].filter(Boolean) as Unit[];
};
const glow = (ctx: EffectCtx) => emit(ctx.s, { t: 'aoe', player: ctx.me, style: 'light' });

// ── 곤도르 · 로한 ───────────────────────────────────────────
def({
  id: 'citadel_banner', name: '성채의 기수', type: 'unit', cost: 2, attack: 1, health: 3, faction: 'gondor', rarity: 'common', tribe: 'man',
  text: '대열 — 등장: 양옆 하수인에게 +1/+1을 부여합니다.', flavor: '백색 나무의 깃발 아래로 모여라.', art: 'minas_tirith',
  onPlay: (ctx) => sides(ctx).forEach((u) => buff(ctx.s, u, 1, 1)),
});
def({
  id: 'eored_captain', name: '에오레드 대장', type: 'unit', cost: 4, attack: 3, health: 4, faction: 'gondor', rarity: 'rare', tribe: 'man',
  text: '대열 — 등장: 두 하수인 사이에 놓으면 자신과 양옆 하수인이 +2/+0을 얻습니다.', flavor: '창을 흔들고 방패를 부숴라!', art: 'rohirrim_charge',
  onPlay: (ctx) => { if (!between(ctx)) return; glow(ctx); [ctx.self!, ...sides(ctx)].forEach((u) => buff(ctx.s, u, 2, 0)); },
});

// ── 요정 ───────────────────────────────────────────────────
def({
  id: 'galadhrim_line', name: '갈라드림 대열', type: 'unit', cost: 3, attack: 2, health: 4, faction: 'elves', rarity: 'common', tribe: 'elf',
  text: '대열 — 내 턴 종료 시: 양옆 하수인의 체력을 2 회복합니다.', flavor: '나무들 사이로 은빛 창끝이 늘어섰다.', art: 'lothlorien',
  onTurnEnd: (ctx) => sides(ctx).forEach((u) => heal(ctx.s, unitRef(u), 2)),
});
def({
  id: 'elrond_twins', name: '엘라단과 엘로히르', type: 'unit', cost: 4, attack: 3, health: 4, faction: 'elves', rarity: 'epic', tribe: 'elf',
  text: '대열 — 등장: 양옆 하수인에게 가호를 부여합니다.', flavor: '엘론드의 두 아들은 늘 나란히 말을 달렸다.', art: 'rivendell',
  onPlay: (ctx) => sides(ctx).forEach((u) => giveKeyword(ctx.s, u, 'ward')),
});

// ── 모르도르 ───────────────────────────────────────────────
def({
  id: 'slave_driver', name: '모르도르 노예 감독', type: 'unit', cost: 2, attack: 2, health: 3, faction: 'mordor', rarity: 'common', tribe: 'orc',
  text: '대열 — 등장: 양옆 하수인에게 1의 피해를 주고 +2/+0을 부여합니다.', flavor: '채찍 소리가 그치면 걸음도 그친다.', art: 'muster',
  onPlay: (ctx) => sides(ctx).forEach((u) => { dealDamage(ctx.s, unitRef(u), 1, unitRef(ctx.self!)); if (u.hp > 0) buff(ctx.s, u, 2, 0); }),
});
def({
  id: 'ungol_watcher', name: '키리스 웅골의 감시자', type: 'unit', cost: 3, attack: 1, health: 5, faction: 'mordor', rarity: 'rare',
  text: '대열 — 유언: 이 하수인이 있던 자리의 양옆 하수인에게 +2/+2를 부여합니다.', flavor: '세 얼굴의 돌기둥이 문을 지킨다.', art: 'minas_morgul',
  onDeath: (ctx) => formerSides(ctx).forEach((u) => buff(ctx.s, u, 2, 2)),
});

// ── 아이센가드 ─────────────────────────────────────────────
def({
  id: 'uruk_phalanx', name: '우루크하이 밀집대', type: 'unit', cost: 3, attack: 3, health: 3, faction: 'isengard', rarity: 'common', tribe: 'uruk',
  text: '대열 — 등장: 두 하수인 사이에 놓으면 +1/+2와 방패벽을 얻습니다.', flavor: '방패와 방패가 맞물려 강철 벽이 된다.', art: 'uruk_warrior',
  onPlay: (ctx) => { if (!between(ctx)) return; buff(ctx.s, ctx.self!, 1, 2); giveKeyword(ctx.s, ctx.self!, 'guard'); },
});

// ── 에레보르 ───────────────────────────────────────────────
def({
  id: 'shield_brothers', name: '에레보르 방패 형제', type: 'unit', cost: 3, attack: 2, health: 4, faction: 'dwarves', rarity: 'common', tribe: 'dwarf',
  text: '대열 — 등장: 양옆 하수인에게 방패벽을 부여합니다.', flavor: '형제의 방패는 곧 내 방패다.', art: 'erebor_guard',
  onPlay: (ctx) => sides(ctx).forEach((u) => giveKeyword(ctx.s, u, 'guard')),
});
def({
  id: 'khazad_drummer', name: '카잣둠의 북잡이', type: 'unit', cost: 2, attack: 1, health: 3, faction: 'dwarves', rarity: 'rare', tribe: 'dwarf',
  text: '대열 — 내 턴 종료 시: 양옆 하수인에게 +1/+0을 부여합니다.', flavor: '깊은 곳에서 북소리가 울린다. 둥, 둥.', art: 'dwarf_song',
  onTurnEnd: (ctx) => sides(ctx).forEach((u) => buff(ctx.s, u, 1, 0)),
});

// ── 샤이어 ─────────────────────────────────────────────────
def({
  id: 'party_host', name: '잔치의 주인', type: 'unit', cost: 3, attack: 2, health: 3, faction: 'shire', rarity: 'rare', tribe: 'hobbit',
  text: '대열 — 등장: 양옆의 호빗 하나당 카드를 1장 뽑습니다.', flavor: '생일 잔치에는 이웃이 가까울수록 좋다.', art: 'green_dragon',
  onPlay: (ctx) => { const n = sides(ctx).filter((u) => tribeOf(u) === 'hobbit').length; if (n) draw(ctx.s, ctx.me, n); },
});
def({
  id: 'hobbit_hedge', name: '울타리 너머 이웃', type: 'unit', cost: 1, attack: 1, health: 2, faction: 'shire', rarity: 'common', tribe: 'hobbit',
  text: '대열 — 등장: 두 하수인 사이에 놓으면 +1/+1을 얻습니다.', flavor: '울타리 사이로 소문은 금세 퍼진다.', art: 'hobbit_hole',
  onPlay: (ctx) => { if (between(ctx)) buff(ctx.s, ctx.self!, 1, 1); },
});

// ── 중립 ───────────────────────────────────────────────────
def({
  id: 'border_ranger', name: '변경의 순찰자', type: 'unit', cost: 2, attack: 2, health: 3, faction: 'neutral', rarity: 'common', tribe: 'man',
  text: '대열 — 등장: 맨 끝에 놓으면 은신을 얻습니다.', flavor: '경계의 그늘에서 그들은 말없이 지켜본다.', art: 'dunedain',
  onPlay: (ctx) => { if (onEdge(ctx)) giveKeyword(ctx.s, ctx.self!, 'stealth'); },
});
