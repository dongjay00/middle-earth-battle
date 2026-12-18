import { describe, it, expect } from 'vitest';
import { arena, put, play, power, endTurn, passRound, hero, ref, live, ids, handIds, CORRUPTION_MAX, CORRUPTION_DAMAGE } from '../helpers';

describe('타락', () => {
  it(`타락이 ${CORRUPTION_MAX}에 이르면 영웅이 ${CORRUPTION_DAMAGE}의 피해를 받고 타락이 0으로 돌아간다`, () => {
    const s = arena({ heroes: ['witchking', 'aragorn'] });
    s.players[1].corruption = 8;
    play(s, 'eye_of_sauron'); // 적 타락 +2
    expect(s.players[1].corruption).toBe(0);
    expect(s.players[1].hero.hp).toBe(30 - CORRUPTION_DAMAGE);
  });

  it('넘치는 타락은 다음으로 이월되지 않는다', () => {
    const s = arena();
    s.players[0].corruption = 9;
    play(s, 'one_ring'); // 타락 +4 → 13 → 발동 후 0
    expect(s.players[0].corruption).toBe(0);
  });

  it('타락 피해는 방어도로 흡수된다', () => {
    const s = arena({ heroes: ['witchking', 'saruman'] });
    s.players[1].hero.armor = 5;
    s.players[1].corruption = 9;
    play(s, 'eye_of_sauron');
    expect(s.players[1].hero.armor).toBe(0);
    expect(s.players[1].hero.hp).toBe(27);
  });
});

describe('지형', () => {
  it('지형은 정해진 턴 수 동안 남고, 자기 턴이 끝날 때마다 1씩 줄어든다', () => {
    const s = arena();
    play(s, 'helms_deep'); // 3턴
    expect(s.players[0].location?.turnsLeft).toBe(3);
    endTurn(s);
    expect(s.players[0].location?.turnsLeft).toBe(2);
    endTurn(s); endTurn(s);
    expect(s.players[0].location?.turnsLeft).toBe(1);
    endTurn(s); endTurn(s);
    expect(s.players[0].location).toBeNull();
  });

  it('새 지형을 내면 기존 지형을 대체한다', () => {
    const s = arena();
    play(s, 'helms_deep');
    play(s, 'minas_tirith');
    expect(s.players[0].location?.cardId).toBe('minas_tirith');
  });

  it('턴 종료 효과는 마지막 턴에도 발동한 뒤 지형이 사라진다', () => {
    const s = arena();
    play(s, 'helms_deep');
    s.players[0].location!.turnsLeft = 1;
    endTurn(s);
    expect(ids(s, 0)).toEqual(['helm_defender']);
    expect(s.players[0].location).toBeNull();
  });
});

