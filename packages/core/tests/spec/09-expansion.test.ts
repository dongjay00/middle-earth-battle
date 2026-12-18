import { describe, it, expect } from 'vitest';
import { arena, put, play, power, attack, endTurn, passRound, hero, ref, live, ids, handIds, canAttack, card, FILLER } from '../helpers';
import { DECKS } from '../../src/engine/decks';
import { STORY_RULES } from '../../src/engine/engine';
import { deckProblems, poolFor } from '../../src/engine/deckrules';

const stats = (u: { atk: number; hp: number }) => [u.atk, u.hp];
const story = (id: string) => { const s = arena(); s.storyId = id; return s; };

describe('발굴', () => {
  it('덱에서 비용이 가장 높은 카드를 뽑는다 (같으면 위쪽 카드)', () => {
    const s = arena();
    s.players[0].deck = [{ uid: 9001, cardId: 'gondor_soldier' }, { uid: 9002, cardId: 'treebeard' }, { uid: 9003, cardId: 'thorin' }, { uid: 9004, cardId: 'olog_hai' }];
    play(s, 'dwarf_miner');
    expect(handIds(s, 0)).toEqual(['treebeard']);
    expect(s.players[0].deck.map((c) => c.cardId)).toEqual(['gondor_soldier', 'thorin', 'olog_hai']);
  });
  it('덱이 비었으면 일반 드로우처럼 탈진 피해를 받는다', () => {
    const s = arena();
    s.players[0].deck = [];
    play(s, 'dwarf_miner');
    expect(s.players[0].hero.hp).toBe(29);
  });
});

describe('에레보르 (난쟁이)', () => {
  it('다인 — 대장간 망치: 아군 하수인 +1/+1', () => {
    const s = arena({ heroes: ['dain', 'aragorn'] });
    const u = put(s, 0, 'dunlending');
    power(s, ref(u));
    expect(stats(u)).toEqual([4, 4]);
  });
  it('소린 — 왕의 부름: 1/2 방패벽 신병', () => {
    const s = arena({ heroes: ['thorin_hero', 'aragorn'] });
    power(s);
    expect(ids(s, 0)).toEqual(['dwarf_recruit']);
    expect(s.players[0].board[0].keywords).toContain('guard');
  });
  it('에레보르 방패병 — 1/4 방패벽', () => { expect(card('erebor_shield').keywords).toContain('guard'); });
  it('철산 도끼병 — 피해를 받을 때마다 공격력 +1', () => {
    const s = arena();
    const a = put(s, 1, 'iron_axe');
    attack(s, put(s, 0, 'orc_grunt'), ref(a));
    expect(stats(a)).toEqual([3, 3]);
  });
  it('청색산맥 대장장이 — 등장: 아군 하수인 +1/+2', () => {
    const s = arena();
    const u = put(s, 0, 'dunlending');
    play(s, 'blue_smith', { target: ref(u) });
    expect(stats(u)).toEqual([4, 5]);
  });
  it('발린 — 등장: 다른 아군 난쟁이만 +1/+1', () => {
    const s = arena();
    const d = put(s, 0, 'erebor_shield'); const m = put(s, 0, 'dunlending');
    play(s, 'balin');
    expect(stats(d)).toEqual([2, 5]);
    expect(stats(m)).toEqual([3, 3]);
  });
  it('드왈린 — 기습, 피해를 받을 때마다 공격력 +1', () => {
    const s = arena();
    play(s, 'dwalin');
    const d = s.players[0].board[0];
    const foe = put(s, 1, 'dunlending');
    attack(s, d, ref(foe));
    expect(stats(d)).toEqual([6, 1]);
  });
  it('필리 — 등장: 2/2 기습 킬리', () => {
    const s = arena();
    play(s, 'fili');
    expect(ids(s, 0)).toEqual(['fili', 'kili']);
    expect(s.players[0].board[1].keywords).toContain('rush');
  });
  it('다인 무쇠발(카드) — 기습, 등장: 방어도 5', () => {
    const s = arena();
    play(s, 'dain_card');
    expect(s.players[0].hero.armor).toBe(5);
  });
  it('멧돼지 기병 — 4/4 돌격', () => {
    const s = arena();
    play(s, 'boar_rider');
    expect(canAttack(s, s.players[0].board[0])).toBe(true);
  });
  it('큰까마귀 로악 — 등장: 1장 뽑기', () => {
    const s = arena();
    play(s, 'roac');
    expect(s.players[0].hand).toHaveLength(1);
  });
  it('아르켄스톤 — 1장 뽑기, 아군 모두 +1/+1, 자신 타락 +3', () => {
    const s = arena();
    const u = put(s, 0, 'dunlending');
    play(s, 'arkenstone');
    expect(stats(u)).toEqual([4, 4]);
    expect(s.players[0].corruption).toBe(3);
    expect(s.players[0].hand).toHaveLength(1);
  });
  it('미스릴 갑옷 — +0/+3과 가호', () => {
    const s = arena();
    const u = put(s, 0, 'dunlending');
    play(s, 'mithril', { target: ref(u) });
    expect(stats(u)).toEqual([3, 6]);
    expect(u.keywords).toContain('ward');
  });
  it('산 아래의 노래 — 1장 뽑기, 방어도 2', () => {
    const s = arena();
    play(s, 'dwarf_song');
    expect([s.players[0].hand.length, s.players[0].hero.armor]).toEqual([1, 2]);
  });
  it('도끼 투척 — 하수인에게 2 피해 (영웅은 대상 불가)', () => {
    const s = arena();
    const u = put(s, 1, 'dunlending');
    expect(play(s, 'axe_throw', { target: hero(1) }).ok).toBe(false);
    play(s, 'axe_throw', { target: ref(u) });
    expect(u.hp).toBe(1);
  });
  it('에레보르의 대전당 — 지형(3), 턴 종료 시 아군 +0/+1과 방어도 2', () => {
    const s = arena();
    const u = put(s, 0, 'dunlending');
    play(s, 'erebor_hall');
    endTurn(s);
    expect(stats(u)).toEqual([3, 4]);
    expect(s.players[0].hero.armor).toBe(2);
  });
  it('깊은 광산 — 지형(2), 턴 시작 시 발굴', () => {
    const s = arena();
    play(s, 'deep_mines');
    endTurn(s);
    s.players[0].deck = [{ uid: 9101, cardId: 'gondor_soldier' }, { uid: 9102, cardId: 'treebeard' }, { uid: 9103, cardId: FILLER }];
    endTurn(s);
    expect(handIds(s, 0)).toEqual(['treebeard', 'gondor_soldier']);
  });
});

