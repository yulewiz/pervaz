// Claude'un çalışıp çalışmadığı. Claude Code her oturum için kullanıcı klasöründe küçük bir durum dosyası tutar;
// yalnız durumu ve oturumun adı okunur. Yanındaki .key dosyalarına ve sohbetlerin içine hiç bakılmaz.
use std::collections::HashMap;
use std::sync::atomic::{AtomicU32, Ordering::SeqCst};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use windows::Win32::Foundation::{CloseHandle, WAIT_OBJECT_0, WAIT_TIMEOUT};
use windows::Win32::Storage::FileSystem::*;
use windows::Win32::System::Threading::{OpenProcess, PROCESS_SYNCHRONIZE, WaitForSingleObject};
use windows::core::HSTRING;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Hal { Calisiyor, Bekliyor, Bos }
#[derive(Clone, PartialEq, Debug)]
pub struct Oturum { pub no: u32, pub ad: String, pub hal: Hal, /** izin mi bekliyor, cevap mı */ pub izin: bool, pub an: i64, /** boşa nasıl düştü; Claude bunu yazmaz */ pub son: Option<Son> }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Son { Bitti, /** yarıda kaldı */ Hata, /** kullanıcı durdurdu */ Durdu }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Ne { Bitti, Cevap, Izin, /** neden çağırdığı bilinmiyor */ Cagiriyor }
#[derive(Clone, PartialEq, Debug)]
pub struct Haber { pub no: u32, pub ne: Ne, pub ad: String }
#[derive(Clone, PartialEq, Debug)]
pub enum Olan { Haber(Haber), /** yeniden çalışmaya başladı ya da kapandı: haberi eskidi */ Gecti(u32) }

/// Haberi veren. Codex'in işlerinin numarası bu sayıdan başlar, Claude oturumlarınınki hep küçüktür.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kim { Claude, Codex }
pub const CODEX: u32 = 1 << 31;
pub fn kim(no: u32) -> Kim { if no >= CODEX { Kim::Codex } else { Kim::Claude } }

/// Bundan kısa süren işin bittiği söylenmez
const EN_AZ: i64 = 3_000;
/// Biten işin ardından hemen yenisi başlayabilir, izin kendiliğinden verilebilir: biraz beklenir
const BITTI_BEKLE: i64 = 2_500;
const IZIN_BEKLE: i64 = 1_500;

fn deger<'a>(s: &'a str, ad: &str) -> Option<&'a str> { let a = format!("\"{ad}\":"); Some(s[s.find(&a)? + a.len()..].trim_start()) }
fn sayi(s: &str, ad: &str) -> Option<i64> { let d = deger(s, ad)?; d[..d.find(|c: char| !c.is_ascii_digit()).unwrap_or(d.len())].parse().ok() }
/// Tırnaklı değer; kaçışlı harfler çözülür
fn yazi(s: &str, ad: &str) -> Option<String> { coz_yazi(deger(s, ad)?) }
pub fn coz_yazi(s: &str) -> Option<String> {
    let mut h = s.strip_prefix('"')?.chars();
    let (mut y, mut ilk) = (String::new(), None);
    loop {
        match h.next()? {
            '"' => return Some(y),
            '\\' => match h.next()? {
                'u' => {
                    let k = u16::from_str_radix(&h.by_ref().take(4).collect::<String>(), 16).ok()?;
                    let l: Vec<u16> = ilk.take().into_iter().chain([k]).collect();
                    if l.len() == 1 && (0xd800..0xdc00).contains(&k) { ilk = Some(k); } else { y.push_str(&String::from_utf16_lossy(&l)); }
                }
                'n' | 't' | 'r' => y.push(' '),
                'b' | 'f' => {}
                c => y.push(c),
            },
            c => y.push(c),
        }
    }
}
/// Yalnız Claude uygulamasının oturumları: terminalde çalışanın haberi yanlış pencereyi gösterirdi.
fn coz(s: &str) -> Option<Oturum> {
    if !yazi(s, "entrypoint")?.starts_with("claude-desktop") { return None; }
    let hal = match yazi(s, "status")?.as_str() { "busy" => Hal::Calisiyor, "waiting" => Hal::Bekliyor, "idle" => Hal::Bos, _ => return None };
    let ad = yazi(s, "name").unwrap_or_default().split_whitespace().collect::<Vec<_>>().join(" ");
    Some(Oturum { no: sayi(s, "pid")? as u32, ad, hal, izin: yazi(s, "waitingFor").is_some_and(|b| matches!(b.as_str(), "permission prompt" | "sandbox request")), an: sayi(s, "statusUpdatedAt")?, son: None })
}
/// Çöken bir oturumun dosyası geride kalabilir
fn yasiyor(no: u32) -> bool {
    unsafe {
        let Ok(h) = OpenProcess(PROCESS_SYNCHRONIZE, false, no) else { return false };
        let r = WaitForSingleObject(h, 0);
        let _ = CloseHandle(h);
        r == WAIT_TIMEOUT
    }
}
/// Okunan oturumlar. İkincisi: bir dosya o an yazılıyordu, az sonra yeniden bakılmalı.
fn oku(k: &std::path::Path) -> (Vec<Oturum>, bool) {
    let (mut l, mut yarim) = (vec![], false);
    for d in std::fs::read_dir(k).into_iter().flatten().flatten() {
        let y = d.path();
        if y.extension().is_none_or(|u| u != "json") || !y.file_stem().is_some_and(|a| a.to_string_lossy().bytes().all(|b| b.is_ascii_digit())) { continue; }
        // okunamayan tek dosya öbür oturumları susturmaz
        let Ok(m) = std::fs::read_to_string(&y) else { yarim |= y.exists(); continue };
        if !m.trim_end().ends_with('}') { yarim = true; continue; }
        l.extend(coz(&m).filter(|o| yasiyor(o.no)));
    }
    (l, yarim)
}

