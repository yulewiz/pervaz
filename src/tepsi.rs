// Simge tepsisi: arka planda duran uygulamaların simgeleri.
// Uygulamalar simgelerini "Shell_TrayWnd" adlı pencereye yollar. Aynı adla görünmez bir pencere açıp dinleriz ve
// gelen her şeyi Windows'un kendi çubuğuna da aynen iletiriz: Pervaz kapanınca ya da çökünce hiçbir simge kaybolmaz.
use crate::olay::M_TEPSI;
use crate::pencereler::{Resim, hw};
use crate::{guvence, kayit};
use std::cell::Cell;
use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU32, Ordering::SeqCst};
use std::sync::{Arc, Mutex, MutexGuard};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::DataExchange::COPYDATASTRUCT;
use windows::Win32::System::LibraryLoader::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{PCWSTR, w};

/// Bizim penceremizi Windows'un çubuğundan ayıran işaret
pub const ISARET: PCWSTR = w!("Pervaz.Tepsi");
const IMZA: u32 = 0x34753423;

/// Uygulamanın verdiği simgenin kopyası
pub struct Ikon { h: isize, kaynak: Option<(Vec<u16>, u16)> }
impl Drop for Ikon { fn drop(&mut self) { unsafe { let _ = DestroyIcon(HICON(self.h as _)); } } }

#[derive(Clone)]
pub struct Simge {
    pub no: u32,
    pub h: isize,
    uid: u32,
    guid: u128,
    mesaj: u32,
    surum: u32,
    pub ipucu: String,
    /// programının dosya adı, küçük harfle
    pub program: String,
    gizli: bool,
    pub ikon: Option<Arc<Ikon>>,
    /// simge her değiştiğinde artar
    pub sira: u32,
}
impl Simge {
    fn gorunur(&self) -> bool { !self.gizli && self.ikon.is_some() && self.mesaj != 0 }
    /// Çubuğa sabitleyince hatırlanacak ad: programı ve simgenin numarası
    pub fn kimlik(&self) -> String { format!("{}|{}", self.program, if self.guid != 0 { format!("{:032x}", self.guid) } else { self.uid.to_string() }) }
}

static LISTE: Mutex<Vec<Simge>> = Mutex::new(vec![]);
/// ekrandaki yerleri: uygulama sorarsa küçük penceresini oraya açar. Son satır okun yeri (no 0).
static YERLER: Mutex<Vec<(u32, RECT)>> = Mutex::new(vec![]);
static CUBUK: AtomicIsize = AtomicIsize::new(0);
static PENCERE: AtomicIsize = AtomicIsize::new(0);
/// Ayar açık mı? Kapanırken yeniden açılırsa beklenir.
static ISTENEN: AtomicBool = AtomicBool::new(false);
static HABER: AtomicBool = AtomicBool::new(false);
static NO: AtomicU32 = AtomicU32::new(1);

