// Codex ve Claude'un kalan limiti. Codex her yanıttan sonra bunu kendi oturum kaydına yazar; yalnız o satır okunur.
// Claude'unki Claude Code'un kendi `/usage` komutundan gelir: soru sormaz, kotadan harcamaz, hesap anahtarına dokunulmaz.
use std::io::{Read, Seek, SeekFrom};
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};
use windows::Win32::Foundation::{FILETIME, SYSTEMTIME};
use windows::Win32::System::Time::*;

#[derive(Clone, PartialEq, Debug)]
pub struct Pencere { pub dakika: i64, pub kalan: i32, pub yenilenme: i64, pub ek: String }
#[derive(Clone, PartialEq, Debug)]
pub struct Limit { pub pencereler: Vec<Pencere>, pub okundu: SystemTime }
impl Limit {
    pub fn en_az(&self) -> i32 { self.pencereler.iter().map(|p| p.kalan).min().unwrap_or(100) }
}

fn alt(k: PathBuf, adet: usize) -> Vec<PathBuf> {
    let mut l: Vec<PathBuf> = std::fs::read_dir(k).into_iter().flatten().flatten().map(|d| d.path()).collect();
    l.sort();
    l.into_iter().rev().take(adet).collect()
}

fn sayi(s: &str, ad: &str) -> Option<f64> {
    let i = s.find(&format!("\"{ad}\":"))? + ad.len() + 3;
    s[i..].split([',', '}']).next()?.trim().parse().ok()
}

/// "2026-12-26T23:53:07.788Z" → 1970'ten beri saniye
pub fn an(s: &str) -> Option<i64> {
    let n = |a: usize, b: usize| s.get(a..b)?.parse::<i64>().ok();
    let (y, a, g) = (n(0, 4)?, n(5, 7)?, n(8, 10)?);
    // mart başlangıçlı yılda artık gün en sona düşer
    let (y, a) = if a > 2 { (y, a - 3) } else { (y - 1, a + 9) };
    Some((y * 365 + y.div_euclid(4) - y.div_euclid(100) + y.div_euclid(400) + (153 * a + 2) / 5 + g - 1 - 719_468) * 86400 + n(11, 13)? * 3600 + n(14, 16)? * 60 + n(17, 19)?)
}
/// Kayıttaki son dolu limit ve yazıldığı an
pub fn coz(metin: &str, simdi: i64) -> Option<(Option<i64>, Vec<Pencere>)> {
    metin.lines().rev().find_map(|l| {
        let ne_zaman = l.strip_prefix("{\"timestamp\":\"").and_then(an);
        let l = &l[l.find("\"rate_limits\":{\"limit_id\":\"codex\",")?..];
        let p: Vec<Pencere> = ["primary", "secondary"].iter().filter_map(|a| {
            let b = &l[l.find(&format!("\"{a}\":{{"))? + a.len() + 3..];
            let b = &b[..=b.find('}')?];
            let y = sayi(b, "resets_at")? as i64;
            // süresi dolmuş pencere yenilenmiş demektir
            let dolu = if y <= simdi { 0.0 } else { sayi(b, "used_percent")? };
            Some(Pencere { dakika: sayi(b, "window_minutes")? as i64, kalan: (100.0 - dolu).round().clamp(0.0, 100.0) as i32, yenilenme: y, ek: String::new() })
        }).collect();
        (!p.is_empty()).then_some((ne_zaman, p))
    })
}

