// Kendi Başlat menümüz: arama, sabitler, son dosyalar, güç.
use crate::dil;
use crate::ayar::Ayar;
use crate::cizim::*;
use crate::duzen::{self, Duzen};
use crate::duzenler::{self, Duzenler, Kim};
use crate::isci::{Is, Isci};
use crate::olay::P;
use crate::panel::Panel;
use crate::pencereler::{self as pen, Son, sade};
use std::collections::HashMap;
use windows::Win32::Foundation::RECT;
use windows::Win32::Graphics::Direct2D::Common::D2D_RECT_F;
use windows::Win32::Graphics::Direct2D::ID2D1Bitmap1;
use windows::Win32::Graphics::DirectWrite::DWRITE_TEXT_ALIGNMENT_LEADING;
use windows::Win32::Security::Authentication::Identity::{GetUserNameExW, NameDisplay};
use windows::Win32::System::Power::SetSuspendState;
use windows::Win32::System::Shutdown::LockWorkStation;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::SW_HIDE;
use windows::core::{PCWSTR, PWSTR, Result, w};

const EN: f32 = 652.0;
const PAY: f32 = 18.0;
const SUTUN: usize = 7;
const HB: f32 = 106.0;
const SB: f32 = 44.0;
const GUC: [(&str, &str); 4] = [("\u{E72E}", "Kilitle"), ("\u{E708}", "Uyku"), ("\u{E777}", "Yeniden başlat"), ("\u{E7E8}", "Kapat")];

/// Tabloda duran metinler, dil denemesi için
#[cfg(test)]
pub fn metinler() -> Vec<&'static str> { GUC.iter().map(|g| g.1).collect() }

#[derive(Clone, Copy, PartialEq)]
enum Ne { Oge(usize), Igne(usize), Tumu, Duzenler, Duzen(Kim), Geri, Ayarlar, Guc, GucIsi(usize), WinAra, Menude(usize) }
/// Sağ tık menüsündeki işler
#[derive(Clone, Copy, PartialEq)]
enum Is2 { Ac, Yonetici, Konum, Baslata, Cubuga }
pub enum Sonuc { Yok, Kapan, Baslat(String), Yonetici(String), Konum(String), Cubuga(String), WinAra, Yaz, Ayarlar, DuzenAc(Duzen), Duzen(duzen::Istek), DuzenKaydet(usize, Duzen) }

/// Bir uygulamaya sağ tıklayınca açılan menü; panelin içinde, tıklanan yerde durur
struct Menu { oge: usize, en: f32, k: String, ad: String, x: f32, y: f32, satirlar: Vec<(&'static str, &'static str, Is2)>, sicak: Option<usize>, basili: Option<usize> }
const M_EN: f32 = 232.0;
const M_SATIR: f32 = 36.0;
const M_PAY: f32 = 7.0;
impl Menu {
    fn boy(&self) -> f32 { 2.0 * M_PAY + M_SATIR * self.satirlar.len() as f32 }
    fn kutu(&self) -> D2D_RECT_F { dik(self.x, self.y, self.x + self.en, self.y + self.boy()) }
    fn satir(&self, i: usize) -> D2D_RECT_F { let y = self.y + M_PAY + M_SATIR * i as f32; dik(self.x + M_PAY, y, self.x + self.en - M_PAY, y + M_SATIR) }
}

pub struct Baslat {
    pub p: Panel,
    yazi: String,
    tumu: bool,
    guc: bool,
    uygulamalar: Vec<(String, String)>,
    sabit: Vec<(String, String)>,
    /// çubukta zaten sabit olanlar; iğneleri çubuktan yönetilir
    cubukta: Vec<String>,
    yer: (i32, i32, RECT),
    acik_boy: f32,
    sonlar: Vec<Son>,
    bulunan: Vec<usize>,
    simgeler: HashMap<String, Option<ID2D1Bitmap1>>,
    secili: Option<usize>,
    sicak: Option<Ne>,
    /// üstüne basılan: iş yalnız orada bırakılırsa yapılır
    basili: Option<Ne>,
    kaydir: usize,
    kisi: String,
    menu: Option<Menu>,
    /// açıksa kayıtlı düzenler sayfası
    duzen: Option<Duzenler>,
    /// Yazısı kadar geniş düğmeler: geri, tüm uygulamalar, düzenler, sonra kapatma düğmeleri
    enler: [f32; 3],
    guc_en: [f32; 4],
}

fn duzen_isi(i: duzenler::Is) -> Sonuc {
    match i { duzenler::Is::Yok => Sonuc::Yok, duzenler::Is::Ac(d) => Sonuc::DuzenAc(d), duzenler::Is::Kaydet(i, d) => Sonuc::DuzenKaydet(i, d), duzenler::Is::Sil(i, d) => Sonuc::Duzen(duzen::Istek::Sil(i, d)) }
}
fn once(t: std::time::SystemTime) -> String {
    let d = t.elapsed().unwrap_or_default().as_secs() / 60;
    match d { 0 => dil::c("az önce").into(), 1..60 => dil::d("{0} dk önce", &[&d]), 60..1440 => dil::d("{0} saat önce", &[&(d / 60)]), 1440..2880 => dil::c("dün").into(), _ => dil::d("{0} gün önce", &[&(d / 1440)]) }
}

