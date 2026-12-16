import type {
  CardDef, GameEvent, GameState, HeroDef, Keyword, PlayerId, Ref, StampedEvent, Unit, EffectCtx,
} from './types';

// ─── registries ──────────────────────────────────────────────
export const CARDS: Record<string, CardDef> = {};
export const HEROES: Record<string, HeroDef> = {};
export function card(id: string): CardDef {
  const c = CARDS[id];
  if (!c) throw new Error('unknown card ' + id);
  return c;
}
export function hero(id: string): HeroDef {
  const h = HEROES[id];
  if (!h) throw new Error('unknown hero ' + id);
  return h;
}

export const MAX_BOARD = 7;
export const MAX_HAND = 10;
export const CORRUPTION_MAX = 10;
export const CORRUPTION_DAMAGE = 8;

// ─── event recording ────────────────────────────────────────
let REC: StampedEvent[] | null = null;
export function startRecording() { REC = []; }
export function stopRecording(): StampedEvent[] { const r = REC ?? []; REC = null; return r; }
export function emit(s: GameState, ev: GameEvent) {
  if (REC) REC.push({ ev, after: clone(s) });
}
export function clone<T>(x: T): T { return structuredClone(x); }

// ─── rng (mulberry32) ───────────────────────────────────────
export function rand(s: GameState, n: number): number {
  let t = (s.rng = (s.rng + 0x6d2b79f5) | 0);
  t = Math.imul(t ^ (t >>> 15), t | 1);
  t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
  const r = ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  return Math.floor(r * n);
}
export function pick<T>(s: GameState, arr: T[]): T | undefined {
  if (!arr.length) return undefined;
  return arr[rand(s, arr.length)];
}
export function shuffle<T>(s: GameState, arr: T[]) {
  for (let i = arr.length - 1; i > 0; i--) {
    const j = rand(s, i + 1);
    [arr[i], arr[j]] = [arr[j], arr[i]];
  }
}

// ─── lookup helpers ─────────────────────────────────────────
export const other = (p: PlayerId): PlayerId => (p === 0 ? 1 : 0);
export const heroRef = (p: PlayerId): Ref => ({ kind: 'hero', player: p });
export const unitRef = (u: Unit): Ref => ({ kind: 'unit', uid: u.uid });

export function findUnit(s: GameState, uid: number): Unit | undefined {
  for (const p of s.players) {
    const u = p.board.find((x) => x.uid === uid);
    if (u) return u;
  }
  return undefined;
}
export function refOwner(s: GameState, r: Ref): PlayerId | undefined {
  if (r.kind === 'hero') return r.player;
  return findUnit(s, r.uid)?.owner;
}
export function refExists(s: GameState, r: Ref): boolean {
  return r.kind === 'hero' || !!findUnit(s, r.uid);
}
export function hasKw(u: Unit, k: Keyword) { return u.keywords.includes(k); }
export function units(s: GameState, p: PlayerId) { return s.players[p].board.filter((u) => u.hp > 0); }
export function allUnits(s: GameState) { return [...units(s, s.active), ...units(s, other(s.active))]; }
export function enemyChars(s: GameState, me: PlayerId): Ref[] {
  return [heroRef(other(me)), ...units(s, other(me)).map(unitRef)];
}
export function tribeOf(u: Unit) { return card(u.cardId).tribe; }

// ─── mutations ──────────────────────────────────────────────
export function newUid(s: GameState) { return s.nextUid++; }

export function dealDamage(s: GameState, target: Ref, amount: number, source?: Ref) {
  if (amount <= 0 || s.winner !== null) return;
  if (target.kind === 'hero') {
    const h = s.players[target.player].hero;
    const absorbed = Math.min(h.armor, amount);
    h.armor -= absorbed;
    h.hp -= amount - absorbed;
    emit(s, { t: 'damage', target, amount, source });
    return;
  }
  const u = findUnit(s, target.uid);
  if (!u || u.hp <= 0) return;
  if (hasKw(u, 'ward')) {
    u.keywords = u.keywords.filter((k) => k !== 'ward');
    emit(s, { t: 'damage', target, amount: 0, source, blocked: true });
    return;
  }
  u.hp -= amount;
  let poisoned = false;
  if (source?.kind === 'unit') {
    const su = findUnit(s, source.uid);
    if (su && hasKw(su, 'poison') && u.hp > 0) { u.hp = 0; poisoned = true; }
  }
  emit(s, { t: 'damage', target, amount, source });
  if (u.hp > 0 && !poisoned) {
    const def = card(u.cardId);
    if (def.onDamaged) def.onDamaged({ s, me: u.owner, self: u, cardId: u.cardId });
  }
}

