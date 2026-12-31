// Alt+Tab: açık pencereler canlı görüntüleriyle, son kullanılandan eskiye dizilir.
use crate::dil;
use crate::cizim::*;
use crate::olay::{self, P};
use crate::panel::{Panel, pencere_ac};
use crate::pencereler as pen;
use crate::serit::Serit;
use crate::tarayici::Tab;
use windows::UI::Composition::Desktop::DesktopWindowTarget;
use windows::UI::Composition::{ContainerVisual, SpriteVisual};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::Dwm::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{HSTRING, Interface, Result, w};

/// Çubuğa gelen istekler: Tab, Shift+Tab, Alt bırakıldı, Esc ve ok tuşları
pub const ILERI: usize = 0;
pub const GERI: usize = 1;
pub const BITTI: usize = 2;
pub const VAZGEC: usize = 3;
pub const SOL: usize = 4;
pub const SAG: usize = 5;
pub const YUKARI: usize = 6;
pub const ASAGI: usize = 7;
pub const SIL: usize = 8;
pub const KAPAT: usize = 9;
pub const RAKAM: usize = 10;
pub const HARF: usize = 32;

fn sade(t: &str) -> String {
    t.chars().map(|c| match c { 'İ' | 'ı' => 'i', 'ς' => 'σ', _ => c }).flat_map(char::to_lowercase).filter(|c| *c != '\u{307}').collect()
}

pub struct Gez {
    tum: Vec<isize>,
    pub liste: Vec<isize>,
    pub sec: usize,
    pub suz: String,
}
impl Gez {
    pub fn yeni(liste: Vec<isize>, sec: usize) -> Self { Self { tum: liste.clone(), liste, sec, suz: String::new() } }

    pub fn yaz(&mut self, n: usize, bilgi: impl Fn(isize) -> (String, String)) -> bool {
        match n {
            SIL => if self.suz.pop().is_none() { return false; },
            RAKAM..=19 if !self.suz.is_empty() => self.suz.push(char::from(b'0' + (n - RAKAM) as u8)),
            HARF.. => match u32::try_from(n - HARF).ok().and_then(char::from_u32) {
                Some(c) if c.is_alphabetic() => self.suz.push(c),
                _ => return false,
            }
            _ => return false,
        }
        let ara = sade(&self.suz);
        let once = self.liste.get(self.sec);
        let yeni: Vec<_> = self.tum.iter().copied().filter(|h| {
            if ara.is_empty() { return true; }
            let (ad, baslik) = bilgi(*h);
            sade(&ad).contains(&ara) || sade(&baslik).contains(&ara)
        }).collect();
        self.sec = once.and_then(|h| yeni.iter().position(|x| x == h)).unwrap_or(0);
        self.liste = yeni;
        true
    }

    pub fn kapat(&self) {
        // düz WM_CLOSE bazı programlara dışarıdan kapatılıyormuş gibi görünür, kaydetmeyi sormazlar
        if let Some(&h) = self.liste.get(self.sec) { pen::kapat(h); }
    }

    // Kaydetme sorusuna henüz cevap verilmediyse kart da seçim de yerinde kalır.
    pub fn ayikla(&mut self, acik: impl Fn(isize) -> bool) -> bool {
        let n = self.tum.len();
        self.tum.retain(|h| acik(*h));
        if n == self.tum.len() { return false; }
        let n = self.liste.len();
        let once = self.liste.iter().take(self.sec).filter(|h| self.tum.contains(h)).count();
        self.liste.retain(|h| self.tum.contains(h));
        // yazılana uyan son pencere kapandıysa kalanlar gelir
        if n > 0 && self.liste.is_empty() { self.suz.clear(); self.liste.clone_from(&self.tum); }
        self.sec = once.min(self.liste.len().saturating_sub(1));
        n != self.liste.len() || self.suz.is_empty()
    }
}

#[test]
fn suzme() {
    assert_eq!(sade("İIıiI\u{307}"), "iiiii");
    assert_eq!(sade("ПРИВЕТ ΑθήΝΑΣ 日本"), sade("привет αθήνας 日本"));
    let mut g = Gez::yeni(vec![1, 2], 1);
    let bilgi = |h| if h == 1 { ("YAZI".into(), "Yeni".into()) } else { ("Web".into(), "İzmir".into()) };
    let harf = |c| HARF + c as usize;
    assert!(!g.yaz(RAKAM + 1, bilgi));
    for c in ['ı', 'z'] { g.yaz(harf(c), bilgi); }
    assert_eq!(g.liste, [2]);
    assert!(g.yaz(RAKAM + 1, bilgi) && g.liste.is_empty());
    g.yaz(SIL, bilgi);
    g.yaz(harf('w'), bilgi);
    assert!(g.liste.is_empty());
    for _ in 0..3 { g.yaz(SIL, bilgi); }
    for c in ['y', 'a', 'z', 'i'] { g.yaz(harf(c), bilgi); }
    assert_eq!(g.liste, [1]);
}

#[test]
fn secim_tasima() {
    let mut g = Gez::yeni(vec![1, 2, 3, 4], 1);
    assert!(!g.ayikla(|_| true));
    g.ayikla(|h| h != 2);
    assert_eq!(g.liste[g.sec], 3);
    g.ayikla(|h| h != 1);
    assert_eq!(g.liste[g.sec], 3);
    g.sec = 1;
    g.ayikla(|h| h != 4);
    assert_eq!(g.liste[g.sec], 3);
    g.ayikla(|_| false);
    assert_eq!(yurut(0, g.sec, &[], GERI), 0);
    let mut g = Gez::yeni(vec![1, 2, 3], 0);
    g.yaz(HARF + 'b' as usize, |h| (if h == 2 { "b" } else { "a" }.into(), String::new()));
    assert_eq!(g.liste, [2]);
    assert!(g.ayikla(|h| h != 2) && g.liste == [1, 3] && g.suz.is_empty());
}

