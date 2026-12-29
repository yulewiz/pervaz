//! Çağrılar MTA işçisi içindir. Eşleşmiş aygıtları okurken bağlantı açılmaz.
use windows::Devices::Bluetooth::BluetoothLEDevice;
use windows::Devices::Enumeration::{DeviceInformation, DeviceInformationKind};
use windows::Devices::Radios::{Radio, RadioAccessStatus, RadioKind, RadioState};
use windows::Foundation::IPropertyValue;
use windows::Win32::Devices::Bluetooth::*;
use windows::Win32::Devices::DeviceAndDriverInstallation::*;
use windows::Win32::Devices::FunctionDiscovery::PKEY_Device_ContainerId;
use windows::Win32::Devices::Properties::*;
use windows::Win32::Foundation::*;
use windows::Win32::Media::Audio::*;
use windows::Win32::Media::KernelStreaming::*;
use windows::Win32::System::Com::StructuredStorage::PropVariantToGUID;
use windows::Win32::System::Com::*;
use windows::Win32::System::WinRT::{RoInitialize, RoUninitialize, RO_INIT_MULTITHREADED};
use windows::core::{GUID, HSTRING, Interface, PCWSTR, Result, w};

#[derive(PartialEq, Debug, Clone, Copy)]
pub enum Tur { Kulaklik, Hoparlor, Fare, Klavye, Kol, Telefon, Baska }
pub struct Aygit {
    pub kimlik: String,
    pub ad: String,
    pub tur: Tur,
    pub bagli: bool,
    pub pil: Option<u8>,
    pub ses: bool,
}
#[derive(Default)]
pub enum Hal { #[default] Yok, Kapali, Acik(Vec<Aygit>) }

struct Oturum;
impl Oturum {
    fn yeni() -> Result<Self> {
        unsafe { RoInitialize(RO_INIT_MULTITHREADED)?; }
        Ok(Self)
    }
}
impl Drop for Oturum {
    fn drop(&mut self) { unsafe { RoUninitialize(); } }
}

fn radyolar() -> Result<Vec<Radio>> {
    let r = Radio::GetRadiosAsync()?.join()?;
    Ok(r.into_iter().filter(|x| x.Kind().ok() == Some(RadioKind::Bluetooth)).collect())
}

/// İzin penceresi gerekebilir. Arayüzden başlat, cevabı bekleme.
pub fn izin(cevap: impl FnOnce(bool) + Send + 'static) -> Result<()> {
    Radio::RequestAccessAsync()?.when(move |r| cevap(r.is_ok_and(|v| v == RadioAccessStatus::Allowed)))
}

pub fn ac(acik: bool) -> Result<()> {
    let _o = Oturum::yeni()?;
    let liste = radyolar()?;
    if liste.is_empty() { return Err(E_FAIL.into()) }
    for r in liste {
        let durum = if acik { RadioState::On } else { RadioState::Off };
        if r.SetStateAsync(durum)?.join()? != RadioAccessStatus::Allowed { return Err(E_ACCESSDENIED.into()) }
    }
    Ok(())
}

// Klasik aygıt sınıfı ve LE Appearance kodları.
fn tur(ana: u16, alt: u16, le: u16) -> Tur {
    use Tur::*;
    match (ana, alt) {
        (2, _) => Telefon,
        (4, 1 | 2 | 6) => Kulaklik,
        (4, 5 | 7 | 8 | 10) => Hoparlor,
        (5, x) if x & 16 != 0 => Klavye,
        (5, x) if x & 32 != 0 => Fare,
        (5, 1 | 2) => Kol,
        _ => match le {
            0x03c1 => Klavye, 0x03c2 => Fare, 0x03c3 | 0x03c4 => Kol,
            0x0040..=0x007f => Telefon, 0x0940..=0x097f => Kulaklik,
            0x0841 => Hoparlor,
            _ => Baska,
        }
    }
}

struct Satir { aygit: Aygit, adres: String, kap: Option<GUID> }

fn ekle(liste: &mut Vec<Satir>, s: Satir) {
    let Some(x) = liste.iter_mut().find(|x| x.aygit.kimlik == s.aygit.kimlik ||
        (!s.adres.is_empty() && x.adres.eq_ignore_ascii_case(&s.adres))) else {
        liste.push(s);
        return
    };
    let a = &mut x.aygit;
    if x.kap.is_none() && s.kap.is_some() || s.aygit.ses {
        x.kap = s.kap;
        a.kimlik = s.aygit.kimlik;
    }
    a.bagli |= s.aygit.bagli;
    a.ses |= s.aygit.ses;
    if a.ad.is_empty() { a.ad = s.aygit.ad; }
    if a.tur == Tur::Baska { a.tur = s.aygit.tur; }
    a.pil = a.pil.or(s.aygit.pil);
}

fn dusuk_enerji(liste: &mut Vec<Satir>) -> Result<()> {
    const KAP: &str = "System.Devices.Aep.ContainerId";
    const ADRES: &str = "System.Devices.Aep.DeviceAddress";
    const BAGLI: &str = "System.Devices.Aep.IsConnected";
    const LE: &str = "System.Devices.Aep.Bluetooth.Le.Appearance";
    const PIL: &str = "System.Devices.BatteryLife";
    let sorgu = BluetoothLEDevice::GetDeviceSelectorFromPairingState(true)?;
    let alanlar: Vec<_> = [KAP, ADRES, BAGLI, LE, PIL].into_iter().map(HSTRING::from).collect();
    let sonuc = DeviceInformation::FindAllAsyncWithKindAqsFilterAndAdditionalProperties(
        &sorgu, Some(&alanlar.into()), DeviceInformationKind::AssociationEndpoint)?.join()?;
    for d in sonuc {
        let Ok(p) = d.Properties() else { continue };
        let oku = |ad: &str| p.Lookup(&HSTRING::from(ad)).ok()?.cast::<IPropertyValue>().ok();
        let kap = oku(KAP).and_then(|x| x.GetGuid().ok()).filter(|&x| x != GUID::zeroed());
        let adres = oku(ADRES).and_then(|x| x.GetString().ok()).unwrap_or_default().to_string_lossy().replace([':', '-'], "");
        let kimlik = match kap {
            Some(g) => format!("{g:?}"),
            None => match d.Id() { Ok(id) => id.to_string_lossy(), Err(_) => continue },
        };
        let aygit = Aygit {
            kimlik, ad: d.Name().unwrap_or_default().to_string_lossy(),
            tur: tur(0, 0, oku(LE).and_then(|x| x.GetUInt16().ok()).unwrap_or(0)),
            bagli: oku(BAGLI).and_then(|x| x.GetBoolean().ok()).unwrap_or(false),
            pil: oku(PIL).and_then(|x| x.GetUInt8().ok()).filter(|&y| y <= 100),
            ses: false,
        };
        liste.push(Satir { aygit, adres, kap });
    }
    Ok(())
}

struct Arama(HBLUETOOTH_DEVICE_FIND);
impl Drop for Arama {
    fn drop(&mut self) { unsafe { let _ = BluetoothFindDeviceClose(self.0); } }
}

// Klasik aygıtlar için yerel eşleşme kaydı yeter, çevre taraması yapma.
fn klasik(liste: &mut Vec<Satir>) {
    let p = BLUETOOTH_DEVICE_SEARCH_PARAMS {
        dwSize: size_of::<BLUETOOTH_DEVICE_SEARCH_PARAMS>() as u32,
        fReturnAuthenticated: true.into(),
        fIssueInquiry: false.into(), ..Default::default()
    };
    let mut v = BLUETOOTH_DEVICE_INFO { dwSize: size_of::<BLUETOOTH_DEVICE_INFO>() as u32, ..Default::default() };
    unsafe {
        let Ok(h) = BluetoothFindFirstDevice(&p, &mut v) else { return };
        let a = Arama(h);
        loop {
            let adres = format!("{:012X}", v.Address.Anonymous.ullLong);
            let kap = kap_bul(&adres);
            let kod = v.ulClassofDevice;
            let aygit = Aygit {
                kimlik: kap.map_or_else(|| adres.clone(), |g| format!("{g:?}")),
                ad: String::from_utf16_lossy(v.szName.split(|&x| x == 0).next().unwrap_or_default()),
                tur: tur(((kod >> 8) & 31) as u16, ((kod >> 2) & 63) as u16, 0),
                bagli: v.fConnected.as_bool(), pil: None, ses: false,
            };
            liste.push(Satir { aygit, adres, kap });
            if BluetoothFindNextDevice(a.0, &mut v).is_err() { break }
        }
    }
}

fn kap_bul(adres: &str) -> Option<GUID> {
    unsafe {
        let ad = HSTRING::from(format!(r"BTHENUM\DEV_{adres}"));
        let mut n = 0;
        let f = CM_GETIDLIST_FILTER_ENUMERATOR | CM_GETIDLIST_FILTER_PRESENT;
        if CM_Get_Device_ID_List_SizeW(&mut n, &ad, f) != CR_SUCCESS || !(2..=8192).contains(&n) { return None }
        let mut b = vec![0; n as usize];
        if CM_Get_Device_ID_ListW(&ad, &mut b, f) != CR_SUCCESS { return None }
        let mut id = 0;
        if CM_Locate_DevNodeW(&mut id, PCWSTR(b.as_ptr()), CM_LOCATE_DEVNODE_NORMAL) != CR_SUCCESS { return None }
        kap(id)
    }
}

fn kap(id: u32) -> Option<GUID> {
    let mut g = GUID::zeroed();
    let mut tip = DEVPROPTYPE::default();
    let r = unsafe { CM_Get_DevNode_PropertyW(id, &DEVPKEY_Device_ContainerId, &mut tip,
        Some((&raw mut g).cast()), &mut 16, 0) };
    (r == CR_SUCCESS && tip == DEVPROP_TYPE_GUID && g != GUID::zeroed()).then_some(g)
}

// Bazı sürücüler pili yalnız alt aygıtta bildirir.
fn piller(liste: &mut [Satir]) {
    const PIL: DEVPROPKEY = DEVPROPKEY { fmtid: GUID::from_u128(0x104ea319_6ee2_4701_bd47_8ddbf425bbe5), pid: 2 };
    let bayrak = CM_GETIDLIST_FILTER_ENUMERATOR | CM_GETIDLIST_FILTER_PRESENT;
    for yol in [w!("BTHENUM"), w!("BTHLE"), w!("BTHLEDEVICE")] {
        unsafe {
            let mut n = 0;
            if CM_Get_Device_ID_List_SizeW(&mut n, yol, bayrak) != CR_SUCCESS || !(2..=1_000_000).contains(&n) { continue }
            let mut b = vec![0; n as usize];
            if CM_Get_Device_ID_ListW(yol, &mut b, bayrak) != CR_SUCCESS { continue }
            for ad in b.split(|&x| x == 0).take_while(|x| !x.is_empty()) {
                let mut id = 0;
                if CM_Locate_DevNodeW(&mut id, PCWSTR(ad.as_ptr()), CM_LOCATE_DEVNODE_NORMAL) != CR_SUCCESS { continue }
                let mut tip = DEVPROPTYPE::default();
                let mut y = 0;
                if CM_Get_DevNode_PropertyW(id, &PIL, &mut tip, Some(&mut y), &mut 1, 0) != CR_SUCCESS ||
                    tip != DEVPROP_TYPE_BYTE || y > 100 { continue }
                let Some(kap) = kap(id) else { continue };
                for s in liste.iter_mut().filter(|s| s.kap == Some(kap)) { s.aygit.pil.get_or_insert(y); }
            }
        }
    }
}

// KS özelliği ses ucunda değil, bağlacının öbür tarafındaki süzgeçtedir.
fn suzgec(say: &IMMDeviceEnumerator, uc: &IMMDevice) -> Result<(String, IKsControl)> {
    unsafe {
        let t: IDeviceTopology = uc.Activate(CLSCTX_ALL, None)?;
        let p = t.GetConnector(0)?.GetDeviceIdConnectedTo()?;
        let ad = p.to_string().unwrap_or_default().to_ascii_uppercase();
        let d = say.GetDevice(PCWSTR(p.0));
        CoTaskMemFree(Some(p.0.cast()));
        if !["BTHENUM", "BTHHFENUM", "BTHA2DP", "BTHLE"].iter().any(|x| ad.contains(x)) { return Err(E_FAIL.into()) }
        Ok((ad, d?.Activate(CLSCTX_ALL, None)?))
    }
}

fn sesler(hedef: Option<&str>) -> Result<Vec<(String, IKsControl)>> {
    unsafe {
        let say: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let durum = DEVICE_STATE(DEVICE_STATE_ACTIVE.0 | DEVICE_STATE_UNPLUGGED.0 | DEVICE_STATE_NOTPRESENT.0);
        let uclar = say.EnumAudioEndpoints(eAll, durum)?;
        let mut sonuc = Vec::new();
        let mut gorulen = std::collections::HashSet::new();
        for i in 0..uclar.GetCount()? {
            let Ok(uc) = uclar.Item(i) else { continue };
            let Ok(v) = uc.OpenPropertyStore(STGM_READ).and_then(|p| p.GetValue(&PKEY_Device_ContainerId)) else { continue };
            let Ok(kap) = PropVariantToGUID(&v) else { continue };
            let k = format!("{kap:?}");
            if kap == GUID::zeroed() || hedef.is_some_and(|h| h != k) { continue }
            if let Ok((ad, ks)) = suzgec(&say, &uc) {
                if gorulen.insert(ad) { sonuc.push((k, ks)); }
            }
        }
        Ok(sonuc)
    }
}

/// Başarı, sürücünün isteği kabul ettiğini belirtir.
pub fn bagla(kimlik: &str, bagli: bool) -> Result<()> {
    let _o = Oturum::yeni()?;
    let id = if bagli { KSPROPERTY_ONESHOT_RECONNECT } else { KSPROPERTY_ONESHOT_DISCONNECT };
    let mut p = KSIDENTIFIER::default();
    p.Anonymous.Anonymous = KSIDENTIFIER_0_0 { Set: KSPROPSETID_BtAudio, Id: id.0 as u32, Flags: KSPROPERTY_TYPE_GET };
    let mut sonuc = Err(E_FAIL.into());
    for (_, ks) in sesler(Some(kimlik))? {
        let r = unsafe { ks.KsProperty(&p, size_of_val(&p) as u32, std::ptr::null_mut(), 0, &mut 0) };
        sonuc = sonuc.or(r);
    }
    sonuc
}

pub fn oku() -> Hal {
    // Sınıfta aygıt yoksa WinRT'yi hiç yükleme.
    let mut n = 0;
    let sinif = w!("{e0cbf06c-cd8b-4647-bb8a-263b43f0f974}");
    let bayrak = CM_GETIDLIST_FILTER_CLASS | CM_GETIDLIST_FILTER_PRESENT;
    if unsafe { CM_Get_Device_ID_List_SizeW(&mut n, sinif, bayrak) } == CR_SUCCESS && n <= 1 { return Hal::Yok }
    let Ok(_o) = Oturum::yeni() else { return Hal::Yok };
    let Ok(r) = radyolar() else { return Hal::Yok };
    if r.is_empty() { return Hal::Yok }
    if !r.iter().any(|x| x.State().ok() == Some(RadioState::On)) { return Hal::Kapali }
    let mut liste = Vec::new();
    klasik(&mut liste);
    let _le = dusuk_enerji(&mut liste);
    #[cfg(test)]
    if _le.is_err() { println!("LE sorgusu tamamlanamadı"); }
    if liste.is_empty() { return Hal::Acik(vec![]) }
    piller(&mut liste);
    let ses = sesler(None).unwrap_or_default();
    let mut tek = Vec::new();
    for mut s in liste {
        s.aygit.ses = ses.iter().any(|(k, _)| *k == s.aygit.kimlik);
        ekle(&mut tek, s);
    }
    tek.sort_by_key(|s| !s.aygit.bagli);
    Hal::Acik(tek.into_iter().map(|s| s.aygit).collect())
}

#[cfg(test)]
mod deneme {
    use super::*;

