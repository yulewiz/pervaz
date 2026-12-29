//! oku işçiden, ilk açılışta ve WM_DISPLAYCHANGE geldiğinde çağrılır.
//! koy yalnız son isteği bırakır. Tutamaklar iki çağrı arasında tutulmaz.
use crate::isci::{Haber, Sonuc};
use std::sync::{Arc, Mutex, mpsc, atomic::{AtomicU32, AtomicU64, Ordering}};
use std::time::{Duration, Instant};
use windows::Win32::Devices::Display::*;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::Com::*;
use windows::Win32::System::Variant::*;
use windows::Win32::System::Wmi::*;
use windows::core::{BOOL, BSTR, PCWSTR, w};

pub struct Ekran { pub no: u32, pub ad: String, pub yuzde: u8, pub ic: bool, pub surum: u64, pub son: u8, pub hata: bool }
pub struct Yanit { no: u32, surum: u64, oldu: bool, deger: Option<u8> }

pub fn guncelle(eski: &mut Vec<Ekran>, mut yeni: Vec<Ekran>) {
    for e in &mut yeni {
        if let Some(x) = eski.iter_mut().find(|x| x.no == e.no && x.surum > e.surum) { std::mem::swap(x, e); }
    }
    *eski = yeni;
}

pub fn yazildi(l: &mut [Ekran], y: Yanit) {
    if let Some(e) = l.iter_mut().find(|e| e.no == y.no && e.surum == y.surum) {
        e.hata = !y.oldu;
        e.yuzde = y.deger.unwrap_or(e.son);
        e.son = e.yuzde;
    }
}

#[derive(PartialEq)]
struct Hedef { h: isize, yol: String, ad: String, ic: bool }

fn metin(b: &[u16]) -> String {
    String::from_utf16_lossy(b.split(|&x| x == 0).next().unwrap_or_default())
}

unsafe extern "system" fn say(h: HMONITOR, _: HDC, _: *mut RECT, l: LPARAM) -> BOOL {
    let mut m = MONITORINFOEXW::default();
    m.monitorInfo.cbSize = size_of_val(&m) as u32;
    unsafe {
        if GetMonitorInfoW(h, &mut m.monitorInfo).as_bool() {
            let v = &mut *(l.0 as *mut Vec<(String, isize)>);
            v.push((metin(&m.szDevice), h.0 as isize));
        }
    }
    true.into()
}

fn hedefler() -> Vec<Hedef> {
    let mut liste = Vec::new();
    unsafe {
        let (mut n, mut m) = (0, 0);
        let bayrak = QDC_ONLY_ACTIVE_PATHS;
        if GetDisplayConfigBufferSizes(bayrak, &mut n, &mut m) != ERROR_SUCCESS || n == 0 || n > 256 || m > 1024 { return liste }
        let mut yollar = vec![DISPLAYCONFIG_PATH_INFO::default(); n as usize];
        let mut kipler = vec![DISPLAYCONFIG_MODE_INFO::default(); m as usize];
        if QueryDisplayConfig(bayrak, &mut n, yollar.as_mut_ptr(), &mut m, kipler.as_mut_ptr(), None) != ERROR_SUCCESS { return liste }
        let mut ekranlar: Vec<(String, isize)> = vec![];
        let _ = EnumDisplayMonitors(None, None, Some(say), LPARAM(&raw mut ekranlar as isize));
        for p in yollar.into_iter().take(n as usize) {
            let mut s = DISPLAYCONFIG_SOURCE_DEVICE_NAME::default();
            s.header = DISPLAYCONFIG_DEVICE_INFO_HEADER { r#type: DISPLAYCONFIG_DEVICE_INFO_GET_SOURCE_NAME,
                size: size_of_val(&s) as u32, adapterId: p.sourceInfo.adapterId, id: p.sourceInfo.id };
            let mut t = DISPLAYCONFIG_TARGET_DEVICE_NAME::default();
            t.header = DISPLAYCONFIG_DEVICE_INFO_HEADER { r#type: DISPLAYCONFIG_DEVICE_INFO_GET_TARGET_NAME,
                size: size_of_val(&t) as u32, adapterId: p.targetInfo.adapterId, id: p.targetInfo.id };
            if DisplayConfigGetDeviceInfo(&mut s.header) != 0 || DisplayConfigGetDeviceInfo(&mut t.header) != 0 { continue }
            let gdi = metin(&s.viewGdiDeviceName);
            let Some(&(_, h)) = ekranlar.iter().find(|(ad, _)| *ad == gdi) else { continue };
            let ic = matches!(p.targetInfo.outputTechnology, DISPLAYCONFIG_OUTPUT_TECHNOLOGY_INTERNAL |
                DISPLAYCONFIG_OUTPUT_TECHNOLOGY_DISPLAYPORT_EMBEDDED | DISPLAYCONFIG_OUTPUT_TECHNOLOGY_LVDS |
                DISPLAYCONFIG_OUTPUT_TECHNOLOGY_UDI_EMBEDDED);
            let mut ad = metin(&t.monitorFriendlyDeviceName);
            if ad.is_empty() { ad = gdi; }
            let yol = metin(&t.monitorDevicePath);
            if !yol.is_empty() { liste.push(Hedef { h, yol, ad, ic }); }
        }
    }
    liste
}

