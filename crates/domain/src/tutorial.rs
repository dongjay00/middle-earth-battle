//! 튜토리얼 — a scripted first battle that teaches the rules.
//!
//! It is an ordinary game with fixed decks drawn in order and a scripted opponent, so every step
//! finds the board it expects. A step is either "read and tap 다음" or "do exactly this", and only
//! the actions the current step allows get through. The last step is free play.

use crate::ai::{Difficulty, choose_action};
use crate::card::{CardId, HeroId};
use crate::deck::{CardList, expand};
use crate::game::{Action, Setup, can_attack, is_legal, legal_actions};
use crate::rng::Rng;
use crate::state::{GameState, PlayerId, Ref};

pub const ID: &str = "tutorial";
pub const TITLE: &str = "튜토리얼 · 고블린 소굴의 훈련";
pub const GOAL: &str = "안내를 따라 고블린 대왕을 쓰러뜨리세요.";

const ME: PlayerId = 0;
const FOE: PlayerId = 1;

/// Drawn top first: 3 in the opening hand (4 for the enemy), then one at the start of each turn.
const MY_DECK: CardList = &[
    ("gondor_soldier", 1), ("wall_archer", 1), ("elbereth", 1), ("rohan_rider", 1), ("lembas", 1),
    ("shield_wall", 1), ("athelas", 1), ("tower_guard", 1), ("eagle", 1), ("swan_knight", 1), ("beacons", 1),
    ("ithilien_ranger", 1), ("eomer", 1), ("boromir", 1), ("gondor_soldier", 1), ("wall_archer", 1),
    ("rohan_rider", 1), ("tower_guard", 1), ("lembas", 1), ("athelas", 1),
];
const FOE_DECK: CardList = &[
    ("goblin", 1), ("morannon_guard", 1), ("haradrim_archer", 1), ("goblin", 1), ("mordor_orc", 1),
    ("goblin", 1), ("mordor_orc", 1), ("goblin", 1), ("mordor_orc", 1), ("goblin", 1), ("mordor_orc", 1),
    ("goblin", 1), ("mordor_orc", 1), ("goblin", 1), ("mordor_orc", 1), ("goblin", 1),
];

pub fn setup() -> Setup {
    Setup {
        keep_order: true,
        hero_hp: [Some(30), Some(12)],
        story: Some(ID),
        ..Setup::new(["aragorn", "great_goblin"].map(HeroId::of), [MY_DECK, FOE_DECK].map(expand), 20261227)
    }
}

