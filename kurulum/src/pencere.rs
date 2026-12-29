use crate::{dil, resim::*, sistem};
use std::{cell::Cell, io, sync::mpsc};
use windows::{
    Win32::{
        Foundation::*,
        Graphics::Gdi::*,
        System::{Com::*, LibraryLoader::*},
        UI::{HiDpi::*, Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
    },
    core::{Result, w},
};

thread_local! {static MESGUL:Cell<bool>=const {Cell::new(false)};}
const GUNCEL: u32 = WM_APP + 1;
unsafe extern "system" fn yordam(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe {
        match m {
            WM_CLOSE if MESGUL.get() => LRESULT(0),
            WM_DESTROY => {
                PostQuitMessage(0);
                LRESULT(0)
            }
            WM_DPICHANGED => {
                let r = &*(l.0 as *const RECT);
                let _ = SetWindowPos(
                    h,
                    None,
                    r.left,
                    r.top,
                    0,
                    0,
                    SWP_NOZORDER | SWP_NOSIZE | SWP_NOACTIVATE,
                );
                let _ = PostMessageW(Some(h), GUNCEL, WPARAM(1), LPARAM(0));
                LRESULT(0)
            }
            _ => DefWindowProcW(h, m, w, l),
        }
    }
}

// WIC ve katmanlı pencere aynı önceden çarpılmış BGRA piksellerini kullanır.
fn boya(h: HWND, c: &Cizer, e: Ekran, ust: Tus, basili: bool) -> Result<()> {
    unsafe {
        let img = c.ciz(e, GetDpiForWindow(h), ust, basili)?;
        let (mut x, mut y) = (0, 0);
        img.GetSize(&mut x, &mut y)?;
        let bilgi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: x as i32,
                biHeight: -(y as i32),
                biPlanes: 1,
                biBitCount: 32,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut p = std::ptr::null_mut();
        let bmp = CreateDIBSection(None, &bilgi, DIB_RGB_COLORS, &mut p, None, 0)?;
        let dc = CreateCompatibleDC(None);
        let eski = SelectObject(dc, bmp.into());
        let kat = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as _,
            SourceConstantAlpha: 255,
            AlphaFormat: AC_SRC_ALPHA as _,
            ..Default::default()
        };
        let r = img
            .CopyPixels(
                std::ptr::null(),
                x * 4,
                std::slice::from_raw_parts_mut(p as *mut u8, (x * y * 4) as usize),
            )
            .and_then(|_| {
                UpdateLayeredWindow(
                    h,
                    None,
                    None,
                    Some(&SIZE {
                        cx: x as _,
                        cy: y as _,
                    }),
                    Some(dc),
                    Some(&POINT::default()),
                    COLORREF(0),
                    Some(&kat),
                    ULW_ALPHA,
                )
            });
        SelectObject(dc, eski);
        let _ = DeleteDC(dc);
        let _ = DeleteObject(bmp.into());
        r
    }
}
fn hata(err: io::Error) -> Ekran {
    Ekran::Hata(match err.kind() {
        io::ErrorKind::InvalidData | io::ErrorKind::UnexpectedEof => dil::c("Paket bozuk, yeniden indir"),
        io::ErrorKind::AlreadyExists => dil::c("Diğer kurulumun bitmesini bekle"),
        io::ErrorKind::InvalidInput => dil::c("Kaydedilemedi"),
        io::ErrorKind::StorageFull => dil::c("Diskte yer açıp tekrar dene"),
        _ => dil::c("Pervaz'ı kapatıp tekrar dene"),
    })
}
#[test]
fn hedef_hatasi_cevrilir() {
    for i in 0..dil::DILLER.len() {
        dil::DENEME_DILI.set(Some(i));
        assert!(hata(io::ErrorKind::InvalidInput.into()) == Ekran::Hata(dil::c("Kaydedilemedi")));
    }
    dil::DENEME_DILI.set(None);
}
fn basla(h: HWND, sil: Option<bool>, tx: mpsc::Sender<Ekran>) {
    MESGUL.set(true);
    let hwnd = h.0 as usize;
    std::thread::spawn(move || {
        let gonder = |e| {
            let _ = tx.send(e);
            unsafe {
                let _ = PostMessageW(Some(HWND(hwnd as _)), GUNCEL, WPARAM(0), LPARAM(0));
            }
        };
        let mut son = 0;
        let r = if let Some(s) = sil {
            sistem::kaldir(s)
        } else {
            sistem::yukle(|p| {
                if p != son {
                    son = p;
                    gonder(Ekran::Kur(p))
                }
            })
        };
        gonder(match r {
            Ok(()) => Ekran::Son,
            Err(e) => hata(e),
        });
    });
}
pub fn goster(kaldir: bool) -> io::Result<()> {
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let _com = crate::com::Com::basla(COINIT_APARTMENTTHREADED)?;
        let c = Cizer::yeni()?;
        let instance = GetModuleHandleW(None)?.into();
        let sinif = WNDCLASSW {
            lpszClassName: w!("PervazKur"),
            lpfnWndProc: Some(yordam),
            hInstance: instance,
            hIcon: LoadIconW(Some(instance), windows::core::PCWSTR(1usize as _))
                .unwrap_or_default(),
            ..Default::default()
        };
        if RegisterClassW(&sinif) == 0 {
            return Err(io::Error::last_os_error());
        }
        let dpi = GetDpiForSystem() as i32;
        let mut r = RECT::default();
        SystemParametersInfoW(
            SPI_GETWORKAREA,
            0,
            Some(&mut r as *mut _ as _),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )?;
        let h = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_APPWINDOW,
            sinif.lpszClassName,
            w!("Pervaz"),
            WS_POPUP | WS_SYSMENU,
            (r.right + r.left - EN * dpi / 96) / 2,
            (r.bottom + r.top - BOY * dpi / 96) / 2,
            EN,
            BOY,
            None,
            None,
            Some(sinif.hInstance),
            None,
        )?;
        let mut e = if kaldir {
            Ekran::Kaldir(false)
        } else {
            Ekran::Hos
        };
        let (mut ust, mut bas) = (Tus::Yok, Tus::Yok);
        boya(h, &c, e, ust, false)?;
        let _ = ShowWindow(h, SW_SHOW);
        let (tx, rx) = mpsc::channel();
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).0 > 0 {
            let once = (e, ust, bas);
            let mut sec = Tus::Yok;
            let dpi = GetDpiForWindow(h).max(1) as i32;
            let x = m.lParam.0 as i16 as i32 * 96 / dpi;
            let y = (m.lParam.0 >> 16) as i16 as i32 * 96 / dpi;
            match m.message {
                WM_MOUSEMOVE | WM_LBUTTONDOWN | WM_LBUTTONUP => {
                    ust = tus(x, y, e);
                    let _ = SetCursor(
                        LoadCursorW(None, if ust == Tus::Yok { IDC_ARROW } else { IDC_HAND }).ok(),
                    );
                    if m.message == WM_LBUTTONDOWN {
                        if ust == Tus::Yok && y < 130 {
                            let _ = SendMessageW(
                                h,
                                WM_NCLBUTTONDOWN,
                                Some(WPARAM(HTCAPTION as _)),
                                None,
                            );
                        } else {
                            bas = ust;
                            SetCapture(h);
                        }
                    } else if m.message == WM_LBUTTONUP {
                        let _ = ReleaseCapture();
                        if bas == ust {
                            sec = bas;
                        }
                        bas = Tus::Yok;
                    } else {
                        let mut iz = TRACKMOUSEEVENT {
                            cbSize: size_of::<TRACKMOUSEEVENT>() as _,
                            dwFlags: TME_LEAVE,
                            hwndTrack: h,
                            ..Default::default()
                        };
                        let _ = TrackMouseEvent(&mut iz);
                    }
                }
                0x02a3 => ust = Tus::Yok, // WM_MOUSELEAVE
                WM_KEYDOWN if m.lParam.0 & (1 << 30) == 0 => match m.wParam.0 {
                    27 => sec = Tus::Cikis,
                    13 => sec = Tus::Ana,
                    32 if kaldir => sec = Tus::Sil,
                    32 => sec = Tus::Ana,
                    _ => (),
                },
                GUNCEL => {
                    for yeni in rx.try_iter() {
                        e = yeni;
                        if !matches!(e, Ekran::Kur(_) | Ekran::Bekle) {
                            MESGUL.set(false);
                        }
                        if kaldir && e == Ekran::Son {
                            return Ok(());
                        }
                    }
                }
                _ => {
                    let _ = TranslateMessage(&m);
                    DispatchMessageW(&m);
                }
            }
            if !MESGUL.get() {
                match (sec, e) {
                    (Tus::Cikis, _) | (Tus::Ana, Ekran::Hata(_)) => break,
                    (Tus::Ana, Ekran::Son) => match sistem::ac() {
                        Ok(()) => break,
                        Err(err) => e = hata(err),
                    },
                    (Tus::Ana, Ekran::Hos) => {
                        e = Ekran::Kur(0);
                        basla(h, None, tx.clone());
                    }
                    (Tus::Sil, Ekran::Kaldir(s)) => e = Ekran::Kaldir(!s),
                    (Tus::Ana, Ekran::Kaldir(s)) => {
                        e = Ekran::Bekle;
                        basla(h, Some(s), tx.clone());
                    }
                    _ => (),
                }
            }
            if once != (e, ust, bas) || (m.message == GUNCEL && m.wParam.0 == 1) {
                boya(h, &c, e, ust, bas == ust)?;
            }
        }
        Ok(())
    }
}
