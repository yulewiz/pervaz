// Başlat'ın "Düzenler" sayfası: kayıtlı masalar küçük birer resim gibi durur, tıklayınca pencereler yerine gider.
use crate::dil;
use crate::cizim::*;
use crate::duzen::{Cevap, Duzen, Kayitlar, YUVA};
use crate::ekran;
use std::collections::HashMap;
use windows::Win32::Foundation::RECT;
use windows::Win32::Graphics::Direct2D::Common::D2D_RECT_F;
use windows::Win32::Graphics::Direct2D::ID2D1Bitmap1;
use windows::core::Result;

/// Kartın eni, aralığı ve boyu
const KE: f32 = 198.0;
const ARA: f32 = 11.0;
pub const KB: f32 = 172.0;
const KOSE: f32 = 16.0;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kim { Kart(usize), Yenile(usize), Sil(usize), Evet, Hayir }
/// Sayfanın Başlat'tan istediği
pub enum Is { Yok, Kaydet(usize, Duzen), Ac(Duzen), Sil(usize, Duzen) }

pub struct Duzenler {
    /// dosyadan gelene kadar yok
    kayit: Option<Kayitlar>,
    okunamadi: bool,
    /// istenen iş bitmeden yenisi istenmez
    bekler: bool,
    /// ekranların adı ve pencerelere kalan alanı
    ekranlar: Vec<(String, RECT)>,
    adlar: HashMap<String, String>,
    /// cevap beklenen kart: doğruysa silinecek, değilse üstüne yazılacak
    soru: Option<(usize, bool)>,
    /// yapılamayan işin kartı ve sebebi
    not: Option<(usize, &'static str)>,
    /// klavyeyle seçilen kart
    pub secili: Option<usize>,
    x: f32,
    y: f32,
}

impl Duzenler {
    pub fn yeni(x: f32, y: f32) -> Self {
        let ekranlar = ekran::hepsi().iter().map(|e| (String::from_utf16_lossy(&e.ad).trim_end_matches('\0').to_string(), e.alan)).collect();
        Self { kayit: None, okunamadi: false, bekler: true, ekranlar, adlar: HashMap::new(), soru: None, not: None, secili: None, x, y }
    }
    pub fn geldi(&mut self, c: Cevap) {
        (self.bekler, self.okunamadi) = (false, c.kayit.is_none());
        // sorulan kart değiştiyse cevap artık başka düzene gider
        if self.soru.is_some_and(|(i, _)| self.kayit.as_ref().map(|k| &k[i]) != c.kayit.as_ref().map(|k| &k[i])) { self.soru = None; }
        (self.kayit, self.adlar, self.not) = (c.kayit, c.adlar, c.not);
    }
    pub fn kimlikler(&self) -> Vec<String> { let mut l: Vec<String> = self.adlar.keys().cloned().collect(); l.sort(); l }

