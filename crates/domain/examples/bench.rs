//! How long the rules and the hard AI take: cargo run --release -p meb-domain --example bench

use meb_domain::ai::{Difficulty, choose_action};
use meb_domain::deck::DECKS;
use meb_domain::{Rng, Setup, apply, create};
use std::time::{Duration, Instant};

fn show(name: &str, mut v: Vec<Duration>) {
    v.sort();
    let at = |p: f64| v[((v.len() - 1) as f64 * p) as usize].as_secs_f64() * 1e3;
    println!("{name}: p50 {:.4}  p99 {:.4}  max {:.4} ms  ({} moves)", at(0.5), at(0.99), at(1.0), v.len());
}

fn main() {
    let (mut think, mut act) = (Vec::new(), Vec::new());
    for a in DECKS {
        for b in DECKS {
            let mut s = create(&Setup::new([a.hero(), b.hero()], [a.cards(), b.cards()], 77)).0;
            while !s.over() {
                let t = Instant::now();
                let x = choose_action(&s, Difficulty::Hard, &mut Rng(0));
                think.push(t.elapsed());
                let t = Instant::now();
                std::hint::black_box(apply(&mut s, x));
                act.push(t.elapsed());
            }
        }
    }
    show("hard AI", think);
    show("apply + snapshots", act);
}
