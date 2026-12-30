//! 장마다의 대사, 덱, 전장 준비.

use super::{Battle, Book, Chapter, Line};
use crate::ai::Difficulty;

pub static CHAPTERS: &[Chapter] = &[
    Chapter {
        id: "trolls", book: Book::Hobbit, title: "트롤 숲의 밤", place: "외로운 땅의 숲", art: "ch_trolls",
        goal: "새벽이 밝을 때까지 6턴을 버티거나 트롤을 쓰러뜨리세요.",
        map: (42.50, 25.22), level: Difficulty::Easy,
        intro: &[
            Line { who: "해설", text: "비 내리는 밤, 소린 일행은 숲속 불빛을 따라갔다. 모닥불 곁에는 양고기를 굽는 세 트롤이 있었다.", portrait: "" },
            Line { who: "빌보", text: "좀도둑이라면… 저 주머니 하나쯤은 슬쩍할 수 있겠지?", portrait: "hero_bilbo" },
            Line { who: "윌리엄", text: "이게 뭐야? 토끼치고는 너무 작고, 털 없는 꼬마로군! 구워 먹자!", portrait: "hero_troll_william" },
            Line { who: "해설", text: "간달프가 돌아올 때까지, 트롤들이 서로 다투게 만들며 버텨야 한다. 해가 뜨면 트롤은 돌이 된다!", portrait: "" },
        ],
        outro: &[
            Line { who: "간달프", text: "새벽이 너희를 모두 잡아갈 것이다. 그리고 돌이 되어라!", portrait: "hero_gandalf" },
            Line { who: "해설", text: "첫 햇살이 비치자 트롤들은 그 자리에서 바위가 되었다. 그들의 동굴에서 일행은 요정의 칼, 스팅을 얻었다.", portrait: "" },
        ],
        battle: Battle {
            heroes: ["bilbo", "troll_william"], hp: [25, 30],
            decks: [
                &[
                    ("bilbo_card", 1), ("dwarf_token", 4), ("erebor_guard", 3), ("shire_gardener", 2), ("thorin", 1),
                    ("iron_hills", 2), ("lembas", 2), ("elven_cloak", 2), ("huorn", 2), ("bill_pony", 2), ("gandalf_grey", 1),
                    ("beacons", 2),
                ],
                &[("stone_troll", 2), ("troll_cook", 3), ("warg", 5), ("goblin", 8), ("goblin_captain", 3)],
            ],
            board: [&[("dwarf_token", 1)], &[("stone_troll", 1)]],
            location: [None, None],
            opening_hand: &[],
        },
    },
    Chapter {
        id: "goblins", book: Book::Hobbit, title: "안개산맥 아래", place: "고블린 소굴", art: "ch_goblins",
        goal: "고블린 대왕을 쓰러뜨리세요. 어둠 속에서 주운 반지가 손에 있습니다.",
        map: (54.19, 20.78), level: Difficulty::Easy,
        intro: &[
            Line { who: "해설", text: "폭풍을 피해 동굴로 들어간 일행은 한밤중 고블린들에게 끌려갔다. 빌보는 어둠 속에서 홀로 길을 잃었다.", portrait: "" },
            Line { who: "골룸", text: "수수께끼를 내 봐, 내 보물. 지면… 우리가 먹는 거야, 골룸.", portrait: "gollum" },
            Line { who: "해설", text: "빌보의 손에는 차가운 금반지가 쥐어져 있다. 반지를 끼면 모습이 사라지지만, 마음 깊은 곳 무언가가 속삭인다.", portrait: "" },
            Line { who: "고블린 대왕", text: "침입자들이다! 채찍을 가져와라! 철퇴를 가져와라!", portrait: "hero_great_goblin" },
        ],
        outro: &[
            Line { who: "해설", text: "간달프의 검 글람드링이 번쩍이자 고블린 대왕이 쓰러졌다. 일행은 산맥 동쪽 비탈로 도망쳤다.", portrait: "" },
            Line { who: "빌보", text: "(반지 이야기는… 아직 하지 않는 게 좋겠어.)", portrait: "hero_bilbo" },
        ],
        battle: Battle {
            heroes: ["bilbo", "great_goblin"], hp: [25, 32],
            decks: [
                &[
                    ("bilbo_card", 1), ("one_ring", 1), ("dwarf_token", 4), ("erebor_guard", 3), ("thorin", 1),
                    ("gandalf_grey", 1), ("iron_hills", 2), ("lembas", 2), ("elven_cloak", 2), ("eagle", 2), ("huorn", 2),
                    ("beacons", 2), ("shire_gardener", 2),
                ],
                &[
                    ("goblin", 6), ("goblin_captain", 5), ("goblin_scribe", 4), ("warg", 5), ("muster", 2), ("cave_troll", 2),
                ],
            ],
            board: [&[], &[]],
            location: [None, None],
            opening_hand: &[("one_ring", 1)],
        },
    },
    Chapter {
        id: "spiders", book: Book::Hobbit, title: "어둠숲의 거미", place: "어둠숲 깊은 곳", art: "ch_spiders",
        goal: "거미 여왕을 쓰러뜨리세요. 적의 턴마다 새끼 거미가 기어 나옵니다.",
        map: (63.13, 28.89), level: Difficulty::Easy,
        intro: &[
            Line { who: "해설", text: "요정의 길을 벗어난 일행은 굶주림 끝에 잠들었고, 깨어 보니 모두 거미줄에 칭칭 감겨 있었다.", portrait: "" },
            Line { who: "빌보", text: "스팅… 그래, 이 칼의 이름은 이제부터 스팅이야.", portrait: "hero_bilbo" },
            Line { who: "거미 여왕", text: "맛있는 난쟁이들… 하나도 남김없이 먹어 주마.", portrait: "mirkwood_spider" },
        ],
        outro: &[
            Line { who: "해설", text: "빌보는 반지를 끼고 거미들을 이리저리 유인하며 친구들을 풀어 주었다. 처음으로 난쟁이들이 그를 우러러보았다.", portrait: "" },
        ],
        battle: Battle {
            heroes: ["bilbo", "spider_queen"], hp: [25, 28],
            decks: [
                &[
                    ("bilbo_card", 1), ("thorin", 1), ("dwarf_token", 3), ("erebor_guard", 3), ("iron_hills", 2),
                    ("axe_throw", 3), ("lembas", 2), ("elven_cloak", 2), ("dwarf_miner", 2), ("fili", 2), ("mithril", 2),
                    ("shire_gardener", 2), ("balin", 1),
                ],
                &[("mirkwood_spider", 8), ("spiderling", 6), ("spider_web", 3), ("warg", 3), ("goblin", 4)],
            ],
            board: [&[("dwarf_token", 1)], &[("mirkwood_spider", 1)]],
            location: [None, None],
            opening_hand: &[],
        },
    },
    Chapter {
        id: "smaug", book: Book::Hobbit, title: "외로운 산의 용", place: "에레보르 · 호수마을", art: "ch_smaug",
        goal: "황금의 용 스마우그를 쓰러뜨리세요. 바르드의 검은 화살을 찾아내십시오.",
        map: (69.06, 10.89), level: Difficulty::Normal,
        intro: &[
            Line { who: "해설", text: "에레보르의 깊은 홀, 황금 더미 위에 붉은 용이 잠들어 있었다.", portrait: "" },
            Line { who: "스마우그", text: "도둑이여, 네 냄새가 나는구나. 네 숨결이 느껴진다. 이리 나와라!", portrait: "hero_smaug" },
            Line { who: "빌보", text: "저는… 수수께끼를 내는 자, 거미줄을 자르는 자, 쏘는 파리입니다.", portrait: "hero_bilbo" },
            Line { who: "해설", text: "분노한 용이 호수마을로 날아간다. 왼쪽 가슴, 비늘이 빠진 단 한 곳을 노려야 한다.", portrait: "" },
        ],
        outro: &[
            Line { who: "바르드", text: "검은 화살이여! 이제 가거라, 그리고 명중하라!", portrait: "bard" },
            Line { who: "해설", text: "화살은 용의 가슴에 깊이 박혔고, 스마우그는 비명과 함께 호수 위로 추락했다.", portrait: "" },
        ],
        battle: Battle {
            heroes: ["bilbo", "smaug"], hp: [30, 38],
            decks: [
                &[
                    ("bard", 2), ("bilbo_card", 1), ("thorin", 1), ("beorn", 1), ("gwaihir", 1), ("dwarf_token", 3),
                    ("erebor_guard", 3), ("iron_hills", 3), ("eagle", 2), ("lembas", 2), ("galadhrim_archer", 3), ("huorn", 2),
                    ("beacons", 2), ("shire_gardener", 2),
                ],
                &[
                    ("young_drake", 6), ("warg", 6), ("goblin_captain", 4), ("stone_troll", 2), ("flame_of_udun", 1),
                    ("smaug_hoard", 1), ("goblin", 4),
                ],
            ],
            board: [&[], &[]],
            location: [None, Some("smaug_hoard")],
            opening_hand: &[("bard", 1)],
        },
    },
    Chapter {
        id: "five_armies", book: Book::Hobbit, title: "다섯 군대의 전투", place: "외로운 산 기슭 · 너른골", art: "ch_five_armies",
        goal: "볼그를 쓰러뜨리세요. 5번째 턴에 독수리가, 7번째 턴에 베오른이 옵니다.",
        map: (72.81, 16.67), level: Difficulty::Normal,
        intro: &[
            Line { who: "해설", text: "용은 죽었지만 보물을 두고 사람과 요정과 난쟁이가 대치했다. 그때 하늘이 어두워지고, 북쪽에서 고블린과 와르그의 군대가 몰려왔다.", portrait: "" },
            Line { who: "소린", text: "산 아래 왕에게로! 나와 함께 싸울 자 누구냐!", portrait: "hero_thorin_hero" },
            Line { who: "볼그", text: "아조그의 원수를 갚으러 왔다. 두린의 핏줄을 끊어 주마.", portrait: "hero_bolg" },
        ],
        outro: &[
            Line { who: "해설", text: "독수리들이 산비탈을 휩쓸었고, 거대한 곰이 볼그를 짓밟았다. 그러나 소린은 깊은 상처를 입었다.", portrait: "" },
            Line { who: "소린", text: "잘 가게, 좋은 도둑이여… 황금보다 음식과 노래를 더 귀히 여겼다면, 세상은 더 즐거운 곳이 되었을 걸세.", portrait: "hero_thorin_hero" },
        ],
        battle: Battle {
            heroes: ["thorin_hero", "bolg"], hp: [30, 35],
            decks: [
                &[
                    ("bard", 1), ("dain_card", 1), ("balin", 1), ("dwalin", 1), ("fili", 1), ("gimli", 1),
                    ("erebor_shield", 3), ("durin_veteran", 2), ("iron_axe", 2), ("boar_rider", 2), ("galadhrim_archer", 3),
                    ("esgaroth_bowman", 2), ("mithril", 2), ("dwarf_song", 2), ("axe_throw", 2), ("arkenstone", 1),
                ],
                &[
                    ("goblin_warrior", 7), ("goblin_captain", 4), ("warg", 6), ("cave_troll", 2), ("muster", 3), ("goblin", 4),
                    ("flame_of_udun", 1),
                ],
            ],
            board: [&[("erebor_shield", 1)], &[("goblin_warrior", 1), ("warg", 1)]],
            location: [None, None],
            opening_hand: &[],
        },
    },
    Chapter {
        id: "barrow", book: Book::Rings, title: "고분구릉의 안개", place: "고분구릉", art: "ch_barrow",
        goal: "6턴을 버티거나 고분악령을 쓰러뜨리세요. 4번째 턴에 톰 봄바딜이 노래를 듣고 옵니다.",
        map: (28.44, 28.33), level: Difficulty::Easy,
        intro: &[
            Line { who: "해설", text: "샤이어를 떠난 지 며칠, 짙은 안개 속에서 길을 잃은 호빗들은 차가운 돌무덤 안에서 눈을 떴다.", portrait: "" },
            Line { who: "고분악령", text: "차갑게 되어라, 손도, 심장도, 뼈도…", portrait: "hero_barrow_wight" },
            Line { who: "프로도", text: "(톰이 가르쳐 준 노래… 그 노래를 불러야 해!)", portrait: "hero_frodo" },
        ],
        outro: &[
            Line { who: "톰 봄바딜", text: "나가라, 늙은 악령아! 햇빛 속에 사라져라!", portrait: "bombadil" },
            Line { who: "해설", text: "무덤이 무너지고 햇살이 쏟아졌다. 톰은 호빗들에게 오래된 고분의 칼을 한 자루씩 쥐여 주었다.", portrait: "" },
        ],
        battle: Battle {
            heroes: ["frodo", "barrow_wight"], hp: [26, 26],
            decks: [
                &[
                    ("sam", 1), ("merry", 1), ("pippin", 1), ("hedge_warden", 2), ("shire_gardener", 2), ("hamfast", 2),
                    ("lobelia", 2), ("barrow_blade", 2), ("second_breakfast", 2), ("pipeweed", 2), ("bill_pony", 2),
                    ("fatty_bolger", 2), ("dunedain", 2), ("elbereth", 2),
                ],
                &[("barrow_wight_card", 6), ("ringwraith", 4), ("moria_orc", 6), ("spider_web", 2), ("warg", 4)],
            ],
            board: [&[("hedge_warden", 1)], &[("barrow_wight_card", 1)]],
            location: [None, None],
            opening_hand: &[],
        },
    },
    Chapter {
        id: "weathertop", book: Book::Rings, title: "바람마루", place: "아몬 술", art: "ch_weathertop",
        goal: "7턴을 버티고 깊은골로 도망치세요. 타락이 가득 차지 않도록 조심하십시오.",
        map: (37.31, 23.67), level: Difficulty::Normal,
        intro: &[
            Line { who: "해설", text: "무너진 망루 위에서 일행은 작은 불을 피웠다. 달빛 아래 다섯 개의 검은 그림자가 언덕을 오른다.", portrait: "" },
            Line { who: "아라곤", text: "불을 들어! 그들은 불을 두려워한다!", portrait: "hero_aragorn" },
            Line { who: "나즈굴", text: "…반…지…", portrait: "hero_nazgul_lord" },
            Line { who: "해설", text: "반지를 끼고 싶은 유혹이 견딜 수 없이 차오른다. 끼면 그들의 세계가 보이고, 그들도 당신을 본다.", portrait: "" },
        ],
        outro: &[
            Line { who: "해설", text: "브루이넨 여울에서 강물이 일어났다. 거품 이는 흰 말들이 검은 기사들을 삼켰다.", portrait: "" },
            Line { who: "엘론드", text: "그대는 이제 깊은골에 있소, 프로도. 안전하오.", portrait: "elrond" },
        ],
        battle: Battle {
            heroes: ["frodo", "nazgul_lord"], hp: [26, 30],
            decks: [
                &[
                    ("shire_gardener", 2), ("sam", 1), ("merry", 1), ("pippin", 1), ("bill_pony", 2), ("ithilien_ranger", 2),
                    ("elbereth", 2), ("athelas", 2), ("lembas", 2), ("elven_cloak", 2), ("erebor_guard", 2),
                    ("wall_archer", 2), ("one_ring", 1), ("faramir", 1),
                ],
                &[
                    ("ringwraith", 8), ("nazgul", 3), ("morgul_blade", 2), ("warg", 5), ("eye_of_sauron", 2),
                    ("mordor_orc", 4),
                ],
            ],
            board: [&[("ithilien_ranger", 1)], &[("ringwraith", 2)]],
            location: [None, None],
            opening_hand: &[("one_ring", 1)],
        },
    },
    Chapter {
        id: "moria", book: Book::Rings, title: "크하잣둠의 다리", place: "모리아", art: "ch_moria",
        goal: "6턴을 버티거나 두린의 재앙을 쓰러뜨리세요.",
        map: (49.19, 43.00), level: Difficulty::Normal,
        intro: &[
            Line { who: "해설", text: "마자르불의 방, 북소리가 깊은 곳에서 울린다. 둠, 둠, 둠.", portrait: "" },
            Line { who: "김리", text: "발린… 여기서 최후를 맞았구나.", portrait: "gimli" },
            Line { who: "레골라스", text: "아이, 아이! 발로그다! 모르고스의 발로그가 왔다!", portrait: "legolas" },
            Line { who: "간달프", text: "달아나라, 이 바보들아! 다리를 건너라!", portrait: "hero_gandalf" },
        ],
        outro: &[
            Line { who: "간달프", text: "너는… 지나갈 수 없다!", portrait: "hero_gandalf" },
            Line { who: "해설", text: "다리가 무너졌다. 불의 채찍이 간달프의 무릎을 감았고, 그는 어둠 속으로 떨어졌다. 원정대는 눈물 속에 로리엔으로 향했다.", portrait: "" },
        ],
        battle: Battle {
            heroes: ["gandalf", "balrog"], hp: [30, 45],
            decks: [
                &[
                    ("legolas", 1), ("gimli", 1), ("boromir", 1), ("sam", 1), ("merry", 1), ("pippin", 1), ("frodo_card", 1),
                    ("erebor_guard", 3), ("galadhrim_archer", 3), ("elbereth", 2), ("lembas", 2), ("shield_wall", 2),
                    ("athelas", 2), ("tower_guard", 2), ("iron_hills", 2), ("beacons", 2),
                ],
                &[
                    ("moria_orc", 8), ("goblin_captain", 4), ("cave_troll", 2), ("flame_of_udun", 1), ("warg", 4),
                    ("muster", 2),
                ],
            ],
            board: [&[("erebor_guard", 1)], &[("moria_orc", 2)]],
            location: [None, None],
            opening_hand: &[],
        },
    },
    Chapter {
        id: "amon_hen", book: Book::Rings, title: "아몬 헨", place: "라우로스 폭포 위 언덕", art: "ch_amon_hen",
        goal: "7턴을 버티면 아라곤이 도착합니다. 우글룩을 쓰러뜨려도 승리합니다.",
        map: (61.88, 62.22), level: Difficulty::Normal,
        intro: &[
            Line { who: "해설", text: "원정대가 흩어진 사이, 하얀 손의 우루크하이가 숲을 뒤덮었다. 보로미르는 반지를 탐했던 자신을 부끄러워하며 칼을 뽑았다.", portrait: "" },
            Line { who: "보로미르", text: "곤도르의 뿔나팔이 울린다! 반쪽이들은 내가 지킨다!", portrait: "hero_boromir_hero" },
            Line { who: "우글룩", text: "반쪽이들을 산 채로 잡아라! 사루만 님의 명령이다!", portrait: "hero_ugluk_hero" },
        ],
        outro: &[
            Line { who: "보로미르", text: "나는 실패했소, 아라곤… 우리 백성을 구해 주오. 나의 왕이여.", portrait: "hero_boromir_hero" },
            Line { who: "해설", text: "보로미르의 배는 라우로스 폭포 너머로 흘러갔다. 원정대는 끝났지만, 이야기는 이제 시작이었다.", portrait: "" },
        ],
        battle: Battle {
            heroes: ["boromir_hero", "ugluk_hero"], hp: [30, 30],
            decks: [
                &[
                    ("legolas", 1), ("gimli", 1), ("faramir", 1), ("tower_guard", 3), ("gondor_soldier", 3),
                    ("wall_archer", 3), ("swan_knight", 2), ("shield_wall", 3), ("athelas", 2), ("beacons", 2),
                    ("dunedain", 2), ("rohan_rider", 2), ("lembas", 2), ("fellowship", 1),
                ],
                &[
                    ("uruk_tracker", 6), ("uruk_warrior", 5), ("uruk_crossbow", 4), ("warg_rider", 4), ("berserker", 2),
                    ("breeding_pits", 2), ("dunlending", 3), ("ugluk", 1), ("forge_armor", 2),
                ],
            ],
            board: [&[("merry", 1), ("pippin", 1)], &[("uruk_tracker", 1)]],
            location: [None, None],
            opening_hand: &[],
        },
    },
    Chapter {
        id: "helm", book: Book::Rings, title: "헬름 협곡", place: "나팔산성", art: "ch_helm",
        goal: "해 뜰 녘 간달프가 올 때까지 9턴을 버티세요.",
        map: (47.81, 69.44), level: Difficulty::Normal,
        intro: &[
            Line { who: "해설", text: "수만의 우루크하이가 협곡을 메웠다. 빗속에 횃불이 끝없이 이어졌다.", portrait: "" },
            Line { who: "세오덴", text: "이것이 사루만의 전부인가? 좋다. 나팔산성은 버틸 것이다.", portrait: "hero_theoden" },
            Line { who: "사루만", text: "로한의 왕이여, 그대의 성벽은 나의 불 앞에서 무너지리라.", portrait: "hero_saruman" },
            Line { who: "김리", text: "지금 몇 마리지, 레골라스? 난 열일곱이다!", portrait: "gimli" },
        ],
        outro: &[
            Line { who: "간달프", text: "닷새째 아침, 동쪽을 보라고 했지.", portrait: "white_gandalf" },
            Line { who: "해설", text: "언덕 위 백색 기사가 해를 등지고 나타났다. 그리고 하룻밤 새 생겨난 숲이 달아나는 오크들을 삼켰다.", portrait: "" },
        ],
        battle: Battle {
            heroes: ["theoden", "saruman"], hp: [30, 35],
            decks: [
                &[
                    ("gimli", 1), ("legolas", 1), ("eomer", 1), ("gondor_soldier", 3), ("tower_guard", 3), ("wall_archer", 3),
                    ("rohan_rider", 3), ("shield_wall", 2), ("athelas", 2), ("beacons", 2), ("helms_deep", 1), ("huorn", 2),
                    ("rohirrim_charge", 1), ("erebor_guard", 2),
                ],
                &[
                    ("uruk_warrior", 5), ("uruk_crossbow", 4), ("berserker", 3), ("warg_rider", 3), ("dunlending", 3),
                    ("blasting_fire", 2), ("ugluk", 1), ("breeding_pits", 2), ("furnace_fire", 2), ("isengard_pits", 1),
                    ("siege_ballista", 2),
                ],
            ],
            board: [&[("gondor_soldier", 1)], &[]],
            location: [Some("helms_deep"), None],
            opening_hand: &[],
        },
    },
    Chapter {
        id: "isengard_fall", book: Book::Rings, title: "아이센가드의 몰락", place: "오르상크 아래", art: "ch_isengard",
        goal: "사루만을 쓰러뜨리세요. 2턴마다 엔트가 한 명씩 합류합니다.",
        map: (43.13, 57.22), level: Difficulty::Normal,
        intro: &[
            Line { who: "해설", text: "엔트뭇의 긴 회의가 끝났다. 나무수염의 목소리가 천둥처럼 울리자, 숲이 걸어 나오기 시작했다.", portrait: "" },
            Line { who: "나무수염", text: "아이센가드로! 돌을 부수고 문을 쪼개자! 흐롬, 훔!", portrait: "hero_treebeard_hero" },
            Line { who: "사루만", text: "나무 따위가 오르상크를 건드릴 수 있을 성싶으냐.", portrait: "hero_saruman" },
        ],
        outro: &[
            Line { who: "해설", text: "엔트들은 둑을 무너뜨렸고, 아이센 강물이 용광로와 갱도를 집어삼켰다. 사루만은 부서지지 않는 탑에 홀로 갇혔다.", portrait: "" },
            Line { who: "메리", text: "피핀, 저기 봐! 소금에 절인 돼지고기가 남아 있어!", portrait: "merry" },
        ],
        battle: Battle {
            heroes: ["treebeard_hero", "saruman"], hp: [35, 26],
            decks: [
                &[
                    ("merry", 1), ("pippin", 1), ("old_willow", 1), ("radagast", 1), ("ent_watcher", 3), ("huorn", 4),
                    ("eagle", 2), ("lembas", 2), ("second_breakfast", 2), ("beacons", 2), ("dunedain", 2), ("shield_wall", 2),
                    ("athelas", 2), ("axe_throw", 2), ("fellowship", 1), ("bombadil", 1),
                ],
                &[
                    ("uruk_warrior", 5), ("uruk_crossbow", 4), ("isengard_smith", 3), ("siege_ballista", 2), ("berserker", 2),
                    ("furnace_fire", 3), ("blasting_fire", 2), ("forge_armor", 3), ("orthanc", 1), ("isengard_pits", 1),
                    ("grima", 1), ("saruman_voice", 1), ("crebain", 2),
                ],
            ],
            board: [&[], &[]],
            location: [None, Some("orthanc")],
            opening_hand: &[],
        },
    },
    Chapter {
        id: "shelob_lair", book: Book::Rings, title: "쉴로브의 굴", place: "키리스 웅골", art: "ch_shelob",
        goal: "7턴을 버티거나 쉴로브를 쓰러뜨리세요. 엘베레스의 이름을 부르십시오.",
        map: (73.75, 74.22), level: Difficulty::Normal,
        intro: &[
            Line { who: "해설", text: "골룸이 이끈 굴 속은 악취와 어둠으로 가득했다. 갈라드리엘의 유리병조차 희미하게 떨렸다.", portrait: "" },
            Line { who: "샘", text: "프로도 나리에게서 떨어져, 이 더러운 괴물아!", portrait: "hero_sam_hero" },
            Line { who: "해설", text: "어둠 속에서 수많은 눈이 빛났다. 웅골란트의 마지막 자식, 쉴로브였다.", portrait: "" },
        ],
        outro: &[
            Line { who: "샘", text: "길소니엘, 오 엘베레스! 이 땅에서도 별은 빛난다!", portrait: "hero_sam_hero" },
            Line { who: "해설", text: "스팅에 찔린 쉴로브는 어둠 속으로 물러났다. 샘은 쓰러진 주인 곁에서 반지를 넘겨받았다.", portrait: "" },
        ],
        battle: Battle {
            heroes: ["sam_hero", "shelob_boss"], hp: [30, 26],
            decks: [
                &[
                    ("frodo_card", 1), ("gollum", 1), ("bullroarer", 1), ("elbereth", 3), ("hedge_warden", 2),
                    ("fatty_bolger", 2), ("hamfast", 2), ("lobelia", 2), ("barrow_blade", 2), ("second_breakfast", 2),
                    ("pipeweed", 2), ("hobbit_hole", 2), ("lembas", 2), ("mithril", 2), ("rosie", 2),
                ],
                &[
                    ("mirkwood_spider", 6), ("spiderling", 8), ("spider_web", 3), ("mordor_orc", 4), ("shagrat", 1),
                    ("gorbag", 1), ("morgul_blade", 2),
                ],
            ],
            board: [&[], &[]],
            location: [None, None],
            opening_hand: &[],
        },
    },
    Chapter {
        id: "pelennor", book: Book::Rings, title: "펠렌노르 평원", place: "미나스 티리스 성문 앞", art: "ch_pelennor",
        goal: "앙마르의 마술사왕을 쓰러뜨리세요.",
        map: (66.25, 82.22), level: Difficulty::Normal,
        intro: &[
            Line { who: "해설", text: "성문이 그론드에 부서졌다. 그때 멀리서 로한의 뿔나팔 소리가 들려왔다.", portrait: "" },
            Line { who: "마술사왕", text: "어리석은 자여, 살아 있는 인간은 나를 막을 수 없다.", portrait: "hero_witchking" },
            Line { who: "에오윈", text: "나는 살아 있는 사내가 아니다! 너는 한 여인을 보고 있다.", portrait: "eowyn" },
            Line { who: "아라곤", text: "검은 함대에서 내려라, 사자(死者)들이여! 맹세를 이행하라!", portrait: "hero_aragorn" },
        ],
        outro: &[
            Line { who: "해설", text: "고분구릉의 칼이 악령의 무릎을 찔렀고, 에오윈의 검이 왕관 아래 텅 빈 곳을 꿰뚫었다. 비명이 바람에 흩어졌다.", portrait: "" },
            Line { who: "아라곤", text: "이제 검은 문으로 가자. 프로도에게 시간을 벌어 주어야 한다.", portrait: "hero_aragorn" },
        ],
        battle: Battle {
            heroes: ["aragorn", "witchking"], hp: [30, 35],
            decks: [
                &[
                    ("eowyn", 1), ("merry", 1), ("theoden_card", 1), ("eomer", 1), ("army_of_dead", 1), ("boromir", 1),
                    ("faramir", 1), ("gimli", 1), ("legolas", 1), ("rohan_rider", 3), ("tower_guard", 2), ("swan_knight", 2),
                    ("gondor_soldier", 2), ("wall_archer", 2), ("athelas", 2), ("beacons", 2), ("rohirrim_charge", 1),
                    ("minas_tirith", 1), ("shield_wall", 2),
                ],
                &[
                    ("mordor_orc", 3), ("morannon_guard", 2), ("gorbag", 2), ("haradrim_archer", 3), ("easterling", 3),
                    ("shagrat", 1), ("nazgul", 2), ("olog_hai", 2), ("mumak", 2), ("gothmog", 1), ("morgul_blade", 2),
                    ("muster", 2), ("grond", 1), ("barad_dur", 1), ("minas_morgul", 1),
                ],
            ],
            board: [&[], &[]],
            location: [None, None],
            opening_hand: &[],
        },
    },
    Chapter {
        id: "blackgate", book: Book::Rings, title: "검은 문", place: "모란논", art: "ch_blackgate",
        goal: "프로도가 운명의 산에 오를 때까지 10턴을 버티세요. 사우론의 입을 쓰러뜨려도 승리합니다.",
        map: (70.00, 65.78), level: Difficulty::Hard,
        intro: &[
            Line { who: "해설", text: "서쪽의 마지막 군대가 모란논 앞에 섰다. 승리를 바라서가 아니라, 사우론의 눈을 돌리기 위해서.", portrait: "" },
            Line { who: "사우론의 입", text: "이 하찮은 무리의 우두머리는 누구냐? 내 주인께서 너희에게 줄 것이 있다.", portrait: "hero_mouth" },
            Line { who: "아라곤", text: "서쪽의 사람들이여! 굳건히 서라! 프로도를 위하여!", portrait: "hero_aragorn" },
        ],
        outro: &[
            Line { who: "해설", text: "사우론의 눈은 검은 문 앞의 작은 군대에 쏠려 있었다. 그 사이 두 호빗은 마침내 운명의 산 기슭에 닿았다.", portrait: "" },
            Line { who: "아라곤", text: "버텨라! 프로도는 이제 불의 산에 있다!", portrait: "hero_aragorn" },
        ],
        battle: Battle {
            heroes: ["aragorn", "mouth"], hp: [30, 35],
            decks: [
                &[
                    ("gandalf_grey", 1), ("gimli", 1), ("legolas", 1), ("eomer", 1), ("merry", 1), ("pippin", 1),
                    ("gwaihir", 1), ("eagle", 3), ("tower_guard", 3), ("swan_knight", 2), ("gondor_soldier", 3),
                    ("rohan_rider", 2), ("athelas", 2), ("shield_wall", 2), ("beacons", 2), ("rohirrim_charge", 1),
                    ("minas_tirith", 1),
                ],
                &[
                    ("mordor_orc", 4), ("morannon_guard", 3), ("gorbag", 2), ("easterling", 3), ("nazgul", 3), ("olog_hai", 3),
                    ("mumak", 1), ("shelob", 1), ("gothmog", 1), ("eye_of_sauron", 2), ("muster", 2), ("morgul_blade", 2),
                    ("orodruin", 1), ("barad_dur", 1),
                ],
            ],
            board: [&[("tower_guard", 1)], &[("morannon_guard", 2)]],
            location: [None, None],
            opening_hand: &[],
        },
    },
    Chapter {
        id: "mount_doom", book: Book::Rings, title: "운명의 산", place: "삼마스 나우르", art: "ch_doom",
        goal: "8턴을 버티면 반지가 불길에 떨어집니다. 매 턴 반지의 유혹이 커지니 타락을 다스리세요.",
        map: (78.25, 78.33), level: Difficulty::Normal,
        intro: &[
            Line { who: "해설", text: "불의 틈 가장자리. 지친 프로도의 손에서 반지가 산처럼 무거워졌다.", portrait: "" },
            Line { who: "프로도", text: "나는… 하러 온 일을 하지 않겠어. 이 반지는 내 거야!", portrait: "hero_frodo" },
            Line { who: "골룸", text: "보물! 내 보물을 돌려줘!", portrait: "gollum" },
        ],
        outro: &[
            Line { who: "해설", text: "골룸은 반지를 낀 손가락을 물어뜯고 기쁨에 겨워 춤추다가, 불길 속으로 떨어졌다.", portrait: "" },
            Line { who: "샘", text: "나리, 이제 끝났어요. 정말로 끝났어요.", portrait: "sam" },
            Line { who: "해설", text: "그리고 독수리들이 왔다. 가운데땅의 제3시대가 저물고 있었다.", portrait: "" },
        ],
        battle: Battle {
            heroes: ["frodo", "gollum_boss"], hp: [26, 24],
            decks: [
                &[
                    ("sam", 1), ("merry", 1), ("pippin", 1), ("bullroarer", 1), ("hedge_warden", 2), ("fatty_bolger", 2),
                    ("hamfast", 3), ("pipeweed", 3), ("second_breakfast", 2), ("elbereth", 2), ("hobbit_hole", 2),
                    ("lembas", 2), ("athelas", 2), ("barrow_blade", 2), ("elrond", 1),
                ],
                &[
                    ("mordor_orc", 6), ("nazgul", 3), ("eye_gaze", 3), ("eye_of_sauron", 3), ("olog_hai", 2),
                    ("morannon_guard", 3), ("easterling", 3), ("mumak", 1),
                ],
            ],
            board: [&[], &[]],
            location: [None, None],
            opening_hand: &[],
        },
    },
];