fn kilit<T>(m: &'static Mutex<T>) -> MutexGuard<'static, T> { m.lock().unwrap_or_else(|e| e.into_inner()) }
fn haber() {
    let h = CUBUK.load(SeqCst);
    if h != 0 && !HABER.swap(true, SeqCst) { unsafe { let _ = PostMessageW(Some(hw(h)), M_TEPSI, WPARAM(0), LPARAM(0)); } }
}
/// Görünen simgeler. Sıra her açılışta aynı kalsın diye program adına göredir.
pub fn liste() -> Vec<Simge> {
    HABER.store(false, SeqCst);
    let mut l: Vec<Simge> = kilit(&LISTE).iter().filter(|s| s.gorunur()).cloned().collect();
    l.sort_by(|a, b| (&a.program, a.guid, a.uid).cmp(&(&b.program, b.guid, b.uid)));
    l
}
/// Simgenin sahibi olan program
pub fn sahibi(no: u32) -> Option<u32> { kilit(&LISTE).iter().find(|s| s.no == no).map(|s| crate::pencereler::sahibi(s.h)) }
pub fn yerleri_yaz(l: Vec<(u32, RECT)>) { *kilit(&YERLER) = l; }

// ---------- gelen haber ----------
/// Uygulamanın yolladığı 32 bitlik bilgi. Eksik kalan alan 0 okunur.
struct Paket<'a>(&'a [u8]);
impl Paket<'_> {
    fn u(&self, i: usize) -> u32 { self.0.get(i..i + 4).map_or(0, |b| u32::from_le_bytes(b.try_into().unwrap())) }
    fn h(&self, i: usize) -> isize { self.u(i) as i32 as isize }
    fn guid(&self, i: usize) -> u128 { self.0.get(i..i + 16).map_or(0, |b| u128::from_le_bytes(b.try_into().unwrap())) }
    fn yazi(&self, i: usize, n: usize) -> String {
        let l: Vec<u16> = (0..n).map(|k| self.0.get(i + 2 * k..i + 2 * k + 2).map_or(0, |b| u16::from_le_bytes([b[0], b[1]]))).take_while(|c| *c != 0).collect();
        String::from_utf16_lossy(&l)
    }
}
#[derive(Debug, PartialEq)]
struct Istek { ne: u32, h: isize, uid: u32, bayrak: u32, mesaj: u32, ikon: isize, ipucu: String, durum: u32, maske: u32, surum: u32, guid: u128 }
fn coz(b: &[u8]) -> Option<Istek> {
    if b.len() < 8 + 24 { return None; }
    let p = Paket(b);
    if p.u(0) != IMZA { return None; }
    let n = Paket(&b[8..]);
    let bayrak = n.u(12);
    Some(Istek { ne: p.u(4), h: n.h(4), uid: n.u(8), bayrak, mesaj: n.u(16), ikon: n.h(20), ipucu: n.yazi(24, 128), durum: n.u(280), maske: n.u(284), surum: n.u(800), guid: if bayrak & 0x20 != 0 { n.guid(936) } else { 0 } })
}
/// Windows'un kendi ses, ağ, pil ve bildirim simgeleri: çubukta zaten karşılıkları var
fn windowsun(g: u128) -> bool { matches!(g as u32, 0x7820ae73..=0x7820ae78) && g >> 32 == 0x9c5b7db61ce4c182422923e3 }

/// Listeyi günceller, kabul edildiyse doğru döner.
fn isle(i: Istek, ikon: impl FnOnce(isize) -> Option<Ikon>, l: &mut Vec<Simge>) -> bool {
    let bul = |l: &Vec<Simge>| l.iter().position(|s| if i.guid != 0 { s.guid == i.guid } else { s.h == i.h && s.uid == i.uid });
    let yer = bul(l);
    match i.ne {
        // ekle, değiştir: adını hiç duymadığımız bir simge değişirse o da eklenir
        0 | 1 => {
            if windowsun(i.guid) || (yer.is_none() && i.h == 0) { return false; }
            let yeni = yer.is_none();
            let k = yer.unwrap_or_else(|| { l.push(Simge { no: NO.fetch_add(1, SeqCst), h: i.h, uid: i.uid, guid: i.guid, mesaj: 0, surum: 0, ipucu: String::new(), program: crate::pencereler::program(hw(i.h)).and_then(|y| y.rsplit('\\').next().map(str::to_lowercase)).unwrap_or_default(), gizli: false, ikon: None, sira: 0 }); l.len() - 1 });
            let s = &mut l[k];
            if i.h != 0 { (s.h, s.uid) = (i.h, i.uid); }
            if i.bayrak & 1 != 0 { s.mesaj = i.mesaj; }
            if i.bayrak & 2 != 0 { s.ikon = ikon(i.ikon).map(Arc::new); s.sira += 1; }
            if i.bayrak & 4 != 0 { s.ipucu = i.ipucu; }
            if i.bayrak & 8 != 0 { let d = (s.gizli as u32 & !i.maske) | (i.durum & i.maske); s.gizli = d & 1 != 0; }
            i.ne == 0 || !yeni
        }
        2 => yer.map(|k| l.remove(k)).is_some(),
        4 => { if let Some(k) = yer { l[k].surum = i.surum; } yer.is_some() && i.surum <= 4 }
        _ => false,
    }
}

