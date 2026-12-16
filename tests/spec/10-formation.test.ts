import { describe, it, expect } from 'vitest';
import { arena, put, play, attack, endTurn, ref, ids, handIds, card, legalActions, FILLER } from '../helpers';
import { CARDS } from '../../src/engine/ops';
import { DECKS } from '../../src/engine/decks';

// 대열 (formation): a unit's effect depends on the slot it is played into.
// `pos` is the board index it is inserted at (0 = leftmost). Neighbours are the units directly left and right of it.

const base = card(FILLER);
const stats = (u: { atk: number; hp: number }) => [u.atk, u.hp];
/** Arena with three filler units L, M, R on my board. */
function row3() {
  const s = arena();
  const [L, M, R] = [put(s, 0, FILLER), put(s, 0, FILLER), put(s, 0, FILLER)];
  return { s, L, M, R };
}
const FORMATION = Object.values(CARDS).filter((c) => c.positional).map((c) => c.id);

describe('대열 — 공통 규칙', () => {
  it('대열 카드는 12장이며 모두 하수인이고, 텍스트가 "대열"로 시작한다', () => {
    expect(FORMATION).toHaveLength(12);
    for (const id of FORMATION) {
      expect(card(id).type).toBe('unit');
      expect(card(id).text.startsWith('대열')).toBe(true);
    }
  });
  it('pos 위치에 끼워 넣어진다', () => {
    const { s, L, M } = row3();
    play(s, 'citadel_banner', { pos: 1 });
    expect(s.players[0].board.map((u) => u.uid).indexOf(L.uid)).toBe(0);
    expect(ids(s, 0)[1]).toBe('citadel_banner');
    expect(s.players[0].board[2].uid).toBe(M.uid);
  });
  it('AI(합법 수 목록)는 대열 카드를 놓을 수 있는 모든 자리를 별개의 수로 본다', () => {
    const { s } = row3();
    s.players[0].hand = [{ uid: 777, cardId: 'citadel_banner' }];
    const plays = legalActions(s).filter((a) => a.type === 'play' && a.uid === 777);
    expect(plays.map((a) => (a as { pos?: number }).pos)).toEqual([0, 1, 2, 3]);
  });
  it('일반 하수인은 자리별로 나누지 않는다 (오른쪽 끝에 놓인다)', () => {
    const { s } = row3();
    s.players[0].hand = [{ uid: 778, cardId: 'gondor_soldier' }];
    expect(legalActions(s).filter((a) => a.type === 'play' && a.uid === 778)).toHaveLength(1);
  });
  it('보드가 비어 있으면 자리는 하나뿐이다', () => {
    const s = arena();
    s.players[0].hand = [{ uid: 779, cardId: 'citadel_banner' }];
    expect(legalActions(s).filter((a) => a.type === 'play' && a.uid === 779)).toHaveLength(1);
  });
  it('기본 덱 6개 모두 대열 카드를 1장 이상 넣는다', () => {
    for (const d of DECKS) expect(d.cards.some((c) => card(c).positional)).toBe(true);
  });
});

