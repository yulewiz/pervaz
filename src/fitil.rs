// Fitil: çubukta yaşayan küçük karakter. Kareleri Blender'da çizilip fitil.bin'e konur (fitil klasörü).
// Burada temaya ve çubuğun boyuna göre hazırlanır, oynatılır ve sahnelenir. Uzunluk birimi modelindir, boyu 31 birimdir.
use crate::tani::Cesit;
use crate::cizim::*;
use crate::pencereler::Resim;
use std::collections::{HashMap, VecDeque};
use std::f32::consts::TAU;
use std::io::{Read, Seek, SeekFrom};
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering::SeqCst};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Instant;
use windows::UI::Composition::*;
use windows::Win32::Foundation::*;
use windows::Win32::Storage::Compression::*;
use windows::Win32::UI::WindowsAndMessaging::PostMessageW;
use windows::core::Result;

/// Kare 46 birim en, 50 birim boydur; ortası x=0, tabanı −5.
const EN: f32 = 46.0;
const BOY: f32 = 50.0;
const TABAN: f32 = 45.0;
const KANAL: usize = 20;

// ---------- dosya ----------
struct Baslik { ad: String, yan: f32, ust: f32, alt: f32, n: usize, dongu: bool, vur: i32, yer: u64, kanal: usize, boy: usize }
struct Dosya { video: bool, f: std::fs::File, en: usize, boy: usize, pk: f32, klipler: Vec<Baslik>, bas: u64 }
/// Fitil'in tuttuğu bir şeyin hâli: kayması, açısı, ezilmesi, boyu; `m` ortasından, yoksa tabanından döner
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tut { pub x: f32, pub y: f32, pub e: f32, pub q: f32, pub s: f32, pub m: bool }
impl Default for Tut { fn default() -> Self { Self { x: 0.0, y: 0.0, e: 0.0, q: 0.0, s: 1.0, m: false } } }
/// Bir karenin sahnedeki etkisi: karakterin yeri, tuttuğu iki şey, halkanın doluluğu, ses dalgası, Başlat'ın dört camı, öne çıkma
#[derive(Clone, Copy, Debug)]
pub struct Sahne { pub x: f32, pub y: f32, pub ik: Tut, pub ik2: Tut, pub halka: f32, pub dal: f32, pub cam: [f32; 4], pub on: bool }
impl Default for Sahne { fn default() -> Self { Self { x: 0.0, y: 0.0, ik: Tut::default(), ik2: Tut::default(), halka: 1.0, dal: 1.0, cam: [0.0; 4], on: false } } }
impl Sahne {
    fn ara(a: &Self, b: &Self, t: f32) -> Self {
        let k = |a: f32, b: f32| a + (b - a) * t;
        // tam tur atıp sıfırlanan açı geriye dönmez
        let aci = |a: f32, b: f32| { let f = b - a; a + (f - TAU * (f / TAU).round()) * t };
        let tut = |a: &Tut, b: &Tut| Tut { x: k(a.x, b.x), y: k(a.y, b.y), e: aci(a.e, b.e), q: k(a.q, b.q), s: k(a.s, b.s), m: a.m };
        Self { x: k(a.x, b.x), y: k(a.y, b.y), ik: tut(&a.ik, &b.ik), ik2: tut(&a.ik2, &b.ik2), halka: k(a.halka, b.halka), dal: k(a.dal, b.dal), cam: std::array::from_fn(|i| k(a.cam[i], b.cam[i])), on: a.on }
    }
}

/// Maskotlar: dosyasının adı, adı, çubukta kapladığı en
/// son sayı yuvada ne kadar yana durduğu: Pati'nin kuyruğu sağda yer tutar
pub const MASKOTLAR: [(&str, &str, f32, f32); 7] = [("fitil", "Fitil", 48.0, 0.0), ("pervane", "Pervane", 58.0, 0.0), ("tuplu", "Tüplü", 54.0, 0.0), ("pati", "Pati", 54.0, -5.0), ("filiz", "Filiz", 52.0, 0.0), ("pof", "Pof", 54.0, 0.0), ("manta", "Manta", 60.0, 0.0)];
fn yolu(kim: &str) -> Option<std::path::PathBuf> { if cfg!(test) { return Some(std::path::Path::new(&std::env::var("PERVAZ_KARELER").unwrap_or(concat!(env!("CARGO_MANIFEST_DIR"), "/program").into())).join(format!("{kim}.bin"))); } Some(std::env::current_exe().ok()?.with_file_name(format!("{kim}.bin"))) }
/// Kareleri tamam olan maskotlar. Dosyası olmayan ayarlarda da görünmez.
pub fn olanlar() -> &'static [usize] {
    static L: std::sync::OnceLock<Vec<usize>> = std::sync::OnceLock::new();
    L.get_or_init(|| (0..MASKOTLAR.len()).filter(|i| yolu(MASKOTLAR[*i].0).is_some_and(|y| y.is_file())).collect())
}
/// Ayar kartındaki resimler: her olan maskot için sırası, resmi ve ayağının bastığı nokta
pub fn portreler(u: f32, kod: &str) -> Vec<(usize, Resim, f32, f32)> {
    let Some(mut d) = Dosya::ac("kartlar") else { return vec![] };
    olanlar().iter().filter_map(|&m| {
        let i = d.klipler.iter().position(|k| k.ad == MASKOTLAR[m].0)?;
        let p = pisir(&mut d, None, i, u, kod, 0)?;
        Some((m, p.resim, p.sol, p.tep))
    }).collect()
}
impl Dosya {
    fn ac(kim: &str) -> Option<Self> {
        Self::oku(yolu(kim)?)
    }
    fn oku(yol: std::path::PathBuf) -> Option<Self> {
        let mut f = std::fs::File::open(yol).ok()?;
        let son = f.metadata().ok()?.len();
        let mut b = [0u8; 16];
        f.read_exact(&mut b).ok()?;
        let u16_ = |b: &[u8], i: usize| u16::from_le_bytes([b[i], b[i + 1]]);
        let u32_ = |b: &[u8], i: usize| u32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]]);
        let video = &b[..4] == b"FTL3";
        if !video && &b[..4] != b"FTL2" { return None; }
        let (en, boy, pk, n) = (u16_(&b, 4) as usize, u16_(&b, 6) as usize, f32::from_bits(u32_(&b, 8)), u32_(&b, 12) as usize);
        if !(8..=2048).contains(&en) || !(8..=2048).contains(&boy) || !(0.5..=50.0).contains(&pk) || n > 200 { return None; }
        let mut klipler = vec![];
        for _ in 0..n {
            let mut k = [0u8; 30];
            f.read_exact(&mut k).ok()?;
            let ad = String::from_utf8_lossy(&k[..10]).trim_end_matches('\0').to_string();
            klipler.push(Baslik { ad, n: u16_(&k, 10) as usize, dongu: k[12] != 0, yan: k[13] as f32, ust: k[16] as f32, alt: k[17] as f32, vur: u16_(&k, 14) as i16 as i32, yer: u32_(&k, 18) as u64, kanal: u32_(&k, 22) as usize, boy: u32_(&k, 26) as usize });
        }
        let bas = 16 + 30 * n as u64;
        if klipler.iter().any(|k| k.n == 0 || k.kanal != 40*k.n || k.boy > 256 << 20 || bas + k.yer + (k.kanal + k.boy) as u64 > son) { return None; }
        Some(Self { video, f, en, boy, pk, klipler, bas })
    }
    fn sahneler(&mut self, i: usize) -> Option<Vec<Sahne>> {
        let k = &self.klipler[i];
        self.f.seek(SeekFrom::Start(self.bas + k.yer)).ok()?;
        let mut b = vec![0u8; k.kanal];
        self.f.read_exact(&mut b).ok()?;
        let v: Vec<f32> = b.chunks_exact(2).map(|x| i16::from_le_bytes([x[0], x[1]]) as f32).collect();
        let tut = |v: &[f32], m: bool| Tut { x: v[0] / 100.0, y: v[1] / 100.0, e: v[2] / 500.0, q: v[3] / 1000.0, s: v[4] / 1000.0, m };
        Some(v.chunks_exact(KANAL).map(|v| Sahne { x: v[0] / 100.0, y: v[1] / 100.0, ik: tut(&v[2..7], v[7] != 0.0), ik2: tut(&v[8..13], false), halka: v[13] / 1000.0, dal: v[14] / 1000.0, cam: std::array::from_fn(|i| v[15 + i] / 1000.0), on: v[19] != 0.0 }).collect())
    }
    /// Klibin karesi: büyük alev ve kül bulutu için iki yana, yukarı ve ayakların altına genişleyebilir
    fn olcu(&self, i: usize) -> (usize, usize) { let k = &self.klipler[i]; (self.en + (2.0 * k.yan * self.pk).round() as usize, self.boy + ((k.ust + k.alt) * self.pk).round() as usize) }
    /// Üç katman arka arkaya ve özgün parıltı payları.
    fn kareler(&mut self, ortam: Option<&crate::video::Ortam>, i: usize) -> Option<(Vec<u8>, [usize; 4])> {
        let k = &self.klipler[i];
        self.f.seek(SeekFrom::Start(self.bas + k.yer + k.kanal as u64)).ok()?;
        let mut b = vec![0u8; k.boy];
        self.f.read_exact(&mut b).ok()?;
        let (en, boy) = self.olcu(i);
        let kare = en * boy;
        if kare * k.n * 3 > 256 << 20 { return None; }
        if self.video {
            return crate::video::ac(ortam?, &b, en, boy, k.n).map_err(|e| {
                crate::kayit(&format!("{}: H.264 / Media Foundation (Windows N: Media Feature Pack): {e}", k.ad));
                #[cfg(test)] eprintln!("{}: {e}", k.ad);
            }).ok();
        }
        let mut v = vec![0u8; kare * k.n * 3];
        unsafe {
            let mut h = DECOMPRESSOR_HANDLE::default();
            CreateDecompressor(COMPRESS_ALGORITHM_LZMS, None, &mut h).ok()?;
            let r = Decompress(h, Some(b.as_ptr() as _), b.len(), Some(v.as_mut_ptr() as _), v.len(), None);
            let _ = CloseDecompressor(h);
            r.ok()?;
        }
        for kat in v.chunks_exact_mut(kare * k.n) {
            for j in kare..kat.len() { kat[j] = kat[j].wrapping_add(kat[j - kare]); }
        }
        let pay = paylar(&v[k.n*kare..2*k.n*kare], en, boy);
        Some((v, pay))
    }
}

