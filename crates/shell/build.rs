//! Gives the Windows program its icon.
fn main() {
    println!("cargo:rerun-if-changed=desktop/icon.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") && cfg!(windows) {
        winresource::WindowsResource::new().set_icon("desktop/icon.ico").compile().expect("the icon is added");
    }
}
