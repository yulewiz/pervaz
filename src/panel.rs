// Çubuğun üstünde açılan cam pencere: menü, önizleme ve Başlat bunu kullanır.
use crate::cizim::*;
use crate::olay;
use windows::UI::Composition::Desktop::DesktopWindowTarget;
use windows::UI::Composition::*;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{HSTRING, PCWSTR, Result, w};
use windows_numerics::Vector3;

pub fn pencere_ac(sinif: PCWSTR, islev: WNDPROC, ex: WINDOW_EX_STYLE) -> Result<HWND> {
    unsafe {
        let ins = GetModuleHandleW(None)?;
        RegisterClassW(&WNDCLASSW { lpfnWndProc: islev, hInstance: ins.into(), lpszClassName: sinif, ..Default::default() });
        CreateWindowExW(ex | WS_EX_TOOLWINDOW | WS_EX_TOPMOST, sinif, w!("Pervaz"), WS_POPUP, 0, 0, 10, 10, None, None, Some(ins.into()), None)
    }
}
/// Simge durumuna indirilmiş pencere ne görünür ne de yeni yerini alır; yerleştirmeden önce geri çıkarılır.
pub fn kucukse_ac(h: HWND) -> bool {
    let k = unsafe { IsIconic(h) }.as_bool();
    if k { unsafe { let _ = ShowWindow(h, SW_SHOWNOACTIVATE); } }
    k
}

pub struct Panel { pub h: HWND, _hedef: DesktopWindowTarget, ic: ContainerVisual, cam: Cam, resim: SpriteVisual, tuval: Option<Tuval>, pub s: f32, /** sağdan sola yazılan dilde içindekiler karşı yana geçer */ pub ayna: bool, dpi: f32, pay: f32, kose: f32, pub acik: bool, /* büyümeden, çabucak belirir */ pub sade: bool, acildi: std::time::Instant }
/// Ölçek değişince paneller baştan kurulur, eskisinin penceresi ekranda kalmasın.
impl Drop for Panel { fn drop(&mut self) { unsafe { let _ = DestroyWindow(self.h); } } }

fn olcek(dpi: f32, yer: i32, boy: f32) -> f32 {
    dpi.min((yer - 10).max(1) as f32 / boy.max(1.0))
}

#[test]
fn kucuk_ekranda_baslat() {
    let yer = 768 - 135;
    assert!((olcek(1.5, yer, 532.0) * 532.0).round() <= (yer - 10) as f32);
    assert_eq!(olcek(1.5, yer, 340.0), 1.5);
}

#[cfg(test)]
thread_local! { /** sıradaki çizim ekrana değil dosyaya: yolu, eni, boyu, ölçeği */ pub static RESME: std::cell::Cell<Option<(String, f32, f32, f32)>> = const { std::cell::Cell::new(None) }; }

impl Panel {
    pub fn sigdir(&mut self, yer: i32, boy: f32) { self.s = olcek(self.dpi, yer, boy); }
    /// `golgeli` panel fareyi gölge payında da alır; önizlemede bu istenmez.
    pub fn yeni(c: &Cizer, s: f32, kose: f32, golgeli: bool, etkin: bool) -> Result<Self> {
        let h = pencere_ac(w!("PervazPanel"), Some(olay::panel_proc), WS_EX_NOREDIRECTIONBITMAP | if etkin { WINDOW_EX_STYLE(0) } else { WS_EX_NOACTIVATE })?;
        // buradan sonra bir şey ters giderse penceresi ortada kalmaz
        struct Kapan(HWND);
        impl Drop for Kapan { fn drop(&mut self) { unsafe { let _ = DestroyWindow(self.0); } } }
        let bekci = Kapan(h);
        let acik = 1i32;
        unsafe { let _ = DwmSetWindowAttribute(h, DWMWA_USE_HOSTBACKDROPBRUSH, &acik as *const _ as _, 4); }
        let (hedef, kok) = c.hedef(h)?;
        let ic = c.comp.CreateContainerVisual()?;
        let cam = Cam::yeni(c, s, kose, 0.86, golgeli)?;
        let resim = c.parca(&c.duz(0, 0.0)?, 0.0, 0.0, 1.0, 1.0)?;
        ic.Children()?.InsertAtTop(&cam.kutu)?;
        ic.Children()?.InsertAtTop(&resim)?;
        kok.Children()?.InsertAtTop(&ic)?;
        std::mem::forget(bekci);
        Ok(Self { h, _hedef: hedef, ic, cam, resim, tuval: None, s, ayna: false, dpi: s, pay: if golgeli { (44.0 * s).round() } else { 0.0 }, kose, acik: false, sade: false, acildi: std::time::Instant::now() })
    }

