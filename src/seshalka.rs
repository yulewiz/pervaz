// Uygulamanın sesi değişirken simgesinin çevresinde beliren ışık. Tepeden başlar, ses kadar dolar.
// Yalnız teker dönünce kurulur, sönünce bırakılır.
use crate::cizim::*;
use windows::UI::Composition::*;
use windows::core::{HSTRING, Result};

pub struct SesHalka { pub kim: String, pub oran: f32, pub soner: bool, pub kutu: ContainerVisual, isik: ShapeVisual, yol: CompositionRoundedRectangleGeometry }

impl SesHalka {
    /// `b`: simgenin boyu
    pub fn yeni(c: &Cizer, kim: &str, b: f32, s: f32, yuvarlak: bool, oran: f32) -> Result<Self> {
        let k = &c.comp;
        let kalin = (2.0 * s).max(1.5);
        let d = 2.5 * s + kalin / 2.0;
        let pay = (d + 4.0 * s).ceil();
        let en = b + 2.0 * d;
        let r = if yuvarlak { en / 2.0 } else { b * 0.24 + d };
        let geo = || -> Result<CompositionRoundedRectangleGeometry> {
            let g = k.CreateRoundedRectangleGeometry()?;
            g.SetOffset(v2(pay - d, pay - d))?;
            g.SetSize(v2(en, en))?;
            g.SetCornerRadius(v2(r, r))?;
            Ok(g)
        };
        let sekil = |g: &CompositionRoundedRectangleGeometry, kat: &ShapeVisual, kalin: f32, h: u32, a: f32| -> Result<()> {
            let p = k.CreateSpriteShapeWithGeometry(g)?;
            p.SetStrokeBrush(&k.CreateColorBrushWithColor(ui(h, a))?)?;
            p.SetStrokeThickness(kalin)?;
            p.SetStrokeStartCap(CompositionStrokeCap::Round)?;
            p.SetStrokeEndCap(CompositionStrokeCap::Round)?;
            kat.Shapes()?.Append(&p)
        };
        let kutu = k.CreateContainerVisual()?;
        kutu.SetOffset(v3(-pay, -pay))?;
        // simge büyürken onunla birlikte, köşesinden büyür
        kutu.SetCenterPoint(v3(pay, pay))?;
        let kat = || -> Result<ShapeVisual> { let v = k.CreateShapeVisual()?; v.SetSize(v2(b + 2.0 * pay, b + 2.0 * pay))?; kutu.Children()?.InsertAtTop(&v)?; Ok(v) };
        let (iz, isik, yol) = (kat()?, kat()?, geo()?);
        sekil(&geo()?, &iz, kalin, tema().ortu, 0.16)?;
        // düzenin başlangıcı sol üst köşenin bitimidir, tepeye alınır
        let cevre = 4.0 * en - 8.0 * r + 2.0 * std::f32::consts::PI * r;
        yol.SetTrimOffset((en / 2.0 - r) / cevre)?;
        yol.SetTrimEnd(oran)?;
        for (kalin, guc) in [(kalin + 5.0 * s, 0.10), (kalin + 2.5 * s, 0.18), (kalin, 1.0)] { sekil(&yol, &isik, kalin, secim(), guc)?; }
        let h = Self { kim: kim.into(), oran, soner: false, kutu, isik, yol };
        h.isik.SetOpacity(if oran < 0.005 { 0.0 } else { 1.0 })?;
        h.gorun(0.0, 1.0, 110)?;
        Ok(h)
    }
    fn gorun(&self, bas: f32, son: f32, ms: i64) -> Result<()> {
        let a = self.kutu.Compositor()?.CreateScalarKeyFrameAnimation()?;
        a.InsertKeyFrame(0.0, bas)?;
        a.InsertKeyFrame(1.0, son)?;
        a.SetDuration(sure(ms))?;
        self.kutu.StartAnimation(&HSTRING::from("Opacity"), &a)
    }
    pub fn doldur(&mut self, oran: f32) -> Result<()> {
        if self.soner { self.soner = false; self.gorun(0.4, 1.0, 110)?; }
        if oran == self.oran { return Ok(()); }
        self.oran = oran;
        self.isik.SetOpacity(if oran < 0.005 { 0.0 } else { 1.0 })?;
        // ilk kare verilmezse şimdiki yerinden sürer
        let a = self.kutu.Compositor()?.CreateScalarKeyFrameAnimation()?;
        a.InsertKeyFrame(1.0, oran)?;
        a.SetDuration(sure(130))?;
        self.yol.StartAnimation(&HSTRING::from("TrimEnd"), &a)
    }
    pub fn sondur(&mut self) -> Result<()> { self.soner = true; self.gorun(1.0, 0.0, 240) }
    pub fn kaldir(&self) { let _ = self.kutu.Parent().and_then(|p| p.Children()?.Remove(&self.kutu)); }
}
