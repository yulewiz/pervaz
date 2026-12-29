// Tek bir uygulamanın sesi: teker simgenin üstünde dönünce yalnız onunki değişir. Windows'un ses karıştırıcısındaki
// aynı ayardır. Hangi sesin kimin olduğundan emin olunmazsa hiçbir şeye dokunulmaz.
use crate::pencereler as pen;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};
use windows::Win32::Media::Audio::*;
use windows::Win32::System::Com::*;
use windows::Win32::System::Diagnostics::ToolHelp::*;
use windows::Win32::Foundation::{CloseHandle, S_OK};
use windows::core::{Interface, Result};

/// Çubuktaki uygulamalar: kimliği ve küçük harfli program yolları
pub type Liste = Arc<Vec<(String, Vec<String>)>>;

/// Tekerin bir dişi
const DIS: f32 = 0.05;
/// `d`: tekerin dönüşü, bir diş 120. Tam dişler beşin katına oturur, dokunmatik yüzey pürüzsüz ilerler.
fn ilerle(v: f32, d: i32) -> f32 {
    let y = v + d as f32 / 120.0 * DIS;
    (if d % 120 == 0 { (y / DIS).round() * DIS } else { y }).clamp(0.0, 1.0)
}

#[derive(PartialEq, Debug)]
enum Kimin { Biri(usize), /** birden çok aday var, hiçbirinin sayılmaz */ Belirsiz, Yok }
fn kimin(l: &[(String, Vec<String>)], yol: &str, paket: &str) -> Kimin {
    let dosya = yol.rsplit('\\').next().unwrap_or("");
    if matches!(dosya, "" | "explorer.exe" | "applicationframehost.exe") { return Kimin::Belirsiz; }
    let kesin = crate::cubuk::ESLER.iter().find(|e| e.0 == dosya).map_or(paket, |e| e.1);
    if !kesin.is_empty() && let Some(i) = l.iter().position(|o| o.0.eq_ignore_ascii_case(kesin)) { return Kimin::Biri(i); }
    // tarayıcıdan kurulan sitelerin sesi tarayıcının içindedir, ayrılamaz
    let mut a = l.iter().enumerate().filter(|(_, o)| !o.0.contains("_crx_") && (o.0.to_lowercase() == yol || o.1.iter().any(|y| y == yol || pen::ayni_kurulum(y, yol)))).map(|x| x.0);
    match (a.next(), a.next()) { (Some(i), None) => Kimin::Biri(i), (None, _) => Kimin::Yok, _ => Kimin::Belirsiz }
}
/// Sesi yardımcı bir program çıkarıyorsa asıl uygulama onu açandır: içindeki tarayıcı ya da kendi klasöründeki parçası.
/// Steam'in açtığı oyun Steam sayılmaz.
fn yardimci(yol: &str, ana: &str) -> bool {
    yol.ends_with("\\msedgewebview2.exe")
        || ana.rsplit_once('\\').is_some_and(|(k, _)| k.len() > 3 && yol.strip_prefix(k).is_some_and(|y| y.starts_with('\\'))) && !yol.contains("\\steamapps\\")
}

/// Çalışan programlar: numarası, onu açan
fn surecler() -> HashMap<u32, u32> {
    let mut m = HashMap::new();
    unsafe {
        let Ok(t) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else { return m };
        let mut e = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        let mut var = Process32FirstW(t, &mut e).is_ok();
        while var { m.insert(e.th32ProcessID, e.th32ParentProcessID); var = Process32NextW(t, &mut e).is_ok(); }
        let _ = CloseHandle(t);
    }
    m
}
fn sahibi(l: &[(String, Vec<String>)], pid: u32, analar: &mut Option<HashMap<u32, u32>>) -> Option<usize> {
    let mut p = pid;
    let (mut yol, mut paket, mut dogum) = pen::surec(p);
    for _ in 0..6 {
        yol = yol.to_lowercase();
        match kimin(l, &yol, &paket) { Kimin::Biri(i) => return Some(i), Kimin::Belirsiz => return None, Kimin::Yok => {} }
        p = *analar.get_or_insert_with(surecler).get(&p)?;
        let a = pen::surec(p);
        // açan kapanmış, numarası başkasına geçmiş olabilir
        if a.0.is_empty() || a.2 > dogum || !yardimci(&yol, &a.0.to_lowercase()) { return None; }
        (yol, paket, dogum) = a;
    }
    None
}

