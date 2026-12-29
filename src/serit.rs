// Alt+Tab'da seçili tarayıcının sekmeleri: panelin altında açılan şerit. Aşağı okla ya da fareyle girilir,
// Alt bırakılınca pencere o sekmesiyle gelir.
use crate::dil;
use crate::cizim::*;
use crate::olay::P;
use crate::panel::Panel;
use crate::sekme::{self, karis, zemin};
use crate::tarayici::Tab;
use windows::Win32::Foundation::RECT;
use windows::core::Result;

const KOSE: f32 = 20.0;
const KENAR: f32 = 10.0;
const EN: f32 = 224.0;
const BOY: f32 = 38.0;
const ARA: f32 = 4.0;
/// Panelle arası
const BOSLUK: f32 = 10.0;

/// Sütun ve satır sayısı: 5 sekme 4+1 değil 3+2 dizilir
fn duzen(n: usize, en: f32) -> (usize, usize) {
    let sigan = (((en - 2.0 * KENAR + ARA) / (EN + ARA)).floor() as usize).clamp(2, 6);
    let sat = n.max(1).div_ceil(sigan);
    (n.max(1).div_ceil(sat), sat)
}
#[derive(PartialEq, Debug)]
enum Git { Sekme(usize), /** karta geri döner */ Karta, /** kartlar arasında yürür */ Kartlarda }
/// Şeridin içindeyken bir tuş nereye götürür? `altta`: alttaki satırda da kart var
fn yurut(n: usize, sut: usize, i: usize, tus: usize, altta: bool) -> Git {
    match tus {
        sekme::SAG => Git::Sekme((i + 1) % n),
        sekme::SOL => Git::Sekme((i + n - 1) % n),
        sekme::YUKARI => i.checked_sub(sut).map_or(Git::Karta, Git::Sekme),
        sekme::ASAGI if i / sut < (n - 1) / sut => Git::Sekme((i + sut).min(n - 1)),
        sekme::ASAGI if !altta => Git::Sekme(i),
        _ => Git::Kartlarda,
    }
}

pub struct Serit {
    pub p: Panel,
    pub h: isize,
    tablar: Vec<Tab>,
    pub sec: Option<usize>,
    sut: usize, /** görünen satır */ sat: usize, ilk: usize,
    /// açılınca altında kalan duran fare seçim yapmaz
    fare: Option<(f32, f32)>,
    /// fare şeritte gerçekten gezdi ya da tekeri döndü
    ustunde: bool,
}

impl Serit {
    pub fn yeni(c: &Cizer, s: f32) -> Result<Self> {
        let mut p = Panel::yeni(c, s, KOSE, true, false)?;
        p.sade = true;
        Ok(Self { p, h: 0, tablar: vec![], sec: None, sut: 1, sat: 1, ilk: 0, fare: None, ustunde: false })
    }
    pub fn acik(&self) -> bool { self.p.acik }
    /// Seçim ya da fare kartlarda değil, sekmelerde
    pub fn icinde(&self) -> bool { self.p.acik && (self.sec.is_some() || self.ustunde) }
    /// `ust`: panelin ekrandaki yeri, `orta`: seçili kartın ortası, `taban`: şeridin inebileceği yer
    pub fn ac(&mut self, c: &Cizer, h: isize, tablar: Vec<Tab>, ust: RECT, orta: i32, taban: i32, ana: RECT) -> Result<()> {
        let s = self.p.s;
        if self.acik() && self.h != h { self.p.sakla(); }
        // sekme sayısı değişmediyse seçim kalır
        if !self.acik() || self.tablar.len() != tablar.len() { (self.sec, self.ilk, self.fare) = (None, 0, None); }
        (self.h, self.tablar) = (h, tablar);
        let (sut, toplam) = duzen(self.tablar.len(), (ust.right - ust.left) as f32 / s);
        let yer = (taban - ust.bottom) as f32 / s - BOSLUK - 8.0;
        let boy = |sat: usize| 2.0 * KENAR + sat as f32 * (BOY + ARA) - ARA;
        (self.sut, self.sat) = (sut, (1..=toplam.min(4)).rev().find(|k| boy(*k) <= yer).unwrap_or(1));
        let en = 2.0 * KENAR + sut as f32 * (EN + ARA) - ARA;
        let alt = ust.bottom + ((BOSLUK + boy(self.sat)) * s).round() as i32;
        // kartının altında durur, panelin dışına taşmaz
        let yari = (en * s / 2.0).round() as i32;
        let orta = if ust.right - ust.left > 2 * yari { orta.clamp(ust.left + yari, ust.right - yari) } else { (ust.left + ust.right) / 2 };
        self.p.ac(c, orta, alt, en, boy(self.sat), ana, false)?;
        self.ciz(c)
    }
    pub fn sakla(&mut self) { self.p.sakla(); (self.sec, self.ilk, self.fare, self.ustunde) = (None, 0, None, false); self.tablar.clear(); }

