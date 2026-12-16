import { describe, it, expect } from 'vitest';
import {
  createGame, arena, give, put, play, endTurn, passRound, power, handIds, ids, hero, FILLER, MAX_BOARD, MAX_HAND, canPlay, act,
} from '../helpers';

const deck = (n = 30) => Array(n).fill(FILLER);

describe('게임 시작', () => {
  it('선공은 3장, 후공은 4장과 「희망의 불씨」를 받고, 선공의 첫 턴이 시작되며 1장을 더 뽑는다', () => {
    const { state: s } = createGame({ heroes: ['aragorn', 'saruman'], decks: [deck(), deck()], seed: 1, first: 0 });
    expect(s.active).toBe(0);
    expect(s.players[0].hand).toHaveLength(4); // 3 + 첫 턴 드로우
    expect(s.players[1].hand).toHaveLength(5); // 4 + 희망의 불씨
    expect(handIds(s, 1)).toContain('hope_spark');
    expect(s.players[0].deck).toHaveLength(26);
    expect(s.players[1].deck).toHaveLength(26);
  });

  it('first 가 1이면 1번 플레이어가 선공이 된다', () => {
    const { state: s } = createGame({ heroes: ['aragorn', 'saruman'], decks: [deck(), deck()], seed: 1, first: 1 });
    expect(s.active).toBe(1);
    expect(handIds(s, 0)).toContain('hope_spark');
    expect(s.players[1].hope).toBe(1);
  });

  it('영웅은 정의된 체력으로 시작하고, heroHp 로 덮어쓸 수 있다', () => {
    const a = createGame({ heroes: ['aragorn', 'smaug'], decks: [deck(), deck()], seed: 1 }).state;
    expect(a.players[0].hero.hp).toBe(30);
    expect(a.players[1].hero.hp).toBe(45);
    const b = createGame({ heroes: ['aragorn', 'smaug'], decks: [deck(), deck()], seed: 1, heroHp: [20, 10] }).state;
    expect(b.players[0].hero.hp).toBe(20);
    expect(b.players[1].hero.maxHp).toBe(10);
  });

  it('openingHand 로 지정한 카드는 반드시 첫 손패에 들어온다', () => {
    const d = [...deck(29), 'one_ring'];
    const { state: s } = createGame({ heroes: ['bilbo', 'aragorn'], decks: [d, deck()], seed: 99, first: 0, openingHand: [['one_ring'], []] });
    expect(handIds(s, 0)).toContain('one_ring');
  });

  it('startBoard 의 하수인은 깨어 있는 상태로 놓이고, startLocation 의 지형은 지속 시간을 가진다', () => {
    const { state: s } = createGame({
      heroes: ['aragorn', 'saruman'], decks: [deck(), deck()], seed: 1, first: 0,
      startBoard: [['gondor_soldier'], ['uruk_warrior', 'uruk_warrior']], startLocation: ['helms_deep', null],
    });
    expect(ids(s, 0)).toEqual(['gondor_soldier']);
    expect(ids(s, 1)).toEqual(['uruk_warrior', 'uruk_warrior']);
    expect(s.players[0].board[0].sleeping).toBe(false);
    expect(s.players[0].location).toMatchObject({ cardId: 'helms_deep', turnsLeft: 3 });
  });

  it('같은 시드와 같은 설정이면 셔플 결과가 완전히 같다 (결정론)', () => {
    const mixed = ['gondor_soldier', 'wall_archer', 'beacons', 'boromir', 'eowyn', ...deck(25)];
    const a = createGame({ heroes: ['aragorn', 'saruman'], decks: [mixed, mixed], seed: 777 }).state;
    const b = createGame({ heroes: ['aragorn', 'saruman'], decks: [mixed, mixed], seed: 777 }).state;
    expect(JSON.stringify(a)).toBe(JSON.stringify(b));
    const c = createGame({ heroes: ['aragorn', 'saruman'], decks: [mixed, mixed], seed: 778 }).state;
    expect(JSON.stringify(c.players[0].deck)).not.toBe(JSON.stringify(a.players[0].deck));
  });
});

describe('희망 (자원)', () => {
  it('매 턴 시작 시 최대 희망이 1 늘고, 희망이 최대치까지 채워진다', () => {
    const { state: s } = createGame({ heroes: ['aragorn', 'saruman'], decks: [deck(), deck()], seed: 1, first: 0 });
    expect([s.players[0].hope, s.players[0].maxHope]).toEqual([1, 1]);
    endTurn(s);
    expect([s.players[1].hope, s.players[1].maxHope]).toEqual([1, 1]);
    endTurn(s);
    expect([s.players[0].hope, s.players[0].maxHope]).toEqual([2, 2]);
  });

  it('최대 희망은 10을 넘지 않는다', () => {
    const s = arena();
    s.players[0].maxHope = 10;
    passRound(s);
    expect(s.players[0].maxHope).toBe(10);
    expect(s.players[0].hope).toBe(10);
  });

  it('카드를 내면 비용만큼 희망이 줄고, 희망이 모자라면 낼 수 없다', () => {
    const s = arena({ hope: 3 });
    expect(play(s, 'tower_guard').ok).toBe(false); // 비용 4
    expect(play(s, 'rohan_rider').ok).toBe(true); // 비용 3
    expect(s.players[0].hope).toBe(0);
  });

  it('「희망의 불씨」는 이번 턴에만 희망을 1 더 준다', () => {
    const s = arena({ hope: 2 });
    play(s, 'hope_spark');
    expect(s.players[0].hope).toBe(3);
    expect(s.players[0].maxHope).toBe(2);
  });
});