export function heal(s: GameState, target: Ref, amount: number) {
  if (amount <= 0) return;
  if (target.kind === 'hero') {
    const h = s.players[target.player].hero;
    const n = Math.min(amount, h.maxHp - h.hp);
    if (n <= 0) return;
    h.hp += n;
    emit(s, { t: 'heal', target, amount: n });
    return;
  }
  const u = findUnit(s, target.uid);
  if (!u) return;
  const n = Math.min(amount, u.maxHp - u.hp);
  if (n <= 0) return;
  u.hp += n;
  emit(s, { t: 'heal', target, amount: n });
}

export function buff(s: GameState, u: Unit, atk: number, hp: number) {
  u.atk = Math.max(0, u.atk + atk);
  u.hp += hp;
  u.maxHp += hp;
  u.buffed = true;
  emit(s, { t: 'buff', uid: u.uid, atk, hp });
}

export function giveKeyword(s: GameState, u: Unit, kw: Keyword) {
  if (hasKw(u, kw)) return;
  u.keywords.push(kw);
  if (kw === 'charge' || kw === 'rush') { /* readiness evaluated live */ }
  emit(s, { t: 'keyword', uid: u.uid, kw });
}

export function stun(s: GameState, u: Unit) {
  u.stunned = true;
  emit(s, { t: 'stun', uid: u.uid });
}

export function gainArmor(s: GameState, p: PlayerId, n: number) {
  s.players[p].hero.armor += n;
  emit(s, { t: 'armor', player: p, amount: n });
}

export function makeUnit(s: GameState, p: PlayerId, cardId: string): Unit {
  const c = card(cardId);
  return {
    uid: newUid(s), cardId, owner: p,
    atk: c.attack ?? 0, hp: c.health ?? 1, maxHp: c.health ?? 1,
    keywords: [...(c.keywords ?? [])],
    sleeping: true, attacksMade: 0, stunned: false,
  };
}

export function summon(s: GameState, p: PlayerId, cardId: string, pos?: number): Unit | null {
  const board = s.players[p].board;
  if (board.length >= MAX_BOARD) return null;
  const u = makeUnit(s, p, cardId);
  const at = pos === undefined ? board.length : Math.max(0, Math.min(board.length, pos));
  board.splice(at, 0, u);
  emit(s, { t: 'summon', player: p, uid: u.uid, cardId });
  return u;
}

export function addToHand(s: GameState, p: PlayerId, cardId: string): boolean {
  const pl = s.players[p];
  if (pl.hand.length >= MAX_HAND) return false;
  const hc = { uid: newUid(s), cardId };
  pl.hand.push(hc);
  emit(s, { t: 'draw', player: p, uid: hc.uid });
  return true;
}

export function draw(s: GameState, p: PlayerId, n = 1) {
  const pl = s.players[p];
  for (let i = 0; i < n; i++) {
    if (s.winner !== null) return;
    const c = pl.deck.shift();
    if (!c) {
      pl.fatigue++;
      emit(s, { t: 'fatigue', player: p, amount: pl.fatigue });
      dealDamage(s, heroRef(p), pl.fatigue);
      continue;
    }
    if (pl.hand.length >= MAX_HAND) {
      emit(s, { t: 'draw', player: p, uid: c.uid, burned: true });
      continue;
    }
    pl.hand.push(c);
    emit(s, { t: 'draw', player: p, uid: c.uid });
  }
}

export function destroy(s: GameState, u: Unit) {
  u.hp = Math.min(u.hp, 0);
  u.keywords = u.keywords.filter((k) => k !== 'ward');
}

export function addCorruption(s: GameState, p: PlayerId, n: number) {
  if (n <= 0) return;
  const pl = s.players[p];
  pl.corruption += n;
  emit(s, { t: 'corruption', player: p, amount: n, total: Math.min(pl.corruption, CORRUPTION_MAX) });
  if (pl.corruption >= CORRUPTION_MAX) {
    pl.corruption = 0;
    emit(s, { t: 'corrupted', player: p });
    dealDamage(s, heroRef(p), CORRUPTION_DAMAGE);
  }
}

