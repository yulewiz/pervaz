// ChatGPT uygulamasındaki Codex'in çalışıp çalışmadığı. Codex her işin kaydını kullanıcı klasöründe tutar; yalnız
// "başladı, bitti, durduruldu, soru sordu" satırlarının türüne ve işin adına bakılır, sohbetin içi hiçbir yere alınmaz.
// Başka programların arkada çalıştırdığı Codex işleri ve alt ajanlar sayılmaz.
use crate::ajan::{CODEX, Hal, Olan, Oturum, Son, Takip, coz_yazi};
use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader, ErrorKind, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering::SeqCst};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use windows::Win32::Foundation::{WAIT_OBJECT_0, WAIT_TIMEOUT};
use windows::Win32::Storage::FileSystem::*;
use windows::Win32::System::Threading::WaitForSingleObject;
use windows::core::HSTRING;

/// Kilidi kalkan iş bu kadar daha izlenir: biterken kapanan işin haberi kaybolmaz
const KILITSIZ: i64 = 6_000;
/// İlk görüldüğünde bundan eski olan soru çoktan unutulmuştur
const ESKI_SORU: i64 = 600_000;

// ---------- kayıt satırı ----------
fn atla(b: &[u8], mut i: usize) -> usize { while b.get(i).is_some_and(|c| matches!(c, b' ' | b'\t' | b'\r' | b'\n' | b',' | b':')) { i += 1; } i }
/// Tırnakla başlayan yazının bittiği yer
fn yazi_sonu(b: &[u8], i: usize) -> Option<usize> {
    let mut i = i + 1;
    loop { match b.get(i)? { b'\\' => i += 2, b'"' => return Some(i + 1), _ => i += 1 } }
}
fn deger_sonu(b: &[u8], mut i: usize) -> Option<usize> {
    let mut kat = 0;
    loop {
        match b.get(i)? {
            b'"' => { i = yazi_sonu(b, i)?; if kat == 0 { return Some(i); } continue; }
            b'{' | b'[' => kat += 1,
            b'}' | b']' if kat == 0 => return Some(i),
            b'}' | b']' => { kat -= 1; if kat == 0 { return Some(i + 1); } }
            b',' if kat == 0 => return Some(i),
            _ => {}
        }
        i += 1;
    }
}
/// Nesnenin en dış katındaki alanın değeri ve ardından gelenler. Sohbetin içinde geçen aynı adlara aldanmaz.
fn alan<'a>(b: &'a [u8], ad: &str) -> Option<&'a [u8]> {
    let mut i = atla(b, 0);
    if *b.get(i)? != b'{' { return None; }
    i += 1;
    loop {
        i = atla(b, i);
        if *b.get(i)? != b'"' { return None; }
        let s = yazi_sonu(b, i)?;
        let bu = &b[i + 1..s - 1] == ad.as_bytes();
        i = atla(b, s);
        if bu { return b.get(i..); }
        i = deger_sonu(b, i)?;
    }
}
/// Alan yazıysa tırnaksız ve ham hâli
fn yazi<'a>(b: &'a [u8], ad: &str) -> Option<&'a [u8]> {
    let d = alan(b, ad)?;
    (d.first() == Some(&b'"')).then(|| yazi_sonu(d, 0).map(|s| &d[1..s - 1]))?
}

