//! PERVAZ01: küçük kurucu + veri + dizin + dizinin SHA-256'sı + dizin boyu + im.
//! Tüm sayılar little endian. Dizin sabit sırada, paketten yol okunmaz.
//! İlk kayıt sıkıştırılmamış kurucu (kaldırmak için). Her kayıtta u64 boy,
//! her 1 MiB için u32 saklanan boy, saklanan ve açılan parçaların SHA-256'sı.
use super::{AYAR, KALDIR, VERI, dosyalar, sik::*};
use std::{
    fs::{self, File},
    io::{self, Read, Seek, SeekFrom, Write},
    path::Path,
};
use windows::{
    Win32::{
        Security::Cryptography::*,
        Storage::{Compression::*, FileSystem::GetDiskFreeSpaceExW},
    },
    core::HSTRING,
};

const IM: &[u8; 8] = b"PERVAZ01";
const SINIR: u64 = 400_000_000;
fn denetle(ok: bool) -> io::Result<()> {
    if !ok {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Paket bozuk. Yeniden indir.",
        ));
    }
    Ok(())
}
fn sha(b: &[u8]) -> io::Result<[u8; 32]> {
    let mut v = [0; 32];
    unsafe {
        BCryptHash(BCRYPT_SHA256_ALG_HANDLE, None, b, &mut v).ok()?;
    }
    Ok(v)
}

pub fn yaz(
    kurucu: &Path,
    program: &Path,
    veri: &Path,
    lisans: &Path,
    hedef: &Path,
) -> io::Result<()> {
    for g in fs::read_dir(veri)? {
        let g = g?;
        if !g.file_type()?.is_file() || !VERI.contains(&g.file_name().to_str().unwrap_or("")) {
            return Err(io::Error::other(format!(
                "Beklenmeyen dosya: {:?}",
                g.path()
            )));
        }
    }
    let mut cikti = File::create_new(hedef)?;
    let mut dizin = vec![];
    let mut b = vec![0; BLOK];
    let mut v = vec![0; 2 * BLOK];
    let mut toplam = 0;
    for (i, yol) in [kurucu.to_owned()]
        .into_iter()
        .chain(VERI.map(|ad| veri.join(ad)))
        .chain([lisans.to_owned(), program.to_owned()])
        .enumerate()
    {
        let mut f = File::open(yol)?;
        let mut kalan = f.metadata()?.len();
        denetle(kalan > 0 && kalan < SINIR)?;
        toplam += kalan;
        denetle(toplam < SINIR)?;
        dizin.extend(kalan.to_le_bytes());
        while kalan > 0 {
            let n = kalan.min(BLOK as u64) as usize;
            f.read_exact(&mut b[..n])?;
            // .bin dosyaları zaten sıkışık. Yalnız lisans ve programı sıkıştır.
            let z = if i <= VERI.len() { n } else { sik(&b[..n], &mut v)? };
            let parca = if z < n { &v[..z] } else { &b[..n] };
            cikti.write_all(parca)?;
            dizin.extend((parca.len() as u32).to_le_bytes());
            let h = sha(parca)?;
            dizin.extend(h);
            dizin.extend(if z < n { sha(&b[..n])? } else { h });
            kalan -= n as u64;
        }
    }
    cikti.write_all(&dizin)?;
    cikti.write_all(&sha(&dizin)?)?;
    cikti.write_all(&(dizin.len() as u32).to_le_bytes())?;
    cikti.write_all(IM)?;
    denetle(cikti.stream_position()? < SINIR)?;
    cikti.sync_all()
}

