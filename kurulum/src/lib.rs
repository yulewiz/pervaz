mod paket;
mod sik;
pub use paket::{dosya, kilit, kur, yaz};
pub const VERI: [&str; 9] = [
    "filiz.bin",
    "fitil.bin",
    "kartlar.bin",
    "manta.bin",
    "pati.bin",
    "pervane.bin",
    "pof.bin",
    "sahne.bin",
    "tuplu.bin",
];
pub const AYAR: [&str; 6] = [
    "ayar.txt",
    "sabitler.txt",
    "duzenler.txt",
    "kalan.txt",
    "kota.txt",
    "zil.txt",
];
pub const KALDIR: &str = "Kaldir.exe";
pub fn dosyalar() -> impl Iterator<Item = &'static str> {
    VERI.into_iter().chain(["LICENSE", "pervaz.exe"])
}
