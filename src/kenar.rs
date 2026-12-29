// Boydan boya çubuğun boş yanlarında oynanan sahnelerin uzağa uzanan parçaları: duvara vuran ışık, yıldızlar, kayan yıldız, gölge.
// Maskotun kendisi ve elindekiler kareden gelir; bunların yeri ve gücü o karelerin yanında yazılıdır.
use crate::cizim::*;
use crate::fitil::{Fitil, Sahne, Zar, alev_rengi};
use std::time::Instant;
use windows::UI::Composition::*;
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows::core::{Interface, Result};

/// Işık havuzunun yarı eni ve yarı boyu; kayan yıldızın kuyruğu, birim
const HAVUZ: (f32, f32) = (88.0, 58.0);
const KUYRUK: f32 = 54.0;
/// Gölge duvarda maskottan biraz iridir
const GOLGE: f32 = 1.14;

pub struct Kenar {
    pub kap: ContainerVisual,
    pub klip: &'static str,
    /// kabın üst kenarı, çubuğun içinde
    ust: f32,
    havuz: Option<SpriteVisual>,
    golge: Option<SpriteVisual>,
    kayan: Option<SpriteVisual>,
    /// yıldız, göz kırpma hızı, sırası
    yildizlar: Vec<(SpriteVisual, f32, f32)>,
    bas: Instant,
}

fn gecis(dc: &ID2D1DeviceContext, r: u32, l: &[(f32, f32)]) -> Result<ID2D1GradientStopCollection> {
    let d: Vec<_> = l.iter().map(|(p, a)| D2D1_GRADIENT_STOP { position: *p, color: renk(r, *a) }).collect();
    unsafe { dc.cast::<ID2D1RenderTarget>()?.CreateGradientStopCollection(&d, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP) }
}
/// Ortasından kenarına yumuşakça sönen ışık lekesi
fn leke(dc: &ID2D1DeviceContext, x: f32, y: f32, (rx, ry): (f32, f32), r: u32, guc: f32) -> Result<()> {
    // kenarında iz kalmasın diye çan eğrisi
    let l: Vec<(f32, f32)> = (0..=10).map(|i| { let t = i as f32 / 10.0; (t, guc * ((-t * t * 3.2).exp() - (-3.2f32).exp()) / (1.0 - (-3.2f32).exp())) }).collect();
    unsafe {
        let f = dc.CreateRadialGradientBrush(&D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES { center: v2(x, y), radiusX: rx, radiusY: ry, ..Default::default() }, None, &gecis(dc, r, &l)?)?;
        dc.FillEllipse(&D2D1_ELLIPSE { point: v2(x, y), radiusX: rx, radiusY: ry }, &f);
    }
    Ok(())
}