// ---------- boyama ----------
pub fn srgb(x: f32) -> f32 { if x <= 0.0031308 { x * 12.92 } else { 1.055 * x.powf(1.0 / 2.4) - 0.055 } }
fn dogrusal(x: f32) -> f32 { if x <= 0.04045 { x / 12.92 } else { ((x + 0.055) / 1.055).powf(2.4) } }
/// Temaya göre gövdenin ve alevin ışığı. Gövdenin rengi her temada aynı kalır, yalnız ışık değişir.
/// Alevin rengi, düz bir boya olarak
pub fn alev_rengi(kod: &str) -> u32 {
    let r = isiklar(kod).1;
    let b = r[0].max(r[1]).max(r[2]);
    r.iter().fold(0, |t, k| (t << 8) | (srgb(k / b) * 255.0 + 0.5) as u32)
}
fn isiklar(kod: &str) -> ([f32; 3], [f32; 3], Option<f32>) {
    match kod {
        "kor" => ([1.10, 0.98, 0.90], [1.40, 0.44, 0.08], Some(0.55)),
        "gece" => ([0.90, 0.98, 1.16], [0.16, 0.44, 1.50], Some(0.55)),
        "aksam" => ([1.08, 0.96, 0.99], [1.42, 0.36, 0.27], Some(0.55)),
        "orman" => ([0.95, 1.06, 0.91], [0.42, 1.02, 0.20], Some(0.55)),
        "grafit" => ([0.98, 1.0, 1.05], [0.46, 0.76, 1.22], Some(0.55)),
        "sis" => ([1.0, 1.02, 1.0], [0.02, 0.50, 0.42], Some(0.0)),
        "kiyi" => ([0.92, 1.0, 1.14], [0.12, 0.74, 1.28], Some(0.55)),
        "sakura" => ([1.06, 0.96, 1.02], [1.38, 0.38, 0.68], Some(0.55)),
        "firtina" => ([0.94, 1.0, 1.12], [0.54, 0.44, 1.50], Some(0.55)),
        "sefer" => ([1.04, 0.99, 0.95], [1.38, 0.68, 0.12], Some(0.55)),
        _ => ([1.0; 3], [1.0; 3], None),
    }
}
/// Bir noktanın rengi. g gövdeye, al alevden gelen ışık, p alevin çevresine yayılan parıltı.
/// Renkli temada alevin vurduğu yerler güçlenir, ortası açılır, parlarken rengi beyaza kaçmaz.
fn boya(g: f32, al: f32, p: f32, (govde, alev, oz): &([f32; 3], [f32; 3], Option<f32>)) -> [f32; 3] {
    let yum = |a: f32, b: f32, x: f32| { let t = ((x - a) / (b - a)).clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) };
    let Some(oz) = oz else { return std::array::from_fn(|k| { let r = g * govde[k] + al * alev[k]; r / (1.0 + (r - 0.55).max(0.0) * 0.62) + p * alev[k] }) };
    let (w, l) = (oz * yum(0.80, 1.40, al), al * (1.0 + 1.2 * (1.0 - yum(0.2, 0.7, al))));
    let r: [f32; 3] = std::array::from_fn(|k| g * govde[k] + l * (alev[k] * (1.0 - w) + (alev[k] * 0.35 + 0.75) * w));
    let s = 1.0 / (1.0 + (r[0].max(r[1]).max(r[2]) - 0.8).max(0.0) * 0.75);
    std::array::from_fn(|k| r[k] * s + p * alev[k])
}
/// Küçültme süzgeci: her hedef nokta için kaynaktaki ağırlıklar (Lanczos)
fn agirliklar(kaynak: usize, hedef: usize, oran: f32, kay: f32) -> Vec<(usize, Vec<f32>)> {
    let g = (oran.max(1.0)) * 2.0;
    let sinc = |x: f32| if x.abs() < 1e-5 { 1.0 } else { (std::f32::consts::PI * x).sin() / (std::f32::consts::PI * x) };
    (0..hedef).map(|i| {
        let m = (i as f32 + 0.5 + kay) * oran;
        let (a, b) = (((m - g).floor().max(0.0)) as usize, ((m + g).ceil().max(0.0) as usize).min(kaynak));
        let a = a.min(b);
        let mut w: Vec<f32> = (a..b).map(|j| { let x = (j as f32 + 0.5 - m) / oran.max(1.0); if x.abs() < 2.0 { sinc(x) * sinc(x / 2.0) } else { 0.0 } }).collect();
        // kenardan taşan pay boş sayılır: tam ağırlığa bölünür
        let t = oran.max(1.0);
        w.iter_mut().for_each(|x| *x /= t);
        (a, w)
    }).collect()
}
/// Hazır klip: bütün kareleri tek resimde, aralarında bir nokta boşlukla
pub struct Pismis { pub ad: String, pub resim: Resim, kol: usize, en: usize, boy: usize, sol: f32, tep: f32, pub sahne: Vec<Sahne>, dongu: bool, vur: i32, sira: u32 }

/// `u`: bir birimin ekrandaki nokta sayısı
/// Parıltının ışıktan ne kadar uzağa vardığı (birim), geniş bulanıklığın 2,3 katı
const ERIM: f32 = 0.085 * BOY * 2.3;
/// Parlayan noktaların bütün karelerde sol, sağ, üst ve alt kenara en yakın uzaklığı; hiç parlamıyorsa çok uzak
fn paylar(isik: &[u8], ke: usize, kb: usize) -> [usize; 4] {
    let esik = (0..=255u8).find(|v| dogrusal(*v as f32 / 255.0) * 2.0 > 0.75).unwrap_or(255);
    let mut b = [usize::MAX / 2; 4];
    for (i, s) in isik.chunks_exact(ke).enumerate() {
        let (Some(x), Some(z)) = (s.iter().position(|v| *v >= esik), s.iter().rev().position(|v| *v >= esik)) else { continue };
        let y = i % kb;
        b = [b[0].min(x), b[1].min(z), b[2].min(y), b[3].min(kb - 1 - y)];
    }
    b
}
fn pisir(d: &mut Dosya, ortam: Option<&crate::video::Ortam>, i: usize, u: f32, kod: &str, sira: u32) -> Option<Pismis> {
    let sahne = d.sahneler(i)?;
    let (ham, pay) = d.kareler(ortam, i)?;
    let ((ke, kb), n) = (d.olcu(i), d.klipler[i].n);
    let kare = ke * kb;
    let (orta, ust) = (EN / 2.0 + d.klipler[i].yan, TABAN + d.klipler[i].ust);
    let oran = d.pk / u;
    // parıltı ışığın kendisinden uzağa yayılır: hangi yanda kareden taşıyorsa orada pay bırakılır
    let [psol, psag, pust, palt] = pay.map(|bos| ((ERIM - bos as f32 / d.pk).max(0.0) * u).ceil() as usize);
    let (en, boy) = ((2.0 * orta * u).ceil() as usize + psol + psag, ((ust + BOY - TABAN + d.klipler[i].alt) * u).ceil() as usize + pust + palt);
    let hboy = BOY * u;
    // ayağın bastığı çizgi ve orta eksen tam noktaya otursun
    let (sol, tep) = ((orta * u).round(), (ust * u).round());
    let (kx, ky) = (orta * u - sol, ust * u - tep);
    let (wx, wy) = (agirliklar(ke, en, oran, kx - psol as f32), agirliklar(kb, boy, oran, ky - pust as f32));
    let coz: Vec<f32> = (0..256).map(|i| dogrusal(i as f32 / 255.0) * 2.0).collect();
    let duz: Vec<f32> = (0..256).map(|i| i as f32 / 255.0).collect();
    let kodla: Vec<u8> = (0..4097).map(|i| (srgb(i as f32 / 4096.0) * 255.0 + 0.5) as u8).collect();
    let isik = isiklar(kod);
    let kol = (2048 / (en + 1)).clamp(1, n);
    let sat = n.div_ceil(kol);
    let (ae, ab) = (kol * (en + 1), sat * (boy + 1));
    let mut cikti = vec![0u8; ae * ab * 4];
    let (mut ara, mut kat) = (vec![0f32; en * kb], [vec![0f32; en * boy], vec![0f32; en * boy], vec![0f32; en * boy]]);
    let cekirdek = |s: f32| { let r = (s * 2.6).ceil() as i32; let mut k: Vec<f32> = (-r..=r).map(|i| (-(i as f32 / s).powi(2) / 2.0).exp()).collect(); let t: f32 = k.iter().sum(); k.iter_mut().for_each(|x| *x /= t); k };
    let paralar = [(cekirdek(0.03 * hboy), 0.16 * 2.2), (cekirdek(0.085 * hboy), 0.17 * 2.2 * if isik.2.is_some() { 1.7 } else { 1.0 })];
    let (mut par, mut gec, mut par2) = (vec![0f32; en * boy], vec![0f32; en * boy], vec![0f32; en * boy]);
    for f in 0..n {
        for k in 0..3 {
            let s = &ham[(k * n + f) * kare..][..kare];
            let t = if k == 2 { &duz } else { &coz };
            for y in 0..kb {
                let sr = &s[y * ke..][..ke];
                let h = &mut ara[y * en..][..en];
                if sr.iter().all(|x| *x == 0) { h.fill(0.0); continue; }
                for (x, (a, w)) in wx.iter().enumerate() { h[x] = w.iter().zip(&sr[*a..]).map(|(w, v)| w * t[*v as usize]).sum(); }
            }
            for (y, (a, w)) in wy.iter().enumerate() {
                let h = &mut kat[k][y * en..][..en];
                h.fill(0.0);
                for (j, w) in w.iter().enumerate() { for (h, v) in h.iter_mut().zip(&ara[(a + j) * en..][..en]) { *h += w * v; } }
            }
        }
        // alevin çevresine yayılan yumuşak parıltı
        par.fill(0.0);
        for (c, guc) in &paralar {
            let r = c.len() / 2;
            for y in 0..boy { for x in 0..en { let mut t = 0.0; for (i, w) in c.iter().enumerate() { let q = x + i; if q >= r && q - r < en { t += w * (kat[1][y * en + q - r] - 0.75).max(0.0); } } gec[y * en + x] = t; } }
            par2.fill(0.0);
            for y in 0..boy { for (i, w) in c.iter().enumerate() { let q = y + i; if q >= r && q - r < boy { for x in 0..en { par2[y * en + x] += w * gec[(q - r) * en + x]; } } } }
            for (p, v) in par.iter_mut().zip(&par2) { *p += v * guc; }
        }
        let (ox, oy) = ((f % kol) * (en + 1), (f / kol) * (boy + 1));
        for y in 0..boy { for x in 0..en {
            let j = y * en + x;
            let (g, al, a, p) = (kat[0][j].max(0.0), kat[1][j].max(0.0), kat[2][j].clamp(0.0, 1.0), par[j]);
            if a <= 0.002 && p <= 0.0004 { continue; }
            let c = ((oy + y) * ae + ox + x) * 4;
            let r = boya(g, al, p, &isik);
            for k in 0..3 { cikti[c + 2 - k] = kodla[(r[k].clamp(0.0, 1.0) * 4096.0) as usize]; }
            cikti[c + 3] = (a * 255.0 + 0.5) as u8;
        } }
    }
    let b = &d.klipler[i];
    Some(Pismis { ad: b.ad.clone(), resim: Resim { en: ae as u32, boy: ab as u32, veri: cikti }, kol, en, boy, sol: sol + psol as f32, tep: tep + pust as f32, sahne, dongu: b.dongu, vur: b.vur, sira })
}

