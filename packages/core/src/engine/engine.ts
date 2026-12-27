import type {
  Action, GameEvent, GameState, PlayerId, PlayerState, Ref, StampedEvent, StoryRules, TargetSpec, Unit,
} from './types';
import {
  CARDS, HEROES, MAX_BOARD, card, hero, emit, clone, rand, shuffle, other, heroRef, unitRef, findUnit,
  hasKw, summon, draw, resolveDeaths, dealDamage, startRecording, stopRecording, newUid, checkWinner, addToHand,
} from './ops';

export const STORY_RULES: Record<string, StoryRules> = {};
export const COIN = 'hope_spark';

export interface Setup {
  heroes: [string, string];
  decks: [string[], string[]];
  seed?: number;
  first?: PlayerId;
  storyId?: string;
  startBoard?: [string[], string[]];
  startLocation?: [string | null, string | null];
  heroHp?: [number | undefined, number | undefined];
  openingHand?: [string[], string[]];
  /** Keep decks in the given order (top card first): used by the scripted tutorial. */
  noShuffle?: boolean;
}

function makePlayer(s: GameState, id: PlayerId, heroId: string, deck: string[], hp?: number): PlayerState {
  const h = hero(heroId);
  const maxHp = hp ?? h.hp;
  return {
    id,
    hero: { heroId, hp: maxHp, maxHp, armor: 0, powerUsed: false },
    deck: deck.map((cardId) => ({ uid: newUid(s), cardId })),
    hand: [], board: [], hope: 0, maxHope: 0, corruption: 0, location: null, fatigue: 0,
    cardsPlayedThisTurn: 0,
  };
}

/** Create a new game; returns events of the opening (draws + first turn). */
export function createGame(setup: Setup): { state: GameState; events: StampedEvent[] } {
  const s: GameState = {
    players: undefined as unknown as [PlayerState, PlayerState],
    active: setup.first ?? 0,
    turn: 0,
    rng: (setup.seed ?? Math.floor(Math.random() * 2 ** 31)) | 0,
    nextUid: 1,
    winner: null,
    storyId: setup.storyId,
    turnsTaken: [0, 0],
  };
  s.players = [
    makePlayer(s, 0, setup.heroes[0], setup.decks[0], setup.heroHp?.[0]),
    makePlayer(s, 1, setup.heroes[1], setup.decks[1], setup.heroHp?.[1]),
  ];
  if (!setup.noShuffle) for (const p of s.players) shuffle(s, p.deck);
  // Opening hands: pull requested cards to top
  setup.openingHand?.forEach((ids, p) => {
    const deck = s.players[p].deck;
    ids.forEach((id) => {
      const i = deck.findIndex((c) => c.cardId === id);
      if (i >= 0) deck.unshift(...deck.splice(i, 1));
    });
  });
  setup.startBoard?.forEach((ids, p) => ids.forEach((id) => {
    const u = summon(s, p as PlayerId, id);
    if (u) u.sleeping = false;
  }));
  setup.startLocation?.forEach((id, p) => {
    if (id) s.players[p].location = { uid: newUid(s), cardId: id, turnsLeft: card(id).duration ?? 3 };
  });

  startRecording();
  const first = s.active, second = other(first);
  emit(s, { t: 'start', first });
  draw(s, first, 3);
  draw(s, second, 4);
  addToHand(s, second, COIN);
  startTurn(s);
  return { state: s, events: stopRecording() };
}

