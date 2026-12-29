use super::*;
use std::cell::Cell;

#[test]
fn kayit_yalniz_bizimse_degissin() -> io::Result<()> {
    let d = Path::new(r"C:\Bu kopya");
    for (yeni, yer, degissin) in [
        (true, None, true), (false, None, false), (false, Some(r"C:\Başka"), false),
        (false, Some(r"c:\BU KOPYA\"), true),
    ] {
        let yazildi = Cell::new(false);
        let bizim = yeni || ayni_konum(yer, d);
        kaydi_guncelle(yeni, bizim, || { yazildi.set(true); Ok(()) },
            || { assert_eq!(yazildi.get(), degissin); Ok(()) }, || panic!())?;
        let mut silindi = false;
        assert!(kaydi_guncelle(yeni, bizim, || Ok(()), || Err(io::Error::other("kesildi")),
            || { silindi = true; Ok(()) }).is_err());
        assert_eq!(silindi, yeni);
    }
    Ok(())
}

#[test]
fn temizlik_baslamadan_kayit_silinmez() -> io::Result<()> {
    assert!(bitir(|| Err(io::Error::other("başlamadı")), || panic!()).is_err());
    let basladi = Cell::new(false);
    let mut silindi = false;
    bitir(|| { basladi.set(true); Ok(()) }, || { silindi = basladi.get(); Ok(()) })?;
    assert!(silindi);
    Ok(())
}

#[test]
fn acilis_izni_sahibinde_kalir() {
    let d = Path::new(r"C:\Bu kopya");
    for kurulu in [false, true] {
        for (komut, bizim) in [(None, false), (Some(""), false),
            (Some(r#""C:\başka yer\pervaz.exe" --geri"#), false),
            (Some(r#""c:\BU kopya\PERVAZ.EXE" --gizle"#), true)] {
            let (run, izin) = acilis_temizligi(d, komut, kurulu);
            assert_eq!(run, bizim);
            assert_eq!(izin, bizim || (kurulu && komut.is_none()));
        }
    }
}

struct Deneme(PathBuf);
impl Drop for Deneme {
    fn drop(&mut self) { fs::remove_dir_all(&self.0).unwrap(); }
}

#[test]
fn kisayol_cakismasi_ve_guncelleme() -> io::Result<()> {
    let _com = crate::com::Com::basla(COINIT_APARTMENTTHREADED)?;
    let yol = Path::new(env!("CARGO_MANIFEST_DIR")).join("target")
        .join(format!("menü-{}", std::process::id()));
    fs::create_dir(&yol)?;
    let t = Deneme(yol);
    let menu = t.0.as_path();
    let d = menu.join("Bu kopya");
    fs::create_dir(&d)?;
    let exe = d.join("pervaz.exe");
    let diger = menu.join("pervaz.exe");
    fs::write(&exe, "biz")?;
    fs::write(&diger, "başka")?;
    let ilk = menu.join("Pervaz.lnk");
    let bozuk = menu.join("Pervaz (2).lnk");
    let bizim = menu.join("Pervaz (3).lnk");
    kisayolu_yaz(menu, menu)?;
    assert!(sahip::bizim(&ilk, &diger));
    let once = fs::read(&ilk)?;
    fs::write(&bozuk, "kalsın")?;
    kisayolu_yaz(menu, &d)?;
    assert_eq!(fs::read(&ilk)?, once);
    assert_eq!(fs::read_to_string(&bozuk)?, "kalsın");
    assert!(sahip::bizim(&bizim, &exe));
    let eski = menu.join("Eski dil.lnk");
    fs::rename(&ilk, &eski)?;
    let yedek = menu.join("yedek.lnk");
    fs::hard_link(&bizim, &yedek)?;
    fs::remove_file(&bozuk)?;
    kisayolu_yaz(menu, &d)?;
    assert!(!ilk.exists());
    assert_eq!(bizim_kisayollar(menu, &exe)?, [bizim.clone()]);
    fs::write(&yedek, "önceki")?;
    assert!(sahip::bizim(&bizim, &exe));
    sahip::kisayol_sil(&eski, &exe)?;
    assert_eq!(fs::read(&eski)?, once);
    sahip::kisayol_sil(&bizim, &exe)?;
    assert!(!bizim.exists());
    Ok(())
}