fn ikon_al(h: isize) -> Option<Ikon> {
    if h == 0 { return None; }
    unsafe {
        let mut b = ICONINFOEXW { cbSize: size_of::<ICONINFOEXW>() as u32, ..Default::default() };
        let mut kaynak = None;
        if GetIconInfoExW(HICON(h as _), &mut b).as_bool() {
            let _ = DeleteObject(b.hbmColor.into());
            let _ = DeleteObject(b.hbmMask.into());
            let n = b.szModName.iter().position(|c| *c == 0).unwrap_or(0);
            if b.wResID != 0 && n > 0 { kaynak = Some((b.szModName[..=n].to_vec(), b.wResID)); }
        }
        CopyIcon(HICON(h as _)).ok().map(|k| Ikon { h: k.0 as isize, kaynak })
    }
}

unsafe extern "system" fn yol(h: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        match m {
            WM_COPYDATA if lp.0 != 0 => {
                let c = &*(lp.0 as *const COPYDATASTRUCT);
                let b: &[u8] = if c.lpData.is_null() { &[] } else { std::slice::from_raw_parts(c.lpData as *const u8, c.cbData as usize) };
                match c.dwData {
                    // önce Windows'un çubuğuna gider: o da eksiksiz bilsin
                    1 => {
                        let r = ilet(m, wp, lp);
                        let Some(i) = coz(b) else { return r };
                        let biz = isle(i, |h| ikon_al(h), &mut kilit(&LISTE));
                        haber();
                        LRESULT((biz || r.0 != 0) as isize)
                    }
                    3 => yeri_soyle(b).unwrap_or_else(|| ilet(m, wp, lp)),
                    _ => ilet(m, wp, lp),
                }
            }
            WM_TIMER => { nobet(h); LRESULT(0) }
            m if m == RegisterWindowMessageW(w!("TaskbarCreated")) => { gezgin_bak(h); LRESULT(0) }
            WM_CLOSE => { let _ = DestroyWindow(h); LRESULT(0) }
            WM_DESTROY => { PostQuitMessage(0); LRESULT(0) }
            // başka programların Windows çubuğuna yolladığı komutlar
            WM_COMMAND | WM_USER..=0x7fff => ilet(m, wp, lp),
            _ => DefWindowProcW(h, m, wp, lp),
        }
    }
}
fn ilet(m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let Some(g) = guvence::ana_cubuk() else { return LRESULT(0) };
    unsafe {
        if !InSendMessage().as_bool() { let _ = PostMessageW(Some(g), m, wp, lp); return LRESULT(0); }
        let mut r = 0usize;
        SendMessageTimeoutW(g, m, wp, lp, SMTO_ABORTIFHUNG, 3000, Some(&mut r));
        LRESULT(r as isize)
    }
}
/// Shell_NotifyIconGetRect: 1 sol üst köşeyi, 2 boyunu sorar.
fn yeri_soyle(b: &[u8]) -> Option<LRESULT> {
    let p = Paket(b);
    if p.u(0) != IMZA { return None; }
    let (ne, h, uid, guid) = (p.u(4), p.h(16), p.u(20), p.guid(24));
    let no = kilit(&LISTE).iter().find(|s| if guid != 0 { s.guid == guid } else { s.h == h && s.uid == uid })?.no;
    let y = kilit(&YERLER);
    let r = y.iter().find(|y| y.0 == no).or_else(|| y.iter().find(|y| y.0 == 0))?.1;
    let (x, y) = match ne { 1 => (r.left, r.top), 2 => (r.right - r.left, r.bottom - r.top), _ => return None };
    Some(LRESULT(((x as u32 & 0xffff) | (y as u32 & 0xffff) << 16) as i32 as isize))
}