/// Seçili kartın arkasındaki plaka görüntüden bu kadar taşar
const PAY: f32 = 9.0;
/// Görüntünün altından plakanın altına: başlık satırı
const YAZI: f32 = 40.0;
/// İki satır arası
const SATIR: f32 = 18.0;
const PANEL_KOSE: f32 = 26.0;
/// Seçili olmayan görüntüler azıcık geri durur
const GERIDE: f32 = 0.82;

#[derive(Clone, PartialEq, Debug)]
pub struct Duzen {
    /// görüntülerin ortak boyu
    pub boy: f32,
    kenar: f32, kose: f32,
    /// panelin eni ve boyu
    en: f32, yuk: f32,
    /// görünen satır, bütün satırlar
    sat: usize, toplam: usize,
    /// her kartın satırı, solu, eni
    pub yerler: Vec<(usize, f32, f32)>,
}

/// Kartları sırayı bozmadan satırlara böler. Satırlar birbirine yakın dolar: 5 pencere 4+1 değil 3+2 dizilir.
fn satirla(w: &[f32], ara: f32, en: f32) -> Vec<usize> {
    let dok = |en: f32| { let (mut s, mut x) = (0, 0.0); w.iter().map(|w| { if x > 0.0 && x + ara + w > en { s += 1; x = 0.0; } x += if x > 0.0 { ara + w } else { *w }; s }).collect::<Vec<usize>>() };
    let (mut son, mut e) = (dok(en), en);
    while e > 8.0 {
        e -= 8.0;
        let y = dok(e);
        if y.last() != son.last() { break; }
        son = y;
    }
    son
}
/// Her kart kendi penceresinin biçimindedir, hepsinin boyu aynıdır. Pencere azken büyük, çoğaldıkça küçülür;
/// en küçükte de sığmazsa satırlar kayar.
pub fn duzen(oran: &[f32], gen_: f32, yuk: f32) -> Duzen {
    let n = oran.len();
    let (kenar, ara, kose) = if n <= 3 { (32.0, 28.0, 18.0) } else { (28.0, 24.0, 14.0) };
    let (ge, yu) = ((gen_ * 0.9 - 2.0 * kenar).floor(), yuk * if yuk > gen_ { 0.62 } else { 0.7 });
    let mut boy = match n { 0..=3 => 238.0f32, 4..=6 => 204.0, _ => 176.0 };
    loop {
        let w: Vec<f32> = oran.iter().map(|o| (boy * o.clamp(0.72, 1.9)).round().max(112.0).min(ge)).collect();
        let sira = satirla(&w, ara, ge);
        let toplam = sira.last().map_or(1, |s| s + 1);
        let panel = |sat: usize| 2.0 * kenar - PAY + sat as f32 * (boy + YAZI + SATIR) - SATIR;
        if panel(toplam) > yu && boy > 108.0 { boy = (boy - 4.0).max(108.0); continue; }
        let sat = (1..=toplam).rev().find(|s| panel(*s) <= yu).unwrap_or(1);
        let satir_eni = |s: usize| { let l = sira.iter().zip(&w).filter(|x| *x.0 == s); l.clone().map(|x| x.1).sum::<f32>() + ara * (l.count().max(1) - 1) as f32 };
        let ic = (0..toplam).map(satir_eni).fold(0.0, f32::max);
        let (mut yerler, mut x) = (vec![], 0.0);
        for i in 0..n {
            // dolmayan satır ortalanır
            if i == 0 || sira[i] != sira[i - 1] { x = kenar + ((ic - satir_eni(sira[i])) / 2.0).round(); }
            yerler.push((sira[i], x, w[i]));
            x += w[i] + ara;
        }
        return Duzen { boy, kenar, kose, en: ic + 2.0 * kenar, yuk: panel(sat), sat, toplam, yerler };
    }
}
/// Yukarı ve aşağı, komşu satırda en yakın karta gider; olmayan bir yere götürmez.
pub fn yurut(n: usize, sec: usize, yerler: &[(usize, f32, f32)], yon: usize) -> usize {
    if n == 0 { return 0; }
    let komsu = |satir: Option<usize>| {
        let orta = |y: &(usize, f32, f32)| y.1 + y.2 / 2.0;
        let Some(ben) = yerler.get(sec).map(orta) else { return sec };
        yerler.iter().enumerate().filter(|y| Some(y.1.0) == satir).min_by(|a, b| (orta(a.1) - ben).abs().total_cmp(&(orta(b.1) - ben).abs())).map_or(sec, |y| y.0)
    };
    let satir = yerler.get(sec).map(|y| y.0);
    match yon {
        ILERI | SAG => (sec + 1) % n,
        GERI | SOL => (sec + n - 1) % n,
        YUKARI => komsu(satir.and_then(|s| s.checked_sub(1))),
        ASAGI => komsu(satir.map(|s| s + 1)),
        _ => sec,
    }
}
/// Kaynak görüntüde pencerenin kendisi: Windows'un görünmez kenar payı dışarıda kalır.
fn gorunen(h: HWND, b: SIZE) -> RECT {
    let bos = RECT { left: 0, top: 0, right: b.cx, bottom: b.cy };
    let (mut p, mut c) = (RECT::default(), RECT::default());
    unsafe {
        if GetWindowRect(h, &mut p).is_err() || DwmGetWindowAttribute(h, DWMWA_EXTENDED_FRAME_BOUNDS, &mut c as *mut _ as _, size_of::<RECT>() as u32).is_err() { return bos; }
    }
    // Windows boyu görünen pencereye göre söyler, ama yeri görünmez kenar payından başlayarak sayar
    let (x, y) = ((c.left - p.left).max(0), (c.top - p.top).max(0));
    let r = RECT { left: x, top: y, right: x + (c.right - c.left).min(b.cx), bottom: y + (c.bottom - c.top).min(b.cy) };
    if r.right - r.left > b.cx / 2 && r.bottom - r.top > b.cy / 2 { r } else { bos }
}
/// Pencerenin eni bölü boyu. Küçültülmüşse geri gelince alacağı biçim.
fn oran(h: HWND) -> f32 {
    unsafe {
        let mut r = RECT::default();
        let kucuk = IsIconic(h).as_bool();
        if kucuk {
            let mut y = WINDOWPLACEMENT { length: size_of::<WINDOWPLACEMENT>() as u32, ..Default::default() };
            if GetWindowPlacement(h, &mut y).is_ok() && !y.flags.contains(WPF_RESTORETOMAXIMIZED) { r = y.rcNormalPosition; }
        } else if DwmGetWindowAttribute(h, DWMWA_EXTENDED_FRAME_BOUNDS, &mut r as *mut _ as _, size_of::<RECT>() as u32).is_err() { let _ = GetWindowRect(h, &mut r); }
        let (en, boy) = ((r.right - r.left) as f32, (r.bottom - r.top) as f32);
        let o = if en > 0.0 && boy > 0.0 { en / boy } else { 16.0 / 9.0 };
        if kucuk { o.clamp(1.3, 1.78) } else { o }
    }
}

