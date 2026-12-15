// Prebuilt faction decks (30 cards each)
const rep = (id: string, n: number) => Array(n).fill(id) as string[];

export interface DeckDef {
  id: string;
  name: string;
  hero: string;
  faction: 'gondor' | 'elves' | 'mordor' | 'isengard';
  blurb: string;
  style: string;
  cards: string[];
}

export const DECKS: DeckDef[] = [
  {
    id: 'gondor', name: '서쪽의 용사들', hero: 'aragorn', faction: 'gondor',
    blurb: '곤도르의 방패벽과 로한의 기병대. 버티다가 한 번에 쓸어버립니다.',
    style: '방패벽 · 치유 · 돌격',
    cards: [
      ...rep('gondor_soldier', 2), ...rep('wall_archer', 2), ...rep('ithilien_ranger', 2), ...rep('rohan_rider', 2),
      ...rep('tower_guard', 2), ...rep('swan_knight', 2), 'eomer', 'faramir', 'boromir', 'eowyn', 'theoden_card',
      ...rep('beacons', 2), ...rep('shield_wall', 2), ...rep('athelas', 2), 'rohirrim_charge', 'army_of_dead',
      'helms_deep', 'minas_tirith', 'gimli', ...rep('eagle', 2),
    ],
  },
  {
    id: 'elves', name: '첫째 자손', hero: 'galadriel', faction: 'elves',
    blurb: '가호와 별빛 주문. 정교하게 판을 다스리며 후반을 지배합니다.',
    style: '가호 · 주문 · 원거리',
    cards: [
      ...rep('lorien_sentry', 2), ...rep('galadhrim_archer', 2), ...rep('mirkwood_scout', 2), ...rep('rivendell_loremaster', 2),
      ...rep('haldir', 2), 'legolas', 'arwen', 'glorfindel', 'elrond', ...rep('elbereth', 2), 'bruinen_flood',
      ...rep('mirror', 2), ...rep('lembas', 2), ...rep('elven_cloak', 2), 'grey_havens', 'lothlorien', 'rivendell',
      ...rep('huorn', 2), 'gandalf_grey', 'bombadil',
    ],
  },
  {
    id: 'mordor', name: '암흑의 군세', hero: 'witchking', faction: 'mordor',
    blurb: '끝없는 오크의 물결과 모르굴의 독. 상대를 타락으로 무너뜨립니다.',
    style: '물량 · 독 · 타락',
    cards: [
      ...rep('mordor_orc', 2), ...rep('morannon_guard', 2), ...rep('gorbag', 2), ...rep('haradrim_archer', 2),
      ...rep('easterling', 2), 'shagrat', ...rep('nazgul', 2), ...rep('olog_hai', 2), 'mumak', 'gothmog', 'shelob',
      'mouth_card', ...rep('eye_of_sauron', 2), ...rep('morgul_blade', 2), ...rep('muster', 2), 'grond', 'orodruin',
      'barad_dur', 'minas_morgul', 'gollum',
    ],
  },
  {
    id: 'isengard', name: '하얀 손', hero: 'saruman', faction: 'isengard',
    blurb: '강철과 불, 지치지 않는 우루크하이. 두꺼운 갑주로 버티며 밀어붙입니다.',
    style: '방어도 · 우루크하이 · 공성',
    cards: [
      ...rep('crebain', 2), ...rep('warg_rider', 2), ...rep('dunlending', 2), ...rep('isengard_smith', 2),
      ...rep('uruk_warrior', 2), ...rep('uruk_crossbow', 2), 'grima', 'ugluk', ...rep('siege_ballista', 2),
      ...rep('berserker', 2), 'saruman_voice', ...rep('blasting_fire', 2), ...rep('forge_armor', 2), 'breeding_pits',
      ...rep('furnace_fire', 2), 'orthanc', 'isengard_pits', 'bill_pony', 'pippin',
    ],
  },
];

export const deckById = (id: string) => DECKS.find((d) => d.id === id)!;
export { rep };
