//! Which release to offer. The shells fetch [`FEED`] and carry out the download.
use serde_json::Value;

/// GitHub's description of the newest release that is not a draft or a trial.
pub const FEED: &str = "https://api.github.com/repos/dongjay00/middle-earth-battle/releases/latest";
const HOME: &str = "https://github.com/dongjay00/middle-earth-battle/releases/";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Device { Android, Ios, Desktop, Web }
impl Device {
    pub const fn this() -> Self {
        if cfg!(target_os = "android") { Device::Android } else if cfg!(target_os = "ios") { Device::Ios } else if cfg!(target_arch = "wasm32") { Device::Web } else { Device::Desktop }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Release {
    pub version: String,
    pub url: String,
    /// Where the signature is, for devices that do not check who made an app themselves.
    pub signature: Option<String>,
    /// The app can put this in place itself; otherwise `url` is a page for the player.
    pub installs: bool,
}

/// How the file for this kind of computer ends.
pub const DESKTOP: &str = if cfg!(target_os = "macos") { "-macos-arm64" } else if cfg!(windows) { "-windows-x64.exe" } else { "-linux-x64" };

/// What is signed: the file, and which file of which version it is, so that a genuine old one cannot pass for a new one.
pub fn signed(version: &str, name: &str, file: &[u8]) -> Vec<u8> { [version.as_bytes(), b"\n", name.as_bytes(), b"\n", file].concat() }

/// "v2.0.1" → (2, 0, 1, true). A trial ("2.0.1-beta") comes before the version itself.
fn number(v: &str) -> Option<(u32, u32, u32, bool)> {
    let (v, trial) = v.trim_start_matches('v').split_once('-').map_or((v.trim_start_matches('v'), false), |x| (x.0, true));
    let mut n = v.split('.').map(|x| x.parse().ok());
    let all = (n.next()??, n.next()??, n.next()??, !trial);
    n.next().is_none().then_some(all)
}

/// The release in `feed`, if it is newer than `current` and has something for this device.
pub fn newer(feed: &str, current: &str, device: Device) -> Option<Release> {
    let v: Value = serde_json::from_str(feed).ok()?;
    let version = v["tag_name"].as_str()?.trim_start_matches('v').to_string();
    if v["draft"] == true || v["prerelease"] == true || number(&version)? <= number(current)? { return None }
    let asset = |end: &str| v["assets"].as_array()?.iter().filter_map(|a| a["browser_download_url"].as_str()).find(|u| u.ends_with(end)).map(String::from);
    let page = || v["html_url"].as_str().map(String::from);
    let (url, signature, installs) = match device {
        Device::Android => (asset(".apk")?, None, true),
        Device::Ios => (asset(".ipa").and_then(|_| page())?, None, false),
        Device::Desktop => match (asset(DESKTOP), asset(&format!("{DESKTOP}.sig"))) {
            (Some(file), Some(sig)) => (file, Some(sig), true),
            _ => (page()?, None, false),
        },
        Device::Web => return None,
    };
    (url.starts_with(HOME) && signature.as_ref().is_none_or(|s| s.starts_with(HOME))).then_some(Release { version, url, signature, installs })
}