pub struct Kart {
    pub h: isize, pub ad: String, pub simge: Option<ID2D1Bitmap1>,
    /// başka ekrandaysa o ekranın numarası
    pub ekran: Option<u32>,
    /// simgesinin baskın rengi: küçültülmüş pencerenin kartını boyar
    pub ton: u32,
    /// sekmeleri olan pencere
    pub tarayici: bool,
}
/// `an` görüntünün şimdiki parlaklığı
struct Canli { t: isize, yer: RECT, dolu: bool, an: f32 }

pub struct Sekme {
    pub p: Panel,
    /// Canlı görüntüleri Windows panelin üstüne çizer. Onların da üstünde duran bu pencerede alttan yukarı:
    /// köşeleri yuvarlayan katman, seçimin plakası, başlıklar.
    ust: HWND,
    _hedef: DesktopWindowTarget,
    kok: ContainerVisual,
    ortu: SpriteVisual,
    plaka: SpriteVisual,
    yazi: SpriteVisual,
    tuval: Option<Tuval>,
    ytuval: Option<Tuval>,
    suz: String,
    /// sekme sayısını yazan düğmenin eni, yazısı kadar
    cip_en: std::cell::Cell<f32>,
    kartlar: Vec<Kart>,
    canli: Vec<Option<Canli>>,
    d: Duzen,
    pub sec: usize,
    ilk: usize,
    son: std::time::Instant,
    /// farenin son durduğu yer: panel altına açılınca ya da tuşla gezilince kımıldamayan fare seçim yapmaz
    pub fare: Option<(f32, f32)>,
    pub akar: bool,
    /// seçili tarayıcının sekmeleri
    pub serit: Serit,
    /// hangi pencerenin kaç sekmesi var
    sayilar: Vec<(isize, usize)>,
    /// adları beklenen pencere; tuşla istendiyse şeridin içine de girilir
    istenen: Option<(isize, bool)>,
    /// şeridin inebileceği yer: çubuğun üstü
    taban: i32,
    ana: RECT,
    /// fare şeride inerken üstünden geçtiği kart hemen seçilmez
    bekler: Option<(usize, std::time::Instant)>,
    iz: (f32, f32),
}
pub enum Sonuc { Yok, Ac(isize), Sec(usize), /** sekmelerinin adı okunsun */ Sekmeler(isize) }
pub enum Tus { Kartlarin, Seridin, Sekmeler(isize) }
impl Drop for Sekme { fn drop(&mut self) { self.birak(); unsafe { let _ = DestroyWindow(self.ust); } } }

pub fn karis(a: u32, b: u32, k: f32) -> u32 { [16, 8, 0].iter().fold(0, |t, s| { let (x, y) = ((a >> s & 255) as f32, (b >> s & 255) as f32); t | (((x + (y - x) * k).round() as u32) << s) }) }

/// Panelin zemini yukarıdan aşağı azıcık koyulaşır.
pub fn zemin() -> (u32, u32) { let t = tema(); if t.acik { (karis(t.zemin, 0xffffff, 0.45), t.zemin) } else { (karis(t.zemin, t.ortu, 0.072), karis(t.zemin, t.ortu, 0.032)) } }

impl Sekme {
    pub fn yeni(c: &Cizer, s: f32) -> Result<Self> {
        let (mut p, serit) = (Panel::yeni(c, s, PANEL_KOSE, true, false)?, Serit::yeni(c, s)?);
        p.sade = true;
        let ust = pencere_ac(w!("PervazSekme"), Some(olay::bos_proc), WS_EX_NOREDIRECTIONBITMAP | WS_EX_TRANSPARENT | WS_EX_LAYERED | WS_EX_NOACTIVATE)?;
        unsafe { SetLayeredWindowAttributes(ust, COLORREF(0), 255, LWA_ALPHA)?; }
        let (hedef, kok) = c.hedef(ust)?;
        let bos = c.duz(0, 0.0)?;
        let l = [c.parca(&bos, 0.0, 0.0, 1.0, 1.0)?, c.parca(&bos, 0.0, 0.0, 1.0, 1.0)?, c.parca(&bos, 0.0, 0.0, 1.0, 1.0)?];
        for v in &l { kok.Children()?.InsertAtTop(v)?; }
        let [ortu, plaka, yazi] = l;
        Ok(Self { p, ust, _hedef: hedef, kok, ortu, plaka, yazi, tuval: None, ytuval: None, suz: String::new(), cip_en: std::cell::Cell::new(82.0), kartlar: vec![], canli: vec![], d: duzen(&[1.6], 1920.0, 1080.0), sec: 0, ilk: 0, son: std::time::Instant::now(), fare: None, akar: false, serit, sayilar: vec![], istenen: None, taban: 0, ana: RECT::default(), bekler: None, iz: (0.0, 0.0) })
    }

