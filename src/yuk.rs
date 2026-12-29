// Bilgisayarı ne yoruyor ve ne çalıyor. Yalnız saat menüsü açıkken bakılır.
use crate::dil;
use crate::pencereler::{self as pen, Resim};
use std::collections::HashMap;
use std::time::Instant;
use windows::Media::Control::*;
use windows::Storage::Streams::DataReader;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Imaging::*;
use windows::Win32::System::Com::*;
use windows::Win32::System::SystemInformation::*;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::Shell::SHCreateMemStream;

use windows::Win32::UI::Shell::{IShellItem2, SHCreateItemFromParsingName};
use windows::core::{GUID, HSTRING, PWSTR, Result};

#[derive(Clone)]
pub struct Yoran { pub ad: String, pub yol: String, pub deger: f64 }
/// deger: bellekte bayt, işlemcide yüzde
#[derive(Clone, Default)]
pub struct Yuk { pub bellek: (f64, f64), pub islemci: f64, pub cok: [Vec<Yoran>; 2] }

#[link(name = "ntdll")]
unsafe extern "system" { fn NtQuerySystemInformation(sinif: u32, b: *mut u8, n: u32, d: *mut u32) -> i32; }

struct Is { pid: u32, ad: String, bellek: u64, sure: u64 }
/// Bütün programları tek soruda verir, tek tek açmaz.
fn isler() -> Vec<Is> {
    let mut b: Vec<u64> = vec![0; 128 * 1024];
    let mut n = 0;
    while unsafe { NtQuerySystemInformation(5, b.as_mut_ptr() as _, (b.len() * 8) as u32, &mut n) } == 0xC0000004u32 as i32 {
        if b.len() > 4 << 20 { return vec![]; }
        b.resize(b.len() * 2, 0);
    }
    let (bas, boy) = (b.as_ptr() as *const u8, b.len() * 8);
    let (mut i, mut l) = (0usize, vec![]);
    while i + 88 <= boy {
        let oku = |o: usize| unsafe { (bas.add(i + o) as *const u64).read_unaligned() };
        let kisa = |o: usize| unsafe { (bas.add(i + o) as *const u32).read_unaligned() };
        let (ab, ap) = ((kisa(56) & 0xffff) as usize / 2, oku(64) as *const u16);
        let ad = if ap.is_null() { String::new() } else { String::from_utf16_lossy(unsafe { std::slice::from_raw_parts(ap, ab) }) };
        l.push(Is { pid: oku(80) as u32, ad, bellek: oku(8), sure: oku(40) + oku(48) });
        match kisa(0) as usize { 0 => break, a => i += a }
    }
    l
}

fn yol(pid: u32) -> Option<String> {
    unsafe {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let (mut b, mut n) = ([0u16; 1024], 1024);
        let r = QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, PWSTR(b.as_mut_ptr()), &mut n);
        let _ = CloseHandle(h);
        r.ok()?;
        Some(String::from_utf16_lossy(&b[..n as usize]))
    }
}
/// Dosyanın tanıtım adı: "chrome.exe" yerine "Google Chrome"
fn tanitim(yol: &str) -> Option<String> {
    const TANIM: PROPERTYKEY = PROPERTYKEY { fmtid: GUID::from_u128(0x0cef7d53_fa64_11d1_a203_0000f81fedee), pid: 3 };
    unsafe {
        let i: IShellItem2 = SHCreateItemFromParsingName(&HSTRING::from(yol), None).ok()?;
        let p = i.GetString(&TANIM).ok()?;
        let s = p.to_string().ok();
        CoTaskMemFree(Some(p.0 as _));
        s.filter(|s| !s.trim().is_empty())
    }
}

#[derive(Default)]
pub struct Olcer { once: HashMap<u32, u64>, zaman: Option<Instant>, adlar: HashMap<String, (String, String)>, kapak: Option<(String, Option<Resim>)> }
impl Olcer {
    pub fn olc(&mut self) -> Yuk {
        let l = isler();
        let simdi = Instant::now();
        let cekirdek = std::thread::available_parallelism().map_or(1, |n| n.get()) as f64;
        let gecen = self.zaman.filter(|z| z.elapsed().as_secs() < 6).map(|z| (simdi - z).as_secs_f64() * 1e7 * cekirdek);
        let mut g: HashMap<&str, (u64, u64, u32, u64)> = HashMap::new();
        let (mut toplam, mut bosta) = (0u64, 0u64);
        for i in &l {
            let fark = if gecen.is_some() { self.once.get(&i.pid).map_or(0, |e| i.sure.saturating_sub(*e)) } else { 0 };
            if i.pid == 0 { bosta = fark; continue; }
            toplam += fark;
            let e = g.entry(&i.ad).or_default();
            e.0 += i.bellek; e.1 += fark;
            if i.bellek >= e.3 { (e.2, e.3) = (i.pid, i.bellek); }
        }
        let g: Vec<(String, u64, u64, u32)> = g.into_iter().map(|(a, e)| (a.to_string(), e.0, e.1, e.2)).collect();
        self.once = l.iter().map(|i| (i.pid, i.sure)).collect();
        self.zaman = Some(simdi);
        let mut m = MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
        unsafe { let _ = GlobalMemoryStatusEx(&mut m); }
        let mut sec = |f: &dyn Fn(&(String, u64, u64, u32)) -> f64, esik: f64| {
            let mut s: Vec<_> = g.iter().filter(|x| f(x) > esik && !matches!(x.0.as_str(), "Memory Compression" | "System" | "Registry" | "")).collect();
            s.sort_by(|a, b| f(b).total_cmp(&f(a)));
            s.into_iter().take(3).map(|x| {
                let (ad, yol) = self.adlar.entry(x.0.clone()).or_insert_with(|| {
                    let y = yol(x.3).unwrap_or_default();
                    let ad = if x.0 == "dwm.exe" { Some(dil::c("Masaüstü Pencere Yöneticisi").to_string()) } else { tanitim(&y) }.unwrap_or_else(|| x.0.trim_end_matches(".exe").to_string());
                    (ad, y)
                }).clone();
                Yoran { ad, yol, deger: f(x) }
            }).collect::<Vec<_>>()
        };
        let cok = [sec(&|x| x.1 as f64, 1.0), match gecen { Some(t) => sec(&|x| x.2 as f64 * 100.0 / t, 0.05), None => vec![] }];
        let islemci = gecen.map_or(0.0, |t| if bosta > 0 { 100.0 - bosta as f64 * 100.0 / t } else { toplam as f64 * 100.0 / t }).clamp(0.0, 100.0);
        Yuk { bellek: ((m.ullTotalPhys - m.ullAvailPhys) as f64, m.ullTotalPhys as f64), islemci, cok }
    }

