// Programın yanındaki ayar.txt. Elle de düzenlenebilir.
use crate::ayarlar::K;
use crate::cizim::TEMALAR;
use crate::dil::DILLER;
use crate::fitil::MASKOTLAR;

#[derive(Clone)]
pub struct Ayar {
    pub boyut: i32,
    /// simgelerin çubuğa göre boyu, yüzde
    pub simge: i32,
    pub gizle: bool, pub baslat: Vec<String>,
    /// 0 içeriği kadar, 100 ekran boyu
    pub genislik: i32,
    pub alt: i32, pub kose: i32, pub buyume: i32,
    pub tema: i32,
    /// 0 Windows'un dili, sonrakiler dil::DILLER sırası
    pub dil: i32,
    /// Başlat işareti
    pub isaret: i32,
    /// çubuğun duruşu: 0 ortada, pencere büyüyünce uzar; 1 ortada, pencere büyüyünce aşağı iner; 2 hep boydan boya
    pub hal: i32,
    /// Fitil: 0 kapalı, 1 sakin, 2 oyuncu; kenarda dolaşan ışık
    pub fitil: i32, pub isik: bool,
    /// hangi maskot (fitil::MASKOTLAR sırası)
    pub maskot: i32,
    /// manzaralı temalarda hareket: 0 kapalı, 1 sakin, 2 canlı
    pub sahne: i32,
    /// çubuk her ekranda durur; Windows tuşu bizim Başlat'ı açar
    pub ekranlar: bool, pub tus: bool,
    /// inikken alt kenarda ne kadar beklenince çıkar: kısa, normal, uzun
    pub bek: i32,
    /// Claude işini bitirince ya da cevap bekleyince haber verilir
    pub haber: bool,
    /// ChatGPT'deki Codex'in haberleri
    pub haber_gpt: bool,
    /// Bilgisayar açılınca son açık uygulamalar sorulur
    pub kalan: bool,
    pub claude: bool, pub codex: bool, pub ses: bool, pub tarih: bool, /** saatin yanındaki bildirim zili */ pub zil: bool, pub pil: bool, /** birden çok klavye dili varken hangisinin açık olduğu */ pub klavye: bool, /** en sağdaki ince alan pencereleri indirir */ pub masaustu_kosesi: bool, pub tepsi: bool, pub sekme: bool,
    /// klasör pencereleri temanın rengini ve üç renkli tuşu alır
    pub klasor: bool,
    /// çubuğa sabitlenen tepsi simgeleri
    pub tepsi_sabit: Vec<String>,
    /// Windows'un kendi kaydından okunur, dosyaya yazılmaz
    pub acilis: bool,
}

const HALLER: [&str; 3] = ["uzar", "iner", "tam"];
const FITILLER: [&str; 3] = ["kapali", "sakin", "oyuncu"];
const HAREKETLER: [&str; 3] = ["kapali", "sakin", "canli"];
const ISARETLER: [&str; 3] = ["yanan", "duz", "kor"];
pub const EN_KUCUK: i32 = 50;
pub const EN_BUYUK: i32 = 150;

fn yol() -> Option<std::path::PathBuf> { std::env::current_exe().ok().map(|e| e.with_file_name("ayar.txt")) }

