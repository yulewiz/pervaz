// Windows tuşu tek başına basılınca Pervaz'ın Başlat'ı açılır, Win+1…9 çubuktaki uygulamaları açar.
// Win+E, Win+D gibi kısayollara dokunulmaz. Alt+Tab da buradan duyulur.
// Windows'un kendi Başlat'ı Ctrl+Esc ile yine açılır.
use crate::kayit;
use std::cell::Cell;
use crate::sekme;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::SeqCst};
use windows::Win32::Foundation::*;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;

/// Kendi gönderdiğimiz tuşların izi
const IZ: usize = 0x5045_5256;
/// Hiçbir programda karşılığı olmayan tuş. Araya girince Windows, tuşu tek başına basılmış saymaz.
const BOS: VIRTUAL_KEY = VIRTUAL_KEY(0xE8);

#[derive(Clone, Copy, Default)]
struct Win { basili: bool, baska: bool, an: u32, rakam: u16, /* yutulan rakamların son basışı */ rakam_an: [u32; 9] }
/// Basılı tutulan tuş en geç bir saniyede bir kendini tekrarlar. Arası daha uzunsa bırakışı bize gelmemiştir (kilit ekranı), bu yeni bir basıştır.
fn yeni_basis(an: u32, son: u32) -> bool { an.wrapping_sub(son) > 1200 }
impl Win {
    /// Windows tuşu başka tuşa karışmadan basılıp bırakıldıysa doğru döner.
    fn olay(&mut self, tus: VIRTUAL_KEY, indi: bool, an: u32) -> bool {
        if tus != VK_LWIN && tus != VK_RWIN {
            self.baska |= indi;
            return false;
        }
        if indi {
            // basılı tutulan tuş kendini tekrarlar. Kilit ekranında yarım kalmış eski basış ise yeni basışa karışmaz.
            if !self.basili || yeni_basis(an, self.an) { self.baska = false; }
            (self.basili, self.an) = (true, an);
            return false;
        }
        let tek = self.basili && !self.baska;
        self.basili = false;
        tek
    }
    /// Bırakışı bize hiç gelmemiş tuş (kilit ekranı, yönetici penceresi) basılı sayılmasın.
    fn gercek(&mut self, basili: bool) { self.basili &= basili; }
    /// Win+1…9. Dönen: (tuş yutulsun mu, yeni basışsa kaçıncı). Ctrl ve Alt'lı olanlar Windows'undur.
    fn sira(&mut self, tus: VIRTUAL_KEY, indi: bool, ek: bool, an: u32) -> (bool, Option<usize>) {
        let n = tus.0.wrapping_sub(VK_1.0);
        if n > 8 { return (false, None); }
        let bit = 1 << n;
        if !indi { let bizim = self.rakam & bit != 0; self.rakam &= !bit; return (bizim, None); }
        if self.rakam & bit != 0 { if !yeni_basis(an, self.rakam_an[n as usize]) { self.rakam_an[n as usize] = an; return (true, None); } self.rakam &= !bit; }
        if !self.basili || ek { return (false, None); }
        self.rakam |= bit;
        self.rakam_an[n as usize] = an;
        (true, Some(n as usize + 1))
    }
}

/// Panelde başlayan basışları, panel kapansa da bırakılana dek izleriz.
/// Önceden basılmış tuşların bırakışı ise basışı alan programa gitmeli.
#[derive(Clone, Copy, Default)]
struct AltTab { aktif: bool, tab: bool, gecti: bool, yutulan: [u64; 4], son: u32 }
impl AltTab {
    fn tuttu(&self, t: VIRTUAL_KEY) -> bool {
        self.yutulan.get(t.0 as usize / 64).is_some_and(|v| v & (1 << (t.0 % 64)) != 0)
    }
    fn shift(&self) -> bool { [VK_SHIFT, VK_LSHIFT, VK_RSHIFT].into_iter().any(|k| self.tuttu(k)) }

