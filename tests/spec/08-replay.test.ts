// Cross-platform conformance: recorded games (seed + setup + action list) must replay to the same result.
// A port of the engine (Kotlin, Swift, …) can load tests/fixtures/replays.json, apply the same actions
// and compare against `expected`. Regenerate after an intentional rules change with:
//   UPDATE_REPLAYS=1 npx vitest run tests/spec/08-replay.test.ts
import { describe, it, expect } from 'vitest';
import fs from 'node:fs';
import path from 'node:path';
import { createGame, applyInPlace, isLegal } from '../helpers';
import { chooseAction } from '../../src/ai/ai';
import { DECKS } from '../../src/engine/decks';
import { CHAPTERS } from '../../src/story/chapters';
import type { Action, GameState } from '../../src/engine/types';
import type { Setup } from '../../src/engine/engine';

const FIXTURE = path.join(__dirname, '../fixtures/replays.json');

interface Replay { name: string; setup: Setup; actions: Action[]; expected: ReturnType<typeof summary> }

/** A language-neutral digest of the final state. */
function summary(s: GameState) {
  return {
    winner: s.winner,
    turn: s.turn,
    active: s.active,
    players: s.players.map((p) => ({
      hp: p.hero.hp, armor: p.hero.armor, hope: p.hope, maxHope: p.maxHope, corruption: p.corruption, fatigue: p.fatigue,
      hand: p.hand.map((h) => h.cardId),
      deck: p.deck.length,
      board: p.board.map((u) => `${u.cardId}:${u.atk}/${u.hp}${u.keywords.length ? ':' + [...u.keywords].sort().join(',') : ''}`),
      location: p.location ? `${p.location.cardId}:${p.location.turnsLeft}` : null,
    })),
  };
}

function record(name: string, setup: Setup): Replay {
  const { state: s } = createGame(setup);
  const actions: Action[] = [];
  for (let i = 0; i < 2000 && s.winner === null; i++) {
    const a = chooseAction(s, 'normal'); // 'normal' AI is deterministic
    actions.push(a);
    applyInPlace(s, a);
  }
  return { name, setup, actions, expected: summary(s) };
}

function scenarios(): [string, Setup][] {
  const out: [string, Setup][] = [];
  DECKS.forEach((a, i) => {
    const b = DECKS[(i + 1) % DECKS.length];
    out.push([`${a.id}-vs-${b.id}`, { heroes: [a.hero, b.hero], decks: [a.cards, b.cards], seed: 1000 + i, first: 0 }]);
  });
  for (const ch of CHAPTERS.slice(0, 4)) {
    out.push([`story-${ch.id}`, { ...ch.setup, storyId: ch.id, seed: 2000 + ch.num, first: 0 }]);
  }
  return out;
}

if (process.env.UPDATE_REPLAYS || !fs.existsSync(FIXTURE)) {
  fs.mkdirSync(path.dirname(FIXTURE), { recursive: true });
  const replays = scenarios().map(([n, s]) => record(n, s));
  fs.writeFileSync(FIXTURE, JSON.stringify(replays, null, 1));
}
const REPLAYS: Replay[] = JSON.parse(fs.readFileSync(FIXTURE, 'utf8'));

describe('기록된 대국 재생 (플랫폼 간 일치 명세)', () => {
  it('기록이 8개 이상 있고 모두 승패가 났다', () => {
    expect(REPLAYS.length).toBeGreaterThanOrEqual(8);
    REPLAYS.forEach((r) => expect(r.expected.winner, r.name).not.toBeNull());
  });

  for (const r of REPLAYS) {
    it(`${r.name}: ${r.actions.length}개의 행동을 재생하면 기록된 결과와 같다`, () => {
      const { state: s } = createGame(r.setup);
      for (const a of r.actions) {
        expect(isLegal(s, a)).toBe(true);
        applyInPlace(s, a);
      }
      expect(summary(s)).toEqual(r.expected);
    });
  }
});
