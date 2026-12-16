import { describe, it, expect } from 'vitest';
import { arena, put, play, attack, endTurn, passRound, hero, ref, live, ids, handIds, canAttack, card, FILLER } from '../helpers';

const stats = (u: { atk: number; hp: number }) => [u.atk, u.hp];

describe('기본 능력치 (카드 정의와 소환 결과가 일치)', () => {
  const units: [string, number, number, number][] = [
    ['gondor_soldier', 1, 1, 2], ['ithilien_ranger', 2, 2, 2], ['rohan_rider', 3, 3, 2], ['tower_guard', 4, 3, 5],
    ['lorien_sentry', 1, 1, 1], ['haldir', 4, 2, 4], ['rivendell_loremaster', 4, 2, 4],
  ];
  for (const [id, cost, a, h] of units) {
    it(`${card(id).name}: 비용 ${cost}, ${a}/${h}`, () => {
      expect([card(id).cost, card(id).attack, card(id).health]).toEqual([cost, a, h]);
      const s = arena();
      play(s, id);
      expect(stats(s.players[0].board[0])).toEqual([a, h]);
    });
  }
});

describe('곤도르 · 로한', () => {
  it('곤도르 보병 — 방패벽', () => { expect(card('gondor_soldier').keywords).toContain('guard'); });

  it('성벽 궁수 — 등장: 적에게 1 피해', () => {
    const s = arena();
    play(s, 'wall_archer', { target: hero(1) });
    expect(s.players[1].hero.hp).toBe(29);
  });

  it('성벽 궁수 — 대상 종류(적)에 맞지 않는 대상을 지정하면 낼 수 없다', () => {
    const s = arena();
    expect(play(s, 'wall_archer', { target: hero(0) }).ok).toBe(false);
    expect(ids(s, 0)).toEqual([]);
    expect(s.players[0].hope).toBe(10);
  });

  it('성벽 궁수 — 등장 효과의 대상은 생략할 수 있다 (하수인은 그냥 소환)', () => {
    const s = arena();
    expect(play(s, 'wall_archer').ok).toBe(true);
    expect(s.players[1].hero.hp).toBe(30);
  });

  it('이실리엔 순찰자 — 은신', () => { expect(card('ithilien_ranger').keywords).toContain('stealth'); });
  it('로한 기병 — 돌격', () => { expect(card('rohan_rider').keywords).toContain('charge'); });
  it('성채 수비대 — 방패벽', () => { expect(card('tower_guard').keywords).toContain('guard'); });

  it('돌 암로스의 기사 — 가호, 등장: 아군 하수인 +1/+1 (대상 생략 가능)', () => {
    const s = arena();
    const u = put(s, 0, 'dunlending');
    play(s, 'swan_knight', { target: ref(u) });
    expect(stats(u)).toEqual([4, 4]);
    expect(s.players[0].board[1].keywords).toContain('ward');
    expect(play(s, 'swan_knight').ok).toBe(true);
  });

  it('에오메르 — 돌격, 등장: 다른 아군 기병(로한 기병·에오윈·세오덴)마다 +1/+1', () => {
    const s = arena();
    put(s, 0, 'rohan_rider'); put(s, 0, 'rohan_rider_token'); put(s, 0, 'eowyn'); put(s, 0, FILLER);
    play(s, 'eomer');
    const e = s.players[0].board.find((u) => u.cardId === 'eomer')!;
    expect(stats(e)).toEqual([8, 6]);
    expect(canAttack(s, e)).toBe(true);
  });

  it('파라미르 — 은신, 등장: 1장 + 은신한 다른 아군마다 1장 더 뽑기', () => {
    const s = arena();
    put(s, 0, 'ithilien_ranger'); put(s, 0, 'merry'); put(s, 0, FILLER);
    play(s, 'faramir');
    expect(s.players[0].hand).toHaveLength(3);
  });

  it('보로미르 — 방패벽, 유언: 아군 하수인 모두 +2/+1', () => {
    const s = arena({ heroes: ['witchking', 'aragorn'] });
    const b = put(s, 0, 'boromir'); const x = put(s, 0, FILLER);
    b.hp = 1;
    play(s, 'muster'); // 오크 셋
    const killer = put(s, 1, 'dunlending');
    endTurn(s);
    attack(s, killer, ref(b));
    expect(live(s, b)).toBeUndefined();
    expect(stats(x)).toEqual([5, 6]);
    expect(s.players[0].board.filter((u) => u.cardId === 'orc_grunt').every((u) => u.atk === 3 && u.hp === 2)).toBe(true);
  });

  it('에오윈 — 기습, 등장: 공격력 5 이상인 적 하수인을 처치 (그 미만은 대상 불가)', () => {
    const s = arena();
    const big = put(s, 1, 'olog_hai'); const small = put(s, 1, 'dunlending');
    expect(play(s, 'eowyn', { target: ref(small) }).ok).toBe(false); // 조건(공격력 5 이상)에 맞지 않는 대상
    expect(live(s, small)).toBeDefined();
    play(s, 'eowyn', { target: ref(big) });
    expect(live(s, big)).toBeUndefined();
  });

  it('세오덴 — 돌격, 등장: 양옆에 3/2 돌격 로한 기병 둘 소환', () => {
    const s = arena();
    play(s, 'theoden_card');
    expect(ids(s, 0)).toEqual(['rohan_rider_token', 'theoden_card', 'rohan_rider_token']);
    expect(s.players[0].board.every((u) => canAttack(s, u))).toBe(true);
  });

  it('곤도르의 봉화 — 카드 2장 뽑기', () => {
    const s = arena();
    play(s, 'beacons');
    expect(s.players[0].hand).toHaveLength(2);
  });

  it('방패 대형 — 아군 하수인 +1/+2와 방패벽', () => {
    const s = arena();
    const u = put(s, 0, 'dunlending');
    play(s, 'shield_wall', { target: ref(u) });
    expect(stats(u)).toEqual([4, 5]);
    expect(u.keywords).toContain('guard');
  });

  it('방패 대형 — 아군 하수인이 없으면 낼 수 없다', () => {
    const s = arena();
    expect(play(s, 'shield_wall').ok).toBe(false);
  });

  it('아셀라스 — 아군 체력 6 회복(최대 체력까지), 1장 뽑기', () => {
    const s = arena();
    s.players[0].hero.hp = 27;
    play(s, 'athelas', { target: hero(0) });
    expect(s.players[0].hero.hp).toBe(30);
    expect(s.players[0].hand).toHaveLength(1);
  });

  it('로히림의 돌격 — 아군 모두 +1/+1, 이번 턴에 소환된 하수인도 공격 가능', () => {
    const s = arena();
    play(s, 'dunlending');
    const u = s.players[0].board[0];
    expect(canAttack(s, u)).toBe(false);
    play(s, 'rohirrim_charge');
    expect(stats(u)).toEqual([4, 4]);
    expect(canAttack(s, u)).toBe(true);
  });

  it('사자의 군대 — 3/2 돌격 맹세를 어긴 자 셋', () => {
    const s = arena();
    play(s, 'army_of_dead');
    expect(ids(s, 0)).toEqual(['oathbreaker', 'oathbreaker', 'oathbreaker']);
    expect(s.players[0].board.every((u) => canAttack(s, u))).toBe(true);
  });

  it('헬름 협곡 — 지형(3), 내 턴 종료 시 1/2 방패벽 수비병', () => {
    const s = arena();
    play(s, 'helms_deep');
    endTurn(s);
    expect(ids(s, 0)).toEqual(['helm_defender']);
    expect(s.players[0].board[0].keywords).toContain('guard');
  });

  it('미나스 티리스 — 지형(3), 내 턴 시작 시 영웅 3 회복, 아군 하수인 +0/+1', () => {
    const s = arena();
    const u = put(s, 0, 'dunlending');
    play(s, 'minas_tirith');
    s.players[0].hero.hp = 20;
    passRound(s);
    expect(s.players[0].hero.hp).toBe(23);
    expect(stats(u)).toEqual([3, 4]);
  });
});