    fn olay(&mut self, t: VIRTUAL_KEY, indi: bool, alt: bool, ctrl: bool, shift: bool, an: u32, izin: impl FnOnce() -> bool) -> (bool, Option<usize>) {
        let bizim = self.tuttu(t);
        if !indi && bizim { self.yutulan[t.0 as usize / 64] &= !(1 << (t.0 % 64)); }
        if matches!(t, VK_MENU | VK_LMENU | VK_RMENU) && !bizim && !indi {
            return (false, std::mem::take(&mut self.aktif).then_some(sekme::BITTI));
        }
        // Kilit ekranında Alt'ın bırakışı kaybolabilir.
        let bitti = self.aktif && !alt;
        if bitti { self.aktif = false; }
        let son = bitti.then_some(sekme::BITTI);
        if t == VK_TAB {
            if !indi { self.gecti = false; return (std::mem::take(&mut self.tab), son); }
            if !alt && self.tab { return (true, son); }
            if !alt || (!self.aktif && (ctrl || !izin())) { self.gecti = true; return (false, son); }
            (self.aktif, self.tab) = (true, !self.gecti);
            return (true, Some(if shift || self.shift() { sekme::GERI } else { sekme::ILERI }));
        }
        if !indi { return (bizim, son); }
        if !self.aktif {
            if bizim && yeni_basis(an, self.son) { self.yutulan[t.0 as usize / 64] &= !(1 << (t.0 % 64)); return (false, son); }
            if bizim { self.son = an; }
            return (bizim, son);
        }
        self.son = an;
        if let Some(v) = self.yutulan.get_mut(t.0 as usize / 64) { *v |= 1 << (t.0 % 64); }
        let n = match t {
            VK_ESCAPE => sekme::VAZGEC, VK_RETURN | VK_SPACE => sekme::BITTI,
            VK_LEFT => sekme::SOL, VK_RIGHT => sekme::SAG, VK_UP => sekme::YUKARI, VK_DOWN => sekme::ASAGI,
            VK_BACK => sekme::SIL, VK_DELETE if !bizim => sekme::KAPAT,
            _ if (VK_0.0..=VK_9.0).contains(&t.0) => sekme::RAKAM + (t.0 - VK_0.0) as usize,
            _ if (VK_NUMPAD0.0..=VK_NUMPAD9.0).contains(&t.0) => sekme::RAKAM + (t.0 - VK_NUMPAD0.0) as usize,
            _ => return (true, None),
        };
        if matches!(n, sekme::VAZGEC | sekme::BITTI) { self.aktif = false; }
        (true, Some(n))
    }
}

// Alttaki uygulamanın klavye düzeniyle, Alt'sız oku. 4, ölü tuş durumunu değiştirmez.
fn harf(t: VIRTUAL_KEY, tarama: u32, shift: bool) -> Option<usize> {
    unsafe {
        let duzen = GetKeyboardLayout(GetWindowThreadProcessId(GetForegroundWindow(), None));
        let mut hal = [0; 256];
        hal[VK_SHIFT.0 as usize] = if shift { 128 } else { 0 };
        hal[VK_CAPITAL.0 as usize] = (GetKeyState(VK_CAPITAL.0 as i32) & 1) as u8;
        let mut b = [0; 8];
        let n = ToUnicodeEx(t.0 as u32, tarama, &hal, &mut b, 4, Some(duzen));
        let c = char::decode_utf16(b.get(..usize::try_from(n).ok()?)?.iter().copied()).next()?.ok()?;
        c.is_alphabetic().then_some(sekme::HARF + c as usize)
    }
}

