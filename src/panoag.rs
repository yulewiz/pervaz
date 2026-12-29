// Ses panelinin altındaki aygıtlar: parlaklık, Wi-Fi, Bluetooth, pil. Wi-Fi ve Bluetooth'un kendi sayfası da burada çizilir.
use super::*;
use crate::bluetooth::{self, Tur as Cins};
use crate::kablosuz;
use crate::pil::Pil;
use std::time::Instant;

/// Bağlanan ya da kopan ağ veya aygıt; sonucu birkaç saniye sonra belli olur
pub struct Surec<K> { pub kim: K, pub baglan: bool, pub bas: Instant, pub olmadi: bool }
impl<K> Surec<K> {
    pub fn yeni(kim: K, baglan: bool) -> Self { Self { kim, baglan, bas: Instant::now(), olmadi: false } }
    /// Aygıtın yeni hâli geldi: iş bitti mi? `None` aygıt listede yok demek.
    pub fn bitti(&mut self, bagli: Option<bool>) -> bool {
        if bagli == Some(self.baglan) { return true; }
        if self.bas.elapsed().as_secs() >= 15 { self.olmadi = true; }
        // kopmayan aygıt için uyarı yazılmaz, satırı zaten bağlı görünür
        self.olmadi && !self.baglan
    }
}
/// Wi-Fi ya da Bluetooth: son okunan hâli, süren iş, açılıp kapanırken istenen hâl
pub struct Radyo<H, K = String> { pub no: u64, pub bekliyor: bool, pub hal: H, pub surec: Option<Surec<K>>, pub gecis: Option<(bool, Instant)>, pub okundu: Option<Instant> }
impl<H: Default, K> Default for Radyo<H, K> { fn default() -> Self { Self { no: 0, bekliyor: false, hal: H::default(), surec: None, gecis: None, okundu: None } } }
impl<H, K> Radyo<H, K> {
    pub fn basla(&mut self) -> u64 {
        self.no += 1;
        self.bekliyor = true;
        self.no
    }
    pub fn oku(&mut self) -> Option<u64> { (!self.bekliyor).then(|| self.basla()) }
    pub fn eski(&self, sn: u64) -> bool { !self.bekliyor && self.okundu.is_none_or(|t| t.elapsed().as_secs() >= sn) }
    /// Yeni hâl geldi; açma kapama isteği yerine geldiyse ya da uzadıysa beklenmez
    pub fn geldi(&mut self, hal: H, acik: bool) {
        self.bekliyor = false;
        (self.hal, self.okundu) = (hal, Some(Instant::now()));
        if self.gecis.is_some_and(|(g, t)| g == acik || t.elapsed().as_secs() >= 8) { self.gecis = None; }
    }
}
#[derive(Default)]
pub struct Aygitlar {
    pub wifi: Radyo<kablosuz::Hal, Vec<u8>>,
    pub tarandi: Option<Instant>,
    pub bt: Radyo<bluetooth::Hal>,
    pub ekranlar: Vec<crate::parlaklik::Ekran>,
    pub ekran_okundu: Option<Instant>,
    pub ekran: Okuma,
    pub cikis: Okuma,
    pub pil: Option<Pil>,
}

/// Değişiklik okuma sırasında geldiyse bitince bir kez daha bakılır.
#[derive(Default)]
pub struct Okuma { bekliyor: bool, tekrar: bool }
impl Okuma {
    pub fn iste(&mut self, degisti: bool) -> bool {
        if self.bekliyor { self.tekrar |= degisti; return false }
        self.bekliyor = true;
        true
    }
    pub fn gecersiz(&mut self) { self.tekrar = self.bekliyor; }
    pub fn bitti(&mut self) -> bool { self.bekliyor = false; std::mem::take(&mut self.tekrar) }
}

impl Veri {
    pub fn cikis_geldi(&mut self, l: Vec<Cikis>, acik: bool) -> bool {
        if self.aygit.cikis.bitti() && acik { return true }
        self.cikislar = l;
        false
    }
}

#[test]
fn inceleme_cikis_listesi() {
    let mut v = Veri::default();
    v.cikislar.push(Cikis { ad: "A".into(), aygit: String::new(), kimlik: "a".into(), secili: true });
    assert!(v.aygit.cikis.iste(true));
    assert!(!v.aygit.cikis.iste(true));
    assert!(v.cikis_geldi(vec![], true));
    assert_eq!(v.cikislar[0].ad, "A");
    assert!(v.aygit.cikis.iste(true));
    assert!(!v.cikis_geldi(vec![], true));
    assert!(v.cikislar.is_empty());
}