impl Baslat {
    pub fn yeni(c: &Cizer, s: f32) -> Result<Self> {
        let mut b = [0u16; 256];
        let mut n = b.len() as u32;
        let ad = if unsafe { GetUserNameExW(NameDisplay, Some(PWSTR(b.as_mut_ptr())), &mut n) } { String::from_utf16_lossy(&b[..n as usize]) } else { String::new() };
        let kisi = if ad.trim().is_empty() { std::env::var("USERNAME").unwrap_or_default() } else { ad };
        let mut p = Panel::yeni(c, s, 28.0, true, true)?;
        p.ayna = true;
        Ok(Self { p, yazi: String::new(), tumu: false, guc: false, uygulamalar: vec![], sabit: vec![], cubukta: vec![], yer: Default::default(), acik_boy: 0.0, sonlar: vec![], bulunan: vec![],
            simgeler: HashMap::new(), secili: None, sicak: None, basili: None, kaydir: 0, kisi, menu: None, duzen: None, enler: [0.0; 3], guc_en: [0.0; 4] })
    }

    pub fn ac(&mut self, c: &Cizer, isci: &Isci, sabit: Vec<(String, String, Option<ID2D1Bitmap1>)>, cubukta: Vec<String>, yer: (i32, i32, RECT)) -> Result<()> {
        self.yazi.clear();
        (self.menu, self.basili, self.duzen) = (None, None, None);
        (self.tumu, self.guc, self.secili, self.sicak, self.kaydir) = (false, false, None, None, 0);
        self.sabitle(sabit);
        self.cubukta = cubukta;
        self.yer = yer;
        self.olcul(c);
        isci.iste(Is::Uygulamalar);
        isci.iste(Is::Sonlar);
        self.boyla(c)?;
        self.ciz(c, isci)
    }
    /// Düğmeler yazıları kadar geniştir
    fn olcul(&mut self, c: &Cizer) {
        self.enler = [dil::c("Geri"), dil::c("Tüm uygulamalar"), dil::c("Düzenler")].map(|t| (c.en(t, 13.0, 500) + 28.0).max(76.0));
        self.guc_en = GUC.map(|g| (c.en(dil::c(g.1), 13.0, 500) + 48.0).max(82.0));
    }
    fn sabitle(&mut self, l: Vec<(String, String, Option<ID2D1Bitmap1>)>) {
        self.sabit = l.into_iter().take(2 * SUTUN).map(|(k, ad, r)| { if r.is_some() { self.simgeler.insert(k.clone(), r); } (k, ad) }).collect();
    }
    /// Açılmadan önce simgeleri ve listeyi getirtir: ilk açılışta da boş yer görünmez.
    pub fn hazirla(&mut self, isci: &Isci, sabit: Vec<(String, String, Option<ID2D1Bitmap1>)>) {
        if self.p.acik { return; }
        self.sabitle(sabit);
        for k in self.sabit.iter().map(|x| x.0.clone()).collect::<Vec<_>>() { self.simge(isci, &k); }
        isci.iste(Is::Uygulamalar);
        isci.iste(Is::Sonlar);
    }
    /// Çubukta bir şey sabitlendi ya da kaldırıldı: açık menü ve liste tazelenir.
    pub fn yenile(&mut self, c: &Cizer, isci: &Isci, sabit: Vec<(String, String, Option<ID2D1Bitmap1>)>, cubukta: Vec<String>) -> Result<()> {
        self.sabitle(sabit);
        self.cubukta = cubukta;
        self.secili = None;
        self.ciz(c, isci)
    }
    fn boyla(&mut self, c: &Cizer) -> Result<()> {
        self.acik_boy = self.boy();
        self.p.sigdir(self.yer.1 - self.yer.2.top, self.acik_boy);
        self.p.ac(c, self.yer.0, self.yer.1, EN, self.acik_boy, self.yer.2, true)
    }
    pub fn kapat(&mut self, c: &Cizer) -> Result<()> {
        // aramada gelen simgeler bellekte birikmesin
        if self.simgeler.len() > 40 {
            let s = &self.sabit;
            self.simgeler.retain(|k, _| s.iter().any(|x| x.0 == *k));
        }
        self.p.kapat(c)
    }

    // ---------- arkadan gelenler ----------
    pub fn simge_geldi(&mut self, k: String, r: Option<ID2D1Bitmap1>) { self.simgeler.insert(k, r); }
    pub fn uygulamalar_geldi(&mut self, l: Vec<(String, String)>) { if self.uygulamalar != l { self.uygulamalar = l; self.basili = None; if self.liste() { self.menu = None; } self.suz(); } }
    /// Son kullanılanlar değişirse yarım kalan basış yeni gelen belgeyi açmasın. Uygulamaya basılmışsa basış sürer.
    pub fn sonlar_geldi(&mut self, l: Vec<Son>) {
        let ayni = self.sonlar.iter().map(|s| &s.yol).eq(l.iter().map(|s| &s.yol));
        if !ayni && !self.liste() && matches!(self.basili, Some(Ne::Oge(i) | Ne::Igne(i)) if i >= self.sabit.len()) { self.basili = None; }
        self.sonlar = l;
    }

    fn liste(&self) -> bool { self.tumu || !self.yazi.is_empty() }
    fn suz(&mut self) {
        let a = sade(self.yazi.trim());
        let mut l: Vec<(u8, usize)> = self.uygulamalar.iter().enumerate().filter_map(|(i, u)| {
            let ad = sade(&u.0);
            let p = if ad.starts_with(&a) { 0 } else if ad.split([' ', '-', '(', '.']).any(|s| s.starts_with(&a)) { 1 } else if ad.contains(&a) { 2 } else { return None };
            Some((p, i))
        }).collect();
        l.sort_by_key(|x| x.0);
        self.bulunan = l.into_iter().map(|x| x.1).collect();
        self.kaydir = 0;
        self.secili = (self.liste() && !self.bulunan.is_empty()).then_some(0);
    }

