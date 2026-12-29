//! Kurucu ve çubuk aynı yolu ve aynı kısayolu tanısın.
use std::{
    ffi::OsString, fs, io,
    os::windows::{ffi::{OsStrExt, OsStringExt}, fs::MetadataExt},
    path::Path,
};
use windows::{
    Win32::{
        Globalization::{CSTR_EQUAL, CompareStringOrdinal},
        Storage::FileSystem::FILE_ATTRIBUTE_REPARSE_POINT,
        System::Com::*,
        UI::Shell::{IShellLinkW, SLGP_RAWPATH, ShellLink},
    },
    core::{HSTRING, Interface},
};

pub fn ayni(a: &Path, b: &Path) -> bool {
    let yol = |p: &Path| {
        let mut v: Vec<_> = p.as_os_str().encode_wide().collect();
        while v.last() == Some(&(b'\\' as u16)) { v.pop(); }
        v
    };
    let (a, b) = (yol(a), yol(b));
    !a.is_empty() && unsafe { CompareStringOrdinal(&a, &b, true) == CSTR_EQUAL }
}

/// Yalnız ilk sözcük. Kapanmayan tırnakta veya bitişik ekte sahiplik varsayma.
pub fn komut(s: &str) -> Option<&Path> {
    let bos = [' ', '\t'];
    let s = s.trim_start_matches(bos);
    let yol = if let Some(s) = s.strip_prefix('"') {
        let (yol, ek) = s.split_once('"')?;
        if !ek.is_empty() && !ek.starts_with(bos) { return None; }
        yol
    } else {
        s.split(bos).next()?
    };
    (!yol.is_empty() && !yol.contains('"')).then(|| Path::new(yol))
}

/// COM açık olmalı. Hedefi arama, kısayolda yazanı oku.
pub fn bizim(yol: &Path, exe: &Path) -> bool {
    let Ok(m) = yol.symlink_metadata() else { return false };
    if !m.is_file() || m.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT.0 != 0 {
        return false;
    }
    let oku = || unsafe {
        let k: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
        k.cast::<IPersistFile>()?.Load(&HSTRING::from(yol.as_os_str()), STGM_READ)?;
        let mut b = [0; 32768];
        k.GetPath(&mut b, std::ptr::null_mut(), SLGP_RAWPATH.0 as u32)?;
        let n = b.iter().position(|&x| x == 0).unwrap_or(0);
        windows::core::Result::Ok(OsString::from_wide(&b[..n]))
    };
    oku().is_ok_and(|p| ayni(Path::new(&p), exe))
}

pub fn kisayol_sil(yol: &Path, exe: &Path) -> io::Result<()> {
    if bizim(yol, exe) { fs::remove_file(yol)?; }
    Ok(())
}

#[test]
fn komutta_yalniz_hedef_sayilir() {
    let exe = Path::new(r"C:\Örnek Yer\Pervaz.exe");
    assert!(ayni(komut(r#"  "c:\örnek yer\pervaz.EXE\" --geri"#).unwrap(), exe));
    assert!(ayni(komut("C:\\a.exe\t--geri").unwrap(), Path::new(r"c:\A.exe")));
    for s in [r#""C:\Örnek Yer\Pervaz.exe"#, r#""C:\Örnek Yer\Pervaz.exe".bak"#,
        r#"x.exe "C:\Örnek Yer\Pervaz.exe""#, r"C:\Örnek Yer\Pervaz.exe", "", r#""""#] {
        assert!(!komut(s).is_some_and(|p| ayni(p, exe)));
    }
}
