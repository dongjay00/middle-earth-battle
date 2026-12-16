import { describe, it, expect } from 'vitest';
import { arena, put, play, attack, endTurn, passRound, hero, ref, live, canAttack, attackTargets, validTargets, FILLER } from '../helpers';

describe('공격 기본 규칙', () => {
  it('하수인끼리 싸우면 서로의 공격력만큼 동시에 피해를 주고받는다', () => {
    const s = arena();
    const a = put(s, 0, 'dunlending'); // 3/3
    const b = put(s, 1, 'uruk_warrior'); // 3/4
    expect(attack(s, a, ref(b))).toBe(true);
    expect(live(s, a)).toBeUndefined();
    expect(b.hp).toBe(1);
  });

  it('영웅을 공격하면 하수인은 반격을 받지 않는다', () => {
    const s = arena();
    const a = put(s, 0, 'dunlending');
    attack(s, a, hero(1));
    expect(s.players[1].hero.hp).toBe(27);
    expect(a.hp).toBe(3);
  });

  it('하수인은 한 턴에 한 번만 공격한다', () => {
    const s = arena();
    const a = put(s, 0, 'dunlending');
    expect(attack(s, a, hero(1))).toBe(true);
    expect(attack(s, a, hero(1))).toBe(false);
    passRound(s);
    expect(attack(s, a, hero(1))).toBe(true);
  });

  it('공격력이 0인 하수인은 공격할 수 없다', () => {
    const s = arena();
    expect(canAttack(s, put(s, 0, 'bill_pony'))).toBe(false);
  });

  it('잠든(이번 턴에 소환된) 하수인은 공격할 수 없다', () => {
    const s = arena();
    const u = put(s, 0, 'dunlending', { sleeping: true });
    expect(canAttack(s, u)).toBe(false);
  });

  it('방어도는 영웅이 받는 피해를 먼저 흡수한다', () => {
    const s = arena();
    s.players[1].hero.armor = 2;
    attack(s, put(s, 0, 'olog_hai'), hero(1)); // 6 피해
    expect(s.players[1].hero.armor).toBe(0);
    expect(s.players[1].hero.hp).toBe(26);
  });
});

describe('방패벽 (guard)', () => {
  it('상대에게 방패벽 하수인이 있으면 그 하수인부터 공격해야 한다', () => {
    const s = arena();
    const a = put(s, 0, 'dunlending');
    const g = put(s, 1, 'gondor_soldier');
    const other = put(s, 1, FILLER);
    expect(attackTargets(s, a)).toEqual([ref(g)]);
    expect(attack(s, a, hero(1))).toBe(false);
    expect(attack(s, a, ref(other))).toBe(false);
    expect(attack(s, a, ref(g))).toBe(true);
  });

  it('은신한 방패벽은 방패벽으로 작동하지 않는다', () => {
    const s = arena();
    const a = put(s, 0, 'dunlending');
    put(s, 1, 'gondor_soldier', { kw: ['guard', 'stealth'] });
    expect(attackTargets(s, a)).toEqual([hero(1)]);
  });

  it('주문은 방패벽을 무시하고 대상을 고를 수 있다', () => {
    const s = arena();
    put(s, 1, 'gondor_soldier');
    expect(play(s, 'grond', { target: hero(1) }).ok).toBe(true);
    expect(s.players[1].hero.hp).toBe(25);
  });
});

describe('돌격 (charge) 과 기습 (rush)', () => {
  it('돌격 하수인은 소환된 턴에 영웅도 공격할 수 있다', () => {
    const s = arena();
    play(s, 'rohan_rider');
    const u = s.players[0].board[0];
    expect(attack(s, u, hero(1))).toBe(true);
  });

  it('기습 하수인은 소환된 턴에 하수인만 공격할 수 있다', () => {
    const s = arena();
    const foe = put(s, 1, FILLER);
    play(s, 'warg_rider');
    const u = s.players[0].board[0];
    expect(attackTargets(s, u)).toEqual([ref(foe)]);
    expect(attack(s, u, hero(1))).toBe(false);
    expect(attack(s, u, ref(foe))).toBe(true);
  });

  it('기습 하수인도 다음 턴부터는 영웅을 공격할 수 있다', () => {
    const s = arena();
    play(s, 'warg_rider');
    const u = s.players[0].board[0];
    passRound(s);
    expect(attack(s, u, hero(1))).toBe(true);
  });
});

