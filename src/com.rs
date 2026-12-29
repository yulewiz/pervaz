use windows::Win32::System::Com::{COINIT, CoInitializeEx, CoUninitialize};

/// Başlatan iplikte bırakılır.
pub struct Com(std::marker::PhantomData<*mut ()>);
impl Com {
    pub fn basla(tur: COINIT) -> windows::core::Result<Self> {
        unsafe { CoInitializeEx(None, tur).ok()?; }
        Ok(Self(std::marker::PhantomData))
    }
}
impl Drop for Com {
    fn drop(&mut self) { unsafe { CoUninitialize(); } }
}
