// Saat, ses ve limit menüleri. Üçü aynı pencereyi kullanır, aynı anda yalnız biri açıktır.
use crate::dil;
use crate::bildirim::{Bildirimler, kumele, ne_zaman};
use crate::cizim::*;
use crate::limit::{Limit, yerel};
use crate::olay::P;
use crate::panel::Panel;
use crate::sistem::{Ag, Cikis, ses_simgesi, zayif};
use crate::tepsi::Tus;
use crate::yuk::{Yoran, Yuk};
use std::collections::HashMap;
#[path = "panoag.rs"]
pub(crate) mod panoag;
pub use panoag::{Aygitlar, Radyo, Surec};
use windows::Win32::Foundation::RECT;
use windows::Win32::Graphics::Direct2D::Common::{D2D_RECT_F, D2D1_COLOR_F};
use windows::Win32::Graphics::Direct2D::ID2D1Bitmap1;
use windows::Win32::System::SystemInformation::GetLocalTime;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::core::Result;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tur { Gun, Ses, Limit, Bildirim, Tepsi, Wifi, Bt }
#[derive(Clone, PartialEq)]
pub enum Hedef { Sessiz, Kaydir, Cikis(String), Ag, SesAyari, Cal, Sonraki, Onceki, Yoran, Olcum(usize), Gorev, Ay(i32), BuAy, Bildirim, Claude, Geri, Temizle, BildirimAyari, BildirimAc(u32), BildirimSil(u32), Kume(String), Tepsi(u32), /** ekranın parlaklık kaydırıcısı */ Parlak(u32), Wifi, Bt, WifiAc(bool), WifiSec(Vec<u8>), WifiKes(windows::core::GUID, Vec<u8>), BtOnay, BtAc(bool), BtSec(String, bool), BtAyari, Konum, Pil }
pub enum Sonuc { Yok, Kapan, Ses(f32), Parlak(u32, f32), Yap(Hedef), Simge(u32, Tus), /* simge sürükleniyor, bırakıldı */ Cek(u32), CekBitti, CekVazgec }

/// Panellerin gösterdiği her şey. Çubuk doldurur, burası yalnız çizer.
#[derive(Default)]
pub struct Veri {
    pub ses: (f32, bool),
    pub cikislar: Vec<Cikis>,
    pub aygit: Aygitlar,
    pub ag: Ag,
    pub limit: Option<Limit>,
    pub limit_claude: Option<Limit>,
    pub sarki: Option<(String, String, bool)>,
    pub bildirimler: Bildirimler,
    /// zil çubukta duruyor, saat menüsünde ikincisi olmaz
    pub zil: bool,
    pub kapak: Option<ID2D1Bitmap1>,
    pub yuk: Yuk,
    pub simgeler: HashMap<String, Option<ID2D1Bitmap1>>,
    pub claude: Option<ID2D1Bitmap1>,
    pub codex: Option<ID2D1Bitmap1>,
    /// tepsideki simgeler: numarası, adı, resmi
    pub tepsi: Vec<(u32, String, Option<ID2D1Bitmap1>)>,
}

