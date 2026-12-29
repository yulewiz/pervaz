// Hareketli temalar: çubuğun içinde yaşayan küçük manzaralar. Resimleri Blender'da çizilip sahne.bin'e konur (sahne klasörü).
// Hareketi Windows'un birleştiricisi yürütür: her şey tek bir saate (t) bağlı ifadelerdir, bizim tarafımızda işlemci harcanmaz.
// Uzunluk birimi manzaranındır: çubuğun boyu 70 birim, manzara 2880 x 100 birim. x ortadan, z alttan ölçülür.
use crate::cizim::*;
use crate::fitil::{Zar, srgb};
use crate::pencereler::Resim;
use std::collections::HashMap;
use std::f32::consts::TAU;
use std::io::{Read, Seek, SeekFrom};
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering::SeqCst};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant};
use windows::UI::Composition::*;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Storage::Compression::*;
use windows::Win32::UI::WindowsAndMessaging::PostMessageW;
use windows::core::{HSTRING, Interface, Result};
use windows_numerics::Vector3;

const EN: f32 = 2880.0;
/// Saat bu kadar saniyede başa döner. Bütün hareketlerin süresi bunun tam bölenidir, dönüşte hiçbir şey sıçramaz.
const DEVIR: f32 = 1800.0;

// ---------- dosya ----------
struct Baslik { ad: String, en: usize, boy: usize, n: usize, kanal: usize, pk: f32, yer: u64, uz: usize }
struct Paket { f: std::fs::File, l: Vec<Baslik> }
impl Paket {
    fn ac() -> Option<Self> {
        let mut f = std::fs::File::open(std::env::current_exe().ok()?.with_file_name("sahne.bin")).ok()?;
        let mut b = [0u8; 8];
        f.read_exact(&mut b).ok()?;
        let n = u32::from_le_bytes([b[4], b[5], b[6], b[7]]) as usize;
        if &b[..4] != b"SHN1" || n > 200 { return None; }
        let bas = 8 + 30 * n as u64;
        let mut l = vec![];
        for _ in 0..n {
            let mut k = [0u8; 30];
            f.read_exact(&mut k).ok()?;
            let u16_ = |i: usize| u16::from_le_bytes([k[i], k[i + 1]]) as usize;
            let u32_ = |i: usize| u32::from_le_bytes([k[i], k[i + 1], k[i + 2], k[i + 3]]);
            let b = Baslik { ad: String::from_utf8_lossy(&k[..10]).trim_end_matches('\0').into(), en: u16_(10), boy: u16_(12), n: u16_(14), kanal: u16_(16), pk: f32::from_bits(u32_(18)), yer: bas + u32_(22) as u64, uz: u32_(26) as usize };
            if b.n == 0 || b.boy % b.n != 0 || !(3..=4).contains(&b.kanal) || b.pk <= 0.0 { return None; }
            l.push(b);
        }
        Some(Self { f, l })
    }
    /// Kanal kanal açılmış resim; renk karekök kodludur
    fn oku(&mut self, ad: &str) -> Option<(usize, Vec<u8>)> {
        let i = self.l.iter().position(|b| b.ad == ad)?;
        let k = &self.l[i];
        self.f.seek(SeekFrom::Start(k.yer)).ok()?;
        let mut b = vec![0u8; k.uz];
        self.f.read_exact(&mut b).ok()?;
        let mut v = vec![0u8; k.en * k.boy * k.kanal];
        unsafe {
            let mut h = DECOMPRESSOR_HANDLE::default();
            CreateDecompressor(COMPRESS_ALGORITHM_LZMS, None, &mut h).ok()?;
            let r = Decompress(h, Some(b.as_ptr() as _), b.len(), Some(v.as_mut_ptr() as _), v.len(), None);
            let _ = CloseDecompressor(h);
            r.ok()?;
        }
        for s in v.chunks_exact_mut(k.en) { for x in 1..s.len() { s[x] = s[x].wrapping_add(s[x - 1]); } }
        Some((i, v))
    }
}
/// Ayar sayfasındaki küçük resim
pub fn kart(kod: &str) -> Option<Resim> {
    let mut p = Paket::ac()?;
    let (i, v) = p.oku(&format!("k_{kod}"))?;
    let k = &p.l[i];
    Some(boya(k, &v, k.en, k.boy, 1.0, 1.0, 0.0))
}

/// Küçültme ağırlıkları (Lanczos). Kenarda taşan pay kalanlara dağıtılır.
fn agirliklar(kaynak: usize, hedef: usize, oran: f32, kay: f32) -> Vec<(usize, Vec<f32>)> {
    let q = oran.max(1.0);
    let sinc = |x: f32| if x.abs() < 1e-5 { 1.0 } else { (std::f32::consts::PI * x).sin() / (std::f32::consts::PI * x) };
    (0..hedef).map(|i| {
        let m = (i as f32 + 0.5 + kay) * oran;
        let a = ((m - 2.0 * q).floor().max(0.0) as usize).min(kaynak - 1);
        let b = ((m + 2.0 * q).ceil().max(0.0) as usize).clamp(a + 1, kaynak);
        let mut w: Vec<f32> = (a..b).map(|j| { let x = (j as f32 + 0.5 - m) / q; if x.abs() < 2.0 { sinc(x) * sinc(x / 2.0) } else { 0.0 } }).collect();
        let t: f32 = w.iter().sum();
        if t.abs() > 1e-4 { w.iter_mut().for_each(|x| *x /= t); } else { w.fill(0.0); w[0] = 1.0; }
        (a, w)
    }).collect()
}
/// Her kareyi `en` x `boy` noktaya küçültür, alt alta dizer. Koyu geçişler basamaklanmasın diye yuvarlama serpiştirilir.
fn boya(k: &Baslik, v: &[u8], en: usize, boy: usize, ox: f32, oy: f32, kay: f32) -> Resim {
    // küçük ve kısa görünen parçalar sönük kalmasın
    let guc = match &*k.ad { a if a.starts_with("yaprak") => 1.9, a if a.starts_with("simsek") => 2.4, a if a.starts_with("parla") => 1.5, _ => 1.0 };
    let (kn, kb, alan) = (k.kanal, k.boy / k.n, k.en * k.boy);
    let (wx, wy) = (agirliklar(k.en, en, ox, kay), agirliklar(kb, boy, oy, 0.0));
    let kare: Vec<f32> = (0..256).map(|i| guc * (i as f32 / 255.0).powi(2)).collect();
    let duz: Vec<f32> = (0..256).map(|i| i as f32 / 255.0).collect();
    let kod: Vec<f32> = (0..4097).map(|i| srgb(i as f32 / 4096.0) * 255.0).collect();
    let cev = |x: f32| { let x = x.clamp(0.0, 1.0) * 4096.0; let i = (x as usize).min(4095); kod[i] + (kod[i + 1] - kod[i]) * (x - i as f32) };
    // örtüsü olmayan parça yalnız ışık ekler
    let isik = kn == 4 && v[3 * alan..].iter().all(|x| *x == 0);
    let mut cikti = vec![0u8; en * boy * k.n * 4];
    let mut ara = vec![0f32; en * kb * kn];
    let mut sat = vec![0f32; en * kn];
    let mut z = 0x9e37_79b9u32;
    for f in 0..k.n {
        for y in 0..kb {
            for c in 0..kn {
                let s = &v[c * alan + (f * kb + y) * k.en..][..k.en];
                let t = if c == 3 { &duz } else { &kare };
                for (x, (a, w)) in wx.iter().enumerate() { ara[(y * en + x) * kn + c] = w.iter().zip(&s[*a..]).map(|(w, v)| w * t[*v as usize]).sum(); }
            }
        }
        for (y, (a, w)) in wy.iter().enumerate() {
            sat.fill(0.0);
            for (j, w) in w.iter().enumerate() { for (h, v) in sat.iter_mut().zip(&ara[(a + j) * en * kn..][..en * kn]) { *h += w * v; } }
            for x in 0..en {
                let p = &sat[x * kn..][..kn];
                let al = if kn == 3 { 1.0 } else if isik { 0.0 } else { p[3].clamp(0.0, 1.0) };
                if al <= 0.002 && (!isik || p.iter().all(|v| *v < 0.0002)) { continue; }
                z ^= z << 13; z ^= z >> 17; z ^= z << 5;
                let r = (z >> 8) as f32 / 16_777_216.0;
                let c = ((f * boy + y) * en + x) * 4;
                for i in 0..3 { let q = if isik { cev(p[i]) } else { cev(p[i] / al) * al }; cikti[c + 2 - i] = (q + r).min(255.0) as u8; }
                cikti[c + 3] = (al * 255.0 + 0.5) as u8;
            }
        }
    }
    Resim { en: en as u32, boy: (boy * k.n) as u32, veri: cikti }
}

