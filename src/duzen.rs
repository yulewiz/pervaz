// Masanın düzeni: hangi uygulama hangi ekranda, neresinde duruyordu.
// Yalnız uygulamanın kimliği ve yeri tutulur; başlık, belge ve sekme hiçbir yere yazılmaz.
use crate::dil;
use crate::ekran::{self, Ekran};
use crate::pencereler as pen;
use std::collections::{BTreeSet, HashMap};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, Ordering::SeqCst};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::*;
use windows::Win32::Security::*;
use windows::Win32::System::Com::*;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;

/// Bir uygulamanın bir penceresinin yeri
#[derive(Clone, PartialEq, Debug)]
pub struct Yer {
    pub kimlik: String,
    /// ekranın Windows'taki adı ve pencerelere kalan alanının boyu
    pub ekran: String,
    pub alan: (i32, i32),
    /// o alanın sol üstüne göre: sol, üst, en, boy. Büyütülmüşse küçülünce alacağı yer.
    pub r: [i32; 4],
    pub buyuk: bool,
}
/// Öndeki pencereden arkadakine
pub type Duzen = Vec<Yer>;
/// Çubuğun tanıdığı uygulama: açılacak kimliği, programlarının yolları, açık pencereleri
#[derive(Clone, Debug)]
pub struct Uyg { pub kimlik: String, pub yollar: Vec<String>, pub pencereler: Vec<isize> }

/// Her satır bir yer: `kimlik|ekran|alan en|alan boy|sol|üst|en|boy|büyük`
pub fn yaz(d: &[Yer]) -> String {
    d.iter().map(|y| format!("{}|{}|{}|{}|{}|{}|{}|{}|{}\r\n", y.kimlik, y.ekran, y.alan.0, y.alan.1, y.r[0], y.r[1], y.r[2], y.r[3], y.buyuk as u8)).collect()
}
/// Bozuk satır atlanır
pub fn oku<'a>(l: impl Iterator<Item = &'a str>) -> Duzen {
    l.filter_map(|s| {
        let b: Vec<&str> = s.trim().split('|').collect();
        let [kimlik, ekran, ae, ab, x, y, en, boy, buyuk] = b[..] else { return None };
        let n = |t: &str| t.parse::<i32>().ok().filter(|v| v.unsigned_abs() < 100_000);
        let y = Yer { kimlik: kimlik.into(), ekran: ekran.into(), alan: (n(ae)?, n(ab)?), r: [n(x)?, n(y)?, n(en)?, n(boy)?], buyuk: buyuk == "1" };
        (!kimlik.is_empty() && y.alan.0 > 0 && y.alan.1 > 0 && y.r[2] > 0 && y.r[3] > 0).then_some(y)
    }).collect()
}

/// Yolda Türkçe büyük harf de olabilir
fn ayni(a: &str, b: &str) -> bool { a.eq_ignore_ascii_case(b) || a.to_lowercase() == b.to_lowercase() }
fn yolu(u: &Uyg, k: &str) -> bool { u.yollar.iter().any(|y| ayni(y, k)) }
/// Kaydedilen kimlik bunlardan hangisi? Önce kimliği, sonra programı aynı olana bakılır; programı paylaşanlardan penceresi açık olan seçilir.
fn uygulamasi(l: &[Uyg], k: &str) -> Option<usize> {
    l.iter().position(|u| ayni(&u.kimlik, k))
        .or_else(|| l.iter().position(|u| yolu(u, k) && !u.pencereler.is_empty()))
        .or_else(|| l.iter().position(|u| yolu(u, k)))
}
fn ekran_adi(e: &Ekran) -> String { String::from_utf16_lossy(&e.ad).trim_end_matches('\0').to_string() }

