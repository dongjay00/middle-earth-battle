// Expansion: 에레보르(난쟁이) · 샤이어(호빗) factions, new neutral cards, new heroes and story enemies.
import type { CardDef, EffectCtx, HeroDef } from './types';
import {
  CARDS, HEROES, fx, other, heroRef, unitRef, units, summon, draw, heal, buff, giveKeyword, stun,
  gainArmor, addCorruption, destroy, dealDamage, pick, emit, tribeOf, rand, excavate, cleanse,
} from './ops';

function def(c: Omit<CardDef, 'art'> & { art?: string }) {
  CARDS[c.id] = { art: c.id, ...c } as CardDef;
}
function H(h: Omit<HeroDef, 'art'> & { art?: string }) {
  HEROES[h.id] = { art: 'hero_' + h.id, ...h } as HeroDef;
}
const tu = (ctx: EffectCtx) => fx.targetUnit(ctx);
const myUnits = (ctx: EffectCtx) => units(ctx.s, ctx.me);
const foeUnits = (ctx: EffectCtx) => units(ctx.s, other(ctx.me));
const hobbits = (ctx: EffectCtx) => myUnits(ctx).filter((u) => tribeOf(u) === 'hobbit');
const aoe = (ctx: EffectCtx, style: 'fire' | 'flood' | 'shadow' | 'light' | 'quake') => emit(ctx.s, { t: 'aoe', player: ctx.me, style });
/** Pick up to n distinct random units from a pool. */
const sample = <T,>(ctx: EffectCtx, pool: T[], n: number) => {
  const p = [...pool]; const out: T[] = [];
  while (out.length < n && p.length) out.push(p.splice(rand(ctx.s, p.length), 1)[0]);
  return out;
};