enum Parca { Kutu(D2D_RECT_F, f32, u32, f32), Yazi(String, D2D_RECT_F, f32, i32, Hiza, D2D1_COLOR_F), Ikon(&'static str, D2D_RECT_F, f32, D2D1_COLOR_F), Resim(ID2D1Bitmap1, D2D_RECT_F), ResimTek(ID2D1Bitmap1, D2D_RECT_F), Kapak(ID2D1Bitmap1, D2D_RECT_F), Metin(String, D2D_RECT_F), Kirp(Option<D2D_RECT_F>) }
type Hedefler = Vec<(D2D_RECT_F, Hedef)>;

const P0: f32 = 18.0;
const SES_EN: f32 = 352.0;
/// Simge tepsisinin hücresi ve kenar payı
const HUCRE: f32 = 42.0;
const TP: f32 = 13.0;

/// 0 pazar olmak üzere haftanın günü
fn gun(y: i32, a: i32, g: i32) -> i32 {
    let (y, a) = if a < 3 { (y - 1, a + 12) } else { (y, a) };
    (g + 13 * (a + 1) / 5 + y + y / 4 - y / 100 + y / 400 + 6) % 7
}
fn ay_boyu(y: i32, a: i32) -> i32 { match a { 2 => if y % 4 == 0 && (y % 100 != 0 || y % 400 == 0) { 29 } else { 28 }, 4 | 6 | 9 | 11 => 30, _ => 31 } }

fn boyut(b: f64) -> String { if b >= 1073741824.0 { format!("{} GB", dil::sayi(b / 1073741824.0, 1)) } else { format!("{} MB", (b / 1048576.0).round()) } }

pub struct Pano { pub p: Panel, pub tur: Tur, liste: Vec<Parca>, hedefler: Hedefler, satirlar: Vec<(Hedef, usize)>, sicak: Option<Hedef>, /* üstüne basılan */ basili: Option<Hedef>, /* tutulan kaydırıcı */ surukle: Option<Hedef>, /* sayfa ne zaman açıldı, Bluetooth kapatma soruldu mu */ acilis: std::time::Instant, onay: bool, /* basılan tepsi simgesi, basıldığı yer, sürüklenmeye başladı mı */ cek: Option<(u32, f32, f32, bool)>, yer: (i32, i32, RECT), boy: f32, ay: i32, pub yoran: bool, pub olcum: usize, kaydir: f32, kayar: f32, sabit: Option<f32>, acik_kumeler: Vec<String>, kol: usize, son_tik: Option<(u32, std::time::Instant)> }

impl Pano {
    pub fn yeni(c: &Cizer, s: f32) -> Result<Self> {
        let mut p = Panel::yeni(c, s, 24.0, true, true)?;
        p.ayna = true;
        Ok(Self { p, tur: Tur::Gun, liste: vec![], hedefler: vec![], satirlar: vec![], sicak: None, basili: None, surukle: None, acilis: std::time::Instant::now(), onay: false, cek: None, yer: Default::default(), boy: 0.0, ay: 0, yoran: false, olcum: 0, kaydir: 0.0, kayar: 0.0, sabit: None, acik_kumeler: vec![], kol: 5, son_tik: None })
    }
    fn en(&self) -> f32 { match self.tur { Tur::Gun | Tur::Bildirim => 372.0, Tur::Ses | Tur::Wifi | Tur::Bt => SES_EN, Tur::Limit => 340.0, Tur::Tepsi => 2.0 * TP + HUCRE * self.kol as f32 } }
    pub fn acik(&self, t: Tur) -> bool { self.p.acik && self.tur == t }

    pub fn ac(&mut self, c: &Cizer, v: &Veri, tur: Tur, orta: i32, alt: i32, ana: RECT) -> Result<()> {
        self.tur = tur;
        (self.sicak, self.surukle, self.ay, self.yoran) = (None, None, 0, false);
        (self.acilis, self.onay) = (std::time::Instant::now(), false);
        (self.basili, self.cek) = (None, None);
        (self.kaydir, self.acik_kumeler) = (0.0, vec![]);
        self.yer = (orta, alt, ana);
        self.diz(c, v);
        self.boy = self.boy_bul();
        self.p.sigdir(alt - ana.top, self.boy);
        self.p.ac(c, orta, alt, self.en(), self.boy, ana, true)?;
        self.ciz(c)
    }
    pub fn yerles(&mut self, c: &Cizer, alt: i32) -> Result<()> {
        self.yer.1 = alt;
        self.p.sigdir(alt - self.yer.2.top, self.boy);
        self.p.ac(c, self.yer.0, alt, self.en(), self.boy, self.yer.2, false)?;
        self.ciz(c)
    }
    fn boy_bul(&self) -> f32 {
        if let Some(b) = self.sabit { return b; }
        self.liste.iter().map(|p| match p { Parca::Kirp(_) => 0.0, Parca::Metin(_, r) | Parca::Kutu(r, ..) | Parca::Yazi(_, r, ..) | Parca::Ikon(_, r, ..) | Parca::Resim(_, r) | Parca::ResimTek(_, r) | Parca::Kapak(_, r) => r.bottom }).fold(0.0, f32::max) + 14.0
    }

    /// Bilgi değişti: açıksa yeniden dizer, boyu değiştiyse pencereyi de oynatır.
    pub fn tazele(&mut self, c: &Cizer, v: &Veri) -> Result<()> {
        if !self.p.acik { return Ok(()); }
        self.diz(c, v);
        let (b, e) = (self.boy_bul(), (self.en() * self.p.s).round());
        if b != self.boy || self.p.en() != Some(e) { self.boy = b; return self.yerles(c, self.yer.1); }
        self.ciz(c)
    }

    fn ciz(&self, c: &Cizer) -> Result<()> {
        self.p.ciz(c, |k| self.boya(k))
    }
    fn boya(&self, k: &Kalem) -> Result<()> {
        for p in &self.liste {
            match p {
                Parca::Kutu(r, y, h, a) => k.kutu(*r, *y, *h, *a)?,
                Parca::Yazi(t, r, b, w, h, c) => k.yazi(t, *r, *b, *w, *h, *c)?,
                Parca::Ikon(t, r, b, c) => k.ikon(t, *r, *b, *c)?,
                Parca::Resim(b, r) => k.resim(b, *r),
                Parca::ResimTek(b, r) => k.resim_tek(b, *r)?,
                Parca::Metin(t, r) => k.metin(t, *r, 13.0, silik())?,
                Parca::Kirp(r) => k.kirp(*r),
                Parca::Kapak(b, r) => k.resim_yuvar(b, *r, 10.0)?,
            }
        }
        Ok(())
    }

    fn diz(&mut self, c: &Cizer, v: &Veri) {
        self.liste.clear();
        self.hedefler.clear();
        self.satirlar.clear();
        self.sabit = None;
        match self.tur { Tur::Gun => self.gun_diz(c, v), Tur::Ses => self.ses_diz(v), Tur::Limit => self.limit_diz(v), Tur::Tepsi => self.tepsi_diz(v), Tur::Bildirim => self.bildirim_diz(c, v), Tur::Wifi => self.wifi_diz(c, v), Tur::Bt => self.bt_diz(c, v) }
    }
    fn hedef(&mut self, r: D2D_RECT_F, h: Hedef, kose: f32) {
        if self.sicak.as_ref() == Some(&h) { self.liste.push(Parca::Kutu(r, kose, tema().ortu, 0.09)); }
        self.hedefler.push((r, h));
    }
    fn yazi(&mut self, t: impl Into<String>, r: D2D_RECT_F, b: f32, w: i32, h: Hiza, c: D2D1_COLOR_F) { self.liste.push(Parca::Yazi(t.into(), r, b, w, h, c)); }
    fn cizgi(&mut self, y: f32) { let e = self.en(); self.liste.push(Parca::Kutu(dik(P0, y, e - P0, y + 1.0), 0.0, tema().ortu, 0.10)); }
    fn cubuk(&mut self, l: f32, r: f32, y: f32, o: f32, renk: u32) {
        self.liste.push(Parca::Kutu(dik(l, y - 3.0, r, y + 3.0), 3.0, tema().ortu, 0.14));
        if o > 0.0 { self.liste.push(Parca::Kutu(dik(l, y - 3.0, (l + (r - l) * o).max(l + 6.0), y + 3.0), 3.0, renk, 1.0)); }
    }

    // ---------- simge tepsisi ----------
    fn tepsi_diz(&mut self, v: &Veri) {
        self.kol = v.tepsi.len().clamp(4, 5);
        let kare = |i: usize, k: usize| { let (x, y) = (TP + HUCRE * (i % k) as f32, TP + HUCRE * (i / k) as f32); dik(x + 1.0, y + 1.0, x + HUCRE - 1.0, y + HUCRE - 1.0) };
        for (i, (no, _, b)) in v.tepsi.iter().enumerate() {
            let r = kare(i, self.kol);
            self.hedef(r, Hedef::Tepsi(*no), 12.0);
            let Some(b) = b else { self.liste.push(Parca::Ikon("\u{E737}", r, 18.0, silik())); continue };
            // küçük simge gerilip bulanmaz, kendi boyunda durur
            let n = (unsafe { b.GetPixelSize() }.width as f32 / self.p.s).min(20.0);
            let (x, y) = (piksel((r.left + r.right - n) / 2.0, self.p.s), piksel((r.top + r.bottom - n) / 2.0, self.p.s));
            self.liste.push(Parca::Resim(b.clone(), dik(x, y, x + n, y + n)));
        }
        let y = TP + HUCRE * v.tepsi.len().div_ceil(self.kol).max(1) as f32 + 5.0;
        let e = self.en();
        self.liste.push(Parca::Kutu(dik(TP + 5.0, y, e - TP - 5.0, y + 1.0), 0.0, tema().ortu, 0.10));
        let ad = match &self.sicak { Some(Hedef::Tepsi(n)) => v.tepsi.iter().find(|t| t.0 == *n).and_then(|t| t.1.lines().map(str::trim).find(|l| !l.is_empty())), _ => None };
        let r = dik(TP + 7.0, y + 6.0, e - TP - 5.0, y + 28.0);
        match ad {
            Some(a) => self.yazi(a, r, 13.0, 500, Hiza::Sol, murekkep()),
            None => self.yazi(if v.tepsi.is_empty() { dil::c("Hepsi çubukta") } else { dil::c("Arka planda çalışanlar") }, r, 13.0, 400, Hiza::Sol, silik()),
        }
        self.sabit = Some(y + 36.0);
    }
    /// Simgelerin ekrandaki yerleri
    pub fn tepsi_yerleri(&self) -> Vec<(u32, RECT)> {
        self.hedefler.iter().filter_map(|(r, h)| { let Hedef::Tepsi(n) = h else { return None }; Some((*n, self.p.ekranda(*r))) }).collect()
    }

    // ---------- saat ----------
    fn gun_diz(&mut self, c: &Cizer, v: &Veri) {
        let e = self.en();
        let t = unsafe { GetLocalTime() };
        let (yil, ay, bugun) = (t.wYear as i32, t.wMonth as i32, t.wDay as i32);
        let (once, saat, sonra) = dil::saat_parca(t.wHour, t.wMinute);
        // tarih saatin bittiği yerden başlar: 9:07 ile 21:40 aynı yeri tutmaz
        let boy = |t: &str, b: f32| c.bicim(b, 600, windows::Win32::Graphics::DirectWrite::DWRITE_TEXT_ALIGNMENT_LEADING).and_then(|f| c.olc(t, &f)).unwrap_or(0.0);
        let mut x = P0;
        for (t, buyuk) in [(once, false), (saat, true), (sonra, false)] {
            if t.is_empty() { continue; }
            if x > P0 { x += 5.0; }
            let en = boy(&t, if buyuk { 40.0 } else { 13.0 });
            if buyuk { self.yazi(t, dik(x, 14.0, x + en + 4.0, 62.0), 40.0, 600, Hiza::Sol, murekkep()); } else { self.yazi(t, dik(x, 38.0, x + en + 4.0, 58.0), 13.0, 600, Hiza::Sol, silik()); }
            x += en;
        }
        let x = (x + 16.0).max(P0 + 124.0);
        self.yazi(dil::gun_adi(t.wDayOfWeek), dik(x, 19.0, e - 60.0, 39.0), 14.0, 600, Hiza::Sol, murekkep());
        self.yazi(dil::gun_ay(t.wDay, t.wMonth), dik(x, 38.0, e - 60.0, 58.0), 13.0, 400, Hiza::Sol, silik());
        let z = dik(e - P0 - 32.0, 22.0, e - P0 + 4.0, 58.0);
        if !v.zil { self.hedef(z, Hedef::Bildirim, 12.0); self.liste.push(Parca::Ikon("\u{EA8F}", z, 16.0, murekkep())); }
        if !v.zil && !v.bildirimler.hepsi.is_empty() { self.liste.push(Parca::Kutu(dik(z.right - 13.0, z.top + 7.0, z.right - 6.0, z.top + 14.0), 3.5, tema().vurgu, 1.0)); }
        let mut y = 76.0;
        if let Some((ad, kim, calar)) = v.sarki.clone() {
            self.liste.push(Parca::Kutu(dik(P0 - 4.0, y, e - P0 + 4.0, y + 74.0), 16.0, tema().ortu, 0.06));
            let r = dik(P0 + 4.0, y + 8.0, P0 + 62.0, y + 66.0);
            match &v.kapak { Some(b) => self.liste.push(Parca::Kapak(b.clone(), r)), None => { self.liste.push(Parca::Kutu(r, 10.0, tema().ortu, 0.08)); self.liste.push(Parca::Ikon("\u{E8D6}", r, 20.0, silik())); } }
            let o = y + 37.0;
            let sag = e - P0 - 104.0;
            self.yazi(ad, dik(P0 + 74.0, o - 20.0, sag, o), 14.0, 600, Hiza::Sol, murekkep());
            self.yazi(kim, dik(P0 + 74.0, o, sag, o + 19.0), 13.0, 400, Hiza::Sol, silik());
            for (i, (s, h)) in [("\u{E892}", Hedef::Onceki), (if calar { "\u{E769}" } else { "\u{E768}" }, Hedef::Cal), ("\u{E893}", Hedef::Sonraki)].into_iter().enumerate() {
                // önceki ve sonraki her dilde aynı yanda durur
                let x = sag + 4.0 + 33.0 * if dil::sagdan() { 2 - i } else { i } as f32;
                let q = dik(x, o - 17.0, x + 33.0, o + 17.0);
                self.hedef(q, h, 11.0);
                self.liste.push(Parca::Ikon(s, q, if i == 1 { 17.0 } else { 14.0 }, murekkep()));
            }
            y += 84.0;
        }
        // bilgisayarı ne yoruyor
        let q = dik(P0 - 8.0, y, e - P0 + 8.0, y + 38.0);
        self.hedef(q, Hedef::Yoran, 11.0);
        let az = v.yuk.bellek.1 > 0.0 && v.yuk.bellek.0 / v.yuk.bellek.1 > 0.92;
        let baslik = if az { dil::d("Bellekte {0} boş yer kaldı", &[&boyut(v.yuk.bellek.1 - v.yuk.bellek.0)]) } else { dil::c("Bilgisayarı ne yoruyor?").into() };
        self.yazi(baslik, dik(P0, y, e - 60.0, y + 37.0), 14.0, 600, Hiza::Sol, if az { renk(tema().uyari, 1.0) } else { murekkep() });
        self.liste.push(Parca::Ikon(if self.yoran { "\u{E70E}" } else { "\u{E70D}" }, dik(e - P0 - 24.0, y, e - P0, y + 38.0), 11.0, silik()));
        y += 42.0;
        if self.yoran {
            let deger = [format!("{} / {} GB", dil::sayi(v.yuk.bellek.0 / 1073741824.0, 1), (v.yuk.bellek.1 / 1073741824.0).round()), dil::yuzde(v.yuk.islemci.round())];
            let g = (e - 2.0 * P0 - 8.0) / 2.0;
            for (i, (a, d)) in [dil::c("Bellek"), dil::c("İşlemci")].into_iter().zip(deger).enumerate() {
                let l = P0 + (g + 8.0) * i as f32;
                let q = dik(l, y, l + g, y + 50.0);
                self.liste.push(Parca::Kutu(q, 12.0, tema().ortu, if self.olcum == i { 0.13 } else { 0.05 }));
                self.hedef(q, Hedef::Olcum(i), 12.0);
                self.yazi(a, dik(l + 12.0, y + 6.0, l + g, y + 24.0), 12.0, 400, Hiza::Sol, silik());
                self.yazi(d, dik(l + 12.0, y + 23.0, l + g, y + 44.0), 15.0, 600, Hiza::Sol, murekkep());
            }
            y += 58.0;
            let l: Vec<Yoran> = v.yuk.cok[self.olcum].clone();
            for i in 0..3 {
                if let Some(x) = l.get(i) {
                    let q = dik(P0, y + 5.0, P0 + 22.0, y + 27.0);
                    match v.simgeler.get(&x.yol) { Some(Some(b)) => self.liste.push(Parca::Resim(b.clone(), q)), _ => self.liste.push(Parca::Ikon("\u{E7F4}", q, 16.0, silik())) }
                    self.yazi(x.ad.clone(), dik(P0 + 32.0, y, e - P0 - 84.0, y + 31.0), 13.5, 400, Hiza::Sol, murekkep());
                    self.yazi(if self.olcum == 0 { boyut(x.deger) } else { dil::yuzde(dil::sayi(x.deger, 1)) }, dik(e - P0 - 84.0, y, e - P0, y + 31.0), 13.5, 600, Hiza::Sag, murekkep());
                }
                y += 32.0;
            }
            let q = dik(P0 - 8.0, y + 2.0, e - P0 + 8.0, y + 36.0);
            self.hedef(q, Hedef::Gorev, 11.0);
            self.yazi(dil::c("Görev Yöneticisi'ni aç"), dik(P0, y + 2.0, e - 60.0, y + 35.0), 13.5, 400, Hiza::Sol, silik());
            self.liste.push(Parca::Ikon("\u{E8A7}", dik(e - P0 - 24.0, y + 2.0, e - P0, y + 36.0), 12.0, silik()));
            y += 42.0;
        }
        // ölçek büyükken şarkı ve kaynaklar birlikte açıksa takvime yer kalmaz, panel ekranın üstünden taşmasın
        if self.yoran && y + 274.0 > (self.yer.1 - self.yer.2.top) as f32 / self.p.s - 8.0 { return; }
        self.cizgi(y + 2.0);
        y += 12.0;
        // takvim, Windows'ta seçili günden başlar
        let ilk = dil::hafta_basi();
        let k = yil * 12 + ay - 1 + self.ay;
        let (gy, ga) = (k.div_euclid(12), k.rem_euclid(12) + 1);
        let q = dik(P0 - 8.0, y, P0 + 150.0, y + 30.0);
        if self.ay != 0 { self.hedef(q, Hedef::BuAy, 9.0); }
        self.yazi(dil::ay_yil(ga as u16, gy), dik(P0, y, P0 + 200.0, y + 29.0), 14.0, 600, Hiza::Sol, murekkep());
        for (i, s) in ["\u{E70E}", "\u{E70D}"].into_iter().enumerate() {
            let q = dik(e - P0 - 60.0 + 32.0 * i as f32, y, e - P0 - 30.0 + 32.0 * i as f32, y + 30.0);
            self.hedef(q, Hedef::Ay(if i == 0 { -1 } else { 1 }), 9.0);
            self.liste.push(Parca::Ikon(s, q, 11.0, murekkep()));
        }
        y += 36.0;
        let g = (e - 2.0 * P0 + 12.0) / 7.0;
        let kare = |s: i32, y: f32| { let o = P0 - 6.0 + g * (s as f32 + 0.5); dik(o - 15.0, y, o + 15.0, y + 30.0) };
        for i in 0..7 { self.yazi(&dil::en_kisa_gun((i + ilk) as usize), kare(i, y - 4.0), 12.0, 400, Hiza::Orta, silik()); }
        y += 26.0;
        let bas = (gun(gy, ga, 1) + 7 - ilk) % 7;
        // satır sayısı sabit: ay değişince pencere zıplamasın. Kalan yerlere komşu ayların günleri soluk yazılır
        let once = ay_boyu(if ga == 1 { gy - 1 } else { gy }, if ga == 1 { 12 } else { ga - 1 });
        for i in 0..42 {
            let n = i - bas + 1;
            let son = ay_boyu(gy, ga);
            let (g, disari) = if n < 1 { (once + n, true) } else if n > son { (n - son, true) } else { (n, false) };
            let q = kare(i % 7, y + (i / 7) as f32 * 31.0);
            let bu = self.ay == 0 && n == bugun;
            if bu { self.liste.push(Parca::Kutu(q, 15.0, tema().vurgu, 1.0)); }
            let c = if bu { renk(tema().ust, 1.0) } else if disari { renk(tema().yazi, 0.34) } else { murekkep() };
            self.yazi(g.to_string(), dik(q.left, q.top, q.right, q.bottom - 1.0), 13.5, if bu { 700 } else { 400 }, Hiza::Orta, c);
        }
        // boş bir parça, son satırın yerini tutar
        self.liste.push(Parca::Kutu(dik(P0, y + 185.0, P0 + 1.0, y + 186.0), 0.0, 0, 0.0));
    }

    // ---------- ses ve ağ ----------
    fn kaydirici(&self) -> (f32, f32) { (P0 + 50.0, self.en() - P0 - 52.0) }
    fn ses_diz(&mut self, v: &Veri) {
        let e = self.en();
        let (s, sessiz) = v.ses;
        let q = dik(P0 - 6.0, 16.0, P0 + 32.0, 54.0);
        self.liste.push(Parca::Kutu(q, 12.0, tema().ortu, if sessiz { 0.16 } else { 0.06 }));
        self.hedef(q, Hedef::Sessiz, 12.0);
        self.liste.push(Parca::Ikon(ses_simgesi(s, sessiz), q, 17.0, murekkep()));
        self.surgu(35.0, s, Hedef::Kaydir, sessiz);
        let mut y = 66.0;
        for c in &v.cikislar {
            let q = dik(P0 - 8.0, y, e - P0 + 8.0, y + 46.0);
            if c.secili { self.liste.push(Parca::Kutu(q, 12.0, tema().ortu, 0.08)); }
            self.hedef(q, Hedef::Cikis(c.kimlik.clone()), 12.0);
            let tek = c.aygit.is_empty();
            self.yazi(&c.ad, dik(P0 + 4.0, y + 5.0, e - P0 - 28.0, if tek { y + 40.0 } else { y + 24.0 }), 13.5, 600, Hiza::Sol, murekkep());
            if !tek { self.yazi(&c.aygit, dik(P0 + 4.0, y + 23.0, e - P0 - 28.0, y + 41.0), 12.0, 400, Hiza::Sol, silik()); }
            if c.secili { self.liste.push(Parca::Ikon("\u{E73E}", dik(e - P0 - 26.0, y, e - P0, y + 46.0), 14.0, renk(tema().vurgu, 1.0))); }
            y += 49.0;
        }
        if v.cikislar.is_empty() { self.yazi(dil::c("Ses çıkışı bulunamadı"), dik(P0, y, e - P0, y + 34.0), 13.5, 400, Hiza::Sol, silik()); y += 38.0; }
        y = self.aygit_diz(v, y + 5.0);
        y = self.baglanti(y, "\u{E713}", dil::c("Ses ayarları"), String::new(), Hedef::SesAyari, e - 40.0);
        self.liste.push(Parca::Kutu(dik(P0, y - 7.0, P0 + 1.0, y - 6.0), 0.0, 0, 0.0));
    }

    // ---------- bildirimler ----------
    fn bildirim_diz(&mut self, c: &Cizer, v: &Veri) {
        const EN_BOY: f32 = 560.0;
        let e = self.en();
        let b = &v.bildirimler;
        let g = dik(P0 - 8.0, 12.0, P0 + 24.0, 44.0);
        if !v.zil { self.hedef(g, Hedef::Geri, 10.0); self.liste.push(Parca::Ikon("\u{E72B}", g, 13.0, murekkep())); }
        self.yazi(dil::c("Bildirimler"), dik(if v.zil { P0 + 2.0 } else { P0 + 32.0 }, 12.0, 220.0, 43.0), 15.0, 600, Hiza::Sol, murekkep());
        let bos = |s: &mut Self, t: &str| {
            s.liste.push(Parca::Ikon("\u{EA8F}", dik(P0, 66.0, e - P0, 96.0), 22.0, silik()));
            s.yazi(t, dik(P0, 102.0, e - P0, 124.0), 13.5, 400, Hiza::Orta, silik());
        };
        if b.kapali || b.hepsi.is_empty() {
            bos(self, if b.kapali { dil::c("Windows bildirimleri okumaya izin vermiyor") } else { dil::c("Bildirim yok") });
            let y = 140.0;
            self.cizgi(y);
            self.ayar_satiri(y + 7.0, if b.kapali { dil::c("Bildirim erişimini aç") } else { dil::c("Bildirim ayarları") }, Hedef::BildirimAyari);
            return;
        }
        let q = dik(e - P0 - 58.0, 14.0, e - P0 + 8.0, 42.0);
        self.hedef(q, Hedef::Temizle, 10.0);
        self.yazi(dil::c("Temizle"), dik(q.left, q.top, q.right, q.bottom - 1.0), 13.0, 400, Hiza::Orta, murekkep());

        let simdi = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64);
        let (ust, sol, sag) = (52.0, P0 + 6.0, e - P0 - 6.0);
        let bicim = c.bicim(13.0, 400, windows::Win32::Graphics::DirectWrite::DWRITE_TEXT_ALIGNMENT_LEADING).ok();
        // önce ölçülür: kaç satır, kaç piksel
        let kumeler: Vec<_> = kumele(&b.hepsi).into_iter().map(|k| {
            let hepsi = k.len() <= 3 || self.acik_kumeler.contains(&k[0].kimlik);
            let n = if hepsi { k.len() } else { 2 };
            let boylar: Vec<f32> = k[..n].iter().map(|b| if b.metin.is_empty() { 30.0 } else if bicim.as_ref().and_then(|f| c.olc(&b.metin, f).ok()).unwrap_or(0.0) > sag - sol - 30.0 { 67.0 } else { 49.0 }).collect();
            let boy = 34.0 + boylar.iter().sum::<f32>() + if hepsi { 4.0 } else { 34.0 };
            (k, boylar, boy, hepsi)
        }).collect();
        let toplam: f32 = kumeler.iter().map(|k| k.2 + 8.0).sum::<f32>() - 8.0;
        let alt = ust + toplam.min(EN_BOY - ust);
        self.kayar = (toplam - (alt - ust)).max(0.0);
        self.kaydir = self.kaydir.clamp(0.0, self.kayar);
        let hedefle = |s: &mut Self, r: D2D_RECT_F, h: Hedef, boya: bool| {
            if boya && s.sicak.as_ref() == Some(&h) { s.liste.push(Parca::Kutu(r, 11.0, tema().ortu, 0.09)); }
            let r = dik(r.left, r.top.max(ust), r.right, r.bottom.min(alt));
            if r.bottom - r.top > 6.0 { s.hedefler.push((r, h)); }
        };
        self.liste.push(Parca::Kirp(Some(dik(0.0, ust, e, alt))));
        let mut y = ust - self.kaydir;
        for (k, boylar, boy, hepsi) in &kumeler {
            if y + boy < ust || y > alt { y += boy + 8.0; continue; }
            self.liste.push(Parca::Kutu(dik(P0 - 6.0, y, e - P0 + 6.0, y + boy), 15.0, tema().ortu, 0.055));
            let r = dik(sol, y + 9.0, sol + 18.0, y + 27.0);
            match v.simgeler.get(&k[0].kimlik) { Some(Some(b)) => self.liste.push(Parca::Resim(b.clone(), r)), _ => self.liste.push(Parca::Ikon("\u{EA8F}", r, 13.0, silik())) }
            self.yazi(&k[0].ad, dik(sol + 27.0, y + 7.0, sag - 60.0, y + 28.0), 12.5, 600, Hiza::Sol, silik());
            let mut yy = y + 34.0;
            for (b, bb) in k.iter().zip(boylar) {
                let q = dik(P0 - 2.0, yy - 2.0, e - P0 + 2.0, yy + bb - 4.0);
                let (ac, sil) = (Hedef::BildirimAc(b.no), Hedef::BildirimSil(b.no));
                let uste = self.sicak.as_ref() == Some(&ac) || self.sicak.as_ref() == Some(&sil);
                if uste { self.liste.push(Parca::Kutu(q, 11.0, tema().ortu, 0.07)); }
                self.yazi(&b.baslik, dik(sol, yy + 2.0, sag - 44.0, yy + 22.0), 13.5, 600, Hiza::Sol, murekkep());
                if !b.metin.is_empty() { self.liste.push(Parca::Metin(b.metin.clone(), dik(sol, yy + 22.0, sag - 30.0, yy + bb - 7.0))); }
                let x = dik(sag - 21.0, yy + 1.0, sag + 3.0, yy + 25.0);
                hedefle(self, x, sil, uste);
                if uste { self.liste.push(Parca::Ikon("\u{E8BB}", x, 9.0, murekkep())); } else { self.yazi(ne_zaman(simdi - b.zaman), dik(sag - 50.0, yy + 2.0, sag, yy + 22.0), 12.0, 400, Hiza::Sag, silik()); }
                hedefle(self, q, ac, false);
                yy += bb;
            }
            if !hepsi {
                let q = dik(P0 - 2.0, yy - 1.0, e - P0 + 2.0, yy + 29.0);
                hedefle(self, q, Hedef::Kume(k[0].kimlik.clone()), true);
                self.yazi(dil::d("{0} bildirim daha", &[&(k.len() - 2)]), dik(sol, q.top, sag - 30.0, q.bottom - 1.0), 13.0, 400, Hiza::Sol, silik());
                self.liste.push(Parca::Ikon("\u{E70D}", dik(sag - 21.0, q.top, sag + 3.0, q.bottom), 10.0, silik()));
            }
            y += boy + 8.0;
        }
        self.liste.push(Parca::Kirp(None));
        if self.kayar > 0.0 {
            let (h, t) = (alt - ust, toplam);
            let y = ust + self.kaydir / t * h;
            self.liste.push(Parca::Kutu(dik(e - 8.0, y, e - 5.0, y + h * h / t), 1.5, tema().ortu, 0.28));
        }
        self.cizgi(alt + 12.0);
        self.ayar_satiri(alt + 19.0, dil::c("Bildirim ayarları"), Hedef::BildirimAyari);
        self.sabit = Some(alt + 19.0 + 40.0 + 7.0);
    }
    fn ayar_satiri(&mut self, y: f32, t: &str, h: Hedef) {
        let e = self.en();
        self.hedef(dik(P0 - 8.0, y, e - P0 + 8.0, y + 40.0), h, 12.0);
        self.yazi(t, dik(P0, y, e - 60.0, y + 39.0), 13.5, 400, Hiza::Sol, murekkep());
        self.liste.push(Parca::Ikon("\u{E8A7}", dik(e - P0 - 24.0, y, e - P0, y + 40.0), 12.0, silik()));
        self.sabit = Some(y + 47.0);
    }

    // ---------- limit ----------
    fn limit_diz(&mut self, v: &Veri) {
        let e = self.en();
        let simdi = std::time::SystemTime::now();
        let unix = simdi.duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64);
        let mut y = 14.0;
        for (i, (ad, resim, limit)) in [("Claude", &v.claude, &v.limit_claude), ("Codex", &v.codex, &v.limit)].into_iter().enumerate() {
            let Some(l) = limit else { continue };
            if y > 14.0 { self.cizgi(y); y += 13.0; }
            // Claude başlığı kullanım sayfasını açar
            if i == 0 { self.hedef(dik(P0 - 8.0, y - 4.0, e - P0 + 8.0, y + 33.0), Hedef::Claude, 12.0); }
            if let Some(b) = resim { let q = dik(P0, y + 3.0, P0 + 24.0, y + 27.0); self.liste.push(if tema().renksiz { Parca::ResimTek(b.clone(), q) } else { Parca::Resim(b.clone(), q) }); }
            self.yazi(ad, dik(P0 + 34.0, y, 200.0, y + 29.0), 15.0, 600, Hiza::Sol, murekkep());
            let d = simdi.duration_since(l.okundu).map_or(0, |d| d.as_secs() / 60);
            let z = match d { 0 => dil::c("şimdi").into(), 1..60 => dil::d("{0} dk önce", &[&d]), 60..1440 => dil::d("{0} saat önce", &[&(d / 60)]), _ => dil::d("{0} gün önce", &[&(d / 1440)]) };
            self.yazi(z, dik(180.0, y, e - P0, y + 29.0), 12.0, 400, Hiza::Sag, silik());
            y += 38.0;
            for (n, p) in l.pencereler.iter().enumerate() {
                let ad = match p.dakika { 10080 => dil::c("Haftalık").into(), m if m % 1440 == 0 => dil::d("{0} günlük", &[&(m / 1440)]), m => dil::d("{0} saatlik", &[&(m / 60)]) };
                self.yazi(if p.ek.is_empty() { ad } else { format!("{ad}, {}", p.ek) }, dik(P0, y, 200.0, y + 20.0), 13.5, 400, Hiza::Sol, murekkep());
                self.yazi(dil::d("%{0} kaldı", &[&p.kalan]), dik(160.0, y, e - P0, y + 20.0), 13.5, 600, Hiza::Sag, murekkep());
                self.cubuk(P0, e - P0, y + 31.0, p.kalan as f32 / 100.0, if p.kalan <= 20 { tema().uyari } else { tema().vurgu });
                // aynı anda yenilenenlerin tarihi bir kez yazılır
                if p.yenilenme > unix && l.pencereler.get(n + 1).is_none_or(|q| q.yenilenme != p.yenilenme) {
                    let t = yerel(p.yenilenme);
                    self.yazi(dil::d("{0}, {1} yenilenir", &[&dil::uzun_tarih(&t), &dil::saat(t.wHour, t.wMinute)]), dik(P0, y + 40.0, e - P0, y + 59.0), 12.0, 400, Hiza::Sol, silik());
                    y += 68.0;
                } else { y += 46.0; }
            }
        }
        self.liste.push(Parca::Kutu(dik(P0, y - 8.0, P0 + 1.0, y - 7.0), 0.0, 0, 0.0));
    }

