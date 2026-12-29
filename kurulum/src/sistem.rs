use crate::sahip;
use kurulum::{AYAR, KALDIR, dosya, dosyalar, kilit};
use std::{
    env, fs, io,
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::Command,
    time::{Duration, Instant},
};
use windows::{
    Win32::{
        Foundation::*,
        System::{Com::*, Registry::*},
        UI::Shell::*,
    },
    core::{HSTRING, Interface, PCWSTR, w},
};

const KAYIT: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Pervaz");
const RUN: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
const IZIN: PCWSTR =
    w!("Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved\\Run");
const AD: PCWSTR = w!("Pervaz");

fn bilinen(id: &windows::core::GUID) -> io::Result<PathBuf> {
    unsafe {
        let p = SHGetKnownFolderPath(id, KF_FLAG_DEFAULT, None)?;
        let yol = PathBuf::from(p.to_hstring().to_os_string());
        CoTaskMemFree(Some(p.0 as _));
        Ok(yol)
    }
}
pub fn hedef() -> io::Result<PathBuf> {
    Ok(bilinen(&FOLDERID_LocalAppData)?.join(r"Programs\Pervaz"))
}
fn bekleme(kalan: Duration) -> io::Result<Duration> {
    if kalan.is_zero() {
        return Err(io::Error::new(io::ErrorKind::TimedOut, "Pervaz hâlâ açık."));
    }
    Ok(kalan.min(Duration::from_millis(100)))
}

fn kapat(d: &Path) -> io::Result<()> {
    let p = d.join("pervaz.exe");
    if dosya(&p)? {
        // --geri aynı yoldaki sürece WM_CLOSE gönderir ve bekçiyi devreden çıkarır.
        let son = Instant::now() + Duration::from_secs(8);
        let mut geri = Command::new(&p).current_dir(d).arg("--geri").spawn()?;
        loop {
            if let Some(s) = geri.try_wait()? {
                if !s.success() {
                    return Err(io::Error::other("Pervaz kapatılamadı."));
                }
                break;
            }
            match bekleme(son.saturating_duration_since(Instant::now())) {
                Ok(t) => std::thread::sleep(t),
                Err(e) => {
                    let _ = geri.kill();
                    return Err(e);
                }
            }
        }
        // Bekçi de aynı exe'yi kullanıyor.
        use std::os::windows::fs::OpenOptionsExt;
        loop {
            if fs::File::options()
                .write(true)
                .share_mode(0)
                .open(&p)
                .is_ok()
            {
                return Ok(());
            }
            std::thread::sleep(bekleme(son.saturating_duration_since(Instant::now()))?);
        }
    }
    Ok(())
}
fn eksik(r: WIN32_ERROR) -> io::Result<()> {
    if r != ERROR_FILE_NOT_FOUND && r != ERROR_PATH_NOT_FOUND {
        r.ok()?;
    }
    Ok(())
}
fn oku(dal: PCWSTR, ad: PCWSTR) -> io::Result<Option<String>> {
    let mut b = [0u16; 32768];
    let mut n = size_of_val(&b) as u32;
    let r = unsafe {
        RegGetValueW(HKEY_CURRENT_USER, dal, ad, RRF_RT_REG_SZ, None, Some(b.as_mut_ptr() as _), Some(&mut n))
    };
    eksik(r)?;
    if r.is_err() { return Ok(None); }
    let s = String::from_utf16(&b[..(n as usize / 2).saturating_sub(1)])
        .map_err(io::Error::other)?;
    Ok(Some(s))
}

fn ayni_konum(konum: Option<&str>, d: &Path) -> bool {
    konum.is_some_and(|s| sahip::ayni(Path::new(s), d))
}
pub fn kayitli(d: &Path) -> io::Result<bool> {
    Ok(ayni_konum(oku(KAYIT, w!("InstallLocation"))?.as_deref(), d))
}
fn kaydi_sil(d: &Path) -> io::Result<()> {
    if kayitli(d)? {
        unsafe { eksik(RegDeleteKeyW(HKEY_CURRENT_USER, KAYIT))?; }
    }
    Ok(())
}

