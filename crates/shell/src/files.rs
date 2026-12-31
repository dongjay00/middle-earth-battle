//! The save file and the browser.
use std::{env, fs, path::PathBuf, process::Command};

/// ~/Library/Application Support, %APPDATA%, or ~/.local/share.
fn file() -> Option<PathBuf> {
    let home = || env::var_os("HOME").map(PathBuf::from);
    let base = if cfg!(target_os = "macos") { home()?.join("Library/Application Support") }
        else if cfg!(windows) { env::var_os("APPDATA")?.into() }
        else { env::var_os("XDG_DATA_HOME").map(PathBuf::from).or_else(|| Some(home()?.join(".local/share")))? };
    Some(base.join("middle-earth-battle").join("data.json"))
}

pub fn load() -> String { file().and_then(|f| fs::read_to_string(f).ok()).unwrap_or_default() }

/// Written beside the old file and then moved over it, so that a crash cannot leave half a file.
pub fn save(data: &str) {
    let write = || -> Option<()> {
        let f = file()?;
        fs::create_dir_all(f.parent()?).ok()?;
        let new = f.with_extension("new");
        fs::write(&new, data).ok()?;
        fs::rename(new, f).ok()
    };
    if write().is_none() { eprintln!("could not save") }
}

pub fn browse(url: &str) {
    if !url.starts_with("https://") { return }
    let (program, args): (&str, &[&str]) = if cfg!(target_os = "macos") { ("open", &[]) } else if cfg!(windows) { ("rundll32", &["url.dll,FileProtocolHandler"]) } else { ("xdg-open", &[]) };
    let _ = Command::new(program).args(args).arg(url).spawn();
}
