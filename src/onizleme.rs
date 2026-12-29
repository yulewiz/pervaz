// Simgenin üstünde durunca açılan canlı pencere önizlemesi.
use crate::cizim::*;
use crate::olay::P;
use crate::panel::Panel;
use crate::pencereler as pen;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Direct2D::Common::D2D_RECT_F;
use windows::Win32::Graphics::Direct2D::ID2D1Bitmap1;
use windows::Win32::Graphics::Dwm::*;
use windows::Win32::UI::WindowsAndMessaging::IsIconic;
use windows::core::Result;

const KEN: f32 = 212.0;
const KBOY: f32 = 158.0;
const PAY: f32 = 8.0;

struct Kart { h: isize, ad: String, canli: isize }
pub enum Sonuc { Yok, Ac(isize), Kapat(isize) }
impl Drop for Onizle { fn drop(&mut self) { self.birak(); } }
pub struct Onizle { pub p: Panel, /* uygulamanın kimliği: çubuktaki sırası o arada değişebilir */ pub kim: String, kartlar: Vec<Kart>, simge: Option<ID2D1Bitmap1>, sicak: Option<(usize, bool)>, /* basılan pencere, çarpısına mı */ basili: Option<(isize, bool)>, /* açılırken belirme sürüyor */ pub akar: bool }

fn kutu(i: usize) -> D2D_RECT_F { let x = PAY + i as f32 * (KEN + 4.0); dik(x, PAY, x + KEN, PAY + KBOY) }
fn resim(q: &D2D_RECT_F) -> D2D_RECT_F { dik(q.left + 6.0, q.top + 36.0, q.right - 6.0, q.bottom - 6.0) }
fn carpi(q: &D2D_RECT_F) -> D2D_RECT_F { dik(q.right - 33.0, q.top + 5.0, q.right - 6.0, q.top + 32.0) }

impl Onizle {
    pub fn yeni(c: &Cizer, s: f32) -> Result<Self> { Ok(Self { p: Panel::yeni(c, s, 20.0, false, false)?, kim: String::new(), kartlar: vec![], simge: None, sicak: None, basili: None, akar: false }) }

    pub fn ac(&mut self, c: &Cizer, kim: &str, pencereler: &[isize], simge: Option<ID2D1Bitmap1>, orta: i32, alt: i32, ana: RECT) -> Result<()> {
        self.birak();
        let s = self.p.s;
        let sigan = (((ana.right - ana.left) as f32 / s - 40.0) / (KEN + 4.0)).max(1.0) as usize;
        self.kim = kim.into();
        self.simge = simge;
        self.sicak = None;
        let yeni = !self.p.acik;
        self.kartlar = pencereler.iter().take(sigan).map(|h| Kart { h: *h, ad: pen::baslik(*h), canli: 0 }).collect();
        let n = self.kartlar.len() as f32;
        self.p.ac(c, orta, alt, 2.0 * PAY + n * KEN + (n - 1.0) * 4.0, 2.0 * PAY + KBOY, ana, false)?;
        for (i, k) in self.kartlar.iter_mut().enumerate() {
            unsafe {
                // küçültülmüş pencerenin canlı görüntüsü yoktur, yerine simge çizilir
                if IsIconic(pen::hw(k.h)).as_bool() { continue; }
                let Ok(t) = DwmRegisterThumbnail(self.p.h, pen::hw(k.h)) else { continue };
                let b = DwmQueryThumbnailSourceSize(t).unwrap_or_default();
                let r = resim(&kutu(i));
                let (en, boy) = (r.right - r.left, r.bottom - r.top);
                let o = (en / b.cx.max(1) as f32).min(boy / b.cy.max(1) as f32);
                let (w, h) = (b.cx as f32 * o, b.cy as f32 * o);
                let (x, y) = (r.left + (en - w) / 2.0, r.top + (boy - h) / 2.0);
                let hedef = RECT { left: (x * s).round() as i32, top: (y * s).round() as i32, right: ((x + w) * s).round() as i32, bottom: ((y + h) * s).round() as i32 };
                let a = DWM_THUMBNAIL_PROPERTIES { dwFlags: DWM_TNP_RECTDESTINATION | DWM_TNP_VISIBLE | DWM_TNP_OPACITY, rcDestination: hedef, opacity: if yeni { 0 } else { 255 }, fVisible: true.into(), ..Default::default() };
                if DwmUpdateThumbnailProperties(t, &a).is_ok() { k.canli = t; } else { let _ = DwmUnregisterThumbnail(t); }
            }
        }
        self.akar = yeni;
        self.ciz(c)
    }
    /// Görüntüler panelden önce çıplak görünmesin, onunla birlikte belirsin.
    pub fn adim(&mut self) {
        let k = (self.p.acilali() / 0.21).min(1.0);
        let a = DWM_THUMBNAIL_PROPERTIES { dwFlags: DWM_TNP_OPACITY, opacity: ((1.0 - (1.0 - k).powi(4)) * 255.0) as u8, ..Default::default() };
        for t in self.kartlar.iter().filter(|t| t.canli != 0) { unsafe { let _ = DwmUpdateThumbnailProperties(t.canli, &a); } }
        self.akar = k < 1.0;
    }
    fn birak(&mut self) { for k in self.kartlar.drain(..) { if k.canli != 0 { unsafe { let _ = DwmUnregisterThumbnail(k.canli); } } } }
    pub fn kapat(&mut self, c: &Cizer) -> Result<()> { self.birak(); self.p.kapat(c) }

