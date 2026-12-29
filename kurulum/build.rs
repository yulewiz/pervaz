#[path = "../paket/simge.rs"]
mod simge;

fn main() {
    simge::ekle("kurulum");
    println!("cargo:rustc-link-arg-bin=kurulum=/MANIFEST:EMBED");
    println!("cargo:rustc-link-arg-bin=kurulum=/MANIFESTUAC:level='asInvoker' uiAccess='false'");
}