#[test]
fn inceleme_ekran_degisimi() {
    let mut o = Okuma::default();
    o.gecersiz();
    assert!(o.iste(false) && !o.bitti());
    assert!(o.iste(false));
    o.gecersiz();
    assert!(!o.iste(false) && o.bitti());
    assert!(o.iste(false) && !o.bitti());
}

#[test]
fn inceleme_tek_okuma() {
    let mut o = Okuma::default();
    assert!(o.iste(false));
    assert!(!o.iste(false) && !o.bitti());
    assert!(o.iste(true));
    assert!(!o.iste(true) && !o.iste(true) && o.bitti());
    assert!(o.iste(false) && !o.bitti());
}

pub(super) const SATIR: f32 = 44.0;
/// Kaydırmadan önce görünen liste boyu
pub(super) const LISTE: f32 = 7.0 * SATIR;
const UST: f32 = 54.0;

fn wifi_simgesi(cizgi: u8) -> &'static str { match cizgi { 0 | 1 => "\u{E872}", 2 => "\u{E873}", 3 => "\u{E874}", _ => "\u{E701}" } }
fn cins_simgesi(t: Cins) -> &'static str { match t { Cins::Kulaklik => "\u{E7F6}", Cins::Hoparlor => "\u{E7F5}", Cins::Fare => "\u{E962}", Cins::Klavye => "\u{E92E}", Cins::Kol => "\u{E7FC}", Cins::Telefon => "\u{E8EA}", Cins::Baska => "\u{E702}" } }

const PIL_BOL: f32 = 116.0;
#[cfg(test)]
pub const PIL_ALAN: (f32, f32) = (PIL_BOL - (P0 + 34.0), SES_EN - P0 - (PIL_BOL + 6.0));

/// "2 sa 10 dk kaldı, %82"
pub fn pil_yazisi(p: &Pil) -> String {
    let hal = match (p.sarjda, p.takili && p.yuzde >= 100, p.kalan_dk) {
        (_, true, _) => return dil::c("Dolu").into(),
        (true, ..) => dil::c("Şarj oluyor").into(),
        (_, _, Some(d)) if d >= 60 => dil::d("{0} sa {1} dk kaldı", &[&(d / 60), &(d % 60)]),
        (_, _, Some(d)) if d > 0 => dil::d("{0} dk kaldı", &[&d]),
        _ => return dil::yuzde(p.yuzde),
    };
    dil::yan_yana(&hal, &dil::yuzde(p.yuzde))
}
/// Kapanınca eli kolu bağlı bırakacak bir aygıt bağlı mı?
fn elde(v: &Veri) -> bool { matches!(&v.aygit.bt.hal, bluetooth::Hal::Acik(l) if l.iter().any(|a| a.bagli && matches!(a.tur, Cins::Fare | Cins::Klavye))) }

/// Sayfanın ortasındaki satır: ağ ya da aygıt
struct Satir { simge: &'static str, ad: String, durum: String, uyari: bool, canli: bool, kilit: bool, h: Option<Hedef>, dugme: Option<(&'static str, Hedef)> }