    pub fn ac(&mut self, c: &Cizer, kartlar: Vec<Kart>, sec: usize, ana: RECT, taban: i32, suz: &str) -> Result<()> {
        let yeni = !self.acik();
        self.birak();
        self.serit.sakla();
        if yeni { self.sayilar.clear(); }
        self.suz = suz.into();
        (self.taban, self.ana, self.bekler, self.istenen) = (taban, ana, None, None);
        let s = self.p.s;
        let oranlar: Vec<f32> = kartlar.iter().map(|k| oran(pen::hw(k.h))).collect();
        self.d = duzen(&oranlar, (ana.right - ana.left) as f32 / s, (ana.bottom - ana.top) as f32 / s);
        if kartlar.is_empty() { (self.d.en, self.d.yuk) = (300.0, 98.0); }
        else if !suz.is_empty() { self.d.yuk += 24.0; }
        (self.kartlar, self.sec, self.ilk, self.fare) = (kartlar, sec, 0, None);
        self.kaydir();
        let (en, boy) = (self.d.en, self.d.yuk);
        let alt = (ana.top + ana.bottom) / 2 + (boy * s / 2.0).round() as i32;
        self.p.ac(c, (ana.left + ana.right) / 2, alt, en, boy, ana, false)?;
        let mut r = RECT::default();
        unsafe { GetWindowRect(self.p.h, &mut r)?; }
        let (gw, gh) = ((r.right - r.left) as f32, (r.bottom - r.top) as f32);
        if self.tuval.as_ref().is_none_or(|t| t.en != gw || t.boy != gh) {
            let (t, y) = (c.tuval(gw, gh)?, c.tuval(gw, gh)?);
            for (v, t) in [(&self.ortu, &t), (&self.yazi, &y)] { v.SetBrush(&t.firca)?; v.SetSize(v2(gw, gh))?; }
            (self.tuval, self.ytuval) = (Some(t), Some(y));
        }
        self.plaka_ciz(c)?;
        self.plaka.SetOpacity(if self.kartlar.is_empty() { 0.0 } else { 1.0 })?;
        self.canlandir(!yeni);
        self.ciz(c)?;
        self.yazilar(c)?;
        self.plaka_yerles(c, false)?;
        if yeni {
            let o = c.comp.CreateScalarKeyFrameAnimation()?;
            o.InsertKeyFrame(0.0, 0.0)?;
            o.InsertKeyFrame(1.0, 1.0)?;
            o.SetDuration(sure(90))?;
            self.kok.StartAnimation(&HSTRING::from("Opacity"), &o)?;
        }
        crate::panel::kucukse_ac(self.ust);
        unsafe { SetWindowPos(self.ust, Some(HWND_TOPMOST), r.left, r.top, gw as i32, gh as i32, SWP_NOACTIVATE | SWP_SHOWWINDOW)?; }
        (self.son, self.akar) = (std::time::Instant::now(), true);
        Ok(())
    }
    pub fn acik(&self) -> bool { self.p.acik }
    /// Alt basılıyken simge durumuna indirildi mi
    pub fn kucuk(&self) -> bool { unsafe { IsIconic(self.p.h).as_bool() || IsIconic(self.ust).as_bool() } }
    pub fn sakla(&mut self) {
        unsafe { let _ = ShowWindow(self.ust, SW_HIDE); }
        self.p.sakla();
        self.birak();
        self.kartlar.clear();
        self.akar = false;
        self.serit.sakla();
    }

