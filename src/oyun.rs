// Fitil'in çubuktaki hayatı: ne zaman ne yapacağı, simgelere, sayıya ve saate dokunuşu. Çubuğun kenarında dolaşan ışık da burada.
use crate::dil;
use super::*;
use crate::fitil::{Fitil, Gosteri, MASKOTLAR, Sahne, Tut, Yer, Zar, olanlar};
use crate::isik::Isik;
use crate::kenar::Kenar;
use crate::tani::{tani, Cesit};
use windows::Win32::UI::Input::KeyboardAndMouse::GetLastInputInfo;

const CEVRE: f32 = 60.0;
/// Fitil'in simge tepesinde durduğu yükseklik ve yan yana iki simgenin arası, birim
const TEPE: f32 = 34.6;
const ARALIK: f32 = 39.2;

/// Gösteride kullanılan, çubuğun kendisinden ayrılmış parçalar
enum Esya {
    Kart(SpriteVisual, f32, f32),
    Halter { kap: ContainerVisual, cubuk: SpriteVisual, x: f32, y: f32 },
    Ses { kap: ContainerVisual, sade: SpriteVisual, dalgali: SpriteVisual },
    Camlar([SpriteVisual; 4]),
    /// en öne alınan simge, oynayan klip
    Ustte(String, &'static str),
    /// boş yandaki sahnenin ışığı, yıldızları, gölgesi
    Kenar(Kenar),
}
/// Simgenin öbürlerinin üstünden geçtiği klipler
const USTTE: [&str; 5] = ["kilik", "garson", "miknatis", "kule", "bumerang"];
impl Esya {
    fn klip(&self) -> &'static str { match self { Self::Kart(..) => "kota", Self::Halter { .. } => "halter", Self::Ses { .. } => "sus", Self::Camlar(_) => "pencere", Self::Ustte(_, k) => k, Self::Kenar(k) => k.klip } }
}

#[derive(Default)]
pub struct Oyun {
    pub f: Option<Fitil>,
    onde: Option<bool>,
    /// karakterin ortası, çubuk içinde
    pub x: f32,
    /// yerinden oynattığı simgeler
    pub tutulan: Vec<String>,
    esya: Option<Esya>,
    zar: Zar,
    /// son oynadığı simge; üst üste aynısını seçmez
    son_simge: String,
    aday: Option<(Gosteri, Yer)>,
    /// adayın kareleri ne zamandır bekleniyor
    aday_bas: Option<Instant>,
    /// hangi limitin halkası ne kadar dolu
    pub halka: (usize, f32),
    halka_cizilen: (usize, f32),
    /// önünde durduğu sayı ya da işaret, arkasından taşmasın diye söner: (sayı sırası ya da 9 ağ, ne kadar)
    pub ortulen: (usize, f32),
    son_ort: Option<Instant>,
    /// tekme gelene kadar eski saat durur; tekme sırasında rakamlar ayrı parçalardır
    pub saat_dondu: Option<String>,
    pub saat_sakli: bool,
    rakamlar: Vec<SpriteVisual>,
    rakam_yeri: (f32, f32),
    soruldu: bool,
    son_firla: Option<Instant>,
    /// boş yandaki son sahne hangi yandaydı
    son_yan: Option<bool>,
    pub isik: Option<Isik>,
    sade: bool,
    /// en son ne zaman ilerledi
    son_adim: Option<Instant>,
}

/// Saatin ayrı ayrı oynayan parçaları: rakamlar tek tek, aralarındakiler ("PM" gibi) bütün hâlinde
fn saat_parcalari(y: &str) -> Vec<(usize, usize)> {
    let mut l: Vec<(usize, usize, bool)> = vec![];
    for (i, h) in y.char_indices() {
        let r = h.is_ascii_digit();
        match l.last_mut() { Some(x) if !r && !x.2 => x.1 = i + h.len_utf8(), _ => l.push((i, i + h.len_utf8(), r)) }
    }
    l.into_iter().map(|x| (x.0, x.1)).collect()
}
#[test]
fn saat_parcalanir() {
    let p = |y: &str| saat_parcalari(y).into_iter().map(|(a, b)| y[a..b].to_string()).collect::<Vec<_>>();
    assert_eq!(p("21:40"), ["2", "1", ":", "4", "0"]);
    assert_eq!(p("9:40 PM"), ["9", ":", "4", "0", " PM"]);
    assert_eq!(p("오후 9:40"), ["오후 ", "9", ":", "4", "0"]);
}

/// Haberi söyleyecek maskotun hâli
pub(super) enum Soz { Konusuyor, Geliyor, Olmaz }
/// Simgesi duran uygulamanın çeşidi
fn cesidi(o: &Oge) -> Option<Cesit> { tani(&o.kimlik, &o.ad, o.yollar.first().map(String::as_str)) }
/// Bu simgenin üstünde yapacağı şey
fn uygulama(o: &Oge) -> Option<Gosteri> { Gosteri::uygulama(cesidi(o)?) }
pub(super) fn bostaki_sn() -> u32 {
    // denemede başında kimse yokken de uyanık kalsın, uykusu ise istenince denensin
    if crate::olay::DENEME.load(std::sync::atomic::Ordering::Relaxed) { return if unsafe { FindWindowW(None, w!("uyku-deneme")) }.is_ok() { 200 } else { 0 }; }
    let mut i = LASTINPUTINFO { cbSize: size_of::<LASTINPUTINFO>() as u32, dwTime: 0 };
    unsafe { if !GetLastInputInfo(&mut i).as_bool() { return 0; } windows::Win32::System::SystemInformation::GetTickCount().wrapping_sub(i.dwTime) / 1000 }
}
fn vurus_saati(s: u16, d: u16, kalan: f32) -> (u16, u16) { let n = (s * 60 + d + u16::from(kalan < 0.4)) % 1440; (n / 60, n % 60) }
fn dakikaya() -> f32 { let t = unsafe { GetLocalTime() }; 60.0 - t.wSecond as f32 - t.wMilliseconds as f32 / 1000.0 }
fn v3_(x: f32, y: f32) -> windows_numerics::Vector3 { windows_numerics::Vector3 { X: x, Y: y, Z: 1.0 } }
/// Parçayı içinde durduğu yerden çıkarır; hiçbir yerde değilse bir şey yapmaz.
fn sok<T: Interface>(v: &T) -> Result<()> { let v: Visual = v.cast()?; if let Ok(p) = v.Parent() { p.Children()?.Remove(&v)?; } Ok(()) }
pub(super) fn hareketsiz() -> bool {
    let mut b = windows::core::BOOL(1);
    unsafe { let _ = SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, Some(&mut b as *mut _ as _), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0)); }
    !b.as_bool()
}

impl Oyun {
    /// Zemin değişti: Fitil sırasını yeniden alır
    pub fn onde_unut(&mut self) { self.onde = None; }
    pub fn yeni() -> Self { Self { halka: (0, 1.0), halka_cizilen: (0, 1.0), ..Default::default() } }
    pub fn halka_sakli(&self) -> bool { matches!(self.esya, Some(Esya::Halter { .. })) }
    pub fn ses_sakli(&self) -> bool { matches!(self.esya, Some(Esya::Ses { .. })) }
}

impl Cubuk {
    /// Bir Fitil biriminin ekrandaki boyu
    fn birim(&self) -> f32 { 1.4286 * self.s }
    pub(super) fn yuva_en(&self) -> f32 { self.oyun.f.as_ref().map_or(0.0, |f| self.px(MASKOTLAR[f.kim].2)) }