/// Codex açılınca eski sohbetlerin sonuna da boş limit yazar, dosya saati bir şey söylemez.
/// O yüzden son günlerin bütün kayıtlarına bakılır, en geç yazılmış dolu limit alınır. Büyümeyen dosya yeniden okunmaz.
pub fn codex() -> Option<Limit> {
    type Bulunan = Option<(i64, String)>;
    static OKUNAN: std::sync::Mutex<Option<std::collections::HashMap<PathBuf, (u64, Bulunan)>>> = std::sync::Mutex::new(None);
    let kok = PathBuf::from(std::env::var_os("USERPROFILE")?).join(".codex\\sessions");
    // yıl/ay/gün klasörleri
    let gunler = alt(kok, 2).into_iter().flat_map(|y| alt(y, 2)).flat_map(|a| alt(a, 14)).take(14);
    let mut d: Vec<(SystemTime, PathBuf)> = gunler.flat_map(|g| std::fs::read_dir(g).into_iter().flatten().flatten())
        .filter(|f| f.path().extension().is_some_and(|u| u == "jsonl")).filter_map(|f| Some((f.metadata().ok()?.modified().ok()?, f.path()))).collect();
    d.sort_by(|a, b| b.0.cmp(&a.0));
    d.truncate(120);
    let simdi = SystemTime::now().duration_since(UNIX_EPOCH).ok()?.as_secs() as i64;
    let mut o = OKUNAN.lock().unwrap_or_else(|e| e.into_inner());
    let o = o.get_or_insert_default();
    o.retain(|y, _| d.iter().any(|x| x.1 == *y));
    for (t, y) in &d {
        let Ok(mut f) = std::fs::File::open(y) else { continue };
        let n = f.metadata().map_or(0, |m| m.len());
        if o.get(y).is_some_and(|x| x.0 == n) { continue; }
        let mut b = vec![];
        if f.seek(SeekFrom::Start(n.saturating_sub(700_000))).is_err() || f.read_to_end(&mut b).is_err() { continue; }
        let m = String::from_utf8_lossy(&b);
        let bulunan = m.lines().rev().find(|l| coz(l, 0).is_some()).map(|l| {
            let an = coz(l, 0).and_then(|x| x.0).unwrap_or_else(|| t.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64));
            (an, l[l.find("\"rate_limits\"").unwrap_or(0)..].chars().take(2000).collect())
        });
        // büyüyen kayıtta sona yalnız boş limit eklendiyse önceki geçerli kalır
        let bulunan = bulunan.or_else(|| o.get(y).and_then(|x| x.1.clone()));
        o.insert(y.clone(), (n, bulunan));
    }
    let (an, l) = o.values().filter_map(|x| x.1.as_ref()).max_by_key(|x| x.0)?;
    Some(Limit { pencereler: coz(l, simdi)?.1, okundu: UNIX_EPOCH + std::time::Duration::from_secs((*an).clamp(0, simdi) as u64) })
}

// ---------- Claude ----------
fn claude_yeri() -> Option<PathBuf> {
    let k = |ad: &str| std::env::var_os(ad).map(PathBuf::from);
    let sabit = [k("APPDATA")?.join("npm\\node_modules\\@anthropic-ai\\claude-code\\bin\\claude.exe"), k("USERPROFILE")?.join(".local\\bin\\claude.exe")];
    sabit.into_iter().find(|y| y.is_file()).or_else(|| {
        // masaüstü uygulamasının kendi getirdiği, en yeni sürüm
        alt(k("APPDATA")?.join("Claude\\claude-code"), 3).into_iter().flat_map(|s| alt(s, 3)).map(|s| s.join("claude.exe")).find(|y| y.is_file())
    })
}