static WIN_ACIK: AtomicBool = AtomicBool::new(false);
static SEKME_ACIK: AtomicBool = AtomicBool::new(false);
thread_local! {
    static ALTTAB: Cell<(AltTab, isize)> = const { Cell::new((AltTab { aktif: false, tab: false, gecti: false, yutulan: [0; 4], son: 0 }, 0)) };
}
/// Panel fareyle ya da başka bir nedenle kapandı: Alt basılı dursa da tuşlar artık yutulmaz.
pub fn gez_bitti() { GEZ_BITTI.store(true, SeqCst); }
static GEZ_BITTI: AtomicBool = AtomicBool::new(false);
/// Tuş yutulacaksa doğru döner.
fn alt_tab(tus: VIRTUAL_KEY, indi: bool, an: u32, tarama: u32) -> bool {
    let bas = |t: VIRTUAL_KEY| unsafe { GetAsyncKeyState(t.0 as i32) < 0 };
    let (mut d, mut hedef) = ALTTAB.get();
    if GEZ_BITTI.swap(false, SeqCst) { d.aktif = false; }
    // tuş bu basıştan önce yukarıdaysa eski basışın bırakışı duyulmamıştır (kilit ekranı), izi kalmasın
    if tus == VK_TAB && indi && !bas(VK_TAB) { d.gecti = false; }
    if !d.aktif && !d.tab && !d.tuttu(tus) && tus != VK_TAB { ALTTAB.set((d, hedef)); return false; }
    let ilk = !d.aktif;
    // Basışı panelden önce programa gitmiş bir tuşun tekrarını yut, bırakışını geçirelim.
    if d.aktif && indi && tus != VK_TAB && !d.tuttu(tus) && bas(tus) && bas(VK_MENU) { return true; }
    let (yut, n) = d.olay(tus, indi, bas(VK_MENU), bas(VK_CONTROL), bas(VK_SHIFT), an, || {
        // oyunda ve tam ekranda çubuk gizlidir, orada Windows'unki açılır. Çubuk takıldıysa da.
        hedef = if SEKME_ACIK.load(SeqCst) { crate::ekran::calisan().filter(|h| unsafe { IsWindowVisible(*h).as_bool() && !IsHungAppWindow(*h).as_bool() }).map_or(0, |h| h.0 as isize) } else { 0 };
        hedef != 0
    });
    let n = n.or_else(|| if yut && indi && d.aktif { harf(tus, tarama, bas(VK_SHIFT) || d.shift()) } else { None });
    ALTTAB.set((d, hedef));
    if ilk && d.aktif {
        // Alt tek başına basılıp bırakılmış sayılmasın, programın menüsü açılmasın
        unsafe { SendInput(&[gonder(BOS, 0, KEYBD_EVENT_FLAGS(0)), gonder(BOS, 0, KEYEVENTF_KEYUP)], size_of::<INPUT>() as i32); }
    }
    if let Some(n) = n { unsafe { let _ = PostMessageW(Some(HWND(hedef as _)), crate::olay::M_SEKME, WPARAM(n), LPARAM(0)); } }
    yut
}

thread_local! { static DURUM: Cell<Win> = const { Cell::new(Win { basili: false, baska: false, an: 0, rakam: 0, rakam_an: [0; 9] }) }; }
static YOL: AtomicU32 = AtomicU32::new(0);

