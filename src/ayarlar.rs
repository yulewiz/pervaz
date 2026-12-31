// Pervaz'ın ayar penceresi. Kaydet düğmesi yoktur, değişen her şey çubukta o anda görünür.
use crate::dil::{self, DILLER};
use crate::ayar::{Ayar, EN_BUYUK, EN_KUCUK};
use crate::cizim::*;
use crate::fitil::{MASKOTLAR, olanlar, portreler};
use crate::olay::{self, P};
use crate::panel::Panel;
use std::time::Instant;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Direct2D::Common::{D2D_RECT_F, D2D1_COLOR_F};
use windows::Win32::Graphics::Direct2D::ID2D1Bitmap1;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{Result, w};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum K { Boyut, Simge, Genislik, Alt, Kose, Buyume, Tema, Hal, Bek, Claude, Codex, Ses, Tarih, Acilis, WinCubugu, Ekranlar, Tus, Isaret, Fitil, Isik, Sahne, Tepsi, Sekme, Ilk, Klasor, Maskot, Haber, Zil, Dil, Pil, Klavye, Masaustu, HaberGpt, Kalan }
const SAY: usize = K::Kalan as usize + 1;
/// Öbür ekranların çubuğuna da işleyen ayarlar
pub const ORTAK: [K; 32] = [K::Masaustu, K::Pil, K::Klavye, K::Dil, K::Boyut, K::Simge, K::Genislik, K::Alt, K::Kose, K::Buyume, K::Tema, K::Hal, K::Bek, K::Claude, K::Codex, K::Ses, K::Tarih, K::WinCubugu, K::Ekranlar, K::Tus, K::Isaret, K::Fitil, K::Isik, K::Sahne, K::Tepsi, K::Sekme, K::Klasor, K::Maskot, K::Haber, K::HaberGpt, K::Zil, K::Kalan];