    // ---------- yerleşim ----------
    fn satir_say(&self) -> usize { self.sabit.len().div_ceil(SUTUN).max(1) }
    /// Windows'ta son dosyalar kapalıysa o bölüm hiç yer kaplamaz.
    fn alt_cizgi(&self) -> f32 {
        if self.duzen.is_some() { return 112.0 + duzenler::KB + 16.0; }
        if self.liste() { return 112.0 + 8.0 * SB + 6.0; }
        112.0 + self.satir_say() as f32 * HB + if self.sonlar.is_empty() { 8.0 } else { 46.0 + 48.0 * self.sonlar.len().min(4).div_ceil(2) as f32 }
    }
    fn boy(&self) -> f32 { self.alt_cizgi() + 62.0 }
    fn liste_ust(&self) -> f32 { if self.yazi.is_empty() { 112.0 } else { 76.0 } }
    fn sigan(&self) -> usize { ((self.alt_cizgi() - 6.0 - self.liste_ust()) / SB) as usize }

    fn alanlar(&self) -> Vec<(D2D_RECT_F, Ne)> {
        let mut l = vec![];
        if let Some(m) = &self.menu { l.extend((0..m.satirlar.len()).map(|i| (m.satir(i), Ne::Menude(i)))); }
        if let Some(d) = &self.duzen {
            l.push((dik(EN - PAY - self.enler[0], 78.0, EN - PAY, 106.0), Ne::Geri));
            l.extend(d.alanlar().into_iter().map(|(r, k)| (r, Ne::Duzen(k))));
        } else if self.liste() {
            for j in 0..self.sigan().min(self.bulunan.len().saturating_sub(self.kaydir)) {
                let y = self.liste_ust() + j as f32 * SB;
                let k = &self.uygulamalar[self.bulunan[self.kaydir + j]].1;
                if !self.cubukta.contains(k) { l.push((dik(EN - PAY - 48.0, y + 5.0, EN - PAY - 14.0, y + SB - 5.0), Ne::Igne(self.kaydir + j))); }
                l.push((dik(PAY, y, EN - PAY - 8.0, y + SB), Ne::Oge(self.kaydir + j)));
            }
            if self.yazi.is_empty() { l.push((dik(EN - PAY - self.enler[0], 78.0, EN - PAY, 106.0), Ne::Geri)); }
            else if self.bulunan.is_empty() { l.push((dik(EN / 2.0 - 120.0, 190.0, EN / 2.0 + 120.0, 228.0), Ne::WinAra)); }
        } else {
            let x = EN - PAY - self.enler[1];
            l.push((dik(x, 78.0, EN - PAY, 106.0), Ne::Tumu));
            l.push((dik(x - 4.0 - self.enler[2], 78.0, x - 4.0, 106.0), Ne::Duzenler));
            let e = (EN - 2.0 * PAY) / SUTUN as f32;
            for i in 0..self.sabit.len() {
                let (x, y) = (PAY + (i % SUTUN) as f32 * e, 112.0 + (i / SUTUN) as f32 * HB);
                l.push((dik(x, y, x + e, y + HB), Ne::Oge(i)));
            }
            let y0 = 112.0 + self.satir_say() as f32 * HB + 34.0;
            let e = (EN - 2.0 * PAY) / 2.0;
            for i in 0..self.sonlar.len().min(4) {
                let (x, y) = (PAY + (i % 2) as f32 * e, y0 + (i / 2) as f32 * 48.0);
                l.push((dik(x, y, x + e - 2.0, y + 48.0), Ne::Oge(self.sabit.len() + i)));
            }
        }
        let y = self.alt_cizgi() + 13.0;
        l.push((dik(EN - PAY - 40.0, y, EN - PAY - 2.0, y + 38.0), Ne::Guc));
        if self.guc {
            let mut x = EN - PAY - 48.0;
            for (i, en) in self.guc_en.into_iter().enumerate().rev() { l.push((dik(x - en, y, x, y + 38.0), Ne::GucIsi(i))); x -= en + 4.0; }
        } else { l.push((dik(EN - PAY - 82.0, y, EN - PAY - 44.0, y + 38.0), Ne::Ayarlar)); }
        l
    }

    fn simge(&mut self, isci: &Isci, k: &str) -> Option<ID2D1Bitmap1> {
        if let Some(r) = self.simgeler.get(k) { return r.clone(); }
        self.simgeler.insert(k.into(), None);
        isci.iste(Is::Simge(k.into()));
        None
    }

