//! Desktop sound. A computer without a sound device plays the game in silence.
use meb_app::out::{Mood, Out, Sfx};
use rodio::{Decoder, DeviceSinkBuilder, MixerDeviceSink, Player, Source};
use std::io::Cursor;

macro_rules! wav { ($n:literal) => { include_bytes!(concat!("../../../apps/mobile/assets/sfx/", $n, ".wav")) }; }

fn effect(s: Sfx) -> &'static [u8] {
    use Sfx::*;
    match s {
        Click => wav!("click"), Draw => wav!("draw"), Play => wav!("play"), Summon => wav!("summon"), Spell => wav!("spell"), Whoosh => wav!("whoosh"),
        Hit => wav!("hit"), BigHit => wav!("bigHit"), Block => wav!("block"), Heal => wav!("heal"), Death => wav!("death"), Buff => wav!("buff"),
        Fire => wav!("fire"), Shadow => wav!("shadow"), Arrow => wav!("arrow"), Horn => wav!("horn"), Corruption => wav!("corruption"),
        Victory => wav!("victory"), Defeat => wav!("defeat"), Page => wav!("page"),
    }
}

pub struct Sound { out: Option<MixerDeviceSink>, music: Option<(Mood, Player)> }

impl Sound {
    pub fn open() -> Self { Sound { out: DeviceSinkBuilder::open_default_sink().ok(), music: None } }

    pub fn play(&mut self, o: Out) {
        let Some(dev) = &self.out else { return };
        match o {
            Out::Sound(s, v) => if let Ok(d) = Decoder::new(Cursor::new(effect(s))) { dev.mixer().add(d.amplify(v)) },
            Out::Music(Mood::Silence) => self.music = None,
            Out::Music(m) if self.music.as_ref().is_none_or(|x| x.0 != m) => {
                let (file, volume): (&'static [u8], f32) = match m { Mood::Calm | Mood::Silence => (wav!("music_calm"), 0.85), Mood::Battle => (wav!("music_battle"), 0.7) };
                let Ok(d) = Decoder::new(Cursor::new(file)) else { return };
                let p = Player::connect_new(dev.mixer());
                p.append(d.repeat_infinite().amplify(volume));
                self.music = Some((m, p)); // the one before stops when it is dropped
            }
            _ => {}
        }
    }
}
