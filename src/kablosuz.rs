//! İşçiden çağrılır. Tarama ve bağlantı sonucu sonraki oku'da görülür.
use std::ptr::null_mut;
use windows::Win32::Foundation::*;
use windows::Win32::NetworkManagement::WiFi::*;
use windows::core::{GUID, PCWSTR};

pub struct Ag {
    pub kart: GUID,
    pub ssid: Vec<u8>,
    pub ad: String,
    pub cizgi: u8,
    pub kilitli: bool,
    pub bagli: bool,
    pub kayitli: bool,
}
#[derive(Default)]
pub enum Hal { #[default] Yok, Kapali, IzinYok, Acik(Vec<Ag>) }
#[derive(Debug, PartialEq)]
pub enum Neden { Yok, Kapali, IzinYok, Kayitsiz, Bulunamadi, Windows(u32) }

fn denetle(kod: u32) -> Result<(), Neden> {
    match WIN32_ERROR(kod) {
        ERROR_SUCCESS => Ok(()),
        ERROR_ACCESS_DENIED => Err(Neden::IzinYok),
        ERROR_NDIS_DOT11_POWER_STATE_INVALID => Err(Neden::Kapali),
        ERROR_SERVICE_NOT_ACTIVE | ERROR_NOT_SUPPORTED => Err(Neden::Yok),
        _ => Err(Neden::Windows(kod)),
    }
}

struct Oturum(HANDLE);
impl Drop for Oturum {
    fn drop(&mut self) { unsafe { WlanCloseHandle(self.0, None); } }
}

struct Bellek<T>(*mut T);
impl<T> Drop for Bellek<T> {
    fn drop(&mut self) { unsafe { WlanFreeMemory(self.0.cast()); } }
}

fn al<T>(iste: impl FnOnce(*mut *mut T) -> u32) -> Result<Bellek<T>, Neden> {
    let mut p = null_mut();
    denetle(iste(&mut p))?;
    if p.is_null() { return Err(Neden::Yok) }
    Ok(Bellek(p))
}

struct Aday {
    ag: Ag,
    veri: WLAN_AVAILABLE_NETWORK,
}

impl Aday {
    fn yeni(kart: GUID, veri: WLAN_AVAILABLE_NETWORK) -> Option<Self> {
        let s = &veri.dot11Ssid;
        let bayt = s.ucSSID.get(..s.uSSIDLength as usize)?;
        if bayt.is_empty() || bayt.iter().all(|&b| b == 0) { return None }
        let ad = String::from_utf8_lossy(bayt).into_owned();
        let ag = Ag {
            kart, ssid: bayt.to_vec(), ad,
            cizgi: veri.wlanSignalQuality.min(100).div_ceil(25) as u8,
            kilitli: veri.bSecurityEnabled.as_bool(),
            bagli: veri.dwFlags & WLAN_AVAILABLE_NETWORK_CONNECTED != 0,
            kayitli: veri.dwFlags & WLAN_AVAILABLE_NETWORK_HAS_PROFILE != 0 && veri.strProfileName[0] != 0,
        };
        Some(Self { ag, veri })
    }

    fn oncelik(&self) -> (bool, bool, bool, u32) {
        (self.ag.bagli, self.ag.kayitli, self.ag.kilitli, self.veri.wlanSignalQuality)
    }

    fn istek(&self) -> Result<WLAN_CONNECTION_PARAMETERS, Neden> {
        let mut p = WLAN_CONNECTION_PARAMETERS { dot11BssType: self.veri.dot11BssType, ..Default::default() };
        if self.ag.kayitli {
            p.wlanConnectionMode = wlan_connection_mode_profile;
            p.strProfile = PCWSTR(self.veri.strProfileName.as_ptr());
        } else {
            // ilk bağlantı Windows'un kendi penceresinde yapılır
            return Err(Neden::Kayitsiz);
        }
        Ok(p)
    }
}

fn sirala(mut a: Vec<Aday>) -> Vec<Aday> {
    // Aynı adlı açık ağ, kayıtlı ya da kilitli ağın yerini alamaz.
    a.sort_by(|x, y| x.ag.ssid.cmp(&y.ag.ssid).then_with(|| y.oncelik().cmp(&x.oncelik())));
    a.dedup_by(|x, y| x.ag.ssid == y.ag.ssid);
    a.sort_by_key(|x| (!x.ag.bagli, std::cmp::Reverse(x.veri.wlanSignalQuality)));
    a
}

impl Oturum {
    fn yeni() -> Result<Self, Neden> {
        let mut h = HANDLE::default();
        unsafe { denetle(WlanOpenHandle(WLAN_API_VERSION_2_0, None, &mut 0, &mut h))?; }
        Ok(Self(h))
    }

