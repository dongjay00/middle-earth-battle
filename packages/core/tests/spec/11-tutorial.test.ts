import { describe, it, expect } from 'vitest';
import { createGame, applyInPlace, legalActions, card } from '../helpers';
import {
  TUTORIAL_SETUP, TUTORIAL_STEPS, tutorialAllows, tutorialStepDone, tutorialCan, tutorialFoeAction, type Focus,
} from '../../src/tutorial/tutorial';
import { chooseAction } from '../../src/ai/ai';
import type { Action, GameState } from '../../src/engine/types';

/** Does the thing the coach points at exist on the board right now? */
function focusExists(f: Focus | undefined, s: GameState): boolean {
  if (!f) return true;
  if (f.k === 'handCard') return s.players[0].hand.some((h) => h.cardId === f.cardId);
  if (f.k === 'unit') return s.players[f.p].board.some((u) => u.cardId === f.cardId);
  return true;
}

/**
 * Play the tutorial as a player who follows every instruction.
 * `pick` chooses among the allowed actions of a step (the first one, or at random).
 */
function playThrough(pick: (acts: Action[]) => Action) {
  const { state: s } = createGame(TUTORIAL_SETUP);
  let i = 0;
  const shownOnTurn: Record<string, number> = {};
  for (let guard = 0; guard < 400 && s.winner === null; guard++) {
    if (s.active === 1) { applyInPlace(s, tutorialFoeAction(s)) || applyInPlace(s, { type: 'end' }); continue; }
    const step = TUTORIAL_STEPS[i];
    if (!(step.id in shownOnTurn)) {
      shownOnTurn[step.id] = s.turnsTaken[0];
      expect(focusExists(step.focus, s), `${step.id}: 안내가 가리키는 대상이 있어야 한다`).toBe(true);
    }
    if (step.wait.k === 'tap') { i++; continue; }
    if (step.wait.k === 'free') { applyInPlace(s, chooseAction(s, 'normal')); continue; }
    const acts = legalActions(s).filter((a) => tutorialAllows(step, a, s));
    expect(acts.length, `${step.id}: 할 수 있는 행동이 있어야 한다`).toBeGreaterThan(0);
    expect(applyInPlace(s, pick(acts))).toBe(true);
    if (tutorialStepDone(step, s)) i++;
  }
  return { s, i, shownOnTurn };
}

describe('튜토리얼', () => {
  it('덱은 섞이지 않고 위에서부터 뽑힌다: 첫 손패는 보병·궁수·엘베레스·기병', () => {
    const { state: s } = createGame(TUTORIAL_SETUP);
    expect(s.players[0].hand.map((h) => h.cardId)).toEqual(['gondor_soldier', 'wall_archer', 'elbereth', 'rohan_rider']);
    expect(s.players[1].hand.map((h) => h.cardId)).toEqual(['goblin', 'morannon_guard', 'haradrim_archer', 'goblin', 'hope_spark']);
    expect(s.players[1].hero.hp).toBe(12);
  });

  it('모든 카드와 영웅이 정의되어 있다', () => {
    TUTORIAL_SETUP.decks.flat().forEach((c) => expect(() => card(c)).not.toThrow());
  });

  it('안내만 따르면 끝까지 진행되고 승리한다', () => {
    const { s, i, shownOnTurn } = playThrough((acts) => acts[0]);
    expect(s.winner).toBe(0);
    expect(TUTORIAL_STEPS[i].id).toBe('finish');
    // each lesson is shown on the turn it was written for
    expect(shownOnTurn['play-soldier']).toBe(1);
    expect(shownOnTurn['attack']).toBe(2);
    expect(shownOnTurn['spell']).toBe(3);
    expect(shownOnTurn['charge']).toBe(4);
    expect(shownOnTurn['power']).toBe(5);
  });

  it('자유롭게 고르는 단계에서 어떤 선택을 해도 막히지 않는다', () => {
    let seed = 7;
    const rnd = () => { seed = (seed * 1103515245 + 12345) & 0x7fffffff; return seed / 0x7fffffff; };
    for (let run = 0; run < 25; run++) {
      const { s, i } = playThrough((acts) => acts[Math.floor(rnd() * acts.length)]);
      expect(s.winner, `run ${run}`).not.toBeNull();
      expect(TUTORIAL_STEPS[i].id).toBe('finish');
    }
  });

  it('안내와 다른 행동은 막힌다', () => {
    const { state: s } = createGame(TUTORIAL_SETUP);
    const play = TUTORIAL_STEPS.find((x) => x.id === 'play-soldier')!;
    const tap = TUTORIAL_STEPS[0];
    expect(tutorialAllows(tap, { type: 'end' }, s)).toBe(false);
    expect(tutorialAllows(play, { type: 'end' }, s)).toBe(false);
    const soldier = s.players[0].hand.find((h) => h.cardId === 'gondor_soldier')!;
    expect(tutorialCan(play, s, (a) => a.type === 'play' && a.uid === soldier.uid)).toBe(true);
    expect(tutorialCan(play, s, (a) => a.type === 'power')).toBe(false);
  });

  it('상대는 처음 세 턴 동안 정해진 카드를 낸다', () => {
    const { s } = playThrough((acts) => acts[0]);
    expect(s.winner).toBe(0);
    const { state } = createGame(TUTORIAL_SETUP);
    applyInPlace(state, { type: 'play', uid: state.players[0].hand[0].uid });
    applyInPlace(state, { type: 'end' });
    expect(tutorialFoeAction(state)).toMatchObject({ type: 'play' });
    applyInPlace(state, tutorialFoeAction(state));
    expect(state.players[1].board.map((u) => u.cardId)).toEqual(['goblin']);
    expect(tutorialFoeAction(state)).toEqual({ type: 'end' });
  });
});