/// Hazır resim: bir karesinin boyu, kaç kare
struct Parca { ad: &'static str, resim: Resim, boy: f32, n: usize }
/// `u`: bir birimin ekrandaki noktası; `gor`: manzaranın gereken eni, nokta
fn pisir(p: &mut Paket, ad: &'static str, u: f32, gor: f32) -> Option<Parca> {
    let (i, v) = p.oku(ad)?;
    let k = &p.l[i];
    let o = k.pk / u;
    let boy = ((k.boy / k.n) as f32 / o).round().max(1.0);
    let oy = (k.boy / k.n) as f32 / boy;
    // gökyüzü tek sütundan boyanır
    if k.en <= 16 { return Some(Parca { ad, resim: boya(k, &v, 512, boy as usize, 0.001, oy, 0.0), boy, n: 1 }); }
    let tam = (k.en as f32 / o / 2.0).round() * 2.0;
    let en = if k.en as f32 / k.pk >= EN && gor < tam { (gor / 2.0).ceil() * 2.0 } else { tam.max(1.0) };
    let ox = k.en as f32 / tam.max(1.0);
    Some(Parca { ad, resim: boya(k, &v, en as usize, boy as usize, ox, oy, (tam - en) / 2.0), boy, n: k.n })
}

/// Sahnede kullanılan resimler. Hareket kapalıyken yalnız durağan olanlar yüklenir.
fn parcalar(kod: &str, canli: bool) -> &'static [&'static str] {
    match (kod, canli) {
        ("kiyi", true) => &["gokK", "ay1", "ay0", "hale", "ay", "iz", "bulut1", "bulut2", "pusK", "yildiz", "kayan"],
        ("kiyi", _) => &["gokK", "ay1", "hale", "ay", "iz", "pusK", "yildiz"],
        ("sakura", true) => &["zemin", "dal1", "dal2", "yaprak0", "yaprak1", "yaprak2", "pusP"],
        ("sakura", _) => &["zemin", "dal1", "dal2", "pusP"],
        ("firtina", true) => &["gokF", "tepe", "parla1", "parla2", "parla3", "parla4", "simsek1", "simsek2", "simsek3", "simsek4"],
        ("firtina", _) => &["gokF", "tepe"],
        ("sefer", true) => &["gokS", "arka", "on", "tren", "far", "yildiz", "kayan", "pusS"],
        ("sefer", _) => &["gokS", "arka", "on", "tren", "yildiz", "pusS"],
        _ => &[],
    }
}

struct Is { l: &'static [&'static str], u: f32, gor: f32, sira: u32 }
struct Asci { ver: Sender<Is>, al: Receiver<(u32, Vec<Parca>)>, sira: Arc<AtomicU32> }
impl Asci {
    fn yeni(h: HWND, m: u32) -> Option<Self> {
        let mut p = Paket::ac()?;
        let ((ver, isler), (gonder, al)) = (channel::<Is>(), channel());
        let sira = Arc::new(AtomicU32::new(0));
        let (son, h) = (sira.clone(), h.0 as usize);
        std::thread::spawn(move || {
            for i in isler {
                let bas = Instant::now();
                let mut l = vec![];
                for ad in i.l {
                    // boyut ya da tema bu arada değiştiyse eskisi hazırlanmaz
                    if i.sira != son.load(SeqCst) { break; }
                    match pisir(&mut p, ad, i.u, i.gor) { Some(x) => l.push(x), None => crate::kayit(&format!("sahne parcasi okunamadi: {ad}")) }
                }
                if i.sira != son.load(SeqCst) { continue; }
                if crate::olay::DENEME.load(SeqCst) { crate::kayit(&format!("sahne: {} parca {} ms, {} KB", l.len(), bas.elapsed().as_millis(), l.iter().map(|x| x.resim.veri.len()).sum::<usize>() / 1024)); }
                if gonder.send((i.sira, l)).is_err() { return; }
                unsafe { let _ = PostMessageW(Some(HWND(h as _)), m, WPARAM(0), LPARAM(0)); }
            }
        });
        Some(Self { ver, al, sira })
    }
}

// ---------- kurulum ----------
/// Çubuğun o anki hâli; ölçüler ekran noktası, çubuk penceresinin içinde
#[derive(Clone, PartialEq, Debug)]
pub struct Yerlesim {
    pub mon: f32,
    /// sol, üst, en, boy, köşe
    pub cubuk: (f32, f32, f32, f32, f32),
    /// üst ve alt kenarı
    pub serit: (f32, f32),
    pub yapisik: bool,
    /// uygulamaların başladığı ve bittiği yer; sağ bölümün başı
    pub simge: (f32, f32),
    pub saat: f32,
    /// ayın görünebileceği boşluklar: kısa çubukta simgelerin arası
    pub ay: Vec<f32>,
}
#[derive(Clone)]
struct Firca { f: CompositionSurfaceBrush, en: f32, boy: f32, n: usize }

pub struct Sahne {
    asci: Asci,
    pub kod: &'static str,
    /// 0 durgun, 1 sakin, 2 canlı
    pub canli: i32,
    u: f32,
    istenen: (f32, f32),
    pub kutu: ContainerVisual,
    kirpma: RectangleClip,
    /// manzaranın orta altı buranın sıfır noktasıdır; `tasan` çubuğun kenarından taşabilir
    dunya: ContainerVisual,
    tasan: ContainerVisual,
    kenar: SpriteVisual,
    cizgi: SpriteVisual,
    perde: [SpriteVisual; 2],
    saat: CompositionPropertySet,
    /// hiç durmadan akan ham saat; `saat.t` onu basamaklayarak izler
    ham: CompositionPropertySet,
    fircalar: HashMap<&'static str, Firca>,
    yer: Option<Yerlesim>,
    gecis: Instant,
    zar: Zar,
    durdu: bool,
    hiz: f32,
    /// ay ile birlikte yer değiştirenler: parça ve ay ortasına göre sol üst köşesi
    ay: Vec<(Visual, f32, f32)>,
    ay_x: f32,
    dallar: Vec<(SpriteVisual, bool)>,
    /// ufuktaki yeri ve ışığıyla dört şimşek
    simsek: Vec<(f32, SpriteVisual, SpriteVisual)>,
    kayan: Option<SpriteVisual>,
    tren: Option<(ContainerVisual, f32)>,
    esinti: Option<CompositionPropertySet>,
    /// ifadelerin baktığı ara değerler; bırakılırsa ifade durur
    tut: Vec<CompositionPropertySet>,
    /// dağların tepe çizgisi, her noktanın birim yüksekliği; ay alçak yerin üstünde durur
    ufuk: Vec<f32>,
    yon: bool,
    /// tema yeni seçildi, ilk anı daha oynamadı
    ilk: bool,
}

fn h(s: &str) -> HSTRING { HSTRING::from(s) }
/// Süreyi devrin tam bölenine yuvarlar.
fn tam(sn: f32) -> (f32, f32) { let k = (DEVIR / sn).round().max(1.0); (DEVIR / k, k) }
fn acisal(sn: f32) -> f32 { TAU / tam(sn).0 }

