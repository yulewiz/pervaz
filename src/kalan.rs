// Kaldığın yer. Son kayıttan açılışa kadar geçen süreye bakılır.
use crate::dil;
use super::*;
use crate::duzen::{self, Duzen, Uyg};
use crate::fitil::Gosteri;
use std::cell::RefCell;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use windows::Win32::Graphics::Direct2D::Common::D2D_RECT_F;

fn zaman() -> u64 { SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs() }
fn yol() -> Option<std::path::PathBuf> { Some(std::env::current_exe().ok()?.with_file_name("kalan.txt")) }
fn coz(t: &str) -> Option<(u64, Duzen)> {
    let mut l = t.lines();
    let sn = l.next()?.strip_prefix("zaman=")?.parse().ok()?;
    let d = duzen::oku(l);
    (!d.is_empty()).then_some((sn, d))
}
fn oku() -> Option<(u64, Duzen)> { coz(&std::fs::read_to_string(yol()?).ok()?) }
fn metin(sn: u64, d: &Duzen) -> String { format!("zaman={sn}\r\n{}", duzen::yaz(d)) }

fn aday(acilis: u64, son: u64) -> bool { (3 * 3600..=7 * 86400).contains(&acilis.saturating_sub(son)) }
fn simge_bekle(gecen: Duration, hazir: bool) -> u32 {
    if hazir { 0 } else { 3000u128.saturating_sub(gecen.as_millis()) as u32 }
}
fn degisti(sn: u64, d: &Duzen, son: Option<&(u64, Duzen)>) -> bool {
    son.is_none_or(|(t, eski)| eski != d || sn < *t || sn - *t >= 600)
}

#[derive(PartialEq, Debug)]
enum Karar { Bekle, Vazgec, Sor }
fn karar(gecen: u64, bosta: u32, engel: bool, eksik: usize) -> Karar {
    if gecen >= 1800 { Karar::Vazgec }
    else if gecen < 90 || engel || bosta >= 5 { Karar::Bekle }
    else if eksik == 0 { Karar::Vazgec }
    else { Karar::Sor }
}

// Kapanış mesajları doğrudan pencereye gelir. Yalnız ana çubuk kendi yolunda
// güncel listeyi bırakır. Eski kaydı korurken yazılacak liste yoktur.
#[derive(Default)]
struct Oturum { liste: Option<Vec<Uyg>>, donmus: Option<Duzen> }
thread_local! { static OTURUM: RefCell<Oturum> = RefCell::default(); }
impl Oturum {
    fn dondur(&mut self, d: Duzen) { self.donmus.get_or_insert(d); }
    fn bitir(&mut self, bitti: bool) -> Option<&Duzen> {
        if !bitti { self.donmus = None; }
        self.donmus.as_ref()
    }
}
fn dondu() -> bool { OTURUM.with_borrow(|o| o.donmus.is_some()) }
pub(crate) fn dondur() {
    if dondu() { return; }
    if let Some(l) = OTURUM.with_borrow(|o| o.liste.clone()) {
        if let Some(d) = duzen::son_kez(l) { OTURUM.with_borrow_mut(|o| o.dondur(d)); }
    }
}
pub(crate) fn oturum_bitti(bitti: bool) {
    let t = OTURUM.with_borrow_mut(|o| o.bitir(bitti).map(|d| metin(zaman(), d)));
    if let Some(t) = t && let Some(y) = yol() { let _ = crate::dosya_yaz_(&y, &t, 0); }
}