fn oku<const N: usize>(f: &mut impl Read) -> io::Result<[u8; N]> {
    let mut b = [0; N];
    f.read_exact(&mut b)?;
    Ok(b)
}
struct Dosya {
    ad: &'static str,
    boy: u64,
    parcalar: Vec<(usize, [u8; 32], [u8; 32])>,
}
fn dizin(f: &mut File) -> io::Result<(Vec<Dosya>, u64)> {
    let son = f.seek(SeekFrom::End(-44))?;
    let h = oku::<32>(f)?;
    let n = u32::from_le_bytes(oku(f)?) as usize;
    denetle(oku::<8>(f)? == *IM && n < 256 * 1024 && n as u64 <= son && son < SINIR)?;
    f.seek(SeekFrom::Start(son - n as u64))?;
    let mut veri = vec![0; n];
    f.read_exact(&mut veri)?;
    denetle(sha(&veri)? == h)?;
    let mut d = &veri[..];
    let mut l = vec![];
    let (mut toplam, mut yer) = (0, 0);
    for ad in [KALDIR].into_iter().chain(dosyalar()) {
        let boy = u64::from_le_bytes(oku(&mut d)?);
        denetle(boy > 0 && boy < SINIR && toplam + boy < SINIR)?;
        toplam += boy;
        let mut parcalar = vec![];
        for i in (0..boy).step_by(BLOK) {
            let z = u32::from_le_bytes(oku(&mut d)?) as usize;
            let ham = (boy - i).min(BLOK as u64) as usize;
            denetle(z > 0 && z <= ham && (ad != KALDIR || ham == z))?;
            yer += z as u64;
            parcalar.push((z, oku(&mut d)?, oku(&mut d)?));
        }
        l.push(Dosya { ad, boy, parcalar });
    }
    denetle(d.is_empty() && yer + n as u64 == son)?;
    f.rewind()?;
    Ok((l, toplam))
}

fn ac(
    f: &mut File,
    l: Vec<Dosya>,
    toplam: u64,
    hedef: &Path,
    sessiz: bool,
    ilerle: &mut impl FnMut(u32),
) -> io::Result<()> {
    let mut b = vec![0; BLOK];
    let mut v = vec![0; BLOK];
    let mut yazilan = 0;
    for dosya in l {
        let mut cikti = if sessiz && dosya.ad == KALDIR {
            None
        } else {
            Some(File::create_new(hedef.join(dosya.ad))?)
        };
        let mut kalan = dosya.boy;
        for (z, h, h2) in dosya.parcalar {
            let n = kalan.min(BLOK as u64) as usize;
            f.read_exact(&mut b[..z])?;
            denetle(sha(&b[..z])? == h)?;
            let ham = if z == n {
                denetle(h == h2)?;
                &b[..n]
            } else {
                unsafe {
                    let mut a = DECOMPRESSOR_HANDLE::default();
                    CreateDecompressor(COMPRESS_ALGORITHM_XPRESS_HUFF, None, &mut a)?;
                    let mut m = 0;
                    let r = Decompress(
                        a,
                        Some(b.as_ptr() as _),
                        z,
                        Some(v.as_mut_ptr() as _),
                        n,
                        Some(&mut m),
                    );
                    let _ = CloseDecompressor(a);
                    r?;
                    denetle(m == n && sha(&v[..n])? == h2)?;
                }
                &v[..n]
            };
            if let Some(o) = &mut cikti {
                o.write_all(ham)?;
            }
            kalan -= n as u64;
            yazilan += n as u64;
            ilerle((yazilan * 98 / toplam) as u32);
        }
        if let Some(o) = cikti {
            o.sync_all()?;
        }
    }
    Ok(())
}