/// Öndeki pencere için Windows'un yerleşim menüsünü açar (Win+Z). Bir tuş basılıysa karışmaz.
pub fn yerlesim() {
    unsafe {
        if [VK_LWIN, VK_RWIN, VK_CONTROL, VK_MENU, VK_SHIFT, VK_LBUTTON, VK_RBUTTON].iter().any(|t| GetAsyncKeyState(t.0 as i32) < 0) { return; }
        SendInput(&[gonder(VK_LWIN, 0, KEYBD_EVENT_FLAGS(0)), gonder(VK_Z, 0, KEYBD_EVENT_FLAGS(0)), gonder(VK_Z, 0, KEYEVENTF_KEYUP), gonder(VK_LWIN, 0, KEYEVENTF_KEYUP)], size_of::<INPUT>() as i32);
    }
}
fn gonder(tus: VIRTUAL_KEY, tarama: u16, b: KEYBD_EVENT_FLAGS) -> INPUT {
    INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: tus, wScan: tarama, dwFlags: b, time: 0, dwExtraInfo: IZ } } }
}
unsafe extern "system" fn kanca(n: i32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        if n == HC_ACTION as i32 {
            let k = &*(lp.0 as *const KBDLLHOOKSTRUCT);
            if k.dwExtraInfo != IZ {
                let tus = VIRTUAL_KEY(k.vkCode as u16);
                let indi = !k.flags.contains(LLKHF_UP);
                if alt_tab(tus, indi, k.time, k.scanCode) { return LRESULT(1); }
                if !WIN_ACIK.load(SeqCst) { return CallNextHookEx(None, n, wp, lp); }
                let mut d = DURUM.get();
                let bas = |t: VIRTUAL_KEY| GetAsyncKeyState(t.0 as i32) < 0;
                if d.basili && tus != VK_LWIN && tus != VK_RWIN { d.gercek(bas(VK_LWIN) || bas(VK_RWIN)); }
                let tek = d.olay(tus, indi, k.time);
                let (yut, sira) = if (VK_1.0..=VK_9.0).contains(&tus.0) { d.sira(tus, indi, bas(VK_CONTROL) || bas(VK_MENU), k.time) } else { (false, None) };
                DURUM.set(d);
                if let Some(n) = sira {
                    // rakamı Windows görmez; boş tuş, Windows tuşunun tek başına basılmış sayılmasını önler
                    SendInput(&[gonder(BOS, 0, KEYBD_EVENT_FLAGS(0)), gonder(BOS, 0, KEYEVENTF_KEYUP)], size_of::<INPUT>() as i32);
                    crate::ekran::calisilana(crate::olay::M_SIRA, n, bas(VK_SHIFT) as isize);
                }
                if yut { return LRESULT(1); }
                // Bırakışı boş tuştan sonra biz yollarız: tuş basılı kalmaz, Windows'un Başlat'ı açılmaz.
                if tek {
                    let l = [gonder(BOS, 0, KEYBD_EVENT_FLAGS(0)), gonder(BOS, 0, KEYEVENTF_KEYUP), gonder(tus, k.scanCode as u16, KEYEVENTF_KEYUP | KEYEVENTF_EXTENDEDKEY)];
                    if SendInput(&l, size_of::<INPUT>() as i32) == l.len() as u32 {
                        crate::ekran::calisilana(crate::olay::M_BASLAT, 0, 0);
                        return LRESULT(1);
                    }
                }
            }
        }
        CallNextHookEx(None, n, wp, lp)
    }
}

/// Tuşu dinlemeye başlar ya da bırakır. Kendi yolunda yürür, yazı yazmak hiçbir zaman çubuğu beklemez.
pub fn dinle(win: bool, sekme: bool) {
    WIN_ACIK.store(win, SeqCst);
    SEKME_ACIK.store(sekme, SeqCst);
    let ac = win || sekme;
    let eski = YOL.load(SeqCst);
    if ac == (eski != 0) { return; }
    if !ac {
        YOL.store(0, SeqCst);
        unsafe { let _ = PostThreadMessageW(eski, WM_QUIT, WPARAM(0), LPARAM(0)); }
        return;
    }
    let (haber, bekle) = std::sync::mpsc::channel();
    std::thread::spawn(move || unsafe {
        let _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_TIME_CRITICAL);
        let _ = haber.send(GetCurrentThreadId());
        let mut k = SetWindowsHookExW(WH_KEYBOARD_LL, Some(kanca), None, 0);
        if let Err(e) = &k { kayit(&format!("Windows tusu dinlenemedi: {e}")); }
        // Windows bilgisayar takılınca kancayı habersizce düşürebilir, arada bir yenilenir
        let s = SetTimer(None, 0, 300_000, None);
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).as_bool() {
            if m.message == WM_TIMER && ![VK_LWIN, VK_RWIN].iter().any(|t| GetAsyncKeyState(t.0 as i32) < 0) {
                let y = SetWindowsHookExW(WH_KEYBOARD_LL, Some(kanca), None, 0);
                if y.is_ok() && let Ok(e) = std::mem::replace(&mut k, y) { let _ = UnhookWindowsHookEx(e); }
            }
        }
        let _ = KillTimer(None, s);
        if let Ok(k) = k { let _ = UnhookWindowsHookEx(k); }
    });
    if let Ok(k) = bekle.recv() { YOL.store(k, SeqCst); }
}