    /// Seçilen maskot; kareleri yoksa Fitil
    fn maskot(&self) -> usize { let m = self.ayar.maskot as usize; if olanlar().contains(&m) { m } else { 0 } }
    /// Ayara göre Fitil'i ve ışığı kurar ya da kaldırır; boyut ve tema değişince yeniden giydirir.
    pub(super) fn oyun_kur(&mut self) -> Result<()> {
        self.oyun.sade = hareketsiz();
        let ister = self.ayar.fitil > 0 && self.ad.is_none();
        let kim = self.maskot();
        if !ister || self.oyun.f.as_ref().is_some_and(|f| f.kim != kim) {
            self.fitil_birak()?;
            // bırakılan parça çubuktan da sökülür, yoksa resmi yerinde donup kalır
            if let Some(f) = self.oyun.f.take() { sok(f.kutu())?; }
            sayac(T_FITIL, 0);
        }
        if ister && self.oyun.f.is_none() {
            self.oyun.f = Fitil::yeni(&self.c, self.girdi, M_FITIL, kim);
            if self.oyun.f.is_none() { kayit("fitil.bin yok ya da okunamadi, Fitil gelmedi"); }
        }
        let (u, kod) = (self.birim(), tema().kod);
        self.fitil_birak()?;
        self.oyun.onde = None;
        if let Some(f) = &mut self.oyun.f { f.giydir(u, kod)?; sayac(T_FITIL, 33); }
        // ışık yalnız aşağı inen çubukta geçer
        if let Some(i) = self.oyun.isik.take() { i.sondur()?; sok(&i.kutu)?; }
        if self.ayar.isik && self.ayar.hal == 1 && !self.oyun.sade {
            let i = Isik::yeni(&self.c, self.s)?;
            self.kok.Children()?.InsertAbove(&i.kutu, self.zemin_ustu())?;
            self.oyun.isik = Some(i);
            sayac(T_ISIK, 1200);
        }
        Ok(())
    }
    /// Tuttuğu her şeyi yerine bırakır.
    fn fitil_birak(&mut self) -> Result<()> {
        self.simge_birak()?;
        (self.oyun.aday, self.oyun.aday_bas) = (None, None);
        self.oyun.halka.1 = 1.0;
        let ciz = self.oyun.saat_dondu.take().is_some() | self.oyun.saat_sakli | (self.oyun.halka_cizilen.1 != 1.0) | self.esya_birak()? | (self.oyun.ortulen.1 != 0.0);
        self.oyun.ortulen.1 = 0.0;
        self.rakam_bitir()?;
        if ciz && self.alt != 0 { self.oyun.halka_cizilen.1 = 1.0; self.sag_ciz()?; }
        Ok(())
    }
    fn simge_birak(&mut self) -> Result<()> {
        for k in self.oyun.tutulan.drain(..) {
            let Some(o) = self.ogeler.iter().find(|o| o.kimlik == k) else { continue };
            o.ic.SetOffset(v3(0.0, 0.0))?;
            o.ic.SetRotationAngle(0.0)?;
            o.ic.SetScale(v3_(1.0, 1.0))?;
        }
        Ok(())
    }
    fn simge_tut(&mut self, i: usize, t: &Tut) -> Result<()> {
        let (b, u) = (self.sb(), self.birim());
        let Some(o) = self.ogeler.get(i) else { return Ok(()) };
        let e = b * o.olcek;
        if !self.oyun.tutulan.contains(&o.kimlik) { let _ = o.ic.StopAnimation(&HSTRING::from("Offset")); self.oyun.tutulan.push(o.kimlik.clone()); }
        // küçük simge yerinde daha yüksekte durur, elinde ise aynı yüksekliktedir
        let y = t.y - self.simge_pay() / u * (t.y / 25.0).clamp(0.0, 1.0);
        o.ic.SetCenterPoint(v3(e / 2.0, if t.m { e / 2.0 } else { e }))?;
        o.ic.SetOffset(v3(t.x * u, -y * u))?;
        o.ic.SetRotationAngle(t.e)?;
        o.ic.SetScale(v3_((1.0 + 0.4 * t.q) * t.s, (1.0 - t.q) * t.s))
    }
    /// Fitil'in o karede dokunduğu simgeler
    fn simgeler_oynar(&mut self, klip: &str, yer: Option<&Yer>, s: &Sahne) -> Result<()> {
        let sira = |k: &str| self.ogeler.iter().position(|o| o.kimlik == *k);
        let bos = Tut::default();
        match yer {
            Some(Yer::Simge(k)) if (s.ik != bos || s.ik2 != bos) && klip != "domino" => {
                let Some(i) = sira(k) else { return Ok(()) };
                let mut t = s.ik;
                match klip {
                    "kilik" => t.x *= self.aralik(),
                    // iki simge üst üste: yandakinin yeri ve boyu simge boyuna göredir
                    "kule" => { t.x *= self.aralik(); t.y *= 1.0 + (self.sb() / (32.2 * self.birim()) - 1.0) * (-s.ik.x / ARALIK).clamp(0.0, 1.0); if i > 1 { self.simge_tut(i - 1, &s.ik2)?; } }
                    "miknatis" => if i + 1 < self.ogeler.len() { self.simge_tut(i + 1, &s.ik2)?; },
                    _ => {}
                }
                self.simge_tut(i, &t)
            }
            // dalga iki yana birer simge hoplatarak gider, uçlardan dönüp altındakini de atar
            Some(Yer::Simge(k)) if klip == "domino" => {
                let Some(i) = sira(k) else { return Ok(()) };
                let n = self.ogeler.len();
                let tepe = |f: f32| (f.clamp(0.0, 1.0) * std::f32::consts::PI).sin();
                for j in 1..n {
                    if j == i { continue; }
                    let (d, uc) = (i.abs_diff(j) as f32, if j < i { i - 1 } else { n - 1 - i } as f32);
                    let y = 8.0 * tepe((s.cam[0] * (uc + 1.4) - d + 0.2) / 1.5) + 11.0 * tepe((s.cam[1] * (uc + 1.4) - (uc + 1.0 - d) + 0.2) / 1.5);
                    self.simge_tut(j, &Tut { y, ..bos })?;
                }
                self.simge_tut(i, &s.ik)
            }
            Some(Yer::Once(k)) if !klip.is_empty() => {
                let Some(i) = sira(k) else { return Ok(()) };
                self.simge_tut(i, &s.ik)?;
                if klip == "gecit" { self.simge_tut(i + 1, &s.ik2)?; self.simge_tut(i + 2, &Tut { x: 2.5 * s.cam[0], e: 0.10 * s.cam[0], ..bos })?; }
                Ok(())
            }
            Some(Yer::Ara(k)) if s.ik != bos || s.ik2 != bos => {
                let Some(i) = sira(k) else { return Ok(()) };
                // ittiği simge yanındakini de iter
                for (bas, yon, t) in [(i as i32, -1, s.ik), (i as i32 + 1, 1, s.ik2)] {
                    let (mut x, mut j) = (t.x, bas);
                    while j >= 1 && (j as usize) < self.ogeler.len() {
                        self.simge_tut(j as usize, &if j == bas { Tut { x: x * yon as f32, ..t } } else { Tut { x: x * yon as f32, ..bos } })?;
                        x = (x - 5.6).max(0.0);
                        j += yon;
                    }
                }
                Ok(())
            }
            _ => self.simge_birak(),
        }
    }
    /// İki simgenin arası küçük simgede daha dardır: yürüyüşler ona göre kısalır.
    fn aralik(&self) -> f32 { (self.sb() + self.px(10.0)) / self.birim() / ARALIK }

    /// Çubuk gözden kaybolunca oyun yarıda kalmaz, baştan başlar.
    pub(super) fn oyun_kes(&mut self) -> Result<()> {
        if let Some(f) = &mut self.oyun.f { f.eve(); }
        self.fitil_birak()?;
        if let Some(i) = &self.oyun.isik { i.sondur()?; }
        Ok(())
    }