#[derive(Clone, PartialEq, Debug)]
enum Kayit { Basladi, Bitti, /** yarıda kaldı: limit doldu, bağlantı koptu */ Hata, Durdu, /** cevabı bu numarayla dönecekse numarası */ Soru(Option<Vec<u8>>), Yanit(Vec<u8>), Cevap }
fn satir(b: &[u8]) -> Option<(i64, Kayit)> {
    let tur = yazi(b, "type")?;
    if tur != b"event_msg" && tur != b"response_item" { return None; }
    let p = alan(b, "payload")?;
    let k = match (tur, yazi(p, "type")?) {
        (b"event_msg", b"task_started") => Kayit::Basladi,
        (b"event_msg", b"task_complete") => if alan(p, "error").is_some_and(|h| !h.starts_with(b"null")) { Kayit::Hata } else { Kayit::Bitti },
        (b"event_msg", b"turn_aborted") => Kayit::Durdu,
        (b"response_item", b"function_call") => match yazi(p, "name")? {
            b"request_user_input" => Kayit::Soru(Some(yazi(p, "call_id")?.to_vec())),
            // sorup çalışmayı sürdürür, cevap sonradan sohbete düşer
            b"request_user_input_async" => Kayit::Soru(None),
            _ => return None,
        },
        (b"response_item", b"function_call_output") => Kayit::Yanit(yazi(p, "call_id")?.to_vec()),
        (b"response_item", b"message") => {
            let ilk = alan(p, "content").filter(|_| yazi(p, "role") == Some(b"user"))?.strip_prefix(b"[")?;
            if !alan(ilk, "text")?.starts_with(b"\"<send_user_message_question_reply") { return None; }
            Kayit::Cevap
        }
        _ => return None,
    };
    let t = std::str::from_utf8(yazi(b, "timestamp")?).ok()?;
    Some((crate::limit::an(t)? * 1000 + t.get(20..23).and_then(|m| m.parse().ok()).unwrap_or(0), k))
}

