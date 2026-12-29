// Ses ve ağ. Değişince Windows haber verir, sürekli sorulmaz.
use crate::{dil, sahip};
use crate::olay::{M_AG, M_SES};
use windows::Networking::Connectivity::*;
use windows::Win32::Devices::FunctionDiscovery::PKEY_Device_FriendlyName;
use windows::Win32::Devices::FunctionDiscovery::PKEY_Device_DeviceDesc;
use windows::Win32::Foundation::*;
use windows::Win32::Media::Audio::Endpoints::*;
use windows::Win32::Media::Audio::*;
use windows::Win32::System::Com::*;
use windows::Win32::System::Registry::*;
use windows::Win32::UI::WindowsAndMessaging::PostMessageW;
use windows::core::{GUID, HRESULT, IUnknown, IUnknown_Vtbl, PCWSTR, Result, implement, interface, w};

// ---------- bilgisayarla birlikte açılma ----------
const RUN: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
/// Görev Yöneticisi'nden kapatılan açılışlar burada işaretlenir
const RUN_IZIN: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved\\Run");
const RUN_AD: PCWSTR = w!("Pervaz");

fn acilis_kaydi() -> Option<String> {
    let mut b = [0u16; 1024];
    let mut n = size_of_val(&b) as u32;
    unsafe { RegGetValueW(HKEY_CURRENT_USER, RUN, RUN_AD, RRF_RT_REG_SZ, None, Some(b.as_mut_ptr() as _), Some(&mut n)).ok().ok()?; }
    String::from_utf16(&b[..(n as usize / 2).saturating_sub(1)]).ok()
}
pub fn acilis_oku() -> bool {
    let Ok(ben) = std::env::current_exe() else { return false };
    acilis_bizim(acilis_kaydi().as_deref(), &ben) && izinli()
}
fn acilis_bizim(k: Option<&str>, ben: &std::path::Path) -> bool {
    k.and_then(sahip::komut).is_some_and(|p| sahip::ayni(p, ben))
}
fn izinli() -> bool {
    let mut b = [0u8; 12];
    let mut n = b.len() as u32;
    let r = unsafe { RegGetValueW(HKEY_CURRENT_USER, RUN_IZIN, RUN_AD, RRF_RT_REG_BINARY, None, Some(b.as_mut_ptr() as _), Some(&mut n)) };
    r.is_err() || b[0] & 1 == 0
}
pub fn acilis_yaz(ac: bool) -> Result<()> {
    let ben = std::env::current_exe()?;
    unsafe {
        if !ac { return if acilis_bizim(acilis_kaydi().as_deref(), &ben) { RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN, RUN_AD).ok() } else { Ok(()) }; }
        let y: Vec<u16> = format!("\"{}\"\0", ben.display()).encode_utf16().collect();
        RegSetKeyValueW(HKEY_CURRENT_USER, RUN, RUN_AD, REG_SZ.0, Some(y.as_ptr() as _), (y.len() * 2) as u32).ok()?;
        // Yalnız kullanıcı açmayı seçtiğinde eski devre dışı işaretini kaldır.
        let _ = RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN_IZIN, RUN_AD);
        Ok(())
    }
}
/// Klasör taşındıysa ya da kayıt eski bir kopyayı gösteriyorsa buraya çevrilir. Yalnız asıl yerinden, `program` klasöründen açılınca bakılır.
pub fn acilis_duzelt() {
    let Ok(ben) = std::env::current_exe() else { return };
    let Some(k) = acilis_kaydi() else { return };
    let Some(k) = sahip::komut(&k) else { return };
    let asil = ben.parent().and_then(|p| p.file_name()).is_some_and(|a| a.eq_ignore_ascii_case("program"));
    if !sahip::ayni(k, &ben) && (asil || !k.exists()) && izinli() {
        match acilis_yaz(true) { Ok(()) => crate::kayit("acilis kaydi yeni yere cevrildi"), Err(e) => crate::kayit(&format!("acilis kaydi duzelmedi: {e}")) }
    }
}