// ════════════════════════════════════════════════════════════
//  HEROES
// ════════════════════════════════════════════════════════════
H({
  id: 'dain', name: '다인 무쇠발', title: '철산의 군주', faction: 'dwarves', hp: 30, art: 'dain',
  power: { name: '대장간 망치', text: '아군 하수인 하나에게 +1/+1을 부여합니다.', cost: 2, target: { kind: 'friendlyUnit' },
    effect: (ctx) => { const u = tu(ctx); if (u) buff(ctx.s, u, 1, 1); } },
});
H({
  id: 'thorin_hero', name: '소린 참나무방패', title: '산 아래의 왕', faction: 'dwarves', hp: 30, art: 'thorin',
  power: { name: '왕의 부름', text: '1/2 방패벽 에레보르 신병을 소환합니다.', cost: 2,
    effect: (ctx) => { summon(ctx.s, ctx.me, 'dwarf_recruit'); } },
});
H({
  id: 'sam_hero', name: '샘와이즈 감지', title: '골목쟁이네의 정원사', faction: 'shire', hp: 30, art: 'sam',
  power: { name: '정원사의 손', text: '1/2 샤이어 호빗을 소환합니다.', cost: 2,
    effect: (ctx) => { summon(ctx.s, ctx.me, 'hobbit_token'); } },
});
H({
  id: 'elrond_hero', name: '엘론드', title: '깊은골의 군주', faction: 'elves', hp: 30, art: 'elrond',
  power: { name: '현자의 조언', text: '카드를 1장 뽑습니다. 타락 +1.', cost: 2,
    effect: (ctx) => { draw(ctx.s, ctx.me, 1); addCorruption(ctx.s, ctx.me, 1); } },
});
H({
  id: 'ugluk_hero', name: '우글룩', title: '하얀 손의 사냥대장', faction: 'isengard', hp: 30, art: 'ugluk',
  power: { name: '사냥 명령', text: '아군 하수인 하나에게 +2/+0을 부여합니다.', cost: 2, target: { kind: 'friendlyUnit' },
    effect: (ctx) => { const u = tu(ctx); if (u) buff(ctx.s, u, 2, 0); } },
});
H({
  id: 'boromir_hero', name: '보로미르', title: '곤도르의 장자', faction: 'gondor', hp: 30, art: 'boromir',
  power: { name: '곤도르의 뿔나팔', text: '아군 하수인 모두 +1/+0.', cost: 3,
    effect: (ctx) => { aoe(ctx, 'light'); myUnits(ctx).forEach((u) => buff(ctx.s, u, 1, 0)); } },
});
H({
  id: 'treebeard_hero', name: '나무수염', title: '팡고른의 목자', faction: 'neutral', hp: 35, art: 'treebeard',
  power: { name: '엔트의 분노', text: '적 하수인 하나에게 2의 피해를 줍니다.', cost: 2, target: { kind: 'enemyUnit' },
    effect: (ctx) => fx.dmg(ctx, ctx.target, 2, 'fire') },
});
// bosses
H({
  id: 'spider_queen', name: '어둠숲 거미 여왕', title: '웅골란트의 후손', faction: 'shadow', hp: 28, art: 'mirkwood_spider',
  power: { name: '거미줄', text: '적 하수인 하나를 기절시킵니다.', cost: 2, target: { kind: 'enemyUnit' },
    effect: (ctx) => { const u = tu(ctx); if (u) stun(ctx.s, u); } },
});
H({
  id: 'bolg', name: '볼그', title: '북부의 고블린 왕', faction: 'shadow', hp: 35, art: 'goblin_warrior',
  power: { name: '와르그 기병대', text: '2/2 기습 와르그를 소환합니다.', cost: 2,
    effect: (ctx) => { summon(ctx.s, ctx.me, 'warg'); } },
});
H({
  id: 'barrow_wight', name: '고분악령', title: '고분구릉의 망령', faction: 'shadow', hp: 26, art: 'barrow_wight_card',
  power: { name: '죽음의 노래', text: '무작위 적 하수인 하나를 기절시키고 적 영웅에게 타락 +1.', cost: 2,
    effect: (ctx) => { const u = pick(ctx.s, foeUnits(ctx)); if (u) stun(ctx.s, u); addCorruption(ctx.s, other(ctx.me), 1); } },
});
H({
  id: 'shelob_boss', name: '쉴로브', title: '키리스 웅골의 거미', faction: 'shadow', hp: 36, art: 'shelob',
  power: { name: '독침', text: '적 하수인 하나에게 2의 피해를 줍니다.', cost: 2, target: { kind: 'enemyUnit' },
    effect: (ctx) => fx.dmg(ctx, ctx.target, 2, 'shadow') },
});
H({
  id: 'gollum_boss', name: '골룸', title: '반지에 사로잡힌 자', faction: 'shadow', hp: 24, art: 'gollum',
  power: { name: '내 보물!', text: '적 영웅에게 타락 +2.', cost: 2,
    effect: (ctx) => addCorruption(ctx.s, other(ctx.me), 2) },
});

// ════════════════════════════════════════════════════════════
//  TOKENS
// ════════════════════════════════════════════════════════════
def({ id: 'dwarf_recruit', name: '에레보르 신병', type: 'unit', cost: 1, attack: 1, health: 2, faction: 'dwarves', rarity: 'common',
  tribe: 'dwarf', keywords: ['guard'], token: true, text: '방패벽', art: 'erebor_shield' });
def({ id: 'kili', name: '킬리', type: 'unit', cost: 2, attack: 2, health: 2, faction: 'dwarves', rarity: 'rare',
  tribe: 'dwarf', keywords: ['rush'], token: true, text: '기습', art: 'fili' });
def({ id: 'hobbit_token', name: '샤이어 호빗', type: 'unit', cost: 1, attack: 1, health: 2, faction: 'shire', rarity: 'common',
  tribe: 'hobbit', token: true, text: '', art: 'shire_gardener' });
def({ id: 'maggot_dog', name: '매곳네 사냥개', type: 'unit', cost: 1, attack: 2, health: 1, faction: 'shire', rarity: 'common',
  tribe: 'beast', keywords: ['rush'], token: true, text: '기습' });
def({ id: 'thrush', name: '숲새', type: 'unit', cost: 1, attack: 1, health: 1, faction: 'neutral', rarity: 'common',
  tribe: 'beast', keywords: ['charge'], token: true, text: '돌격' });
def({ id: 'ent_token', name: '엔트', type: 'unit', cost: 5, attack: 4, health: 6, faction: 'neutral', rarity: 'common',
  tribe: 'ent', keywords: ['guard'], token: true, text: '방패벽', art: 'ent_watcher' });
