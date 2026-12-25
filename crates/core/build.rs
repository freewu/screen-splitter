fn main() {
    println!("cargo:rerun-if-changed=native/darwin.m");
    println!("cargo:rerun-if-env-changed=SCREEN_SPLITTER_VERSION");
    if let Ok(version) = std::env::var("SCREEN_SPLITTER_VERSION") {
        let version = version.trim().trim_start_matches('v').trim();
        if !version.is_empty() {
            println!("cargo:rustc-env=SCREEN_SPLITTER_VERSION={version}");
        }
    }
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos") {
        cc::Build::new()
            .file("native/darwin.m")
            .flag("-fobjc-arc")
            .flag("-DDARWIN")
            .flag("-framework")
            .flag("Cocoa")
            .flag("-framework")
            .flag("ApplicationServices")
            .flag("-framework")
            .flag("CoreGraphics")
            .compile("screen_splitter_darwin");
    }
}
