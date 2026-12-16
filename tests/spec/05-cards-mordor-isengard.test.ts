import { describe, it, expect } from 'vitest';
import { arena, put, play, attack, endTurn, passRound, hero, ref, live, ids, handIds, canAttack, card, FILLER } from '../helpers';

const stats = (u: { atk: number; hp: number }) => [u.atk, u.hp];

describe('모르도르', () => {
  it('모르도르 약탈자 — 1비용 2/2', () => {
    expect([card('mordor_orc').cost, card('mordor_orc').attack, card('mordor_orc').health]).toEqual([1, 2, 2]);
  });
  it('모란논 경비대 — 2/3 방패벽', () => {
    expect(card('morannon_guard').keywords).toContain('guard');
  });

  it('고르바그 — 등장: 1/1 모르도르 오크 둘', () => {
    const s = arena();
    play(s, 'gorbag');
    expect(ids(s, 0)).toEqual(['gorbag', 'orc_grunt', 'orc_grunt']);
  });

  it('하라드림 궁수 — 등장: 적에게 2 피해', () => {
    const s = arena();
    play(s, 'haradrim_archer', { target: hero(1) });
    expect(s.players[1].hero.hp).toBe(28);
  });

  it('동부인 창병 — 3/5, 효과 없음', () => { expect(card('easterling').text).toBe(''); });

  it('샤그라트 — 등장: 다른 아군 오크 모두 +1/+1 (오크가 아니면 제외)', () => {
    const s = arena();
    const o = put(s, 0, 'orc_grunt'); const m = put(s, 0, 'mordor_orc'); const man = put(s, 0, 'easterling');
    play(s, 'shagrat');
    expect(stats(o)).toEqual([2, 2]);
    expect(stats(m)).toEqual([3, 3]);
    expect(stats(man)).toEqual([3, 5]);
    expect(stats(s.players[0].board[3])).toEqual([4, 4]);
  });

  it('나즈굴 — 3비용 2/3 모르굴 독, 등장: 적 타락 +1', () => {
    const s = arena();
    play(s, 'nazgul');
    expect(s.players[1].corruption).toBe(1);
    expect(s.players[0].board[0].keywords).toContain('poison');
  });

  it('올로그하이 — 6/7, 효과 없음', () => { expect(card('olog_hai').text).toBe(''); });

  it('무마킬 — 방패벽, 등장: 모든 적 하수인에게 1 피해', () => {
    const s = arena();
    const a = put(s, 1, 'orc_grunt'); const b = put(s, 1, 'dunlending'); const mine = put(s, 0, 'orc_grunt');
    play(s, 'mumak');
    expect(live(s, a)).toBeUndefined();
    expect(b.hp).toBe(2);
    expect(live(s, mine)).toBeDefined();
  });

  it('고스모그 — 내 턴 종료 시 모르도르 약탈자 소환', () => {
    const s = arena();
    put(s, 0, 'gothmog');
    endTurn(s);
    expect(ids(s, 0)).toEqual(['gothmog', 'mordor_orc']);
  });

  it('쉴로브 — 모르굴 독, 등장: 적 하수인 하나 기절', () => {
    const s = arena();
    const u = put(s, 1, 'olog_hai');
    play(s, 'shelob', { target: ref(u) });
    expect(u.stunned).toBe(true);
  });

  it('사우론의 입 — 등장: 상대 손패 무작위 1장 버리기, 적 타락 +2', () => {
    const s = arena();
    s.players[1].hand = [{ uid: 8001, cardId: 'boromir' }, { uid: 8002, cardId: 'eowyn' }];
    play(s, 'mouth_card');
    expect(s.players[1].hand).toHaveLength(1);
    expect(s.players[1].corruption).toBe(2);
  });

  it('사우론의 눈 — 적 타락 +2, 1장 뽑기', () => {
    const s = arena();
    play(s, 'eye_of_sauron');
    expect(s.players[1].corruption).toBe(2);
    expect(s.players[0].hand).toHaveLength(1);
  });

  it('모르굴 칼날 — 적 하수인 처치, 적 타락 +1 (아군은 대상 불가)', () => {
    const s = arena();
    const mine = put(s, 0, 'olog_hai'); const foe = put(s, 1, 'olog_hai');
    expect(play(s, 'morgul_blade', { target: ref(mine) }).ok).toBe(false);
    play(s, 'morgul_blade', { target: ref(foe) });
    expect(live(s, foe)).toBeUndefined();
    expect(s.players[1].corruption).toBe(1);
  });

  it('어둠의 징집 — 1/1 오크 셋', () => {
    const s = arena();
    play(s, 'muster');
    expect(ids(s, 0)).toEqual(['orc_grunt', 'orc_grunt', 'orc_grunt']);
  });

  it('그론드 — 적에게 5 피해, 적 지형 파괴', () => {
    const s = arena();
    s.players[1].location = { uid: 7001, cardId: 'minas_tirith', turnsLeft: 3 };
    play(s, 'grond', { target: hero(1) });
    expect(s.players[1].hero.hp).toBe(25);
    expect(s.players[1].location).toBeNull();
  });

  it('오로드루인의 분화 — 아군 포함 모든 하수인에게 4 피해', () => {
    const s = arena();
    const a = put(s, 0, 'olog_hai'); const b = put(s, 1, 'easterling');
    play(s, 'orodruin');
    expect(a.hp).toBe(3);
    expect(b.hp).toBe(1);
  });

  it('바랏두르 — 지형(3), 내 턴 시작 시 약탈자 소환과 적 타락 +1', () => {
    const s = arena();
    play(s, 'barad_dur');
    passRound(s);
    expect(ids(s, 0)).toEqual(['mordor_orc']);
    expect(s.players[1].corruption).toBe(1);
  });

  it('미나스 모르굴 — 지형(2), 내 턴 종료 시 무작위 적에게 2 피해', () => {
    const s = arena();
    play(s, 'minas_morgul');
    endTurn(s);
    expect(s.players[1].hero.hp).toBe(28);
  });
});

