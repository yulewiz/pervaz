// Windows'tan gelen her mesaj önce sıraya girer, sonra tek tek işlenir. Böylece iki iş iç içe geçmez.
use crate::guvence;
use std::cell::{Cell, RefCell};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use windows::Win32::Foundation::*;
use windows::Win32::UI::Accessibility::HWINEVENTHOOK;
use windows::Win32::UI::Controls::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::w;

/// Panellerin içinde olanlar
pub enum P { Fare(f32, f32), Cikti, Bas(f32, f32), Birak(f32, f32), /* fare elinden alındı */ Vazgec, Sag(f32, f32), Orta(f32, f32), Teker(i32), Harf(char), Tus(u16), Tekrar(u16), Pasif, Aktif, /* Alt+F4 */ Kapat }
pub enum Olay { Dosya, DosyaOne, Menude, Fare(f32), Cikti, Bas(f32), Birak(f32, bool, bool), Koptu, Sira(usize, bool), Sekme(usize), SekmeBak, Sag(f32), Orta(f32), Teker(i32, bool), Pencereler, One, Fitil, FitilGeldi, FitilOyna(usize), Haber, HaberTik((f32, f32)), HaberFare(Option<(f32, f32)>), Kalan, SesHalka, Zil, ZilDegisti, Sahne, SahneGeldi, Tepsi, Isik, Rakam, Uyari(isize), Saat, Bak, Ekranlar, Yer, Gezgin, OnAc, OnKapat, Kenar, In, Baslat, Hazir, Ayar, Sabit, AyarKapat, Isci, Yapis, AyarDene(usize, i32), Ses(bool), Ag, Pil, Klavye, Pano, Panel(isize, P) }

pub const T_SAAT: usize = 1;
pub const T_PENCERE: usize = 2;
pub const T_BAK: usize = 3;
pub const T_ONAC: usize = 5;
pub const T_ONKAPAT: usize = 6;
pub const T_YER: usize = 7;
pub const T_YAPIS: usize = 8;
pub const T_PANO: usize = 9;
/// inik çubuk: kenarda bekleme ve geri inme
pub const T_KENAR: usize = 10;
pub const T_IN: usize = 11;
pub const T_BAK2: usize = 12;
pub const T_HAZIR: usize = 13;
pub const T_FITIL: usize = 14;
pub const T_ISIK: usize = 15;
pub const T_RAKAM: usize = 16;
/// manzaranın sıradaki anı
pub const T_SAHNE: usize = 17;
/// tepsideki simgeler değişti; art arda gelen haberler birlikte işlenir
pub const T_TEPSI: usize = 18;
/// Alt+Tab paneli: açılma gecikmesi, sonra Alt'ın basılı kaldığına bakış
pub const T_SEKME: usize = 19;
/// ajan habercisinin balonu
pub const T_HABER: usize = 20;
/// uygulama sesinin ışığı söner
pub const T_SESH: usize = 21;
/// yeni bildirim var mı
pub const T_ZIL: usize = 22;
/// tepsi simgesinin açtığı menü duruyor mu
pub const T_MENUDE: usize = 24;
/// Simgenin üstünde bekleyen dosya, uygulamanın penceresini öne getirir
pub const T_DOSYA: usize = 26;
/// Son açık pencerelerin düzeni
pub const T_KALAN: usize = 23;
/// klavye dili değişti mi
pub const T_DIL: usize = 25;
pub const M_ISCI: u32 = WM_APP + 2;
pub const M_SES: u32 = WM_APP + 3;
pub const M_AG: u32 = WM_APP + 4;
/// Windows tuşu
pub const M_BASLAT: u32 = WM_APP + 5;
/// öbür ekranın çubuğundan: ayar değişti, sabitlenenler değişti, ayar penceresi orada açıldı
pub const M_AYAR: u32 = WM_APP + 6;
pub const M_SABIT: u32 = WM_APP + 7;
pub const M_AYAR_KAPAT: u32 = WM_APP + 8;
/// Fitil'in kareleri hazır
pub const M_FITIL: u32 = WM_APP + 9;
/// manzaranın resimleri hazır
pub const M_SAHNE: u32 = WM_APP + 10;
pub const M_TEPSI: u32 = WM_APP + 11;
/// Win+1…9: kaçıncı uygulama, yeni pencere mi
pub const M_SIRA: u32 = WM_APP + 12;
/// Alt+Tab, `sekme.rs`teki isteklerden biri
pub const M_SEKME: u32 = WM_APP + 13;
/// Claude'un oturumlarında değişiklik var
pub const M_AJAN: u32 = WM_APP + 15;
/// zil yandı ya da söndü
pub const M_ZIL: u32 = WM_APP + 16;
/// pil ya da güç kaynağı değişti
pub const M_PIL: u32 = WM_APP + 17;

