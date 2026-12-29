// Çubuğun aygıt işleri: pil ve klavye dili çubukta durur, Wi-Fi, Bluetooth ve parlaklık ses panelinde.
use super::*;
use crate::isci::{Bt, Wifi};
use windows::Win32::Graphics::Direct2D::Common::{D2D1_FIGURE_BEGIN_FILLED, D2D1_FIGURE_END_CLOSED};
use crate::pano::{Radyo, Surec};
use crate::{bluetooth, kablosuz, klavye, parlaklik, pil};

/// Klavye dilinin öge numarası
pub(super) const DIL: usize = 1006;

/// Klavyede birden çok dil varsa: liste ve öndeki pencerede geçerli olan
#[derive(Default)]
pub(super) struct Diller { pub l: Vec<klavye::Dil>, pub simdi: isize, pub pencere: isize }
impl Diller {
    fn yenile(&self, sayi: usize, hkl: Option<isize>) -> bool {
        sayi != self.l.len() || hkl.is_some_and(|k| !self.l.iter().any(|d| d.hkl == k))
    }
}

pub(super) fn dil_orta(saat: f32, dil: f32, ses: f32) -> f32 { saat + (dil + ses) / 2.0 }

/// Pil: içinde yüzdesi yazan dolu kutu. Şarjda vurgu rengini alır, yanına şimşek gelir.
pub(super) fn pil_ciz(dc: &ID2D1DeviceContext, b: &IDWriteTextFormat, x: f32, orta: f32, k: f32, p: &pil::Pil) -> Result<()> {
    let r = |v: f32| (v * k).round();
    let (en, boy, x, y) = (r(29.0), r(15.0).max(13.0), x.round(), (orta - r(15.0).max(13.0) / 2.0).round());
    let kose = (4.6 * k).round();
    let dolu = (en * p.yuzde.min(100) as f32 / 100.0).round().max(r(3.0));
    let (c, o) = if p.sarjda { (tema().vurgu, if tema().acik { 0.62 } else { 0.42 }) } else if p.yuzde <= 20 && !p.takili { (tema().uyari, 0.78) } else { (tema().yazi, 0.30) };
    unsafe {
        let kutu = yuvar(dik(x, y, x + en, y + boy), kose);
        let f = dc.CreateSolidColorBrush(&renk(tema().yazi, 0.16), None)?;
        dc.FillRoundedRectangle(&kutu, &f);
        dc.FillRoundedRectangle(&yuvar(dik(x + en + 1.0, orta - r(2.6), x + en + 1.0 + r(2.0).max(2.0), orta + r(2.6)), r(1.0)), &f);
        f.SetColor(&renk(c, o));
        dc.PushAxisAlignedClip(&dik(x, y, x + dolu, y + boy), D2D1_ANTIALIAS_MODE_ALIASED);
        dc.FillRoundedRectangle(&kutu, &f);
        dc.PopAxisAlignedClip();
    }
    let simsek = p.sarjda && p.yuzde < 100;
    yaz(dc, &p.yuzde.min(100).to_string(), b, dik(x, y - 1.0, x + en - if simsek { r(8.0) } else { 0.0 }, y + boy), murekkep())?;
    if !simsek { return Ok(()); }
    unsafe {
        let (g, n) = (dc.GetFactory()?.CreatePathGeometry()?, boy * 0.62);
        let (sx, sy) = (x + en - r(4.0) - n * 0.62, y + (boy - n) / 2.0);
        let p = |a: f32, b: f32| v2(sx + n * a, sy + n * b);
        let s = g.Open()?;
        s.BeginFigure(p(0.42, 0.0), D2D1_FIGURE_BEGIN_FILLED);
        for (a, b) in [(0.0, 0.58), (0.27, 0.58), (0.18, 1.0), (0.62, 0.38), (0.34, 0.38)] { s.AddLine(p(a, b)); }
        s.EndFigure(D2D1_FIGURE_END_CLOSED);
        s.Close()?;
        dc.FillGeometry(&g, &dc.CreateSolidColorBrush(&murekkep(), None)?, None);
    }
    Ok(())
}