/// Tek başına açılınca bir işe yaramayan ya da başkasının içinde çalışan programlar
const ARACI: [&str; 19] = ["java.exe", "javaw.exe", "python.exe", "pythonw.exe", "node.exe", "cmd.exe", "powershell.exe", "pwsh.exe", "conhost.exe", "openconsole.exe", "mmc.exe", "rundll32.exe", "wscript.exe", "cscript.exe", "mshta.exe", "msiexec.exe", "dllhost.exe", "explorer.exe", "taskmgr.exe"];
/// Bu kimlikle bir gün sonra da aynı uygulama açılır mı?
fn acilir(k: &str) -> bool {
    static BELLEK: Mutex<Option<HashMap<String, bool>>> = Mutex::new(None);
    if k.is_empty() || k.contains('|') || k.contains("://") || k.eq_ignore_ascii_case("Microsoft.Windows.Explorer") { return false; }
    let mut b = BELLEK.lock().unwrap_or_else(|e| e.into_inner());
    *b.get_or_insert_default().entry(k.into()).or_insert_with(|| if k.contains(":\\") { yol_acilir(k) && std::path::Path::new(k).is_file() } else { pen::ad(k).is_some() })
}
fn yol_acilir(y: &str) -> bool {
    let y = y.to_lowercase();
    let d = y.rsplit('\\').next().unwrap_or("");
    d.ends_with(".exe") && !ARACI.contains(&d) && !y.contains("\\temp\\") && !y.contains("\\windows\\installer\\") && !["setup", "install", "unins"].iter().any(|s| d.contains(s))
}
/// Yönetici olarak açılmış ya da yetkisi okunamayan program: yerini değiştiremeyiz, bir daha aynı biçimde de açamayız.
fn yukseltilmis(pid: u32) -> bool {
    unsafe {
        let Ok(p) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else { return true };
        let mut t = HANDLE::default();
        let mut y = TOKEN_ELEVATION::default();
        let mut n = 0;
        let oldu = OpenProcessToken(p, TOKEN_QUERY, &mut t).is_ok();
        let okundu = oldu && GetTokenInformation(t, TokenElevation, Some(&mut y as *mut _ as _), size_of::<TOKEN_ELEVATION>() as u32, &mut n).is_ok();
        if oldu { let _ = CloseHandle(t); }
        let _ = CloseHandle(p);
        !okundu || y.TokenIsElevated != 0
    }
}
/// Bütün üst pencereler, öndekinden arkadakine
fn sira() -> Vec<isize> {
    unsafe extern "system" fn topla(h: HWND, l: LPARAM) -> windows::core::BOOL {
        unsafe { (*(l.0 as *mut Vec<isize>)).push(h.0 as isize) };
        true.into()
    }
    let mut l: Vec<isize> = vec![];
    unsafe { let _ = EnumWindows(Some(topla), LPARAM(&mut l as *mut _ as isize)); }
    l
}
fn kutu(h: isize) -> Option<RECT> { let mut r = RECT::default(); unsafe { GetWindowRect(pen::hw(h), &mut r) }.is_ok().then_some(r) }
fn olcu(r: &RECT) -> (i32, i32) { (r.right - r.left, r.bottom - r.top) }
fn yerlesim(h: isize) -> Option<WINDOWPLACEMENT> {
    let mut y = WINDOWPLACEMENT { length: size_of::<WINDOWPLACEMENT>() as u32, ..Default::default() };
    unsafe { GetWindowPlacement(pen::hw(h), &mut y) }.is_ok().then_some(y)
}
/// Film ya da oyun gibi ekranın tamamını kaplamış
fn tam(h: isize, e: &Ekran) -> bool {
    let basliksiz = unsafe { GetWindowLongPtrW(pen::hw(h), GWL_STYLE) } as u32 & WS_CAPTION.0 != WS_CAPTION.0;
    kutu(h).is_some_and(|r| r.left <= e.r.left && r.top <= e.r.top && r.right >= e.r.right && r.bottom >= e.r.bottom) && (basliksiz || !unsafe { IsZoomed(pen::hw(h)) }.as_bool())
}
/// Büyütülmüş pencerenin küçülünce alacağı yer. Başka ekranda kalmışsa bu ekranın ortasında bir yer verilir.
fn kucugu(h: isize, e: &Ekran) -> Option<RECT> {
    let n = yerlesim(h)?.rcNormalPosition;
    // Windows bu yeri çalışma alanının köşesinden sayar
    let (x, y) = (e.alan.left - e.r.left, e.alan.top - e.r.top);
    let r = RECT { left: n.left + x, top: n.top + y, right: n.right + x, bottom: n.bottom + y };
    let (ox, oy) = ((r.left + r.right) / 2, (r.top + r.bottom) / 2);
    if ox >= e.r.left && ox < e.r.right && oy >= e.r.top && oy < e.r.bottom { return Some(r); }
    let (en, boy) = olcu(&e.alan);
    Some(RECT { left: e.alan.left + en / 8, top: e.alan.top + boy / 8, right: e.alan.right - en / 8, bottom: e.alan.bottom - boy / 8 })
}
/// Pencerenin yeri. Tam ekran olan pencere düzene girmez.
fn yeri(h: isize, kimlik: &str, l: &[Ekran]) -> Option<Yer> {
    let mon = ekran::penceresinin(pen::hw(h));
    let e = l.iter().find(|e| e.mon == mon)?;
    if tam(h, e) { return None; }
    let buyuk = unsafe { IsZoomed(pen::hw(h)) }.as_bool();
    let r = if buyuk { kucugu(h, e)? } else { kutu(h)? };
    let ((en, boy), (pe, pb)) = (olcu(&e.alan), olcu(&r));
    (en > 0 && boy > 0 && pe > 0 && pb > 0).then(|| Yer { kimlik: kimlik.into(), ekran: ekran_adi(e), alan: (en, boy), r: [r.left - e.alan.left, r.top - e.alan.top, pe, pb], buyuk })
}

/// Pencerelerin bir andaki yeri. Çekmesi kısa sürer; kimin ne olduğuna sonra, işçinin yolunda bakılır.
pub struct Cekim { l: Vec<Uyg>, p: Vec<(usize, String, Yer)> }
pub fn cek(l: Vec<Uyg>) -> Cekim {
    let ekranlar = ekran::hepsi();
    // program bu arada kapanabilir: yolu da o an alınır
    let mut yollar: HashMap<u32, Option<String>> = HashMap::new();
    let p = sira().into_iter().filter_map(|h| {
        let i = l.iter().position(|u| u.pencereler.contains(&h))?;
        if unsafe { IsIconic(pen::hw(h)) }.as_bool() || pen::sinif(pen::hw(h)) == "CabinetWClass" { return None; }
        let mut pid = 0;
        unsafe { GetWindowThreadProcessId(pen::hw(h), Some(&mut pid)); }
        if pid == std::process::id() { return None; }
        let yol = yollar.entry(pid).or_insert_with(|| (!yukseltilmis(pid)).then(|| pen::surec(pid).0)).clone()?;
        Some((i, yol, yeri(h, "", &ekranlar)?))
    }).collect();
    Cekim { l, p }
}
impl Cekim {
    /// Klasörler, oyunlar, küçültülmüş ve yönetici olarak açılmış pencereler düzene girmez.
    pub fn duzen(self) -> Duzen {
        let mut d: Duzen = vec![];
        for (i, yol, y) in self.p {
            let u = &self.l[i];
            if crate::tani::oyun(&yol) { continue; }
            // Çubuktaki kimliği Windows tanımıyorsa programın kendisi tutulur. Programı başka uygulama da kullanıyorsa hangisi olduğu bilinemez.
            let k = if acilir(&u.kimlik) { &u.kimlik } else if acilir(&yol) && self.l.iter().filter(|u| yolu(u, &yol)).count() <= 1 { &yol } else { continue };
            if d.iter().filter(|y| y.kimlik == *k).count() < 4 { d.push(Yer { kimlik: k.clone(), ..y }); }
        }
        d
    }
}
/// Şu an açık pencerelerin düzeni
#[cfg(test)]
pub fn topla(l: &[Uyg]) -> Duzen { cek(l.to_vec()).duzen() }
/// Kapanırken alınan son kayıt. Yavaş bir sürücü kapanışı bekletmesin: süresinde gelmezse dakikalık kayıt kalır.
pub fn son_kez(l: Vec<Uyg>) -> Option<Duzen> {
    let (c, (ver, al)) = (cek(l), std::sync::mpsc::channel());
    std::thread::spawn(move || {
        let Ok(_com) = crate::com::Com::basla(COINIT_MULTITHREADED) else { return };
        let _ = ver.send(c.duzen());
    });
    al.recv_timeout(Duration::from_millis(700)).ok()
}
/// Düzenin, uygulaması şu an hiç açık olmayan yerleri
pub fn eksik(d: &[Yer], l: &[Uyg]) -> Duzen { d.iter().filter(|y| uygulamasi(l, &y.kimlik).is_none_or(|i| l[i].pencereler.is_empty())).cloned().collect() }
/// Düzendeki uygulamalar, her biri bir kez, öndeki önce
pub fn uygulamalar(d: &[Yer]) -> Vec<&str> {
    let mut o: Vec<&str> = vec![];
    for y in d { if !o.iter().any(|k| ayni(k, &y.kimlik)) { o.push(&y.kimlik); } }
    o
}
/// Kayıtlı yerin bu çalışma alanındaki karşılığı. Alanın boyu değişmişse oranla küçülür ya da büyür, her durumda ekranda kalır.
fn sigdir(y: &Yer, a: &RECT) -> RECT {
    let (en, boy) = olcu(a);
    let [mut x, mut t, mut pe, mut pb] = y.r;
    if (en, boy) == y.alan {
        (x, t) = tutulur((x, t), pe, (en, boy));
    } else {
        let o = |v: i32, yeni: i32, eski: i32| (v as f64 * yeni as f64 / eski as f64).round() as i32;
        (x, pe) = (o(x, en, y.alan.0), o(pe, en, y.alan.0));
        (t, pb) = (o(t, boy, y.alan.1), o(pb, boy, y.alan.1));
        // Windows'un görünmez kenar payı dışarıda kalabilir
        (pe, pb) = (pe.clamp(160, (en + 16).max(160)), pb.clamp(120, (boy + 8).max(120)));
        x = x.clamp(-8, (en + 8 - pe).max(-8));
        t = t.clamp(0, (boy + 8 - pb).max(0));
    }
    RECT { left: a.left + x, top: a.top + t, right: a.left + x + pe, bottom: a.top + t + pb }
}
/// Başlığı fareyle tutulabilecek kadar ekranda kalsın
fn tutulur((x, t): (i32, i32), pe: i32, (en, boy): (i32, i32)) -> (i32, i32) { (x.clamp((60 - pe).min(0), (en - 60).max(0)), t.clamp(-10, (boy - 40).max(0))) }
fn uzaklik(a: &RECT, b: &RECT) -> i64 { [(a.left, b.left), (a.top, b.top), (a.right, b.right), (a.bottom, b.bottom)].iter().map(|(x, y)| (*x as i64 - *y as i64).abs()).sum() }
/// Aynı uygulamanın birden çok penceresi: her yere en yakınındaki gider, böylece yerinde duranlar oynamaz. `uzagi`: kaçıncı seçenek olduğu, uzaklığı.
fn esle(yer: usize, pencere: usize, uzagi: impl Fn(usize, usize) -> (u8, i64)) -> Vec<(usize, usize)> {
    let mut l: Vec<((u8, i64), usize, usize)> = (0..yer).flat_map(|i| (0..pencere).map(move |j| (i, j))).map(|(i, j)| (uzagi(i, j), i, j)).collect();
    l.sort();
    let mut o: Vec<(usize, usize)> = vec![];
    for (_, i, j) in l { if !o.iter().any(|x| x.0 == i || x.1 == j) { o.push((i, j)); } }
    o
}
fn boylu(h: isize) -> bool { unsafe { GetWindowLongPtrW(pen::hw(h), GWL_STYLE) as u32 & WS_THICKFRAME.0 != 0 } }
fn bekle(ms: u64) { std::thread::sleep(Duration::from_millis(ms)); }

