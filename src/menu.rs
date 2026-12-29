// Sağ tık menüsü. Boyut ayarı da burada durur.
use crate::dil;
use crate::ayar::{EN_BUYUK, EN_KUCUK};
use crate::cizim::*;
use crate::olay::P;
use crate::panel::Panel;
use windows::Win32::Foundation::RECT;
use windows::Win32::Graphics::Direct2D::Common::D2D_RECT_F;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::core::Result;

#[derive(Clone, Copy, PartialEq)]
pub enum Komut { Pencere(isize), Ac, Yonetici, Sabitle, Kapat, Sonlandir, Ayarlar, Gorev, Cik, Klavye(isize) }
pub enum Satir { Is(&'static str, String, Komut), Boyut(i32), Cizgi }
pub enum Sonuc { Yok, Kapan, Sec(Komut), Boyut(i32), BoyutBitti, /* ok tuşuyla */ BoyutTus(i32) }

const EN: f32 = 262.0;
const PAY: f32 = 7.0;

pub struct Menu { pub p: Panel, /** en uzun satır kadar geniş */ en: f32, satirlar: Vec<Satir>, sicak: Option<usize>, /* farenin bastığı satır: iş yalnız orada bırakılırsa yapılır */ basili: Option<usize>, surukle: bool, yer: (i32, RECT) }

impl Menu {
    pub fn yeni(c: &Cizer, s: f32) -> Result<Self> {
        let mut p = Panel::yeni(c, s, 17.0, true, true)?;
        p.ayna = true;
        Ok(Self { p, en: EN, satirlar: vec![], sicak: None, basili: None, surukle: false, yer: Default::default() })
    }
    fn kutular(&self) -> Vec<D2D_RECT_F> {
        let mut y = PAY;
        self.satirlar.iter().map(|r| {
            let b = match r { Satir::Is(..) => 35.0, Satir::Boyut(_) => 62.0, Satir::Cizgi => 11.0 };
            y += b;
            dik(PAY, y - b, self.en - PAY, y)
        }).collect()
    }
    pub fn ac(&mut self, c: &Cizer, satirlar: Vec<Satir>, orta: i32, alt: i32, ana: RECT) -> Result<()> {
        self.en = satirlar.iter().map(|r| match r { Satir::Is(_, ad, _) => c.en(ad, 13.5, 400) + 65.0, Satir::Boyut(_) => c.en(dil::c("Çubuk boyutu"), 13.5, 400) + 121.0, Satir::Cizgi => 0.0 }).fold(EN, f32::max).min(360.0);
        self.satirlar = satirlar;
        (self.sicak, self.basili, self.surukle) = (None, None, false);
        self.yer = (orta, ana);
        self.yerles(c, alt, true)
    }
    pub fn yerles(&mut self, c: &Cizer, alt: i32, odak: bool) -> Result<()> {
        let boy = self.kutular().last().map_or(0.0, |k| k.bottom) + PAY;
        self.p.sigdir(alt - self.yer.1.top, boy);
        self.p.ac(c, self.yer.0, alt, self.en, boy, self.yer.1, odak)?;
        self.ciz(c)
    }
    fn ciz(&self, c: &Cizer) -> Result<()> {
        self.p.ciz(c, |k| {
            for (i, (r, q)) in self.satirlar.iter().zip(self.kutular()).enumerate() {
                let sicak = self.sicak == Some(i);
                if sicak && !matches!(r, Satir::Cizgi | Satir::Boyut(_)) { k.kutu(q, 10.0, tema().ortu, 0.10)?; }
                let ikon = dik(q.left + 9.0, q.top, q.left + 29.0, q.bottom);
                match r {
                    Satir::Is(i, ad, _) => {
                        k.ikon(i, ikon, 15.0, silik())?;
                        k.yazi(ad, dik(q.left + 39.0, q.top, q.right - 10.0, q.bottom - 1.0), 13.5, 400, Hiza::Sol, murekkep())?;
                    }
                    Satir::Boyut(b) => {
                        k.ikon("\u{E740}", dik(ikon.left, q.top, ikon.right, q.top + 34.0), 14.0, silik())?;
                        k.yazi(dil::c("Çubuk boyutu"), dik(q.left + 39.0, q.top, q.right - 60.0, q.top + 33.0), 13.5, 400, Hiza::Sol, murekkep())?;
                        k.yazi(&dil::yuzde(b), dik(q.right - 70.0, q.top, q.right - 10.0, q.top + 33.0), 13.5, 600, Hiza::Sag, murekkep())?;
                        let (y, l, r) = (q.top + 45.0, q.left + 14.0, q.right - 14.0);
                        let x = l + (r - l) * (*b - EN_KUCUK) as f32 / (EN_BUYUK - EN_KUCUK) as f32;
                        k.kutu(dik(l - 4.0, y - 3.0, r + 4.0, y + 3.0), 3.0, tema().ortu, 0.14)?;
                        k.kutu(dik(l - 4.0, y - 3.0, x, y + 3.0), 3.0, tema().vurgu, 1.0)?;
                        let t = if sicak || self.surukle { 9.0 } else { 8.0 };
                        k.kutu(dik(x - t, y - t, x + t, y + t), t, topuz(), 1.0)?;
                    }
                    Satir::Cizgi => k.kutu(dik(q.left + 9.0, q.top + 5.0, q.right - 9.0, q.top + 6.0), 0.0, tema().ortu, 0.10)?,
                }
            }
            Ok(())
        })
    }
    /// Boyut değişince kaydırıcıyı da oynatır.
    pub fn boyut_yaz(&mut self, c: &Cizer, b: i32) -> Result<()> {
        for r in &mut self.satirlar { if let Satir::Boyut(x) = r { *x = b; } }
        if self.p.acik { self.ciz(c)?; }
        Ok(())
    }
    fn kaydir(&self, x: f32) -> i32 {
        let (l, r) = (PAY + 14.0, self.en - PAY - 14.0);
        let v = EN_KUCUK as f32 + ((x - l) / (r - l)).clamp(0.0, 1.0) * (EN_BUYUK - EN_KUCUK) as f32;
        (v / 5.0).round() as i32 * 5
    }
    /// Boyut kaydırılırken menü kapandıysa doğru döner: son boyut yine de yazılsın
    pub fn yarida(&mut self) -> bool { std::mem::take(&mut self.surukle) }
    fn komut(&self, i: usize) -> Sonuc {
        match self.satirlar.get(i) { Some(Satir::Is(_, _, k)) => Sonuc::Sec(*k), _ => Sonuc::Yok }
    }
    pub fn isle(&mut self, c: &Cizer, o: P) -> Result<Sonuc> {
        let bul = |m: &Self, x: f32, y: f32| m.kutular().iter().position(|q| icinde(q, x, y)).filter(|i| !matches!(m.satirlar[*i], Satir::Cizgi));
        // kapanırken bırakılan düğme altta kalan satırı çalıştırmasın
        if !self.p.acik { return Ok(Sonuc::Yok); }
        let eski = self.sicak;
        let mut s = Sonuc::Yok;
        match o {
            P::Fare(x, y) => {
                let (x, y) = self.p.nokta(x, y);
                if self.surukle { return Ok(Sonuc::Boyut(self.kaydir(x))); }
                self.sicak = bul(self, x, y);
            }
            P::Cikti => if !self.surukle { self.sicak = None },
            P::Bas(x, y) => {
                let (x, y) = self.p.nokta(x, y);
                let i = bul(self, x, y);
                self.basili = i;
                if let Some(Satir::Boyut(_)) = i.and_then(|i| self.satirlar.get(i)) { self.surukle = true; return Ok(Sonuc::Boyut(self.kaydir(x))); }
                if x < 0.0 || y < 0.0 || x > self.en || y > self.kutular().last().map_or(0.0, |k| k.bottom) + PAY { return Ok(Sonuc::Kapan); }
            }
            P::Birak(x, y) => {
                if self.surukle { self.surukle = false; self.ciz(c)?; return Ok(Sonuc::BoyutBitti); }
                let (x, y) = self.p.nokta(x, y);
                let b = self.basili.take();
                if let Some(i) = bul(self, x, y).filter(|i| b == Some(*i)) { s = self.komut(i); }
            }
            P::Tus(t) => match VIRTUAL_KEY(t) {
                VK_ESCAPE => return Ok(Sonuc::Kapan),
                VK_RETURN | VK_SPACE => if let Some(i) = self.sicak { s = self.komut(i) },
                k @ (VK_DOWN | VK_UP) => {
                    let n = self.satirlar.len();
                    let mut i = self.sicak.unwrap_or(if k == VK_DOWN { n - 1 } else { 0 });
                    loop {
                        i = if k == VK_DOWN { (i + 1) % n } else { (i + n - 1) % n };
                        if !matches!(self.satirlar[i], Satir::Cizgi) { break; }
                    }
                    self.sicak = Some(i);
                }
                k @ (VK_LEFT | VK_RIGHT) => if let Some(Satir::Boyut(b)) = self.sicak.and_then(|i| self.satirlar.get(i)) {
                    return Ok(Sonuc::BoyutTus((b + if k == VK_RIGHT { 5 } else { -5 }).clamp(EN_KUCUK, EN_BUYUK)));
                },
                _ => {}
            },
            P::Pasif | P::Kapat => return Ok(Sonuc::Kapan),
            _ => {}
        }
        if eski != self.sicak { self.ciz(c)?; }
        Ok(s)
    }
}
