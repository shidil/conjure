fn main() {
    // AXIsProcessTrusted (used by src/accessibility.rs) lives in the
    // ApplicationServices umbrella framework. objc2-app-kit may transitively
    // pull it in, but link it explicitly for robustness — a redundant framework
    // link is harmless, a missing one is a confusing link error.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos") {
        println!("cargo:rustc-link-lib=framework=ApplicationServices");
    }
}