describe('대열 — 등장 효과', () => {
  it('성채의 기수 — 양옆 하수인만 +1/+1', () => {
    const { s, L, M, R } = row3();
    play(s, 'citadel_banner', { pos: 1 }); // L [banner] M R
    expect(stats(L)).toEqual([base.attack! + 1, base.health! + 1]);
    expect(stats(M)).toEqual([base.attack! + 1, base.health! + 1]);
    expect(stats(R)).toEqual([base.attack!, base.health!]);
  });
  it('성채의 기수 — 맨 끝에 놓으면 이웃 하나만 강화', () => {
    const { s, L, R } = row3();
    play(s, 'citadel_banner', { pos: 0 });
    expect(stats(L)).toEqual([base.attack! + 1, base.health! + 1]);
    expect(stats(R)).toEqual([base.attack!, base.health!]);
  });
  it('에오레드 대장 — 두 하수인 사이면 자신과 양옆 +2/+0', () => {
    const { s, L, M } = row3();
    play(s, 'eored_captain', { pos: 1 });
    const cap = s.players[0].board[1];
    expect(stats(cap)).toEqual([5, 4]);
    expect(L.atk).toBe(base.attack! + 2);
    expect(M.atk).toBe(base.attack! + 2);
  });
  it('에오레드 대장 — 끝에 놓으면 아무 일도 없다', () => {
    const { s, R } = row3();
    play(s, 'eored_captain', { pos: 3 });
    expect(stats(s.players[0].board[3])).toEqual([3, 4]);
    expect(R.atk).toBe(base.attack!);
  });
  it('엘라단과 엘로히르 — 양옆에 가호', () => {
    const { s, L, M, R } = row3();
    play(s, 'elrond_twins', { pos: 1 });
    expect(L.keywords).toContain('ward');
    expect(M.keywords).toContain('ward');
    expect(R.keywords).not.toContain('ward');
  });
  it('모르도르 노예 감독 — 양옆에 1 피해 후 +2/+0', () => {
    const { s, L, M } = row3();
    play(s, 'slave_driver', { pos: 1 });
    expect(stats(L)).toEqual([base.attack! + 2, base.health! - 1]);
    expect(stats(M)).toEqual([base.attack! + 2, base.health! - 1]);
  });
  it('모르도르 노예 감독 — 1 피해로 죽은 이웃은 강화되지 않는다', () => {
    const s = arena();
    put(s, 0, FILLER, { hp: 1 });
    play(s, 'slave_driver', { pos: 1 });
    expect(ids(s, 0)).toEqual(['slave_driver']);
  });
  it('우루크하이 밀집대 — 사이에 놓으면 +1/+2와 방패벽', () => {
    const { s } = row3();
    play(s, 'uruk_phalanx', { pos: 2 });
    const u = s.players[0].board[2];
    expect(stats(u)).toEqual([4, 5]);
    expect(u.keywords).toContain('guard');
  });
  it('우루크하이 밀집대 — 끝에 놓으면 그대로 3/3', () => {
    const { s } = row3();
    play(s, 'uruk_phalanx', { pos: 0 });
    const u = s.players[0].board[0];
    expect(stats(u)).toEqual([3, 3]);
    expect(u.keywords).not.toContain('guard');
  });
  it('에레보르 방패 형제 — 양옆에 방패벽', () => {
    const { s, M, R } = row3();
    play(s, 'shield_brothers', { pos: 2 });
    expect(M.keywords).toContain('guard');
    expect(R.keywords).toContain('guard');
  });
  it('잔치의 주인 — 양옆 호빗 하나당 1장 (호빗이 아니면 0장)', () => {
    const s = arena();
    put(s, 0, 'hobbit_token'); put(s, 0, FILLER); put(s, 0, 'hobbit_token');
    play(s, 'party_host', { pos: 1 }); // hobbit [host] filler hobbit
    expect(handIds(s, 0)).toHaveLength(1);
    const t = arena();
    put(t, 0, 'hobbit_token'); put(t, 0, 'hobbit_token');
    play(t, 'party_host', { pos: 1 });
    expect(handIds(t, 0)).toHaveLength(2);
  });
  it('울타리 너머 이웃 — 사이에 놓으면 2/3, 아니면 1/2', () => {
    const { s } = row3();
    play(s, 'hobbit_hedge', { pos: 1 });
    expect(stats(s.players[0].board[1])).toEqual([2, 3]);
    play(s, 'hobbit_hedge', { pos: 0 });
    expect(stats(s.players[0].board[0])).toEqual([1, 2]);
  });
  it('변경의 순찰자 — 맨 끝(왼쪽 또는 오른쪽)이면 은신', () => {
    const { s } = row3();
    play(s, 'border_ranger', { pos: 0 });
    expect(s.players[0].board[0].keywords).toContain('stealth');
    play(s, 'border_ranger', { pos: 5 });
    expect(s.players[0].board[4].keywords).toContain('stealth');
    play(s, 'border_ranger', { pos: 2 });
    expect(s.players[0].board[2].keywords).not.toContain('stealth');
  });
  it('변경의 순찰자 — 빈 보드에 놓아도 끝이므로 은신', () => {
    const s = arena();
    play(s, 'border_ranger');
    expect(s.players[0].board[0].keywords).toContain('stealth');
  });
});

describe('대열 — 턴 종료와 유언', () => {
  it('갈라드림 대열 — 내 턴 종료 시 양옆 체력 2 회복', () => {
    const { s, L, M, R } = row3();
    [L, M, R].forEach((u) => { u.hp -= 3; });
    play(s, 'galadhrim_line', { pos: 1 });
    endTurn(s);
    expect(L.hp).toBe(base.health! - 1);
    expect(M.hp).toBe(base.health! - 1);
    expect(R.hp).toBe(base.health! - 3);
  });
  it('카잣둠의 북잡이 — 내 턴 종료 시 양옆 +1/+0 (매 턴 누적)', () => {
    const { s, L, M, R } = row3();
    play(s, 'khazad_drummer', { pos: 3 }); // L M R [drummer]
    endTurn(s); endTurn(s); endTurn(s);
    expect(R.atk).toBe(base.attack! + 2);
    expect(L.atk).toBe(base.attack!);
    expect(M.atk).toBe(base.attack!);
  });
  it('키리스 웅골의 감시자 — 유언: 죽은 자리의 양옆 +2/+2', () => {
    const s = arena();
    s.active = 1;
    const L = put(s, 1, FILLER); const W = put(s, 1, 'ungol_watcher', { hp: 1 }); const R = put(s, 1, FILLER); const far = put(s, 1, FILLER);
    s.active = 0;
    attack(s, put(s, 0, FILLER), ref(W));
    expect(ids(s, 1)).not.toContain('ungol_watcher');
    expect(stats(L)).toEqual([base.attack! + 2, base.health! + 2]);
    expect(stats(R)).toEqual([base.attack! + 2, base.health! + 2]);
    expect(stats(far)).toEqual([base.attack!, base.health!]);
  });
  it('키리스 웅골의 감시자 — 맨 끝에서 죽으면 이웃 하나만', () => {
    const s = arena();
    const W = put(s, 1, 'ungol_watcher', { hp: 1 }); const R = put(s, 1, FILLER); const far = put(s, 1, FILLER);
    attack(s, put(s, 0, FILLER), ref(W));
    expect(stats(R)).toEqual([base.attack! + 2, base.health! + 2]);
    expect(stats(far)).toEqual([base.attack!, base.health!]);
  });
});
