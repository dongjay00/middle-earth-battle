import { describe, it, expect } from 'vitest';
import { arena, put, play, attack, endTurn, hero, ref, live, ids, handIds, canAttack, card, FILLER } from '../helpers';

const stats = (u: { atk: number; hp: number }) => [u.atk, u.hp];

describe('중립 — 호빗', () => {
  it('샤이어 정원사 — 등장: 영웅 2 회복', () => {
    const s = arena();
    s.players[0].hero.hp = 25;
    play(s, 'shire_gardener');
    expect(s.players[0].hero.hp).toBe(27);
  });

  it('조랑말 빌 — 0/4 방패벽', () => {
    expect([card('bill_pony').attack, card('bill_pony').health]).toEqual([0, 4]);
    expect(card('bill_pony').keywords).toContain('guard');
  });

  it('메리아독 — 은신, 등장: 적 하수인 공격력 −2', () => {
    const s = arena();
    const u = put(s, 1, 'olog_hai');
    play(s, 'merry', { target: ref(u) });
    expect(u.atk).toBe(4);
  });

  it('페레그린 — 등장: 2장 뽑기, 자신 타락 +2', () => {
    const s = arena();
    play(s, 'pippin');
    expect(s.players[0].hand).toHaveLength(2);
    expect(s.players[0].corruption).toBe(2);
  });

  it('골룸 — 은신, 유언: 적 영웅 2 피해와 적 타락 +1', () => {
    const s = arena({ heroes: ['witchking', 'aragorn'] });
    put(s, 0, 'gollum');
    play(s, 'orodruin');
    expect(s.players[1].hero.hp).toBe(28);
    expect(s.players[1].corruption).toBe(1);
  });

  it('빌보 배긴스 — 은신, 등장: 상대 덱의 무작위 카드 1장을 복사해 손에 넣음 (상대 덱은 그대로)', () => {
    const s = arena();
    s.players[1].deck = [{ uid: 7001, cardId: 'boromir' }];
    play(s, 'bilbo_card');
    expect(handIds(s, 0)).toEqual(['boromir']);
    expect(s.players[1].deck).toHaveLength(1);
  });

  it('빌보 배긴스 — 상대 덱이 비었으면 아무것도 얻지 못한다', () => {
    const s = arena();
    s.players[1].deck = [];
    play(s, 'bilbo_card');
    expect(s.players[0].hand).toHaveLength(0);
  });

  it('샘와이즈 감지 — 방패벽, 내 턴 종료 시 영웅 2 회복, 타락 −1', () => {
    const s = arena();
    put(s, 0, 'sam');
    s.players[0].hero.hp = 20; s.players[0].corruption = 3;
    endTurn(s);
    expect(s.players[0].hero.hp).toBe(22);
    expect(s.players[0].corruption).toBe(2);
  });

  it('프로도 배긴스 — 등장: 손에 절대반지', () => {
    const s = arena();
    play(s, 'frodo_card');
    expect(handIds(s, 0)).toEqual(['one_ring']);
  });

  it('절대반지 — 2장 뽑기, 아군 하수인 모두 은신, 자신 타락 +4, 손으로 돌아옴', () => {
    const s = arena();
    const a = put(s, 0, 'dunlending'); const b = put(s, 0, 'huorn');
    play(s, 'one_ring');
    expect([a, b].every((u) => u.keywords.includes('stealth'))).toBe(true);
    expect(s.players[0].corruption).toBe(4);
    expect(handIds(s, 0).sort()).toEqual([FILLER, FILLER, 'one_ring'].sort());
  });
});

