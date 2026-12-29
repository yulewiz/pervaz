// MSVC .res biçiminde RT_ICON ve RT_GROUP_ICON. rc.exe gerekmez.
fn kaynak(b: &mut Vec<u8>, tur: u16, id: u16, veri: &[u8]) {
    b.extend((veri.len() as u32).to_le_bytes());
    b.extend(32u32.to_le_bytes());
    for x in [0xffff, tur, 0xffff, id, 0, 0, 0x1030, 0, 0, 0, 0, 0] {
        b.extend(x.to_le_bytes());
    }
    b.extend(veri);
    b.resize(b.len().next_multiple_of(4), 0);
}

pub fn ekle(ad: &str) {
    let png = include_bytes!("../gorsel/fitil.png");
    let mut res = vec![0; 32];
    res[4] = 32;
    res[8..10].fill(255);
    res[12..14].fill(255);
    kaynak(&mut res, 3, 1, png);
    // 256 × 256, RGBA, simge kimliği 1.
    let mut grup = vec![0, 0, 1, 0, 1, 0, 0, 0, 0, 0, 1, 0, 32, 0];
    grup.extend((png.len() as u32).to_le_bytes());
    grup.extend(1u16.to_le_bytes());
    kaynak(&mut res, 14, 1, &grup);
    let p = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap()).join("fitil.res");
    std::fs::write(&p, res).unwrap();
    println!("cargo:rustc-link-arg-bin={ad}={}", p.display());
}
