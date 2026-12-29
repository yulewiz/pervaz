// Windows'un kendi birleştiricisi (Composition) ile çizim. Duran çubuk işlemci harcamaz.
use windows::Graphics::DirectX::{DirectXAlphaMode, DirectXPixelFormat};
use windows::System::DispatcherQueueController;
use windows::UI::Color;
use windows::UI::Composition::Desktop::DesktopWindowTarget;
use windows::UI::Composition::*;
use windows::Win32::Foundation::{HMODULE, HWND, POINT};
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::Direct3D::*;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::DirectWrite::*;
use windows::Win32::Graphics::Dxgi::IDXGIDevice;
use windows::Win32::System::WinRT::Composition::*;
use windows::Win32::System::WinRT::*;
use windows::core::{Interface, Result, w};
use std::cell::RefCell;
use std::collections::HashMap;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows_numerics::{Matrix3x2, Vector2, Vector3};

use crate::pencereler::Resim;

/// Bütün renkler buradan gelir: çubuk, menüler ve ayar penceresi birlikte değişir.
pub struct Tema {
    pub ad: &'static str,
    /// ayar dosyasındaki adı
    pub kod: &'static str,
    pub zemin: u32, pub yazi: u32, pub soluk: u32, pub vurgu: u32,
    /// vurgu renginin üstüne yazılan
    pub ust: u32,
    /// zeminin üstüne ince katman olarak serilen
    pub ortu: u32,
    pub uyari: u32,
    /// Başlat işaretindeki yanan cam
    pub pencere: u32,
    /// seçim kartının arkası, yukarıdan aşağı
    pub fon: (u32, u32),
    pub acik: bool,
    /// siyah ve beyazdan başka renk kullanılmaz
    pub renksiz: bool,
    /// arkasında hareketli bir manzara var
    pub manzara: bool,
}
pub static TEMALAR: [Tema; 11] = [
    Tema { ad: "Kor", kod: "kor", zemin: 0x0c0c0d, yazi: 0xefece6, soluk: 0xbcb8b1, vurgu: 0xe9e2d3, ust: 0x1a1a1b, ortu: 0xffffff, uyari: 0xf2b33d, pencere: 0xe88b54, fon: (0x4a2c1e, 0x140e0c), acik: false, renksiz: false, manzara: false },
    Tema { ad: "Full gece", kod: "full", zemin: 0x000000, yazi: 0xe4e4e5, soluk: 0x98989b, vurgu: 0xd9d9db, ust: 0x000000, ortu: 0xffffff, uyari: 0xf2f2f3, pencere: 0xe4e4e5, fon: (0x262626, 0x000000), acik: false, renksiz: true, manzara: false },
    Tema { ad: "Gece", kod: "gece", zemin: 0x0a101d, yazi: 0xe8edf6, soluk: 0xa9b4c6, vurgu: 0xa8cbff, ust: 0x0a1830, ortu: 0xdbe7ff, uyari: 0xf2b33d, pencere: 0x7fb0ff, fon: (0x29528c, 0x0d1830), acik: false, renksiz: false, manzara: false },
    Tema { ad: "Akşam", kod: "aksam", zemin: 0x160e15, yazi: 0xf4eaec, soluk: 0xc4b0b8, vurgu: 0xf3b39b, ust: 0x2b120c, ortu: 0xffe6ee, uyari: 0xf7c948, pencere: 0xf29a80, fon: (0xa8506a, 0x2e1836), acik: false, renksiz: false, manzara: false },
    Tema { ad: "Orman", kod: "orman", zemin: 0x0b120e, yazi: 0xe9f0e8, soluk: 0xa9b8aa, vurgu: 0xb5d6a2, ust: 0x10200d, ortu: 0xe6ffe9, uyari: 0xf2b33d, pencere: 0x9ccb84, fon: (0x3c7053, 0x10231a), acik: false, renksiz: false, manzara: false },
    Tema { ad: "Grafit", kod: "grafit", zemin: 0x1d1e21, yazi: 0xf1f2f4, soluk: 0xb4b7bd, vurgu: 0xe3e6ec, ust: 0x1d1e21, ortu: 0xffffff, uyari: 0xf2b33d, pencere: 0x9fb0c9, fon: (0x737b87, 0x2f3238), acik: false, renksiz: false, manzara: false },
    Tema { ad: "Sis", kod: "sis", zemin: 0xf2f0eb, yazi: 0x1f2426, soluk: 0x566064, vurgu: 0x2f6460, ust: 0xffffff, ortu: 0x10201f, uyari: 0xb86a00, pencere: 0x2f8078, fon: (0x9db7b8, 0xdfe5e1), acik: true, renksiz: false, manzara: false },
    Tema { ad: "Kıyı", kod: "kiyi", zemin: 0x06090f, yazi: 0xe8eef6, soluk: 0xa6b3c5, vurgu: 0xbdd0ec, ust: 0x0b1524, ortu: 0xdce8ff, uyari: 0xf2b33d, pencere: 0xa9c4ea, fon: (0x2c3f59, 0x090e17), acik: false, renksiz: false, manzara: true },
    Tema { ad: "Sakura", kod: "sakura", zemin: 0x130d14, yazi: 0xf7edf2, soluk: 0xc6b0bd, vurgu: 0xf0b4c8, ust: 0x2c1019, ortu: 0xffe6f0, uyari: 0xf7c948, pencere: 0xee9ab6, fon: (0x8a4c66, 0x24131d), acik: false, renksiz: false, manzara: true },
    Tema { ad: "Fırtına", kod: "firtina", zemin: 0x080b12, yazi: 0xe9edf5, soluk: 0xa9b2c2, vurgu: 0xb6c4ec, ust: 0x0e1526, ortu: 0xdfe8ff, uyari: 0xf2b33d, pencere: 0x94aaf0, fon: (0x3b485f, 0x0b1018), acik: false, renksiz: false, manzara: true },
    Tema { ad: "Son Sefer", kod: "sefer", zemin: 0x090d12, yazi: 0xf0ede6, soluk: 0xb2b7bf, vurgu: 0xf0c78c, ust: 0x241503, ortu: 0xe6eeff, uyari: 0xf7a23d, pencere: 0xf0b060, fon: (0x2a384c, 0x0b1017), acik: false, renksiz: false, manzara: true },
];
static SECILI: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
pub fn tema() -> &'static Tema { &TEMALAR[SECILI.load(std::sync::atomic::Ordering::Relaxed)] }
pub fn tema_sec(i: i32) { SECILI.store((i.max(0) as usize).min(TEMALAR.len() - 1), std::sync::atomic::Ordering::Relaxed); }
/// Seçili kartın çerçevesi
pub fn secim() -> u32 { if tema().renksiz { 0xbcbcc0 } else { tema().vurgu } }
/// Kaydırıcı topuzu
pub fn topuz() -> u32 { if tema().renksiz { 0xededee } else { 0xffffff } }
pub fn murekkep() -> D2D1_COLOR_F { renk(tema().yazi, 1.0) }
pub fn silik() -> D2D1_COLOR_F { renk(tema().soluk, 1.0) }

