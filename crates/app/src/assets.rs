//! The bundled files, by path ("art/gimli.jpg").
use meb_render::raster::Font;
use std::{collections::HashMap, sync::{Mutex, OnceLock}};

include!(concat!(env!("OUT_DIR"), "/files.rs"));

/// Files handed over at run time: the web build carries none of its own.
static LOADED: Mutex<Option<HashMap<String, &'static [u8]>>> = Mutex::new(None);

pub fn get(path: &str) -> Option<&'static [u8]> {
    let i = FILES.binary_search_by(|f| f.0.cmp(path)).ok()?;
    if !FILES[i].1.is_empty() { return Some(FILES[i].1) }
    LOADED.lock().unwrap().as_ref()?.get(path).copied()
}

/// Kept for as long as the program runs.
pub fn put(path: String, bytes: Vec<u8>) { LOADED.lock().unwrap().get_or_insert_default().insert(path, bytes.leak()); }

pub fn exists(path: &str) -> bool { FILES.binary_search_by(|f| f.0.cmp(path)).is_ok() }
pub fn is_mono(art: &str) -> bool { MONO.contains(&art) }

pub struct Fonts { pub text: Font, pub bold: Font, pub number: Font }
pub const FONTS: [&str; 3] = ["fonts/NanumMyeongjo-Regular.ttf", "fonts/NanumMyeongjo-ExtraBold.ttf", "fonts/Cinzel.ttf"];

/// The files in [`FONTS`] must be there.
pub fn fonts() -> &'static Fonts {
    static ALL: OnceLock<Fonts> = OnceLock::new();
    ALL.get_or_init(|| {
        let [text, bold, number] = FONTS.map(|f| Font::new(get(f).expect("fonts are loaded first")));
        Fonts { text, bold, number: number.weight(700.0) }
    })
}