fn yer(bos: u64, gereken: u64) -> io::Result<()> {
    if bos < gereken + 8 * 1024 * 1024 {
        return Err(io::Error::new(
            io::ErrorKind::StorageFull,
            format!(
                "Diskte en az {} MB boş yer gerekiyor.",
                gereken.div_ceil(1_000_000) + 9
            ),
        ));
    }
    Ok(())
}
pub fn kur(
    paket: &Path,
    hedef: &Path,
    sessiz: bool,
    kayitli: bool,
    mut ilerle: impl FnMut(u32),
    kapat: impl FnOnce() -> io::Result<()>,
    kaydet: impl FnOnce() -> io::Result<()>,
) -> io::Result<()> {
    let mut f = File::open(paket)?;
    let (l, toplam) = dizin(&mut f)?;
    // Yabancı klasörde kilit bile oluşturma. Üst klasörler başka diske
    // taşınmış olabilir, yalnız hedefin kendisi yönlendirme olamaz.
    klasor(hedef)?;
    fs::create_dir_all(hedef)?;
    hedefi_denetle(hedef, kayitli)?;
    let _kilit = kilit(hedef)?;
    let sahne = hedef.join(".pervaz-kur");
    toparla(hedef, &sahne)?;
    let mut bos = 0;
    unsafe {
        GetDiskFreeSpaceExW(
            &HSTRING::from(hedef.as_os_str()),
            Some(&mut bos),
            None,
            None,
        )?;
    }
    yer(bos, toplam)?;
    fs::create_dir(&sahne)?;
    File::create_new(sahne.join("PERVAZ01"))?.sync_all()?;
    let islem = (|| {
        ac(&mut f, l, toplam, &sahne, sessiz, &mut ilerle)?;
        if !sessiz {
            kapat()?;
        }
        ilerle(99);
        degistir(hedef, &sahne, sessiz, kaydet)
    })();
    toparla(hedef, &sahne)?;
    islem
}

// Kilit işlem ölünce de kalkar. Yedekler asıl dosyayla aynı diskte.
pub fn kilit(hedef: &Path) -> io::Result<File> {
    use std::os::windows::fs::OpenOptionsExt;
    use windows::Win32::Storage::FileSystem::FILE_FLAG_DELETE_ON_CLOSE;
    klasor(hedef)?;
    File::options()
        .write(true)
        .create_new(true)
        .share_mode(0)
        .custom_flags(FILE_FLAG_DELETE_ON_CLOSE.0)
        .open(hedef.join(".pervaz-kilit"))
}
fn reddet() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, "Bu klasöre yazılamadı.")
}
fn uygun(n: u32, klasor: bool) -> bool {
    use windows::Win32::Storage::FileSystem::{FILE_ATTRIBUTE_DIRECTORY, FILE_ATTRIBUTE_REPARSE_POINT};
    n & FILE_ATTRIBUTE_REPARSE_POINT.0 == 0 && (n & FILE_ATTRIBUTE_DIRECTORY.0 != 0) == klasor
}
// try_exists kırık bağlantıyı yok sayar.
fn var(p: &Path, klasor: bool) -> io::Result<bool> {
    use std::os::windows::fs::MetadataExt;
    match p.symlink_metadata() {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e),
        Ok(m) if !uygun(m.file_attributes(), klasor) => Err(reddet()),
        Ok(_) => Ok(true),
    }
}
fn klasor(p: &Path) -> io::Result<bool> { var(p, true) }
pub fn dosya(p: &Path) -> io::Result<bool> { var(p, false) }