export function bounce(s: GameState, u: Unit) {
  const pl = s.players[u.owner];
  const i = pl.board.indexOf(u);
  if (i < 0) return;
  pl.board.splice(i, 1);
  emit(s, { t: 'bounce', uid: u.uid, player: u.owner });
  if (pl.hand.length < MAX_HAND) pl.hand.push({ uid: newUid(s), cardId: u.cardId });
}

export function steal(s: GameState, u: Unit, to: PlayerId) {
  const from = u.owner;
  if (from === to) return;
  const dst = s.players[to].board;
  if (dst.length >= MAX_BOARD) { destroy(s, u); return; }
  const src = s.players[from].board;
  src.splice(src.indexOf(u), 1);
  u.owner = to;
  u.sleeping = true;
  u.attacksMade = 0;
  dst.push(u);
  emit(s, { t: 'steal', uid: u.uid, from });
}

export function discardRandom(s: GameState, p: PlayerId) {
  const hand = s.players[p].hand;
  if (!hand.length) return;
  const i = rand(s, hand.length);
  const [c] = hand.splice(i, 1);
  emit(s, { t: 'discard', player: p, cardId: c.cardId });
}

export function projectile(s: GameState, from: Ref | null, to: Ref, style: 'arrow' | 'fire' | 'shadow' | 'light') {
  emit(s, { t: 'projectile', from, to, style });
}

export function checkWinner(s: GameState) {
  if (s.winner !== null) return;
  const d0 = s.players[0].hero.hp <= 0, d1 = s.players[1].hero.hp <= 0;
  if (d0 && d1) s.winner = 'draw';
  else if (d0) s.winner = 1;
  else if (d1) s.winner = 0;
  if (s.winner !== null) emit(s, { t: 'gameover', winner: s.winner });
}

export function resolveDeaths(s: GameState) {
  for (let guard = 0; guard < 20; guard++) {
    const dead: Unit[] = [];
    for (const p of [s.active, other(s.active)]) {
      for (const u of s.players[p].board) if (u.hp <= 0) dead.push(u);
    }
    if (!dead.length) break;
    const at = new Map<Unit, number>();
    for (const u of dead) {
      const b = s.players[u.owner].board;
      const i = b.indexOf(u);
      if (i >= 0) { b.splice(i, 1); at.set(u, i); }
      emit(s, { t: 'death', uid: u.uid, cardId: u.cardId, player: u.owner });
    }
    for (const u of dead) {
      const def = card(u.cardId);
      if (def.onDeath) {
        emit(s, { t: 'trigger', uid: u.uid });
        def.onDeath({ s, me: u.owner, self: u, cardId: u.cardId, pos: at.get(u) });
      }
    }
  }
  checkWinner(s);
}

// ─── effect helpers used by card scripts ───────────────────
export const fx = {
  dmg(ctx: EffectCtx, to: Ref | undefined, n: number, style: 'arrow' | 'fire' | 'shadow' | 'light' = 'fire') {
    if (!to) return;
    const from = ctx.self ? unitRef(ctx.self) : heroRef(ctx.me);
    projectile(ctx.s, from, to, style);
    dealDamage(ctx.s, to, n, ctx.self ? unitRef(ctx.self) : undefined);
  },
  randomEnemy(ctx: EffectCtx, unitsOnly = false): Ref | undefined {
    const pool = unitsOnly ? units(ctx.s, other(ctx.me)).map(unitRef) : enemyChars(ctx.s, ctx.me);
    return pick(ctx.s, pool);
  },
  targetUnit(ctx: EffectCtx): Unit | undefined {
    return ctx.target?.kind === 'unit' ? findUnit(ctx.s, ctx.target.uid) : undefined;
  },
};

/** 발굴 (excavate): draw the most expensive card in the deck (the first one on ties). */
export function excavate(s: GameState, p: PlayerId) {
  const pl = s.players[p];
  if (!pl.deck.length) { draw(s, p, 1); return; }
  let best = 0;
  pl.deck.forEach((c, i) => { if (card(c.cardId).cost > card(pl.deck[best].cardId).cost) best = i; });
  const [c] = pl.deck.splice(best, 1);
  pl.deck.unshift(c);
  draw(s, p, 1);
}

/** Lower a player's corruption (never below 0). */
export function cleanse(s: GameState, p: PlayerId, n: number) {
  const pl = s.players[p];
  const before = pl.corruption;
  pl.corruption = Math.max(0, pl.corruption - n);
  if (before !== pl.corruption) emit(s, { t: 'corruption', player: p, amount: pl.corruption - before, total: pl.corruption });
}