impl Cubuk {
    // ---------- pil ----------
    pub(super) fn pil_var(&self) -> Option<&pil::Pil> { self.veri.aygit.pil.as_ref().filter(|_| self.ayar.pil) }
    pub(super) fn pil_oku(&mut self) -> Result<()> {
        let y = pil::oku();
        let eski = std::mem::replace(&mut self.veri.aygit.pil, y);
        let k = |p: &Option<pil::Pil>| p.as_ref().map(|p| (p.yuzde, p.sarjda, p.takili));
        if k(&eski) != k(&self.veri.aygit.pil) { self.sag_ciz()?; self.pano_tazele()?; }
        Ok(())
    }

    // ---------- klavye dili ----------
    pub(super) fn klavye_yazi(&self) -> Option<&str> {
        if !self.ayar.klavye || self.diller.l.len() < 2 { return None; }
        self.diller.l.iter().find(|d| d.hkl == self.diller.simdi).or(self.diller.l.first()).map(|d| d.kisa.as_str())
    }
    pub(super) fn klavye_adi(&self) -> String { self.diller.l.iter().find(|d| d.hkl == self.diller.simdi).map(|d| d.ad.clone()).unwrap_or_default() }
    /// Dil değişti, öne başka pencere geldi ya da saniye doldu. Tek dilde hiçbir şey beklemez.
    pub(super) fn klavye_bak(&mut self) -> Result<()> {
        sayac(T_DIL, 0);
        let eski = self.klavye_yazi().map(str::to_string);
        let once = self.diller.simdi;
        let simdi = klavye::simdiki(pen::hw(self.diller.pencere));
        if self.diller.yenile(klavye::sayi(), simdi) { self.diller.l = klavye::diller(); }
        if let Some(k) = simdi { self.diller.simdi = k; }
        if self.diller.l.len() > 1 && self.ayar.klavye && !self.gizli { sayac(T_DIL, 1000); }
        if self.klavye_yazi() != eski.as_deref() { self.sag_ciz()?; }
        if once != self.diller.simdi && matches!(self.etiket, Some((DIL, _))) {
            self.etiket_yaz(self.klavye_yazi().map(|_| DIL))?;
        }
        Ok(())
    }
    pub(super) fn klavye_sec(&mut self, k: isize) {
        klavye::sec(pen::hw(self.diller.pencere), k);
        sayac(T_DIL, 90);
    }
    /// Sıradaki dile geçer
    pub(super) fn klavye_gec(&mut self, yon: i32) {
        let n = self.diller.l.len() as i32;
        if n < 2 { return; }
        let i = self.diller.l.iter().position(|d| d.hkl == self.diller.simdi).unwrap_or(0) as i32;
        self.klavye_sec(self.diller.l[(i + yon).rem_euclid(n) as usize].hkl);
    }
    /// İki dil varsa tık ötekine geçer, daha çoksa liste açılır
    pub(super) fn klavye_tikla(&mut self, liste: bool) -> Result<()> {
        if self.diller.l.len() == 2 && !liste { self.klavye_gec(1); return Ok(()); }
        let l = self.diller.l.iter().map(|d| Satir::Is(if d.hkl == self.diller.simdi { "\u{E73E}" } else { "" }, d.ad.clone(), Komut::Klavye(d.hkl))).collect();
        if self.menu.is_none() { self.menu = Some(Menu::yeni(&self.c, self.ekran)?); }
        let (orta, alt) = (self.ana.left + dil_orta(self.saat_x, self.dil_x, self.ses_x) as i32, self.panel_alt());
        self.menu.as_mut().unwrap().ac(&self.c, l, orta, alt, self.ana)
    }