describe('샤이어 (호빗)', () => {
  it('샘와이즈 — 정원사의 손: 1/2 호빗', () => {
    const s = arena({ heroes: ['sam_hero', 'aragorn'] });
    power(s);
    expect(ids(s, 0)).toEqual(['hobbit_token']);
  });
  it('울타리 파수꾼 — 1/3 방패벽', () => { expect(card('hedge_warden').keywords).toContain('guard'); });
  it('강변마을 궁수 — 등장: 적에게 1 피해', () => {
    const s = arena();
    play(s, 'bywater_archer', { target: hero(1) });
    expect(s.players[1].hero.hp).toBe(29);
  });
  it('로벨리아 — 등장: 적 하수인 기절', () => {
    const s = arena();
    const u = put(s, 1, 'olog_hai');
    play(s, 'lobelia', { target: ref(u) });
    expect(u.stunned).toBe(true);
  });
  it('햄 감지 영감 — 등장: 모든 아군 체력 2 회복', () => {
    const s = arena();
    const u = put(s, 0, 'dunlending', { hp: 1 });
    s.players[0].hero.hp = 25;
    play(s, 'hamfast');
    expect([u.hp, s.players[0].hero.hp]).toEqual([3, 27]);
  });
  it('로지 코튼 — 턴 종료 시 다른 아군 호빗 하나 +1/+1 (호빗이 아니면 대상 아님)', () => {
    const s = arena();
    put(s, 0, 'rosie');
    const h = put(s, 0, 'hedge_warden'); const m = put(s, 0, 'dunlending');
    endTurn(s);
    expect(stats(h)).toEqual([2, 4]);
    expect(stats(m)).toEqual([3, 3]);
  });
  it('매곳 농부 — 등장: 2/1 기습 사냥개 둘', () => {
    const s = arena();
    play(s, 'maggot');
    expect(ids(s, 0)).toEqual(['maggot', 'maggot_dog', 'maggot_dog']);
  });
  it('뚱보 볼저 — 1/6 방패벽', () => { expect([card('fatty_bolger').attack, card('fatty_bolger').health]).toEqual([1, 6]); });
  it('툭 노인 — 등장: 2장 뽑기', () => {
    const s = arena();
    play(s, 'old_took');
    expect(s.players[0].hand).toHaveLength(2);
  });
  it('황소울음 툭 — 등장: 체력 3 이하 적 하수인 처치 (그보다 크면 대상 불가)', () => {
    const s = arena();
    const big = put(s, 1, 'olog_hai'); const small = put(s, 1, 'dunlending');
    expect(play(s, 'bullroarer', { target: ref(big) }).ok).toBe(false);
    play(s, 'bullroarer', { target: ref(small) });
    expect(live(s, small)).toBeUndefined();
  });
  it('두 번째 아침 — 아군 하수인 +1/+1, 영웅 2 회복', () => {
    const s = arena();
    const u = put(s, 0, 'dunlending');
    s.players[0].hero.hp = 20;
    play(s, 'second_breakfast');
    expect(stats(u)).toEqual([4, 4]);
    expect(s.players[0].hero.hp).toBe(22);
  });
  it('긴골짜기 담뱃잎 — 1장 뽑기, 타락 −2', () => {
    const s = arena();
    s.players[0].corruption = 5;
    play(s, 'pipeweed');
    expect([s.players[0].hand.length, s.players[0].corruption]).toEqual([1, 3]);
  });
  it('호빗 굴 — 아군 하수인 모두 은신', () => {
    const s = arena();
    const a = put(s, 0, 'dunlending'); const b = put(s, 0, 'hedge_warden');
    play(s, 'hobbit_hole');
    expect([a, b].every((u) => u.keywords.includes('stealth'))).toBe(true);
  });
  it('강변마을 전투 — 1/2 호빗 셋, 그리고 아군 호빗 모두 +1/+0', () => {
    const s = arena();
    const h = put(s, 0, 'hedge_warden'); const m = put(s, 0, 'dunlending');
    play(s, 'bywater_battle');
    expect(ids(s, 0).filter((c) => c === 'hobbit_token')).toHaveLength(3);
    expect(s.players[0].board.filter((u) => u.cardId === 'hobbit_token').every((u) => u.atk === 2)).toBe(true);
    expect([h.atk, m.atk]).toEqual([2, 3]);
  });
  it('샤이어 소탕 — 아군 호빗 수만큼 무작위 적 하수인에게 2 피해', () => {
    const s = arena();
    put(s, 0, 'hedge_warden'); put(s, 0, 'hedge_warden'); put(s, 0, 'hobbit_token'); put(s, 0, 'dunlending');
    const foe = put(s, 1, 'olog_hai');
    play(s, 'scouring');
    expect(foe.hp).toBe(1);
  });
  it('초록용 여관 — 지형(3), 턴 종료 시 1/2 호빗', () => {
    const s = arena();
    play(s, 'green_dragon');
    endTurn(s);
    expect(ids(s, 0)).toEqual(['hobbit_token']);
  });
  it('브랜디 홀 — 지형(2), 턴 시작 시 아군 호빗 모두 +1/+1', () => {
    const s = arena();
    const h = put(s, 0, 'hobbit_token'); const m = put(s, 0, 'dunlending');
    play(s, 'brandy_hall');
    passRound(s);
    expect(stats(h)).toEqual([2, 3]);
    expect(stats(m)).toEqual([3, 3]);
  });
});