struct Hedef<'a> { e: &'a Ekran, r: RECT, buyuk: bool }
fn hedef<'a>(y: &Yer, l: &'a [Ekran]) -> Option<Hedef<'a>> {
    let e = l.iter().find(|e| ekran_adi(e) == y.ekran).or_else(|| l.iter().find(|e| e.ana))?;
    Some(Hedef { e, r: sigdir(y, &e.alan), buyuk: y.buyuk })
}
impl Hedef<'_> {
    /// Pencere buradan ne kadar uzak? Küçültülmüş olan en son düşünülür, `yeni` açılanlarda boyu değişmeyen de: açılış ekranı olabilir.
    fn uzagi(&self, h: isize, yeni: bool) -> (u8, i64) {
        let h_ = pen::hw(h);
        let (kucuk, buyuk) = unsafe { (IsIconic(h_).as_bool(), IsZoomed(h_).as_bool()) };
        let r = if kucuk { yerlesim(h).map(|y| y.rcNormalPosition) } else if buyuk { kucugu(h, self.e) } else { kutu(h) }.unwrap_or_default();
        let baska = if buyuk != self.buyuk { 100_000 } else if buyuk && ekran::penceresinin(h_) != self.e.mon { 50_000 } else { 0 };
        (kucuk as u8 + (yeni && !boylu(h)) as u8, baska + uzaklik(&r, &self.r))
    }
    /// Boyu değişmeyen pencere kendi boyuyla gelir, o boyla da ekranda kalır
    fn onun(&self, h: isize) -> RECT {
        let (false, Some(p)) = (boylu(h), yerlesim(h)) else { return self.r };
        let ((pe, pb), a) = (olcu(&p.rcNormalPosition), &self.e.alan);
        let (x, t) = tutulur((self.r.left - a.left, self.r.top - a.top), pe, olcu(a));
        RECT { left: a.left + x, top: a.top + t, right: a.left + x + pe, bottom: a.top + t + pb }
    }
    fn yerinde(&self, h: isize) -> bool {
        let h_ = pen::hw(h);
        if unsafe { IsIconic(h_).as_bool() || IsZoomed(h_).as_bool() != self.buyuk } { return false; }
        let r = if self.buyuk { if ekran::penceresinin(h_) != self.e.mon { return false; } kucugu(h, self.e) } else { kutu(h) };
        r.is_some_and(|r| uzaklik(&r, &self.onun(h)) <= 8)
    }
    /// Yerine götürür; sırasını değiştirmez, öne almaz. Takılmış pencereyi beklemez.
    fn koy(&self, h: isize, gecerli: &impl Fn() -> bool) {
        let h_ = pen::hw(h);
        unsafe {
            if IsHungAppWindow(h_).as_bool() || self.yerinde(h) { return; }
            let r = self.onun(h);
            if (IsIconic(h_).as_bool() || IsZoomed(h_).as_bool()) && let Some(mut p) = yerlesim(h) {
                let (x, t) = (self.e.alan.left - self.e.r.left, self.e.alan.top - self.e.r.top);
                // yerinde büyümüş duruyorsa yalnız küçülünce alacağı yer düzelir
                let kalsin = self.buyuk && IsZoomed(h_).as_bool() && ekran::penceresinin(h_) == self.e.mon;
                (p.flags, p.showCmd) = (WPF_ASYNCWINDOWPLACEMENT, if kalsin { SW_SHOWMAXIMIZED } else { SW_SHOWNOACTIVATE }.0 as u32);
                p.rcNormalPosition = RECT { left: r.left - x, top: r.top - t, right: r.right - x, bottom: r.bottom - t };
                let _ = SetWindowPlacement(h_, &p);
                if kalsin { return; }
            }
            let (en, boy) = olcu(&r);
            let _ = SetWindowPos(h_, None, r.left, r.top, en, boy, SWP_NOZORDER | SWP_NOACTIVATE | SWP_ASYNCWINDOWPOS);
            // pencere o ekrana varmadan büyütülürse eski ekranında büyür
            for _ in 0..if self.buyuk { 12 } else { 0 } {
                bekle(25);
                if !gecerli() { return; }
                if !IsIconic(h_).as_bool() && !IsZoomed(h_).as_bool() && ekran::penceresinin(h_) == self.e.mon { let _ = ShowWindowAsync(h_, SW_SHOWMAXIMIZED); return; }
            }
        }
    }
}
/// Pencereleri üst üste kayıttaki gibi dizer, ilki en öndedir. İstekler sıraya girer, tutmayan bir daha denenir.
fn diz(l: &[isize], gecerli: &impl Fn() -> bool) {
    for _ in 0..3 {
        for h in l.iter().rev() {
            if !gecerli() { return; }
            unsafe { if !IsHungAppWindow(pen::hw(*h)).as_bool() { let _ = SetWindowPos(pen::hw(*h), Some(HWND_TOP), 0, 0, 0, 0, SWP_NOACTIVATE | SWP_ASYNCWINDOWPOS | SWP_NOMOVE | SWP_NOSIZE); } }
        }
        bekle(70);
        if sira().into_iter().filter(|h| l.contains(h)).eq(l.iter().copied()) { return; }
    }
}
/// Kullanıcı bu arada başka işe geçti mi? Fareyi yalnız gezdirmek sayılmaz.
struct El { son: u32, p: POINT, degdi: bool }
impl El {
    fn oku() -> (u32, POINT, bool) {
        let (mut l, mut p) = (LASTINPUTINFO { cbSize: size_of::<LASTINPUTINFO>() as u32, dwTime: 0 }, POINT::default());
        unsafe {
            let _ = (GetLastInputInfo(&mut l), GetCursorPos(&mut p));
            (l.dwTime, p, [VK_LBUTTON, VK_RBUTTON].iter().fold(false, |a, t| GetAsyncKeyState(t.0 as i32) != 0 || a))
        }
    }
    fn yeni() -> Self { let (son, p, _) = Self::oku(); Self { son, p, degdi: false } }
    fn bak(&mut self) {
        let (son, p, tik) = Self::oku();
        self.degdi |= tik || (son != self.son && p == self.p);
        (self.son, self.p) = (son, p);
    }
}
/// Çubuktaki ve düzendeki uygulamalar, pencerelerinin o anki hâliyle
struct Masa { g: Vec<Uyg>, bellek: HashMap<isize, pen::Kimlik> }
impl Masa {
    /// Her yerin uygulaması da döner
    fn yeni(d: &[Yer], l: &[Uyg]) -> (Self, Vec<usize>) {
        let mut g = l.to_vec();
        let yer = d.iter().map(|y| uygulamasi(&g, &y.kimlik).unwrap_or_else(|| {
            let mut yollar: Vec<String> = pen::hedef_yol(&y.kimlik).into_iter().collect();
            if y.kimlik.contains(":\\") { yollar.push(y.kimlik.to_lowercase()); }
            g.push(Uyg { kimlik: y.kimlik.clone(), yollar, pencereler: vec![] });
            g.len() - 1
        })).collect();
        let mut m = Self { g, bellek: HashMap::new() };
        m.bak();
        (m, yer)
    }
    fn bak(&mut self) {
        for u in &mut self.g { u.pencereler.clear(); }
        for p in pen::listele(&mut self.bellek) {
            if let Some(i) = crate::cubuk::sahibi(self.g.iter().map(|u| (u.kimlik.as_str(), &u.yollar[..])), &p) { self.g[i].pencereler.push(p.h); }
        }
    }
}

