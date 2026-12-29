use super::*;
use crate::AYAR;
use std::path::PathBuf;
struct Ornek {
    kok: PathBuf,
    hedef: PathBuf,
    paket: PathBuf,
    veri: PathBuf,
}
impl Drop for Ornek {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.kok).unwrap();
    }
}
impl Ornek {
    fn yeni() -> Self {
        let kok = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join(format!(
                "sinama-{}-{:?}",
                std::process::id(),
                std::thread::current().id()
            ));
        fs::create_dir(&kok).unwrap();
        let hedef = kok.join("Eski sürüm");
        let veri = kok.join("veri");
        let paket = kok.join("paket");
        fs::create_dir(&hedef).unwrap();
        fs::create_dir(&veri).unwrap();
        for ad in VERI {
            fs::write(veri.join(ad), ad).unwrap();
        }
        fs::write(veri.join(VERI[0]), vec![23; BLOK + 583]).unwrap();
        fs::write(kok.join("stub"), b"MZ").unwrap();
        fs::write(kok.join("exe"), "yeni").unwrap();
        fs::write(kok.join("lisans"), "MIT").unwrap();
        Self {
            kok,
            hedef,
            paket,
            veri,
        }
    }
    fn yaz(&self) -> io::Result<()> {
        yaz(
            &self.kok.join("stub"),
            &self.kok.join("exe"),
            &self.veri,
            &self.kok.join("lisans"),
            &self.paket,
        )
    }
    fn ac(&self) -> io::Result<()> {
        kur(
            &self.paket,
            &self.hedef,
            true,
            false,
            |_| {},
            || panic!(),
            || panic!(),
        )
    }
}
#[test]
fn gidis_donus_ve_ayarlar() {
    let o = Ornek::yeni();
    o.yaz().unwrap();
    let (d, _) = dizin(&mut File::open(&o.paket).unwrap()).unwrap();
    for v in &d[1..=VERI.len()] {
        assert_eq!(v.parcalar.iter().map(|x| x.0 as u64).sum::<u64>(), v.boy);
    }
    for ad in AYAR {
        fs::write(o.hedef.join(ad), [0, 255, 42]).unwrap();
    }
    fs::write(o.hedef.join("pervaz.exe"), "eski").unwrap();
    o.ac().unwrap();
    for ad in VERI {
        assert_eq!(
            fs::read(o.veri.join(ad)).unwrap(),
            fs::read(o.hedef.join(ad)).unwrap()
        );
    }
    assert!(!o.hedef.join(KALDIR).exists());
    kur(&o.paket, &o.hedef, false, false, |_| {}, || Ok(()), || Ok(())).unwrap();
    for ad in AYAR {
        assert_eq!(fs::read(o.hedef.join(ad)).unwrap(), [0, 255, 42]);
    }
    assert_eq!(fs::read(o.hedef.join(KALDIR)).unwrap(), b"MZ");
    assert_eq!(fs::read(o.hedef.join("pervaz.exe")).unwrap(), b"yeni");
}
#[test]
fn yabanci_klasore_dokunma() -> io::Result<()> {
    let o = Ornek::yeni();
    o.yaz()?;
    let dosya = o.hedef.join(VERI[0]);
    fs::write(&dosya, "kalsın")?;
    let sahne = o.hedef.join(".pervaz-kur");
    fs::create_dir(&sahne)?;
    File::create_new(sahne.join("PERVAZ01"))?;
    assert_eq!(o.ac().unwrap_err().kind(), io::ErrorKind::InvalidInput);
    assert_eq!(fs::read_to_string(&dosya)?, "kalsın");
    assert!(sahne.join("PERVAZ01").is_file());
    assert_eq!(fs::read_dir(&o.hedef)?.count(), 2);
    // Kaldırma kaydı var, program dosyası eksik.
    kur(&o.paket, &o.hedef, false, true, |_| {}, || Ok(()), || Ok(()))?;
    assert_eq!(fs::read(o.hedef.join("pervaz.exe"))?, b"yeni");
    Ok(())
}

#[test]
fn ayarlari_kalan_yeniden_kurar() -> io::Result<()> {
    let o = Ornek::yeni();
    o.yaz()?;
    for ad in AYAR { fs::write(o.hedef.join(ad), "kalsın")?; }
    let kaldirici = o.hedef.join(KALDIR);
    fs::write(&kaldirici, "başka program")?;
    assert_eq!(o.ac().unwrap_err().kind(), io::ErrorKind::InvalidInput);
    fs::write(&kaldirici, "MZ .pervaz-kilit")?;
    let yabanci = o.hedef.join("notlar.txt");
    fs::write(&yabanci, "kalsın")?;
    assert_eq!(o.ac().unwrap_err().kind(), io::ErrorKind::InvalidInput);
    fs::remove_file(yabanci)?;
    o.ac()?;
    for ad in AYAR { assert_eq!(fs::read_to_string(o.hedef.join(ad))?, "kalsın"); }
    Ok(())
}

#[test]
fn kesilen_ilk_kurulum_surer() -> io::Result<()> {
    let o = Ornek::yeni();
    o.yaz()?;
    // Dosyaların yarısı yerine konmuşken elektrik gitti.
    let sahne = o.hedef.join(".pervaz-kur");
    let yedek = sahne.join("yedek");
    fs::create_dir_all(&yedek)?;
    for ad in ["PERVAZ01", "yedek/geri"] { File::create_new(sahne.join(ad))?; }
    for (i, ad) in [KALDIR].into_iter().chain(dosyalar()).enumerate() {
        File::create_new(yedek.join(format!("{ad}.yok")))?;
        fs::write(if i < 4 { o.hedef.join(ad) } else { sahne.join(ad) }, "yarım")?;
    }
    o.ac()?;
    assert_eq!(fs::read(o.hedef.join("pervaz.exe"))?, b"yeni");
    assert!(!sahne.exists() && !o.hedef.join(KALDIR).exists());
    Ok(())
}