    #[test]
    fn siniflar() {
        assert_eq!(tur(4, 6, 0), Tur::Kulaklik);
        assert_eq!(tur(4, 5, 0), Tur::Hoparlor);
        assert_eq!(tur(5, 32, 0), Tur::Fare);
        assert_eq!(tur(0, 0, 0x3c1), Tur::Klavye);
        assert_eq!(tur(5, 2, 0), Tur::Kol);
        assert_eq!(tur(2, 3, 0), Tur::Telefon);
        assert_eq!(tur(0, 0, 0), Tur::Baska);
    }

    #[test]
    fn ortak_kimlik() {
        let satir = |k: &str, a: &str, pil: Option<u8>| Satir { adres: a.into(), kap: None,
            aygit: Aygit { kimlik: k.into(), ad: String::new(), tur: Tur::Baska, bagli: pil.is_some(), pil, ses: false } };
        let mut v = vec![satir("1", "a", None)];
        ekle(&mut v, satir("2", "A", Some(80)));
        ekle(&mut v, satir("3", "b", None));
        assert_eq!(v.len(), 2);
        assert_eq!(v[0].aygit.pil, Some(80));
        assert!(v[0].aygit.bagli);
        ekle(&mut v, satir("3", "c", Some(30)));
        assert_eq!(v.len(), 2);
        assert_eq!(v[1].aygit.pil, Some(30));
    }

    #[test]
    #[ignore]
    fn gercek_oku() {
        let t = std::time::Instant::now();
        match oku() {
            Hal::Yok => println!("Bluetooth yok, {:?}", t.elapsed()),
            Hal::Kapali => println!("Bluetooth kapalı, {:?}", t.elapsed()),
            Hal::Acik(v) => println!("Bluetooth {}, ses {}, pil {}, {:?}", v.len(),
                v.iter().filter(|x| x.ses).count(), v.iter().filter(|x| x.pil.is_some()).count(), t.elapsed()),
        }
    }
}