fn hedefi_denetle(hedef: &Path, kayitli: bool) -> io::Result<()> {
    klasor(hedef)?;
    if !kayitli && !dosya(&hedef.join("pervaz.exe"))? && !bizden_kalan(hedef)? {
        return Err(reddet());
    }
    for ad in [KALDIR, ".pervaz-kilit"].into_iter().chain(dosyalar()) {
        dosya(&hedef.join(ad))?;
    }
    Ok(())
}
/// Klasör boşsa ya da içindeki her şey bizden kaldıysa: kaldırırken bırakılan
/// ayarlar, silinemeyen kaldırıcı, yarıda kesilmiş ilk kurulum.
fn bizden_kalan(hedef: &Path) -> io::Result<bool> {
    let sahne = hedef.join(".pervaz-kur");
    let yarim = klasor(&sahne)? && dosya(&sahne.join("PERVAZ01"))?;
    for g in fs::read_dir(hedef)? {
        let ad = g?.file_name();
        let Some(ad) = ad.to_str() else { return Ok(false) };
        let bizden = match ad {
            ".pervaz-kilit" | "pervaz.log" => true,
            ".pervaz-kur" => yarim || fs::read_dir(&sahne)?.next().is_none(),
            // Buraya bizim koyduğumuzu yedekteki işaret söyler.
            _ if yarim && dosya(&sahne.join("yedek").join(format!("{ad}.yok")))? => true,
            KALDIR => kaldirici(&hedef.join(ad))?,
            _ => AYAR.contains(&ad),
        };
        if !bizden { return Ok(false); }
    }
    Ok(true)
}
/// Kendi kaldırıcımız, adından değil içindeki kilit adından tanınır.
fn kaldirici(p: &Path) -> io::Result<bool> {
    let im = b".pervaz-kilit";
    Ok(dosya(p)? && p.metadata()?.len() < 8 << 20 && fs::read(p)?.windows(im.len()).any(|b| b == im))
}
fn toparla(hedef: &Path, sahne: &Path) -> io::Result<()> {
    if !klasor(sahne)? {
        return Ok(());
    }
    let isaret = sahne.join("PERVAZ01");
    if !dosya(&isaret)? {
        // Başkasının dosyalarına dokunma. İlk veya son adımda kesildiyse boştur.
        return fs::remove_dir(sahne);
    }
    let yedek = sahne.join("yedek");
    if klasor(&yedek)? {
        let geri = dosya(&yedek.join("geri"))?;
        for ad in [KALDIR].into_iter().chain(dosyalar()) {
            let eski = yedek.join(ad);
            let yol = hedef.join(ad);
            let yok = yedek.join(format!("{ad}.yok"));
            if dosya(&eski)? {
                if geri && !dosya(&sahne.join(ad))? {
                    dosya(&yol)?;
                    fs::rename(eski, yol)?;
                } else {
                    fs::remove_file(eski)?;
                }
            } else if dosya(&yok)? {
                if geri && !dosya(&sahne.join(ad))? && dosya(&yol)? {
                    fs::remove_file(yol)?;
                }
                fs::remove_file(yok)?;
            }
        }
        if geri {
            fs::remove_file(yedek.join("geri"))?;
        }
        fs::remove_dir(yedek)?;
    }
    for ad in [KALDIR].into_iter().chain(dosyalar()) {
        let p = sahne.join(ad);
        if dosya(&p)? {
            fs::remove_file(p)?;
        }
    }
    fs::remove_file(isaret)?;
    fs::remove_dir(sahne)
}

// NTFS sabit bağlantıları eski veriyi kopyalamadan tutar. Her dosyanın
// yerini tek rename ile değiştir, exe en son. Geri işareti duruyorsa
// hatada veya sonraki denemede yalnız değişmiş dosyaları geri koy.
fn degistir(
    hedef: &Path,
    sahne: &Path,
    sessiz: bool,
    kaydet: impl FnOnce() -> io::Result<()>,
) -> io::Result<()> {
    let yedek = sahne.join("yedek");
    fs::create_dir(&yedek)?;
    let liste = || (!sessiz).then_some(KALDIR).into_iter().chain(dosyalar());
    for ad in liste() {
        let yol = hedef.join(ad);
        if dosya(&yol)? {
            fs::hard_link(yol, yedek.join(ad))?;
        } else {
            File::create_new(yedek.join(format!("{ad}.yok")))?;
        }
    }
    File::create_new(yedek.join("geri"))?.sync_all()?;
    for ad in liste() {
        fs::rename(sahne.join(ad), hedef.join(ad))?;
    }
    if !sessiz {
        kaydet()?;
    }
    fs::remove_file(yedek.join("geri"))
}

#[cfg(test)]
mod tests;
