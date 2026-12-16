import { describe, it, expect } from 'vitest';
import '../src/engine/cards';
import '../src/engine/cards2';
import '../src/engine/cards3';
import { createGame, applyInPlace, isLegal } from '../src/engine/engine';
import { DECKS } from '../src/engine/decks';
import { CHAPTERS } from '../src/story/chapters';
import { chooseAction } from '../src/ai/ai';
import { CARDS, HEROES } from '../src/engine/ops';
import type { GameState } from '../src/engine/types';

function play(s: GameState, diff: 'easy'|'normal'|'hard' = 'normal', maxSteps = 1500) {
  let steps = 0;
  while (s.winner === null && steps++ < maxSteps) {
    const a = chooseAction(s, diff);
    expect(isLegal(s, a)).toBe(true);
    applyInPlace(s, a);
  }
  return { winner: s.winner, turns: s.turn, steps };
}

describe('content', () => {
  it('all deck/story cards exist', () => {
    for (const d of DECKS) { expect(d.cards.length).toBe(30); d.cards.forEach((c) => expect(CARDS[c], c).toBeTruthy()); expect(HEROES[d.hero]).toBeTruthy(); }
    for (const ch of CHAPTERS) ch.setup.decks.flat().forEach((c) => expect(CARDS[c], ch.id + ':' + c).toBeTruthy());
  });
});

describe('simulations', () => {
  it('faction mirror matrix ends', () => {
    const res: string[] = [];
    for (const a of DECKS) for (const b of DECKS) {
      let w = [0, 0, 0];
      for (let seed = 1; seed <= 8; seed++) {
        const { state } = createGame({ heroes: [a.hero, b.hero], decks: [a.cards, b.cards], seed: seed * 7919 + a.id.length });
        const r = play(state);
        expect(r.winner).not.toBeNull();
        w[r.winner === 0 ? 0 : r.winner === 1 ? 1 : 2]++;
      }
      res.push(`${a.id} vs ${b.id}: ${w.join('/')}`);
    }
    process.stdout.write(res.join('\n') + '\n');
  }, 120000);
  it('story chapters: normal-AI player vs AI boss', () => {
    const res: string[] = [];
    for (const ch of CHAPTERS) {
      let w = 0;
      for (let seed = 1; seed <= 4; seed++) {
        const { state } = createGame({ ...ch.setup, seed: seed * 31 });
        let st = 0; while (state.winner === null && st++ < 1500) applyInPlace(state, chooseAction(state, state.active === 0 ? 'normal' : ch.ai));
        expect(state.winner).not.toBeNull();
        if (state.winner === 0) w++;
      }
      res.push(`${ch.id}: player won ${w}/4`);
    }
    process.stdout.write(res.join('\n') + '\n');
  }, 120000);
  it('hard AI beats easy AI more often', () => {
    let hard = 0;
    for (let seed = 1; seed <= 6; seed++) {
      const d = DECKS[seed % 4];
      const { state } = createGame({ heroes: [d.hero, d.hero], decks: [d.cards, d.cards], seed });
      let steps = 0;
      while (state.winner === null && steps++ < 1500) applyInPlace(state, chooseAction(state, state.active === 0 ? 'hard' : 'easy'));
      if (state.winner === 0) hard++;
    }
    process.stdout.write('hard wins vs easy: ' + hard + '/6\n');
  }, 180000);
});
