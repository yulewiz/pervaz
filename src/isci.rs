// Yavaş işler (simge, uygulama listesi) ayrı yolda yürür, çubuk hiç beklemez.
use crate::olay::M_ISCI;
use crate::pencereler::{self as pen, Resim, Son};
use std::sync::mpsc::{Receiver, Sender, channel};
use windows::Win32::Foundation::*;
use windows::Win32::System::Com::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::Win32::System::Threading::{CreateEventW, SetEvent, INFINITE};
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::sync::Arc;

/// Aygıt işleri yavaştır ve bir aygıt cevap vermeyebilir, kendi yollarında yürür
pub enum Wifi { Durum, Oku, Tara, Baglan(Vec<u8>), Kes(windows::core::GUID, Vec<u8>), Ac(bool) }
impl Wifi {
    fn hal(&self, durum: impl FnOnce() -> crate::kablosuz::Hal, liste: impl FnOnce() -> crate::kablosuz::Hal) -> crate::kablosuz::Hal {
        if matches!(self, Self::Durum) { durum() } else { liste() }
    }
}

#[test]
fn inceleme_onizleme_listesiz() {
    use crate::kablosuz::Hal;
    assert!(matches!(Wifi::Durum.hal(|| Hal::Kapali, || panic!()), Hal::Kapali));
    assert!(matches!(Wifi::Tara.hal(|| panic!(), || Hal::IzinYok), Hal::IzinYok));
}

pub enum Bt { Oku, Bagla(String, bool), Ac(bool) }
pub enum Is { Wifi(u64, Wifi), Bt(u64, Bt), Cikislar, Ekranlar, Duzen(crate::duzen::Istek), /** açık pencerelerin düzeni */ Topla(crate::duzen::Cekim), Simge(String), Uygulamalar, Sonlar, Limit, Claude(u64), Bildirimler, BildirimSil(Vec<u32>), Zil, Ag, Yuk, Sarki, SarkiKomut(i32), YolSimge(String), /** kaç sekmesi var */ TabSay(isize), /** sekmelerinin adları */ Tab(isize), TabSec(isize, usize), /** uygulamanın sesi, tekerin dönüşü kadar */ UygSes(crate::uygses::Liste, String, i32), UygSesBirak, TabUnut }
/// `bool`: istenen iş kabul edildi mi
pub enum Sonuc { Wifi(u64, crate::kablosuz::Hal, bool, bool), Bt(u64, crate::bluetooth::Hal, bool), BtIzin(u64, bool, bool), Cikislar(Vec<crate::sistem::Cikis>), Parlak(crate::parlaklik::Yanit), Ekranlar(Vec<crate::parlaklik::Ekran>), Duzen(crate::duzen::Cevap), Topla(crate::duzen::Duzen), Zil, Simge(String, Option<Resim>), Uygulamalar(Vec<(String, String)>), Sonlar(Vec<Son>), Limit(Option<crate::limit::Limit>), Claude(Option<crate::limit::Limit>), Bildirimler(crate::bildirim::Bildirimler), Ag(crate::sistem::Ag), Yuk(crate::yuk::Yuk), Sarki(Option<crate::yuk::Sarki>), YolSimge(String, Option<Resim>), UygSes(String, Option<f32>), TabSay(isize, usize), Tab(isize, Vec<crate::tarayici::Tab>) }
pub struct Isci { ver_bt: Yol, ver: Yol, ver_mta: Yol, ver_claude: Yol, ver_an: Yol, pub al: Receiver<Sonuc>, pub haber: Haber }

#[derive(Clone)]
pub struct Haber(Sender<Sonuc>, usize);
impl Haber {
    #[cfg(test)]
    pub fn deneme() -> Self { Self(channel().0, 0) }
    pub fn ver(&self, s: Sonuc) {
        if self.0.send(s).is_ok() { unsafe { let _ = PostMessageW(Some(HWND(self.1 as _)), M_ISCI, WPARAM(0), LPARAM(0)); } }
    }
}

impl Isci {
    pub fn yeni(h: HWND) -> windows::core::Result<Self> {
        let (gonder, al) = channel();
        // Çalan şarkının cevabı STA'da beklenince hiç gelmiyor, o işler ayrı bir MTA yolunda yürür.
        let haber = Haber(gonder, h.0 as usize);
        let uyari = unsafe { OwnedHandle::from_raw_handle(CreateEventW(None, false, false, None)?.0) };
        let mta = || yol(haber.clone(), None);
        Ok(Self { ver_bt: mta(), ver: yol(haber.clone(), Some(Arc::new(uyari))), ver_mta: mta(), ver_claude: mta(), ver_an: mta(), al, haber })
    }
    pub fn iste(&self, i: Is) { match i { Is::Bt(..) => &self.ver_bt, Is::Wifi(..) | Is::Ekranlar | Is::Cikislar | Is::Sarki | Is::SarkiKomut(_) | Is::Bildirimler | Is::BildirimSil(_) | Is::Zil => &self.ver_mta, Is::Claude(_) => &self.ver_claude, Is::Duzen(_) | Is::Topla(_) | Is::TabSay(_) | Is::Tab(_) | Is::TabSec(..) | Is::TabUnut | Is::UygSes(..) | Is::UygSesBirak => &self.ver_an, _ => &self.ver }.ver(i); }
}

// Kabuk işçisi STA'dır. Kanal boşken hem yeni işi hem Windows iletilerini bekler.
struct Yol { kanal: Option<Sender<Is>>, uyari: Option<Arc<OwnedHandle>> }
impl Yol {
    fn uyandir(&self) {
        if let Some(h) = &self.uyari { unsafe { let _ = SetEvent(HANDLE(h.as_raw_handle())); } }
    }
    fn ver(&self, i: Is) {
        if self.kanal.as_ref().unwrap().send(i).is_ok() { self.uyandir(); }
    }
}
impl Drop for Yol {
    fn drop(&mut self) { self.kanal.take(); self.uyandir(); }
}

