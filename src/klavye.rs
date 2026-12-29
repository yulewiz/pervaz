use windows::Win32::System::Registry::*;
use windows::core::{HSTRING, PCWSTR, PWSTR, w};
use windows::Win32::Foundation::*;
use windows::Win32::Globalization::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;

pub struct Dil { pub hkl: isize, pub kisa: String, pub ad: String }

fn bilgi(dil: u32, alan: u32) -> String {
    let mut b = [0; 256];
    let n = unsafe { GetLocaleInfoW(dil, alan, Some(&mut b)) }.max(1) as usize;
    String::from_utf16_lossy(&b[..n - 1])
}

pub fn diller() -> Vec<Dil> {
    let mut liste = vec![HKL::default(); unsafe { GetKeyboardLayoutList(None) }.max(0) as usize];
    if liste.is_empty() { return vec![] }
    let n = unsafe { GetKeyboardLayoutList(Some(&mut liste)) };
    let mut sonuc = Vec::new();
    for k in liste.into_iter().take(n.max(0) as usize) {
        let hkl = k.0 as isize;
        let dil = hkl as u32 & 0xffff;
        let mut kisa = bilgi(dil, LOCALE_SISO639LANGNAME2).to_uppercase();
        if kisa.is_empty() { kisa = bilgi(dil, LOCALE_SABBREVLANGNAME); }
        let mut ad = bilgi(dil, LOCALE_SLOCALIZEDDISPLAYNAME);
        if ad.is_empty() { ad = format!("{dil:04X}"); }
        sonuc.push(Dil { hkl, kisa, ad });
    }
    // Aynı dilin iki ayrı düzeni seçilebilsin.
    for i in 0..sonuc.len() {
        if sonuc.iter().enumerate().any(|(j, d)| j != i && d.hkl as u16 == sonuc[i].hkl as u16) {
            if let Some(ad) = duzen_adi(sonuc[i].hkl) { sonuc[i].ad = ad; }
        }
    }
    sonuc
}

/// Düzenin Windows'taki adı: "Türkçe Q"
fn duzen_adi(hkl: isize) -> Option<String> {
    let (duzen, dil) = ((hkl >> 16) as u32 & 0xffff, hkl as u32 & 0xffff);
    let kok = "SYSTEM\\CurrentControlSet\\Control\\Keyboard Layouts";
    // üst yarısı F ile başlayan tutamakta düzenin kendisi değil, kayıttaki kimliği yazar
    let ad = if duzen & 0xf000 == 0xf000 {
        let kimlik = format!("{:04x}", duzen & 0xfff);
        altlar(kok).into_iter().find(|a| a.ends_with(&format!("{dil:04x}")) && deger(&format!("{kok}\\{a}"), w!("Layout Id"), false).is_some_and(|k| k.eq_ignore_ascii_case(&kimlik)))?
    } else { format!("{:08x}", if duzen == 0 { dil } else { duzen }) };
    let yol = format!("{kok}\\{ad}");
    deger(&yol, w!("Layout Display Name"), true).or_else(|| deger(&yol, w!("Layout Text"), false)).filter(|a| !a.is_empty())
}
fn altlar(yol: &str) -> Vec<String> {
    let mut l = vec![];
    unsafe {
        let mut k = HKEY::default();
        if RegOpenKeyExW(HKEY_LOCAL_MACHINE, &HSTRING::from(yol), None, KEY_READ, &mut k).is_err() { return l; }
        let mut b = [0u16; 64];
        for i in 0.. {
            let mut n = b.len() as u32;
            if RegEnumKeyExW(k, i, Some(PWSTR(b.as_mut_ptr())), &mut n, None, None, None, None).is_err() { break; }
            l.push(String::from_utf16_lossy(&b[..n as usize]).to_lowercase());
        }
        let _ = RegCloseKey(k);
    }
    l
}
fn deger(yol: &str, ad: PCWSTR, cevir: bool) -> Option<String> {
    let (mut b, yol) = ([0u16; 256], HSTRING::from(yol));
    let mut n = size_of_val(&b) as u32;
    unsafe {
        if cevir {
            let mut k = HKEY::default();
            RegOpenKeyExW(HKEY_LOCAL_MACHINE, &yol, None, KEY_READ, &mut k).ok().ok()?;
            let s = RegLoadMUIStringW(k, ad, Some(PWSTR(b.as_mut_ptr())), n, None, 0, None);
            let _ = RegCloseKey(k);
            s.ok().ok()?;
        } else { RegGetValueW(HKEY_LOCAL_MACHINE, &yol, ad, RRF_RT_REG_SZ, None, Some(b.as_mut_ptr().cast()), Some(&mut n)).ok().ok()?; }
    }
    Some(String::from_utf16_lossy(b.split(|x| *x == 0).next()?))
}
/// Kaç dil ve düzen yüklü
pub fn sayi() -> usize { unsafe { GetKeyboardLayoutList(None) }.max(0) as usize }

