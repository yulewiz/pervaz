// Klasör pencereleri: başlık temanın rengini alır, sağ üstte kırmızı, sarı, yeşil tuş durur.
// Gezgin'in içine kod girmez. Windows'un üç tuşunun üstünü, o pencerenin içine yerleşen küçük bir parçamız örter;
// pencereyle birlikte gezer, küçülür ve kapanır. Pervaz kapanınca parçalar gider, renkler eski hâline döner.
use crate::cizim::tema;
use crate::kayit;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::SeqCst};
use std::time::Instant;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Registry::*;
use windows::Win32::UI::Accessibility::*;
use windows::Win32::UI::Controls::WM_MOUSELEAVE;
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{PCWSTR, w};

const SINIF: PCWSTR = w!("PervazTus");
const M_BOYA: u32 = WM_APP + 1;
const M_ONDE: u32 = WM_APP + 2;
const M_SINA: u32 = WM_APP + 3;

static ACIK: AtomicBool = AtomicBool::new(false);
static ZEMIN: AtomicU32 = AtomicU32::new(0);
static ORTU: AtomicU32 = AtomicU32::new(0xffffff);
static IZLENIYOR: AtomicBool = AtomicBool::new(false);
/// (klasör penceresi, üstündeki parçamız)
static PARCALAR: Mutex<Vec<(isize, isize)>> = Mutex::new(vec![]);
/// Yalnız gerçekten kurulmuş parçalara haber verir
fn hepsine(m: u32) { for (_, p) in parcalar().iter().filter(|x| x.1 != 0) { unsafe { let _ = PostMessageW(Some(hw(*p)), m, WPARAM(0), LPARAM(0)); } } }
fn parcalar() -> std::sync::MutexGuard<'static, Vec<(isize, isize)>> { PARCALAR.lock().unwrap_or_else(|e| e.into_inner()) }
fn hw(h: isize) -> HWND { HWND(h as _) }

fn klasor_mu(h: HWND) -> bool {
    let mut b = [0u16; 32];
    let n = unsafe { GetClassNameW(h, &mut b) } as usize;
    String::from_utf16_lossy(&b[..n]) == "CabinetWClass"
}
/// Masaüstünü çalıştıran Gezgin çabuk açılsın diye bir pencereyi görünmeden hazırda bekletir, açılınca içini sonradan doldurur.
/// Boş açılan klasörlerin bundan olup olmadığı kanıtlanmadı; yine de ekrana çıkmamış ya da içi dolmamış pencereye dokunulmaz.
fn dokunulur(h: HWND) -> bool {
    let mut gizli = 0u32;
    unsafe {
        let _ = DwmGetWindowAttribute(h, DWMWA_CLOAKED, &mut gizli as *mut _ as _, 4);
        if !IsWindowVisible(h).as_bool() || gizli != 0 { return false; }
        let (mut p, mut masa) = (0, 0);
        GetWindowThreadProcessId(h, Some(&mut p));
        GetWindowThreadProcessId(GetShellWindow(), Some(&mut masa));
        // ayrı süreçte açılan klasörler baştan kurulur, onlar beklemez
        if p != masa { return true; }
        let Ok(ic) = FindWindowExW(Some(h), None, w!("ShellTabWindowClass"), None) else { return false };
        let mut r = RECT::default();
        FindWindowExW(Some(ic), None, w!("DUIViewWndClassName"), None).is_ok() && GetWindowRect(ic, &mut r).is_ok() && (r.right > r.left || IsIconic(h).as_bool())
    }
}
fn klasorler() -> Vec<HWND> {
    let mut l = vec![];
    while let Ok(h) = unsafe { FindWindowExW(None, l.last().copied(), w!("CabinetWClass"), None) } { l.push(h); }
    l
}
fn hepsi() -> Vec<HWND> { klasorler().into_iter().filter(|h| dokunulur(*h)).collect() }
fn karis(a: u32, b: u32, k: f32) -> u32 { [16, 8, 0].iter().fold(0, |t, s| { let (x, y) = ((a >> s & 255) as f32, (b >> s & 255) as f32); t | (((x + (y - x) * k).round() as u32) << s) }) }