    /// Tema değişti: cam yeni renkle baştan kurulur, içindekiler kalır.
    pub fn giydir(&mut self, c: &Cizer) -> Result<()> {
        let yeni = Cam::yeni(c, self.s, self.kose, 0.86, self.pay > 0.0)?;
        if let Some(t) = &self.tuval { yeni.yerles(self.pay, self.pay, t.en, t.boy)?; }
        let l = self.ic.Children()?;
        l.InsertAtBottom(&yeni.kutu)?;
        l.Remove(&self.cam.kutu)?;
        self.cam = yeni;
        Ok(())
    }

    /// Alt kenarı `alt`ta, ortası `orta`da duracak şekilde açar. Ölçüler tasarım pikseli.
    pub fn ac(&mut self, c: &Cizer, orta: i32, alt: i32, en: f32, boy: f32, ana: RECT, odak: bool) -> Result<()> {
        let (en, boy, p) = ((en * self.s).round(), (boy * self.s).round(), self.pay);
        if self.tuval.as_ref().is_none_or(|t| t.en != en || t.boy != boy) {
            let t = c.tuval(en, boy)?;
            self.resim.SetBrush(&t.firca)?;
            self.tuval = Some(t);
        }
        self.resim.SetOffset(v3(p, p))?;
        self.resim.SetSize(v2(en, boy))?;
        self.cam.yerles(p, p, en, boy)?;
        let kenar = 10;
        let sol = (orta - en as i32 / 2).clamp(ana.left + kenar, (ana.right - kenar - en as i32).max(ana.left + kenar));
        let yeni = !self.acik;
        if yeni { self.acildi = std::time::Instant::now(); }
        olay::kimildadi();
        unsafe {
            let _ = KillTimer(Some(self.h), 9);
            kucukse_ac(self.h);
            SetWindowPos(self.h, Some(HWND_TOPMOST), sol - p as i32, alt - boy as i32 - p as i32, (en + 2.0 * p) as i32, (boy + 2.0 * p) as i32, SWP_NOACTIVATE)?;
            if yeni {
                self.ic.SetCenterPoint(v3((orta - sol) as f32 + p, p + boy))?;
                if self.sade { self.gecis(c, 1.0, 1.0, 0.0, 1.0, 90)?; } else { self.gecis(c, 0.97, 1.0, 0.0, 1.0, 210)?; }
            }
            let _ = ShowWindow(self.h, if odak { SW_SHOW } else { SW_SHOWNA });
            if odak { let _ = SetForegroundWindow(self.h); }
        }
        self.acik = true;
        Ok(())
    }

    fn gecis(&self, c: &Cizer, a: f32, b: f32, x: f32, y: f32, ms: i64) -> Result<()> {
        let yay = c.comp.CreateCubicBezierEasingFunction(v2(0.22, 1.0), v2(0.36, 1.0))?;
        let o = c.comp.CreateVector3KeyFrameAnimation()?;
        let k = |v| Vector3 { X: v, Y: v, Z: 1.0 };
        o.InsertKeyFrame(0.0, k(a))?;
        o.InsertKeyFrameWithEasingFunction(1.0, k(b), &yay)?;
        o.SetDuration(sure(ms))?;
        self.ic.StartAnimation(&HSTRING::from("Scale"), &o)?;
        let o = c.comp.CreateScalarKeyFrameAnimation()?;
        o.InsertKeyFrame(0.0, x)?;
        o.InsertKeyFrameWithEasingFunction(1.0, y, &yay)?;
        o.SetDuration(sure(ms))?;
        self.ic.StartAnimation(&HSTRING::from("Opacity"), &o)
    }