thread_local! {
    static KUYRUK: RefCell<Vec<Olay>> = const { RefCell::new(vec![]) };
    static GIRDI: Cell<isize> = const { Cell::new(0) };
    static YAPIS: Cell<bool> = const { Cell::new(false) };
    static KABUK: Cell<u32> = const { Cell::new(0) };
    static GEZGIN: Cell<u32> = const { Cell::new(0) };
}
pub fn it(o: Olay) {
    KUYRUK.with_borrow_mut(|k| k.push(o));
    unsafe { let _ = PostMessageW(Some(girdi()), WM_APP, WPARAM(0), LPARAM(0)); }
}
pub fn al() -> Vec<Olay> { KUYRUK.take() }
pub fn girdi() -> HWND { HWND(GIRDI.get() as _) }
pub fn kur(h: HWND) {
    GIRDI.set(h.0 as isize);
    unsafe {
        KABUK.set(RegisterWindowMessageW(w!("SHELLHOOK")));
        GEZGIN.set(RegisterWindowMessageW(w!("TaskbarCreated")));
    }
}
pub fn sayac(k: usize, ms: u32) { unsafe { if ms == 0 { let _ = KillTimer(Some(girdi()), k); } else { SetTimer(Some(girdi()), k, ms, None); } } }

/// Yalnız deneme: olaylar gönderilen mesajlarla gelir, gerçek fareye bakılmaz.
pub static DENEME: AtomicBool = AtomicBool::new(false);

fn izle(h: HWND) {
    if DENEME.load(Relaxed) { return; }
    let mut t = TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: h, dwHoverTime: 0 };
    unsafe { let _ = TrackMouseEvent(&mut t); }
}
fn xy(lp: LPARAM) -> (f32, f32) { ((lp.0 & 0xffff) as i16 as f32, ((lp.0 >> 16) & 0xffff) as i16 as f32) }
fn ok() -> LRESULT { unsafe { SetCursor(LoadCursorW(None, IDC_ARROW).ok()); } LRESULT(1) }