    pub fn ciz(&mut self, c: &Cizer, isci: &Isci) -> Result<()> {
        if !self.p.acik { return Ok(()); }
        if self.boy() != self.acik_boy { self.boyla(c)?; }
        let alanlar = self.alanlar();
        // önce görünecek simgeler istenir
        let mut resim = HashMap::new();
        for (_, n) in &alanlar {
            if let Ne::Oge(i) = n && let Some(k) = self.kimlik(*i) { let r = self.simge(isci, &k); resim.insert(*i, r); }
        }
        for k in self.duzen.as_ref().map(|d| d.kimlikler()).unwrap_or_default() { self.simge(isci, &k); }
        let s = &*self;
        s.p.ciz(c, |k| {
            k.kutu(dik(PAY, 18.0, EN - PAY, 64.0), 15.0, tema().ortu, if tema().renksiz { 0.095 } else { 0.07 })?;
            k.ikon("\u{E721}", dik(PAY + 14.0, 18.0, PAY + 34.0, 64.0), 16.0, silik())?;
            let r = dik(PAY + 45.0, 18.0, EN - PAY - 16.0, 63.0);
            let en = c.olc(&s.yazi, &c.bicim(15.0 * k.s, 400, DWRITE_TEXT_ALIGNMENT_LEADING)?)? / k.s;
            if s.yazi.is_empty() { k.yazi(dil::c("Uygulama ara"), r, 15.0, 400, Hiza::Sol, silik())?; } else { k.yazi(&s.yazi, r, 15.0, 400, Hiza::Sol, murekkep())?; }
            let x = if s.yazi.is_empty() { r.left - 3.0 } else { (r.left + en + 1.0).min(r.right) };
            k.kutu(dik(x, 31.0, x + 1.5, 51.0), 0.5, tema().vurgu, 1.0)?;

            let baslik = |t: &str, y: f32| k.yazi(t, dik(PAY + 8.0, y, EN / 2.0, y + 28.0), 13.0, 600, Hiza::Sol, silik());
            if let Some(d) = &s.duzen {
                baslik(dil::c("Düzenler"), 78.0)?;
                d.ciz(k, if let Some(Ne::Duzen(n)) = s.sicak { Some(n) } else { None }, &s.simgeler)?;
            } else if !s.liste() {
                baslik(dil::c("Sabitlenenler"), 78.0)?;
                if !s.sonlar.is_empty() { baslik(dil::c("Son kullanılanlar"), 112.0 + s.satir_say() as f32 * HB + 4.0)?; }
            } else if s.yazi.is_empty() { baslik(dil::c("Tüm uygulamalar"), 78.0)?; }
            else if s.bulunan.is_empty() && !s.uygulamalar.is_empty() {
                k.yazi(dil::c("Bu adla bir uygulama yok"), dik(PAY, 140.0, EN - PAY, 176.0), 14.0, 400, Hiza::Orta, silik())?;
            }
            for (r, n) in &alanlar {
                let sicak = s.sicak == Some(*n);
                let dugme = |t: &str| -> Result<()> {
                    if sicak { k.kutu(*r, 10.0, tema().ortu, 0.09)?; }
                    k.yazi(t, *r, 13.0, 500, Hiza::Orta, murekkep())
                };
                match *n {
                    Ne::Tumu => dugme(dil::c("Tüm uygulamalar"))?,
                    Ne::Duzenler => dugme(dil::c("Düzenler"))?,
                    Ne::Geri => dugme(dil::c("Geri"))?,
                    Ne::WinAra => { k.kutu(*r, 12.0, tema().ortu, if sicak { 0.13 } else { 0.07 })?; k.yazi(dil::c("Windows aramasında bak"), *r, 13.5, 500, Hiza::Orta, murekkep())?; }
                    Ne::Oge(i) if s.liste() => {
                        let secili = s.secili == Some(i);
                        if secili { k.kutu(*r, 13.0, tema().ortu, 0.08)?; }
                        if let Some(Some(b)) = resim.get(&i) { k.resim(b, dik(r.left + 11.0, r.top + 8.0, r.left + 39.0, r.top + 36.0)); }
                        k.yazi(&s.uygulamalar[s.bulunan[i]].0, dik(r.left + 53.0, r.top, r.right - 54.0, r.bottom - 1.0), 14.5, 400, Hiza::Sol, murekkep())?;
                    }
                    Ne::Igne(i) => {
                        let sabit = s.sabit.iter().any(|x| x.0 == s.uygulamalar[s.bulunan[i]].1);
                        if sicak { k.kutu(*r, 10.0, tema().ortu, 0.12)?; }
                        if sicak || sabit || s.secili == Some(i) { k.ikon(if sabit { "\u{E77A}" } else { "\u{E718}" }, *r, 14.0, if sicak { murekkep() } else { silik() })?; }
                    }
                    Ne::Oge(i) if i < s.sabit.len() => {
                        if s.secili == Some(i) { k.kutu(*r, 16.0, tema().ortu, 0.08)?; }
                        let o = (r.left + r.right) / 2.0;
                        if let Some(Some(b)) = resim.get(&i) { k.resim(b, dik(o - 23.0, r.top + 12.0, o + 23.0, r.top + 58.0)); }
                        k.yazi_sar(&s.sabit[i].1, dik(r.left + 4.0, r.top + 65.0, r.right - 4.0, r.bottom - 6.0), 12.5)?;
                    }
                    Ne::Oge(i) => {
                        let d = &s.sonlar[i - s.sabit.len()];
                        if s.secili == Some(i) { k.kutu(*r, 13.0, tema().ortu, 0.08)?; }
                        if let Some(Some(b)) = resim.get(&i) { k.resim(b, dik(r.left + 9.0, r.top + 10.0, r.left + 37.0, r.top + 38.0)); }
                        k.yazi(&d.ad, dik(r.left + 48.0, r.top + 5.0, r.right - 8.0, r.top + 26.0), 13.5, 500, Hiza::Sol, murekkep())?;
                        k.yazi(&once(d.ne_zaman), dik(r.left + 48.0, r.top + 24.0, r.right - 8.0, r.top + 42.0), 12.0, 400, Hiza::Sol, silik())?;
                    }
                    Ne::Ayarlar | Ne::Guc => {
                        if sicak || (*n == Ne::Guc && s.guc) { k.kutu(*r, 12.0, tema().ortu, 0.09)?; }
                        k.ikon(if *n == Ne::Guc && s.guc { "\u{E711}" } else if *n == Ne::Guc { "\u{E7E8}" } else { "\u{E713}" }, *r, 16.0, murekkep())?;
                    }
                    Ne::GucIsi(i) => {
                        k.kutu(*r, 12.0, tema().ortu, if sicak { 0.14 } else { 0.06 })?;
                        k.ikon(GUC[i].0, dik(r.left + 10.0, r.top, r.left + 28.0, r.bottom), 14.0, murekkep())?;
                        k.yazi(dil::c(GUC[i].1), dik(r.left + 34.0, r.top, r.right - 6.0, r.bottom - 1.0), 13.0, 500, Hiza::Sol, murekkep())?;
                    }
                    Ne::Menude(_) | Ne::Duzen(_) => {}
                }
            }
            if s.duzen.is_none() && s.liste() && s.bulunan.len() > s.sigan() {
                let (u, a) = (s.liste_ust() + 4.0, s.alt_cizgi() - 10.0);
                let n = s.bulunan.len() as f32;
                let b = ((a - u) * s.sigan() as f32 / n).max(24.0);
                let y = u + (a - u - b) * s.kaydir as f32 / (n - s.sigan() as f32);
                k.kutu(dik(EN - PAY - 3.0, y, EN - PAY, y + b), 1.5, tema().ortu, 0.28)?;
            }
            let y = s.alt_cizgi();
            k.kutu(dik(PAY, y, EN - PAY, y + 1.0), 0.0, tema().ortu, 0.09)?;
            let r = dik(PAY + 6.0, y + 17.0, PAY + 36.0, y + 47.0);
            k.kutu(r, 15.0, tema().vurgu, 1.0)?;
            k.yazi(&s.kisi.chars().take(1).collect::<String>().to_uppercase(), r, 13.0, 700, Hiza::Orta, renk(tema().ust, 1.0))?;
            // güç düğmelerinin uzun olduğu dilde ada yer kalmaz, baş harfi yeter
            let sag = if s.guc { EN - PAY - 60.0 - s.guc_en.iter().sum::<f32>() - 12.0 } else { EN / 2.0 };
            if sag > PAY + 107.0 { k.yazi(&s.kisi, dik(PAY + 47.0, y + 13.0, sag, y + 50.0), 14.0, 600, Hiza::Sol, murekkep())?; }
            let Some(m) = &s.menu else { return Ok(()) };
            let q = m.kutu();
            // yumuşak gölge: genişledikçe silinen katlar
            for i in (1..=14).rev() { let p = i as f32 * 1.7; let g = 1.0 - i as f32 / 15.0; k.kutu(dik(q.left - p, q.top - p + 5.0, q.right + p, q.bottom + p + 5.0), 14.0 + p, 0x000000, g * g * if tema().acik { 0.017 } else { 0.07 })?; }
            k.kutu(q, 14.0, tema().zemin, 1.0)?;
            k.kutu(q, 14.0, tema().ortu, if tema().acik { 0.0 } else { 0.075 })?;
            k.cerceve(q, 14.0, 1.0, tema().ortu, 0.13)?;
            for (i, (ikon, ad, _)) in m.satirlar.iter().enumerate() {
                let r = m.satir(i);
                if m.sicak == Some(i) { k.kutu(r, 9.0, tema().ortu, 0.11)?; }
                k.ikon(ikon, dik(r.left + 9.0, r.top, r.left + 29.0, r.bottom), 15.0, if m.sicak == Some(i) { murekkep() } else { silik() })?;
                k.yazi(ad, dik(r.left + 39.0, r.top, r.right - 8.0, r.bottom - 1.0), 13.5, 400, Hiza::Sol, murekkep())?;
            }
            Ok(())
        })
    }

