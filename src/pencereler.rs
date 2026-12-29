// Hangi pencere hangi uygulamanın, adı ne, simgesi ne.
use std::collections::HashMap;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::Storage::EnhancedStorage::{PKEY_AppUserModel_ID, PKEY_AppUserModel_RelaunchCommand};
use windows::Win32::Storage::Packaging::Appx::GetApplicationUserModelId;
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoTaskMemFree};
use windows::Win32::System::Threading::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::Shell::PropertiesSystem::*;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{GUID, HSTRING, PCWSTR, PWSTR, Result, w};

#[derive(Clone)]
pub struct Pencere {
    pub h: isize,
    pub kimlik: String,
    pub yol: String,
    /// Pencerenin "beni bununla aç" dediği program. Steam gibi penceresini yardımcı programa açtıranlarda asıl uygulama budur.
    pub ana: String,
}
/// Pencerenin kimliği, programının yolu ve asıl uygulamasının yolu
pub type Kimlik = (String, String, String);

pub fn hw(h: isize) -> HWND { HWND(h as _) }

/// Görev çubuğunda görünmesi gereken pencere mi?
pub fn uygun(h: HWND) -> bool {
    unsafe {
        if !IsWindowVisible(h).as_bool() { return false; }
        let ex = WINDOW_EX_STYLE(GetWindowLongPtrW(h, GWL_EXSTYLE) as u32);
        if ex.contains(WS_EX_TOOLWINDOW) { return false; }
        // fare içinden geçen pencere (oyun üstü katmanı) seçilemez, görev çubuğu simgesi istese de sayılmaz
        if ex.contains(WS_EX_LAYERED | WS_EX_TRANSPARENT) { return false; }
        // öne geçmeyen, hep üstte duran minik düğme de pencere değildir (en küçük başlıklı pencere 136x39)
        if ex.contains(WS_EX_NOACTIVATE | WS_EX_TOPMOST) && !IsIconic(h).as_bool() {
            let mut r = RECT::default();
            if GetWindowRect(h, &mut r).is_ok() && r.right - r.left <= 160 && r.bottom - r.top <= 60 { return false; }
        }
        let app = ex.contains(WS_EX_APPWINDOW);
        if !app && (ex.contains(WS_EX_NOACTIVATE) || GetWindow(h, GW_OWNER).is_ok_and(|o| !o.is_invalid())) { return false; }
        let mut gizli = 0u32;
        let _ = DwmGetWindowAttribute(h, DWMWA_CLOAKED, &mut gizli as *mut _ as _, 4);
        if gizli != 0 { return false; }
        !matches!(sinif(h).as_str(), "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd" | "Windows.UI.Core.CoreWindow")
    }
}

pub fn sinif(h: HWND) -> String {
    let mut b = [0u16; 128];
    let n = unsafe { GetClassNameW(h, &mut b) };
    String::from_utf16_lossy(&b[..n.max(0) as usize])
}

pub fn baslik(h: isize) -> String {
    let mut b = [0u16; 200];
    let n = unsafe { InternalGetWindowText(hw(h), &mut b) };
    String::from_utf16_lossy(&b[..n.max(0) as usize])
}


/// Pencerenin programının tam yolu
pub fn program(h: HWND) -> Option<String> { Some(kimlik_bul(h).1).filter(|y| !y.is_empty()) }
/// Yeniden açma komutu yalnız bir program yoluysa o yol. Ek sözcüğü olan başka bir şeyi açar (oyun, site, sayfa), sayılmaz.
fn komut_yolu(komut: &str, var: impl Fn(&str) -> bool) -> Option<String> {
    let y = komut.trim();
    let y = y.strip_prefix('"').and_then(|y| y.strip_suffix('"')).unwrap_or(y);
    (y.to_lowercase().ends_with(".exe") && y.contains(":\\") && !y.contains('"') && var(y)).then(|| y.to_string())
}
#[test]
fn asil_uygulama() {
    let s = "C:\\Program Files (x86)\\Steam\\steam.exe";
    let var = |y: &str| y == s;
    assert_eq!((komut_yolu(s, var).as_deref(), komut_yolu(&format!("\"{s}\""), var).as_deref()), (Some(s), Some(s)));
    // oyunun kendi penceresi Steam sayılmaz
    for k in ["", "steam.exe", &format!("\"{s}\" steam://rungameid/1"), &format!("{s} -applaunch 1"), &format!("\"{s}\" \"C:\\a.exe\""), "C:\\yok.exe"] { assert_eq!(komut_yolu(k, var), None, "{k}"); }
}
/// Çalışan programın yolu, paketli uygulamaysa kimliği ve ne zaman başladığı
pub fn surec(pid: u32) -> (String, String, u64) {
    let (mut yol, mut paket, mut dogum) = (String::new(), String::new(), 0);
    unsafe {
        if let Ok(p) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) {
            let mut b = [0u16; 1024];
            let mut n = b.len() as u32;
            if QueryFullProcessImageNameW(p, PROCESS_NAME_WIN32, PWSTR(b.as_mut_ptr()), &mut n).is_ok() {
                yol = String::from_utf16_lossy(&b[..n as usize]);
            }
            n = b.len() as u32;
            if GetApplicationUserModelId(p, &mut n, Some(PWSTR(b.as_mut_ptr()))) == ERROR_SUCCESS && n > 1 {
                paket = String::from_utf16_lossy(&b[..n as usize - 1]);
            }
            let mut z = [FILETIME::default(); 4];
            let [a, k, c, u] = &mut z;
            if GetProcessTimes(p, a, k, c, u).is_ok() { dogum = (a.dwHighDateTime as u64) << 32 | a.dwLowDateTime as u64; }
            let _ = CloseHandle(p);
        }
    }
    (yol, paket, dogum)
}
fn kimlik_bul(h: HWND) -> Kimlik {
    unsafe {
        let mut pid = 0;
        GetWindowThreadProcessId(h, Some(&mut pid));
        let (yol, paket, _) = surec(pid);
        let depo = SHGetPropertyStoreForWindow::<IPropertyStore>(h);
        let oku = |k: &PROPERTYKEY| depo.as_ref().ok().and_then(|s| s.GetValue(k).ok()).map(|v| v.to_string()).unwrap_or_default();
        let ozel = oku(&PKEY_AppUserModel_ID);
        let ana = komut_yolu(&oku(&PKEY_AppUserModel_RelaunchCommand), |y| std::path::Path::new(y).is_file()).filter(|a| !a.eq_ignore_ascii_case(&yol)).unwrap_or_default();
        let k = if !ozel.is_empty() { ozel }
            else if sinif(h) == "CabinetWClass" { "Microsoft.Windows.Explorer".into() }
            else if !paket.is_empty() { paket }
            else { yol.clone() };
        (k, yol, ana)
    }
}

