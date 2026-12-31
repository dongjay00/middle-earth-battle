//! Replaces the running program with a newer one that carries our signature.
use ed25519_dalek::{Signature, VerifyingKey};
use meb_app::update::{FEED, Release, signed};
use std::{env, fs, io::{self, Read}, path::{Path, PathBuf}, process::Command, sync::mpsc::{Receiver, Sender, channel}, thread, time::Duration};

/// The other half is outside the repository; see crates/shell/desktop/build.sh.
const KEY: &str = include_str!("../desktop/update.pub");
const LARGEST: u64 = 300 << 20;

pub enum News { Feed(String), Progress(i32) }
pub struct Updater { tx: Sender<News>, rx: Receiver<News> }

type Res<T> = Result<T, Box<dyn std::error::Error + Send + Sync>>;

impl Updater {
    /// Ask for the newest release. Without a network nothing happens.
    pub fn look() -> Self {
        let (tx, rx) = channel();
        if let Some(exe) = exe() { let _ = fs::remove_file(beside(&exe, "old")); }
        let t = tx.clone();
        thread::spawn(move || {
            let url = trial().map_or(FEED.into(), |t| format!("{t}/latest.json"));
            if let Ok(f) = get(&url, 1 << 20, |_| {}) { let _ = t.send(News::Feed(String::from_utf8_lossy(&f).into())); }
        });
        Updater { tx, rx }
    }
    pub fn poll(&self) -> Option<News> { self.rx.try_recv().ok() }

    pub fn fetch(&self, r: Release) {
        let t = self.tx.clone();
        thread::spawn(move || {
            let done = fetch(&r, |p| { let _ = t.send(News::Progress(p)); });
            if let Err(e) = &done { eprintln!("update: {e}") }
            let _ = t.send(News::Progress(if done.is_ok() { 100 } else { -1 }));
        });
    }

    /// Put the fetched program in place and start it. True: this one should end.
    pub fn install(&self) -> bool {
        let done = exe().ok_or_else(|| io::Error::other("no path")).and_then(|exe| {
            swap(&exe)?;
            Command::new(&exe).spawn()
        });
        if let Err(e) = &done { eprintln!("update: {e}"); let _ = self.tx.send(News::Progress(-1)); }
        done.is_ok()
    }
}

/// For trying it out: a folder on a server to use in place of GitHub. The signature is still needed.
fn trial() -> Option<String> { env::var("MEB_NEWS").ok() }
fn exe() -> Option<PathBuf> { env::current_exe().ok()?.canonicalize().ok() }
fn beside(exe: &Path, end: &str) -> PathBuf { let mut n = exe.file_name().unwrap_or_default().to_os_string(); n.push("."); n.push(end); exe.with_file_name(n) }

fn get(url: &str, largest: u64, mut told: impl FnMut(i32)) -> Res<Vec<u8>> {
    let agent: ureq::Agent = ureq::Agent::config_builder().timeout_connect(Some(Duration::from_secs(10))).timeout_recv_body(Some(Duration::from_secs(600))).build().into();
    let mut r = agent.get(url).header("User-Agent", "game-updater").call()?;
    let size = r.body().content_length().unwrap_or(0);
    if size > largest { return Err("too large".into()) }
    let mut from = r.body_mut().as_reader().take(largest);
    let (mut all, mut buf, mut last) = (Vec::with_capacity(size as usize), vec![0; 1 << 16], -1);
    loop {
        let n = from.read(&mut buf)?;
        if n == 0 { break }
        all.extend_from_slice(&buf[..n]);
        let p = (all.len() as u64 * 99 / size.max(all.len() as u64)) as i32;
        if size > 0 && p != last { last = p; told(p) }
    }
    Ok(all)
}