#[test]
fn windows_tusu() {
    let (w, e, sag) = (VK_LWIN, VK_E, VK_RWIN);
    let dene = |l: &[(VIRTUAL_KEY, bool, u32)]| { let mut d = Win::default(); l.iter().map(|(t, i, a)| d.olay(*t, *i, *a)).collect::<Vec<_>>() };
    assert_eq!(dene(&[(w, true, 0), (w, false, 90)]), [false, true]);
    assert_eq!(dene(&[(sag, true, 0), (sag, true, 500), (sag, true, 530), (sag, false, 560)]), [false, false, false, true]);
    // kısayollar Başlat'ı açmaz, tuşların bırakılma sırası fark etmez
    assert_eq!(dene(&[(w, true, 0), (e, true, 50), (e, false, 90), (w, false, 120)]), [false; 4]);
    assert_eq!(dene(&[(w, true, 0), (e, true, 50), (w, false, 90), (e, false, 120)]), [false; 4]);
    // Win+L: bırakış kilit ekranında kaldı, sonraki tek basış yine çalışır
    assert_eq!(dene(&[(w, true, 0), (VK_L, true, 60), (w, true, 9000), (w, false, 9080)]), [false, false, false, true]);
    // yazı yazarken basılmış eski tuş sayılmaz, yalnız bırakış da açmaz
    assert_eq!(dene(&[(e, true, 0), (e, false, 40), (w, true, 60), (w, false, 120)]), [false, false, false, true]);
    assert_eq!(dene(&[(w, false, 10)]), [false]);
}
#[test]
fn alt_tab_tuslari() {
    use sekme::*;
    let hayir = || panic!("sorulmamalı");
    let mut d = AltTab::default();
    // Alt yokken Tab yazıya gider; Ctrl+Alt+Tab, AltGr ve izinsizken Windows'undur
    assert_eq!(d.olay(VK_TAB, true, false, false, false, 0, hayir), (false, None));
    assert_eq!(d.olay(VK_TAB, true, true, true, false, 0, hayir), (false, None));
    assert_eq!((d.olay(VK_TAB, true, true, false, false, 0, || false), d.olay(VK_TAB, false, true, false, false, 0, hayir), d.olay(VK_LMENU, false, true, false, false, 0, hayir)), ((false, None), (false, None), (false, None)));
    // Alt+Tab, Shift+Tab, ok, bırak. Bir kez izin alınınca yeniden sorulmaz.
    assert_eq!((d.olay(VK_TAB, true, true, false, false, 0, || true), d.olay(VK_TAB, false, true, false, false, 0, hayir)), ((true, Some(ILERI)), (true, None)));
    assert_eq!((d.olay(VK_LSHIFT, true, true, false, false, 0, hayir), d.olay(VK_TAB, true, true, false, true, 0, hayir)), ((true, None), (true, Some(GERI))));
    assert_eq!((d.olay(VK_DOWN, true, true, false, false, 0, hayir), d.olay(VK_F4, true, true, false, false, 0, hayir)), ((true, Some(ASAGI)), (true, None)));
    assert_eq!((d.olay(VK_LMENU, false, true, false, false, 0, hayir), d.aktif), ((false, Some(BITTI)), false));
    // Shift, ok ve harfin bırakışı Alt'tan sonra gelse de programa kaçmaz.
    assert_eq!(d.olay(VK_LSHIFT, false, false, false, true, 0, hayir), (true, None));
    assert_eq!(d.olay(VK_DOWN, false, false, false, false, 0, hayir), (true, None));
    d = AltTab::default();
    d.olay(VK_TAB, true, true, false, false, 0, || true);
    assert_eq!(d.olay(VK_LSHIFT, false, true, false, true, 1, hayir), (false, None));
    assert_eq!(d.olay(VK_W, true, true, false, false, 2, hayir), (true, None));
    assert_eq!(d.olay(VK_3, true, true, false, false, 3, hayir), (true, Some(RAKAM + 3)));
    assert_eq!([4, 5].map(|t| d.olay(VK_DELETE, true, true, false, false, t, hayir)), [(true, Some(KAPAT)), (true, None)]);
    d.olay(VK_LMENU, false, true, false, false, 6, hayir);
    assert_eq!([true, false].map(|i| d.olay(VK_W, i, false, false, false, 7, hayir)), [(true, None); 2]);
    // Esc vazgeçirir, sonra Alt'ın bırakılması bir şey seçmez
    d = AltTab::default();
    d.olay(VK_TAB, true, true, false, false, 0, || true);
    assert_eq!((d.olay(VK_ESCAPE, true, true, false, false, 0, hayir), d.olay(VK_LMENU, false, true, false, false, 0, hayir)), ((true, Some(VAZGEC)), (false, None)));
    // Alt'ın bırakıldığı duyulmadıysa sonraki harf yutulmaz
    d = AltTab::default();
    d.olay(VK_TAB, true, true, false, false, 0, || true);
    assert_eq!((d.olay(VK_E, true, false, false, false, 0, hayir), d.olay(VK_E, true, false, false, false, 0, hayir)), ((false, Some(BITTI)), (false, None)));
    // Enter basılı kalırsa tekrarı da bırakışı da programa gitmez, sonraki Enter gider
    d = AltTab::default();
    d.olay(VK_TAB, true, true, false, false, 0, || true);
    d.olay(VK_TAB, false, true, false, false, 0, hayir);
    assert_eq!([true, true, false].map(|i| d.olay(VK_RETURN, i, true, false, false, 0, hayir)), [(true, Some(BITTI)), (true, None), (true, None)]);
    assert_eq!(d.olay(VK_RETURN, true, false, false, false, 0, hayir), (false, None));
    // Enter'ın bırakışı kilit ekranında kaldıysa sonraki Enter yutulmaz
    d = AltTab::default();
    d.olay(VK_TAB, true, true, false, false, 0, || true);
    d.olay(VK_RETURN, true, true, false, false, 100, hayir);
    assert_eq!([true, false].map(|i| d.olay(VK_RETURN, i, false, false, false, 60000, hayir)), [(false, None); 2]);
    // Alt'ın bırakıldığı duyulmadı, Tab'ınki duyuldu: sonraki Tab yazıya gider
    d = AltTab::default();
    d.olay(VK_TAB, true, true, false, false, 0, || true);
    assert_eq!(d.olay(VK_TAB, false, false, false, false, 50, hayir), (true, Some(BITTI)));
    assert_eq!([true, false].map(|i| d.olay(VK_TAB, i, false, false, false, 900, hayir)), [(false, None); 2]);
    // Tab önce yazıya gitti, basılıyken Alt eklendi: bırakışı da yazıya gider, tuş programda takılı kalmaz
    d = AltTab::default();
    assert_eq!(d.olay(VK_TAB, true, false, false, false, 0, hayir), (false, None));
    assert_eq!((d.olay(VK_TAB, true, true, false, false, 400, || true), d.olay(VK_TAB, false, true, false, false, 450, hayir)), ((true, Some(ILERI)), (false, None)));
    assert_eq!((d.olay(VK_TAB, true, true, false, false, 600, hayir), d.olay(VK_TAB, false, true, false, false, 650, hayir)), ((true, Some(ILERI)), (true, None)));
    d = AltTab::default();
    d.olay(VK_TAB, true, false, false, false, 0, hayir);
    d.olay(VK_TAB, true, true, false, false, 400, || true);
    assert_eq!(d.olay(VK_TAB, false, false, false, false, 500, hayir), (false, Some(BITTI)));
    // Alt önce bırakılırsa basılı kalan Tab yazıya karışmaz, bırakıldıktan sonra yine Tab'dır
    d = AltTab::default();
    d.olay(VK_TAB, true, true, false, false, 0, || true);
    assert_eq!(d.olay(VK_LMENU, false, true, false, false, 0, hayir), (false, Some(BITTI)));
    assert_eq!([true, true, false].map(|i| d.olay(VK_TAB, i, false, false, false, 0, hayir)), [(true, None); 3]);
    assert_eq!(d.olay(VK_TAB, true, false, false, false, 0, hayir), (false, None));
}
#[test]
fn win_rakam() {
    let mut d = Win::default();
    // Windows tuşu basılı değilken rakamlar yazıya gider
    assert_eq!((d.sira(VK_1, true, false, 0), d.sira(VK_1, false, false, 0), d.sira(VK_E, true, false, 0)), ((false, None), (false, None), (false, None)));
    d.olay(VK_LWIN, true, 0);
    d.olay(VK_3, true, 10);
    // basılı tutunca bir kez açar; bırakışı da yutulur, Windows tuşu önce bırakılsa bile
    assert_eq!((d.sira(VK_3, true, false, 0), d.sira(VK_3, true, false, 0)), ((true, Some(3)), (true, None)));
    assert!(!d.olay(VK_LWIN, false, 60));
    assert_eq!((d.sira(VK_3, false, false, 0), d.sira(VK_3, false, false, 0)), ((true, None), (false, None)));
    d.olay(VK_RWIN, true, 100);
    assert_eq!((d.sira(VK_9, true, true, 0), d.sira(VK_0, true, false, 0)), ((false, None), (false, None)));
    // Win+L: tuşun bırakıldığı duyulmadı, dönünce yazılan rakam yazıya gider
    d = Win::default();
    d.olay(VK_LWIN, true, 0);
    d.olay(VK_L, true, 40);
    d.gercek(true);
    assert!(d.basili);
    d.gercek(false);
    assert_eq!((d.sira(VK_2, true, false, 0), d.sira(VK_2, false, false, 0)), ((false, None), (false, None)));
    // çubuğun yuttuğu rakamın bırakışı, Windows tuşu artık basılı değilken de yutulur
    d.olay(VK_LWIN, true, 5000);
    assert_eq!(d.sira(VK_4, true, false, 0), (true, Some(4)));
    d.gercek(false);
    assert_eq!(d.sira(VK_4, false, false, 0), (true, None));
    // yutulan rakamın bırakışı hiç gelmediyse sonraki basış yazıya gider
    d.olay(VK_LWIN, true, 6000);
    assert_eq!((d.sira(VK_5, true, false, 6010), d.sira(VK_5, true, false, 6500)), ((true, Some(5)), (true, None)));
    d.gercek(false);
    assert_eq!((d.sira(VK_5, true, false, 90000), d.sira(VK_5, false, false, 90050)), ((false, None), (false, None)));
    // bir rakamın süresi öbürününkini uzatmaz
    d.olay(VK_LWIN, true, 100000);
    assert_eq!((d.sira(VK_1, true, false, 100010), d.sira(VK_2, true, false, 101000)), ((true, Some(1)), (true, Some(2))));
    d.gercek(false);
    assert_eq!((d.sira(VK_1, true, false, 101500), d.sira(VK_2, true, false, 101500)), ((false, None), (true, None)));
}
