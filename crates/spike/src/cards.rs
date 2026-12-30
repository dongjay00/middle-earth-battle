//! Sample cards for the renderer test, exported from the 1.x card data. Replaced by the domain crate in stage 2.

pub struct Card {
    pub name: &'static str,
    pub kind: &'static str,
    pub cost: i32,
    pub atk: i32,
    pub hp: i32,
    pub text: &'static str,
    pub plaque: &'static str,
    pub guard: bool,
    pub mono: bool,
    pub art: &'static [u8],
    pub frame: &'static [u8],
    pub token: &'static [u8],
    pub vellum: &'static [u8],
}

macro_rules! asset {
    ($p:literal) => {
        include_bytes!(concat!("../../../apps/mobile/assets/", $p))
    };
}
pub(crate) use asset;

#[rustfmt::skip]
pub const CARDS: [Card; 20] = [
    Card { name: "곤도르 보병", kind: "unit", cost: 1, atk: 1, hp: 2, text: "방패벽", plaque: "인간", guard: true, mono: true,
        art: asset!("art/gondor_soldier.jpg"), frame: asset!("ui/frame_unit_gondor_common.webp"), token: asset!("ui/token_gondor_common_guard.webp"), vellum: asset!("ui/vellum_gondor.webp") },
    Card { name: "성채 수비대", kind: "unit", cost: 4, atk: 3, hp: 5, text: "방패벽", plaque: "인간", guard: true, mono: true,
        art: asset!("art/tower_guard.jpg"), frame: asset!("ui/frame_unit_gondor_common.webp"), token: asset!("ui/token_gondor_common_guard.webp"), vellum: asset!("ui/vellum_gondor.webp") },
    Card { name: "보로미르", kind: "unit", cost: 5, atk: 5, hp: 5, text: "방패벽. 유언: 곤도르의 뿔나팔 — 아군 하수인 모두 +2/+1.", plaque: "인간", guard: true, mono: true,
        art: asset!("art/boromir.jpg"), frame: asset!("ui/frame_unit_gondor_legendary.webp"), token: asset!("ui/token_gondor_legendary_guard.webp"), vellum: asset!("ui/vellum_gondor.webp") },
    Card { name: "에오윈", kind: "unit", cost: 5, atk: 4, hp: 4, text: "기습. 등장: 공격력이 5 이상인 적 하수인 하나를 처치합니다.", plaque: "인간", guard: false, mono: true,
        art: asset!("art/eowyn.jpg"), frame: asset!("ui/frame_unit_gondor_legendary.webp"), token: asset!("ui/token_gondor_legendary.webp"), vellum: asset!("ui/vellum_gondor.webp") },
    Card { name: "파라미르", kind: "unit", cost: 4, atk: 3, hp: 4, text: "은신. 등장: 카드를 1장 뽑습니다. 은신 상태인 다른 아군마다 1장 더 뽑습니다.", plaque: "인간", guard: false, mono: true,
        art: asset!("art/faramir.jpg"), frame: asset!("ui/frame_unit_gondor_legendary.webp"), token: asset!("ui/token_gondor_legendary.webp"), vellum: asset!("ui/vellum_gondor.webp") },
    Card { name: "김리", kind: "unit", cost: 4, atk: 3, hp: 5, text: "방패벽. 피해를 받을 때마다 공격력 +1.", plaque: "난쟁이", guard: true, mono: false,
        art: asset!("art/gimli.jpg"), frame: asset!("ui/frame_unit_neutral_legendary.webp"), token: asset!("ui/token_neutral_legendary_guard.webp"), vellum: asset!("ui/vellum_neutral.webp") },
    Card { name: "안개산맥의 독수리", kind: "unit", cost: 4, atk: 3, hp: 3, text: "돌격", plaque: "야수", guard: false, mono: false,
        art: asset!("art/eagle.jpg"), frame: asset!("ui/frame_unit_neutral_common.webp"), token: asset!("ui/token_neutral_common.webp"), vellum: asset!("ui/vellum_neutral.webp") },
    Card { name: "모르도르 약탈자", kind: "unit", cost: 1, atk: 2, hp: 2, text: "", plaque: "오크", guard: false, mono: true,
        art: asset!("art/mordor_orc.jpg"), frame: asset!("ui/frame_unit_mordor_common.webp"), token: asset!("ui/token_mordor_common.webp"), vellum: asset!("ui/vellum_mordor.webp") },
    Card { name: "모란논 경비대", kind: "unit", cost: 2, atk: 2, hp: 3, text: "방패벽", plaque: "오크", guard: true, mono: true,
        art: asset!("art/morannon_guard.jpg"), frame: asset!("ui/frame_unit_mordor_common.webp"), token: asset!("ui/token_mordor_common_guard.webp"), vellum: asset!("ui/vellum_mordor.webp") },
    Card { name: "올로그하이", kind: "unit", cost: 5, atk: 6, hp: 7, text: "", plaque: "트롤", guard: false, mono: true,
        art: asset!("art/olog_hai.jpg"), frame: asset!("ui/frame_unit_mordor_common.webp"), token: asset!("ui/token_mordor_common.webp"), vellum: asset!("ui/vellum_mordor.webp") },
    Card { name: "고스모그", kind: "unit", cost: 6, atk: 5, hp: 5, text: "내 턴 종료 시 2/1 모르도르 약탈자를 소환합니다.", plaque: "오크", guard: false, mono: true,
        art: asset!("art/gothmog.jpg"), frame: asset!("ui/frame_unit_mordor_legendary.webp"), token: asset!("ui/token_mordor_legendary.webp"), vellum: asset!("ui/vellum_mordor.webp") },
    Card { name: "샤그라트", kind: "unit", cost: 4, atk: 4, hp: 4, text: "등장: 다른 아군 오크 모두 +1/+1.", plaque: "오크", guard: false, mono: true,
        art: asset!("art/shagrat.jpg"), frame: asset!("ui/frame_unit_mordor_rare.webp"), token: asset!("ui/token_mordor_rare.webp"), vellum: asset!("ui/vellum_mordor.webp") },
    Card { name: "나즈굴", kind: "unit", cost: 3, atk: 2, hp: 3, text: "모르굴 독. 등장: 적 영웅에게 타락 +1.", plaque: "악령", guard: false, mono: true,
        art: asset!("art/nazgul.jpg"), frame: asset!("ui/frame_unit_mordor_epic.webp"), token: asset!("ui/token_mordor_epic.webp"), vellum: asset!("ui/vellum_mordor.webp") },
    Card { name: "고르바그", kind: "unit", cost: 3, atk: 3, hp: 2, text: "등장: 1/1 모르도르 오크 둘을 소환합니다.", plaque: "오크", guard: false, mono: true,
        art: asset!("art/gorbag.jpg"), frame: asset!("ui/frame_unit_mordor_rare.webp"), token: asset!("ui/token_mordor_rare.webp"), vellum: asset!("ui/vellum_mordor.webp") },
    Card { name: "로한 기병", kind: "unit", cost: 3, atk: 3, hp: 2, text: "돌격", plaque: "인간", guard: false, mono: false,
        art: asset!("art/rohan_rider.jpg"), frame: asset!("ui/frame_unit_gondor_common.webp"), token: asset!("ui/token_gondor_common.webp"), vellum: asset!("ui/vellum_gondor.webp") },
    Card { name: "성벽 궁수", kind: "unit", cost: 2, atk: 2, hp: 1, text: "등장: 1의 피해를 줍니다.", plaque: "인간", guard: false, mono: true,
        art: asset!("art/wall_archer.jpg"), frame: asset!("ui/frame_unit_gondor_common.webp"), token: asset!("ui/token_gondor_common.webp"), vellum: asset!("ui/vellum_gondor.webp") },
    Card { name: "아셀라스", kind: "spell", cost: 2, atk: 0, hp: 0, text: "체력을 6 회복합니다. 카드를 1장 뽑습니다.", plaque: "주문", guard: false, mono: false,
        art: asset!("art/athelas.jpg"), frame: asset!("ui/frame_spell_gondor_common.webp"), token: asset!("ui/card_back.webp"), vellum: asset!("ui/vellum_gondor.webp") },
    Card { name: "곤도르의 봉화", kind: "spell", cost: 2, atk: 0, hp: 0, text: "카드를 2장 뽑습니다.", plaque: "주문", guard: false, mono: true,
        art: asset!("art/beacons.jpg"), frame: asset!("ui/frame_spell_gondor_common.webp"), token: asset!("ui/card_back.webp"), vellum: asset!("ui/vellum_gondor.webp") },
    Card { name: "미나스 티리스", kind: "location", cost: 5, atk: 0, hp: 3, text: "지형 (3턴). 내 턴 시작 시 영웅의 체력을 3 회복하고 아군 하수인 모두 +0/+1.", plaque: "지형", guard: false, mono: true,
        art: asset!("art/minas_tirith.jpg"), frame: asset!("ui/frame_location_gondor_epic.webp"), token: asset!("ui/card_back.webp"), vellum: asset!("ui/vellum_gondor.webp") },
    Card { name: "세오덴", kind: "unit", cost: 7, atk: 5, hp: 6, text: "돌격. 등장: 3/2 돌격 로한 기병 둘을 소환합니다.", plaque: "인간", guard: false, mono: true,
        art: asset!("art/theoden.jpg"), frame: asset!("ui/frame_unit_gondor_legendary.webp"), token: asset!("ui/token_gondor_legendary.webp"), vellum: asset!("ui/vellum_gondor.webp") },
];
