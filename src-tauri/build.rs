fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos") {
        println!("cargo:rerun-if-changed=src/rollup.m");
        cc::Build::new()
            .file("src/rollup.m")
            .flag("-fobjc-arc")
            .compile("rollup");
    }
    tauri_build::build()
}