    fn yerin(&self, y: &Yer) -> f32 {
        let b = self.sb();
        match y {
            Yer::Yuva => self.yuva_x + self.px(MASKOTLAR[self.maskot()].3),
            Yer::Simge(k) => self.ogeler.iter().find(|o| o.kimlik == *k).map_or(self.yuva_x, |o| o.x + b * o.olcek / 2.0),
            Yer::Once(k) => self.ogeler.iter().find(|o| o.kimlik == *k).map_or(self.yuva_x, |o| o.x + b * o.olcek / 2.0 - ARALIK * self.birim()),
            Yer::Ara(k) => self.ogeler.iter().position(|o| o.kimlik == *k).filter(|i| i + 1 < self.ogeler.len()).map_or(self.yuva_x, |i| (self.ogeler[i].x + b * self.ogeler[i].olcek + self.ogeler[i + 1].x) / 2.0),
            Yer::Halka(i) => self.saat_x + self.halkalar.get(*i).map_or(0.0, |h| h.sayi),
            Yer::Halter => self.saat_x + self.halkalar.iter().take(2).map(|h| h.x).sum::<f32>() / 2.0,
            Yer::Ses => self.saat_x + self.ses_x + (21.5 * self.yazi_olcek()).round() + 16.0 * self.birim(),
            Yer::Baslat => self.ogeler.first().map_or(self.yuva_x, |o| o.x + b / 2.0 + 0.34 * b + 14.0 * self.birim()),
            Yer::Saat => self.saat_x + self.saat_yeri.0 - 29.0 * self.birim(),
            Yer::Rakam => self.saat_x + self.rakam_sag - 0.28 * self.saat_yeri.3,
            Yer::Serbest(x) | Yer::Bos(x) => *x,
        }
    }
    /// Adıyla anılan simge hâlâ çubuktaysa yeri
    fn olan_yer(&self, y: &Yer) -> Option<f32> {
        let var = match y {
            Yer::Simge(k) | Yer::Once(k) => self.ogeler.iter().any(|o| o.kimlik == *k),
            Yer::Ara(k) => self.ogeler.iter().position(|o| o.kimlik == *k).is_some_and(|i| i + 1 < self.ogeler.len()),
            _ => true,
        };
        var.then(|| self.yerin(y))
    }
    /// Uzayan çubukta simgelerin iki yanında boş kalan yerler
    fn bosluklar(&self) -> Vec<(f32, f32)> {
        let u = self.birim();
        let mon = (self.ana.right - self.ana.left) as f32;
        let ilk = self.ogeler.get(1).map_or(self.saat_x, |o| o.x);
        let son = self.ogeler.last().map_or(self.saat_x, |o| o.x + self.sb() * o.olcek);
        let mut l = vec![(self.yuva_x + 20.0 * u, ilk), (son, self.saat_x - self.px(19.0))];
        if self.yapisik { l.push((self.px(12.0), self.cubuk_x)); l.push((self.cubuk_x + self.cubuk_en, mon - self.px(12.0))); }
        l.into_iter().map(|(a, b)| (a + 16.0 * u, b - 16.0 * u)).filter(|(a, b)| b - a > 30.0 * u).collect()
    }
    /// Boydan boya çubukta simgelerin dışında kalan sol ve sağ yer
    fn yanlar(&self) -> [(f32, f32); 2] {
        let mon = (self.ana.right - self.ana.left) as f32;
        [(self.px(12.0), self.cubuk_x), (self.cubuk_x + self.cubuk_en, mon - self.px(12.0))]
    }
    /// Sahnenin oynayacağı yer: sırayla bir solda bir sağda, sığmıyorsa öbür yanda
    fn yan_yeri(&self, g: Gosteri, z: &mut Zar) -> Option<Yer> {
        let ((sol, sag), u) = (g.yanda()?, self.birim());
        if !self.yapisik || !self.oyun.f.as_ref()?.bilir(g) { return None; }
        let ilk = !self.oyun.son_yan.unwrap_or(z.at() < 0.5);
        [ilk, !ilk].into_iter().find_map(|sagda| {
            let (a, b) = self.yanlar()[usize::from(sagda)];
            let (a, b) = (a + sol * u, b - sag * u);
            // ne simgelere yapışır ne de ekranın ucuna koşar
            let t = z.arasi(0.15, 0.65);
            (b >= a).then(|| Yer::Serbest((a + (b - a) * if sagda { t } else { 1.0 - t }).round()))
        })
    }
    /// Çubuk kısaldı: yanda kalan maskot yuvasından yeniden çıkar.
    pub(super) fn yanda_kalma(&mut self) -> Result<()> {
        if self.yapisik { return Ok(()); }
        if self.oyun.aday.as_ref().is_some_and(|a| a.0.yanda().is_some()) { (self.oyun.aday, self.oyun.aday_bas) = (None, None); }
        let (x, u) = (self.oyun.x, self.birim());
        let disarida = x < self.cubuk_x + 10.0 * u || x > self.cubuk_x + self.cubuk_en - 10.0 * u;
        if !self.oyun.f.as_ref().is_some_and(|f| f.oynayan.is_some_and(|g| disarida || g.yanda().is_some())) { return Ok(()); }
        self.oyun_kes()?;
        if let Some(f) = &mut self.oyun.f { f.firla(); }
        sayac(T_FITIL, 15);
        Ok(())
    }
    /// Şu an yapılabilecek gösteriler. Hangi simgeyle, hangi limitle oynayacağı her seferinde rastgeledir.
    fn gosteriler(&mut self, elle: bool) -> Vec<(Gosteri, Yer)> {
        use Gosteri::*;
        let mut z = self.oyun.zar;
        let n = self.ogeler.len();
        let mut biri = |uyar: &dyn Fn(usize, &Oge) -> bool| {
            let l: Vec<&Oge> = self.ogeler.iter().enumerate().skip(1).filter(|(i, o)| uyar(*i, o)).map(|x| x.1).collect();
            let baska: Vec<&Oge> = l.iter().copied().filter(|o| o.kimlik != self.oyun.son_simge).collect();
            z.biri(if baska.is_empty() { &l } else { &baska }).map(|o| o.kimlik.clone())
        };
        let mut l = vec![(Selam, Yer::Yuva), (Pencere, Yer::Baslat)];
        for g in [Bak, Otur, Yapisti, Trambolin, Bumerang, Semsiye] { if let Some(k) = biri(&|_, _| true) { l.push((g, Yer::Simge(k))); } }
        if let Some(k) = biri(&|_, o| o.yuvarlak) { l.push((Kutuk, Yer::Simge(k))); }
        if let Some(k) = biri(&|i, _| i + 1 < n) { l.push((Kilik, Yer::Simge(k))); }
        if let Some(k) = biri(&|i, _| i > 1 && i + 2 < n).or_else(|| biri(&|i, _| i + 1 < n)) { l.push((Sandvic, Yer::Ara(k))); }
        if self.caliyor() && let Some(k) = biri(&|_, o| cesidi(o) == Some(Cesit::Muzik)).or_else(|| biri(&|_, _| true)) { l.push((Ritim, Yer::Simge(k))); }
        for g in [Miknatis, Garson] { if let Some(k) = biri(&|i, _| i + 1 < n) { l.push((g, Yer::Simge(k))); } }
        if let Some(k) = biri(&|i, _| i > 1) { l.push((Kule, Yer::Simge(k))); }
        if n > 5 && let Some(k) = biri(&|i, _| i > 2 && i + 2 < n) { l.push((Domino, Yer::Simge(k))); }
        if let Some(o) = self.ogeler.get(1) { if n > 3 { l.push((Yanma, Yer::Once(o.kimlik.clone()))); l.push((Gecit, Yer::Once(o.kimlik.clone()))); } }
        // tanıdığı uygulamaların üstünde onlara göre davranır; aynı çeşitten birkaç tane varsa biriyle
        let taninan: Vec<(Gosteri, &str)> = self.ogeler.iter().skip(1).filter_map(|o| Some((uygulama(o)?, o.kimlik.as_str()))).collect();
        for g in [Klasor, Sohbet, Muzik, Kol, Sekme, Ampul, Ozcekim, Kod, Misir, Kalem, Toplanti, Tamirci, Ressam, Okur, Hesap, Sikistir, Yonetmen, Koruma] { if let Some(k) = biri(&|_, o| taninan.iter().any(|t| *t == (g, o.kimlik.as_str()))) { l.push((g, Yer::Simge(k))); } }
        for g in [Hapsir, Inat, Nobet] { l.push((g, Yer::Yuva)); }
        let h = self.halkalar.len();
        if h > 0 { l.push((Kota, Yer::Halka((z.at() * h as f32) as usize % h))); }
        if h > 1 { l.push((Halter, Yer::Halter)); }
        if self.ayar.ses && !self.veri.ses.1 && self.veri.ses.0 >= 0.005 { l.push((Sus, Yer::Ses)); }
        // dakikanın değişmesine uzunca varsa sıraya girmez
        for (g, y) in [(Tekme, Yer::Saat), (Tut, Yer::Rakam)] { if (0.1..if elle { 6.0 } else { 25.0 }).contains(&self.saate_kalan(g)) { l.push((g, y)); } }
        // teleskopla kamp ateşi geceye yakışır
        let saat = unsafe { GetLocalTime() }.wHour;
        for g in [Koz, Yildiz, Golge] { if let Some(y) = self.yan_yeri(g, &mut z) { if g != Golge && !(6..20).contains(&saat) { l.push((g, y.clone())); } l.push((g, y)); } }
        let b = self.bosluklar();
        if let Some((p, q)) = z.biri(&b) { l.push((Gez, Yer::Serbest(z.arasi(*p, *q).round()))); }
        self.oyun.zar = z;
        // kareleri dosyada olmayan gösteri hiç sıraya girmez
        if let Some(f) = &self.oyun.f { l.retain(|x| f.bilir(x.0)); }
        l
    }
    fn caliyor(&self) -> bool { self.veri.sarki.as_ref().is_some_and(|s| s.2) }
    /// Sıradaki gösteri. Yarı yarıya tanıdığı bir uygulamaya özel olanı seçer; başka bir şey için
    /// tanıdığı bir simgeye çıkacaksa da yarı yarıya oraya göre davranır. Kalanı eskisi gibidir.
    fn gosteri_sec(&mut self, l: Vec<(Gosteri, Yer)>, hepsi: &[(Gosteri, Yer)], buyuk: bool, oyuncu: bool) -> Option<(Gosteri, Yer)> {
        let caliyor = self.caliyor();
        let ozel: Vec<Gosteri> = hepsi.iter().map(|x| x.0).filter(|g| g.uygulamali()).collect();
        let (a, b) = (self.oyun.zar.at(), self.oyun.zar.at());
        let f = self.oyun.f.as_mut()?;
        f.caliyor = caliyor;
        if buyuk && a < 0.45 {
            let g = if caliyor && ozel.contains(&Gosteri::Muzik) && f.dinlendi(Gosteri::Muzik, if oyuncu { 720 } else { 1200 }) { Some(Gosteri::Muzik) } else { f.uygulama_sec(&ozel, oyuncu) };
            if let Some(x) = hepsi.iter().find(|x| Some(x.0) == g) { return Some(x.clone()); }
        }
        let g = f.sec(&l.iter().map(|x| x.0).filter(|g| !g.uygulamali()).collect::<Vec<_>>(), oyuncu);
        let x = l.into_iter().find(|x| Some(x.0) == g)?;
        if let Yer::Simge(k) = &x.1 && matches!(x.0, Gosteri::Bak | Gosteri::Otur | Gosteri::Yapisti) && b < 0.5
            && let Some(g) = self.ogeler.iter().find(|o| o.kimlik == *k).and_then(uygulama)
            && self.oyun.f.as_ref().is_some_and(|f| f.bilir(g) && f.dinlendi(g, g.ara(oyuncu))) { return Some((g, x.1)); }
        Some(x)
    }
    /// Dakika değişirken orada olması için ne kadar sonra yola çıkmalı, sn
    fn saate_kalan(&self, g: Gosteri) -> f32 {
        let uz = self.yerin(&if g == Gosteri::Tut { Yer::Rakam } else { Yer::Saat }) - self.yuva_x;
        dakikaya() - self.oyun.f.as_ref().map_or(0.0, |f| f.saate_suresi(uz, g))
    }
    /// Fitil'e tıklanınca bir gösteri yapar; uyuyorsa uyanır.
    pub(super) fn fitile_dokun(&mut self) {
        let Some(f) = &mut self.oyun.f else { return };
        if f.uyuyor { return f.uyan(); }
        if !f.bosta() || self.oyun.aday.is_some() { return; }
        let l = self.gosteriler(true);
        self.oyun.aday = self.gosteri_sec(l.clone(), &l, true, true);
    }
    /// Manzarada olan bir şeye verdiği karşılık; son oynadığından bu yana en az `sn` saniye geçtiyse
    pub(super) fn fitil_karsilik(&mut self, g: Gosteri, sn: u64) {
        if self.oyun.aday.is_some() || !self.oyun.f.as_ref().is_some_and(|f| f.dinlendi(g, sn)) { return; }
        self.oyun.aday = self.gosteriler(false).into_iter().find(|x| x.0 == g);
    }
    pub(super) fn oyun_iste(&mut self, n: usize) -> Result<()> {
        use Gosteri::*;
        let g = match n { 1 => Bak, 2 | 19 => Kota, 3 => Tekme, 4 => Otur, 5 => Ritim, 6 => Selam, 7 => Sevin, 8 => return self.isik_gec(), 10 => Sandvic, 11 => Sus, 12 => Tut, 13 => Halter, 14 => Yapisti, 15 => Kutuk, 16 => Pencere, 17 => Kilik, 18 => Trambolin, 20 => Gez, 21 => Yanma, 22 => Garson, 23 => Miknatis, 24 => Kule, 25 => Bumerang, 26 => Semsiye, 27 => Domino, 28 => Gecit, 29 => Hapsir, 30 => Inat, 31 => Nobet,
            32 => Klasor, 33 => Sohbet, 34 => Muzik, 35 => Kol, 36 => Sekme, 37 => Ampul, 38 => Ozcekim, 39 => Kod, 40 => Misir, 41 => Kalem, 42 => Koz, 43 => Yildiz, 44 => Golge, 45 => Toplanti, 46 => Tamirci, 47 => Ressam, 48 => Okur, 49 => Hesap, 50 => Sikistir, 51 => Yonetmen, 52 => Koruma, 53 => Cagir, _ => { if let Some(f) = &mut self.oyun.f { f.uyu(); } return Ok(()) } };
        let l = self.gosteriler(true);
        let simge = l.iter().find(|x| x.0 == Bak).map_or(Yer::Yuva, |x| x.1.clone());
        let y = match g { Kota => Yer::Halka(usize::from(n == 19)), Tekme => Yer::Saat, Tut => Yer::Rakam, Ritim | Sevin | Cagir => simge,
            // çubukta o çeşitten uygulama yoksa denemek için herhangi bir simgede
            _ if g.uygulamali() => l.into_iter().find(|x| x.0 == g).map_or(simge, |x| x.1), _ => match l.into_iter().find(|x| x.0 == g) { Some(x) => x.1, None => { kayit(&format!("{g:?} su an yapilamaz")); return Ok(()) } } };
        self.oyun.aday = Some((g, y));
        Ok(())
    }
    /// Maskot haberini söylemek için simgenin tepesine çıkar. `basla` yanlışsa yeni yola çıkmaz, yalnız çıkmış olanı bekler.
    pub(super) fn haber_oyna(&mut self, g: Gosteri, kimlik: &str, basla: bool) -> Soz {
        if self.maskot_konusuyor() { return Soz::Konusuyor; }
        let fare = self.genis;
        let Some(f) = self.oyun.f.as_mut().filter(|_| !self.oyun.sade) else { return Soz::Olmaz };
        if f.oynayan == Some(g) { return Soz::Geliyor; }
        // sen dönünce uyanıyorsa gözünü açması beklenir
        if f.uyuyor && basla && !fare && bostaki_sn() < 3 { return Soz::Geliyor; }
        if !basla || fare || f.uyuyor || !f.bilir(g) { return Soz::Olmaz; }
        // elindeki işi bölmeden hızlıca bitirir
        if f.oynayan.is_some() { f.acele = true; }
        if self.oyun.aday.as_ref().is_none_or(|a| a.0 != g) { (self.oyun.aday, self.oyun.aday_bas) = (Some((g, Yer::Simge(kimlik.into()))), None); sayac(T_FITIL, 15); }
        Soz::Geliyor
    }
    /// Haberi eskidi ya da başka yoldan söylendi: daha yola çıkmadıysa çıkmaz, çıktıysa oyalanmaz.
    pub(super) fn haber_vazgec(&mut self) {
        let haber = |g: Gosteri| matches!(g, Gosteri::Sevin | Gosteri::Cagir);
        if self.oyun.aday.as_ref().is_some_and(|a| haber(a.0)) { (self.oyun.aday, self.oyun.aday_bas) = (None, None); }
        if let Some(f) = &mut self.oyun.f && f.oynayan.is_some_and(haber) { f.acele = true; }
    }
    /// Simgenin tepesinde, haberini söylüyor
    pub(super) fn maskot_konusuyor(&self) -> bool { self.oyun.f.as_ref().is_some_and(|f| matches!(f.oynayan, Some(Gosteri::Sevin | Gosteri::Cagir)) && matches!(f.klip(), "oturBas" | "sevin" | "selam")) }
    /// Fare yaklaşınca oyunu bölmez, toparlanıp yol verir.
    pub(super) fn fitil_fare(&mut self, x: f32) {
        let (ux, s) = (self.oyun.x, self.s);
        if let Some(f) = &mut self.oyun.f && f.oynayan.is_some() && *f.nerede() != Yer::Yuva && (x - ux).abs() < CEVRE * s { f.acele = true; }
    }