describe('영웅 능력', () => {
  it('아라곤 — 왕의 손길: 아군 하나의 체력을 2 회복', () => {
    const s = arena({ heroes: ['aragorn', 'saruman'] });
    s.players[0].hero.hp = 25;
    expect(power(s, hero(1))).toBe(false); // 아군만
    power(s, hero(0));
    expect(s.players[0].hero.hp).toBe(27);
  });

  it('갈라드리엘 — 로리엔의 축복: 아군 하수인 하나에게 가호', () => {
    const s = arena({ heroes: ['galadriel', 'saruman'] });
    const u = put(s, 0, 'dunlending');
    power(s, ref(u));
    expect(u.keywords).toContain('ward');
  });

  it('마술사왕 — 오크 소집: 2/2 모르도르 약탈자 소환', () => {
    const s = arena({ heroes: ['witchking', 'saruman'] });
    power(s);
    expect(ids(s, 0)).toEqual(['mordor_orc']);
    expect([s.players[0].board[0].atk, s.players[0].board[0].hp]).toEqual([2, 2]);
  });

  it('사루만 — 용광로의 갑주: 방어도 2', () => {
    const s = arena({ heroes: ['saruman', 'aragorn'] });
    power(s);
    expect(s.players[0].hero.armor).toBe(2);
  });

  it('빌보 — 반지 끼기(1): 아군 하수인 은신, 자신 타락 +1', () => {
    const s = arena({ heroes: ['bilbo', 'saruman'] });
    const u = put(s, 0, 'dunlending');
    power(s, ref(u));
    expect(u.keywords).toContain('stealth');
    expect(s.players[0].corruption).toBe(1);
    expect(s.players[0].hope).toBe(9);
  });

  it('간달프 — 지팡이의 불꽃: 하수인 하나에 2 피해', () => {
    const s = arena({ heroes: ['gandalf', 'saruman'] });
    const u = put(s, 1, 'uruk_warrior');
    power(s, ref(u));
    expect(u.hp).toBe(2);
  });

  it('프로도 — 골목쟁이네의 용기(1): 1장 뽑고 타락 +1', () => {
    const s = arena({ heroes: ['frodo', 'saruman'] });
    power(s);
    expect(s.players[0].hand).toHaveLength(1);
    expect(s.players[0].corruption).toBe(1);
  });

  it('세오덴 — 에오를의 후예여!(3): 3/2 돌격 로한 기병', () => {
    const s = arena({ heroes: ['theoden', 'saruman'] });
    power(s);
    expect(ids(s, 0)).toEqual(['rohan_rider_token']);
    expect(s.players[0].hope).toBe(7);
  });

  it('트롤 삼형제 — 양고기 굽기: 무작위 적에게 1 피해', () => {
    const s = arena({ heroes: ['troll_william', 'aragorn'] });
    power(s);
    expect(s.players[1].hero.hp).toBe(29); // 적이 영웅뿐
  });

  it('고블린 대왕 — 고블린 떼: 1/1 고블린 둘', () => {
    const s = arena({ heroes: ['great_goblin', 'aragorn'] });
    power(s);
    expect(ids(s, 0)).toEqual(['goblin', 'goblin']);
  });

  it('스마우그 — 용의 숨결: 모든 적에게 1 피해', () => {
    const s = arena({ heroes: ['smaug', 'aragorn'] });
    const a = put(s, 1, 'dunlending'); const b = put(s, 1, 'gondor_soldier');
    power(s);
    expect([s.players[1].hero.hp, a.hp, b.hp]).toEqual([29, 2, 1]);
  });

  it('나즈굴 — 검은 숨결: 적 타락 +2', () => {
    const s = arena({ heroes: ['nazgul_lord', 'aragorn'] });
    power(s);
    expect(s.players[1].corruption).toBe(2);
  });

  it('두린의 재앙 — 불꽃 채찍: 적 하수인 하나에 2 피해', () => {
    const s = arena({ heroes: ['balrog', 'aragorn'] });
    const u = put(s, 1, 'uruk_warrior');
    power(s, ref(u));
    expect(u.hp).toBe(2);
  });

  it('사우론의 입 — 거짓 증거: 적 타락 +1, 1장 뽑기', () => {
    const s = arena({ heroes: ['mouth', 'aragorn'] });
    power(s);
    expect(s.players[1].corruption).toBe(1);
    expect(s.players[0].hand).toHaveLength(1);
  });

  it('대상이 필요한 능력은 올바른 대상 없이는 쓸 수 없다', () => {
    const s = arena({ heroes: ['galadriel', 'saruman'] });
    expect(power(s)).toBe(false); // 아군 하수인이 없음
    expect(s.players[0].hope).toBe(10);
  });
});

describe('사용 후 손으로 돌아오는 주문', () => {
  it('절대반지는 쓰고 나면 다시 손으로 돌아온다', () => {
    const s = arena();
    play(s, 'one_ring');
    expect(handIds(s, 0).filter((c) => c === 'one_ring')).toHaveLength(1);
  });
});

describe('죽음 처리 순서', () => {
  it('한 번에 죽은 하수인들의 유언은 모두 제거된 뒤에 발동한다', () => {
    const s = arena({ heroes: ['witchking', 'aragorn'] });
    const b = put(s, 0, 'boromir'); // 유언: 아군 모두 +2/+1
    const c = put(s, 0, 'crebain');
    play(s, 'orodruin'); // 모두 4 피해 → 크레바인 사망, 보로미르(5/5)는 1 남음
    expect(live(s, c)).toBeUndefined();
    expect(b.hp).toBe(1);
  });

  it('유언으로 소환되거나 강화된 하수인만 남는다 (연쇄 사망 처리)', () => {
    const s = arena({ heroes: ['witchking', 'aragorn'] });
    put(s, 0, 'boromir', { hp: 1 });
    const survivor = put(s, 0, 'olog_hai'); // 6/7
    play(s, 'orodruin'); // 보로미르 사망 → 올로그하이(3 남음)에 +2/+1
    expect([survivor.atk, survivor.hp]).toEqual([8, 4]);
  });
});