struct Asci { ver: Sender<(String, f32, &'static str, u32)>, al: Receiver<std::result::Result<Pismis, (String, u32)>>, sira: Arc<AtomicU32> }
impl Asci {
    fn yeni(h: HWND, m: u32, kim: &str) -> Option<(Self, HashMap<String, Olcu>)> {
        let mut d = Dosya::ac(kim)?;
        let olculer: HashMap<String, Olcu> = (0..d.klipler.len()).filter_map(|i| { let s = d.sahneler(i)?; let k = &d.klipler[i]; (!s.is_empty()).then(|| (k.ad.clone(), Olcu { x: s.last().unwrap().x, vur: k.vur })) }).collect();
        // duruşu eksik dosyayla maskot hiç görünmezdi, kaydı düşsün
        if let Some(k) = SAKIN.iter().find(|k| !olculer.contains_key(**k)) { crate::kayit(&format!("{kim}: {k} eksik, maskot acilmadi")); return None; }
        let (ver, isler) = channel::<(String, f32, &'static str, u32)>();
        let (gonder, al) = channel();
        let sira = Arc::new(AtomicU32::new(0));
        let (son, h) = (sira.clone(), h.0 as usize);
        std::thread::spawn(move || {
            // COM ve MF işçi boyunca açık, çözücü yalnız klip boyunca.
            let ortam = d.video.then(crate::video::baslat).transpose().unwrap_or_else(|e| {
                crate::kayit(&format!("Media Foundation açılamadı (Windows N: Media Feature Pack): {e}"));
                None
            });
            let mut okunamayan: Vec<String> = vec![];
            for (ad, u, kod, s) in isler {
                // boyut ya da tema bu arada değiştiyse eskisi hazırlanmaz
                if s != son.load(SeqCst) { continue; }
                let bas = Instant::now();
                let i = d.klipler.iter().position(|k| k.ad == ad);
                // tek klip bozuk çıkarsa öbürleri hazırlanmaya devam eder
                let r = i.and_then(|i| std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| pisir(&mut d, ortam.as_ref(), i, u, kod, s))).ok().flatten());
                if let Some(i) = i && crate::olay::DENEME.load(SeqCst) { crate::kayit(&format!("{ad}: {} kare {} ms", d.klipler[i].n, bas.elapsed().as_millis())); }
                if r.is_none() && !okunamayan.contains(&ad) { crate::kayit(&format!("fitil karesi okunamadi: {ad}")); okunamayan.push(ad.clone()); }
                if gonder.send(r.ok_or((ad, s))).is_err() { return; }
                unsafe { let _ = PostMessageW(Some(HWND(h as _)), m, WPARAM(0), LPARAM(0)); }
            }
        });
        Some((Self { ver, al, sira }, olculer))
    }
}
#[derive(Clone, Copy)]
struct Olcu { x: f32, vur: i32 }

// ---------- sahneleme ----------
/// Fitil'in durduğu yer. Çubuk değişse de adla anıldığı için doğru yere gider.
#[derive(Clone, PartialEq, Debug)]
pub enum Yer {
    Yuva,
    Simge(String),
    /// bu simgenin hemen solu
    Once(String),
    /// bu simge ile sağındakinin arası
    Ara(String),
    /// kaçıncı limitin sayısı; iki halkanın ortası; hoparlörün, Başlat'ın sağı
    Halka(usize), Halter, Ses, Baslat,
    /// saatin solu; son rakamının tepesi
    Saat, Rakam,
    Serbest(f32),
    /// kapanan simgenin son durduğu nokta
    Bos(f32),
}
#[derive(Clone, Debug)]
enum Adim {
    /// klip, kaç kez
    Oyna(&'static str, u32),
    Git(Yer),
    /// sıradaki dakika değişimine kadar durduğu yerde bekler
    DakikaBekle,
}
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Gosteri { Bak, Kota, Tekme, Otur, Ritim, Selam, Gez, Sevin, Sandvic, Sus, Tut, Halter, Yapisti, Kutuk, Pencere, Kilik, Trambolin, Yanma, Garson, Miknatis, Kule, Bumerang, Semsiye, Domino, Gecit, Hapsir, Inat, Nobet,
    // çubuk boydan boyayken boş kalan yanlarda oynananlar
    Koz, Yildiz, Golge,
    // simgesi tanınan uygulamaya özel olanlar
    Klasor, Sohbet, Muzik, Kol, Sekme, Ampul, Ozcekim, Kod, Misir, Kalem, Toplanti, Tamirci, Ressam, Okur, Hesap, Sikistir, Yonetmen, Koruma,
    // haber: simgenin tepesinden el sallar
    Cagir }
impl Gosteri {
    /// Tanıdığı uygulamanın üstünde yaptığı
    pub fn uygulama(c: Cesit) -> Option<Self> {
        use Cesit as C;
        Some(match c {
            // posta ve indirilenler de içinden kâğıt uçuşan bir yerdir
            C::Klasor | C::Posta | C::Indirme => Self::Klasor,
            C::Sohbet => Self::Sohbet, C::Muzik => Self::Muzik, C::Oyun => Self::Kol, C::Tarayici => Self::Sekme, C::Zeka => Self::Ampul,
            C::Mesaj | C::Sosyal | C::Foto => Self::Ozcekim,
            C::Toplanti => Self::Toplanti,
            C::Kod | C::Uzak => Self::Kod,
            C::Film => Self::Misir, C::Kurgu => Self::Yonetmen,
            C::Yazi => Self::Kalem,
            C::Okuma => Self::Okur, C::Tablo => Self::Hesap, C::Arsiv => Self::Sikistir,
            C::Cizim => Self::Ressam,
            C::Ayar | C::Kati => Self::Tamirci,
            C::Guvenlik => Self::Koruma,
            // kendi hareketi yok, genel şakalar
            C::Magaza => return None,
        })
    }
    pub fn uygulamali(self) -> bool { matches!(self, Self::Klasor | Self::Sohbet | Self::Muzik | Self::Kol | Self::Sekme | Self::Ampul | Self::Ozcekim | Self::Kod | Self::Misir | Self::Kalem | Self::Toplanti | Self::Tamirci | Self::Ressam | Self::Okur | Self::Hesap | Self::Sikistir | Self::Yonetmen | Self::Koruma) }
    /// Boş yanda oynanır: sağında ve solunda bu kadar yer ister, birim
    pub fn yanda(self) -> Option<(f32, f32)> { match self { Self::Koz => Some((26.0, 44.0)), Self::Yildiz => Some((26.0, 46.0)), Self::Golge => Some((60.0, 112.0)), _ => None } }
    pub fn kucuk(self) -> bool { matches!(self, Self::Otur | Self::Selam | Self::Gez | Self::Hapsir | Self::Inat | Self::Nobet) }
    /// Aynı gösteri en az kaç saniye sonra yeniden gelir
    pub fn ara(self, oyuncu: bool) -> u64 {
        match self {
            _ if self.uygulamali() => if oyuncu { 720 } else { 1800 },
            // yanma hep sürpriz kalsın
            Self::Yanma => if oyuncu { 3600 } else { 7200 },
            Self::Hapsir | Self::Inat | Self::Nobet => 420,
            _ if self.yanda().is_some() => if oyuncu { 2700 } else { 5400 },
            _ if self.kucuk() => 60,
            _ => if oyuncu { 1800 } else { 3600 },
        }
    }
}

/// Küçük rastgele sayı üreteci
#[derive(Clone, Copy)]
pub struct Zar(u32);
impl Default for Zar { fn default() -> Self { let mut z = Self(unsafe { windows::Win32::System::SystemInformation::GetTickCount() }.wrapping_mul(2_654_435_761) | 1); for _ in 0..4 { z.at(); } z } }
impl Zar {
    pub fn at(&mut self) -> f32 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 17; self.0 ^= self.0 << 5; (self.0 % 10_000) as f32 / 10_000.0 }
    pub fn arasi(&mut self, a: f32, b: f32) -> f32 { a + (b - a) * self.at() }
    pub fn biri<'a, T>(&mut self, l: &'a [T]) -> Option<&'a T> { l.get(((self.at() * l.len() as f32) as usize).min(l.len().saturating_sub(1))) }
}