    fn kimlik(&self, i: usize) -> Option<String> {
        if self.liste() { return self.bulunan.get(i).map(|j| self.uygulamalar[*j].1.clone()); }
        self.sabit.get(i).map(|x| x.0.clone()).or_else(|| self.sonlar.get(i.checked_sub(self.sabit.len())?).map(|s| s.yol.clone()))
    }

    // ---------- kullanım ----------
    /// Başlat'a sabitler, zaten sabitse kaldırır.
    fn ignele(&mut self, ayar: &mut Ayar, k: String, ad: String) {
        if let Some(j) = ayar.baslat.iter().position(|x| *x == k) { ayar.baslat.remove(j); if !self.cubukta.contains(&k) { self.sabit.retain(|x| x.0 != k); } }
        else if !self.sabit.iter().any(|x| x.0 == k) && !self.dolu(ayar) { let i = self.kendi(ayar); ayar.baslat.push(k.clone()); self.sabit.insert(i, (k, ad)); self.sabit.truncate(2 * SUTUN); }
    }
    /// Görünen sabitlerden kaçı Başlat'ın kendisine ait; kalanı çubuktakilerdir ve sonda durur
    fn kendi(&self, ayar: &Ayar) -> usize { self.sabit.iter().filter(|x| ayar.baslat.contains(&x.0)).count() }
    /// Başlat'ta yeni sabite yer kalmadı
    fn dolu(&self, ayar: &Ayar) -> bool { self.kendi(ayar) >= 2 * SUTUN }
    fn menu_ac(&mut self, c: &Cizer, ayar: &Ayar, i: usize, x: f32, y: f32) {
        let Some(k) = self.kimlik(i) else { return };
        let belge = !self.liste() && i >= self.sabit.len();
        let ad = if belge { String::new() } else if self.liste() { self.uygulamalar[self.bulunan[i]].0.clone() } else { self.sabit[i].1.clone() };
        let mut l = vec![("\u{E8A7}", dil::c("Aç"), Is2::Ac)];
        if !belge && pen::yonetici_olur(&k) { l.push(("\u{EA18}", dil::c("Yönetici olarak aç"), Is2::Yonetici)); }
        if pen::konum(&k).is_some() { l.push(("\u{E838}", dil::c("Dosya konumunu aç"), Is2::Konum)); }
        if !belge {
            let (b, u) = (ayar.baslat.contains(&k), self.cubukta.contains(&k));
            if b { l.push(("\u{E77A}", dil::c("Başlat'tan kaldır"), Is2::Baslata)); } else if !u && !self.dolu(ayar) { l.push(("\u{E718}", dil::c("Başlat'a sabitle"), Is2::Baslata)); }
            l.push(("\u{E90E}", if u { dil::c("Çubuktan kaldır") } else { dil::c("Çubuğa sabitle") }, Is2::Cubuga));
        }
        let en = l.iter().map(|s| c.en(s.1, 13.5, 400) + 63.0).fold(M_EN, f32::max).min(320.0);
        let mut m = Menu { oge: i, en, k, ad, x, y, satirlar: l, sicak: None, basili: None };
        // panelin dışına taşmaz, sığmazsa imlecin üstüne açılır
        m.x = x.min(EN - 10.0 - en).max(10.0).round();
        m.y = (if y + m.boy() > self.boy() - 10.0 { y - m.boy() } else { y }).clamp(10.0, (self.boy() - 10.0 - m.boy()).max(10.0)).round();
        (self.menu, self.secili, self.guc) = (Some(m), Some(i), false);
    }
    /// Menü açıkken her şey önce ona gider. Boş dönerse olay menüyü ilgilendirmez.
    fn menude(&mut self, c: &Cizer, isci: &Isci, ayar: &mut Ayar, o: &P) -> Result<Option<Sonuc>> {
        let Some(m) = &mut self.menu else { return Ok(None) };
        let (n, eski) = (m.satirlar.len(), m.sicak);
        let bul = |m: &Menu, p: (f32, f32)| (0..n).find(|i| icinde(&m.satir(*i), p.0, p.1));
        let mut is = None;
        match *o {
            P::Fare(x, y) => m.sicak = bul(m, self.p.nokta(x, y)),
            P::Cikti => m.sicak = None,
            P::Bas(x, y) => { let p = self.p.nokta(x, y); if !icinde(&m.kutu(), p.0, p.1) { let oge = m.oge; self.menu = None; self.secili = self.liste().then_some(oge); self.ciz(c, isci)?; } else { m.basili = bul(m, p); } return Ok(Some(Sonuc::Yok)); }
            P::Birak(x, y) => { let b = m.basili.take(); is = bul(m, self.p.nokta(x, y)).filter(|i| b == Some(*i)); if is.is_none() { return Ok(Some(Sonuc::Yok)); } }
            P::Tus(t) => match VIRTUAL_KEY(t) {
                VK_ESCAPE | VK_LEFT | VK_APPS => { self.menu = None; self.ciz(c, isci)?; return Ok(Some(Sonuc::Yok)); }
                VK_DOWN => m.sicak = Some(m.sicak.map_or(0, |i| (i + 1) % n)),
                VK_UP => m.sicak = Some(m.sicak.map_or(n - 1, |i| (i + n - 1) % n)),
                VK_RETURN => { is = m.sicak; if is.is_none() { return Ok(Some(Sonuc::Yok)); } }
                _ => return Ok(Some(Sonuc::Yok)),
            },
            // yazmaya devam edince menü kapanır ve harf aramaya gider
            P::Harf(h) => { if !h.is_control() { self.menu = None; self.ciz(c, isci)?; return Ok(None); } return Ok(Some(Sonuc::Yok)); }
            P::Teker(_) => { self.menu = None; self.ciz(c, isci)?; return Ok(None); }
            _ => return Ok(None),
        }
        if let Some(i) = is {
            let s = self.yap(Ne::Menude(i), ayar);
            if matches!(s, Sonuc::Yaz) { self.ciz(c, isci)?; }
            return Ok(Some(s));
        }
        if m.sicak != eski { self.ciz(c, isci)?; }
        Ok(Some(Sonuc::Yok))
    }
    /// Düzenler okundu, kaydedildi ya da silindi
    pub fn duzen_geldi(&mut self, cevap: duzen::Cevap) { if let Some(d) = &mut self.duzen { d.geldi(cevap); } }
    fn yap(&mut self, n: Ne, ayar: &mut Ayar) -> Sonuc {
        match n {
            Ne::Oge(i) => return self.kimlik(i).map_or(Sonuc::Yok, Sonuc::Baslat),
            Ne::Igne(i) => {
                let Some((ad, k)) = self.bulunan.get(i).map(|j| self.uygulamalar[*j].clone()) else { return Sonuc::Yok };
                self.ignele(ayar, k, ad);
                return Sonuc::Yaz;
            }
            Ne::Menude(i) => {
                let Some(m) = self.menu.take() else { return Sonuc::Yok };
                let Some(s) = m.satirlar.get(i) else { return Sonuc::Yok };
                match s.2 {
                    Is2::Ac => return Sonuc::Baslat(m.k),
                    Is2::Yonetici => return Sonuc::Yonetici(m.k),
                    Is2::Konum => return Sonuc::Konum(m.k),
                    Is2::Cubuga => return Sonuc::Cubuga(m.k),
                    Is2::Baslata => { self.ignele(ayar, m.k, m.ad); return Sonuc::Yaz; }
                }
            }
            Ne::Tumu => { self.tumu = true; self.suz(); }
            Ne::Duzenler => { self.duzen = Some(Duzenler::yeni(PAY, 112.0)); (self.guc, self.secili) = (false, None); return Sonuc::Duzen(duzen::Istek::Oku); }
            Ne::Duzen(k) => if let Some(d) = &mut self.duzen { let i = d.yap(k); return duzen_isi(i); },
            Ne::Geri => { self.tumu = false; self.duzen = None; self.suz(); }
            Ne::WinAra => return Sonuc::WinAra,
            Ne::Ayarlar => return Sonuc::Ayarlar,
            Ne::Guc => self.guc ^= true,
            Ne::GucIsi(i) => {
                unsafe {
                    let kapan = |a: PCWSTR| {
                        if let Some(exe) = crate::pencereler::windows_programi("shutdown.exe", true) {
                            ShellExecuteW(None, w!("open"), &windows::core::HSTRING::from(exe), a, PCWSTR::null(), SW_HIDE);
                        }
                    };
                    match i { 0 => { let _ = LockWorkStation(); } 1 => { std::thread::spawn(|| SetSuspendState(false, false, false)); } 2 => kapan(w!("/r /t 0")), _ => kapan(w!("/s /hybrid /t 0")) }
                }
                return Sonuc::Kapan;
            }
        }
        Sonuc::Yok
    }