struct Oturum { ses: ISimpleAudioVolume, caliyor: bool, /** kaçıncı çıkışta; sıfırıncısı kullanılandır */ cikis: usize }
/// Uygulamanın sesleri. Şimdi çalanı varsa yalnız o, yoksa kullanılan çıkıştaki.
fn bul(l: &[(String, Vec<String>)], kim: &str) -> Result<Vec<ISimpleAudioVolume>> {
    let Some(hedef) = l.iter().position(|o| o.0 == kim) else { return Ok(vec![]) };
    let (mut o, mut bilinen, mut analar) = (vec![], HashMap::new(), None);
    unsafe {
        let e: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let adi = |c: &IMMDevice| c.GetId().ok().map(|p| { let s = p.to_hstring(); CoTaskMemFree(Some(p.0 as _)); s });
        let mut cikislar: Vec<IMMDevice> = e.GetDefaultAudioEndpoint(eRender, eMultimedia).into_iter().collect();
        // kullanılan çıkış listede de vardır, iki kez sayılırsa bir diş iki diş olur
        let ilk = cikislar.first().and_then(adi);
        let hepsi = e.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE)?;
        cikislar.extend((0..hepsi.GetCount()?).filter_map(|i| hepsi.Item(i).ok()).filter(|c| adi(c) != ilk));
        for (cikis, c) in cikislar.iter().enumerate() {
            let Ok(y) = c.Activate::<IAudioSessionManager2>(CLSCTX_ALL, None).and_then(|y| y.GetSessionEnumerator()) else { continue };
            for i in 0..y.GetCount().unwrap_or(0) {
                let Ok(s) = y.GetSession(i).and_then(|s| s.cast::<IAudioSessionControl2>()) else { continue };
                let hal = s.GetState().unwrap_or(AudioSessionStateExpired);
                if hal == AudioSessionStateExpired || s.IsSystemSoundsSession() == S_OK { continue; }
                // birkaç programın ortak sesi başka bir başarı koduyla gelir, tek uygulamanın sayılmaz
                let mut pid = 0;
                if (s.vtable().GetProcessId)(s.as_raw(), &mut pid) != S_OK || pid == 0 { continue; }
                if *bilinen.entry(pid).or_insert_with(|| sahibi(l, pid, &mut analar)) != Some(hedef) { continue; }
                if let Ok(ses) = s.cast() { o.push(Oturum { ses, caliyor: hal == AudioSessionStateActive, cikis }); }
            }
        }
    }
    let calan = o.iter().any(|x| x.caliyor);
    let ilk = o.iter().map(|x| x.cikis).min();
    Ok(o.into_iter().filter(|x| if calan { x.caliyor } else { Some(x.cikis) == ilk }).map(|x| x.ses).collect())
}

/// Teker dönerken elde tutulan sesler. Her dönüş kendi listesiyle gelir, yeni dönüşte sahipler yeniden bulunur.
#[derive(Default)]
pub struct Masa(Option<(Liste, String, Instant, Vec<ISimpleAudioVolume>)>);
impl Masa {
    /// Sesin yeni düzeyi; uygulamanın sesi yoksa ya da bilinmiyorsa hiçbiri
    pub fn degis(&mut self, l: &Liste, kim: &str, d: i32) -> Option<f32> {
        // sesi yokken müzik başlayabilir, arada yeniden bakılır
        if !self.0.as_ref().is_some_and(|m| Liste::ptr_eq(&m.0, l) && m.1 == kim && (!m.3.is_empty() || m.2.elapsed() < Duration::from_millis(400))) {
            self.0 = Some((l.clone(), kim.into(), Instant::now(), bul(l, kim).unwrap_or_default()));
        }
        let m = self.0.as_ref()?;
        unsafe {
            let mut son: Option<f32> = None;
            for s in &m.3 {
                // her ses kendi düzeyinden ilerler: kısarken ötekine uyup yükselmez
                let Ok(v) = s.GetMasterVolume().map(|v| ilerle(v, d)) else { continue };
                if s.SetMasterVolume(v, std::ptr::null()).is_err() { continue; }
                son = Some(son.unwrap_or(0.0).max(v));
                // kapatılmış ses yükseltilince açılır
                if d > 0 && s.GetMute().is_ok_and(|x| x.as_bool()) { let _ = s.SetMute(false, std::ptr::null()); }
            }
            son.map(|v| if m.3.iter().all(|s| s.GetMute().is_ok_and(|x| x.as_bool())) { 0.0 } else { v })
        }
    }
    pub fn unut(&mut self) { self.0 = None; }
}