// ---------- tek iş ----------
#[derive(Clone, PartialEq, Debug)]
struct Durum { hal: Hal, an: i64, son: Son, soru: Option<Vec<u8>>, /** son başladığı an */ bas: Option<i64> }
impl Durum {
    /// Durum değiştiyse doğru
    fn isle(&mut self, an: i64, k: Kayit) -> bool {
        if k == Kayit::Basladi { self.bas = Some(an); }
        (self.hal, self.son) = match k {
            Kayit::Basladi => (Hal::Calisiyor, self.son),
            Kayit::Bitti => (Hal::Bos, Son::Bitti),
            Kayit::Hata => (Hal::Bos, Son::Hata),
            Kayit::Durdu => (Hal::Bos, Son::Durdu),
            Kayit::Soru(no) => { self.soru = no; (Hal::Bekliyor, self.son) }
            Kayit::Yanit(no) if self.hal == Hal::Bekliyor && self.soru.as_ref() == Some(&no) => (Hal::Calisiyor, self.son),
            Kayit::Cevap if self.hal == Hal::Bekliyor && self.soru.is_none() => (Hal::Calisiyor, self.son),
            Kayit::Yanit(_) | Kayit::Cevap => return false,
        };
        self.an = an;
        true
    }
}
type Gecis = (Hal, i64, Son);
struct Is { yol: PathBuf, okunan: u64, /** son bakıştaki boyu */ boy: u64, d: Durum, /** son bakıştan beri sırayla geçtiği hâller: arada başlayıp biten iş de kaçmaz */ gecis: Vec<Gecis>, /** kilidinin kalktığı an */ kilitsiz: Option<i64> }
fn araligi_oku(f: &mut File, bas: u64, son: u64) -> Option<Vec<u8>> {
    let mut b = vec![];
    f.seek(SeekFrom::Start(bas)).ok()?;
    f.take(son - bas).read_to_end(&mut b).ok()?;
    Some(b)
}
impl Is {
    /// Kaydın sonundan geriye doğru son duruma bakar
    fn ac(yol: PathBuf, simdi: i64) -> Option<Self> {
        let mut f = File::open(&yol).ok()?;
        let n = f.metadata().ok()?.len();
        let mut pay: u64 = 512 << 10;
        loop {
            let bas = n.saturating_sub(pay);
            let b = araligi_oku(&mut f, bas, n)?;
            let son = b.iter().rposition(|c| *c == b'\n').map_or(0, |i| i + 1);
            let mut d = Durum { hal: Hal::Bos, an: 0, son: Son::Bitti, soru: None, bas: None };
            let mut var = false;
            // ortasından başlanan satır atlanır
            for s in b[..son].split(|c| *c == b'\n').skip((bas > 0) as usize) { if let Some((an, k)) = satir(s) { var |= !matches!(k, Kayit::Yanit(_) | Kayit::Cevap); d.isle(an, k); } }
            if !var && bas > 0 && pay < 64 << 20 { pay = (pay * 8).min(64 << 20); continue; }
            if d.hal == Hal::Bekliyor && simdi - d.an > ESKI_SORU { d.hal = Hal::Calisiyor; }
            // geçmişi söylenmez, yalnız süren işin ne zaman başladığı ve sorusu bilinir; başı bu kadar geride kalan iş uzundur
            let mut gecis = vec![];
            if d.hal != Hal::Bos { gecis.push((Hal::Calisiyor, d.bas.unwrap_or(0), d.son)); }
            if d.hal == Hal::Bekliyor { gecis.push((d.hal, d.an, d.son)); }
            return Some(Self { yol, okunan: bas + son as u64, boy: n, d, gecis, kilitsiz: None });
        }
    }
    /// Son bakıştan beri eklenen satırlar. Codex dosyayı açık tuttuğundan boyu klasörden değil dosyanın kendisinden okunur.
    fn oku(&mut self, simdi: i64) {
        let Ok(mut f) = File::open(&self.yol) else { return };
        let Ok(n) = f.seek(SeekFrom::End(0)) else { return };
        if n < self.okunan || n - self.okunan > 64 << 20 {
            if let Some(y) = Self::ac(self.yol.clone(), simdi) { (self.okunan, self.boy, self.d, self.gecis) = (y.okunan, y.boy, y.d, y.gecis); }
            return;
        }
        if n == self.boy { return; }
        let Some(b) = araligi_oku(&mut f, self.okunan, n) else { return };
        self.boy = n;
        // yarım satır sonraki bakışa kalır
        let Some(son) = b.iter().rposition(|c| *c == b'\n') else { return };
        for (an, k) in b[..son].split(|c| *c == b'\n').filter_map(satir) { if self.d.isle(an, k) { self.gecis.push((self.d.hal, self.d.an, self.d.son)); } }
        self.okunan += son as u64 + 1;
    }
}
/// Uygulamadan başlatılan bir iş mi? Kaydın ilk satırı daha yazılmadıysa bilinmez.
fn uygulamadan(yol: &Path) -> Option<bool> {
    let mut b = vec![];
    BufReader::new(File::open(yol).ok()?).take(4 << 20).read_until(b'\n', &mut b).ok()?;
    let p = alan(&b, "payload")?;
    // alt ajanın kaynağı yazı değil nesnedir
    Some(yazi(p, "originator")? == b"Codex Desktop" && alan(p, "source")?.starts_with(b"\""))
}
/// Kaydın dosyası: yıl/ay/gün klasörlerinde, en yeniden başlanır. `gun`: en çok kaç gün geriye bakılacağı.
fn bul(kok: &Path, kimlik: &str, mut gun: u32) -> Option<PathBuf> {
    fn ic(k: &Path, kat: u32, son: &str, gun: &mut u32) -> Option<PathBuf> {
        if *gun == 0 { return None; }
        let mut l: Vec<PathBuf> = std::fs::read_dir(k).ok()?.flatten().map(|d| d.path()).collect();
        if kat == 0 {
            *gun -= 1;
            return l.into_iter().find(|y| y.file_name().is_some_and(|a| a.to_string_lossy().ends_with(son)));
        }
        l.sort();
        l.iter().rev().find_map(|y| ic(y, kat - 1, son, gun))
    }
    ic(&kok.join("sessions"), 3, &format!("{kimlik}.jsonl"), &mut gun)
}
/// İşin adı, uygulamanın kendi listesinden
fn adi(kok: &Path, kimlik: &str) -> String {
    let oku = || {
        let mut f = File::open(kok.join("session_index.jsonl")).ok()?;
        let n = f.seek(SeekFrom::End(0)).ok()?;
        let b = araligi_oku(&mut f, n.saturating_sub(4 << 20), n)?;
        // adı değişen iş yeniden yazılır, sonuncusu geçerlidir
        let s = b.split(|c| *c == b'\n').rev().find(|s| yazi(s, "id") == Some(kimlik.as_bytes()))?;
        coz_yazi(std::str::from_utf8(alan(s, "thread_name")?).ok()?)
    };
    oku().unwrap_or_default().split_whitespace().collect::<Vec<_>>().join(" ")
}
/// Hep aynı iş için aynı numara; Claude oturumlarınınkiyle karışmaz
fn numara(kimlik: &str) -> u32 { kimlik.get(kimlik.len().saturating_sub(8)..).and_then(|s| u32::from_str_radix(s, 16).ok()).unwrap_or(1) | CODEX }

