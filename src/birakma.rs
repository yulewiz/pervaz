// Her ekranın kendi STA'sı ve bırakma hedefi var. OLE anında yanıt ister;
// çubuktaki değişiklikler öbür fare olayları gibi sıradan yapılır.
use super::*;
use std::cell::{Cell, RefCell};
use std::ffi::{OsStr, OsString};
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use windows::Win32::Security::*;
use windows::Win32::System::Ole::*;
use windows::Win32::System::SystemServices::MODIFIERKEYS_FLAGS;
use windows::Win32::System::Threading::{OpenProcess, OpenProcessToken, PROCESS_QUERY_LIMITED_INFORMATION};
use windows::Win32::UI::Shell::*;
use windows::core::{Ref, implement};

pub(super) struct Ole;
impl Ole {
    pub(super) fn basla() -> Result<Self> { unsafe { OleInitialize(None)?; } Ok(Self) }
}
impl Drop for Ole { fn drop(&mut self) { unsafe { OleUninitialize(); } } }

pub(super) struct Kayit(HWND);
impl Kayit {
    pub(super) fn kur(h: HWND) -> Result<Self> {
        let al: IDropTarget = Alici.into();
        unsafe { RegisterDragDrop(h, &al)?; }
        Ok(Self(h))
    }
}
impl Drop for Kayit {
    fn drop(&mut self) { unsafe { if IsWindow(Some(self.0)).as_bool() { let _ = RevokeDragDrop(self.0); } } }
}

fn normal(h: isize) -> bool {
    unsafe {
        let Ok(p) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pen::sahibi(h)) else { return false };
        let mut t = HANDLE::default();
        let ac = OpenProcessToken(p, TOKEN_QUERY, &mut t);
        let _ = CloseHandle(p);
        if ac.is_err() { return false; }
        let mut bilgi = TOKEN_ELEVATION::default();
        let mut n = 0;
        let oku = GetTokenInformation(t, TokenElevation, Some(&mut bilgi as *mut _ as _), size_of::<TOKEN_ELEVATION>() as u32, &mut n);
        let _ = CloseHandle(t);
        oku.is_ok() && bilgi.TokenIsElevated == 0
    }
}

// Dosya adları UTF-16 kalır. Tırnak önündeki ters bölüler iki kat yazılır;
// son tırnağı da yolun sonundaki ters bölüden korumak gerekir.
fn tirnakla(yol: &OsStr) -> OsString {
    let mut b = vec![34];
    let mut n = 0;
    for c in yol.encode_wide() {
        if c == 92 { n += 1; continue; }
        b.extend(std::iter::repeat_n(92, if c == 34 { 2 * n + 1 } else { n }));
        b.push(c);
        n = 0;
    }
    b.extend(std::iter::repeat_n(92, 2 * n));
    b.push(34);
    OsString::from_wide(&b)
}

fn ayir(ek: &OsStr) -> Option<Vec<OsString>> {
    // İlk sözcüğün kuralları farklıdır, kısayolun ilk bağımsız değişkenini de koru.
    let mut satir = OsString::from("x ");
    satir.push(ek);
    unsafe {
        let mut n = 0;
        let p = CommandLineToArgvW(&HSTRING::from(&satir), &mut n);
        if p.is_null() { return None; }
        let l = (1..n).map(|i| OsString::from_wide((*p.add(i as usize)).as_wide())).collect();
        LocalFree(Some(HLOCAL(p as _)));
        Some(l)
    }
}

fn exe(yol: &Path) -> bool {
    yol.is_absolute() && yol.extension().is_some_and(|u| u.eq_ignore_ascii_case("exe"))
        && !["explorer.exe", "cmd.exe", "applicationframehost.exe"].iter().any(|ad| yol.file_name().is_some_and(|a| a.eq_ignore_ascii_case(ad)))
}