    pub fn sarki(&mut self) -> Option<Sarki> {
        let s = oturum()?;
        let p = s.TryGetMediaPropertiesAsync().ok()?.join().ok()?;
        let ad = p.Title().ok()?.to_string();
        if ad.trim().is_empty() { return None; }
        let sanatci = p.Artist().map(|a| a.to_string()).unwrap_or_default();
        let calar = s.GetPlaybackInfo().and_then(|b| b.PlaybackStatus()).is_ok_and(|d| d == GlobalSystemMediaTransportControlsSessionPlaybackStatus::Playing);
        let k = format!("{ad}\n{sanatci}");
        // kapak bazen addan sonra gelir: bulunana kadar yeniden bakılır
        if self.kapak.as_ref().is_none_or(|x| x.0 != k || x.1.is_none()) { self.kapak = Some((k.clone(), kapak(&p).ok())); }
        let r = self.kapak.as_ref().and_then(|x| x.1.as_ref()).map(|r| Resim { veri: r.veri.clone(), en: r.en, boy: r.boy });
        Some(Sarki { ad, sanatci, calar, kapak: r, anahtar: k })
    }
}

pub struct Sarki { pub ad: String, pub sanatci: String, pub calar: bool, pub kapak: Option<Resim>, pub anahtar: String }

fn oturum() -> Option<GlobalSystemMediaTransportControlsSession> {
    GlobalSystemMediaTransportControlsSessionManager::RequestAsync().ok()?.join().ok()?.GetCurrentSession().ok()
}
/// 0: çal ya da durdur, 1: sonraki, -1: önceki
pub fn sarki_komut(k: i32) {
    let Some(s) = oturum() else { return };
    let _ = match k { 0 => s.TryTogglePlayPauseAsync(), 1 => s.TrySkipNextAsync(), _ => s.TrySkipPreviousAsync() }.and_then(|a| a.join());
}

fn kapak(p: &GlobalSystemMediaTransportControlsSessionMediaProperties) -> Result<Resim> {
    const K: u32 = 116;
    let a = p.Thumbnail()?.OpenReadAsync()?.join()?;
    let n = a.Size()?.min(8 << 20) as u32;
    let o = DataReader::CreateDataReader(&a.GetInputStreamAt(0)?)?;
    let n = o.LoadAsync(n)?.join()?;
    let mut b = vec![0u8; n as usize];
    o.ReadBytes(&mut b)?;
    unsafe {
        let f: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_ALL)?;
        let s = SHCreateMemStream(Some(&b)).ok_or(E_FAIL)?;
        let d = f.CreateDecoderFromStream(&s, std::ptr::null(), WICDecodeMetadataCacheOnDemand)?.GetFrame(0)?;
        let (mut en, mut boy) = (0, 0);
        d.GetSize(&mut en, &mut boy)?;
        // ortadan kare alınır
        let k = en.min(boy);
        let kirp = f.CreateBitmapClipper()?;
        kirp.Initialize(&d, &WICRect { X: ((en - k) / 2) as i32, Y: ((boy - k) / 2) as i32, Width: k as i32, Height: k as i32 })?;
        let kucuk = f.CreateBitmapScaler()?;
        kucuk.Initialize(&kirp, K, K, WICBitmapInterpolationModeFant)?;
        let c = f.CreateFormatConverter()?;
        c.Initialize(&kucuk, &GUID_WICPixelFormat32bppPBGRA, WICBitmapDitherTypeNone, None, 0.0, WICBitmapPaletteTypeCustom)?;
        let mut v = vec![0u8; (K * K * 4) as usize];
        c.CopyPixels(std::ptr::null(), K * 4, &mut v)?;
        Ok(Resim { veri: v, en: K, boy: K })
    }
}

pub fn simge(yol: &str) -> Option<Resim> { if yol.is_empty() { None } else { pen::simge(yol).ok() } }

#[test]
fn olcum() {
    let mut o = Olcer::default();
    o.olc();
    std::thread::sleep(std::time::Duration::from_millis(400));
    let y = o.olc();
    assert!(y.bellek.1 > 1e9 && y.bellek.0 < y.bellek.1);
    assert_eq!(y.cok[0].len(), 3);
    assert!(y.cok[0][0].deger >= y.cok[0][2].deger && y.cok[0][0].deger < y.bellek.1);
    assert!((0.0..=100.0).contains(&y.islemci));
    println!("bellek {:.1}/{:.1} GB, islemci %{:.0}", y.bellek.0 / 1073741824.0, y.bellek.1 / 1073741824.0, y.islemci);
    for l in &y.cok { println!("{}", l.iter().map(|x| format!("{} {:.1}", x.ad, if x.deger > 1e5 { x.deger / 1048576.0 } else { x.deger })).collect::<Vec<_>>().join(" | ")); }
}
