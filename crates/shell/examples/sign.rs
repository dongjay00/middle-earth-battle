//! sign <key file> new                      make a key; prints the public half
//! sign <key file> <version> <file>...      write <file>.sig beside each file
#[cfg(any(target_arch = "wasm32", target_os = "android", target_os = "ios"))]
fn main() {}

#[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
fn main() {
    use ed25519_dalek::{Signer, SigningKey};
    use std::{env, fs, io::{Read, Write}, path::Path};
    let text = |b: &[u8]| -> String { b.iter().map(|b| format!("{b:02x}")).collect() };
    let args: Vec<String> = env::args().skip(1).collect();
    let [key, what, files @ ..] = &args[..] else { panic!("sign <key file> new | <version> <file>...") };
    if what == "new" {
        let mut seed = [0; 32];
        fs::File::open("/dev/urandom").and_then(|mut f| f.read_exact(&mut seed)).expect("random numbers");
        // create_new: never over an existing key
        let mut o = fs::OpenOptions::new();
        o.write(true).create_new(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut o, 0o600);
        writeln!(o.open(key).expect("a new file"), "{}", text(&seed)).expect("the key is written");
        println!("{}", text(SigningKey::from_bytes(&seed).verifying_key().as_bytes()));
        return;
    }
    let s = fs::read_to_string(key).expect("the key");
    let mut seed = [0; 32];
    for (i, b) in seed.iter_mut().enumerate() { *b = u8::from_str_radix(&s[i * 2..i * 2 + 2], 16).expect("a key of 64 hex digits") }
    let k = SigningKey::from_bytes(&seed);
    for f in files {
        let name = Path::new(f).file_name().expect("a file").to_string_lossy();
        let sig = k.sign(&meb_app::update::signed(what, &name, &fs::read(f).expect("the file")));
        fs::write(format!("{f}.sig"), text(&sig.to_bytes()) + "\n").expect("the signature is written");
    }
}