/// Birden çok çubuk aynı cevabı paylaşır: bu kadar saniyeden yeniyse yeniden sorulmaz.
pub fn claude(sn: u64) -> Option<Limit> {
    static SON: std::sync::Mutex<Option<(std::time::Instant, Option<Limit>)>> = std::sync::Mutex::new(None);
    let mut s = SON.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((t, l)) = &*s && l.is_some() && t.elapsed().as_secs() < sn { return l.clone(); }
    let l = claude_sor();
    if let (Some(l), Some(y)) = (&l, kota_yolu()) { let _ = std::fs::write(y, kota_yaz(l)); }
    *s = Some((std::time::Instant::now(), l.clone()));
    l
}
fn kota_yolu() -> Option<PathBuf> { Some(std::env::current_exe().ok()?.with_file_name("kota.txt")) }
/// Claude'a sormak birkaç saniye sürer. Çubuk açılırken son bilinen kota gösterilir, yenisi gelince yerini alır.
pub fn claude_son() -> Option<Limit> {
    claude_yeri()?;
    kota_oku(&std::fs::read_to_string(kota_yolu()?).ok()?, SystemTime::now().duration_since(UNIX_EPOCH).ok()?.as_secs() as i64)
}
fn kota_yaz(l: &Limit) -> String {
    let okundu = l.okundu.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
    l.pencereler.iter().fold(okundu.to_string(), |m, p| format!("{m}\r\n{}|{}|{}|{}", p.dakika, p.kalan, p.yenilenme, p.ek))
}
fn kota_oku(m: &str, simdi: i64) -> Option<Limit> {
    let mut l = m.lines();
    let okundu: i64 = l.next()?.trim().parse().ok()?;
    // bir haftadan eskisi artık bir şey söylemez
    if !(0..=7 * 86400).contains(&(simdi - okundu)) { return None; }
    let p: Vec<Pencere> = l.filter_map(|s| {
        let mut b = s.splitn(4, '|');
        let (dakika, kalan, yenilenme) = (b.next()?.parse().ok()?, b.next()?.parse::<i32>().ok()?, b.next()?.parse::<i64>().ok()?);
        // bu arada yenilenmiş pencere doludur; ne zaman biteceği sorulunca öğrenilir
        let gecti = yenilenme != 0 && yenilenme <= simdi;
        Some(Pencere { dakika, kalan: if gecti { 100 } else { kalan.clamp(0, 100) }, yenilenme: if gecti { 0 } else { yenilenme }, ek: b.next()?.to_string() })
    }).collect();
    (!p.is_empty()).then(|| Limit { pencereler: p, okundu: UNIX_EPOCH + std::time::Duration::from_secs(okundu as u64) })
}
/// CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC verilmez: yeni sürümler onunla limiti de sormuyor.
fn claude_sor() -> Option<Limit> {
    use std::os::windows::process::CommandExt;
    use std::process::{Command, Stdio};
    const PENCERESIZ_VE_DUSUK_ONCELIK: u32 = 0x0800_0000 | 0x4000;
    let mut c = Command::new(claude_yeri()?)
        .args(["-p", "/usage", "--output-format", "text", "--no-session-persistence", "--strict-mcp-config", "--safe-mode"])
        .env("DISABLE_AUTOUPDATER", "1").env("DISABLE_TELEMETRY", "1").env("DISABLE_ERROR_REPORTING", "1").current_dir(std::env::current_exe().ok()?.parent()?)
        .stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).creation_flags(PENCERESIZ_VE_DUSUK_ONCELIK).spawn().ok()?;
    for i in 0.. {
        if c.try_wait().ok()?.is_some() { break; }
        if i == 300 { let _ = c.kill(); let _ = c.wait(); return None; }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    let mut m = String::new();
    c.stdout.take()?.read_to_string(&mut m).ok()?;
    let p = coz_claude(&m, SystemTime::now().duration_since(UNIX_EPOCH).ok()?.as_secs() as i64);
    (!p.is_empty()).then(|| Limit { pencereler: p, okundu: SystemTime::now() })
}