/// Kendi yolunda yürür, çubuğu bekletmez. Kapalı uygulamaları açıp yerlerine koyar; `tasi` doğruysa açık olanları da yerine götürür.
/// Düzende olmayan pencerelere dokunmaz, hiçbir pencereyi kapatmaz. Yenisi istenince eskisi bırakır.
pub fn uygula(d: Duzen, l: Vec<Uyg>, tasi: bool) {
    static SON: AtomicU32 = AtomicU32::new(0);
    let no = SON.fetch_add(1, SeqCst) + 1;
    std::thread::spawn(move || {
        let Ok(_com) = crate::com::Com::basla(COINIT_APARTMENTTHREADED) else { return };
        yurut(&d, &l, tasi, &|| SON.load(SeqCst) == no);
    });
}
fn yurut(d: &[Yer], l: &[Uyg], tasi: bool, gecerli: &impl Fn() -> bool) {
    let ekranlar = ekran::hepsi();
    let mut el = El::yeni();
    let (mut m, yer) = Masa::yeni(d, l);
    let kapali: BTreeSet<usize> = yer.iter().copied().filter(|g| m.g[*g].pencereler.is_empty()).collect();
    // (düzendeki sırası, penceresi)
    let duran = if tasi { yerine(d, &yer, &m, &ekranlar, gecerli) } else { vec![] };
    if kapali.is_empty() { one(&duran, &mut el, gecerli); } else { ac(d, &yer, &kapali, &mut m, duran, &ekranlar, el, gecerli); }
}
/// Kayıtta önde olanı öne geçirir. Kullanıcı bu arada başka işe geçtiyse araya girilmez.
fn one(l: &[(usize, isize)], el: &mut El, gecerli: &impl Fn() -> bool) {
    el.bak();
    if el.degdi || l.is_empty() { return; }
    diz(&l.iter().map(|x| x.1).collect::<Vec<_>>(), gecerli);
    el.bak();
    if el.degdi || !gecerli() { return; }
    pen::one_getir(l[0].1);
    // öne almak da girdi sayılır
    *el = El::yeni();
}
/// Bu uygulamanın düzendeki yerleri
fn yerleri<'a>(d: &[Yer], yer: &[usize], g: usize, ekranlar: &'a [Ekran]) -> Vec<(usize, Hedef<'a>)> {
    d.iter().enumerate().filter(|(i, _)| yer[*i] == g).filter_map(|(i, y)| Some((i, hedef(y, ekranlar)?))).collect()
}
/// Açık pencereleri yerine götürür
fn yerine(d: &[Yer], yer: &[usize], m: &Masa, ekranlar: &[Ekran], gecerli: &impl Fn() -> bool) -> Vec<(usize, isize)> {
    let mut cift: Vec<(usize, isize)> = vec![];
    for (g, u) in m.g.iter().enumerate() {
        let yerler = yerleri(d, yer, g, ekranlar);
        if yerler.is_empty() { continue; }
        // tam ekran izlenen film bozulmaz
        let p: Vec<isize> = u.pencereler.iter().copied().filter(|h| { let mon = ekran::penceresinin(pen::hw(*h)); !ekranlar.iter().any(|e| e.mon == mon && tam(*h, e)) }).collect();
        cift.extend(esle(yerler.len(), p.len(), |i, j| yerler[i].1.uzagi(p[j], false)).into_iter().map(|(i, j)| (yerler[i].0, p[j])));
    }
    cift.sort();
    // başka ölçekteki ekrana geçen pencere boyunu kendisi de değiştirir, bir kez daha bakılır
    for tur in 0..2 {
        for (i, h) in &cift {
            if !gecerli() { return cift; }
            if let Some(y) = hedef(&d[*i], ekranlar) { y.koy(*h, gecerli); }
        }
        if tur == 0 { bekle(240); }
    }
    cift
}
/// Uygulamayı açar. Az önce açılmış, penceresi daha gelmemiş olanı bir daha açmaz.
fn baslat(k: &str) -> bool {
    let k_ = k.to_lowercase();
    {
        let mut l = ACILAN.lock().unwrap_or_else(|e| e.into_inner());
        l.retain(|a| a.1.elapsed() < SURE);
        if l.iter().any(|a| a.0 == k_) { return true; }
        l.push((k_, Instant::now()));
    }
    let oldu = pen::baslat_bekle(k);
    if !oldu { acildi(k); }
    oldu
}
fn acildi(k: &str) { let k = k.to_lowercase(); ACILAN.lock().unwrap_or_else(|e| e.into_inner()).retain(|a| a.0 != k); }
static ACILAN: Mutex<Vec<(String, Instant)>> = Mutex::new(vec![]);
/// Uygulamaların penceresi en çok bu kadar beklenir
const SURE: Duration = Duration::from_secs(25);