describe('중립 (확장)', () => {
  it('라다가스트 — 등장: 1/1 돌격 숲새 둘', () => {
    const s = arena();
    play(s, 'radagast');
    expect(ids(s, 0)).toEqual(['radagast', 'thrush', 'thrush']);
    expect(canAttack(s, s.players[0].board[1])).toBe(true);
  });
  it('버드나무 영감 — 방패벽, 등장: 서로 다른 적 하수인 둘 기절', () => {
    const s = arena();
    const a = put(s, 1, FILLER); const b = put(s, 1, FILLER); const c = put(s, 1, FILLER);
    play(s, 'old_willow');
    expect([a, b, c].filter((u) => u.stunned)).toHaveLength(2);
  });
  it('두네다인 순찰자 — 3/2 은신', () => { expect(card('dunedain').keywords).toContain('stealth'); });
  it('엔트 파수꾼 — 3/7 방패벽', () => { expect([card('ent_watcher').attack, card('ent_watcher').health]).toEqual([3, 7]); });
  it('호수마을 궁수 — 등장: 적 하수인 2 피해', () => {
    const s = arena();
    const u = put(s, 1, 'dunlending');
    play(s, 'esgaroth_bowman', { target: ref(u) });
    expect(u.hp).toBe(1);
  });
  it('팔란티르 — 2장 뽑기, 자신 타락 +3', () => {
    const s = arena();
    play(s, 'palantir');
    expect([s.players[0].hand.length, s.players[0].corruption]).toEqual([2, 3]);
  });
  it('원정대의 결성 — 아군 +1/+1, 종족 3가지 이상이면 +2/+2', () => {
    const s = arena();
    const a = put(s, 0, 'dunlending'); const b = put(s, 0, 'erebor_shield');
    play(s, 'fellowship');
    expect(stats(a)).toEqual([4, 4]);
    const t = arena();
    const x = put(t, 0, 'dunlending'); put(t, 0, 'erebor_shield'); put(t, 0, 'hedge_warden');
    play(t, 'fellowship');
    expect(stats(x)).toEqual([5, 5]);
    expect(stats(b)).toEqual([2, 5]);
  });
  it('고분구릉의 칼 — +3/+0, 호빗이면 기습도', () => {
    const s = arena();
    const h = put(s, 0, 'hedge_warden'); const m = put(s, 0, 'dunlending');
    play(s, 'barrow_blade', { target: ref(h) });
    play(s, 'barrow_blade', { target: ref(m) });
    expect(h.atk).toBe(4); expect(h.keywords).toContain('rush');
    expect(m.atk).toBe(6); expect(m.keywords).not.toContain('rush');
  });
});

