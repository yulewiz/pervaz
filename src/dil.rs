// Arayüzün dili. Metinler kodda Türkçe durur, `diller/<kod>.txt` karşılıklarını verir: her satır "Türkçesi = karşılığı".
// Ay ve gün adları, tarih düzeni, yüzde ve saat yazımı çevrilmez, Windows'un o dil için bildiğinden alınır.
use std::collections::HashMap;
use std::fmt::Display;
use std::sync::{LazyLock, OnceLock};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use windows::Win32::Foundation::SYSTEMTIME;
use windows::Win32::Globalization::*;
use windows::core::HSTRING;

/// `yer`: aynı dilin bölgesi, kendi dilinde. `ana`: bu dilde yazmayan metinlerin alındığı dil.
/// `cogul`: sayıya göre hangi hâl, `|` ile ayrılanların sırası. `sag`: sağdan sola yazılır.
pub struct Dil { pub kod: &'static str, pub ad: &'static str, pub yer: &'static str, pub etiket: &'static str, pub ana: &'static str, pub metin: &'static str, pub cogul: fn(u64) -> usize, sag: bool }
fn iki(n: u64) -> usize { (n != 1) as usize }
/// 0 da tekil sayılır
fn sifir_tekil(n: u64) -> usize { (n > 1) as usize }
fn slav(n: u64) -> usize { if n % 10 == 1 && n % 100 != 11 { 0 } else if (2..=4).contains(&(n % 10)) && !(12..=14).contains(&(n % 100)) { 1 } else { 2 } }
fn leh(n: u64) -> usize { if n == 1 { 0 } else { [2, 1, 2][slav(n)] } }
fn cek(n: u64) -> usize { match n { 1 => 0, 2..=4 => 1, _ => 2 } }
fn sloven(n: u64) -> usize { match n % 100 { 1 => 0, 2 => 1, 3 | 4 => 2, _ => 3 } }
fn litvan(n: u64) -> usize { if (11..=19).contains(&(n % 100)) || n % 10 == 0 { 2 } else { (n % 10 != 1) as usize } }
fn leton(n: u64) -> usize { if (11..=19).contains(&(n % 100)) || n % 10 == 0 { 2 } else { (n % 10 != 1) as usize } }
fn rumen(n: u64) -> usize { if n == 1 { 0 } else if n == 0 || (1..=19).contains(&(n % 100)) { 1 } else { 2 } }
fn arap(n: u64) -> usize { match (n, n % 100) { (0, _) => 0, (1, _) => 1, (2, _) => 2, (_, 3..=10) => 3, (_, 11..) => 4, _ => 5 } }
fn ibrani(n: u64) -> usize { match n { 1 => 0, 2 => 1, _ => 2 } }
/// Son basamağı 1 olan tekil: İzlandaca, Makedonca
fn sonu_bir(n: u64) -> usize { !(n % 10 == 1 && n % 100 != 11) as usize }