impl Ayar {
    fn ilk() -> Self {
        Self { boyut: 100, simge: 100, gizle: false, baslat: vec![], genislik: 0, alt: 8, kose: 75, buyume: 2, tema: 0, dil: 0, isaret: 0, hal: 0, bek: 1, fitil: 1, maskot: 0, isik: true, sahne: 1, ekranlar: true, tus: true, haber: true, haber_gpt: true, kalan: true, claude: true, codex: true, ses: true, tarih: true, zil: true, pil: true, klavye: true, masaustu_kosesi: true, tepsi: true, sekme: true, klasor: true, tepsi_sabit: vec![], acilis: false }
    }
    pub fn oku() -> Self {
        let mut a = yol().and_then(|y| std::fs::read_to_string(y).ok()).map_or_else(Self::ilk, |t| Self::coz(&t));
        a.acilis = crate::sistem::acilis_oku();
        a
    }
    pub(crate) fn coz(t: &str) -> Self {
        let mut a = Self::ilk();
        let mut b: Option<Vec<String>> = None;
        for (k, d) in t.lines().filter_map(|l| l.split_once('=')) {
            let d = d.trim();
            let sayi = |ilk: i32, en: i32, cok: i32| d.parse().unwrap_or(ilk).clamp(en, cok);
            match k.trim() {
                "boyut" => a.boyut = sayi(100, EN_KUCUK, EN_BUYUK),
                "simge" => a.simge = sayi(100, 50, 100),
                "windows_cubugu" => a.gizle = d == "gizli",
                "genislik" => a.genislik = sayi(0, 0, 100),
                "alttan" => a.alt = sayi(8, 0, 28),
                "kose" => a.kose = sayi(75, 0, 100),
                "buyume" => a.buyume = sayi(2, 0, 2),
                "tema" => a.tema = TEMALAR.iter().position(|t| t.kod == d).unwrap_or(0) as i32,
                "dil" => a.dil = DILLER.iter().position(|t| t.kod == d).map_or(0, |i| i as i32 + 1),
                "pencere_buyuyunce" => a.hal = HALLER.iter().position(|t| *t == d).unwrap_or(0) as i32,
                "kenarda_bekleme" => a.bek = sayi(1, 0, 2),
                "isaret" => a.isaret = ISARETLER.iter().position(|t| *t == d).unwrap_or(0) as i32,
                "fitil" => a.fitil = FITILLER.iter().position(|t| *t == d).unwrap_or(1) as i32,
                "maskot" => a.maskot = MASKOTLAR.iter().position(|t| t.0 == d).unwrap_or(0) as i32,
                "isik" => a.isik = d != "kapali",
                "manzara" => a.sahne = HAREKETLER.iter().position(|t| *t == d).unwrap_or(1) as i32,
                "ekranlar" => a.ekranlar = d != "ana",
                "windows_tusu" => a.tus = d != "kapali",
                "kaldigin_yer" => a.kalan = d != "kapali",
                "claude_haberi" => a.haber = d != "kapali",
                "chatgpt_haberi" => a.haber_gpt = d != "kapali",
                "claude_limiti" => a.claude = d != "kapali",
                "codex_limiti" => a.codex = d != "kapali",
                "ses" => a.ses = d != "kapali",
                "tarih" => a.tarih = d != "kapali",
                "pil" => a.pil = d != "kapali",
                "klavye_dili" => a.klavye = d != "kapali",
                "masaustu_kosesi" => a.masaustu_kosesi = d != "kapali",
                "bildirim_zili" => a.zil = d != "kapali",
                "simge_tepsisi" => a.tepsi = d != "kapali",
                "alt_tab" => a.sekme = d != "kapali",
                "klasorler" => a.klasor = d != "kapali",
                "tepsi_sabit" => if !d.is_empty() { a.tepsi_sabit.push(d.to_string()) },
                // boş satır: Başlat'ta hiç sabit yok
                "baslat" => { let b = b.get_or_insert_default(); if !d.is_empty() { b.push(d.to_string()) } }
                _ => {}
            }
        }
        if let Some(b) = b { a.baslat = b; }
        a
    }
    fn yazi(&self) -> String {
        let ac = |b: bool| if b { "acik" } else { "kapali" };
        let mut t = format!("boyut={}\r\nwindows_cubugu={}\r\ngenislik={}\r\nalttan={}\r\nkose={}\r\nbuyume={}\r\n", self.boyut, if self.gizle { "gizli" } else { "acik" }, self.genislik, self.alt, self.kose, self.buyume);
        t += &format!("tema={}\r\npencere_buyuyunce={}\r\nkenarda_bekleme={}\r\n", TEMALAR[self.tema as usize].kod, HALLER[self.hal as usize], self.bek);
        t += &format!("isaret={}\r\nekranlar={}\r\nwindows_tusu={}\r\n", ISARETLER[self.isaret as usize], if self.ekranlar { "hepsi" } else { "ana" }, ac(self.tus));
        t += &format!("claude_limiti={}\r\ncodex_limiti={}\r\nses={}\r\ntarih={}\r\nbildirim_zili={}\r\npil={}\r\nklavye_dili={}\r\nmasaustu_kosesi={}\r\n", ac(self.claude), ac(self.codex), ac(self.ses), ac(self.tarih), ac(self.zil), ac(self.pil), ac(self.klavye), ac(self.masaustu_kosesi));
        t += &format!("simge={}\r\nfitil={}\r\nmaskot={}\r\nisik={}\r\nmanzara={}\r\nsimge_tepsisi={}\r\nalt_tab={}\r\n", self.simge, FITILLER[self.fitil.clamp(0, 2) as usize], MASKOTLAR[self.maskot as usize].0, ac(self.isik), HAREKETLER[self.sahne.clamp(0, 2) as usize], ac(self.tepsi), ac(self.sekme));
        t += &format!("klasorler={}\r\nclaude_haberi={}\r\nchatgpt_haberi={}\r\ndil={}\r\n", ac(self.klasor), ac(self.haber), ac(self.haber_gpt), if self.dil == 0 { "windows" } else { DILLER[self.dil as usize - 1].kod });
        t += &format!("kaldigin_yer={}\r\n", ac(self.kalan));
        for b in &self.tepsi_sabit { t += &format!("tepsi_sabit={b}\r\n"); }
        if self.baslat.is_empty() { t += "baslat=\r\n"; }
        for b in &self.baslat { t += &format!("baslat={b}\r\n"); }
        t
    }
    pub fn yaz(&self) {
        if let Some(y) = yol() && let Err(e) = crate::dosya_yaz(&y, &self.yazi()) { crate::kayit(&format!("ayar yazilamadi: {e}")); }
    }
    pub fn al(&self, k: K) -> i32 {
        match k {
            K::Boyut => self.boyut, K::Simge => self.simge, K::Genislik => self.genislik, K::Alt => self.alt, K::Kose => self.kose, K::Buyume => self.buyume, K::Tema => self.tema, K::Dil => self.dil, K::Isaret => self.isaret, K::Hal => self.hal, K::Bek => self.bek, K::Fitil => self.fitil, K::Maskot => self.maskot, K::Isik => self.isik as i32, K::Sahne => self.sahne,
            K::Kalan => self.kalan as i32, K::Haber => self.haber as i32, K::HaberGpt => self.haber_gpt as i32, K::Claude => self.claude as i32, K::Codex => self.codex as i32, K::Ses => self.ses as i32, K::Tarih => self.tarih as i32, K::Zil => self.zil as i32, K::Pil => self.pil as i32, K::Klavye => self.klavye as i32, K::Masaustu => self.masaustu_kosesi as i32, K::Tepsi => self.tepsi as i32,
            K::Acilis => self.acilis as i32, K::WinCubugu => self.gizle as i32, K::Ekranlar => self.ekranlar as i32, K::Tus => self.tus as i32, K::Sekme => self.sekme as i32, K::Klasor => self.klasor as i32, K::Ilk => 0,
        }
    }
    pub fn koy(&mut self, k: K, v: i32) {
        match k {
            K::Boyut => self.boyut = v, K::Simge => self.simge = v, K::Genislik => self.genislik = v, K::Alt => self.alt = v, K::Kose => self.kose = v, K::Buyume => self.buyume = v, K::Tema => self.tema = v, K::Dil => self.dil = v.clamp(0, DILLER.len() as i32), K::Isaret => self.isaret = v, K::Hal => self.hal = v, K::Bek => self.bek = v,
            K::Fitil => self.fitil = v, K::Maskot => self.maskot = v.clamp(0, MASKOTLAR.len() as i32 - 1), K::Isik => self.isik = v == 1, K::Sahne => self.sahne = v,
            K::Kalan => self.kalan = v == 1, K::Haber => self.haber = v == 1, K::HaberGpt => self.haber_gpt = v == 1, K::Claude => self.claude = v == 1, K::Codex => self.codex = v == 1, K::Ses => self.ses = v == 1, K::Tarih => self.tarih = v == 1, K::Zil => self.zil = v == 1, K::Pil => self.pil = v == 1, K::Klavye => self.klavye = v == 1, K::Masaustu => self.masaustu_kosesi = v == 1, K::Tepsi => self.tepsi = v == 1,
            K::Acilis => self.acilis = v == 1, K::WinCubugu => self.gizle = v == 1, K::Ekranlar => self.ekranlar = v == 1, K::Tus => self.tus = v == 1, K::Sekme => self.sekme = v == 1, K::Klasor => self.klasor = v == 1,
            K::Ilk => *self = Self { gizle: self.gizle, acilis: self.acilis, ekranlar: self.ekranlar, tus: self.tus, sekme: self.sekme, klasor: self.klasor, dil: self.dil, baslat: std::mem::take(&mut self.baslat), ..Self::ilk() },
        }
    }
    pub fn kenar_ms(&self) -> u32 { [60, 140, 320][self.bek.clamp(0, 2) as usize] }
    /// Üstüne gelinen simge ne kadar büyür
    pub fn buyume_orani(&self) -> f32 { [0.0, 0.2, 0.34][self.buyume.clamp(0, 2) as usize] }
}