/// Açık pencereler. Kimlikler saklanır, aynı pencere için iki kez sorulmaz.
pub fn listele(bellek: &mut HashMap<isize, Kimlik>) -> Vec<Pencere> {
    unsafe extern "system" fn topla(h: HWND, l: LPARAM) -> windows::core::BOOL {
        unsafe { (*(l.0 as *mut Vec<isize>)).push(h.0 as isize) };
        true.into()
    }
    let mut hepsi: Vec<isize> = vec![];
    unsafe { let _ = EnumWindows(Some(topla), LPARAM(&mut hepsi as *mut _ as isize)); }
    let mut l: Vec<Pencere> = vec![];
    for h in hepsi.into_iter().filter(|h| uygun(hw(*h))) {
        let (k, y, ana) = bellek.entry(h).or_insert_with(|| kimlik_bul(hw(h))).clone();
        if !k.is_empty() { l.push(Pencere { h, kimlik: k, yol: y, ana }); }
    }
    bellek.retain(|h, _| l.iter().any(|p| p.h == *h));
    l
}

fn kabuk(kimlik: &str) -> Result<IShellItem2> {
    let y = if kimlik.contains(":\\") && !kimlik.starts_with('{') && !kimlik.starts_with("shell:") { kimlik.to_string() } else { format!("shell:AppsFolder\\{kimlik}") };
    unsafe { SHCreateItemFromParsingName(&HSTRING::from(y), None) }
}

pub fn ad(kimlik: &str) -> Option<String> {
    unsafe {
        let p = kabuk(kimlik).ok()?.GetDisplayName(SIGDN_NORMALDISPLAY).ok()?;
        let s = p.to_string().ok();
        CoTaskMemFree(Some(p.0 as _));
        s.map(|s| s.strip_suffix(".exe").map(str::to_string).unwrap_or(s))
    }
}

/// Discord gibi kendini güncelleyen uygulamalar her sürümü "app-1.2.3" adlı ayrı klasörden açar, kısayolları ise üst klasörü
/// gösterir. Öyle bir yolsa sürümsüz kurulum klasörünü verir (küçük harfli yol beklenir).
pub fn kurulum(yol: &str) -> Option<&str> {
    let (klasor, _) = yol.rsplit_once('\\')?;
    let (kok, son) = klasor.rsplit_once('\\')?;
    son.strip_prefix("app-")?.starts_with(|c: char| c.is_ascii_digit()).then_some(kok)
}
/// Sabitli kısayolun hedefi, açık pencerenin programıyla aynı kurulumun parçası mı?
pub fn ayni_kurulum(hedef: &str, pencere: &str) -> bool {
    kurulum(pencere).is_some_and(|k| kurulum(hedef).or_else(|| hedef.rsplit_once('\\').map(|x| x.0)) == Some(k))
}
#[test]
fn surumlu_klasor_ayni_uygulamadir() {
    let p = "c:\\u\\local\\discord\\app-1.0.9275\\discord.exe";
    for h in ["c:\\u\\local\\discord\\update.exe", "c:\\u\\local\\discord\\discord.exe", "c:\\u\\local\\discord\\app-1.0.9001\\discord.exe"] { assert!(ayni_kurulum(h, p)); }
    assert!(!ayni_kurulum("c:\\u\\local\\baska\\update.exe", p));
    assert!(!ayni_kurulum("c:\\u\\local\\discord\\update.exe", "c:\\u\\local\\discord\\discord.exe"));
    assert!(!ayni_kurulum("c:\\x\\a.exe", "c:\\x\\app-data\\b.exe"));
}

const LINK_HEDEF: PROPERTYKEY = PROPERTYKEY { fmtid: GUID::from_u128(0xb9b4b3fc_2b51_4a42_b5d8_324146afcf25), pid: 2 };

fn tarayici() -> Option<String> {
    let mut b = [0u16; 32768];
    let mut n = b.len() as u32;
    unsafe { AssocQueryStringW(ASSOCF_IS_PROTOCOL, ASSOCSTR_EXECUTABLE, w!("https"), w!("open"), Some(PWSTR(b.as_mut_ptr())), &mut n).ok().ok()?; }
    String::from_utf16(&b[..b.iter().position(|x| *x == 0)?]).ok()
}

fn program_yolu(y: &str) -> bool {
    let p = std::path::Path::new(y);
    matches!(p.components().next(), Some(std::path::Component::Prefix(k)) if matches!(k.kind(), std::path::Prefix::Disk(_)))
        && p.is_absolute() && p.extension().is_some_and(|x| x.eq_ignore_ascii_case("exe")) && p.is_file()
}