    // ---------- Wi-Fi, Bluetooth, parlaklık ----------
    /// Panel açılmadan önce, fare bölümün üstüne gelince sorulur: açılınca hazır olur
    pub(super) fn aygit_sor(&mut self, sn: u64) {
        let a = &mut self.veri.aygit;
        if a.wifi.eski(sn) { self.isci.iste(Is::Wifi(a.wifi.basla(), Wifi::Durum)); }
        if a.bt.eski(sn) { self.isci.iste(Is::Bt(a.bt.basla(), Bt::Oku)); }
        if a.ekran_okundu.is_none_or(|t| t.elapsed().as_secs() >= sn) && a.ekran.iste(false) { self.isci.iste(Is::Ekranlar); }
    }
    pub(super) fn wifi_geldi(&mut self, no: u64, h: kablosuz::Hal, oldu: bool, tarandi: bool) {
        let a = &mut self.veri.aygit;
        if tarandi { a.tarandi = Some(Instant::now()); }
        let w = &mut a.wifi;
        let bagli = |k: &Vec<u8>| if let kablosuz::Hal::Acik(l) = &h { l.iter().find(|a| a.ssid == *k).map(|a| a.bagli) } else { None };
        if !surec_bak(w, no, oldu, bagli) { return }
        let bekle = tarama_kalan(a.tarandi.map(|t| t.elapsed()));
        let acik = !matches!(h, kablosuz::Hal::Kapali | kablosuz::Hal::Yok);
        // tarama sürerken sürücü listeyi kısaltabilir; aynı boydaki yeni liste ise bağlantının son hâlini taşır
        let kisaldi = matches!((&h, &w.hal), (kablosuz::Hal::Acik(y), kablosuz::Hal::Acik(e)) if y.len() < e.len());
        let h = if bekle > 0 && kisaldi { std::mem::take(&mut w.hal) } else { h };
        w.geldi(h, acik);
        if self.pano.as_ref().is_some_and(|p| p.acik(Tur::Wifi)) {
            if self.tarama == 0 && bekle == 0 { self.aygit_adim(Tur::Wifi); }
            else { sayac(T_PANO, if bekle > 0 { bekle } else { 1500 }); }
        }
    }
    pub(super) fn bt_geldi(&mut self, no: u64, h: bluetooth::Hal, oldu: bool) {
        let w = &mut self.veri.aygit.bt;
        let bagli = |k: &String| if let bluetooth::Hal::Acik(l) = &h { l.iter().find(|a| a.kimlik == *k).map(|a| a.bagli) } else { None };
        if !surec_bak(w, no, oldu, bagli) { return }
        let acik = matches!(h, bluetooth::Hal::Acik(_));
        w.geldi(h, acik);
        if self.pano.as_ref().is_some_and(|p| p.acik(Tur::Bt)) {
            let hizli = w.surec.as_ref().is_some_and(|s| !s.olmadi) || w.gecis.is_some();
            sayac(T_PANO, if hizli { 900 } else { 2500 });
        }
    }
    pub(super) fn bt_izin(&mut self, no: u64, ac: bool, izin: bool) {
        let w = &mut self.veri.aygit.bt;
        if w.no != no { return }
        if !izin { w.gecis = None; }
        self.isci.iste(Is::Bt(no, if izin { Bt::Ac(ac) } else { Bt::Oku }));
    }
    pub(super) fn parlaklik_koy(&mut self, no: u32, oran: f32) -> Result<()> {
        let y = (oran * 100.0).round().clamp(0.0, 100.0) as u8;
        let Some(e) = self.veri.aygit.ekranlar.iter_mut().find(|e| e.no == no) else { return Ok(()) };
        parlaklik::koy(e, y, &self.isci.haber);
        self.pano_tazele()
    }
    /// Sayfa açıkken düzenli bakılır, kapanınca durur
    pub(super) fn aygit_adim(&mut self, t: Tur) {
        let a = &mut self.veri.aygit;
        if t == Tur::Wifi {
            let bekle = tarama_kalan(a.tarandi.map(|t| t.elapsed()));
            if bekle > 0 { return sayac(T_PANO, bekle) }
            if let Some(no) = a.wifi.oku() {
                let tara = self.tarama == 0 || self.tarama >= 6;
                self.tarama = if tara { 1 } else { self.tarama + 1 };
                self.isci.iste(Is::Wifi(no, if tara { Wifi::Tara } else { Wifi::Oku }));
            }
        } else if let Some(no) = a.bt.oku() { self.isci.iste(Is::Bt(no, Bt::Oku)); }
    }
    pub(super) fn aygit_yap(&mut self, h: &Hedef) -> Result<bool> {
        let a = &mut self.veri.aygit;
        match h {
            Hedef::Wifi => self.pano_ac(Tur::Wifi)?,
            Hedef::Bt => self.pano_ac(Tur::Bt)?,
            Hedef::WifiAc(v) => { a.wifi.surec = None; a.wifi.gecis = Some((*v, Instant::now())); self.isci.iste(Is::Wifi(a.wifi.basla(), Wifi::Ac(*v))); self.pano_tazele()?; }
            Hedef::BtAc(v) => {
                let (no, v, haber) = (a.bt.basla(), *v, self.isci.haber.clone());
                a.bt.surec = None;
                a.bt.gecis = Some((v, Instant::now()));
                if bluetooth::izin(move |ok| haber.ver(Sonuc::BtIzin(no, v, ok))).is_err() { self.bt_izin(no, v, false); }
                self.pano_tazele()?;
            }
            Hedef::WifiKes(k, ssid) => {
                a.wifi.surec = None;
                self.isci.iste(Is::Wifi(a.wifi.basla(), Wifi::Kes(*k, ssid.clone())));
            }
            Hedef::WifiSec(ssid) => {
                let kayitli = matches!(&a.wifi.hal, kablosuz::Hal::Acik(l) if l.iter().any(|x| x.ssid == *ssid && x.kayitli));
                // şifre isteyen ya da ilk kez bağlanılan ağ Windows'un kendi penceresinde açılır, şifreyi biz hiç görmeyiz
                if !kayitli { self.pano_kapat()?; pen::adres("ms-availablenetworks:"); return Ok(true); }
                a.wifi.surec = Some(Surec::yeni(ssid.clone(), true));
                self.isci.iste(Is::Wifi(a.wifi.basla(), Wifi::Baglan(ssid.clone())));
                self.pano_tazele()?;
            }
            Hedef::BtSec(k, v) => {
                a.bt.surec = Some(Surec::yeni(k.clone(), *v));
                self.isci.iste(Is::Bt(a.bt.basla(), Bt::Bagla(k.clone(), *v)));
                self.pano_tazele()?;
            }
            _ => return Ok(false),
        }
        Ok(true)
    }
}