pub unsafe extern "system" fn cubuk_proc(h: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let x = xy(lp).0;
    match m {
        WM_MOUSEMOVE => { izle(h); it(Olay::Fare(x)) }
        WM_MOUSELEAVE => it(Olay::Cikti),
        // sürüklenen simge çubuktan taşsa da bırakılmaz
        WM_LBUTTONDOWN => { if !DENEME.load(Relaxed) { unsafe { SetCapture(h); } } it(Olay::Bas(x)) }
        WM_LBUTTONUP => { it(Olay::Birak(x, wp.0 & 4 != 0, wp.0 & 8 != 0)); unsafe { let _ = ReleaseCapture(); } }
        WM_CAPTURECHANGED => it(Olay::Koptu),
        WM_RBUTTONUP => it(Olay::Sag(x)),
        WM_MBUTTONUP => it(Olay::Orta(x)),
        WM_MOUSEWHEEL => it(Olay::Teker(((wp.0 >> 16) & 0xffff) as i16 as i32, wp.0 & 8 != 0)),
        WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
        WM_SETCURSOR => return ok(),
        WM_TIMER => {
            if wp.0 != T_BAK { sayac(wp.0, 0); }
            match wp.0 { T_DOSYA => it(Olay::DosyaOne), T_DIL => it(Olay::Klavye), T_FITIL => it(Olay::Fitil), T_ISIK => it(Olay::Isik), T_RAKAM => it(Olay::Rakam), T_SAHNE => it(Olay::Sahne), T_TEPSI => it(Olay::Tepsi), T_SEKME => it(Olay::SekmeBak), T_HABER => it(Olay::Haber), T_SESH => it(Olay::SesHalka), T_ZIL => it(Olay::Zil), T_MENUDE => it(Olay::Menude), T_KALAN => it(Olay::Kalan), T_SAAT => it(Olay::Saat), T_PENCERE => it(Olay::Pencereler), T_BAK | T_BAK2 => it(Olay::Bak), T_ONAC => it(Olay::OnAc), T_ONKAPAT => it(Olay::OnKapat), T_KENAR => it(Olay::Kenar), T_IN => it(Olay::In), T_HAZIR => it(Olay::Hazir), T_YER => it(Olay::Yer), T_PANO => it(Olay::Pano), T_YAPIS => { YAPIS.set(false); it(Olay::Yapis) } _ => {} }
        }
        // gezgin pencere alanını kendine göre yeniden yazdı
        WM_SETTINGCHANGE if wp.0 == SPI_SETWORKAREA.0 as usize => sayac(T_BAK2, 40),
        WM_SIZE if wp.0 == SIZE_MINIMIZED as usize => sayac(T_BAK2, 40),
        WM_DISPLAYCHANGE => it(Olay::Ekranlar),
        WM_DPICHANGED => it(Olay::Yer),
        // dışarıdan kapatılınca (Görev Yöneticisi) yarım kalmasın: hangi çubuğa gelirse gelsin hepsi kapanır
        WM_CLOSE if crate::ekran::yan_mi(h) => crate::ekran::anaya(WM_CLOSE),
        // ENDSESSION'dan sonra sırayı işleyecek zaman kalmayabilir.
        WM_QUERYENDSESSION => { crate::cubuk::kalan::dondur(); return LRESULT(1); }
        WM_ENDSESSION => crate::cubuk::kalan::oturum_bitti(wp.0 != 0),
        WM_DESTROY => unsafe { let _ = windows::Win32::System::Ole::RevokeDragDrop(h); PostQuitMessage(0) },
        M_ISCI => it(Olay::Isci),
        M_SES => it(Olay::Ses(wp.0 == 1)),
        M_AG => it(Olay::Ag),
        M_BASLAT => it(Olay::Baslat),
        M_SIRA => it(Olay::Sira(wp.0, lp.0 != 0)),
        M_SEKME => it(Olay::Sekme(wp.0)),
        M_AYAR => it(Olay::Ayar),
        M_SABIT => it(Olay::Sabit),
        M_AYAR_KAPAT => it(Olay::AyarKapat),
        // yalnız deneme: ayar sayfasındaki değişikliğin aynısı
        m if m == WM_APP + 14 => if DENEME.load(Relaxed) { it(Olay::AyarDene(wp.0, lp.0 as i32)) },
        // yalnız deneme: istenen gösteriyi hemen başlatır
        M_FITIL if wp.0 != 0 => if DENEME.load(Relaxed) { it(Olay::FitilOyna(wp.0)) },
        M_FITIL => it(Olay::FitilGeldi),
        M_SAHNE if wp.0 != 0 => if DENEME.load(Relaxed) { it(Olay::Sahne) },
        M_SAHNE => it(Olay::SahneGeldi),
        M_TEPSI => sayac(T_TEPSI, 90),
        M_AJAN => it(Olay::Haber),
        M_ZIL => it(Olay::ZilDegisti),
        M_PIL => it(Olay::Pil),
        m if m == KABUK.get() && m != 0 => match wp.0 as u32 & 0xffff {
            1 | 2 | 6 | 13 => sayac(T_PENCERE, 60),
            4 | 0x8004 => it(Olay::One),
            0x8006 => it(Olay::Uyari(lp.0)),
            // öndeki pencerenin klavye dili değişti
            8 => sayac(T_DIL, 30),
            _ => {}
        },
        m if m == GEZGIN.get() && m != 0 => it(Olay::Gezgin),
        _ => return unsafe { DefWindowProcW(h, m, wp, lp) },
    }
    LRESULT(0)
}

thread_local! { static SON_YER: Cell<(i32, i32)> = const { Cell::new((i32::MIN, 0)) }; }
/// Fare son bakıştan beri yer değiştirdi mi?
pub fn kimildadi() -> bool {
    let mut p = POINT::default();
    unsafe { let _ = GetCursorPos(&mut p); }
    SON_YER.replace((p.x, p.y)) != (p.x, p.y) || DENEME.load(Relaxed)
}