// ---------- hepsi ----------
#[derive(Default)]
struct Isler { l: HashMap<String, Is>, kilitli: Vec<String>, /** uygulamadan başlatılmayanlar */ degil: Vec<String>, /** kaydı daha bulunamayanlar: ilk ve sonraki bakış */ aranan: HashMap<String, (i64, i64)>, t: Takip }
impl Isler {
    /// Söylenecekler ve bir sonraki bakışa kadar beklenecek süre
    fn bak(&mut self, kok: &Path, simdi: i64) -> (Vec<Olan>, u32) {
        // açık her işin bir kilit dosyası durur; içine bakılmaz
        match std::fs::read_dir(kok.join("thread-writer-locks")) {
            Ok(l) => self.kilitli = l.flatten().filter_map(|d| Some(d.file_name().to_str()?.strip_suffix(".lock")?.to_string()))
                .filter(|k| k.len() == 36 && k.bytes().all(|c| c.is_ascii_hexdigit() || c == b'-')).collect(),
            Err(h) if h.kind() == ErrorKind::NotFound => self.kilitli.clear(),
            // o an okunamadıysa açık işler kapanmış sayılmaz
            Err(_) => {}
        }
        let kilitli = &self.kilitli;
        self.degil.retain(|k| kilitli.contains(k));
        self.aranan.retain(|k, _| kilitli.contains(k));
        for k in kilitli {
            if self.l.contains_key(k) || self.degil.contains(k) || self.aranan.get(k).is_some_and(|a| simdi < a.1) { continue; }
            // yeni işin kaydı bugüne açılır: ilk bakıştan sonra bütün geçmiş yeniden taranmaz
            let y = bul(kok, k, if self.aranan.contains_key(k) { 2 } else { u32::MAX });
            match y.as_deref().and_then(uygulamadan) {
                Some(false) => self.degil.push(k.clone()),
                Some(true) if let Some(i) = y.and_then(|y| Is::ac(y, simdi)) => { self.l.insert(k.clone(), i); }
                // yeni işin kaydı kilidinden az sonra açılır
                _ => { let ilk = self.aranan.get(k).map_or(simdi, |a| a.0); self.aranan.insert(k.clone(), (ilk, simdi + if simdi - ilk < 30_000 { 1_000 } else { 60_000 })); continue; }
            }
            self.aranan.remove(k);
        }
        for (k, i) in &mut self.l {
            i.oku(simdi);
            i.kilitsiz = if kilitli.contains(k) { None } else { i.kilitsiz.or(Some(simdi)) };
        }
        self.l.retain(|_, i| i.kilitsiz.is_none_or(|t| simdi - t < KILITSIZ));
        let oturum = |k: &str, (hal, an, son): Gecis| Oturum { no: numara(k), ad: String::new(), hal, izin: false, an, son: Some(son) };
        let mut olan = vec![];
        for (k, i) in &mut self.l { for g in i.gecis.drain(..) { self.t.gec(&oturum(k, g), &mut olan); } }
        let (yeni, bekleyen) = self.t.bak(self.l.iter().map(|(k, i)| oturum(k, (i.d.hal, i.d.an, i.d.son))).collect(), simdi, &|_| false);
        olan.extend(yeni);
        for h in &mut olan { if let Olan::Haber(h) = h && let Some(k) = self.l.keys().find(|k| numara(k) == h.no) { h.ad = adi(kok, k); } }
        let ara = if bekleyen { 500 }
            else if !self.aranan.is_empty() || self.l.values().any(|i| i.d.hal != Hal::Bos || i.kilitsiz.is_some()) { 1_000 }
            else if !self.l.is_empty() { 3_000 } else { 30_000 };
        (olan, ara)
    }
}