// ─── turn flow ──────────────────────────────────────────────
function startTurn(s: GameState) {
  const p = s.active;
  const pl = s.players[p];
  s.turn++;
  s.turnsTaken[p]++;
  pl.maxHope = Math.min(10, pl.maxHope + 1);
  pl.hope = pl.maxHope;
  pl.hero.powerUsed = false;
  pl.cardsPlayedThisTurn = 0;
  for (const u of pl.board) { u.sleeping = false; u.attacksMade = 0; }
  emit(s, { t: 'turn', player: p });

  const rules = s.storyId ? STORY_RULES[s.storyId] : undefined;
  if (rules?.surviveTurns && p === 0 && s.turnsTaken[0] > rules.surviveTurns) {
    s.winner = 0;
    emit(s, { t: 'banner', text: rules.surviveWinText ?? '버텨냈습니다!' });
    emit(s, { t: 'gameover', winner: 0, reason: 'survive' });
    return;
  }
  if (rules?.onTurnStart) {
    const evs: GameEvent[] = [];
    rules.onTurnStart(s, evs);
    evs.forEach((e) => emit(s, e));
    resolveDeaths(s);
    if (s.winner !== null) return;
  }

  if (pl.location) {
    const def = card(pl.location.cardId);
    if (def.onTurnStart) {
      emit(s, { t: 'location', player: p, cardId: def.id });
      def.onTurnStart({ s, me: p, cardId: def.id });
      resolveDeaths(s);
    }
  }
  for (const u of [...pl.board]) {
    const def = card(u.cardId);
    if (def.onTurnStart && u.hp > 0) {
      emit(s, { t: 'trigger', uid: u.uid });
      def.onTurnStart({ s, me: p, self: u, cardId: u.cardId });
    }
  }
  resolveDeaths(s);
  if (s.winner !== null) return;
  draw(s, p, 1);
  resolveDeaths(s);
}

function endTurn(s: GameState) {
  const p = s.active;
  const pl = s.players[p];
  for (const u of [...pl.board]) {
    const def = card(u.cardId);
    if (def.onTurnEnd && u.hp > 0 && findUnit(s, u.uid)) {
      emit(s, { t: 'trigger', uid: u.uid });
      def.onTurnEnd({ s, me: p, self: u, cardId: u.cardId });
      resolveDeaths(s);
      if (s.winner !== null) return;
    }
  }
  if (pl.location) {
    const def = card(pl.location.cardId);
    if (def.onTurnEnd) {
      emit(s, { t: 'location', player: p, cardId: def.id });
      def.onTurnEnd({ s, me: p, cardId: def.id });
      resolveDeaths(s);
      if (s.winner !== null) return;
    }
    if (pl.location) {
      pl.location.turnsLeft--;
      if (pl.location.turnsLeft <= 0) {
        const id = pl.location.cardId;
        pl.location = null;
        emit(s, { t: 'locationEnd', player: p, cardId: id });
      }
    }
  }
  for (const u of pl.board) u.stunned = false;
  s.active = other(p);
  startTurn(s);
}

// ─── legality ───────────────────────────────────────────────
export function costOf(s: GameState, p: PlayerId, uid: number): number {
  const hc = s.players[p].hand.find((c) => c.uid === uid);
  if (!hc) return 99;
  return Math.max(0, card(hc.cardId).cost + (hc.costMod ?? 0));
}

export function validTargets(s: GameState, me: PlayerId, spec: TargetSpec | undefined, excludeUid?: number): Ref[] {
  if (!spec) return [];
  const out: Ref[] = [];
  const foe = other(me);
  const canSee = (u: Unit) => u.owner === me || !hasKw(u, 'stealth');
  const unitOk = (u: Unit) => u.uid !== excludeUid && canSee(u) && u.hp > 0 && (!spec.filter || spec.filter(u, s));
  const myUnits = s.players[me].board.filter(unitOk).map(unitRef);
  const foeUnits = s.players[foe].board.filter(unitOk).map(unitRef);
  switch (spec.kind) {
    case 'any': out.push(heroRef(me), heroRef(foe), ...myUnits, ...foeUnits); break;
    case 'enemy': out.push(heroRef(foe), ...foeUnits); break;
    case 'friendly': out.push(heroRef(me), ...myUnits); break;
    case 'anyUnit': out.push(...myUnits, ...foeUnits); break;
    case 'enemyUnit': out.push(...foeUnits); break;
    case 'friendlyUnit': out.push(...myUnits); break;
    case 'enemyHero': out.push(heroRef(foe)); break;
  }
  return out;
}

export function sameRef(a?: Ref, b?: Ref) {
  if (!a || !b) return false;
  if (a.kind === 'hero' && b.kind === 'hero') return a.player === b.player;
  if (a.kind === 'unit' && b.kind === 'unit') return a.uid === b.uid;
  return false;
}