describe('아이센가드', () => {
  it('크레바인 떼 — 1/2, 유언: 1장 뽑기', () => {
    const s = arena();
    const c = put(s, 0, 'crebain');
    play(s, 'blasting_fire', { target: ref(c) });
    expect(s.players[0].hand).toHaveLength(1);
  });

  it('와르그 기수 — 3/1 기습', () => { expect(card('warg_rider').keywords).toContain('rush'); });
  it('던랜드 야만인 — 2비용 3/3', () => { expect([card('dunlending').cost, card('dunlending').attack, card('dunlending').health]).toEqual([2, 3, 3]); });

  it('아이센가드 대장장이 — 등장: 아군 하수인 +2/+0, 방어도 1 (대상 없어도 방어도는 얻음)', () => {
    const s = arena();
    const u = put(s, 0, 'dunlending');
    play(s, 'isengard_smith', { target: ref(u) });
    expect(stats(u)).toEqual([5, 3]);
    expect(s.players[0].hero.armor).toBe(1);
    play(s, 'isengard_smith');
    expect(s.players[0].hero.armor).toBe(2);
  });

  it('우루크하이 석궁병 — 등장: 적에게 2 피해', () => {
    const s = arena();
    const u = put(s, 1, 'dunlending');
    play(s, 'uruk_crossbow', { target: ref(u) });
    expect(u.hp).toBe(1);
  });

  it('그리마 — 등장: 적 하수인 공격력 −3 (0 아래로는 안 내려감)', () => {
    const s = arena();
    const u = put(s, 1, 'gondor_soldier');
    play(s, 'grima', { target: ref(u) });
    expect(u.atk).toBe(0);
    expect(canAttack(s, u)).toBe(false);
  });

  it('우글룩 — 기습, 등장: 다른 아군 우루크하이 모두 +1/+1', () => {
    const s = arena();
    const a = put(s, 0, 'uruk_warrior'); const b = put(s, 0, 'uruk_token'); const c = put(s, 0, 'dunlending');
    play(s, 'ugluk');
    expect(stats(a)).toEqual([4, 5]);
    expect(stats(b)).toEqual([4, 4]);
    expect(stats(c)).toEqual([3, 3]);
  });

  it('아이센가드 투석기 — 내 턴 종료 시 무작위 적에게 2 피해', () => {
    const s = arena();
    put(s, 0, 'siege_ballista');
    endTurn(s);
    expect(s.players[1].hero.hp).toBe(28);
  });

  it('우루크하이 광전사 — 방패벽, 피해를 받고 살아남을 때마다 공격력 +2', () => {
    const s = arena();
    const b = put(s, 1, 'berserker');
    attack(s, put(s, 0, 'orc_grunt'), ref(b));
    expect(stats(b)).toEqual([8, 5]);
  });

  it('사루만의 목소리 — 공격력 3 이하인 적 하수인을 빼앗음 (빼앗은 하수인은 잠든 상태)', () => {
    const s = arena();
    const big = put(s, 1, 'olog_hai'); const small = put(s, 1, 'dunlending');
    expect(play(s, 'saruman_voice', { target: ref(big) }).ok).toBe(false);
    play(s, 'saruman_voice', { target: ref(small) });
    expect(small.owner).toBe(0);
    expect(ids(s, 0)).toEqual(['dunlending']);
    expect(canAttack(s, small)).toBe(false);
  });

  it('오르상크의 폭약 — 하수인에 5 피해, 양옆에 2 피해', () => {
    const s = arena();
    const l = put(s, 1, 'dunlending'); const m = put(s, 1, 'olog_hai'); const r = put(s, 1, 'gondor_soldier'); const far = put(s, 1, 'dunlending');
    play(s, 'blasting_fire', { target: ref(m) });
    expect([l.hp, m.hp, far.hp]).toEqual([1, 2, 3]);
    expect(live(s, r)).toBeUndefined();
  });

  it('강철 단조 — 방어도 4, 1장 뽑기', () => {
    const s = arena();
    play(s, 'forge_armor');
    expect(s.players[0].hero.armor).toBe(4);
    expect(s.players[0].hand).toHaveLength(1);
  });

  it('우루크하이 번식장 — 3/3 우루크하이 둘, 방어도 2', () => {
    const s = arena();
    play(s, 'breeding_pits');
    expect(ids(s, 0)).toEqual(['uruk_token', 'uruk_token']);
    expect(s.players[0].hero.armor).toBe(2);
  });

  it('용광로의 불길 — 모든 적(영웅 포함)에게 2 피해', () => {
    const s = arena();
    const u = put(s, 1, 'dunlending'); const mine = put(s, 0, 'dunlending');
    play(s, 'furnace_fire');
    expect([s.players[1].hero.hp, u.hp, mine.hp]).toEqual([28, 1, 3]);
  });

  it('오르상크 — 지형(3), 내 턴 종료 시 방어도 3과 무작위 아군 하수인 +1/+1', () => {
    const s = arena();
    const u = put(s, 0, 'dunlending');
    play(s, 'orthanc');
    endTurn(s);
    expect(s.players[0].hero.armor).toBe(3);
    expect(stats(u)).toEqual([4, 4]);
  });

  it('아이센가드 갱도 — 지형(2), 내 턴 시작 시 3/3 우루크하이', () => {
    const s = arena();
    play(s, 'isengard_pits');
    passRound(s);
    expect(ids(s, 0)).toEqual(['uruk_token']);
  });
});

describe('손에 들어간 카드는 정의된 카드 그대로다', () => {
  it('빼앗긴 하수인이 손으로 돌아가면 원래 주인이 아닌 현재 주인의 손으로 간다', () => {
    const s = arena();
    const u = put(s, 1, 'dunlending');
    play(s, 'saruman_voice', { target: ref(u) });
    play(s, 'grey_havens', { target: ref(u) });
    expect(handIds(s, 0)).toContain('dunlending');
    expect(handIds(s, 1)).not.toContain('dunlending');
  });
  it('FILLER 카드는 효과가 없다 (테스트의 기본 덱)', () => { expect(card(FILLER).text).toBe(''); });
});