    pub fn isle(&mut self, c: &Cizer, isci: &Isci, ayar: &mut Ayar, o: P) -> Result<Sonuc> {
        let bul = |m: &Self, x: f32, y: f32| { let (x, y) = m.p.nokta(x, y); m.alanlar().into_iter().find(|a| icinde(&a.0, x, y)).map(|a| a.1) };
        // kapanırken gelen tıklama ve tuşlar bir şey açmasın
        if !self.p.acik { self.basili = None; return Ok(Sonuc::Yok); }
        if let Some(s) = self.menude(c, isci, ayar, &o)? { return Ok(s); }
        let eski = (self.sicak, self.secili);
        let mut s = Sonuc::Yok;
        match o {
            P::Fare(x, y) => {
                self.sicak = bul(self, x, y);
                if let Some(d) = &mut self.duzen { d.secili = None; }
                match self.sicak { Some(Ne::Oge(i) | Ne::Igne(i)) => self.secili = Some(i), _ if !self.liste() => self.secili = None, _ => {} }
                if (self.sicak, self.secili) == eski { return Ok(s); }
            }
            P::Cikti => { self.sicak = None; if !self.liste() { self.secili = None; } }
            P::Bas(x, y) => { self.basili = bul(self, x, y); let (x, y) = self.p.nokta(x, y); return Ok(if x < 0.0 || y < 0.0 || x > EN || y > self.boy() { Sonuc::Kapan } else { s }); }
            P::Birak(x, y) => match { let b = self.basili.take(); bul(self, x, y).filter(|n| b == Some(*n)) } { Some(n) => { s = self.yap(n, ayar); self.sicak = None; } None => return Ok(s) },
            P::Sag(x, y) => {
                let q = self.p.nokta(x, y);
                self.menu = None;
                if let Some(Ne::Oge(i) | Ne::Igne(i)) = bul(self, x, y) { self.sicak = None; self.menu_ac(c, ayar, i, q.0 + 2.0, q.1 + 2.0); }
            }
            P::Teker(d) => {
                if !self.liste() || self.duzen.is_some() { return Ok(s); }
                let en = self.bulunan.len().saturating_sub(self.sigan());
                self.kaydir = if d > 0 { self.kaydir.saturating_sub(3) } else { (self.kaydir + 3).min(en) };
                (self.sicak, self.secili) = (None, None);
            }
            P::Harf(h) => match h {
                '\u{8}' => { self.yazi.pop(); self.suz(); }
                // Ctrl+Backspace bütün yazıyı siler
                '\u{7f}' => { self.yazi.clear(); self.suz(); }
                h if h.is_control() || (h == ' ' && self.yazi.is_empty()) => return Ok(s),
                h => if self.yazi.chars().count() < 60 { self.duzen = None; self.yazi.push(h); self.suz(); },
            },
            // düzenler sayfasında oklar kart seçer
            P::Tus(t) if self.duzen.is_some() && !(self.guc && VIRTUAL_KEY(t) == VK_ESCAPE) => {
                let Some(d) = &mut self.duzen else { return Ok(s) };
                self.sicak = None;
                match VIRTUAL_KEY(t) {
                    VK_ESCAPE | VK_BROWSER_BACK => if !d.vazgec() { self.duzen = None; self.suz(); },
                    VK_LEFT => d.gez(-1),
                    VK_RIGHT => d.gez(1),
                    VK_DELETE => d.sil_sor(),
                    VK_RETURN => { let i = d.sec(); s = duzen_isi(i); }
                    _ => return Ok(s),
                }
            }
            P::Tus(t) => {
                let n = if self.liste() { self.bulunan.len() } else { self.sabit.len() + self.sonlar.len().min(4) };
                let git = |m: &mut Self, d: isize| {
                    if n == 0 { return; }
                    let i = m.secili.map_or(if d > 0 { 0 } else { n as isize - 1 }, |i| (i as isize + d).clamp(0, n as isize - 1)) as usize;
                    m.secili = Some(i);
                    if m.liste() { let g = m.sigan(); if i < m.kaydir { m.kaydir = i } else if i >= m.kaydir + g { m.kaydir = i + 1 - g } }
                };
                let dik = if self.liste() { 1 } else { match self.secili { Some(i) if i >= self.sabit.len() => 2, _ => SUTUN as isize } };
                match VIRTUAL_KEY(t) {
                    VK_ESCAPE => if self.guc { self.guc = false } else if self.liste() { self.yazi.clear(); self.tumu = false; self.suz(); } else { return Ok(Sonuc::Kapan) },
                    VK_APPS => if let Some(i) = self.secili && let Some(r) = self.alanlar().into_iter().find(|a| a.1 == Ne::Oge(i)).map(|a| a.0) { self.menu_ac(c, ayar, i, r.left + 60.0, r.top + 30.0); if let Some(m) = &mut self.menu { m.sicak = Some(0); } },
                    // Windows'taki gibi Ctrl+Shift+Enter yönetici olarak açar
                    VK_RETURN if self.secili.is_some() && [VK_CONTROL, VK_SHIFT].iter().all(|t| unsafe { GetKeyState(t.0 as i32) } < 0) => if let Some(k) = self.secili.and_then(|i| self.kimlik(i)) { s = if pen::yonetici_olur(&k) { Sonuc::Yonetici(k) } else { Sonuc::Baslat(k) } },
                    VK_RETURN => if let Some(i) = self.secili { s = self.yap(Ne::Oge(i), ayar) } else if self.liste() && !self.yazi.is_empty() { s = Sonuc::WinAra },
                    VK_DOWN => git(self, dik),
                    VK_UP => git(self, -dik),
                    VK_RIGHT if !self.liste() => git(self, 1),
                    VK_LEFT if !self.liste() => git(self, -1),
                    VK_NEXT => git(self, self.sigan() as isize),
                    VK_PRIOR => git(self, -(self.sigan() as isize)),
                    _ => return Ok(s),
                }
            }
            P::Pasif | P::Kapat => return Ok(Sonuc::Kapan),
            _ => return Ok(s),
        }
        if !matches!(s, Sonuc::Kapan | Sonuc::Baslat(_) | Sonuc::Yonetici(_) | Sonuc::WinAra | Sonuc::DuzenAc(_)) { self.ciz(c, isci)?; }
        Ok(s)
    }
}