impl Pano {
    /// Kaydırıcı: solunda simgesi, sağında yüzdesi
    pub(super) fn surgu(&mut self, o: f32, oran: f32, h: Hedef, soluk: bool) {
        let e = self.en();
        let (l, r) = self.kaydirici();
        let sicak = self.surukle.as_ref() == Some(&h) || self.sicak.as_ref() == Some(&h);
        self.hedefler.push((dik(l - 10.0, o - 19.0, r + 10.0, o + 19.0), h));
        self.cubuk(l, r, o, oran, if soluk { tema().soluk } else { tema().vurgu });
        let (x, t) = (l + (r - l) * oran, if sicak { 9.5 } else { 8.0 });
        self.liste.push(Parca::Kutu(dik(x - t, o - t, x + t, o + t), t, if soluk { tema().soluk } else { topuz() }, 1.0));
        self.yazi(format!("{}", (oran * 100.0).round()), dik(r + 12.0, o - 19.0, e - P0, o + 18.0), 15.0, 600, Hiza::Sag, murekkep());
    }
    /// Ekranların parlaklığı. Tek ekranda adı yazmaz.
    fn parlaklik_diz(&mut self, v: &Veri, mut y: f32) -> f32 {
        let l = &v.aygit.ekranlar;
        if l.is_empty() { return y; }
        self.cizgi(y);
        y += 8.0;
        for e in l {
            if l.len() > 1 { self.yazi(&e.ad, dik(P0 + 50.0, y + 1.0, self.en() - P0, y + 18.0), 12.0, 400, Hiza::Sol, silik()); y += 13.0; }
            self.liste.push(Parca::Ikon("\u{E706}", dik(P0 - 6.0, y, P0 + 32.0, y + 38.0), 17.0, murekkep()));
            self.surgu(y + 19.0, e.yuzde as f32 / 100.0, Hedef::Parlak(e.no), false);
            y += 40.0;
        }
        y + 3.0
    }
    fn simge(&mut self, t: &'static str, r: D2D_RECT_F, c: D2D1_COLOR_F) {
        if zayif(t) { self.liste.push(Parca::Ikon("\u{E701}", r, 16.0, crate::cizim::renk(tema().yazi, 0.24))); }
        self.liste.push(Parca::Ikon(t, r, 16.0, c));
    }
    pub(super) fn baglanti(&mut self, y: f32, simge: &'static str, ad: &str, durum: String, h: Hedef, bol: f32) -> f32 {
        let e = self.en();
        // Windows'un ayarlarını açan satırda ok yoktur
        let ic = matches!(h, Hedef::Wifi | Hedef::Bt);
        self.hedef(dik(P0 - 8.0, y, e - P0 + 8.0, y + 40.0), h, 12.0);
        self.simge(simge, dik(P0, y, P0 + 24.0, y + 40.0), murekkep());
        self.yazi(ad, dik(P0 + 34.0, y, bol, y + 39.0), 13.5, 400, Hiza::Sol, murekkep());
        self.yazi(durum, dik(bol + 6.0, y, e - P0 - if ic { 20.0 } else { 0.0 }, y + 39.0), 13.0, 400, Hiza::Sag, silik());
        if ic { self.liste.push(Parca::Ikon("\u{E76C}", dik(e - P0 - 12.0, y, e - P0 + 2.0, y + 40.0), 10.0, silik())); }
        y + 41.0
    }
    /// Ses çıkışlarının altı: parlaklık, bağlantılar, pil
    pub(super) fn aygit_diz(&mut self, v: &Veri, y: f32) -> f32 {
        let a = &v.aygit;
        let mut y = self.parlaklik_diz(v, y);
        self.cizgi(y);
        y += 6.0;
        let diger = v.ag.tur != "Wi-Fi" && (v.ag.bagli || v.ag.simge != "\u{F384}");
        if diger || matches!(a.wifi.hal, kablosuz::Hal::Yok) { y = self.baglanti(y, v.ag.simge, v.ag.tur, v.ag.ad.clone(), Hedef::Ag, 206.0); }
        match &a.wifi.hal {
            kablosuz::Hal::Yok => {}
            h => {
                let bagli = if let kablosuz::Hal::Acik(l) = h { l.iter().find(|x| x.bagli) } else { None };
                let durum = match h { kablosuz::Hal::Kapali => dil::c("Kapalı").into(), _ => match bagli { Some(b) => b.ad.clone(), None if v.ag.tur == "Wi-Fi" => v.ag.ad.clone(), None => dil::c("Bağlı değil").into() } };
                y = self.baglanti(y, bagli.map_or(if v.ag.tur == "Wi-Fi" { v.ag.simge } else { "\u{E701}" }, |b| wifi_simgesi(b.cizgi)), "Wi-Fi", durum, Hedef::Wifi, 116.0);
            }
        }
        match &a.bt.hal {
            bluetooth::Hal::Yok => {}
            h => {
                let durum = match h {
                    bluetooth::Hal::Acik(l) => {
                        let mut b = l.iter().filter(|x| x.bagli);
                        match (b.next(), b.count()) { (None, _) => dil::c("Bağlı değil").into(), (Some(x), 0) => x.ad.clone(), (_, n) => dil::d("{0} cihaz bağlı", &[&(n + 1)]) }
                    }
                    _ => dil::c("Kapalı").into(),
                };
                y = self.baglanti(y, "\u{E702}", "Bluetooth", durum, Hedef::Bt, 116.0);
            }
        }
        if let Some(p) = &a.pil { y = self.baglanti(y, if p.sarjda { "\u{EBB5}" } else { "\u{EBAA}" }, dil::c("Pil"), pil_yazisi(p), Hedef::Pil, PIL_BOL); }
        y
    }