    // ---------- fare ve klavye ----------
    fn ses_yeri(&self, x: f32) -> f32 { let (l, r) = self.kaydirici(); ((x - l) / (r - l)).clamp(0.0, 1.0) }
    /// Tutulan kaydırıcının farenin altındaki değeri
    fn cek_surgu(&self, x: f32) -> Sonuc { match self.surukle { Some(Hedef::Parlak(n)) => Sonuc::Parlak(n, self.ses_yeri(x)), _ => Sonuc::Ses(self.ses_yeri(x)) } }
    /// Kaydırıcının üstünde teker ya da ok
    fn adimla(&self, v: &Veri, d: f32) -> Sonuc {
        let ekran = if let Some(Hedef::Parlak(n)) = self.sicak { v.aygit.ekranlar.iter().find(|e| e.no == n) } else { None };
        match ekran { Some(e) => Sonuc::Parlak(e.no, (e.yuzde as f32 / 100.0 + d * 2.5).clamp(0.0, 1.0)), None => Sonuc::Ses((v.ses.0 + d).clamp(0.0, 1.0)) }
    }
    fn ilerle(&mut self, geri: bool) {
        if self.satirlar.is_empty() {
            self.sicak = adim(self.hedefler.iter().map(|h| &h.1), self.sicak.as_ref(), geri).cloned();
            return
        }
        // Başlık, kaydırılan bütün satırlar ve en alttaki ayarlar.
        let l = self.hedefler.iter().take(2).map(|h| &h.1).chain(self.satirlar.iter().map(|s| &s.0)).chain(self.hedefler.last().map(|h| &h.1));
        self.sicak = adim(l, self.sicak.as_ref(), geri).cloned();
        if let Some((_, i)) = self.satirlar.iter().find(|s| Some(&s.0) == self.sicak.as_ref()) { self.kaydir = gorunur(self.kaydir, *i); }
    }
    fn bul(&self, x: f32, y: f32) -> Option<Hedef> { self.hedefler.iter().find(|h| icinde(&h.0, x, y)).map(|h| h.1.clone()) }