macro_rules! dil {
    ($kod:literal, $ad:literal, $yer:literal, $etiket:literal, $ana:literal, $cogul:expr, $sag:literal) => { Dil { kod: $kod, ad: $ad, yer: $yer, etiket: $etiket, ana: $ana, metin: include_str!(concat!("../diller/", $kod, ".txt")), cogul: $cogul, sag: $sag } };
    ($kod:literal, $ad:literal, $etiket:literal, $cogul:expr) => { dil!($kod, $ad, "", $etiket, "", $cogul, false) };
}
/// Türkçe ilk, İngilizce ikinci durur. Ayarlardaki sıra `sirali`dan gelir.
pub static DILLER: [Dil; 58] = [
    dil!("tr", "Türkçe", "tr-TR", iki),
    dil!("en", "English", "United States", "en-US", "", iki, false),
    dil!("en-GB", "English", "United Kingdom", "en-GB", "en", iki, false),
    dil!("ar", "العربية", "", "ar-AE", "", arap, true),
    dil!("az", "Azərbaycanca", "az-Latn-AZ", iki),
    dil!("bg", "Български", "bg-BG", iki),
    dil!("bn", "বাংলা", "bn-BD", sifir_tekil),
    dil!("bs", "Bosanski", "bs-Latn-BA", slav),
    dil!("ca", "Català", "ca-ES", iki),
    dil!("cs", "Čeština", "cs-CZ", cek),
    dil!("da", "Dansk", "da-DK", iki),
    dil!("de", "Deutsch", "de-DE", iki),
    dil!("el", "Ελληνικά", "el-GR", iki),
    dil!("es", "Español", "España", "es-ES", "", iki, false),
    dil!("es-419", "Español", "Latinoamérica", "es-MX", "es", iki, false),
    dil!("et", "Eesti", "et-EE", iki),
    dil!("eu", "Euskara", "eu-ES", iki),
    dil!("fa", "فارسی", "", "fa-IR", "", sifir_tekil, true),
    dil!("fi", "Suomi", "fi-FI", iki),
    dil!("fil", "Filipino", "fil-PH", iki),
    dil!("fr", "Français", "France", "fr-FR", "", sifir_tekil, false),
    dil!("fr-CA", "Français", "Canada", "fr-CA", "fr", sifir_tekil, false),
    dil!("he", "עברית", "", "he-IL", "", ibrani, true),
    dil!("hi", "हिन्दी", "hi-IN", sifir_tekil),
    dil!("hr", "Hrvatski", "hr-HR", slav),
    dil!("hu", "Magyar", "hu-HU", iki),
    dil!("hy", "Հայերեն", "hy-AM", sifir_tekil),
    dil!("id", "Indonesia", "id-ID", iki),
    dil!("is", "Íslenska", "is-IS", sonu_bir),
    dil!("it", "Italiano", "it-IT", iki),
    dil!("ja", "日本語", "ja-JP", iki),
    dil!("ka", "ქართული", "ka-GE", iki),
    dil!("kk", "Қазақша", "kk-KZ", iki),
    dil!("ko", "한국어", "ko-KR", iki),
    dil!("lt", "Lietuvių", "lt-LT", litvan),
    dil!("lv", "Latviešu", "lv-LV", leton),
    dil!("mk", "Македонски", "mk-MK", sonu_bir),
    dil!("ms", "Melayu", "ms-MY", iki),
    dil!("nb", "Norsk", "nb-NO", iki),
    dil!("nl", "Nederlands", "nl-NL", iki),
    dil!("pl", "Polski", "pl-PL", leh),
    dil!("pt-BR", "Português", "Brasil", "pt-BR", "", sifir_tekil, false),
    dil!("pt-PT", "Português", "Portugal", "pt-PT", "", iki, false),
    dil!("ro", "Română", "ro-RO", rumen),
    dil!("ru", "Русский", "ru-RU", slav),
    dil!("sk", "Slovenčina", "sk-SK", cek),
    dil!("sl", "Slovenščina", "sl-SI", sloven),
    dil!("sq", "Shqip", "sq-AL", iki),
    dil!("sr", "Srpski", "latinica", "sr-Latn-RS", "", slav, false),
    dil!("sr-Cyrl", "Српски", "ћирилица", "sr-Cyrl-RS", "", slav, false),
    dil!("sv", "Svenska", "sv-SE", iki),
    dil!("th", "ไทย", "th-TH", iki),
    dil!("uk", "Українська", "uk-UA", slav),
    dil!("ur", "اردو", "", "ur-PK", "", iki, true),
    dil!("uz", "O‘zbekcha", "uz-Latn-UZ", iki),
    dil!("vi", "Tiếng Việt", "vi-VN", iki),
    dil!("zh-CN", "简体中文", "zh-CN", iki),
    dil!("zh-TW", "繁體中文", "zh-TW", iki),
];
/// Karşılığı olmayan dillerde kullanılan
const INGILIZCE: usize = 1;