def({ id: 'spiderling', name: '새끼 거미', type: 'unit', cost: 1, attack: 1, health: 1, faction: 'shadow', rarity: 'common',
  tribe: 'spider', keywords: ['poison'], token: true, text: '모르굴 독', art: 'mirkwood_spider' });

// ════════════════════════════════════════════════════════════
//  에레보르 (난쟁이) — 방패벽 · 분노 · 발굴
// ════════════════════════════════════════════════════════════
def({ id: 'dwarf_miner', name: '갱도 광부', type: 'unit', cost: 2, attack: 2, health: 2, faction: 'dwarves', rarity: 'common',
  tribe: 'dwarf', text: '등장: 발굴 — 덱에서 비용이 가장 높은 카드를 뽑습니다.', flavor: '"더 깊이, 더 깊이! 산의 심장까지!"',
  onPlay: (ctx) => excavate(ctx.s, ctx.me) });
def({ id: 'erebor_shield', name: '에레보르 방패병', type: 'unit', cost: 2, attack: 1, health: 4, faction: 'dwarves', rarity: 'common',
  tribe: 'dwarf', keywords: ['guard'], text: '방패벽', flavor: '방패와 방패가 맞물리면 산이 된다.' });
def({ id: 'iron_axe', name: '철산 도끼병', type: 'unit', cost: 3, attack: 2, health: 4, faction: 'dwarves', rarity: 'common',
  tribe: 'dwarf', text: '피해를 받을 때마다 공격력 +1.', onDamaged: (ctx) => { if (ctx.self) buff(ctx.s, ctx.self, 1, 0); } });
def({ id: 'blue_smith', name: '청색산맥 대장장이', type: 'unit', cost: 3, attack: 2, health: 3, faction: 'dwarves', rarity: 'common',
  tribe: 'dwarf', text: '등장: 아군 하수인 하나에게 +1/+2.', target: { kind: 'friendlyUnit', optional: true },
  onPlay: (ctx) => { const u = tu(ctx); if (u) buff(ctx.s, u, 1, 2); } });
def({ id: 'durin_veteran', name: '두린 일족 고참병', type: 'unit', cost: 4, attack: 4, health: 5, faction: 'dwarves', rarity: 'common',
  tribe: 'dwarf', keywords: ['guard'], text: '방패벽', flavor: '아자눌비자르의 전투를 기억하는 자.' });
def({ id: 'balin', name: '발린', title: '푼딘의 아들', type: 'unit', cost: 4, attack: 3, health: 5, faction: 'dwarves', rarity: 'legendary',
  tribe: 'dwarf', text: '등장: 다른 아군 난쟁이 모두 +1/+1.', flavor: '"모리아를 되찾으리라."',
  onPlay: (ctx) => myUnits(ctx).filter((u) => u !== ctx.self && tribeOf(u) === 'dwarf').forEach((u) => buff(ctx.s, u, 1, 1)) });
def({ id: 'dwalin', name: '드왈린', title: '소린의 오른팔', type: 'unit', cost: 5, attack: 5, health: 4, faction: 'dwarves', rarity: 'rare',
  tribe: 'dwarf', keywords: ['rush'], text: '기습. 피해를 받을 때마다 공격력 +1.',
  onDamaged: (ctx) => { if (ctx.self) buff(ctx.s, ctx.self, 1, 0); } });
def({ id: 'fili', name: '필리', title: '킬리의 형', type: 'unit', cost: 3, attack: 2, health: 2, faction: 'dwarves', rarity: 'rare',
  tribe: 'dwarf', text: '등장: 2/2 기습 킬리를 소환합니다.', flavor: '형제는 끝까지 소린의 곁을 지켰다.',
  onPlay: (ctx) => { summon(ctx.s, ctx.me, 'kili'); } });
def({ id: 'dain_card', name: '다인 무쇠발', title: '철산의 군주', type: 'unit', cost: 6, attack: 5, health: 6, faction: 'dwarves', rarity: 'legendary',
  tribe: 'dwarf', keywords: ['rush'], text: '기습. 등장: 방어도를 5 얻습니다.', art: 'dain', flavor: '"꺼져라, 이 오크 놈들아!"',
  onPlay: (ctx) => gainArmor(ctx.s, ctx.me, 5) });
