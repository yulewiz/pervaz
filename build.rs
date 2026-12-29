// Klasör tuşları başka bir pencerenin içinde saydam durur; Windows buna yalnız kendini "Windows 10 için" diye tanıtan programda izin verir.
#[path = "paket/simge.rs"]
mod simge;

fn main() {
    simge::ekle("pervaz");
    println!("cargo:rerun-if-changed=pervaz.manifest");
    let y = std::path::Path::new(&std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("pervaz.manifest");
    println!("cargo:rustc-link-arg-bins=/MANIFEST:EMBED");
    println!("cargo:rustc-link-arg-bins=/MANIFESTINPUT:{}", y.display());
}