    pub(super) fn oyun_akar(&self) -> bool { !self.gizli && !self.oyun.sade && self.oyun.f.as_ref().is_some_and(|f| f.hazir() && f.canli() && !self.inik) }

    /// Çubuk iniyor ya da çıkıyor.
    pub(super) fn oyun_in_cik(&mut self, iniyor: bool) -> Result<()> {
        let gecti = |t: Option<Instant>, sn: u64| t.is_none_or(|t| t.elapsed().as_secs() > sn);
        if self.oyun.sade { return Ok(()); }
        if iniyor {
            return self.oyun_kes();
        }
        if gecti(self.oyun.son_firla, 90) && let Some(f) = &mut self.oyun.f && f.firla() { self.oyun.son_firla = Some(Instant::now()); }
        sayac(T_FITIL, 33);
        if self.oyun.isik.is_some() { sayac(T_ISIK, 260); }
        Ok(())
    }
    pub(super) fn oyun_bak(&mut self) {
        let sn = bostaki_sn();
        // sayacı ya da duruşunun kareleri herhangi bir nedenle eksik kaldıysa kendini toparlar
        if !self.gizli && !self.inik && let Some(f) = &mut self.oyun.f {
            f.tamamla();
            if !(f.uyuyor && sn > 900) && self.oyun.son_adim.is_none_or(|t| t.elapsed().as_secs() >= 2) { sayac(T_FITIL, 33); }
        }
        // Windows'ta hareketler kapatıldı ya da açıldı
        if self.oyun.f.is_some() && self.oyun.sade != hareketsiz() && let Err(e) = self.oyun_kur() { kayit(&format!("maskot yeniden kurulamadi: {e}")); }
        if self.gizli || self.inik || self.oyun.sade { return; }
        // çubuk kısaldıysa gezdiği yer artık dışarıda kalmış olabilir
        if self.oyun.f.as_ref().is_some_and(|f| f.oynayan == Some(Gosteri::Gez)) && let Err(e) = self.yanda_kalma() { kayit(&format!("maskot yuvasina donemedi: {e}")); }
        let ac = self.oyun.f.as_ref().is_some_and(|f| f.uyuyor);
        if let Some(f) = &mut self.oyun.f {
            f.topla();
            f.onceden();
            if sn >= 180 { f.uyu(); }
            if ac && sn < 3 { f.uyan(); sayac(T_FITIL, 33); }
        }
    }
    pub(super) fn fitil_geldi(&mut self) -> Result<()> {
        if let Some(f) = &mut self.oyun.f { f.geldi(&self.c)?; }
        sayac(T_FITIL, 15);
        Ok(())
    }