/// Windows'un uygulama rengi açık mı? Klasörün yazıları ona göredir, zemin ona ters düşerse okunmaz.
fn windows_acik() -> bool {
    let (mut v, mut n) = (0u32, 4u32);
    unsafe { RegGetValueW(HKEY_CURRENT_USER, w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"), w!("AppsUseLightTheme"), RRF_RT_REG_DWORD, None, Some(&mut v as *mut _ as _), Some(&mut n)) }.is_ok() && v == 1
}
fn yaz(h: HWND, a: DWMWINDOWATTRIBUTE, v: u32) { unsafe { let _ = DwmSetWindowAttribute(h, a, &v as *const _ as _, 4); } }
fn zemin_turu(h: HWND) -> Option<u32> { let mut v = 0u32; unsafe { DwmGetWindowAttribute(h, DWMWA_SYSTEMBACKDROP_TYPE, &mut v as *mut _ as _, 4) }.is_ok().then_some(v) }
fn bgr(c: u32) -> u32 { (c & 0xff) << 16 | (c & 0xff00) | c >> 16 & 0xff }
fn boya(h: HWND) {
    let (z, o) = (ZEMIN.load(SeqCst), ORTU.load(SeqCst));
    // Gezgin'in saydam zemini açıkken başlığın altında gri bir şerit kalır
    if zemin_turu(h) != Some(DWMSBT_NONE.0 as u32) { yaz(h, DWMWA_SYSTEMBACKDROP_TYPE, DWMSBT_NONE.0 as u32); }
    yaz(h, DWMWA_CAPTION_COLOR, bgr(z));
    yaz(h, DWMWA_BORDER_COLOR, bgr(karis(z, o, 0.17)));
}
/// Bütün klasör pencereleri Windows'un kendi rengine döner. Bekçi de çağırır.
pub fn eski_haline() {
    // başka sanal masaüstünde duranlardan yalnız bizim boyadıklarımız; hazırda bekleyen boş pencereye dokunulmaz
    for h in klasorler().into_iter().filter(|h| dokunulur(*h) || zemin_turu(*h) == Some(DWMSBT_NONE.0 as u32)) {
        yaz(h, DWMWA_CAPTION_COLOR, DWMWA_COLOR_DEFAULT);
        yaz(h, DWMWA_BORDER_COLOR, DWMWA_COLOR_DEFAULT);
        if zemin_turu(h) == Some(DWMSBT_NONE.0 as u32) { yaz(h, DWMWA_SYSTEMBACKDROP_TYPE, DWMSBT_TABBEDWINDOW.0 as u32); }
    }
}

/// Ayara ve seçili temaya uyar; ayar ya da tema değişince yeniden çağrılır.
pub fn uygula(acik: bool) {
    if !acik { return kapat(); }
    let t = tema();
    let wa = windows_acik();
    let (z, o) = if t.acik == wa { (t.zemin, t.ortu) } else if wa { (0xf3f3f3, 0x000000) } else { (0x202020, 0xffffff) };
    ZEMIN.store(z, SeqCst);
    ORTU.store(o, SeqCst);
    ACIK.store(true, SeqCst);
    if !IZLENIYOR.swap(true, SeqCst) { std::thread::spawn(izle); }
    for h in hepsi() { boya(h); ekle(h); }
    hepsine(M_BOYA);
}
pub fn kapat() {
    if !ACIK.swap(false, SeqCst) { return; }
    hepsine(WM_CLOSE);
    // parçalar gitmeden Windows'un tuşları görünmez, kısa bir an beklenir
    for _ in 0..20 { if parcalar().is_empty() { break; } std::thread::sleep(std::time::Duration::from_millis(5)); }
    eski_haline();
}

/// Yeni açılan klasör pencerelerini bulan yol
fn izle() {
    unsafe extern "system" fn gordu(_: HWINEVENTHOOK, olay: u32, h: HWND, nesne: i32, _: i32, _: u32, _: u32) {
        if nesne != 0 || h.is_invalid() { return; }
        if klasor_mu(h) { if dokunulur(h) { ekle(h); } else { gozle(h); } }
        if olay == EVENT_SYSTEM_FOREGROUND { hepsine(M_ONDE); }
    }
    unsafe {
        SetWinEventHook(EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_FOREGROUND, None, Some(gordu), 0, 0, WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS);
        // klasör önce gizli kurulur, sonra ekrana çıkar
        SetWinEventHook(EVENT_OBJECT_UNCLOAKED, EVENT_OBJECT_UNCLOAKED, None, Some(gordu), 0, 0, WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS);
        // gezgin yeniden başlayınca numarası değişir, kanca yenilenir
        let mut kanca: Option<(u32, HWINEVENTHOOK)> = None;
        let (mut m, mut wa) = (MSG::default(), windows_acik());
        SetTimer(None, 0, 4000, None);
        loop {
            // Windows açık ya da koyu yapıldıysa klasörün yazıları da değişmiştir
            if ACIK.load(SeqCst) && wa != windows_acik() { wa = !wa; uygula(true); }
            // arkada açılan ya da başka masaüstünden gelen klasör öne geçmez, haberi gelmez
            if ACIK.load(SeqCst) { for h in hepsi() { ekle(h); } }
            let mut pid = 0;
            if let Some(h) = crate::guvence::ana_cubuk() { GetWindowThreadProcessId(h, Some(&mut pid)); }
            if pid != 0 && kanca.is_none_or(|k| k.0 != pid) {
                if let Some((_, k)) = kanca { let _ = UnhookWinEvent(k); }
                kanca = Some((pid, SetWinEventHook(EVENT_OBJECT_SHOW, EVENT_OBJECT_SHOW, None, Some(gordu), pid, 0, WINEVENT_OUTOFCONTEXT)));
            }
            if !GetMessageW(&mut m, None, 0, 0).as_bool() { return; }
            DispatchMessageW(&m);
        }
    }
}

/// Haberi hazır olmadan gelen pencere: dokunulmaz, yalnız 3 saniye kadar bakılır, içi dolunca tuşları konur.
fn gozle(h: HWND) {
    static GOZDE: Mutex<Vec<isize>> = Mutex::new(vec![]);
    let kilit = || GOZDE.lock().unwrap_or_else(|e| e.into_inner());
    let n = h.0 as isize;
    if !ACIK.load(SeqCst) || kilit().contains(&n) { return; }
    kilit().push(n);
    std::thread::spawn(move || {
        let mut bitti = false;
        for _ in 0..200 {
            std::thread::sleep(std::time::Duration::from_millis(15));
            if !unsafe { IsWindow(Some(hw(n))) }.as_bool() { bitti = true; break; }
            if dokunulur(hw(n)) { ekle(hw(n)); bitti = true; break; }
        }
        if !bitti && unsafe { IsWindowVisible(hw(n)) }.as_bool() { kayit("klasor 3 saniyede dolmadi, tuslar konmadi"); }
        kilit().retain(|x| *x != n);
    });
}
fn ekle(h: HWND) {
    if !ACIK.load(SeqCst) { return; }
    let n = h.0 as isize;
    let mut l = parcalar();
    if l.iter().any(|x| x.0 == n) { return; }
    l.push((n, 0));
    drop(l);
    // Her klasör penceresinin parçası kendi yolunda yürür: takılan bir klasör ötekileri bekletmez.
    std::thread::spawn(move || {
        if let Err(e) = parca(hw(n)) { kayit(&format!("klasor tuslari konamadi: {e}")); }
        parcalar().retain(|x| x.0 != n);
    });
}

#[derive(Clone, Copy, PartialEq)]
enum Tus { Kucult, Buyut, Kapat }
const TUSLAR: [(Tus, u32, u32); 3] = [(Tus::Kucult, 0xfebc2e, 0x6b3f00), (Tus::Buyut, 0x28c840, 0x04480a), (Tus::Kapat, 0xff5f57, 0x6a0600)];
/// Çap, iki tuş arası, son tuşun kenara uzaklığı, sekme satırının boyu
const CAP: f32 = 13.0;
const ARA: f32 = 22.0;
const SAG: f32 = 22.5;
const BOY: f32 = 40.0;
/// Tuşların ortası sekme yazısıyla aynı hizada
const ORTA: f32 = 24.0;
/// Yeşil tuşta bu kadar beklenince Windows'un yerleşim menüsü açılır
const T_YERLESIM: usize = 1;
const BEKLE: u32 = 650;
/// Gezgin açılırken, öne gelip arkaya geçerken başlığı kendi rengine boyar; haber de vermez.
/// O anlarda bizimki sık sık, öbür zamanlar iki saniyede bir yeniden verilir.
const T_BOYA: usize = 2;

struct Parca {
    ana: HWND, h: HWND, s: f32, en: i32, boy: i32, buyuk: bool,
    uste: bool, bas: Option<Tus>, sicak: Option<Tus>,
    /// 0..1: pencere önde, işaretler görünür
    onde: f32, isaret: f32, hedef: (f32, f32), son: Instant,
    /// üste çıkma sayacı
    sira: (Instant, u32),
    /// bu ana kadar başlık sık sık boyanır
    sik: Instant,
}
thread_local! { static P: std::cell::RefCell<Option<Parca>> = const { std::cell::RefCell::new(None) }; }

fn parca(ana: HWND) -> windows::core::Result<()> {
    unsafe {
        let ins = GetModuleHandleW(None)?;
        RegisterClassW(&WNDCLASSW { style: CS_DBLCLKS, lpfnWndProc: Some(islev), hInstance: ins.into(), lpszClassName: SINIF, hCursor: LoadCursorW(None, IDC_ARROW)?, ..Default::default() });
        let h = CreateWindowExW(WS_EX_LAYERED | WS_EX_NOACTIVATE | WS_EX_NOPARENTNOTIFY, SINIF, None, WS_CHILD | WS_CLIPSIBLINGS, 0, 0, 1, 1, Some(ana), None, Some(ins.into()), None)?;
        for x in parcalar().iter_mut() { if x.0 == ana.0 as isize { x.1 = h.0 as isize; } }
        // kurulurken ayardan kapatıldıysa kapat haberi bize ulaşmamıştır
        if !ACIK.load(SeqCst) { let _ = DestroyWindow(h); return Ok(()); }
        let onde = if GetForegroundWindow() == ana { 1.0 } else { 0.0 };
        P.with(|p| *p.borrow_mut() = Some(Parca { ana, h, s: 0.0, en: 0, boy: 0, buyuk: false, uste: false, bas: None, sicak: None, onde, isaret: 0.0, hedef: (onde, 0.0), son: Instant::now(), sira: (Instant::now(), 0), sik: Instant::now() }));
        let mut pid = 0;
        let yol = GetWindowThreadProcessId(ana, Some(&mut pid));
        let kanca = SetWinEventHook(EVENT_OBJECT_LOCATIONCHANGE, EVENT_OBJECT_LOCATIONCHANGE, None, Some(kaydi), pid, yol, WINEVENT_OUTOFCONTEXT);
        // Gezgin'in fareyi dinleyen görünmez başlık parçası kendini üste alır; altında kalan tuşa basılamaz.
        let sira = SetWinEventHook(EVENT_OBJECT_REORDER, EVENT_OBJECT_REORDER, None, Some(kaydi), pid, yol, WINEVENT_OUTOFCONTEXT);
        ile(|p| { p.yerles(); p.boyat(6000); });
        let mut m = MSG::default();
        'dis: loop {
            let akar = ile(|p| p.akar()).unwrap_or(false);
            if akar {
                while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() { if m.message == WM_QUIT { break 'dis; } DispatchMessageW(&m); }
                ile(|p| p.adim());
                let _ = DwmFlush();
            } else {
                if !GetMessageW(&mut m, None, 0, 0).as_bool() { break; }
                DispatchMessageW(&m);
            }
        }
        let _ = UnhookWinEvent(kanca);
        let _ = UnhookWinEvent(sira);
        P.with(|p| *p.borrow_mut() = None);
    }
    Ok(())
}
/// Pencere işlevi iç içe çağrılabilir, o sırada iş atlanır.
fn ile<T>(f: impl FnOnce(&mut Parca) -> T) -> Option<T> { P.with(|p| p.try_borrow_mut().ok().and_then(|mut p| p.as_mut().map(f))) }

unsafe extern "system" fn kaydi(_: HWINEVENTHOOK, olay: u32, h: HWND, nesne: i32, _: i32, _: u32, _: u32) {
    if olay == EVENT_OBJECT_REORDER { ile(|p| { p.uste_al(); p.boyat(250); }); }
    else if nesne == 0 { ile(|p| if h == p.ana { p.yerles(); }); }
}

impl Parca {
    /// Windows'un tuşlarının yerini alır. Tam ekranda başlık yoktur, parça da görünmez.
    fn yerles(&mut self) {
        unsafe {
            let (mut b, mut r) = (RECT::default(), RECT::default());
            if DwmGetWindowAttribute(self.ana, DWMWA_CAPTION_BUTTON_BOUNDS, &mut b as *mut _ as _, 16).is_err() || GetWindowRect(self.ana, &mut r).is_err() { return; }
            if b.right - b.left < 20 || b.bottom - b.top < 8 { let _ = ShowWindow(self.h, SW_HIDE); return; }
            let mut n = POINT { x: r.left + b.left, y: r.top + b.top };
            let _ = ScreenToClient(self.ana, &mut n);
            let s = GetDpiForWindow(self.ana) as f32 / 96.0;
            let (en, boy, buyuk) = (b.right - b.left, ((BOY * s) as i32).max(b.bottom - b.top), IsZoomed(self.ana).as_bool());
            let yeni = (s, en, boy, buyuk) != (self.s, self.en, self.boy, self.buyuk);
            (self.s, self.en, self.boy, self.buyuk) = (s, en, boy, buyuk);
            let _ = SetWindowPos(self.h, Some(HWND_TOP), n.x, n.y, en, boy, SWP_NOACTIVATE | SWP_NOCOPYBITS);
            if yeni { self.ciz(); }
            let _ = ShowWindow(self.h, SW_SHOWNA);
        }
    }
    fn boyat(&mut self, ms: u64) {
        boya(self.ana);
        self.sik = self.sik.max(Instant::now() + std::time::Duration::from_millis(ms));
        unsafe { SetTimer(Some(self.h), T_BOYA, 15, None); }
    }
    fn boya_tik(&mut self) {
        boya(self.ana);
        let onde = unsafe { GetForegroundWindow() } == self.ana;
        self.hedefle(onde, self.hedef.1 == 1.0);
        if Instant::now() > self.sik { unsafe { SetTimer(Some(self.h), T_BOYA, 2000, None); } }
    }
    /// Kardeşlerinin en üstünde değilse üste çıkar.
    fn uste_al(&mut self) {
        unsafe {
            if GetWindow(self.ana, GW_CHILD).is_ok_and(|u| u == self.h) { return; }
            // ikisi birbirini iterse saniyede 40'tan fazla uğraşmaz
            if self.sira.0.elapsed().as_millis() > 1000 { self.sira = (Instant::now(), 0); }
            self.sira.1 += 1;
            if self.sira.1 > 40 { return; }
            let _ = SetWindowPos(self.h, Some(HWND_TOP), 0, 0, 0, 0, SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE);
        }
    }
    fn orta(&self, i: usize) -> (f32, f32) {
        // tam piksele oturur: tek sayılı çapın ortası yarım pikseldedir
        let y = |v: f32| (v - self.cap() / 2.0).round() + self.cap() / 2.0;
        (y(self.en as f32 - (SAG + ARA * (2 - i) as f32) * self.s), y(ORTA * self.s))
    }
    fn cap(&self) -> f32 { (CAP * self.s).round() }
    /// Kapat'ın alanı pencerenin köşesine kadar uzanır: fare köşeye savrulunca da tutar.
    fn bul(&self, x: f32) -> Option<Tus> {
        let y = ARA * self.s / 2.0;
        (0..3).rev().find(|i| x >= self.orta(*i).0 - y).map(|i| TUSLAR[i].0).filter(|_| x <= self.en as f32)
    }
    fn akar(&self) -> bool { (self.onde, self.isaret) != self.hedef }
    fn hedefle(&mut self, onde: bool, isaret: bool) {
        let h = (onde as i32 as f32, isaret as i32 as f32);
        if h != self.hedef { if !self.akar() { self.son = Instant::now(); } self.hedef = h; }
    }
    fn adim(&mut self) {
        let dt = self.son.elapsed().as_secs_f32().min(0.05);
        self.son = Instant::now();
        let git = |a: f32, b: f32, sn: f32| if a < b { (a + dt / sn).min(b) } else { (a - dt / sn).max(b) };
        self.onde = git(self.onde, self.hedef.0, 0.14);
        self.isaret = git(self.isaret, self.hedef.1, 0.09);
        self.ciz();
    }

    fn ciz(&self) {
        let (en, boy) = (self.en, self.boy);
        if en <= 0 || boy <= 0 { return; }
        let (z, o) = (ZEMIN.load(SeqCst), ORTU.load(SeqCst));
        let mut v = vec![0xff000000 | z; (en * boy) as usize];
        let r = self.cap() / 2.0;
        // fare üstündeyken arkadaki pencerenin tuşları da renklenir
        let canli = self.onde.max(self.isaret);
        for (i, (t, renk, koyu)) in TUSLAR.iter().enumerate() {
            let (ox, oy) = self.orta(i);
            let mut c = karis(karis(z, o, 0.30), *renk, canli);
            if self.bas == Some(*t) && self.sicak == Some(*t) { c = karis(c, 0, 0.22); }
            for y in (oy - r) as i32 - 1..=(oy + r) as i32 + 1 {
                for x in (ox - r) as i32 - 1..=(ox + r) as i32 + 1 {
                    if x < 0 || y < 0 || x >= en || y >= boy { continue; }
                    let u = (x as f32 + 0.5 - ox).hypot(y as f32 + 0.5 - oy);
                    let kap = (r + 0.5 - u).clamp(0.0, 1.0);
                    if kap <= 0.0 { continue; }
                    // kenarı bir tık koyu: daire zeminden ayrı durur
                    let ic = (r - 0.5 - u).clamp(0.0, 1.0);
                    let mut k = karis(karis(c, 0, 0.16), c, ic);
                    if self.isaret > 0.0 {
                        // işaret 8x8 örnekle yumuşatılır
                        let n = (0..64).filter(|n| { let p = |a: i32, k: i32| a as f32 + (k as f32 + 0.5) / 8.0; self.isarette(*t, (p(x, n % 8) - ox) * 13.0 / (2.0 * r), (p(y, n / 8) - oy) * 13.0 / (2.0 * r)) }).count();
                        k = karis(k, *koyu, n as f32 / 64.0 * self.isaret);
                    }
                    let q = &mut v[(y * en + x) as usize];
                    *q = 0xff000000 | karis(*q & 0xffffff, k, kap);
                }
            }
        }
        unsafe {
            let ekran = GetDC(None);
            let dc = CreateCompatibleDC(Some(ekran));
            let b = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: 40, biWidth: en, biHeight: -boy, biPlanes: 1, biBitCount: 32, ..Default::default() }, ..Default::default() };
            let mut yer = std::ptr::null_mut();
            if let Ok(bmp) = CreateDIBSection(Some(ekran), &b, DIB_RGB_COLORS, &mut yer, None, 0) {
                std::ptr::copy_nonoverlapping(v.as_ptr(), yer as *mut u32, v.len());
                let eski = SelectObject(dc, bmp.into());
                let bl = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, SourceConstantAlpha: 255, AlphaFormat: AC_SRC_ALPHA as u8, ..Default::default() };
                let _ = UpdateLayeredWindow(self.h, Some(ekran), None, Some(&SIZE { cx: en, cy: boy }), Some(dc), Some(&POINT::default()), COLORREF(0), Some(&bl), ULW_ALPHA);
                SelectObject(dc, eski);
                let _ = DeleteObject(bmp.into());
            }
            let _ = DeleteDC(dc);
            ReleaseDC(None, ekran);
        }
    }
    /// 13 birimlik dairenin ortasına göre nokta işaretin içinde mi?
    fn isarette(&self, t: Tus, x: f32, y: f32) -> bool {
        let kapsul = |ax: f32, ay: f32, bx: f32, by: f32, yari: f32| { let (dx, dy) = (bx - ax, by - ay); let k = (((x - ax) * dx + (y - ay) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0); (x - ax - dx * k).hypot(y - ay - dy * k) <= yari };
        match t {
            Tus::Kapat => kapsul(-2.3, -2.3, 2.3, 2.3, 0.65) || kapsul(-2.3, 2.3, 2.3, -2.3, 0.65),
            Tus::Kucult => kapsul(-2.7, 0.0, 2.7, 0.0, 0.75),
            // köşelere bakan iki üçgen; büyütülmüşken içe bakar
            Tus::Buyut if self.buyuk => (x < -0.5 && y < -0.5 && x + y > -4.8) || (x > 0.5 && y > 0.5 && x + y < 4.8),
            Tus::Buyut => (x > -2.9 && y > -2.9 && x + y < -1.7) || (x < 2.9 && y < 2.9 && x + y > 1.7),
        }
    }
    fn fare(&mut self, x: i32, y: i32) {
        let ic = x >= 0 && y >= 0 && x < self.en && y < self.boy;
        let eski = self.sicak;
        self.sicak = if ic { self.bul(x as f32) } else { None };
        if !self.uste {
            self.uste = true;
            unsafe { let _ = TrackMouseEvent(&mut TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: self.h, dwHoverTime: 0 }); }
        }
        if eski != self.sicak { self.bekle(self.sicak == Some(Tus::Buyut) && self.bas.is_none()); }
        self.hedefle(self.hedef.0 == 1.0, self.sicak.is_some() || self.bas.is_some());
        if self.bas.is_some() && eski != self.sicak { self.ciz(); }
    }
    fn bekle(&self, ac: bool) { unsafe { if ac { SetTimer(Some(self.h), T_YERLESIM, BEKLE, None); } else { let _ = KillTimer(Some(self.h), T_YERLESIM); } } }
    fn komut(&self, k: u32) { unsafe { let _ = PostMessageW(Some(self.ana), WM_SYSCOMMAND, WPARAM(k as usize), LPARAM(0)); } }
}