describe('가호 (ward)', () => {
  it('처음 받는 피해를 완전히 막고 사라진다', () => {
    const s = arena();
    const w = put(s, 1, 'lorien_sentry'); // 1/1 가호
    const a = put(s, 0, 'dunlending');
    attack(s, a, ref(w));
    expect(live(s, w)).toBeDefined();
    expect(w.hp).toBe(1);
    expect(w.keywords).not.toContain('ward');
    expect(a.hp).toBe(2); // 반격은 그대로 받는다
  });

  it('범위 피해도 가호가 한 번 막는다', () => {
    const s = arena({ heroes: ['witchking', 'aragorn'] });
    const w = put(s, 1, 'haldir');
    play(s, 'orodruin');
    expect(w.hp).toBe(4);
    expect(w.keywords).not.toContain('ward');
  });

  it('처치 효과는 가호를 무시한다', () => {
    const s = arena({ heroes: ['witchking', 'aragorn'] });
    const w = put(s, 1, 'haldir');
    play(s, 'morgul_blade', { target: ref(w) });
    expect(live(s, w)).toBeUndefined();
  });
});

describe('은신 (stealth)', () => {
  it('은신한 적 하수인은 공격 대상이나 적의 주문·능력 대상이 될 수 없다', () => {
    const s = arena();
    const st = put(s, 1, 'ithilien_ranger');
    const a = put(s, 0, 'dunlending');
    expect(attackTargets(s, a)).toEqual([hero(1)]);
    expect(validTargets(s, 0, { kind: 'enemyUnit' })).toEqual([]);
    expect(play(s, 'morgul_blade', { target: ref(st) }).ok).toBe(false);
  });

  it('자신의 은신 하수인은 자기 주문의 대상이 될 수 있다', () => {
    const s = arena();
    const st = put(s, 0, 'ithilien_ranger');
    expect(validTargets(s, 0, { kind: 'friendlyUnit' })).toEqual([ref(st)]);
  });

  it('은신 하수인이 공격하면 은신이 풀린다', () => {
    const s = arena();
    const st = put(s, 0, 'ithilien_ranger');
    attack(s, st, hero(1));
    expect(st.keywords).not.toContain('stealth');
  });

  it('범위 피해는 은신 하수인에게도 들어간다', () => {
    const s = arena({ heroes: ['witchking', 'aragorn'] });
    const st = put(s, 1, 'ithilien_ranger');
    play(s, 'orodruin');
    expect(live(s, st)).toBeUndefined();
  });
});

describe('모르굴 독 (poison)', () => {
  it('독 하수인에게 피해를 입은 하수인은 체력과 상관없이 처치된다', () => {
    const s = arena();
    const n = put(s, 0, 'nazgul'); // 2/3 독
    const big = put(s, 1, 'olog_hai'); // 6/7
    attack(s, n, ref(big));
    expect(live(s, big)).toBeUndefined();
    expect(live(s, n)).toBeUndefined(); // 반격 6으로 나즈굴도 죽음
  });

  it('방어하는 쪽의 독도 공격자를 처치한다', () => {
    const s = arena();
    const big = put(s, 0, 'olog_hai');
    const n = put(s, 1, 'nazgul');
    attack(s, big, ref(n));
    expect(live(s, big)).toBeUndefined();
  });

  it('가호가 피해를 막으면 독도 통하지 않는다', () => {
    const s = arena();
    const n = put(s, 0, 'nazgul');
    const w = put(s, 1, 'haldir');
    attack(s, n, ref(w));
    expect(live(s, w)).toBeDefined();
  });

  it('독은 영웅에게는 추가 효과가 없다', () => {
    const s = arena();
    attack(s, put(s, 0, 'nazgul'), hero(1));
    expect(s.players[1].hero.hp).toBe(28);
  });
});

describe('기절 (stun)', () => {
  it('기절한 하수인은 다음 자기 턴에 공격할 수 없고, 그 턴이 끝나면 풀린다', () => {
    const s = arena({ heroes: ['witchking', 'aragorn'] });
    const target = put(s, 1, 'dunlending');
    play(s, 'shelob', { target: ref(target) });
    expect(target.stunned).toBe(true);
    endTurn(s); // 상대 턴
    expect(canAttack(s, target)).toBe(false);
    endTurn(s); // 상대 턴 종료 → 기절 해제
    expect(target.stunned).toBe(false);
    endTurn(s);
    expect(canAttack(s, target)).toBe(true);
  });
});