const GEZGIN: &str = "Microsoft.Windows.Explorer";
const AYARLAR: &str = "windows.immersivecontrolpanel_cw5n1h2txyewy!microsoft.windows.immersivecontrolpanel";

fn ilk_liste(sabit: impl Iterator<Item = String>, yedek: impl FnOnce() -> Vec<String>) -> Vec<String> {
    let mut l: Vec<String> = vec![];
    for k in sabit {
        if !l.iter().any(|x| x.eq_ignore_ascii_case(&k)) { l.push(k); }
    }
    if l.is_empty() { yedek() } else { l }
}

/// Kısayolları çözmek için açmayız. Yalnız kabuk özelliklerini okuruz.
pub fn ilk_sabitler() -> Vec<String> {
    let dizin = std::env::var_os("APPDATA").map(|p| std::path::PathBuf::from(p)
        .join(r"Microsoft\Internet Explorer\Quick Launch\User Pinned\TaskBar"));
    let mut yollar: Vec<_> = dizin.and_then(|p| std::fs::read_dir(p).ok()).into_iter().flatten().flatten()
        .filter_map(|d| {
            let y = d.path();
            (d.file_type().ok()?.is_file() && y.extension()?.eq_ignore_ascii_case("lnk")).then_some(y)
        }).collect();
    yollar.sort();
    let yuklu = |k: &str| ad(k).is_some() && hedef_yol(k).is_none_or(|h| !std::path::Path::new(&h).is_absolute() || program_yolu(&h));
    let gezgin = windows_programi("explorer.exe", false);
    let sabit = yollar.iter().filter_map(|p| {
        let yol = p.to_str()?;
        let hedef = ozellik(yol, &LINK_HEDEF);
        if let Some(h) = &hedef && std::path::Path::new(h).is_absolute() {
            if !program_yolu(h) { return None; }
            if gezgin.as_ref().is_some_and(|g| g.eq_ignore_ascii_case(h)) { return Some(GEZGIN.into()); }
        }
        if let Some(k) = ozellik(yol, &PKEY_AppUserModel_ID)
            && !k.contains(':') && yuklu(&k) { return Some(k); }
        // Kimlik yoksa bağımsız değişkenleri kaybetmemek için kısayolu sakla.
        hedef.filter(|h| program_yolu(h)).map(|_| yol.to_string())
    });
    ilk_liste(sabit, || {
        let mut l = vec![];
        if yuklu(GEZGIN) { l.push(GEZGIN.into()); }
        if let Some(y) = tarayici().filter(|y| program_yolu(y)) { l.push(y); }
        if yuklu(AYARLAR) { l.push(AYARLAR.into()); }
        l
    })
}

#[test]
fn ilk_sabit_secimi() {
    assert_eq!(ilk_liste(["A", "a", "B"].into_iter().map(String::from), || panic!()), ["A", "B"]);
    assert_eq!(ilk_liste(std::iter::empty(), || vec!["Gezgin".into()]), ["Gezgin"]);
    for y in [r"\\sunucu\a.exe", "a.exe", "https://adres", r"C:\belge.txt"] { assert!(!program_yolu(y)); }
}

/// Kısayolun gösterdiği program dosyası (küçük harfle).
pub fn hedef_yol(kimlik: &str) -> Option<String> {
    ozellik(kimlik, &LINK_HEDEF).map(|s| s.to_lowercase())
}

pub fn bagimsizlar(kimlik: &str) -> Option<String> { ozellik(kimlik, &windows::Win32::Storage::EnhancedStorage::PKEY_Link_Arguments) }

fn ozellik(kimlik: &str, anahtar: &PROPERTYKEY) -> Option<String> {
    unsafe {
        let p = kabuk(kimlik).ok()?.GetString(anahtar).ok()?;
        let s = p.to_string().ok();
        CoTaskMemFree(Some(p.0 as _));
        s.filter(|s| !s.is_empty())
    }
}