/// Adımlar: başlangıçtan beri, en üstte geçen, simgeler istendi mi, bilinen Windows çubuğu
#[derive(Clone, Copy, Default)]
struct Nobet { adim: u32, ustte: u32, istendi: bool, gezgin: isize }
thread_local! { static NOBET: Cell<Nobet> = const { Cell::new(Nobet { adim: 0, ustte: 0, istendi: false, gezgin: 0 }) }; }
/// Aynı adlı pencerelerin en üstünde kalır. Açılışta Windows çubuğu birkaç kez öne geçer; önce o durulur,
/// simgeler ondan sonra istenir, yoksa bir kısmı ona gider.
fn nobet(h: HWND) {
    let mut n = NOBET.get();
    unsafe {
        if FindWindowW(w!("Shell_TrayWnd"), None).ok() == Some(h) { n.ustte += 1; } else {
            n.ustte = 0;
            let _ = SetWindowPos(h, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
        }
        n.adim += 1;
        if !n.istendi && n.adim >= 15 && n.ustte >= 8 {
            n.istendi = true;
            let _ = SendNotifyMessageW(HWND_BROADCAST, RegisterWindowMessageW(w!("TaskbarCreated")), WPARAM(0), LPARAM(0));
        }
        if n.adim == 1 { SetTimer(Some(h), 1, 40, None); } else if n.adim == 80 { SetTimer(Some(h), 1, 250, None); }
    }
    if n.adim % 16 == 0 { supur(); yerini_al(h); }
    NOBET.set(n);
}
/// Gezgin yeniden başladıysa simgeler ona gitmiştir, baştan istenir.
fn gezgin_bak(h: HWND) {
    let g = guvence::ana_cubuk().map_or(0, |g| g.0 as isize);
    if g != NOBET.get().gezgin { NOBET.set(Nobet { gezgin: g, ..Default::default() }); nobet(h); }
}
/// Penceresi kapanmış uygulamaların simgelerini atar.
pub fn supur() {
    let mut l = kilit(&LISTE);
    let n = l.len();
    l.retain(|s| unsafe { IsWindow(Some(hw(s.h))) }.as_bool());
    let az = l.len() != n;
    drop(l);
    if az { haber(); }
}
/// Bazı programlar çubuğun yerini bu pencereden okur, Windows'unkiyle aynı yerde durur.
fn yerini_al(h: HWND) {
    let (mut r, mut e) = (RECT::default(), RECT::default());
    unsafe {
        let Some(g) = guvence::ana_cubuk() else { return };
        if GetWindowRect(g, &mut r).is_err() || GetWindowRect(h, &mut e).is_err() || r == e { return; }
        let _ = SetWindowPos(h, None, r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_NOZORDER | SWP_NOACTIVATE);
        if let Ok(c) = FindWindowExW(Some(h), None, w!("TrayNotifyWnd"), None) { let _ = SetWindowPos(c, None, (r.right - r.left - 240).max(0), 0, 240, r.bottom - r.top, SWP_NOZORDER | SWP_NOACTIVATE); }
    }
}

// ---------- açma kapama ----------
/// Dinlemeye başlar ve açık uygulamalardan simgelerini yeniden ister.
pub fn ac(cubuk: HWND) {
    CUBUK.store(cubuk.0 as isize, SeqCst);
    ISTENEN.store(true, SeqCst);
    // zaten açıksa penceresinin numarası silinmez, yoksa bir daha kapatılamaz
    if PENCERE.compare_exchange(0, -1, SeqCst, SeqCst).is_err() { return; }
    std::thread::spawn(|| loop {
        let r = dinle();
        kilit(&LISTE).clear();
        PENCERE.store(0, SeqCst);
        if let Err(e) = r { return kayit(&format!("simge tepsisi acilamadi: {e}")); }
        if !ISTENEN.load(SeqCst) || PENCERE.compare_exchange(0, -1, SeqCst, SeqCst).is_err() { return; }
    });
}
pub fn kapat() {
    ISTENEN.store(false, SeqCst);
    let h = PENCERE.load(SeqCst);
    if h > 0 { unsafe { let _ = PostMessageW(Some(hw(h)), WM_CLOSE, WPARAM(0), LPARAM(0)); } }
}
fn dinle() -> windows::core::Result<()> {
    // aynı yol yeniden kullanılıyorsa nöbet baştan başlar, simgeler yeniden istenir
    NOBET.set(Nobet { gezgin: -1, ..Default::default() });
    unsafe {
        let ins = GetModuleHandleW(None)?;
        for (s, p) in [(w!("Shell_TrayWnd"), yol as unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT), (w!("TrayNotifyWnd"), crate::olay::bos_proc)] {
            RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(p), hInstance: ins.into(), lpszClassName: s, ..Default::default() });
        }
        let h = CreateWindowExW(WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE, w!("Shell_TrayWnd"), None, WS_POPUP | WS_CLIPCHILDREN, 0, 0, 1, 1, None, None, Some(ins.into()), None)?;
        // bekçi ve öbür çubuklar bu pencereyi Windows'unki sanmasın
        SetPropW(h, ISARET, Some(HANDLE(1 as _)))?;
        CreateWindowExW(Default::default(), w!("TrayNotifyWnd"), None, WS_CHILD, 0, 0, 1, 1, Some(h), None, Some(ins.into()), None)?;
        for m in [WM_COPYDATA, WM_COMMAND] { let _ = ChangeWindowMessageFilterEx(h, m, MSGFLT_ALLOW, None); }
        yerini_al(h);
        PENCERE.store(h.0 as isize, SeqCst);
        // açılırken kapatıldı
        if !ISTENEN.load(SeqCst) { PostMessageW(Some(h), WM_CLOSE, WPARAM(0), LPARAM(0))?; }
        gezgin_bak(h);
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).as_bool() { DispatchMessageW(&m); }
        Ok(())
    }
}

