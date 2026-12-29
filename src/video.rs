//! FTL3: üç katman NV12'nin Y düzleminde. Her 120 kare bağımsız bir kapalı GOP.
use std::{ffi::c_void, mem::ManuallyDrop, ptr, slice};
use windows::{
    core::{Interface, Result, HRESULT, w, s},
    Win32::{Foundation::*, Media::MediaFoundation::*, System::{Com::*, LibraryLoader::*}},
};

type Nesne = unsafe extern "system" fn(*mut *mut c_void) -> HRESULT;
type Tampon = unsafe extern "system" fn(u32, u32, *mut *mut c_void) -> HRESULT;
pub struct Ortam {
    tur: Nesne, ornek: Nesne, tampon: Tampon,
    _com: Com,
    kapat: unsafe extern "system" fn() -> HRESULT,
}
impl Drop for Ortam { fn drop(&mut self) { unsafe { let _ = (self.kapat)(); } } }
struct Com(bool);
impl Drop for Com { fn drop(&mut self) { if self.0 { unsafe { CoUninitialize() } } } }

// Windows N'de mfplat.dll bile olmayabilir. Yalnız maskot istenince yükle.
pub fn baslat() -> Result<Ortam> {
    let hr = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
    if hr != RPC_E_CHANGED_MODE { hr.ok()?; }
    let _com = Com(hr.is_ok());
    unsafe {
        static DLL: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
        let dll = HMODULE(*DLL.get_or_init(|| LoadLibraryExW(w!("mfplat.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32)
            .map_or(0, |h| h.0 as usize)) as _);
        if dll.is_invalid() { return Err(HRESULT::from_win32(ERROR_MOD_NOT_FOUND.0).into()); }
        macro_rules! al {
            ($ad:literal, $tur:ty) => {
                std::mem::transmute::<unsafe extern "system" fn() -> isize, $tur>(
                    GetProcAddress(dll, s!($ad)).ok_or(E_NOTIMPL)?)
            };
        }
        let basla = al!("MFStartup", unsafe extern "system" fn(u32, u32) -> HRESULT);
        let tur = al!("MFCreateMediaType", Nesne);
        let ornek = al!("MFCreateSample", Nesne);
        let tampon = al!("MFCreateAlignedMemoryBuffer", Tampon);
        let kapat = al!("MFShutdown", unsafe extern "system" fn() -> HRESULT);
        basla(MF_VERSION, MFSTARTUP_LITE).ok()?;
        Ok(Ortam { tur, ornek, tampon, kapat, _com })
    }
}

impl Ortam {
    fn ornek(&self, boy: u32, hizala: u32) -> Result<(IMFSample, IMFMediaBuffer)> {
        unsafe {
            let mut p = ptr::null_mut();
            (self.ornek)(&mut p).ok()?;
            let s = IMFSample::from_raw(p);
            (self.tampon)(boy, hizala, &mut p).ok()?;
            let b = IMFMediaBuffer::from_raw(p);
            s.AddBuffer(&b)?;
            Ok((s,b))
        }
    }
    fn cozucu(&self, en: usize, boy: usize) -> Result<IMFTransform> {
        unsafe {
            let t: IMFTransform = CoCreateInstance(&CLSID_MSH264DecoderMFT, None, CLSCTX_INPROC_SERVER)?;
            if let Ok(api) = t.cast::<ICodecAPI>() {
                let _ = api.SetValue(&CODECAPI_AVDecNumWorkerThreads, &4i32.into());
            }
            let mut p = ptr::null_mut();
            (self.tur)(&mut p).ok()?;
            let g = IMFMediaType::from_raw(p);
            g.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)?;
            g.SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_H264)?;
            g.SetUINT64(&MF_MT_FRAME_SIZE, ((en as u64) << 32) | boy as u64)?;
            g.SetUINT64(&MF_MT_FRAME_RATE, (60 << 32) | 1)?;
            g.SetUINT32(&MF_MT_INTERLACE_MODE, MFVideoInterlace_Progressive.0 as u32)?;
            t.SetInputType(0, &g, 0)?;
            Ok(t)
        }
    }
}