struct Klip { firca: CompositionSurfaceBrush, kol: usize, en: usize, boy: usize, sol: f32, tep: f32, sahne: Vec<Sahne>, dongu: bool, vur: i32, son: Instant }
struct Yol { a: Yer, b: Yer, klipler: Vec<(&'static str, f32, f32)>, i: usize }

pub struct Fitil {
    /// hangi maskot (MASKOTLAR sırası)
    pub kim: usize,
    asci: Asci,
    olculer: HashMap<String, Olcu>,
    klipler: HashMap<String, Klip>,
    istenen: Vec<String>,
    kutu: SpriteVisual,
    u: f32,
    kod: &'static str,
    yer: Yer,
    adimlar: VecDeque<Adim>,
    yol: Option<Yol>,
    /// oynayan klip, karesi (kesirli), kalan tekrar
    klip: String,
    kare: f32,
    tekrar: u32,
    cizilen: (String, usize),
    /// çizili resmin içinde ayağın bastığı nokta
    kose: (f32, f32),
    /// adıyla anılan yerler ve son göründükleri nokta
    bilinen: Vec<(Yer, f32)>,
    /// kareleri eksik kalan klip ne zamandır bekleniyor
    eksik: Option<Instant>,
    pub sahne: Sahne,
    son: Instant,
    hiz: f32,
    pub acele: bool,
    /// bir sonraki ve şimdiki gösterinin yolu dalışla mı
    dalacak: bool,
    dalsin: bool,
    /// müzik çalıyor mu
    pub caliyor: bool,
    pub uyuyor: bool,
    /// ne zaman kırpacak, etrafa bakacak, gösteri yapacak
    kirp: Instant,
    bakin: Instant,
    pub gosteri: Instant,
    pub kucuk: Instant,
    /// boş yandaki sıradaki sahne
    pub yanda: Instant,
    /// en yenisi sonda
    son_gosteriler: Vec<(Gosteri, Instant)>,
    pub oynayan: Option<Gosteri>,
    /// bu karede ayağı saate değdi
    pub vurdu: bool,
    zar: Zar,
    /// klip bittiğinde durduğu yerden ne kadar uzakta kaldı, birim
    kay: f32,
    yerinde: bool,
    /// simgelerin arası tam boya göre ne kadar dar: simgeden simgeye yürüyüşler ona göre kısalır
    pub aralik: f32,
}

const SAKIN: [&str; 3] = ["dur", "kirp", "etraf"];
/// Yalnız Manta'da olan yol klipleri: sağa ve sola
const DALIS: [&str; 2] = ["dalisR", "dalisL"];
const UYKU: [&str; 3] = ["uyuBas", "uyur", "uyan"];
fn sonra(sn: f32) -> Instant { Instant::now() + std::time::Duration::from_millis((sn * 1000.0) as u64) }
fn klipleri(g: Gosteri) -> &'static [&'static str] {
    use Gosteri::*;
    match g {
        Bak => &["bak"], Kota => &["kota"], Tekme => &["tekme"], Selam => &["selam"], Gez => &["etraf"],
        Otur => &["cik", "oturBas", "oturur", "kalk", "in"], Ritim => &["cik", "ritim", "in"], Sevin => &["cik", "oturBas", "sevin", "selam", "in"], Cagir => &["cik", "selam", "in"],
        Sandvic => &["sandvic"], Sus => &["sus"], Tut => &["tutBas", "tutuyor", "tutSon"], Halter => &["halter"], Yapisti => &["yapisti"],
        Kutuk => &["cik", "kutuk"], Pencere => &["pencere"], Kilik => &["kilik"], Trambolin => &["cik", "trambolin", "in"],
        Yanma => &["yanma", "dogus"], Garson => &["garson"], Miknatis => &["miknatis"], Kule => &["kule"], Bumerang => &["bumerang"], Semsiye => &["semsiye"], Gecit => &["gecit"],
        Domino => &["cik", "domino", "in"], Hapsir => &["hapsir"], Inat => &["inat"], Nobet => &["nobet"],
        Koz => &["koz1", "koz2"], Yildiz => &["yildiz"], Golge => &["golge", "golge2"],
        Klasor => &["cik", "klasor", "klasor2", "in"], Sohbet => &["cik", "sohbet", "in"], Muzik => &["cik", "muzBas", "muzik", "muzSon", "in"], Kol => &["cik", "kol", "in"], Sekme => &["cik", "sekme", "in"],
        Ampul => &["cik", "ampul", "in"], Ozcekim => &["cik", "ozcekim", "in"], Kod => &["cik", "kod", "in"], Misir => &["cik", "misir", "in"], Kalem => &["cik", "kalem", "in"],
        Toplanti => &["cik", "toplanti"], Tamirci => &["cik", "tamirci", "in"], Ressam => &["cik", "ressam", "in"],
        Okur => &["cik", "okur", "in"], Hesap => &["cik", "hesap", "in"], Sikistir => &["cik", "sikistir", "in"],
        Yonetmen => &["cik", "yonetmen", "in"], Koruma => &["cik", "koruma", "in"],
    }
}

impl Fitil {
    pub fn yeni(c: &Cizer, h: HWND, m: u32, kim: usize) -> Option<Self> {
        let (asci, olculer) = Asci::yeni(h, m, MASKOTLAR[kim].0)?;
        let kutu = c.comp.CreateSpriteVisual().ok()?;
        let s = Instant::now();
        Some(Self { kim, asci, olculer, klipler: HashMap::new(), istenen: vec![], kutu, u: 0.0, kod: "", yer: Yer::Yuva, adimlar: VecDeque::new(), yol: None, klip: "dur".into(), kare: 0.0, tekrar: 0, cizilen: (String::new(), 0), kose: (0.0, 0.0), bilinen: vec![], eksik: None,
            sahne: Sahne::default(), son: s, hiz: 1.0, acele: false, dalacak: false, dalsin: false, caliyor: false, uyuyor: false, kirp: sonra(3.0), bakin: sonra(20.0), gosteri: sonra(75.0), kucuk: sonra(30.0), yanda: sonra(60.0), son_gosteriler: vec![], oynayan: None, vurdu: false, zar: Zar::default(), kay: 0.0, aralik: 1.0, yerinde: false })
    }

