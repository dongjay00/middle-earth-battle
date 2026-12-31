//! Names of rule terms, as printed on cards.
use meb_domain::{CardDef, CardKind, Faction, Keyword, Tribe};

pub fn tribe(t: Tribe) -> &'static str {
    use Tribe::*;
    match t {
        Man => "인간", Elf => "요정", Dwarf => "난쟁이", Hobbit => "호빗", Wizard => "마법사", Orc => "오크", Uruk => "우루크하이",
        Troll => "트롤", Wraith => "망령", Beast => "야수", Ent => "엔트", Spirit => "혼령", Dragon => "용", Goblin => "고블린", Spider => "거미",
    }
}
pub fn faction(f: Faction) -> &'static str {
    use Faction::*;
    match f {
        Gondor => "곤도르 · 로한", Elves => "요정", Mordor => "모르도르", Isengard => "아이센가드", Dwarves => "에레보르", Shire => "샤이어",
        Neutral => "중립", Shadow => "어둠",
    }
}
/// What the plaque at the foot of a card says.
pub fn plaque(c: &CardDef) -> &'static str {
    match c.kind {
        CardKind::Unit { .. } => c.tribe.map_or(faction(c.faction), tribe),
        CardKind::Spell => "주문",
        CardKind::Location { .. } => "지형",
    }
}
pub fn keyword(k: Keyword) -> (&'static str, &'static str) {
    match k {
        Keyword::Guard => ("방패벽", "적은 방패벽을 가진 하수인부터 공격해야 합니다."),
        Keyword::Charge => ("돌격", "소환된 턴에 바로 공격할 수 있습니다."),
        Keyword::Rush => ("기습", "소환된 턴에 적 하수인을 공격할 수 있습니다."),
        Keyword::Ward => ("가호", "처음 받는 피해를 무시합니다."),
        Keyword::Stealth => ("은신", "공격하기 전까지 적의 대상으로 지정되지 않습니다."),
        Keyword::Poison => ("모르굴 독", "이 하수인에게 피해를 입은 하수인은 처치됩니다."),
    }
}

/// Wraps the rule terms of a card's text in «…».
pub fn marked(text: &str) -> String {
    const TERMS: [&str; 12] = ["방패벽", "돌격", "기습", "가호", "은신", "모르굴 독", "등장:", "유언:", "지형", "타락", "발굴", "대열"];
    let mut out = String::new();
    let mut rest = text;
    while let Some(c) = rest.chars().next() {
        let n = match TERMS.iter().find(|t| rest.starts_with(**t)) {
            Some(t) => { out.push('«'); out.push_str(t); out.push('»'); t.len() }
            None => { out.push(c); c.len_utf8() }
        };
        rest = &rest[n..];
    }
    out
}

/// File-name part of an enum: `Gondor` → `gondor`.
pub fn slug(v: impl std::fmt::Debug) -> String { format!("{v:?}").to_lowercase() }

#[cfg(test)]
mod tests {
    #[test]
    fn 카드_문구의_규칙_낱말만_강조한다() {
        assert_eq!(super::marked("방패벽. 등장: 체력을 2 회복"), "«방패벽». «등장:» 체력을 2 회복");
    }
}