// Yeni anahtar bizim. Eskiyse yeri bilinmeyen kaydı da koru.
fn kaydi_yaz(d: &Path, yerlestir: impl FnOnce() -> io::Result<()>) -> io::Result<()> {
    let mut h = HKEY::default();
    let mut tur = REG_CREATE_KEY_DISPOSITION::default();
    unsafe {
        RegCreateKeyExW(HKEY_CURRENT_USER, KAYIT, None, None, REG_OPTION_NON_VOLATILE,
            KEY_QUERY_VALUE | KEY_SET_VALUE, None, &mut h, Some(&mut tur)).ok()?;
    }
    let anahtar = unsafe { windows::core::Owned::new(h) };
    let yeni = tur == REG_CREATED_NEW_KEY;
    let bizim = yeni || kayitli(d)?;
    kaydi_guncelle(yeni, bizim, || unsafe {
        for (ad, v) in [
            ("InstallLocation", d.display().to_string()),
            ("UninstallString", format!("\"{}\" --kaldir", d.join(KALDIR).display())),
            ("DisplayIcon", format!("\"{}\",0", d.join("pervaz.exe").display())),
            ("DisplayVersion", env!("CARGO_PKG_VERSION").to_owned()),
            ("DisplayName", "Pervaz".to_owned()),
        ] {
            let b: Vec<_> = v.encode_utf16().chain([0]).collect();
            RegSetKeyValueW(*anahtar, None, &HSTRING::from(ad), REG_SZ.0,
                Some(b.as_ptr() as _), (b.len() * 2) as u32).ok()?;
        }
        Ok(())
    }, yerlestir, || kaydi_sil(d))
}
fn kaydi_guncelle(
    yeni: bool, bizim: bool, yaz: impl FnOnce() -> io::Result<()>,
    yerlestir: impl FnOnce() -> io::Result<()>, sil: impl FnOnce() -> io::Result<()>,
) -> io::Result<()> {
    if !bizim { return yerlestir(); }
    let sonuc = yaz().and_then(|_| yerlestir());
    if sonuc.is_err() && yeni { sil()?; }
    sonuc
}

// Yabancı kısayol sonradan kalksa da daha önce seçtiğimiz adı bul.
fn bizim_kisayollar(menu: &Path, exe: &Path) -> io::Result<Vec<PathBuf>> {
    let mut yollar = vec![];
    for g in fs::read_dir(menu)? {
        let g = g?;
        let ad = g.file_name().to_ascii_lowercase();
        let Some(ad) = ad.to_str() else { continue };
        let sayili = ad.strip_prefix("pervaz (").and_then(|s| s.strip_suffix(").lnk"))
            .and_then(|s| s.parse::<u32>().ok()).is_some_and(|n| n >= 2);
        if (ad == "pervaz.lnk" || sayili) && sahip::bizim(&g.path(), exe) {
            yollar.push(g.path());
        }
    }
    Ok(yollar)
}
fn kisayol_yeri(menu: &Path, exe: &Path) -> io::Result<PathBuf> {
    if let Some(yol) = bizim_kisayollar(menu, exe)?.pop() { return Ok(yol); }
    let mut yol = menu.join("Pervaz.lnk");
    for i in 2.. {
        match yol.symlink_metadata() {
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(yol),
            Err(e) => return Err(e),
            Ok(_) => yol = menu.join(format!("Pervaz ({i}).lnk")),
        }
    }
    unreachable!()
}
fn kisayolu_yaz(menu: &Path, d: &Path) -> io::Result<()> {
    use windows::Win32::Storage::FileSystem::MoveFileW;
    let exe = d.join("pervaz.exe");
    let yol = kisayol_yeri(menu, &exe)?;
    let gecici = menu.join(format!("Pervaz-{}.lnk", std::process::id()));
    fs::File::create_new(&gecici)?;
    let sonuc = (|| unsafe {
        let k: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
        k.SetPath(&HSTRING::from(exe.as_os_str()))?;
        k.SetWorkingDirectory(&HSTRING::from(d.as_os_str()))?;
        k.cast::<IPersistFile>()?.Save(&HSTRING::from(gecici.as_os_str()), true)?;
        if sahip::bizim(&yol, &exe) {
            fs::rename(&gecici, &yol)
        } else {
            MoveFileW(&HSTRING::from(gecici.as_os_str()), &HSTRING::from(yol.as_os_str()))?;
            Ok(())
        }
    })();
    if sonuc.is_err() { let _ = fs::remove_file(gecici); }
    sonuc
}
pub fn yukle(ilerle: impl FnMut(u32)) -> io::Result<()> {
    let _com = crate::com::Com::basla(COINIT_APARTMENTTHREADED)?;
    let d = hedef()?;
    kurulum::kur(
        &env::current_exe()?,
        &d,
        false,
        kayitli(&d)?,
        ilerle,
        || kapat(&d),
        || kaydi_yaz(&d, || kisayolu_yaz(&bilinen(&FOLDERID_Programs)?, &d)),
    )
}
pub fn ac() -> io::Result<()> {
    let d = hedef()?;
    Command::new(d.join("pervaz.exe")).current_dir(d).spawn()?;
    Ok(())
}

