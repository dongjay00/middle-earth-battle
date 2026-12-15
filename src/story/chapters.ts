import { STORY_RULES } from '../engine/engine';
import { summon, addCorruption } from '../engine/ops';
import { rep } from '../engine/decks';
import type { Setup } from '../engine/engine';

export interface Line { who: string; text: string; portrait?: string; }

export interface Chapter {
  id: string;
  book: '호빗' | '반지의 제왕';
  num: number;
  title: string;
  place: string;
  art: string;
  goal: string;
  intro: Line[];
  outro: Line[];
  setup: Omit<Setup, 'seed'>;
  /** Opponent AI level. */
  ai: 'easy' | 'normal' | 'hard';
  /** Map position (percent) on the story map. */
  map: { x: number; y: number };
}

const fellowship = (extra: string[] = []) => [
  ...rep('shire_gardener', 2), 'sam', 'merry', 'pippin', ...rep('bill_pony', 2), ...rep('ithilien_ranger', 2),
  ...rep('elbereth', 2), ...rep('athelas', 2), ...rep('lembas', 2), ...rep('elven_cloak', 2), ...rep('erebor_guard', 2),
  ...rep('wall_archer', 2), ...extra,
];

export const CHAPTERS: Chapter[] = [
  // ─── 호빗 ─────────────────────────────────────────────
  {
    id: 'trolls', ai: 'easy', book: '호빗', num: 1, title: '트롤 숲의 밤', place: '외로운 땅의 숲', art: 'ch_trolls',
    goal: '새벽이 밝을 때까지 6턴을 버티거나 트롤을 쓰러뜨리세요.', map: { x: 42.50, y: 25.22 },
    intro: [
      { who: '해설', text: '비 내리는 밤, 소린 일행은 숲속 불빛을 따라갔다. 모닥불 곁에는 양고기를 굽는 세 트롤이 있었다.' },
      { who: '빌보', text: '좀도둑이라면… 저 주머니 하나쯤은 슬쩍할 수 있겠지?', portrait: 'hero_bilbo' },
      { who: '윌리엄', text: '이게 뭐야? 토끼치고는 너무 작고, 털 없는 꼬마로군! 구워 먹자!', portrait: 'hero_troll_william' },
      { who: '해설', text: '간달프가 돌아올 때까지, 트롤들이 서로 다투게 만들며 버텨야 한다. 해가 뜨면 트롤은 돌이 된다!' },
    ],
    outro: [
      { who: '간달프', text: '새벽이 너희를 모두 잡아갈 것이다. 그리고 돌이 되어라!', portrait: 'hero_gandalf' },
      { who: '해설', text: '첫 햇살이 비치자 트롤들은 그 자리에서 바위가 되었다. 그들의 동굴에서 일행은 요정의 칼, 스팅을 얻었다.' },
    ],
    setup: {
      heroes: ['bilbo', 'troll_william'],
      decks: [
        ['bilbo_card', ...rep('dwarf_token', 4), ...rep('erebor_guard', 3), ...rep('shire_gardener', 2), 'thorin',
          ...rep('iron_hills', 2), ...rep('lembas', 2), ...rep('elven_cloak', 2), ...rep('huorn', 2), ...rep('bill_pony', 2), 'gandalf_grey', ...rep('beacons', 2)],
        [...rep('stone_troll', 3), ...rep('troll_cook', 3), ...rep('warg', 6), ...rep('goblin', 6), ...rep('goblin_captain', 3)],
      ],
      startBoard: [['dwarf_token'], ['stone_troll']],
      heroHp: [25, 30],
    },
  },
  {
    id: 'goblins', ai: 'easy', book: '호빗', num: 2, title: '안개산맥 아래', place: '고블린 소굴', art: 'ch_goblins',
    goal: '고블린 대왕을 쓰러뜨리세요. 어둠 속에서 주운 반지가 손에 있습니다.', map: { x: 54.19, y: 20.78 },
    intro: [
      { who: '해설', text: '폭풍을 피해 동굴로 들어간 일행은 한밤중 고블린들에게 끌려갔다. 빌보는 어둠 속에서 홀로 길을 잃었다.' },
      { who: '골룸', text: '수수께끼를 내 봐, 내 보물. 지면… 우리가 먹는 거야, 골룸.', portrait: 'gollum' },
      { who: '해설', text: '빌보의 손에는 차가운 금반지가 쥐어져 있다. 반지를 끼면 모습이 사라지지만, 마음 깊은 곳 무언가가 속삭인다.' },
      { who: '고블린 대왕', text: '침입자들이다! 채찍을 가져와라! 철퇴를 가져와라!', portrait: 'hero_great_goblin' },
    ],
    outro: [
      { who: '해설', text: '간달프의 검 글람드링이 번쩍이자 고블린 대왕이 쓰러졌다. 일행은 산맥 동쪽 비탈로 도망쳤다.' },
      { who: '빌보', text: '(반지 이야기는… 아직 하지 않는 게 좋겠어.)', portrait: 'hero_bilbo' },
    ],
    setup: {
      heroes: ['bilbo', 'great_goblin'],
      decks: [
        ['bilbo_card', 'one_ring', ...rep('dwarf_token', 4), ...rep('erebor_guard', 3), 'thorin', 'gandalf_grey', ...rep('iron_hills', 2),
          ...rep('lembas', 2), ...rep('elven_cloak', 2), ...rep('eagle', 2), ...rep('huorn', 2), ...rep('beacons', 2), ...rep('shire_gardener', 2)],
        [...rep('goblin', 6), ...rep('goblin_captain', 5), ...rep('goblin_scribe', 4), ...rep('warg', 5), ...rep('muster', 2), ...rep('cave_troll', 2)],
      ],
      openingHand: [['one_ring'], []],
      heroHp: [25, 32],
    },
  },
  {
    id: 'smaug', ai: 'normal', book: '호빗', num: 3, title: '외로운 산의 용', place: '에레보르 · 호수마을', art: 'ch_smaug',
    goal: '황금의 용 스마우그를 쓰러뜨리세요. 바르드의 검은 화살을 찾아내십시오.', map: { x: 69.56, y: 11.50 },
    intro: [
      { who: '해설', text: '에레보르의 깊은 홀, 황금 더미 위에 붉은 용이 잠들어 있었다.' },
      { who: '스마우그', text: '도둑이여, 네 냄새가 나는구나. 네 숨결이 느껴진다. 이리 나와라!', portrait: 'hero_smaug' },
      { who: '빌보', text: '저는… 수수께끼를 내는 자, 거미줄을 자르는 자, 쏘는 파리입니다.', portrait: 'hero_bilbo' },
      { who: '해설', text: '분노한 용이 호수마을로 날아간다. 왼쪽 가슴, 비늘이 빠진 단 한 곳을 노려야 한다.' },
    ],
    outro: [
      { who: '바르드', text: '검은 화살이여! 이제 가거라, 그리고 명중하라!', portrait: 'bard' },
      { who: '해설', text: '화살은 용의 가슴에 깊이 박혔고, 스마우그는 비명과 함께 호수 위로 추락했다.' },
    ],
    setup: {
      heroes: ['bilbo', 'smaug'],
      decks: [
        ['bard', 'bard', 'bilbo_card', 'thorin', 'beorn', 'gwaihir', ...rep('dwarf_token', 3), ...rep('erebor_guard', 3), ...rep('iron_hills', 3),
          ...rep('eagle', 2), ...rep('lembas', 2), ...rep('galadhrim_archer', 3), ...rep('huorn', 2), ...rep('beacons', 2), ...rep('shire_gardener', 2)],
        [...rep('young_drake', 6), ...rep('warg', 6), ...rep('goblin_captain', 4), ...rep('stone_troll', 2), ...rep('flame_of_udun', 1), ...rep('smaug_hoard', 1), ...rep('goblin', 4)],
      ],
      startLocation: [null, 'smaug_hoard'],
      openingHand: [['bard'], []],
      heroHp: [30, 38],
    },
  },
  // ─── 반지의 제왕 ──────────────────────────────────────
  {
    id: 'weathertop', ai: 'normal', book: '반지의 제왕', num: 4, title: '바람마루', place: '아몬 술', art: 'ch_weathertop',
    goal: '7턴을 버티고 깊은골로 도망치세요. 타락이 가득 차지 않도록 조심하십시오.', map: { x: 37.31, y: 23.67 },
    intro: [
      { who: '해설', text: '무너진 망루 위에서 일행은 작은 불을 피웠다. 달빛 아래 다섯 개의 검은 그림자가 언덕을 오른다.' },
      { who: '아라곤', text: '불을 들어! 그들은 불을 두려워한다!', portrait: 'hero_aragorn' },
      { who: '나즈굴', text: '…반…지…', portrait: 'hero_nazgul_lord' },
      { who: '해설', text: '반지를 끼고 싶은 유혹이 견딜 수 없이 차오른다. 끼면 그들의 세계가 보이고, 그들도 당신을 본다.' },
    ],
    outro: [
      { who: '해설', text: '브루이넨 여울에서 강물이 일어났다. 거품 이는 흰 말들이 검은 기사들을 삼켰다.' },
      { who: '엘론드', text: '그대는 이제 깊은골에 있소, 프로도. 안전하오.', portrait: 'elrond' },
    ],
    setup: {
      heroes: ['frodo', 'nazgul_lord'],
      decks: [
        fellowship(['one_ring', 'faramir']),
        [...rep('ringwraith', 8), ...rep('nazgul', 3), ...rep('morgul_blade', 2), ...rep('warg', 5), ...rep('eye_of_sauron', 2), ...rep('mordor_orc', 4)],
      ],
      startBoard: [['ithilien_ranger'], ['ringwraith', 'ringwraith']],
      openingHand: [['one_ring'], []],
      heroHp: [26, 30],
    },
  },
  {
    id: 'moria', ai: 'normal', book: '반지의 제왕', num: 5, title: '크하잣둠의 다리', place: '모리아', art: 'ch_moria',
    goal: '6턴을 버티거나 두린의 재앙을 쓰러뜨리세요.', map: { x: 49.19, y: 43.00 },
    intro: [
      { who: '해설', text: '마자르불의 방, 북소리가 깊은 곳에서 울린다. 둠, 둠, 둠.' },
      { who: '김리', text: '발린… 여기서 최후를 맞았구나.', portrait: 'gimli' },
      { who: '레골라스', text: '아이, 아이! 발로그다! 모르고스의 발로그가 왔다!', portrait: 'legolas' },
      { who: '간달프', text: '달아나라, 이 바보들아! 다리를 건너라!', portrait: 'hero_gandalf' },
    ],
    outro: [
      { who: '간달프', text: '너는… 지나갈 수 없다!', portrait: 'hero_gandalf' },
      { who: '해설', text: '다리가 무너졌다. 불의 채찍이 간달프의 무릎을 감았고, 그는 어둠 속으로 떨어졌다. 원정대는 눈물 속에 로리엔으로 향했다.' },
    ],
    setup: {
      heroes: ['gandalf', 'balrog'],
      decks: [
        ['legolas', 'gimli', 'boromir', 'sam', 'merry', 'pippin', 'frodo_card', ...rep('erebor_guard', 3), ...rep('galadhrim_archer', 3),
          ...rep('elbereth', 2), ...rep('lembas', 2), ...rep('shield_wall', 2), ...rep('athelas', 2), ...rep('tower_guard', 2), ...rep('iron_hills', 2), ...rep('beacons', 2)],
        [...rep('moria_orc', 8), ...rep('goblin_captain', 4), ...rep('cave_troll', 2), ...rep('flame_of_udun', 1), ...rep('warg', 4), ...rep('muster', 2)],
      ],
      startBoard: [['erebor_guard'], ['moria_orc', 'moria_orc']],
      heroHp: [30, 45],
    },
  },
  {
    id: 'helm', ai: 'normal', book: '반지의 제왕', num: 6, title: '헬름 협곡', place: '나팔산성', art: 'ch_helm',
    goal: '해 뜰 녘 간달프가 올 때까지 9턴을 버티세요.', map: { x: 46.69, y: 68.11 },
    intro: [
      { who: '해설', text: '수만의 우루크하이가 협곡을 메웠다. 빗속에 횃불이 끝없이 이어졌다.' },
      { who: '세오덴', text: '이것이 사루만의 전부인가? 좋다. 나팔산성은 버틸 것이다.', portrait: 'hero_theoden' },
      { who: '사루만', text: '로한의 왕이여, 그대의 성벽은 나의 불 앞에서 무너지리라.', portrait: 'hero_saruman' },
      { who: '김리', text: '지금 몇 마리지, 레골라스? 난 열일곱이다!', portrait: 'gimli' },
    ],
    outro: [
      { who: '간달프', text: '닷새째 아침, 동쪽을 보라고 했지.', portrait: 'white_gandalf' },
      { who: '해설', text: '언덕 위 백색 기사가 해를 등지고 나타났다. 그리고 하룻밤 새 생겨난 숲이 달아나는 오크들을 삼켰다.' },
    ],
    setup: {
      heroes: ['theoden', 'saruman'],
      decks: [
        ['gimli', 'legolas', 'eomer', ...rep('gondor_soldier', 3), ...rep('tower_guard', 3), ...rep('wall_archer', 3), ...rep('rohan_rider', 3),
          ...rep('shield_wall', 2), ...rep('athelas', 2), ...rep('beacons', 2), 'helms_deep', ...rep('huorn', 2), 'rohirrim_charge', ...rep('erebor_guard', 2)],
        [...rep('uruk_warrior', 5), ...rep('uruk_crossbow', 4), ...rep('berserker', 3), ...rep('warg_rider', 3), ...rep('dunlending', 3),
          ...rep('blasting_fire', 2), 'ugluk', ...rep('breeding_pits', 2), ...rep('furnace_fire', 2), 'isengard_pits', ...rep('siege_ballista', 2)],
      ],
      startLocation: ['helms_deep', null],
      startBoard: [['gondor_soldier'], []],
      heroHp: [30, 35],
    },
  },
  {
    id: 'pelennor', ai: 'hard', book: '반지의 제왕', num: 7, title: '펠렌노르 평원', place: '미나스 티리스 성문 앞', art: 'ch_pelennor',
    goal: '앙마르의 마술사왕을 쓰러뜨리세요.', map: { x: 67.31, y: 80.00 },
    intro: [
      { who: '해설', text: '성문이 그론드에 부서졌다. 그때 멀리서 로한의 뿔나팔 소리가 들려왔다.' },
      { who: '마술사왕', text: '어리석은 자여, 살아 있는 인간은 나를 막을 수 없다.', portrait: 'hero_witchking' },
      { who: '에오윈', text: '나는 살아 있는 사내가 아니다! 너는 한 여인을 보고 있다.', portrait: 'eowyn' },
      { who: '아라곤', text: '검은 함대에서 내려라, 사자(死者)들이여! 맹세를 이행하라!', portrait: 'hero_aragorn' },
    ],
    outro: [
      { who: '해설', text: '고분구릉의 칼이 악령의 무릎을 찔렀고, 에오윈의 검이 왕관 아래 텅 빈 곳을 꿰뚫었다. 비명이 바람에 흩어졌다.' },
      { who: '아라곤', text: '이제 검은 문으로 가자. 프로도에게 시간을 벌어 주어야 한다.', portrait: 'hero_aragorn' },
    ],
    setup: {
      heroes: ['aragorn', 'witchking'],
      decks: [
        ['eowyn', 'merry', 'theoden_card', 'eomer', 'army_of_dead', 'boromir', 'faramir', 'gimli', 'legolas', ...rep('rohan_rider', 3), ...rep('tower_guard', 2),
          ...rep('swan_knight', 2), ...rep('gondor_soldier', 2), ...rep('wall_archer', 2), ...rep('athelas', 2), ...rep('beacons', 2), 'rohirrim_charge', 'minas_tirith', ...rep('shield_wall', 2)],
        [...rep('mordor_orc', 3), ...rep('morannon_guard', 2), ...rep('gorbag', 2), ...rep('haradrim_archer', 3), ...rep('easterling', 3), 'shagrat',
          ...rep('nazgul', 2), ...rep('olog_hai', 2), ...rep('mumak', 2), 'gothmog', ...rep('morgul_blade', 2), ...rep('muster', 2), 'grond', 'barad_dur', 'minas_morgul'],
      ],
      heroHp: [30, 35],
    },
  },
  {
    id: 'blackgate', ai: 'hard', book: '반지의 제왕', num: 8, title: '검은 문', place: '모란논', art: 'ch_blackgate',
    goal: '프로도가 운명의 산에 오를 때까지 10턴을 버티세요. 사우론의 입을 쓰러뜨려도 승리합니다.', map: { x: 70.81, y: 68.44 },
    intro: [
      { who: '해설', text: '서쪽의 마지막 군대가 모란논 앞에 섰다. 승리를 바라서가 아니라, 사우론의 눈을 돌리기 위해서.' },
      { who: '사우론의 입', text: '이 하찮은 무리의 우두머리는 누구냐? 내 주인께서 너희에게 줄 것이 있다.', portrait: 'hero_mouth' },
      { who: '아라곤', text: '서쪽의 사람들이여! 굳건히 서라! 프로도를 위하여!', portrait: 'hero_aragorn' },
    ],
    outro: [
      { who: '해설', text: '땅이 흔들렸다. 바랏두르의 탑이 무너지고, 운명의 산이 불을 뿜었다. 반지는 파괴되었다.' },
      { who: '샘', text: '이제 끝났어요, 프로도 나리. 모든 게 끝났어요.', portrait: 'sam' },
      { who: '해설', text: '그리고 독수리들이 왔다. 가운데땅의 제3시대가 저물고 있었다.' },
    ],
    setup: {
      heroes: ['aragorn', 'mouth'],
      decks: [
        ['gandalf_grey', 'gimli', 'legolas', 'eomer', 'merry', 'pippin', 'gwaihir', ...rep('eagle', 3), ...rep('tower_guard', 3), ...rep('swan_knight', 2), ...rep('gondor_soldier', 3),
          ...rep('rohan_rider', 2), ...rep('athelas', 2), ...rep('shield_wall', 2), ...rep('beacons', 2), 'rohirrim_charge', 'minas_tirith'],
        [...rep('mordor_orc', 4), ...rep('morannon_guard', 3), ...rep('gorbag', 2), ...rep('easterling', 3), ...rep('nazgul', 3), ...rep('olog_hai', 3),
          'mumak', 'shelob', 'gothmog', ...rep('eye_of_sauron', 2), ...rep('muster', 2), ...rep('morgul_blade', 2), 'orodruin', 'barad_dur'],
      ],
      startBoard: [['tower_guard'], ['morannon_guard', 'morannon_guard']],
      heroHp: [30, 35],
    },
  },
];