#[derive(Default)]
pub(super) struct Kalan {
    son: Option<(u64, Duzen)>,
    aday: Option<Aday>,
    /// yalnız deneme: soru elle istendi
    denendi: Option<Instant>,
}
#[derive(Default)]
struct Aday {
    duzen: Duzen,
    deneme: Option<Instant>,
    istek: Option<Instant>,
    simgeler: HashMap<String, Option<ID2D1Bitmap1>>,
}
impl Kalan {
    fn soru(&mut self, duzen: Duzen, simgeler: Vec<Option<ID2D1Bitmap1>>) -> Option<Soru> {
        self.aday.take()?;
        Some(Soru { duzen, simgeler, sicak: None, ustunde: false })
    }
    /// Soru daha okunmadan araya bir şey girdi: uygun an gelince yeniden sorulur.
    pub(super) fn geri(&mut self, duzen: Duzen) { self.aday = Some(Aday { duzen, deneme: self.denendi, ..Default::default() }); }
    pub(super) fn simge_geldi(&mut self, k: &str, r: &Option<ID2D1Bitmap1>) {
        if let Some(y) = self.aday.as_mut().and_then(|a| a.simgeler.get_mut(k)) {
            *y = r.clone();
            sayac(T_HABER, 15);
        }
    }
}
impl Cubuk {
    pub(super) fn kalan_kur(&mut self, ilk: bool) -> Result<()> {
        if self.ad.is_some() { return Ok(()); }
        if !self.ayar.kalan {
            sayac(T_KALAN, 0);
            self.kalan = Kalan::default();
            OTURUM.replace(Oturum::default());
            if self.haber.soru_var() { self.kart_kapat()?; }
            return Ok(());
        }
        if ilk && let Some((sn, d)) = oku() {
            if aday(zaman().saturating_sub(self.acilis.elapsed().as_secs()), sn) {
                self.kalan.aday = Some(Aday { duzen: d, ..Default::default() });
            } else { self.kalan.son = Some((sn, d)); }
        }
        self.kalan_liste();
        sayac(T_KALAN, 60_000);
        Ok(())
    }
    fn kaydedilir(&self) -> bool {
        self.ad.is_none() && self.ayar.kalan && self.kalan.aday.is_none() && !self.haber.soru_var()
    }
    pub(super) fn kalan_liste(&self) {
        if self.ad.is_none() && self.ayar.kalan {
            let l = self.kaydedilir().then(|| self.acik_uygulamalar());
            OTURUM.with_borrow_mut(|o| o.liste = l);
        }
    }
    pub(super) fn kalan_yaz(&mut self) {
        if self.ad.is_some() || !self.ayar.kalan { return; }
        sayac(T_KALAN, 60_000);
        if self.kaydedilir() && !dondu() { self.isci.iste(Is::Topla(duzen::cek(self.acik_uygulamalar()))); }
    }
    /// Açık pencerelerin düzeni işçiden geldi
    pub(super) fn kalan_geldi(&mut self, d: Duzen) {
        if !self.kaydedilir() || dondu() { return; }
        let sn = zaman();
        if degisti(sn, &d, self.kalan.son.as_ref()) && let Some(y) = yol() {
            match crate::dosya_yaz(&y, &metin(sn, &d)) {
                Ok(()) => self.kalan.son = Some((sn, d)),
                Err(e) => kayit(&format!("kalan yazilamadi: {e}")),
            }
        }
    }
    /// Çubuk menüden kapatıldı: son hâli de kayda girer
    pub(super) fn kalan_son(&mut self) { if self.kaydedilir() && !dondu() && let Some(d) = duzen::son_kez(self.acik_uygulamalar()) { self.kalan_geldi(d); } }
    pub(super) fn kalan_dene(&mut self) -> Result<()> {
        if !olay::DENEME.load(std::sync::atomic::Ordering::Relaxed) || self.ad.is_some() || !self.ayar.kalan || self.haber.soru_var() { return Ok(()); }
        if let Some((_, d)) = oku() {
            self.kalan.denendi = Some(Instant::now());
            self.kalan.aday = Some(Aday { duzen: d, deneme: self.kalan.denendi, ..Default::default() });
            self.kalan_liste();
            self.haber_bak()?;
        }
        Ok(())
    }
    pub(super) fn kalan_bak(&mut self) -> Result<()> {
        let Some(a) = &self.kalan.aday else { return Ok(()) };
        let gecen = a.deneme.map_or_else(|| self.acilis.elapsed().as_secs(), |t| 90 + t.elapsed().as_secs());
        let engel = self.gizli || self.genis || self.fx.is_some() || self.mesgul() || self.gez.is_some() || self.haber.dolu()
            || self.ayr.as_ref().is_some_and(|a| a.p.acik) || self.sekme.as_ref().is_some_and(|s| s.p.acik);
        let bosta = oyun::bostaki_sn();
        // Simgeleri beklerken açılanlar da son anda listeden düşer.
        let eksik = if gecen >= 90 && !engel && bosta < 5 { duzen::eksik(&a.duzen, &self.acik_uygulamalar()) } else { vec![] };
        match karar(gecen, bosta, engel, eksik.len()) {
            Karar::Bekle => return Ok(()),
            Karar::Vazgec => { self.kalan.aday = None; self.kalan_liste(); return Ok(()); }
            Karar::Sor => {}
        }
        if pen::tam_ekran(self.ana, self.mon) { return Ok(()); }
        let a = self.kalan.aday.as_mut().unwrap();
        let mut simgeler = vec![];
        for k in duzen::uygulamalar(&eksik).into_iter().take(6) {
            let r = self.ogeler.iter().find(|o| o.kimlik.eq_ignore_ascii_case(k)).and_then(|o| o.resim.clone());
            simgeler.push(r.or_else(|| a.simgeler.entry(k.into()).or_insert_with(|| {
                self.isci.iste(Is::Simge(k.into()));
                None
            }).clone()));
        }
        // Simge gelince işçi daha erken uyandırır.
        let ms = simge_bekle(a.istek.get_or_insert_with(Instant::now).elapsed(), simgeler.iter().all(Option::is_some));
        if ms > 0 { sayac(T_HABER, ms); return Ok(()); }
        if self.inik {
            self.cikar = Some(Instant::now() + Duration::from_millis(1400));
            self.in_cik()?;
            sayac(T_HABER, 230);
            return Ok(());
        }
        let Some(soru) = self.kalan.soru(eksik, simgeler) else { return Ok(()) };
        let r = self.soru_goster(soru);
        if r.is_err() { self.kalan_liste(); }
        r?;
        if self.oyun.f.as_ref().is_some_and(|f| f.bosta() && f.bilir(Gosteri::Selam)) && !oyun::hareketsiz() {
            self.fitil_karsilik(Gosteri::Selam, 0);
        }
        Ok(())
    }
    pub(super) fn kalan_ac(&self, d: &Duzen) {
        let l = self.acik_uygulamalar();
        let eksik = duzen::eksik(d, &l);
        if !eksik.is_empty() { duzen::uygula(eksik, l, false); }
    }
}