impl Kenar {
    /// `ust`, `en`, `boy`: çubuğun zemini. `(a, b)`: sahnenin oynadığı boşluk. `x`: maskotun yeri, `taban`: bastığı çizgi. Hepsi nokta.
    #[allow(clippy::too_many_arguments)]
    pub fn yeni(c: &Cizer, klip: &'static str, u: f32, (ust, en, boy): (f32, f32, f32), (a, b): (f32, f32), x: f32, taban: f32, zar: &mut Zar) -> Result<Self> {
        let kap = c.comp.CreateContainerVisual()?;
        kap.SetOffset(v3(0.0, ust))?;
        kap.SetSize(v2(en, boy))?;
        kap.SetClip(&c.comp.CreateInsetClip()?)?;
        let ic = kap.Children()?;
        let alev = alev_rengi(tema().kod);
        let mut k = Self { kap, klip, ust, havuz: None, golge: None, kayan: None, yildizlar: vec![], bas: Instant::now() };
        if klip != "yildiz" {
            let (w, h) = ((HAVUZ.0 * u).ceil(), (HAVUZ.1 * u).ceil());
            // tam siyahta ve açık temada ışık kendini daha kolay belli eder; gölge arkasındaki ışıkla okunur, ateşinki ise ateşi bastırmaz
            let (sis, siyah, renkli) = if klip == "golge" { (0.28, 0.44, 0.56) } else { (0.24, 0.27, 0.40) };
            let guc = if tema().acik { sis } else if tema().renksiz { siyah } else { renkli };
            let f = c.yuzey(2.0 * w, 2.0 * h, |dc| leke(dc, w, h, (w, h), alev, guc))?;
            let v = c.parca(&f.cast()?, 0.0, 0.0, 2.0 * w, 2.0 * h)?;
            v.SetOpacity(0.0)?;
            ic.InsertAtTop(&v)?;
            k.havuz = Some(v);
        }
        if klip == "golge" {
            let v = c.comp.CreateSpriteVisual()?;
            v.SetOpacity(0.0)?;
            ic.InsertAtTop(&v)?;
            k.golge = Some(v);
        }
        if klip == "yildiz" {
            let n = (13.0 * u).ceil();
            let f = c.yuzey(n, n, |dc| unsafe {
                let m = n / 2.0;
                leke(dc, m, m, (m, m), alev, 0.50)?;
                // ince, dört uçlu parıltı
                for (rx, ry) in [(5.6 * u, 0.62 * u), (0.62 * u, 5.6 * u)] { leke(dc, m, m, (rx, ry.max(0.7)), tema().yazi, 0.95)?; }
                dc.FillEllipse(&D2D1_ELLIPSE { point: v2(m, m), radiusX: 1.05 * u, radiusY: 1.05 * u }, &dc.CreateSolidColorBrush(&renk(tema().yazi, 1.0), None)?);
                Ok(())
            })?;
            let f: CompositionBrush = f.cast()?;
            // boşluğa eşit aralıkla serpilir; başının üstüne düşen yukarı kaçar
            let sayi = (((b - a) / u / 46.0) as usize).clamp(4, 9);
            for i in 0..sayi {
                let sx = a + (b - a) * (i as f32 + zar.arasi(0.25, 0.75)) / sayi as f32;
                let yakin = (-26.0..46.0).contains(&((sx - x) / u));
                // en üstteki de çubuğun içinde kalır
                let gok = (taban - ust) / u - 6.0;
                let sy = taban - ust - u * if yakin { gok } else if i % 2 == 0 { zar.arasi(gok * 0.72, gok) } else { zar.arasi(gok * 0.34, gok * 0.72) };
                let v = c.parca(&f, (sx - n / 2.0).round(), (sy - n / 2.0).round(), n, n)?;
                let s = zar.arasi(0.55, 1.05);
                v.SetCenterPoint(v3(n / 2.0, n / 2.0))?;
                v.SetScale(windows_numerics::Vector3 { X: s, Y: s, Z: 1.0 })?;
                v.SetOpacity(0.0)?;
                ic.InsertAtTop(&v)?;
                k.yildizlar.push((v, zar.arasi(1.3, 2.9), i as f32));
            }
            let (w, h) = ((KUYRUK * u).ceil(), (16.0 * u).ceil());
            let f = c.yuzey(w, h, |dc| unsafe {
                let (bx, m) = (w - h / 2.0, h / 2.0);
                // kuyruğu başa doğru kalınlaşır
                for (uz, kalin, guc) in [(1.0, 1.0, 0.5), (0.72, 2.0, 0.45), (0.42, 3.2, 0.5)] {
                    let sol = bx - (w - h / 2.0) * uz;
                    let g = gecis(dc, alev, &[(0.0, 0.0), (0.5, guc * 0.28), (1.0, guc)])?;
                    let f = dc.CreateLinearGradientBrush(&D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES { startPoint: v2(sol, 0.0), endPoint: v2(bx, 0.0) }, None, &g)?;
                    let t = kalin * u / 2.0;
                    dc.FillRoundedRectangle(&yuvar(dik(sol, m - t, bx + t, m + t), t), &f);
                }
                leke(dc, bx, m, (h / 2.0, h / 2.0), alev, 0.75)?;
                dc.FillEllipse(&D2D1_ELLIPSE { point: v2(bx, m), radiusX: 2.3 * u, radiusY: 2.3 * u }, &dc.CreateSolidColorBrush(&renk(tema().yazi, 1.0), None)?);
                Ok(())
            })?;
            let v = c.parca(&f.cast()?, 0.0, 0.0, w, h)?;
            v.SetCenterPoint(v3(w - h / 2.0, h / 2.0))?;
            v.SetOpacity(0.0)?;
            ic.InsertAtTop(&v)?;
            k.kayan = Some(v);
        }
        Ok(k)
    }

    /// `x0`: klibin başladığı yer. Yükseklikler tabandan ölçülür.
    pub fn oynat(&self, f: &Fitil, s: &Sahne, x0: f32, taban: f32, u: f32) -> Result<()> {
        let taban = taban - self.ust;
        if let Some(v) = &self.havuz {
            // sahne boyunca hep aynı yükseklikte vurur
            let y = if self.klip == "golge" { 20.0 } else { 7.0 };
            let b = v.Size()?;
            v.SetOffset(v3(x0 + s.ik2.x * u - b.X / 2.0, taban - y * u - b.Y / 2.0))?;
            v.SetOpacity(s.ik2.q.clamp(0.0, 1.1) / 1.1)?;
        }
        if let Some(v) = &self.golge && let Some((sol, tep)) = f.golge_ver(v)? {
            v.SetCenterPoint(v3(sol, tep))?;
            v.SetOffset(v3(x0 + s.ik.x * u - sol, taban - s.ik.y * u * GOLGE - tep))?;
            v.SetScale(windows_numerics::Vector3 { X: GOLGE * (1.0 + 0.25 * (1.0 - s.ik2.s)), Y: GOLGE * s.ik2.s, Z: 1.0 })?;
            v.SetOpacity((s.ik.q * if tema().acik { 0.34 } else { 0.82 }).clamp(0.0, 1.0))?;
        }
        if let Some(v) = &self.kayan {
            let m = v.CenterPoint()?;
            v.SetOffset(v3(x0 + s.ik.x * u - m.X, taban - s.ik.y * u - m.Y))?;
            v.SetRotationAngle(-s.ik.e)?;
            v.SetOpacity(s.ik.q.clamp(0.0, 1.0))?;
        }
        let t = self.bas.elapsed().as_secs_f32();
        for (v, hiz, i) in &self.yildizlar {
            // sırayla belirirler, sonra kendi aralarında kırpışırlar
            let o = ((s.ik2.q * 1.9) - i * 0.1).clamp(0.0, 1.0);
            v.SetOpacity(o * (0.62 + 0.38 * (t * hiz + i * 2.4).sin()))?;
        }
        Ok(())
    }
}