describe('중립 — 난쟁이 · 그 밖의 자유민', () => {
  it('에레보르 수호병 — 2/4 방패벽', () => { expect(card('erebor_guard').keywords).toContain('guard'); });
  it('철산의 창병 — 4/4 기습', () => { expect(card('iron_hills').keywords).toContain('rush'); });

  it('김리 — 방패벽, 피해를 받고 살아남을 때마다 공격력 +1', () => {
    const s = arena();
    const g = put(s, 1, 'gimli');
    attack(s, put(s, 0, 'orc_grunt'), ref(g));
    attack(s, put(s, 0, 'orc_grunt'), ref(g));
    expect(stats(g)).toEqual([5, 3]);
  });

  it('김리 — 가호로 막은 피해에는 발동하지 않는다', () => {
    const s = arena();
    const g = put(s, 1, 'gimli', { kw: ['guard', 'ward'] });
    attack(s, put(s, 0, 'orc_grunt'), ref(g));
    expect(g.atk).toBe(3);
  });

  it('안개산맥의 독수리 — 3/3 돌격', () => {
    const s = arena();
    play(s, 'eagle');
    expect(canAttack(s, s.players[0].board[0])).toBe(true);
  });

  it('후오른 — 2/5 방패벽', () => { expect(card('huorn').keywords).toContain('guard'); });

  it('바르드 — 등장: 손에 검은 화살', () => {
    const s = arena();
    play(s, 'bard');
    expect(handIds(s, 0)).toEqual(['black_arrow']);
  });

  it('검은 화살 — 하수인 처치, 용이면 적 영웅에게도 10 피해', () => {
    const s = arena();
    const troll = put(s, 1, 'olog_hai');
    play(s, 'black_arrow', { target: ref(troll) });
    expect(live(s, troll)).toBeUndefined();
    expect(s.players[1].hero.hp).toBe(30);
    const drake = put(s, 1, 'young_drake');
    play(s, 'black_arrow', { target: ref(drake) });
    expect(s.players[1].hero.hp).toBe(20);
  });

  it('소린 참나무방패 — 등장: 2/3 난쟁이 전사 둘', () => {
    const s = arena();
    play(s, 'thorin');
    expect(ids(s, 0)).toEqual(['thorin', 'dwarf_token', 'dwarf_token']);
    expect(stats(s.players[0].board[1])).toEqual([2, 3]);
  });

  it('베오른 — 기습, 내 턴 종료 시 체력 완전 회복', () => {
    const s = arena();
    const b = put(s, 0, 'beorn', { hp: 1 });
    endTurn(s);
    expect(b.hp).toBe(6);
  });

  it('과이히르 — 돌격, 등장: 다른 아군 하수인 하나를 손으로 되돌림', () => {
    const s = arena();
    const u = put(s, 0, 'dunlending', { hp: 1 });
    play(s, 'gwaihir', { target: ref(u) });
    expect(live(s, u)).toBeUndefined();
    expect(handIds(s, 0)).toEqual(['dunlending']);
    expect(canAttack(s, s.players[0].board[0])).toBe(true);
  });

  it('톰 봄바딜 — 등장: 다른 모든 하수인 기절, 자신 타락 0', () => {
    const s = arena();
    const a = put(s, 0, 'dunlending'); const b = put(s, 1, 'dunlending');
    s.players[0].corruption = 6;
    play(s, 'bombadil');
    expect(a.stunned && b.stunned).toBe(true);
    expect(s.players[0].board.find((u) => u.cardId === 'bombadil')!.stunned).toBe(false);
    expect(s.players[0].corruption).toBe(0);
  });

  it('나무수염 — 방패벽, 등장: 적 지형 파괴, 무작위 적 하수인 둘에게 4 피해', () => {
    const s = arena();
    s.players[1].location = { uid: 7001, cardId: 'orthanc', turnsLeft: 3 };
    const a = put(s, 1, 'olog_hai'); const b = put(s, 1, 'olog_hai'); const c = put(s, 1, 'olog_hai');
    play(s, 'treebeard');
    expect(s.players[1].location).toBeNull();
    expect([a, b, c].filter((u) => u.hp === 3)).toHaveLength(2); // 서로 다른 둘
    expect([a, b, c].filter((u) => u.hp === 7)).toHaveLength(1);
  });

  it('간달프(회색) — 등장: 적 하수인 처치, 유언: 손에 백색의 간달프', () => {
    const s = arena({ heroes: ['witchking', 'aragorn'] });
    const foe = put(s, 1, 'olog_hai');
    play(s, 'gandalf_grey', { target: ref(foe) });
    expect(live(s, foe)).toBeUndefined();
    s.players[0].board[0].hp = 1;
    s.players[0].hope = 10;
    play(s, 'orodruin');
    expect(handIds(s, 0)).toContain('white_gandalf');
  });

  it('간달프(백색) — 가호, 등장: 다른 아군 +2/+2와 모든 아군 체력 완전 회복', () => {
    const s = arena();
    const u = put(s, 0, 'dunlending', { hp: 1 });
    s.players[0].hero.hp = 10;
    play(s, 'white_gandalf');
    expect(stats(u)).toEqual([5, 5]);
    expect(s.players[0].hero.hp).toBe(30);
    expect(s.players[0].board.find((x) => x.cardId === 'white_gandalf')!.keywords).toContain('ward');
  });

  it('달리는 조랑말 여관 — 지형(2), 턴 종료 시 영웅 2 회복, 이번 턴 3장 이상 냈으면 1장 뽑기', () => {
    const s = arena();
    s.players[0].hero.hp = 20;
    play(s, 'prancing_pony'); // 1장
    play(s, 'hope_spark'); play(s, 'hope_spark'); // 3장
    endTurn(s);
    expect(s.players[0].hero.hp).toBe(22);
    expect(s.players[0].hand).toHaveLength(1);

    const t = arena();
    t.players[0].hero.hp = 20;
    play(t, 'prancing_pony');
    endTurn(t);
    expect(t.players[0].hero.hp).toBe(22);
    expect(t.players[0].hand).toHaveLength(0);
  });
});