    // ---------- Wi-Fi ve Bluetooth sayfaları ----------
    /// Geri oku, ad ve sağda açma kapama anahtarı
    fn sayfa_basi(&mut self, ad: &str, acik: bool, h: Hedef) {
        let e = self.en();
        let g = dik(P0 - 8.0, 12.0, P0 + 24.0, 44.0);
        self.hedef(g, Hedef::Geri, 10.0);
        self.liste.push(Parca::Ikon("\u{E72B}", g, 13.0, murekkep()));
        self.yazi(ad, dik(P0 + 32.0, 12.0, 240.0, 43.0), 15.0, 600, Hiza::Sol, murekkep());
        let t = dik(e - P0 - 42.0, 16.0, e - P0, 40.0);
        let sicak = self.sicak.as_ref() == Some(&h);
        self.liste.push(Parca::Kutu(t, 12.0, if acik { tema().vurgu } else { tema().ortu }, if acik { 1.0 } else if sicak { 0.24 } else { 0.16 }));
        let x = t.left + if acik { 21.0 } else { 3.0 };
        self.liste.push(Parca::Kutu(dik(x, t.top + 3.0, x + 18.0, t.bottom - 3.0), 9.0, if acik { tema().ust } else if tema().acik { 0xffffff } else { tema().yazi }, 1.0));
        self.hedefler.push((dik(t.left - 8.0, 10.0, t.right + 8.0, 46.0), h));
    }
    /// Yazısı kadar geniş küçük düğme; sol kenarını döndürür
    fn dugme(&mut self, c: &Cizer, sag: f32, y: f32, t: &str, h: Hedef) -> f32 {
        let en = c.bicim(13.0, 500, windows::Win32::Graphics::DirectWrite::DWRITE_TEXT_ALIGNMENT_LEADING).and_then(|b| c.olc(t, &b)).unwrap_or(80.0).ceil().min(170.0) + 24.0;
        let r = dik(sag - en, y, sag, y + 30.0);
        self.liste.push(Parca::Kutu(r, 10.0, tema().ortu, if self.sicak.as_ref() == Some(&h) { 0.17 } else { 0.09 }));
        self.yazi(t, dik(r.left, r.top, r.right, r.bottom - 1.0), 13.0, 500, Hiza::Orta, murekkep());
        self.hedefler.push((r, h));
        r.left
    }
    /// Boş sayfanın ortasındaki yazı, gerekiyorsa altında düğmesi
    fn bos_sayfa(&mut self, c: &Cizer, t: &str, d: Option<(&str, Hedef)>) -> f32 {
        let e = self.en();
        self.yazi(t, dik(P0, UST + 10.0, e - P0, UST + 38.0), 13.5, 400, Hiza::Orta, silik());
        let Some((ad, h)) = d else { return UST + 54.0 };
        let en = c.bicim(13.0, 500, windows::Win32::Graphics::DirectWrite::DWRITE_TEXT_ALIGNMENT_LEADING).and_then(|b| c.olc(ad, &b)).unwrap_or(80.0).ceil().min(170.0) + 24.0;
        self.dugme(c, (e + en) / 2.0, UST + 44.0, ad, h);
        UST + 90.0
    }
    fn liste_diz(&mut self, c: &Cizer, l: Vec<Satir>, ust: f32) -> f32 {
        let e = self.en();
        let toplam = l.len() as f32 * SATIR;
        let alt = ust + toplam.min(LISTE);
        self.kayar = (toplam - (alt - ust)).max(0.0);
        self.kaydir = self.kaydir.clamp(0.0, self.kayar);
        self.liste.push(Parca::Kirp(Some(dik(0.0, ust, e, alt))));
        let bas = self.hedefler.len();
        for (i, s) in l.into_iter().enumerate() {
            let y = ust - self.kaydir + i as f32 * SATIR;
            for h in s.h.iter().chain(s.dugme.iter().map(|d| &d.1)) { self.satirlar.push((h.clone(), i)); }
            if y + SATIR <= ust || y >= alt { continue; }
            if let Some(h) = s.h { self.hedef(dik(P0 - 8.0, y + 1.0, e - P0 + 8.0, y + SATIR - 1.0), h, 12.0); }
            let renk = if s.canli { murekkep() } else { silik() };
            self.simge(s.simge, dik(P0, y, P0 + 24.0, y + SATIR), renk);
            let sag = match s.dugme { Some((t, h)) => self.dugme(c, e - P0 + 2.0, y + 7.0, t, h) - 8.0, None => e - P0 - if s.kilit { 22.0 } else { 0.0 } };
            if s.kilit { self.liste.push(Parca::Ikon("\u{E72E}", dik(e - P0 - 16.0, y, e - P0 + 2.0, y + SATIR), 12.0, silik())); }
            let tek = s.durum.is_empty();
            self.yazi(s.ad, dik(P0 + 34.0, y + if tek { 0.0 } else { 4.0 }, sag, y + if tek { SATIR - 1.0 } else { 23.0 }), 13.5, if tek { 400 } else { 600 }, Hiza::Sol, murekkep());
            if !tek { self.yazi(s.durum, dik(P0 + 34.0, y + 22.0, sag, y + 40.0), 12.0, 400, Hiza::Sol, if s.uyari { crate::cizim::renk(tema().uyari, 1.0) } else { silik() }); }
        }
        self.liste.push(Parca::Kirp(None));
        // yarısı kesilen satır da kesik yerinden tıklanmaz
        for h in &mut self.hedefler[bas..] { (h.0.top, h.0.bottom) = (h.0.top.max(ust), h.0.bottom.min(alt)); }
        self.hedefler.retain(|h| h.0.bottom - h.0.top > 6.0);
        if self.kayar > 0.0 {
            let y = ust + self.kaydir / toplam * (alt - ust);
            self.liste.push(Parca::Kutu(dik(e - 8.0, y, e - 5.0, y + (alt - ust) * (alt - ust) / toplam), 1.5, tema().ortu, 0.28));
        }
        alt + 6.0
    }
    pub(super) fn wifi_diz(&mut self, c: &Cizer, v: &Veri) {
        let w = &v.aygit.wifi;
        let acik = w.gecis.map_or(!matches!(w.hal, kablosuz::Hal::Kapali | kablosuz::Hal::Yok), |g| g.0);
        self.sayfa_basi("Wi-Fi", acik, Hedef::WifiAc(!acik));
        let y = match &w.hal {
            _ if !acik => self.bos_sayfa(c, dil::c("Kapalı"), None),
            kablosuz::Hal::IzinYok => self.bos_sayfa(c, dil::c("Ağ listesi Windows'un konum iznini istiyor"), Some((dil::c("İzni aç"), Hedef::Konum))),
            kablosuz::Hal::Acik(l) if !l.is_empty() => {
                let l = l.iter().map(|a| {
                    let s = w.surec.as_ref().filter(|s| s.kim == a.ssid);
                    let durum = match s { Some(s) if s.olmadi => dil::c("Bağlanamadı"), Some(s) if s.baglan => dil::c("Bağlanıyor"), _ if a.bagli => dil::c("Bağlı"), _ => "" };
                    Satir {
                        simge: wifi_simgesi(a.cizgi), ad: a.ad.clone(), durum: durum.into(), uyari: s.is_some_and(|s| s.olmadi), canli: true, kilit: a.kilitli && !a.bagli,
                        h: (!a.bagli).then(|| Hedef::WifiSec(a.ssid.clone())), dugme: a.bagli.then(|| (dil::c("Bağlantıyı kes"), Hedef::WifiKes(a.kart, a.ssid.clone()))),
                    }
                }).collect();
                self.liste_diz(c, l, UST)
            }
            // tarama birkaç saniye sürer, hemen "yok" denmez
            _ => self.bos_sayfa(c, if self.acilis.elapsed().as_secs() < 8 { dil::c("Ağlar aranıyor") } else { dil::c("Ağ bulunamadı") }, None),
        };
        self.cizgi(y);
        self.ayar_satiri(y + 7.0, dil::c("Ağ ayarları"), Hedef::Ag);
    }
    pub(super) fn bt_diz(&mut self, c: &Cizer, v: &Veri) {
        let w = &v.aygit.bt;
        let acik = w.gecis.map_or(matches!(w.hal, bluetooth::Hal::Acik(_)), |g| g.0);
        if !acik { self.onay = false; }
        self.sayfa_basi("Bluetooth", acik, Hedef::BtAc(!acik));
        let y = match &w.hal {
            _ if !acik => self.bos_sayfa(c, dil::c("Kapalı"), None),
            _ if self.onay => self.bos_sayfa(c, dil::c("Fare ya da klavye de kesilir"), Some((dil::c("Yine de kapat"), Hedef::BtOnay))),
            bluetooth::Hal::Acik(l) if !l.is_empty() => {
                let l = l.iter().map(|a| {
                    let s = w.surec.as_ref().filter(|s| s.kim == a.kimlik);
                    let durum = match s {
                        Some(s) if s.olmadi => dil::c("Bağlanamadı").into(),
                        Some(s) if s.baglan => dil::c("Bağlanıyor").into(),
                        _ if a.bagli => a.pil.map_or_else(|| dil::c("Bağlı").into(), |p| dil::yan_yana(dil::c("Bağlı"), &dil::yuzde(p))),
                        _ => String::new(),
                    };
                    let surer = s.is_some_and(|s| !s.olmadi);
                    Satir {
                        simge: cins_simgesi(a.tur), ad: a.ad.clone(), durum, uyari: s.is_some_and(|s| s.olmadi), canli: a.bagli, kilit: false, h: None,
                        dugme: (a.ses && !surer).then(|| (if a.bagli { dil::c("Bağlantıyı kes") } else { dil::c("Bağlan") }, Hedef::BtSec(a.kimlik.clone(), !a.bagli))),
                    }
                }).collect();
                self.liste_diz(c, l, UST)
            }
            _ => self.bos_sayfa(c, dil::c("Eşleşmiş cihaz yok"), None),
        };
        self.cizgi(y);
        self.ayar_satiri(y + 7.0, dil::c("Bluetooth ayarları"), Hedef::BtAyari);
    }
    pub(super) fn bt_sec(&mut self, v: &Veri, h: Hedef) -> Option<bool> {
        let sonuc = onayla(&mut self.onay, elde(v), h);
        self.sicak = None;
        sonuc
    }
}