impl Sahne {
    pub fn yeni(c: &Cizer, pencere: HWND, m: u32) -> Option<Self> {
        let asci = Asci::yeni(pencere, m)?;
        Self::kaplar(c, asci).ok()
    }
    fn kaplar(c: &Cizer, asci: Asci) -> Result<Self> {
        let k = &c.comp;
        let (kutu, ic, dunya, tasan) = (k.CreateContainerVisual()?, k.CreateContainerVisual()?, k.CreateContainerVisual()?, k.CreateContainerVisual()?);
        let kirpma = k.CreateRectangleClip()?;
        ic.SetClip(&kirpma)?;
        let bos = c.duz(0, 0.0)?;
        let yap = || c.parca(&bos, 0.0, 0.0, 1.0, 1.0);
        let (kenar, cizgi, perde) = (yap()?, yap()?, [yap()?, yap()?]);
        ic.Children()?.InsertAtTop(&dunya)?;
        for v in &perde { ic.Children()?.InsertAtTop(v)?; }
        for v in [ic.cast::<Visual>()?, tasan.cast()?, kenar.cast()?, cizgi.cast()?] { kutu.Children()?.InsertAtTop(&v)?; }
        let saat = k.CreatePropertySet()?;
        let ham = k.CreatePropertySet()?;
        ham.InsertScalar(&h("t"), 0.0)?;
        for (a, v) in [("t", 0.0), ("ruz", 0.0), ("x0", 0.0), ("en", 0.0), ("adet", 0.0), ("ay", 0.0)] { saat.InsertScalar(&h(a), v)?; }
        Ok(Self { asci, kod: "", canli: 0, u: 0.0, istenen: (0.0, 0.0), kutu, kirpma, dunya, tasan, kenar, cizgi, perde, saat, ham, fircalar: HashMap::new(), yer: None, gecis: Instant::now(), zar: Zar::default(), durdu: false, hiz: 1.0, ay: vec![], ay_x: 0.0, dallar: vec![], simsek: vec![], kayan: None, tren: None, esinti: None, tut: vec![], ufuk: vec![], yon: false, ilk: true })
    }

    /// Tema, boyut ya da hareket ayarı değişti. Yeni resimler gelene kadar eskisi uzatılarak gösterilir.
    pub fn giydir(&mut self, c: &Cizer, kod: &'static str, canli: i32, s: f32, kose: f32, mon: f32) -> Result<()> {
        let r = kose * s;
        self.kenar.SetBrush(&Cam::kenar_fircasi(c, s, r)?)?;
        self.cizgi.SetBrush(&c.duz(tema().ortu, 0.08)?)?;
        for (v, guc) in self.perde.iter().zip([0.42, 0.80]) { v.SetBrush(&perde_yap(c, s, guc)?)?; }
        self.yer = None;
        let gor = mon + 8.0 * s + if kod == "firtina" { 260.0 * s } else { 0.0 };
        if kod != self.kod { self.bosalt()?; }
        else if self.u > 0.0 { for v in [&self.dunya, &self.tasan] { v.SetScale(olcek(s / self.u))?; } }
        if kod == self.kod && canli == self.canli && self.istenen == (s, gor) { return Ok(()); }
        (self.kod, self.canli, self.istenen) = (kod, canli, (s, gor));
        let sira = self.asci.sira.fetch_add(1, SeqCst) + 1;
        let _ = self.asci.ver.send(Is { l: parcalar(kod, canli > 0), u: s, gor, sira });
        Ok(())
    }
    fn bosalt(&mut self) -> Result<()> {
        for v in [&self.dunya, &self.tasan] { v.Children()?.RemoveAll()?; v.SetScale(olcek(1.0))?; }
        self.fircalar.clear();
        self.ay.clear(); self.dallar.clear(); self.simsek.clear(); self.tut.clear(); self.ufuk.clear();
        (self.kayan, self.tren, self.esinti) = (None, None, None);
        self.ilk = true;
        Ok(())
    }

    /// Resimler hazır: sahne kurulur, yavaşça belirir. Bir şey geldiyse doğru döner.
    pub fn geldi(&mut self, c: &Cizer) -> Result<bool> {
        let mut yeni = None;
        while let Ok((s, l)) = self.asci.al.try_recv() { if s == self.asci.sira.load(SeqCst) { yeni = Some(l); } }
        let Some(l) = yeni else { return Ok(false) };
        let ilk = self.fircalar.is_empty();
        self.bosalt()?;
        self.u = self.istenen.0;
        for p in l {
            if p.ad == "ay1" {
                let (e, u) = (p.resim.en as usize, self.u);
                self.ufuk = (0..e).map(|x| (0..p.boy as usize).find(|y| p.resim.veri[(y * e + x) * 4 + 3] > 128).map_or(0.0, |y| (p.boy - y as f32) / u)).collect();
            }
            let b = c.bitmap(&p.resim)?;
            let (e, y) = (p.resim.en as f32, p.resim.boy as f32);
            let f = c.yuzey(e, y, |dc| unsafe { dc.DrawBitmap(&b, Some(&dik(0.0, 0.0, e, y)), 1.0, D2D1_INTERPOLATION_MODE_NEAREST_NEIGHBOR, None, None); Ok(()) })?;
            sabitle(&f)?;
            self.fircalar.insert(p.ad, Firca { f, en: e, boy: p.boy, n: p.n });
        }
        match self.kod { "kiyi" => self.kiyi(c)?, "sakura" => self.sakura(c)?, "firtina" => self.firtina(c)?, "sefer" => self.sefer(c)?, _ => {} }
        self.saati_kur(c)?;
        self.yer = None;
        if ilk {
            let a = c.comp.CreateScalarKeyFrameAnimation()?;
            a.InsertKeyFrame(0.0, 0.0)?; a.InsertKeyFrame(1.0, 1.0)?;
            a.SetDuration(sure(420))?;
            for v in [&self.dunya, &self.tasan] { v.StartAnimation(&h("Opacity"), &a)?; }
        }
        Ok(true)
    }
    fn saati_kur(&mut self, c: &Cizer) -> Result<()> {
        if self.canli == 0 { for s in [&self.saat, &self.ham] { s.StopAnimation(&h("t"))?; } self.saat.InsertScalar(&h("t"), 300.0)?; return Ok(()); }
        let a = c.comp.CreateScalarKeyFrameAnimation()?;
        a.InsertKeyFrame(0.0, 0.0)?;
        a.InsertKeyFrameWithEasingFunction(1.0, DEVIR, &c.comp.CreateLinearEasingFunction()?)?;
        a.SetDuration(sure(DEVIR as i64 * 1000))?;
        a.SetIterationBehavior(AnimationIterationBehavior::Forever)?;
        self.ham.StartAnimation(&h("t"), &a)?;
        // saat saniyede 60, yapraklarda 120 kez ilerler: ekran 240 Hz olsa da boşuna çizim yapılmaz.
        // Basamaklı geçişle (StepEasingFunction) denenince bu kadar çok basamakta saat hiç ilerlemedi.
        let i = match self.kod { "firtina" => "k.t", "sakura" => "Floor(k.t * 120) / 120", _ => "Floor(k.t * 60) / 60" };
        let e = c.comp.CreateExpressionAnimationWithExpression(&h(i))?;
        e.SetReferenceParameter(&h("k"), &self.ham)?;
        self.saat.StartAnimation(&h("t"), &e)?;
        let (d, z) = (self.durdu, self.hiz);
        (self.durdu, self.hiz) = (false, 1.0);
        self.hizla(z)?;
        self.dur(d)
    }
    /// Görünmeyen ya da oyun sırasındaki sahne durur; hiçbir şey hesaplanmaz.
    pub fn dur(&mut self, d: bool) -> Result<()> {
        if d == self.durdu || self.canli == 0 { return Ok(()); }
        self.durdu = d;
        if let Ok(k) = self.ham.TryGetAnimationController(&h("t")) { if d { k.Pause()?; } else { k.Resume()?; } }
        if d { self.anlari_kes()?; }
        Ok(())
    }
    /// Fare çubuktayken hareket ağırlaşır. Yağmur aynı hızda yağar.
    pub fn hizla(&mut self, z: f32) -> Result<()> {
        let z = if self.kod == "firtina" { 1.0 } else { z };
        if z == self.hiz || self.canli == 0 { return Ok(()); }
        self.hiz = z;
        if let Ok(k) = self.ham.TryGetAnimationController(&h("t")) { k.SetPlaybackRate(z)?; }
        Ok(())
    }
    fn anlari_kes(&self) -> Result<()> {
        for (_, a, b) in &self.simsek { for v in [a, b] { v.StopAnimation(&h("Opacity"))?; v.SetOpacity(0.0)?; } }
        if let Some(v) = &self.kayan { v.StopAnimation(&h("Opacity"))?; v.SetOpacity(0.0)?; }
        if let Some((v, _)) = &self.tren { v.StopAnimation(&h("Offset.X"))?; v.SetOpacity(0.0)?; }
        Ok(())
    }