#[derive(Clone)]
pub struct Resim { pub veri: Vec<u8>, pub en: u32, pub boy: u32 }
impl Resim {
    /// Dolu bir daire mi? Kenarının hemen içi her yönde dolu, hemen dışı boştur.
    pub fn yuvarlak(&self) -> bool {
        let (en, boy) = (self.en as i32, self.boy as i32);
        let dolu = |x: i32, y: i32| x >= 0 && y >= 0 && x < en && y < boy && self.veri[((y * en + x) * 4 + 3) as usize] > 128;
        let (mut a, mut b) = ((en, boy), (0, 0));
        for y in 0..boy { for x in 0..en { if dolu(x, y) { a = (a.0.min(x), a.1.min(y)); b = (b.0.max(x + 1), b.1.max(y + 1)); } } }
        let (w, h) = (b.0 - a.0, b.1 - a.1);
        if w < en * 3 / 4 || (w - h).abs() * 20 > w { return false; }
        let (cx, cy, r) = ((a.0 + b.0) as f32 / 2.0, (a.1 + b.1) as f32 / 2.0, (w + h) as f32 / 4.0);
        (0..48).all(|i| { let (s, c) = (i as f32 * std::f32::consts::TAU / 48.0).sin_cos(); let n = |k: f32| dolu((cx + c * r * k).floor() as i32, (cy + s * r * k).floor() as i32); n(0.9) && !n(1.1) })
    }
    /// Simgenin baskın rengi. Canlı renkler ağır basar; renksiz simgede gridir.
    pub fn ton(&self) -> u32 {
        let (mut t, mut ag) = ([0.0f32; 3], 0.0f32);
        for p in self.veri.chunks_exact(4).filter(|p| p[3] >= 128) {
            let c = [p[2], p[1], p[0]].map(|v| (v as f32 * 255.0 / p[3] as f32).min(255.0));
            let (b, k) = (c[0].max(c[1]).max(c[2]), c[0].min(c[1]).min(c[2]));
            let g = ((b - k) / 255.0).powi(2) + 0.002;
            for i in 0..3 { t[i] += c[i] * g; }
            ag += g;
        }
        if ag <= 0.0 { return 0x808080; }
        t.iter().fold(0, |s, v| s << 8 | (v / ag).round() as u32)
    }
    /// Boş zemine yalnız beyazla (Some(true)) ya da yalnız siyahla (Some(false)) çizilmiş simge mi?
    /// Böyleleri aynı renkteki temada kaybolur.
    pub fn tek_renk(&self) -> Option<bool> {
        let (mut dolu, mut ak, mut kara) = (0usize, 0usize, 0usize);
        for p in self.veri.chunks_exact(4).filter(|p| p[3] >= 48) {
            let k = |v: u8| (v as u32 * 255 / p[3] as u32).min(255);
            let (a, b, c) = (k(p[0]), k(p[1]), k(p[2]));
            dolu += 1;
            if a.min(b).min(c) >= 205 { ak += 1 } else if a.max(b).max(c) <= 62 { kara += 1 }
        }
        let hepsi = self.veri.len() / 4;
        // dolu bir kare simge değil karttır, ona dokunulmaz
        if dolu == 0 || dolu * 100 > hepsi * 82 { return None; }
        if ak * 100 >= dolu * 96 { Some(true) } else if kara * 100 >= dolu * 96 { Some(false) } else { None }
    }
    pub fn boya(&self, h: u32) -> Vec<u8> {
        self.veri.chunks_exact(4).flat_map(|p| { let a = p[3] as u32; [(h & 255) * a / 255, (h >> 8 & 255) * a / 255, (h >> 16 & 255) * a / 255, a].map(|v| v as u8) }).collect()
    }
}
#[test]
fn tek_renkli_simge() {
    let yap = |r: [u8; 4], n: usize| Resim { veri: (0..100).flat_map(|i| if i < n { r } else { [0; 4] }).collect(), en: 10, boy: 10 };
    assert_eq!(yap([255, 255, 255, 255], 40).tek_renk(), Some(true));
    assert_eq!(yap([64, 64, 64, 64], 40).tek_renk(), Some(true));
    assert_eq!(yap([10, 10, 10, 255], 40).tek_renk(), Some(false));
    assert_eq!(yap([255, 255, 255, 255], 100).tek_renk(), None);
    assert_eq!(yap([20, 90, 240, 255], 40).tek_renk(), None);
    assert_eq!(yap([255, 255, 255, 128], 1).boya(0x204060)[..4], [48, 32, 16, 128]);
}

/// Uygulamanın kendi simgesi, etrafındaki boşluk kırpılmış.
pub fn simge(kimlik: &str) -> Result<Resim> {
    use windows::core::Interface;
    unsafe {
        let f: IShellItemImageFactory = kabuk(kimlik)?.cast()?;
        let bmp = f.GetImage(SIZE { cx: 256, cy: 256 }, SIIGBF_ICONONLY | SIIGBF_BIGGERSIZEOK)?;
        let mut b = BITMAP::default();
        GetObjectW(bmp.into(), size_of::<BITMAP>() as i32, Some(&mut b as *mut _ as _));
        let (en, boy) = (b.bmWidth, b.bmHeight.abs());
        let mut bi = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: en, biHeight: -boy, biPlanes: 1, biBitCount: 32, ..Default::default() }, ..Default::default() };
        let mut v = vec![0u8; (en * boy * 4) as usize];
        let dc = GetDC(None);
        GetDIBits(dc, bmp, 0, boy as u32, Some(v.as_mut_ptr() as _), &mut bi, DIB_RGB_COLORS);
        ReleaseDC(None, dc);
        let _ = DeleteObject(bmp.into());
        Ok(kirp(v, en as usize, boy as usize))
    }
}

fn kirp(mut v: Vec<u8>, en: usize, boy: usize) -> Resim {
    let (mut l, mut t, mut r, mut b) = (en, boy, 0, 0);
    for y in 0..boy { for x in 0..en {
        let i = (y * en + x) * 4;
        let a = v[i + 3];
        // bazı simgeler düz alfa ile gelir, çizim önceden çarpılmış ister
        for k in 0..3 { if v[i + k] > a { v[i + k] = (v[i + k] as u32 * a as u32 / 255) as u8; } }
        if a > 12 { l = l.min(x); r = r.max(x + 1); t = t.min(y); b = b.max(y + 1); }
    } }
    // büyük simgesi olmayan uygulamada Windows küçük simgeyi boş bir çerçevenin ortasına koyar: çerçeve atılır
    if r > l && r - l > en * 9 / 10 {
        let (mut il, mut it, mut ir, mut ib) = (en, boy, 0, 0);
        for y in 5..boy.saturating_sub(5) { for x in 5..en.saturating_sub(5) {
            if v[(y * en + x) * 4 + 3] > 12 { il = il.min(x); ir = ir.max(x + 1); it = it.min(y); ib = ib.max(y + 1); }
        } }
        if ir > il && (ir - il).max(ib - it) < en * 45 / 100 { (l, t, r, b) = (il, it, ir, ib); }
    }
    if l >= r { return Resim { veri: v, en: en as u32, boy: boy as u32 }; }
    // kare kalsın ki simge ezilmesin
    let k = (r - l).max(b - t).min(en.min(boy));
    let l = ((l + r) / 2).saturating_sub(k / 2).min(en - k);
    let t = ((t + b) / 2).saturating_sub(k / 2).min(boy - k);
    let mut s = Vec::with_capacity(k * k * 4);
    for y in t..t + k { s.extend_from_slice(&v[(y * en + l) * 4..(y * en + l + k) * 4]); }
    kucuk_tut(s, k)
}

