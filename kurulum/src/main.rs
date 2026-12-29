#![windows_subsystem = "windows"]
// Pervaz ile aynı diller; açılışta Windows'un dili seçilir
#[allow(dead_code)]
#[path = "../../src/dil.rs"]
mod dil;
#[path = "../../src/com.rs"]
mod com;
mod pencere;
mod resim;
mod sahip;
mod sistem;
use std::{env, ffi::OsString, io, path::Path};

fn calis(exe: &Path, a: &[OsString]) -> io::Result<()> {
    match a {
        [k, p] if k == "--sessiz" && !p.is_empty() => kurulum::kur(
            exe,
            Path::new(p),
            true,
            sistem::kayitli(Path::new(p))?,
            |_| {},
            || unreachable!(),
            || unreachable!(),
        ),
        [k, p] if k == "--resim" && !p.is_empty() => resim::resimler(Path::new(p)),
        [k] if k == "--kaldir" => pencere::goster(true),
        [] => pencere::goster(
            exe.file_name()
                .is_some_and(|s| s.eq_ignore_ascii_case(kurulum::KALDIR)),
        ),
        _ => Err(io::Error::other("Geçersiz seçenek.")),
    }
}
fn main() -> io::Result<()> {
    dil::sec(0);
    calis(
        &env::current_exe()?,
        &env::args_os().skip(1).collect::<Vec<_>>(),
    )
}

#[test]
#[ignore]
fn ekranlar() {
    calis(
        Path::new(""),
        &["--resim".into(), "../target/surum/resim".into()],
    )
    .unwrap();
}

#[test]
#[ignore]
fn sessiz() {
    let p = Path::new("../target/surum");
    calis(
        &p.join("Pervaz-Kur.exe"),
        &["--sessiz".into(), p.join("deneme").into()],
    )
    .unwrap();
    let sonuc = p.join("deneme");
    assert_eq!(
        std::fs::read_dir(&sonuc).unwrap().count(),
        kurulum::dosyalar().count()
    );
    for ad in kurulum::dosyalar() {
        if ad == "LICENSE" {
            // paketteki lisansta başkalarından gelen parçalar da yazar
            let oku = |y: &str| std::fs::read_to_string(y).unwrap();
            let beklenen = oku("../LICENSE").trim_end().to_owned() + "\n" + &oku("../paket/UCUNCU.txt");
            assert_eq!(std::fs::read_to_string(sonuc.join(ad)).unwrap(), beklenen);
            continue;
        }
        let kaynak = match ad {
            "pervaz.exe" => Path::new("../target/release/pervaz.exe").to_owned(),
            _ => p.join("veri").join(ad),
        };
        let mut a = std::fs::File::open(kaynak).unwrap();
        let mut b = std::fs::File::open(sonuc.join(ad)).unwrap();
        let mut kalan = a.metadata().unwrap().len();
        assert_eq!(kalan, b.metadata().unwrap().len(), "{ad}");
        use std::io::Read;
        let mut x = vec![0; 1024 * 1024];
        let mut y = x.clone();
        while kalan > 0 {
            let n = kalan.min(x.len() as u64) as usize;
            a.read_exact(&mut x[..n]).unwrap();
            b.read_exact(&mut y[..n]).unwrap();
            assert!(x[..n] == y[..n], "{ad}");
            kalan -= n as u64;
        }
    }
}
