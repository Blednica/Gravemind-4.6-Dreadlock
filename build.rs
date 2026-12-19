fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") { return; }
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() != Ok("msvc") {
        panic!("GRAVEMIND Windows manifest requires the MSVC target");
    }
    let level = if std::env::var_os("CARGO_FEATURE_ELEVATED").is_some() { "requireAdministrator" } else { "asInvoker" };
    println!("cargo:rustc-link-arg-bin=gravemind=/MANIFEST:EMBED");
    println!("cargo:rustc-link-arg-bin=gravemind=/MANIFESTUAC:level='{level}' uiAccess='false'");
}