pub const fn renk(h: u32, a: f32) -> D2D1_COLOR_F {
    D2D1_COLOR_F { r: ((h >> 16) & 255) as f32 / 255.0, g: ((h >> 8) & 255) as f32 / 255.0, b: (h & 255) as f32 / 255.0, a }
}
pub fn sure(ms: i64) -> windows::Foundation::TimeSpan { windows::Foundation::TimeSpan { Duration: ms * 10_000 } }
pub fn ui(h: u32, a: f32) -> Color {
    Color { A: (a * 255.0).round() as u8, R: (h >> 16) as u8, G: (h >> 8) as u8, B: h as u8 }
}
pub fn dik(l: f32, t: f32, r: f32, b: f32) -> D2D_RECT_F {
    D2D_RECT_F { left: l, top: t, right: r, bottom: b }
}

pub struct Cizer {
    pub comp: Compositor,
    aygit: CompositionGraphicsDevice,
    pub dw: IDWriteFactory,
    dc: ID2D1DeviceContext,
    /// tek renkli simgeler, temaya göre yeniden boyanır
    tekler: RefCell<Vec<(ID2D1Bitmap1, Resim, bool)>>,
    bicimler: RefCell<HashMap<(u32, i32, i32, u8), IDWriteTextFormat>>,
    _kuyruk: DispatcherQueueController,
}

impl Cizer {
    pub fn yeni() -> Result<Self> {
        unsafe {
            let kuyruk = CreateDispatcherQueueController(DispatcherQueueOptions {
                dwSize: size_of::<DispatcherQueueOptions>() as u32,
                threadType: DQTYPE_THREAD_CURRENT,
                apartmentType: DQTAT_COM_NONE,
            })?;
            let comp = Compositor::new()?;
            let mut d3d = None;
            D3D11CreateDevice(None, D3D_DRIVER_TYPE_WARP, HMODULE::default(), D3D11_CREATE_DEVICE_BGRA_SUPPORT, None, D3D11_SDK_VERSION, Some(&mut d3d), None, None)?;
            let dxgi: IDXGIDevice = d3d.unwrap().cast()?;
            let fab: ID2D1Factory1 = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
            let d2d = fab.CreateDevice(&dxgi)?;
            let aygit = comp.cast::<ICompositorInterop>()?.CreateGraphicsDevice(&d2d)?;
            let dw = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;
            let dc = d2d.CreateDeviceContext(D2D1_DEVICE_CONTEXT_OPTIONS_NONE)?;
            Ok(Self { comp, aygit, dw, dc, tekler: RefCell::default(), bicimler: RefCell::default(), _kuyruk: kuyruk })
        }
    }

    pub fn hedef(&self, h: HWND) -> Result<(DesktopWindowTarget, ContainerVisual)> {
        let hedef = unsafe { self.comp.cast::<ICompositorDesktopInterop>()?.CreateDesktopWindowTarget(h, true)? };
        let kok = self.comp.CreateContainerVisual()?;
        hedef.SetRoot(&kok)?;
        Ok((hedef, kok))
    }

    /// Boyut değişirken biriken eski resimlerin belleğini geri verir.
    pub fn topla(&self) { let _ = self.aygit.Trim(); }

    pub fn tuval(&self, en: f32, boy: f32) -> Result<Tuval> {
        let y = self.aygit.CreateDrawingSurface(
            windows::Foundation::Size { Width: en.ceil().max(1.0), Height: boy.ceil().max(1.0) },
            DirectXPixelFormat::B8G8R8A8UIntNormalized,
            DirectXAlphaMode::Premultiplied,
        )?;
        let firca = self.comp.CreateSurfaceBrushWithSurface(&y)?;
        firca.SetStretch(CompositionStretch::Fill)?;
        Ok(Tuval { ic: y.cast()?, firca, en: en.ceil(), boy: boy.ceil() })
    }

    /// Bir kez çizilen, sonra hazır duran resim.
    pub fn yuzey(&self, en: f32, boy: f32, ciz: impl FnOnce(&ID2D1DeviceContext) -> Result<()>) -> Result<CompositionSurfaceBrush> {
        let t = self.tuval(en, boy)?;
        t.ciz(ciz)?;
        Ok(t.firca)
    }

