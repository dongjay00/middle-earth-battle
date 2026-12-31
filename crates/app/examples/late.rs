//! What still has to be baked once a battle has begun, and how long it takes.
use meb_app::{battle::{Battle, Config}, layout::Layout, paint::Canvas, sprites::Sprites};
use meb_domain::{Rng, Setup, ai::{Difficulty, choose_action}, deck::DECKS};
use meb_render::Frame;
use std::{collections::HashSet, time::Instant};

fn main() {
    let px: f32 = std::env::args().nth(1).map_or(3.0, |v| v.parse().unwrap());
    let l = Layout::new(860.0, 0.0, 0.0);
    for seed in 1..4u32 {
        let (a, b) = (&DECKS[seed as usize], &DECKS[seed as usize + 1]);
        let mut b = Battle::new(Config::new(Setup::new([a.hero(), b.hero()], [a.cards(), b.cards()], seed), Difficulty::Normal), l.clone());
        let mut s = Sprites::new(px, l.clone());
        let mut todo = b.pictures();
        let t = Instant::now();
        while !todo.is_empty() { s.prepare(&mut todo) }
        println!("== seed {seed}: {} pictures in {} ms, {} layers", s.len(), t.elapsed().as_millis(), s.atlas.layer_count());
        s.atlas.pending.clear();
        let mut had: HashSet<_> = s.keys().cloned().collect();
        let mut rng = Rng(seed);
        let mut slow = Vec::new();
        for _ in 0..60 * 600 {
            b.update(1.0 / 60.0);
            if b.over.is_some() { break }
            if b.my_turn() { let a = choose_action(&b.real, Difficulty::Easy, &mut rng); b.dispatch(a); }
            let mut f = Frame::default();
            let t = Instant::now();
            b.draw(&mut Canvas { f: &mut f, s: &mut s });
            let ms = t.elapsed().as_secs_f32() * 1000.0;
            let new: Vec<_> = s.keys().filter(|k| !had.contains(k)).cloned().collect();
            if !new.is_empty() { slow.push((ms, format!("{new:?}"))); had.extend(new) }
            s.atlas.pending.clear();
        }
        println!("{} frames with new pictures, {} layers at the end", slow.len(), s.atlas.layer_count());
        slow.sort_by(|a, b| b.0.total_cmp(&a.0));
        for (ms, k) in slow.iter().take(9) { println!("{ms:6.2} ms  {}", k.chars().take(170).collect::<String>()) }
    }
}