    fn siradaki_oyun(&mut self) {
        let Some(f) = &self.oyun.f else { return };
        if !f.bosta() || f.canli() { return; }
        if self.oyun.aday.is_none() {
            if self.genis || self.mesgul() || self.ayr.as_ref().is_some_and(|a| a.p.acik) { return; }
            let s = Instant::now();
            let kalan = f.gosteri.saturating_duration_since(s).as_secs();
            if kalan < 6 && !self.oyun.soruldu { self.oyun.soruldu = true; self.isci.iste(Is::Sarki); }
            let buyuk = f.gosteri <= s;
            if !buyuk && f.kucuk > s { return; }
            let hepsi = self.gosteriler(false);
            let oyuncu = self.ayar.fitil == 2;
            let yanda: Vec<_> = hepsi.iter().filter(|x| x.0.yanda().is_some()).cloned().collect();
            // boş yandaki sahnenin sırası geldiyse büyük gösterinin yerine o oynar
            let sahnede = buyuk && self.oyun.f.as_ref().unwrap().yanda <= s && !yanda.is_empty();
            let l: Vec<_> = if sahnede { yanda } else { hepsi.iter().filter(|x| x.0.kucuk() != buyuk && x.0.yanda().is_none()).cloned().collect() };
            self.oyun.aday = if sahnede { let g = self.oyun.f.as_mut().unwrap().sec(&l.iter().map(|x| x.0).collect::<Vec<_>>(), oyuncu); l.into_iter().find(|x| Some(x.0) == g) } else { self.gosteri_sec(l, &hepsi, buyuk, oyuncu) };
            let f = self.oyun.f.as_mut().unwrap();
            if sahnede { f.yanda_kur(oyuncu); }
            f.kucuk_kur(oyuncu);
            if buyuk { f.gosteri_kur(oyuncu); self.oyun.soruldu = false; }
        }
        let Some((g, y)) = self.oyun.aday.clone() else { return };
        let saatli = matches!(g, Gosteri::Tekme | Gosteri::Tut);
        if !self.oyun.f.as_mut().unwrap().hazirla(g, &y) {
            // kareleri gelmeyen gösteriden vazgeçer, öbürleri onu beklemesin
            if self.oyun.aday_bas.get_or_insert_with(Instant::now).elapsed().as_secs() > 12 { (self.oyun.aday, self.oyun.aday_bas) = (None, None); }
            return;
        }
        self.oyun.aday_bas = None;
        if saatli {
            // tam dakika değişirken vuracak anda yola çıkar
            let kal = self.saate_kalan(g);
            if kal > 0.0 { return; }
            if kal < -1.0 { self.oyun.aday = None; return; }
        }
        if self.oyun.f.as_mut().unwrap().basla(g, y.clone()) {
            self.oyun.aday = None;
            if let Yer::Serbest(x) = y && g.yanda().is_some() { self.oyun.son_yan = Some(x > self.cubuk_x); }
            if let Yer::Simge(k) | Yer::Ara(k) = y { self.oyun.son_simge = k; }
            if saatli { let t = unsafe { GetLocalTime() }; self.oyun.saat_dondu = Some(dil::saat(t.wHour, t.wMinute)); }
        }
    }