static KACINCI: AtomicU32 = AtomicU32::new(0);
pub fn dur() { KACINCI.fetch_add(1, SeqCst); }
/// Açık iş yokken yol uyur, yeni bir iş açılınca uyanır. Açık iş varken yalnız o işlerin kaydının sonuna bakılır.
pub fn izle(mut ver: impl FnMut(Vec<Olan>) + Send + 'static) {
    let Some(kok) = std::env::var_os("USERPROFILE").map(|k| PathBuf::from(k).join(".codex")) else { return };
    let ben = KACINCI.fetch_add(1, SeqCst) + 1;
    std::thread::spawn(move || {
        let mut isler = Isler::default();
        while KACINCI.load(SeqCst) == ben {
            // Codex kurulu değilse ya da eskiyse bu klasör yoktur; sonradan gelebilir
            let Ok(h) = (unsafe { FindFirstChangeNotificationW(&HSTRING::from(kok.join("thread-writer-locks").as_os_str()), false, FILE_NOTIFY_CHANGE_FILE_NAME) }) else { std::thread::sleep(Duration::from_secs(60)); continue };
            let mut ara = 0;
            loop {
                let r = unsafe { WaitForSingleObject(h, ara) };
                if KACINCI.load(SeqCst) != ben || (r != WAIT_OBJECT_0 && r != WAIT_TIMEOUT) { break; }
                if r == WAIT_OBJECT_0 {
                    std::thread::sleep(Duration::from_millis(60));
                    if unsafe { FindNextChangeNotification(h) }.is_err() { break; }
                }
                let simdi = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64);
                let (o, a) = isler.bak(&kok, simdi);
                if !o.is_empty() { ver(o); }
                ara = a;
            }
            unsafe { let _ = FindCloseChangeNotification(h); }
            if KACINCI.load(SeqCst) == ben { std::thread::sleep(Duration::from_secs(5)); }
        }
    });
}