enum Satir {
    Kay(K, &'static str, i32, i32, i32),
    Sec(K, &'static str, &'static [&'static str]),
    /// tema kartları
    Kartlar(K),
    /// manzaralı temaların büyük kartları
    Manzaralar(K),
    /// resimli üç duruş: değeri ve adı
    Haller(K, &'static str, [(i32, &'static str); 3]),
    /// kareleri hazır olan maskotların kartları
    Maskotlar(K),
    /// ilki Windows'un dili
    Diller(K),
    /// Başlat işaretleri
    Isaretler(K, &'static str),
    Anahtar(K, &'static str, &'static str),
    Dugme(K, &'static str, &'static str, &'static str),
}
const SAYFALAR: &[(&str, &str, &[Satir])] = &[
    ("Görünüm", "\u{E9E9}", &[
        Satir::Kay(K::Boyut, "Çubuk boyutu", EN_KUCUK, EN_BUYUK, 5),
        Satir::Kay(K::Simge, "Simge boyutu", 50, 100, 5),
        Satir::Kay(K::Genislik, "Genişlik", 0, 100, 5),
        Satir::Kay(K::Alt, "Alttan uzaklık", 0, 28, 1),
        Satir::Kay(K::Kose, "Köşe yuvarlaklığı", 0, 100, 5),
    ]),
    ("Tema", "\u{E790}", &[Satir::Kartlar(K::Tema)]),
    ("Manzara", "\u{E91B}", &[
        Satir::Manzaralar(K::Tema),
        Satir::Sec(K::Sahne, "Hareket", &["Kapalı", "Sakin", "Canlı"]),
    ]),
    ("Davranış", "\u{E740}", &[
        Satir::Haller(K::Hal, "Çubuğun duruşu", [(2, "Hep boydan boya"), (0, "Gerekince uzar"), (1, "Aşağı iner")]),
        Satir::Sec(K::Buyume, "Simge büyümesi", &["Kapalı", "Hafif", "Belirgin"]),
        Satir::Sec(K::Bek, "Kenarda bekleme", &["Kısa", "Normal", "Uzun"]),
        Satir::Anahtar(K::Haber, "Claude haber versin", "İşini bitirince ya da senden cevap beklerken"),
        Satir::Anahtar(K::HaberGpt, "ChatGPT haber versin", "Codex işini bitirince ya da senden cevap beklerken"),
    ]),
    ("Maskot", "\u{E945}", &[
        Satir::Maskotlar(K::Maskot),
        Satir::Sec(K::Fitil, "Maskot", &["Kapalı", "Sakin", "Oyuncu"]),
        Satir::Anahtar(K::Isik, "Kenarda dolaşan ışık", "Aşağı inen çubuk açıkken arada bir geçer"),
    ]),
    ("Çubukta", "\u{E75A}", &[
        Satir::Isaretler(K::Isaret, "Başlat işareti"),
        Satir::Anahtar(K::Claude, "Claude limiti", ""),
        Satir::Anahtar(K::Codex, "Codex limiti", ""),
        Satir::Anahtar(K::Tepsi, "Simge tepsisi", "Arka planda duran uygulamalar okun içinde"),
        Satir::Anahtar(K::Ses, "Ses ve ağ", ""),
        Satir::Anahtar(K::Pil, "Pil", ""),
        Satir::Anahtar(K::Klavye, "Klavye dili", ""),
        Satir::Anahtar(K::Tarih, "Tarih", "Kapalıyken saat tek başına durur"),
        Satir::Anahtar(K::Zil, "Bildirim zili", "Kapalıyken zil saat menüsünde durur"),
    ]),
    ("Pencereler", "\u{E737}", &[
        Satir::Anahtar(K::Kalan, "Kaldığın yeri sor", "Bilgisayar açılınca, son açık uygulamaları geri getireyim mi der"),
        Satir::Anahtar(K::Klasor, "Klasörleri Pervaz'a uydur", "Başlık temanın rengini alır, tuşlar kırmızı, sarı, yeşil olur"),
        Satir::Anahtar(K::Sekme, "Alt+Tab'ı Pervaz göstersin", "Oyunda ve tam ekranda Windows'unki açılır"),
        Satir::Anahtar(K::Masaustu, "Masaüstü köşesi", "Çubuğun en sağına tıklayınca pencereler iner"),
    ]),
    ("Dil", "\u{F2B7}", &[Satir::Diller(K::Dil)]),
    ("Sistem", "\u{E770}", &[
        Satir::Anahtar(K::Acilis, "Bilgisayarla birlikte aç", ""),
        Satir::Anahtar(K::WinCubugu, "Windows çubuğunu gizle", "Pervaz kapanınca kendiliğinden geri gelir"),
        Satir::Anahtar(K::Ekranlar, "Bütün ekranlarda göster", ""),
        Satir::Anahtar(K::Tus, "Windows tuşu Pervaz'ın Başlat'ını açsın", "Win+1…9 da çubuktaki uygulamaları sırasıyla açar"),
        Satir::Dugme(K::Ilk, "Görünüm ve çubuktakiler", "Başlat'a sabitlediklerin kalır", "İlk hâline döndür"),
    ]),
];

/// Tabloda duran metinler, dil denemesi için
#[cfg(test)]
pub fn metinler() -> Vec<&'static str> {
    SAYFALAR.iter().flat_map(|s| std::iter::once(s.0).chain(s.2.iter().flat_map(|s| match s {
        Satir::Kay(_, a, ..) | Satir::Isaretler(_, a) => vec![*a],
        Satir::Sec(_, a, l) => std::iter::once(*a).chain(l.iter().copied()).collect(),
        Satir::Haller(_, a, l) => std::iter::once(*a).chain(l.iter().map(|x| x.1)).collect(),
        Satir::Anahtar(_, a, b) => vec![*a, *b],
        Satir::Dugme(_, a, b, c) => vec![*a, *b, *c],
        _ => vec![],
    }))).collect()
}

#[derive(Clone, Copy, PartialEq)]
enum Hedef { Kapat, Sayfa(usize), Satir(K), Secenek(K, i32) }
pub enum Sonuc { Yok, Kapan, Deger(K, i32), Bitti }

const EN: f32 = 640.0;
pub const BOY: f32 = 492.0;
const YAN: f32 = 172.0;
const SOL: f32 = 200.0;
const SAG: f32 = EN - 28.0;
const UST: f32 = 60.0;
const KIRMIZI: u32 = 0xff5f57;

pub struct Ayarlar {
    pub p: Panel,
    /// Tıklamayı alan pencere. Gölge payı alttaki pencerelere geçsin diye görüntüden ayrıdır.
    pub h: HWND,
    sayfa: usize,
    sicak: Option<Hedef>,
    surukle: Option<K>,
    basili: Option<Hedef>,
    tasi: Option<(POINT, RECT)>,
    yer: Option<(i32, i32)>,
    etkin: bool,
    canli: [f32; SAY],
    parlak: [f32; SAY],
    yan_y: f32,
    /// sayfa pencereden uzunsa ne kadar kaydığı ve kayacağı yer
    kay: (f32, f32),
    /// çubuğun duruşu: kenarda bekleme yalnız aşağı inende, köşe yuvarlaklığı boydan boya olmayanda sorulur
    hal: i32,
    gecis: f32,
    /// geçiş sürüyor, her karede yeniden çizilir
    pub kayar: bool,
    son: Instant,
    /// manzara resimleri, sayfaları ilk açıldığında okunur
    resimler: std::cell::OnceCell<Vec<Option<ID2D1Bitmap1>>>,
    /// maskotların o temadaki resimleri: temanın kodu, resimler ve ayaklarının bastığı nokta
    portre: std::cell::RefCell<(&'static str, Vec<(usize, ID2D1Bitmap1, f32, f32)>)>,
}

fn metin(k: K, v: i32) -> String {
    match (k, v) {
        (K::Genislik, 0) => dil::c("İçeriği kadar").into(),
        (K::Genislik, 100) => dil::c("Ekran boyu").into(),
        (K::Alt, 0) => dil::c("Yapışık").into(),
        (K::Alt, v) => dil::d("{0} piksel", &[&v]),
        (_, v) => dil::yuzde(v),
    }
}
fn boyu(s: &Satir) -> f32 { match s { Satir::Kay(..) => 66.0, Satir::Sec(..) => 60.0, Satir::Kartlar(_) => 2.0 * KART_Y, Satir::Manzaralar(_) => 2.0 * 142.0 + 14.0, Satir::Haller(..) => 184.0, Satir::Diller(_) => 58.0 * (DILLER.len() + 1).div_ceil(3) as f32, Satir::Maskotlar(_) => 6.0 + 122.0 * olanlar().len().div_ceil(4).max(1) as f32, Satir::Isaretler(..) => 72.0, Satir::Anahtar(..) => 58.0, Satir::Dugme(..) => 62.0 } }
/// Bu bilgisayarda karşılığı olmayan ayar hiç görünmez
fn var(k: K) -> bool { match k { K::Pil => crate::pil::oku().is_some(), K::Klavye => crate::klavye::sayi() > 1, _ => true } }
fn kim(s: &Satir) -> K { match s { Satir::Kay(k, ..) | Satir::Sec(k, ..) | Satir::Anahtar(k, ..) | Satir::Dugme(k, ..) | Satir::Kartlar(k) | Satir::Manzaralar(k) | Satir::Haller(k, ..) | Satir::Maskotlar(k) | Satir::Diller(k) | Satir::Isaretler(k, _) => *k } }
/// Dört sütunlu tema kartı: 94x98 resim, altında adı
const KART_Y: f32 = 144.0;
fn kart(i: usize, y: f32) -> D2D_RECT_F { let (x, y) = (SOL + (i % 4) as f32 * 106.0, y + 6.0 + (i / 4) as f32 * KART_Y); dik(x, y, x + 94.0, y + 98.0) }
/// İki sütunlu davranış kartı: 199x102
fn hal_karti(i: usize, y: f32) -> D2D_RECT_F { let x = SOL + 213.0 * i as f32; dik(x, y, x + 199.0, y + 102.0) }
/// Dört sütunlu maskot kartı, tema kartlarıyla aynı hizada: 94x88
fn maskot_karti(i: usize, y: f32) -> D2D_RECT_F { let (x, y) = (SOL + 106.0 * (i % 4) as f32, y + 6.0 + 122.0 * (i / 4) as f32); dik(x, y, x + 94.0, y + 88.0) }
/// Üç sütunlu dil düğmesi: 128x46
fn dil_karti(i: usize, y: f32) -> D2D_RECT_F { let (x, y) = (SOL + 140.0 * (i % 3) as f32, y + 2.0 + 58.0 * (i / 3) as f32); dik(x, y, x + 132.0, y + 50.0) }
/// Listede sıranın ayardaki değeri: ilk sıra Windows'un dili
fn dil_degeri(i: usize) -> i32 { if i == 0 { 0 } else { dil::sirali()[i - 1] as i32 + 1 } }
/// Üç sütunlu duruş kartı: 128x96
fn durus_karti(i: usize, y: f32) -> D2D_RECT_F { let x = SOL + 142.0 * i as f32; dik(x, y, x + 128.0, y + 96.0) }
fn manzara_karti(i: usize, y: f32) -> D2D_RECT_F { hal_karti(i % 2, y + 6.0 + 142.0 * (i / 2) as f32) }
/// Listedeki sırasıyla düz ve manzaralı temalar
fn temalar(manzara: bool) -> impl Iterator<Item = (usize, &'static Tema)> { TEMALAR.iter().enumerate().filter(move |t| t.1.manzara == manzara) }
fn isaret_kutusu(i: usize, y: f32) -> D2D_RECT_F { let x = SAG - 164.0 + 58.0 * i as f32; dik(x, y + 12.0, x + 48.0, y + 60.0) }
fn sayfa_ust(i: usize) -> f32 { UST - 4.0 + 40.0 * i as f32 }

/// Ekran ölçeği değişince pencere yeni ölçekle baştan kurulur.
impl Drop for Ayarlar { fn drop(&mut self) { unsafe { let _ = DestroyWindow(self.h); } } }
impl Ayarlar {
    pub fn yeni(c: &Cizer, s: f32) -> Result<Self> {
        let mut p = Panel::yeni(c, s, 18.0, true, false)?;
        p.ayna = true;
        let h = unsafe {
            let ex = GetWindowLongPtrW(p.h, GWL_EXSTYLE) | (WS_EX_TRANSPARENT | WS_EX_LAYERED).0 as isize;
            SetWindowLongPtrW(p.h, GWL_EXSTYLE, ex);
            SetLayeredWindowAttributes(p.h, COLORREF(0), 255, LWA_ALPHA)?;
            let ins = GetModuleHandleW(None)?;
            RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(olay::panel_proc), hInstance: ins.into(), lpszClassName: w!("PervazAyar"), ..Default::default() });
            // sahibi görüntü penceresi: hep onun üstünde durur, öne gelince onu da getirir
            let h = CreateWindowExW(WS_EX_LAYERED | WS_EX_TOOLWINDOW, w!("PervazAyar"), &windows::core::HSTRING::from(dil::c("Pervaz ayarları")), WS_POPUP, 0, 0, 10, 10, Some(p.h), None, Some(ins.into()), None)?;
            SetLayeredWindowAttributes(h, COLORREF(0), 1, LWA_ALPHA)?;
            h
        };
        Ok(Self { p, h, sayfa: 0, sicak: None, surukle: None, basili: None, tasi: None, yer: None, etkin: true, canli: [0.0; SAY], parlak: [0.0; SAY], yan_y: sayfa_ust(0), kay: (0.0, 0.0), hal: 0, gecis: 1.0, kayar: false, son: Instant::now(), resimler: Default::default(), portre: Default::default() })
    }
    fn manzaralar(&self, c: &Cizer) -> &Vec<Option<ID2D1Bitmap1>> { self.resimler.get_or_init(|| temalar(true).map(|(_, t)| crate::sahne::kart(t.kod).and_then(|r| c.bitmap(&r).ok())).collect()) }
    pub fn surukluyor(&self) -> bool { self.surukle.is_some() }

    pub fn ac(&mut self, c: &Cizer, a: &Ayar, ana: RECT) -> Result<()> {
        let s = self.p.s;
        self.hal = a.hal;
        if !self.p.acik {
            (self.sicak, self.surukle, self.tasi, self.gecis, self.etkin) = (None, None, None, 1.0, true);
            self.yan_y = sayfa_ust(self.sayfa);
            self.basa_al(a);
            for k in SAYFALAR.iter().flat_map(|x| x.2.iter().map(kim)) { (self.canli[k as usize], self.parlak[k as usize]) = (a.al(k) as f32, 0.0); }
            let orta = (ana.left + ana.right) / 2;
            let alt = (ana.top + ana.bottom) / 2 + ((BOY / 2.0 - 46.0) * s) as i32;
            self.p.ac(c, orta, alt, EN, BOY, ana, false)?;
            let (x, y) = self.yer.unwrap_or((orta - (EN * s / 2.0) as i32, alt - (BOY * s).round() as i32));
            self.koy(x, y, ana)?;
            self.ciz(c, a)?;
        }
        unsafe {
            let _ = ShowWindow(self.h, SW_SHOWNOACTIVATE);
            // başka pencerenin arkasında kaldıysa öne gelir, ama sürekli üstte durmaz
            for z in [HWND_TOPMOST, HWND_NOTOPMOST] {
                for h in [self.p.h, self.h] { SetWindowPos(h, Some(z), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE)?; }
            }
            let _ = SetForegroundWindow(self.h);
        }
        Ok(())
    }
    pub fn kapat(&mut self, c: &Cizer) -> Result<()> {
        self.kayar = false;
        unsafe { let _ = ShowWindow(self.h, SW_HIDE); }
        self.p.kapat(c)
    }

    /// Görüntüyü ve tıklama penceresini birlikte taşır, başlık hep ekranda kalır.
    fn koy(&mut self, x: i32, y: i32, ana: RECT) -> Result<()> {
        let (en, boy, p) = ((EN * self.p.s).round() as i32, (BOY * self.p.s).round() as i32, self.p.pay() as i32);
        let x = x.clamp(ana.left - en + 120, ana.right - 120);
        let y = y.clamp(ana.top, ana.bottom - 80);
        self.yer = Some((x, y));
        unsafe {
            let d = BeginDeferWindowPos(2)?;
            let d = DeferWindowPos(d, self.p.h, None, x - p, y - p, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE)?;
            let d = DeferWindowPos(d, self.h, None, x, y, en, boy, SWP_NOZORDER | SWP_NOACTIVATE)?;
            EndDeferWindowPos(d)
        }
    }

    /// Değer ya da seçim değişti: geçişi başlatır.
    pub fn tazele(&mut self) { if self.p.acik && !self.kayar { self.kayar = true; self.son = Instant::now(); } }

    pub fn adim(&mut self, c: &Cizer, a: &Ayar) -> Result<()> {
        let dt = self.son.elapsed().as_secs_f32().clamp(0.004, 0.034);
        self.son = Instant::now();
        self.hal = a.hal;
        let tasan = self.tasan();
        let mut suruyor = false;
        let mut git = |v: &mut f32, h: f32, hiz: f32, esik: f32| {
            let f = h - *v;
            if f.abs() > esik { *v += f * (1.0 - (-dt * hiz).exp()); suruyor = true } else { *v = h }
        };
        for k in SAYFALAR.iter().flat_map(|x| x.2.iter().map(kim)) {
            git(&mut self.canli[k as usize], a.al(k) as f32, 20.0, 0.004);
            let uste = self.surukle == Some(k) || matches!(self.sicak, Some(Hedef::Satir(x)) if x == k);
            git(&mut self.parlak[k as usize], if uste { 1.0 } else { 0.0 }, 22.0, 0.01);
        }
        git(&mut self.yan_y, sayfa_ust(self.sayfa), 24.0, 0.1);
        self.kay.1 = self.kay.1.clamp(0.0, tasan);
        git(&mut self.kay.0, self.kay.1, 20.0, 0.3);
        git(&mut self.gecis, 1.0, 16.0, 0.01);
        self.kayar = suruyor;
        self.ciz(c, a)
    }

    // ---------- yerleşim ----------
    fn satirlar(&self) -> impl Iterator<Item = (&'static Satir, f32)> {
        let mut y = UST - self.kay.0.round();
        let hal = self.hal;
        SAYFALAR[self.sayfa].2.iter().filter(move |s| match kim(s) { K::Bek => hal == 1, K::Kose => hal != 2, k => var(k) }).map(move |s| { y += boyu(s); (s, y - boyu(s)) })
    }
    /// Sayfanın pencereden taşan boyu
    fn tasan(&self) -> f32 { (self.satirlar().map(|x| boyu(x.0)).sum::<f32>() - (BOY - UST - 12.0)).max(0.0) }
    /// Sayfa baştan açılır, dil listesi seçili dili gösterir
    fn basa_al(&mut self, a: &Ayar) {
        self.kay = (0.0, 0.0);
        if let Some((r, _)) = self.alanlar().iter().find(|x| x.1 == Hedef::Secenek(K::Dil, a.dil)) { self.gorunsun(*r); self.kay.0 = self.kay.1; }
    }
    /// Alan görünmüyorsa sayfa ona kayar
    fn gorunsun(&mut self, r: D2D_RECT_F) {
        let (ust, alt) = (UST + 40.0, BOY - 52.0);
        let y = self.kay.0;
        if r.top < ust && r.left > YAN { self.kay.1 = y + r.top - ust; } else if r.bottom > alt && r.left > YAN { self.kay.1 = y + r.bottom - alt; }
        self.kay.1 = self.kay.1.clamp(0.0, self.tasan());
    }
    fn ray() -> (f32, f32) { (SOL + 9.0, SAG - 9.0) }
    fn alanlar(&self) -> Vec<(D2D_RECT_F, Hedef)> {
        let mut l = vec![(dik(EN - 38.0, 10.0, EN - 10.0, 38.0), Hedef::Kapat)];
        for i in 0..SAYFALAR.len() { let y = sayfa_ust(i); l.push((dik(12.0, y, YAN - 12.0, y + 36.0), Hedef::Sayfa(i))); }
        for (s, y) in self.satirlar() {
            match s {
                Satir::Sec(k, _, o) => for i in 0..o.len() { let x = SAG - 88.0 * (o.len() - i) as f32; l.push((dik(x, y + 13.0, x + 88.0, y + 47.0), Hedef::Secenek(*k, i as i32))); },
                Satir::Haller(k, _, l_) => for (i, (v, _)) in l_.iter().enumerate() { let r = durus_karti(i, y + 40.0); l.push((dik(r.left - 4.0, r.top - 4.0, r.right + 4.0, r.bottom + 26.0), Hedef::Secenek(*k, *v))); },
                Satir::Maskotlar(k) => for (i, m) in olanlar().iter().enumerate() { let r = maskot_karti(i, y); l.push((dik(r.left - 4.0, r.top - 4.0, r.right + 4.0, r.bottom + 26.0), Hedef::Secenek(*k, *m as i32))); },
                Satir::Diller(k) => for i in 0..=DILLER.len() { l.push((dil_karti(i, y), Hedef::Secenek(*k, dil_degeri(i)))); },
                Satir::Isaretler(k, _) => for i in 0..3 { let r = isaret_kutusu(i, y); l.push((dik(r.left - 4.0, r.top - 4.0, r.right + 4.0, r.bottom + 4.0), Hedef::Secenek(*k, i as i32))); },
                Satir::Manzaralar(k) => for (n, (i, _)) in temalar(true).enumerate() { let r = manzara_karti(n, y); l.push((dik(r.left - 4.0, r.top - 4.0, r.right + 4.0, r.bottom + 26.0), Hedef::Secenek(*k, i as i32))); },
                Satir::Kartlar(k) => for (i, _) in temalar(false) { let r = kart(i, y); l.push((dik(r.left - 4.0, r.top - 4.0, r.right + 4.0, r.bottom + 26.0), Hedef::Secenek(*k, i as i32))); },
                Satir::Dugme(k, ..) => l.push((dik(SAG - 142.0, y + 13.0, SAG, y + 48.0), Hedef::Satir(*k))),
                Satir::Kay(k, ..) => l.push((dik(SOL, y + 30.0, SAG, y + 62.0), Hedef::Satir(*k))),
                Satir::Anahtar(k, ..) => l.push((dik(SOL - 12.0, y + 1.0, SAG + 12.0, y + boyu(s) - 1.0), Hedef::Satir(*k))),
            }
        }
        l
    }

    fn ciz(&self, c: &Cizer, a: &Ayar) -> Result<()> { self.p.ciz(c, |k| self.resmet(k, c, a)) }
    fn resmet(&self, k: &Kalem, c: &Cizer, a: &Ayar) -> Result<()> {
        let g = self.gecis;
        let sol = |r: D2D1_COLOR_F| D2D1_COLOR_F { a: r.a * g, ..r };
        // yan bölüm pencerenin sol köşelerine uyar
        k.kirp(Some(dik(0.0, 0.0, YAN, BOY)));
        k.kutu(dik(1.0, 1.0, YAN + 40.0, BOY - 1.0), 17.0, tema().ortu, 0.035)?;
        k.kirp(None);
        k.kutu(dik(YAN, 1.0, YAN + 1.0, BOY - 1.0), 0.0, tema().ortu, 0.07)?;
        k.yazi("Pervaz", dik(24.0, 12.0, YAN, 46.0), 15.0, 600, Hiza::Sol, murekkep())?;
        k.kutu(dik(12.0, self.yan_y, YAN - 12.0, self.yan_y + 36.0), 10.0, tema().ortu, 0.10)?;
        for (i, (ad, ikon, _)) in SAYFALAR.iter().enumerate() {
            let y = sayfa_ust(i);
            let (sec, uste) = (i == self.sayfa, self.sicak == Some(Hedef::Sayfa(i)));
            if uste && !sec { k.kutu(dik(12.0, y, YAN - 12.0, y + 36.0), 10.0, tema().ortu, 0.05)?; }
            let r = if sec || uste { murekkep() } else { silik() };
            k.ikon(ikon, dik(22.0, y, 42.0, y + 36.0), 15.0, r)?;
            k.yazi(dil::c(ad), dik(52.0, y, YAN - 13.0, y + 35.0), 14.0, if sec { 600 } else { 400 }, Hiza::Sol, r)?;
        }
        // kapatma tuşu klasör pencerelerindekiyle aynı
        let uste = self.sicak == Some(Hedef::Kapat);
        let siyah = tema().renksiz;
        if siyah { k.kutu(dik(EN - 31.0, 17.0, EN - 17.0, 31.0), 7.0, tema().ortu, if uste { 0.85 } else if self.etkin { 0.38 } else { 0.20 })?; } else if self.etkin || uste { k.kutu(dik(EN - 31.0, 17.0, EN - 17.0, 31.0), 7.0, KIRMIZI, 1.0)?; } else { k.kutu(dik(EN - 31.0, 17.0, EN - 17.0, 31.0), 7.0, tema().ortu, 0.2)?; }
        if uste {
            let (x, y, u) = (EN - 24.0, 24.0, 2.6);
            k.cizgi(x - u, y - u, x + u, y + u, 1.25, if siyah { 0 } else { 0x6a0600 })?;
            k.cizgi(x + u, y - u, x - u, y + u, 1.25, if siyah { 0 } else { 0x6a0600 })?;
        }
        k.yazi(dil::c(SAYFALAR[self.sayfa].0), dik(SOL, 12.0, SAG - 40.0, 46.0), 17.0, 600, Hiza::Sol, sol(murekkep()))?;
        let n = self.satirlar().count();
        let tasan = self.tasan();
        if tasan > 0.0 {
            // uzun sayfada kayan ince çubuk
            let (u, b) = (UST, BOY - 16.0);
            let en = (b - u) * (b - u) / (b - u + tasan);
            let t = u + (b - u - en) * (self.kay.0 / tasan).clamp(0.0, 1.0);
            k.kutu(dik(EN - 13.0, t, EN - 9.0, t + en), 2.0, tema().ortu, 0.20 * g)?;
            k.kirp(Some(dik(YAN + 1.0, UST - 8.0, EN - 1.0, BOY - 1.0)));
        }
        for (i, (s, y)) in self.satirlar().enumerate() {
            let b = boyu(s);
            if i + 1 < n { k.kutu(dik(SOL, y + b - 1.0, SAG, y + b), 0.0, tema().ortu, 0.07 * g)?; }
            let (canli, parlak) = (self.canli[kim(s) as usize], self.parlak[kim(s) as usize]);
            match s {
                Satir::Kay(kk, ad, en, cok, _) => {
                    k.yazi(dil::c(ad), dik(SOL, y + 9.0, SAG - 130.0, y + 31.0), 14.0, 400, Hiza::Sol, sol(murekkep()))?;
                    k.yazi(&metin(*kk, a.al(*kk)), dik(SAG - 130.0, y + 9.0, SAG, y + 31.0), 14.0, 600, Hiza::Sag, sol(murekkep()))?;
                    let (l, r) = Self::ray();
                    let x = l + (r - l) * (canli - *en as f32) / (*cok - *en) as f32;
                    let (o, t) = (y + 46.0, 8.0 + parlak);
                    k.kutu(dik(l - 9.0, o - 3.0, r + 9.0, o + 3.0), 3.0, tema().ortu, 0.13 * g)?;
                    k.kutu(dik(l - 9.0, o - 3.0, x, o + 3.0), 3.0, tema().vurgu, g)?;
                    k.kutu(dik(x - t - 1.0, o - t, x + t + 1.0, o + t + 2.0), t + 1.0, 0, 0.35 * g)?;
                    k.kutu(dik(x - t, o - t, x + t, o + t), t, topuz(), g)?;
                }
                Satir::Sec(kk, ad, sec) => {
                    k.yazi(dil::c(ad), dik(SOL, y + 13.0, SAG - 88.0 * sec.len() as f32 - 8.0, y + 46.0), 14.0, 400, Hiza::Sol, sol(murekkep()))?;
                    let bas = SAG - 88.0 * sec.len() as f32;
                    k.kutu(dik(bas, y + 13.0, SAG, y + 47.0), 11.0, tema().ortu, 0.06 * g)?;
                    let x = bas + 88.0 * canli;
                    k.kutu(dik(x + 3.0, y + 16.0, x + 85.0, y + 44.0), 8.0, tema().ortu, 0.16 * g)?;
                    for (i, t) in sec.iter().enumerate() {
                        let x = bas + 88.0 * i as f32;
                        let bu = a.al(*kk) == i as i32;
                        let r = if bu || self.sicak == Some(Hedef::Secenek(*kk, i as i32)) { murekkep() } else { silik() };
                        k.yazi(dil::c(t), dik(x, y + 13.0, x + 88.0, y + 46.0), 13.5, if bu { 600 } else { 400 }, Hiza::Orta, sol(r))?;
                    }
                }
                Satir::Haller(kk, ad, adlar) => {
                    k.yazi(dil::c(ad), dik(SOL, y + 5.0, SAG, y + 29.0), 14.0, 400, Hiza::Sol, sol(murekkep()))?;
                    let (t, secili) = (tema(), a.al(*kk));
                    for (i, (v, ad)) in adlar.iter().enumerate() {
                        let r = durus_karti(i, y + 40.0);
                        let (x, o, dip) = (r.left, r.top, r.top + 76.0);
                        k.gecisli(r, 12.0, t.fon, g)?;
                        // arkadaki pencere: boydan boya duruşta küçük, öbürlerinde büyütülmüş
                        let (p, yuv) = match v { 2 => (dik(x + 24.0, o + 14.0, r.right - 24.0, o + 62.0), 6.0), _ => (r, 12.0) };
                        if *v == 0 { k.kirp(Some(dik(x, o, r.right, dip))); }
                        k.kutu(p, yuv, t.zemin, g)?;
                        k.kutu(p, yuv, t.ortu, 0.13 * g)?;
                        for (n, en) in [34.0, 62.0, 48.0].into_iter().enumerate() {
                            let z = p.top + [15.0, 11.0][(*v == 2) as usize] + 10.0 * n as f32;
                            k.kutu(dik(p.left + 11.0, z, p.left + 11.0 + en, z + 4.0), 2.0, t.ortu, if n == 0 { 0.30 } else { 0.16 } * g)?;
                        }
                        if *v == 0 { k.kirp(None); }
                        // şerit
                        if *v != 1 {
                            k.kirp(Some(dik(x, dip, r.right, r.bottom)));
                            k.kutu(r, 12.0, t.zemin, g)?;
                            k.kutu(dik(x, dip, r.right, dip + 1.0), 0.0, t.ortu, 0.12 * g)?;
                            k.kirp(None);
                        }
                        let ust = [dip + 1.0, o + 87.0, dip + 1.0][*v as usize];
                        if *v == 1 { k.kirp(Some(dik(x, o, r.right, r.bottom - 1.0))); k.kutu(dik(x + 27.0, ust, r.right - 27.0, ust + 18.0), 7.0, t.zemin, g)?; }
                        for n in 0..5 { let z = x + 33.0 + 13.5 * n as f32; k.kutu(dik(z, ust + 5.5, z + 8.0, ust + 13.5), 2.0, if n == 0 { t.vurgu } else { t.ortu }, if n == 0 { g } else { 0.3 * g })?; }
                        if *v == 1 { k.kirp(None); }
                        let ok = |a: (f32, f32), b: (f32, f32), c: (f32, f32)| -> Result<()> { k.cizgi(a.0, a.1, b.0, b.1, 1.5, t.vurgu)?; k.cizgi(b.0, b.1, c.0, c.1, 1.5, t.vurgu) };
                        match v {
                            // iki yana açılır
                            0 => { let m = ust + 9.5; ok((x + 18.0, m - 4.0), (x + 14.0, m), (x + 18.0, m + 4.0))?; ok((r.right - 18.0, m - 4.0), (r.right - 14.0, m), (r.right - 18.0, m + 4.0))?; }
                            1 => { let (m, u) = (x + 64.0, o + 78.0); k.cizgi(m, u - 13.0, m, u, 1.5, t.vurgu)?; ok((m - 4.0, u - 4.0), (m, u), (m + 4.0, u - 4.0))?; }
                            _ => {}
                        }
                        self.kart_kenari(k, (secili == *v, self.sicak == Some(Hedef::Secenek(*kk, *v))), r, dil::c(ad), g)?;
                    }
                }
                Satir::Maskotlar(kk) => {
                    let t = tema();
                    if self.portre.borrow().0 != t.kod {
                        *self.portre.borrow_mut() = (t.kod, portreler(2.0 * self.p.s, t.kod).into_iter().filter_map(|(m, r, sol, tep)| Some((m, c.bitmap(&r).ok()?, sol, tep))).collect());
                    }
                    // kapalıyken resimler soluk durur
                    let (olc, soluk) = (self.p.s, (1.0 - self.canli[K::Fitil as usize]).clamp(0.0, 1.0));
                    for (i, m) in olanlar().iter().enumerate() {
                        let r = maskot_karti(i, y);
                        k.gecisli(r, 12.0, t.fon, 1.0)?;
                        k.kutu(r, 12.0, t.zemin, 0.55)?;
                        if let Some((_, b, sol, tep)) = self.portre.borrow().1.iter().find(|p| p.0 == *m) {
                            let n = unsafe { b.GetPixelSize() };
                            // ayağı ve orta ekseni tam noktaya oturur
                            let (x, y) = ((((r.left + r.right) / 2.0 * olc).round() - sol) / olc, (((r.bottom - 10.0) * olc).round() - tep) / olc);
                            k.kirp(Some(r));
                            k.resim(b, dik(x, y, x + n.width as f32 / olc, y + n.height as f32 / olc));
                            k.kirp(None);
                        }
                        let ort = 1.0 - g * (1.0 - 0.55 * soluk);
                        if ort > 0.0 { k.kutu(r, 12.0, t.zemin, ort)?; }
                        self.kart_kenari(k, (soluk < 0.5 && a.al(*kk) == *m as i32, self.sicak == Some(Hedef::Secenek(*kk, *m as i32))), r, MASKOTLAR[*m].1, g)?;
                    }
                }
                Satir::Diller(kk) => for i in 0..=DILLER.len() {
                    let (r, v) = (dil_karti(i, y), dil_degeri(i));
                    if r.bottom < UST - 10.0 || r.top > BOY { continue; }
                    let (sec, uste) = (a.al(*kk) == v, self.sicak == Some(Hedef::Secenek(*kk, v)));
                    k.kutu(r, 12.0, tema().ortu, if sec || uste { 0.10 } else { 0.05 } * g)?;
                    if sec { k.cerceve(r, 12.0, 2.0, secim(), g)?; }
                    // her dil kendi adıyla yazılır, yanlış dilde kalan da kendininkini bulur
                    let (ad, alt) = if i == 0 { (dil::c("Windows'unki"), dil::windowsun().ad) } else { let d = &DILLER[v as usize - 1]; (d.ad, d.yer) };
                    let (r1, r2) = if alt.is_empty() { (dik(r.left + 8.0, r.top, r.right - 8.0, r.bottom - 1.0), r) } else { (dik(r.left + 8.0, r.top + 6.0, r.right - 8.0, r.top + 27.0), dik(r.left + 8.0, r.top + 24.0, r.right - 8.0, r.bottom - 5.0)) };
                    k.yazi(ad, r1, 13.5, if sec { 600 } else { 400 }, Hiza::Orta, sol(if sec || uste { murekkep() } else { silik() }))?;
                    if !alt.is_empty() { k.yazi(alt, r2, 11.5, 400, Hiza::Orta, sol(D2D1_COLOR_F { a: 0.8, ..silik() }))?; }
                },
                Satir::Manzaralar(kk) => for (n, (i, t)) in temalar(true).enumerate() {
                    let r = manzara_karti(n, y);
                    match self.manzaralar(c).get(n).and_then(|b| b.as_ref()) { Some(b) => k.resim_yuvar(b, r, 12.0)?, None => k.gecisli(r, 12.0, t.fon, 1.0)? }
                    if g < 1.0 { k.kutu(r, 12.0, tema().zemin, 1.0 - g)?; }
                    self.kart_kenari(k, (a.al(*kk) == i as i32, self.sicak == Some(Hedef::Secenek(*kk, i as i32))), r, dil::c(t.ad), g)?;
                },
                Satir::Kartlar(kk) => for (i, t) in temalar(false) {
                    let r = kart(i, y);
                    let (sec, uste) = (a.al(*kk) == i as i32, self.sicak == Some(Hedef::Secenek(*kk, i as i32)));
                    let (x, o) = (r.left, r.top);
                    k.gecisli(r, 12.0, t.fon, g)?;
                    // küçük bir menü ve çubuk, o temanın kendi renkleriyle
                    k.kutu(dik(x + 14.0, o + 13.0, x + 80.0, o + 60.0), 9.0, t.zemin, g)?;
                    k.kutu(dik(x + 23.0, o + 22.0, x + 49.0, o + 26.0), 2.0, t.yazi, 0.9 * g)?;
                    k.kutu(dik(x + 23.0, o + 32.0, x + 65.0, o + 36.0), 2.0, t.soluk, 0.55 * g)?;
                    k.kutu(dik(x + 23.0, o + 44.0, x + 71.0, o + 49.0), 2.5, t.ortu, 0.16 * g)?;
                    k.kutu(dik(x + 23.0, o + 44.0, x + 54.0, o + 49.0), 2.5, t.vurgu, g)?;
                    k.kutu(dik(x + 9.0, o + 69.0, x + 85.0, o + 88.0), 7.5, t.zemin, g)?;
                    for n in 0..5 { let z = x + 15.0 + 14.0 * n as f32; k.kutu(dik(z, o + 74.5, z + 8.0, o + 82.5), 2.0, if n == 0 { t.vurgu } else { t.ortu }, if n == 0 { g } else { 0.3 * g })?; }
                    self.kart_kenari(k, (sec, uste), r, dil::c(t.ad), g)?;
                },
                Satir::Isaretler(kk, ad) => {
                    k.yazi(dil::c(ad), dik(SOL, y, SAG - 230.0, y + b - 2.0), 14.0, 400, Hiza::Sol, sol(murekkep()))?;
                    for i in 0..3 {
                        let r = isaret_kutusu(i, y);
                        let (sec, uste) = (a.al(*kk) == i as i32, self.sicak == Some(Hedef::Secenek(*kk, i as i32)));
                        k.kutu(r, 13.0, tema().ortu, if uste { 0.10 } else { 0.05 } * g)?;
                        k.isaret(i as i32, dik(r.left + 9.0, r.top + 9.0, r.right - 9.0, r.bottom - 9.0))?;
                        if sec { k.cerceve(dik(r.left - 4.0, r.top - 4.0, r.right + 4.0, r.bottom + 4.0), 17.0, 2.0, secim(), g)?; }
                    }
                }
                Satir::Anahtar(_, ad, not) => {
                    if parlak > 0.0 { k.kutu(dik(SOL - 12.0, y + 3.0, SAG + 12.0, y + b - 4.0), 12.0, tema().ortu, 0.045 * parlak * g)?; }
                    self.ad_not(k, dil::c(ad), dil::c(not), y, b, SAG - 60.0, g)?;
                    let t = dik(SAG - 42.0, y + 17.0, SAG, y + 41.0);
                    k.kutu(t, 12.0, tema().ortu, 0.16 * g * (1.0 - canli))?;
                    k.kutu(t, 12.0, tema().vurgu, canli * g)?;
                    let x = t.left + 3.0 + 18.0 * canli;
                    k.kutu(dik(x, t.top + 3.0, x + 18.0, t.bottom - 3.0), 9.0, if tema().acik { 0xffffff } else { tema().yazi }, g * (1.0 - canli))?;
                    k.kutu(dik(x, t.top + 3.0, x + 18.0, t.bottom - 3.0), 9.0, tema().ust, g * canli)?;
                }
                Satir::Dugme(_, ad, not, d) => {
                    self.ad_not(k, dil::c(ad), dil::c(not), y, b, SAG - 160.0, g)?;
                    let r = dik(SAG - 142.0, y + 13.0, SAG, y + 48.0);
                    k.kutu(r, 11.0, tema().ortu, (0.09 + 0.07 * parlak) * g)?;
                    k.yazi(dil::c(d), dik(r.left, r.top, r.right, r.bottom - 1.0), 13.5, 500, Hiza::Orta, sol(murekkep()))?;
                }
            }
        }
        if tasan > 0.0 { k.kirp(None); }
        Ok(())
    }
    fn kart_kenari(&self, k: &Kalem, (sec, uste): (bool, bool), r: D2D_RECT_F, ad: &str, g: f32) -> Result<()> {
        if sec { k.cerceve(dik(r.left - 4.0, r.top - 4.0, r.right + 4.0, r.bottom + 4.0), 16.0, 2.0, secim(), g)?; }
        else { k.cerceve(r, 12.0, 1.0, tema().ortu, if uste { 0.45 } else { 0.12 } * g)?; }
        let c = if sec || uste { murekkep() } else { silik() };
        k.yazi(ad, dik(r.left - 6.0, r.bottom + 5.0, r.right + 6.0, r.bottom + 27.0), 13.5, if sec { 600 } else { 400 }, Hiza::Orta, D2D1_COLOR_F { a: c.a * g, ..c })
    }
    #[allow(clippy::too_many_arguments)]
    fn ad_not(&self, k: &Kalem, ad: &str, not: &str, y: f32, b: f32, sag: f32, g: f32) -> Result<()> {
        let r = |c: D2D1_COLOR_F| D2D1_COLOR_F { a: c.a * g, ..c };
        if not.is_empty() { return k.yazi(ad, dik(SOL, y, sag, y + b - 2.0), 14.0, 400, Hiza::Sol, r(murekkep())); }
        k.yazi(ad, dik(SOL, y + 9.0, sag, y + 30.0), 14.0, 400, Hiza::Sol, r(murekkep()))?;
        k.yazi(not, dik(SOL, y + 29.0, sag, y + 48.0), 12.5, 400, Hiza::Sol, r(silik()))
    }

    // ---------- fare ve klavye ----------
    fn ray_degeri(&self, k: K, x: f32) -> i32 {
        let (l, r) = Self::ray();
        for (s, _) in self.satirlar() {
            if let Satir::Kay(kk, _, en, cok, ad) = s && *kk == k {
                let v = *en as f32 + ((x - l) / (r - l)).clamp(0.0, 1.0) * (*cok - *en) as f32;
                return (en + ((v - *en as f32) / *ad as f32).round() as i32 * ad).clamp(*en, *cok);
            }
        }
        0
    }
    fn sec(&mut self, a: &Ayar, h: Hedef) -> Sonuc {
        match h {
            Hedef::Kapat => return Sonuc::Kapan,
            Hedef::Sayfa(i) => if i != self.sayfa { self.sayfa = i; self.gecis = 0.0; self.basa_al(a); self.tazele(); },
            Hedef::Secenek(k, i) => return Sonuc::Deger(k, i),
            Hedef::Satir(k) => for (s, _) in self.satirlar() {
                match s { Satir::Anahtar(x, ..) if *x == k => return Sonuc::Deger(k, 1 - a.al(k)), Satir::Dugme(x, ..) if *x == k => return Sonuc::Deger(k, 1), _ => {} }
            },
        }
        Sonuc::Yok
    }
    pub fn isle(&mut self, a: &Ayar, ana: RECT, o: P) -> Result<Sonuc> {
        let s = self.p.s;
        let kars = |m: &Self, x: f32| m.p.karsi(x / s);
        // kayan sayfanın görünmeyen bölümü tıklanmaz
        let bul = |m: &Self, x: f32, y: f32| m.alanlar().iter().find(|h| icinde(&h.0, kars(m, x), y / s) && (h.0.left < YAN || h.1 == Hedef::Kapat || y / s > UST - 8.0)).map(|h| h.1);
        let eski = self.sicak;
        match o {
            P::Fare(x, y) => {
                if let Some((p0, r)) = self.tasi {
                    let mut p = POINT::default();
                    unsafe { let _ = GetCursorPos(&mut p); }
                    self.koy(r.left + p.x - p0.x, r.top + p.y - p0.y, ana)?;
                    return Ok(Sonuc::Yok);
                }
                if let Some(k) = self.surukle { return Ok(Sonuc::Deger(k, self.ray_degeri(k, kars(self, x)))); }
                self.sicak = bul(self, x, y);
            }
            P::Cikti => if self.surukle.is_none() && self.tasi.is_none() { self.sicak = None },
            P::Bas(x, y) => { self.basili = bul(self, x, y); match self.basili {
                Some(Hedef::Satir(k)) if self.satirlar().any(|(s, _)| matches!(s, Satir::Kay(x, ..) if *x == k)) => {
                    self.surukle = Some(k);
                    self.sicak = Some(Hedef::Satir(k));
                    self.tazele();
                    return Ok(Sonuc::Deger(k, self.ray_degeri(k, kars(self, x))));
                }
                // boş yerinden tutulup taşınır
                None if y / s < UST || kars(self, x) < YAN => {
                    let (mut p, mut r) = (POINT::default(), RECT::default());
                    unsafe { let _ = GetCursorPos(&mut p); GetWindowRect(self.h, &mut r)?; }
                    self.tasi = Some((p, r));
                }
                _ => {}
            } },
            P::Birak(x, y) => {
                if self.tasi.take().is_some() { return Ok(Sonuc::Yok); }
                if self.surukle.take().is_some() { self.sicak = bul(self, x, y); self.tazele(); return Ok(Sonuc::Bitti); }
                let b = self.basili.take();
                if let Some(h) = bul(self, x, y).filter(|h| b == Some(*h)) { return Ok(self.sec(a, h)); }
            }
            P::Tus(t) => match VIRTUAL_KEY(t) {
                VK_ESCAPE => return Ok(Sonuc::Kapan),
                VK_RETURN | VK_SPACE => if let Some(h) = self.sicak { return Ok(self.sec(a, h)); },
                k @ (VK_DOWN | VK_UP | VK_TAB) => {
                    let l = self.alanlar();
                    let n = l.len();
                    let geri = k == VK_UP || (k == VK_TAB && unsafe { GetKeyState(VK_SHIFT.0 as i32) } < 0);
                    let i = self.sicak.and_then(|s| l.iter().position(|h| h.1 == s));
                    self.sicak = Some(l[match i { Some(i) if geri => (i + n - 1) % n, Some(i) => (i + 1) % n, None => 1 + self.sayfa }].1);
                    if let Some((r, _)) = l.iter().find(|x| Some(x.1) == self.sicak) { self.gorunsun(*r); }
                }
                k @ (VK_LEFT | VK_RIGHT) => if let Some(Hedef::Satir(kk)) = self.sicak {
                    for (s, _) in self.satirlar() {
                        if let Satir::Kay(x, _, en, cok, ad) = s && *x == kk { return Ok(Sonuc::Deger(kk, (a.al(kk) + if (k == VK_RIGHT) != dil::sagdan() { *ad } else { -ad }).clamp(*en, *cok))); }
                    }
                },
                _ => {}
            },
            P::Teker(n) => if self.tasan() > 0.0 { self.kay.1 = (self.kay.1 - n as f32 / 120.0 * 74.0).clamp(0.0, self.tasan()); self.sicak = None; self.tazele(); },
            // dil listesinde harfe basınca o harfle başlayana gider
            P::Harf(h) if self.satirlar().any(|x| kim(x.0) == K::Dil) => {
                let l = dil::sirali();
                let uyan = |i: &usize| DILLER[*i].ad.to_lowercase().starts_with(&h.to_lowercase().to_string());
                let simdi = match self.sicak { Some(Hedef::Secenek(K::Dil, v)) => l.iter().position(|i| *i as i32 + 1 == v).map_or(0, |i| i + 1), _ => 0 };
                if let Some(i) = l.iter().skip(simdi).chain(l).find(|i| uyan(i)) {
                    self.sicak = Some(Hedef::Secenek(K::Dil, *i as i32 + 1));
                    if let Some((r, _)) = self.alanlar().iter().find(|x| Some(x.1) == self.sicak) { self.gorunsun(*r); }
                }
            }
            P::Kapat => return Ok(Sonuc::Kapan),
            P::Pasif => { self.etkin = false; self.tasi = None; self.surukle = None; self.tazele(); }
            P::Aktif => { self.etkin = true; self.tazele(); }
            _ => {}
        }
        if eski != self.sicak { self.tazele(); }
        Ok(Sonuc::Yok)
    }
}

/// Yeni ayar eklenince: her birinin yeri var, uzun olabilen iki sayfa dışında hiçbiri kaydırma istemiyor.
#[test]
fn sayfalar_sigar() {
    for (ad, _, l) in SAYFALAR {
        assert!(matches!(*ad, "Dil" | "Çubukta") || UST + l.iter().map(boyu).sum::<f32>() <= BOY - 10.0, "{ad} taşıyor");
        assert!(l.iter().all(|s| (kim(s) as usize) < SAY), "{ad}");
    }
    assert!(ORTAK.iter().all(|k| (*k as usize) < SAY));
    assert!(sayfa_ust(SAYFALAR.len()) < BOY);
}

/// Elle: ayar sayfalarını bellekte çizip resmini yazar. PERVAZ_RESIM klasörü gösterir.
#[test]
#[ignore]
fn sayfa_resmi() {
    let k = std::env::var("PERVAZ_RESIM").unwrap();
    let c = Cizer::yeni().unwrap();
    let dil = std::env::var("PERVAZ_DIL").unwrap_or("tr".into());
    dil::sec(DILLER.iter().position(|d| d.kod == dil).unwrap() as i32 + 1);
    for (t, s) in [(1, 1.0f32), (6, 1.0), (1, 1.5)] {
        crate::cizim::tema_sec(t);
        let mut a = Ayarlar::yeni(&c, s).unwrap();
        let ad = std::env::var("PERVAZ_SAYFA").unwrap_or("Davranış".into());
        a.sayfa = SAYFALAR.iter().position(|x| x.0 == ad).unwrap();
        a.yan_y = sayfa_ust(a.sayfa);
        let ayar = Ayar::coz(&format!("dil={dil}"));
        a.basa_al(&ayar);
        for k in SAYFALAR.iter().flat_map(|x| x.2.iter().map(kim)) { a.canli[k as usize] = ayar.al(k) as f32; }
        let (en, boy) = ((EN * s) as u32, (BOY * s) as u32);
        let v = c.bellekte(en, boy, |dc| {
            let kl = Kalem { dc, c: &c, s, ayna: if dil::sagdan() { EN } else { 0.0 } };
            kl.kutu(dik(0.0, 0.0, EN, BOY), 18.0, tema().zemin, 1.0)?;
            a.resmet(&kl, &c, &ayar)
        }).unwrap();
        std::fs::write(format!("{k}/s-{t}-{s}-{en}x{boy}.raw"), v).unwrap();
    }
}
