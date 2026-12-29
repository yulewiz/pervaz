// Güvence: çubuk çökse, kilitlense veya zorla kapatılsa da Windows'un kendi çubuğu geri gelir.
// Çubuk ile bekçi ayrı iki programdır ve birbirini izler. Windows çubuğu yalnız "görünmez" yapılır,
// hiçbir kalıcı ayar değişmez.
use crate::kayit;
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::time::Duration;
use windows::Win32::Foundation::*;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{PCWSTR, PWSTR, Result, w};

pub const GIRDI_SINIF: PCWSTR = w!("PervazGirdi");

fn sinifin(s: PCWSTR) -> Vec<HWND> {
    let mut l = vec![];
    while let Ok(h) = unsafe { FindWindowExW(None, l.last().copied(), s, None) } { l.push(h); }
    l
}
/// Simge tepsisini dinleyen kendi penceremiz de aynı sınıftandır, o sayılmaz.
fn windowsun(h: &HWND) -> bool { unsafe { GetPropW(*h, crate::tepsi::ISARET) }.is_invalid() }
pub fn cubuklar() -> Vec<HWND> { [w!("Shell_TrayWnd"), w!("Shell_SecondaryTrayWnd")].into_iter().flat_map(sinifin).filter(windowsun).collect() }

/// Bekçi yaşamıyorken gizleme yapılmaz.
static BEKCI_VAR: AtomicBool = AtomicBool::new(false);

/// Bekçi yaşıyor ve Pervaz kapanmıyor
pub fn ayakta() -> bool { BEKCI_VAR.load(SeqCst) }

pub fn ana_cubuk() -> Option<HWND> { sinifin(w!("Shell_TrayWnd")).into_iter().find(windowsun) }

pub fn gorunen_var() -> bool { cubuklar().iter().any(|h| unsafe { IsWindowVisible(*h) }.as_bool()) }
/// Yan ekrandaki Windows çubuğu
pub fn cubugu(ad: crate::ekran::Ad) -> Option<HWND> {
    let mon = crate::ekran::bul(Some(ad))?.mon;
    let ana = ana_cubuk();
    cubuklar().into_iter().find(|h| Some(*h) != ana && crate::ekran::penceresinin(*h) == mon)
}
/// Yalnız Pervaz'ın durduğu ekrandaki Windows çubuğunu gizler.
pub fn gizle(h: Option<HWND>) {
    if let Some(h) = h && BEKCI_VAR.load(SeqCst) && unsafe { IsWindowVisible(h) }.as_bool() {
        unsafe { let _ = ShowWindowAsync(h, SW_HIDE); }
    }
}
/// Pervaz kapanıyor: yan ekranın çubuğu geri gelen Windows çubuğunu yeniden gizlemesin.
pub fn kapaniyor() { BEKCI_VAR.store(false, SeqCst); }
pub fn goster(h: Option<HWND>) { if let Some(h) = h { unsafe { let _ = ShowWindowAsync(h, SW_SHOWNA); } } }