/// Kapalı uygulamaları açar, pencereleri geldikçe yerine koyar. `duran`: zaten açık olup yerine gidenler.
#[allow(clippy::too_many_arguments)]
fn ac(d: &[Yer], yer: &[usize], kapali: &BTreeSet<usize>, m: &mut Masa, duran: Vec<(usize, isize)>, ekranlar: &[Ekran], mut el: El, gecerli: &impl Fn() -> bool) {
    struct Gelen { g: usize, i: usize, h: isize, asil: bool, ne: Instant, koyuldu: u8 }
    el.bak();
    if !duran.is_empty() && !el.degdi { diz(&duran.iter().map(|x| x.1).collect::<Vec<_>>(), gecerli); }
    // öndeki en son açılır
    let mut sirali: Vec<usize> = kapali.iter().copied().collect();
    sirali.sort_by_key(|g| std::cmp::Reverse(yer.iter().position(|x| x == g)));
    let mut izle: Vec<usize> = vec![];
    for g in sirali {
        if !gecerli() { return; }
        if baslat(&d[yer.iter().position(|x| *x == g).unwrap()].kimlik) { izle.push(g); }
        el.bak();
        bekle(150);
    }
    let mut l: Vec<Gelen> = vec![];
    // yerlere dağıtılan pencereler; yenisi gelince ya da biri kapanınca yeniden bakılır
    let mut bilinen: HashMap<usize, BTreeSet<isize>> = HashMap::new();
    let mut dizili: Vec<(usize, isize)> = vec![];
    let (bas, mut son) = (Instant::now(), Instant::now());
    while !izle.is_empty() && bas.elapsed() < SURE {
        bekle(200);
        if !gecerli() { return; }
        el.bak();
        m.bak();
        for g in &izle {
            let simdiki: BTreeSet<isize> = m.g[*g].pencereler.iter().copied().collect();
            if bilinen.get(g).is_some_and(|b| *b == simdiki) || (simdiki.is_empty() && !bilinen.contains_key(g)) { continue; }
            son = Instant::now();
            // Açılış ekranı da pencere sayılır ama boyu değişmez: asıl pencere gelince yer onundur.
            let (yerler, p) = (yerleri(d, yer, *g, ekranlar), simdiki.iter().copied().collect::<Vec<_>>());
            let cift: Vec<(usize, isize)> = esle(yerler.len(), p.len(), |i, j| yerler[i].1.uzagi(p[j], true)).into_iter().map(|(i, j)| (yerler[i].0, p[j])).collect();
            // asıl penceresi görülüp kapatılan uygulama yeniden açılabilir
            for q in l.iter().filter(|q| q.g == *g && q.asil && !simdiki.contains(&q.h)) { acildi(&d[q.i].kimlik); }
            l.retain(|q| q.g != *g || cift.contains(&(q.i, q.h)));
            for (i, h) in cift { if !l.iter().any(|q| (q.i, q.h) == (i, h)) { l.push(Gelen { g: *g, i, h, asil: boylu(h), ne: Instant::now(), koyuldu: 0 }); } }
            bilinen.insert(*g, simdiki);
        }
        for q in &mut l {
            if q.koyuldu == 2 {
                // Yerleşti, artık yeniden açılabilir. Boyu değişmeyen pencere açılış ekranı olabilir, biraz daha beklenir.
                if boylu(q.h) || q.ne.elapsed() > Duration::from_secs(4) { acildi(&d[q.i].kimlik); }
                continue;
            }
            // kendi eski yerini hatırlayan program pencereyi gösterdikten sonra da oynatabilir: bir kez daha bakılır
            if q.ne.elapsed() < Duration::from_millis([300, 700][q.koyuldu as usize]) { continue; }
            // elde pencere varken beklenir
            if unsafe { GetAsyncKeyState(VK_LBUTTON.0 as i32) } < 0 { continue; }
            if !gecerli() { return; }
            if let Some(y) = hedef(&d[q.i], ekranlar) { y.koy(q.h, gecerli); }
            (q.koyuldu, q.ne, son) = (q.koyuldu + 1, Instant::now(), Instant::now());
        }
        let bekleyen = izle.iter().any(|g| !l.iter().any(|q| q.g == *g));
        if l.iter().any(|q| q.koyuldu == 0) || (bekleyen && bas.elapsed() < Duration::from_secs(12)) { continue; }
        let mut sirasi: Vec<(usize, isize)> = duran.iter().copied().chain(l.iter().map(|q| (q.i, q.h))).collect();
        sirasi.sort();
        if sirasi != dizili { one(&sirasi, &mut el, gecerli); dizili = sirasi; }
        // penceresi gelmeyen yer kaldıysa ya da gelen açılış ekranı olabilirse süre dolana kadar bakılır
        let eksik = bekleyen || yer.iter().filter(|g| izle.contains(g)).count() > l.len() || l.iter().any(|q| !boylu(q.h));
        if !eksik && l.iter().all(|q| q.koyuldu == 2) && son.elapsed() > Duration::from_secs(5) { break; }
    }
    if dizili.is_empty() { one(&duran, &mut el, gecerli); }
}

