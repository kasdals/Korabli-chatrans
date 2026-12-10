use std::env;
use std::fs;
use std::path::PathBuf;

fn main() {
    // ANGLE is only needed by the GUI (transparent OpenGL window). The CLI does
    // not link against it, so keep CLI-only builds free of binary payloads.
    if env::var_os("CARGO_FEATURE_GUI").is_none() {
        return;
    }

    println!("cargo:rerun-if-changed=vendor/angle/x64/libEGL.dll");
    println!("cargo:rerun-if-changed=vendor/angle/x64/libGLESv2.dll");

    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    // OUT_DIR = target/<profile>/build/chatrans-<hash>/out.
    // Put the ANGLE DLLs next to the executable so Windows' loader picks
    // them up before any system/third-party copy.
    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR"));
    let profile_dir = out_dir
        .ancestors()
        .nth(3)
        .expect("target profile directory")
        .to_path_buf();
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    for name in ["libEGL.dll", "libGLESv2.dll"] {
        let src = manifest_dir.join("vendor/angle/x64").join(name);
        let dst = profile_dir.join(name);
        fs::copy(&src, &dst)
            .unwrap_or_else(|e| panic!("copy {} -> {}: {e}", src.display(), dst.display()));
    }
}