    fn kart(&self, i: usize) -> D2D_RECT_F { let x = self.x + i as f32 * (KE + ARA); dik(x, self.y, x + KE, self.y + KB) }
    /// Üstteki önce
    pub fn alanlar(&self) -> Vec<(D2D_RECT_F, Kim)> {
        let mut l = vec![];
        let Some(kayit) = &self.kayit else { return l };
        if let Some((i, _)) = self.soru {
            let r = self.kart(i);
            let (o, y) = ((r.left + r.right) / 2.0, r.top + 84.0);
            l.push((dik(o - 84.0, y, o - 4.0, y + 34.0), Kim::Evet));
            l.push((dik(o + 4.0, y, o + 84.0, y + 34.0), Kim::Hayir));
        }
        for i in 0..YUVA {
            let r = self.kart(i);
            if !kayit[i].is_empty() && self.soru.is_none_or(|s| s.0 != i) {
                l.push((dik(r.right - 38.0, r.top + 8.0, r.right - 8.0, r.top + 38.0), Kim::Sil(i)));
                l.push((dik(r.right - 72.0, r.top + 8.0, r.right - 42.0, r.top + 38.0), Kim::Yenile(i)));
            }
            l.push((r, Kim::Kart(i)));
        }
        l
    }
    pub fn yap(&mut self, k: Kim) -> Is {
        if self.bekler { return Is::Yok; }
        let Some(kayit) = &self.kayit else { return Is::Yok };
        self.not = None;
        let is = match k {
            // soru sorarken kartın boş yerine basmak bir şey açmaz
            Kim::Kart(i) if self.soru.is_some_and(|s| s.0 == i) => return Is::Yok,
            Kim::Kart(i) if kayit[i].is_empty() => Is::Kaydet(i, vec![]),
            Kim::Kart(i) => Is::Ac(kayit[i].clone()),
            Kim::Yenile(i) | Kim::Sil(i) => { self.soru = Some((i, matches!(k, Kim::Sil(_)))); return Is::Yok }
            Kim::Evet => match self.soru { Some((i, true)) => Is::Sil(i, kayit[i].clone()), Some((i, false)) => Is::Kaydet(i, kayit[i].clone()), None => Is::Yok },
            Kim::Hayir => Is::Yok,
        };
        self.soru = None;
        self.bekler = matches!(is, Is::Kaydet(..) | Is::Sil(..));
        is
    }
    /// Açık soru varsa kapatır
    pub fn vazgec(&mut self) -> bool { self.soru.take().is_some() }
    /// Başka karta geçince soru kapanır: Enter gözün önündeki kart içindir
    pub fn gez(&mut self, d: isize) {
        let yeni = self.secili.map_or(if d > 0 { 0 } else { YUVA - 1 }, |i| (i as isize + d).clamp(0, YUVA as isize - 1) as usize);
        if self.soru.is_some_and(|s| s.0 != yeni) { self.soru = None; }
        self.secili = Some(yeni);
    }
    /// Enter: sorunun cevabı ya da seçili kart
    pub fn sec(&mut self) -> Is { if self.soru.is_some() { self.yap(Kim::Evet) } else { self.secili.map_or(Is::Yok, |i| self.yap(Kim::Kart(i))) } }
    pub fn sil_sor(&mut self) { if !self.bekler && let Some(i) = self.secili && self.kayit.as_ref().is_some_and(|k| !k[i].is_empty()) { self.soru = Some((i, true)); } }

