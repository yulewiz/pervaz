use crate::dil;
use std::path::Path;
use windows::{
    Win32::{
        Foundation::GENERIC_WRITE,
        Graphics::{
            Direct2D::{Common::*, *},
            DirectWrite::*,
            Dxgi::Common::*,
            Imaging::*,
        },
        System::Com::*,
    },
    core::{HSTRING, Result, w},
};

pub const EN: i32 = 416;
pub const BOY: i32 = 332;
/// Kurulunca kapladığı yer
/// Kurulan boy, paket/windows.ps1 gerçeğiyle karşılaştırır
const MB: u32 = 364;
#[derive(Clone, Copy, PartialEq)]
pub enum Ekran {
    Hos,
    Kur(u32),
    Son,
    Kaldir(bool),
    Bekle,
    Hata(&'static str),
}
#[derive(Clone, Copy, Default, PartialEq)]
pub enum Tus {
    #[default]
    Yok,
    Ana,
    Cikis,
    Sil,
}
/// Sağdan sola yazılan dilde yatay yerler yer değiştirir
fn ters(x: f32) -> f32 {
    if dil::sagdan() { EN as f32 - x } else { x }
}
pub fn tus(x: i32, y: i32, e: Ekran) -> Tus {
    let x = ters(x as f32) as i32;
    if matches!(e, Ekran::Kur(_) | Ekran::Bekle) {
        return Tus::Yok;
    }
    if x >= EN - 44 && y < 44 {
        Tus::Cikis
    } else if (44..EN - 44).contains(&x) && (252..298).contains(&y) {
        Tus::Ana
    } else if matches!(e, Ekran::Kaldir(_)) && (68..348).contains(&x) && (190..234).contains(&y) {
        Tus::Sil
    } else {
        Tus::Yok
    }
}

fn renk(c: u32) -> D2D1_COLOR_F {
    D2D1_COLOR_F {
        r: (c >> 16) as f32 / 255.,
        g: (c >> 8 & 255) as f32 / 255.,
        b: (c & 255) as f32 / 255.,
        a: 1.,
    }
}
fn kutu(left: f32, top: f32, right: f32, bottom: f32) -> D2D_RECT_F {
    D2D_RECT_F {
        left,
        top,
        right,
        bottom,
    }
}

pub struct Cizer {
    wic: IWICImagingFactory,
    fab: ID2D1Factory,
    dw: IDWriteFactory,
    ikon: IWICBitmap,
}
impl Cizer {
    pub fn yeni() -> Result<Self> {
        unsafe {
            let wic: IWICImagingFactory =
                CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
            let s = wic.CreateStream()?;
            s.InitializeFromMemory(include_bytes!("../../gorsel/fitil.png"))?;
            let d =
                wic.CreateDecoderFromStream(&s, std::ptr::null(), WICDecodeMetadataCacheOnLoad)?;
            let i = WICConvertBitmapSource(&GUID_WICPixelFormat32bppPBGRA, &d.GetFrame(0)?)?;
            let ikon = wic.CreateBitmapFromSource(&i, WICBitmapCacheOnLoad)?;
            Ok(Self {
                wic,
                fab: D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?,
                dw: DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?,
                ikon,
            })
        }
    }

