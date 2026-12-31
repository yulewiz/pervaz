#![windows_subsystem = "windows"]
mod ajan;
mod ayar;
mod ayarlar;
mod baslat;
mod bildirim;
mod bluetooth;
mod cizim;
mod codex;
mod com;
mod cubuk;
mod dil;
#[cfg(test)]
mod dil_deneme;
mod duzen;
mod duzenler;
mod ekran;
mod fitil;
mod guvence;
mod isci;
mod isik;
mod kablosuz;
mod kenar;
mod klavye;
mod klasor;
mod limit;
mod menu;
mod olay;
mod onizleme;
mod panel;
mod pano;
mod parlaklik;
mod pencereler;
mod pil;
mod sahne;
#[path = "../kurulum/src/sahip.rs"]
mod sahip;
mod sistem;
mod sekme;
mod serit;
mod seshalka;
mod tani;
mod tarayici;
mod tepsi;
mod tus;
mod uygses;
mod yuk;
mod video;

use std::io::Write;
use windows::Win32::Foundation::{ERROR_ALREADY_EXISTS, GetLastError};
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::HiDpi::*;
use windows::core::w;

/// Programın yanındaki küçük kayıt dosyası. 200 KB'ı geçince baştan başlar.
pub fn kayit(s: &str) {
    let Some(y) = std::env::current_exe().ok().map(|e| e.with_file_name("pervaz.log")) else { return };
    let buyuk = std::fs::metadata(&y).is_ok_and(|m| m.len() > 200_000);
    let f = std::fs::OpenOptions::new().create(true).write(true).append(!buyuk).truncate(buyuk).open(y);
    if let Ok(mut f) = f {
        let t = unsafe { windows::Win32::System::SystemInformation::GetLocalTime() };
        let _ = writeln!(f, "{:02}.{:02} {:02}:{:02}:{:02}.{:03} {s}", t.wDay, t.wMonth, t.wHour, t.wMinute, t.wSecond, t.wMilliseconds);
    }
}

/// Dosyayı yanına yazıp yerine koyar: öbür ekranın çubuğu yarım yazılmış hâlini okumaz.
pub fn dosya_yaz(y: &std::path::Path, t: &str) -> std::io::Result<()> {
    static KILIT: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _k = KILIT.lock().unwrap_or_else(|e| e.into_inner());
    dosya_yaz_(y, t, 8)
}

/// Kapanışta yalnız ana çubuğun yazdığı dosya için kilit ve yeniden deneme beklenmez.
fn dosya_yaz_(y: &std::path::Path, t: &str, tekrar: usize) -> std::io::Result<()> {
    let g = y.with_extension("yeni");
    std::fs::write(&g, t)?;
    // dosya o anda başkasında açıksa biraz beklenir. Olmazsa eskisi sağlam kalır, yarım dosya bırakılmaz.
    let mut r = std::fs::rename(&g, y);
    for _ in 0..tekrar { if r.is_ok() { break; } std::thread::sleep(std::time::Duration::from_millis(25)); r = std::fs::rename(&g, y); }
    if r.is_err() { let _ = std::fs::remove_file(&g); }
    r
}

/// "Windows çubuğunu geri getir" kısayolu hep bu kopyayı göstersin; klasör taşınınca kendini düzeltir.
fn kurtarma_kisayolu() {
    use windows::Win32::System::Com::*;
    use windows::Win32::UI::Shell::{IShellLinkW, ShellLink};
    use windows::core::{HSTRING, Interface};
    let Ok(exe) = std::env::current_exe() else { return };
    let ad = dil::c("Windows çubuğunu geri getir");
    let y = exe.with_file_name(format!("{ad}.lnk"));
    let r = (|| -> windows::core::Result<bool> {
        unsafe {
            let _com = com::Com::basla(COINIT_APARTMENTTHREADED)?;
            for a in dil::hepsi("Windows çubuğunu geri getir").filter(|a| *a != ad) {
                let eski = exe.with_file_name(format!("{a}.lnk"));
                if !sahip::ayni(&eski, &y) { let _ = sahip::kisayol_sil(&eski, &exe); }
            }
            if sahip::bizim(&y, &exe) { return Ok(false); }
            let k: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
            k.SetPath(&HSTRING::from(exe.as_os_str()))?;
            k.SetArguments(w!("--geri"))?;
            if let Some(d) = exe.parent() { k.SetWorkingDirectory(&HSTRING::from(d.as_os_str()))?; }
            k.cast::<IPersistFile>()?.Save(&HSTRING::from(y.as_os_str()), true)?;
            Ok(true)
        }
    })();
    match r { Ok(true) => kayit("kurtarma kisayolu yazildi"), Ok(false) => {} Err(e) => kayit(&format!("kurtarma kisayolu yazilamadi: {:08x}", e.code().0)) }
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let var = |s: &str| a.iter().any(|x| x == s);
    match a.first().map(String::as_str) {
        // paketlerken: bütün kitaplıklar bulundu, program açılabiliyor
        Some("--sina") => return,
        Some("--bekci") => return guvence::bekci(a.get(1).and_then(|p| p.parse().ok()).unwrap_or(0)),
        Some("--geri") => { guvence::kapattir(); kayit(&format!("elle geri getirildi: {}", guvence::geri_getir())); klasor::eski_haline(); return guvence::alani_onar(); }
        _ => {}
    }
    std::panic::set_hook(Box::new(|p| kayit(&format!("COKTU: {}", p.location().map_or("yeri bilinmiyor".into(), |y| format!("{}:{}", y.file().rsplit(['/', '\\']).next().unwrap_or(""), y.line()))))));
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let tek = CreateMutexW(None, true, w!("Pervaz.Tek"));
        if tek.is_err() || GetLastError() == ERROR_ALREADY_EXISTS {
            return kayit("zaten acik, ikinci kopya kapandi");
        }
        dil::sec(ayar::Ayar::oku().dil);
        if a.is_empty() { std::thread::spawn(|| { kurtarma_kisayolu(); sistem::acilis_duzelt(); }); }
        olay::DENEME.store(var("--deneme"), std::sync::atomic::Ordering::Relaxed);
        if let Err(e) = cubuk::calis(var("--gizle"), var("--don")) {
            kayit(&format!("HATA: {:08x}", e.code().0));
        }
        klasor::kapat();
        guvence::kapaniyor();
        guvence::geri_getir();
    }
}

#[test]
fn dosya_yerine_konur() {
    let y = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target").join(format!("pervaz-deneme-{}.txt", std::process::id()));
    dosya_yaz(&y, "bir").unwrap();
    dosya_yaz(&y, "iki").unwrap();
    assert_eq!((std::fs::read_to_string(&y).unwrap().as_str(), y.with_extension("yeni").exists()), ("iki", false));
    let _ = std::fs::remove_file(y);
}