def({ id: 'boar_rider', name: '멧돼지 기병', type: 'unit', cost: 5, attack: 4, health: 4, faction: 'dwarves', rarity: 'common',
  tribe: 'dwarf', keywords: ['charge'], text: '돌격', flavor: '철산의 멧돼지는 말보다 거칠다.' });
def({ id: 'roac', name: '큰까마귀 로악', type: 'unit', cost: 2, attack: 1, health: 1, faction: 'dwarves', rarity: 'rare',
  tribe: 'beast', text: '등장: 카드를 1장 뽑습니다.', flavor: '까마귀 언덕의 늙은 전령.',
  onPlay: (ctx) => draw(ctx.s, ctx.me, 1) });
def({ id: 'arkenstone', name: '아르켄스톤', type: 'spell', cost: 3, faction: 'dwarves', rarity: 'epic',
  text: '카드를 1장 뽑고 아군 하수인 모두 +1/+1. 타락 +3.', flavor: '산의 심장 — 용의 병을 부르는 보석.',
  onPlay: (ctx) => { draw(ctx.s, ctx.me, 1); aoe(ctx, 'light'); myUnits(ctx).forEach((u) => buff(ctx.s, u, 1, 1)); addCorruption(ctx.s, ctx.me, 3); } });
def({ id: 'mithril', name: '미스릴 갑옷', type: 'spell', cost: 2, faction: 'dwarves', rarity: 'rare',
  text: '아군 하수인 하나에게 +0/+3과 가호를 부여합니다.', target: { kind: 'friendlyUnit' },
  flavor: '샤이어 전체보다도 값진 갑옷.',
  onPlay: (ctx) => { const u = tu(ctx); if (u) { buff(ctx.s, u, 0, 3); giveKeyword(ctx.s, u, 'ward'); } } });
def({ id: 'dwarf_song', name: '산 아래의 노래', type: 'spell', cost: 1, faction: 'dwarves', rarity: 'common',
  text: '카드를 1장 뽑고 방어도를 2 얻습니다.', flavor: '"안개 낀 산맥 너머 멀리…"',
  onPlay: (ctx) => { draw(ctx.s, ctx.me, 1); gainArmor(ctx.s, ctx.me, 2); } });
def({ id: 'axe_throw', name: '도끼 투척', type: 'spell', cost: 1, faction: 'dwarves', rarity: 'common',
  text: '하수인 하나에게 2의 피해를 줍니다.', target: { kind: 'anyUnit' },
  onPlay: (ctx) => fx.dmg(ctx, ctx.target, 2, 'arrow') });
def({ id: 'erebor_hall', name: '에레보르의 대전당', type: 'location', cost: 4, faction: 'dwarves', rarity: 'epic', duration: 3,
  text: '지형 (3턴). 내 턴 종료 시 아군 하수인 모두 +0/+1, 방어도를 2 얻습니다.', flavor: '산 아래 왕의 옥좌가 다시 빛났다.',
  onTurnEnd: (ctx) => { myUnits(ctx).forEach((u) => buff(ctx.s, u, 0, 1)); gainArmor(ctx.s, ctx.me, 2); } });
def({ id: 'deep_mines', name: '깊은 광산', type: 'location', cost: 3, faction: 'dwarves', rarity: 'rare', duration: 2,
  text: '지형 (2턴). 내 턴 시작 시 발굴합니다.', onTurnStart: (ctx) => excavate(ctx.s, ctx.me) });

// ════════════════════════════════════════════════════════════
//  샤이어 (호빗) — 물량 · 치유 · 은신 · 호빗 시너지
// ════════════════════════════════════════════════════════════
def({ id: 'hedge_warden', name: '울타리 파수꾼', type: 'unit', cost: 1, attack: 1, health: 3, faction: 'shire', rarity: 'common',
  tribe: 'hobbit', keywords: ['guard'], text: '방패벽', flavor: '"높은울타리를 넘어오는 건 아무도 없어."' });
def({ id: 'bywater_archer', name: '강변마을 궁수', type: 'unit', cost: 2, attack: 2, health: 1, faction: 'shire', rarity: 'common',
  tribe: 'hobbit', text: '등장: 1의 피해를 줍니다.', target: { kind: 'enemy' },
  onPlay: (ctx) => fx.dmg(ctx, ctx.target, 1, 'arrow') });