struct Durum { hal: Hal, /** işe başladığı an */ bas: Option<i64>, an: i64, soylendi: bool }
#[derive(Default)]
pub struct Takip { l: HashMap<u32, Durum> }
impl Takip {
    /// Oturumun yeni hâlini işler, söylenecek yeni bir şey varsa bir sonraki `bak` söyler
    pub fn gec(&mut self, o: &Oturum, olan: &mut Vec<Olan>) {
        // ilk görüldüğünde boşta olan oturumun söyleyeceği bir şey yoktur
        let d = self.l.entry(o.no).or_insert(Durum { hal: o.hal, bas: (o.hal == Hal::Calisiyor).then_some(o.an), an: o.an, soylendi: o.hal != Hal::Bekliyor });
        // cevap verilip hemen yeni bir şey sorulduysa bu yeni bir haberdir
        if d.hal == Hal::Bekliyor && o.hal == Hal::Bekliyor && d.an != o.an { (d.an, d.soylendi) = (o.an, false); }
        if d.hal == o.hal { return; }
        if o.hal == Hal::Calisiyor {
            // cevap verilince ya da hemen ardından süren iş aynı iştir
            if d.hal == Hal::Bos && (d.soylendi || o.an - d.an > BITTI_BEKLE) || d.bas.is_none() { d.bas = Some(o.an); }
            if d.soylendi { olan.push(Olan::Gecti(o.no)); }
        }
        // beklerken boşa düştüyse kullanıcı kendisi durdurmuştur
        let durdu = o.hal == Hal::Bos && o.son.map_or(d.hal == Hal::Bekliyor, |s| s == Son::Durdu);
        if durdu && d.soylendi { olan.push(Olan::Gecti(o.no)); }
        let kisa = o.hal == Hal::Bos && d.bas.is_none_or(|b| o.an - b < EN_AZ);
        (d.hal, d.an, d.soylendi) = (o.hal, o.an, durdu || kisa);
    }
    /// Yeni duruma göre söylenecekler. İkincisi: söylenmek için süresi dolmayı bekleyen var mı?
    /// `yasar`: dosyası o an okunamayan oturum gerçekten kapandı mı?
    pub fn bak(&mut self, l: Vec<Oturum>, simdi: i64, yasar: &dyn Fn(u32) -> bool) -> (Vec<Olan>, bool) {
        let (mut olan, mut bekleyen) = (vec![], false);
        self.l.retain(|no, d| {
            let var = l.iter().any(|o| o.no == *no) || yasar(*no);
            // biten işin haberi oturum kapansa da durur
            if !var && d.soylendi && d.hal == Hal::Bekliyor { olan.push(Olan::Gecti(*no)); }
            var
        });
        for o in l {
            self.gec(&o, &mut olan);
            let Some(d) = self.l.get_mut(&o.no) else { continue };
            if d.soylendi || d.hal == Hal::Calisiyor { continue; }
            let (ne, sure) = if d.hal == Hal::Bekliyor { (if o.izin { Ne::Izin } else { Ne::Cevap }, IZIN_BEKLE) } else { (if o.son == Some(Son::Hata) { Ne::Cagiriyor } else { Ne::Bitti }, BITTI_BEKLE) };
            if simdi - d.an < sure { bekleyen = true; continue; }
            d.soylendi = true;
            olan.push(Olan::Haber(Haber { no: o.no, ne, ad: o.ad }));
        }
        (olan, bekleyen)
    }
}