    // ---------- yardımcılar ----------
    /// Saate bağlı ifade. `s.t` saniyedir.
    fn bagla(&self, c: &Cizer, v: &impl Interface, alan: &str, ifade: &str) -> Result<()> {
        let a = c.comp.CreateExpressionAnimationWithExpression(&h(ifade))?;
        a.SetReferenceParameter(&h("s"), &self.saat)?;
        v.cast::<CompositionObject>()?.StartAnimation(&h(alan), &a)
    }
    fn firca(&self, ad: &str) -> Option<Firca> { self.fircalar.get(ad).cloned() }
    fn ekle(&self, kap: &ContainerVisual, c: &Cizer, ad: &str, x: f32, z: f32) -> Result<Option<SpriteVisual>> {
        let Some(f) = self.firca(ad) else { return Ok(None) };
        let v = c.parca(&f.f.cast()?, (x * self.u - f.en / 2.0).round(), (-z * self.u - f.boy / 2.0).round(), f.en, f.boy)?;
        kap.Children()?.InsertAtTop(&v)?;
        Ok(Some(v))
    }
    /// Manzaranın kopyaları: ortadaki ve gerekiyorsa iki yanında aynadaki görüntüsü
    fn kopyalar(&self, c: &Cizer, kap: &ContainerVisual) -> Result<Vec<ContainerVisual>> {
        let en = (EN * self.u / 2.0).round() * 2.0;
        let yan = self.istenen.1 > en;
        let mut l = vec![];
        for i in if yan { vec![-1, 1, 0] } else { vec![0] } {
            let k = c.comp.CreateContainerVisual()?;
            k.SetOffset(v3(i as f32 * en, 0.0))?;
            if i != 0 { k.SetScale(Vector3 { X: -1.0, Y: 1.0, Z: 1.0 })?; }
            kap.Children()?.InsertAtTop(&k)?;
            l.push(k);
        }
        Ok(l)
    }
    /// Geniş katman. `su` birimin altındaki satırlar kendi başına salınır: yansımalar suda kırılır.
    fn katman(&self, c: &Cizer, kap: &ContainerVisual, ad: &str, su: f32) -> Result<()> {
        let Some(f) = self.firca(ad) else { return Ok(()) };
        for k in self.kopyalar(c, kap)? {
            let (x, y) = (-(f.en / 2.0).round(), -f.boy);
            k.Children()?.InsertAtTop(&c.parca(&f.f.cast()?, x, y, f.en, f.boy)?)?;
            if su <= 0.0 || self.canli == 0 { continue; }
            let kalin = if self.u < 1.3 { 1.0 } else { (self.u / 0.9).round() };
            let yuzey = f.f.Surface()?;
            let n = (su * self.u / kalin) as i32;
            // aynı evredeki satırlar tek kapta yürür; dalga yakında geniş, ufka doğru dardır
            const EVRE: i32 = 7;
            let mut kap = vec![];
            for i in 0..2 * EVRE {
                let v = c.comp.CreateContainerVisual()?;
                k.Children()?.InsertAtTop(&v)?;
                let (g, f) = (if i < EVRE { 0.62 } else { 1.35 } * self.u, (i % EVRE) as f32 * TAU / EVRE as f32);
                self.bagla(c, &v, "Offset.X", &format!("{g:.4} * Sin(s.t * {:.6} - {f:.4}) * (0.68 + 0.32 * Sin(s.t * {:.6} + {:.4}))", acisal(3.4), acisal(2.1), f * 3.0))?;
                kap.push(v);
            }
            for i in 0..n {
                let r = c.comp.CreateSurfaceBrushWithSurface(&yuzey)?;
                sabitle(&r)?;
                let ust = f.boy - (n - i) as f32 * kalin;
                r.SetOffset(v2(0.0, -ust))?;
                kap[(i % EVRE + if i * 2 < n { 0 } else { EVRE }) as usize].Children()?.InsertAtTop(&c.parca(&r.cast()?, x, -f.boy + ust, f.en, kalin)?)?;
            }
        }
        Ok(())
    }
    /// Gökyüzü: 512 noktalık parça yan yana
    fn gokyuzu(&self, c: &Cizer, ad: &str) -> Result<()> {
        let Some(f) = self.firca(ad) else { return Ok(()) };
        let n = (self.istenen.1 / f.en).ceil() as i32 + 1;
        for i in 0..n { self.dunya.Children()?.InsertAtTop(&c.parca(&f.f.cast()?, (i as f32 - n as f32 / 2.0).floor() * f.en, -f.boy, f.en, f.boy)?)?; }
        Ok(())
    }
    fn yildizlar(&mut self, c: &Cizer, z0: f32, z1: f32, ara: f32) -> Result<()> {
        let Some(f) = self.firca("yildiz") else { return Ok(()) };
        let en = self.istenen.1 / self.u;
        for i in 0..(en / ara) as usize {
            let (x, z) = (self.zar.arasi(-en / 2.0, en / 2.0), self.zar.arasi(z0, z1));
            let Some(v) = self.ekle(&self.dunya, c, "yildiz", x, z)? else { return Ok(()) };
            let g = self.zar.arasi(0.22, 0.80);
            let k = self.zar.arasi(0.55, 1.0);
            v.SetCenterPoint(v3(f.en / 2.0, f.boy / 2.0))?;
            v.SetScale(olcek(k))?;
            if self.canli == 0 || i % 3 > 0 { v.SetOpacity(g)?; continue; }
            let (a, f) = (acisal(self.zar.arasi(2.4, 7.0)), self.zar.arasi(0.0, TAU));
            self.bagla(c, &v, "Opacity", &format!("{g:.3} * (0.72 + 0.28 * Sin(s.t * {a:.6} + {f:.3}))"))?;
        }
        Ok(())
    }
    /// Ağır ağır kayan, başa dönen parça. Dönen: çubuk boyunca bir geçişinin süresi.
    fn suzulen(&self, c: &Cizer, v: &SpriteVisual, hiz: f32, bas: f32) -> Result<()> {
        let en = v.Size()?.X;
        let yol = self.istenen.1 + en;
        if self.canli == 0 { return v.SetOffset(v3(bas * yol - yol / 2.0 - en / 2.0, v.Offset()?.Y)); }
        let (sn, _) = tam(yol / (hiz * self.u));
        self.bagla(c, v, "Offset.X", &format!("Mod(s.t / {sn:.5} + {bas:.4}, 1) * {yol:.1} - {:.1}", yol / 2.0 + en / 2.0))
    }
    fn puslar(&mut self, c: &Cizer, ad: &str, z: f32, n: usize) -> Result<()> {
        for i in 0..n {
            let (zz, hz, bas) = (z + self.zar.arasi(-3.0, 3.0), self.zar.arasi(2.0, 4.6), (i as f32 + self.zar.arasi(0.1, 0.9)) / n as f32);
            let Some(v) = self.ekle(&self.dunya, c, ad, 0.0, zz)? else { return Ok(()) };
            v.SetOpacity(self.zar.arasi(0.55, 0.95))?;
            self.suzulen(c, &v, hz, bas)?;
        }
        Ok(())
    }
    /// Kareleri art arda gösteren küçük resim
    fn film(&self, c: &Cizer, ad: &str, fps: f32, bas: f32, saat: &CompositionPropertySet) -> Result<Option<SpriteVisual>> {
        let Some(f) = self.firca(ad) else { return Ok(None) };
        let b = c.comp.CreateSurfaceBrushWithSurface(&f.f.Surface()?)?;
        sabitle(&b)?;
        let ilk = (bas * f.n as f32).floor();
        if self.canli == 0 { b.SetOffset(v2(0.0, -ilk * f.boy))?; }
        else { let (sn, _) = tam(f.n as f32 / fps); 
            let a = c.comp.CreateExpressionAnimationWithExpression(&h(&format!("-{:.1} * Floor(Mod(s.t / {sn:.6} + {bas:.4}, 1) * {:.4})", f.boy, f.n as f32 - 0.001)))?;
            a.SetReferenceParameter(&h("s"), saat)?;
            b.StartAnimation(&h("Offset.Y"), &a)?;
        }
        Ok(Some(c.parca(&b.cast()?, 0.0, 0.0, f.en, f.boy)?))
    }

