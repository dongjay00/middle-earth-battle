//! The device side of the game. Each platform opens a surface, keeps the time and forwards the pointer; what is on
//! the screen comes from `meb-app`.
mod pace;
pub use pace::Pace;

#[cfg(target_os = "android")]
mod android;
#[cfg(target_os = "ios")]
mod ios;
#[cfg(target_arch = "wasm32")]
mod web;

use meb_app::{App, Screen, Start, menu::Place};
use meb_app::out::Out;
use meb_render::Gpu;
use std::collections::VecDeque;

/// The game together with its frame statistics and the requests the device has not carried out yet.
pub struct Host {
    pub app: App,
    pub pace: Pace,
    out: VecDeque<Out>,
    /// What goes with the request handed out last (see `Out::text`).
    pub text: String,
}

impl Host {
    pub fn new(gpu: Gpu, screen: Screen, saved: &str, start: Start, seed: u32) -> Self {
        Host { app: App::new(gpu, screen, saved, start, seed), pace: Pace::default(), out: VecDeque::new(), text: String::new() }
    }

    /// `clock` gives milliseconds.
    pub fn frame(&mut self, clock: impl Fn() -> f64) {
        let now = clock();
        self.app.frame(now);
        self.pace.push(now, clock());
        self.out.extend(self.app.take_out());
    }
    /// 0 down, 1 move, 2 up, 3 taken away by the system, 4 the other mouse button.
    pub fn pointer(&mut self, kind: u32, x: f32, y: f32, touch: bool) {
        match kind { 0 => self.app.press(x, y, touch), 1 => self.app.moved(x, y, touch), 2 => self.app.release(x, y), 4 => self.app.secondary(x, y), _ => self.app.cancel() }
    }
    pub fn poll(&mut self) -> Option<Out> {
        let o = self.out.pop_front()?;
        self.text = o.text().into();
        Some(o)
    }
    pub fn report(&mut self) -> String { format!("{} | {}", self.app.describe(), self.pace.take()) }
}

/// What to show first, by name: a page of the menus, "tutorial", or a chapter's id. The menu if there is no name.
pub fn start(name: &str) -> Start {
    match name {
        "" | "menu" => Start::Menu,
        "tutorial" => Start::Tutorial,
        "versus" => Start::Page(Place::Versus),
        "decks" => Start::Page(Place::Decks),
        "collection" => Start::Page(Place::Collection),
        "credits" => Start::Page(Place::Credits),
        "story" => Start::Page(Place::Story),
        id => Start::Chapter(id.into()),
    }
}
