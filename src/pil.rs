use windows::Win32::Foundation::*;
use windows::Win32::System::Power::*;
use windows::Win32::System::SystemServices::{GUID_ACDC_POWER_SOURCE, GUID_BATTERY_PERCENTAGE_REMAINING};
use windows::Win32::UI::Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass};
use windows::Win32::UI::WindowsAndMessaging::*;

#[derive(Clone)]
pub struct Pil {
    pub yuzde: u8,
    pub sarjda: bool,
    pub takili: bool,
    pub kalan_dk: Option<u32>,
}

fn durum(k: SYSTEM_POWER_CAPABILITIES, s: SYSTEM_POWER_STATUS) -> Option<Pil> {
    // Kısa süreli güç kaynağı UPS'tir. 255 bilinmiyor demek.
    if !k.SystemBatteriesPresent || k.BatteriesAreShortTerm || s.BatteryFlag & 128 != 0 || s.BatteryLifePercent > 100 {
        return None;
    }
    Some(Pil {
        yuzde: s.BatteryLifePercent,
        sarjda: s.BatteryFlag & 8 != 0,
        takili: s.ACLineStatus == 1,
        kalan_dk: (s.ACLineStatus == 0 && s.BatteryLifeTime != u32::MAX).then_some(s.BatteryLifeTime / 60),
    })
}

pub fn oku() -> Option<Pil> {
    let mut k = SYSTEM_POWER_CAPABILITIES::default();
    let mut s = SYSTEM_POWER_STATUS::default();
    unsafe {
        GetSystemPowerStatus(&mut s).ok()?;
        if s.BatteryFlag & 128 != 0 || !GetPwrCapabilities(&mut k) { return None }
    }
    durum(k, s)
}

struct Kayit(Vec<HPOWERNOTIFY>);
impl Drop for Kayit {
    fn drop(&mut self) {
        for &h in &self.0 { unsafe { let _ = UnregisterPowerSettingNotification(h); } }
    }
}

thread_local! {
    /// Dinleyen pencereler. GetWindowSubclass'a sorulmaz: comctl32'nin 5. sürümünde adıyla bulunmaz ve program hiç açılmaz.
    static DINLEYEN: std::cell::RefCell<Vec<(isize, u32)>> = const { std::cell::RefCell::new(Vec::new()) };
}

unsafe extern "system" fn bildir(h: HWND, m: u32, w: WPARAM, l: LPARAM, id: usize, veri: usize) -> LRESULT {
    unsafe {
        if m == WM_NCDESTROY {
            let _ = RemoveWindowSubclass(h, Some(bildir), id);
            drop(Box::from_raw(veri as *mut Kayit));
            DINLEYEN.with_borrow_mut(|l| l.retain(|x| *x != (h.0 as isize, id as u32)));
        } else if m == WM_POWERBROADCAST && matches!(w.0 as u32, PBT_POWERSETTINGCHANGE | PBT_APMPOWERSTATUSCHANGE | PBT_APMRESUMEAUTOMATIC) {
            let _ = PostMessageW(Some(h), id as u32, WPARAM(0), LPARAM(0));
        }
        DefSubclassProc(h, m, w, l)
    }
}

/// Pencerenin kendi iş parçacığında bir kez çağır. Kayıt pencereyle birlikte kalkar.
pub fn dinle(h: HWND, ileti: u32) {
    if ileti < WM_USER { return }
    let ben = (h.0 as isize, ileti);
    if DINLEYEN.with_borrow(|l| l.contains(&ben)) { return }
    unsafe {
        let mut k = Box::new(Kayit(Vec::new()));
        for g in [GUID_ACDC_POWER_SOURCE, GUID_BATTERY_PERCENTAGE_REMAINING] {
            if let Ok(b) = RegisterPowerSettingNotification(HANDLE(h.0), &g, DEVICE_NOTIFY_WINDOW_HANDLE) {
                k.0.push(b);
            }
        }
        let p = Box::into_raw(k);
        if SetWindowSubclass(h, Some(bildir), ileti as usize, p as usize).as_bool() {
            DINLEYEN.with_borrow_mut(|l| l.push(ben));
        } else {
            drop(Box::from_raw(p));
        }
    }
}

#[cfg(test)]
mod deneme {
    use super::*;

    #[test]
    fn prize_takili_ve_dolu() {
        let k = SYSTEM_POWER_CAPABILITIES { SystemBatteriesPresent: true, ..Default::default() };
        let mut s = SYSTEM_POWER_STATUS { ACLineStatus: 1, BatteryLifePercent: 100, ..Default::default() };
        let p = durum(k, s).unwrap();
        assert!(p.takili && !p.sarjda && p.kalan_dk.is_none());
        s.BatteryFlag = 8;
        assert!(durum(k, s).unwrap().sarjda);
        s.BatteryFlag = 128;
        assert!(durum(k, s).is_none());
    }

    #[test]
    fn ups_ve_bilinmeyen() {
        let mut k = SYSTEM_POWER_CAPABILITIES { SystemBatteriesPresent: true, BatteriesAreShortTerm: true, ..Default::default() };
        let mut s = SYSTEM_POWER_STATUS { BatteryLifePercent: 80, BatteryLifeTime: 3700, ..Default::default() };
        assert!(durum(k, s).is_none());
        k.BatteriesAreShortTerm = false;
        assert_eq!(durum(k, s).unwrap().kalan_dk, Some(61));
        s.BatteryLifeTime = u32::MAX;
        assert_eq!(durum(k, s).unwrap().kalan_dk, None);
        s.BatteryLifePercent = 255;
        assert!(durum(k, s).is_none());
    }

    #[test]
    fn inceleme_pil_sonradan_biliniyor() {
        let k = SYSTEM_POWER_CAPABILITIES { SystemBatteriesPresent: true, ..Default::default() };
        let mut s = SYSTEM_POWER_STATUS { BatteryLifePercent: 255, ..Default::default() };
        assert!(durum(k, s).is_none());
        s.BatteryLifePercent = 75;
        assert_eq!(durum(k, s).unwrap().yuzde, 75);
    }

    #[test]
    #[ignore]
    fn gercek_oku() {
        let t = std::time::Instant::now();
        let n = oku().is_some() as usize;
        println!("pil {n}, {:?}", t.elapsed());
    }
}