/// Büyük simgeyi yarıya indirir: bellek dörtte bire düşer, ekranda fark olmaz.
fn kucuk_tut(v: Vec<u8>, k: usize) -> Resim {
    if k < 190 { return Resim { veri: v, en: k as u32, boy: k as u32 }; }
    let y = k / 2;
    let mut s = Vec::with_capacity(y * y * 4);
    for j in 0..y { for i in 0..y { for r in 0..4 {
        let g = |a: usize, b: usize| v[((2 * j + b) * k + 2 * i + a) * 4 + r] as u32;
        s.push(((g(0, 0) + g(1, 0) + g(0, 1) + g(1, 1) + 2) / 4) as u8);
    } } }
    Resim { veri: s, en: y as u32, boy: y as u32 }
}

/// Bilgisayardaki bütün uygulamalar: (ad, kimlik)
pub fn uygulamalar() -> Vec<(String, String)> {
    let mut l = vec![];
    unsafe {
        let Ok(k) = SHGetKnownFolderItem::<IShellItem>(&FOLDERID_AppsFolder, KF_FLAG_DEFAULT, None) else { return l };
        let Ok(e) = k.BindToHandler::<_, IEnumShellItems>(None, &BHID_EnumItems) else { return l };
        loop {
            let mut o = [None];
            if e.Next(&mut o, None).is_err() { break; }
            let Some(o) = o[0].take() else { break };
            let al = |t| o.GetDisplayName(t).ok().and_then(|p| { let s = p.to_string().ok(); CoTaskMemFree(Some(p.0 as _)); s });
            if let (Some(a), Some(k)) = (al(SIGDN_NORMALDISPLAY), al(SIGDN_PARENTRELATIVEPARSING)) && !belge(&k) { l.push((a, k)); }
        }
    }
    l.sort_by_key(|x| sade(&x.0));
    l.dedup_by(|a, b| a.1 == b.1);
    l
}

/// Kurulumların listeye eklediği yardım belgeleri ve site kısayolları uygulama sayılmaz.
fn belge(k: &str) -> bool {
    let k = k.to_lowercase();
    k.starts_with("http") || [".html", ".htm", ".pdf", ".txt", ".chm", ".url", ".rtf", ".md"].iter().any(|u| k.ends_with(u))
}

/// Aramada büyük küçük harf ve Türkçe harf farkı olmasın.
pub fn sade(s: &str) -> String {
    s.chars().flat_map(|c| match c { 'İ' | 'I' | 'ı' => 'i', 'Ş' | 'ş' => 's', 'Ğ' | 'ğ' => 'g', 'Ü' | 'ü' => 'u', 'Ö' | 'ö' => 'o', 'Ç' | 'ç' => 'c', c => c }.to_lowercase()).collect()
}

#[derive(Clone)]
pub struct Son { pub ad: String, pub yol: String, pub ne_zaman: std::time::SystemTime }
/// Windows'un tuttuğu son kullanılan dosyalar. Silinmiş olanlar atlanır.
pub fn sonlar(adet: usize) -> Vec<Son> {
    let Some(k) = std::env::var_os("APPDATA") else { return vec![] };
    let k = std::path::Path::new(&k).join("Microsoft\\Windows\\Recent");
    let mut l: Vec<Son> = std::fs::read_dir(k).into_iter().flatten().flatten().filter_map(|d| {
        let y = d.path();
        if !y.extension()?.eq_ignore_ascii_case("lnk") { return None; }
        Some(Son { ad: y.file_stem()?.to_string_lossy().into(), yol: y.to_string_lossy().into(), ne_zaman: d.metadata().ok()?.modified().ok()? })
    }).collect();
    l.sort_by(|a, b| b.ne_zaman.cmp(&a.ne_zaman));
    l.into_iter().filter(|s| hedef_yol(&s.yol).is_some_and(|h| std::path::Path::new(&h).exists())).take(adet).collect()
}

/// Programı ya da adresi açar. Windows'un izin penceresi cevaplanana kadar beklediği için ayrı yolda yürür, çubuk takılmaz.
fn kabukla(yonetici: bool, ne: String, ek: Option<String>) {
    std::thread::spawn(move || unsafe {
        let Ok(_com) = crate::com::Com::basla(COINIT_APARTMENTTHREADED) else { return };
        // açılan pencere öne gelebilsin
        let _ = AllowSetForegroundWindow(u32::MAX);
        let (ne, ek) = (HSTRING::from(ne), ek.map(HSTRING::from));
        let mut b = SHELLEXECUTEINFOW { cbSize: size_of::<SHELLEXECUTEINFOW>() as u32, fMask: SEE_MASK_NOASYNC, lpVerb: if yonetici { w!("runas") } else { w!("open") }, lpFile: PCWSTR(ne.as_ptr()), lpParameters: ek.as_ref().map_or(PCWSTR::null(), |e| PCWSTR(e.as_ptr())), nShow: SW_SHOWNORMAL.0, ..Default::default() };
        let _ = ShellExecuteExW(&mut b);
    });
}
fn kabuk_adi(kimlik: &str) -> String { if kimlik.contains(":\\") { kimlik.to_string() } else { format!("shell:AppsFolder\\{kimlik}") } }
pub fn baslat(kimlik: &str) { kabukla(false, kabuk_adi(kimlik), None); }
/// Çağıranın yolunda açar, açılıp açılamadığını söyler. Açılamazsa kimseye hata penceresi göstermez.
pub fn baslat_bekle(kimlik: &str) -> bool {
    let ne = HSTRING::from(kabuk_adi(kimlik));
    let mut b = SHELLEXECUTEINFOW { cbSize: size_of::<SHELLEXECUTEINFOW>() as u32, fMask: SEE_MASK_NOASYNC | SEE_MASK_FLAG_NO_UI, lpVerb: w!("open"), lpFile: PCWSTR(ne.as_ptr()), nShow: SW_SHOWNORMAL.0, ..Default::default() };
    unsafe { let _ = AllowSetForegroundWindow(u32::MAX); ShellExecuteExW(&mut b).is_ok() }
}