enum Hedef { Magaza(String), Program(PathBuf, OsString, PathBuf) }
impl Hedef {
    fn bul(a: &Alan) -> Option<Self> {
        if a.kim.eq_ignore_ascii_case(GEZGIN) || !a.pencereler.iter().all(|h| normal(*h)) { return None; }
        let y = Path::new(&a.kim);
        let (mut ek, mut dizin) = (OsString::new(), PathBuf::new());
        let yol = if y.is_absolute() && y.extension()?.eq_ignore_ascii_case("lnk") {
            unsafe {
                let k: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).ok()?;
                k.cast::<IPersistFile>().ok()?.Load(&HSTRING::from(&a.kim), STGM_READ).ok()?;
                let mut b = vec![0; 32768];
                let oku = |b: &[u16]| OsString::from_wide(&b[..b.iter().position(|c| *c == 0).unwrap_or(b.len())]);
                k.GetArguments(&mut b).ok()?;
                ek = oku(&b);
                b[0] = 0;
                if k.GetWorkingDirectory(&mut b).is_ok() { dizin = oku(&b).into(); }
                b[0] = 0;
                k.GetPath(&mut b, std::ptr::null_mut(), 0).ok()?;
                PathBuf::from(oku(&b))
            }
        } else if y.is_absolute() { y.to_path_buf() }
        else if a.kim.contains('!') && !a.kim.contains(['\\', '/', ':']) { return Some(Self::Magaza(a.kim.clone())); }
        else {
            ek = pen::bagimsizlar(&a.kim).unwrap_or_default().into();
            PathBuf::from(&a.yol)
        };
        (exe(&yol) && yol.is_file()).then_some(Self::Program(yol, ek, dizin))
    }

    fn ac(&self, veri: &IDataObject, yollar: &[PathBuf]) -> Option<()> {
        match self {
            Self::Magaza(k) => unsafe {
                let l: IShellItemArray = SHCreateShellItemArrayFromDataObject(veri).ok()?;
                let a: IApplicationActivationManager = CoCreateInstance(&ApplicationActivationManager, None, CLSCTX_ALL).ok()?;
                let _ = CoAllowSetForegroundWindow(&a, None);
                a.ActivateForFile(&HSTRING::from(k), &l, w!("open")).ok()?;
            }
            Self::Program(y, ek, dizin) => {
                let mut k = std::process::Command::new(y);
                // kısayol yer söylemiyorsa programın kendi klasörü; Pervaz'ınki değil
                if let Some(d) = Some(dizin.as_path()).filter(|d| d.is_dir()).or(y.parent()) { k.current_dir(d); }
                if !ek.is_empty() { for arg in ayir(ek)? { k.raw_arg(tirnakla(&arg)); } }
                for yol in yollar { k.raw_arg(tirnakla(yol.as_os_str())); }
                k.spawn().ok()?;
            }
        }
        Some(())
    }
}

#[test]
fn komut_satiri() {
    let l = ["", "tek", "iki sözcük", "C:\\iş & (1)\\", "a\"b", "a\\\\\"b", "\\\\sunucu\\bir iki\\三.txt", "%PATH%"];
    let mut s = OsString::new();
    for a in l { s.push(" "); s.push(tirnakla(OsStr::new(a))); }
    assert_eq!(ayir(&s), Some(l.map(OsString::from).to_vec()));
    assert!(exe(Path::new("C:\\a.EXE")));
    for y in ["C:\\a.cmd", "C:\\a.BAT", "C:\\Windows\\explorer.exe", "C:\\Windows\\System32\\cmd.exe", "a.exe"] { assert!(!exe(Path::new(y))); }
}

fn dosyalar(v: &IDataObject) -> Option<Vec<PathBuf>> {
    unsafe {
        let f = FORMATETC { cfFormat: CF_HDROP.0, dwAspect: DVASPECT_CONTENT.0, lindex: -1, tymed: TYMED_HGLOBAL.0 as u32, ..Default::default() };
        let mut m = v.GetData(&f).ok()?;
        let oku = || {
            if m.tymed != f.tymed || m.u.hGlobal.is_invalid() { return None; }
            let h = HDROP(m.u.hGlobal.0);
            let mut l = vec![];
            for i in 0..DragQueryFileW(h, u32::MAX, None) {
                let n = DragQueryFileW(h, i, None);
                if n == 0 || n >= 32768 { return None; }
                let mut b = vec![0; n as usize + 1];
                if DragQueryFileW(h, i, Some(&mut b)) != n { return None; }
                let y = PathBuf::from(OsString::from_wide(&b[..n as usize]));
                if !y.is_absolute() || y.extension().is_some_and(|u| u.eq_ignore_ascii_case("url")) || !y.is_file() { return None; }
                l.push(y);
            }
            (!l.is_empty()).then_some(l)
        };
        let l = oku();
        ReleaseStgMedium(&mut m);
        l
    }
}