// ---------- tıklama ----------
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tus { Sol, Cift, Sag, Orta, Ustunde }
/// Uygulamaya fareyi, Windows çubuğunun yaptığı sırayla bildirir. x, y ekrandaki yerdir.
pub fn bildir(no: u32, t: Tus, x: i32, y: i32) {
    let Some(s) = kilit(&LISTE).iter().find(|s| s.no == no).cloned() else { return };
    let h = hw(s.h);
    unsafe {
        if !IsWindow(Some(h)).as_bool() { return supur(); }
        // açılan pencere ya da menü öne gelebilsin
        if t != Tus::Ustunde {
            let mut pid = 0;
            GetWindowThreadProcessId(h, Some(&mut pid));
            let _ = AllowSetForegroundWindow(pid);
        }
        for m in mesajlar(t, s.surum) {
            let (wp, lp) = paketle(s.surum, s.uid, m, x, y);
            let _ = SendNotifyMessageW(h, s.mesaj, WPARAM(wp), LPARAM(lp));
        }
    }
}
fn mesajlar(t: Tus, surum: u32) -> Vec<u32> {
    let mut l = match t {
        Tus::Sol => vec![WM_LBUTTONDOWN, WM_LBUTTONUP],
        Tus::Cift => vec![WM_LBUTTONDBLCLK, WM_LBUTTONUP],
        Tus::Sag => vec![WM_RBUTTONDOWN, WM_RBUTTONUP],
        Tus::Orta => vec![WM_MBUTTONDOWN, WM_MBUTTONUP],
        Tus::Ustunde => vec![WM_MOUSEMOVE],
    };
    // NIN_SELECT ve menü isteği üçüncü sürümle geldi
    if surum >= 3 { match t { Tus::Sol | Tus::Cift => l.push(WM_USER), Tus::Sag => l.push(WM_CONTEXTMENU), _ => {} } }
    l
}
fn paketle(surum: u32, uid: u32, m: u32, x: i32, y: i32) -> (usize, isize) {
    if surum >= 4 { (((x as u32 & 0xffff) | (y as u32 & 0xffff) << 16) as usize, (m & 0xffff | (uid & 0xffff) << 16) as i32 as isize) } else { (uid as usize, m as isize) }
}