/// Listede gösterilecek sıra: Latin harfliler alfabeyle, ötekiler yazılarına göre. Aynı dilin bölgeleri yan yana durur.
pub fn sirali() -> &'static [usize] {
    static S: LazyLock<Vec<usize>> = LazyLock::new(|| {
        let mut v: Vec<usize> = (0..DILLER.len()).collect();
        v.sort_by_key(|i| DILLER[*i].ad.replace('Č', "C").replace('Í', "I"));
        v
    });
    &S
}

static SIMDI: AtomicUsize = AtomicUsize::new(0);
pub type Sozluk = HashMap<&'static str, &'static str>;
/// Yalnız kullanılan dil okunur
static SOZLUK: LazyLock<Vec<OnceLock<Sozluk>>> = LazyLock::new(|| DILLER.iter().map(|_| OnceLock::new()).collect());
pub fn sozluk(d: usize) -> &'static Sozluk { SOZLUK[d].get_or_init(|| satirlar(DILLER[d].metin).collect()) }
pub fn satirlar(t: &'static str) -> impl Iterator<Item = (&'static str, &'static str)> {
    t.lines().filter(|l| !l.starts_with('#')).filter_map(|l| l.split_once(" = ")).map(|(a, b)| (a.trim(), b.trim()))
}
fn sira(kod: &str) -> usize { DILLER.iter().position(|d| d.kod == kod).unwrap_or(INGILIZCE) }

/// 0 Windows'un dili, sonrakiler DILLER sırası
pub fn sec(v: i32) { SIMDI.store(if v <= 0 { windows_dili() } else { (v as usize - 1).min(DILLER.len() - 1) }, Relaxed); }
#[cfg(test)]
thread_local! { pub static DENEME_DILI: std::cell::Cell<Option<usize>> = const { std::cell::Cell::new(None) }; }

fn simdi() -> usize {
    #[cfg(test)]
    if let Some(n) = DENEME_DILI.get() { return n }
    SIMDI.load(Relaxed)
}

pub fn etiket() -> &'static str { DILLER[simdi()].etiket }
/// Sağdan sola yazılan bir dil mi seçili
pub fn sagdan() -> bool { DILLER[simdi()].sag }
pub fn windowsun() -> &'static Dil { &DILLER[windows_dili()] }
fn windows_dili() -> usize {
    let mut b = [0u16; 512];
    let (mut n, mut u) = (0, b.len() as u32);
    let l = if unsafe { GetUserPreferredUILanguages(MUI_LANGUAGE_NAME, &mut n, Some(windows::core::PWSTR(b.as_mut_ptr())), &mut u) }.is_ok() { String::from_utf16_lossy(&b[..(u as usize).min(b.len())]) } else { String::new() };
    uyan(l.split('\0').next().unwrap_or(""))
}
/// "es-AR" gibi bir etikete en yakın dil: önce bölgesi, sonra dilin kendisi
fn uyan(e: &str) -> usize {
    let e = e.to_ascii_lowercase();
    let (k, yer) = e.split_once('-').unwrap_or((&e, ""));
    sira(match k {
        "en" if !matches!(yer, "" | "us") => "en-GB",
        "es" if !matches!(yer, "" | "es") => "es-419",
        "fr" if yer == "ca" => "fr-CA",
        "pt" => if matches!(yer, "" | "br") { "pt-BR" } else { "pt-PT" },
        "zh" => if ["hant", "tw", "hk", "mo"].iter().any(|x| yer.contains(x)) { "zh-TW" } else { "zh-CN" },
        "sr" if yer.starts_with("cyrl") => "sr-Cyrl",
        "no" | "nn" => "nb",
        "iw" => "he",
        "in" => "id",
        "tl" => "fil",
        k => k,
    })
}