#[test]
fn acilis_yalniz_bu_kopyada_kapanir() {
    let ben = std::path::Path::new(r"C:\Yeni yer\pervaz.exe");
    assert!(acilis_bizim(Some(r#""c:\YENI yer\Pervaz.exe" --gizle"#), ben));
    assert!(!acilis_bizim(Some(r#""C:\diger\pervaz.exe" --geri"#), ben));
    assert!(!acilis_bizim(None, ben));
}

#[derive(Clone, PartialEq)]
pub struct Ag { pub simge: &'static str, pub tur: &'static str, pub ad: String, pub bagli: bool }
impl Default for Ag { fn default() -> Self { Self { simge: "\u{E839}", tur: "", ad: String::new(), bagli: false } } }

/// Çekimi zayıf ağın simgesi: altına bütün çizgiler soluk çizilir, kalan çizgi tek başına nokta gibi durmasın
pub fn zayif(simge: &str) -> bool { matches!(simge, "\u{E872}" | "\u{E873}" | "\u{E874}") }
pub fn ses_simgesi(v: f32, sessiz: bool) -> &'static str {
    if sessiz || v < 0.005 { "\u{E74F}" } else if v < 0.34 { "\u{E993}" } else if v < 0.67 { "\u{E994}" } else { "\u{E995}" }
}

pub fn ag() -> Ag {
    let p = NetworkInformation::GetInternetConnectionProfile().ok();
    let Some(p) = p else { return Ag { simge: "\u{F384}", tur: dil::c("Ağ"), ad: dil::c("Bağlı değil").into(), bagli: false } };
    let tur = p.NetworkAdapter().and_then(|a| a.IanaInterfaceType()).unwrap_or(0);
    let var = p.GetNetworkConnectivityLevel().is_ok_and(|s| s == NetworkConnectivityLevel::InternetAccess);
    let durum = if var { dil::c("Bağlı") } else { dil::c("İnternet yok") };
    let wwan = p.IsWwanConnectionProfile().unwrap_or(false);
    if tur == 71 && !wwan {
        let c = p.GetSignalBars().and_then(|b| b.Value()).unwrap_or(4);
        let simge = match c { 0 | 1 => "\u{E872}", 2 => "\u{E873}", 3 => "\u{E874}", _ => "\u{E701}" };
        return Ag { simge, tur: "Wi-Fi", ad: p.ProfileName().map(|x| x.to_string()).unwrap_or_else(|_| durum.into()), bagli: var };
    }
    let (simge, tur) = ag_turu(tur, wwan);
    Ag { simge, tur, ad: durum.into(), bagli: var }
}

fn ag_turu(tur: u32, wwan: bool) -> (&'static str, &'static str) {
    match tur {
        6 if !wwan => ("\u{E839}", dil::c("Kablolu ağ")),
        243 | 244 => ("\u{E870}", dil::c("Ağ")),
        _ if wwan => ("\u{E870}", dil::c("Ağ")),
        _ => ("\u{F384}", dil::c("Ağ")),
    }
}

#[test]
fn inceleme_mobil_ag() {
    assert_ne!(ag_turu(6, false), ag_turu(243, true));
    assert_eq!(ag_turu(6, true), ag_turu(244, false));
    assert_ne!(ag_turu(0, false), ag_turu(6, false));
}

#[implement(IAudioEndpointVolumeCallback, IMMNotificationClient)]
struct Haberci(isize);
impl Haberci { fn haber(&self, neden: usize) { unsafe { let _ = PostMessageW(Some(HWND(self.0 as _)), M_SES, WPARAM(neden), LPARAM(0)); } } }
impl IAudioEndpointVolumeCallback_Impl for Haberci_Impl {
    fn OnNotify(&self, _: *mut AUDIO_VOLUME_NOTIFICATION_DATA) -> Result<()> { self.haber(0); Ok(()) }
}
impl IMMNotificationClient_Impl for Haberci_Impl {
    fn OnDeviceStateChanged(&self, _: &PCWSTR, _: DEVICE_STATE) -> Result<()> { self.haber(1); Ok(()) }
    fn OnDeviceAdded(&self, _: &PCWSTR) -> Result<()> { Ok(()) }
    fn OnDeviceRemoved(&self, _: &PCWSTR) -> Result<()> { Ok(()) }
    fn OnDefaultDeviceChanged(&self, a: EDataFlow, r: ERole, _: &PCWSTR) -> Result<()> { if a == eRender && r == eMultimedia { self.haber(1); } Ok(()) }
    fn OnPropertyValueChanged(&self, _: &PCWSTR, _: &PROPERTYKEY) -> Result<()> { Ok(()) }
}

/// Windows'un çıkış seçme arayüzü. Belgelenmemiştir, ses değiştirme programlarının hepsi bunu kullanır.
#[interface("f8679f50-850a-41cf-9c72-430f290290c8")]
unsafe trait ICikisSec: IUnknown {
    fn a1(&self) -> HRESULT;
    fn a2(&self) -> HRESULT;
    fn a3(&self) -> HRESULT;
    fn a4(&self) -> HRESULT;
    fn a5(&self) -> HRESULT;
    fn a6(&self) -> HRESULT;
    fn a7(&self) -> HRESULT;
    fn a8(&self) -> HRESULT;
    fn a9(&self) -> HRESULT;
    fn a10(&self) -> HRESULT;
    fn varsayilan(&self, kimlik: PCWSTR, rol: ERole) -> HRESULT;
}
const CIKIS_SEC: GUID = GUID::from_u128(0x870af99c_171d_4f9e_af0d_e63df40c2bc9);

#[derive(Clone, PartialEq)]
pub struct Cikis { pub kimlik: String, pub ad: String, pub aygit: String, pub secili: bool }

/// (büyük yazılacak, altına yazılacak). "Hoparlör" gibi genel adda aygıtın adı, ekranda ekranın adı öne çıkar.
fn adlandir(ad: String, aygit: String) -> (String, String) {
    // aynı aygıttan ikincisine Windows "2- " ekler
    let a = aygit.split_once("- ").filter(|x| !x.0.is_empty() && x.0.chars().all(|c| c.is_ascii_digit())).map_or(aygit.as_str(), |x| x.1);
    let a = a.trim_end_matches("(WDM)").trim().to_string();
    let genel = ["hoparlör", "kulaklık", "speaker", "headphone", "headset", "dijital", "digital", "line out"].iter().any(|g| ad.to_lowercase().starts_with(g));
    if a.is_empty() { (ad, String::new()) } else if genel { (a, ad) } else { (ad, a) }
}
#[test]
fn cikis_adi() {
    let f = |a: &str, b: &str| adlandir(a.into(), b.into());
    assert_eq!(f("Hoparlör", "2- JBL Quantum Stream"), ("JBL Quantum Stream".into(), "Hoparlör".into()));
    assert_eq!(f("Odyssey G40B", "NVIDIA High Definition Audio"), ("Odyssey G40B".into(), "NVIDIA High Definition Audio".into()));
    assert_eq!(f("Hoparlör", "").0, "Hoparlör");
}

pub struct Ses { liste: IMMDeviceEnumerator, uc: Option<IAudioEndpointVolume>, haberci: IAudioEndpointVolumeCallback,
    /// Windows bunu kendi tutmaz: bırakılırsa ilk çıkış değişiminde program çöker
    aygit: IMMNotificationClient }
/// Çubuğu kapanan ekrana haber gelmesin
impl Drop for Ses {
    fn drop(&mut self) {
        unsafe {
            if let Some(u) = self.uc.take() { let _ = u.UnregisterControlChangeNotify(&self.haberci); }
            let _ = self.liste.UnregisterEndpointNotificationCallback(&self.aygit);
        }
    }
}
impl Ses {
    pub fn yeni(h: HWND) -> Result<Self> {
        unsafe {
            let liste: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
            let haberci: IAudioEndpointVolumeCallback = Haberci(h.0 as isize).into();
            let aygit: IMMNotificationClient = Haberci(h.0 as isize).into();
            liste.RegisterEndpointNotificationCallback(&aygit)?;
            let mut s = Self { liste, uc: None, haberci, aygit };
            s.bagla();
            Ok(s)
        }
    }
    /// Varsayılan çıkış değişince yeniden bağlanır.
    pub fn bagla(&mut self) {
        unsafe {
            if let Some(u) = self.uc.take() { let _ = u.UnregisterControlChangeNotify(&self.haberci); }
            self.uc = self.liste.GetDefaultAudioEndpoint(eRender, eMultimedia).and_then(|d| d.Activate::<IAudioEndpointVolume>(CLSCTX_ALL, None)).ok();
            if let Some(u) = &self.uc { let _ = u.RegisterControlChangeNotify(&self.haberci); }
        }
    }
    pub fn oku(&self) -> (f32, bool) {
        let Some(u) = &self.uc else { return (0.0, true) };
        unsafe { (u.GetMasterVolumeLevelScalar().unwrap_or(0.0), u.GetMute().is_ok_and(|m| m.as_bool())) }
    }
    pub fn ayarla(&self, v: f32) {
        let Some(u) = &self.uc else { return };
        unsafe { let _ = u.SetMasterVolumeLevelScalar(v.clamp(0.0, 1.0), std::ptr::null()); if v > 0.0 { let _ = u.SetMute(false, std::ptr::null()); } }
    }
    pub fn sessiz(&self, s: bool) { if let Some(u) = &self.uc { unsafe { let _ = u.SetMute(s, std::ptr::null()); } } }

    pub fn cikislar() -> Vec<Cikis> {
        let kim = |d: &IMMDevice| unsafe { d.GetId().ok().and_then(|p| { let s = p.to_string().ok(); CoTaskMemFree(Some(p.0 as _)); s }) };
        unsafe {
            let Ok(liste) = CoCreateInstance::<_, IMMDeviceEnumerator>(&MMDeviceEnumerator, None, CLSCTX_ALL) else { return vec![] };
            let on = liste.GetDefaultAudioEndpoint(eRender, eMultimedia).ok().and_then(|d| kim(&d));
            let Ok(l) = liste.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE) else { return vec![] };
            (0..l.GetCount().unwrap_or(0)).filter_map(|i| {
                let d = l.Item(i).ok()?;
                let k = kim(&d)?;
                let s = d.OpenPropertyStore(STGM_READ).ok()?;
                let tam = s.GetValue(&PKEY_Device_FriendlyName).ok()?.to_string();
                let ad = s.GetValue(&PKEY_Device_DeviceDesc).map(|v| v.to_string()).unwrap_or_default();
                // "Hoparlör (PRO X 2)" → iki parçaya ayrılır
                let aygit = tam.strip_prefix(&format!("{ad} (")).and_then(|x| x.strip_suffix(')')).unwrap_or("").to_string();
                let (ad, aygit) = adlandir(if ad.is_empty() { tam } else { ad }, aygit);
                Some(Cikis { secili: Some(&k) == on.as_ref(), kimlik: k, ad, aygit })
            }).collect()
        }
    }
    pub fn sec(&self, kimlik: &str) -> Result<()> {
        let k: Vec<u16> = kimlik.encode_utf16().chain([0]).collect();
        unsafe {
            let s: ICikisSec = CoCreateInstance(&CIKIS_SEC, None, CLSCTX_ALL)?;
            for r in [eConsole, eMultimedia, eCommunications] { s.varsayilan(PCWSTR(k.as_ptr()), r).ok()?; }
        }
        Ok(())
    }
}

/// Ağ haberi; bırakılınca dinleme biter
pub struct AgDinle(Option<i64>);
impl Drop for AgDinle { fn drop(&mut self) { if let Some(n) = self.0 { let _ = NetworkInformation::RemoveNetworkStatusChanged(n); } } }
pub fn ag_dinle(h: HWND) -> AgDinle {
    let h = h.0 as isize;
    AgDinle(NetworkInformation::NetworkStatusChanged(&NetworkStatusChangedEventHandler::new(move |_| {
        unsafe { let _ = PostMessageW(Some(HWND(h as _)), M_AG, WPARAM(0), LPARAM(0)); }
        Ok(())
    })).ok())
}