describe('새 영웅 능력', () => {
  it('엘론드 — 현자의 조언: 1장, 타락 +1', () => {
    const s = arena({ heroes: ['elrond_hero', 'aragorn'] });
    power(s);
    expect([s.players[0].hand.length, s.players[0].corruption]).toEqual([1, 1]);
  });
  it('우글룩 — 사냥 명령: 아군 하수인 +2/+0', () => {
    const s = arena({ heroes: ['ugluk_hero', 'aragorn'] });
    const u = put(s, 0, 'dunlending');
    power(s, ref(u));
    expect(u.atk).toBe(5);
  });
  it('보로미르 — 곤도르의 뿔나팔(3): 아군 모두 +1/+0', () => {
    const s = arena({ heroes: ['boromir_hero', 'aragorn'] });
    const a = put(s, 0, 'dunlending'); const b = put(s, 0, 'dunlending');
    power(s);
    expect([a.atk, b.atk, s.players[0].hope]).toEqual([4, 4, 7]);
  });
  it('나무수염 — 엔트의 분노: 적 하수인 2 피해', () => {
    const s = arena({ heroes: ['treebeard_hero', 'aragorn'] });
    const u = put(s, 1, 'dunlending');
    power(s, ref(u));
    expect(u.hp).toBe(1);
  });
  it('보스 — 거미 여왕(기절), 볼그(와르그), 고분악령(기절+타락), 쉴로브(2 피해), 골룸(타락 +2)', () => {
    const q = arena({ heroes: ['spider_queen', 'aragorn'] }); const u = put(q, 1, 'dunlending'); power(q, ref(u)); expect(u.stunned).toBe(true);
    const b = arena({ heroes: ['bolg', 'aragorn'] }); power(b); expect(ids(b, 0)).toEqual(['warg']);
    const w = arena({ heroes: ['barrow_wight', 'aragorn'] }); const v = put(w, 1, 'dunlending'); power(w); expect(v.stunned).toBe(true); expect(w.players[1].corruption).toBe(1);
    const sh = arena({ heroes: ['shelob_boss', 'aragorn'] }); const t = put(sh, 1, 'dunlending'); power(sh, ref(t)); expect(t.hp).toBe(1);
    const g = arena({ heroes: ['gollum_boss', 'aragorn'] }); power(g); expect(g.players[1].corruption).toBe(2);
  });
});

describe('스토리 전용 (확장)', () => {
  it('어둠숲 거미 — 2/3 모르굴 독, 새끼 거미 — 1/1 모르굴 독', () => {
    expect(card('mirkwood_spider').keywords).toContain('poison');
    expect(card('spiderling').keywords).toContain('poison');
  });
  it('거미줄 덫 — 서로 다른 적 하수인 둘 기절', () => {
    const s = arena();
    const a = put(s, 1, FILLER); const b = put(s, 1, FILLER); const c = put(s, 1, FILLER);
    play(s, 'spider_web');
    expect([a, b, c].filter((u) => u.stunned)).toHaveLength(2);
  });
  it('고분악령 — 등장: 적 하수인 기절', () => {
    const s = arena();
    const u = put(s, 1, 'dunlending');
    play(s, 'barrow_wight_card', { target: ref(u) });
    expect(u.stunned).toBe(true);
  });
  it('사우론의 시선 — 적 타락 +3, 적 하수인 하나 기절', () => {
    const s = arena();
    const u = put(s, 1, 'dunlending');
    play(s, 'eye_gaze');
    expect([s.players[1].corruption, u.stunned]).toEqual([3, true]);
  });
  it('회색산맥 고블린 2/3, 우루크하이 추적자 3/3 기습', () => {
    expect([card('goblin_warrior').attack, card('goblin_warrior').health]).toEqual([2, 3]);
    expect(card('uruk_tracker').keywords).toContain('rush');
  });
});