    fn kartlar(&self) -> Result<Vec<WLAN_INTERFACE_INFO>, Neden> {
        unsafe {
            let b = al(|p| WlanEnumInterfaces(self.0, None, p))?;
            let n = (*b.0).dwNumberOfItems as usize;
            if n == 0 { return Err(Neden::Yok) }
            let p = (&raw const (*b.0).InterfaceInfo).cast();
            Ok(std::slice::from_raw_parts(p, n).to_vec())
        }
    }

    fn radyolar(&self, k: &GUID) -> Result<Vec<WLAN_PHY_RADIO_STATE>, Neden> {
        unsafe {
            let mut boy = 0;
            let b = al(|p| WlanQueryInterface(self.0, k, wlan_intf_opcode_radio_state, None, &mut boy, p, None))?;
            if boy < 4 { return Err(Neden::Yok) }
            let n = b.0.cast::<u32>().read() as usize;
            let sinir = (boy as usize - 4) / size_of::<WLAN_PHY_RADIO_STATE>();
            if n > sinir || n > 64 { return Err(Neden::Yok) }
            Ok(std::slice::from_raw_parts(b.0.byte_add(4).cast(), n).to_vec())
        }
    }

    fn liste(&self) -> Result<Vec<Aday>, Neden> {
        let mut sonuc = Vec::new();
        let mut acik = false;
        let mut hata = Neden::Kapali;
        for k in self.kartlar()? {
            let id = k.InterfaceGuid;
            match self.radyolar(&id) {
                Ok(r) if !r.is_empty() && r.iter().all(kapali) => continue,
                Err(Neden::IzinYok) => return Err(Neden::IzinYok),
                _ => {}
            }
            unsafe {
                let b = match al(|p| WlanGetAvailableNetworkList(self.0, &id, 0, None, p)) {
                    Ok(b) => b,
                    Err(Neden::IzinYok) => return Err(Neden::IzinYok),
                    Err(e) => { hata = e; continue }
                };
                acik = true;
                let n = (*b.0).dwNumberOfItems as usize;
                let p = (&raw const (*b.0).Network).cast();
                for &v in std::slice::from_raw_parts(p, n) {
                    if let Some(a) = Aday::yeni(id, v) { sonuc.push(a); }
                }
            }
        }
        if acik { Ok(sirala(sonuc)) } else { Err(hata) }
    }
}

/// Ön gösterim için yalnız kart ve radyo durumu. Bağlantı adı sistem::ag'den gelir.
pub fn durum() -> Hal {
    let Ok(o) = Oturum::yeni() else { return Hal::Yok };
    let Ok(kartlar) = o.kartlar() else { return Hal::Yok };
    for k in kartlar {
        if !o.radyolar(&k.InterfaceGuid).is_ok_and(|r| !r.is_empty() && r.iter().all(kapali)) { return Hal::Acik(vec![]) }
    }
    Hal::Kapali
}

fn kapali(p: &WLAN_PHY_RADIO_STATE) -> bool {
    p.dot11SoftwareRadioState == dot11_radio_state_off || p.dot11HardwareRadioState == dot11_radio_state_off
}

pub fn oku() -> Hal {
    match Oturum::yeni().and_then(|o| o.liste()) {
        Ok(a) => Hal::Acik(a.into_iter().map(|x| x.ag).collect()),
        Err(Neden::IzinYok) => Hal::IzinYok,
        Err(Neden::Kapali) => Hal::Kapali,
        _ => Hal::Yok,
    }
}

pub fn baglan(ssid: &[u8]) -> Result<(), Neden> {
    let o = Oturum::yeni()?;
    let a = o.liste()?.into_iter().find(|x| x.ag.ssid == ssid).ok_or(Neden::Bulunamadi)?;
    if a.ag.bagli { return Ok(()) }
    let p = a.istek()?;
    unsafe { denetle(WlanConnect(o.0, &a.ag.kart, &p, None)) }
}

pub fn tara() -> Result<(), Neden> {
    let o = Oturum::yeni()?;
    let mut sonuc = Err(Neden::Kapali);
    for k in o.kartlar()? {
        let r = unsafe { denetle(WlanScan(o.0, &k.InterfaceGuid, None, None, None)) };
        if r == Err(Neden::IzinYok) { return r }
        sonuc = sonuc.or(r);
    }
    sonuc
}

fn ayni(b: &WLAN_CONNECTION_ATTRIBUTES, ssid: &[u8]) -> bool {
    let s = &b.wlanAssociationAttributes.dot11Ssid;
    b.isState == wlan_interface_state_connected && !ssid.is_empty() && s.ucSSID.get(..s.uSSIDLength as usize) == Some(ssid)
}

pub fn kes(kart: &GUID, ssid: &[u8]) -> Result<(), Neden> {
    let o = Oturum::yeni()?;
    unsafe {
        let mut boy = 0;
        let b = al(|p| WlanQueryInterface(o.0, kart, wlan_intf_opcode_current_connection, None, &mut boy, p, None))?;
        if (boy as usize) < size_of::<WLAN_CONNECTION_ATTRIBUTES>() || !ayni(&*b.0.cast(), ssid) { return Err(Neden::Bulunamadi) }
        denetle(WlanDisconnect(o.0, kart, None))
    }
}

pub fn ac(acik: bool) -> Result<(), Neden> {
    let o = Oturum::yeni()?;
    for k in o.kartlar()? {
        for mut r in o.radyolar(&k.InterfaceGuid)? {
            r.dot11SoftwareRadioState = if acik { dot11_radio_state_on } else { dot11_radio_state_off };
            unsafe { denetle(WlanSetInterface(o.0, &k.InterfaceGuid, wlan_intf_opcode_radio_state,
                size_of_val(&r) as u32, (&raw const r).cast(), None))?; }
        }
    }
    Ok(())
}

#[cfg(test)]
mod deneme {
    use super::*;