def({ id: 'lobelia', name: '로벨리아', title: '자루골 집안', type: 'unit', cost: 2, attack: 2, health: 2, faction: 'shire', rarity: 'common',
  tribe: 'hobbit', text: '등장: 적 하수인 하나를 기절시킵니다.', target: { kind: 'enemyUnit', optional: true },
  flavor: '그녀의 우산은 오크보다 무서웠다.',
  onPlay: (ctx) => { const u = tu(ctx); if (u) stun(ctx.s, u); } });
def({ id: 'hamfast', name: '햄 감지 영감', type: 'unit', cost: 2, attack: 1, health: 3, faction: 'shire', rarity: 'common',
  tribe: 'hobbit', text: '등장: 모든 아군의 체력을 2 회복합니다.', flavor: '"감자 얘기라면 내가 좀 알지."',
  onPlay: (ctx) => { heal(ctx.s, heroRef(ctx.me), 2); myUnits(ctx).forEach((u) => heal(ctx.s, unitRef(u), 2)); } });
def({ id: 'rosie', name: '로지 코튼', type: 'unit', cost: 2, attack: 1, health: 3, faction: 'shire', rarity: 'rare',
  tribe: 'hobbit', text: '내 턴 종료 시 무작위 다른 아군 호빗 하나에게 +1/+1.',
  onTurnEnd: (ctx) => { const u = pick(ctx.s, hobbits(ctx).filter((x) => x !== ctx.self)); if (u) buff(ctx.s, u, 1, 1); } });
def({ id: 'maggot', name: '매곳 농부', type: 'unit', cost: 3, attack: 2, health: 3, faction: 'shire', rarity: 'rare',
  tribe: 'hobbit', text: '등장: 2/1 기습 사냥개 둘을 소환합니다.', flavor: '"버섯 도둑들! 사냥개를 풀어라!"',
  onPlay: (ctx) => { summon(ctx.s, ctx.me, 'maggot_dog'); summon(ctx.s, ctx.me, 'maggot_dog'); } });
def({ id: 'fatty_bolger', name: '뚱보 볼저', type: 'unit', cost: 3, attack: 1, health: 6, faction: 'shire', rarity: 'common',
  tribe: 'hobbit', keywords: ['guard'], text: '방패벽' });
def({ id: 'old_took', name: '툭 노인', title: '제라운티우스', type: 'unit', cost: 4, attack: 3, health: 4, faction: 'shire', rarity: 'epic',
  tribe: 'hobbit', text: '등장: 카드를 2장 뽑습니다.', flavor: '백서른 살까지 산 툭 집안의 어른.',
  onPlay: (ctx) => draw(ctx.s, ctx.me, 2) });
def({ id: 'bullroarer', name: '황소울음 툭', title: '반도브라스', type: 'unit', cost: 5, attack: 4, health: 5, faction: 'shire', rarity: 'legendary',
  tribe: 'hobbit', text: '등장: 체력이 3 이하인 적 하수인 하나를 처치합니다.',
  target: { kind: 'enemyUnit', optional: true, filter: (u) => u.hp <= 3, filterText: '체력 3 이하' },
  flavor: '고블린 왕의 머리를 쳐서 토끼 굴에 넣었다 — 골프의 시작이었다.',
  onPlay: (ctx) => { const u = tu(ctx); if (u) destroy(ctx.s, u); } });
def({ id: 'second_breakfast', name: '두 번째 아침', type: 'spell', cost: 1, faction: 'shire', rarity: 'common',
  text: '아군 하수인 모두 +1/+1. 영웅의 체력을 2 회복합니다.', flavor: '"두 번째 아침은 먹어 봤어?"',
  onPlay: (ctx) => { myUnits(ctx).forEach((u) => buff(ctx.s, u, 1, 1)); heal(ctx.s, heroRef(ctx.me), 2); } });
def({ id: 'pipeweed', name: '긴골짜기 담뱃잎', type: 'spell', cost: 1, faction: 'shire', rarity: 'common',
  text: '카드를 1장 뽑고 타락이 2 감소합니다.', flavor: '남둘레 최고의 잎.',
  onPlay: (ctx) => { draw(ctx.s, ctx.me, 1); cleanse(ctx.s, ctx.me, 2); } });