    pub fn ciz(&self, k: &Kalem, sicak: Option<Kim>, simge: &HashMap<String, Option<ID2D1Bitmap1>>) -> Result<()> {
        let t = tema();
        if self.okunamadi {
            let (sol, sag, y) = (self.kart(0).left, self.kart(YUVA - 1).right, self.y + KB / 2.0);
            return k.yazi(dil::c("Düzenler şu an okunamadı"), dik(sol, y - 14.0, sag, y + 14.0), 13.5, 500, Hiza::Orta, silik());
        }
        // birkaç an sürer: kartların yeri şimdiden durur
        let Some(kayit) = &self.kayit else {
            return (0..YUVA).try_for_each(|i| k.cerceve(self.kart(i), KOSE, 1.0, t.ortu, 0.13));
        };
        let ilk_bos = kayit.iter().position(|d| d.is_empty());
        for (i, d) in kayit.iter().enumerate() {
            let r = self.kart(i);
            let not = self.not.filter(|n| n.0 == i).map(|n| n.1);
            let uste = self.secili == Some(i) || matches!(sicak, Some(Kim::Kart(j) | Kim::Yenile(j) | Kim::Sil(j)) if j == i);
            if d.is_empty() {
                if uste { k.kutu(r, KOSE, t.ortu, 0.06)?; }
                k.cerceve(r, KOSE, 1.0, t.ortu, if uste { 0.22 } else { 0.13 })?;
                let (o, y) = ((r.left + r.right) / 2.0, r.top + 52.0);
                k.kutu(dik(o - 17.0, y, o + 17.0, y + 34.0), 17.0, t.ortu, if uste { 0.14 } else { 0.08 })?;
                k.ikon("\u{E710}", dik(o - 17.0, y, o + 17.0, y + 34.0), 13.0, if uste { murekkep() } else { silik() })?;
                let s = if let Some(n) = not { n } else if uste || ilk_bos == Some(i) { dil::c("Şimdikini kaydet") } else { "" };
                k.yazi(s, dik(r.left + 8.0, y + 44.0, r.right - 8.0, y + 66.0), 13.0, 500, Hiza::Orta, if uste { murekkep() } else { silik() })?;
                continue;
            }
            k.kutu(r, KOSE, t.ortu, if uste { 0.10 } else { 0.055 })?;
            if self.soru.is_some_and(|s| s.0 == i) { self.sor(k, r, sicak)?; continue; }
            self.resim(k, d, dik(r.left + 12.0, r.top + 12.0, r.right - 12.0, r.top + 116.0), simge)?;
            let mut ad: Vec<&str> = vec![];
            for y in d { let a = self.adlar.get(&y.kimlik).map_or("", |a| a.as_str()); if !a.is_empty() && !ad.contains(&a) { ad.push(a); } }
            k.yazi(&ad.join(", "), dik(r.left + 14.0, r.top + 123.0, r.right - 14.0, r.top + 143.0), 13.0, 500, Hiza::Sol, murekkep())?;
            k.yazi(&not.map_or_else(|| dil::d("{0} pencere", &[&d.len()]), str::to_string), dik(r.left + 14.0, r.top + 141.0, r.right - 14.0, r.top + 160.0), 12.0, 400, Hiza::Sol, silik())?;
            if !uste { continue; }
            for (r, kim) in self.alanlar() {
                let ikon = match kim { Kim::Yenile(j) if j == i => "\u{E74E}", Kim::Sil(j) if j == i => "\u{E74D}", _ => continue };
                let ustunde = sicak == Some(kim);
                k.kutu(r, 9.0, t.zemin, 0.94)?;
                k.kutu(r, 9.0, t.ortu, if ustunde { 0.22 } else { 0.10 })?;
                k.ikon(ikon, r, 13.5, if ustunde { murekkep() } else { silik() })?;
            }
        }
        Ok(())
    }
    /// Kartın yerinde iki düğmeli kısa soru
    fn sor(&self, k: &Kalem, r: D2D_RECT_F, sicak: Option<Kim>) -> Result<()> {
        let sil = self.soru.is_some_and(|s| s.1);
        let t = tema();
        k.yazi(if sil { dil::c("Bu düzen silinsin mi?") } else { dil::c("Şimdikiyle değişsin mi?") }, dik(r.left + 8.0, r.top + 44.0, r.right - 8.0, r.top + 68.0), 13.5, 600, Hiza::Orta, murekkep())?;
        for (r, kim) in self.alanlar() {
            let u = sicak == Some(kim);
            match kim {
                Kim::Evet => { k.kutu(r, 11.0, t.vurgu, if u { 1.0 } else { 0.9 })?; k.yazi(if sil { dil::c("Sil") } else { dil::c("Değiştir") }, r, 13.0, 600, Hiza::Orta, renk(t.ust, 1.0))?; }
                Kim::Hayir => { k.kutu(r, 11.0, t.ortu, if u { 0.18 } else { 0.10 })?; k.yazi(dil::c("Vazgeç"), r, 13.0, 500, Hiza::Orta, murekkep())?; }
                _ => {}
            }
        }
        Ok(())
    }
    /// Düzenin küçük resmi: ekranlar gerçekteki gibi yan yana, pencereler yerli yerinde ve simgeleriyle
    fn resim(&self, k: &Kalem, d: &Duzen, r: D2D_RECT_F, simge: &HashMap<String, Option<ID2D1Bitmap1>>) -> Result<()> {
        let t = tema();
        let l = masa(&self.ekranlar, d);
        let kose = l.iter().fold(None::<RECT>, |a, (_, e)| Some(a.map_or(*e, |a| RECT { left: a.left.min(e.left), top: a.top.min(e.top), right: a.right.max(e.right), bottom: a.bottom.max(e.bottom) })));
        let Some(b) = kose else { return Ok(()) };
        let (en, boy) = ((b.right - b.left).max(1) as f32, (b.bottom - b.top).max(1) as f32);
        let o = ((r.right - r.left) / en).min((r.bottom - r.top) / boy);
        let (x0, y0) = ((r.left + r.right - en * o) / 2.0, (r.top + r.bottom - boy * o) / 2.0);
        // kenarlar ekran noktasına oturur, çizgiler bulanmaz
        let tam = |v: f32| (v * k.s).round() / k.s;
        for (ad, e) in &l {
            let (sol, ust) = (x0 + (e.left - b.left) as f32 * o, y0 + (e.top - b.top) as f32 * o);
            let e = dik(tam(sol + 1.0), tam(ust + 1.0), tam(sol + (e.right - e.left) as f32 * o - 1.0), tam(ust + (e.bottom - e.top) as f32 * o - 1.0));
            k.kutu(e, 5.0, t.zemin, 0.55)?;
            k.kirp(Some(e));
            // arkadakinden öndekine
            let c: Result<()> = d.iter().rev().filter(|y| y.ekran == *ad).try_for_each(|y| {
                let (ox, oy) = ((e.right - e.left) / y.alan.0 as f32, (e.bottom - e.top) / y.alan.1 as f32);
                let p = if y.buyuk { e } else { dik((e.left + y.r[0] as f32 * ox).max(e.left), (e.top + y.r[1] as f32 * oy).max(e.top), (e.left + (y.r[0] + y.r[2]) as f32 * ox).min(e.right), (e.top + (y.r[1] + y.r[3]) as f32 * oy).min(e.bottom)) };
                let p = dik(tam(p.left + 1.0), tam(p.top + 1.0), tam(p.right - 1.0), tam(p.bottom - 1.0));
                let (en, boy) = (p.right - p.left, p.bottom - p.top);
                if en < 4.0 || boy < 4.0 { return Ok(()); }
                k.kutu(p, 4.0, t.zemin, 1.0)?;
                k.kutu(p, 4.0, t.ortu, 0.15)?;
                k.cerceve(p, 4.0, 1.0, t.ortu, 0.20)?;
                let n = (en.min(boy) * 0.62).clamp(8.0, 22.0).round();
                let (x, y_) = (tam((p.left + p.right - n) / 2.0), tam((p.top + p.bottom - n) / 2.0));
                if let Some(Some(s)) = simge.get(&y.kimlik) { k.resim(s, dik(x, y_, x + n, y_ + n)); }
                Ok(())
            });
            k.kirp(None);
            c?;
            k.cerceve(e, 5.0, 1.0, t.ortu, 0.24)?;
        }
        Ok(())
    }
}
/// Bağlı ekranlar; düzende olup artık bağlı olmayan ekran sağa eklenir
fn masa(ekranlar: &[(String, RECT)], d: &Duzen) -> Vec<(String, RECT)> {
    let mut l = ekranlar.to_vec();
    for y in d {
        if l.iter().any(|e| e.0 == y.ekran) { continue; }
        let (x, t) = (l.iter().map(|e| e.1.right).max().unwrap_or(0), l.first().map_or(0, |e| e.1.top));
        l.push((y.ekran.clone(), RECT { left: x, top: t, right: x + y.alan.0, bottom: t + y.alan.1 }));
    }
    l
}

#[test]
fn eksik_ekran_eklenir() {
    let r = |l, t, r, b| RECT { left: l, top: t, right: r, bottom: b };
    let y = |e: &str| crate::duzen::Yer { kimlik: "a".into(), ekran: e.into(), alan: (1080, 1900), r: [0, 0, 10, 10], buyuk: false };
    let l = masa(&[("A".into(), r(0, 0, 1920, 1032))], &vec![y("A"), y("B"), y("B")]);
    assert_eq!(l, [("A".into(), r(0, 0, 1920, 1032)), ("B".into(), r(1920, 0, 3000, 1900))]);
}
#[test]
fn kartlar() {
    let y = crate::duzen::Yer { kimlik: "a".into(), ekran: "A".into(), alan: (100, 100), r: [0, 0, 10, 10], buyuk: false };
    let dolu: Kayitlar = [vec![y.clone()], vec![], vec![]];
    let cevap = |not| Cevap { kayit: Some(dolu.clone()), adlar: HashMap::new(), not };
    let mut d = Duzenler { kayit: None, okunamadi: false, bekler: true, ekranlar: vec![], adlar: HashMap::new(), soru: None, not: None, secili: None, x: 18.0, y: 112.0 };
    // dosya gelmeden hiçbir şey seçilemez
    assert!(d.alanlar().is_empty() && matches!(d.yap(Kim::Kart(0)), Is::Yok));
    d.geldi(cevap(None));
    // dolu kart açılır, boş kart kaydeder; iş bitmeden ikincisi istenmez
    assert!(matches!(d.yap(Kim::Kart(0)), Is::Ac(a) if a == [y.clone()]) && matches!(d.yap(Kim::Kart(2)), Is::Kaydet(2, e) if e.is_empty()) && matches!(d.yap(Kim::Kart(2)), Is::Yok));
    d.geldi(cevap(Some((2, "Kaydedilecek pencere yok"))));
    // üstüne yazmak ve silmek önce sorar
    assert!(matches!(d.yap(Kim::Yenile(0)), Is::Yok) && matches!(d.yap(Kim::Kart(0)), Is::Yok) && matches!(d.yap(Kim::Evet), Is::Kaydet(0, e) if e == [y.clone()]));
    d.geldi(cevap(None));
    assert!(matches!(d.yap(Kim::Sil(0)), Is::Yok) && matches!(d.yap(Kim::Hayir), Is::Yok) && matches!(d.yap(Kim::Evet), Is::Yok));
    d.gez(1); d.sil_sor();
    assert!(d.vazgec() && !d.vazgec());
    // başka karta geçince soru kapanır, Enter öbür kartı silmez
    d.sil_sor(); d.gez(1);
    assert!(d.secili == Some(1) && matches!(d.sec(), Is::Kaydet(1, _)));
    d.geldi(cevap(None));
    d.gez(-1); d.sil_sor();
    assert!(matches!(d.sec(), Is::Sil(0, _)));
    // sorarken kart değişirse soru kapanır
    d.geldi(cevap(None)); d.yap(Kim::Sil(0)); d.geldi(cevap(None));
    assert!(d.soru.is_some());
    d.geldi(Cevap { kayit: Some([vec![y.clone(), y.clone()], vec![], vec![]]), adlar: HashMap::new(), not: None });
    assert!(d.soru.is_none());
    // okunamayan dosyanın üstüne yazılmaz
    d.geldi(Cevap { kayit: None, adlar: HashMap::new(), not: None });
    assert!(d.alanlar().is_empty() && matches!(d.sec(), Is::Yok) && matches!(d.yap(Kim::Kart(1)), Is::Yok));
}

/// Elle: sayfayı bellekte çizip resmini yazar. PERVAZ_RESIM klasörü gösterir.
#[test]
#[ignore]
fn duzen_resmi() {
    let kl = std::env::var("PERVAZ_RESIM").unwrap();
    let c = Cizer::yeni().unwrap();
    let y = |k: &str, e: &str, alan, r, buyuk| crate::duzen::Yer { kimlik: k.into(), ekran: e.into(), alan, r, buyuk };
    let (a, b) = ((1920, 1021), (1080, 1861));
    let (not, hes, boya, res) = ("Microsoft.WindowsNotepad_8wekyb3d8bbwe!App", "Microsoft.WindowsCalculator_8wekyb3d8bbwe!App", "Microsoft.Paint_8wekyb3d8bbwe!App", "Microsoft.Windows.Photos_8wekyb3d8bbwe!App");
    let bir = vec![y(not, "A", a, [-7, 0, 974, 1028], false), y(hes, "A", a, [953, 0, 974, 1028], false), y(boya, "B", b, [0, 0, 1080, 1861], true)];
    let iki = vec![y(hes, "A", a, [1240, 300, 560, 620], false), y(res, "A", a, [0, 0, 1920, 1021], true), y(not, "B", b, [60, 80, 960, 760], false), y(boya, "B", b, [60, 900, 960, 860], false)];
    for t in [1, 6, 9] {
        tema_sec(t);
        for (n, s) in [(0, 1.0f32), (1, 1.0), (2, 1.0), (3, 1.0), (1, 1.5)] {
            let kayit = match n { 0 => Default::default(), 3 => [bir.clone(), iki.clone(), bir.clone()], _ => [bir.clone(), iki.clone(), vec![]] };
            let mut d = Duzenler::yeni(18.0, 18.0);
            let kayit: Kayitlar = kayit;
            let adlar = kayit.iter().flatten().map(|y| (y.kimlik.clone(), crate::duzen::ad(&y.kimlik))).collect();
            d.geldi(Cevap { kayit: Some(kayit), adlar, not: None });
            d.ekranlar = vec![("A".into(), RECT { left: 0, top: 0, right: 1920, bottom: 1021 }), ("B".into(), RECT { left: 1920, top: 0, right: 3000, bottom: 1861 })];
            if n >= 2 { d.soru = Some((n - 2, n == 3)); }
            let simge: HashMap<_, _> = d.kimlikler().into_iter().map(|k| { let r = crate::pencereler::simge(&k).ok().and_then(|r| c.simge(&r).ok()); (k, r) }).collect();
            let (en, boy) = ((652.0 * s) as u32, ((KB + 36.0) * s) as u32);
            let v = c.bellekte(en, boy, |dc| {
                let k = Kalem { dc, c: &c, s, ayna: 0.0 };
                k.kutu(dik(0.0, 0.0, 652.0, KB + 36.0), 0.0, tema().zemin, 1.0)?;
                d.ciz(&k, [Some(Kim::Kart(2)), Some(Kim::Yenile(1)), Some(Kim::Evet), Some(Kim::Hayir)][n], &simge)
            }).unwrap();
            std::fs::write(format!("{kl}/d-{t}-{n}-{s}-{en}x{boy}.raw"), v).unwrap();
        }
    }
}