// ---------- kayıtlı düzenler ----------
pub const YUVA: usize = 3;
pub type Kayitlar = [Duzen; YUVA];
fn yol() -> Option<std::path::PathBuf> { std::env::current_exe().ok().map(|e| e.with_file_name("duzenler.txt")) }
/// `#1` satırının altında birinci düzenin yerleri. Program yolunda da # olabilir, yalnız tek başına duran başlıktır.
fn coz(t: &str) -> Kayitlar {
    let mut k = Kayitlar::default();
    let mut i = None;
    for s in t.lines() {
        if let Some(n) = s.trim().strip_prefix('#').and_then(|n| n.parse::<usize>().ok()) { i = (1..=YUVA).contains(&n).then(|| n - 1); }
        else if let Some(i) = i { k[i].extend(oku(std::iter::once(s))); }
    }
    k
}
fn metin(k: &Kayitlar) -> String { k.iter().enumerate().filter(|(_, d)| !d.is_empty()).map(|(i, d)| format!("#{}\r\n{}", i + 1, yaz(d))).collect() }
fn dosyadan() -> std::io::Result<Kayitlar> {
    let Some(y) = yol() else { return Ok(Default::default()) };
    match std::fs::read_to_string(y) { Ok(t) => Ok(coz(&t)), Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Default::default()), Err(e) => Err(e) }
}
/// Ekrandaki kart eskiyse (öbür ekrandan değiştirilmişse) dokunulmaz
fn degistir(k: &mut Kayitlar, i: usize, eski: &Duzen, d: Duzen) -> bool { k[i] == *eski && { k[i] = d; true } }