/// "Current week (all models): 3% used · day 5 of 7 · resets Dec 28, 6am (Europe/Istanbul)"
pub fn coz_claude(m: &str, simdi: i64) -> Vec<Pencere> {
    m.lines().filter_map(|l| {
        let (ad, k) = l.trim().strip_prefix("Current ")?.split_once(": ")?;
        let dakika = if ad.starts_with("week") { 10080 } else if ad.starts_with("session") { 300 } else { return None };
        let dolu: f64 = k.split_once("% used")?.0.trim().parse().ok()?;
        let ek = ad.split_once('(').map(|x| x.1.trim_end_matches(')')).filter(|x| *x != "all models").unwrap_or("").to_string();
        Some(Pencere { dakika, kalan: (100.0 - dolu).round().clamp(0.0, 100.0) as i32, yenilenme: k.split_once("resets ").and_then(|x| tarih(x.1, simdi)).unwrap_or(0), ek })
    }).collect()
}

/// "Dec 28, 6am (…)" ya da yalnız "6:30pm (…)": bu bilgisayarın saatine göre
fn tarih(s: &str, simdi: i64) -> Option<i64> {
    const AY: [&str; 12] = ["jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec"];
    let s = s.split('(').next()?.to_lowercase();
    let mut t = yerel(simdi);
    (t.wSecond, t.wMilliseconds) = (0, 0);
    let (bu_ay, mut gunlu, mut saatli, mut yilli) = (t.wMonth, false, false, false);
    for p in s.split([' ', ',']).filter(|p| !p.is_empty()) {
        if let Some(a) = AY.iter().position(|a| p.starts_with(a)) { t.wMonth = a as u16 + 1; }
        else if let Some(q) = p.strip_suffix("am").or(p.strip_suffix("pm")) {
            let (sa, dk) = q.split_once(':').unwrap_or((q, "0"));
            t.wHour = sa.parse::<u16>().ok()? % 12 + if p.ends_with("pm") { 12 } else { 0 };
            t.wMinute = dk.parse().ok()?;
            saatli = true;
        } else if let Ok(g) = p.parse() { if g > 31 { t.wYear = g; yilli = true; } else { t.wDay = g; gunlu = true; } }
    }
    if !saatli { return None; }
    if !yilli && t.wMonth < bu_ay { t.wYear += 1; }
    let u = unix(&t)?;
    Some(if !gunlu && u <= simdi { u + 86400 } else { u })
}

pub fn yerel(unix: i64) -> SYSTEMTIME {
    let t = (unix + 11_644_473_600) * 10_000_000;
    let f = FILETIME { dwLowDateTime: t as u32, dwHighDateTime: (t >> 32) as u32 };
    let (mut u, mut y) = (SYSTEMTIME::default(), SYSTEMTIME::default());
    unsafe { let _ = FileTimeToSystemTime(&f, &mut u); let _ = SystemTimeToTzSpecificLocalTime(None, &u, &mut y); }
    y
}
fn unix(y: &SYSTEMTIME) -> Option<i64> {
    let (mut u, mut f) = (SYSTEMTIME::default(), FILETIME::default());
    unsafe { TzSpecificLocalTimeToSystemTime(None, y, &mut u).ok()?; SystemTimeToFileTime(&u, &mut f).ok()?; }
    Some((((f.dwHighDateTime as i64) << 32) | f.dwLowDateTime as i64) / 10_000_000 - 11_644_473_600)
}