    /// Deneme: çizileni ekrana koymadan noktalarıyla verir (BGRA)
    #[cfg(test)]
    pub fn bellekte(&self, en: u32, boy: u32, ciz: impl FnOnce(&ID2D1DeviceContext) -> Result<()>) -> Result<Vec<u8>> {
        unsafe {
            let bicim = D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED };
            let yap = |o| self.dc.CreateBitmap(D2D_SIZE_U { width: en, height: boy }, None, 0, &D2D1_BITMAP_PROPERTIES1 { pixelFormat: bicim, dpiX: 96.0, dpiY: 96.0, bitmapOptions: o, ..Default::default() });
            let (a, b) = (yap(D2D1_BITMAP_OPTIONS_TARGET)?, yap(D2D1_BITMAP_OPTIONS_CPU_READ | D2D1_BITMAP_OPTIONS_CANNOT_DRAW)?);
            self.dc.SetTarget(&a);
            self.dc.BeginDraw();
            self.dc.Clear(None);
            let r = ciz(&self.dc);
            self.dc.EndDraw(None, None)?;
            self.dc.SetTarget(None);
            r?;
            b.CopyFromBitmap(None, &a, None)?;
            let m = b.Map(D2D1_MAP_OPTIONS_READ)?;
            let v = (0..boy).flat_map(|y| std::slice::from_raw_parts(m.bits.add((y * m.pitch) as usize), en as usize * 4).to_vec()).collect();
            b.Unmap()?;
            Ok(v)
        }
    }

    pub fn bitmap(&self, r: &Resim) -> Result<ID2D1Bitmap1> {
        let o = D2D1_BITMAP_PROPERTIES1 { pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED }, dpiX: 96.0, dpiY: 96.0, ..Default::default() };
        unsafe { self.dc.CreateBitmap(D2D_SIZE_U { width: r.en, height: r.boy }, Some(r.veri.as_ptr() as _), r.en * 4, &o) }
    }

    /// Uygulama simgesi. Beyaz çizgili olan açık temada, siyah olan koyu temada yazı rengini alır.
    pub fn simge(&self, r: &Resim) -> Result<ID2D1Bitmap1> {
        let b = self.bitmap(r)?;
        if let Some(ak) = r.tek_renk() {
            let mut l = self.tekler.borrow_mut();
            if l.len() >= 48 { l.remove(0); }
            l.push((b.clone(), r.clone(), ak));
            Self::boya(&b, r, ak)?;
        }
        Ok(b)
    }
    fn boya(b: &ID2D1Bitmap1, r: &Resim, ak: bool) -> Result<()> {
        let yeni = if ak == tema().acik { Some(r.boya(tema().yazi)) } else { None };
        unsafe { b.CopyFromMemory(None, yeni.as_ref().unwrap_or(&r.veri).as_ptr() as _, r.en * 4) }
    }
    pub fn simgeleri_boya(&self) -> Result<()> {
        for (b, r, ak) in self.tekler.borrow().iter() { Self::boya(b, r, *ak)?; }
        Ok(())
    }

    pub fn parca(&self, f: &CompositionBrush, x: f32, y: f32, en: f32, boy: f32) -> Result<SpriteVisual> {
        let v = self.comp.CreateSpriteVisual()?;
        v.SetBrush(f)?;
        v.SetOffset(v3(x, y))?;
        v.SetSize(v2(en, boy))?;
        Ok(v)
    }

    pub fn duz(&self, h: u32, a: f32) -> Result<CompositionBrush> {
        self.comp.CreateColorBrushWithColor(ui(h, a))?.cast()
    }

    /// Ortası esneyen resim: çubuk genişlerken yeniden çizmek gerekmez.
    pub fn esneyen(&self, f: &CompositionSurfaceBrush, kenar: f32) -> Result<CompositionBrush> {
        let n = self.comp.CreateNineGridBrush()?;
        n.SetSource(f)?;
        n.SetInsets(kenar)?;
        n.cast()
    }

    /// Dil değişince yazı biçimleri de onunla kurulur: Japonca ile Çince aynı harfi ayrı çizer.
    pub fn bicimleri_birak(&self) { self.bicimler.borrow_mut().clear(); }
    /// Yazı biçimi. Aynısı ikinci kez kurulmaz.
    pub fn bicim(&self, boy: f32, kalin: i32, hiza: DWRITE_TEXT_ALIGNMENT) -> Result<IDWriteTextFormat> { self.bicim_(boy, kalin, hiza, 0) }
    /// tur: 0 düz yazı, 1 simge yazısı, 2 iki satıra bölünen yazı; 4 eklenirse sağdan sola dizilir
    pub fn bicim_(&self, boy: f32, kalin: i32, hiza: DWRITE_TEXT_ALIGNMENT, tur: u8) -> Result<IDWriteTextFormat> {
        let k = ((boy * 10.0) as u32, kalin, hiza.0, tur);
        if let Some(b) = self.bicimler.borrow().get(&k) { return Ok(b.clone()); }
        let (tur, sagdan) = (tur & 3, tur & 4 != 0);
        unsafe {
            let ad = if tur == 1 { w!("Segoe Fluent Icons") } else if boy >= 24.0 { w!("Segoe UI Variable Display") } else { YAZI_TIPI };
            let b = self.dw.CreateTextFormat(ad, None, DWRITE_FONT_WEIGHT(kalin), DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_STRETCH_NORMAL, boy, &windows::core::HSTRING::from(crate::dil::etiket()))?;
            b.SetTextAlignment(hiza)?;
            if sagdan { b.SetReadingDirection(DWRITE_READING_DIRECTION_RIGHT_TO_LEFT)?; }
            b.SetParagraphAlignment(if tur == 2 { DWRITE_PARAGRAPH_ALIGNMENT_NEAR } else { DWRITE_PARAGRAPH_ALIGNMENT_CENTER })?;
            b.SetWordWrapping(if tur == 2 { DWRITE_WORD_WRAPPING_WRAP } else { DWRITE_WORD_WRAPPING_NO_WRAP })?;
            let isaret = self.dw.CreateEllipsisTrimmingSign(&b)?;
            b.SetTrimming(&DWRITE_TRIMMING { granularity: DWRITE_TRIMMING_GRANULARITY_CHARACTER, ..Default::default() }, &isaret)?;
            self.bicimler.borrow_mut().insert(k, b.clone());
            Ok(b)
        }
    }

    /// Bu yazı bu puntoda ne kadar yer tutar; dile göre genişleyen düğme ve menüler için
    pub fn en(&self, y: &str, punto: f32, kalin: i32) -> f32 { self.bicim(punto, kalin, DWRITE_TEXT_ALIGNMENT_LEADING).and_then(|b| self.olc(y, &b)).unwrap_or(0.0).ceil() }
    pub fn olc(&self, y: &str, b: &IDWriteTextFormat) -> Result<f32> {
        let u: Vec<u16> = y.encode_utf16().collect();
        unsafe {
            let l = if tam_piksel(y, b) { self.dw.CreateGdiCompatibleTextLayout(&u, b, 4000.0, 200.0, 1.0, None, true)? } else { self.dw.CreateTextLayout(&u, b, 4000.0, 200.0)? };
            let mut m = DWRITE_TEXT_METRICS::default();
            l.GetMetrics(&mut m)?;
            Ok(m.widthIncludingTrailingWhitespace)
        }
    }
}