    /// Çubuğun boyu ya da teması değişti: kareler yeniden hazırlanır.
    pub fn giydir(&mut self, u: f32, kod: &'static str) -> Result<()> {
        if (u - self.u).abs() < 0.001 && kod == self.kod && !self.klipler.is_empty() { return Ok(()); }
        (self.u, self.kod) = (u, kod);
        self.asci.sira.fetch_add(1, SeqCst);
        self.klipler.clear();
        self.istenen.clear();
        self.cizilen = (String::new(), 0);
        self.eve();
        self.kutu.SetSize(v2(0.0, 0.0))?;
        self.iste(&SAKIN);
        Ok(())
    }
    fn iste(&mut self, l: &[&str]) {
        for k in l {
            // dosyada olmayan klip hiç istenmez, istek boşuna dönüp durmasın
            if !self.olculer.contains_key(*k) || self.klipler.contains_key(*k) || self.istenen.iter().any(|x| x == k) { continue; }
            self.istenen.push(k.to_string());
            let _ = self.asci.ver.send((k.to_string(), self.u, self.kod, self.asci.sira.load(SeqCst)));
        }
    }
    /// Arkada hazırlanan kareler geldi
    pub fn geldi(&mut self, c: &Cizer) -> Result<()> {
        while let Ok(p) = self.asci.al.try_recv() {
            let p = match p {
                Ok(p) => p,
                // sonra yeniden istenebilsin
                Err((ad, sira)) => { if sira == self.asci.sira.load(SeqCst) { self.istenen.retain(|x| *x != ad); } continue; }
            };
            if p.sira != self.asci.sira.load(SeqCst) { continue; }
            self.istenen.retain(|x| *x != p.ad);
            let b = c.bitmap(&p.resim)?;
            let (e, y) = (p.resim.en as f32, p.resim.boy as f32);
            let firca = c.yuzey(e, y, |dc| unsafe { dc.DrawBitmap(&b, Some(&dik(0.0, 0.0, e, y)), 1.0, windows::Win32::Graphics::Direct2D::D2D1_INTERPOLATION_MODE_NEAREST_NEIGHBOR, None, None); Ok(()) })?;
            firca.SetStretch(CompositionStretch::None)?;
            firca.SetHorizontalAlignmentRatio(0.0)?;
            firca.SetVerticalAlignmentRatio(0.0)?;
            self.klipler.insert(p.ad, Klip { firca, kol: p.kol, en: p.en, boy: p.boy, sol: p.sol, tep: p.tep, sahne: p.sahne, dongu: p.dongu, vur: p.vur, son: Instant::now() });
        }
        Ok(())
    }
    /// Uzun süredir oynamayan klipler bellekten düşer.
    pub fn topla(&mut self) {
        if self.oynayan.is_some() { return; }
        let (klip, uyuyor) = (self.klip.clone(), self.uyuyor);
        self.klipler.retain(|k, v| SAKIN.contains(&k.as_str()) || *k == klip || (uyuyor && UYKU.contains(&k.as_str())) || v.son.elapsed().as_secs() < 40);
    }
    /// Duruşunun kareleri herhangi bir nedenle eksik kaldıysa yeniden ister.
    pub fn tamamla(&mut self) { if !self.hazir() { self.iste(&SAKIN); } }
    pub fn kutu(&self) -> &SpriteVisual { &self.kutu }
    pub fn hazir(&self) -> bool { SAKIN.iter().all(|k| self.klipler.contains_key(*k)) }
    pub fn bosta(&self) -> bool { self.oynayan.is_none() && self.adimlar.is_empty() && self.yol.is_none() && !self.uyuyor && self.yer == Yer::Yuva }
    /// Hızlı akan bir hareket mi var, yoksa seyrek bakmak yeter mi?
    pub fn canli(&self) -> bool { self.yol.is_some() || matches!(self.adimlar.front(), Some(Adim::DakikaBekle)) || (self.klip != "dur" && self.klip != "uyur") }
    /// Her şeyi bırakıp yuvada durur (çubuk gizlenince, boyut değişince).
    pub fn eve(&mut self) {
        self.adimlar.clear();
        (self.yol, self.oynayan, self.acele, self.uyuyor, self.hiz) = (None, None, false, false, 1.0);
        self.yer = Yer::Yuva;
        (self.klip, self.kare, self.tekrar) = ("dur".into(), 0.0, 0);
        self.sahne = Sahne::default();
        self.kay = 0.0;
        self.son = Instant::now();
        self.yerinde = false;
    }

    /// Gittiği ya da üstünde oynadığı simge kapanırsa maskot yuvasına ışınlanmaz: simgenin son durduğu yere varır,
    /// gösterinin kalanını bırakıp evine döner. `yer` artık olmayan yer için boş döner.
    pub fn yerleri_tut(&mut self, yer: &dyn Fn(&Yer) -> Option<f32>) {
        let adli = |y: &&Yer| matches!(y, Yer::Simge(_) | Yer::Once(_) | Yer::Ara(_));
        let mut l: Vec<Yer> = vec![];
        let yol = self.yol.iter().flat_map(|y| [&y.a, &y.b]);
        let adim = self.adimlar.iter().filter_map(|a| if let Adim::Git(y) = a { Some(y) } else { None });
        for y in std::iter::once(&self.yer).chain(yol).chain(adim).filter(adli) { if !l.contains(y) { l.push(y.clone()); } }
        let eski = std::mem::take(&mut self.bilinen);
        for y in l {
            if let Some(x) = yer(&y) { self.bilinen.push((y, x)); continue; }
            let yeni = eski.iter().find(|b| b.0 == y).map_or(Yer::Yuva, |b| Yer::Bos(b.1));
            let ustte = self.yer == y && self.yol.is_none();
            if self.yer == y { self.yer = yeni.clone(); }
            if let Some(l) = &mut self.yol { for k in [&mut l.a, &mut l.b] { if *k == y { *k = yeni.clone(); } } }
            if !ustte { self.adimlar.retain(|a| matches!(a, Adim::Git(Yer::Yuva))); continue; }
            // üstündeyken kapandıysa acele eder: yeni çıktıysa hemen iner, başladıysa hareketini bitirip iner
            (self.tekrar, self.acele) = (0, true);
            for a in &mut self.adimlar { if let Adim::Oyna(_, n) = a { *n = 1; } }
            if self.klip == "cik" && let Some(i) = self.adimlar.iter().position(|a| matches!(a, Adim::Oyna("in", _))) { self.adimlar.drain(..i); }
        }
    }

    /// Gösterinin kareleri; hazır değilse arkada hazırlatır.
    pub fn hazirla(&mut self, g: Gosteri, hedef: &Yer) -> bool {
        let mut l: Vec<&str> = klipleri(g).to_vec();
        if *hedef != self.yer { l.extend(["kosBasR", "kosR", "kosDurR", "kosBasL", "kosL", "kosDurL", "yurBasR", "yurR", "yurDurR", "yurBasL", "yurL", "yurDurL"]); if self.dalacak { l.extend(DALIS.iter().filter(|k| self.olculer.contains_key(**k))); } }
        l.push("dur");
        self.iste(&l);
        for k in &l { if let Some(k) = self.klipler.get_mut(*k) { k.son = Instant::now(); } }
        l.iter().all(|k| self.klipler.contains_key(*k))
    }
    /// Gösterinin adımlarını sıraya koyar.
    pub fn basla(&mut self, g: Gosteri, hedef: Yer) -> bool {
        if !self.hazirla(g, &hedef) { return false; }
        self.adimlar.clear();
        if hedef != self.yer { self.adimlar.push_back(Adim::Git(hedef)); }
        let tur = 1 + (self.zar.at() * 3.0) as u32;
        let o = |k, n| Adim::Oyna(k, n);
        self.adimlar.extend(match g {
            Gosteri::Tekme => vec![Adim::DakikaBekle, o("tekme", 1)],
            Gosteri::Otur => vec![o("cik", 1), o("oturBas", 1), o("oturur", tur + 1), o("kalk", 1), o("in", 1)],
            Gosteri::Ritim => vec![o("cik", 1), o("ritim", tur + 1), o("in", 1)],
            Gosteri::Sevin => vec![o("cik", 1), o("oturBas", 1), o("sevin", 1), o("selam", 2), o("in", 1)],
            Gosteri::Cagir => vec![o("cik", 1), o("selam", 4), o("in", 1)],
            // gerçekten bir şey çalıyorsa daha uzun dinler
            Gosteri::Muzik => vec![o("cik", 1), o("muzBas", 1), o("muzik", if self.caliyor { tur + 2 } else { 2 }), o("muzSon", 1), o("in", 1)],
            // gölge kendi klibini onunla aynı anda oynar
            Gosteri::Golge => vec![o("golge", 1)],
            // dakika değişene kadar tutar
            Gosteri::Tut => vec![o("tutBas", 1), o("tutuyor", 99), o("tutSon", 1)],
            _ => klipleri(g).iter().map(|k| o(k, 1)).collect(),
        });
        self.adimlar.push_back(Adim::Git(Yer::Yuva));
        self.oynayan = Some(g);
        // bir sonraki yolunu dalarak mı gidecek? Kareleri önceden istensin diye şimdiden belli olur.
        self.dalsin = self.dalacak;
        self.dalacak = self.zar.at() < 0.2;
        self.son_gosteriler.retain(|x| x.0 != g);
        self.son_gosteriler.push((g, Instant::now()));
        // bekleyen duruş yarıda kesilir, ilk karesi zaten aynıdır
        if self.klip == "dur" { self.tekrar = 0; self.siradaki_klip(); }
        true
    }
    /// Uzun süredir oynamamışlardan biri; hepsi yeniyse en eskisi
    pub fn sec(&mut self, l: &[Gosteri], oyuncu: bool) -> Option<Gosteri> {
        let s = &self.son_gosteriler;
        let u: Vec<Gosteri> = l.iter().copied().filter(|g| s.iter().rposition(|x| x.0 == *g).is_none_or(|i| s[i].1.elapsed().as_secs() > g.ara(oyuncu) && (g.kucuk() || s.len() - i > 8))).collect();
        if u.is_empty() { return s.iter().filter(|x| x.0 != Gosteri::Yanma).map(|x| x.0).find(|g| l.contains(g)); }
        self.zar.biri(&u).copied()
    }
    /// Uygulamaya özel gösterilerden biri: önce hiç yapmadıkları, sonra çoktandır yapmadıkları
    pub fn uygulama_sec(&mut self, l: &[Gosteri], oyuncu: bool) -> Option<Gosteri> {
        let s = &self.son_gosteriler;
        let hic: Vec<Gosteri> = l.iter().copied().filter(|g| !s.iter().any(|x| x.0 == *g)).collect();
        if !hic.is_empty() { return self.zar.biri(&hic).copied(); }
        let u: Vec<Gosteri> = l.iter().copied().filter(|g| self.dinlendi(*g, g.ara(oyuncu))).collect();
        self.zar.biri(&u).copied()
    }
    pub fn dinlendi(&self, g: Gosteri, sn: u64) -> bool { self.son_gosteriler.iter().rev().find(|x| x.0 == g).is_none_or(|x| x.1.elapsed().as_secs() > sn) }
    pub fn gosteri_kur(&mut self, oyuncu: bool) { let sn = if oyuncu { self.zar.arasi(75.0, 150.0) } else { self.zar.arasi(300.0, 540.0) }; self.gosteri = sonra(sn); }
    pub fn kucuk_kur(&mut self, oyuncu: bool) { let sn = if oyuncu { self.zar.arasi(20.0, 45.0) } else { self.zar.arasi(45.0, 100.0) }; self.kucuk = sonra(sn); }
    pub fn yanda_kur(&mut self, oyuncu: bool) { let sn = if oyuncu { self.zar.arasi(420.0, 720.0) } else { self.zar.arasi(1080.0, 1680.0) }; self.yanda = sonra(sn); }
    /// Bu maskotun kareleri arasında gösterinin klipleri var mı?
    pub fn bilir(&self, g: Gosteri) -> bool { klipleri(g).iter().all(|k| self.olculer.contains_key(*k)) }
    /// Gölgenin o karesini verilen parçaya giydirir. Dönen: ayağının bastığı nokta, resmin içinde.
    pub fn golge_ver(&self, v: &SpriteVisual) -> Result<Option<(f32, f32)>> {
        let Some(k) = self.klipler.get("golge2") else { return Ok(None) };
        let i = if self.klip == "golge" { (self.kare as usize).min(k.sahne.len() - 1) } else { return Ok(None) };
        k.firca.SetOffset(v2(-(((i % k.kol) * (k.en + 1)) as f32), -(((i / k.kol) * (k.boy + 1)) as f32)))?;
        v.SetBrush(&k.firca)?;
        v.SetSize(v2(k.en as f32, k.boy as f32))?;
        Ok(Some((k.sol, k.tep)))
    }
    pub fn uyu(&mut self) { if self.bosta() { self.iste(&UYKU); if UYKU.iter().all(|k| self.klipler.contains_key(*k)) { self.uyuyor = true; self.oynat("uyuBas", 1); } } }
    pub fn uyan(&mut self) { if self.uyuyor && self.klip == "uyur" { self.uyuyor = false; self.oynat("uyan", 1); } }
    /// Çubuk gelirken yuvadan fırlar.
    pub fn firla(&mut self) -> bool { if !self.klipler.contains_key("gel") { self.iste(&["gel"]); return false; } self.eve(); self.oynat("gel", 1); true }
    pub fn onceden(&mut self) { self.iste(&["gel"]); if let Some(k) = self.klipler.get_mut("gel") { k.son = Instant::now(); } }

