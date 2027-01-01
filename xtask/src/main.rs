//! `cargo xtask` builds the game for the browser and inlines the WebAssembly,
//! the JavaScript glue and the page into one file, dist/index.html.
//! `cargo xtask mac`, on a Mac, builds dist/Lantern Coast.app.
use std::{fs, path::Path, process::Command};

fn main() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    match std::env::args().nth(1).as_deref() {
        None => web(root),
        Some("mac") => mac(root),
        Some(other) => panic!("unknown task {other:?}; use no argument, or mac"),
    }
}

fn run(command: &mut Command) -> bool {
    command.status().unwrap_or_else(|e| panic!("could not run {command:?}: {e}")).success()
}

fn mac(root: &Path) {
    assert!(cfg!(target_os = "macos"), "the Mac app has to be built on a Mac");
    assert!(
        run(Command::new(env!("CARGO"))
            .current_dir(root)
            .env("MACOSX_DEPLOYMENT_TARGET", "11.0") // as in mac/Info.plist
            .args(["build", "--release", "--package", "lantern-coast"])),
        "build failed"
    );
    let app = root.join("dist/Lantern Coast.app");
    let (bin, res) = (app.join("Contents/MacOS"), app.join("Contents/Resources"));
    fs::create_dir_all(&bin).unwrap();
    fs::create_dir_all(&res).unwrap();
    fs::copy(root.join("mac/Info.plist"), app.join("Contents/Info.plist")).unwrap();
    fs::copy(root.join("mac/AppIcon.icns"), res.join("AppIcon.icns")).unwrap();
    fs::copy(root.join("target/release/lantern-coast"), bin.join("lantern-coast")).unwrap();
    // Signed for this Mac only; sharing it widely would need an Apple developer account.
    assert!(run(Command::new("codesign").args(["--force", "--sign", "-"]).arg(&app)), "signing failed");
    println!("Built {}", app.display());
}

fn web(root: &Path) {
    let ok = run(Command::new(env!("CARGO"))
        .current_dir(root)
        .args(["build", "--release", "--package", "lantern-coast", "--target", "wasm32-unknown-unknown"]));
    assert!(ok, "build failed; if the target is missing, run: rustup target add wasm32-unknown-unknown");

    let dist = root.join("dist");
    fs::create_dir_all(&dist).unwrap();
    let wasm = root.join("target/wasm32-unknown-unknown/release/lantern-coast.wasm");
    let read = |p: &str| fs::read_to_string(root.join(p)).unwrap();
    let html = read("web/index.html")
        .replace("/* miniquad */", &read("web/vendor/miniquad.js"))
        .replace("/* quad-snd */", &read("web/vendor/quad-snd.js"))
        .replace("/* host */", &read("web/host.js"))
        .replace("%WASM%", &base64(&fs::read(wasm).unwrap()));
    let out = dist.join("index.html");
    fs::write(&out, &html).unwrap();
    println!("Built {} ({:.1} KB)", out.display(), html.len() as f64 / 1024.0);
}

fn base64(bytes: &[u8]) -> String {
    const SET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len() * 4 / 3 + 4);
    for c in bytes.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        for i in 0..4 {
            out.push(if i <= c.len() { SET[(n >> (18 - 6 * i) & 63) as usize] as char } else { '=' });
        }
    }
    out
}