pub struct Tuval { ic: ICompositionDrawingSurfaceInterop, pub firca: CompositionSurfaceBrush, pub en: f32, pub boy: f32 }
impl Tuval {
    pub fn ciz(&self, ciz: impl FnOnce(&ID2D1DeviceContext) -> Result<()>) -> Result<()> {
        unsafe {
            let mut o = POINT::default();
            let dc: ID2D1DeviceContext = self.ic.BeginDraw(None, &mut o)?;
            dc.SetDpi(96.0, 96.0);
            dc.SetTransform(&Matrix3x2::translation(o.x as f32, o.y as f32));
            dc.Clear(Some(&renk(0, 0.0)));
            let s = ciz(&dc);
            self.ic.EndDraw()?;
            s
        }
    }
}

/// Gölge, cam zemin ve ince kenar. Çubuk ve bütün paneller aynı camı kullanır.
pub struct Cam { pub kutu: ContainerVisual, golge: Option<SpriteVisual>, cam: ContainerVisual, kirpma: RectangleClip, pub kenar: SpriteVisual, yay: f32, dus: f32 }
impl Cam {
    pub fn yeni(c: &Cizer, s: f32, kose: f32, ton: f32, golgeli: bool) -> Result<Self> {
        let k = &c.comp;
        let (r, yay, dus) = (kose * s, (34.0 * s).round(), (8.0 * s).round());
        let kutu = k.CreateContainerVisual()?;
        let cocuk = kutu.Children()?;
        let ic = 2.0 * r + 8.0 * s; // esneyen resmin iç ölçüsü
        let golge = if golgeli {
            let g = c.yuzey(ic + 2.0 * yay, ic + 2.0 * yay, |dc| unsafe {
                for i in 0..34 {
                    let t = i as f32 / 34.0;
                    let d = yay * (1.0 - t);
                    let f = dc.CreateSolidColorBrush(&renk(0, 0.028 * t), None)?;
                    dc.FillRoundedRectangle(&yuvar(dik(yay - d, yay - d, yay + ic + d, yay + ic + d), r + d), &f);
                }
                Ok(())
            })?;
            let v = c.parca(&c.esneyen(&g, yay + r + 2.0 * s)?, 0.0, 0.0, 1.0, 1.0)?;
            cocuk.InsertAtTop(&v)?;
            Some(v)
        } else { None };
        let cam = k.CreateContainerVisual()?;
        let kirpma = k.CreateRectangleClip()?;
        let q = v2(r, r);
        kirpma.SetTopLeftRadius(q)?; kirpma.SetTopRightRadius(q)?; kirpma.SetBottomLeftRadius(q)?; kirpma.SetBottomRightRadius(q)?;
        cam.SetClip(&kirpma)?;
        for f in [k.CreateHostBackdropBrush()?.cast()?, c.duz(tema().zemin, if tema().renksiz { 1.0 } else if tema().acik { 1.0 - (1.0 - ton) * 0.12 } else { ton })?] {
            let v = c.parca(&f, 0.0, 0.0, 0.0, 0.0)?;
            v.SetRelativeSizeAdjustment(v2(1.0, 1.0))?;
            cam.Children()?.InsertAtTop(&v)?;
        }
        cocuk.InsertAtTop(&cam)?;
        let kenar = c.parca(&Self::kenar_fircasi(c, s, r)?, 0.0, 0.0, 1.0, 1.0)?;
        cocuk.InsertAtTop(&kenar)?;
        Ok(Self { kutu, golge, cam, kirpma, kenar, yay, dus })
    }
    /// Camın üstten aydınlanan ince kenarı
    pub fn kenar_fircasi(c: &Cizer, s: f32, r: f32) -> Result<CompositionBrush> {
        let ic = 2.0 * r + 8.0 * s;
        let ke = c.yuzey(ic, ic, |dc| unsafe {
            // tam siyahta gölge görünmez, paneli arkasındaki koyu pencereden kenarı ayırır
            let k = if tema().renksiz { [0.25, 0.20, 0.18] } else { [0.24, 0.12, 0.09] };
            let d = [0.0, 0.45, 1.0].into_iter().zip(k).map(|(p, a)| D2D1_GRADIENT_STOP { position: p, color: renk(tema().ortu, a) }).collect::<Vec<_>>();
            let g = dc.cast::<ID2D1RenderTarget>()?.CreateGradientStopCollection(&d, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP)?;
            let f = dc.CreateLinearGradientBrush(&D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES { startPoint: v2(0.0, 0.0), endPoint: v2(0.0, ic) }, None, &g)?;
            dc.DrawRoundedRectangle(&yuvar(dik(0.5, 0.5, ic - 0.5, ic - 0.5), r - 0.5), &f, 1.0, None);
            Ok(())
        })?;
        c.esneyen(&ke, r + 2.0 * s)
    }
    pub fn yerles(&self, x: f32, y: f32, en: f32, boy: f32) -> Result<()> {
        if let Some(g) = &self.golge {
            g.SetOffset(v3(x - self.yay, y - self.yay + self.dus))?;
            g.SetSize(v2(en + 2.0 * self.yay, boy + 2.0 * self.yay))?;
        }
        self.cam.SetOffset(v3(x, y))?;
        self.cam.SetSize(v2(en, boy))?;
        self.kirpma.SetRight(en)?;
        self.kirpma.SetBottom(boy)?;
        self.kenar.SetOffset(v3(x, y))?;
        self.kenar.SetSize(v2(en, boy))
    }
}