    /// Klip içindeki yolun, simgelerin gerçek aralığına göre karşılığı, birim
    fn yolu(&self, klip: &str, x: f32) -> f32 {
        match klip { "kilik" | "sandvic" => x * self.aralik, "gecit" => x + (self.aralik - 1.0) * (x - 39.2).max(0.0), _ => x }
    }
    fn oynat(&mut self, k: &str, n: u32) { (self.klip, self.kare, self.tekrar) = (k.into(), 0.0, n.saturating_sub(1)); if let Some(k) = self.klipler.get_mut(k) { k.son = Instant::now(); } }

    /// Bir yerden bir yere: başlama, tam sayıda adım, durma. Artan mesafe bütün yola yayılır, ayak kaymaz.
    fn yola_cik(&mut self, b: Yer, yer: &dyn Fn(&Yer) -> f32) {
        let fark = (yer(&b) - yer(&self.yer)) / self.u - self.kay;
        if fark.abs() < 1.5 { (self.yer, self.kay) = (b, 0.0); return self.siradaki_klip(); }
        let sag = fark > 0.0;
        // Manta uzaktaki simgeye kimi zaman dalarak gider: çubuğun üstünden suya girer, varacağı yerde çıkar. Eve hep yüzerek döner.
        let dal = DALIS[usize::from(!sag)];
        if std::mem::take(&mut self.dalsin) && (100.0..900.0).contains(&fark.abs()) && !self.adimlar.is_empty() && self.klipler.contains_key(dal) {
            self.oynat(dal, 1);
            self.yol = Some(Yol { a: self.yer.clone(), b, klipler: vec![(dal, 0.0, 1.0)], i: 0 });
            return;
        }
        let kos = fark.abs() > 82.0;
        let [ba, d, du]: [&'static str; 3] = match (kos, sag) { (true, true) => ["kosBasR", "kosR", "kosDurR"], (true, false) => ["kosBasL", "kosL", "kosDurL"], (false, true) => ["yurBasR", "yurR", "yurDurR"], (false, false) => ["yurBasL", "yurL", "yurDurL"] };
        let x = |k: &str| self.olculer.get(k).map_or(1.0, |o| o.x.abs());
        let n = ((fark.abs() - x(ba) - x(du)) / x(d)).round().max(0.0) as usize;
        let top = x(ba) + x(du) + n as f32 * x(d);
        let mut l = vec![(ba, 0.0, x(ba) / top)];
        for i in 0..n { let a = (x(ba) + i as f32 * x(d)) / top; l.push((d, a, a + x(d) / top)); }
        l.push((du, 1.0 - x(du) / top, 1.0));
        self.oynat(ba, 1);
        self.yol = Some(Yol { a: self.yer.clone(), b, klipler: l, i: 0 });
    }
    fn siradaki_klip(&mut self) {
        if self.uyuyor { return self.oynat("uyur", 1); }
        match self.adimlar.front() {
            Some(Adim::Oyna(k, n)) => { let (k, n) = (*k, *n); self.adimlar.pop_front(); self.oynat(k, n); }
            // yol ve bekleme, yerleri bilen `adim` içinde çözülür
            Some(_) => self.oynat("dur", 1),
            None => { self.oynayan = None; self.acele = false; self.oynat("dur", 1); }
        }
    }
    /// Tekmenin ayağı saate değene kadar geçecek süre, sn
    fn vurusa(&self, klip: &str) -> f32 { self.olculer.get(klip).map_or(2.0, |o| o.vur as f32 / 60.0) }
    /// Yuvadan saate gidip dakikaya dokunacak kadar süre, sn
    pub fn saate_suresi(&self, uzaklik: f32, g: Gosteri) -> f32 { 1.4 + uzaklik.abs() / self.u.max(0.1) / 150.0 + if g == Gosteri::Tut { 4.4 } else { self.vurusa("tekme") } }

    /// Bir adım ilerler. `yer` adı verilen yerin ortasını (nokta) verir, `dakikaya` dakikanın değişmesine kalan saniyedir.
    /// Dönen: Fitil'in x'i ve tabandan yüksekliği, nokta.
    pub fn adim(&mut self, yer: &dyn Fn(&Yer) -> f32, dakikaya: f32) -> Result<(f32, f32)> {
        let dt = self.son.elapsed().as_secs_f32().clamp(0.0, 0.1);
        self.son = Instant::now();
        self.vurdu = false;
        // fare yaklaşınca toparlanır: hareketi bölmeden hızlanır
        let h = if self.acele { 2.3 } else { 1.0 };
        self.hiz += (h - self.hiz) * (1.0 - (-dt * 9.0).exp());
        if self.klip == "dur" && self.yol.is_none() {
            match self.adimlar.front().cloned() {
                Some(Adim::Git(b)) => { self.adimlar.pop_front(); self.yola_cik(b, yer); }
                // dakika biz varmadan değiştiyse bir sonrakini beklemez, saat eski dakikada kalmasın
                Some(Adim::DakikaBekle) => if self.acele || dakikaya > 30.0 { self.adimlar.drain(..2); } else if (dakikaya - self.vurusa("tekme")).abs() < 0.03 || dakikaya < self.vurusa("tekme") { self.adimlar.pop_front(); self.siradaki_klip(); },
                Some(_) => self.siradaki_klip(),
                None if self.yer == Yer::Yuva && self.oynayan.is_none() && !self.uyuyor => {
                    let s = Instant::now();
                    if s > self.kirp { self.kirp = { let t = self.zar.arasi(2.4, 6.5); sonra(t) }; if self.kare < 1.0 || self.kare % 120.0 < 4.0 { self.oynat("kirp", 1); } else { self.kirp = sonra(0.05); } }
                    else if s > self.bakin { self.bakin = { let t = self.zar.arasi(28.0, 70.0); sonra(t) }; self.oynat("etraf", 1); }
                }
                None => {}
            }
        }
        // tuttuğu dakika elinden kaçar
        if self.klip == "tutuyor" && (dakikaya <= self.vurusa("tutSon") || dakikaya > 40.0) { self.siradaki_klip(); }
        // kareleri bellekte olmayan bir klipte takılı kalmaz: ister, gelmezse yuvasına döner
        if self.klipler.contains_key(&self.klip) { self.eksik = None; }
        else if self.eksik.get_or_insert_with(Instant::now).elapsed().as_secs_f32() < 1.5 { let k = self.klip.clone(); self.iste(&[&k]); }
        else { crate::kayit(&format!("maskotun kareleri gelmedi, yuvasina dondu: {}", self.klip)); self.eksik = None; self.eve(); }
        let once = self.kare;
        self.kare += dt * 60.0 * self.hiz;
        loop {
            let Some(k) = self.klipler.get(&self.klip) else { self.kare = 0.0; break };
            if once.floor() < k.vur as f32 && self.kare >= k.vur as f32 && k.vur >= 0 { self.vurdu = true; }
            let n = k.sahne.len() as f32;
            if self.kare < n { break; }
            self.kare -= n;
            if let Some(y) = &mut self.yol {
                y.i += 1;
                if let Some((k, ..)) = y.klipler.get(y.i) { self.klip = k.to_string(); } else { self.yer = self.yol.take().unwrap().b; self.kay = 0.0; let kal = self.kare; self.siradaki_klip(); self.kare = kal; }
            } else if self.tekrar > 0 { self.tekrar -= 1; if self.acele { self.tekrar = 0; } }
            else { self.kay += self.yolu(&self.klip, self.olculer.get(&self.klip).map_or(0.0, |o| o.x)); let kal = self.kare; let (g, u) = (self.oynayan, self.uyuyor); self.siradaki_klip(); if g == self.oynayan && u == self.uyuyor { self.kare = kal; } }
        }
        let Some(k) = self.klipler.get(&self.klip) else { return Ok((yer(&self.yer), 0.0)) };
        let i = (self.kare as usize).min(k.sahne.len() - 1);
        let (a, b) = (&k.sahne[i], k.sahne.get(i + 1).unwrap_or(&k.sahne[if k.dongu && self.yol.is_none() { 0 } else { i }]));
        self.sahne = Sahne::ara(a, b, self.kare.fract());
        if self.cizilen.1 != i || self.cizilen.0 != self.klip || !self.yerinde {
            if self.cizilen.0 != self.klip || !self.yerinde { self.kutu.SetBrush(&k.firca)?; self.kutu.SetSize(v2(k.en as f32, k.boy as f32))?; self.kose = (k.sol, k.tep); self.yerinde = true; }
            k.firca.SetOffset(v2(-(((i % k.kol) * (k.en + 1)) as f32), -(((i / k.kol) * (k.boy + 1)) as f32)))?;
            self.cizilen = (self.klip.clone(), i);
        }
        let x = match &self.yol {
            Some(y) => {
                let (_, a, b) = y.klipler[y.i];
                let uz = self.olculer.get(&self.klip).map_or(1.0, |o| o.x);
                let t = a + (b - a) * (self.sahne.x / uz).clamp(0.0, 1.0);
                let (p, q) = (yer(&y.a), yer(&y.b));
                let p = p + self.kay * self.u;
                p + (q - p) * t
            }
            None => yer(&self.yer) + (self.kay + self.yolu(&self.klip, self.sahne.x)) * self.u,
        };
        // yuvada el sallayış, haber verirken simgenin tepesinde
        let tepede = self.yol.is_none() && self.klip == "selam" && self.oynayan != Some(Gosteri::Selam);
        Ok((x, (self.sahne.y + if tepede { 34.6 } else { 0.0 }) * self.u))
    }
    /// Resmin sol üst köşesi: `x` karakterin ortası, `taban` ayağının bastığı çizgi. Dururken tam noktaya oturur.
    pub fn koy(&self, x: f32, taban: f32, y: f32) -> Result<()> {
        let (sol, tep) = self.kose;
        let (x, y) = (x - sol, taban - y - tep);
        let (x, y) = if self.canli() { (x, y) } else { (x.round(), y.round()) };
        self.kutu.SetOffset(v3(x, y))
    }
    pub fn nerede(&self) -> &Yer { &self.yer }
    pub fn klip(&self) -> &str { if self.yol.is_some() { "" } else { &self.klip } }
}

#[test]
fn suzgec() {
    // düz bir alan küçültülünce aynı tonda kalır
    for (oran, kay) in [(3.0, 0.0), (2.1, 0.3), (1.0, 0.0), (0.7, -0.2)] {
        let w = agirliklar(150, (150.0 / oran) as usize, oran, kay);
        let t: f32 = w[w.len() / 2].1.iter().sum();
        assert!((t - 1.0).abs() < 0.03, "{oran} {t}");
        assert!(w.iter().all(|(a, w)| a + w.len() <= 150));
    }
}
#[test]
fn aci_geri_donmez() {
    // tam turdan sıfıra geçen karede simge ters yöne dönmez
    let s = |e| Sahne { ik: Tut { e, ..Tut::default() }, ..Sahne::default() };
    assert!((Sahne::ara(&s(TAU - 0.02), &s(0.0), 0.5).ik.e - (TAU - 0.01)).abs() < 1e-4);
    assert!((Sahne::ara(&s(0.2), &s(0.4), 0.5).ik.e - 0.3).abs() < 1e-6);
}
#[test]
fn ayni_gosteri_ust_uste_gelmez() {
    let mut z = Zar::default();
    let l: Vec<u32> = (0..7).collect();
    let mut kac = [0; 7];
    for _ in 0..7000 { kac[*z.biri(&l).unwrap() as usize] += 1; }
    assert!(kac.iter().all(|k| (800..1200).contains(k)), "{kac:?}");
    assert!(z.biri::<u32>(&[]).is_none());
}
#[test]
fn her_grubun_hareketi() {
    use Cesit as C;
    assert_eq!(Gosteri::uygulama(C::Toplanti), Some(Gosteri::Toplanti));
    assert_eq!(Gosteri::uygulama(C::Cizim), Some(Gosteri::Ressam));
    assert_eq!([C::Okuma, C::Tablo, C::Arsiv].map(Gosteri::uygulama), [Some(Gosteri::Okur), Some(Gosteri::Hesap), Some(Gosteri::Sikistir)]);
    assert_eq!([C::Film, C::Kurgu, C::Guvenlik, C::Magaza].map(Gosteri::uygulama), [Some(Gosteri::Misir), Some(Gosteri::Yonetmen), Some(Gosteri::Koruma), None]);
    assert!([C::Ayar, C::Kati].iter().all(|c| Gosteri::uygulama(*c) == Some(Gosteri::Tamirci)));
    let hepsi = [C::Klasor, C::Posta, C::Indirme, C::Sohbet, C::Muzik, C::Oyun, C::Tarayici, C::Zeka, C::Mesaj, C::Sosyal, C::Foto, C::Toplanti, C::Kod, C::Uzak, C::Film, C::Kurgu, C::Yazi, C::Cizim, C::Tablo, C::Okuma, C::Arsiv, C::Kati, C::Ayar, C::Guvenlik];
    assert!(hepsi.iter().all(|c| Gosteri::uygulama(*c).is_some_and(|g| g.uygulamali())));
}
#[test]
fn parilti_payi() {
    // iki kare, 4x3: ilkinde (1,0), ikincisinde (3,2) parlıyor
    let mut b = [0u8; 24];
    (b[1], b[12 + 11]) = (255, 255);
    assert_eq!(paylar(&b, 4, 3), [1, 0, 0, 0]);
    b[12 + 11] = 40;
    assert_eq!(paylar(&b, 4, 3), [1, 2, 0, 2]);
    assert!(paylar(&[0; 12], 4, 3)[0] > 1000);
}

#[cfg(test)]
fn sahnesiz(kim: usize) -> (Cizer, Fitil) {
    let c = Cizer::yeni().unwrap();
    let mut f = Fitil::yeni(&c, HWND::default(), 0, kim).unwrap();
    f.giydir(0.5, "full").unwrap();
    bekle(&c, &mut f, &|f| f.hazir());
    (c, f)
}
#[cfg(test)]
fn bekle(c: &Cizer, f: &mut Fitil, oldu: &dyn Fn(&Fitil) -> bool) {
    for _ in 0..1500 { f.geldi(c).unwrap(); if oldu(f) { return; } std::thread::sleep(std::time::Duration::from_millis(10)); }
    panic!("kareler gelmedi");
}
/// Zamanı ileri alır: kareler `sn` saniyedir oynamamış sayılır.
#[cfg(test)]
fn eskit(f: &mut Fitil, sn: u64) { for k in f.klipler.values_mut() { k.son -= std::time::Duration::from_secs(sn); } }

/// `n` kare ilerler, her kare saniyenin onda biridir. Dönen: son x
#[cfg(test)]
fn ilerle(c: &Cizer, f: &mut Fitil, n: usize, dakikaya: &mut f32) -> f32 {
    let mut x = 0.0;
    for _ in 0..n {
        let g = std::time::Duration::from_millis(100);
        for t in [&mut f.son, &mut f.kirp, &mut f.bakin] { *t -= g; }
        *dakikaya = if *dakikaya <= 0.1 { 60.0 } else { *dakikaya - 0.1 };
        f.geldi(c).unwrap();
        let (a, y) = f.adim(&deneme_yeri, *dakikaya).unwrap();
        f.koy(a, 200.0, y).unwrap();
        assert!(a.is_finite() && y.is_finite() && (-100.0..1100.0).contains(&a), "yeri bozuldu: {a} {y} {}", f.klip);
        x = a;
    }
    x
}
#[cfg(test)]
fn deneme_yeri(y: &Yer) -> f32 { match y { Yer::Bos(x) => *x, Yer::Yuva => 60.0, Yer::Simge(k) => 150.0 + 40.0 * k.len() as f32, Yer::Once(k) => 110.0 + 40.0 * k.len() as f32, Yer::Ara(k) => 170.0 + 40.0 * k.len() as f32, Yer::Baslat => 100.0, Yer::Halka(i) => 700.0 + 60.0 * *i as f32, Yer::Halter => 730.0, Yer::Ses => 820.0, Yer::Saat => 860.0, Yer::Rakam => 900.0, Yer::Serbest(x) => *x } }
/// Duruyor ve görünüyor: ayağı yere, gövdesi yuvasına oturmuş
#[cfg(test)]
fn yuvasinda(f: &Fitil, x: f32) -> bool {
    let (p, b) = (f.kutu.Offset().unwrap(), f.kutu.Size().unwrap());
    f.bosta() && SAKIN.contains(&f.klip.as_str()) && (x - 60.0).abs() < 1.5 && p.Y < 200.0 - 20.0 * f.u && p.Y + b.Y > 199.0 && p.X < 60.0 && p.X + b.X > 60.0
}

#[test]
fn uzun_uykudan_uyanir() {
    let (c, mut f) = sahnesiz(3);
    let mut dk = 30.0;
    f.uyu();
    bekle(&c, &mut f, &|f| UYKU.iter().all(|k| f.klipler.contains_key(*k)));
    f.uyu();
    assert!(f.uyuyor);
    ilerle(&c, &mut f, 60, &mut dk);
    assert_eq!(f.klip, "uyur");
    // beş dakika uyudu, bellek her saniye toplandı
    eskit(&mut f, 300);
    f.topla();
    f.uyan();
    let x = ilerle(&c, &mut f, 100, &mut dk);
    assert!(yuvasinda(&f, x), "takildi: {}", f.klip);
}

/// Rastgele gösteri, uyku, bellek toplama, kesme ve boyut değişimi: sonunda her zaman yuvasında ve görünür durur.
#[cfg(test)]
fn zorla(kim: usize) {
    use Gosteri::*;
    const HEPSI: [Gosteri; 50] = [Bak, Kota, Tekme, Otur, Ritim, Selam, Gez, Sevin, Sandvic, Sus, Tut, Halter, Yapisti, Kutuk, Pencere, Kilik, Trambolin, Yanma, Garson, Miknatis, Kule, Bumerang, Semsiye, Domino, Gecit, Hapsir, Inat, Nobet, Koz, Yildiz, Golge, Klasor, Sohbet, Muzik, Kol, Sekme, Ampul, Ozcekim, Kod, Misir, Kalem, Toplanti, Tamirci, Ressam, Okur, Hesap, Sikistir, Yonetmen, Koruma, Cagir];
    let (c, mut f) = sahnesiz(kim);
    let (mut z, mut dk) = (Zar(977 + kim as u32 * 7919), 30.0);
    for tur in 0..HEPSI.len() * 2 {
        let g = HEPSI[tur % HEPSI.len()];
        assert!(f.bilir(g), "{g:?} yok");
        let ad = "x".repeat(1 + (z.at() * 9.0) as usize);
        let y = match g { Selam | Hapsir | Inat | Nobet => Yer::Yuva, Pencere => Yer::Baslat, Kota => Yer::Halka((z.at() * 2.0) as usize), Halter => Yer::Halter, Sus => Yer::Ses, Tekme => Yer::Saat, Tut => Yer::Rakam, Sandvic => Yer::Ara(ad), Yanma | Gecit => Yer::Once(ad), Gez | Koz | Yildiz | Golge => Yer::Serbest(z.arasi(20.0, 1000.0).round()), _ => Yer::Simge(ad) };
        f.aralik = z.arasi(0.75, 1.1);
        bekle(&c, &mut f, &|_| true);
        for _ in 0..15000 { f.geldi(&c).unwrap(); if f.basla(g, y.clone()) { break; } std::thread::sleep(std::time::Duration::from_millis(4)); }
        assert_eq!(f.oynayan, Some(g), "{g:?} baslamadi");
        // yarısı sonuna kadar oynar, yarısında araya bir şey girer
        if z.at() < 0.5 {
            let n = 1 + (z.at() * 90.0) as usize;
            ilerle(&c, &mut f, n, &mut dk);
            match (z.at() * 6.0) as usize { 0 => f.eve(), 1 => f.acele = true, 2 => { eskit(&mut f, 90); f.topla(); } 3 => { f.uyu(); f.uyan(); } 4 => { f.firla(); } _ => { f.eve(); eskit(&mut f, 90); f.topla(); f.firla(); } }
        }
        let mut n = 0;
        while !(f.bosta() && f.klip == "dur") { ilerle(&c, &mut f, 5, &mut dk); n += 5; if f.eksik.is_some() { std::thread::sleep(std::time::Duration::from_millis(20)); } assert!(n < 4000, "{g:?} bitmedi: {} {:?}", f.klip, f.adimlar); }
        let x = ilerle(&c, &mut f, 1, &mut dk);
        assert!(yuvasinda(&f, x), "{g:?} sonunda yuvasinda degil: {} {x} {:?}", f.klip, f.kutu.Offset());
        // arada uyuyup uyanır, bellek toplanır
        if tur % 5 == 0 {
            for _ in 0..15000 { f.uyu(); if f.uyuyor { break; } ilerle(&c, &mut f, 1, &mut dk); std::thread::sleep(std::time::Duration::from_millis(4)); }
            assert!(f.uyuyor);
            let n = (z.at() * 80.0) as usize;
            ilerle(&c, &mut f, n, &mut dk);
            eskit(&mut f, 90);
            f.topla();
            for _ in 0..200 { f.uyan(); ilerle(&c, &mut f, 1, &mut dk); if f.bosta() && f.klip == "dur" { break; } }
            let x = ilerle(&c, &mut f, 1, &mut dk);
            assert!(yuvasinda(&f, x), "uyandi ama yuvasinda degil: {} {x}", f.klip);
        }
        eskit(&mut f, 90);
        f.topla();
        assert!(f.klipler.len() <= 6, "bellekte kalan: {:?}", f.klipler.keys().collect::<Vec<_>>());
    }
}
/// Simge, maskot yola çıkmadan, yoldayken, üstünde oynarken ve dönerken kapanır: hiçbirinde sıçramadan yuvasına döner.
#[cfg(test)]
fn kapanir(g: Gosteri, y: Yer) {
    let (c, mut f) = sahnesiz(0);
    let mut dk = 30.0;
    for an in [0, 6, 14, 24, 32, 40, 70] {
        bekle(&c, &mut f, &|_| true);
        for _ in 0..15000 { f.geldi(&c).unwrap(); if f.basla(g, y.clone()) { break; } std::thread::sleep(std::time::Duration::from_millis(4)); }
        assert_eq!(f.oynayan, Some(g));
        let mut x = 60.0;
        let boy = |f: &Fitil, k: &str, son: bool| f.klipler.get(k).map(|k| if son { k.sahne.last() } else { k.sahne.first() }.unwrap().y);
        for n in 0..4000 {
            let (once, bitis) = (f.klip.clone(), boy(&f, &f.klip, true));
            f.yerleri_tut(&|k| (*k != y || n <= an).then(|| deneme_yeri(k)));
            let yeni = ilerle(&c, &mut f, 1, &mut dk);
            if f.eksik.is_some() { std::thread::sleep(std::time::Duration::from_millis(20)); }
            // koşarken bile bir adımda bu kadar yol almaz
            assert!((yeni - x).abs() < 75.0 * f.u, "{g:?} {an}. adimda kapandi, {n}. adimda sicradi: {x} {yeni} {}", f.klip);
            x = yeni;
            // havadan yere de atlamaz: biten hareket hangi yükseklikteyse sıradaki oradan başlar (klasörün içinde görünmez)
            if once != f.klip && once != "klasor" && let (Some(a), Some(b)) = (bitis, boy(&f, &f.klip, false)) { assert!((a - b).abs() < 1.0, "{g:?} {an}: {once} {a} yukseklikte bitti, {} {b} yukseklikte basladi", f.klip); }
            if n > an { assert!(f.yer != y && f.yol.as_ref().is_none_or(|l| l.a != y && l.b != y)); if f.bosta() && f.klip == "dur" { break; } }
        }
        assert!(yuvasinda(&f, x), "{g:?} {an}: {} {x}", f.klip);
    }
}
#[test] fn kapanir_trambolin() { kapanir(Gosteri::Trambolin, Yer::Simge("simge".into())); }
#[test] fn kapanir_klasor() { kapanir(Gosteri::Klasor, Yer::Simge("simge".into())); }
#[test] fn kapanir_sandvic() { kapanir(Gosteri::Sandvic, Yer::Ara("simge".into())); }
#[test] fn kapanir_otur() { kapanir(Gosteri::Otur, Yer::Simge("simge".into())); }
#[test] fn kapanir_gecit() { kapanir(Gosteri::Gecit, Yer::Once("simge".into())); }
#[test] fn zorla_fitil() { zorla(0); }
#[test] fn zorla_pervane() { zorla(1); }
#[test] fn zorla_tuplu() { zorla(2); }
#[test] fn zorla_pati() { zorla(3); }
#[test] fn zorla_filiz() { zorla(4); }
#[test] fn zorla_pof() { zorla(5); }
#[test] fn zorla_manta() { zorla(6); }

#[cfg(test)]
mod kiyas;