fn sil(yol: PathBuf) -> io::Result<()> {
    match fs::remove_file(yol) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        r => r,
    }
}
// Sırasıyla Run ve StartupApproved. Bozuk komut da mevcut kayıt sayılır.
fn acilis_temizligi(d: &Path, komut: Option<&str>, kayitli: bool) -> (bool, bool) {
    let bizim = komut.and_then(sahip::komut).is_some_and(|p| sahip::ayni(p, &d.join("pervaz.exe")));
    (bizim, bizim || (komut.is_none() && kayitli))
}

fn bitir(baslat: impl FnOnce() -> io::Result<()>, sil: impl FnOnce() -> io::Result<()>) -> io::Result<()> {
    baslat()?;
    sil()
}

pub fn kaldir(ayar: bool) -> io::Result<()> {
    let _com = crate::com::Com::basla(COINIT_APARTMENTTHREADED)?;
    let d = hedef()?;
    let ben = d.join(KALDIR);
    if !sahip::ayni(&env::current_exe()?, &ben) {
        return Err(io::Error::other("Kaldırıcı yanlış klasörde."));
    }
    let _kilit = kilit(&d)?;
    kapat(&d)?;
    let (run, izin) = acilis_temizligi(&d, oku(RUN, AD)?.as_deref(), kayitli(&d)?);
    unsafe {
        if run { eksik(RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN, AD))?; }
        if izin { eksik(RegDeleteKeyValueW(HKEY_CURRENT_USER, IZIN, AD))?; }
    }
    let exe = d.join("pervaz.exe");
    for yol in bizim_kisayollar(&bilinen(&FOLDERID_Programs)?, &exe)? {
        sahip::kisayol_sil(&yol, &exe)?;
    }
    for ad in crate::dil::hepsi("Windows çubuğunu geri getir") {
        sahip::kisayol_sil(&d.join(format!("{ad}.lnk")), &exe)?;
    }
    for ad in dosyalar().chain(["pervaz.log"]) {
        sil(d.join(ad))?;
    }
    ayarlari_kaldir(&d, ayar)?;
    bitir(|| temizligi_baslat(&d, &ben), || kaydi_sil(&d))
}

fn temizligi_baslat(d: &Path, ben: &Path) -> io::Result<()> {
    // Windows çalışan exe'yi kilitler. Yerleşik PowerShell yalnız bu işlemden
    // sonra kendi dosyamızı ve boşsa klasörü siler. Yol komuta katılmaz.
    Command::new(bilinen(&FOLDERID_System)?.join(r"WindowsPowerShell\v1.0\powershell.exe"))
        .creation_flags(0x08000000).current_dir(d.parent().unwrap())
        .env("PERVAZ_KALDIR",ben).env("PERVAZ_PID",std::process::id().to_string())
        .args(["-NoProfile","-NonInteractive","-Command",
            "Wait-Process -Id $env:PERVAZ_PID -ErrorAction SilentlyContinue; [IO.File]::Delete($env:PERVAZ_KALDIR); try { [IO.Directory]::Delete([IO.Path]::GetDirectoryName($env:PERVAZ_KALDIR), $false) } catch {}"])
        .spawn()?;
    Ok(())
}

fn ayarlari_kaldir(d: &Path, onay: bool) -> io::Result<()> {
    if onay {
        for ad in AYAR {
            sil(d.join(ad))?;
        }
    }
    Ok(())
}

#[test]
fn inceleme_sure_siniri() {
    assert_eq!(bekleme(Duration::from_secs(8)).unwrap(), Duration::from_millis(100));
    assert_eq!(bekleme(Duration::from_millis(3)).unwrap(), Duration::from_millis(3));
    assert_eq!(bekleme(Duration::ZERO).unwrap_err().kind(), io::ErrorKind::TimedOut);
}

#[test]
fn inceleme_kayit_silinemedi() {
    assert!(eksik(ERROR_ACCESS_DENIED).is_err());
    assert!(eksik(ERROR_FILE_NOT_FOUND).is_ok());
}

#[test]
fn ayarlar_yalniz_onayla_silinir() -> io::Result<()> {
    let d = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join(format!("ayar-{}", std::process::id()));
    fs::create_dir(&d)?;
    for ad in AYAR {
        fs::write(d.join(ad), ad)?;
    }
    fs::write(d.join("diger.txt"), "kalsın")?;
    ayarlari_kaldir(&d, false)?;
    for ad in AYAR {
        assert_eq!(fs::read_to_string(d.join(ad))?, ad);
    }
    ayarlari_kaldir(&d, true)?;
    for ad in AYAR {
        assert!(!d.join(ad).exists());
    }
    assert_eq!(fs::read_to_string(d.join("diger.txt"))?, "kalsın");
    fs::remove_file(d.join("diger.txt"))?;
    fs::remove_dir(d)
}

#[cfg(test)]
mod tests;