thread_local! { static BASILI: Cell<isize> = const { Cell::new(0) }; }
pub unsafe extern "system" fn panel_proc(h: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let (x, y) = xy(lp);
    let i = |p| { it(Olay::Panel(h.0 as isize, p)); LRESULT(0) };
    match m {
        // panel duran farenin altında açılınca seçim oraya kaymasın
        WM_MOUSEMOVE => { izle(h); if kimildadi() { i(P::Fare(x, y)) } else { LRESULT(0) } }
        WM_MOUSELEAVE => i(P::Cikti),
        // fare basılıyken dışarı taşsa da kaydırıcı bırakmaz
        WM_LBUTTONDOWN => { unsafe { SetCapture(h); } BASILI.set(h.0 as isize); i(P::Bas(x, y)) }
        WM_LBUTTONUP => { BASILI.set(0); unsafe { let _ = ReleaseCapture(); } i(P::Birak(x, y)) }
        // fare elinden alındı (Alt+Tab, kilit ekranı): sürükleme yarım kalmaz. Fareyi alan başka pencereyse onunkine dokunulmaz.
        WM_CAPTURECHANGED | WM_CANCELMODE if BASILI.get() == h.0 as isize => {
            BASILI.set(0);
            unsafe { if m == WM_CANCELMODE && GetCapture() == h { let _ = ReleaseCapture(); } }
            i(P::Vazgec)
        }
        WM_RBUTTONUP => i(P::Sag(x, y)),
        WM_MBUTTONUP => i(P::Orta(x, y)),
        WM_MOUSEWHEEL => i(P::Teker(((wp.0 >> 16) & 0xffff) as i16 as i32)),
        WM_CHAR => i(P::Harf(char::from_u32(wp.0 as u32).unwrap_or('\0'))),
        WM_KEYDOWN if lp.0 & (1 << 30) != 0 && matches!(VIRTUAL_KEY(wp.0 as u16), VK_RETURN | VK_SPACE) => i(P::Tekrar(wp.0 as u16)),
        WM_KEYDOWN => i(P::Tus(wp.0 as u16)),
        WM_ACTIVATE if wp.0 & 0xffff == 0 => if DENEME.load(Relaxed) && unsafe { FindWindowW(None, w!("odak-deneme")) }.is_err() { LRESULT(0) } else { i(P::Pasif) },
        WM_ACTIVATE => i(P::Aktif),
        WM_SETCURSOR => ok(),
        WM_CLOSE => i(P::Kapat),
        // kapanış geçişi bitti
        WM_TIMER => unsafe { let _ = KillTimer(Some(h), wp.0); let _ = ShowWindow(h, SW_HIDE); LRESULT(0) },
        _ => unsafe { DefWindowProcW(h, m, wp, lp) },
    }
}
/// Haber balonunun tıklaması
pub unsafe extern "system" fn haber_proc(h: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match m {
        WM_MOUSEMOVE => { izle(h); it(Olay::HaberFare(Some(xy(lp)))); LRESULT(0) }
        WM_MOUSELEAVE => { it(Olay::HaberFare(None)); LRESULT(0) }
        WM_LBUTTONUP => { it(Olay::HaberTik(xy(lp))); LRESULT(0) }
        WM_MOUSEACTIVATE => LRESULT(MA_NOACTIVATE as isize),
        WM_SETCURSOR => unsafe { SetCursor(LoadCursorW(None, IDC_HAND).ok()); LRESULT(1) },
        _ => unsafe { DefWindowProcW(h, m, wp, lp) },
    }
}
/// Çubuğun çizildiği pencere: yalnız simge durumuna indirildiğini haber verir
pub unsafe extern "system" fn gorsel_proc(h: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if m == WM_SIZE && wp.0 == SIZE_MINIMIZED as usize { sayac(T_BAK2, 40); }
    unsafe { DefWindowProcW(h, m, wp, lp) }
}
pub unsafe extern "system" fn bos_proc(h: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT { unsafe { DefWindowProcW(h, m, wp, lp) } }

pub unsafe extern "system" fn kanca(_: HWINEVENTHOOK, e: u32, h: HWND, o: i32, _: i32, _: u32, _: u32) {
    match e {
        EVENT_SYSTEM_FOREGROUND => it(Olay::One),
        EVENT_OBJECT_SHOW | EVENT_OBJECT_HIDE => if o == 0 && guvence::cubuklar().contains(&h) { it(Olay::Bak) },
        // öndeki pencere taşınıyor veya büyüyor: saniyede en çok 25 kez bakılır
        EVENT_OBJECT_LOCATIONCHANGE => if o == 0 && unsafe { GetAncestor(h, GA_ROOT) } == h && !YAPIS.replace(true) { sayac(T_YAPIS, 40) },
        _ => if o == 0 { sayac(T_PENCERE, 60) },
    }
}