describe('드로우, 탈진, 손패·전장 한도', () => {
  it('자기 턴이 시작될 때 카드를 1장 뽑는다', () => {
    const s = arena();
    endTurn(s);
    expect(s.players[1].hand).toHaveLength(1);
  });

  it('덱이 비었으면 뽑을 때마다 탈진 피해가 1, 2, 3… 으로 커진다', () => {
    const s = arena({ deck: 0 });
    s.players[0].deck = []; s.players[1].deck = [];
    endTurn(s); // 1번 플레이어 턴 시작: 탈진 1
    expect(s.players[1].hero.hp).toBe(29);
    endTurn(s); // 0번: 탈진 1
    endTurn(s); // 1번: 탈진 2
    expect(s.players[1].hero.hp).toBe(27);
    expect(s.players[1].fatigue).toBe(2);
  });

  it(`손패가 ${MAX_HAND}장이면 뽑은 카드는 불타 사라진다`, () => {
    const s = arena();
    for (let i = 0; i < MAX_HAND; i++) give(s, 1, FILLER);
    const deckBefore = s.players[1].deck.length;
    endTurn(s);
    expect(s.players[1].hand).toHaveLength(MAX_HAND);
    expect(s.players[1].deck).toHaveLength(deckBefore - 1);
  });

  it(`전장에는 하수인이 최대 ${MAX_BOARD}개까지만 놓인다`, () => {
    const s = arena();
    for (let i = 0; i < MAX_BOARD; i++) put(s, 0, FILLER);
    const uid = give(s, 0, 'gondor_soldier');
    expect(canPlay(s, 0, uid)).toBe(false);
    // 소환 효과도 빈칸이 없으면 무시된다
    play(s, 'muster');
    expect(s.players[0].board).toHaveLength(MAX_BOARD);
  });

  it('하수인은 원하는 위치(pos)에 놓인다', () => {
    const s = arena();
    put(s, 0, 'gondor_soldier'); put(s, 0, 'gondor_soldier');
    play(s, 'huorn', { pos: 1 });
    expect(ids(s, 0)).toEqual(['gondor_soldier', 'huorn', 'gondor_soldier']);
  });
});

describe('턴 진행', () => {
  it('자기 턴이 아니면 아무 행동도 할 수 없다', () => {
    const s = arena();
    const uid = give(s, 1, 'gondor_soldier');
    expect(act(s, { type: 'play', uid })).toBe(false);
  });

  it('턴을 넘기면 상대가 활성 플레이어가 되고 턴 수가 늘어난다', () => {
    const s = arena();
    const t = s.turn;
    endTurn(s);
    expect(s.active).toBe(1);
    expect(s.turn).toBe(t + 1);
  });

  it('영웅 능력은 한 턴에 한 번만 쓸 수 있고, 다음 턴에 다시 쓸 수 있다', () => {
    const s = arena({ heroes: ['saruman', 'aragorn'] });
    expect(power(s)).toBe(true);
    expect(power(s)).toBe(false);
    expect(s.players[0].hope).toBe(8);
    passRound(s);
    expect(power(s)).toBe(true);
  });

  it('이번 턴에 소환한 하수인은 다음 내 턴부터 공격할 수 있다', () => {
    const s = arena();
    play(s, 'gondor_soldier');
    const u = s.players[0].board[0];
    expect(u.sleeping).toBe(true);
    passRound(s);
    expect(u.sleeping).toBe(false);
  });

  it('영웅의 체력이 0 이하가 되면 상대가 이기고, 둘 다면 무승부다', () => {
    const s = arena();
    s.players[1].hero.hp = 2;
    play(s, 'grond', { target: hero(1) });
    expect(s.winner).toBe(0);

    const d = arena({ heroes: ['saruman', 'aragorn'] });
    d.players[0].hero.hp = 2; d.players[1].hero.hp = 2;
    put(d, 0, 'gollum'); put(d, 1, 'gollum'); // 유언: 적 영웅 2 피해
    play(d, 'orodruin'); // 모든 하수인 4 피해 → 두 골룸의 유언이 동시에 발동
    expect(d.winner).toBe('draw');
  });

  it('게임이 끝나면 더 이상 행동할 수 없다', () => {
    const s = arena();
    s.winner = 0;
    expect(endTurn(s)).toBe(false);
  });
});