    /// Fitil'i bir kare ilerletir ve dokunduğu şeyleri yerine koyar.
    /// Bir çizim hatası maskotu ortada bırakmasın: elindekini bırakır, yuvasından yeniden başlar.
    pub(super) fn oyun_yurut(&mut self) {
        let Err(e) = self.oyun_adim() else { return };
        kayit(&format!("maskot adimi yarida kaldi: {e}"));
        self.oyun.onde = None;
        if let Err(e) = self.oyun_kes() { kayit(&format!("maskot toparlanamadi: {e}")); }
        sayac(T_FITIL, 1000);
    }
    fn oyun_adim(&mut self) -> Result<()> {
        if self.gizli || self.inik || self.alt == 0 { return Ok(()); }
        self.oyun.son_adim = Some(Instant::now());
        if !self.oyun.sade { self.siradaki_oyun(); }
        let Some(mut f) = self.oyun.f.take() else { return Ok(()) };
        if !f.hazir() { self.oyun.f = Some(f); return Ok(()); }
        // Windows'ta hareketler kapalıysa yuvasında kıpırdamadan durur
        if self.oyun.sade { f.eve(); }
        f.aralik = self.aralik();
        f.yerleri_tut(&|y| self.olan_yer(y));
        let r = f.adim(&|y| self.yerin(y), dakikaya());
        let (sahne, oynayan, vurdu, uyuyor, akar) = (f.sahne, f.oynayan, f.vurdu, f.uyuyor, f.canli());
        let (yer, klip) = (f.nerede().clone(), if oynayan.is_some() { f.klip().to_string() } else { String::new() });
        let yer = (!klip.is_empty()).then_some(yer);
        let (x, mut y) = match r { Ok(p) => p, Err(e) => { self.oyun.f = Some(f); return Err(e); } };
        let u = self.birim();
        self.oyun.x = x;
        // küçük simgenin tepesi alçaktadır, rakamın tepesi de öyle
        let tepe = match &yer {
            Some(Yer::Simge(_) | Yer::Ara(_) | Yer::Bos(_)) => TEPE - self.simge_pay() / u,
            Some(Yer::Rakam) => (self.px(50.0) - (self.saat_yeri.1 + self.saat_yeri.2) / 2.0 + 0.36 * self.saat_yeri.3) / u + 1.0,
            _ => TEPE,
        };
        if y > 0.0 { y *= tepe / TEPE; }
        let taban = self.px(150.0) + self.px(62.0);
        let r = f.koy(x, taban, y);
        self.oyun.f = Some(f);
        r?;
        // simgelerin arkasından geçer, boş yerde ve kendi gösterisinde öndedir
        let ilk = self.ogeler.get(1).map_or(0.0, |o| o.x) - 6.0 * self.birim();
        let on = sahne.on || x > self.saat_x - self.px(9.0) || x < ilk;
        let yeni = self.esya_bak(&klip, yer.as_ref())?;
        if self.oyun.onde != Some(on) || yeni {
            let l = self.kok.Children()?;
            let k = self.oyun.f.as_ref().unwrap().kutu();
            if let Ok(p) = k.Parent() { p.Children()?.Remove(k)?; }
            if on { l.InsertAtTop(k)?; } else { l.InsertAbove(k, self.zemin_ustu())?; }
            self.oyun.onde = Some(on);
            self.esya_sirala()?;
        }
        self.esya_oynar(&sahne, x, taban)?;
        self.simgeler_oynar(&klip, yer.as_ref(), &sahne)?;
        self.oyun.halka = match &yer { Some(Yer::Halka(i)) => (*i, sahne.halka), _ => (self.oyun.halka.0, 1.0) };
        let (a, b) = (self.oyun.halka, self.oyun.halka_cizilen);
        if (a.1 - b.1).abs() > 0.004 || (a.1 == 1.0) != (b.1 == 1.0) { self.oyun.halka_cizilen = a; self.sag_ciz()?; }
        // arkasında kalan yazı 160 ms'de söner, giderken geri gelir
        let kim = match self.oyun.esya { Some(Esya::Kart(..)) => match &yer { Some(Yer::Halka(i)) => Some(*i), _ => None }, Some(Esya::Halter { .. }) => Some(0), Some(Esya::Ses { .. }) => Some(9), _ => None };
        let dt = self.oyun.son_ort.replace(Instant::now()).map_or(0.0, |t| t.elapsed().as_secs_f32()).min(0.05);
        let (i, o) = self.oyun.ortulen;
        let yeni = match kim { Some(k) if o == 0.0 || k == i => (k, (o + dt / 0.16).min(1.0)), _ => (i, (o - dt / 0.16).max(0.0)) };
        if yeni.1 != o { self.oyun.ortulen = yeni; self.sag_ciz()?; }
        // bastığı rakam ayağının altında titrer
        if matches!(klip.as_str(), "tutBas" | "tutuyor") && let Some(s) = self.oyun.saat_dondu.clone() {
            if self.oyun.rakamlar.is_empty() { self.rakam_diz(&s)?; }
            let (rx, ry) = self.oyun.rakam_yeri;
            if let Some(v) = self.oyun.rakamlar.last() { v.SetOffset(v3(rx, ry - sahne.ik.y * u))?; }
        }
        if vurdu { self.saate_vur(oynayan == Some(Gosteri::Tut))?; }
        // vazgeçildiyse saat yine doğru dakikayı gösterir
        if !matches!(oynayan, Some(Gosteri::Tekme | Gosteri::Tut)) && self.oyun.saat_dondu.take().is_some() { self.rakam_bitir()?; self.sag_ciz()?; }
        if !akar && !self.oyun.sade { sayac(T_FITIL, if uyuyor { if bostaki_sn() > 900 { return Ok(()); } 66 } else { 33 }); }
        Ok(())
    }

