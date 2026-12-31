//! What the game asks of the device it runs on.

/// In the order of [`Sfx::FILES`]; the shells refer to sounds by number.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum Sfx {
    Click, Draw, Play, Summon, Spell, Whoosh, Hit, BigHit, Block, Heal, Death, Buff, Fire, Shadow, Arrow, Horn,
    Corruption, Victory, Defeat, Page,
}
impl Sfx {
    pub const FILES: [&str; 20] = [
        "click", "draw", "play", "summon", "spell", "whoosh", "hit", "bigHit", "block", "heal", "death", "buff", "fire", "shadow",
        "arrow", "horn", "corruption", "victory", "defeat", "page",
    ];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum Haptic { Light, Medium, Heavy, Good, Bad }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum Mood { Calm, Battle, Silence }

#[derive(Clone, Debug, PartialEq)]
pub enum Out {
    Sound(Sfx, f32), Haptic(Haptic), Music(Mood),
    /// Keep this text for the next start.
    Save(String),
    /// Open a web page.
    Link(String),
    /// Let the player edit this text, and hand it back with `App::answer`.
    Ask(String),
    /// The back button at the top of the menus: leave the app.
    Leave,
    /// Fetch the new version at this address, and tell `App::progress` how it goes.
    Update(String),
    /// Put the fetched version in place; the app may end here.
    Install,
}

impl Out {
    /// (kind, which, volume), for the shells that are not written in Rust.
    pub fn code(&self) -> (u32, u32, f32) {
        match self {
            Out::Sound(s, v) => (0, *s as u32, *v),
            Out::Haptic(h) => (1, *h as u32, 1.0),
            Out::Music(m) => (2, *m as u32, 1.0),
            Out::Save(_) => (3, 0, 1.0),
            Out::Link(_) => (4, 0, 1.0),
            Out::Ask(_) => (5, 0, 1.0),
            Out::Leave => (6, 0, 1.0),
            Out::Update(_) => (7, 0, 1.0),
            Out::Install => (8, 0, 1.0),
        }
    }
    /// What goes with a save, a link or a question.
    pub fn text(&self) -> &str { match self { Out::Save(t) | Out::Link(t) | Out::Ask(t) | Out::Update(t) => t, _ => "" } }
}