struct Cikis { satir: usize, ornek: Option<IMFSample> }
fn cikis(m: &Ortam, t: &IMFTransform, en: usize, boy: usize) -> Result<Cikis> {
    unsafe {
        for i in 0..32 {
            let tur = t.GetOutputAvailableType(0, i)?;
            if tur.GetGUID(&MF_MT_SUBTYPE)? != MFVideoFormat_NV12 { continue; }
            let olcu = tur.GetUINT64(&MF_MT_FRAME_SIZE)?;
            let (e, b) = ((olcu >> 32) as usize, olcu as u32 as usize);
            if e != en || b != boy { return Err(E_INVALIDARG.into()); }
            t.SetOutputType(0, &tur, 0)?;
            let satir = tur.GetUINT32(&MF_MT_DEFAULT_STRIDE).unwrap_or(e as u32) as usize;
            let bilgi = t.GetOutputStreamInfo(0)?;
            if satir < e || satir > 16384 || bilgi.cbSize > 128 << 20 { return Err(E_INVALIDARG.into()); }
            let ornek = if bilgi.dwFlags & MFT_OUTPUT_STREAM_PROVIDES_SAMPLES.0 as u32 != 0 { None }
                else { Some(m.ornek(bilgi.cbSize.max((satir*b*3/2) as u32), bilgi.cbAlignment.saturating_sub(1))?.0) };
            return Ok(Cikis { satir, ornek });
        }
    }
    Err(E_FAIL.into())
}

struct Kareler {
    en: usize, boy: usize, n: usize, gelen: usize, veri: Vec<u8>,
}
impl Kareler {
    fn ekle(&mut self, s: &IMFSample, satir: usize) -> Result<()> {
        let (en, boy, f) = (self.en, self.boy, self.gelen);
        if f >= self.n { return Err(E_FAIL.into()); }
        unsafe {
            let b = s.ConvertToContiguousBuffer()?;
            let (mut p, mut uzunluk) = (ptr::null_mut(), 0);
            b.Lock(&mut p, None, Some(&mut uzunluk))?;
            if (uzunluk as usize) < satir * boy * 3 {
                b.Unlock()?;
                return Err(E_FAIL.into());
            }
            // NV12 renk düzlemi ve hizalama satırları atılır.
            let ham = slice::from_raw_parts(p, satir * boy * 3);
            for kat in 0..3 {
                let hedef = &mut self.veri[(kat*self.n + f)*en*boy..][..en*boy];
                let kaynak = &ham[kat*satir*boy..];
                for (a,b) in hedef.chunks_exact_mut(en).zip(kaynak.chunks_exact(satir)) { a.copy_from_slice(&b[..en]); }
            }
            b.Unlock()?;
        }
        self.gelen += 1;
        Ok(())
    }
    fn al(&mut self, m: &Ortam, t: &IMFTransform, c: &mut Cikis) -> Result<()> {
        unsafe {
            loop {
                // Dolu tamponu tekrar verirsek ikinci karede CopyDecodedFrame başarısız olur.
                if let Some(s) = &c.ornek { s.GetBufferByIndex(0)?.SetCurrentLength(0)?; s.DeleteAllItems()?; }
                let mut o = MFT_OUTPUT_DATA_BUFFER { pSample: ManuallyDrop::new(c.ornek.clone()), ..Default::default() };
                let r = t.ProcessOutput(0, std::slice::from_mut(&mut o), &mut 0);
                let s = ManuallyDrop::take(&mut o.pSample);
                ManuallyDrop::drop(&mut o.pEvents);
                match r {
                    Err(e) if e.code() == MF_E_TRANSFORM_NEED_MORE_INPUT => return Ok(()),
                    Err(e) if e.code() == MF_E_TRANSFORM_STREAM_CHANGE => {
                        *c = cikis(m, t, self.en.next_multiple_of(16), (3*self.boy).next_multiple_of(16))?;
                    }
                    Err(e) => return Err(e),
                    Ok(()) => self.ekle(&s.ok_or(E_FAIL)?, c.satir)?,
                }
            }
        }
    }
}
fn al<'a>(b: &mut &'a [u8], n: usize) -> Result<&'a [u8]> {
    let (v, kalan) = b.split_at_checked(n).ok_or(E_INVALIDARG)?;
    *b = kalan;
    Ok(v)
}
fn sayi(b: &mut &[u8]) -> Result<usize> { Ok(u32::from_le_bytes(al(b,4)?.try_into().unwrap()) as usize) }
/// Örtünün sıfır olduğu yerler, kayıpsız: art arda aynı olanların LEB128 sayıları, her kare bir öncekinden fark
fn maske(b: &[u8], boy: usize, kare: usize) -> Result<Vec<bool>> {
    let mut m = Vec::with_capacity(boy);
    let (mut n, mut kay, mut bos) = (0usize, 0, false);
    for &x in b {
        if kay > 28 { return Err(E_INVALIDARG.into()); }
        n |= ((x & 127) as usize) << kay;
        kay += 7;
        if x < 128 {
            if n > boy - m.len() { return Err(E_INVALIDARG.into()); }
            m.resize(m.len() + n, bos);
            (n, kay, bos) = (0, 0, !bos);
        }
    }
    if m.len() != boy || kay != 0 { return Err(E_INVALIDARG.into()); }
    for i in kare..boy { m[i] ^= m[i - kare]; }
    Ok(m)
}