    // ---------- gösterinin eşyaları ----------
    /// Oynayan klibin eşyasını kurar, bitenin eşyasını yerine koyar. Yeni kurulduysa doğru döner.
    fn esya_bak(&mut self, klip: &str, yer: Option<&Yer>) -> Result<bool> {
        // iki parçalı sahnenin ışığı arada sönmez
        let klip = if klip == "koz2" { "koz1" } else { klip };
        let ister = matches!(klip, "kota" | "halter" | "sus" | "pencere" | "koz1" | "yildiz" | "golge") || USTTE.contains(&klip);
        if self.oyun.esya.as_ref().map(|e| e.klip()) == ister.then_some(klip) { return Ok(false); }
        if self.esya_birak()? { self.sag_ciz()?; }
        if !ister { return Ok(false); }
        let e = match (klip, yer) {
            ("kota", _) => self.kart_yap()?,
            ("halter", _) if self.halkalar.len() > 1 => self.halter_yap()?,
            ("sus", _) => self.ses_yap()?,
            ("pencere", _) => self.camlar_yap()?,
            ("koz1", _) => self.kenar_yap("koz1")?,
            ("yildiz", _) => self.kenar_yap("yildiz")?,
            ("golge", _) => self.kenar_yap("golge")?,
            (_, Some(Yer::Simge(k))) => Esya::Ustte(k.clone(), USTTE.iter().find(|x| **x == klip).unwrap()),
            _ => return Ok(false),
        };
        self.oyun.esya = Some(e);
        if self.oyun.halka_sakli() || self.oyun.ses_sakli() { self.sag_ciz()?; }
        Ok(true)
    }
    /// Dönen: sağ bölüm yeniden çizilmeli mi?
    fn esya_birak(&mut self) -> Result<bool> {
        let Some(e) = self.oyun.esya.take() else { return Ok(false) };
        let at = |v: &Visual| -> Result<()> { if let Ok(p) = v.Parent() { p.Children()?.Remove(v)?; } Ok(()) };
        match &e {
            Esya::Kart(v, ..) => at(&v.cast()?)?,
            Esya::Kenar(k) => at(&k.kap.cast()?)?,
            Esya::Halter { kap, .. } | Esya::Ses { kap, .. } => { at(&kap.cast()?)?; return Ok(true); }
            Esya::Camlar(l) => { for v in l { at(&v.cast()?)?; } if let Some(o) = self.ogeler.first() { o.simge.SetOpacity(1.0)?; } self.g.ayrac[0].SetOpacity(1.0)?; }
            // simge kendi sırasına döner
            Esya::Ustte(k, _) => if let Some(i) = self.ogeler.iter().position(|o| o.kimlik == *k).filter(|i| *i > 0) {
                let (l, v) = (self.kok.Children()?, &self.ogeler[i].kutu);
                l.Remove(v)?;
                l.InsertAbove(v, &self.ogeler[i - 1].kutu)?;
            },
        }
        Ok(false)
    }
    /// Kart Fitil'in önünde, halterin demiri ve hoparlör arkasındadır.
    fn esya_sirala(&self) -> Result<()> {
        let (Some(e), Some(f), l) = (&self.oyun.esya, &self.oyun.f, self.kok.Children()?) else { return Ok(()) };
        let ayir = |v: &Visual| -> Result<()> { if let Ok(p) = v.Parent() { p.Children()?.Remove(v)?; } Ok(()) };
        match e {
            Esya::Kart(v, ..) => { ayir(&v.cast()?)?; l.InsertAbove(v, f.kutu()) }
            Esya::Halter { kap, .. } | Esya::Ses { kap, .. } => { ayir(&kap.cast()?)?; l.InsertBelow(kap, f.kutu()) }
            Esya::Ustte(k, _) => match self.ogeler.iter().find(|o| o.kimlik == *k) { Some(o) => { l.Remove(&o.kutu)?; l.InsertAtTop(&o.kutu) } None => Ok(()) },
            Esya::Kenar(k) => { ayir(&k.kap.cast()?)?; l.InsertAbove(&k.kap, self.zemin_ustu()) }
            Esya::Camlar(_) => Ok(()),
        }
    }
    fn esya_oynar(&self, s: &Sahne, x: f32, taban: f32) -> Result<()> {
        let (u, t) = (self.birim(), &s.ik);
        match &self.oyun.esya {
            Some(Esya::Kart(v, en, boy)) => {
                let (a, b) = (x + t.x * u - en / 2.0, taban - (34.0 + t.y) * u - boy / 2.0);
                // dururken yazısı net kalsın diye tam noktaya oturur
                let duruyor = t.e.abs() < 0.002 && (t.s - 1.0).abs() < 0.002;
                v.SetOffset(if duruyor { v3(a.round(), b.round()) } else { v3(a, b) })?;
                v.SetRotationAngle(if duruyor { 0.0 } else { t.e })?;
                v.SetScale(v3_(t.s, t.s))
            }
            Some(Esya::Kenar(k)) => match &self.oyun.f { Some(f) => k.oynat(f, s, x - s.x * u, taban, u), None => Ok(()) },
            Some(Esya::Halter { kap, cubuk, x, y }) => {
                kap.SetOffset(v3(x + t.x * u, y - t.y * u))?;
                kap.SetRotationAngle(t.e)?;
                cubuk.SetScale(v3_(s.ik2.s, 1.0))
            }
            Some(Esya::Ses { kap, sade, dalgali }) => {
                kap.SetScale(v3_(t.s, t.s))?;
                kap.SetRotationAngle(t.e)?;
                sade.SetOpacity((1.0 - s.dal).clamp(0.0, 1.0))?;
                dalgali.SetOpacity(s.dal.clamp(0.0, 1.0))
            }
            Some(Esya::Camlar(l)) => {
                let b = self.sb() / 32.2;
                for (i, v) in l.iter().enumerate() {
                    let c = s.cam[i];
                    v.SetOffset(v3(if i % 2 == 0 { -4.0 } else { 4.0 } * c * b, if i / 2 == 0 { -4.0 } else { 4.0 } * c * b))?;
                    v.SetScale(v3_(1.0 + 0.1 * c, 1.0 + 0.1 * c))?;
                }
                Ok(())
            }
            _ => Ok(()),
        }
    }
    /// Boş yandaki sahnenin arkasında kalanlar
    fn kenar_yap(&mut self, klip: &'static str) -> Result<Esya> {
        let (x, u) = (self.oyun.x, self.birim());
        let ust = self.g.serit.Offset()?.Y;
        let boy = self.px(150.0) + self.px(70.0) + self.alt_pay() - ust;
        let yan = self.yanlar()[usize::from(x > self.cubuk_x)];
        let taban = self.px(150.0) + self.px(62.0);
        let mon = (self.ana.right - self.ana.left) as f32;
        Ok(Esya::Kenar(Kenar::yeni(&self.c, klip, u, (ust, mon, boy), yan, x, taban, &mut self.oyun.zar)?))
    }
    /// Başının üstüne kaldırdığı %0 kartı
    fn kart_yap(&self) -> Result<Esya> {
        let u = self.birim();
        let (en, boy) = ((38.0 * u).round(), (18.0 * u).round());
        let b = self.c.bicim((14.0 * u).round(), 600, DWRITE_TEXT_ALIGNMENT_CENTER)?;
        let f = self.c.yuzey(en, boy, |dc| unsafe {
            dc.FillRoundedRectangle(&yuvar(dik(0.0, 0.0, en, boy), 4.5 * u), &dc.CreateSolidColorBrush(&renk(0xf1f1f2, 1.0), None)?);
            yaz(dc, &dil::yuzde(0), &b, dik(0.0, 0.0, en, boy - u.round()), renk(0x101012, 1.0))
        })?;
        let v = self.c.parca(&f.cast()?, 0.0, 0.0, en, boy)?;
        v.SetCenterPoint(v3(en / 2.0, boy / 2.0))?;
        Ok(Esya::Kart(v, en, boy))
    }
    /// İki limit halkası ve aralarına takılan demir
    fn halter_yap(&self) -> Result<Esya> {
        let (k, h) = (self.yazi_olcek(), self.px(46.0));
        let r = self.halka_yari();
        let (a, b) = (&self.halkalar[0], &self.halkalar[1]);
        let (orta, ust) = ((a.x + b.x) / 2.0, self.px(150.0) + self.px(12.0));
        let kap = self.c.comp.CreateContainerVisual()?;
        let kalin = (2.4 * k).round().max(2.0);
        let en = b.x - a.x - 2.0 * r;
        let cubuk = self.c.parca(&self.c.duz(tema().yazi, 1.0)?, -en / 2.0, -(kalin / 2.0).round(), en, kalin)?;
        cubuk.SetCenterPoint(v3(en / 2.0, kalin / 2.0))?;
        kap.Children()?.InsertAtTop(&cubuk)?;
        for l in [a, b] {
            // yerindeyken eskisiyle aynı noktalara düşer
            let n = (2.0 * r).ceil() + 6.0;
            let (sx, sy) = ((l.x - n / 2.0).floor(), (h / 2.0 - n / 2.0).floor());
            let f = self.c.yuzey(n, n, |dc| halka_ciz(dc, l, l.x - sx, h / 2.0 - sy, r, k, 1.0))?;
            kap.Children()?.InsertAtTop(&self.c.parca(&f.cast()?, sx - orta, sy - h / 2.0, n, n)?)?;
        }
        Ok(Esya::Halter { kap, cubuk, x: self.saat_x + orta, y: ust + h / 2.0 })
    }
    /// Hoparlör, dalgaları ayrı sönebilsin diye iki resimdir.
    fn ses_yap(&self) -> Result<Esya> {
        let (k, h) = (self.yazi_olcek(), self.px(46.0));
        let p = |v: f32| (v * k).round();
        let ikon = self.c.bicim_(p(17.0), 400, DWRITE_TEXT_ALIGNMENT_CENTER, 1)?;
        let en = p(33.0) - p(10.0);
        let kap = self.c.comp.CreateContainerVisual()?;
        let yap = |s: &str| -> Result<SpriteVisual> {
            let f = self.c.yuzey(en, h, |dc| yaz(dc, s, &ikon, dik(0.0, 0.0, en, h), murekkep()))?;
            let v = self.c.parca(&f.cast()?, 0.0, 0.0, en, h)?;
            kap.Children()?.InsertAtTop(&v)?;
            Ok(v)
        };
        let (sade, dalgali) = (yap("\u{E992}")?, yap(ses_simgesi(self.veri.ses.0, false))?);
        kap.SetOffset(v3(self.saat_x + self.ses_x + p(10.0), self.px(150.0) + self.px(12.0)))?;
        kap.SetCenterPoint(v3(en / 2.0, h / 2.0))?;
        Ok(Esya::Ses { kap, sade, dalgali })
    }
    /// Başlat işaretinin dört camı ayrı ayrı oynar.
    fn camlar_yap(&self) -> Result<Esya> {
        let (b, o) = (self.sb(), &self.ogeler[0]);
        let f = self.baslat_resmi()?;
        let mut l = vec![];
        for i in 0..4 {
            let v = self.c.parca(&f.cast()?, 0.0, 0.0, b, b)?;
            let y = (b / 2.0).round();
            let kirp = self.c.comp.CreateInsetClip()?;
            if i % 2 == 0 { kirp.SetRightInset(b - y)?; } else { kirp.SetLeftInset(y)?; }
            if i / 2 == 0 { kirp.SetBottomInset(b - y)?; } else { kirp.SetTopInset(y)?; }
            v.SetClip(&kirp)?;
            v.SetCenterPoint(v3(b * if i % 2 == 0 { 0.32 } else { 0.68 }, b * if i / 2 == 0 { 0.32 } else { 0.68 }))?;
            o.ic.Children()?.InsertAtTop(&v)?;
            l.push(v);
        }
        o.simge.SetOpacity(0.0)?;
        // önünde durduğu ince çizgi başının üstünden çıkmasın
        self.g.ayrac[0].SetOpacity(0.0)?;
        Ok(Esya::Camlar(l.try_into().unwrap()))
    }