export function canPlay(s: GameState, p: PlayerId, uid: number): boolean {
  if (s.winner !== null || s.active !== p) return false;
  const hc = s.players[p].hand.find((c) => c.uid === uid);
  if (!hc) return false;
  const def = card(hc.cardId);
  if (costOf(s, p, uid) > s.players[p].hope) return false;
  if (def.type === 'unit' && s.players[p].board.length >= MAX_BOARD) return false;
  if (def.type === 'spell' && def.target && !def.target.optional && validTargets(s, p, def.target).length === 0) return false;
  return true;
}

/** Does this card need the player to choose a target right now? */
export function needsTarget(s: GameState, p: PlayerId, cardId: string): boolean {
  const def = card(cardId);
  if (!def.target) return false;
  return validTargets(s, p, def.target).length > 0;
}

export function canAttack(s: GameState, u: Unit): boolean {
  if (s.winner !== null || s.active !== u.owner) return false;
  if (u.atk <= 0 || u.stunned || u.attacksMade >= 1) return false;
  if (u.sleeping && !hasKw(u, 'charge') && !hasKw(u, 'rush')) return false;
  return attackTargets(s, u).length > 0;
}

export function attackTargets(s: GameState, u: Unit): Ref[] {
  const foe = other(u.owner);
  const visible = s.players[foe].board.filter((x) => !hasKw(x, 'stealth') && x.hp > 0);
  const guards = visible.filter((x) => hasKw(x, 'guard'));
  const pool = guards.length ? guards : visible;
  const out = pool.map(unitRef);
  const heroAllowed = !guards.length && !(u.sleeping && hasKw(u, 'rush') && !hasKw(u, 'charge'));
  if (heroAllowed) out.push(heroRef(foe));
  return out;
}

export function canUsePower(s: GameState, p: PlayerId): boolean {
  if (s.winner !== null || s.active !== p) return false;
  const pl = s.players[p];
  const pw = hero(pl.hero.heroId).power;
  if (pl.hero.powerUsed || pl.hope < pw.cost) return false;
  if (pw.target && !pw.target.optional && validTargets(s, p, pw.target).length === 0) return false;
  return true;
}

// ─── actions ────────────────────────────────────────────────
function playCard(s: GameState, p: PlayerId, uid: number, target?: Ref, pos?: number) {
  const pl = s.players[p];
  const i = pl.hand.findIndex((c) => c.uid === uid);
  const hc = pl.hand[i];
  const def = card(hc.cardId);
  pl.hope -= costOf(s, p, uid);
  pl.hand.splice(i, 1);
  pl.cardsPlayedThisTurn++;
  if (target) {
    const legal = validTargets(s, p, def.target);
    if (!legal.some((r) => sameRef(r, target))) target = undefined;
  }
  emit(s, { t: 'play', player: p, uid, cardId: def.id, target });

  if (def.type === 'unit') {
    const u = summon(s, p, def.id, pos);
    if (u && def.onPlay) def.onPlay({ s, me: p, self: u, target, cardId: def.id });
  } else if (def.type === 'spell') {
    def.onPlay?.({ s, me: p, target, cardId: def.id });
    if (def.returnsToHand && pl.hand.length < 10) {
      pl.hand.push({ uid: newUid(s), cardId: def.id });
      emit(s, { t: 'draw', player: p, uid: pl.hand[pl.hand.length - 1].uid });
    }
  } else if (def.type === 'location') {
    if (pl.location) emit(s, { t: 'locationEnd', player: p, cardId: pl.location.cardId });
    pl.location = { uid, cardId: def.id, turnsLeft: def.duration ?? 3 };
    emit(s, { t: 'location', player: p, cardId: def.id });
    def.onPlay?.({ s, me: p, target, cardId: def.id });
  }
  resolveDeaths(s);
}

function attack(s: GameState, attackerUid: number, target: Ref) {
  const a = findUnit(s, attackerUid)!;
  a.attacksMade++;
  if (hasKw(a, 'stealth')) a.keywords = a.keywords.filter((k) => k !== 'stealth');
  emit(s, { t: 'attack', src: unitRef(a), dst: target });
  const aRef = unitRef(a);
  if (target.kind === 'hero') {
    dealDamage(s, target, a.atk, aRef);
  } else {
    const d = findUnit(s, target.uid)!;
    const dAtk = d.atk;
    dealDamage(s, target, a.atk, aRef);
    dealDamage(s, aRef, dAtk, unitRef(d));
  }
  resolveDeaths(s);
}