fn deger(x: &IWbemClassObject, ad: PCWSTR) -> Option<VARIANT> {
    let mut v = VARIANT::default();
    unsafe { x.Get(ad, 0, &mut v, None, None).ok()?; }
    Some(v)
}

fn ic_ekran(yol: &str, koy: Option<u8>) -> Option<u8> {
    unsafe {
        let _com = crate::com::Com::basla(COINIT_MULTITHREADED).ok()?;
        let l: IWbemLocator = CoCreateInstance(&WbemLocator, None, CLSCTX_INPROC_SERVER).ok()?;
        let b = BSTR::new();
        let w = l.ConnectServer(&BSTR::from(r"ROOT\WMI"), &b, &b, &b, 0, &b, None).ok()?;
        CoSetProxyBlanket(&w, 10, 0, PCWSTR::null(), RPC_C_AUTHN_LEVEL_CALL, RPC_C_IMP_LEVEL_IMPERSONATE, None, EOAC_NONE).ok()?;
        let sinif = if koy.is_some() { "WmiMonitorBrightnessMethods" } else { "WmiMonitorBrightness" };
        let sorgu = format!("SELECT * FROM {sinif} WHERE Active=TRUE");
        let s = w.ExecQuery(&BSTR::from("WQL"), &BSTR::from(sorgu.as_str()),
            WBEM_FLAG_RETURN_IMMEDIATELY | WBEM_FLAG_FORWARD_ONLY | WBEM_FLAG_ENSURE_LOCATABLE, None).ok()?;
        // WMI adının sonundaki _0 gösterge numarasıdır.
        let kok = yol.trim_start_matches(r"\\?\").split("#{").next()?.replace('#', "\\").to_ascii_uppercase();
        loop {
            let mut satir = [None];
            s.Next(400, &mut satir, &mut 0).ok().ok()?;
            let x = satir[0].take()?;
            let ad = deger(&x, w!("InstanceName"))?.to_string().to_ascii_uppercase();
            if ad != kok && !ad.starts_with(&format!("{kok}_")) { continue }
            let Some(y) = koy else {
                let v = deger(&x, w!("CurrentBrightness"))?;
                let y = VariantToUInt32(&v).ok()?;
                return (y <= 100).then_some(y as u8)
            };
            let yol = BSTR::try_from(&deger(&x, w!("__PATH"))?).ok()?;
            let mut nesne = None;
            w.GetObject(&BSTR::from(sinif), WBEM_GENERIC_FLAG_TYPE(0), None, Some(&mut nesne), None).ok()?;
            let mut girdi = None;
            nesne?.GetMethod(w!("WmiSetBrightness"), 0, &mut girdi, std::ptr::null_mut()).ok()?;
            let p = girdi?.SpawnInstance(0).ok()?;
            p.Put(w!("Timeout"), 0, &VARIANT::from(0i32), 0).ok()?;
            p.Put(w!("Brightness"), 0, &VARIANT::from(y), 0).ok()?;
            let mut cikti = None;
            w.ExecMethod(&yol, &BSTR::from("WmiSetBrightness"), WBEM_GENERIC_FLAG_TYPE(0), None, &p, Some(&mut cikti), None).ok()?;
            let kod = VariantToUInt32(&deger(&cikti?, w!("ReturnValue"))?).ok()?;
            return (kod == 0).then_some(y)
        }
    }
}

fn yuzde(alt: u32, deger: u32, ust: u32) -> Option<u8> {
    if alt >= ust || ust > 65535 || !(alt..=ust).contains(&deger) { return None }
    Some((((deger - alt) * 100 + (ust - alt) / 2) / (ust - alt)) as u8)
}

fn ham(alt: u32, y: u8, ust: u32) -> u32 {
    alt + ((ust - alt) * y.min(100) as u32 + 50) / 100
}

struct Fiziksel(PHYSICAL_MONITOR);
impl Drop for Fiziksel {
    fn drop(&mut self) { unsafe { let _ = DestroyPhysicalMonitor(self.0.hPhysicalMonitor); } }
}

fn dis_ekran(h: isize, koy: Option<u8>) -> Option<u8> {
    unsafe {
        let h = HMONITOR(h as _);
        let mut n = 0;
        GetNumberOfPhysicalMonitorsFromHMONITOR(h, &mut n).ok()?;
        // Yansıtılmış ekranlarda sıra fiziksel kimliği garanti etmez.
        if n != 1 { return None }
        let mut d = [PHYSICAL_MONITOR::default()];
        GetPhysicalMonitorsFromHMONITOR(h, &mut d).ok()?;
        let ekran = Fiziksel(d[0]);
        let h = ekran.0.hPhysicalMonitor;
        let (mut alt, mut simdi, mut ust) = (0, 0, 0);
        if GetMonitorBrightness(h, &mut alt, &mut simdi, &mut ust) == 0 { return None }
        let y = yuzde(alt, simdi, ust)?;
        let Some(yeni) = koy else { return Some(y) };
        if SetMonitorBrightness(h, ham(alt, yeni, ust)) == 0 { return None }
        Some(yeni)
    }
}

const ARA: Duration = Duration::from_millis(60);
struct Istek { yuzde: u8, zaman: Instant, surum: u64, haber: Haber }
impl Istek {
    fn bekle(&self, son: Option<Instant>, simdi: Instant) -> Duration {
        let bas = son.map_or(self.zaman, |s| self.zaman.max(s));
        ARA.saturating_sub(simdi.saturating_duration_since(bas))
    }
}

struct Kanal {
    no: u32,
    hedef: Hedef,
    kilit: Mutex<()>,
    istek: Mutex<Option<Istek>>,
    surum: AtomicU64,
    son: Mutex<Option<(u64, u8)>>,
}
static KANALLAR: Mutex<Vec<Arc<Kanal>>> = Mutex::new(Vec::new());
static SIRA: AtomicU32 = AtomicU32::new(1);

impl Kanal {
    fn isle(&self, y: Option<u8>) -> Option<u8> {
        if self.hedef.ic { ic_ekran(&self.hedef.yol, y) } else { dis_ekran(self.hedef.h, y) }
    }

    fn yaz(&self) {
        let mut son = None;
        loop {
            let bekle = {
                let Ok(istek) = self.istek.lock() else { return };
                let Some(i) = &*istek else { return };
                i.bekle(son, Instant::now())
            };
            if !bekle.is_zero() { std::thread::sleep(bekle); continue }
            let Ok(_kilit) = self.kilit.lock() else { return };
            // Ekran değişmişse eski sürgü başka ekrana yazmasın.
            let var = hedefler().contains(&self.hedef);
            let (y, surum) = {
                let Ok(istek) = self.istek.lock() else { return };
                let Some(i) = &*istek else { return };
                if !i.bekle(son, Instant::now()).is_zero() { continue }
                (i.yuzde, i.surum)
            };
            let (oldu, deger) = if var { yaz_oku(y, |v| self.isle(v)) } else { (false, None) };
            if let Some(d) = deger { *self.son.lock().unwrap() = Some((surum, d)); }
            son = Some(Instant::now());
            let Ok(mut istek) = self.istek.lock() else { return };
            if istek.as_ref().is_some_and(|i| i.surum == surum) {
                let i = istek.take().unwrap();
                i.haber.ver(Sonuc::Parlak(Yanit { no: self.no, surum, oldu, deger }));
                return
            }
        }
    }
}

fn yaz_oku(y: u8, mut isle: impl FnMut(Option<u8>) -> Option<u8>) -> (bool, Option<u8>) {
    match isle(Some(y)) {
        Some(d) => (true, Some(d)),
        None => (false, isle(None)),
    }
}

pub fn koy(e: &mut Ekran, yuzde: u8, haber: &Haber) {
    if e.yuzde == yuzde && !e.hata { return }
    let Some(k) = KANALLAR.lock().ok().and_then(|v| v.iter().find(|k| k.no == e.no).cloned()) else { return };
    let Ok(mut istek) = k.istek.lock() else { return };
    let surum = k.surum.fetch_add(1, Ordering::Relaxed) + 1;
    let ilk = istek.replace(Istek { yuzde, zaman: Instant::now(), surum, haber: haber.clone() }).is_none();
    if ilk {
        let yazici = k.clone();
        if std::thread::Builder::new().spawn(move || yazici.yaz()).is_err() { *istek = None; return }
    }
    (e.yuzde, e.surum, e.hata) = (yuzde, surum, false);
}

pub fn oku() -> Vec<Ekran> {
    let hedef = hedefler();
    let kanallar = {
        let Ok(mut eski) = KANALLAR.lock() else { return vec![] };
        let yeni: Vec<_> = hedef.into_iter().map(|h| {
            eski.iter().find(|k| k.hedef == h).cloned().unwrap_or_else(|| Arc::new(Kanal {
                no: SIRA.fetch_add(1, Ordering::Relaxed), hedef: h, kilit: Mutex::new(()), istek: Mutex::new(None),
                surum: AtomicU64::new(0), son: Mutex::new(None),
            }))
        }).collect();
        *eski = yeni.clone();
        yeni
    };
    let (ver, al) = mpsc::channel();
    for k in &kanallar {
        let (k, ver) = (k.clone(), ver.clone());
        let _ = std::thread::Builder::new().spawn(move || {
            // Takılı kalan sürücünün ardına yeni okuma yığma.
            let Ok(_kilit) = k.kilit.try_lock() else { return };
            let surum = {
                let Ok(i) = k.istek.lock() else { return };
                if i.is_some() { return }
                k.surum.load(Ordering::Relaxed)
            };
            if let Some(y) = k.isle(None) { *k.son.lock().unwrap() = Some((surum, y)); }
            let _ = ver.send(());
        });
    }
    drop(ver);
    let bitis = Instant::now() + Duration::from_millis(900);
    while al.recv_timeout(bitis.saturating_duration_since(Instant::now())).is_ok() {}
    // Meşgul ya da geç cevap veren ekranın son doğrulanmış değeri kalır.
    let mut sonuc: Vec<_> = kanallar.iter().filter_map(|k| {
        let (surum, yuzde) = (*k.son.lock().ok()?)?;
        Some(Ekran { no: k.no, ad: k.hedef.ad.clone(), yuzde, ic: k.hedef.ic, surum, son: yuzde, hata: false })
    }).collect();
    sonuc.sort_by_key(|e| (!e.ic, e.no));
    sonuc
}

#[cfg(test)]
mod deneme {
    use super::*;

    fn ekran(no: u32, surum: u64, yuzde: u8) -> Ekran {
        Ekran { no, ad: String::new(), ic: false, yuzde, surum, son: 30, hata: false }
    }

    #[test]
    fn inceleme_eski_okuma_ve_ekran_degisimi() {
        let mut l = vec![ekran(1, 2, 80), ekran(2, 0, 20)];
        guncelle(&mut l, vec![ekran(1, 1, 30), ekran(3, 0, 40)]);
        assert_eq!(l.iter().map(|e| (e.no, e.yuzde)).collect::<Vec<_>>(), [(1, 80), (3, 40)]);
    }

    #[test]
    fn inceleme_yalniz_hatada_oku() {
        assert_eq!(yaz_oku(80, |v| Some(v.unwrap())), (true, Some(80)));
        assert_eq!(yaz_oku(80, |v| v.is_none().then_some(30)), (false, Some(30)));
        assert_eq!(yaz_oku(80, |_| None), (false, None));
    }

    #[test]
    fn inceleme_yazma_hatasi() {
        let mut l = [ekran(1, 2, 80)];
        yazildi(&mut l, Yanit { no: 1, surum: 1, oldu: false, deger: Some(10) });
        assert_eq!(l[0].yuzde, 80);
        yazildi(&mut l, Yanit { no: 1, surum: 2, oldu: false, deger: None });
        assert_eq!(l[0].yuzde, 30);
        assert!(l[0].hata);
        yazildi(&mut l, Yanit { no: 1, surum: 2, oldu: false, deger: Some(35) });
        assert_eq!(l[0].yuzde, 35);
    }

    #[test]
    fn aralik() {
        assert_eq!(yuzde(20, 60, 100), Some(50));
        assert_eq!(yuzde(20, 101, 100), None);
        assert_eq!(yuzde(0, 0, 0), None);
        assert_eq!(yuzde(0, 20, u32::MAX), None);
        assert_eq!(ham(20, 50, 100), 60);
        for y in 0..=100 { assert_eq!(yuzde(100, ham(100, y, 65535), 65535), Some(y)); }
    }

    #[test]
    fn son_istek() {
        let t = Instant::now();
        let ms = Duration::from_millis;
        let mut s = None;
        let istek = |yuzde, zaman| Istek { yuzde, zaman, surum: 1, haber: Haber::deneme() };
        assert!(s.replace(istek(10, t)).is_none());
        assert!(s.replace(istek(80, t + ms(40))).is_some());
        let i = s.unwrap();
        assert_eq!(i.yuzde, 80);
        assert_eq!(i.bekle(None, t + ms(60)), ms(40));
        assert_eq!(i.bekle(Some(t + ms(90)), t + ms(100)), ms(50));
        assert_eq!(i.bekle(None, t + ms(100)), Duration::ZERO);
    }

    #[test]
    #[ignore]
    fn gercek_oku() {
        let t = Instant::now();
        let v = oku();
        println!("parlaklık {}, iç {}, {:?}", v.len(), v.iter().filter(|e| e.ic).count(), t.elapsed());
        assert!(v.iter().all(|e| e.yuzde <= 100));
    }
}