/// Panellerin içini çizen kalem. Ölçüler tasarım pikselidir, ekran ölçeği burada uygulanır.
pub struct Kalem<'a> { pub dc: &'a ID2D1DeviceContext, pub c: &'a Cizer, pub s: f32, /** sağdan sola yazılan dilde panelin genişliği: her şey bunun karşı yanına çizilir, 0 ise olduğu yere */ pub ayna: f32 }
#[derive(Clone, Copy, PartialEq)]
pub enum Hiza { Sol, Orta, Sag }
impl Kalem<'_> {
    fn r(&self, r: D2D_RECT_F) -> D2D_RECT_F {
        let (a, b) = if self.ayna > 0.0 { (self.ayna - r.right, self.ayna - r.left) } else { (r.left, r.right) };
        dik(a * self.s, r.top * self.s, b * self.s, r.bottom * self.s)
    }
    fn bicim(&self, boy: f32, kalin: i32, h: DWRITE_TEXT_ALIGNMENT, tur: u8) -> Result<IDWriteTextFormat> { self.c.bicim_(boy * self.s, kalin, h, if self.ayna > 0.0 && tur != 1 { tur | 4 } else { tur }) }
    pub fn kutu(&self, r: D2D_RECT_F, k: f32, h: u32, a: f32) -> Result<()> {
        unsafe { let f = self.dc.CreateSolidColorBrush(&renk(h, a), None)?; self.dc.FillRoundedRectangle(&yuvar(self.r(r), k * self.s), &f); }
        Ok(())
    }
    /// Yukarıdan aşağı renk geçişli kutu
    pub fn gecisli(&self, r: D2D_RECT_F, k: f32, (ust, alt): (u32, u32), a: f32) -> Result<()> {
        let r = self.r(r);
        unsafe {
            let d = [D2D1_GRADIENT_STOP { position: 0.0, color: renk(ust, a) }, D2D1_GRADIENT_STOP { position: 1.0, color: renk(alt, a) }];
            let g = self.dc.cast::<ID2D1RenderTarget>()?.CreateGradientStopCollection(&d, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP)?;
            let f = self.dc.CreateLinearGradientBrush(&D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES { startPoint: v2(0.0, r.top), endPoint: v2(0.0, r.bottom) }, None, &g)?;
            self.dc.FillRoundedRectangle(&yuvar(r, k * self.s), &f);
        }
        Ok(())
    }
    /// Ortasından kenarına renk geçişli kutu
    pub fn isikli(&self, r: D2D_RECT_F, k: f32, (orta, kenar): (u32, u32)) -> Result<()> {
        let r = self.r(r);
        unsafe {
            let d = [D2D1_GRADIENT_STOP { position: 0.0, color: renk(orta, 1.0) }, D2D1_GRADIENT_STOP { position: 1.0, color: renk(kenar, 1.0) }];
            let g = self.dc.cast::<ID2D1RenderTarget>()?.CreateGradientStopCollection(&d, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP)?;
            let o = D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES { center: v2((r.left + r.right) / 2.0, (r.top + r.bottom) / 2.0), radiusX: (r.right - r.left) * 0.62, radiusY: (r.bottom - r.top) * 0.85, ..Default::default() };
            let f = self.dc.CreateRadialGradientBrush(&o, None, &g)?;
            self.dc.FillRoundedRectangle(&yuvar(r, k * self.s), &f);
        }
        Ok(())
    }
    /// Kutunun içine çizilen kenar
    pub fn cerceve(&self, r: D2D_RECT_F, k: f32, kalin: f32, h: u32, a: f32) -> Result<()> {
        let (r, n) = (self.r(r), (kalin * self.s).round().max(1.0));
        unsafe {
            let f = self.dc.CreateSolidColorBrush(&renk(h, a), None)?;
            self.dc.DrawRoundedRectangle(&yuvar(dik(r.left + n / 2.0, r.top + n / 2.0, r.right - n / 2.0, r.bottom - n / 2.0), k * self.s - n / 2.0), &f, n, None);
        }
        Ok(())
    }
    /// Ucu yuvarlak düz çizgi
    #[allow(clippy::too_many_arguments)]
    pub fn cizgi(&self, x: f32, y: f32, x2: f32, y2: f32, kalin: f32, h: u32) -> Result<()> {
        unsafe {
            let f = self.dc.CreateSolidColorBrush(&renk(h, 1.0), None)?;
            let st = self.dc.GetFactory()?.CreateStrokeStyle(&D2D1_STROKE_STYLE_PROPERTIES { startCap: D2D1_CAP_STYLE_ROUND, endCap: D2D1_CAP_STYLE_ROUND, ..Default::default() }, None)?;
            let g = |x: f32| if self.ayna > 0.0 { self.ayna - x } else { x } * self.s;
            self.dc.DrawLine(v2(g(x), y * self.s), v2(g(x2), y2 * self.s), &f, kalin * self.s, &st);
        }
        Ok(())
    }
    /// Başlat işareti, çerçevelerin içinde gösterilmek için
    pub fn isaret(&self, i: i32, r: D2D_RECT_F) -> Result<()> {
        let r = self.r(r);
        isaret(self.dc, i, (r.left.round(), r.top.round()), (r.right - r.left).round(), false)
    }
    pub fn yazi(&self, t: &str, r: D2D_RECT_F, boy: f32, kalin: i32, h: Hiza, c: D2D1_COLOR_F) -> Result<()> {
        let h = match h { Hiza::Sol => DWRITE_TEXT_ALIGNMENT_LEADING, Hiza::Orta => DWRITE_TEXT_ALIGNMENT_CENTER, Hiza::Sag => DWRITE_TEXT_ALIGNMENT_TRAILING };
        yaz(self.dc, t, &self.bicim(boy, kalin, h, 0)?, self.r(r), c)
    }
    pub fn ikon(&self, t: &str, r: D2D_RECT_F, boy: f32, c: D2D1_COLOR_F) -> Result<()> {
        // geri ve ileri okları da okuma yönüne döner
        let t = match t { "\u{E72B}" if self.ayna > 0.0 => "\u{E72A}", "\u{E76C}" if self.ayna > 0.0 => "\u{E76B}", t => t };
        yaz(self.dc, t, &self.bicim(boy, 400, DWRITE_TEXT_ALIGNMENT_CENTER, 1)?, self.r(r), c)
    }
    /// Ortalı, sığmazsa ikinci satıra geçen ad.
    pub fn yazi_sar(&self, t: &str, r: D2D_RECT_F, boy: f32) -> Result<()> {
        yaz(self.dc, t, &self.bicim(boy, 400, DWRITE_TEXT_ALIGNMENT_CENTER, 2)?, self.r(r), murekkep())
    }
    /// Sola dayalı, en çok kutunun boyu kadar satıra bölünen yazı
    pub fn metin(&self, t: &str, r: D2D_RECT_F, boy: f32, c: D2D1_COLOR_F) -> Result<()> {
        yaz(self.dc, t, &self.bicim(boy, 400, DWRITE_TEXT_ALIGNMENT_LEADING, 2)?, self.r(r), c)
    }
    pub fn kirp(&self, r: Option<D2D_RECT_F>) {
        unsafe { match r { Some(r) => self.dc.PushAxisAlignedClip(&self.r(r), D2D1_ANTIALIAS_MODE_ALIASED), None => self.dc.PopAxisAlignedClip() } }
    }
    /// Köşeleri yuvarlak resim (şarkı kapağı)
    pub fn resim_yuvar(&self, b: &ID2D1Bitmap1, r: D2D_RECT_F, k: f32) -> Result<()> {
        let r = self.r(r);
        unsafe {
            let n = b.GetPixelSize();
            let f = self.dc.CreateBitmapBrush(b, Some(&D2D1_BITMAP_BRUSH_PROPERTIES1 { interpolationMode: D2D1_INTERPOLATION_MODE_HIGH_QUALITY_CUBIC, ..Default::default() }), None)?;
            f.SetTransform(&windows_numerics::Matrix3x2 { M11: (r.right - r.left) / n.width as f32, M22: (r.bottom - r.top) / n.height as f32, M31: r.left, M32: r.top, ..Default::default() });
            self.dc.FillRoundedRectangle(&yuvar(r, k * self.s), &f);
        }
        Ok(())
    }
    pub fn resim_tek(&self, b: &ID2D1Bitmap1, r: D2D_RECT_F) -> Result<()> { tek_renk_ciz(self.dc, b, self.r(r), murekkep()) }
    pub fn resim(&self, b: &ID2D1Bitmap1, r: D2D_RECT_F) {
        unsafe { self.dc.DrawBitmap(b, Some(&self.r(r)), 1.0, D2D1_INTERPOLATION_MODE_HIGH_QUALITY_CUBIC, None, None); }
    }
}
/// Kalanı gösteren halka. Oran 0 ile 1 arası, tepeden saat yönünde.
pub fn halka(dc: &ID2D1DeviceContext, x: f32, y: f32, r: f32, kalin: f32, oran: f32, c: D2D1_COLOR_F) -> Result<()> {
    unsafe {
        let f = dc.CreateSolidColorBrush(&renk(tema().ortu, 0.15), None)?;
        dc.DrawEllipse(&D2D1_ELLIPSE { point: v2(x, y), radiusX: r, radiusY: r }, &f, kalin, None);
        f.SetColor(&c);
        if oran >= 0.995 { dc.DrawEllipse(&D2D1_ELLIPSE { point: v2(x, y), radiusX: r, radiusY: r }, &f, kalin, None); return Ok(()); }
        if oran <= 0.0 { return Ok(()); }
        let a = oran * std::f32::consts::TAU;
        let g = dc.GetFactory()?.CreatePathGeometry()?;
        let k = g.Open()?;
        k.BeginFigure(v2(x, y - r), D2D1_FIGURE_BEGIN_HOLLOW);
        k.AddArc(&D2D1_ARC_SEGMENT { point: v2(x + r * a.sin(), y - r * a.cos()), size: D2D_SIZE_F { width: r, height: r }, rotationAngle: 0.0, sweepDirection: D2D1_SWEEP_DIRECTION_CLOCKWISE, arcSize: if oran > 0.5 { D2D1_ARC_SIZE_LARGE } else { D2D1_ARC_SIZE_SMALL } });
        k.EndFigure(D2D1_FIGURE_END_OPEN);
        k.Close()?;
        let st = dc.GetFactory()?.CreateStrokeStyle(&D2D1_STROKE_STYLE_PROPERTIES { startCap: D2D1_CAP_STYLE_ROUND, endCap: D2D1_CAP_STYLE_ROUND, ..Default::default() }, None)?;
        dc.DrawGeometry(&g, &f, kalin, &st);
    }
    Ok(())
}
pub fn icinde(r: &D2D_RECT_F, x: f32, y: f32) -> bool { x >= r.left && x < r.right && y >= r.top && y < r.bottom }