#[cfg(test)]
mod deneme {
    use super::*;
    use crate::ajan::{Haber, Ne};
    use std::io::Write;
    const A: &str = "01a2c71a-fdbb-7db2-a5ca-b4ea1cec0088";
    fn s(an: &str, tur: &str, p: &str) -> String { format!("{{\"timestamp\":\"2026-12-30T10:00:{an}Z\",\"ordinal\":7,\"type\":\"{tur}\",\"payload\":{p}}}\n") }
    fn olay(an: &str, ad: &str, ek: &str) -> String { s(an, "event_msg", &format!("{{\"type\":\"{ad}\"{ek}}}")) }
    fn soru(an: &str, ad: &str) -> String { s(an, "response_item", &format!(r#"{{"type":"function_call","id":"f","name":"{ad}","arguments":"{{\"questions\":[{{\"title\":\"a\"}}]}}","call_id":"c1"}}"#)) }
    const CEVAP: &str = r#"{"type":"message","role":"user","content":[{"type":"input_text","text":"<send_user_message_question_reply id=\"x\">evet"}]}"#;
    fn ms(sn: i64) -> i64 { crate::limit::an("2026-12-30T10:00:00.000Z").unwrap() * 1000 + sn * 1000 }

    #[test]
    fn kayit_satiri() {
        let c = |t: String| satir(t.trim_end().as_bytes());
        assert_eq!(c(olay("01.250", "task_started", "")), Some((ms(1) + 250, Kayit::Basladi)));
        assert_eq!(c(olay("02.000", "task_complete", r#","last_agent_message":"\"type\":\"turn_aborted\"","error":null"#)), Some((ms(2), Kayit::Bitti)));
        assert_eq!(c(olay("02.000", "task_complete", r#","last_agent_message":null,"error":{"message":"x"}"#)), Some((ms(2), Kayit::Hata)));
        assert_eq!(c(olay("02.000", "turn_aborted", r#","reason":"interrupted""#)), Some((ms(2), Kayit::Durdu)));
        assert_eq!(c(soru("03.000", "request_user_input_async")), Some((ms(3), Kayit::Soru(None))));
        assert_eq!(c(soru("03.000", "request_user_input")), Some((ms(3), Kayit::Soru(Some(b"c1".to_vec())))));
        assert_eq!(c(s("04.000", "response_item", CEVAP)), Some((ms(4), Kayit::Cevap)));
        // sohbetin ya da araç çıktısının içinde geçen aynı satırlar sayılmaz
        assert_eq!(c(s("04.000", "response_item", &CEVAP.replace("\"text\":\"<", "\"text\":\"bak: <"))), None);
        assert_eq!(c(s("04.000", "response_item", r#"{"output":"{\"type\":\"event_msg\",\"payload\":{\"type\":\"task_complete\"}}","type":"custom_tool_call_output"}"#)), None);
        assert_eq!(c(olay("05.000", "item_completed", r#","item":{"type":"task_complete"}"#)), None);
        for y in ["", "{", "{}", "null", r#"{"type":"event_msg""#, r#"{"type":"event_msg","payload":{"type":"task_sta"#, r#"{"type":"event_msg","payload":[1,2]}"#, r#"{"type":"event_msg","payload":{"type":"task_complete"}}"#] { assert_eq!(satir(y.as_bytes()), None, "{y}"); }
        // alanların sırası ve boşlukları değişse de okunur
        assert_eq!(satir(br#"{ "payload" : { "ek" : [ {"type":"x"}, "]" ], "n": -1.5, "type" : "task_started" }, "type" : "event_msg", "timestamp" : "2026-12-30T10:00:09.000Z" }"#), Some((ms(9), Kayit::Basladi)));
        assert!(numara(A) == 0x1cec0088 | CODEX && crate::ajan::kim(numara(A)) == crate::ajan::Kim::Codex);
    }
    /// Geçici klasörde baştan sona: yeni iş, soru, cevap, bitiş, durdurma, başkasının işi, kapanış
    #[test]
    fn bastan_sona() {
        let kok = std::env::temp_dir().join(format!("pervaz-codex-{}", std::process::id()));
        let (gun, kilit) = (kok.join("sessions/2026/12/30"), kok.join("thread-writer-locks"));
        std::fs::create_dir_all(&gun).unwrap();
        std::fs::create_dir_all(&kilit).unwrap();
        std::fs::write(kok.join("session_index.jsonl"), format!("{{\"id\":\"{A}\",\"thread_name\":\"eski\"}}\n{{\"id\":\"{A}\",\"thread_name\":\"\\u00d6rnek  i\\u015f\",\"updated_at\":\"x\"}}\n{{\"id\":\"baska\",\"thread_name\":\"o\"}}\n")).unwrap();
        let ac = |id: &str, kim: &str, kaynak: &str| {
            std::fs::write(kilit.join(format!("{id}.lock")), "").unwrap();
            let mut f = std::fs::OpenOptions::new().create(true).append(true).open(gun.join(format!("rollout-2026-12-30T10-00-00-{id}.jsonl"))).unwrap();
            f.write_all(s("00.000", "session_meta", &format!(r#"{{"id":"{id}","originator":"{kim}","source":{kaynak}}}"#)).as_bytes()).unwrap();
            f
        };
        let (mut i, h) = (Isler::default(), |ne, ad: &str| vec![Olan::Haber(Haber { no: numara(A), ne, ad: ad.into() })]);
        assert_eq!(i.bak(&kok, ms(0)), (vec![], 30_000));
        // kilidi açıldı, kaydı daha yok
        std::fs::write(kilit.join(format!("{A}.lock")), "").unwrap();
        assert_eq!(i.bak(&kok, ms(0)), (vec![], 1_000));
        let mut f = ac(A, "Codex Desktop", "\"vscode\"");
        f.write_all(olay("01.000", "task_started", "").as_bytes()).unwrap();
        assert_eq!(i.bak(&kok, ms(1)), (vec![], 1_000));
        // yarım yazılmış satır tamamlanınca okunur
        let t = soru("05.000", "request_user_input_async");
        f.write_all(&t.as_bytes()[..60]).unwrap();
        assert_eq!(i.bak(&kok, ms(8)), (vec![], 1_000));
        f.write_all(&t.as_bytes()[60..]).unwrap();
        assert_eq!(i.bak(&kok, ms(9)), (h(Ne::Cevap, "Örnek iş"), 1_000));
        f.write_all(s("20.000", "response_item", CEVAP).as_bytes()).unwrap();
        assert_eq!(i.bak(&kok, ms(20)).0, vec![Olan::Gecti(numara(A))]);
        // bitince bir kez söylenir, sonra seyrek bakılır
        f.write_all(olay("30.000", "task_complete", "").as_bytes()).unwrap();
        assert_eq!(i.bak(&kok, ms(31)), (vec![], 500));
        assert_eq!(i.bak(&kok, ms(33)), (h(Ne::Bitti, "Örnek iş"), 3_000));
        assert_eq!(i.bak(&kok, ms(40)), (vec![], 3_000));
        // cevaplanmayan soruyla biten iş de bitmiştir
        f.write_all((olay("41.000", "task_started", "") + &soru("42.000", "request_user_input_async")).as_bytes()).unwrap();
        assert_eq!(i.bak(&kok, ms(44)).0, [vec![Olan::Gecti(numara(A))], h(Ne::Cevap, "Örnek iş")].concat());
        f.write_all(olay("50.000", "task_complete", "").as_bytes()).unwrap();
        assert_eq!(i.bak(&kok, ms(53)).0, h(Ne::Bitti, "Örnek iş"));
        // kullanıcı durdurursa susar, yarıda kalırsa "bitirdi" demez
        f.write_all((olay("54.000", "task_started", "") + &olay("58.000", "turn_aborted", "")).as_bytes()).unwrap();
        i.bak(&kok, ms(57));
        assert!(!i.bak(&kok, ms(62)).0.iter().any(|o| matches!(o, Olan::Haber(_))));
        // iki bakış arasında başlayıp biten iş kaçmaz; ardından hemen başlatılıp durdurulursa susar
        f.write_all((olay("20.000", "task_started", "") + &olay("26.000", "task_complete", "")).as_bytes()).unwrap();
        assert_eq!(i.bak(&kok, ms(27)).0, vec![Olan::Gecti(numara(A))]);
        assert_eq!(i.bak(&kok, ms(29)).0, h(Ne::Bitti, "Örnek iş"));
        f.write_all((olay("30.000", "task_started", "") + &olay("36.000", "task_complete", "")).as_bytes()).unwrap();
        i.bak(&kok, ms(37));
        f.write_all((olay("37.000", "task_started", "") + &olay("38.000", "turn_aborted", "")).as_bytes()).unwrap();
        assert_eq!((i.bak(&kok, ms(38)), i.bak(&kok, ms(45))), ((vec![], 3_000), (vec![], 3_000)));
        f.write_all(olay("55.000", "task_started", "").as_bytes()).unwrap();
        i.bak(&kok, ms(63));
        f.write_all(olay("59.000", "task_complete", r#","error":{"message":"x"}"#).as_bytes()).unwrap();
        assert_eq!(i.bak(&kok, ms(64)).0, h(Ne::Cagiriyor, "Örnek iş"));
        // arkada çalıştırılanlar ve alt ajanlar sayılmaz
        let b = [("01a2c71a-fdbb-7db2-a5ca-b4ea1cec0001", "codex_exec", "\"exec\""), ("01a2c71a-fdbb-7db2-a5ca-b4ea1cec0002", "Claude Code", "\"vscode\""), ("01a2c71a-fdbb-7db2-a5ca-b4ea1cec0003", "Codex Desktop", r#"{"subagent":{"thread_spawn":{}}}"#)];
        for (id, kim, kaynak) in b { ac(id, kim, kaynak).write_all(olay("10.000", "task_started", "").as_bytes()).unwrap(); }
        assert_eq!((i.bak(&kok, ms(65)).0, i.l.len(), i.degil.len()), (vec![], 1, 3));
        // ilk bakıştan önce başlayıp soru soran iş: önce sorusu, sonra bittiği söylenir
        let (c, mut y) = ("01a2c71a-fdbb-7db2-a5ca-b4ea1cec0004", Isler::default());
        let ch = |ne| vec![Olan::Haber(Haber { no: numara(c), ne, ad: String::new() })];
        let mut g = ac(c, "Codex Desktop", "\"vscode\"");
        g.write_all((olay("10.000", "task_started", "") + &soru("11.000", "request_user_input_async")).as_bytes()).unwrap();
        assert_eq!(y.bak(&kok, ms(14)).0, ch(Ne::Cevap));
        g.write_all(olay("40.000", "task_complete", "").as_bytes()).unwrap();
        assert_eq!(y.bak(&kok, ms(44)).0, ch(Ne::Bitti));
        std::fs::remove_file(kilit.join(format!("{c}.lock"))).unwrap();
        // bitip hemen kapanan işin haberi kaybolmaz, sonra unutulur
        f.write_all(olay("56.000", "task_started", "").as_bytes()).unwrap();
        i.bak(&kok, ms(66));
        f.write_all(s("59.900", "event_msg", r#"{"type":"task_complete"}"#).as_bytes()).unwrap();
        std::fs::remove_dir_all(&kilit).unwrap();
        assert_eq!(i.bak(&kok, ms(61)).0, vec![]);
        assert_eq!(i.bak(&kok, ms(63)).0, h(Ne::Bitti, "Örnek iş"));
        i.bak(&kok, ms(70));
        assert_eq!((i.l.len(), i.degil.len()), (0, 0));
        // sonradan açılan eski işte unutulmuş soru söylenmez, tazesi söylenir
        let y = gun.join(format!("rollout-2026-12-30T10-00-00-{A}.jsonl"));
        std::fs::write(&y, olay("00.000", "task_started", "") + &soru("01.000", "request_user_input_async") + &"x".repeat(900_000)).unwrap();
        assert_eq!((Is::ac(y.clone(), ms(5)).unwrap().d.hal, Is::ac(y, ms(5) + ESKI_SORU).unwrap().d.hal), (Hal::Bekliyor, Hal::Calisiyor));
        // başı çok geride kalan iş kısa sanılmaz; eski sorunun cevabı yenisini kapatmaz
        let y = gun.join("rollout-uzun.jsonl");
        std::fs::write(&y, olay("00.000", "task_started", "") + &"x".repeat(600_000) + "\n" + &soru("01.000", "request_user_input")).unwrap();
        let mut u = Is::ac(y.clone(), ms(5)).unwrap();
        assert_eq!(u.gecis, vec![(Hal::Calisiyor, 0, Son::Bitti), (Hal::Bekliyor, ms(1), Son::Bitti)]);
        std::fs::OpenOptions::new().append(true).open(&y).unwrap().write_all(s("02.000", "response_item", CEVAP).as_bytes()).unwrap();
        u.oku(ms(6));
        assert_eq!((u.d.hal, u.gecis.len()), (Hal::Bekliyor, 2));
        std::fs::remove_dir_all(&kok).unwrap();
    }
    /// Elle: gerçek klasörü okur, adları ve içerikleri yazmaz
    #[test]
    #[ignore]
    fn canli_codex() {
        let kok = PathBuf::from(std::env::var_os("USERPROFILE").unwrap()).join(".codex");
        let simdi = || SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis() as i64;
        let mut i = Isler::default();
        for _ in 0..4 {
            let t = std::time::Instant::now();
            let (o, ara) = i.bak(&kok, simdi());
            println!("{:?} haber {} ara {ara} sayilmayan {} sure {:?}", i.l.iter().map(|(k, x)| (x.d.hal, x.d.son, (simdi() - x.d.an) / 60_000, adi(&kok, k).chars().count())).collect::<Vec<_>>(), o.len(), i.degil.len(), t.elapsed());
        }
    }
}