static KACINCI: AtomicU32 = AtomicU32::new(0);
/// İzlemeyi bitirir; izleyen yol bir sonraki uyanışında kapanır.
pub fn dur() { KACINCI.fetch_add(1, SeqCst); }
/// Durum dosyaları değiştikçe haber verir. Değişiklik yokken yol uyur, işlemci harcamaz.
pub fn izle(mut ver: impl FnMut(Vec<Olan>) + Send + 'static) {
    let Some(k) = std::env::var_os("USERPROFILE").map(|k| std::path::PathBuf::from(k).join(".claude\\sessions")) else { return };
    let ben = KACINCI.fetch_add(1, SeqCst) + 1;
    std::thread::spawn(move || {
        let (mut t, mut yarimlar) = (Takip::default(), 0);
        while KACINCI.load(SeqCst) == ben {
            // Claude Code hiç kurulmamışsa klasör de yoktur; sonradan kurulabilir
            let Ok(h) = (unsafe { FindFirstChangeNotificationW(&HSTRING::from(k.as_os_str()), false, FILE_NOTIFY_CHANGE_LAST_WRITE | FILE_NOTIFY_CHANGE_FILE_NAME | FILE_NOTIFY_CHANGE_SIZE) }) else { std::thread::sleep(Duration::from_secs(60)); continue };
            let mut ara = 0;
            loop {
                let r = unsafe { WaitForSingleObject(h, ara) };
                if KACINCI.load(SeqCst) != ben || (r != WAIT_OBJECT_0 && r != WAIT_TIMEOUT) { break; }
                if r == WAIT_OBJECT_0 {
                    // art arda yazılanlar birlikte okunur
                    std::thread::sleep(Duration::from_millis(60));
                    if unsafe { FindNextChangeNotification(h) }.is_err() { break; }
                }
                let simdi = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64);
                let (l, yarim) = oku(&k);
                yarimlar = if yarim { yarimlar + 1 } else { 0 };
                let (o, bekleyen) = t.bak(l, simdi, &yasiyor);
                if !o.is_empty() { ver(o); }
                ara = if yarim && yarimlar < 12 { 300 } else if bekleyen { 500 } else { 30_000 };
            }
            unsafe { let _ = FindCloseChangeNotification(h); }
            if KACINCI.load(SeqCst) == ben { std::thread::sleep(Duration::from_secs(5)); }
        }
    });
}

