// Mete el icono dentro del .exe.
fn main() {
    println!("cargo:rerun-if-changed=assets/icono.res");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let raiz = std::env::var("CARGO_MANIFEST_DIR").unwrap();
        println!("cargo:rustc-link-arg-bins={raiz}/assets/icono.res");
    }
}