    // ---------- sahneler ----------
    fn kiyi(&mut self, c: &Cizer) -> Result<()> {
        let k = &c.comp;
        self.gokyuzu(c, "gokK")?;
        self.yildizlar(c, 44.0, 72.0, 88.0)?;
        let mut aylar = vec![];
        for ad in ["hale", "ay"] { if let Some(v) = self.ekle(&self.dunya, c, ad, 0.0, 0.0)? { let o = v.Offset()?; aylar.push((v.cast::<Visual>()?, o.X, o.Y)); } }
        // bulut ayın önünden geçerken kıyı kararır, yansıma söner
        let mut ort = vec![];
        if self.canli > 0 {
            for (ad, bas, z) in [("bulut1", 0.30, 55.0), ("bulut2", 0.80, 58.0)] {
                let Some(v) = self.ekle(&self.dunya, c, ad, 0.0, z)? else { continue };
                self.suzulen(c, &v, 13.0, bas)?;
                ort.push(v);
            }
            if let Some(v) = self.ekle(&self.dunya, c, "hale", 0.0, 0.0)? { v.SetOpacity(0.34)?; let o = v.Offset()?; aylar.push((v.cast()?, o.X, o.Y)); }
            self.kayan = self.ekle(&self.dunya, c, "kayan", 0.0, 60.0)?;
            if let Some(v) = &self.kayan { v.SetOpacity(0.0)?; }
        }
        let isikli = k.CreateContainerVisual()?;
        if self.canli > 0 { self.katman(c, &self.dunya, "ay0", 0.0)?; }
        self.katman(c, &isikli, "ay1", 26.0)?;
        self.dunya.Children()?.InsertAtTop(&isikli)?;
        self.puslar(c, "pusK", 27.0, if self.canli == 2 { 4 } else { 3 })?;
        if let Some(v) = self.film(c, "iz", 16.0, 0.15, &self.saat)? {
            let f = self.firca("iz").unwrap();
            self.dunya.Children()?.InsertAtTop(&v)?;
            // iz ufukta başlar, ayla birlikte yalnız yana gider
            aylar.push((v.cast()?, -(f.en / 2.0).round(), f32::NAN));
            v.SetOffset(v3(0.0, -(26.0 * self.u).round()))?;
            if ort.len() == 2 {
                let en = ort[0].Size()?.X / 2.0;
                let p = k.CreatePropertySet()?;
                p.InsertScalar(&h("k"), 0.0)?;
                p.InsertScalar(&h("g"), 1.0)?;
                let a = k.CreateExpressionAnimationWithExpression(&h(&format!("Max(Clamp(1.35 - Abs(a.Offset.X + {en:.1} - s.ay) / {:.1}, 0, 1), Clamp(1.35 - Abs(b.Offset.X + {en:.1} - s.ay) / {:.1}, 0, 1))", 116.0 * self.u, 116.0 * self.u)))?;
                a.SetReferenceParameter(&h("s"), &self.saat)?; a.SetReferenceParameter(&h("a"), &ort[0])?; a.SetReferenceParameter(&h("b"), &ort[1])?;
                p.StartAnimation(&h("k"), &a)?;
                self.tut.push(p.clone());
                for (v, ifade) in [(isikli.cast::<Visual>()?, "1 - 0.94 * p.k * p.k * (3 - 2 * p.k)"), (v.cast()?, "1 - p.k * p.k * (3 - 2 * p.k)")] {
                    let a = k.CreateExpressionAnimationWithExpression(&h(ifade))?;
                    a.SetReferenceParameter(&h("p"), &p)?;
                    v.StartAnimation(&h("Opacity"), &a)?;
                }
            }
        }
        self.ay = aylar;
        Ok(())
    }

    fn sakura(&mut self, c: &Cizer) -> Result<()> {
        self.katman(c, &self.dunya, "zemin", 15.0)?;
        self.puslar(c, "pusP", 24.0, 3)?;
        for (ad, ayna) in [("dal2", true), ("dal1", false)] {
            let Some(v) = self.ekle(&self.dunya, c, ad, 0.0, 0.0)? else { continue };
            let f = self.firca(ad).unwrap();
            v.SetCenterPoint(v3(0.0, f.boy - if ayna { 74.0 } else { 60.0 } * self.u))?;
            if ayna { v.SetScale(Vector3 { X: -1.0, Y: 1.0, Z: 1.0 })?; }
            if self.canli > 0 { let y = if ayna { -1.0 } else { 1.0 }; self.bagla(c, &v, "RotationAngle", &format!("{y:.1} * (0.0060 * Sin(s.t * {:.6}) + 0.0034 * Sin(s.t * {:.6} + 1) + s.ruz * (0.012 + 0.011 * Sin(s.t * {:.6})))", acisal(6.4), acisal(3.7), acisal(0.9)))?; }
            self.dallar.push((v, ayna));
        }
        if self.canli == 0 { return Ok(()); }
        // her yaprak kendi süresinde düşer; her düşüşünde yeri yeniden seçilir
        let n = if self.canli == 2 { 22 } else { 11 };
        for i in 0..n { let u = 0.62 + 0.38 * self.zar.at(); self.yaprak(c, i, u, None)?; }
        let e = c.comp.CreatePropertySet()?;
        e.InsertScalar(&h("t"), 99.0)?;
        for i in 0..if self.canli == 2 { 16 } else { 10 } { let u = 0.7 + 0.3 * self.zar.at(); self.yaprak(c, i, u, Some(&e))?; }
        self.esinti = Some(e);
        Ok(())
    }
    /// Düşen taç yaprağı. `e` verilirse yalnız rüzgârda geçer.
    fn yaprak(&mut self, c: &Cizer, i: usize, k: f32, e: Option<&CompositionPropertySet>) -> Result<()> {
        let z = &mut self.zar;
        let u = self.u;
        let (vx, vy) = if e.is_some() { (z.arasi(100.0, 165.0) * u, z.arasi(11.0, 20.0) * u) } else { (z.arasi(16.0, 34.0) * k * u, z.arasi(13.0, 20.0) * k * u) };
        let sn = (82.0 * u) / vy;
        let (sal, f1, f2, tohum) = (z.arasi(3.0, 8.0) * u, z.arasi(0.0, TAU), z.arasi(0.9, 1.7), z.arasi(1.0, 60.0));
        let (bas, fps, tur) = (z.at(), z.arasi(15.0, 27.0), ["yaprak0", "yaprak1", "yaprak2"][i % 3]);
        let Some(v) = self.film(c, tur, fps, bas, e.unwrap_or(&self.saat))? else { return Ok(()) };
        let en = v.Size()?;
        v.SetAnchorPoint(v2(0.5, 0.5))?;
        v.SetScale(olcek(k))?;
        let _ = en;
        self.tasan.Children()?.InsertAtTop(&v)?;
        let p = c.comp.CreatePropertySet()?;
        for a in ["n", "z", "r"] { p.InsertScalar(&h(a), 0.0)?; }
        self.tut.push(p.clone());
        let z = &mut self.zar;
        let kur = |alan: &str, ifade: String| -> Result<()> {
            let a = c.comp.CreateExpressionAnimationWithExpression(&h(&ifade))?;
            a.SetReferenceParameter(&h("s"), &self.saat)?;
            a.SetReferenceParameter(&h("p"), &p)?;
            if let Some(e) = e { a.SetReferenceParameter(&h("e"), e)?; }
            if alan.len() == 1 { p.StartAnimation(&h(alan), &a) } else { v.StartAnimation(&h(alan), &a) }
        };
        let ust = 78.0 * u;
        match e {
            None => {
                let (per, dev) = tam(sn + z.arasi(1.0, 5.0));
                let q = z.arasi(0.0, per);
                kur("n", format!("Mod(Floor((s.t + {q:.4}) / {per:.6}), {dev:.1})"))?;
                kur("z", format!("Mod(s.t + {q:.4}, {per:.6})"))?;
                kur("r", format!("Mod(Abs(Sin(p.n * 12.9898 + {tohum:.3}) * 437.58), 1)"))?;
                kur("Offset", format!("Vector3(s.x0 + s.en * (p.r * 1.08 - 0.10) + {vx:.3} * p.z + {sal:.3} * Sin(p.z * {f2:.3} + {f1:.3}), -{ust:.2} + {vy:.3} * p.z + {:.3} * Sin(p.z * {:.3} + {f1:.3}), 0)", sal * 0.35, f2 * 2.0))?;
                kur("Opacity", format!("s.adet > {i}.5 ? Clamp(p.z / 0.7, 0, 1) * Clamp(({sn:.4} - p.z) / 0.8, 0, 1) : 0"))
            }
            Some(_) => {
                let (gec, yer) = (z.arasi(0.0, 2.2), z.arasi(-0.25, 0.55));
                kur("z", format!("e.t - {gec:.3}"))?;
                kur("Offset", format!("Vector3(s.x0 + s.en * {yer:.4} + {vx:.3} * p.z + {sal:.3} * Sin(p.z * {:.3} + {f1:.3}), -{ust:.2} + {vy:.3} * p.z + {:.3} * Sin(p.z * {:.3} + {f1:.3}), 0)", f2 * 1.8, sal * 0.7, f2 * 2.6))?;
                kur("Opacity", format!("p.z > 0 ? Clamp(p.z / 0.4, 0, 1) * Clamp(({:.4} - p.z) / 0.7, 0, 1) * (p.z * {vx:.3} + s.en * {yer:.4} < s.en ? 1 : 0) : 0", sn.min(5.6)))
            }
        }
    }

