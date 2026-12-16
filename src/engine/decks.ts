// Prebuilt faction decks (30 cards each)
const rep = (id: string, n: number) => Array(n).fill(id) as string[];

export interface DeckDef {
  id: string;
  name: string;
  hero: string;
  /** Heroes the player may choose for this faction (first = default). */
  heroes: string[];
  faction: 'gondor' | 'elves' | 'mordor' | 'isengard' | 'dwarves' | 'shire';
  blurb: string;
  style: string;
  cards: string[];
}

export const DECKS: DeckDef[] = [
  {
    id: 'gondor', name: '서쪽의 용사들', hero: 'aragorn', heroes: ['aragorn', 'theoden'], faction: 'gondor',
    blurb: '곤도르의 방패벽과 로한의 기병대. 버티다가 한 번에 쓸어버립니다.',
    style: '방패벽 · 치유 · 돌격',
    cards: [
      ...rep('gondor_soldier', 2), ...rep('wall_archer', 2), ...rep('ithilien_ranger', 2), ...rep('rohan_rider', 2),
      ...rep('tower_guard', 2), 'swan_knight', 'citadel_banner', 'eomer', 'faramir', 'boromir', 'eowyn', 'theoden_card',
      ...rep('beacons', 2), ...rep('shield_wall', 2), ...rep('athelas', 2), 'rohirrim_charge', 'army_of_dead',
      'helms_deep', 'minas_tirith', 'gimli', 'eagle', 'eored_captain',
    ],
  },
  {
    id: 'elves', name: '첫째 자손', hero: 'galadriel', heroes: ['galadriel', 'elrond_hero'], faction: 'elves',
    blurb: '가호와 별빛 주문. 정교하게 판을 다스리며 후반을 지배합니다.',
    style: '가호 · 주문 · 원거리',
    cards: [
      ...rep('lorien_sentry', 2), ...rep('galadhrim_archer', 2), 'mirkwood_scout', 'galadhrim_line', ...rep('rivendell_loremaster', 2),
      ...rep('haldir', 2), 'legolas', 'arwen', 'glorfindel', 'elrond', ...rep('elbereth', 2), 'bruinen_flood',
      ...rep('mirror', 2), ...rep('lembas', 2), ...rep('elven_cloak', 2), 'grey_havens', 'lothlorien', 'rivendell',
      'huorn', 'elrond_twins', 'gandalf_grey', 'bombadil',
    ],
  },
  {
    id: 'mordor', name: '암흑의 군세', hero: 'witchking', heroes: ['witchking', 'mouth'], faction: 'mordor',
    blurb: '끝없는 오크의 물결과 모르굴의 독. 상대를 타락으로 무너뜨립니다.',
    style: '물량 · 독 · 타락',
    cards: [
      ...rep('mordor_orc', 2), ...rep('morannon_guard', 2), ...rep('gorbag', 2), 'haradrim_archer', 'ungol_watcher',
      'easterling', 'slave_driver', 'shagrat', ...rep('nazgul', 2), ...rep('olog_hai', 2), 'mumak', 'gothmog', 'shelob',
      'mouth_card', ...rep('eye_of_sauron', 2), ...rep('morgul_blade', 2), ...rep('muster', 2), 'grond', 'orodruin',
      'barad_dur', 'minas_morgul', 'gollum',
    ],
  },
  {
    id: 'isengard', name: '하얀 손', hero: 'saruman', heroes: ['saruman', 'ugluk_hero'], faction: 'isengard',
    blurb: '강철과 불, 지치지 않는 우루크하이. 두꺼운 갑주로 버티며 밀어붙입니다.',
    style: '방어도 · 우루크하이 · 공성',
    cards: [
      'crebain', 'border_ranger', ...rep('warg_rider', 2), 'dunlending', 'uruk_phalanx', ...rep('isengard_smith', 2),
      ...rep('uruk_warrior', 2), ...rep('uruk_crossbow', 2), 'grima', 'ugluk', ...rep('siege_ballista', 2),
      ...rep('berserker', 2), 'saruman_voice', ...rep('blasting_fire', 2), ...rep('forge_armor', 2), 'breeding_pits',
      ...rep('furnace_fire', 2), 'orthanc', 'isengard_pits', 'bill_pony', 'pippin',
    ],
  },
  {
    id: 'dwarves', name: '산 아래 왕국', hero: 'dain', heroes: ['dain', 'thorin_hero'], faction: 'dwarves',
    blurb: '두꺼운 방패벽과 맞을수록 강해지는 도끼. 깊이 파고들어 가장 귀한 카드를 캐냅니다.',
    style: '방패벽 · 분노 · 발굴',
    cards: [
      ...rep('dwarf_miner', 2), ...rep('erebor_shield', 2), ...rep('iron_axe', 2), 'blue_smith', 'shield_brothers', ...rep('durin_veteran', 2),
      'balin', ...rep('dwalin', 2), ...rep('fili', 2), 'dain_card', ...rep('boar_rider', 2), 'roac', 'khazad_drummer', 'arkenstone',
      ...rep('mithril', 2), ...rep('dwarf_song', 2), ...rep('axe_throw', 2), 'erebor_hall', 'deep_mines', 'gimli',
    ],
  },
  {
    id: 'shire', name: '샤이어의 사람들', hero: 'sam_hero', heroes: ['sam_hero', 'bilbo'], faction: 'shire',
    blurb: '작지만 끈질긴 호빗들. 여럿이 모여 서로를 돌보고, 반지의 유혹도 잘 견딥니다.',
    style: '물량 · 치유 · 호빗 시너지',
    cards: [
      ...rep('hedge_warden', 2), ...rep('bywater_archer', 2), ...rep('lobelia', 2), 'hamfast', 'hobbit_hedge', 'rosie', 'party_host',
      ...rep('maggot', 2), 'old_took', 'bullroarer', ...rep('fatty_bolger', 2), ...rep('second_breakfast', 2), ...rep('pipeweed', 2),
      'hobbit_hole', ...rep('bywater_battle', 2), 'scouring', 'green_dragon', 'brandy_hall', 'merry', 'pippin', 'sam', 'shire_gardener',
    ],
  },
];

export const deckById = (id: string) => DECKS.find((d) => d.id === id)!;
export { rep };