fn surec_bak<H, K>(w: &mut Radyo<H, K>, no: u64, oldu: bool, bagli: impl Fn(&K) -> Option<bool>) -> bool {
    if w.no != no { return false }
    if !oldu { w.gecis = None; }
    if let Some(s) = &mut w.surec {
        if !oldu { s.olmadi = true; }
        if s.bitti(bagli(&s.kim)) { w.surec = None; }
    }
    true
}

fn tarama_kalan(gecen: Option<std::time::Duration>) -> u32 {
    gecen.map_or(0, |t| 4000u128.saturating_sub(t.as_millis()) as u32)
}

#[test]
fn inceleme_istek_sirasi() {
    let mut w = Radyo::<bluetooth::Hal>::default();
    let a = w.oku().unwrap();
    assert!(w.oku().is_none());
    let b = w.basla();
    w.surec = Some(Surec::yeni("B".into(), true));
    assert!(!surec_bak(&mut w, a, false, |_| Some(true)));
    assert!(!w.surec.as_ref().unwrap().olmadi);
    assert!(surec_bak(&mut w, b, false, |_| None));
    assert!(w.surec.unwrap().olmadi);
}

#[test]
fn inceleme_tarama() {
    assert_eq!(tarama_kalan(None), 0);
    for ms in [0, 1500, 3999, 4000, 8100] {
        assert_eq!(tarama_kalan(Some(std::time::Duration::from_millis(ms))), 4000u32.saturating_sub(ms as u32));
    }
}

#[test]
fn inceleme_klavye_ve_etiket() {
    let d = Diller { l: [1, 2].map(|hkl| klavye::Dil { hkl, kisa: String::new(), ad: String::new() }).into(), ..Default::default() };
    assert!(d.yenile(2, Some(3)));
    assert!(!d.yenile(2, Some(2)));
    assert_eq!(dil_orta(100.0, 10.0, 50.0), 130.0);
}
