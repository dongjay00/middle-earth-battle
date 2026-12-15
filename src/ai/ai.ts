import type { Action, GameState, PlayerId, Unit } from '../engine/types';
import { applyInPlace, legalActions, card } from '../engine/engine';
import { clone, other, hasKw } from '../engine/ops';

export type Difficulty = 'easy' | 'normal' | 'hard';

function unitValue(u: Unit): number {
  const def = card(u.cardId);
  let v = u.atk * 1.0 + u.hp * 0.85 + 0.6;
  if (hasKw(u, 'guard')) v += 0.8 + u.hp * 0.15;
  if (hasKw(u, 'ward')) v += 1.2 + u.atk * 0.3;
  if (hasKw(u, 'stealth')) v += 0.8;
  if (hasKw(u, 'poison')) v += 2.0;
  if (def.onTurnEnd || def.onTurnStart) v += 2.0;
  if (def.onDeath) v += 1.0;
  if (u.stunned) v -= u.atk * 0.5;
  return v;
}

function heroValue(hp: number, armor: number) {
  const eff = hp + armor;
  // low health is disproportionately dangerous
  return eff <= 0 ? -200 : eff + 8 * Math.log(eff);
}

export function evaluate(s: GameState, me: PlayerId): number {
  if (s.winner === me) return 1e6;
  if (s.winner !== null) return s.winner === 'draw' ? -5e5 : -1e6;
  const foe = other(me);
  const A = s.players[me], B = s.players[foe];
  let v = 0;
  v += heroValue(A.hero.hp, A.hero.armor) * 1.0;
  v -= heroValue(B.hero.hp, B.hero.armor) * 1.15;
  for (const u of A.board) v += unitValue(u) * 1.6;
  for (const u of B.board) v -= unitValue(u) * 1.7;
  v += Math.min(A.hand.length, 8) * 1.0 - Math.min(B.hand.length, 8) * 0.6;
  v -= A.corruption * 0.45;
  v += B.corruption * 0.45;
  if (A.location) v += 2 + A.location.turnsLeft;
  if (B.location) v -= 2 + B.location.turnsLeft;

  // threat: what the opponent can hit me with next turn
  const foeAtk = B.board.reduce((t, u) => t + (u.stunned ? 0 : u.atk), 0);
  const myGuardHp = A.board.filter((u) => hasKw(u, 'guard')).reduce((t, u) => t + u.hp, 0);
  const exposed = Math.max(0, foeAtk - myGuardHp * 0.5);
  if (exposed >= A.hero.hp + A.hero.armor) v -= 60;
  // my lethal pressure for next turn
  const myAtk = A.board.reduce((t, u) => t + u.atk, 0);
  if (myAtk >= B.hero.hp + B.hero.armor) v += 15;
  return v;
}

function simulate(s: GameState, a: Action): GameState {
  const c = clone(s);
  applyInPlace(c, a);
  return c;
}

function bestSequenceScore(s: GameState, me: PlayerId, depth: number, beam: number): number {
  if (depth === 0 || s.winner !== null || s.active !== me) return evaluate(s, me);
  const acts = legalActions(s).filter((a) => a.type !== 'end');
  if (!acts.length) return evaluate(s, me);
  const scored = acts.map((a) => { const n = simulate(s, a); return { n, v: evaluate(n, me) }; })
    .sort((x, y) => y.v - x.v).slice(0, beam);
  let best = evaluate(s, me);
  for (const { n } of scored) best = Math.max(best, bestSequenceScore(n, me, depth - 1, beam));
  return best;
}

/** Pick the next single action for the active player. */
export function chooseAction(s: GameState, diff: Difficulty): Action {
  const me = s.active;
  const acts = legalActions(s);
  const nonEnd = acts.filter((a) => a.type !== 'end');
  if (!nonEnd.length) return { type: 'end' };

  // lethal check first (all difficulties except easy sometimes miss it)
  for (const a of nonEnd) {
    const n = simulate(s, a);
    if (n.winner === me && (diff !== 'easy' || Math.random() < 0.6)) return a;
  }

  if (diff === 'easy' && Math.random() < 0.35) {
    const playable = nonEnd.filter((a) => a.type !== 'power' || Math.random() < 0.5);
    return playable[Math.floor(Math.random() * playable.length)] ?? { type: 'end' };
  }

  const base = evaluate(s, me);
  let bestA: Action = { type: 'end' };
  let bestV = base + 0.05;
  const depth = diff === 'hard' ? 2 : 0;
  const beam = 3;
  // pre-rank by immediate score; deep-search only the best few on hard
  const ranked = nonEnd.map((a) => { const n = simulate(s, a); let v = evaluate(n, me);
      const bias = a.type === 'play' ? (card(s.players[me].hand.find((h) => h.uid === a.uid)?.cardId ?? '').aiBias ?? 0) : 0;
      v += bias; return { a, n, v }; })
    .sort((x, y) => y.v - x.v);
  const pool = diff === 'hard' ? ranked.slice(0, 8) : ranked;
  for (const r of pool) {
    let v = r.v;
    if (depth > 0) v = Math.max(v, bestSequenceScore(r.n, me, depth, beam) - 0.01);
    if (diff === 'easy') v += (Math.random() - 0.5) * 6;
    if (v > bestV) { bestV = v; bestA = r.a; }
  }
  // Spending mana is generally good: prefer playing a card over ending with unused hope
  if (bestA.type === 'end') {
    const plays = ranked.filter((r) => r.a.type === 'play' || r.a.type === 'power');
    if (plays.length && plays[0].v > base - 1.5) return plays[0].a;
  }
  return bestA;
}