#[test]
fn kalan_ayari() {
    let mut a = Ayar::coz("");
    assert!(a.kalan && a.yazi().contains("kaldigin_yer=acik\r\n"));
    a.koy(K::Kalan, 0);
    assert_eq!(Ayar::coz(&a.yazi()).al(K::Kalan), 0);
}

#[test]
fn ayar_dosyasi() {
    // eski sürümün dosyası aynen okunur, eksikler ilk hâliyle gelir
    let mut a = Ayar::coz("boyut=70\r\nwindows_cubugu=gizli\r\nbaslat=A\r\nbaslat=B\r\n");
    assert_eq!((a.boyut, a.gizle, a.alt, a.buyume, a.tarih, a.baslat.len()), (70, true, 8, 2, true, 2));
    a.koy(K::Alt, 0); a.koy(K::Tarih, 0); a.koy(K::Genislik, 40); a.koy(K::Tema, 3); a.koy(K::Hal, 1); a.koy(K::Ekranlar, 0); a.koy(K::Isaret, 2); a.koy(K::Sahne, 2);
    assert_eq!((Ayar::coz(&a.yazi()).sahne, Ayar::coz("boyut=70").sahne, Ayar::coz("tema=sefer").tema), (2, 1, 10));
    assert_eq!((Ayar::coz(&a.yazi()).isaret, Ayar::coz("isaret=yok").isaret), (2, 0));
    assert_eq!((Ayar::coz(&a.yazi()).tema, Ayar::coz(&a.yazi()).hal, Ayar::coz("pencere_buyuyunce=x").hal), (3, 1, 0));
    assert_eq!(Ayar::coz(&Ayar::coz("pencere_buyuyunce=tam").yazi()).hal, 2);
    // kaldırılan "yüzer" hâli boydan boyaya döner
    let e = Ayar::coz("pencere_buyuyunce=yuzer\r\nboyut=70");
    assert_eq!((e.hal, e.ekranlar, e.tus, Ayar::coz(&a.yazi()).ekranlar, Ayar::coz(&a.yazi()).tus), (0, true, true, false, true));
    let b = Ayar::coz(&a.yazi());
    assert_eq!((b.alt, b.tarih, b.genislik, b.boyut, b.gizle, b.baslat), (0, false, 40, 70, true, vec!["A".to_string(), "B".to_string()]));
    a.koy(K::Ilk, 1);
    assert_eq!((a.boyut, a.gizle, a.tarih, a.baslat.len()), (100, true, true, 2));
    assert_eq!(Ayar::coz("alttan=900\nboyut=5\nkose=x").alt, 28);
    // çubuk yarı boya iner, simgeler ondan ayrı küçülür, Fitil kapanabilir
    let k = Ayar::coz("boyut=5\nsimge=70\nfitil=kapali\nisik=kapali");
    let k = Ayar::coz(&k.yazi());
    assert_eq!((k.boyut, k.simge, k.fitil, k.isik), (50, 70, 0, false));
    assert_eq!((Ayar::coz("boyut=70").simge, Ayar::coz("boyut=70").fitil), (100, 1));
    // Başlat'tan son sabit de kaldırılınca baştakiler geri gelmez
    let mut s = Ayar::coz("boyut=70\r\nbaslat=A\r\n");
    s.baslat.clear();
    assert_eq!((Ayar::coz(&s.yazi()).baslat.len(), Ayar::coz("boyut=70").baslat.len()), (0, 0));
    // haberci eski dosyada açık gelir, kapatılınca kapalı kalır
    let mut h = Ayar::coz("boyut=70");
    assert!(h.haber);
    assert!(h.masaustu_kosesi);
    h.koy(K::Masaustu, 0);
    assert!(!Ayar::coz(&h.yazi()).masaustu_kosesi);
    assert!(h.zil);
    h.koy(K::Zil, 0);
    assert!(!Ayar::coz(&h.yazi()).zil);
    h.koy(K::Haber, 0);
    assert!(!Ayar::coz(&h.yazi()).haber && Ayar::coz(&h.yazi()).haber_gpt);
    h.koy(K::HaberGpt, 0);
    assert!(!Ayar::coz(&h.yazi()).haber_gpt);
    // maskot adıyla yazılır, bilinmeyen ad Fitil olur
    let mut m = Ayar::coz("boyut=70");
    assert_eq!((m.maskot, Ayar::coz("maskot=yok").maskot), (0, 0));
    m.koy(K::Maskot, 1);
    assert!(m.yazi().contains("maskot=pervane"));
    assert_eq!(Ayar::coz(&m.yazi()).maskot, 1);
}