// ---------- resim ----------
/// Simgeyi istenen boyda çizer. Kaynağı programın içindeyse oradan büyüğü alınır, küçüğü gerilip bulanmaz.
pub fn resim(i: &Ikon, n: u32) -> Option<Resim> {
    unsafe {
        if let Some((yol, no)) = &i.kaynak && let Ok(m) = LoadLibraryExW(PCWSTR(yol.as_ptr()), None, LOAD_LIBRARY_AS_DATAFILE | LOAD_LIBRARY_AS_IMAGE_RESOURCE) {
            let k = LoadImageW(Some(HINSTANCE(m.0)), PCWSTR(*no as usize as _), IMAGE_ICON, n as i32, n as i32, LR_DEFAULTCOLOR);
            let _ = FreeLibrary(m);
            if let Ok(k) = k { let r = ciz(HICON(k.0), n); let _ = DestroyIcon(HICON(k.0)); if r.is_some() { return r; } }
        }
        let k = HICON(i.h as _);
        ciz(k, boyu(k)?)
    }
}
/// Yalnız deneme: simgenin boyu ve nereden geldiği, ad yazılmaz
pub fn ozet(i: &Ikon, s: &Simge) -> String { format!("no {} boy {:?} kaynak {} surum {} ozel ad {}", s.no, boyu(HICON(i.h as _)), i.kaynak.as_ref().map_or(0, |k| k.1), s.surum, s.guid != 0) }
fn boyu(k: HICON) -> Option<u32> {
    unsafe {
        let mut b = ICONINFO::default();
        GetIconInfo(k, &mut b).ok()?;
        let mut o = BITMAP::default();
        let renkli = !b.hbmColor.is_invalid();
        GetObjectW(if renkli { b.hbmColor.into() } else { b.hbmMask.into() }, size_of::<BITMAP>() as i32, Some(&mut o as *mut _ as *mut c_void));
        let _ = DeleteObject(b.hbmColor.into());
        let _ = DeleteObject(b.hbmMask.into());
        (o.bmWidth > 0).then_some(o.bmWidth as u32)
    }
}
/// Siyah ve beyaz zemine çizip farkından saydamlığı bulur: eski, maskeli simgeler de doğru çıkar.
fn ciz(k: HICON, n: u32) -> Option<Resim> {
    if n == 0 || n > 512 { return None; }
    let zeminde = |z: u8| -> Option<Vec<u8>> {
        unsafe {
            let dc = CreateCompatibleDC(None);
            let mut b = BITMAPINFO::default();
            b.bmiHeader = BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: n as i32, biHeight: -(n as i32), biPlanes: 1, biBitCount: 32, ..Default::default() };
            let mut p: *mut c_void = std::ptr::null_mut();
            let bm = CreateDIBSection(Some(dc), &b, DIB_RGB_COLORS, &mut p, None, 0);
            let r = bm.ok().and_then(|bm| {
                let eski = SelectObject(dc, bm.into());
                let say = (n * n * 4) as usize;
                std::ptr::write_bytes(p as *mut u8, z, say);
                let r = DrawIconEx(dc, 0, 0, k, n as i32, n as i32, 0, None, DI_NORMAL).is_ok();
                let _ = GdiFlush();
                let v = r.then(|| std::slice::from_raw_parts(p as *const u8, say).to_vec());
                SelectObject(dc, eski);
                let _ = DeleteObject(bm.into());
                v
            });
            let _ = DeleteDC(dc);
            r
        }
    };
    let (s, b) = (zeminde(0)?, zeminde(255)?);
    let veri = s.chunks_exact(4).zip(b.chunks_exact(4)).flat_map(|(s, b)| {
        let a = 255 - (0..3).map(|i| b[i].saturating_sub(s[i])).min().unwrap();
        [s[0].min(a), s[1].min(a), s[2].min(a), a]
    }).collect();
    Some(Resim { veri, en: n, boy: n })
}

