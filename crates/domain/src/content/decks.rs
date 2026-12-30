//! 진영마다 하나씩 준비된 덱.

use crate::card::Faction;
use crate::deck::DeckDef;

pub static DECKS: &[DeckDef] = &[
    DeckDef {
        id: "gondor", name: "서쪽의 용사들", faction: Faction::Gondor, heroes: ["aragorn", "theoden"],
        blurb: "곤도르의 방패벽과 로한의 기병대. 버티다가 한 번에 쓸어버립니다.",
        style: "방패벽 · 치유 · 돌격",
        list: &[
            ("gondor_soldier", 2), ("wall_archer", 2), ("ithilien_ranger", 2), ("rohan_rider", 2), ("tower_guard", 2),
            ("swan_knight", 1), ("citadel_banner", 1), ("eomer", 1), ("faramir", 1), ("boromir", 1), ("eowyn", 1),
            ("theoden_card", 1), ("beacons", 2), ("shield_wall", 2), ("athelas", 2), ("rohirrim_charge", 1),
            ("army_of_dead", 1), ("helms_deep", 1), ("minas_tirith", 1), ("gimli", 1), ("eagle", 1),
            ("eored_captain", 1),
        ],
    },
    DeckDef {
        id: "elves", name: "첫째 자손", faction: Faction::Elves, heroes: ["galadriel", "elrond_hero"],
        blurb: "가호와 별빛 주문. 정교하게 판을 다스리며 후반을 지배합니다.",
        style: "가호 · 주문 · 원거리",
        list: &[
            ("lorien_sentry", 2), ("galadhrim_archer", 2), ("mirkwood_scout", 1), ("galadhrim_line", 1),
            ("rivendell_loremaster", 2), ("haldir", 2), ("legolas", 1), ("arwen", 1), ("glorfindel", 1), ("elrond", 1),
            ("elbereth", 2), ("bruinen_flood", 1), ("mirror", 2), ("lembas", 2), ("elven_cloak", 2),
            ("grey_havens", 1), ("lothlorien", 1), ("rivendell", 1), ("huorn", 1), ("elrond_twins", 1),
            ("gandalf_grey", 1), ("bombadil", 1),
        ],
    },
    DeckDef {
        id: "mordor", name: "암흑의 군세", faction: Faction::Mordor, heroes: ["witchking", "mouth"],
        blurb: "끝없는 오크의 물결과 모르굴의 독. 상대를 타락으로 무너뜨립니다.",
        style: "물량 · 독 · 타락",
        list: &[
            ("mordor_orc", 2), ("morannon_guard", 2), ("gorbag", 2), ("haradrim_archer", 1), ("ungol_watcher", 1),
            ("easterling", 1), ("slave_driver", 1), ("shagrat", 1), ("nazgul", 2), ("olog_hai", 2), ("mumak", 1),
            ("gothmog", 1), ("shelob", 1), ("mouth_card", 1), ("eye_of_sauron", 2), ("morgul_blade", 2), ("muster", 2),
            ("grond", 1), ("orodruin", 1), ("barad_dur", 1), ("minas_morgul", 1), ("gollum", 1),
        ],
    },
    DeckDef {
        id: "isengard", name: "하얀 손", faction: Faction::Isengard, heroes: ["saruman", "ugluk_hero"],
        blurb: "강철과 불, 지치지 않는 우루크하이. 두꺼운 갑주로 버티며 밀어붙입니다.",
        style: "방어도 · 우루크하이 · 공성",
        list: &[
            ("crebain", 1), ("border_ranger", 1), ("warg_rider", 2), ("dunlending", 1), ("uruk_phalanx", 1),
            ("isengard_smith", 2), ("uruk_warrior", 2), ("uruk_crossbow", 2), ("grima", 1), ("ugluk", 1),
            ("siege_ballista", 2), ("berserker", 2), ("saruman_voice", 1), ("blasting_fire", 2), ("forge_armor", 2),
            ("breeding_pits", 1), ("furnace_fire", 2), ("orthanc", 1), ("isengard_pits", 1), ("bill_pony", 1),
            ("pippin", 1),
        ],
    },
    DeckDef {
        id: "dwarves", name: "산 아래 왕국", faction: Faction::Dwarves, heroes: ["dain", "thorin_hero"],
        blurb: "두꺼운 방패벽과 맞을수록 강해지는 도끼. 깊이 파고들어 가장 귀한 카드를 캐냅니다.",
        style: "방패벽 · 분노 · 발굴",
        list: &[
            ("dwarf_miner", 2), ("erebor_shield", 2), ("iron_axe", 2), ("blue_smith", 1), ("shield_brothers", 1),
            ("durin_veteran", 2), ("balin", 1), ("dwalin", 2), ("fili", 2), ("dain_card", 1), ("boar_rider", 2),
            ("roac", 1), ("khazad_drummer", 1), ("arkenstone", 1), ("mithril", 2), ("dwarf_song", 2), ("axe_throw", 2),
            ("erebor_hall", 1), ("deep_mines", 1), ("gimli", 1),
        ],
    },
    DeckDef {
        id: "shire", name: "샤이어의 사람들", faction: Faction::Shire, heroes: ["sam_hero", "bilbo"],
        blurb: "작지만 끈질긴 호빗들. 여럿이 모여 서로를 돌보고, 반지의 유혹도 잘 견딥니다.",
        style: "물량 · 치유 · 호빗 시너지",
        list: &[
            ("hedge_warden", 2), ("bywater_archer", 2), ("lobelia", 2), ("hamfast", 1), ("hobbit_hedge", 1),
            ("rosie", 1), ("party_host", 1), ("maggot", 2), ("old_took", 1), ("bullroarer", 1), ("fatty_bolger", 2),
            ("second_breakfast", 2), ("pipeweed", 2), ("hobbit_hole", 1), ("bywater_battle", 2), ("scouring", 1),
            ("green_dragon", 1), ("brandy_hall", 1), ("merry", 1), ("pippin", 1), ("sam", 1), ("shire_gardener", 1),
        ],
    },
];