    fn ciz(&self, c: &Cizer) -> Result<()> {
        self.p.ciz(c, |k| {
            for (i, x) in self.kartlar.iter().enumerate() {
                let q = kutu(i);
                let (sicak, ust) = match self.sicak { Some((a, b)) if a == i => (true, b), _ => (false, false) };
                if sicak { k.kutu(q, 14.0, tema().ortu, 0.09)?; }
                k.yazi(&x.ad, dik(q.left + 11.0, q.top + 4.0, q.right - if sicak { 38.0 } else { 11.0 }, q.top + 32.0), 13.0, 500, Hiza::Sol, murekkep())?;
                if sicak {
                    let r = carpi(&q);
                    if ust { k.kutu(r, 9.0, if tema().renksiz { tema().yazi } else { 0xd9443f }, 1.0)?; }
                    k.ikon("\u{E8BB}", r, 10.0, if ust && tema().renksiz { renk(tema().ust, 1.0) } else if ust { murekkep() } else { silik() })?;
                }
                let r = resim(&q);
                k.kutu(r, 9.0, tema().ortu, 0.05)?;
                if x.canli == 0 && let Some(b) = &self.simge {
                    let (ox, oy) = ((r.left + r.right) / 2.0, (r.top + r.bottom) / 2.0);
                    k.resim(b, dik(ox - 22.0, oy - 22.0, ox + 22.0, oy + 22.0));
                }
            }
            Ok(())
        })
    }

    pub fn isle(&mut self, c: &Cizer, o: P) -> Result<Sonuc> {
        let bul = |m: &Self, x: f32, y: f32| { let (x, y) = m.p.nokta(x, y); (0..m.kartlar.len()).find(|i| icinde(&kutu(*i), x, y)).map(|i| (i, icinde(&carpi(&kutu(i)), x, y))) };
        let eski = self.sicak;
        match o {
            P::Fare(x, y) => self.sicak = bul(self, x, y),
            P::Cikti => self.sicak = None,
            P::Bas(x, y) => self.basili = bul(self, x, y).map(|(i, x)| (self.kartlar[i].h, x)),
            // kartlar o arada kayabilir: yalnız basılan pencerenin üstünde bırakılırsa
            P::Birak(x, y) => {
                let b = self.basili.take();
                if let Some((h, x)) = bul(self, x, y).map(|(i, x)| (self.kartlar[i].h, x)).filter(|k| b == Some(*k)) { return Ok(if x { Sonuc::Kapat(h) } else { Sonuc::Ac(h) }); }
            }
            P::Orta(x, y) => if let Some((i, _)) = bul(self, x, y) { return Ok(Sonuc::Kapat(self.kartlar[i].h)); },
            _ => {}
        }
        if eski != self.sicak { self.ciz(c)?; }
        Ok(Sonuc::Yok)
    }
}