#[test]
fn bos_ve_yeni_klasore_kur() -> io::Result<()> {
    let mut o = Ornek::yeni();
    o.yaz()?;
    o.ac()?;
    o.hedef = o.kok.join("yeni");
    o.ac()
}

#[test]
fn yazmadan_once_tum_hedefleri_denetle() -> io::Result<()> {
    let o = Ornek::yeni();
    o.yaz()?;
    fs::write(o.hedef.join("pervaz.exe"), "eski")?;
    fs::create_dir(o.hedef.join(KALDIR))?;
    assert_eq!(kur(&o.paket, &o.hedef, false, false, |_| panic!(), || panic!(), || panic!())
        .unwrap_err().kind(), io::ErrorKind::InvalidInput);
    assert_eq!(fs::read_dir(&o.hedef)?.count(), 2);
    Ok(())
}

#[test]
fn dosya_ve_klasor_baglanti_olamaz() {
    use windows::Win32::Storage::FileSystem::*;
    let (d, b) = (FILE_ATTRIBUTE_DIRECTORY.0, FILE_ATTRIBUTE_REPARSE_POINT.0);
    assert!(uygun(FILE_ATTRIBUTE_ARCHIVE.0, false));
    assert!(uygun(d, true));
    assert!(!uygun(FILE_ATTRIBUTE_ARCHIVE.0 | b, false));
    assert!(!uygun(d | b, true));
    assert!(!uygun(d, false));
}

#[test]
fn yonlendirmeyi_izleme() -> io::Result<()> {
    let mut o = Ornek::yeni();
    o.yaz()?;
    let asil = o.hedef.clone();
    o.hedef = o.kok.join("bağ");
    // Junction için sembolik bağlantı ayrıcalığı gerekmez.
    let sonuc = std::process::Command::new("powershell.exe")
        .env("PERVAZ_DENEME", &o.hedef).env("PERVAZ_HEDEF", &asil)
        .args(["-NoProfile", "-NonInteractive", "-Command",
            "New-Item -ItemType Junction -Path $env:PERVAZ_DENEME -Target $env:PERVAZ_HEDEF -ErrorAction Stop | Out-Null"])
        .status()?;
    assert!(sonuc.success());
    assert_eq!(o.ac().unwrap_err().kind(), io::ErrorKind::InvalidInput);
    assert_eq!(fs::read_dir(&asil)?.count(), 0);
    // AppData'sını başka diske taşımış olan da kurabilsin.
    o.hedef.push("alt");
    o.ac()?;
    assert_eq!(fs::read(asil.join("alt").join("pervaz.exe"))?, b"yeni");
    fs::remove_dir(o.kok.join("bağ"))?;
    Ok(())
}

#[test]
fn bozuk_paket() {
    let o = Ornek::yeni();
    o.yaz().unwrap();
    let veri = fs::read(&o.paket).unwrap();
    for i in [0, 4, veri.len() - 48, veri.len() - 1] {
        let mut bozuk = veri.clone();
        bozuk[i] ^= 1;
        fs::write(&o.paket, bozuk).unwrap();
        assert!(o.ac().is_err());
        assert_eq!(fs::read_dir(&o.hedef).unwrap().count(), 0);
    }
    fs::write(&o.paket, &veri[..25]).unwrap();
    assert!(o.ac().is_err());
}
#[test]
fn izin_listesi() {
    let o = Ornek::yeni();
    fs::write(o.veri.join("ayar.txt"), "girme").unwrap();
    assert!(o.yaz().is_err());
}
#[test]
fn yetersiz_yer() {
    assert!(yer(1_200_000, 100_000_000).is_err());
    assert!(yer(120_000_000, 100_000_000).is_ok());
}
#[test]
fn kayit_hatasinda_geri_al() {
    let o = Ornek::yeni();
    o.yaz().unwrap();
    fs::write(o.hedef.join("pervaz.exe"), "eski").unwrap();
    let r = kur(
        &o.paket,
        &o.hedef,
        false,
        false,
        |_| {},
        || Ok(()),
        || Err(io::Error::other("kesildi")),
    );
    assert!(r.is_err());
    assert_eq!(fs::read(o.hedef.join("pervaz.exe")).unwrap(), b"eski");
    assert_eq!(fs::read_dir(&o.hedef).unwrap().count(), 1);
}
#[test]
fn yarida_kesilen_degisim() {
    let o = Ornek::yeni();
    let s = o.hedef.join(".pervaz-kur");
    fs::create_dir(&s).unwrap();
    File::create_new(s.join("PERVAZ01")).unwrap();
    fs::write(o.hedef.join(VERI[0]), "eski").unwrap();
    fs::write(o.hedef.join("pervaz.exe"), "eski program").unwrap();
    for ad in &VERI[..3] {
        fs::write(s.join(ad), "yeni").unwrap();
    }
    // Dördüncü dosyanın taşınması başarısız. Bir sonraki girişte toparla.
    assert!(degistir(&o.hedef, &s, true, || panic!()).is_err());
    assert_eq!(fs::read(o.hedef.join(VERI[0])).unwrap(), b"yeni");
    toparla(&o.hedef, &s).unwrap();
    assert_eq!(fs::read(o.hedef.join(VERI[0])).unwrap(), b"eski");
    assert_eq!(
        fs::read(o.hedef.join("pervaz.exe")).unwrap(),
        b"eski program"
    );
    assert_eq!(fs::read_dir(&o.hedef).unwrap().count(), 2);
}