fn odak(on: HWND, g: &GUITHREADINFO) -> bool { g.hwndActive == on && !g.hwndFocus.is_invalid() }

fn hedef(on: HWND) -> Option<(HWND, u32)> {
    unsafe {
        let id = GetWindowThreadProcessId(on, None);
        if id == 0 { return None }
        let mut sinif = [0; 64];
        let n = GetClassNameW(on, &mut sinif);
        // Klasik konsolda istemci ile girişi alan konak ayrı olabilir.
        let konsol = sinif[..n as usize].iter().copied().eq("ConsoleWindowClass".encode_utf16());
        let mut g = GUITHREADINFO { cbSize: size_of::<GUITHREADINFO>() as u32, ..Default::default() };
        let yol = if konsol && GetForegroundWindow() == on { 0 } else { id };
        if GetGUIThreadInfo(yol, &mut g).is_ok() && odak(on, &g) {
            let odak = GetWindowThreadProcessId(g.hwndFocus, None);
            if odak != 0 { return Some((g.hwndFocus, odak)) }
        }
        Some((on, id))
    }
}

pub fn simdiki(on: HWND) -> Option<isize> {
    let (_, id) = hedef(on)?;
    let k = unsafe { GetKeyboardLayout(id) };
    (!k.0.is_null()).then_some(k.0 as isize)
}

pub fn sec(on: HWND, hkl: isize) {
    if let Some((h, _)) = hedef(on) {
        unsafe { let _ = PostMessageW(Some(h), WM_INPUTLANGCHANGEREQUEST, WPARAM(0), LPARAM(hkl)); }
    }
}

#[cfg(test)]
mod deneme {
    use super::*;
    #[test]
    fn inceleme_iletisim_kutusu() {
        let (sahip, kutu) = (HWND(1usize as _), HWND(2usize as _));
        let g = GUITHREADINFO { hwndActive: kutu, hwndFocus: HWND(3usize as _), ..Default::default() };
        assert!(odak(kutu, &g));
        assert!(!odak(sahip, &g));
        assert!(!odak(kutu, &GUITHREADINFO { hwndActive: kutu, ..Default::default() }));
    }

    #[test]
    #[ignore]
    fn gercek_oku() {
        let on = unsafe { GetForegroundWindow() };
        let t = std::time::Instant::now();
        let d = diller();
        let a = t.elapsed();
        let t = std::time::Instant::now();
        let k = simdiki(on);
        let b = t.elapsed();
        println!("diller {}, {a:?}, simdiki {b:?}, düzenler {:?}", d.len(), d.iter().map(|x| duzen_adi(x.hkl)).collect::<Vec<_>>());
        assert!(d.iter().all(|x| x.hkl != 0));
        assert!(k.is_none() || d.iter().any(|x| Some(x.hkl) == k));
    }
}
