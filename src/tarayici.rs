// Açık tarayıcı pencerelerinin sekmeleri, yalnız sekme çubuğundan okunur. Hiçbir şey saklanmaz, Alt+Tab kapanınca unutulur.
//
// Sekmeleri saymak tarayıcıya yük bindirmez. Adlarını sormak ise tarayıcının bütün sayfaları ekran okuyucuya
// hazırlamasını başlatır ve o, tarayıcı kapanana dek sürer (2026-12-27'de ölçüldü). Bu yüzden Alt+Tab açılınca yalnız sayılır,
// adlar ancak kullanıcı sekmelere inince okunur. Yeni yol (UI Automation) daha saymadan aynı yükü açıyor, kullanılmaz.
use crate::pencereler as pen;
use windows::Win32::System::Com::*;
use windows::Win32::System::Variant::*;
use windows::Win32::UI::Accessibility::*;
use windows::Win32::UI::WindowsAndMessaging::{IsHungAppWindow, OBJID_CLIENT};
use windows::core::{Interface, Result};

#[derive(Clone, PartialEq, Debug)]
pub struct Tab { pub ad: String, /** pencerede şimdi açık olan */ pub acik: bool }

/// Bulunan pencereler ve sekmeleri
#[derive(Default)]
pub struct Okur(Vec<(isize, Vec<IAccessible>)>);

const SEKME: i32 = 37;
/// İçine bakılacak parçalar: istemci, bölme, küme, liste, sekme listesi. Sayfaya ve araç çubuğuna girilmez.
const KAP: [i32; 5] = [10, 16, 20, 33, 60];
const SECILI: i32 = 2;

fn sayi(v: Result<VARIANT>) -> i32 { v.ok().and_then(|v| i32::try_from(&v).ok()).unwrap_or(0) }
fn ben() -> VARIANT { VARIANT::from(0i32) }

fn cocuklar(a: &IAccessible) -> Vec<IAccessible> {
    unsafe {
        let n = a.accChildCount().unwrap_or(0).clamp(0, 500) as usize;
        if n == 0 { return vec![]; }
        let (mut v, mut al) = (vec![VARIANT::default(); n], 0);
        if AccessibleChildren(a, 0, &mut v, &mut al).is_err() { return vec![]; }
        v.truncate(al as usize);
        v.iter().filter_map(|x| IDispatch::try_from(x).ok()?.cast().ok()).collect()
    }
}
/// Katman katman iner, sekmeleri bulduğu ilk yerde durur.
fn bul(h: isize) -> Option<Vec<IAccessible>> {
    let mut p = std::ptr::null_mut();
    let bas = unsafe {
        if IsHungAppWindow(pen::hw(h)).as_bool() { return None; }
        AccessibleObjectFromWindow(pen::hw(h), OBJID_CLIENT.0 as u32, &IAccessible::IID, &mut p).ok()?;
        if p.is_null() { return None; }
        IAccessible::from_raw(p)
    };
    let (mut kat, mut bakilan, bas) = (vec![bas], 0, std::time::Instant::now());
    for _ in 0..14 {
        // takılan tarayıcı öbürlerini bekletmesin
        if bas.elapsed().as_millis() > 900 || unsafe { IsHungAppWindow(pen::hw(h)) }.as_bool() { return None; }
        let (mut alt, mut sekme) = (vec![], vec![]);
        for x in kat.iter().flat_map(cocuklar) {
            bakilan += 1;
            if bakilan > 700 { return None; }
            match sayi(unsafe { x.get_accRole(&ben()) }) { SEKME => sekme.push(x), r if KAP.contains(&r) => alt.push(x), _ => {} }
        }
        if !sekme.is_empty() { return Some(sekme); }
        if alt.is_empty() { return None; }
        kat = alt;
    }
    None
}
/// Tarayıcı, sekme adının sonuna harcadığı belleği yazar: "Haritalar - Bellek kullanımı - 85,3 MB"
fn temiz(ad: &str) -> String {
    let olcu = |s: &str| s.split_once([' ', '\u{a0}']).is_some_and(|(n, b)| matches!(b, "KB" | "MB" | "GB") && n.chars().all(|c| c.is_ascii_digit() || matches!(c, ',' | '.')));
    let mut p = ad.rsplitn(3, " - ");
    let ad = match (p.next(), p.next(), p.next()) { (Some(s), Some(_), Some(bas)) if olcu(s) => bas, _ => ad };
    ad.chars().filter(|c| !matches!(c, '\u{200b}' | '\u{200e}' | '\u{200f}')).collect::<String>().trim().to_string()
}

impl Okur {
    /// Kaç sekmesi var? Tarayıcıya yük bindirmez.
    pub fn kac(&mut self, h: isize) -> usize {
        let l = bul(h).unwrap_or_default();
        let n = l.len();
        self.0.retain(|x| x.0 != h);
        self.0.push((h, l));
        n
    }
    pub fn oku(&self, h: isize) -> Vec<Tab> {
        let Some((_, l)) = self.0.iter().find(|x| x.0 == h) else { return vec![] };
        l.iter().map(|x| unsafe { Tab { ad: temiz(&x.get_accName(&ben()).unwrap_or_default().to_string()), acik: sayi(x.get_accState(&ben())) & SECILI != 0 } }).collect()
    }
    pub fn sec(&self, h: isize, i: usize) -> Result<()> {
        let Some(x) = self.0.iter().find(|x| x.0 == h).and_then(|x| x.1.get(i)) else { return Ok(()) };
        unsafe { x.accDoDefaultAction(&ben()) }
    }
    pub fn unut(&mut self) { self.0.clear(); }
}

#[test]
fn sekme_adi() {
    assert_eq!(temiz("Haritalar - Bellek kullanımı - 85,3 MB"), "Haritalar");
    assert_eq!(temiz("Yol - tarif - Memory usage - 1.2 GB"), "Yol - tarif");
    assert_eq!(temiz("Ekran kartı - 16 GB"), "Ekran kartı - 16 GB");
    assert_eq!(temiz("Fiyatlar - Mağaza - Ana sayfa"), "Fiyatlar - Mağaza - Ana sayfa");
}