    /// Seçili pencere ve kaç sekmesi olduğu; tek sekmelide yoktur.
    fn sekmeli(&self) -> Option<(isize, usize)> { let h = self.kartlar.get(self.sec)?.h; self.sayilar.iter().find(|x| x.0 == h && x.1 > 1).copied() }
    pub fn say_geldi(&mut self, c: &Cizer, h: isize, n: usize) -> Result<()> {
        self.sayilar.retain(|x| x.0 != h);
        self.sayilar.push((h, n));
        if self.kartlar.get(self.sec).is_some_and(|k| k.h == h) { self.yazilar(c)?; }
        Ok(())
    }
    /// Sekmelerin adı istendi; geldiğinde kart hâlâ seçiliyse şerit açılır.
    pub fn tab_geldi(&mut self, c: &Cizer, h: isize, t: Vec<Tab>) -> Result<()> {
        let Some((_, sec)) = self.istenen.filter(|x| x.0 == h) else { return Ok(()) };
        self.istenen = None;
        let Some(r) = self.yer(self.sec).filter(|_| self.acik() && t.len() > 1 && self.kartlar.get(self.sec).is_some_and(|k| k.h == h)) else { return Ok(()) };
        let (kart, panel) = (self.p.ekranda(r), self.p.ekranda(dik(0.0, 0.0, self.d.en, self.d.yuk)));
        self.serit.ac(c, h, t, panel, (kart.left + kart.right) / 2, self.taban, self.ana)?;
        if sec { self.serit.gir(c)?; }
        self.yazilar(c)
    }
    /// Seçili kartın başlık satırındaki "7 sekme" düğmesinin yeri
    fn cip(&self) -> Option<D2D_RECT_F> {
        self.sekmeli()?;
        let r = self.yer(self.sec)?;
        let en = if r.right - r.left > self.cip_en.get() + 98.0 { self.cip_en.get() } else { 44.0 };
        Some(dik(r.right - 2.0 - en, r.bottom + 9.0, r.right - 2.0, r.bottom + 31.0))
    }
    /// Sekme adlarını okutmak gerekiyorsa hangi pencereninki olduğunu verir.
    fn iste(&mut self, gir: bool) -> Option<isize> {
        let h = self.kartlar.get(self.sec)?.h;
        if self.serit.acik() { return None; }
        // adları zaten bekleniyor: tuş sonradan geldiyse içine de girilir
        if let Some(x) = self.istenen.as_mut().filter(|x| x.0 == h) { x.1 |= gir; return None; }
        self.istenen = Some((h, gir));
        Some(h)
    }
    /// Şeritte seçilen sekme: hangi pencerenin kaçıncısı
    pub fn sekmesi(&self) -> Option<(isize, usize)> { if self.serit.acik() { Some((self.serit.h, self.serit.sec?)) } else { None } }
    /// Şeridin üstündeki gölge payına gelen fare, panelin noktasına çevrilir.
    pub fn yukari(&self, p: &P) -> Option<P> {
        let (mut a, mut b) = (RECT::default(), RECT::default());
        unsafe { GetWindowRect(self.serit.p.h, &mut a).ok()?; GetWindowRect(self.p.h, &mut b).ok()?; }
        let yer = |x: f32, y: f32| (y < self.serit.p.pay()).then(|| (x + (a.left - b.left) as f32, y + (a.top - b.top) as f32));
        match p { P::Teker(n) => { let mut f = POINT::default(); unsafe { GetCursorPos(&mut f).ok()?; } yer((f.x - a.left) as f32, (f.y - a.top) as f32).map(|_| P::Teker(*n)) } P::Fare(x, y) => yer(*x, *y).map(|(x, y)| P::Fare(x, y)), P::Birak(x, y) => yer(*x, *y).map(|(x, y)| P::Birak(x, y)), _ => None }
    }
    pub fn serit_tus(&mut self, c: &Cizer, n: usize) -> Result<Tus> {
        let altta = self.d.yerler.get(self.sec).is_some_and(|y| y.0 + 1 < self.d.toplam);
        self.bekler = None;
        if self.serit.tus(c, n, altta)? { return Ok(Tus::Seridin); }
        // aşağı ok önce sekmelere iner
        // (panel yeni açıldıysa daha sayılmamış olabilir)
        let sayilmadi = self.kartlar.get(self.sec).is_some_and(|k| k.tarayici && self.sayilar.iter().all(|x| x.0 != k.h));
        if n == ASAGI && !self.serit.acik() && (sayilmadi || self.sekmeli().is_some()) { return Ok(self.iste(true).map_or(Tus::Seridin, Tus::Sekmeler)); }
        Ok(Tus::Kartlarin)
    }
    /// Fare şeride varmadan bir kartın üstünde durduysa o kart seçilir.
    pub fn bekleyen(&mut self) -> Option<usize> { if self.bekler?.1.elapsed().as_millis() < 160 { return None; } self.bekler.take().map(|b| b.0) }
    fn birak(&mut self) { for k in self.canli.drain(..).flatten() { unsafe { let _ = DwmUnregisterThumbnail(k.t); } } }

    /// Seçilen satır görünmüyorsa oraya kayar.
    fn kaydir(&mut self) -> bool {
        let (eski, satir) = (self.ilk, self.d.yerler.get(self.sec).map_or(0, |y| y.0));
        self.ilk = self.ilk.min(satir).max((satir + 1).saturating_sub(self.d.sat));
        eski != self.ilk
    }
    /// Kartın görüntüsünün yeri. Kaydırılmış satırlardakilerin yeri yoktur.
    fn yer(&self, i: usize) -> Option<D2D_RECT_F> {
        let (satir, x, en) = *self.d.yerler.get(i)?;
        let satir = satir.checked_sub(self.ilk).filter(|s| *s < self.d.sat)?;
        let y = self.d.kenar + if self.suz.is_empty() { 0.0 } else { 24.0 } + satir as f32 * (self.d.boy + YAZI + SATIR);
        Some(dik(x, y, x + en, y + self.d.boy))
    }
    fn piksel(&self, r: &D2D_RECT_F) -> RECT {
        let f = |v: f32| (self.p.pay() + v * self.p.s).round() as i32;
        RECT { left: f(r.left), top: f(r.top), right: f(r.right), bottom: f(r.bottom) }
    }
    fn parlaklik(&self, i: usize) -> f32 { if i == self.sec { 1.0 } else { GERIDE } }

    fn canlandir(&mut self, hazir: bool) {
        self.birak();
        self.canli = (0..self.kartlar.len()).map(|i| unsafe {
            let h = pen::hw(self.kartlar[i].h);
            let r = self.piksel(&self.yer(i)?);
            // küçültülmüş pencerenin canlı görüntüsü yoktur
            if IsIconic(h).as_bool() { return None; }
            let t = DwmRegisterThumbnail(self.p.h, h).ok()?;
            let b = DwmQueryThumbnailSourceSize(t).unwrap_or_default();
            let k = gorunen(h, b);
            let (en, boy, w, h) = ((r.right - r.left) as f32, (r.bottom - r.top) as f32, (k.right - k.left).max(1) as f32, (k.bottom - k.top).max(1) as f32);
            let oran = (w / h) / (en / boy);
            let an = if hazir { self.parlaklik(i) } else { 0.0 };
            let mut a = DWM_THUMBNAIL_PROPERTIES { dwFlags: DWM_TNP_RECTDESTINATION | DWM_TNP_RECTSOURCE | DWM_TNP_VISIBLE | DWM_TNP_OPACITY, rcDestination: r, opacity: (an * 255.0) as u8, fVisible: true.into(), ..Default::default() };
            // kart pencerenin biçimindedir; çok uzun ya da çok yassı olanın fazlası kırpılır. Ufacık pencere büyütülmez, kartın ortasında durur.
            let dolu = (0.6..1.7).contains(&oran) && h >= boy * 0.7;
            if dolu {
                let (kw, kh) = if oran > 1.0 { (h * en / boy, h) } else { (w, w * boy / en) };
                // boyu uzun pencerenin üstü, yani başlığı kalır
                a.rcSource = RECT { left: k.left + ((w - kw) / 2.0).round() as i32, top: k.top, right: k.left + ((w + kw) / 2.0).round() as i32, bottom: k.top + kh.round() as i32 };
            } else {
                a.rcSource = k;
                let o = ((en - 20.0) / w).min((boy - 20.0) / h).min(1.0);
                let (kw, kh) = ((w * o).round() as i32, (h * o).round() as i32);
                let (x, y) = (r.left + (en as i32 - kw) / 2, r.top + (boy as i32 - kh) / 2);
                a.rcDestination = RECT { left: x, top: y, right: x + kw, bottom: y + kh };
            }
            if DwmUpdateThumbnailProperties(t, &a).is_err() { let _ = DwmUnregisterThumbnail(t); return None; }
            Some(Canli { t, yer: a.rcDestination, dolu, an })
        }).collect();
    }