    fn yer(&self, i: usize) -> Option<windows::Win32::Graphics::Direct2D::Common::D2D_RECT_F> {
        let sat = (i / self.sut).checked_sub(self.ilk).filter(|s| *s < self.sat)?;
        let (x, y) = (KENAR + (i % self.sut) as f32 * (EN + ARA), KENAR + sat as f32 * (BOY + ARA));
        Some(dik(x, y, x + EN, y + BOY))
    }
    pub fn ciz(&self, c: &Cizer) -> Result<()> {
        let (s, t) = (self.p.s, tema());
        let ((zu, za), i) = (zemin(), 1.0 / s);
        let (en, boy) = (self.p.en().unwrap_or(0.0) / s, self.p.boy().unwrap_or(0.0) / s);
        self.p.ciz(c, |k| {
            k.gecisli(dik(i, i, en - i, boy - i), KOSE - i, (zu, za), 1.0)?;
            k.cerceve(dik(i, i, en - i, boy - i), KOSE - i, 1.0, t.ortu, if t.acik { 0.05 } else { 0.10 })?;
            for (n, x) in self.tablar.iter().enumerate() {
                let Some(r) = self.yer(n) else { continue };
                let secili = self.sec == Some(n);
                if secili {
                    k.kutu(r, 11.0, karis(zu, t.ortu, if t.acik { 0.11 } else { 0.13 }), 1.0)?;
                    k.cerceve(r, 11.0, 2.0, secim(), 1.0)?;
                }
                // pencerede şimdi açık olan sekmenin önünde nokta durur
                let oy = (r.top + r.bottom) / 2.0;
                if x.acik { k.kutu(dik(r.left + 13.0, oy - 3.0, r.left + 19.0, oy + 3.0), 3.0, secim(), 1.0)?; }
                let ad = if x.ad.is_empty() { dil::c("Adsız sekme") } else { &x.ad };
                k.yazi(ad, dik(r.left + if x.acik { 28.0 } else { 14.0 }, r.top, r.right - 12.0, r.bottom), 13.0, 500, Hiza::Sol, if secili || x.acik { murekkep() } else { silik() })?;
            }
            let toplam = self.tablar.len().div_ceil(self.sut);
            if toplam > self.sat {
                let (ust, uz) = (KENAR + 4.0, boy - 2.0 * KENAR - 8.0);
                let (a, b) = (self.ilk as f32 / toplam as f32, (self.ilk + self.sat) as f32 / toplam as f32);
                k.kutu(dik(en - 6.5, ust, en - 3.5, ust + uz), 1.5, t.ortu, 0.08)?;
                k.kutu(dik(en - 6.5, ust + uz * a, en - 3.5, ust + uz * b), 1.5, t.ortu, 0.38)?;
            }
            Ok(())
        })
    }
    pub fn secim(&mut self, c: &Cizer, sec: Option<usize>) -> Result<()> {
        if sec == self.sec { return Ok(()); }
        self.sec = sec;
        if let Some(i) = sec { let sat = i / self.sut; self.ilk = self.ilk.min(sat).max((sat + 1).saturating_sub(self.sat)); }
        self.ciz(c)
    }
    /// Tuşla girilince pencerede açık olan sekmeden başlanır.
    pub fn gir(&mut self, c: &Cizer) -> Result<()> { self.secim(c, Some(self.tablar.iter().position(|t| t.acik).unwrap_or(0))) }
    /// Tuş şeridin işiyse doğru döner; değilse kartlar yürür.
    pub fn tus(&mut self, c: &Cizer, n: usize, altta: bool) -> Result<bool> {
        if !self.acik() { return Ok(false); }
        (self.fare, self.ustunde) = (None, false);
        let Some(i) = self.sec else {
            if n != sekme::ASAGI { return Ok(false); }
            self.gir(c)?;
            return Ok(true);
        };
        match yurut(self.tablar.len(), self.sut, i, n, altta) {
            Git::Sekme(i) => { self.secim(c, Some(i))?; Ok(true) }
            Git::Karta => { self.secim(c, None)?; Ok(true) }
            Git::Kartlarda => { self.secim(c, None)?; Ok(false) }
        }
    }
    /// Bir sekmeye tıklandıysa doğru döner.
    pub fn isle(&mut self, c: &Cizer, p: P) -> Result<bool> {
        let bul = |m: &Self, x: f32, y: f32| { let (x, y) = m.p.nokta(x, y); (0..m.tablar.len()).find(|i| m.yer(*i).is_some_and(|r| icinde(&r, x, y))) };
        match p {
            P::Fare(x, y) => {
                let (fx, fy) = *self.fare.get_or_insert((x, y));
                if fx.is_finite() && (x - fx).hypot(y - fy) < 6.0 { return Ok(false); }
                (self.fare, self.ustunde) = (Some((f32::NAN, f32::NAN)), true);
                let (px, py) = self.p.nokta(x, y);
                let (en, boy) = (self.p.en().unwrap_or(0.0) / self.p.s, self.p.boy().unwrap_or(0.0) / self.p.s);
                match bul(self, x, y) { Some(i) => self.secim(c, Some(i))?, None if !icinde(&dik(0.0, 0.0, en, boy), px, py) => self.secim(c, None)?, None => {} }
            }
            P::Cikti => { self.ustunde = false; self.secim(c, None)?; }
            P::Birak(x, y) => if let Some(i) = bul(self, x, y) { self.secim(c, Some(i))?; return Ok(true); },
            P::Teker(n) => {
                self.ustunde = true;
                let son = self.tablar.len().div_ceil(self.sut).saturating_sub(self.sat);
                let ilk = if n > 0 { self.ilk.saturating_sub(1) } else { (self.ilk + 1).min(son) };
                if ilk != self.ilk { (self.ilk, self.sec) = (ilk, None); self.ciz(c)?; }
            }
            _ => {}
        }
        Ok(false)
    }
}