/// Elle: Codex kayıtlarını gerçekten okur
#[test]
#[ignore]
fn canli_codex() { for _ in 0..2 { let t = std::time::Instant::now(); let l = codex().expect("kayıt yok"); println!("{:?} {} sn once, {:?}", l.pencereler.iter().map(|p| (p.dakika, p.kalan)).collect::<Vec<_>>(), l.okundu.elapsed().unwrap().as_secs(), t.elapsed()); } }
/// Elle: Claude'a gerçekten sorar
#[test]
#[ignore]
fn canli_claude() { let l = claude_sor().expect("cevap yok"); println!("{:?}", l.pencereler.iter().map(|p| { let t = yerel(p.yenilenme); (p.dakika, p.kalan, p.ek.clone(), t.wYear, t.wMonth, t.wDay, t.wHour) }).collect::<Vec<_>>()); }
#[test]
fn claude_okuma() {
    let simdi = 1_798_190_000; // 25 Aralık 2026
    let l = coz_claude("You are currently using your subscription\n\nCurrent session: 12% used · resets 11:30pm (Europe/Istanbul)\nCurrent week (all models): 3% used · day 5 of 7 · resets Dec 28, 6am (Europe/Istanbul)\nCurrent week (Fable): 0% used · resets Jan 2, 6am (Europe/Istanbul)\nLast 24h · 9% used", simdi);
    assert_eq!(l.iter().map(|p| (p.dakika, p.kalan, p.ek.as_str())).collect::<Vec<_>>(), [(300, 88, ""), (10080, 97, ""), (10080, 100, "Fable")]);
    let g = |i: usize| { let t = yerel(l[i].yenilenme); (t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute) };
    assert!(l[0].yenilenme > simdi && l[0].yenilenme - simdi <= 86400 && (g(0).3, g(0).4) == (23, 30));
    assert_eq!((g(1), g(2)), ((2026, 12, 28, 6, 0), (2027, 1, 2, 6, 0)));
    // yıl sonunda yılı da yazar; gün sanılmasın
    for m in ["Jan 2, 2027, 6am", "Jan 2, 2027 at 6am", "Jan 2 2027 6:00am"] { let t = yerel(tarih(m, simdi).unwrap()); assert_eq!((t.wYear, t.wMonth, t.wDay, t.wHour), (2027, 1, 2, 6), "{m}"); }
    assert!(coz_claude("Not logged in", simdi).is_empty());
}

#[test]
fn kota_saklama() {
    let p = |dakika, kalan, yenilenme, ek: &str| Pencere { dakika, kalan, yenilenme, ek: ek.into() };
    let l = Limit { pencereler: vec![p(300, 88, 5_000, ""), p(10080, 97, 900_000, ""), p(10080, 40, 0, "Fable")], okundu: UNIX_EPOCH + std::time::Duration::from_secs(1_000) };
    let m = kota_yaz(&l);
    assert_eq!(kota_oku(&m, 1_060), Some(l.clone()));
    // oturum penceresi bu arada yenilendi
    assert_eq!(kota_oku(&m, 6_000).unwrap().pencereler, vec![p(300, 100, 0, ""), p(10080, 97, 900_000, ""), p(10080, 40, 0, "Fable")]);
    assert_eq!((kota_oku(&m, 700_000), kota_oku(&m, 10), kota_oku("", 5), kota_oku("bozuk\n1|2", 5)), (None, None, None, None));
}

#[test]
fn okuma() {
    let s = r#"{"a":1,"rate_limits":{"limit_id":"codex","primary":{"used_percent":56.0,"window_minutes":10080,"resets_at":200},"secondary":null}}
{"rate_limits":{"limit_id":"baska","primary":{"used_percent":9.0,"window_minutes":300,"resets_at":900}}}"#;
    assert_eq!(coz(s, 100).unwrap().1, vec![Pencere { dakika: 10080, kalan: 44, yenilenme: 200, ek: String::new() }]);
    assert_eq!(coz(s, 300).unwrap().1[0].kalan, 100);
    // Codex açılınca sona boş limit yazar, önceki geçerlidir
    let bos = format!("{{\"timestamp\":\"2026-12-26T23:53:07.788Z\",{}\n{{\"timestamp\":\"2026-12-27T00:51:00Z\",\"rate_limits\":null}}", &s.lines().next().unwrap()[1..]);
    assert_eq!(coz(&bos, 100).map(|x| (x.0, x.1[0].kalan)), Some((Some(1_798_329_187), 44)));
    assert_eq!((an("1970-01-01T00:00:00Z"), an("2024-02-29T12:00:00Z"), an("bozuk")), (Some(0), Some(1_709_208_000), None));
    assert_eq!(coz("bozuk rate_limits", 0), None);
}