    /// Açılırken görüntüler panelle birlikte belirir, seçim değişince biri öne çıkar öteki geri çekilir.
    pub fn adim(&mut self) {
        let k = (self.son.elapsed().as_secs_f32() / 0.085).min(0.5);
        self.son = std::time::Instant::now();
        let mut akar = false;
        for i in 0..self.canli.len() {
            let hedef = self.parlaklik(i);
            let Some(x) = self.canli[i].as_mut().filter(|x| x.an != hedef) else { continue };
            x.an = if x.an < hedef { (x.an + k).min(hedef) } else { (x.an - k).max(hedef) };
            akar |= x.an != hedef;
            let a = DWM_THUMBNAIL_PROPERTIES { dwFlags: DWM_TNP_OPACITY, opacity: (x.an * 255.0).round() as u8, ..Default::default() };
            unsafe { let _ = DwmUpdateThumbnailProperties(x.t, &a); }
        }
        self.akar = akar;
    }

    fn ciz(&self, c: &Cizer) -> Result<()> {
        let (s, t) = (self.p.s, tema());
        let (zu, za) = zemin();
        let kutu = karis(zu, t.ortu, 0.05);
        let i = 1.0 / s;
        let (en, boy) = (self.p.en().unwrap_or(0.0) / s, self.p.boy().unwrap_or(0.0) / s);
        self.p.ciz(c, |k| {
            k.gecisli(dik(i, i, en - i, boy - i), PANEL_KOSE - i, (zu, za), 1.0)?;
            k.cerceve(dik(i, i, en - i, boy - i), PANEL_KOSE - i, 1.0, t.ortu, if t.acik { 0.05 } else { 0.10 })?;
            if !self.suz.is_empty() {
                k.yazi(&self.suz, dik(18.0, 10.0, en - 18.0, 38.0), 14.0, 500, Hiza::Orta, silik())?;
            }
            if self.kartlar.is_empty() {
                k.yazi(dil::c("Eşleşen pencere yok"), dik(12.0, 38.0, en - 12.0, 80.0), 16.0, 500, Hiza::Orta, murekkep())?;
            }
            for (i, x) in self.kartlar.iter().enumerate() {
                let Some(r) = self.yer(i) else { continue };
                match self.canli.get(i).and_then(|c| c.as_ref()) {
                    Some(c) if c.dolu => {}
                    Some(_) => k.kutu(r, self.d.kose, kutu, 1.0)?,
                    None => {
                        // küçültülmüş pencere: simgesi, kendi renginin hafif ışığında
                        k.isikli(r, self.d.kose, (karis(kutu, x.ton, if t.acik { 0.22 } else { 0.26 }), karis(kutu, x.ton, 0.05)))?;
                        k.cerceve(r, self.d.kose, 1.0, t.ortu, 0.07)?;
                        if let Some(b) = &x.simge {
                            let (ox, oy) = (((r.left + r.right) / 2.0).round(), ((r.top + r.bottom) / 2.0).round());
                            k.resim(b, dik(ox - 28.0, oy - 28.0, ox + 28.0, oy + 28.0));
                        }
                    }
                }
            }
            if self.d.toplam > self.d.sat {
                let (ust, uz) = (self.d.kenar, boy - 2.0 * self.d.kenar);
                let (a, b) = (self.ilk as f32 / self.d.toplam as f32, (self.ilk + self.d.sat) as f32 / self.d.toplam as f32);
                k.kutu(dik(en - 12.0, ust, en - 8.0, ust + uz), 2.0, t.ortu, 0.08)?;
                k.kutu(dik(en - 12.0, ust + uz * a, en - 8.0, ust + uz * b), 2.0, t.ortu, 0.38)?;
            }
            Ok(())
        })?;
        let Some(tu) = &self.tuval else { return Ok(()) };
        tu.ciz(|dc| unsafe {
            let fab = dc.GetFactory()?;
            let py = |v: f32| self.p.pay() + v * s;
            let d = [D2D1_GRADIENT_STOP { position: 0.0, color: renk(zu, 1.0) }, D2D1_GRADIENT_STOP { position: 1.0, color: renk(za, 1.0) }];
            let g = dc.cast::<ID2D1RenderTarget>()?.CreateGradientStopCollection(&d, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP)?;
            let zemin = dc.CreateLinearGradientBrush(&D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES { startPoint: v2(0.0, py(i)), endPoint: v2(0.0, py(boy - i)) }, None, &g)?;
            let duz = dc.CreateSolidColorBrush(&renk(kutu, 1.0), None)?;
            let cizgi = dc.CreateSolidColorBrush(&renk(t.ortu, if t.acik { 0.10 } else { 0.09 }), None)?;
            for x in self.canli.iter().flatten() {
                // görüntünün dört köşesi arkasındaki renkle örtülür, kenarına ince bir çizgi gelir
                let r = D2D_RECT_F { left: x.yer.left as f32, top: x.yer.top as f32, right: x.yer.right as f32, bottom: x.yer.bottom as f32 };
                let yay = if x.dolu { self.d.kose } else { 8.0 } * s;
                let (a, b) = (fab.CreateRectangleGeometry(&r)?, fab.CreateRoundedRectangleGeometry(&yuvar(r, yay))?);
                let g = fab.CreateGeometryGroup(D2D1_FILL_MODE_ALTERNATE, &[Some(a.cast()?), Some(b.cast()?)])?;
                if x.dolu { dc.FillGeometry(&g, &zemin, None); } else { dc.FillGeometry(&g, &duz, None); }
                dc.DrawRoundedRectangle(&yuvar(dik(r.left + 0.5, r.top + 0.5, r.right - 0.5, r.bottom - 0.5), yay - 0.5), &cizgi, 1.0, None);
            }
            Ok(())
        })
    }
    /// Başlıklar plakanın üstündedir. Seçilenin yazısı parlar, başka ekrandaysa o ekran yazar.
    fn yazilar(&self, c: &Cizer) -> Result<()> {
        let Some(tu) = &self.ytuval else { return Ok(()) };
        let (s, pay) = (self.p.s, self.p.pay() / self.p.s);
        if let Some((_, n)) = self.sekmeli() { self.cip_en.set((c.en(&dil::d("{0} sekme", &[&n]), 11.0, 600) + 30.0).max(82.0)); }
        tu.ciz(|dc| {
            let k = Kalem { dc, c, s, ayna: 0.0 };
            for (i, x) in self.kartlar.iter().enumerate() {
                let Some(r) = self.yer(i) else { continue };
                let (secili, y) = (i == self.sec, r.bottom + pay + 9.0);
                let (mut sol, mut sag) = (r.left + pay + 2.0, r.right + pay - 4.0);
                if let Some(b) = &x.simge { k.resim(b, dik(sol, y, sol + 22.0, y + 22.0)); sol += 30.0; }
                if let Some(r) = self.cip().filter(|_| secili) {
                    let r = dik(r.left + pay, r.top + pay, r.right + pay, r.bottom + pay);
                    let acik = self.serit.acik();
                    k.kutu(r, 11.0, if acik { secim() } else { tema().ortu }, if acik { 0.30 } else { 0.10 })?;
                    let n = self.sekmeli().map_or(0, |x| x.1);
                    k.yazi(&if r.right - r.left > 60.0 { dil::d("{0} sekme", &[&n]) } else { n.to_string() }, dik(r.left + 9.0, r.top, r.right - 20.0, r.bottom), 11.0, 600, Hiza::Sol, murekkep())?;
                    k.ikon("\u{e70d}", dik(r.right - 20.0, r.top, r.right - 6.0, r.bottom), 8.0, murekkep())?;
                    sag = r.left - 8.0;
                }
                if let Some(n) = x.ekran.filter(|_| secili && sag - sol > 150.0) {
                    let t = dil::d("{0}. ekran", &[&n]);
                    let en = c.en(&t, 11.0, 500) + 2.0;
                    k.yazi(&t, dik(sag - en, y, sag, y + 22.0), 11.0, 500, Hiza::Sag, silik())?;
                    sag -= en + 8.0;
                }
                k.yazi(&x.ad, dik(sol, y, sag, y + 22.0), 13.0, 500, Hiza::Sol, if secili { murekkep() } else { silik() })?;
            }
            Ok(())
        })
    }