    pub fn isle(&mut self, c: &Cizer, v: &Veri, o: P) -> Result<Sonuc> {
        // kapanan panel ne sürükler ne tıklar
        if !self.p.acik { (self.basili, self.cek, self.surukle) = (None, None, None); return Ok(Sonuc::Yok); }
        let eski = self.sicak.clone();
        match o {
            P::Fare(x, y) => {
                let (x, y) = self.p.nokta(x, y);
                if self.surukle.is_some() { return Ok(self.cek_surgu(x)); }
                if let Some((n, bx, by, basladi)) = &mut self.cek {
                    *basladi |= (x - *bx).hypot(y - *by) > 6.0;
                    if *basladi { return Ok(Sonuc::Cek(*n)); }
                }
                self.sicak = self.bul(x, y);
            }
            P::Cikti => if self.surukle.is_none() { self.sicak = None },
            P::Bas(x, y) => {
                let (x, y) = self.p.nokta(x, y);
                if x < 0.0 || y < 0.0 || x > self.en() || y > self.boy { return Ok(Sonuc::Kapan); }
                self.basili = self.bul(x, y);
                self.cek = if let Some(Hedef::Tepsi(n)) = self.basili { Some((n, x, y, false)) } else { None };
                if matches!(self.basili, Some(Hedef::Kaydir | Hedef::Parlak(_))) { self.surukle = self.basili.clone(); return Ok(self.cek_surgu(x)); }
            }
            P::Birak(x, y) => {
                let (x, y) = self.p.nokta(x, y);
                if self.surukle.take().is_some() { self.tazele(c, v)?; return Ok(Sonuc::Yok); }
                if self.cek.take().is_some_and(|k| k.3) { return Ok(Sonuc::CekBitti); }
                let b = self.basili.take();
                if let Some(h) = self.bul(x, y).filter(|h| b.as_ref() == Some(h)) { return self.sec(c, v, h); }
            }
            P::Vazgec => {
                self.basili = None;
                if self.surukle.take().is_some() { self.tazele(c, v)?; }
                // yarım kalan sürükleme simgeyi çubuğa sabitlemez
                if self.cek.take().is_some_and(|k| k.3) { return Ok(Sonuc::CekVazgec); }
            }
            P::Sag(x, y) | P::Orta(x, y) => {
                let q = self.p.nokta(x, y);
                if let Some(Hedef::Tepsi(n)) = self.bul(q.0, q.1) { return Ok(Sonuc::Simge(n, if matches!(o, P::Sag(..)) { Tus::Sag } else { Tus::Orta })); }
            }
            P::Teker(d) => match self.tur {
                Tur::Ses => return Ok(self.adimla(v, if d > 0 { 0.02 } else { -0.02 })),
                Tur::Gun => { self.ay += if d > 0 { -1 } else { 1 }; self.tazele(c, v)?; }
                Tur::Bildirim | Tur::Wifi | Tur::Bt => { self.sicak = None; self.kaydir = (self.kaydir + if d > 0 { -72.0 } else { 72.0 }).clamp(0.0, self.kayar); self.tazele(c, v)?; }
                _ => {}
            },
            P::Tus(t) => match VIRTUAL_KEY(t) {
                VK_ESCAPE => return Ok(Sonuc::Kapan),
                VK_RETURN | VK_SPACE => if let Some(h) = self.sicak.clone().filter(|h| self.hedefler.iter().any(|x| x.1 == *h) && !matches!(h, Hedef::Kaydir | Hedef::Parlak(_))) { return self.sec(c, v, h); },
                k @ (VK_LEFT | VK_RIGHT) if self.tur == Tur::Ses => return Ok(self.adimla(v, yatay(k, dil::sagdan()) as f32 * 0.02)),
                VK_APPS => if let Some(Hedef::Tepsi(n)) = self.sicak { return Ok(Sonuc::Simge(n, Tus::Sag)); },
                k @ (VK_DOWN | VK_UP | VK_LEFT | VK_RIGHT) if self.tur == Tur::Tepsi => {
                    let (n, k_) = (self.hedefler.len() as i32, self.kol as i32);
                    let i = self.sicak.as_ref().and_then(|s| self.hedefler.iter().position(|h| h.1 == *s)).map(|i| i as i32);
                    let y = match (i, k) { (None, _) => 0, (Some(i), VK_LEFT | VK_RIGHT) => i + yatay(k, dil::sagdan()), (Some(i), VK_UP) => i - k_, (Some(i), _) => i + k_ };
                    if (0..n).contains(&y) { self.sicak = Some(self.hedefler[y as usize].1.clone()); }
                }
                k @ (VK_DOWN | VK_UP | VK_TAB) => self.ilerle(k == VK_UP),
                _ => {}
            },
            P::Pasif | P::Kapat => return Ok(Sonuc::Kapan),
            _ => {}
        }
        if eski != self.sicak { self.tazele(c, v)?; }
        Ok(Sonuc::Yok)
    }
    /// Yalnız görünüşü değiştirenler burada biter, gerisini çubuk yapar.
    fn sec(&mut self, c: &Cizer, v: &Veri, h: Hedef) -> Result<Sonuc> {
        match h {
            Hedef::Ay(n) => self.ay += n,
            Hedef::BuAy => self.ay = 0,
            Hedef::Olcum(i) => self.olcum = i,
            Hedef::Kume(k) => self.acik_kumeler.push(k),
            Hedef::Kaydir | Hedef::Parlak(_) => return Ok(Sonuc::Yok),
            Hedef::BtAc(_) | Hedef::BtOnay => if let Some(ac) = self.bt_sec(v, h) { return Ok(Sonuc::Yap(Hedef::BtAc(ac))); }
            Hedef::Tepsi(n) => {
                let cift = self.son_tik.take().is_some_and(|(k, t)| k == n && t.elapsed().as_millis() < unsafe { GetDoubleClickTime() } as u128);
                if !cift { self.son_tik = Some((n, std::time::Instant::now())); }
                return Ok(Sonuc::Simge(n, if cift { Tus::Cift } else { Tus::Sol }));
            }
            Hedef::Yoran => { self.yoran ^= true; self.tazele(c, v)?; return Ok(Sonuc::Yap(h)); }
            h => return Ok(Sonuc::Yap(h)),
        }
        self.tazele(c, v)?;
        Ok(Sonuc::Yok)
    }
}