pub fn yaz(dc: &ID2D1DeviceContext, y: &str, b: &IDWriteTextFormat, r: D2D_RECT_F, c: D2D1_COLOR_F) -> Result<()> {
    let u: Vec<u16> = y.encode_utf16().collect();
    unsafe {
        dc.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
        let f = dc.CreateSolidColorBrush(&c, None)?;
        dc.DrawText(&u, b, &r, &f, D2D1_DRAW_TEXT_OPTIONS_NONE, if tam_piksel(y, b) { DWRITE_MEASURING_MODE_GDI_NATURAL } else { DWRITE_MEASURING_MODE_NATURAL });
    }
    Ok(())
}
/// 13 piksel ve altında harflerin dikey çizgileri iki piksele bölününce yazı bulanık durur. Boyu tam sayı olan küçük yazıda harfler tam piksel adımlarla dizilir.
/// Harfleri birbirine bağlanan yazılarda dizgiye dokunulmaz.
fn tam_piksel(y: &str, b: &IDWriteTextFormat) -> bool { let n = unsafe { b.GetFontSize() }; n <= 13.0 && n.fract() == 0.0 && y.chars().all(|c| c < '\u{530}' || ('\u{2000}'..'\u{2100}').contains(&c)) }
pub fn yuvar(r: D2D_RECT_F, k: f32) -> D2D1_ROUNDED_RECT { D2D1_ROUNDED_RECT { rect: r, radiusX: k, radiusY: k } }
pub fn v2(x: f32, y: f32) -> Vector2 { Vector2 { X: x, Y: y } }
pub fn v3(x: f32, y: f32) -> Vector3 { Vector3 { X: x, Y: y, Z: 0.0 } }
pub const YAZI_TIPI: windows::core::PCWSTR = w!("Segoe UI Variable Text");

