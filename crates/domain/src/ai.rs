//! The computer opponent: tries every legal action on a copy of the game and keeps the best one.

use crate::card::Keyword;
use crate::game::{Action, apply_in_place, legal_actions};
use crate::rng::Rng;
use crate::state::{GameState, PlayerId, Unit, Winner, other};
use std::cmp::Ordering;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Difficulty { Easy, Normal, Hard }

const BEAM: usize = 3;

fn unit_value(u: &Unit) -> f64 {
    let (atk, hp, def) = (f64::from(u.atk), f64::from(u.hp), u.def());
    let mut v = atk + hp * 0.85 + 0.6;
    if u.has(Keyword::Guard) { v += 0.8 + hp * 0.15 }
    if u.has(Keyword::Ward) { v += 1.2 + atk * 0.3 }
    if u.has(Keyword::Stealth) { v += 0.8 }
    if u.has(Keyword::Poison) { v += 2.0 }
    if def.on_turn_end.is_some() || def.on_turn_start.is_some() { v += 2.0 }
    if def.on_death.is_some() { v += 1.0 }
    if u.stunned { v -= atk * 0.5 }
    v
}

/// Low health is disproportionately dangerous.
fn hero_value(toughness: i32) -> f64 {
    if toughness <= 0 { return -200.0 }
    let t = f64::from(toughness);
    t + 8.0 * ln(t)
}

/// How good the position is for `me`.
pub fn evaluate(s: &GameState, me: PlayerId) -> f64 {
    match s.winner {
        Some(Winner::Player(p)) if p == me => return 1e6,
        Some(Winner::Player(_)) => return -1e6,
        Some(Winner::Draw) => return -5e5,
        None => {}
    }
    let (a, b) = (&s.players[me], &s.players[other(me)]);
    let (a_tough, b_tough) = (a.hero.hp + a.hero.armor, b.hero.hp + b.hero.armor);
    let mut v = hero_value(a_tough);
    v -= hero_value(b_tough) * 1.15;
    for u in &a.board { v += unit_value(u) * 1.6 }
    for u in &b.board { v -= unit_value(u) * 1.7 }
    v += a.hand.len().min(8) as f64 - b.hand.len().min(8) as f64 * 0.6;
    v -= f64::from(a.corruption) * 0.45;
    v += f64::from(b.corruption) * 0.45;
    if let Some(l) = &a.location { v += f64::from(2 + l.turns_left) }
    if let Some(l) = &b.location { v -= f64::from(2 + l.turns_left) }

    // what the enemy can hit me with next turn
    let threat: i32 = b.board.iter().filter(|u| !u.stunned).map(|u| u.atk).sum();
    let guard: i32 = a.board.iter().filter(|u| u.has(Keyword::Guard)).map(|u| u.hp).sum();
    if (f64::from(threat) - f64::from(guard) * 0.5).max(0.0) >= f64::from(a_tough) { v -= 60.0 }
    // and what I can hit them with
    if a.board.iter().map(|u| u.atk).sum::<i32>() >= b_tough { v += 15.0 }
    v
}

fn after(s: &GameState, a: Action) -> GameState {
    let mut next = s.clone();
    apply_in_place(&mut next, a);
    next
}

fn best_first(x: f64, y: f64) -> Ordering { y.partial_cmp(&x).unwrap_or(Ordering::Equal) }

/// The best position reachable this turn within `depth` more actions.
fn look_ahead(s: &GameState, me: PlayerId, depth: usize) -> f64 {
    let now = evaluate(s, me);
    if depth == 0 || s.over() || s.active != me { return now }
    let mut next: Vec<_> = legal_actions(s).into_iter().filter(|a| *a != Action::End)
        .map(|a| { let n = after(s, a); let v = evaluate(&n, me); (n, v) })
        .collect();
    next.sort_by(|x, y| best_first(x.1, y.1));
    next.iter().take(BEAM).map(|(n, _)| look_ahead(n, me, depth - 1)).fold(now, f64::max)
}

struct Candidate { action: Action, next: GameState, value: f64 }