/// Metnin seçili dildeki hâli
pub fn c(t: &'static str) -> &'static str { cevir(simdi(), t) }
pub fn cevir(d: usize, t: &'static str) -> &'static str {
    match sozluk(d).get(t) { Some(x) => x, None if DILLER[d].ana.is_empty() => t, None => cevir(sira(DILLER[d].ana), t) }
}
/// Metnin bütün dillerdeki hâlleri
pub fn hepsi(t: &'static str) -> impl Iterator<Item = &'static str> { (0..DILLER.len()).map(move |d| cevir(d, t)) }

/// İçine değer yazılan metin: {0}, {1}… sırasıyla değerlerdir. "|" ile ayrılmış hâllerden ilk değere uyan seçilir.
pub fn d(t: &'static str, deger: &[&dyn Display]) -> String { doldur(simdi(), t, deger) }
fn doldur(dil: usize, t: &'static str, deger: &[&dyn Display]) -> String {
    let m = cevir(dil, t);
    let deger: Vec<String> = deger.iter().map(|x| x.to_string()).collect();
    let n = deger.first().and_then(|x| x.parse().ok()).unwrap_or(0);
    let m = if m.contains('|') { let l: Vec<&str> = m.split('|').collect(); l[(DILLER[dil].cogul)(n).min(l.len() - 1)] } else { m };
    deger.iter().enumerate().fold(m.to_string(), |s, (i, x)| s.replace(&format!("{{{i}}}"), x))
}

// ---------- Windows'un o dil için bildikleri ----------
fn bilgi(etiket: &str, ne: u32) -> String {
    let mut b = [0u16; 128];
    let n = unsafe { GetLocaleInfoEx(&HSTRING::from(etiket), ne, Some(&mut b)) };
    String::from_utf16_lossy(&b[..(n.max(1) - 1) as usize])
}
pub fn yuzde(v: impl Display) -> String { yuzde_(etiket(), &v.to_string()) }
fn yuzde_(e: &str, v: &str) -> String {
    // işaret sayıdan hiç ayrılmaz, satır sonunda da
    match bilgi(e, LOCALE_IPOSITIVEPERCENT).as_str() { "0" => format!("{v}\u{202f}%"), "2" => format!("%{v}"), "3" => format!("%\u{202f}{v}"), _ => format!("{v}%") }
}
/// İki kısa bilgi, dilin kendi virgülüyle
pub fn yan_yana(a: &str, b: &str) -> String {
    let v = match etiket().split('-').next() { Some("ar" | "fa" | "ur") => "، ", Some("ja") => "、", Some("zh") => "，", _ => ", " };
    format!("{a}{v}{b}")
}
/// Ondalıklı sayı, dilin ayracıyla
pub fn sayi(v: f64, n: usize) -> String { format!("{v:.n$}").replace('.', &bilgi(etiket(), LOCALE_SDECIMAL).replace('/', ".")) }

// ---------- tarih ve saat ----------
fn tarih(e: &str, kalip: &str, gun: u16, ay: u16, yil: i32) -> String {
    let t = SYSTEMTIME { wDay: gun, wMonth: ay.clamp(1, 12), wYear: yil as u16, ..Default::default() };
    let mut b = [0u16; 128];
    // panelin takvimi miladi olduğu için İran'da da miladi ad yazılır
    let ne = if e == "fa-IR" { DATE_USE_ALT_CALENDAR } else { ENUM_DATE_FORMATS_FLAGS(0) };
    let n = unsafe { GetDateFormatEx(&HSTRING::from(e), ne, Some(&t), &HSTRING::from(kalip), Some(&mut b), None) };
    String::from_utf16_lossy(&b[..(n.max(1) - 1) as usize])
}
#[derive(Clone, Copy, PartialEq)]
enum Yazim { Kisa, Uzun, GunAy, AyYil }
/// Tarihin o dildeki kalıbı. Windows'un verdiği yerlisine yabancı duran birkaç dilde kalıp burada yazılıdır.
fn kalip(e: &str, y: Yazim) -> String {
    use Yazim::*;
    match (e, y) {
        ("vi-VN", Kisa) => return "ddd, d 'thg' M".into(),
        ("vi-VN", Uzun) => return "dddd, d 'tháng' M".into(),
        ("vi-VN", GunAy) => return "d 'tháng' M".into(),
        ("vi-VN", AyYil) => return "'Tháng' M, yyyy".into(),
        ("he-IL", Kisa) => return "ddd, d 'ב'MMM".into(),
        ("he-IL", Uzun) => return "dddd, d 'ב'MMMM".into(),
        ("he-IL", GunAy) => return "d 'ב'MMMM".into(),
        ("sv-SE", Kisa) => return "ddd d MMM".into(),
        ("sv-SE", Uzun) => return "dddd d MMMM".into(),
        ("sv-SE", GunAy) => return "d MMMM".into(),
        ("eu-ES", Kisa) => return "MMM d, ddd".into(),
        ("th-TH", Kisa) => return "ddd d MMM".into(),
        _ => {}
    }
    let t = match y {
        Kisa | Uzun => yilsiz(&bilgi(e, LOCALE_SLONGDATE), y == Kisa, !matches!(e, "en-GB" | "da-DK" | "fr-CA")),
        GunAy => bilgi(e, LOCALE_SMONTHDAY),
        AyYil => bilgi(e, LOCALE_SYEARMONTH).replace(", ", " "),
    };
    if matches!(e, "ar-AE" | "fa-IR" | "ur-PK") { t.replace(',', "،") } else { t }
}
/// Uzun tarihin yılı çıkarılmış kalıbı. `kisa` istenirse ay ve gün adları da kısalır.
fn yilsiz(uzun: &str, kisa: bool, virgul: bool) -> String {
    // kalıp parçaları: harf dizileri (d, M, y) ve aralarındaki yazılar
    let mut l: Vec<(char, String)> = vec![];
    let mut tirnak = false;
    for h in uzun.chars() {
        let tur = if h == '\'' { tirnak = !tirnak; ' ' } else if !tirnak && "dMyg".contains(h) { h } else { ' ' };
        match l.last_mut() { Some((t, y)) if *t == tur => y.push(h), _ => l.push((tur, h.to_string())) }
    }
    let var = |l: &[(char, String)], i: usize| l.get(i).is_some_and(|x| x.0 == ' ');
    while let Some(i) = l.iter().position(|x| matches!(x.0, 'y' | 'g')) {
        let (once, sonra) = (i > 0 && var(&l, i - 1), var(&l, i + 1));
        // yıl başta ya da sondaysa yanındaki yazı da gider, ortadaysa iki yandaki yazıdan biri kalır
        let sonda = i + 1 >= l.len() - sonra as usize;
        if sonra && (sonda || i == 0 || (once && l[i - 1].1.contains(','))) { l.remove(i + 1); }
        else if sonra && !once && !sonda { l.remove(i + 1); }
        l.remove(i);
        if once && (sonda || !(l.get(i).is_some() && l[i - 1].1.contains(','))) { l.remove(i - 1); }
    }
    if !l.iter().any(|x| x.0 == 'd' && x.1.len() > 2) {
        // gün adı kalıpta yoksa: Çince ve Japoncada sona, ötekilerde başa gelir
        if uzun.contains('月') { l.extend([(' ', " ".into()), ('d', "dddd".into())]); } else { l.splice(0..0, [('d', "dddd".to_string()), (' ', if virgul { ", " } else { " " }.into())]); }
    }
    l.iter().map(|(t, y)| match (t, y.len()) {
        ('d', 4) if kisa => "ddd".into(),
        ('M', 4) if kisa => "MMM".into(),
        // İspanyolcadaki "de" kısa tarihte yazılmaz
        (' ', _) if kisa && y.contains("de") => " ".into(),
        _ => y.clone(),
    }).collect()
}
/// Yalnız adı istenen günün tarihi: 3 Ocak 2027 pazardır
fn hafta_gunu(e: &str, kalip: &str, g: u16) -> String { tarih(e, kalip, 3 + g % 7, 1, 2027) }
/// 0 pazar
pub fn gun_adi(g: u16) -> String { hafta_gunu(etiket(), "dddd", g) }
pub fn en_kisa_gun(g: usize) -> String { bilgi(etiket(), if g % 7 == 0 { LOCALE_SSHORTESTDAYNAME7 } else { LOCALE_SSHORTESTDAYNAME1 + g as u32 % 7 - 1 }) }
/// Çubuktaki tarih: 29 Ara Sal
pub fn kisa_tarih(t: &SYSTEMTIME) -> String { gunlu(etiket(), true, t.wDay, t.wMonth, t.wYear as i32) }
/// 29 Aralık Salı
pub fn uzun_tarih(t: &SYSTEMTIME) -> String { gunlu(etiket(), false, t.wDay, t.wMonth, t.wYear as i32) }
pub fn gunlu(e: &str, kisa: bool, gun: u16, ay: u16, yil: i32) -> String { tarih(e, &kalip(e, if kisa { Yazim::Kisa } else { Yazim::Uzun }), gun, ay, yil) }
/// 29 Aralık
pub fn gun_ay(gun: u16, ay: u16) -> String { let e = etiket(); tarih(e, &kalip(e, Yazim::GunAy), gun, ay, 2028) }
/// Takvimin başlığı: Aralık 2026
pub fn ay_yil(ay: u16, yil: i32) -> String { let e = etiket(); bas_buyuk(&tarih(e, &kalip(e, Yazim::AyYil), 1, ay, yil)) }
/// Başlıkta ay adı büyük harfle başlar, dilde küçük yazılsa da
fn bas_buyuk(t: &str) -> String {
    // Gürcücede büyük harf başlıkta kullanılmaz
    if t.starts_with(|h| ('\u{10d0}'..='\u{10ff}').contains(&h)) { return t.into(); }
    let mut h = t.chars(); h.next().map(|i| i.to_uppercase().chain(h).collect()).unwrap_or_default()
}

/// Haftanın ilk günü, 0 pazar. Bunu ve saatin yazılışını dil değil, Windows'taki bölge ayarı söyler.
pub fn hafta_basi() -> i32 {
    let mut b = [0u16; 8];
    let n = unsafe { GetLocaleInfoEx(None, LOCALE_IFIRSTDAYOFWEEK, Some(&mut b)) };
    if n > 1 { (b[0] as i32 - '0' as i32 + 1).rem_euclid(7) } else { 1 }
}
/// Windows'un saatinde nasıl yazıyorsa öyle: 21:40, 9:40 PM
pub fn saat(s: u16, d: u16) -> String {
    let t = SYSTEMTIME { wHour: s, wMinute: d, ..Default::default() };
    let mut b = [0u16; 64];
    let n = unsafe { GetTimeFormatEx(None, TIME_NOSECONDS, Some(&t), None, Some(&mut b)) };
    if n > 1 { String::from_utf16_lossy(&b[..n as usize - 1]).replace('\u{200f}', "") } else { format!("{s:02}:{d:02}") }
}
/// 12'lik düzende saatin önüne ya da arkasına küçük yazılan bölümü ayrı verir
pub fn saat_parca(s: u16, d: u16) -> (String, String, String) { ayir(&saat(s, d)) }
fn ayir(t: &str) -> (String, String, String) {
    let sayi = |h: char| h.is_numeric();
    let (Some(a), Some(b)) = (t.find(sayi), t.rfind(sayi)) else { return (String::new(), t.into(), String::new()) };
    let b = b + t[b..].chars().next().map_or(0, char::len_utf8);
    (t[..a].trim().into(), t[a..b].into(), t[b..].trim().into())
}
