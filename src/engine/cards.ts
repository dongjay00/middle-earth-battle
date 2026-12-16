import type { CardDef, EffectCtx, HeroDef, Unit } from './types';
import {
  CARDS, HEROES, fx, other, heroRef, unitRef, units, summon, draw, heal, buff, giveKeyword, stun,
  gainArmor, addCorruption, destroy, bounce, steal, discardRandom, dealDamage, findUnit, pick,
  addToHand, projectile, emit, card, tribeOf, rand, CORRUPTION_MAX,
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
const aoe = (ctx: EffectCtx, style: 'fire' | 'flood' | 'shadow' | 'light' | 'quake') =>
  emit(ctx.s, { t: 'aoe', player: ctx.me, style });
const adjacent = (ctx: EffectCtx, u: Unit) => {
  const b = ctx.s.players[u.owner].board;
  const i = b.indexOf(u);
  return [b[i - 1], b[i + 1]].filter(Boolean) as Unit[];
};

// ════════════════════════════════════════════════════════════
//  HEROES
// ════════════════════════════════════════════════════════════
H({
  id: 'aragorn', name: '아라곤', title: '두네다인의 족장', faction: 'gondor', hp: 30,
  power: {
    name: '왕의 손길', text: '체력을 2 회복합니다.', cost: 2,
    target: { kind: 'friendly' },
    effect: (ctx) => { if (ctx.target) heal(ctx.s, ctx.target, 2); },
  },
});
H({
  id: 'galadriel', name: '갈라드리엘', title: '로리엔의 귀부인', faction: 'elves', hp: 30,
  power: {
    name: '로리엔의 축복', text: '아군 하수인 하나에게 가호를 부여합니다.', cost: 2,
    target: { kind: 'friendlyUnit' },
    effect: (ctx) => { const u = tu(ctx); if (u) giveKeyword(ctx.s, u, 'ward'); },
  },
});
H({
  id: 'witchking', name: '앙마르의 마술사왕', title: '나즈굴의 군주', faction: 'mordor', hp: 30,
  power: {
    name: '오크 소집', text: '2/1 모르도르 약탈자를 소환합니다.', cost: 2,
    effect: (ctx) => { summon(ctx.s, ctx.me, 'mordor_orc'); },
  },
});
H({
  id: 'saruman', name: '사루만', title: '오르상크의 주인', faction: 'isengard', hp: 30,
  power: {
    name: '용광로의 갑주', text: '방어도를 2 얻습니다.', cost: 2,
    effect: (ctx) => gainArmor(ctx.s, ctx.me, 2),
  },
});
// story heroes
H({
  id: 'bilbo', name: '빌보 배긴스', title: '골목쟁이네', faction: 'neutral', hp: 25,
  power: {
    name: '반지 끼기', text: '아군 하수인 하나에게 은신을 부여합니다. 타락 +1.', cost: 1,
    target: { kind: 'friendlyUnit' },
    effect: (ctx) => { const u = tu(ctx); if (u) giveKeyword(ctx.s, u, 'stealth'); addCorruption(ctx.s, ctx.me, 1); },
  },
});
H({
  id: 'gandalf', name: '간달프', title: '회색의 순례자', faction: 'neutral', hp: 30,
  power: {
    name: '지팡이의 불꽃', text: '하수인 하나에게 2의 피해를 줍니다.', cost: 2,
    target: { kind: 'anyUnit' },
    effect: (ctx) => fx.dmg(ctx, ctx.target, 2, 'light'),
  },
});
H({
  id: 'frodo', name: '프로도 배긴스', title: '반지의 사자', faction: 'neutral', hp: 26,
  power: {
    name: '골목쟁이네의 용기', text: '카드를 1장 뽑습니다. 타락 +1.', cost: 1,
    effect: (ctx) => { draw(ctx.s, ctx.me, 1); addCorruption(ctx.s, ctx.me, 1); },
  },
});
H({
  id: 'theoden', name: '세오덴', title: '마크의 왕', faction: 'gondor', hp: 30,
  power: {
    name: '에오를의 후예여!', text: '3/2 돌격 로한 기병을 소환합니다.', cost: 3,
    effect: (ctx) => { summon(ctx.s, ctx.me, 'rohan_rider_token'); },
  },
});
// bosses
H({
  id: 'troll_william', name: '트롤 삼형제', title: '윌리엄 · 버트 · 톰', faction: 'shadow', hp: 30,
  power: {
    name: '양고기 굽기', text: '무작위 적에게 1의 피해를 줍니다.', cost: 2,
    effect: (ctx) => fx.dmg(ctx, fx.randomEnemy(ctx), 1, 'fire'),
  },
});
H({
  id: 'great_goblin', name: '고블린 대왕', title: '안개산맥 아래의 왕', faction: 'shadow', hp: 30,
  power: {
    name: '고블린 떼', text: '1/1 고블린 둘을 소환합니다.', cost: 2,
    effect: (ctx) => { summon(ctx.s, ctx.me, 'goblin'); summon(ctx.s, ctx.me, 'goblin'); },
  },
});
H({
  id: 'smaug', name: '스마우그', title: '황금의 용', faction: 'shadow', hp: 45,
  power: {
    name: '용의 숨결', text: '모든 적에게 1의 피해를 줍니다.', cost: 2,
    effect: (ctx) => {
      aoe(ctx, 'fire');
      [heroRef(other(ctx.me)), ...foeUnits(ctx).map(unitRef)].forEach((r) => dealDamage(ctx.s, r, 1));
    },
  },
});
H({
  id: 'nazgul_lord', name: '나즈굴', title: '아홉 반지악령', faction: 'shadow', hp: 30,
  power: {
    name: '검은 숨결', text: '적 영웅에게 타락 +2.', cost: 2,
    effect: (ctx) => addCorruption(ctx.s, other(ctx.me), 2),
  },
});
H({
  id: 'balrog', name: '두린의 재앙', title: '모르고스의 발로그', faction: 'shadow', hp: 45,
  power: {
    name: '불꽃 채찍', text: '하수인 하나에게 2의 피해를 줍니다.', cost: 2,
    target: { kind: 'enemyUnit' },
    effect: (ctx) => fx.dmg(ctx, ctx.target, 2, 'fire'),
  },
});
H({
  id: 'mouth', name: '사우론의 입', title: '바랏두르의 사자', faction: 'shadow', hp: 35,
  power: {
    name: '거짓 증거', text: '적 영웅에게 타락 +1. 카드를 1장 뽑습니다.', cost: 2,
    effect: (ctx) => { addCorruption(ctx.s, other(ctx.me), 1); draw(ctx.s, ctx.me, 1); },
  },
});

// ════════════════════════════════════════════════════════════
//  SHARED TOKENS
// ════════════════════════════════════════════════════════════
def({ id: 'hope_spark', name: '희망의 불씨', type: 'spell', cost: 0, faction: 'neutral', rarity: 'common', token: true,
  text: '이번 턴에만 희망을 1 얻습니다.', flavor: '"어둠 속에서도 작은 불씨 하나가 길을 밝힌다."',
  onPlay: (ctx) => { ctx.s.players[ctx.me].hope += 1; } });
def({ id: 'orc_grunt', name: '모르도르 오크', type: 'unit', cost: 1, attack: 1, health: 1, faction: 'mordor', rarity: 'common',
  tribe: 'orc', token: true, text: '' });
def({ id: 'goblin', name: '고블린', type: 'unit', cost: 1, attack: 1, health: 1, faction: 'shadow', rarity: 'common',
  tribe: 'goblin', token: true, text: '' });
def({ id: 'rohan_rider_token', name: '로한 기병', type: 'unit', cost: 3, attack: 3, health: 2, faction: 'gondor', rarity: 'common',
  tribe: 'man', keywords: ['charge'], token: true, text: '돌격' , art: 'rohan_rider' });
def({ id: 'oathbreaker', name: '맹세를 어긴 자', type: 'unit', cost: 3, attack: 3, health: 2, faction: 'gondor', rarity: 'common',
  tribe: 'spirit', keywords: ['charge'], token: true, text: '돌격' });
def({ id: 'helm_defender', name: '협곡 수비병', type: 'unit', cost: 1, attack: 1, health: 2, faction: 'gondor', rarity: 'common',
  tribe: 'man', keywords: ['guard'], token: true, text: '방패벽', art: 'gondor_soldier' });
def({ id: 'uruk_token', name: '우루크하이', type: 'unit', cost: 3, attack: 3, health: 3, faction: 'isengard', rarity: 'common',
  tribe: 'uruk', token: true, text: '', art: 'uruk_warrior' });
def({ id: 'dwarf_token', name: '난쟁이 전사', type: 'unit', cost: 2, attack: 2, health: 3, faction: 'neutral', rarity: 'common',
  tribe: 'dwarf', token: true, text: '', art: 'erebor_guard' });
def({ id: 'one_ring', name: '절대반지', type: 'spell', cost: 1, faction: 'neutral', rarity: 'legendary', token: true,
  text: '카드를 2장 뽑고 아군 하수인 모두에게 은신을 부여합니다. 타락 +4. 사용 후 손으로 돌아옵니다.',
  flavor: '하나의 반지는 모든 반지를 지배하고…', returnsToHand: true, aiBias: -3,
  onPlay: (ctx) => {
    draw(ctx.s, ctx.me, 2);
    myUnits(ctx).forEach((u) => giveKeyword(ctx.s, u, 'stealth'));
    addCorruption(ctx.s, ctx.me, 4);
  } });
def({ id: 'black_arrow', name: '검은 화살', type: 'spell', cost: 3, faction: 'neutral', rarity: 'legendary', token: true,
  text: '하수인 하나를 처치합니다. 대상이 용이라면 적 영웅에게도 10의 피해를 줍니다.',
  flavor: '"검은 화살이여! 언제나 돌아왔던 너를 아껴 두었노라."',
  target: { kind: 'anyUnit' },
  onPlay: (ctx) => {
    const u = tu(ctx); if (!u) return;
    projectile(ctx.s, heroRef(ctx.me), unitRef(u), 'arrow');
    const dragon = tribeOf(u) === 'dragon';
    destroy(ctx.s, u);
    if (dragon) dealDamage(ctx.s, heroRef(other(ctx.me)), 10);
  } });
def({ id: 'white_gandalf', name: '간달프', title: '백색의 기사', type: 'unit', cost: 8, attack: 6, health: 8,
  faction: 'neutral', rarity: 'legendary', tribe: 'wizard', keywords: ['ward'], token: true,
  text: '가호. 등장: 아군 하수인 모두 +2/+2 그리고 모든 아군의 체력을 전부 회복합니다.',
  flavor: '"나는 회색의 간달프가 아니다. 이제 나는 백색의 간달프다."',
  onPlay: (ctx) => {
    aoe(ctx, 'light');
    myUnits(ctx).filter((u) => u !== ctx.self).forEach((u) => { buff(ctx.s, u, 2, 2); heal(ctx.s, unitRef(u), 99); });
    heal(ctx.s, heroRef(ctx.me), 99);
  } });

// ════════════════════════════════════════════════════════════
//  GONDOR & ROHAN  (방패벽 · 치유 · 기병 돌격)
// ════════════════════════════════════════════════════════════
def({ id: 'gondor_soldier', name: '곤도르 보병', type: 'unit', cost: 1, attack: 1, health: 2, faction: 'gondor', rarity: 'common',
  tribe: 'man', keywords: ['guard'], text: '방패벽', flavor: '백색 성수(聖樹)를 새긴 방패 아래 한 걸음도 물러서지 않는다.' });
def({ id: 'wall_archer', name: '성벽 궁수', type: 'unit', cost: 2, attack: 2, health: 1, faction: 'gondor', rarity: 'common',
  tribe: 'man', text: '등장: 1의 피해를 줍니다.', target: { kind: 'enemy' },
  onPlay: (ctx) => fx.dmg(ctx, ctx.target, 1, 'arrow') });
def({ id: 'ithilien_ranger', name: '이실리엔 순찰자', type: 'unit', cost: 2, attack: 2, health: 2, faction: 'gondor', rarity: 'common',
  tribe: 'man', keywords: ['stealth'], text: '은신', flavor: '녹색 망토를 두른 이들은 숲의 그림자처럼 움직였다.' });
def({ id: 'rohan_rider', name: '로한 기병', type: 'unit', cost: 3, attack: 3, health: 2, faction: 'gondor', rarity: 'common',
  tribe: 'man', keywords: ['charge'], text: '돌격', flavor: '마크의 기사들은 바람보다 빠르게 초원을 가른다.' });
def({ id: 'tower_guard', name: '성채 수비대', type: 'unit', cost: 4, attack: 3, health: 5, faction: 'gondor', rarity: 'common',
  tribe: 'man', keywords: ['guard'], text: '방패벽', flavor: '"미나스 티리스는 무너지지 않는다."' });
def({ id: 'swan_knight', name: '돌 암로스의 기사', type: 'unit', cost: 5, attack: 4, health: 5, faction: 'gondor', rarity: 'rare',
  tribe: 'man', keywords: ['ward'], text: '가호. 등장: 아군 하수인 하나에게 +1/+1.', target: { kind: 'friendlyUnit', optional: true },
  onPlay: (ctx) => { const u = tu(ctx); if (u) buff(ctx.s, u, 1, 1); } });
def({ id: 'eomer', name: '에오메르', title: '마크의 원수', type: 'unit', cost: 5, attack: 5, health: 3, faction: 'gondor', rarity: 'rare',
  tribe: 'man', keywords: ['charge'], text: '돌격. 등장: 다른 아군 기병마다 +1/+1.',
  onPlay: (ctx) => {
    const n = myUnits(ctx).filter((u) => u !== ctx.self && (u.cardId.startsWith('rohan_rider') || u.cardId === 'eowyn' || u.cardId === 'theoden_card')).length;
    if (n && ctx.self) buff(ctx.s, ctx.self, n, n);
  } });
def({ id: 'faramir', name: '파라미르', title: '이실리엔의 대장', type: 'unit', cost: 4, attack: 3, health: 4, faction: 'gondor', rarity: 'legendary',
  tribe: 'man', keywords: ['stealth'], text: '은신. 등장: 카드를 1장 뽑습니다. 은신 상태인 다른 아군마다 1장 더 뽑습니다.',
  flavor: '"나는 이 반지를 취하지 않겠소. 길가에 떨어져 있다 해도."',
  onPlay: (ctx) => draw(ctx.s, ctx.me, 1 + myUnits(ctx).filter((u) => u !== ctx.self && u.keywords.includes('stealth')).length) });
def({ id: 'boromir', name: '보로미르', title: '곤도르의 장자', type: 'unit', cost: 5, attack: 5, health: 5, faction: 'gondor', rarity: 'legendary',
  tribe: 'man', keywords: ['guard'], text: '방패벽. 유언: 곤도르의 뿔나팔 — 아군 하수인 모두 +2/+1.',
  flavor: '"내 형제여… 내 대장이여… 나의 왕이여."',
  onDeath: (ctx) => { aoe(ctx, 'light'); myUnits(ctx).forEach((u) => buff(ctx.s, u, 2, 1)); } });
def({ id: 'eowyn', name: '에오윈', title: '로한의 방패지기', type: 'unit', cost: 5, attack: 4, health: 4, faction: 'gondor', rarity: 'legendary',
  tribe: 'man', keywords: ['rush'], text: '기습. 등장: 공격력이 5 이상인 적 하수인 하나를 처치합니다.',
  flavor: '"나는 살아 있는 사내가 아니다!"',
  target: { kind: 'enemyUnit', optional: true, filter: (u) => u.atk >= 5, filterText: '공격력 5 이상' },
  onPlay: (ctx) => { const u = tu(ctx); if (u) { projectile(ctx.s, ctx.self ? unitRef(ctx.self) : null, unitRef(u), 'light'); destroy(ctx.s, u); } } });
def({ id: 'theoden_card', name: '세오덴', title: '마크의 왕', type: 'unit', cost: 7, attack: 5, health: 6, faction: 'gondor', rarity: 'legendary',
  tribe: 'man', keywords: ['charge'], text: '돌격. 등장: 3/2 돌격 로한 기병 둘을 소환합니다.',
  flavor: '"일어나라, 세오덴의 기사들이여! 창은 흔들리고 방패는 부서지리라!"', art: 'theoden',
  onPlay: (ctx) => { const i = ctx.self ? ctx.s.players[ctx.me].board.indexOf(ctx.self) : undefined;
    summon(ctx.s, ctx.me, 'rohan_rider_token', i); summon(ctx.s, ctx.me, 'rohan_rider_token', i !== undefined ? i + 2 : undefined); } });
def({ id: 'beacons', name: '곤도르의 봉화', type: 'spell', cost: 2, faction: 'gondor', rarity: 'common',
  text: '카드를 2장 뽑습니다.', flavor: '"봉화가 올랐다! 곤도르가 도움을 청한다!"',
  onPlay: (ctx) => draw(ctx.s, ctx.me, 2) });
def({ id: 'shield_wall', name: '방패 대형', type: 'spell', cost: 1, faction: 'gondor', rarity: 'common',
  text: '아군 하수인 하나에게 +1/+2와 방패벽을 부여합니다.', target: { kind: 'friendlyUnit' },
  onPlay: (ctx) => { const u = tu(ctx); if (u) { buff(ctx.s, u, 1, 2); giveKeyword(ctx.s, u, 'guard'); } } });
def({ id: 'athelas', name: '아셀라스', type: 'spell', cost: 2, faction: 'gondor', rarity: 'common',
  text: '체력을 6 회복합니다. 카드를 1장 뽑습니다.', flavor: '"왕의 손은 치유의 손이니, 그로써 진정한 왕을 알아보리라."',
  target: { kind: 'friendly' },
  onPlay: (ctx) => { if (ctx.target) heal(ctx.s, ctx.target, 6); draw(ctx.s, ctx.me, 1); } });
def({ id: 'rohirrim_charge', name: '로히림의 돌격', type: 'spell', cost: 4, faction: 'gondor', rarity: 'rare',
  text: '아군 하수인 모두 +1/+1. 이번 턴에 소환된 아군도 공격할 수 있습니다.',
  flavor: '해 뜰 녘, 에오를의 아들들이 언덕을 쏟아져 내려왔다.',
  onPlay: (ctx) => { aoe(ctx, 'light'); myUnits(ctx).forEach((u) => { buff(ctx.s, u, 1, 1); u.sleeping = false; }); } });
def({ id: 'army_of_dead', name: '사자(死者)의 군대', type: 'spell', cost: 7, faction: 'gondor', rarity: 'epic',
  text: '3/2 돌격 맹세를 어긴 자 셋을 소환합니다.', flavor: '"맹세를 지켜라, 그리하면 너희를 놓아 주리라."',
  onPlay: (ctx) => { aoe(ctx, 'shadow'); for (let i = 0; i < 3; i++) summon(ctx.s, ctx.me, 'oathbreaker'); } });
def({ id: 'helms_deep', name: '헬름 협곡', type: 'location', cost: 3, faction: 'gondor', rarity: 'rare', duration: 3,
  text: '지형 (3턴). 내 턴 종료 시 1/2 방패벽 협곡 수비병을 소환합니다.',
  flavor: '나팔산성의 성벽은 아직 한 번도 함락된 적이 없었다.',
  onTurnEnd: (ctx) => { summon(ctx.s, ctx.me, 'helm_defender'); } });
def({ id: 'minas_tirith', name: '미나스 티리스', type: 'location', cost: 5, faction: 'gondor', rarity: 'epic', duration: 3,
  text: '지형 (3턴). 내 턴 시작 시 영웅의 체력을 3 회복하고 아군 하수인 모두 +0/+1.',
  flavor: '일곱 겹 성벽 위, 백색 탑이 아침 햇살에 빛났다.',
  onTurnStart: (ctx) => { heal(ctx.s, heroRef(ctx.me), 3); myUnits(ctx).forEach((u) => buff(ctx.s, u, 0, 1)); } });

// ════════════════════════════════════════════════════════════
//  ELVES  (가호 · 주문 · 원거리)
// ════════════════════════════════════════════════════════════
def({ id: 'lorien_sentry', name: '로리엔 파수꾼', type: 'unit', cost: 1, attack: 1, health: 1, faction: 'elves', rarity: 'common',
  tribe: 'elf', keywords: ['ward'], text: '가호', flavor: '말로른 나무 위 탈란에서 지켜보는 눈.' });
def({ id: 'galadhrim_archer', name: '갈라드림 궁수', type: 'unit', cost: 2, attack: 2, health: 1, faction: 'elves', rarity: 'common',
  tribe: 'elf', text: '등장: 1의 피해를 줍니다.', target: { kind: 'enemy' },
  onPlay: (ctx) => fx.dmg(ctx, ctx.target, 1, 'arrow') });
def({ id: 'mirkwood_scout', name: '어둠숲 정찰병', type: 'unit', cost: 3, attack: 3, health: 2, faction: 'elves', rarity: 'common',
  tribe: 'elf', keywords: ['stealth'], text: '은신. 유언: 카드를 1장 뽑습니다.',
  onDeath: (ctx) => draw(ctx.s, ctx.me, 1) });
def({ id: 'rivendell_loremaster', name: '깊은골 학자', type: 'unit', cost: 4, attack: 2, health: 4, faction: 'elves', rarity: 'common',
  tribe: 'elf', text: '내 턴 종료 시 카드를 1장 뽑습니다. 타락 +1.',
  onTurnEnd: (ctx) => { draw(ctx.s, ctx.me, 1); addCorruption(ctx.s, ctx.me, 1); } });
def({ id: 'haldir', name: '할디르', title: '로리엔의 경계 수비대장', type: 'unit', cost: 4, attack: 2, health: 4, faction: 'elves', rarity: 'rare',
  tribe: 'elf', keywords: ['guard', 'ward'], text: '방패벽. 가호.' });
def({ id: 'legolas', name: '레골라스', title: '어둠숲의 왕자', type: 'unit', cost: 4, attack: 3, health: 3, faction: 'elves', rarity: 'legendary',
  tribe: 'elf', text: '내 턴 종료 시 무작위 적에게 1의 피해를 두 번 줍니다.',
  flavor: '"그대의 활은 내 곁에 있다."',
  onTurnEnd: (ctx) => { for (let i = 0; i < 2; i++) fx.dmg(ctx, fx.randomEnemy(ctx), 1, 'arrow'); } });
def({ id: 'arwen', name: '아르웬', title: '저녁별', type: 'unit', cost: 4, attack: 3, health: 4, faction: 'elves', rarity: 'legendary',
  tribe: 'elf', text: '등장: 아군 하수인 하나에게 +2/+2와 가호를 부여합니다.', target: { kind: 'friendlyUnit', optional: true },
  flavor: '"나는 그대와 함께 필멸의 운명을 택하겠어요."',
  onPlay: (ctx) => { const u = tu(ctx); if (u) { buff(ctx.s, u, 2, 2); giveKeyword(ctx.s, u, 'ward'); } } });
def({ id: 'glorfindel', name: '글로르핀델', title: '황금 꽃의 군주', type: 'unit', cost: 6, attack: 5, health: 5, faction: 'elves', rarity: 'legendary',
  tribe: 'elf', keywords: ['ward'], text: '가호. 등장: 적 하수인 하나에게 4의 피해를 줍니다.', target: { kind: 'enemyUnit', optional: true },
  flavor: '발로그를 쓰러뜨리고 만도스의 전당에서 돌아온 자.',
  onPlay: (ctx) => fx.dmg(ctx, ctx.target, 4, 'light') });
def({ id: 'elrond', name: '엘론드', title: '깊은골의 군주', type: 'unit', cost: 7, attack: 5, health: 7, faction: 'elves', rarity: 'legendary',
  tribe: 'elf', text: '등장: 카드를 2장 뽑고 영웅의 체력을 5 회복합니다. 타락을 0으로 만듭니다.',
  flavor: '"이 반지는 파괴되어야 하오."',
  onPlay: (ctx) => { draw(ctx.s, ctx.me, 2); heal(ctx.s, heroRef(ctx.me), 5); ctx.s.players[ctx.me].corruption = 0;
    emit(ctx.s, { t: 'corruption', player: ctx.me, amount: 0, total: 0 }); } });
def({ id: 'elbereth', name: '엘베레스여!', type: 'spell', cost: 2, faction: 'elves', rarity: 'common',
  text: '하수인 하나에게 3의 피해를 줍니다. 대상이 망령이라면 처치합니다.', target: { kind: 'anyUnit' },
  flavor: '"오 엘베레스 길소니엘!"',
  onPlay: (ctx) => { const u = tu(ctx); if (!u) return; fx.dmg(ctx, ctx.target, 3, 'light'); if (tribeOf(u) === 'wraith') destroy(ctx.s, u); } });
def({ id: 'bruinen_flood', name: '브루이넨의 홍수', type: 'spell', cost: 6, faction: 'elves', rarity: 'epic',
  text: '모든 적 하수인에게 3의 피해를 줍니다.', flavor: '강물이 흰 말의 형상이 되어 검은 기사들을 휩쓸었다.',
  onPlay: (ctx) => { aoe(ctx, 'flood'); foeUnits(ctx).forEach((u) => dealDamage(ctx.s, unitRef(u), 3)); } });
def({ id: 'mirror', name: '갈라드리엘의 거울', type: 'spell', cost: 3, faction: 'elves', rarity: 'rare',
  text: '카드를 2장 뽑습니다. 그중 주문 카드의 비용이 1 감소합니다.',
  flavor: '"거울은 많은 것을 보여 주지요. 있었던 일, 지금의 일, 그리고 아직 오지 않은 일까지."',
  onPlay: (ctx) => {
    const hand = ctx.s.players[ctx.me].hand; const before = hand.length;
    draw(ctx.s, ctx.me, 2);
    hand.slice(before).forEach((h) => { if (card(h.cardId).type === 'spell') h.costMod = (h.costMod ?? 0) - 1; });
  } });
def({ id: 'lembas', name: '렘바스', type: 'spell', cost: 1, faction: 'elves', rarity: 'common',
  text: '아군 하수인 하나에게 +1/+2를 부여합니다.', target: { kind: 'friendlyUnit' },
  flavor: '한 입이면 장정 하나가 하루 종일 걸을 수 있다.',
  onPlay: (ctx) => { const u = tu(ctx); if (u) buff(ctx.s, u, 1, 2); } });
def({ id: 'elven_cloak', name: '요정 망토', type: 'spell', cost: 1, faction: 'elves', rarity: 'common',
  text: '아군 하수인 하나에게 은신을 부여합니다. 카드를 1장 뽑습니다.', target: { kind: 'friendlyUnit' },
  onPlay: (ctx) => { const u = tu(ctx); if (u) giveKeyword(ctx.s, u, 'stealth'); draw(ctx.s, ctx.me, 1); } });
def({ id: 'grey_havens', name: '회색 항구로', type: 'spell', cost: 2, faction: 'elves', rarity: 'rare',
  text: '하수인 하나를 소유자의 손으로 되돌립니다.', target: { kind: 'anyUnit' },
  flavor: '하얀 배는 서쪽 바다 너머로 떠났다.',
  onPlay: (ctx) => { const u = tu(ctx); if (u) bounce(ctx.s, u); } });
def({ id: 'lothlorien', name: '로슬로리엔', type: 'location', cost: 4, faction: 'elves', rarity: 'epic', duration: 3,
  text: '지형 (3턴). 내 턴 종료 시 모든 아군의 체력을 2 회복하고, 무작위 아군 하수인 하나에게 가호를 부여합니다.',
  flavor: '황금빛 숲에는 시간조차 조용히 흘렀다.',
  onTurnEnd: (ctx) => {
    heal(ctx.s, heroRef(ctx.me), 2); myUnits(ctx).forEach((u) => heal(ctx.s, unitRef(u), 2));
    const u = pick(ctx.s, myUnits(ctx).filter((x) => !x.keywords.includes('ward'))); if (u) giveKeyword(ctx.s, u, 'ward');
  } });
def({ id: 'rivendell', name: '깊은골', type: 'location', cost: 3, faction: 'elves', rarity: 'rare', duration: 2,
  text: '지형 (2턴). 내 턴 시작 시 카드를 1장 뽑고 타락이 2 감소합니다.',
  flavor: '"안개산맥 서쪽 마지막 친근한 집."',
  onTurnStart: (ctx) => { draw(ctx.s, ctx.me, 1); const pl = ctx.s.players[ctx.me]; pl.corruption = Math.max(0, pl.corruption - 2);
    emit(ctx.s, { t: 'corruption', player: ctx.me, amount: -2, total: pl.corruption }); } });

// ════════════════════════════════════════════════════════════
//  MORDOR  (물량 · 독 · 타락)
// ════════════════════════════════════════════════════════════
def({ id: 'mordor_orc', name: '모르도르 약탈자', type: 'unit', cost: 1, attack: 2, health: 2, faction: 'mordor', rarity: 'common',
  tribe: 'orc', text: '', flavor: '"고기다! 오늘 밤엔 고기를 먹는다!"' });
def({ id: 'morannon_guard', name: '모란논 경비대', type: 'unit', cost: 2, attack: 2, health: 3, faction: 'mordor', rarity: 'common',
  tribe: 'orc', keywords: ['guard'], text: '방패벽', flavor: '검은 문은 결코 잠들지 않는다.' });
def({ id: 'gorbag', name: '고르바그', title: '미나스 모르굴의 대장', type: 'unit', cost: 3, attack: 3, health: 2, faction: 'mordor', rarity: 'rare',
  tribe: 'orc', text: '등장: 1/1 모르도르 오크 둘을 소환합니다.',
  onPlay: (ctx) => { summon(ctx.s, ctx.me, 'orc_grunt'); summon(ctx.s, ctx.me, 'orc_grunt'); } });
def({ id: 'haradrim_archer', name: '하라드림 궁수', type: 'unit', cost: 3, attack: 2, health: 2, faction: 'mordor', rarity: 'common',
  tribe: 'man', text: '등장: 2의 피해를 줍니다.', target: { kind: 'enemy' },
  onPlay: (ctx) => fx.dmg(ctx, ctx.target, 2, 'arrow') });
def({ id: 'easterling', name: '동부인 창병', type: 'unit', cost: 3, attack: 3, health: 5, faction: 'mordor', rarity: 'common',
  tribe: 'man', text: '', flavor: '금빛 비늘 갑옷의 창병들이 동쪽에서 몰려왔다.' });
def({ id: 'shagrat', name: '샤그라트', title: '키리스 웅골의 대장', type: 'unit', cost: 4, attack: 4, health: 4, faction: 'mordor', rarity: 'rare',
  tribe: 'orc', text: '등장: 다른 아군 오크 모두 +1/+1.',
  onPlay: (ctx) => myUnits(ctx).filter((u) => u !== ctx.self && tribeOf(u) === 'orc').forEach((u) => buff(ctx.s, u, 1, 1)) });
def({ id: 'nazgul', name: '나즈굴', type: 'unit', cost: 3, attack: 2, health: 3, faction: 'mordor', rarity: 'epic',
  tribe: 'wraith', keywords: ['poison'], text: '모르굴 독. 등장: 적 영웅에게 타락 +1.',
  flavor: '아홉 명의 인간 왕, 죽음을 피하려다 그림자가 되었다.',
  onPlay: (ctx) => addCorruption(ctx.s, other(ctx.me), 1) });
def({ id: 'olog_hai', name: '올로그하이', type: 'unit', cost: 5, attack: 6, health: 7, faction: 'mordor', rarity: 'common',
  tribe: 'troll', text: '', flavor: '햇빛도 두려워하지 않는 사우론의 트롤.' });
def({ id: 'mumak', name: '무마킬', type: 'unit', cost: 6, attack: 6, health: 9, faction: 'mordor', rarity: 'epic',
  tribe: 'beast', keywords: ['guard'], text: '방패벽. 등장: 모든 적 하수인에게 1의 피해를 줍니다.',
  flavor: '회색 산처럼 거대한 짐승이 남쪽에서 다가왔다.',
  onPlay: (ctx) => { aoe(ctx, 'quake'); foeUnits(ctx).forEach((u) => dealDamage(ctx.s, unitRef(u), 1)); } });
def({ id: 'gothmog', name: '고스모그', title: '모르굴의 부관', type: 'unit', cost: 6, attack: 5, health: 5, faction: 'mordor', rarity: 'legendary',
  tribe: 'orc', text: '내 턴 종료 시 2/1 모르도르 약탈자를 소환합니다.',
  onTurnEnd: (ctx) => { summon(ctx.s, ctx.me, 'mordor_orc'); } });
def({ id: 'shelob', name: '쉴로브', title: '거대한 거미', type: 'unit', cost: 6, attack: 4, health: 7, faction: 'mordor', rarity: 'legendary',
  tribe: 'beast', keywords: ['poison'], text: '모르굴 독. 등장: 적 하수인 하나를 기절시킵니다.', target: { kind: 'enemyUnit', optional: true },
  flavor: '웅골란트의 마지막 자식, 빛을 삼키는 어둠.',
  onPlay: (ctx) => { const u = tu(ctx); if (u) stun(ctx.s, u); } });
def({ id: 'mouth_card', name: '사우론의 입', type: 'unit', cost: 5, attack: 4, health: 5, faction: 'mordor', rarity: 'legendary',
  tribe: 'man', text: '등장: 상대가 무작위 카드 1장을 버립니다. 적 영웅에게 타락 +2.', art: 'mouth',
  flavor: '그는 제 이름조차 잊었다.',
  onPlay: (ctx) => { discardRandom(ctx.s, other(ctx.me)); addCorruption(ctx.s, other(ctx.me), 2); } });
def({ id: 'eye_of_sauron', name: '사우론의 눈', type: 'spell', cost: 2, faction: 'mordor', rarity: 'common',
  text: '적 영웅에게 타락 +2. 카드를 1장 뽑습니다.', flavor: '불꽃에 휩싸인, 눈꺼풀 없는 눈.',
  onPlay: (ctx) => { addCorruption(ctx.s, other(ctx.me), 2); draw(ctx.s, ctx.me, 1); } });
def({ id: 'morgul_blade', name: '모르굴 칼날', type: 'spell', cost: 4, faction: 'mordor', rarity: 'rare',
  text: '하수인 하나를 처치합니다. 적 영웅에게 타락 +1.', target: { kind: 'enemyUnit' },
  flavor: '부러진 칼끝은 심장을 향해 파고든다.',
  onPlay: (ctx) => { const u = tu(ctx); if (u) { projectile(ctx.s, heroRef(ctx.me), unitRef(u), 'shadow'); destroy(ctx.s, u); } addCorruption(ctx.s, other(ctx.me), 1); } });
def({ id: 'muster', name: '어둠의 징집', type: 'spell', cost: 2, faction: 'mordor', rarity: 'common',
  text: '1/1 모르도르 오크 셋을 소환합니다.',
  onPlay: (ctx) => { for (let i = 0; i < 3; i++) summon(ctx.s, ctx.me, 'orc_grunt'); } });
def({ id: 'grond', name: '그론드', type: 'spell', cost: 5, faction: 'mordor', rarity: 'epic',
  text: '5의 피해를 줍니다. 적 지형을 파괴합니다.', target: { kind: 'enemy' },
  flavor: '"그론드! 그론드!" 지하의 망치가 성문을 두드렸다.',
  onPlay: (ctx) => { fx.dmg(ctx, ctx.target, 5, 'fire'); const pl = ctx.s.players[other(ctx.me)];
    if (pl.location) { emit(ctx.s, { t: 'locationEnd', player: pl.id, cardId: pl.location.cardId }); pl.location = null; } } });
def({ id: 'orodruin', name: '오로드루인의 분화', type: 'spell', cost: 6, faction: 'mordor', rarity: 'epic',
  text: '모든 하수인에게 4의 피해를 줍니다.', flavor: '운명의 산이 불을 토해 냈다.',
  onPlay: (ctx) => { aoe(ctx, 'fire'); [...myUnits(ctx), ...foeUnits(ctx)].forEach((u) => dealDamage(ctx.s, unitRef(u), 4)); } });
def({ id: 'barad_dur', name: '바랏두르', type: 'location', cost: 5, faction: 'mordor', rarity: 'epic', duration: 3,
  text: '지형 (3턴). 내 턴 시작 시 2/1 모르도르 약탈자를 소환하고 적 영웅에게 타락 +1.',
  flavor: '암흑의 탑은 반지의 힘으로 세워졌다.',
  onTurnStart: (ctx) => { summon(ctx.s, ctx.me, 'mordor_orc'); addCorruption(ctx.s, other(ctx.me), 1); } });
def({ id: 'minas_morgul', name: '미나스 모르굴', type: 'location', cost: 3, faction: 'mordor', rarity: 'rare', duration: 2,
  text: '지형 (2턴). 내 턴 종료 시 무작위 적에게 2의 피해를 줍니다.',
  flavor: '창백한 빛을 내뿜는 마술의 탑.',
  onTurnEnd: (ctx) => { fx.dmg(ctx, fx.randomEnemy(ctx), 2, 'shadow'); } });

// ════════════════════════════════════════════════════════════
//  ISENGARD  (방어도 · 우루크하이 · 공성 무기)
// ════════════════════════════════════════════════════════════
def({ id: 'crebain', name: '크레바인 떼', type: 'unit', cost: 1, attack: 1, health: 2, faction: 'isengard', rarity: 'common',
  tribe: 'beast', text: '유언: 카드를 1장 뽑습니다.', flavor: '던랜드의 까마귀들이 사루만의 눈이 되었다.',
  onDeath: (ctx) => draw(ctx.s, ctx.me, 1) });
def({ id: 'warg_rider', name: '와르그 기수', type: 'unit', cost: 2, attack: 3, health: 1, faction: 'isengard', rarity: 'common',
  tribe: 'orc', keywords: ['rush'], text: '기습' });
def({ id: 'dunlending', name: '던랜드 야만인', type: 'unit', cost: 2, attack: 3, health: 3, faction: 'isengard', rarity: 'common',
  tribe: 'man', text: '', flavor: '"로한의 말 도둑들에게 빼앗긴 땅을 되찾으리라!"' });
def({ id: 'isengard_smith', name: '아이센가드 대장장이', type: 'unit', cost: 2, attack: 1, health: 3, faction: 'isengard', rarity: 'common',
  tribe: 'orc', text: '등장: 아군 하수인 하나에게 +2/+0. 방어도를 1 얻습니다.', target: { kind: 'friendlyUnit', optional: true },
  onPlay: (ctx) => { const u = tu(ctx); if (u) buff(ctx.s, u, 2, 0); gainArmor(ctx.s, ctx.me, 1); } });
def({ id: 'uruk_warrior', name: '우루크하이 전사', type: 'unit', cost: 3, attack: 3, health: 4, faction: 'isengard', rarity: 'common',
  tribe: 'uruk', text: '', flavor: '하얀 손이 찍힌 방패, 햇빛 아래서도 지치지 않는 걸음.' });
def({ id: 'uruk_crossbow', name: '우루크하이 석궁병', type: 'unit', cost: 4, attack: 3, health: 3, faction: 'isengard', rarity: 'common',
  tribe: 'uruk', text: '등장: 2의 피해를 줍니다.', target: { kind: 'enemy' },
  onPlay: (ctx) => fx.dmg(ctx, ctx.target, 2, 'arrow') });
def({ id: 'grima', name: '그리마', title: '뱀혓바닥', type: 'unit', cost: 2, attack: 1, health: 3, faction: 'isengard', rarity: 'legendary',
  tribe: 'man', text: '등장: 적 하수인 하나의 공격력을 -3 합니다.', target: { kind: 'enemyUnit', optional: true },
  flavor: '"폐하께서는 쉬셔야 합니다… 아주 오래도록."',
  onPlay: (ctx) => { const u = tu(ctx); if (u) buff(ctx.s, u, -3, 0); } });
def({ id: 'ugluk', name: '우글룩', title: '하얀 손의 투사', type: 'unit', cost: 5, attack: 5, health: 5, faction: 'isengard', rarity: 'legendary',
  tribe: 'uruk', keywords: ['rush'], text: '기습. 등장: 다른 아군 우루크하이 모두 +1/+1.',
  flavor: '"우리는 위대한 우루크하이다! 사루만의 투사들이다!"',
  onPlay: (ctx) => myUnits(ctx).filter((u) => u !== ctx.self && tribeOf(u) === 'uruk').forEach((u) => buff(ctx.s, u, 1, 1)) });
def({ id: 'siege_ballista', name: '아이센가드 투석기', type: 'unit', cost: 5, attack: 2, health: 5, faction: 'isengard', rarity: 'rare',
  text: '내 턴 종료 시 무작위 적에게 2의 피해를 줍니다.',
  onTurnEnd: (ctx) => fx.dmg(ctx, fx.randomEnemy(ctx), 2, 'fire') });
def({ id: 'berserker', name: '우루크하이 광전사', type: 'unit', cost: 6, attack: 6, health: 6, faction: 'isengard', rarity: 'epic',
  tribe: 'uruk', keywords: ['guard'], text: '방패벽. 피해를 받을 때마다 공격력 +2.',
  onDamaged: (ctx) => { if (ctx.self) buff(ctx.s, ctx.self, 2, 0); } });
def({ id: 'saruman_voice', name: '사루만의 목소리', type: 'spell', cost: 4, faction: 'isengard', rarity: 'epic',
  text: '공격력이 3 이하인 적 하수인 하나를 빼앗습니다.',
  target: { kind: 'enemyUnit', filter: (u) => u.atk <= 3, filterText: '공격력 3 이하' },
  flavor: '그 목소리를 들은 자는 스스로의 생각을 잃었다.',
  onPlay: (ctx) => { const u = tu(ctx); if (u) steal(ctx.s, u, ctx.me); } });
def({ id: 'blasting_fire', name: '오르상크의 폭약', type: 'spell', cost: 4, faction: 'isengard', rarity: 'rare',
  text: '하수인 하나에게 5의 피해, 그 양옆 하수인에게 2의 피해를 줍니다.', target: { kind: 'anyUnit' },
  flavor: '배수로 아래 불꽃이 일자, 협곡의 벽이 무너졌다.',
  onPlay: (ctx) => { const u = tu(ctx); if (!u) return; const adj = adjacent(ctx, u); aoe(ctx, 'fire');
    dealDamage(ctx.s, unitRef(u), 5); adj.forEach((a) => dealDamage(ctx.s, unitRef(a), 2)); } });
def({ id: 'forge_armor', name: '강철 단조', type: 'spell', cost: 2, faction: 'isengard', rarity: 'common',
  text: '방어도를 3 얻습니다. 카드를 1장 뽑습니다.',
  onPlay: (ctx) => { gainArmor(ctx.s, ctx.me, 3); draw(ctx.s, ctx.me, 1); } });
def({ id: 'breeding_pits', name: '우루크하이 번식장', type: 'spell', cost: 5, faction: 'isengard', rarity: 'rare',
  text: '3/3 우루크하이 둘을 소환합니다. 방어도를 2 얻습니다.',
  onPlay: (ctx) => { summon(ctx.s, ctx.me, 'uruk_token'); summon(ctx.s, ctx.me, 'uruk_token'); gainArmor(ctx.s, ctx.me, 2); } });
def({ id: 'furnace_fire', name: '용광로의 불길', type: 'spell', cost: 4, faction: 'isengard', rarity: 'common',
  text: '모든 적에게 2의 피해를 줍니다.', flavor: '판고른의 나무들이 불길 속에서 비명을 질렀다.',
  onPlay: (ctx) => { aoe(ctx, 'fire'); [heroRef(other(ctx.me)), ...foeUnits(ctx).map(unitRef)].forEach((r) => dealDamage(ctx.s, r, 2)); } });
def({ id: 'orthanc', name: '오르상크', type: 'location', cost: 4, faction: 'isengard', rarity: 'epic', duration: 3,
  text: '지형 (3턴). 내 턴 종료 시 방어도를 3 얻고 무작위 아군 하수인 하나에게 +1/+1.',
  flavor: '부서지지 않는 검은 돌탑.',
  onTurnEnd: (ctx) => { gainArmor(ctx.s, ctx.me, 3); const u = pick(ctx.s, myUnits(ctx)); if (u) buff(ctx.s, u, 1, 1); } });
def({ id: 'isengard_pits', name: '아이센가드 갱도', type: 'location', cost: 5, faction: 'isengard', rarity: 'rare', duration: 2,
  text: '지형 (2턴). 내 턴 시작 시 3/3 우루크하이를 소환합니다.',
  onTurnStart: (ctx) => { summon(ctx.s, ctx.me, 'uruk_token'); } });

// ════════════════════════════════════════════════════════════
//  NEUTRAL  (호빗 · 난쟁이 · 그 밖의 자유민)
// ════════════════════════════════════════════════════════════
def({ id: 'shire_gardener', name: '샤이어 정원사', type: 'unit', cost: 1, attack: 1, health: 2, faction: 'neutral', rarity: 'common',
  tribe: 'hobbit', text: '등장: 영웅의 체력을 2 회복합니다.', flavor: '"감자를 굽고, 끓이고, 으깨고, 스튜에 넣고!"',
  onPlay: (ctx) => heal(ctx.s, heroRef(ctx.me), 2) });
def({ id: 'bill_pony', name: '조랑말 빌', type: 'unit', cost: 1, attack: 0, health: 4, faction: 'neutral', rarity: 'common',
  tribe: 'beast', keywords: ['guard'], text: '방패벽', flavor: '샘이 가장 아끼던 친구.' });
def({ id: 'merry', name: '메리아독', title: '노루골의 메리', type: 'unit', cost: 2, attack: 2, health: 2, faction: 'neutral', rarity: 'rare',
  tribe: 'hobbit', keywords: ['stealth'], text: '은신. 등장: 적 하수인 하나의 공격력 -2.', target: { kind: 'enemyUnit', optional: true },
  flavor: '고분구릉의 칼은 오직 그 적을 위해 벼려졌다.',
  onPlay: (ctx) => { const u = tu(ctx); if (u) buff(ctx.s, u, -2, 0); } });
def({ id: 'pippin', name: '페레그린', title: '툭 집안의 피핀', type: 'unit', cost: 2, attack: 2, health: 2, faction: 'neutral', rarity: 'rare',
  tribe: 'hobbit', text: '등장: 카드를 2장 뽑습니다. 타락 +2.', flavor: '"바보 같은 툭!" — 간달프',
  onPlay: (ctx) => { draw(ctx.s, ctx.me, 2); addCorruption(ctx.s, ctx.me, 2); } });
def({ id: 'gollum', name: '골룸', title: '스메아골', type: 'unit', cost: 2, attack: 3, health: 1, faction: 'neutral', rarity: 'legendary',
  tribe: 'hobbit', keywords: ['stealth'], text: '은신. 유언: 적 영웅에게 2의 피해, 타락 +1.',
  flavor: '"내 보물… 내 소중한 보물…"',
  onDeath: (ctx) => { dealDamage(ctx.s, heroRef(other(ctx.me)), 2); addCorruption(ctx.s, other(ctx.me), 1); } });
def({ id: 'bilbo_card', name: '빌보 배긴스', title: '용감한 좀도둑', type: 'unit', cost: 2, attack: 2, health: 2, faction: 'neutral', rarity: 'legendary',
  tribe: 'hobbit', keywords: ['stealth'], text: '은신. 등장: 상대 덱의 무작위 카드 1장을 복사해 손에 넣습니다.', art: 'bilbo',
  flavor: '"뜻밖의 여정이었지."',
  onPlay: (ctx) => { const d = ctx.s.players[other(ctx.me)].deck; if (d.length) addToHand(ctx.s, ctx.me, d[rand(ctx.s, d.length)].cardId); } });
def({ id: 'sam', name: '샘와이즈 감지', title: '정원사', type: 'unit', cost: 3, attack: 2, health: 5, faction: 'neutral', rarity: 'legendary',
  tribe: 'hobbit', keywords: ['guard'], text: '방패벽. 내 턴 종료 시 영웅의 체력을 2 회복하고 타락이 1 감소합니다.',
  flavor: '"반지를 대신 짊어질 순 없지만, 나리는 짊어질 수 있어요!"',
  onTurnEnd: (ctx) => { heal(ctx.s, heroRef(ctx.me), 2); const pl = ctx.s.players[ctx.me];
    if (pl.corruption > 0) { pl.corruption--; emit(ctx.s, { t: 'corruption', player: ctx.me, amount: -1, total: pl.corruption }); } } });
def({ id: 'frodo_card', name: '프로도 배긴스', title: '반지의 사자', type: 'unit', cost: 3, attack: 1, health: 5, faction: 'neutral', rarity: 'legendary',
  tribe: 'hobbit', text: '등장: 손에 절대반지를 넣습니다.', art: 'frodo',
  flavor: '"반지를 내가 가져가겠어요. 길은 모르지만."',
  onPlay: (ctx) => { addToHand(ctx.s, ctx.me, 'one_ring'); } });
def({ id: 'erebor_guard', name: '에레보르 수호병', type: 'unit', cost: 3, attack: 2, health: 4, faction: 'neutral', rarity: 'common',
  tribe: 'dwarf', keywords: ['guard'], text: '방패벽', flavor: '산 아래 왕국의 문을 지키는 자.' });
def({ id: 'iron_hills', name: '철산의 창병', type: 'unit', cost: 4, attack: 4, health: 4, faction: 'neutral', rarity: 'common',
  tribe: 'dwarf', keywords: ['rush'], text: '기습', flavor: '다인의 군대가 동쪽 산맥에서 내려왔다.' });
def({ id: 'gimli', name: '김리', title: '글로인의 아들', type: 'unit', cost: 4, attack: 3, health: 5, faction: 'neutral', rarity: 'legendary',
  tribe: 'dwarf', keywords: ['guard'], text: '방패벽. 피해를 받을 때마다 공격력 +1.',
  flavor: '"그리고 내 도끼도!"',
  onDamaged: (ctx) => { if (ctx.self) buff(ctx.s, ctx.self, 1, 0); } });
def({ id: 'eagle', name: '안개산맥의 독수리', type: 'unit', cost: 4, attack: 3, health: 3, faction: 'neutral', rarity: 'common',
  tribe: 'beast', keywords: ['charge'], text: '돌격' });
def({ id: 'huorn', name: '후오른', type: 'unit', cost: 3, attack: 2, health: 5, faction: 'neutral', rarity: 'common',
  tribe: 'ent', keywords: ['guard'], text: '방패벽', flavor: '하룻밤 새 숲이 골짜기를 메웠다.' });
def({ id: 'bard', name: '바르드', title: '호수마을의 궁수', type: 'unit', cost: 4, attack: 3, health: 3, faction: 'neutral', rarity: 'legendary',
  tribe: 'man', text: '등장: 손에 검은 화살을 넣습니다.',
  onPlay: (ctx) => { addToHand(ctx.s, ctx.me, 'black_arrow'); } });
def({ id: 'thorin', name: '소린 참나무방패', title: '산 아래의 왕', type: 'unit', cost: 6, attack: 5, health: 5, faction: 'neutral', rarity: 'legendary',
  tribe: 'dwarf', text: '등장: 2/3 난쟁이 전사 둘을 소환합니다.',
  flavor: '"황금보다 음식과 노래를 더 귀히 여긴다면, 세상은 더 즐거운 곳이 되리라."',
  onPlay: (ctx) => { summon(ctx.s, ctx.me, 'dwarf_token'); summon(ctx.s, ctx.me, 'dwarf_token'); } });
def({ id: 'beorn', name: '베오른', title: '가죽바꾸는 자', type: 'unit', cost: 6, attack: 6, health: 6, faction: 'neutral', rarity: 'legendary',
  tribe: 'beast', keywords: ['rush'], text: '기습. 내 턴 종료 시 체력을 모두 회복합니다.',
  onTurnEnd: (ctx) => { if (ctx.self) heal(ctx.s, unitRef(ctx.self), 99); } });
def({ id: 'gwaihir', name: '과이히르', title: '바람의 왕', type: 'unit', cost: 6, attack: 5, health: 5, faction: 'neutral', rarity: 'legendary',
  tribe: 'beast', keywords: ['charge'], text: '돌격. 등장: 다른 아군 하수인 하나를 손으로 되돌립니다(구출).', target: { kind: 'friendlyUnit', optional: true },
  flavor: '"독수리들이 온다! 독수리들이 온다!"',
  onPlay: (ctx) => { const u = tu(ctx); if (u && u !== ctx.self) bounce(ctx.s, u); } });
def({ id: 'bombadil', name: '톰 봄바딜', title: '가장 나이 많은 자', type: 'unit', cost: 4, attack: 3, health: 4, faction: 'neutral', rarity: 'legendary',
  text: '등장: 다른 모든 하수인을 기절시킵니다. 타락이 0이 됩니다.',
  flavor: '반지조차 그에게는 아무런 힘이 없었다.',
  onPlay: (ctx) => { aoe(ctx, 'light'); [...myUnits(ctx), ...foeUnits(ctx)].filter((u) => u !== ctx.self).forEach((u) => stun(ctx.s, u));
    ctx.s.players[ctx.me].corruption = 0; emit(ctx.s, { t: 'corruption', player: ctx.me, amount: 0, total: 0 }); } });
def({ id: 'treebeard', name: '나무수염', title: '팡고른', type: 'unit', cost: 8, attack: 5, health: 9, faction: 'neutral', rarity: 'legendary',
  tribe: 'ent', keywords: ['guard'], text: '방패벽. 등장: 적 지형을 파괴하고 무작위 적 하수인 둘에게 4의 피해를 줍니다.',
  flavor: '"서두르지 말게나, 작은 친구들."',
  onPlay: (ctx) => {
    const pl = ctx.s.players[other(ctx.me)];
    if (pl.location) { emit(ctx.s, { t: 'locationEnd', player: pl.id, cardId: pl.location.cardId }); pl.location = null; }
    const pool = foeUnits(ctx); for (let i = 0; i < 2 && pool.length; i++) { const u = pool.splice(rand(ctx.s, pool.length), 1)[0]; fx.dmg(ctx, unitRef(u), 4, 'fire'); }
  } });
def({ id: 'gandalf_grey', name: '간달프', title: '회색의 순례자', type: 'unit', cost: 6, attack: 4, health: 5, faction: 'neutral', rarity: 'legendary',
  tribe: 'wizard', text: '등장: 적 하수인 하나를 처치합니다. 유언: 손에 백색의 간달프를 넣습니다.', target: { kind: 'enemyUnit', optional: true },
  flavor: '"너는 지나갈 수 없다!"',
  onPlay: (ctx) => { const u = tu(ctx); if (u) { projectile(ctx.s, ctx.self ? unitRef(ctx.self) : null, unitRef(u), 'light'); destroy(ctx.s, u); } },
  onDeath: (ctx) => { addToHand(ctx.s, ctx.me, 'white_gandalf'); } });
def({ id: 'prancing_pony', name: '달리는 조랑말 여관', type: 'location', cost: 2, faction: 'neutral', rarity: 'common', duration: 2,
  text: '지형 (2턴). 내 턴 종료 시 이번 턴에 카드를 3장 이상 냈다면 카드를 1장 뽑습니다. 영웅의 체력을 2 회복합니다.',
  flavor: '브리의 여관에는 언제나 소문과 맥주가 넘쳤다.',
  onTurnEnd: (ctx) => { if (ctx.s.players[ctx.me].cardsPlayedThisTurn >= 3) draw(ctx.s, ctx.me, 1); heal(ctx.s, heroRef(ctx.me), 2); } });

// ════════════════════════════════════════════════════════════
//  STORY-ONLY ENEMIES
// ════════════════════════════════════════════════════════════
def({ id: 'stone_troll', name: '바위트롤', type: 'unit', cost: 5, attack: 5, health: 6, faction: 'shadow', rarity: 'rare', story: true,
  tribe: 'troll', text: '', flavor: '"양고기, 어제도 양고기, 그제도 양고기!"' });
def({ id: 'troll_cook', name: '트롤 요리사', type: 'unit', cost: 3, attack: 3, health: 4, faction: 'shadow', rarity: 'common', story: true,
  tribe: 'troll', text: '등장: 무작위 적 하수인 하나에게 2의 피해를 줍니다.', art: 'stone_troll',
  onPlay: (ctx) => fx.dmg(ctx, fx.randomEnemy(ctx, true), 2, 'fire') });
def({ id: 'warg', name: '와르그', type: 'unit', cost: 2, attack: 2, health: 2, faction: 'shadow', rarity: 'common', story: true,
  tribe: 'beast', keywords: ['rush'], text: '기습' });
def({ id: 'goblin_captain', name: '고블린 대장', type: 'unit', cost: 3, attack: 3, health: 3, faction: 'shadow', rarity: 'common', story: true,
  tribe: 'goblin', text: '등장: 1/1 고블린을 소환합니다.', onPlay: (ctx) => { summon(ctx.s, ctx.me, 'goblin'); } });
def({ id: 'goblin_scribe', name: '고블린 채찍잡이', type: 'unit', cost: 2, attack: 2, health: 3, faction: 'shadow', rarity: 'common', story: true,
  tribe: 'goblin', text: '다른 아군 고블린 모두 +1 공격력 (등장 시).',
  onPlay: (ctx) => myUnits(ctx).filter((u) => u !== ctx.self && tribeOf(u) === 'goblin').forEach((u) => buff(ctx.s, u, 1, 0)) });
def({ id: 'smaug_hoard', name: '용의 보물더미', type: 'location', cost: 3, faction: 'shadow', rarity: 'epic', story: true, duration: 3,
  text: '지형 (3턴). 내 턴 시작 시 방어도를 4 얻습니다.', onTurnStart: (ctx) => gainArmor(ctx.s, ctx.me, 4) });
def({ id: 'young_drake', name: '불도마뱀', type: 'unit', cost: 3, attack: 3, health: 3, faction: 'shadow', rarity: 'common', story: true,
  tribe: 'dragon', text: '등장: 무작위 적에게 1의 피해.', onPlay: (ctx) => fx.dmg(ctx, fx.randomEnemy(ctx), 1, 'fire') });
def({ id: 'ringwraith', name: '반지악령', type: 'unit', cost: 3, attack: 3, health: 2, faction: 'shadow', rarity: 'common', story: true,
  tribe: 'wraith', keywords: ['poison'], text: '모르굴 독', art: 'nazgul' });
def({ id: 'moria_orc', name: '모리아 오크', type: 'unit', cost: 2, attack: 2, health: 2, faction: 'shadow', rarity: 'common', story: true,
  tribe: 'orc', text: '', art: 'mordor_orc' });
def({ id: 'cave_troll', name: '동굴 트롤', type: 'unit', cost: 5, attack: 6, health: 6, faction: 'shadow', rarity: 'rare', story: true,
  tribe: 'troll', keywords: ['guard'], text: '방패벽', art: 'olog_hai' });
def({ id: 'flame_of_udun', name: '우둔의 불꽃', type: 'spell', cost: 4, faction: 'shadow', rarity: 'epic', story: true,
  text: '모든 적 하수인에게 2의 피해, 적 영웅에게 2의 피해.',
  onPlay: (ctx) => { aoe(ctx, 'fire'); foeUnits(ctx).forEach((u) => dealDamage(ctx.s, unitRef(u), 2)); dealDamage(ctx.s, heroRef(other(ctx.me)), 2); } });

export const CORRUPTION_LIMIT = CORRUPTION_MAX;
export { findUnit };