// Pencere sınıfı veya komut satırındaki PID tek başına yeterli değil.
fn pervaz(pid: u32) -> Option<HANDLE> {
    use std::os::windows::ffi::OsStringExt;
    if pid == 0 || pid == std::process::id() { return None; }
    let exe = std::env::current_exe().ok()?;
    unsafe {
        let p = OpenProcess(PROCESS_SYNCHRONIZE | PROCESS_TERMINATE | PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut b = [0u16; 32768];
        let mut n = b.len() as u32;
        if QueryFullProcessImageNameW(p, PROCESS_NAME_WIN32, PWSTR(b.as_mut_ptr()), &mut n).is_ok()
            && crate::sahip::ayni(&exe, std::path::Path::new(&std::ffi::OsString::from_wide(&b[..n as usize]))) {
            return Some(p);
        }
        let _ = CloseHandle(p);
        None
    }
}

/// Açık duran Pervaz'ı kapatır, kapanmıyorsa sonlandırır. Yoksa geri gelen Windows çubuğunu bir saniye sonra yeniden gizlerdi.
pub fn kapattir() {
    let mut l: Vec<(u32, HANDLE)> = vec![];
    unsafe {
        for h in sinifin(GIRDI_SINIF) {
            let mut pid = 0;
            GetWindowThreadProcessId(h, Some(&mut pid));
            if !l.iter().any(|x| x.0 == pid) {
                let Some(p) = pervaz(pid) else { continue };
                l.push((pid, p));
            }
            let _ = PostMessageW(Some(h), WM_CLOSE, WPARAM(0), LPARAM(0));
        }
        for (_, p) in l {
            if WaitForSingleObject(p, 6000) == WAIT_TIMEOUT { let _ = TerminateProcess(p, 9); WaitForSingleObject(p, 2000); }
            let _ = CloseHandle(p);
        }
    }
}

/// Windows çubuğu gerçekten görünene kadar dener. Gezgin yeniden başlıyorsa bekler.
pub fn geri_getir() -> bool {
    for _ in 0..60 {
        let l = cubuklar();
        if !l.is_empty() && l.iter().all(|h| unsafe { IsWindowVisible(*h).as_bool() }) {
            return true;
        }
        for h in l {
            unsafe { let _ = ShowWindowAsync(h, SW_SHOWNA); }
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    false
}

/// Büyütülmüş pencerelerin nerede biteceğini yazar. Bu yalnız çalışırken geçerlidir, kalıcı ayar değildir.
pub fn alani_yaz(r: RECT) {
    // 1: büyütülmüş pencereler yeni alana göre yeniden yerleşir. Haber gönderilmez, yoksa gezgin alanı hemen geri alır.
    // Takılan bir pencere çubuğu bekletmesin diye ayrı yolda yürür.
    std::thread::spawn(move || unsafe {
        let mut r = r;
        let _ = SystemParametersInfoW(SPI_SETWORKAREA, 1, Some(&mut r as *mut _ as _), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0));
    });
}
/// Windows'a her ekranın pencere alanını kendi çubuğuna göre yeniden hesaplatır.
pub fn alani_onar() {
    for e in crate::ekran::hepsi() { alani_onar_(e.r); }
}
pub fn alani_onar_(ana: RECT) {
    unsafe {
        let Ok(h) = CreateWindowExW(WS_EX_TOOLWINDOW, w!("Static"), None, WS_POPUP, 0, 0, 1, 1, None, None, None, None) else { return };
        let mut d = APPBARDATA { cbSize: size_of::<APPBARDATA>() as u32, hWnd: h, uEdge: ABE_BOTTOM, ..Default::default() };
        SHAppBarMessage(ABM_NEW, &mut d);
        d.rc = RECT { top: ana.bottom - 1, ..ana };
        SHAppBarMessage(ABM_QUERYPOS, &mut d);
        d.rc.top = d.rc.bottom - 1;
        SHAppBarMessage(ABM_SETPOS, &mut d);
        SHAppBarMessage(ABM_REMOVE, &mut d);
        let _ = DestroyWindow(h);
    }
}

pub fn calistir(arg: &str) -> Result<HANDLE> {
    let exe = std::env::current_exe().unwrap_or_default();
    let mut k: Vec<u16> = format!("\"{}\" {arg}", exe.display()).encode_utf16().chain([0]).collect();
    let b = STARTUPINFOW { cb: size_of::<STARTUPINFOW>() as u32, ..Default::default() };
    let mut p = PROCESS_INFORMATION::default();
    unsafe {
        CreateProcessW(None, Some(PWSTR(k.as_mut_ptr())), None, None, false, CREATE_NO_WINDOW, None, None, &b, &mut p)?;
        let _ = CloseHandle(p.hThread);
    }
    Ok(p.hProcess)
}

/// Bekçi programı: çubuğun kapanmasını ve kilitlenmesini izler.
pub fn bekci(pid: u32) {
    let Some(cubuk) = pervaz(pid) else {
        bitir("cubuk bulunamadi");
        return;
    };
    // her ekranın çubuğunun ayrı penceresi vardır, birinin kilitlenmesi yeter
    let mut cevapsiz = 0;
    loop {
        if unsafe { WaitForSingleObject(cubuk, 1500) } != WAIT_TIMEOUT {
            let neden = "cubuk kapandi";
            bitir(neden);
            return;
        }
        let mut l = sinifin(GIRDI_SINIF);
        l.retain(|h| {
            let mut sahibi = 0;
            unsafe { GetWindowThreadProcessId(*h, Some(&mut sahibi)); }
            sahibi == pid
        });
        let takildi = l.iter().any(|h| unsafe { SendMessageTimeoutW(*h, WM_NULL, WPARAM(0), LPARAM(0), SMTO_BLOCK, 1200, None).0 == 0 && IsWindow(Some(*h)).as_bool() });
        cevapsiz = if takildi { cevapsiz + 1 } else { 0 };
        if cevapsiz >= 3 {
            unsafe {
                let _ = TerminateProcess(cubuk, 9);
                WaitForSingleObject(cubuk, 3000);
            }
            bitir("cubuk kilitlendi, kapatildi");
            return;
        }
    }
}

fn bitir(neden: &str) {
    let geldi = geri_getir();
    crate::klasor::eski_haline();
    alani_onar();
    kayit(&format!("bekci: {neden}, Windows cubugu gorunuyor: {geldi}"));
}

/// Bekçi ölürse çubuk önce Windows çubuğunu geri getirir, sonra bekçiyi yeniden başlatır.
pub fn bekciyi_izle() -> Result<()> {
    let mut b = calistir(&format!("--bekci {}", std::process::id()))?.0 as usize;
    BEKCI_VAR.store(true, SeqCst);
    std::thread::spawn(move || {
        loop {
            unsafe {
                WaitForSingleObject(HANDLE(b as _), INFINITE);
                let _ = CloseHandle(HANDLE(b as _));
            }
            if !BEKCI_VAR.swap(false, SeqCst) { return; }
            kayit(&format!("cubuk: bekci kapanmis, Windows cubugu gorunuyor: {}", geri_getir()));
            alani_onar();
            std::thread::sleep(Duration::from_secs(1));
            match calistir(&format!("--bekci {}", std::process::id())) {
                Ok(h) => b = h.0 as usize,
                Err(_) => return,
            }
            BEKCI_VAR.store(true, SeqCst);
        }
    });
    Ok(())
}