fn yatay(k: VIRTUAL_KEY, sagdan: bool) -> i32 { if (k == VK_RIGHT) != sagdan { 1 } else { -1 } }
fn piksel(x: f32, s: f32) -> f32 { (x * s).round() / s }

fn adim<'a>(l: impl Iterator<Item = &'a Hedef> + Clone, simdi: Option<&Hedef>, geri: bool) -> Option<&'a Hedef> {
    let n = l.clone().count();
    if n == 0 { return None }
    let i = l.clone().position(|h| Some(h) == simdi);
    l.into_iter().nth(if geri { (i.unwrap_or(0) + n - 1) % n } else { i.map_or(0, |i| (i + 1) % n) })
}

fn gorunur(kaydir: f32, i: usize) -> f32 {
    let y = i as f32 * panoag::SATIR;
    kaydir.clamp(y + panoag::SATIR - panoag::LISTE, y)
}

#[test]
fn inceleme_klavye_listesi() {
    let l: Vec<_> = (0..9).map(|i| Hedef::WifiSec(vec![i])).collect();
    assert!(adim(l.iter(), Some(&l[6]), false) == Some(&l[7]));
    assert!(adim(l.iter(), Some(&l[0]), true) == Some(&l[8]));
    assert_eq!(gorunur(0.0, 7), 44.0);
    assert_eq!(gorunur(72.0, 1), 44.0);
}