pub fn ac(m: &Ortam, mut b: &[u8], en: usize, boy: usize, n: usize) -> Result<(Vec<u8>, [usize;4])> {
    let pay = al(&mut b,8)?;
    let pay = std::array::from_fn(|i| u16::from_le_bytes([pay[2*i], pay[2*i+1]]) as usize);
    let (e,h) = (en.next_multiple_of(16), (3*boy).next_multiple_of(16));
    let t = m.cozucu(e,h)?;
    let mut c = cikis(m, &t, e,h)?;
    let kare = en*boy;
    let mut k = Kareler { en, boy, n, gelen: 0, veri: vec![0; 3*kare*n] };
    // Parça: boş yerlerin maskesi, ardından kare başına
    // üst 8 bit gösterim sırası, alt 24 bit Annex-B örneğinin boyu.
    let mut maskeler = vec![];
    unsafe {
        t.ProcessMessage(MFT_MESSAGE_NOTIFY_BEGIN_STREAMING, 0)?;
        t.ProcessMessage(MFT_MESSAGE_NOTIFY_START_OF_STREAM, 0)?;
        for ilk in (0..n).step_by(120) {
            let adet = (n-ilk).min(120);
            let boyu = sayi(&mut b)?;
            maskeler.push(maske(al(&mut b,boyu)?, adet*kare, kare)?);
            let mut dizin = al(&mut b,4*adet)?;
            for _ in 0..adet {
                let v = sayi(&mut dizin)?;
                if v>>24 >= adet { return Err(E_INVALIDARG.into()); }
                let veri = al(&mut b,v & 0xffffff)?;
                let (s, tampon) = m.ornek(veri.len() as u32,0)?;
                let mut p = ptr::null_mut();
                tampon.Lock(&mut p, None, None)?;
                ptr::copy_nonoverlapping(veri.as_ptr(),p,veri.len());
                tampon.Unlock()?;
                tampon.SetCurrentLength(veri.len() as u32)?;
                s.SetSampleTime(((ilk + (v>>24)) as i64)*10_000_000/60)?;
                s.SetSampleDuration(10_000_000/60)?;
                t.ProcessInput(0,&s,0)?;
                k.al(m,&t,&mut c)?;
            }
        }
        t.ProcessMessage(MFT_MESSAGE_NOTIFY_END_OF_STREAM,0)?;
        t.ProcessMessage(MFT_MESSAGE_COMMAND_DRAIN,0)?;
        k.al(m,&t,&mut c)?;
        t.ProcessMessage(MFT_MESSAGE_NOTIFY_END_STREAMING,0)?;
    }
    if k.gelen != n || !b.is_empty() { return Err(E_FAIL.into()); }
    let ortu = &mut k.veri[2*n*kare..];
    for (a, bos) in ortu.iter_mut().zip(maskeler.iter().flatten()) {
        *a = if *bos { 0 } else if *a >= 253 { 255 } else { (*a).max(1) };
    }
    Ok((k.veri, pay))
}