// ─── scripted rules ────────────────────────────────────────
STORY_RULES.trolls = {
  surviveTurns: 6, surviveText: '새벽까지', surviveWinText: '해가 떴다! 트롤들이 돌로 변한다!',
  onTurnStart: (s, ev) => {
    if (s.active === 0) {
      const left = 6 - s.turnsTaken[0] + 1;
      if (left > 0 && left <= 6) ev.push({ t: 'banner', text: left === 1 ? '동이 트기 직전…' : `새벽까지 ${left}턴`, sub: '간달프가 돌아오고 있다' });
    }
  },
};
STORY_RULES.goblins = {
  onTurnStart: (s, ev) => {
    if (s.active === 1 && s.turnsTaken[1] % 3 === 0) {
      summon(s, 1, 'goblin'); summon(s, 1, 'goblin');
      ev.push({ t: 'banner', text: '고블린들이 몰려온다!', sub: '어둠 속에서 더 많은 고블린이 나타났다' });
    }
  },
};
STORY_RULES.smaug = {
  onTurnStart: (s, ev) => {
    if (s.active === 1 && s.turnsTaken[1] === 5) ev.push({ t: 'banner', text: '스마우그가 호수마을로 날아오른다', sub: '불길이 하늘을 덮는다' });
  },
};
STORY_RULES.weathertop = {
  surviveTurns: 7, surviveText: '깊은골까지', surviveWinText: '브루이넨 여울을 건넜다!',
  onTurnStart: (s, ev) => {
    if (s.active === 1) {
      addCorruption(s, 0, 1);
      if (s.turnsTaken[1] === 1) ev.push({ t: 'banner', text: '반지가 그들을 부른다', sub: '매 턴 타락 +1' });
    } else {
      const left = 7 - s.turnsTaken[0] + 1;
      if (left > 0) ev.push({ t: 'banner', text: `깊은골까지 ${left}턴` });
    }
  },
};
STORY_RULES.moria = {
  surviveTurns: 6, surviveText: '다리까지', surviveWinText: '원정대가 다리를 건넜다!',
  onTurnStart: (s, ev) => {
    if (s.active === 1 && s.turnsTaken[1] % 3 === 0) { summon(s, 1, 'moria_orc'); ev.push({ t: 'banner', text: '둠… 둠… 둠…', sub: '깊은 곳에서 북소리가 울린다' }); }
    if (s.active === 0) { const left = 6 - s.turnsTaken[0] + 1; if (left > 0) ev.push({ t: 'banner', text: `크하잣둠의 다리까지 ${left}턴` }); }
  },
};
STORY_RULES.helm = {
  surviveTurns: 9, surviveText: '새벽까지', surviveWinText: '동쪽에 백색 기사가 나타났다!',
  onTurnStart: (s, ev) => {
    if (s.active === 0) { const left = 9 - s.turnsTaken[0] + 1; if (left > 0) ev.push({ t: 'banner', text: `닷새째 새벽까지 ${left}턴` }); }
    if (s.active === 1 && s.turnsTaken[1] === 4) ev.push({ t: 'banner', text: '성벽이 폭파되었다!', sub: '배수로가 무너진다' });
  },
};
STORY_RULES.pelennor = {
  onTurnStart: (s, ev) => {
    if (s.active === 0 && s.turnsTaken[0] === 4) {
      summon(s, 0, 'rohan_rider_token'); summon(s, 0, 'rohan_rider_token');
      ev.push({ t: 'banner', text: '로한이 왔다!', sub: '육천의 창이 펠렌노르로 쏟아진다' });
    }
  },
};
STORY_RULES.blackgate = {
  surviveTurns: 10, surviveText: '반지 파괴까지', surviveWinText: '반지가 파괴되었다!',
  onTurnStart: (s, ev) => {
    if (s.active === 1) summon(s, 1, 'orc_grunt');
    if (s.active === 0) {
      const t = s.turnsTaken[0];
      if (t <= 10) ev.push({ t: 'banner', text: `프로도가 운명의 산을 오른다 (${t}/10)` });
      if (t === 6) { summon(s, 0, 'eagle'); summon(s, 0, 'eagle'); ev.push({ t: 'banner', text: '독수리들이 온다!' }); }
    }
  },
};

export const chapterById = (id: string) => CHAPTERS.find((c) => c.id === id)!;