/// What the coach points at; each screen maps it to its own layout.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Focus {
    None,
    Hero(PlayerId),
    Hope(PlayerId),
    Power(PlayerId),
    Row(PlayerId),
    Unit(PlayerId, &'static str),
    Hand,
    HandCard(&'static str),
    EndButton,
}

#[derive(Clone, Copy, Debug)]
pub enum Wait {
    Tap,
    Free,
    Act { allow: fn(&GameState, Action) -> bool, done: fn(&GameState) -> bool },
}

impl Wait {
    const fn act(allow: fn(&GameState, Action) -> bool) -> Self { Self::Act { allow, done: |_| true } }
    /// The step takes several actions, until `done`.
    const fn until(allow: fn(&GameState, Action) -> bool, done: fn(&GameState) -> bool) -> Self { Self::Act { allow, done } }
}

#[derive(Clone, Copy, Debug)]
pub struct Step {
    pub id: &'static str,
    pub title: &'static str,
    /// Short paragraphs. «…» marks a word to emphasise.
    pub text: &'static str,
    pub focus: Focus,
    /// Shown when the player tries something the step does not allow.
    pub hint: &'static str,
    pub wait: Wait,
}

impl Step {
    pub fn allows(&self, s: &GameState, a: Action) -> bool {
        match self.wait { Wait::Tap => false, Wait::Free => true, Wait::Act { allow, .. } => allow(s, a) }
    }
    /// After an allowed action: is the step finished? `after` is the state the action led to.
    pub fn done(&self, after: &GameState) -> bool {
        matches!(self.wait, Wait::Act { done, .. } if done(after))
    }
    /// Is there an allowed action like this ("this hand card", "this unit")?
    pub fn can(&self, s: &GameState, like: impl Fn(Action) -> bool) -> bool {
        legal_actions(s).into_iter().any(|a| like(a) && self.allows(s, a))
    }
}

fn plays(s: &GameState, a: Action, card: &str) -> bool {
    matches!(a, Action::Play { uid, .. } if s.players[ME].hand.iter().any(|c| c.uid == uid && c.card.def().id == card))
}
fn is_unit(s: &GameState, r: impl Into<Option<Ref>>, card: &str) -> bool {
    matches!(r.into(), Some(Ref::Unit(uid)) if s.unit(uid).is_some_and(|u| u.def().id == card))
}
fn ends_turn(_: &GameState, a: Action) -> bool { a == Action::End }
fn no_attacks_left(s: &GameState) -> bool { !s.players[ME].board.iter().any(|u| can_attack(s, u)) }

/// The opponent follows a plan for three turns, then plays like the easy AI.
pub fn foe_action(s: &GameState, rng: &mut Rng) -> Action {
    let (card, target) = match s.turns_taken[FOE] {
        1 => ("goblin", None),
        2 => ("morannon_guard", None),
        3 => ("haradrim_archer", Some(Ref::Hero(ME))),
        _ => return choose_action(s, Difficulty::Easy, rng),
    };
    // the deck holds several goblins: the plan is one card a turn
    if s.players[FOE].cards_played_this_turn > 0 { return Action::End }
    s.players[FOE].hand.iter().find(|c| c.card == CardId::of(card))
        .map(|c| Action::Play { uid: c.uid, target, at: None })
        .filter(|a| is_legal(s, *a))
        .unwrap_or(Action::End)
}

pub static STEPS: &[Step] = &[
    Step {
        id: "welcome", title: "가운데땅 전투에 오신 것을 환영합니다",
        text: "이 전투에서는 영웅이 맞붙습니다. 위쪽의 «고블린 대왕»이 상대입니다.\n상대 영웅의 체력을 0으로 만들면 승리합니다.",
        focus: Focus::Hero(FOE), hint: "",
        wait: Wait::Tap,
    },
    Step {
        id: "my-hero", title: "나의 영웅",
        text: "아래쪽이 당신의 영웅 «아라곤»입니다. 오른쪽 아래 숫자가 체력입니다.\n체력이 0이 되면 패배합니다.",
        focus: Focus::Hero(ME), hint: "",
        wait: Wait::Tap,
    },
    Step {
        id: "hope", title: "희망",
        text: "카드를 내려면 «희망»을 씁니다. 매 턴 시작마다 희망이 최대치까지 차오르고, 최대치는 턴마다 1씩 늘어납니다(최대 10).\n지금은 희망이 1개입니다.",
        focus: Focus::Hope(ME), hint: "",
        wait: Wait::Tap,
    },
    Step {
        id: "hand", title: "손패",
        text: "아래의 카드들이 손패입니다. 카드 왼쪽 위 보석의 숫자가 «비용», 아래 두 숫자가 «공격력»과 «체력»입니다.\n카드를 누르면 크게 볼 수 있습니다.",
        focus: Focus::Hand, hint: "",
        wait: Wait::Tap,
    },
    Step {
        id: "play-soldier", title: "하수인 내기",
        text: "비용 1인 «곤도르 보병»을 끌어서 전장에 내려놓으세요.",
        focus: Focus::HandCard("gondor_soldier"), hint: "곤도르 보병을 전장으로 끌어다 놓으세요",
        wait: Wait::act(|s, a| plays(s, a, "gondor_soldier")),
    },
    Step {
        id: "sleep", title: "갓 나온 하수인은 잠듭니다",
        text: "전장에 나온 하수인은 «다음 턴부터» 공격할 수 있습니다.\n곤도르 보병은 «방패벽»을 가졌습니다. 상대는 방패벽 하수인부터 공격해야 합니다.",
        focus: Focus::Unit(ME, "gondor_soldier"), hint: "",
        wait: Wait::Tap,
    },
    Step {
        id: "end-1", title: "턴 종료",
        text: "이번 턴에 할 수 있는 일을 마쳤습니다. «턴 종료»를 눌러 상대에게 차례를 넘기세요.",
        focus: Focus::EndButton, hint: "턴 종료 버튼을 누르세요",
        wait: Wait::act(ends_turn),
    },
    Step {
        id: "foe-played", title: "상대의 하수인",
        text: "상대가 «고블린»을 냈습니다. 새 턴이 되어 희망이 2개로 늘었고, 카드를 1장 뽑았습니다.",
        focus: Focus::Unit(FOE, "goblin"), hint: "",
        wait: Wait::Tap,
    },
    Step {
        id: "attack", title: "공격",
        text: "이제 곤도르 보병이 공격할 수 있습니다. 보병을 끌어 «고블린»에게 놓으세요.\n공격하면 두 하수인이 서로의 공격력만큼 피해를 주고받습니다.",
        focus: Focus::Unit(ME, "gondor_soldier"), hint: "곤도르 보병을 끌어 고블린에게 놓으세요",
        wait: Wait::act(|s, a| matches!(a, Action::Attack { target, .. } if is_unit(s, Some(target), "goblin"))),
    },
    Step {
        id: "battlecry", title: "등장 효과",
        text: "고블린이 쓰러졌습니다! 보병은 피해를 1 입었습니다.\n이번엔 «성벽 궁수»를 내세요. 내려놓으면 «등장» 효과로 1의 피해를 줄 대상을 고릅니다. 상대 영웅을 노리세요.",
        focus: Focus::HandCard("wall_archer"), hint: "성벽 궁수를 내고, 화살로 고블린 대왕을 노리세요",
        wait: Wait::act(|s, a| plays(s, a, "wall_archer") && matches!(a, Action::Play { target: Some(Ref::Hero(FOE)), .. })),
    },
    Step {
        id: "end-2", title: "턴 종료",
        text: "희망을 모두 썼습니다. 턴을 넘기세요.",
        focus: Focus::EndButton, hint: "턴 종료 버튼을 누르세요",
        wait: Wait::act(ends_turn),
    },
    Step {
        id: "guard", title: "방패벽",
        text: "상대가 «모란논 경비대»를 냈습니다. 방패벽이 있는 동안에는 다른 하수인도, 영웅도 공격할 수 없습니다.\n방패벽을 먼저 무너뜨려야 합니다.",
        focus: Focus::Unit(FOE, "morannon_guard"), hint: "",
        wait: Wait::Tap,
    },
    Step {
        id: "spell", title: "주문",
        text: "주문은 전장에 남지 않고 효과만 냅니다. «엘베레스여!»를 끌어 올린 뒤 «모란논 경비대»를 고르세요. 3의 피해로 쓰러뜨립니다.",
        focus: Focus::HandCard("elbereth"), hint: "엘베레스여!로 모란논 경비대를 노리세요",
        wait: Wait::act(|s, a| plays(s, a, "elbereth") && matches!(a, Action::Play { target, .. } if is_unit(s, target, "morannon_guard"))),
    },
    Step {
        id: "face", title: "영웅 공격",
        text: "길이 열렸습니다! 보병과 궁수로 «고블린 대왕»을 직접 공격하세요.",
        focus: Focus::Hero(FOE), hint: "하수인을 끌어 고블린 대왕에게 놓으세요",
        wait: Wait::until(|_, a| matches!(a, Action::Attack { target: Ref::Hero(FOE), .. }), no_attacks_left),
    },
    Step {
        id: "end-3", title: "턴 종료",
        text: "좋습니다. 남은 희망 1개로 낼 카드가 없으니 턴을 넘기세요.",
        focus: Focus::EndButton, hint: "턴 종료 버튼을 누르세요",
        wait: Wait::act(ends_turn),
    },
    Step {
        id: "charge", title: "돌격",
        text: "상대 궁수가 아라곤에게 화살을 쏘았습니다.\n«로한 기병»은 «돌격» 하수인이라 나온 턴에 바로 공격할 수 있습니다. 내세요.",
        focus: Focus::HandCard("rohan_rider"), hint: "로한 기병을 전장에 내려놓으세요",
        wait: Wait::act(|s, a| plays(s, a, "rohan_rider")),
    },
    Step {
        id: "attack-free", title: "공격 대상 고르기",
        text: "모든 하수인으로 공격하세요. 상대 하수인을 처치해도 되고, 영웅을 노려도 됩니다.\n하수인을 남겨두면 다음 턴에 그 하수인이 공격해 옵니다.",
        focus: Focus::Row(ME), hint: "하수인을 끌어 공격하세요",
        wait: Wait::until(|_, a| matches!(a, Action::Attack { .. }), no_attacks_left),
    },
    Step {
        id: "end-4", title: "턴 종료",
        text: "남은 희망 1개로는 «렘바스»를 낼 수도 있습니다. 원하는 대로 하고 턴을 넘기세요.",
        focus: Focus::EndButton, hint: "렘바스를 쓰거나 턴을 넘기세요",
        wait: Wait::until(|s, a| a == Action::End || plays(s, a, "lembas"), |s| s.active != ME),
    },
    Step {
        id: "power", title: "영웅 능력",
        text: "영웅마다 한 턴에 한 번 쓸 수 있는 «영웅 능력»이 있습니다. 아라곤의 «왕의 손길»은 희망 2로 체력을 2 회복합니다.\n능력을 누른 뒤 아라곤을 고르세요.",
        focus: Focus::Power(ME), hint: "영웅 능력을 누르세요",
        wait: Wait::act(|_, a| matches!(a, Action::Power { .. })),
    },
    Step {
        id: "corruption", title: "타락",
        text: "일부 강력한 카드는 영웅에게 «타락»을 쌓습니다. 영웅 둘레의 붉은 고리가 타락입니다.\n타락이 10이 되면 영웅이 8의 피해를 받습니다. 힘에는 대가가 따릅니다.",
        focus: Focus::Hero(ME), hint: "",
        wait: Wait::Tap,
    },
    Step {
        id: "finish", title: "마무리",
        text: "이제 자유롭게 싸워 고블린 대왕을 쓰러뜨리세요!\n할 일을 마치면 턴 종료를 누르는 것을 잊지 마세요.",
        focus: Focus::Hero(FOE), hint: "",
        wait: Wait::Free,
    },
];