    // ---------- saate dokunuş ----------
    /// Saatin tek bir rakamı, çubuktaki yerinde
    fn rakam(&self, yazi: &str, (i, son): (usize, usize)) -> Result<(SpriteVisual, f32, f32)> {
        let (_, y0, y1, boy) = self.saat_yeri;
        let bicim = self.c.bicim(boy, 600, DWRITE_TEXT_ALIGNMENT_LEADING)?;
        let (h, pay) = (y1 - y0, 6.0);
        let x = self.saat_x + self.saat_sag - self.c.olc(yazi, &bicim)? + self.c.olc(&yazi[..i], &bicim)?;
        let hs = &yazi[i..son];
        let en = self.c.olc(hs, &bicim)?.ceil() + 2.0 * pay;
        let f = self.c.yuzey(en, h, |dc| yaz(dc, hs, &bicim, dik(pay + x.fract(), 0.0, en + pay, h), murekkep()))?;
        let (x, y) = (x.trunc() - pay, self.px(150.0) + self.px(12.0) + y0);
        let v = self.c.parca(&f.cast()?, x, y, en, h)?;
        v.SetCenterPoint(v3(en / 2.0, h * 0.6))?;
        self.kok.Children()?.InsertAtTop(&v)?;
        Ok((v, x, y))
    }
    /// Saati, sonuncusu oynasın diye ayrı rakamlar hâlinde dizer.
    fn rakam_diz(&mut self, yazi: &str) -> Result<()> {
        self.oyun.saat_sakli = true;
        self.sag_ciz()?;
        // son rakam listenin sonunda durur, oynayan odur
        let son = yazi.rfind(|c: char| c.is_ascii_digit()).unwrap_or(0);
        let l = saat_parcalari(yazi);
        for i in l.iter().filter(|p| p.0 != son).chain(l.iter().filter(|p| p.0 == son)) { let (v, x, y) = self.rakam(yazi, *i)?; self.oyun.rakamlar.push(v); self.oyun.rakam_yeri = (x, y); }
        self.oyun.onde = None;
        Ok(())
    }
    /// Değişen rakam fırlar, yenisi yerine gelir, öbürleri sarsılır. `yukari`: elinden kaçan rakam Fitil'i de havaya atar.
    fn saate_vur(&mut self, yukari: bool) -> Result<()> {
        let eski = self.oyun.saat_dondu.take();
        self.rakam_bitir()?;
        let t = unsafe { GetLocalTime() };
        // ayak dakikadan birkaç milisaniye önce değse de yeni dakika fırlar
        let yeni = vurus_saati(t.wHour, t.wMinute, dakikaya());
        let yeni = dil::saat(yeni.0, yeni.1);
        let eski = eski.unwrap_or_else(|| yeni.clone());
        self.oyun.saat_sakli = true;
        self.sag_ciz()?;
        let (k, s) = (self.c.comp.clone(), self.s);
        let yaylan = k.CreateCubicBezierEasingFunction(v2(0.2, 0.7), v2(0.3, 1.0))?;
        for (yazi, eskisi) in [(&eski, true), (&yeni, false)] {
            for i in saat_parcalari(yazi) {
                let ayni = eski.get(i.0..i.1) == yeni.get(i.0..i.1);
                // aynı kalanlar bir kez çizilir
                if ayni && eskisi { continue; }
                let (v, x, y) = self.rakam(yazi, i)?;
                let yerler: Vec<(f32, f32, f32)> = if ayni { vec![(0.0, 0.0, 0.0), (0.07, 3.0, -0.6), (0.17, -1.8, 0.3), (0.29, 1.1, 0.0), (0.42, -0.5, 0.0), (0.56, 0.0, 0.0), (1.0, 0.0, 0.0)] }
                    else if eskisi && yukari { vec![(0.0, 0.0, 0.0), (0.14, 1.5, -26.0), (0.4, 5.0, -56.0), (0.62, 8.0, -62.0), (1.0, 9.0, -58.0)] }
                    else if yukari { vec![(0.0, 0.0, 13.0), (0.16, 0.0, 13.0), (0.34, 0.0, -5.0), (0.48, 0.0, 0.0), (0.58, 0.0, -1.8), (0.68, 0.0, 0.0), (1.0, 0.0, 0.0)] }
                    else if eskisi { vec![(0.0, 0.0, 0.0), (0.2, 6.0, -8.0), (0.36, 10.0, -7.0), (0.62, 15.0, 22.0), (1.0, 15.0, 30.0)] }
                    else { vec![(0.0, 0.0, -17.0), (0.2, 0.0, -17.0), (0.46, 0.0, 0.0), (0.58, 0.0, -4.2), (0.7, 0.0, 0.0), (0.77, 0.0, -1.1), (0.84, 0.0, 0.0), (1.0, 0.0, 0.0)] };
                let a = k.CreateVector3KeyFrameAnimation()?;
                for (t, dx, dy) in yerler { a.InsertKeyFrameWithEasingFunction(t, v3(x + dx * s, y + dy * s), &yaylan)?; }
                a.SetDuration(sure(780))?;
                v.StartAnimation(&HSTRING::from("Offset"), &a)?;
                if !ayni {
                    let a = k.CreateScalarKeyFrameAnimation()?;
                    let o = if eskisi { [(0.0, 1.0), (0.34, 1.0), (0.6, 0.0), (1.0, 0.0)] } else { [(0.0, 0.0), (0.2, 0.0), (0.32, 1.0), (1.0, 1.0)] };
                    for (t, o) in o { a.InsertKeyFrame(t, o)?; }
                    a.SetDuration(sure(780))?;
                    v.StartAnimation(&HSTRING::from("Opacity"), &a)?;
                }
                if !ayni && eskisi {
                    let a = k.CreateScalarKeyFrameAnimation()?;
                    a.InsertKeyFrame(0.0, 0.0)?;
                    a.InsertKeyFrameWithEasingFunction(0.6, 2.1, &k.CreateLinearEasingFunction()?)?;
                    a.SetDuration(sure(780))?;
                    v.StartAnimation(&HSTRING::from("RotationAngle"), &a)?;
                }
                self.oyun.rakamlar.push(v);
            }
        }
        // tekmeyi atan ayak rakamların önünde kalsın
        self.oyun.onde = None;
        sayac(T_RAKAM, 800);
        Ok(())
    }
    fn rakam_bitir(&mut self) -> Result<()> {
        for v in self.oyun.rakamlar.drain(..) { if let Ok(p) = v.Parent() { p.Children()?.Remove(&v)?; } }
        self.oyun.saat_sakli = false;
        Ok(())
    }
    pub(super) fn rakam_yerine(&mut self) -> Result<()> {
        if !self.oyun.saat_sakli { return Ok(()); }
        self.oyun.saat_sakli = false;
        self.sag_ciz()?;
        self.rakam_bitir()
    }

    // ---------- ışık ----------
    pub(super) fn isik_gec(&mut self) -> Result<()> {
        let Some(mut i) = self.oyun.isik.take() else { return Ok(()) };
        let gorunur = !self.inik && !self.gizli && !self.genis && !self.kayan;
        let mut ms = 0;
        if gorunur {
            let x = if self.oyun.f.is_some() { self.oyun.x - self.cubuk_x } else { self.cubuk_en / 2.0 };
            ms = i.gec(&self.c, (self.cubuk_x, self.px(150.0), self.cubuk_en, self.px(70.0)), 33.0 * self.ayar.kose as f32 / 100.0 * self.s, x, self.s)?;
        }
        self.oyun.isik = Some(i);
        // her seferinde başka aralıkla: 35 ile 60 sn arası
        let ara = 35_000 + (dakikaya() * 1000.0) as u32 % 25_000;
        sayac(T_ISIK, if gorunur { ms + ara } else { 2500 });
        Ok(())
    }
    pub(super) fn isik_sondur(&self) -> Result<()> { if let Some(i) = &self.oyun.isik { i.sondur()?; } Ok(()) }
}

#[test]
fn tekme_saati() {
    assert_eq!((vurus_saati(13, 30, 0.02), vurus_saati(13, 31, 59.99), vurus_saati(13, 30, 5.0)), ((13, 31), (13, 31), (13, 30)));
    assert_eq!((vurus_saati(13, 59, 0.02), vurus_saati(23, 59, 0.02)), ((14, 0), (0, 0)));
}
