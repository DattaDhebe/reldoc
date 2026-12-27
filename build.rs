fn main() {
    // The timestamp in a Windows PE executable otherwise depends on link time.
    println!("cargo:rerun-if-changed=build.rs");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        match std::env::var("CARGO_CFG_TARGET_ENV").as_deref() {
            Ok("gnu") => println!("cargo:rustc-link-arg-bin=reldoc=-Wl,--no-insert-timestamp"),
            Ok("msvc") => println!("cargo:rustc-link-arg-bin=reldoc=/Brepro"),
            _ => {}
        }
    }
}