#[test]
fn durum_dosyasi() {
    let s = r#"{"pid":42,"sessionId":"x","cwd":"C:\\a","name":"Pano \"status\":\"idle\" \u00e7ubu\u011fu \ud83d\ude00\nson","status":"waiting","waitingFor":"permission prompt","statusUpdatedAt":1798329255735,"entrypoint":"claude-desktop"}"#;
    assert_eq!(coz(s), Some(Oturum { no: 42, ad: "Pano \"status\":\"idle\" çubuğu 😀 son".into(), hal: Hal::Bekliyor, izin: true, an: 1_798_329_255_735, son: None }));
    assert_eq!((coz("{}"), coz(r#"{"pid":1,"entrypoint":"claude-desktop","status":"baska","statusUpdatedAt":5}"#), coz(r#"{"pid":1,"entrypoint":"claude-desktop","status":"idle"#)), (None, None, None));
    // adı daha konmamış olabilir; terminaldeki oturum alınmaz
    assert_eq!(coz(r#"{"pid": 7, "status": "waiting", "waitingFor": "input needed", "statusUpdatedAt": 9, "entrypoint": "claude-desktop"}"#), Some(Oturum { no: 7, ad: String::new(), hal: Hal::Bekliyor, izin: false, an: 9, son: None }));
    assert_eq!(coz(r#"{"pid": 7, "status": "idle", "statusUpdatedAt": 9, "entrypoint": "cli"}"#), None);
    assert!(yasiyor(std::process::id()) && !yasiyor(3));
}
#[test]
fn ne_zaman_haber_verir() {
    use Hal::*;
    let o = |hal, an| vec![Oturum { no: 1, ad: "iş".into(), hal, izin: false, an, son: None }];
    let h = |ne| vec![Olan::Haber(Haber { no: 1, ne, ad: "iş".into() })];
    let gecti = vec![Olan::Gecti(1)];
    let mut t = Takip::default();
    // açılışta boşta olan susar, kısa iş söylenmez
    assert_eq!(t.bak(o(Bos, 0), 90_000, &|_| false), (vec![], false));
    assert_eq!(t.bak(o(Calisiyor, 100_000), 100_000, &|_| false), (gecti.clone(), false));
    assert_eq!(t.bak(o(Bos, 102_000), 109_000, &|_| false), (vec![], false));
    // uzun iş, biraz bekleyince bir kez söylenir; yeniden çalışınca eskir
    t.bak(o(Calisiyor, 200_000), 200_000, &|_| false);
    assert_eq!(t.bak(o(Bos, 260_000), 260_100, &|_| false), (vec![], true));
    assert_eq!(t.bak(o(Bos, 260_000), 263_000, &|_| false), (h(Ne::Bitti), false));
    assert_eq!(t.bak(o(Bos, 260_000), 300_000, &|_| false), (vec![], false));
    assert_eq!(t.bak(o(Calisiyor, 310_000), 310_000, &|_| false), (gecti.clone(), false));
    // izin sorusu: hemen kapanırsa susar, sürerse söylenir, cevaplanınca eskir; iş baştan sayılmaz
    assert_eq!(t.bak(o(Bekliyor, 315_000), 315_200, &|_| false), (vec![], true));
    assert_eq!(t.bak(o(Calisiyor, 315_900), 316_000, &|_| false), (vec![], false));
    t.bak(o(Bekliyor, 318_000), 318_000, &|_| false);
    assert_eq!(t.bak(o(Bekliyor, 318_000), 320_000, &|_| false), (h(Ne::Cevap), false));
    assert_eq!(t.bak(o(Calisiyor, 330_000), 330_000, &|_| false), (gecti.clone(), false));
    t.bak(o(Bos, 331_000), 331_000, &|_| false);
    // biten işin ardından hemen süren iş: ara söylenmez, süre baştan sayılmaz
    assert_eq!(t.bak(o(Calisiyor, 332_000), 332_000, &|_| false), (vec![], false));
    t.bak(o(Bos, 334_000), 334_000, &|_| false);
    assert_eq!(t.bak(o(Bos, 334_000), 337_000, &|_| false), (h(Ne::Bitti), false));
    // beklerken kullanıcı durdurursa ya da oturumu kapatırsa haber kalkar, "bitti" denmez
    t.bak(o(Calisiyor, 400_000), 400_000, &|_| false); t.bak(o(Bekliyor, 420_000), 420_000, &|_| false); t.bak(o(Bekliyor, 420_000), 422_000, &|_| false);
    assert_eq!(t.bak(o(Bos, 430_000), 440_000, &|_| false), (gecti.clone(), false));
    t.bak(o(Bekliyor, 450_000), 452_000, &|_| false);
    assert_eq!(t.bak(vec![], 453_000, &|_| false), (gecti, false));
    // cevabın ardından hemen gelen yeni soru yeniden söylenir; dosyası bir an okunamayan oturum kapanmış sayılmaz
    t.bak(o(Bekliyor, 500_000), 502_000, &|_| false);
    assert_eq!(t.bak(o(Bekliyor, 500_000), 503_000, &|_| false), (vec![], false));
    assert_eq!(t.bak(o(Bekliyor, 510_000), 512_000, &|_| false), (h(Ne::Cevap), false));
    t.bak(o(Calisiyor, 520_000), 520_000, &|_| false);
    assert_eq!(t.bak(vec![], 521_000, &|_| true), (vec![], false));
    assert_eq!(t.bak(o(Bos, 530_000), 533_000, &|_| false), (h(Ne::Bitti), false));
    // çubuk açıldığında zaten bekleyen oturum da söylenir
    assert_eq!(Takip::default().bak(o(Bekliyor, 0), 5_000, &|_| false), (h(Ne::Cevap), false));
}
/// Elle: gerçek klasörü okur, adları yazmaz
#[test]
#[ignore]
fn canli_ajan() {
    let t = std::time::Instant::now();
    let l = oku(&std::path::PathBuf::from(std::env::var_os("USERPROFILE").unwrap()).join(".claude\\sessions"));
    println!("{:?} {:?}", l.0.iter().map(|o| (o.hal, o.izin, o.ad.chars().count())).collect::<Vec<_>>(), t.elapsed());
}
