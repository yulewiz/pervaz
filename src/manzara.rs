// Manzaralı temaların çubukla bağı: ne zaman kurulur, nerede durur, ne zaman dinlenir.
use super::*;
use crate::fitil::{Gosteri, Zar};
use crate::sahne::{Sahne, Yerlesim};
use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
use windows::Win32::UI::Shell::{QUNS_RUNNING_D3D_FULL_SCREEN, SHQueryUserNotificationState};

/// Pilde hareket azalır, pil tasarrufunda durur.
fn pil() -> i32 {
    let mut p = SYSTEM_POWER_STATUS::default();
    unsafe { if GetSystemPowerStatus(&mut p).is_err() { return 2; } }
    if p.SystemStatusFlag == 1 { 0 } else if p.ACLineStatus == 0 { 1 } else { 2 }
}
fn oyunda() -> bool { unsafe { SHQueryUserNotificationState().is_ok_and(|q| q == QUNS_RUNNING_D3D_FULL_SCREEN) } }

impl Cubuk {
    /// Zeminin en üstteki katmanı: Fitil ve ışık bunun üstünden geçer
    pub(super) fn zemin_ustu(&self) -> &ContainerVisual { self.sahne.as_ref().map_or(&self.g.cam.kutu, |s| &s.kutu) }
    fn sahne_hali(&self) -> i32 { if oyun::hareketsiz() { 0 } else { self.ayar.sahne.min(pil()) } }

    pub(super) fn sahne_kur(&mut self) -> Result<()> {
        if !tema().manzara {
            if let Some(s) = self.sahne.take() && let Ok(p) = s.kutu.Parent() { p.Children()?.Remove(&s.kutu)?; }
            sayac(T_SAHNE, 0);
            return Ok(());
        }
        if self.sahne.is_none() {
            self.sahne = Sahne::yeni(&self.c, self.girdi, M_SAHNE);
            if self.sahne.is_none() { kayit("sahne.bin yok ya da okunamadi, tema duz kaldi"); }
        }
        let hal = self.sahne_hali();
        let Some(s) = &mut self.sahne else { return Ok(()) };
        if let Ok(p) = s.kutu.Parent() { p.Children()?.Remove(&s.kutu)?; }
        self.kok.Children()?.InsertAbove(&s.kutu, &self.g.cam.kutu)?;
        // çubuğun ince kenarını artık sahne çizer
        self.g.cam.kenar.SetOpacity(0.0)?;
        let mon = (self.ana.right - self.ana.left) as f32;
        s.giydir(&self.c, tema().kod, hal, self.s, 33.0 * self.ayar.kose as f32 / 100.0, mon)?;
        self.oyun.onde_unut();
        self.sahne_yerles()
    }
    pub(super) fn sahne_geldi(&mut self) -> Result<()> {
        let Some(s) = &mut self.sahne else { return Ok(()) };
        // tema seçilince ilk an hemen gelir, sahnenin neye benzediği görülsün
        if s.geldi(&self.c)? { sayac(T_SAHNE, if s.canli > 0 { 1600 } else { 0 }); self.sahne_yerles()?; self.sahne_bak()?; }
        Ok(())
    }
    pub(super) fn sahne_yerles(&mut self) -> Result<()> {
        if self.sahne.is_none() || self.alt == 0 { return Ok(()); }
        let (ust, boy) = (self.px(150.0), self.px(70.0));
        let serit = self.g.serit.Offset()?.Y;
        let b = self.sb();
        let ara = self.px(5.0);
        let ay = self.ogeler.iter().skip(2).map(|o| (o.merkez - b / 2.0 - ara).round()).collect();
        let y = Yerlesim {
            mon: (self.ana.right - self.ana.left) as f32,
            cubuk: (self.cubuk_x, ust, self.cubuk_en, boy, 33.0 * self.ayar.kose as f32 / 100.0 * self.s),
            serit: (serit, ust + boy + self.alt_pay()),
            yapisik: self.yapisik,
            simge: (self.ogeler.first().map_or(self.cubuk_x, |o| o.x), self.ogeler.last().map_or(self.saat_x, |o| o.x + b * o.olcek)),
            saat: self.saat_x,
            ay,
        };
        self.sahne.as_mut().unwrap().yerles(&self.c, y)
    }
    /// Görünmüyorsa ya da oyun oynanıyorsa sahne durur, fare çubuktayken ağırlaşır.
    pub(super) fn sahne_bak(&mut self) -> Result<()> {
        if self.sahne.is_none() { return Ok(()); }
        let hal = self.sahne_hali();
        let dur = self.gizli || self.inik || oyunda();
        let fare = self.genis;
        let s = self.sahne.as_mut().unwrap();
        if s.canli != hal { return self.sahne_kur(); }
        s.dur(dur)?;
        s.hizla(if fare { 0.45 } else { 1.0 })
    }
    pub(super) fn sahne_ani(&mut self) -> Result<()> {
        let mesgul = self.genis || self.gizli || self.inik || self.mesgul();
        let Some(s) = &mut self.sahne else { return Ok(()) };
        if mesgul { sayac(T_SAHNE, 9000); return Ok(()); }
        let gorulur = s.an(&self.c)?;
        let (ms, kod) = (s.bekle(), s.kod);
        sayac(T_SAHNE, ms);
        // Fitil arada bir olana karşılık verir: trene el sallar, yaprak burnuna kaçar, yağmurda şemsiye açar
        if gorulur && Zar::default().at() < 0.34 && self.oyun.f.as_ref().is_some_and(|f| f.bosta()) {
            let (g, sn) = match kod { "sefer" => (Gosteri::Selam, 60), "sakura" => (Gosteri::Hapsir, 240), "firtina" => (Gosteri::Semsiye, 1800), _ => return Ok(()) };
            self.fitil_karsilik(g, sn);
        }
        Ok(())
    }
}