    /// Plaka görüntünün yerinde boştur, kendisi canlı görüntünün üstünden geçer. Kartların eni değişik olduğu için ortası esner.
    fn plaka_ciz(&self, c: &Cizer) -> Result<()> {
        let (s, t, kose) = (self.p.s, tema(), self.d.kose);
        let uc = ((kose + YAZI) * s).ceil();
        let n = 2.0 * uc + 8.0;
        let f = c.yuzey(n, n, |dc| unsafe {
            let fab = dc.GetFactory()?;
            let (dis, ic) = (dik(0.0, 0.0, n, n), dik((PAY * s).round(), (PAY * s).round(), n - (PAY * s).round(), n - (YAZI * s).round()));
            let (a, b) = (fab.CreateRoundedRectangleGeometry(&yuvar(dis, (kose + PAY) * s))?, fab.CreateRoundedRectangleGeometry(&yuvar(ic, kose * s))?);
            let g = fab.CreateGeometryGroup(D2D1_FILL_MODE_ALTERNATE, &[Some(a.cast()?), Some(b.cast()?)])?;
            let zemin = karis(zemin().0, t.ortu, if t.acik { 0.11 } else { 0.13 });
            dc.FillGeometry(&g, &dc.CreateSolidColorBrush(&renk(zemin, 1.0), None)?, None);
            Kalem { dc, c, s, ayna: 0.0 }.cerceve(dik(0.0, 0.0, n / s, n / s), kose + PAY, 2.0, secim(), 1.0)
        })?;
        self.plaka.SetBrush(&c.esneyen(&f, uc)?)
    }
    fn plaka_yerles(&self, c: &Cizer, kayarak: bool) -> Result<()> {
        let Some(r) = self.yer(self.sec) else { return Ok(()) };
        let r = self.piksel(&r);
        let (pay, yazi) = ((PAY * self.p.s).round(), (YAZI * self.p.s).round());
        let (yer, boyu) = (v3(r.left as f32 - pay, r.top as f32 - pay), v2((r.right - r.left) as f32 + 2.0 * pay, (r.bottom - r.top) as f32 + pay + yazi));
        if !kayarak {
            for a in ["Offset", "Size"] { let _ = self.plaka.StopAnimation(&HSTRING::from(a)); }
            self.plaka.SetOffset(yer)?;
            return self.plaka.SetSize(boyu);
        }
        let yay = c.comp.CreateCubicBezierEasingFunction(v2(0.2, 0.8), v2(0.2, 1.0))?;
        let a = c.comp.CreateVector3KeyFrameAnimation()?;
        a.InsertExpressionKeyFrame(0.0, &HSTRING::from("this.StartingValue"))?;
        a.InsertKeyFrameWithEasingFunction(1.0, yer, &yay)?;
        a.SetDuration(sure(130))?;
        let b = c.comp.CreateVector2KeyFrameAnimation()?;
        b.InsertExpressionKeyFrame(0.0, &HSTRING::from("this.StartingValue"))?;
        b.InsertKeyFrameWithEasingFunction(1.0, boyu, &yay)?;
        b.SetDuration(sure(130))?;
        self.plaka.StartAnimation(&HSTRING::from("Offset"), &a)?;
        self.plaka.StartAnimation(&HSTRING::from("Size"), &b)
    }