/// Windows'un kendi aramasını açar.
pub fn windows_ara() { pen::tus(&[VK_LWIN, VK_S]); }

/// Her dilde başlıklar düğmelere, güç düğmeleri adın yerine binmez
#[test]
fn baslat_sigar() {
    let c = Cizer::yeni().unwrap();
    let mut b = Baslat::yeni(&c, 1.0).unwrap();
    let mut tasan = vec![];
    for (n, d) in dil::DILLER.iter().enumerate() {
        dil::sec(n as i32 + 1);
        b.olcul(&c);
        let bas = |t| PAY + 8.0 + c.en(dil::c(t), 13.0, 600) + 12.0;
        if bas("Sabitlenenler") > (EN - PAY - b.enler[1] - 4.0 - b.enler[2]).min(EN / 2.0 + 12.0) { tasan.push(format!("{}: Sabitlenenler", d.kod)); }
        if bas("Tüm uygulamalar") > EN / 2.0 + 12.0 || bas("Son kullanılanlar") > EN / 2.0 + 12.0 { tasan.push(format!("{}: başlık", d.kod)); }
        let kalan = EN - PAY - 60.0 - b.guc_en.iter().sum::<f32>() - PAY - 36.0;
        if kalan < 10.0 { tasan.push(format!("{}: güç düğmeleri, {kalan}", d.kod)); }
    }
    dil::sec(1);
    assert!(tasan.is_empty(), "{}", tasan.join("\n"));
}