/// The next single action for the active player. `rng` only makes the easy opponent careless;
/// the other levels never use it.
pub fn choose_action(s: &GameState, level: Difficulty, rng: &mut Rng) -> Action {
    let me = s.active;
    let mut ranked: Vec<Candidate> = legal_actions(s).into_iter().filter(|a| *a != Action::End)
        .map(|action| {
            let next = after(s, action);
            let bias = match action {
                Action::Play { uid, .. } => s.players[me].hand.iter().find(|c| c.uid == uid).map_or(0.0, |c| c.card.def().ai_bias),
                _ => 0.0,
            };
            Candidate { action, value: evaluate(&next, me) + bias, next }
        })
        .collect();
    if ranked.is_empty() { return Action::End }

    // win if possible (the easy opponent sometimes misses it)
    for c in &ranked {
        if c.next.winner == Some(Winner::Player(me)) && (level != Difficulty::Easy || rng.unit() < 0.6) { return c.action }
    }
    if level == Difficulty::Easy && rng.unit() < 0.35 {
        let any: Vec<Action> = ranked.iter().map(|c| c.action)
            .filter(|a| !matches!(a, Action::Power { .. }) || rng.unit() < 0.5).collect();
        return rng.pick(&any).unwrap_or(Action::End);
    }

    ranked.sort_by(|x, y| best_first(x.value, y.value));
    let base = evaluate(s, me);
    let (mut best, mut best_value) = (Action::End, base + 0.05);
    let considered = if level == Difficulty::Hard { 8 } else { ranked.len() };
    for c in ranked.iter().take(considered) {
        let mut v = c.value;
        match level {
            Difficulty::Easy => v += (rng.unit() - 0.5) * 6.0,
            Difficulty::Normal => {}
            Difficulty::Hard => v = v.max(look_ahead(&c.next, me, 2) - 0.01),
        }
        if v > best_value { (best, best_value) = (c.action, v) }
    }
    // rather spend hope on something slightly bad than leave it unused
    if best == Action::End
        && let Some(c) = ranked.iter().find(|c| matches!(c.action, Action::Play { .. } | Action::Power { .. }))
        && c.value > base - 1.5
    {
        return c.action;
    }
    best
}

/// Natural logarithm of a whole number from 1 up (fdlibm). `f64::ln` may differ in the last bit
/// between platforms, and then the same game would not be played the same way everywhere.
fn ln(x: f64) -> f64 {
    const LN2_HI: f64 = 6.931_471_803_691_238e-1;
    const LN2_LO: f64 = 1.908_214_929_270_587_7e-10;
    const LG: [f64; 7] = [
        6.666_666_666_666_735e-1, 3.999_999_999_940_942e-1, 2.857_142_874_366_239e-1, 2.222_219_843_214_978_4e-1,
        1.818_357_216_161_805e-1, 1.531_383_769_920_937_3e-1, 1.479_819_860_511_658_6e-1,
    ];
    let bits = x.to_bits();
    let hx = ((bits >> 32) & 0xf_ffff) as i32;
    let i = (hx + 0x9_5f64) & 0x10_0000;
    let k = f64::from((bits >> 52) as i32 - 1023 + (i >> 20));
    let m = f64::from_bits((((hx | (i ^ 0x3ff0_0000)) as u64) << 32) | (bits & 0xffff_ffff));
    let f = m - 1.0;
    if f == 0.0 { return k * LN2_HI + k * LN2_LO }
    let s = f / (2.0 + f);
    let z = s * s;
    let w = z * z;
    let r = z * (LG[0] + w * (LG[2] + w * (LG[4] + w * LG[6]))) + w * (LG[1] + w * (LG[3] + w * LG[5]));
    if (hx - 0x6_147a) | (0x6_b851 - hx) > 0 {
        let half = 0.5 * f * f;
        k * LN2_HI - ((half - (s * (half + r) + k * LN2_LO)) - f)
    } else {
        k * LN2_HI - ((s * (f - r) - k * LN2_LO) - f)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 자연로그는_표준_함수와_같다() {
        for n in 1..=500 {
            let x = f64::from(n);
            assert!((ln(x) - x.ln()).abs() <= x.ln() * 3e-16, "ln({n})");
        }
    }
}