    pub fn ciz(&self, e: Ekran, dpi: u32, ust: Tus, basili: bool) -> Result<IWICBitmap> {
        unsafe {
            let olcek = dpi as f32 / 96.;
            let en = (EN as f32 * olcek).round() as u32;
            let boy = (BOY as f32 * olcek).round() as u32;
            let res = self.wic.CreateBitmap(
                en,
                boy,
                &GUID_WICPixelFormat32bppPBGRA,
                WICBitmapCacheOnLoad,
            )?;
            let dc = self.fab.CreateWicBitmapRenderTarget(
                &res,
                &D2D1_RENDER_TARGET_PROPERTIES {
                    pixelFormat: D2D1_PIXEL_FORMAT {
                        format: DXGI_FORMAT_B8G8R8A8_UNORM,
                        alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
                    },
                    dpiX: dpi as f32,
                    dpiY: dpi as f32,
                    ..Default::default()
                },
            )?;
            let dolgu = |x, y, r, b, k, c| -> Result<()> {
                dc.FillRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: kutu(x, y, r, b),
                        radiusX: k,
                        radiusY: k,
                    },
                    &dc.CreateSolidColorBrush(&renk(c), None)?,
                );
                Ok(())
            };
            let bicim = |h: f32, k: i32| -> Result<IDWriteTextFormat> {
                let ad = if h >= 24. {
                    w!("Segoe UI Variable Display")
                } else {
                    w!("Segoe UI Variable Text")
                };
                let fmt = self.dw.CreateTextFormat(
                    ad,
                    None,
                    DWRITE_FONT_WEIGHT(k),
                    DWRITE_FONT_STYLE_NORMAL,
                    DWRITE_FONT_STRETCH_NORMAL,
                    h,
                    &HSTRING::from(dil::etiket()),
                )?;
                fmt.SetTextAlignment(DWRITE_TEXT_ALIGNMENT_CENTER)?;
                fmt.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER)?;
                fmt.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP)?;
                if dil::sagdan() {
                    fmt.SetReadingDirection(DWRITE_READING_DIRECTION_RIGHT_TO_LEFT)?;
                }
                Ok(fmt)
            };
            let yazi = |s: &str, x: f32, y: f32, h: f32, k: i32, c: u32| -> Result<()> {
                dc.DrawText(
                    &s.encode_utf16().collect::<Vec<_>>(),
                    &bicim(h, k)?,
                    &kutu(x - 207., y - 24., x + 207., y + 24.),
                    &dc.CreateSolidColorBrush(&renk(c), None)?,
                    D2D1_DRAW_TEXT_OPTIONS_NONE,
                    DWRITE_MEASURING_MODE_NATURAL,
                );
                Ok(())
            };
            let scaler = self.wic.CreateBitmapScaler()?;
            let n = (120. * olcek).round() as u32;
            scaler.Initialize(&self.ikon, n, n, WICBitmapInterpolationModeFant)?;
            let img = dc.CreateBitmapFromWicBitmap(&scaler, None)?;
            dc.BeginDraw();
            dc.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
            dc.Clear(None);
            dolgu(0., 0., EN as f32, BOY as f32, 10., 0x19181e)?;
            // Fitil'in ışığı üst kenara doğru yayılır.
            for i in (1..=96).rev() {
                let r = 2. * i as f32;
                let t = (1. - i as f32 / 96.).powi(2);
                let c = 0x19181e
                    + ((55. * t) as u32) * 65536
                    + ((24. * t) as u32) * 256
                    + (10. * t) as u32;
                dolgu(208. - r, 66. - r, 208. + r, 66. + r, r, c)?;
            }
            dc.DrawBitmap(
                &img,
                Some(&kutu(148., 20., 268., 140.)),
                1.,
                D2D1_BITMAP_INTERPOLATION_MODE_LINEAR,
                None,
            );
            let (baslik, alt, dugme) = match e {
                Ekran::Hos => (
                    dil::c("Pervaz'a hoş geldin"),
                    dil::d("Bütün maskotlarla birlikte yaklaşık {0} MB", &[&MB]),
                    dil::c("Kur"),
                ),
                Ekran::Kur(98..) => (
                    dil::c("Pervaz kuruluyor"),
                    dil::c("Son adımlar tamamlanıyor").into(),
                    "",
                ),
                Ekran::Kur(_) => (
                    dil::c("Pervaz kuruluyor"),
                    dil::c("Dosyalar kopyalanıyor ve doğrulanıyor").into(),
                    "",
                ),
                Ekran::Son => (
                    dil::c("Pervaz hazır"),
                    dil::c("Windows çubuğunu ayarlardan gizleyebilirsin").into(),
                    dil::c("Pervaz'ı aç"),
                ),
                Ekran::Kaldir(_) => (
                    dil::c("Pervaz kaldırılsın mı?"),
                    String::new(),
                    dil::c("Kaldır"),
                ),
                Ekran::Bekle => (
                    dil::c("Pervaz kaldırılıyor"),
                    dil::c("Windows çubuğu geri getiriliyor").into(),
                    "",
                ),
                Ekran::Hata(m) => (
                    dil::c("İşlem tamamlanamadı"),
                    m.into(),
                    dil::c("Pencereyi kapat"),
                ),
            };
            yazi(baslik, 208., 164., 28., 650, 0xfff8f2)?;
            yazi(&alt, 208., 204., 15., 400, 0xc4bec8)?;
            if let Ekran::Kaldir(sil) = e {
                // kutu ile yazısı birlikte ortalanır
                let t = dil::c("Ayarlarımı da sil");
                let u: Vec<u16> = t.encode_utf16().collect();
                let mut m = DWRITE_TEXT_METRICS::default();
                self.dw
                    .CreateTextLayout(&u, &bicim(16., 450)?, 500., 48.)?
                    .GetMetrics(&mut m)?;
                let en = m.widthIncludingTrailingWhitespace;
                let sol = 208. - (en + 26.) / 2.;
                let k = ters(sol + 8.);
                let c = if sil { 0xffb578 } else { 0x89838d };
                dolgu(k - 8., 203., k + 8., 219., 4., c)?;
                if !sil {
                    dolgu(k - 7., 204., k + 7., 218., 3., 0x19181e)?;
                } else {
                    yazi("✓", k, 210., 14., 700, 0x241913)?;
                }
                yazi(t, ters(sol + 26. + en / 2.), 210., 16., 450, 0xeedfe0)?;
            }
            if let Ekran::Kur(p) = e {
                let cubuk = |en: f32, c| {
                    let (a, b) = (ters(44.), ters(44. + en));
                    dolgu(a.min(b), 272., a.max(b), 280., 4., c)
                };
                cubuk(270., 0x39363e)?;
                if p > 0 {
                    cubuk((2.70 * p as f32).max(8.), 0xffb578)?;
                }
                yazi(&dil::yuzde(p), ters(351.), 275., 15., 600, 0xffc698)?;
            } else if !dugme.is_empty() {
                let c = match (ust, basili) {
                    (Tus::Ana, true) => 0xe99b60,
                    (Tus::Ana, false) => 0xffc391,
                    _ => 0xffb578,
                };
                dolgu(44., 252., 372., 298., 12., c)?;
                yazi(dugme, 208., 274., 17., 650, 0x291b13)?;
                if ust == Tus::Cikis {
                    let x = ters(393.);
                    dolgu(x - 17., 6., x + 17., 40., 10., 0x44373a)?;
                }
                yazi("×", ters(393.), 21., 22., 350, 0xd3cdd5)?;
            }
            dc.EndDraw(None, None)?;
            Ok(res)
        }
    }

    pub fn png(&self, dosya: &Path, res: &IWICBitmap) -> Result<()> {
        unsafe {
            let s = self.wic.CreateStream()?;
            s.InitializeFromFilename(&HSTRING::from(dosya.as_os_str()), GENERIC_WRITE.0)?;
            let enc = self
                .wic
                .CreateEncoder(&GUID_ContainerFormatPng, std::ptr::null())?;
            enc.Initialize(&s, WICBitmapEncoderNoCache)?;
            let mut kare = None;
            enc.CreateNewFrame(&mut kare, std::ptr::null_mut())?;
            let k = kare.unwrap();
            k.Initialize(None)?;
            k.WriteSource(res, std::ptr::null())?;
            k.Commit()?;
            enc.Commit()
        }
    }
}
pub fn resimler(hedef: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(hedef)?;
    let _com = crate::com::Com::basla(COINIT_APARTMENTTHREADED)?;
    let c = Cizer::yeni()?;
    for kod in ["tr", "en", "de", "ar", "ja"] {
        dil::sec(dil::DILLER.iter().position(|d| d.kod == kod).unwrap() as i32 + 1);
        for (ad, e) in [
            ("hos", Ekran::Hos),
            ("kur", Ekran::Kur(64)),
            ("son", Ekran::Son),
            ("kaldir", Ekran::Kaldir(true)),
        ] {
            c.png(
                &hedef.join(format!("{ad}-{kod}.png")),
                &c.ciz(e, 144, Tus::Yok, false)?,
            )?;
        }
    }
    Ok(())
}
