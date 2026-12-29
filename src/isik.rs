// Çubuğun kenarında dolaşan ışık: parlak bir baş, arkasında eriyen kuyruk. Hareketi Windows'un birleştiricisi yürütür,
// ışık geçerken de bizim tarafımızda işlemci harcanmaz.
use crate::cizim::*;
use windows::UI::Composition::*;
use windows::core::{HSTRING, Result};

pub struct Isik { pub kutu: ShapeVisual, parcalar: Vec<CompositionSpriteShape>, olcu: (f32, f32) }

const BAS: f32 = 24.0;
const KUYRUK: f32 = 140.0;
const HIZ: f32 = 380.0;
const KAT: usize = 9;

impl Isik {
    pub fn yeni(c: &Cizer, s: f32) -> Result<Self> {
        let k = &c.comp;
        let kutu = k.CreateShapeVisual()?;
        kutu.SetOpacity(0.0)?;
        let mut parcalar = vec![];
        // önce yumuşak hâle, sonra ince çizgi: üst üste binen kısalan parçalar başa doğru parlar
        for (kalin, guc) in [(7.0, 0.018), (4.0, 0.034), (1.0, 0.105)] {
            for _ in 0..KAT {
                let p = k.CreateSpriteShape()?;
                p.SetStrokeBrush(&k.CreateColorBrushWithColor(ui(tema().pencere, guc))?)?;
                p.SetStrokeThickness((kalin * s).max(1.0))?;
                p.SetStrokeStartCap(CompositionStrokeCap::Round)?;
                p.SetStrokeEndCap(CompositionStrokeCap::Round)?;
                kutu.Shapes()?.Append(&p)?;
                parcalar.push(p);
            }
        }
        Ok(Self { kutu, parcalar, olcu: (0.0, 0.0) })
    }

    /// Işığı `x`ten (çubuğun solundan uzaklık) başlatıp bir tur attırır. Dönen: turun süresi, ms.
    pub fn gec(&mut self, c: &Cizer, (sol, ust, en, boy): (f32, f32, f32, f32), kose: f32, x: f32, s: f32) -> Result<u32> {
        let k = &c.comp;
        let pay = (8.0 * s).ceil();
        self.kutu.SetOffset(v3(sol - pay, ust - pay))?;
        self.kutu.SetSize(v2(en + 2.0 * pay, boy + 2.0 * pay))?;
        let r = (kose - 0.5).clamp(0.0, (boy - 1.0) / 2.0);
        let cevre = 2.0 * (en - 1.0 + boy - 1.0) - 8.0 * r + 2.0 * std::f32::consts::PI * r;
        if self.olcu != (en, boy) {
            self.olcu = (en, boy);
            // geometri uç ayarlarını (baş, kuyruk) kendi taşır, bu yüzden her parça kendi kopyasını alır
            for (i, p) in self.parcalar.iter().enumerate() {
                let g = k.CreateRoundedRectangleGeometry()?;
                g.SetOffset(v2(pay + 0.5, pay + 0.5))?;
                g.SetSize(v2(en - 1.0, boy - 1.0))?;
                g.SetCornerRadius(v2(r, r))?;
                let t = (i % KAT) as f32 / (KAT - 1) as f32;
                let uz = (BAS + (KUYRUK - BAS) * (1.0 - t).powf(1.5)) * s / cevre;
                g.SetTrimStart((0.5 - uz).max(0.0))?;
                g.SetTrimEnd(0.5)?;
                p.SetGeometry(&g)?;
            }
        }
        // geometri sol üst köşenin bitiminden saat yönünde akar
        let bas = ((x.clamp(r, en - r) - r) / cevre - 0.5).rem_euclid(1.0);
        let ms = (cevre / (HIZ * s) * 1000.0).clamp(1800.0, 9000.0) as i64;
        let duz = k.CreateLinearEasingFunction()?;
        for p in &self.parcalar {
            let a = k.CreateScalarKeyFrameAnimation()?;
            a.InsertKeyFrame(0.0, bas)?;
            a.InsertKeyFrameWithEasingFunction(1.0, bas + 1.0, &duz)?;
            a.SetDuration(sure(ms))?;
            p.Geometry()?.StartAnimation(&HSTRING::from("TrimOffset"), &a)?;
        }
        let a = k.CreateScalarKeyFrameAnimation()?;
        for (t, o) in [(0.0, 0.0), (0.12, 1.0), (0.84, 1.0), (1.0, 0.0)] { a.InsertKeyFrame(t, o)?; }
        a.SetDuration(sure(ms))?;
        self.kutu.StartAnimation(&HSTRING::from("Opacity"), &a)?;
        Ok(ms as u32)
    }
    pub fn sondur(&self) -> Result<()> {
        self.kutu.StopAnimation(&HSTRING::from("Opacity"))?;
        self.kutu.SetOpacity(0.0)
    }
}