    pub fn kapat(&mut self, c: &Cizer) -> Result<()> {
        if !self.acik { return Ok(()); }
        self.acik = false;
        unsafe { SetTimer(Some(self.h), 9, 130, None); }
        self.gecis(c, 1.0, 0.985, 1.0, 0.0, 120)
    }

    /// Geçişsiz, hemen kapanır.
    pub fn sakla(&mut self) { self.acik = false; unsafe { let _ = ShowWindow(self.h, SW_HIDE); } }

    pub fn ciz(&self, c: &Cizer, f: impl FnOnce(&Kalem) -> Result<()>) -> Result<()> {
        #[cfg(test)]
        if let Some((yol, en, boy, s)) = RESME.take() {
            let (e, b) = ((en * s) as u32, (boy * s) as u32);
            let v = c.bellekte(e, b, |dc| {
                let k = Kalem { dc, c, s, ayna: if self.ayna && crate::dil::sagdan() { en } else { 0.0 } };
                k.kutu(dik(0.0, 0.0, en, boy), self.kose / self.s, tema().zemin, 1.0)?;
                f(&k)
            })?;
            std::fs::write(format!("{yol}-{e}x{b}.raw"), v).unwrap();
            return Ok(());
        }
        let Some(t) = &self.tuval else { return Ok(()) };
        t.ciz(|dc| f(&Kalem { dc, c, s: self.s, ayna: self.ayna_eni() }))
    }
    fn ayna_eni(&self) -> f32 { self.tuval.as_ref().filter(|_| self.ayna && crate::dil::sagdan()).map_or(0.0, |t| t.en / self.s) }

    /// Gölge için bırakılan kenar payı, ekran pikseli
    pub fn pay(&self) -> f32 { self.pay }

    /// Az önce açıldı, odağı daha almamış olabilir.
    /// Açılalı geçen saniye
    pub fn acilali(&self) -> f32 { self.acildi.elapsed().as_secs_f32() }
    pub fn yeni_acildi(&self) -> bool { self.acildi.elapsed().as_millis() < 400 }

    /// Pencere noktasını tasarım pikseline çevirir.
    pub fn en(&self) -> Option<f32> { self.tuval.as_ref().map(|t| t.en) }
    pub fn boy(&self) -> Option<f32> { self.tuval.as_ref().map(|t| t.boy) }
    /// Paneldeki bir yerin ekrandaki karşılığı
    pub fn ekranda(&self, r: windows::Win32::Graphics::Direct2D::Common::D2D_RECT_F) -> RECT {
        let mut p = RECT::default();
        unsafe { let _ = GetWindowRect(self.h, &mut p); }
        let f = |k: i32, v: f32| k + (self.pay + v * self.s).round() as i32;
        let (a, b) = match self.ayna_eni() { 0.0 => (r.left, r.right), w => (w - r.right, w - r.left) };
        RECT { left: f(p.left, a), top: f(p.top, r.top), right: f(p.left, b), bottom: f(p.top, r.bottom) }
    }
    /// Ekrandaki nokta panelin görünen yüzünde mi (gölge payı sayılmaz)
    pub fn icinde(&self, q: windows::Win32::Foundation::POINT) -> bool {
        let (mut r, k) = (RECT::default(), self.pay as i32);
        unsafe { GetWindowRect(self.h, &mut r).is_ok() && q.x >= r.left + k && q.x < r.right - k && q.y >= r.top + k && q.y < r.bottom - k }
    }
    pub fn nokta(&self, x: f32, y: f32) -> (f32, f32) { (self.karsi((x - self.pay) / self.s), (y - self.pay) / self.s) }
    /// Tasarımdaki yatay yer, aynalı panelde karşı yanı
    pub fn karsi(&self, x: f32) -> f32 { match self.ayna_eni() { 0.0 => x, w => w - x } }
}