    pub fn secim(&mut self, c: &Cizer, sec: usize) -> Result<()> {
        if sec == self.sec || sec >= self.kartlar.len() { return Ok(()); }
        self.sec = sec;
        let kaydi = self.kaydir();
        if kaydi { self.canlandir(true); self.ciz(c)?; }
        else if !self.akar { (self.son, self.akar) = (std::time::Instant::now(), true); }
        (self.istenen, self.bekler) = (None, None);
        self.serit.p.kapat(c)?;
        self.yazilar(c)?;
        self.plaka_yerles(c, !kaydi)
    }
    pub fn yerler(&self) -> &[(usize, f32, f32)] { &self.d.yerler }

    pub fn isle(&mut self, o: P) -> Sonuc {
        let bul = |m: &Self, x: f32, y: f32| { let (x, y) = m.p.nokta(x, y); (0..m.kartlar.len()).find(|i| m.yer(*i).is_some_and(|r| icinde(&dik(r.left, r.top, r.right, r.bottom + YAZI), x, y))) };
        match o {
            P::Fare(x, y) => {
                let (fx, fy) = *self.fare.get_or_insert((x, y));
                if fx.is_finite() && (x - fx).hypot(y - fy) < 6.0 { return Sonuc::Yok; }
                // bir kez kımıldadı, artık izlenir
                self.fare = Some((f32::NAN, f32::NAN));
                let (dx, dy) = (x - self.iz.0, y - self.iz.1);
                self.iz = (x, y);
                let i = bul(self, x, y).filter(|i| *i != self.sec);
                let (px, py) = self.p.nokta(x, y);
                if i.is_none() && self.cip().is_some_and(|r| icinde(&r, px, py)) { return self.iste(false).map_or(Sonuc::Yok, Sonuc::Sekmeler); }
                // sekmelere inen fare alttaki kartlara takılmaz
                if let Some(i) = i && self.serit.acik() && dy > 0.0 && dy > dx.abs() * 0.6 {
                    if self.bekler.is_none_or(|b| b.0 != i) { self.bekler = Some((i, std::time::Instant::now())); }
                    return Sonuc::Yok;
                }
                self.bekler = None;
                i.map_or(Sonuc::Yok, Sonuc::Sec)
            }
            P::Cikti => { self.bekler = None; Sonuc::Yok }
            P::Birak(x, y) => {
                let (px, py) = self.p.nokta(x, y);
                if self.cip().is_some_and(|r| icinde(&r, px, py)) { return self.iste(false).map_or(Sonuc::Yok, Sonuc::Sekmeler); }
                bul(self, x, y).map_or(Sonuc::Yok, |i| Sonuc::Ac(self.kartlar[i].h))
            }
            P::Teker(n) => Sonuc::Sec(yurut(self.kartlar.len().max(1), self.sec, &[], if n > 0 { GERI } else { ILERI })),
            _ => Sonuc::Yok,
        }
    }
}

#[test]
fn dizilis() {
    let d = |n: usize, g, y| { let d = duzen(&vec![16.0 / 9.0; n], g, y); (d.boy as i32, (0..d.toplam).map(|s| d.yerler.iter().filter(|y| y.0 == s).count()).collect::<Vec<_>>()) };
    let (g, y) = (1920.0, 1080.0);
    assert_eq!([1, 2, 3, 5].map(|n| d(n, g, y)), [(238, vec![1]), (238, vec![2]), (238, vec![3]), (204, vec![3, 2])]);
    assert_eq!(d(9, g, y).1, [5, 4]);
    // panel hiçbir ekranda taşmaz, kart kaybolmaz, satırlar sırayla dolar
    for (g, y) in [(g, y), (1080.0, 1920.0), (1280.0, 720.0), (800.0, 500.0)] {
        for n in 1..60 {
            let o: Vec<f32> = (0..n).map(|i| [1.78, 0.5, 1.3, 3.9, 1.0, 1.6][i % 6]).collect();
            let d = duzen(&o, g, y);
            assert!(d.en <= g * 0.9 + 1.0 && d.yuk <= y * 0.7 + 1.0 && d.yerler.len() == n && d.sat >= 1 && d.sat <= d.toplam, "{n} {g} {d:?}");
            assert!(d.yerler.iter().all(|k| k.1 >= d.kenar - 0.5 && k.1 + k.2 <= d.en - d.kenar + 0.5 && k.2 >= 112.0), "{n} {g} {d:?}");
            assert!(d.yerler.windows(2).all(|k| (k[0].0 == k[1].0 && k[0].1 + k[0].2 < k[1].1) || k[0].0 + 1 == k[1].0));
        }
    }
}
#[test]
fn ok_tuslari() {
    // üstte 0 1 2, altta 3 4 (ortalanmış)
    let y = [(0, 0.0, 100.0), (0, 120.0, 100.0), (0, 240.0, 100.0), (1, 60.0, 100.0), (1, 180.0, 100.0)];
    assert_eq!([ILERI, GERI, SOL, SAG].map(|n| yurut(5, 4, &y, n)), [0, 3, 3, 0]);
    assert_eq!([0, 2, 4].map(|n| yurut(5, n, &y, ASAGI)), [3, 4, 4]);
    assert_eq!([3, 4, 1].map(|n| yurut(5, n, &y, YUKARI)), [0, 1, 1]);
    assert_eq!((yurut(1, 0, &[], ILERI), yurut(5, 2, &[], ASAGI)), (0, 2));
}