unsafe extern "system" fn islev(h: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let (x, y) = (lp.0 as i16 as i32, (lp.0 >> 16) as i16 as i32);
    unsafe {
        let ekranda = || { let mut p = POINT { x, y }; let _ = ClientToScreen(h, &mut p); LPARAM(((p.y & 0xffff) << 16 | (p.x & 0xffff)) as isize) };
        match m {
            // pencere öne gelmeden kapanır, küçülür
            WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
            WM_MOUSEMOVE => { ile(|p| p.fare(x, y)); }
            WM_MOUSELEAVE => { ile(|p| { p.uste = false; p.sicak = None; p.bekle(false); p.hedefle(p.hedef.0 == 1.0, p.bas.is_some()); }); }
            WM_LBUTTONDOWN | WM_LBUTTONDBLCLK => {
                let t = ile(|p| { p.bekle(false); p.sicak = p.bul(x as f32); p.bas = p.sicak; if p.bas.is_some() { p.ciz(); } (p.bas, p.ana) });
                match t {
                    Some((Some(_), _)) => { SetCapture(h); }
                    // tuşların solundaki boşluk başlığın kendisidir: tutunca pencere taşınır
                    Some((None, ana)) => { let _ = PostMessageW(Some(ana), if m == WM_LBUTTONDOWN { WM_NCLBUTTONDOWN } else { WM_NCLBUTTONDBLCLK }, WPARAM(HTCAPTION as usize), ekranda()); }
                    None => {}
                }
            }
            WM_LBUTTONUP => {
                // önce basılan tuş okunur: yakalamayı bırakmak onu siler
                let is = ile(|p| { let t = p.bas.take().filter(|t| p.sicak == Some(*t)); p.ciz(); p.hedefle(p.hedef.0 == 1.0, p.sicak.is_some()); t.map(|t| (t, p.buyuk)) }).flatten();
                let _ = ReleaseCapture();
                if let Some((t, buyuk)) = is { ile(|p| p.komut(match t { Tus::Kapat => SC_CLOSE, Tus::Kucult => SC_MINIMIZE, Tus::Buyut => if buyuk { SC_RESTORE } else { SC_MAXIMIZE } })); }
            }
            WM_CAPTURECHANGED => { ile(|p| if p.bas.take().is_some() { p.ciz(); }); }
            WM_TIMER if wp.0 == T_BOYA => { ile(|p| p.boya_tik()); }
            WM_TIMER => { ile(|p| { p.bekle(false); if p.sicak == Some(Tus::Buyut) && GetForegroundWindow() == p.ana { crate::tus::yerlesim(); } }); }
            // başlığın Windows menüsü (WM_POPUPSYSTEMMENU)
            WM_RBUTTONUP => { let l = ekranda(); if let Some(a) = ile(|p| p.ana) { let _ = PostMessageW(Some(a), 0x313, WPARAM(0), l); } }
            M_BOYA => { ile(|p| { boya(p.ana); p.yerles(); p.ciz(); }); }
            M_ONDE => { ile(|p| { let o = GetForegroundWindow() == p.ana; p.boyat(250); p.hedefle(o, p.hedef.1 == 1.0); p.yerles(); }); }
            // yalnız deneme: 1 işaretler görünür, 0 görünmez, 2 öndeymiş gibi, 3 arkadaymış gibi
            M_SINA => if crate::olay::DENEME.load(SeqCst) { ile(|p| match wp.0 { 0 | 1 => p.hedefle(p.hedef.0 == 1.0, wp.0 == 1), n => p.hedefle(n == 2, p.hedef.1 == 1.0) }); },
            WM_CLOSE => { let _ = DestroyWindow(h); }
            WM_NCDESTROY => PostQuitMessage(0),
            _ => return DefWindowProcW(h, m, wp, lp),
        }
        LRESULT(0)
    }
}