describe('토큰', () => {
  const tokens: [string, number, number, string[]][] = [
    ['orc_grunt', 1, 1, []], ['goblin', 1, 1, []], ['rohan_rider_token', 3, 2, ['charge']], ['oathbreaker', 3, 2, ['charge']],
    ['helm_defender', 1, 2, ['guard']], ['uruk_token', 3, 3, []], ['dwarf_token', 2, 3, []], ['white_gandalf', 6, 8, ['ward']],
  ];
  for (const [id, a, h, kw] of tokens) {
    it(`${card(id).name}: ${a}/${h}${kw.length ? ' ' + kw.join(',') : ''} (수집 불가 토큰)`, () => {
      const c = card(id);
      expect([c.attack, c.health]).toEqual([a, h]);
      expect(c.keywords ?? []).toEqual(kw);
      expect(c.token).toBe(true);
    });
  }
});

describe('스토리 전용 적', () => {
  it('트롤 요리사 — 등장: 무작위 적 하수인 하나에 2 피해 (하수인이 없으면 무효)', () => {
    const s = arena();
    const u = put(s, 1, 'dunlending');
    play(s, 'troll_cook');
    expect(u.hp).toBe(1);
    const t = arena();
    play(t, 'troll_cook');
    expect(t.players[1].hero.hp).toBe(30);
  });

  it('고블린 대장 — 등장: 1/1 고블린', () => {
    const s = arena();
    play(s, 'goblin_captain');
    expect(ids(s, 0)).toEqual(['goblin_captain', 'goblin']);
  });

  it('고블린 채찍잡이 — 등장: 다른 아군 고블린 +1 공격력', () => {
    const s = arena();
    const g = put(s, 0, 'goblin'); const o = put(s, 0, 'orc_grunt');
    play(s, 'goblin_scribe');
    expect([g.atk, o.atk]).toEqual([2, 1]);
  });

  it('용의 보물더미 — 지형(3), 내 턴 시작 시 방어도 4', () => {
    const s = arena();
    play(s, 'smaug_hoard');
    endTurn(s); endTurn(s);
    expect(s.players[0].hero.armor).toBe(4);
  });

  it('불도마뱀 — 용, 등장: 무작위 적에게 1 피해', () => {
    const s = arena();
    play(s, 'young_drake');
    expect(s.players[1].hero.hp).toBe(29);
    expect(card('young_drake').tribe).toBe('dragon');
  });

  it('반지악령 — 망령, 모르굴 독', () => {
    expect(card('ringwraith').tribe).toBe('wraith');
    expect(card('ringwraith').keywords).toContain('poison');
  });

  it('우둔의 불꽃 — 모든 적 하수인 2 피해, 적 영웅 2 피해', () => {
    const s = arena();
    const u = put(s, 1, 'dunlending');
    play(s, 'flame_of_udun');
    expect([u.hp, s.players[1].hero.hp]).toEqual([1, 28]);
  });

  it('바위트롤·와르그·모리아 오크·동굴 트롤 능력치', () => {
    expect([card('stone_troll').attack, card('stone_troll').health]).toEqual([5, 6]);
    expect(card('warg').keywords).toContain('rush');
    expect([card('moria_orc').attack, card('moria_orc').health]).toEqual([2, 2]);
    expect(card('cave_troll').keywords).toContain('guard');
  });
});
