use std::io;
use windows::Win32::Storage::Compression::*;

pub const BLOK: usize = 1024 * 1024;
pub fn sik(b: &[u8], v: &mut [u8]) -> io::Result<usize> {
    unsafe {
        let mut h = COMPRESSOR_HANDLE::default();
        CreateCompressor(COMPRESS_ALGORITHM_XPRESS_HUFF, None, &mut h)?;
        let mut n = 0;
        let r = Compress(
            h,
            Some(b.as_ptr() as _),
            b.len(),
            Some(v.as_mut_ptr() as _),
            v.len(),
            &mut n,
        );
        let _ = CloseCompressor(h);
        r?;
        Ok(n)
    }
}

#[test]
#[ignore]
fn olc() -> io::Result<()> {
    use std::io::Read;
    let mut b = vec![0; BLOK];
    let mut v = vec![0; 2 * BLOK];
    let (mut ham, mut sonuc, mut sec) = (0, 0, 0);
    for ad in crate::VERI {
        let mut f = std::fs::File::open(format!("../target/surum/veri/{ad}"))?;
        let (mut x, mut y) = (0, 0);
        loop {
            let n = f.read(&mut b)?;
            if n == 0 {
                break;
            }
            let z = sik(&b[..n], &mut v)?;
            x += n;
            y += z;
            sec += z.min(n);
        }
        println!("{ad}: {x} -> {y}");
        ham += x;
        sonuc += y;
    }
    println!("Toplam {ham} -> {sonuc}, parça seçerek {sec}");
    Ok(())
}