/// Yönetici olarak açılabilir mi? Mağaza uygulamalarının çoğu açılamaz, Windows da onlarda bu seçeneği göstermez.
pub fn yonetici_olur(kimlik: &str) -> bool {
    const EV: PROPERTYKEY = PROPERTYKEY { fmtid: GUID::from_u128(0x9f4c2855_9f79_4b39_a8d0_e1d42de1d5f3), pid: 14 };
    if let Some(y) = hedef_yol(kimlik) { return [".exe", ".msc", ".bat", ".cmd"].iter().any(|u| y.ends_with(u)); }
    // 2: paketlenmiş masaüstü programı
    kabuk(kimlik).ok().and_then(|k| unsafe { k.GetUInt32(&EV) }.ok()) == Some(2)
}
pub fn yonetici_baslat(kimlik: &str) { kabukla(true, kabuk_adi(kimlik), None); }
/// Programın ya da belgenin durduğu klasörü, o seçili olarak açar.
pub fn konumu_ac(yol: &str) {
    if let Some(exe) = windows_programi("explorer.exe", false) {
        kabukla(false, exe, Some(format!("/select,\"{yol}\"")));
    }
}

// Çalışma klasöründeki aynı adlı dosyayı çalıştırma.
pub fn windows_programi(ad: &str, sistem: bool) -> Option<String> {
    use windows::Win32::System::SystemInformation::{GetSystemDirectoryW, GetWindowsDirectoryW};
    let mut b = [0u16; 32768];
    let n = unsafe { if sistem { GetSystemDirectoryW(Some(&mut b)) } else { GetWindowsDirectoryW(Some(&mut b)) } } as usize;
    if n == 0 || n >= b.len() { return None; }
    Some(format!("{}\\{ad}", String::from_utf16(&b[..n]).ok()?))
}
/// Klasörü açılabilecek dosya
pub fn konum(kimlik: &str) -> Option<String> { hedef_yol(kimlik).filter(|y| std::path::Path::new(y).exists()) }

/// Ayar sayfası ya da internet adresi
pub fn adres(y: &str) { kabukla(false, y.into(), None); }

pub fn one_getir(h: isize) {
    use std::sync::atomic::{AtomicU32, Ordering::SeqCst};
    // Windows öne almayı ancak son tuşu ya da tıklamayı alan programa bırakır; kısayoldan gelince boş bir tuş yollanır
    fn al(h: isize) { unsafe { if !SetForegroundWindow(GetLastActivePopup(hw(h))).as_bool() { tus(&[VIRTUAL_KEY(0xE8)]); let _ = SetForegroundWindow(GetLastActivePopup(hw(h))); } } }
    static SON: AtomicU32 = AtomicU32::new(0);
    let no = SON.fetch_add(1, SeqCst) + 1;
    if !unsafe { IsIconic(hw(h)) }.as_bool() { return al(h); }
    // Küçültülmüş pencere açılmasını bitirmeden öne alınırsa Windows başka bir pencereyi seçebiliyor.
    unsafe { let _ = ShowWindowAsync(hw(h), SW_RESTORE); }
    std::thread::spawn(move || {
        let bekle = |ms| std::thread::sleep(std::time::Duration::from_millis(ms));
        let gecerli = || SON.load(SeqCst) == no;
        for _ in 0..80 { if !gecerli() || !unsafe { IsIconic(hw(h)) }.as_bool() { break; } bekle(5); }
        if gecerli() { al(h); }
        bekle(60);
        if gecerli() && unsafe { !IsIconic(hw(h)).as_bool() && GetAncestor(GetForegroundWindow(), GA_ROOTOWNER) != GetAncestor(hw(h), GA_ROOTOWNER) } { al(h); }
    });
}
pub fn kucult(h: isize) { unsafe { let _ = ShowWindowAsync(hw(h), SW_MINIMIZE); } }
pub fn kapat(h: isize) { unsafe { let _ = PostMessageW(Some(hw(h)), WM_SYSCOMMAND, WPARAM(SC_CLOSE as usize), LPARAM(0)); } }

/// Pencerenin asıl programı. Mağaza uygulamalarında pencere ortak bir çerçevenindir, programı içindeki pencere verir.
pub fn sahibi(h: isize) -> u32 {
    unsafe extern "system" fn bak(h: HWND, l: LPARAM) -> windows::core::BOOL {
        let s = unsafe { &mut *(l.0 as *mut (u32, u32)) };
        let mut p = 0;
        unsafe { GetWindowThreadProcessId(h, Some(&mut p)); }
        if p != s.0 && sinif(h) == "Windows.UI.Core.CoreWindow" { s.1 = p; }
        (s.1 == 0).into()
    }
    let mut p = 0;
    unsafe { GetWindowThreadProcessId(hw(h), Some(&mut p)); }
    if sinif(hw(h)) != "ApplicationFrameWindow" { return p; }
    let mut s = (p, 0u32);
    unsafe { let _ = EnumChildWindows(Some(hw(h)), Some(bak), LPARAM(&mut s as *mut _ as isize)); }
    // içi bulunamadıysa çerçeveye dokunulmaz, bütün mağaza uygulamaları onda durur
    s.1
}
fn sonlandirilabilir(pid: u32, ben: u32, kabuk: u32) -> bool {
    pid > 4 && pid != ben && kabuk != 0 && pid != kabuk
}