#[test]
fn serit_dizilisi() {
    // geniş panelde yan yana, sığmayınca eşit satırlar; dar panelde en az iki sütun
    assert_eq!([2, 5, 6, 7, 14].map(|n| duzen(n, 1200.0)), [(2, 1), (5, 1), (3, 2), (4, 2), (5, 3)]);
    assert_eq!([duzen(5, 930.0), duzen(3, 300.0)], [(3, 2), (2, 2)]);
}
#[test]
fn serit_tuslari() {
    // 3 sütun: 0 1 2 / 3 4
    let y = |i, t, a| yurut(5, 3, i, t, a);
    assert_eq!([y(4, sekme::SAG, false), y(0, sekme::SOL, false)], [Git::Sekme(0), Git::Sekme(4)]);
    // yarım satırda son sekmeye iner; en alttan ancak altta kart varsa çıkılır
    assert_eq!([y(2, sekme::ASAGI, false), y(4, sekme::ASAGI, false), y(4, sekme::ASAGI, true)], [Git::Sekme(4), Git::Sekme(4), Git::Kartlarda]);
    assert_eq!([y(4, sekme::YUKARI, false), y(1, sekme::YUKARI, false), y(1, sekme::ILERI, false)], [Git::Sekme(1), Git::Karta, Git::Kartlarda]);
}