/// Başlat'ın düzenler sayfasından gelen iş; `Duzen`, kartta o an görünen düzendir. İşçinin yolunda yürür.
pub enum Istek { Oku, Kaydet(usize, Duzen, Cekim), Sil(usize, Duzen) }
/// Dosyadaki düzenler (okunamadıysa yok), uygulamaların adları, olmayan işin kartı ve sebebi
pub struct Cevap { pub kayit: Option<Kayitlar>, pub adlar: HashMap<String, String>, pub not: Option<(usize, &'static str)> }
pub fn isle(istek: Istek) -> Cevap {
    // iki ekranın çubuğu birbirinin yazdığını ezmesin
    static KILIT: Mutex<()> = Mutex::new(());
    let _k = KILIT.lock().unwrap_or_else(|e| e.into_inner());
    let mut not = None;
    let is = match istek {
        Istek::Oku => None,
        Istek::Sil(i, eski) => Some((i, eski, vec![])),
        Istek::Kaydet(i, eski, c) => { let d = c.duzen(); if d.is_empty() { not = Some((i, dil::c("Kaydedilecek pencere yok"))); None } else { Some((i, eski, d)) } }
    };
    let kayit = dosyadan().and_then(|mut k| {
        if let Some((i, eski, d)) = is && let Some(y) = yol() {
            let once = k.clone();
            if degistir(&mut k, i, &eski, d) && let Err(e) = crate::dosya_yaz(&y, &metin(&k)) {
                crate::kayit(&format!("duzen yazilamadi: {e}"));
                (k, not) = (once, Some((i, dil::c("Kaydedilemedi"))));
            }
        }
        Ok(k)
    });
    if let Err(e) = &kayit { crate::kayit(&format!("duzenler okunamadi: {e}")); }
    let kayit = kayit.ok();
    let adlar = kayit.iter().flatten().flat_map(|d| uygulamalar(d)).map(|k| (k.to_string(), ad(k))).collect();
    Cevap { kayit, adlar, not }
}
pub fn ad(k: &str) -> String {
    let a = pen::ad(k).unwrap_or_else(|| k.rsplit('\\').next().unwrap_or(k).into());
    if a.to_lowercase().ends_with(".exe") { a[..a.len() - 4].into() } else { a }
}

#[cfg(test)]
mod sinama {
    use super::*;
    fn y(k: &str, r: [i32; 4], buyuk: bool) -> Yer { Yer { kimlik: k.into(), ekran: r"\\.\DISPLAY1".into(), alan: (1920, 1032), r, buyuk } }
    fn r(l: i32, t: i32, en: i32, boy: i32) -> RECT { RECT { left: l, top: t, right: l + en, bottom: t + boy } }
    #[test]
    fn duzen_yazilir_okunur() {
        let a = vec![y("Chrome", [-7, 0, 974, 1039], false), y(r"C:\p\a.exe", [100, 50, 800, 600], true)];
        assert_eq!(oku(yaz(&a).lines()), a);
        let k: Kayitlar = [a.clone(), vec![], vec![y("x!y", [0, 0, 10, 10], false)]];
        assert_eq!(coz(&metin(&k)), k);
        // bozuk satır, bilinmeyen sayı ve yarım dosya öbürlerini bozmaz
        let t = metin(&k);
        assert_eq!(coz(&format!("cop\r\n#7\r\nbozuk\r\n{t}#2\r\nx|y|1\r\n|e|1|1|0|0|1|1|0\r\na|e|0|5|0|0|1|1|0\r\na|e|9|9|0|0|999999|1|0")), k);
        assert_eq!(coz(""), Kayitlar::default());
        // yolunda # olan program ve taşan sayı
        let k: Kayitlar = [vec![y(r"C:\C#\1.exe", [0, 0, 10, 10], false), a[0].clone()], vec![], a.clone()];
        assert_eq!(coz(&metin(&k)), k);
        assert!(oku("a|e|9|9|-2147483648|0|9|9|0".lines()).is_empty());
    }
    #[test]
    fn eski_kart_ezilmez() {
        let (a, b) = (vec![y("A", [0, 0, 9, 9], false)], vec![y("B", [0, 0, 9, 9], false)]);
        let mut k: Kayitlar = [a.clone(), vec![], vec![]];
        assert!(!degistir(&mut k, 0, &vec![], b.clone()) && k[0] == a);
        assert!(degistir(&mut k, 0, &a, b.clone()) && degistir(&mut k, 1, &vec![], a.clone()) && k == [b, a, vec![]]);
    }
    #[test]
    fn eksikler() {
        let u = |k: &str, p: &[isize]| Uyg { kimlik: k.into(), yollar: vec![r"c:\p\b.exe".into()], pencereler: p.to_vec() };
        let d = vec![y("A", [0; 4], false), y("A", [1; 4], false), y(r"C:\P\B.exe", [0; 4], false), y("C", [0; 4], false)];
        let bak = |l: &[Uyg]| eksik(&d, l).iter().map(|y| y.kimlik.clone()).collect::<Vec<_>>();
        assert_eq!(bak(&[u("a", &[5]), u("B", &[6])]), ["C"]);
        assert_eq!(bak(&[u("a", &[]), u("B", &[6])]), ["A", "A", "C"]);
        assert_eq!(uygulamalar(&d), ["A", r"C:\P\B.exe", "C"]);
        // programı ortak iki uygulama: kimliği tutan, yoksa penceresi açık olan
        let l = [u("X", &[]), u("Y", &[7]), u(r"C:\p\b.exe", &[])];
        assert_eq!((uygulamasi(&l, "y"), uygulamasi(&l[..2], r"c:\P\b.exe"), uygulamasi(&l, r"c:\P\b.exe"), uygulamasi(&l, "Z")), (Some(1), Some(1), Some(2), None));
    }
    #[test]
    fn ekrana_sigar() {
        let ana = r(0, 0, 1920, 1032);
        // aynı ekranda yarıya yaslanmış pencere kıpırdamaz, solundaki ekranda da
        assert_eq!(sigdir(&y("a", [-7, 0, 974, 1039], false), &ana), r(-7, 0, 974, 1039));
        assert_eq!(sigdir(&y("a", [10, 20, 800, 600], false), &r(-1920, 40, 1920, 1032)), r(-1910, 60, 800, 600));
        // dışarıda kalmış pencerenin başlığı tutulur
        let k = sigdir(&y("a", [5000, 3000, 800, 600], false), &ana);
        assert!(k.left <= 1860 && k.top <= 992);
        // dik ekrandan yatık ekrana, küçük ekrana, çok küçük alana
        let dik = Yer { alan: (1080, 1872), ..y("a", [0, 936, 1080, 936], false) };
        assert_eq!(sigdir(&dik, &ana), r(0, 516, 1920, 516));
        for a in [r(1920, 0, 1080, 1872), r(0, 0, 1280, 680), r(-800, -600, 800, 560), r(0, 0, 200, 150)] {
            for q in [[-7, 0, 974, 1039], [946, 0, 981, 1039], [1900, 1000, 900, 700], [-2000, -900, 300, 200], [0, 0, 1920, 1032]] {
                let k = sigdir(&y("a", q, false), &a);
                assert!(k.left >= a.left - 8 && k.top >= a.top && (k.right <= a.right + 8 || olcu(&a).0 < 160) && k.left < a.right && k.top < a.bottom, "{q:?} {a:?} {k:?}");
            }
        }
    }
    #[test]
    fn yakin_pencere_yerine() {
        let (sol, sag) = (r(0, 0, 960, 1032), r(960, 0, 960, 1032));
        // yer değiştirmezler
        let es = |y: &[RECT], p: &[(RECT, u8)]| esle(y.len(), p.len(), |i, j| (p[j].1, uzaklik(&y[i], &p[j].0)));
        assert_eq!(es(&[sol, sag], &[(sag, 0), (sol, 0)]).into_iter().collect::<BTreeSet<_>>(), [(0, 1), (1, 0)].into());
        assert_eq!(es(&[sag], &[(r(100, 100, 500, 500), 0)]), [(0, 0)]);
        assert!(es(&[], &[(sol, 0)]).is_empty() && es(&[sol], &[]).is_empty());
        // düzende olmayan pencere önde dursa da yerindeki seçilir; küçültülmüş olan sona kalır
        assert_eq!(es(&[sol], &[(sag, 0), (sol, 0)]), [(0, 1)]);
        assert_eq!(es(&[sol], &[(sol, 1), (sag, 0)]), [(0, 1)]);
        assert!(ayni(r"C:\ÇALIŞMA\A.exe", r"c:\çalişma\a.exe") && !ayni("a", "b"));
    }
    #[test]
    fn dar_pencere_ekranda_kalir() {
        let a = r(0, 0, 1920, 1032);
        let k = sigdir(&y("a", [-740, 100, 800, 600], false), &a);
        assert_eq!(tutulur((k.left, k.top), 300, olcu(&a)), (-240, 100));
    }
    #[test]
    fn hangisi_acilir() {
        assert!(yol_acilir(r"C:\Program Files\A\a.exe"));
        for k in [r"C:\j\bin\javaw.exe", r"C:\Users\u\AppData\Local\Temp\x\a.exe", r"C:\a\Setup-1.exe", r"C:\a\unins000.exe", r"C:\a\a.msc", r"C:\Windows\explorer.exe"] { assert!(!yol_acilir(k), "{k}"); }
        assert!(!acilir("") && !acilir("steam://rungameid/1") && !acilir("Microsoft.Windows.Explorer"));
    }
    /// Elle: yalnız kendi deneme pencerelerimle ekranda dener. PERVAZ_PENCERE deneme programlarının klasörü.
    #[test]
    #[ignore]
    fn canli() {
        let k = std::env::var("PERVAZ_PENCERE").unwrap();
        unsafe { let _ = windows::Win32::UI::HiDpi::SetProcessDpiAwarenessContext(windows::Win32::UI::HiDpi::DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2); let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED); }
        let yol = |a: &str| format!("{k}\\pd-{a}.exe");
        let adlar = ["bir", "iki", "acilis", "hatirlar", "sabit", "kalici", "ikiz"];
        let hepsi = || {
            let p = pen::listele(&mut HashMap::new());
            adlar.iter().map(|a| Uyg { kimlik: yol(a), yollar: vec![yol(a).to_lowercase()], pencereler: p.iter().filter(|p| p.yol.eq_ignore_ascii_case(&yol(a))).map(|p| p.h).collect() }).collect::<Vec<_>>()
        };
        struct Kapat<F: Fn() -> Vec<Uyg>>(F);
        impl<F: Fn() -> Vec<Uyg>> Drop for Kapat<F> { fn drop(&mut self) { for h in (self.0)().into_iter().flat_map(|u| u.pencereler) { unsafe { let _ = PostMessageW(Some(pen::hw(h)), WM_CLOSE, WPARAM(0), LPARAM(0)); } } } }
        let _kapat = Kapat(hepsi);
        let e = ekran::hepsi();
        let ana = e.iter().find(|e| e.ana).unwrap();
        let yan = e.iter().find(|e| !e.ana).unwrap_or(ana);
        let y = |a: &str, e: &Ekran, r: [i32; 4], buyuk| Yer { kimlik: yol(a), ekran: ekran_adi(e), alan: olcu(&e.alan), r, buyuk };
        let bak = |ne: &str, d: &[Yer]| {
            let l = hepsi();
            let olan = topla(&l);
            let mut kotu = 0;
            for y in d {
                let var = olan.iter().any(|o| o.kimlik == y.kimlik && o.ekran == y.ekran && o.buyuk == y.buyuk && (o.buyuk || (0..if y.kimlik.contains("sabit") { 2 } else { 4 }).all(|i| (o.r[i] - y.r[i]).abs() <= 2)));
                if !var { kotu += 1; println!("{ne}: {} yerinde degil, istenen {:?} {}, olan {:?}", y.kimlik.rsplit('\\').next().unwrap(), y.r, y.buyuk, olan.iter().filter(|o| o.kimlik == y.kimlik).map(|o| (&o.ekran, o.r, o.buyuk)).collect::<Vec<_>>()); }
            }
            println!("{ne}: {} yer, {kotu} yanlis, pencere {}, en ondeki {}", d.len(), olan.len(), olan.first().map_or("", |o| o.kimlik.rsplit('\\').next().unwrap()));
        };
        let calis = |d: &[Yer]| { let b = Instant::now(); yurut(d, &hepsi(), true, &|| true); println!("  {} ms", b.elapsed().as_millis()); bekle(350); };
        let baslat_ = |a: &str| { std::process::Command::new(yol(a)).spawn().unwrap(); };
        for a in ["bir", "iki"] { baslat_(a); }
        bekle(900);
        let (en, boy) = olcu(&ana.alan);
        // ikisi açık, öbürleri kapalı. Öndeki açık olan: yeni açılanlar onun arkasında kalmalı
        let d = [y("bir", ana, [-7, 0, en / 2 + 14, boy + 7], false), y("acilis", ana, [en / 2 - 7, 0, en / 2 + 14, boy + 7], false), y("iki", yan, [60, 60, 700, 500], true), y("hatirlar", yan, [90, 700, 800, 600], false), y("sabit", ana, [300, 200, 640, 480], false),
            y("kalici", ana, [900, 300, 700, 500], false), y("ikiz", yan, [20, 20, 500, 400], false), y("ikiz", ana, [120, 500, 600, 400], false)];
        calis(&d);
        bak("acilanlar", &d);
        // hepsi açık: küçültülmüş, büyütülmüş ve başka ekrandakiler geri döner
        let l = hepsi();
        for (i, s) in [(0, SW_MINIMIZE), (1, SW_RESTORE), (2, SW_SHOWMAXIMIZED), (3, SW_MINIMIZE)] { unsafe { let _ = ShowWindow(pen::hw(l[i].pencereler[0]), s); } }
        bekle(300);
        calis(&d);
        bak("geri donenler", &d);
        // düzende olmayan ikinci pencere önde dursa da kıpırdamaz
        let ilk = hepsi()[0].pencereler.clone();
        baslat_("bir");
        bekle(700);
        let yeni = *hepsi()[0].pencereler.iter().find(|h| !ilk.contains(h)).unwrap();
        unsafe { let _ = SetWindowPos(pen::hw(yeni), Some(HWND_TOP), ana.alan.left + 1000, ana.alan.top + 40, 700, 500, SWP_NOACTIVATE); }
        bekle(100);
        let once = kutu(yeni);
        calis(&d);
        bak("fazla pencere", &d);
        println!("fazla olan {}", if kutu(yeni) == once { "yerinde" } else { "OYNADI" });
        // büyütülmüş ekran değiştirir, büyütülmüşün küçülünce alacağı yer de geri gelir
        let d = [y("iki", ana, [200, 100, 900, 600], true), y("bir", yan, [40, 40, 600, 500], false), y("bir", ana, [500, 300, 700, 500], false), y("acilis", yan, [0, 0, 700, 600], true)];
        calis(&d);
        bak("iki pencereli", &d);
        let i = hepsi()[1].pencereler[0];
        unsafe { let _ = ShowWindow(pen::hw(i), SW_RESTORE); let _ = SetWindowPos(pen::hw(i), None, ana.alan.left + 700, ana.alan.top + 300, 500, 400, SWP_NOZORDER | SWP_NOACTIVATE); let _ = ShowWindow(pen::hw(i), SW_SHOWMAXIMIZED); }
        bekle(200);
        calis(&d);
        bak("ikinci kez", &d);
        println!("kucugu {:?}", topla(&hepsi()).iter().find(|o| o.kimlik.contains("iki")).map(|o| (o.buyuk, o.r)));
        // başka ekran boyunda kaydedilmiş, ekranı artık yok
        let mut q = y("hatirlar", ana, [1280, 0, 1280, 1392], false);
        (q.alan, q.ekran) = ((2560, 1392), "yok".into());
        calis(&[q]);
        println!("sigdirilan {:?}", topla(&hepsi()).iter().find(|o| o.kimlik.contains("hatirlar")).map(|o| (o.r, o.alan)));
        // çubuğun yolunda dakikada bir yürüyen iş ne kadar sürüyor (yalnız süre)
        let p = pen::listele(&mut HashMap::new());
        let l: Vec<Uyg> = p.iter().map(|p| Uyg { kimlik: p.kimlik.clone(), yollar: vec![p.yol.to_lowercase()], pencereler: vec![p.h] }).collect();
        for _ in 0..3 { let b = Instant::now(); let n = topla(&l).len(); println!("topla {n}/{} pencere {:.2} ms", l.len(), b.elapsed().as_secs_f32() * 1000.0); }
    }
}