function usePower(s: GameState, p: PlayerId, target?: Ref) {
  const pl = s.players[p];
  const pw = hero(pl.hero.heroId).power;
  pl.hope -= pw.cost;
  pl.hero.powerUsed = true;
  emit(s, { t: 'power', player: p, target });
  pw.effect({ s, me: p, target, cardId: 'power' });
  resolveDeaths(s);
}

export function isLegal(s: GameState, a: Action): boolean {
  const p = s.active;
  switch (a.type) {
    case 'end': return s.winner === null;
    case 'play': {
      if (!canPlay(s, p, a.uid)) return false;
      const hc = s.players[p].hand.find((c) => c.uid === a.uid)!;
      const def = card(hc.cardId);
      if (def.target && a.target) return validTargets(s, p, def.target).some((r) => sameRef(r, a.target));
      if (def.type === 'spell' && def.target && !def.target.optional) return false;
      return true;
    }
    case 'attack': {
      const u = findUnit(s, a.attacker);
      if (!u || u.owner !== p || !canAttack(s, u)) return false;
      return attackTargets(s, u).some((r) => sameRef(r, a.target));
    }
    case 'power': {
      if (!canUsePower(s, p)) return false;
      const pw = hero(s.players[p].hero.heroId).power;
      if (pw.target) {
        if (!a.target) return !!pw.target.optional;
        return validTargets(s, p, pw.target).some((r) => sameRef(r, a.target));
      }
      return true;
    }
  }
}

/** Apply an action in place (fast path for AI search, no recording). */
export function applyInPlace(s: GameState, a: Action) {
  if (!isLegal(s, a)) return false;
  const p = s.active;
  switch (a.type) {
    case 'play': playCard(s, p, a.uid, a.target, a.pos); break;
    case 'attack': attack(s, a.attacker, a.target); break;
    case 'power': usePower(s, p, a.target); break;
    case 'end': endTurn(s); break;
  }
  checkWinner(s);
  return true;
}

/** Apply an action to a copy of the state, recording events for animation. */
export function applyAction(state: GameState, a: Action): { state: GameState; events: StampedEvent[]; ok: boolean } {
  const s = clone(state);
  startRecording();
  const ok = applyInPlace(s, a);
  const events = stopRecording();
  return { state: s, events, ok };
}

/** Enumerate legal actions for the active player (used by the AI). */
export function legalActions(s: GameState): Action[] {
  const p = s.active;
  const out: Action[] = [];
  if (s.winner !== null) return out;
  const pl = s.players[p];
  for (const hc of pl.hand) {
    if (!canPlay(s, p, hc.uid)) continue;
    const def = card(hc.cardId);
    const tg = def.target ? validTargets(s, p, def.target) : [];
    // 대열 units: each gap on the board is a different play
    const spots = def.positional && def.type === 'unit' && pl.board.length > 0
      ? Array.from({ length: pl.board.length + 1 }, (_, i) => i) : [undefined];
    for (const pos of spots) {
      const at = pos === undefined ? {} : { pos };
      if (def.target && tg.length) tg.forEach((t) => out.push({ type: 'play', uid: hc.uid, target: t, ...at }));
      else out.push({ type: 'play', uid: hc.uid, ...at });
    }
  }
  for (const u of pl.board) {
    if (!canAttack(s, u)) continue;
    attackTargets(s, u).forEach((t) => out.push({ type: 'attack', attacker: u.uid, target: t }));
  }
  if (canUsePower(s, p)) {
    const pw = hero(pl.hero.heroId).power;
    if (pw.target) validTargets(s, p, pw.target).forEach((t) => out.push({ type: 'power', target: t }));
    else out.push({ type: 'power' });
  }
  out.push({ type: 'end' });
  return out;
}

export { CARDS, HEROES, card, hero, rand, checkWinner };