/// PERVAZ_RESIM klasörüne Başlat'ı ve sağ tık menüsünü çizer; dili PERVAZ_DIL
#[test]
#[ignore]
fn baslat_resmi() {
    let k = std::env::var("PERVAZ_RESIM").unwrap();
    let kod = std::env::var("PERVAZ_DIL").unwrap_or("tr".into());
    dil::sec(dil::DILLER.iter().position(|d| d.kod == kod).unwrap() as i32 + 1);
    crate::cizim::tema_sec(1);
    let c = Cizer::yeni().unwrap();
    let isci = Isci::yeni(Default::default()).unwrap();
    let mut b = Baslat::yeni(&c, 1.0).unwrap();
    let ad = |i: usize| ["Chrome", "Explorer", "Steam", "Visual Studio Code", "Spotify", "Blender", "Figma", "Paint", "Notepad"][i % 9].to_string();
    b.kisi = "Deniz".into();
    b.sabit = (0..9).map(|i| (format!("yok{i}"), ad(i))).collect();
    b.uygulamalar = (0..9).map(|i| (ad(i), format!("yok{i}"))).collect();
    b.sonlar = (0..4).map(|i| Son { ad: format!("{}.txt", ad(i)), yol: String::new(), ne_zaman: std::time::SystemTime::now() - std::time::Duration::from_secs(86400 * i as u64 + 500) }).collect();
    b.p.acik = true;
    b.olcul(&c);
    for (n, h) in ["ana", "guc", "menu", "ara", "tumu"].into_iter().enumerate() {
        (b.guc, b.menu, b.tumu) = (n == 1, None, n == 4);
        b.yazi = if n == 3 { "zzz".into() } else { String::new() };
        b.suz();
        if n == 2 { b.menu_ac(&c, &Ayar::coz(""), 3, 330.0, 150.0); }
        b.acik_boy = b.boy();
        crate::panel::RESME.set(Some((format!("{k}/b-{kod}-{h}"), EN, b.boy(), 1.5)));
        b.ciz(&c, &isci).unwrap();
    }
}