describe('요정', () => {
  it('로리엔 파수꾼 — 가호', () => { expect(card('lorien_sentry').keywords).toContain('ward'); });

  it('갈라드림 궁수 — 등장: 적에게 1 피해', () => {
    const s = arena();
    const u = put(s, 1, 'gondor_soldier');
    play(s, 'galadhrim_archer', { target: ref(u) });
    expect(u.hp).toBe(1);
  });

  it('어둠숲 정찰병 — 은신, 유언: 1장 뽑기', () => {
    const s = arena({ heroes: ['witchking', 'aragorn'] });
    put(s, 0, 'mirkwood_scout');
    play(s, 'orodruin');
    expect(s.players[0].hand).toHaveLength(1);
  });

  it('깊은골 학자 — 내 턴 종료 시 1장 뽑기, 자신 타락 +1', () => {
    const s = arena();
    put(s, 0, 'rivendell_loremaster');
    endTurn(s);
    expect(s.players[0].hand).toHaveLength(1);
    expect(s.players[0].corruption).toBe(1);
  });

  it('할디르 — 방패벽과 가호', () => { expect(card('haldir').keywords).toEqual(['guard', 'ward']); });

  it('레골라스 — 내 턴 종료 시 무작위 적에게 1 피해 두 번', () => {
    const s = arena();
    put(s, 0, 'legolas');
    endTurn(s);
    expect(s.players[1].hero.hp).toBe(28);
  });

  it('아르웬 — 등장: 아군 하수인 +2/+2와 가호', () => {
    const s = arena();
    const u = put(s, 0, 'dunlending');
    play(s, 'arwen', { target: ref(u) });
    expect(stats(u)).toEqual([5, 5]);
    expect(u.keywords).toContain('ward');
  });

  it('글로르핀델 — 가호, 등장: 적 하수인에게 4 피해', () => {
    const s = arena();
    const u = put(s, 1, 'olog_hai');
    play(s, 'glorfindel', { target: ref(u) });
    expect(u.hp).toBe(3);
    expect(s.players[0].board[0].keywords).toContain('ward');
  });

  it('엘론드 — 등장: 2장 뽑기, 영웅 5 회복, 타락 0', () => {
    const s = arena();
    s.players[0].hero.hp = 20; s.players[0].corruption = 7;
    play(s, 'elrond');
    expect(s.players[0].hand).toHaveLength(2);
    expect(s.players[0].hero.hp).toBe(25);
    expect(s.players[0].corruption).toBe(0);
  });

  it('엘베레스여! — 하수인에게 3 피해, 망령이면 처치', () => {
    const s = arena();
    const a = put(s, 1, 'olog_hai'); const w = put(s, 1, 'nazgul', { hp: 9 });
    play(s, 'elbereth', { target: ref(a) });
    expect(a.hp).toBe(4);
    play(s, 'elbereth', { target: ref(w) });
    expect(live(s, w)).toBeUndefined();
  });

  it('브루이넨의 홍수 — 모든 적 하수인에게 3 피해 (아군은 무사)', () => {
    const s = arena();
    const mine = put(s, 0, 'dunlending'); const a = put(s, 1, 'dunlending'); const b = put(s, 1, 'olog_hai');
    play(s, 'bruinen_flood');
    expect(live(s, a)).toBeUndefined();
    expect(b.hp).toBe(4);
    expect(mine.hp).toBe(3);
  });

  it('갈라드리엘의 거울 — 2장 뽑기, 그중 주문의 비용 1 감소', () => {
    const s = arena();
    s.players[0].deck = [{ uid: 9001, cardId: 'beacons' }, { uid: 9002, cardId: FILLER }];
    play(s, 'mirror');
    const spell = s.players[0].hand.find((h) => h.cardId === 'beacons')!;
    const unit = s.players[0].hand.find((h) => h.cardId === FILLER)!;
    expect(spell.costMod).toBe(-1);
    expect(unit.costMod ?? 0).toBe(0);
  });

  it('렘바스 — 아군 하수인 +1/+2', () => {
    const s = arena();
    const u = put(s, 0, 'dunlending');
    play(s, 'lembas', { target: ref(u) });
    expect(stats(u)).toEqual([4, 5]);
  });

  it('요정 망토 — 아군 하수인 은신, 1장 뽑기', () => {
    const s = arena();
    const u = put(s, 0, 'dunlending');
    play(s, 'elven_cloak', { target: ref(u) });
    expect(u.keywords).toContain('stealth');
    expect(s.players[0].hand).toHaveLength(1);
  });

  it('회색 항구로 — 하수인을 소유자의 손으로 되돌림 (강화는 사라짐)', () => {
    const s = arena();
    const u = put(s, 1, 'olog_hai', { atk: 10 });
    play(s, 'grey_havens', { target: ref(u) });
    expect(live(s, u)).toBeUndefined();
    expect(handIds(s, 1)).toContain('olog_hai');
  });

  it('로슬로리엔 — 지형(3), 내 턴 종료 시 모든 아군 2 회복, 가호 없는 아군 하나에 가호', () => {
    const s = arena();
    const u = put(s, 0, 'dunlending', { hp: 1 }); u.maxHp = 3;
    s.players[0].hero.hp = 25;
    play(s, 'lothlorien');
    endTurn(s);
    expect(s.players[0].hero.hp).toBe(27);
    expect(u.hp).toBe(3);
    expect(u.keywords).toContain('ward');
  });

  it('깊은골 — 지형(2), 내 턴 시작 시 1장 뽑기, 타락 −2 (0 미만으로는 안 내려감)', () => {
    const s = arena();
    play(s, 'rivendell');
    s.players[0].corruption = 1;
    passRound(s);
    expect(s.players[0].corruption).toBe(0);
    expect(s.players[0].hand).toHaveLength(2); // 지형 1장 + 턴 드로우 1장
  });
});