def({ id: 'hobbit_hole', name: '호빗 굴', type: 'spell', cost: 2, faction: 'shire', rarity: 'rare',
  text: '아군 하수인 모두에게 은신을 부여합니다.', flavor: '땅속 굴에 호빗 하나가 살고 있었다.',
  onPlay: (ctx) => myUnits(ctx).forEach((u) => giveKeyword(ctx.s, u, 'stealth')) });
def({ id: 'bywater_battle', name: '강변마을 전투', type: 'spell', cost: 3, faction: 'shire', rarity: 'rare',
  text: '1/2 샤이어 호빗 셋을 소환하고 아군 호빗 모두 +1/+0.',
  onPlay: (ctx) => { for (let i = 0; i < 3; i++) summon(ctx.s, ctx.me, 'hobbit_token'); hobbits(ctx).forEach((u) => buff(ctx.s, u, 1, 0)); } });
def({ id: 'scouring', name: '샤이어 소탕', type: 'spell', cost: 4, faction: 'shire', rarity: 'epic',
  text: '아군 호빗 하나마다 무작위 적 하수인에게 2의 피해를 줍니다.', flavor: '호빗들은 스스로 고향을 되찾았다.',
  onPlay: (ctx) => { const n = hobbits(ctx).length; for (let i = 0; i < n; i++) { const t = pick(ctx.s, foeUnits(ctx)); if (t) fx.dmg(ctx, unitRef(t), 2, 'arrow'); } } });
def({ id: 'green_dragon', name: '초록용 여관', type: 'location', cost: 2, faction: 'shire', rarity: 'common', duration: 3,
  text: '지형 (3턴). 내 턴 종료 시 1/2 샤이어 호빗을 소환합니다.', flavor: '강변마을 사람들이 모이는 곳.',
  onTurnEnd: (ctx) => { summon(ctx.s, ctx.me, 'hobbit_token'); } });
def({ id: 'brandy_hall', name: '브랜디 홀', type: 'location', cost: 3, faction: 'shire', rarity: 'rare', duration: 2,
  text: '지형 (2턴). 내 턴 시작 시 아군 호빗 모두 +1/+1.',
  onTurnStart: (ctx) => hobbits(ctx).forEach((u) => buff(ctx.s, u, 1, 1)) });

// ════════════════════════════════════════════════════════════
//  NEUTRAL (expansion)
// ════════════════════════════════════════════════════════════
def({ id: 'radagast', name: '라다가스트', title: '갈색의 마법사', type: 'unit', cost: 4, attack: 3, health: 4, faction: 'neutral', rarity: 'legendary',
  tribe: 'wizard', text: '등장: 1/1 돌격 숲새 둘을 소환합니다.', flavor: '새와 짐승의 친구.',
  onPlay: (ctx) => { summon(ctx.s, ctx.me, 'thrush'); summon(ctx.s, ctx.me, 'thrush'); } });
def({ id: 'old_willow', name: '버드나무 영감', type: 'unit', cost: 5, attack: 2, health: 7, faction: 'neutral', rarity: 'epic',
  tribe: 'ent', keywords: ['guard'], text: '방패벽. 등장: 무작위 적 하수인 둘을 기절시킵니다.', flavor: '묵은숲의 심장, 잠든 듯 깨어 있는 나무.',
  onPlay: (ctx) => sample(ctx, foeUnits(ctx), 2).forEach((u) => stun(ctx.s, u)) });
def({ id: 'dunedain', name: '두네다인 순찰자', type: 'unit', cost: 3, attack: 3, health: 2, faction: 'neutral', rarity: 'common',
  tribe: 'man', keywords: ['stealth'], text: '은신', flavor: '북부의 이름 없는 수호자들.' });
def({ id: 'ent_watcher', name: '엔트 파수꾼', type: 'unit', cost: 5, attack: 3, health: 7, faction: 'neutral', rarity: 'common',
  tribe: 'ent', keywords: ['guard'], text: '방패벽' });