/// Başlat işareti: tek bir pencerenin dört camı. Camların kenarı tam piksele oturur, yalnız pencerenin dış köşeleri yuvarlaktır.
/// 0 bir camı yanan, 1 düz, 2 kor geçişli. Başlat açıkken camlar birer piksel aralanır.
pub fn isaret(dc: &ID2D1DeviceContext, i: i32, (x0, y0): (f32, f32), n: f32, acik: bool) -> Result<()> {
    unsafe {
        let ara = (n * 0.06).round().max(2.0);
        // iki cam ve arası, kutunun ortasına tam sayıyla oturacak kadar
        let cam = ((n * 0.82 - ara) / 2.0).round();
        let ara = if (n - 2.0 * cam - ara) % 2.0 == 0.0 { ara } else { ara + if ara > 2.0 { -1.0 } else { 1.0 } };
        let (ara, en) = if acik { (ara + 2.0, 2.0 * cam + ara + 2.0) } else { (ara, 2.0 * cam + ara) };
        let (x, y) = (x0 + ((n - en) / 2.0).round(), y0 + ((n - en) / 2.0).round());
        let dis = yuvar(dik(x, y, x + en, y + en), en * 0.25);
        let duz = dc.CreateSolidColorBrush(&murekkep(), None)?;
        let yanan = dc.CreateSolidColorBrush(&karis(tema().pencere, 0xffffff, if acik { 0.14 } else { 0.0 }), None)?;
        let (ust, alt) = if tema().renksiz { (renk(0xf0f0f1, 1.0), renk(0xc4c4c8, 1.0)) } else if tema().acik { (karis(tema().pencere, 0xffffff, 0.28), karis(tema().pencere, 0, 0.18)) } else if tema().kod == "kor" { (renk(0xffd1a0, 1.0), renk(0xdb6c3c, 1.0)) } else { (karis(tema().pencere, 0xffffff, 0.52), karis(tema().pencere, 0, 0.08)) };
        let d = [D2D1_GRADIENT_STOP { position: 0.0, color: ust }, D2D1_GRADIENT_STOP { position: 1.0, color: alt }];
        let g = dc.cast::<ID2D1RenderTarget>()?.CreateGradientStopCollection(&d, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP)?;
        let gecis = dc.CreateLinearGradientBrush(&D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES { startPoint: v2(x, y), endPoint: v2(x + en, y + en) }, None, &g)?;
        // Full gece: dolu cam beyaz, boş cam siyah ve ince çizgili
        let cizgi = (n * 0.04).round().max(1.0);
        let siyah = dc.CreateSolidColorBrush(&renk(tema().zemin, 1.0), None)?;
        let ince = dc.CreateSolidColorBrush(&renk(tema().yazi, if i == 0 { 0.75 } else { 1.0 }), None)?;
        for k in 0..4 {
            let (a, b) = (x + (k % 2) as f32 * (cam + ara), y + (k / 2) as f32 * (cam + ara));
            if tema().renksiz && (i == 1 || (i == 0 && k != 3)) {
                let cam_ = |yay| bos_cam(dc, (a + cizgi / 2.0, b + cizgi / 2.0), cam - cizgi, en * 0.25 - cizgi / 2.0, k, yay);
                let g = cam_(false)?;
                dc.FillGeometry(&g, &siyah, None);
                dc.DrawGeometry(&g, &ince, cizgi, None);
                // yuvarlak köşe piksellere dağılıp sönük kalmasın diye bir kat daha alır
                dc.DrawGeometry(&cam_(true)?, &ince, cizgi, None);
                continue;
            }
            dc.PushAxisAlignedClip(&dik(a, b, a + cam, b + cam), D2D1_ANTIALIAS_MODE_ALIASED);
            match (i, k) {
                _ if tema().renksiz => dc.FillRoundedRectangle(&dis, &gecis),
                (2, _) => dc.FillRoundedRectangle(&dis, &gecis),
                (0, 3) => dc.FillRoundedRectangle(&dis, &yanan),
                _ => dc.FillRoundedRectangle(&dis, &duz),
            }
            dc.PopAxisAlignedClip();
        }
    }
    Ok(())
}
/// Yalnız pencerenin dışına bakan köşesi yuvarlak olan cam. k: 0 sol üst, 1 sağ üst, 2 sol alt, 3 sağ alt.
fn bos_cam(dc: &ID2D1DeviceContext, (x, y): (f32, f32), n: f32, r: f32, k: i32, yalniz_yay: bool) -> Result<ID2D1PathGeometry> {
    // sol üst cam çizilir, öbürleri onun aynadaki hâlidir
    let p = |u: f32, v: f32| v2(if k % 2 == 1 { x + n - u } else { x + u }, if k / 2 == 1 { y + n - v } else { y + v });
    let yon = if k == 0 || k == 3 { D2D1_SWEEP_DIRECTION_CLOCKWISE } else { D2D1_SWEEP_DIRECTION_COUNTER_CLOCKWISE };
    unsafe {
        let g = dc.GetFactory()?.CreatePathGeometry()?;
        let s = g.Open()?;
        s.BeginFigure(p(0.0, r), if yalniz_yay { D2D1_FIGURE_BEGIN_HOLLOW } else { D2D1_FIGURE_BEGIN_FILLED });
        s.AddArc(&D2D1_ARC_SEGMENT { point: p(r, 0.0), size: D2D_SIZE_F { width: r, height: r }, rotationAngle: 0.0, sweepDirection: yon, arcSize: D2D1_ARC_SIZE_SMALL });
        if !yalniz_yay { for (u, v) in [(n, 0.0), (n, n), (0.0, n)] { s.AddLine(p(u, v)); } }
        s.EndFigure(if yalniz_yay { D2D1_FIGURE_END_OPEN } else { D2D1_FIGURE_END_CLOSED });
        s.Close()?;
        g.cast()
    }
}
fn karis(a: u32, b: u32, o: f32) -> D2D1_COLOR_F {
    let (a, b) = (renk(a, 1.0), renk(b, 1.0));
    D2D1_COLOR_F { r: a.r + (b.r - a.r) * o, g: a.g + (b.g - a.g) * o, b: a.b + (b.b - a.b) * o, a: 1.0 }
}