// Pencere açmadan kabuğun gerçek dosya verisini ve kısayolunu oku.
#[test]
fn kabuktan_dosya_ve_kisayol() -> Result<()> {
    let _ole = Ole::basla()?;
    let kok = Path::new(env!("CARGO_MANIFEST_DIR"));
    let veri = |y: &Path| -> Result<IDataObject> { unsafe {
        let oge: IShellItem = SHCreateItemFromParsingName(&HSTRING::from(y.as_os_str()), None)?;
        oge.BindToHandler(None, &BHID_DataObject)
    } };
    let y = kok.join("Cargo.toml");
    assert!(dosyalar(&veri(&y)?).is_some_and(|l| l == [y]));
    assert!(dosyalar(&veri(kok)?).is_none());

    let exe = std::env::current_exe()?;
    let y = kok.join("target").join(format!("kısayol-{}.lnk", std::process::id()));
    unsafe {
        let k: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
        k.SetPath(&HSTRING::from(exe.as_os_str()))?;
        k.SetArguments(w!("--profil \"İki sözcük\""))?;
        k.SetWorkingDirectory(&HSTRING::from(kok.as_os_str()))?;
        k.cast::<IPersistFile>()?.Save(&HSTRING::from(y.as_os_str()), true)?;
    }
    let h = Hedef::bul(&Alan { kim: y.to_string_lossy().into_owned(), ..Default::default() });
    std::fs::remove_file(y)?;
    assert!(matches!(h, Some(Hedef::Program(p, ek, d)) if p == exe && ek == "--profil \"İki sözcük\"" && d == kok));
    Ok(())
}

#[derive(Clone, Default)]
struct Alan { sol: f32, sag: f32, kim: String, yol: String, pencereler: Vec<isize> }
thread_local! {
    static ALANLAR: RefCell<Vec<Alan>> = const { RefCell::new(vec![]) };
    static DOSYA: Cell<bool> = const { Cell::new(false) };
    static SON: RefCell<Option<(usize, Alan)>> = const { RefCell::new(None) };
    static UST: Cell<Option<usize>> = const { Cell::new(None) };
    static BEKLE: Cell<Option<Instant>> = const { Cell::new(None) };
}

pub(super) fn surukleniyor() -> bool { DOSYA.get() }

impl Cubuk {
    // OLE çağrısında çubuğu yeniden ödünç almayalım. Yalnız simgelerin son yerleri yeterli.
    pub(super) fn birakma_yerleri(&self) {
        let (b, m) = (self.sb(), self.px(5.0));
        ALANLAR.with_borrow_mut(|l| {
            l.resize_with(self.ogeler.len(), Alan::default);
            for (a, o) in l.iter_mut().zip(&self.ogeler).skip(1) {
                a.sol = self.ana.left as f32 + o.x - m;
                a.sag = a.sol + b * o.olcek + 2.0 * m;
                if a.kim != o.kimlik { a.kim.clone_from(&o.kimlik); }
                let yol = o.yollar.first().map_or("", String::as_str);
                if a.yol != yol { yol.clone_into(&mut a.yol); }
                if a.pencereler != o.pencereler { a.pencereler.clone_from(&o.pencereler); }
            }
        });
    }

    pub(super) fn dosya_uzerinde(&mut self) -> Result<()> {
        if !surukleniyor() {
            self.etiket_kaldir()?;
            self.isle(Olay::Cikti)?;
            return Ok(());
        }
        sayac(T_IN, 0);
        self.cagrildi = self.ortulu;
        self.in_cik()?;
        if !self.genis { self.girdi_yeri(true)?; }
        self.onizle_kapat()?;
        self.uzerinde(None)?;
        let i = UST.get();
        self.fx = i.and_then(|i| self.ogeler.get(i)).map(|o| o.merkez);
        self.son = Instant::now();
        self.kayan = true;
        self.etiket_yaz(i)
    }

