// Bağlı ekranlar ve üstlerindeki çubuklar. Her ekranın çubuğu aynı programda kendi yolunda yürür,
// ayarları ve sabitlenenleri ortaktır.
use std::sync::Mutex;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::UI::HiDpi::*;
use windows::Win32::UI::WindowsAndMessaging::*;

pub type Ad = [u16; 32];
#[derive(Clone, Copy)]
pub struct Ekran { pub mon: HMONITOR, pub ad: Ad, pub ana: bool, pub r: RECT, pub alan: RECT }

fn bilgi(mon: HMONITOR) -> Option<Ekran> {
    let mut m = MONITORINFOEXW::default();
    m.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
    unsafe { GetMonitorInfoW(mon, &mut m as *mut _ as _) }.as_bool().then(|| Ekran { mon, ad: m.szDevice, ana: m.monitorInfo.dwFlags & 1 != 0, r: m.monitorInfo.rcMonitor, alan: m.monitorInfo.rcWork })
}
pub fn hepsi() -> Vec<Ekran> {
    unsafe extern "system" fn topla(m: HMONITOR, _: HDC, _: *mut RECT, l: LPARAM) -> windows::core::BOOL {
        unsafe { (*(l.0 as *mut Vec<Ekran>)).extend(bilgi(m)); }
        true.into()
    }
    let mut l: Vec<Ekran> = vec![];
    unsafe { let _ = EnumDisplayMonitors(None, None, Some(topla), LPARAM(&mut l as *mut _ as isize)); }
    l
}
/// Adı verilmezse ana ekran. Yan çubuğun ekranı çıkarıldıysa ya da ana ekran olduysa bulunmaz.
pub fn bul(ad: Option<Ad>) -> Option<Ekran> {
    match ad {
        None => bilgi(unsafe { MonitorFromPoint(POINT::default(), MONITOR_DEFAULTTOPRIMARY) }),
        Some(a) => hepsi().into_iter().find(|e| e.ad == a && !e.ana),
    }
}
pub fn olcek(mon: HMONITOR) -> f32 {
    let (mut x, mut y) = (96, 96);
    unsafe { let _ = GetDpiForMonitor(mon, MDT_EFFECTIVE_DPI, &mut x, &mut y); }
    x as f32 / 96.0
}
/// Windows'un ekrana verdiği numara
pub fn numara(mon: HMONITOR) -> Option<u32> { String::from_utf16_lossy(&bilgi(mon)?.ad).trim_end_matches('\0').rsplit(|c: char| !c.is_ascii_digit()).next()?.parse().ok() }
pub fn penceresinin(h: HWND) -> HMONITOR { unsafe { MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST) } }

/// Açık çubuklar: girdi penceresi (henüz yoksa 0) ve ekranı. Ana ekranınki adsızdır.
static ACIK: Mutex<Vec<(isize, Option<Ad>)>> = Mutex::new(vec![]);
fn acik() -> std::sync::MutexGuard<'static, Vec<(isize, Option<Ad>)>> { ACIK.lock().unwrap_or_else(|e| e.into_inner()) }

pub fn kaydol(h: HWND, ad: Option<Ad>) {
    let mut l = acik();
    l.retain(|x| x.1 != ad);
    l.push((h.0 as isize, ad));
}
fn sil(ad: Ad) { acik().retain(|x| x.1 != Some(ad)); }
/// O ekranın çubuğu gitti, yeri bir süre daha tutulur
fn bosalt(ad: Ad) { for x in acik().iter_mut().filter(|x| x.1 == Some(ad)) { x.0 = 0; } }
fn yolla(h: isize, m: u32) { if h != 0 { unsafe { let _ = PostMessageW(Some(HWND(h as _)), m, WPARAM(0), LPARAM(0)); } } }
/// Öbür ekranların çubuklarına haber verir.
pub fn digerlerine(ben: HWND, m: u32) { for (h, _) in acik().iter().filter(|x| x.0 != ben.0 as isize) { yolla(*h, m); } }
/// Yan ekranın çubuğu mu?
pub fn yan_mi(h: HWND) -> bool { let l = acik(); l.iter().any(|x| x.0 == h.0 as isize && x.1.is_some()) && l.iter().any(|x| x.1.is_none()) }
pub fn anaya(m: u32) { if let Some((h, _)) = acik().iter().find(|x| x.1.is_none()) { yolla(*h, m); } }
/// Çalışılan ekranın çubuğu: öndeki pencere hangi ekrandaysa. Orada çubuk yoksa ana ekranınki.
pub fn calisan() -> Option<HWND> {
    let on = unsafe { GetForegroundWindow() };
    let mon = if on.is_invalid() { HMONITOR::default() } else { penceresinin(on) };
    let ad = bilgi(mon).filter(|e| !e.ana).map(|e| e.ad);
    let l = acik();
    l.iter().find(|x| x.1 == ad && x.0 != 0).or_else(|| l.iter().find(|x| x.1.is_none() && x.0 != 0)).map(|x| HWND(x.0 as _))
}
pub fn calisilana(m: u32, wp: usize, lp: isize) { if let Some(h) = calisan() { unsafe { let _ = PostMessageW(Some(h), m, WPARAM(wp), LPARAM(lp)); } } }

/// Çubuğu olmayan her yan ekrana bir çubuk açar.
pub fn tamamla() {
    for e in hepsi().into_iter().filter(|e| !e.ana) {
        {
            let mut l = acik();
            if l.iter().any(|x| x.1 == Some(e.ad)) { continue; }
            l.push((0, Some(e.ad)));
        }
        std::thread::spawn(move || {
            // çubuk ayrı yolda yürür: bitince ya da çökünce pencereleri de onunla gider
            let r = std::thread::spawn(move || crate::cubuk::calis_yan(e.ad).map_err(|h| h.to_string())).join();
            bosalt(e.ad);
            // o ekranda çubuksuz kalınmasın
            crate::guvence::goster(crate::guvence::cubugu(e.ad));
            match r {
                Ok(Ok(())) => {
                    crate::kayit("yan ekranin cubugu kapandi");
                    sil(e.ad);
                    // ekran çabucak çıkarılıp takıldıysa haberi gelirken yerimiz doluydu
                    std::thread::sleep(std::time::Duration::from_secs(1));
                    if crate::guvence::ayakta() && crate::ayar::Ayar::oku().ekranlar { tamamla(); }
                    return;
                }
                Ok(Err(h)) => { crate::kayit(&format!("yan ekranin cubugu acilamadi: {h}")); std::thread::sleep(std::time::Duration::from_secs(30)); }
                Err(_) => { crate::kayit("yan ekranin cubugu coktu, yarim dakika sonra yeniden denenecek"); std::thread::sleep(std::time::Duration::from_secs(30)); }
            }
            sil(e.ad);
        });
    }
}