def({ id: 'esgaroth_bowman', name: '호수마을 궁수', type: 'unit', cost: 3, attack: 2, health: 3, faction: 'neutral', rarity: 'common',
  tribe: 'man', text: '등장: 적 하수인 하나에게 2의 피해를 줍니다.', target: { kind: 'enemyUnit', optional: true },
  onPlay: (ctx) => fx.dmg(ctx, ctx.target, 2, 'arrow') });
def({ id: 'palantir', name: '팔란티르', type: 'spell', cost: 1, faction: 'neutral', rarity: 'rare',
  text: '카드를 2장 뽑습니다. 타락 +3.', flavor: '보는 자는 보여진다.',
  onPlay: (ctx) => { draw(ctx.s, ctx.me, 2); addCorruption(ctx.s, ctx.me, 3); } });
def({ id: 'fellowship', name: '원정대의 결성', type: 'spell', cost: 5, faction: 'neutral', rarity: 'epic',
  text: '아군 하수인 모두 +1/+1. 아군의 종족이 3가지 이상이면 대신 +2/+2.', flavor: '아홉 걸음이 하나가 되었다.',
  onPlay: (ctx) => {
    const tribes = new Set(myUnits(ctx).map((u) => tribeOf(u)).filter(Boolean));
    const n = tribes.size >= 3 ? 2 : 1;
    aoe(ctx, 'light'); myUnits(ctx).forEach((u) => buff(ctx.s, u, n, n));
  } });
def({ id: 'barrow_blade', name: '고분구릉의 칼', type: 'spell', cost: 2, faction: 'neutral', rarity: 'rare',
  text: '아군 하수인 하나에게 +3/+0. 대상이 호빗이면 기습도 부여합니다.', target: { kind: 'friendlyUnit' },
  flavor: '오래전 앙마르와 싸우던 이들이 벼린 칼.',
  onPlay: (ctx) => { const u = tu(ctx); if (!u) return; buff(ctx.s, u, 3, 0); if (tribeOf(u) === 'hobbit') { giveKeyword(ctx.s, u, 'rush'); } } });

// ════════════════════════════════════════════════════════════
//  STORY-ONLY (expansion)
// ════════════════════════════════════════════════════════════
def({ id: 'mirkwood_spider', name: '어둠숲 거미', type: 'unit', cost: 3, attack: 2, health: 3, faction: 'shadow', rarity: 'common', story: true,
  tribe: 'spider', keywords: ['poison'], text: '모르굴 독', flavor: '"뚱뚱하고 맛있어 보이는군!"' });
def({ id: 'spider_web', name: '거미줄 덫', type: 'spell', cost: 2, faction: 'shadow', rarity: 'common', story: true,
  text: '무작위 적 하수인 둘을 기절시킵니다.', onPlay: (ctx) => sample(ctx, foeUnits(ctx), 2).forEach((u) => stun(ctx.s, u)) });
def({ id: 'goblin_warrior', name: '회색산맥 고블린', type: 'unit', cost: 2, attack: 2, health: 3, faction: 'shadow', rarity: 'common', story: true,
  tribe: 'goblin', text: '' });
def({ id: 'barrow_wight_card', name: '고분악령', type: 'unit', cost: 4, attack: 3, health: 4, faction: 'shadow', rarity: 'rare', story: true,
  tribe: 'wraith', text: '등장: 적 하수인 하나를 기절시킵니다.', target: { kind: 'enemyUnit', optional: true },
  onPlay: (ctx) => { const u = tu(ctx); if (u) stun(ctx.s, u); } });
def({ id: 'uruk_tracker', name: '우루크하이 추적자', type: 'unit', cost: 3, attack: 3, health: 3, faction: 'isengard', rarity: 'common', story: true,
  tribe: 'uruk', keywords: ['rush'], text: '기습', art: 'uruk_warrior' });
def({ id: 'eye_gaze', name: '사우론의 시선', type: 'spell', cost: 3, faction: 'shadow', rarity: 'epic', story: true,
  text: '적 영웅에게 타락 +3. 적 하수인 하나를 기절시킵니다.',
  onPlay: (ctx) => { addCorruption(ctx.s, other(ctx.me), 3); const u = pick(ctx.s, foeUnits(ctx)); if (u) stun(ctx.s, u); }, art: 'eye_of_sauron' });

export { destroy, dealDamage };