    pub(super) fn dosya_one(&self) {
        let Some(an) = BEKLE.get() else { return };
        let kalan = 600u128.saturating_sub(an.elapsed().as_millis());
        if kalan > 0 { sayac(T_DOSYA, kalan as u32); return; }
        BEKLE.set(None);
        let Some(i) = UST.get() else { return };
        let Some(o) = self.ogeler.get(i) else { return };
        let mut p = POINT::default();
        if unsafe { GetCursorPos(&mut p).is_err() || WindowFromPoint(p) != self.girdi } || self.altinda((p.x - self.ana.left) as f32) != Some(i) { return; }
        if !alan(p.x).is_some_and(|(j, a)| i == j && ayni(j, &a)) { return; }
        if let Some(h) = self.gecmis.iter().find(|h| o.pencereler.contains(h)).or_else(|| o.pencereler.first())
            && o.pencereler.iter().all(|h| normal(*h)) { pen::one_getir(*h); }
    }
}

fn alan(x: i32) -> Option<(usize, Alan)> {
    ALANLAR.with_borrow(|l| l.iter().enumerate().skip(1).find(|(_, a)| (a.sol..a.sag).contains(&(x as f32))).map(|(i, a)| (i, a.clone())))
}

// Simge büyürken yalnız sınırları değişir. Kısayolu her fare hareketinde yeniden açmayalım.
fn ayni(i: usize, a: &Alan) -> bool {
    SON.with_borrow(|s| s.as_ref().is_some_and(|(j, b)| i == *j && a.kim == b.kim && a.yol == b.yol && a.pencereler == b.pencereler))
}

fn bitir() {
    SON.set(None);
    sayac(T_DOSYA, 0);
    BEKLE.set(None);
    UST.set(None);
    if DOSYA.replace(false) { it(Olay::Dosya); }
}

#[implement(IDropTarget)]
struct Alici;
#[allow(non_snake_case)]
impl IDropTarget_Impl for Alici_Impl {
    fn DragEnter(&self, veri: Ref<IDataObject>, tus: MODIFIERKEYS_FLAGS, p: &POINTL, etki: *mut DROPEFFECT) -> Result<()> {
        bitir();
        DOSYA.set(veri.as_ref().and_then(dosyalar).is_some());
        self.DragOver(tus, p, etki)?;
        if surukleniyor() && UST.get().is_none() { it(Olay::Dosya); }
        Ok(())
    }

    fn DragOver(&self, _: MODIFIERKEYS_FLAGS, p: &POINTL, etki: *mut DROPEFFECT) -> Result<()> {
        let Some(e) = (unsafe { etki.as_mut() }) else { return Ok(()) };
        let hedef = if surukleniyor() && e.0 & DROPEFFECT_COPY.0 != 0 { alan(p.x) } else { None };
        if hedef.as_ref().is_some_and(|(i, a)| ayni(*i, a)) {
            *e = if UST.get().is_some() { DROPEFFECT_COPY } else { DROPEFFECT_NONE };
            return Ok(());
        }
        let i = hedef.as_ref().and_then(|(i, a)| Hedef::bul(a).map(|_| *i));
        SON.set(hedef);
        if UST.replace(i) != i || i.is_some() {
            BEKLE.set(i.map(|_| Instant::now()));
            sayac(T_DOSYA, if i.is_some() { 600 } else { 0 });
            it(Olay::Dosya);
        }
        *e = if i.is_some() { DROPEFFECT_COPY } else { DROPEFFECT_NONE };
        Ok(())
    }

    fn DragLeave(&self) -> Result<()> { bitir(); Ok(()) }

    fn Drop(&self, veri: Ref<IDataObject>, _: MODIFIERKEYS_FLAGS, p: &POINTL, etki: *mut DROPEFFECT) -> Result<()> {
        let Some(e) = (unsafe { etki.as_mut() }) else { bitir(); return Ok(()) };
        let hedef = alan(p.x).filter(|(i, a)| UST.get() == Some(*i) && ayni(*i, a) && e.0 & DROPEFFECT_COPY.0 != 0);
        bitir();
        *e = DROPEFFECT_NONE;
        if let Some((_, a)) = hedef && let Some(v) = veri.as_ref() && let Some(l) = dosyalar(v)
            && let Some(h) = Hedef::bul(&a) && h.ac(v, &l).is_some() { *e = DROPEFFECT_COPY; }
        Ok(())
    }
}