fn siradaki(isler: &Receiver<Is>, uyari: Option<&OwnedHandle>) -> Option<Is> {
    let Some(h) = uyari else { return isler.recv().ok() };
    unsafe {
        let mut m = MSG::default();
        loop {
            while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() {
                if m.message == WM_QUIT { return None }
                let _ = TranslateMessage(&m);
                DispatchMessageW(&m);
            }
            match isler.try_recv() {
                Ok(i) => return Some(i),
                Err(std::sync::mpsc::TryRecvError::Disconnected) => return None,
                _ => {}
            }
            if MsgWaitForMultipleObjectsEx(Some(&[HANDLE(h.as_raw_handle())]), INFINITE, QS_ALLINPUT, MWMO_INPUTAVAILABLE) == WAIT_FAILED { return None }
        }
    }
}

#[test]
fn inceleme_isci_kapanir() {
    let (ver, al) = channel();
    let yol = Yol { kanal: Some(ver), uyari: None };
    yol.ver(Is::Cikislar);
    drop(yol);
    assert!(matches!(siradaki(&al, None), Some(Is::Cikislar)));
    assert!(siradaki(&al, None).is_none());
}

fn yol(haber: Haber, uyari: Option<Arc<OwnedHandle>>) -> Yol {
    let (ver, isler) = channel::<Is>();
    let tur = if uyari.is_some() { COINIT_APARTMENTTHREADED } else { COINIT_MULTITHREADED };
    let yol = Yol { kanal: Some(ver), uyari: uyari.clone() };
    std::thread::spawn(move || {
        let Ok(_com) = crate::com::Com::basla(tur) else { return };
        let mut olcer = crate::yuk::Olcer::default();
        let mut okur = crate::tarayici::Okur::default();
        let mut masa = crate::uygses::Masa::default();
        while let Some(i) = siradaki(&isler, uyari.as_deref()) {
            let s = match i {
                Is::Wifi(no, w) => {
                    use crate::kablosuz as ag;
                    let oldu = match &w { Wifi::Baglan(a) => ag::baglan(a).is_ok(), Wifi::Kes(k, a) => ag::kes(k, a).is_ok(), Wifi::Ac(v) => ag::ac(*v).is_ok(), _ => true };
                    // Sürücü tarama başlarken listeyi boşaltabilir. Önce eldeki listeyi al.
                    let hal = w.hal(ag::durum, ag::oku);
                    let tarandi = matches!(w, Wifi::Tara) && ag::tara().is_ok();
                    Sonuc::Wifi(no, hal, oldu, tarandi)
                }
                Is::Cikislar => Sonuc::Cikislar(crate::sistem::Ses::cikislar()),
                Is::Bt(no, b) => {
                    let oldu = match b { Bt::Oku => true, Bt::Bagla(k, v) => crate::bluetooth::bagla(&k, v).is_ok(), Bt::Ac(v) => crate::bluetooth::ac(v).is_ok() };
                    Sonuc::Bt(no, crate::bluetooth::oku(), oldu)
                }
                Is::Ekranlar => Sonuc::Ekranlar(crate::parlaklik::oku()),
                Is::Duzen(i) => Sonuc::Duzen(crate::duzen::isle(i)),
                Is::Topla(c) => Sonuc::Topla(c.duzen()),
                Is::Simge(k) => { let r = pen::simge(&k).ok(); Sonuc::Simge(k, r) }
                Is::Uygulamalar => Sonuc::Uygulamalar(pen::uygulamalar()),
                Is::Limit => Sonuc::Limit(crate::limit::codex()),
                // birkaç saniye sürer, bu yüzden kendi yolunda yürür
                Is::Claude(sn) => Sonuc::Claude(crate::limit::claude(sn)),
                Is::Bildirimler => { let Some(b) = crate::bildirim::oku() else { continue }; Sonuc::Bildirimler(b) }
                Is::BildirimSil(l) => { crate::bildirim::sil(&l); let Some(b) = crate::bildirim::oku() else { continue }; Sonuc::Bildirimler(b) }
                Is::Zil => { if !crate::bildirim::zile_bak() { continue } Sonuc::Zil }
                Is::Ag => Sonuc::Ag(crate::sistem::ag()),
                Is::Yuk => Sonuc::Yuk(olcer.olc()),
                Is::Sarki => Sonuc::Sarki(olcer.sarki()),
                Is::SarkiKomut(k) => { crate::yuk::sarki_komut(k); std::thread::sleep(std::time::Duration::from_millis(120)); Sonuc::Sarki(olcer.sarki()) }
                Is::YolSimge(y) => { let r = crate::yuk::simge(&y); Sonuc::YolSimge(y, r) }
                Is::Sonlar => Sonuc::Sonlar(pen::sonlar(4)),
                Is::TabSay(h) => Sonuc::TabSay(h, okur.kac(h)),
                Is::Tab(h) => Sonuc::Tab(h, okur.oku(h)),
                Is::TabSec(h, i) => { if let Err(e) = okur.sec(h, i) { crate::kayit(&format!("sekme secilemedi {:08x}", e.code().0)); } continue }
                Is::UygSes(l, k, d) => { let v = masa.degis(&l, &k, d); Sonuc::UygSes(k, v) }
                Is::UygSesBirak => { masa.unut(); continue }
                Is::TabUnut => { okur.unut(); continue }
            };
            haber.ver(s);
        }
    });
    yol
}