    fn firtina(&mut self, c: &Cizer) -> Result<()> {
        // bulutlar çok ağır gider gelir, şimşeğin aydınlığı onlarla birlikte kayar
        let gok = c.comp.CreateContainerVisual()?;
        self.dunya.Children()?.InsertAtTop(&gok)?;
        self.katman(c, &gok, "gokF", 0.0)?;
        if self.canli > 0 { self.bagla(c, &gok, "Offset.X", &format!("{:.2} * Sin(s.t * {:.6})", 120.0 * self.u, acisal(600.0)))?; }
        let z = 50.0;
        for (i, x) in [-930.0, -330.0, 330.0, 930.0].into_iter().enumerate() {
            let (Some(a), Some(b)) = (self.ekle(&gok, c, ["parla1", "parla2", "parla3", "parla4"][i], x, z)?, self.ekle(&gok, c, ["simsek1", "simsek2", "simsek3", "simsek4"][i], x, z)?) else { continue };
            a.SetOpacity(0.0)?; b.SetOpacity(0.0)?;
            self.simsek.push((x, a, b));
        }
        self.katman(c, &self.dunya, "tepe", 0.0)?;
        if self.canli == 0 { return Ok(()); }
        for (uz, guc, adet, hiz) in [((6.0, 11.0), (0.12, 0.24), 90, 250.0), ((15.0, 27.0), (0.22, 0.50), 52, 430.0)] { self.yagmur(c, uz, guc, adet, hiz)?; }
        Ok(())
    }
    /// Bir yağmur katı: eğik çizgilerle dolu, dört yanı birbirine eklenen parça durmadan aşağı akar.
    fn yagmur(&mut self, c: &Cizer, uz: (f32, f32), guc: (f32, f32), adet: usize, hiz: f32) -> Result<()> {
        const EGIK: f32 = 0.15;
        let u = self.u;
        let (en, boy) = (640.0, (300.0 * u).round());
        let adet = (adet as f32 * if self.canli == 2 { 1.7 } else { 1.0 } * (0.7 / u).clamp(0.45, 1.4)) as usize;
        let l: Vec<[f32; 4]> = (0..adet).map(|_| [self.zar.arasi(0.0, en), self.zar.arasi(0.0, boy), self.zar.arasi(uz.0, uz.1) * u, self.zar.arasi(guc.0, guc.1)]).collect();
        let f = c.yuzey(en, boy, |dc| unsafe {
            let rt = dc.cast::<ID2D1RenderTarget>()?;
            for [x, y, b, a] in &l {
                let d = [D2D1_GRADIENT_STOP { position: 0.0, color: renk(0xcfdcf2, 0.0) }, D2D1_GRADIENT_STOP { position: 0.85, color: renk(0xcfdcf2, *a) }, D2D1_GRADIENT_STOP { position: 1.0, color: renk(0xe6eefc, a * 0.7) }].map(|s| s);
                let g = rt.CreateGradientStopCollection(&d, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP)?;
                // kenardan taşan çizginin kalanı karşı kenara da çizilir; dikey komşu eğim kadar yana kayıktır
                for (kx, ky) in [(0.0, 0.0), (en, 0.0), (-en, 0.0), (EGIK * boy, -boy), (EGIK * boy - en, -boy), (-EGIK * boy, boy), (en - EGIK * boy, boy)] {
                    let (x, y) = (x + kx, y + ky);
                    if y - b > boy || y < 0.0 || x < -20.0 || x > en + 20.0 { continue; }
                    let (p, q) = (v2(x + EGIK * b, y - b), v2(x, y));
                    let r = dc.CreateLinearGradientBrush(&D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES { startPoint: p, endPoint: q }, None, &g)?;
                    dc.DrawLine(p, q, &r, (0.75 * u).clamp(0.8, 2.0), None);
                }
            }
            Ok(())
        })?;
        sabitle(&f)?;
        let kap = c.comp.CreateContainerVisual()?;
        let n = (self.istenen.1 / en).ceil() as i32 + 2;
        for j in 0..2 { for i in 0..n {
            let x = (i as f32 - n as f32 / 2.0).floor() * en + j as f32 * EGIK * boy;
            kap.Children()?.InsertAtTop(&c.parca(&f.cast()?, x, -boy - j as f32 * boy, en, boy)?)?;
        } }
        self.dunya.Children()?.InsertAtTop(&kap)?;
        let (sn, _) = tam(boy / (hiz * u));
        self.bagla(c, &kap, "Offset", &format!("Vector3(-{:.4} * Mod(s.t / {sn:.6}, 1), {boy:.1} * Mod(s.t / {sn:.6}, 1), 0)", EGIK * boy))
    }