#[cfg(test)]
fn ornek(ne: u32, uid: u32, bayrak: u32) -> Vec<u8> {
    let mut b = vec![0u8; 8 + 956];
    let mut y = |i: usize, v: u32| b[i..i + 4].copy_from_slice(&v.to_le_bytes());
    y(0, IMZA); y(4, ne); y(8, 956); y(12, 0x1234); y(16, uid); y(20, bayrak); y(24, 0x500); y(28, 0x77); y(8 + 800, 4);
    for (i, c) in "Ses".encode_utf16().enumerate() { b[32 + 2 * i..34 + 2 * i].copy_from_slice(&c.to_le_bytes()); }
    b
}
#[test]
fn gelen_istek() {
    let i = coz(&ornek(0, 9, 7)).unwrap();
    assert_eq!((i.ne, i.h, i.uid, i.bayrak, i.mesaj, i.ikon, i.ipucu.as_str(), i.surum, i.guid), (0, 0x1234, 9, 7, 0x500, 0x77, "Ses", 4, 0));
    assert!(coz(&[0; 964]).is_none() && coz(&ornek(0, 9, 7)[..20]).is_none());
    // kısa gelen eski bilgi taşmaz
    assert_eq!(coz(&ornek(0, 9, 7)[..60]).unwrap().surum, 0);
}
#[test]
fn liste_isler() {
    let mut l = vec![];
    let mut yap = |b: &[u8]| { let r = isle(coz(b).unwrap(), |_| Some(Ikon { h: 0, kaynak: None }), &mut l); (r, l.len(), l.iter().filter(|s| s.gorunur()).count()) };
    assert_eq!(yap(&ornek(0, 1, 7)), (true, 1, 1));
    assert_eq!(yap(&ornek(0, 1, 7)), (true, 1, 1));
    // tanımadığımız simge değişince eklenir ama yanıtı Windows verir
    assert_eq!(yap(&ornek(1, 2, 7)), (false, 2, 2));
    assert_eq!(yap(&ornek(1, 3, 4)), (false, 3, 2));
    assert_eq!(yap(&ornek(4, 1, 0)), (true, 3, 2));
    // gizlenen simge listede kalır, görünmez
    let mut g = ornek(1, 1, 8);
    g[8 + 280] = 1; g[8 + 284] = 1;
    assert_eq!(yap(&g), (true, 3, 1));
    g[8 + 280] = 0;
    assert_eq!(yap(&g), (true, 3, 2));
    assert_eq!(yap(&ornek(2, 1, 0)), (true, 2, 1));
    assert_eq!(yap(&ornek(2, 1, 0)), (false, 2, 1));
    // ses simgesi Windows'un kendisinindir
    let mut s = ornek(0, 5, 0x27);
    s[8 + 936..8 + 952].copy_from_slice(&[0x73, 0xae, 0x20, 0x78, 0xe3, 0x23, 0x29, 0x42, 0x82, 0xc1, 0xe4, 0x1c, 0xb6, 0x7d, 0x5b, 0x9c]);
    assert_eq!(yap(&s), (false, 2, 1));
}
#[test]
fn fare_mesajlari() {
    assert_eq!(mesajlar(Tus::Sol, 0), [0x201, 0x202]);
    assert_eq!(mesajlar(Tus::Cift, 4), [0x203, 0x202, 0x400]);
    assert_eq!(mesajlar(Tus::Sag, 3), [0x204, 0x205, 0x7b]);
    assert_eq!(paketle(0, 7, 0x202, 100, 50), (7, 0x202));
    assert_eq!(paketle(4, 7, 0x7b, 100, -2), (0xfffe0064, 0x0007007b));
}
