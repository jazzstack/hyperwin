fn main() {
    tauri_build::build();

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        cc::Build::new()
            .file("msvc_shim.c")
            .opt_level(2)
            .compile("wv2shim_c");
    }
}