    fn sefer(&mut self, c: &Cizer) -> Result<()> {
        self.gokyuzu(c, "gokS")?;
        self.yildizlar(c, 50.0, 95.0, 34.0)?;
        if self.canli > 0 { self.kayan = self.ekle(&self.dunya, c, "kayan", 0.0, 60.0)?; if let Some(v) = &self.kayan { v.SetOpacity(0.0)?; } }
        self.katman(c, &self.dunya, "arka", 0.0)?;
        self.puslar(c, "pusS", 27.0, if self.canli == 2 { 4 } else { 3 })?;
        let kap = c.comp.CreateContainerVisual()?;
        if let Some(f) = self.firca("tren") {
            let v = c.parca(&f.f.cast()?, -(f.en / 2.0).round(), -(28.75 * self.u).round() - f.boy, f.en, f.boy)?;
            kap.Children()?.InsertAtTop(&v)?;
            if let Some(i) = self.firca("far") { kap.Children()?.InsertAtTop(&c.parca(&i.f.cast()?, (f.en / 2.0 - 1.9 * self.u).round(), (-(35.6 * self.u) - i.boy / 2.0).round(), i.en, i.boy)?)?; }
            self.tren = Some((kap.clone(), f.en));
        }
        kap.SetOpacity(if self.canli > 0 { 0.0 } else { 1.0 })?;
        self.dunya.Children()?.InsertAtTop(&kap)?;
        self.katman(c, &self.dunya, "on", 0.0)
    }

    // ---------- yerleşim ----------
    /// Çubuk kısa hâlden boydan boya hâle geçerken manzara da onunla birlikte açılır.
    pub fn yerles(&mut self, c: &Cizer, y: Yerlesim) -> Result<()> {
        if self.yer.as_ref() == Some(&y) { return Ok(()); }
        let once = self.yer.replace(y.clone());
        let form = once.as_ref().is_none_or(|o| o.yapisik != y.yapisik);
        if form && once.is_some() { self.gecis = Instant::now() + Duration::from_millis(210); }
        let ms = self.gecis.saturating_duration_since(Instant::now()).as_millis() as i64;
        let (sol, ust, en, boy, r) = y.cubuk;
        let (x0, y0, x1, y1, r) = if y.yapisik { (0.0, y.serit.0, y.mon, y.serit.1, 0.0) } else { (sol, ust, sol + en, ust + boy, r) };
        let yay = c.comp.CreateCubicBezierEasingFunction(v2(0.2, 0.8), v2(0.2, 1.0))?;
        let git = |v: &CompositionObject, alan: &str, h_: f32| -> Result<()> {
            let a = c.comp.CreateScalarKeyFrameAnimation()?;
            a.InsertKeyFrameWithEasingFunction(1.0, h_, &yay)?;
            a.SetDuration(sure(ms.max(1)))?;
            v.StartAnimation(&h(alan), &a)
        };
        let k: CompositionObject = self.kirpma.cast()?;
        if ms > 0 { for (a, v) in [("Left", x0), ("Top", y0), ("Right", x1), ("Bottom", y1)] { git(&k, a, v)?; } }
        else { self.kirpma.SetLeft(x0)?; self.kirpma.SetTop(y0)?; self.kirpma.SetRight(x1)?; self.kirpma.SetBottom(y1)?; }
        let q = v2(r, r);
        self.kirpma.SetTopLeftRadius(q)?; self.kirpma.SetTopRightRadius(q)?; self.kirpma.SetBottomLeftRadius(q)?; self.kirpma.SetBottomRightRadius(q)?;
        self.kenar.SetOffset(v3(sol, ust))?;
        self.kenar.SetSize(v2(en, boy))?;
        self.cizgi.SetOffset(v3(0.0, y.serit.0))?;
        self.cizgi.SetSize(v2(y.mon, 1.0))?;
        for (v, o) in [(&self.kenar, !y.yapisik), (&self.cizgi, y.yapisik)] { let o = if o { 1.0 } else { 0.0 }; if ms > 0 { git(&v.cast()?, "Opacity", o)?; } else { v.StopAnimation(&h("Opacity"))?; v.SetOpacity(o)?; } }
        // simgelerin arkası biraz, limitlerin ve saatin arkası iyice kararır
        let yum = 26.0 * self.istenen.0;
        for (v, (a, b)) in self.perde.iter().zip([y.simge, (y.saat, if y.yapisik { sol + en } else { sol + en + yum })]) {
            v.SetOffset(v3(a - yum, y.serit.0.min(ust)))?;
            v.SetSize(v2((b - a + 2.0 * yum).max(1.0), y.serit.1 - y.serit.0.min(ust)))?;
        }
        let orta = (y.mon / 2.0).round();
        // kısa çubukta simgeler ortayı kapatır: manzara biraz iner, tren simgelerin altındaki raydan geçer
        let inis = if y.yapisik { 0.0 } else { match self.kod { "sefer" => 22.0, "firtina" => 14.0, _ => 0.0 } };
        let alt = y1 + (inis * self.u).round();
        for v in [&self.dunya, &self.tasan] {
            if ms > 0 { git(&v.cast()?, "Offset.Y", alt)?; } else { v.StopAnimation(&h("Offset.Y"))?; v.SetOffset(v3(orta, alt))?; }
        }
        if self.fircalar.is_empty() { return Ok(()); }
        for (a, v) in [("x0", x0 - orta), ("en", x1 - x0), ("adet", (if self.canli == 2 { 22.0 } else { 11.0 } * (x1 - x0) / y.mon.max(1.0)).ceil().max(4.0))] { self.saat.InsertScalar(&h(a), v)?; }
        for (v, ayna) in &self.dallar { let o = v.Offset()?; v.SetOffset(v3(if *ayna { x1 - orta } else { x0 - orta }, -v.Size()?.Y + 0.0 * o.Y))?; if *ayna { v.SetOpacity(if y.yapisik { 1.0 } else { 0.0 })?; } }
        // ay boydan boya hâlde sağdaki boşlukta, kısa çubukta iki simgenin arasındadır
        let bos = y.mon - (sol + en);
        let (aday, az) = if y.yapisik && bos > 120.0 * self.u { ((0..17).map(|i| sol + en + bos * (0.18 + 0.04 * i as f32)).collect(), 56.0) } else { (y.ay, 60.5) };
        // dağların en alçak olduğu yeri arar; bulunduğu yer yeterince iyiyse kımıldamaz
        let yuk = |x: f32| { let (m, r) = ((x - orta + self.ufuk.len() as f32 / 2.0) as i32, (9.0 * self.u) as i32); (m - r..=m + r).filter_map(|i| self.ufuk.get(i.max(0) as usize)).fold(0.0f32, |a, b| a.max(*b)) };
        let puan = |x: f32| yuk(x).max(38.0) + (x - sol - en * 0.66).abs() / en * 4.0 - if (x - orta - self.ay_x).abs() < 6.0 * self.u { 3.0 } else { 0.0 };
        let ax = aday.iter().copied().min_by(|a, b| puan(*a).total_cmp(&puan(*b))).unwrap_or(orta);
        let ax = (ax - orta).round();
        if ax != self.ay_x || form {
            for (v, dx, dy) in &self.ay {
                let yeni = v3(ax + dx, if dy.is_nan() { v.Offset()?.Y } else { dy - (az * self.u).round() });
                if once.is_some() && form {
                    // bir an söner, yeni yerinde belirir
                    let a = c.comp.CreateVector3KeyFrameAnimation()?;
                    let adim = c.comp.CreateStepEasingFunction()?;
                    a.InsertKeyFrameWithEasingFunction(1.0, yeni, &adim)?;
                    a.SetDuration(sure(200))?;
                    v.StartAnimation(&h("Offset"), &a)?;
                } else { v.SetOffset(yeni)?; }
            }
            self.ay_x = ax;
            self.saat.InsertScalar(&h("ay"), ax)?;
        }
        // yoldaki tren eski boya göre gidiyordu, sönüp gider
        if form && once.is_some() && self.canli > 0 && let Some((v, _)) = &self.tren { git(&v.cast()?, "Opacity", 0.0)?; }
        if self.canli == 0 && let Some((v, en)) = &self.tren { v.SetOffset(v3(if y.yapisik { x1 - orta - en * 0.85 } else { 0.0 }, 0.0))?; }
        Ok(())
    }

