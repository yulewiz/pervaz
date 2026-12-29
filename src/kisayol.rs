// Basılı tuşla tıklama ve çubuğun en sağındaki masaüstü köşesi
use super::*;
use windows::Win32::UI::Shell::{IShellDispatch4, Shell};

pub(super) const MASAUSTU: usize = 1007;

/// Masaüstü köşeden gösterildiğinde inen pencereler, öndekinden arkadakine. Bütün ekranların çubuğu ortaktır.
static INEN: std::sync::Mutex<Option<(Instant, Vec<isize>)>> = std::sync::Mutex::new(None);

/// Pencereler köşeye basılarak mı indi ve hâlâ masaüstünde miyiz? Çubuk o sırada kenarda kalır,
/// yoksa köşe parmağın altından çekilir ve ikinci tıklama boşa gider.
pub(super) fn masaustunde() -> bool {
    let mut l = INEN.lock().unwrap();
    let Some((an, _)) = &*l else { return false };
    let on = unsafe { GetForegroundWindow() };
    // ineli bir an olduysa önde masaüstü ya da kendimiz varızdır; başka pencere geldiyse bitti
    let evet = an.elapsed().as_millis() < 900 || on.is_invalid() || matches!(pen::sinif(on).as_str(), "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd")
        || pen::sahibi(on.0 as isize) == std::process::id();
    if !evet { *l = None; }
    evet
}

fn masaustu_degis(acik: Vec<isize>) -> Result<()> {
    let kabuk: IShellDispatch4 = unsafe { CoCreateInstance(&Shell, None, CLSCTX_ALL)? };
    if !masaustunde() {
        *INEN.lock().unwrap() = (!acik.is_empty()).then(|| (Instant::now(), acik));
        return unsafe { kabuk.ToggleDesktop() };
    }
    let Some((_, l)) = INEN.lock().unwrap().take() else { return Ok(()) };
    unsafe { kabuk.ToggleDesktop()?; }
    // Arada başka bir pencere görünüp kaybolduysa kabuk neyi indirdiğini unutur; o zaman biz çıkarırız.
    std::thread::spawn(move || unsafe {
        std::thread::sleep(std::time::Duration::from_millis(450));
        let inik = |h: isize| IsIconic(pen::hw(h)).as_bool();
        if !l.iter().all(|h| inik(*h)) { return; }
        for h in l.iter().rev() {
            let _ = ShowWindowAsync(pen::hw(*h), SW_RESTORE);
            for _ in 0..20 { if !inik(*h) { break; } std::thread::sleep(std::time::Duration::from_millis(10)); }
        }
        if let Some(h) = l.first() { pen::one_getir(*h); }
    });
    Ok(())
}

fn kosede(x: f32, en: f32, yapisik: bool, acik: bool) -> bool {
    yapisik && acik && (en - 8.0..en).contains(&x)
}

impl Cubuk {
    pub(super) fn tik_yeri(&self, x: f32) -> Option<usize> {
        if kosede(x, (self.ana.right - self.ana.left) as f32, self.yapisik, self.ayar.masaustu_kosesi) { Some(MASAUSTU) }
        else { self.altinda(x) }
    }

    pub(super) fn kose_son(&mut self) -> Result<()> {
        if matches!(self.etiket, Some((MASAUSTU, _))) { self.etiket_kaldir()?; }
        Ok(())
    }

    pub(super) fn kisayol(&mut self, i: usize, shift: bool, ctrl: bool) -> Result<()> {
        if i != MASAUSTU && (!(shift || ctrl) || i == 0 || i >= self.ogeler.len()) { return self.tikla(i); }
        self.baslat_kapat()?;
        self.pano_kapat()?;
        self.menu_kapat()?;
        self.onizle_kapat()?;
        if i == MASAUSTU {
            let acik = pen::listele(&mut self.sozluk).into_iter().map(|p| p.h).filter(|h| !unsafe { IsIconic(pen::hw(*h)) }.as_bool()).collect();
            return masaustu_degis(acik);
        }
        let Some(o) = self.ogeler.get(i) else { return Ok(()) };
        if shift && ctrl {
            self.canlandir(o, true)?;
            pen::yonetici_baslat(&o.kimlik);
        } else if ctrl && o.pencereler.len() == 1 {
            // Win+sayı tek pencereyi küçültür, Ctrl+tık hep öne getirir.
            self.one_al(i);
        } else { self.sira_ac(i, shift)?; }
        Ok(())
    }
}

#[test]
fn kose_alani() {
    let var = |x| kosede(x, 1920.0, true, true);
    assert_eq!([1911.0, 1912.0, 1919.0, 1920.0].map(var), [false, true, true, false]);
    assert!(!kosede(1919.0, 1920.0, false, true) && !kosede(1919.0, 1920.0, true, false));
}
