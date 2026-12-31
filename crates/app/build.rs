//! Lists the bundled art, fonts and textures. Native builds carry the files; the web build fetches them.
use std::{env, fmt::Write, fs, path::Path};

fn main() {
    let root = Path::new(&env::var("CARGO_MANIFEST_DIR").unwrap()).join("../../apps/mobile/assets");
    let web = env::var("CARGO_CFG_TARGET_ARCH").unwrap() == "wasm32";
    let mut files = Vec::new();
    for dir in ["art", "ui", "tex", "fonts"] {
        println!("cargo:rerun-if-changed={}", root.join(dir).display());
        for f in fs::read_dir(root.join(dir)).unwrap() {
            let name = f.unwrap().file_name().into_string().unwrap();
            // this weight is only for the 1.x app
            if name == "NanumMyeongjo-Bold.ttf" { continue }
            if [".jpg", ".webp", ".ttf"].iter().any(|e| name.ends_with(e)) { files.push(format!("{dir}/{name}")) }
        }
    }
    files.sort();
    let mut out = String::from("pub static FILES: &[(&str, &[u8])] = &[\n");
    for f in &files {
        if web { writeln!(out, "({f:?}, &[]),") } else { writeln!(out, "({f:?}, include_bytes!({:?})),", root.join(f)) }.unwrap();
    }
    let credits: serde_json::Value = serde_json::from_slice(&fs::read(root.join("art/credits.json")).unwrap()).unwrap();
    let mono: Vec<_> = credits.as_object().unwrap().iter().filter(|(_, v)| v["mono"] == true).map(|(k, _)| k).collect();
    writeln!(out, "];\n/// Engravings and line drawings.\npub static MONO: &[&str] = &{mono:?};").unwrap();
    let text = |v: &serde_json::Value, k: &str| v[k].as_str().unwrap_or_default().to_string();
    let mut all: Vec<_> = credits.as_object().unwrap().iter().filter(|(k, _)| files.contains(&format!("art/{k}.jpg"))).map(|(k, v)| {
        let artist = text(v, "artist");
        (if artist.is_empty() { "작자 미상".into() } else { artist }, k.clone(), text(v, "title"), text(v, "license"), text(v, "source"))
    }).collect();
    all.sort();
    writeln!(out, "/// Picture, title, painter, licence, source; sorted by painter.\npub static CREDITS: &[(&str, &str, &str, &str, &str)] = &[").unwrap();
    for (artist, key, title, license, source) in all { writeln!(out, "({key:?}, {title:?}, {artist:?}, {license:?}, {source:?}),").unwrap() }
    writeln!(out, "];").unwrap();
    fs::write(Path::new(&env::var("OUT_DIR").unwrap()).join("files.rs"), out).unwrap();
}