describe('새 장의 스크립트', () => {
  it('어둠숲의 거미: 적 턴마다 새끼 거미가 나온다', () => {
    const s = story('spiders');
    endTurn(s);
    expect(ids(s, 1)).toEqual(['spiderling']);
  });
  it('다섯 군대의 전투: 5번째 턴에 독수리 둘, 7번째 턴에 베오른', () => {
    const s = story('five_armies');
    s.turnsTaken = [1, 0];
    for (let i = 0; i < 4; i++) passRound(s);
    expect(ids(s, 0)).toEqual(['eagle', 'eagle']);
    passRound(s); passRound(s);
    expect(ids(s, 0)).toContain('beorn');
  });
  it('고분구릉: 4번째 턴에 톰 봄바딜이 와서 적 하수인이 모두 기절한다', () => {
    const s = story('barrow');
    s.turnsTaken = [1, 0];
    const foe = put(s, 1, 'dunlending');
    for (let i = 0; i < 3; i++) passRound(s);
    expect(ids(s, 0)).toContain('bombadil');
    expect(foe.stunned).toBe(true);
  });
  it('아몬 헨: 적의 짝수 번째 턴마다 우루크하이 추적자가 나온다', () => {
    const s = story('amon_hen');
    endTurn(s); endTurn(s); endTurn(s);
    expect(ids(s, 1)).toEqual(['uruk_tracker']);
  });
  it('아이센가드의 몰락: 플레이어의 2, 4, 6…번째 턴에 엔트가 합류한다', () => {
    const s = story('isengard_fall');
    s.turnsTaken = [1, 0];
    passRound(s);
    expect(ids(s, 0)).toEqual(['ent_token']);
    passRound(s);
    expect(ids(s, 0)).toEqual(['ent_token']);
    passRound(s);
    expect(ids(s, 0)).toEqual(['ent_token', 'ent_token']);
  });
  it('운명의 산: 적 턴마다 플레이어의 타락이 1 오른다', () => {
    const s = story('mount_doom');
    endTurn(s);
    expect(s.players[0].corruption).toBe(1);
  });
  it('새 장의 규칙이 모두 등록되어 있다', () => {
    for (const id of ['spiders', 'five_armies', 'barrow', 'amon_hen', 'isengard_fall', 'shelob_lair', 'mount_doom']) expect(STORY_RULES[id], id).toBeTruthy();
  });
});

describe('덱 규칙 (1인 대전·덱 편집기)', () => {
  it('기본 덱 6개는 모두 규칙을 지킨다 (30장, 2장/전설 1장 제한, 진영+중립만)', () => {
    expect(DECKS).toHaveLength(6);
    for (const d of DECKS) expect(deckProblems(d), d.id).toEqual([]);
  });
  it('진영마다 고를 수 있는 영웅이 2명이다', () => {
    for (const d of DECKS) { expect(d.heroes).toHaveLength(2); expect(d.heroes[0]).toBe(d.hero); }
  });
  it('장수가 30장이 아니거나, 제한을 넘기거나, 다른 진영 카드가 있으면 문제로 보고한다', () => {
    expect(deckProblems({ faction: 'gondor', cards: [] })[0]).toContain('30장');
    expect(deckProblems({ faction: 'gondor', cards: [...Array(27).fill('gondor_soldier'), 'boromir', 'boromir', 'athelas'] }).join()).toContain('보로미르');
    expect(deckProblems({ faction: 'gondor', cards: [...DECKS[0].cards.slice(0, 29), 'nazgul'] }).join()).toContain('나즈굴');
  });
  it('덱 편집기의 카드 목록에는 해당 진영과 중립의 수집 카드만 있다', () => {
    const pool = poolFor('dwarves');
    expect(pool.every((c) => (c.faction === 'dwarves' || c.faction === 'neutral') && !c.token && !c.story)).toBe(true);
    expect(pool.some((c) => c.id === 'balin')).toBe(true);
    expect(pool.some((c) => c.id === 'boromir')).toBe(false);
  });
});