#[test]
fn ses_adimi() {
    let y = |v, d| (ilerle(v, d) * 1000.0).round() as i32;
    assert_eq!([y(1.0, -120), y(0.33, 120), y(0.02, -120), y(0.98, 120), y(0.5, -360)], [950, 400, 0, 1000, 350]);
    // dokunmatik yüzeyin küçük adımları yuvarlanıp kaybolmaz
    assert_eq!((0..12).fold(0.5, |v, _| ilerle(v, 10)), (0..12).fold(0.5, |v: f32, _| v + 10.0 / 120.0 * DIS));
}
#[test]
fn ses_sahibi() {
    let o = |k: &str, y: &[&str]| (k.to_string(), y.iter().map(|x| x.to_string()).collect::<Vec<_>>());
    let ch = "c:\\p\\google\\chrome\\application\\chrome.exe";
    let l = [o("Chrome", &[ch]), o("Chrome._crx_abc", &[ch]), o("Spo!Spotify", &[]), o("com.squirrel.Discord.Discord", &["c:\\u\\discord\\update.exe"]),
        o("C:\\p\\Steam\\steam.exe", &["c:\\p\\steam\\steam.exe"]), o("a.Bir", &["c:\\j\\javaw.exe"]), o("a.Iki", &["c:\\j\\javaw.exe"])];
    let k = |y: &str, p: &str| match kimin(&l, y, p) { Kimin::Biri(i) => Some(l[i].0.as_str()), _ => None };
    assert_eq!(k(ch, ""), Some("Chrome"));
    assert_eq!(k("c:\\w\\spotify.exe", "Spo!Spotify"), Some("Spo!Spotify"));
    assert_eq!(k("c:\\u\\discord\\app-1.0.9\\discord.exe", ""), Some("com.squirrel.Discord.Discord"));
    // aynı programı iki uygulama kullanıyorsa ses hangisinin bilinmez
    assert_eq!([k("c:\\j\\javaw.exe", ""), k("c:\\windows\\explorer.exe", ""), k("", "")], [None; 3]);
    // biri doğrudan yoluyla, öbürü kendi kimliğiyle duruyorsa da belirsizdir ve onu açana bakılmaz
    assert_eq!(kimin(&[o("C:\\j\\a.exe", &[]), o("a.Iki", &["c:\\j\\a.exe"])], "c:\\j\\a.exe", ""), Kimin::Belirsiz);
    assert_eq!(kimin(&l, "c:\\bilinmeyen.exe", ""), Kimin::Yok);
    let st = "c:\\p\\steam\\steam.exe";
    assert!(yardimci("c:\\p\\steam\\bin\\cef\\steamwebhelper.exe", st) && yardimci("c:\\x\\msedgewebview2.exe", "c:\\p\\a\\a.exe"));
    assert!(!yardimci("c:\\p\\steam\\steamapps\\common\\o\\o.exe", st) && !yardimci("c:\\p\\steamo\\o.exe", st) && !yardimci("c:\\o\\o.exe", "c:\\a.exe"));
}
/// Gerçek seste dener: SES_EXE yolundaki program çalıyor olmalı.
#[test]
#[ignore]
fn ses_gercek() {
    unsafe { let _ = CoInitializeEx(None, COINIT_MULTITHREADED); }
    let y = std::env::var("SES_EXE").unwrap();
    let l: Liste = vec![("Baska".into(), vec!["c:\\baska.exe".into()]), (y.clone(), vec![y.to_lowercase()])].into();
    let mut m = Masa::default();
    m.degis(&l, &y, 2400);
    for (d, v) in [(-120, 0.95), (-120, 0.9), (120, 0.95), (-60, 0.925), (-2400, 0.0), (240, 0.1), (2400, 1.0)] {
        let t = Instant::now();
        let s = m.degis(&l, &y, d);
        println!("{d}: {s:?}, {} ms", t.elapsed().as_millis());
        // yazılan ile gerçekte olan aynı mı
        let g = unsafe { m.0.as_ref().unwrap().3.iter().map(|s| s.GetMasterVolume().unwrap()).fold(0.0, f32::max) };
        assert!((s.unwrap() - v).abs() < 0.001 && (g - v).abs() < 0.001, "{d} {s:?} {g} {v}");
    }
    assert_eq!(m.degis(&l, "Baska", -120), None);
}