#[test]
fn kabuk_ve_kendi_sureci_korunur() {
    for pid in [0, 4, 100, 200] { assert!(!sonlandirilabilir(pid, 100, 200)); }
    assert!(!sonlandirilabilir(300, 100, 0));
    assert!(sonlandirilabilir(300, 100, 200));
}

/// Uygulamayı kaydetmesini beklemeden bitirir. İzin yoksa false döner.
pub fn sonlandir(l: &[isize]) -> bool {
    let mut p: Vec<u32> = l.iter().map(|h| sahibi(*h)).collect();
    p.sort();
    p.dedup();
    let ben = std::process::id();
    let mut kabuk = 0;
    unsafe { GetWindowThreadProcessId(GetShellWindow(), Some(&mut kabuk)); }
    p.into_iter().map(|p| sonlandirilabilir(p, ben, kabuk) && unsafe {
        OpenProcess(PROCESS_TERMINATE, false, p).is_ok_and(|h| { let r = TerminateProcess(h, 1).is_ok(); let _ = CloseHandle(h); r })
    }).fold(true, |a, b| a && b)
}

pub fn tus(t: &[VIRTUAL_KEY]) {
    let g = |k: VIRTUAL_KEY, f| INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: k, dwFlags: f, ..Default::default() } } };
    let mut l: Vec<INPUT> = t.iter().map(|k| g(*k, KEYBD_EVENT_FLAGS(0))).collect();
    l.extend(t.iter().rev().map(|k| g(*k, KEYEVENTF_KEYUP)));
    unsafe { SendInput(&l, size_of::<INPUT>() as i32); }
}

/// Şu an görünen, `sahip`lerden birine ait menü ve küçük açılır pencereler; sahip verilmezse hepsi. Her programın menüsü Windows'un menüsü değildir,
/// Steam ve Chromium kendi penceresini açar; başlığı olmayan küçük pencere menü sayılır.
pub fn acilirlar(sahip: Option<&[u32]>) -> Vec<isize> {
    unsafe extern "system" fn topla(h: HWND, l: LPARAM) -> windows::core::BOOL {
        unsafe { (*(l.0 as *mut Vec<isize>)).push(h.0 as isize) };
        true.into()
    }
    let mut hepsi: Vec<isize> = vec![];
    unsafe { let _ = EnumWindows(Some(topla), LPARAM(&mut hepsi as *mut _ as isize)); }
    hepsi.retain(|h| {
        if sahip.is_some_and(|s| !s.contains(&sahibi(*h))) { return false; }
        let (h, mut r, mut ad, mut ortulu) = (hw(*h), RECT::default(), [0u16; 32], 0u32);
        unsafe {
            if !IsWindowVisible(h).as_bool() || GetWindowRect(h, &mut r).is_err() { return false; }
            let n = GetClassNameW(h, &mut ad) as usize;
            let _ = DwmGetWindowAttribute(h, DWMWA_CLOAKED, &mut ortulu as *mut _ as _, 4);
            ortulu == 0 && menu_gibi(&String::from_utf16_lossy(&ad[..n]), GetWindowLongW(h, GWL_STYLE) as u32, r.right - r.left, r.bottom - r.top)
        }
    });
    hepsi
}
fn menu_gibi(sinif: &str, stil: u32, en: i32, boy: i32) -> bool {
    sinif == "#32768" || (sinif != "tooltips_class32" && stil & WS_POPUP.0 != 0 && stil & WS_CAPTION.0 != WS_CAPTION.0 && (24..900).contains(&en) && (24..1300).contains(&boy))
}
#[test]
fn menu_penceresi() {
    let (acilir, basli) = (WS_POPUP.0, WS_POPUP.0 | WS_CAPTION.0);
    assert!(menu_gibi("#32768", acilir, 0, 0) && menu_gibi("Chrome_WidgetWin_2", acilir, 260, 180) && menu_gibi("SDL_app", acilir, 210, 420));
    assert!(!menu_gibi("tooltips_class32", acilir, 200, 40) && !menu_gibi("Chrome_WidgetWin_1", basli, 800, 600) && !menu_gibi("Oyun", acilir, 1920, 1080) && !menu_gibi("Gizli", acilir, 1, 1));
}

/// Kendi penceremizi öne alır. Windows son tuşa basılan programa izin verir, gerekirse boş bir tuş yollanır.
pub fn odakla(h: HWND) -> bool { unsafe { if !SetForegroundWindow(h).as_bool() || GetForegroundWindow() != h { tus(&[VIRTUAL_KEY(0xE8)]); let _ = SetForegroundWindow(h); } GetForegroundWindow() == h } }
/// Pencereler ekranın altındaki şeride boydan boya dayanıyor mu (büyütülmüş tek pencere veya yan yana dizilmişler)?
/// `aralik` verilirse yalnız o genişliğin üstüne gelen tek bir pencere bile yeter.
pub fn alta_dayali(ana: RECT, alt: i32, aralik: Option<(i32, i32)>) -> bool {
    unsafe extern "system" fn topla(h: HWND, l: LPARAM) -> windows::core::BOOL {
        unsafe { (*(l.0 as *mut Vec<isize>)).push(h.0 as isize) };
        true.into()
    }
    if crate::olay::DENEME.load(std::sync::atomic::Ordering::Relaxed) && unsafe { FindWindowW(None, w!("serit-yok")) }.is_ok() { return false; }
    let mut hepsi: Vec<isize> = vec![];
    unsafe { let _ = EnumWindows(Some(topla), LPARAM(&mut hepsi as *mut _ as isize)); }
    let mut l: Vec<(i32, i32)> = hepsi.into_iter().map(hw).filter(|h| uygun(*h) && !unsafe { IsIconic(*h) }.as_bool()).filter_map(|h| {
        let mut r = RECT::default();
        unsafe { DwmGetWindowAttribute(h, DWMWA_EXTENDED_FRAME_BOUNDS, &mut r as *mut _ as _, size_of::<RECT>() as u32).ok()?; }
        let (a, b) = (r.left.max(ana.left), r.right.min(ana.right));
        ((r.bottom - alt).abs() <= 3 && r.top < alt && b > a).then_some((a, b))
    }).collect();
    if let Some((x, y)) = aralik { return l.iter().any(|(a, b)| *a < y && *b > x); }
    l.sort();
    let (mut dolu, mut son) = (0, ana.left);
    for (a, b) in l { if b > son { dolu += b - a.max(son); son = b; } }
    dolu * 10 >= (ana.right - ana.left) * 9
}