    fn aday(ad: u8, guc: u32, bayrak: u32, kilit: bool) -> Aday {
        let mut v = WLAN_AVAILABLE_NETWORK { wlanSignalQuality: guc, dwFlags: bayrak, bSecurityEnabled: kilit.into(), ..Default::default() };
        v.dot11Ssid.ucSSID[0] = ad;
        v.dot11Ssid.uSSIDLength = 1;
        v.strProfileName[0] = 65;
        Aday::yeni(GUID::zeroed(), v).unwrap()
    }

    #[test]
    fn inceleme_ssid() {
        let a = sirala(vec![aday(255, 50, 2, true), aday(254, 50, 2, true)]);
        assert_eq!(a.len(), 2);
        assert_eq!(a[0].ag.ad, a[1].ag.ad);
        assert_ne!(a[0].ag.ssid, a[1].ag.ssid);
    }

    #[test]
    fn inceleme_kesmeden_dogrula() {
        let mut b = WLAN_CONNECTION_ATTRIBUTES::default();
        b.wlanAssociationAttributes.dot11Ssid = aday(255, 50, 1, true).veri.dot11Ssid;
        assert!(!ayni(&b, &[255]));
        b.isState = wlan_interface_state_connected;
        assert!(ayni(&b, &[255]));
        assert!(!ayni(&b, &[254]));
        b.wlanAssociationAttributes.dot11Ssid.uSSIDLength = 33;
        assert!(!ayni(&b, &[255]));
    }

    #[test]
    fn tek_satir_ve_sira() {
        let a = sirala(vec![aday(65, 80, 0, false), aday(66, 1, 1, true), aday(65, 60, 0, false), aday(67, 81, 0, true)]);
        assert_eq!(a.iter().map(|x| x.veri.wlanSignalQuality).collect::<Vec<_>>(), [1, 81, 80]);
        assert_eq!(a[0].ag.cizgi, 1);
        assert_eq!(aday(65, 110, 0, false).ag.cizgi, 4);
    }

    #[test]
    fn bagli_ve_kayitli_oncelikli() {
        let a = sirala(vec![aday(65, 90, 0, false), aday(65, 40, 2, true),
            aday(66, 10, 1, true), aday(66, 60, 2, true)]);
        assert_eq!(a.len(), 2);
        assert!(a[0].ag.bagli);
        assert!(a[1].ag.kayitli && a[1].ag.kilitli);
        assert_eq!(a[1].ag.cizgi, 2);
    }

    #[test]
    fn profil_ve_izin() {
        let a = sirala(vec![aday(65, 10, 0, true), aday(65, 100, 0, false)]);
        assert!(matches!(a[0].istek(), Err(Neden::Kayitsiz)));
        assert_eq!(aday(65, 50, 2, true).istek().unwrap().wlanConnectionMode, wlan_connection_mode_profile);
        assert!(aday(65, 50, 0, false).istek().is_err());
        assert_eq!(denetle(ERROR_ACCESS_DENIED.0), Err(Neden::IzinYok));
    }

    #[test]
    #[ignore]
    fn gercek_oku() {
        let t = std::time::Instant::now();
        let (hal, n) = match oku() {
            Hal::Acik(a) => ("açık", a.len()), Hal::Kapali => ("kapalı", 0),
            Hal::IzinYok => ("izin yok", 0), Hal::Yok => ("yok", 0),
        };
        println!("Wi-Fi {hal} {n}, {:?}", t.elapsed());
    }
}