/// Renkli bir simgenin yalnız açık çizgilerini tek renkte çizer: Claude'un turuncu kutusu gider, beyaz işareti kalır.
pub fn tek_renk_ciz(dc: &ID2D1DeviceContext, b: &ID2D1Bitmap1, r: D2D_RECT_F, c: D2D1_COLOR_F) -> Result<()> {
    unsafe {
        let e = dc.CreateEffect(&CLSID_D2D1ColorMatrix)?;
        e.SetInput(0, b, true);
        // sütunlar: kırmızı, yeşil, mavi, saydamlık. Mavisi az olan renkler silinir.
        let m: [f32; 20] = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.667, 0.0, 0.0, 0.0, 1.0, c.r, c.g, c.b, -1.667];
        e.SetValue(D2D1_COLORMATRIX_PROP_COLOR_MATRIX.0 as u32, D2D1_PROPERTY_TYPE_MATRIX_5X4, std::slice::from_raw_parts(m.as_ptr() as *const u8, 80))?;
        let g = b.GetSize();
        let mut eski = Matrix3x2::default();
        dc.GetTransform(&mut eski);
        let (ox, oy) = ((r.right - r.left) / g.width, (r.bottom - r.top) / g.height);
        dc.SetTransform(&(Matrix3x2 { M11: ox, M12: 0.0, M21: 0.0, M22: oy, M31: r.left, M32: r.top } * eski));
        dc.DrawImage(&e.GetOutput()?, None, None, D2D1_INTERPOLATION_MODE_HIGH_QUALITY_CUBIC, D2D1_COMPOSITE_MODE_SOURCE_OVER);
        dc.SetTransform(&eski);
    }
    Ok(())
}

/// Küçük yazının hangi ayarla en net durduğu: PERVAZ_RESIM/yazi.txt satırlarını alt alta çizer (tip|kalınlık|boy|ölçü 0-2|biçim 0-6|karşıtlık|renk)
#[test]
#[ignore]
fn yazi_kiyas() {
    use windows::Win32::Graphics::DirectWrite::*;
    let yol = std::env::var("PERVAZ_RESIM").unwrap();
    let c = Cizer::yeni().unwrap();
    let fab: IDWriteFactory1 = c.dw.cast().unwrap();
    let l = std::fs::read_to_string(format!("{yol}/yazi.txt")).unwrap();
    let l: Vec<Vec<&str>> = l.lines().filter(|x| !x.is_empty()).map(|x| x.split('|').collect()).collect();
    let (en, boy) = (330u32, 20 * l.len() as u32);
    let v = c.bellekte(en, boy, |dc| unsafe {
        dc.Clear(Some(&renk(0, 1.0)));
        dc.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
        for (i, a) in l.iter().enumerate() {
            let n = |j: usize| a[j].parse::<f32>().unwrap();
            let f = dc.CreateSolidColorBrush(&renk(u32::from_str_radix(a[6], 16).unwrap(), 1.0), None)?;
            dc.SetTextRenderingParams(&fab.CreateCustomRenderingParams(1.8, 0.5, n(5), 0.0, DWRITE_PIXEL_GEOMETRY_FLAT, DWRITE_RENDERING_MODE(n(4) as i32))?);
            let b = c.dw.CreateTextFormat(&windows::core::HSTRING::from(a[0]), None, DWRITE_FONT_WEIGHT(n(1) as i32), DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_STRETCH_NORMAL, n(2), w!("tr-TR"))?;
            let u: Vec<u16> = "%82  22:28  29 Ara Sal  Dosya Gezgini  %40".encode_utf16().collect();
            let y = 20.0 * i as f32 + 1.0;
            dc.DrawText(&u, &b, &dik(4.0, y, 330.0, y + 18.0), &f, D2D1_DRAW_TEXT_OPTIONS_NONE, DWRITE_MEASURING_MODE(n(3) as i32));
        }
        Ok(())
    }).unwrap();
    std::fs::write(format!("{yol}/yazi.raw"), v).unwrap();
}