/// Bu ekranda çalışılan pencere ekranı tamamen kaplıyor mu (oyun, tam ekran video)?
/// Odak başka ekrandaysa bu ekranın en üstündeki pencereye bakılır: yanda çalışılırken film örtülmez.
pub fn tam_ekran(ana: RECT, mon: windows::Win32::Graphics::Gdi::HMONITOR) -> bool {
    unsafe extern "system" fn ilk(h: HWND, l: LPARAM) -> windows::core::BOOL {
        let s = unsafe { &mut *(l.0 as *mut (windows::Win32::Graphics::Gdi::HMONITOR, HWND)) };
        if !uygun(h) || unsafe { IsIconic(h) }.as_bool() || crate::ekran::penceresinin(h) != s.0 { return true.into(); }
        s.1 = h;
        false.into()
    }
    unsafe {
        let mut h = GetForegroundWindow();
        if !h.is_invalid() && crate::ekran::penceresinin(h) != mon {
            let mut s = (mon, HWND::default());
            let _ = EnumWindows(Some(ilk), LPARAM(&mut s as *mut _ as isize));
            h = s.1;
        }
        if h.is_invalid() || matches!(sinif(h).as_str(), "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd" | "XamlExplorerHostIslandWindow" | "ForegroundStaging") { return false; }
        let mut gizli = 0u32;
        let _ = DwmGetWindowAttribute(h, DWMWA_CLOAKED, &mut gizli as *mut _ as _, 4);
        let mut r = RECT::default();
        gizli == 0 && GetWindowRect(h, &mut r).is_ok() && r.left <= ana.left && r.top <= ana.top && r.right >= ana.right && r.bottom >= ana.bottom
            && WINDOW_STYLE(GetWindowLongPtrW(h, GWL_STYLE) as u32) & WS_CAPTION != WS_CAPTION
    }
}

/// Elle: açık pencereler programa göre kaç tane (başlık yazmaz)
#[test]
#[ignore]
fn canli_liste() {
    let mut s = std::collections::BTreeMap::new();
    for p in listele(&mut HashMap::new()) { *s.entry(p.yol.rsplit('\\').next().unwrap_or("").to_string()).or_insert(0) += 1; }
    println!("{s:?}");
}
/// Yalnız kendi başlattığı programı, süreç numarasından tanıyarak bitirir.
#[test]
#[ignore = "Karakter Eşlem penceresi açar, yalnız elle çalıştırılır"]
fn sonlandirma() {
    unsafe extern "system" fn bak(h: HWND, l: LPARAM) -> windows::core::BOOL {
        let s = unsafe { &mut *(l.0 as *mut (u32, isize)) };
        let mut p = 0;
        unsafe { GetWindowThreadProcessId(h, Some(&mut p)); }
        if p == s.0 && unsafe { IsWindowVisible(h) }.as_bool() { s.1 = h.0 as isize; }
        true.into()
    }
    let mut c = std::process::Command::new(windows_programi("charmap.exe", true).unwrap()).spawn().unwrap();
    let mut s = (c.id(), 0isize);
    for _ in 0..150 {
        std::thread::sleep(std::time::Duration::from_millis(100));
        unsafe { let _ = EnumWindows(Some(bak), LPARAM(&mut s as *mut _ as isize)); }
        if s.1 != 0 { break; }
    }
    let dogru = s.1 != 0 && sahibi(s.1) == c.id();
    let bitti = dogru && sonlandir(&[s.1]);
    if !bitti { let _ = c.kill(); }
    assert!(dogru && bitti);
    assert_eq!(c.wait().unwrap().code(), Some(1));
}
#[test]
fn yuvarlak_simge() {
    let ciz = |f: &dyn Fn(f32, f32) -> bool| { let n = 64; let mut v = vec![0u8; n * n * 4]; for y in 0..n { for x in 0..n { if f(x as f32 - 31.5, y as f32 - 31.5) { v[(y * n + x) * 4 + 3] = 255; } } } Resim { veri: v, en: n as u32, boy: n as u32 } };
    assert!(ciz(&|x, y| x.hypot(y) < 30.0).yuvarlak());
    assert!(!ciz(&|x, y| x.abs() < 30.0 && y.abs() < 30.0).yuvarlak());
    assert!(!ciz(&|x, y| (x.abs() - 16.0).max(0.0).hypot((y.abs() - 16.0).max(0.0)) < 14.0).yuvarlak());
    assert!(!ciz(&|x, y| x.hypot(y) < 12.0).yuvarlak());
    assert!(!ciz(&|_, _| false).yuvarlak());
}