#[test]
fn inceleme_sagdan_sola() {
    for sag in [false, true] {
        assert_eq!(yatay(VK_RIGHT, sag), if sag { -1 } else { 1 });
        assert_eq!(yatay(VK_LEFT, sag), -yatay(VK_RIGHT, sag));
    }
}

#[test]
fn inceleme_tepsi_pikseli() {
    for s in [1.0, 1.25, 1.5, 2.0] {
        let x = piksel(34.0 - 8.0 / s, s);
        assert!((x * s - (34.0 * s - 8.0).round()).abs() < 0.0001);
    }
}

#[test]
fn takvim() {
    assert_eq!(gun(2026, 12, 25), 5);
    assert_eq!(gun(2027, 1, 1), 5);
    assert_eq!(gun(2024, 2, 29), 4);
    assert_eq!((ay_boyu(2024, 2), ay_boyu(2100, 2), ay_boyu(2026, 12), ay_boyu(2026, 11)), (29, 28, 31, 30));
    let t = yerel(1798552468);
    assert_eq!((t.wYear, t.wMonth, t.wDay), (2026, 12, 29));
}

/// Elle: ses panelini ve bağlantı sayfalarını uydurma aygıtlarla bellekte çizer. PERVAZ_RESIM klasörü, PERVAZ_DIL dili gösterir.
#[test]
#[ignore]
fn pano_resmi() {
    use crate::{bluetooth as b, kablosuz as w};
    let k = std::env::var("PERVAZ_RESIM").unwrap();
    if let Ok(d) = std::env::var("PERVAZ_DIL") { dil::sec(dil::DILLER.iter().position(|x| x.kod == d).unwrap() as i32 + 1); }
    let c = Cizer::yeni().unwrap();
    let ag = |ad: &str, cizgi, kilitli, bagli, kayitli| w::Ag { kart: windows::core::GUID::zeroed(), ssid: ad.as_bytes().to_vec(), ad: ad.into(), cizgi, kilitli, bagli, kayitli };
    let cihaz = |ad: &str, tur, bagli, pil, ses| b::Aygit { kimlik: ad.into(), ad: ad.into(), tur, bagli, pil, ses };
    let cikis = |ad: &str, aygit: &str, secili| Cikis { kimlik: ad.into(), ad: ad.into(), aygit: aygit.into(), secili };
    let mut v = Veri { ses: (0.62, false), cikislar: vec![cikis("Hoparlör", "Realtek Audio", true), cikis("Kulaklık", "Kulaklık 2", false)], ..Default::default() };
    v.ag = Ag { simge: "\u{E701}", tur: "Wi-Fi", ad: "Ev".into(), bagli: true };
    v.aygit.ekranlar = vec![crate::parlaklik::Ekran { no: 1, ad: "Dell U2723QE".into(), yuzde: 74, ic: false, surum: 0, son: 74, hata: false }, crate::parlaklik::Ekran { no: 2, ad: "LG 24MP".into(), yuzde: 40, ic: false, surum: 0, son: 40, hata: false }];
    v.aygit.pil = Some(crate::pil::Pil { yuzde: 82, sarjda: false, takili: false, kalan_dk: Some(134) });
    v.aygit.wifi.hal = w::Hal::Acik(vec![ag("Ev", 4, true, true, true), ag("Ev 5G", 3, true, false, true), ag("Kafe Misafir", 3, false, false, false), ag("Komşu", 2, true, false, false), ag("TP-Link 4B2C", 1, true, false, false), ag("Ofis", 1, true, false, true), ag("Yazıcı Direct", 1, true, false, false), ag("Zeytin", 1, true, false, false)]);
    v.aygit.wifi.surec = Some(Surec::yeni(b"Ev 5G".to_vec(), true));
    v.aygit.bt.hal = b::Hal::Acik(vec![cihaz("AirPods", b::Tur::Kulaklik, true, Some(80), true), cihaz("MX Master 3S", b::Tur::Fare, true, Some(55), false), cihaz("JBL Flip 6", b::Tur::Hoparlor, false, None, true), cihaz("Xbox Kolu", b::Tur::Kol, false, None, false)]);
    for (t, tur, onay, tema_) in [("ses", Tur::Ses, false, 1), ("wifi", Tur::Wifi, false, 1), ("bt", Tur::Bt, false, 1), ("bt-onay", Tur::Bt, true, 1), ("ses-acik", Tur::Ses, false, 0), ("bt-acik", Tur::Bt, false, 7)] {
        crate::cizim::tema_sec(tema_);
        let mut p = Pano::yeni(&c, 1.0).unwrap();
        (p.tur, p.onay) = (tur, onay);
        p.sicak = match t { "wifi" => Some(Hedef::WifiKes(windows::core::GUID::zeroed(), b"Ev".to_vec())), "bt" => Some(Hedef::BtSec("JBL Flip 6".into(), true)), _ => None };
        p.diz(&c, &v);
        let (en, boy) = (p.en(), p.boy_bul());
        for s in [1.0f32, 2.0] {
            let r = c.bellekte((en * s) as u32, (boy * s) as u32, |dc| {
                let k = Kalem { dc, c: &c, s, ayna: if dil::sagdan() { en } else { 0.0 } };
                k.kutu(dik(0.0, 0.0, en, boy), 0.0, tema().zemin, 1.0)?;
                p.boya(&k)
            }).unwrap();
            std::fs::write(format!("{k}/p-{t}-{s}-{}x{}.raw", (en * s) as u32, (boy * s) as u32), r).unwrap();
        }
    }
}