// ---------- soru ----------
const EN: f32 = 232.0;
pub(super) fn boyut(e: f32) -> (f32, f32) { ((EN * e).round(), (108.0 * e).round()) }
pub(super) struct Soru {
    pub duzen: Duzen,
    simgeler: Vec<Option<ID2D1Bitmap1>>,
    sicak: Option<bool>,
    pub ustunde: bool,
}
fn dugme(ac: bool) -> D2D_RECT_F {
    let x = if ac { 14.0 } else { EN / 2.0 + 4.0 };
    dik(x, 67.0, x + 98.0, 95.0)
}
impl Soru {
    pub fn sec(&self, (x, y): (f32, f32), e: f32) -> Option<bool> {
        [true, false].into_iter().find(|&ac| {
            let r = dugme(ac);
            (r.left..r.right).contains(&(x / e)) && (r.top..r.bottom).contains(&(y / e))
        })
    }
    pub fn fare(&mut self, c: &Cizer, v: &SpriteVisual, e: f32, p: Option<(f32, f32)>) -> Result<()> {
        self.ustunde = p.is_some();
        let sicak = p.and_then(|p| self.sec(p, e));
        if sicak != self.sicak {
            self.sicak = sicak;
            v.SetBrush(&self.firca(c, e)?)?;
        }
        Ok(())
    }
    pub fn firca(&self, c: &Cizer, e: f32) -> Result<CompositionSurfaceBrush> {
        let (en, boy) = boyut(e);
        let pay = (haber::PAY * e).round();
        c.yuzey(en + 2.0 * pay, boy + 2.0 * pay, |dc| self.ciz(c, dc, e))
    }
    fn ciz(&self, c: &Cizer, dc: &ID2D1DeviceContext, e: f32) -> Result<()> {
        haber::soru_zemini(dc, e)?;
        let k = Kalem { dc, c, s: e, ayna: 0.0 };
        let p = (haber::PAY * e).round() / e;
        let yer = |r: D2D_RECT_F| dik(p + r.left, p + r.top, p + r.right, p + r.bottom);
        k.yazi(dil::c("Kaldığın yerden açayım mı?"), yer(dik(12.0, 8.0, EN - 12.0, 29.0)), 14.0, 600, Hiza::Orta, murekkep())?;
        let fazla = duzen::uygulamalar(&self.duzen).len().saturating_sub(self.simgeler.len());
        let mut x = (EN - (self.simgeler.len() as f32 * 28.0 - 6.0) - if fazla > 0 { 38.0 } else { 0.0 }) / 2.0;
        for b in &self.simgeler {
            let r = yer(dik(x, 35.0, x + 22.0, 57.0));
            if let Some(b) = b { k.resim(b, r); } else { k.ikon("\u{ECAA}", r, 19.0, silik())?; }
            x += 28.0;
        }
        if fazla > 0 { k.yazi(&format!("+{fazla}"), yer(dik(x, 34.0, x + 34.0, 58.0)), 13.0, 600, Hiza::Orta, silik())?; }
        let t = tema();
        for ac in [true, false] {
            let r = yer(dugme(ac));
            let ust = self.sicak == Some(ac);
            if ac {
                k.kutu(r, 8.0, t.vurgu, 1.0)?;
                if ust { k.kutu(r, 8.0, t.ust, 0.16)?; }
            } else { k.kutu(r, 8.0, t.ortu, if ust { 0.17 } else { 0.09 })?; }
            k.yazi(if ac { dil::c("Geri aç") } else { dil::c("Hayır") }, r, 13.0, 600, Hiza::Orta, if ac { renk(t.ust, 1.0) } else { murekkep() })?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod test {
    use super::*;

    fn ornek(n: usize) -> Duzen {
        (0..n).map(|i| duzen::Yer { kimlik: format!("Uyg{i}"), ekran: "Ana".into(), alan: (1920, 1080), r: [10, 20, 640, 480], buyuk: false }).collect()
    }

    #[test]
    fn gece_yarisi() {
        let gece = 20 * 86400;
        assert!(!aday(gece + 60, gece - 60));
        let son = gece - 3600;
        assert!(!aday(son + 10799, son));
        assert!(aday(son + 10800, son));
        assert!(aday(son + 7 * 86400, son));
        assert!(!aday(son + 7 * 86400 + 1, son));
        assert!(!aday(son - 1, son));
    }

    #[test]
    fn dosya() {
        for s in ["", "zaman=123\n", "zaman=123\nbozuk", "zaman=-2\n", "zaman=x\n", "x=12\n"] {
            assert_eq!(coz(s), None);
        }
        let d = ornek(2);
        let t = metin(123, &d);
        assert!(t.starts_with("zaman=123\r\n"));
        assert_eq!(coz(&t), Some((123, d)));
        assert!(coz(&t.replace("123", "bozuk")).is_none());
    }

    #[test]
    fn on_dakika() {
        let son = (1200, ornek(1));
        assert!(!degisti(1799, &son.1, Some(&son)));
        assert!(degisti(1800, &son.1, Some(&son)));
        assert!(degisti(1260, &ornek(0), Some(&son)));
        assert!(degisti(1260, &ornek(2), Some(&son)));
    }

    #[test]
    fn kapanis() {
        let mut o = Oturum::default();
        o.dondur(ornek(2));
        o.dondur(ornek(0));
        assert_eq!(o.donmus, Some(ornek(2)));
        assert_eq!(o.bitir(false), None);
        o.dondur(ornek(1));
        let t = metin(456, o.bitir(true).unwrap());
        assert_eq!(coz(&t), Some((456, ornek(1))));
        assert!(o.donmus.is_some());
    }

    #[test]
    fn uygun_an() {
        use Karar::*;
        assert_eq!(karar(89, 0, false, 1), Bekle);
        assert_eq!(karar(90, 4, false, 1), Sor);
        assert_eq!(karar(90, 5, false, 1), Bekle);
        assert_eq!(karar(90, 0, true, 1), Bekle);
        assert_eq!(karar(90, 0, false, 0), Vazgec);
        assert_eq!(karar(1799, 1, false, 2), Sor);
        assert_eq!(karar(1800, 0, false, 2), Vazgec);
        assert_eq!(karar(1801, 6, true, 2), Vazgec);
    }

    #[test]
    fn simge_suresi() {
        assert_eq!(simge_bekle(Duration::ZERO, false), 3000);
        assert_eq!(simge_bekle(Duration::from_millis(2700), false), 300);
        assert_eq!(simge_bekle(Duration::from_millis(2700), true), 0);
        assert_eq!(simge_bekle(Duration::from_secs(3), false), 0);
        assert_eq!(simge_bekle(Duration::from_secs(5), false), 0);
    }

    #[test]
    fn bir_kez() {
        let mut k = Kalan { aday: Some(Aday { duzen: ornek(1), ..Default::default() }), ..Default::default() };
        let s = k.soru(ornek(1), vec![None]).unwrap();
        assert_eq!(s.sec((30.0, 80.0), 1.0), Some(true));
        assert_eq!(s.sec((250.0, 120.0), 1.5), Some(false));
        assert_eq!(s.sec((116.0, 80.0), 1.0), None);
        assert_eq!(s.sec((30.0, 20.0), 1.0), None);
        drop(s);
        assert!(k.soru(ornek(1), vec![None]).is_none());
    }

    #[test]
    #[ignore]
    fn balon_resmi() {
        let yol = std::env::var("PERVAZ_RESIM").unwrap();
        let c = Cizer::yeni().unwrap();
        for t in [0, 1, 6, 8] {
            tema_sec(t);
            for (n, sicak) in [(1, None), (3, Some(true)), (8, Some(false))] {
                let simgeler = (0..n.min(6)).map(|i| {
                    let piksel = [200, 75 + i as u8 * 30, 50, 255];
                    Some(c.bitmap(&pen::Resim { veri: piksel.repeat(22 * 22), en: 22, boy: 22 }).unwrap())
                }).collect();
                let s = Soru { duzen: ornek(n), simgeler, sicak, ustunde: false };
                for e in [1.0, 1.5] {
                    let (en, boy) = boyut(e);
                    let pay = (haber::PAY * e).round();
                    let (w, h) = ((en + 2.0 * pay) as u32, (boy + 2.0 * pay) as u32);
                    let v = c.bellekte(w, h, |dc| s.ciz(&c, dc, e)).unwrap();
                    std::fs::write(format!("{yol}/kalan-{t}-{n}-{e}-{w}x{h}.raw"), v).unwrap();
                }
            }
        }
    }
}