    // ---------- anlar ----------
    /// Sıradaki ana kadar geçecek süre, ms
    pub fn bekle(&mut self) -> u32 {
        let (a, b) = match (self.kod, self.canli) { ("firtina", 2) => (16.0, 48.0), ("firtina", _) => (32.0, 90.0), ("sefer", 2) => (24.0, 60.0), ("sefer", _) => (60.0, 130.0), (_, 2) => (40.0, 95.0), _ => (90.0, 200.0) };
        (self.zar.arasi(a, b) * 1000.0) as u32
    }
    /// Sahnenin kendi anı: kayan yıldız, esinti, şimşek, tren. Fitil'in görebileceği bir şeyse doğru döner.
    pub fn an(&mut self, c: &Cizer) -> Result<bool> {
        let Some(y) = self.yer.clone().filter(|_| self.canli > 0 && !self.durdu && !self.fircalar.is_empty()) else { return Ok(false) };
        let orta = (y.mon / 2.0).round();
        let (x0, x1) = if y.yapisik { (-orta, orta) } else { (y.cubuk.0 - orta, y.cubuk.0 + y.cubuk.2 - orta) };
        let duz = c.comp.CreateLinearEasingFunction()?;
        let akis = |v: &CompositionObject, alan: &str, ms: i64, l: &[(f32, f32)]| -> Result<()> {
            let a = c.comp.CreateScalarKeyFrameAnimation()?;
            for (t, d) in l { a.InsertKeyFrameWithEasingFunction(*t, *d, &duz)?; }
            a.SetDuration(sure(ms))?;
            v.StartAnimation(&h(alan), &a)
        };
        let ilk = std::mem::take(&mut self.ilk);
        match self.kod {
            "firtina" => {
                let l: Vec<usize> = self.simsek.iter().enumerate().filter(|(_, s)| s.0 * self.u > x0 + 40.0 * self.u && s.0 * self.u < x1 - 40.0 * self.u).map(|x| x.0).collect();
                // çoğu yalnız ufukta aydınlanır
                let catal = ilk || self.zar.at() < 0.55;
                let Some(i) = self.zar.biri(&l).copied() else { return Ok(false) };
                let (_, a, b) = &self.simsek[i];
                let g = if catal { 1.0 } else { self.zar.arasi(0.30, 0.55) };
                akis(&a.cast()?, "Opacity", 1150, &[(0.0, 0.0), (0.028, g), (0.085, 0.34 * g), (0.125, 0.92 * g), (0.27, 0.26 * g), (0.36, 0.48 * g), (1.0, 0.0)])?;
                if catal { akis(&b.cast()?, "Opacity", 1150, &[(0.0, 0.0), (0.024, 1.0), (0.085, 0.38), (0.125, 1.0), (0.19, 0.62), (0.30, 0.0), (1.0, 0.0)])?; }
                Ok(catal)
            }
            "sakura" => {
                akis(&self.saat.cast()?, "ruz", 7600, &[(0.0, 0.0), (0.16, 1.0), (0.55, 0.75), (1.0, 0.0)])?;
                if let Some(e) = &self.esinti { akis(&e.cast()?, "t", 9000, &[(0.0, 0.0), (1.0, 9.0)])?; }
                Ok(true)
            }
            "sefer" => {
                // arada bir gökte bir yıldız kayar, çoğunlukla gece treni geçer
                if !ilk && self.zar.at() < 0.28 { return self.yildiz_kay(c, x0, x1); }
                let Some((v, en)) = &self.tren else { return Ok(false) };
                self.yon = !self.yon;
                let y_ = if self.yon { 1.0 } else { -1.0 };
                let pay = en / 2.0 + 80.0 * self.u;
                let (a, b) = if self.yon { (x0 - pay, x1 + pay) } else { (x1 + pay, x0 - pay) };
                v.SetScale(Vector3 { X: y_, Y: 1.0, Z: 1.0 })?;
                v.SetOpacity(1.0)?;
                let ms = ((x1 - x0 + 2.0 * pay) / (92.0 * self.u) * 1000.0) as i64;
                akis(&v.cast()?, "Offset.X", ms, &[(0.0, a), (1.0, b)])?;
                // yolun sonunda kaybolur: çubuk sonradan uzarsa ortada duran bir tren kalmasın
                akis(&v.cast()?, "Opacity", ms, &[(0.0, 1.0), (0.998, 1.0), (1.0, 0.0)])?;
                Ok(true)
            }
            _ => self.yildiz_kay(c, x0, x1),
        }
    }
    fn yildiz_kay(&mut self, c: &Cizer, x0: f32, x1: f32) -> Result<bool> {
        let Some(v) = self.kayan.clone() else { return Ok(false) };
        let (x, sag) = (self.zar.arasi(x0 + (x1 - x0) * 0.12, x0 + (x1 - x0) * 0.80), self.zar.at() < 0.5);
        let (yon, en) = (if sag { 1.0 } else { -1.0 }, v.Size()?);
        v.SetCenterPoint(v3(en.X / 2.0, en.Y / 2.0))?;
        v.SetScale(Vector3 { X: yon, Y: 1.0, Z: 1.0 })?;
        v.SetRotationAngle(0.20 * yon)?;
        let bas = v3(x - en.X / 2.0, -70.0 * self.u);
        let a = c.comp.CreateVector3KeyFrameAnimation()?;
        let e = c.comp.CreateCubicBezierEasingFunction(v2(0.2, 0.3), v2(0.6, 1.0))?;
        a.InsertKeyFrame(0.0, bas)?;
        a.InsertKeyFrameWithEasingFunction(1.0, v3(bas.X + yon * 120.0 * self.u, bas.Y + 24.0 * self.u), &e)?;
        a.SetDuration(sure(850))?;
        v.StartAnimation(&h("Offset"), &a)?;
        let a = c.comp.CreateScalarKeyFrameAnimation()?;
        for (t, d) in [(0.0, 0.0), (0.18, 0.95), (0.55, 0.8), (1.0, 0.0)] { a.InsertKeyFrame(t, d)?; }
        a.SetDuration(sure(850))?;
        v.StartAnimation(&h("Opacity"), &a)?;
        Ok(false)
    }
}

fn olcek(k: f32) -> Vector3 { Vector3 { X: k, Y: k, Z: 1.0 } }
fn sabitle(f: &CompositionSurfaceBrush) -> Result<()> {
    f.SetStretch(CompositionStretch::None)?;
    f.SetHorizontalAlignmentRatio(0.0)?;
    f.SetVerticalAlignmentRatio(0.0)
}
/// Yazıların ve simgelerin arkasındaki yumuşak kenarlı karartı
fn perde_yap(c: &Cizer, s: f32, guc: f32) -> Result<CompositionBrush> {
    let y = (52.0 * s).ceil();
    let en = 2.0 * y + 4.0;
    let f = c.yuzey(en, 4.0, |dc| unsafe {
        let z = tema().zemin;
        let d: Vec<D2D1_GRADIENT_STOP> = (0..=24).map(|i| { let t = i as f32 / 24.0; let u = (t.min(1.0 - t) * en / y).min(1.0); D2D1_GRADIENT_STOP { position: t, color: renk(z, guc * u * u * (3.0 - 2.0 * u)) } }).collect();
        let g = dc.cast::<ID2D1RenderTarget>()?.CreateGradientStopCollection(&d, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP)?;
        let b = dc.CreateLinearGradientBrush(&D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES { startPoint: v2(0.0, 0.0), endPoint: v2(en, 0.0) }, None, &g)?;
        dc.FillRectangle(&dik(0.0, 0.0, en, 4.0), &b);
        Ok(())
    })?;
    let n = c.comp.CreateNineGridBrush()?;
    n.SetSource(&f)?;
    n.SetInsetsWithValues(y, 0.0, y, 0.0)?;
    n.cast()
}

#[test]
fn sureler_devri_bolmeli() {
    for sn in [0.4, 2.3, 7.7, 219.0, 600.0] { let (p, k) = tam(sn); assert!((p * k - DEVIR).abs() < 0.01 && (p / sn - 1.0).abs() < 0.12); }
    let w = agirliklar(5760, 2016, 2.857, 0.0);
    assert!(w.iter().all(|(a, w)| a + w.len() <= 5760 && (w.iter().sum::<f32>() - 1.0).abs() < 1e-3));
}