fn fetch(r: &Release, told: impl FnMut(i32)) -> Res<()> {
    let name = |u: &str| u.rsplit('/').next().unwrap_or_default().to_string();
    let at = |u: &str| trial().map_or(u.to_string(), |t| format!("{t}/{}", name(u)));
    let sig = get(&at(r.signature.as_ref().ok_or("no signature")?), 1 << 10, |_| {})?;
    let file = get(&at(&r.url), LARGEST, told)?;
    if !genuine(KEY, &r.version, &name(&r.url), &file, &String::from_utf8_lossy(&sig)) { return Err("the signature is wrong".into()) }
    let new = beside(&exe().ok_or("no path")?, "new");
    fs::write(&new, &file)?;
    #[cfg(unix)]
    fs::set_permissions(&new, std::os::unix::fs::PermissionsExt::from_mode(0o755))?;
    Ok(())
}

fn hex<const N: usize>(s: &str) -> Option<[u8; N]> {
    let s = s.trim();
    if s.len() != N * 2 || !s.is_ascii() { return None }
    let mut v = [0; N];
    for (i, b) in v.iter_mut().enumerate() { *b = u8::from_str_radix(&s[i * 2..i * 2 + 2], 16).ok()? }
    Some(v)
}

fn genuine(key: &str, version: &str, name: &str, file: &[u8], sig: &str) -> bool {
    let (Some(k), Some(s)) = (hex(key).and_then(|k| VerifyingKey::from_bytes(&k).ok()), hex(sig)) else { return false };
    k.verify_strict(&signed(version, name, file), &Signature::from_bytes(&s)).is_ok()
}

/// A running program cannot be overwritten everywhere, but it can be moved aside.
fn swap(exe: &Path) -> io::Result<()> {
    let (new, old) = (beside(exe, "new"), beside(exe, "old"));
    fs::metadata(&new)?;
    let _ = fs::remove_file(&old);
    fs::rename(exe, &old)?;
    fs::rename(&new, exe).inspect_err(|_| { let _ = fs::rename(&old, exe); })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ed25519_dalek::{Signer, SigningKey};

    fn text(b: &[u8]) -> String { b.iter().map(|b| format!("{b:02x}")).collect() }

    #[test]
    fn 우리가_서명한_바로_그_파일과_버전만_받아들인다() {
        let k = SigningKey::from_bytes(&[7; 32]);
        let public = text(k.verifying_key().as_bytes());
        let sig = text(&k.sign(&signed("2.0.1", "game", b"file")).to_bytes());
        let ok = |v, n, f: &[u8], s: &str| genuine(&public, v, n, f, s);
        assert!(ok("2.0.1", "game", b"file", &format!("{sig}\n")));
        assert!(!ok("2.0.1", "game", b"filf", &sig), "바뀐 파일");
        assert!(!ok("2.0.2", "game", b"file", &sig), "옛 파일을 새 버전이라고 할 때");
        assert!(!ok("2.0.1", "game.exe", b"file", &sig), "다른 컴퓨터용 파일");
        assert!(!ok("2.0.1", "game", b"file", "") && !ok("2.0.1", "game", b"file", &"0".repeat(128)));
        assert!(!genuine(KEY, "2.0.1", "game", b"file", &sig), "다른 사람의 키");
    }

    #[test]
    fn 저장소의_공개_키를_읽을_수_있다() { assert!(hex(KEY).and_then(|k| VerifyingKey::from_bytes(&k).ok()).is_some()) }

    #[test]
    fn 바꾸지_못하면_원래_프로그램이_남는다() {
        let dir = env::temp_dir().join(format!("meb-swap-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let exe = dir.join("game");
        fs::write(&exe, "1").unwrap();
        assert!(swap(&exe).is_err());
        assert_eq!(fs::read(&exe).unwrap(), b"1");
        fs::write(beside(&exe, "new"), "2").unwrap();
        swap(&exe).unwrap();
        assert_eq!(fs::read(&exe).unwrap(), b"2");
        fs::remove_dir_all(dir).unwrap();
    }
}
