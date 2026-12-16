// Test helpers: build exact board situations without going through random draws.
// These tests double as the rules specification of the game (see tests/spec/).
import '../src/engine/cards';
import '../src/engine/cards2';
import '../src/engine/cards3';
import '../src/story/chapters';
import { createGame, applyInPlace, isLegal, canPlay, canAttack, attackTargets, validTargets, legalActions } from '../src/engine/engine';
import { makeUnit, card, findUnit, CORRUPTION_MAX, CORRUPTION_DAMAGE, MAX_BOARD, MAX_HAND } from '../src/engine/ops';
import type { Action, GameState, PlayerId, Ref, Unit, Keyword } from '../src/engine/types';

export { createGame, applyInPlace, isLegal, canPlay, canAttack, attackTargets, validTargets, legalActions, card, findUnit };
export { CORRUPTION_MAX, CORRUPTION_DAMAGE, MAX_BOARD, MAX_HAND };

/** A vanilla filler card (3/5, no text) so that draws never trigger anything. */
export const FILLER = 'easterling';

export const hero = (p: PlayerId): Ref => ({ kind: 'hero', player: p });
export const ref = (u: Unit): Ref => ({ kind: 'unit', uid: u.uid });

/**
 * A clean arena: player 0 to act, both heroes at 30, empty hands and boards,
 * 10/10 hope, no corruption, decks of filler cards.
 */
export function arena(opts: { heroes?: [string, string]; hope?: number; deck?: number } = {}): GameState {
  const deck = Array(opts.deck ?? 20).fill(FILLER);
  const { state: s } = createGame({ heroes: opts.heroes ?? ['aragorn', 'witchking'], decks: [deck, [...deck]], seed: 12345, first: 0 });
  for (const p of s.players) {
    p.hand = []; p.board = []; p.location = null;
    p.hope = opts.hope ?? 10; p.maxHope = opts.hope ?? 10;
    p.corruption = 0; p.fatigue = 0; p.cardsPlayedThisTurn = 0;
    p.hero.hp = 30; p.hero.maxHp = 30; p.hero.armor = 0; p.hero.powerUsed = false;
  }
  s.active = 0; s.winner = null;
  return s;
}

/** Put a card into a player's hand; returns its uid. */
export function give(s: GameState, p: PlayerId, cardId: string): number {
  const uid = s.nextUid++;
  s.players[p].hand.push({ uid, cardId });
  return uid;
}

/** Place a ready (awake) unit on a player's board. */
export function put(s: GameState, p: PlayerId, cardId: string, o: { sleeping?: boolean; atk?: number; hp?: number; kw?: Keyword[] } = {}): Unit {
  const u = makeUnit(s, p, cardId);
  u.sleeping = o.sleeping ?? false;
  if (o.atk !== undefined) u.atk = o.atk;
  if (o.hp !== undefined) { u.hp = o.hp; u.maxHp = Math.max(u.maxHp, o.hp); }
  if (o.kw) u.keywords = [...o.kw];
  s.players[p].board.push(u);
  return u;
}

/** Give a card to the active player and play it. Returns whether the action was legal. */
export function play(s: GameState, cardId: string, o: { target?: Ref; pos?: number } = {}) {
  const uid = give(s, s.active, cardId);
  const ok = applyInPlace(s, { type: 'play', uid, target: o.target, pos: o.pos });
  return { ok, uid };
}

export function attack(s: GameState, a: Unit, target: Ref) {
  return applyInPlace(s, { type: 'attack', attacker: a.uid, target });
}
export function power(s: GameState, target?: Ref) {
  return applyInPlace(s, { type: 'power', target });
}
/** End the active player's turn (the opponent's turn starts immediately). */
export function endTurn(s: GameState) {
  return applyInPlace(s, { type: 'end' });
}
/** End my turn and the opponent's, so it is my turn again. */
export function passRound(s: GameState) { endTurn(s); endTurn(s); }

export const board = (s: GameState, p: PlayerId) => s.players[p].board;
export const ids = (s: GameState, p: PlayerId) => s.players[p].board.map((u) => u.cardId);
export const handIds = (s: GameState, p: PlayerId) => s.players[p].hand.map((h) => h.cardId);
export const live = (s: GameState, u: Unit) => findUnit(s, u.uid);
export const act = (s: GameState, a: Action) => applyInPlace(s, a);