fn onayla(onay: &mut bool, elde: bool, h: Hedef) -> Option<bool> {
    let soruldu = std::mem::take(onay);
    match h {
        Hedef::BtAc(false) if elde || soruldu => { *onay = true; None }
        Hedef::BtAc(v) => Some(v),
        Hedef::BtOnay if soruldu => Some(false),
        _ => None,
    }
}

#[test]
fn inceleme_bt_onay() {
    let mut o = false;
    for _ in 0..3 { assert_eq!(onayla(&mut o, true, Hedef::BtAc(false)), None); }
    assert_eq!(onayla(&mut o, true, Hedef::BtOnay), Some(false));
    assert!(!o);
    assert_eq!(onayla(&mut o, true, Hedef::BtOnay), None);
    assert_eq!(onayla(&mut o, false, Hedef::BtAc(false)), Some(false));
    assert_eq!(onayla(&mut o, false, Hedef::BtAc(true)), Some(true));
    assert!(!o);
}

#[test]
fn surec_biter() {
    let mut s = Surec::yeni("a", true);
    assert!(!s.bitti(Some(false)) && !s.olmadi && s.bitti(Some(true)));
    s.bas = Instant::now().checked_sub(std::time::Duration::from_secs(20)).unwrap();
    // bağlanamayan satırda yazı kalır, kopmayan iş sessizce düşer
    assert!(!s.bitti(None) && s.olmadi);
    let mut k = Surec { baglan: false, bas: s.bas, kim: String::new(), olmadi: false };
    assert!(k.bitti(Some(true)));
}

#[test]
fn radyo_gecisi() {
    let mut r = Radyo::<bluetooth::Hal>::default();
    assert!(r.eski(5));
    r.gecis = Some((true, Instant::now()));
    r.geldi(bluetooth::Hal::Kapali, false);
    assert!(r.gecis.is_some() && !r.eski(5));
    r.geldi(bluetooth::Hal::Acik(vec![]), true);
    assert!(r.gecis.is_none());
}
