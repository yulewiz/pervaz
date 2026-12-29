use std::{io, path::Path};
fn main() -> io::Result<()> {
    let a = std::env::args_os().skip(1).collect::<Vec<_>>();
    let [kurucu, program, veri, lisans, hedef] = a.as_slice() else {
        return Err(io::Error::other("kurucu program veri lisans hedef"));
    };
    kurulum::yaz(
        Path::new(kurucu),
        Path::new(program),
        Path::new(veri),
        Path::new(lisans),
        Path::new(hedef),
    )
}
