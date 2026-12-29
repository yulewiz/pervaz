// Ajan habercisi: Claude işini bitirince ya da cevap bekleyince maskot simgesine çıkar, yanında küçük bir balon açılır.
// Maskot kapalıysa, uyuyorsa ya da meşgulse balon simgenin üstünde açılır. Simgedeki işaret Claude açılana kadar durur.
use crate::dil;
use super::oyun::{Soz, bostaki_sn};
use super::*;
use crate::ajan::{self, Haber, Ne, Olan};
use crate::fitil::Gosteri;
use std::collections::VecDeque;
use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;
use windows::Win32::Graphics::Direct2D::Common::*;

/// Kimin söylediği bilinmeyen çağrı: Claude'un penceresi yanıp söndü ama oturumlarda bir değişiklik olmadı
const PENCERE: u32 = 0;
/// Balon bu kadar durur
const DURUS: Duration = Duration::from_millis(6200);
const EN_AZ: Duration = Duration::from_millis(4500);
/// Bundan az duran balon okunmamış sayılır
const OKUMA: Duration = Duration::from_millis(2500);

enum Icerik { Claude(u32), Soru(kalan::Soru) }
struct Kart { icerik: Icerik, v: SpriteVisual, en: f32, boy: f32, /** maskotun yanında mı, simgenin üstünde mi */ yanda: bool, /** maskotun soluna açıldı */ solda: bool, acildi: Instant, bitis: Instant, yer: RECT }

impl Kart {
    fn no(&self) -> Option<u32> { match self.icerik { Icerik::Claude(n) => Some(n), _ => None } }
}

#[derive(Default)]
pub struct Haberci {
    al: Option<Receiver<Vec<Olan>>>,
    /// Claude daha açılmadan gelenler
    okunmamis: Vec<Haber>,
    /// balonu daha açılmayanlar
    sira: VecDeque<u32>,
    /// baştaki haberin söylenmeye başladığı an
    bas: Option<Instant>,
    kart: Option<Kart>,
    /// sönmekte olan balon
    giden: Option<(SpriteVisual, Instant)>,
    /// başında kimse yokken söylenenler, dönünce bir kez daha söylenir
    donunce: Vec<u32>,
    /// son haberin geldiği an
    son: Option<Instant>,
    /// Claude'un penceresi yanıp sönmeye başladı, nedeni daha bilinmiyor
    isik: Option<Instant>,
    /// balonun tıklamasını alan pencere
    pencere: Option<HWND>,
}
impl Haberci {
    pub fn soru_var(&self) -> bool { matches!(self.kart.as_ref().map(|k| &k.icerik), Some(Icerik::Soru(_))) }
    pub fn dolu(&self) -> bool { self.kart_var() || self.giden.is_some() || !self.sira.is_empty() }
    pub fn kart_var(&self) -> bool { self.kart.is_some() }
    pub fn okunmamis(&self) -> bool { !self.okunmamis.is_empty() }
    /// Cevap bekleyen varsa simgedeki işaret ona göredir
    pub fn bekleyen(&self) -> bool { self.okunmamis.iter().any(|h| h.ne != Ne::Bitti) }
}
fn sozu(n: Ne) -> &'static str { match n { Ne::Bitti => dil::c("Claude bitirdi"), Ne::Cevap => dil::c("Claude cevap bekliyor"), Ne::Izin => dil::c("Claude izin bekliyor"), Ne::Cagiriyor => dil::c("Claude seni çağırıyor") } }

impl Cubuk {
    /// Ayara göre izlemeye başlar ya da bırakır. Yalnız ana ekranın çubuğu haber verir.
    pub(super) fn haber_kur(&mut self) -> Result<()> {
        if self.ad.is_some() { return Ok(()); }
        if !self.ayar.haber { ajan::dur(); self.haber.al = None; self.haber.isik = None; return self.haber_okundu(); }
        if self.haber.al.is_some() { return Ok(()); }
        let (ver, al) = channel();
        let h = self.girdi.0 as usize;
        // denemede gerçek oturumlara bakılmaz, haber elle verilir
        if !olay::DENEME.load(std::sync::atomic::Ordering::Relaxed) {
            ajan::izle(move |l| { let _ = ver.send(l); unsafe { let _ = PostMessageW(Some(HWND(h as _)), M_AJAN, WPARAM(0), LPARAM(0)); } });
        }
        self.haber.al = Some(al);
        Ok(())
    }
    pub(super) fn olan(&mut self, o: Olan) -> Result<()> {
        let h = &mut self.haber;
        let no = match &o { Olan::Haber(x) => x.no, Olan::Gecti(no) => *no };
        // asıl haber gelince nedeni bilinmeyen çağrı da onunla birleşir
        let gider = |n: u32| n == no || (n == PENCERE && matches!(o, Olan::Haber(_)));
        if matches!(o, Olan::Haber(_)) { (h.isik, h.son) = (None, Some(Instant::now())); }
        h.okunmamis.retain(|x| !gider(x.no));
        h.donunce.retain(|x| !gider(*x));
        // söylenmek üzere olan haber düştüyse maskot boşuna yola çıkmaz
        let bastaki = h.sira.front().is_some_and(|n| gider(*n));
        h.sira.retain(|x| !gider(*x));
        if bastaki { h.bas = None; }
        let acik = h.kart.as_ref().and_then(Kart::no).is_some_and(gider);
        if bastaki { self.haber_vazgec(); }
        if acik { self.kart_kapat()?; }
        // Claude zaten önündeyse söylenecek bir şey yoktur
        if let Olan::Haber(x) = o && !self.claude_onde() {
            // cevap bekleyen, bitenlerin önüne geçer
            let h = &mut self.haber;
            let i = if x.ne == Ne::Bitti { h.sira.len() } else { h.sira.iter().position(|n| h.okunmamis.iter().any(|o| o.no == *n && o.ne == Ne::Bitti)).unwrap_or(h.sira.len()) };
            h.sira.insert(i, no);
            h.okunmamis.push(x);
            if i == 0 { h.bas = None; }
        }
        self.haber_rozet()
    }
    /// Pencere yanıp söndü. Nedeni birazdan oturumlardan anlaşılır; anlaşılmazsa yalnız çağırdığı söylenir.
    pub(super) fn claude_yandi(&mut self) {
        let acik = self.haber.al.is_some() || olay::DENEME.load(std::sync::atomic::Ordering::Relaxed);
        // az önce söylenen haberin kendi yanıp sönmesi yeni bir çağrı sayılmaz
        if acik && !self.haber.bekleyen() && self.haber.son.is_none_or(|t| t.elapsed().as_secs() >= 20) { self.haber.isik.get_or_insert(Instant::now()); }
    }
    fn claude_simgesi(&self) -> Option<usize> { self.ogeler.iter().position(|o| o.kimlik == CLAUDE) }
    fn claude_onde(&self) -> bool { !olay::DENEME.load(std::sync::atomic::Ordering::Relaxed) && self.claude_simgesi().is_some_and(|i| self.ogeler[i].pencereler.contains(&self.onde)) }
    /// Simgenin işareti habere uyar
    fn haber_rozet(&mut self) -> Result<()> {
        let Some(i) = self.claude_simgesi() else { return Ok(()) };
        if let Some(r) = self.ogeler[i].rozet.take() { self.ogeler[i].ic.Children()?.Remove(&r)?; }
        if self.haber.okunmamis() { self.rozet_koy(i)?; }
        Ok(())
    }
    /// Claude açıldı: söylenecek bir şey kalmadı.
    pub(super) fn haber_okundu(&mut self) -> Result<()> {
        if !self.haber.okunmamis() && self.haber.isik.is_none() && self.haber.kart.as_ref().and_then(Kart::no).is_none() { return Ok(()); }
        let h = &mut self.haber;
        (h.isik, h.bas) = (None, None);
        h.okunmamis.clear(); h.sira.clear(); h.donunce.clear();
        self.haber_vazgec();
        if !self.haber.soru_var() { self.kart_kapat()?; }
        self.haber_rozet()
    }
    pub(super) fn haber_tik(&mut self, p: (f32, f32)) -> Result<()> {
        let Some(k) = &self.haber.kart else { return Ok(()) };
        if let Icerik::Soru(s) = &k.icerik {
            let Some(ac) = s.sec(p, self.ekran) else { return Ok(()) };
            if ac { self.kalan_ac(&s.duzen); }
            return self.kart_kapat();
        }
        self.haber_okundu()?;
        match self.claude_simgesi().filter(|i| !self.ogeler[*i].pencereler.is_empty()) { Some(i) => self.one_al(i), None => pen::baslat(CLAUDE) }
        Ok(())
    }
    /// Fare balonun üstündeyken kapanmaz
    pub(super) fn haber_fare(&mut self, p: Option<(f32, f32)>) -> Result<()> {
        let Some(k) = &mut self.haber.kart else { return Ok(()) };
        match &mut k.icerik {
            Icerik::Soru(s) => s.fare(&self.c, &k.v, self.ekran, p)?,
            _ if p.is_some() => k.bitis = k.bitis.max(Instant::now() + Duration::from_millis(1800)),
            _ => {}
        }
        Ok(())
    }

    /// Sıradaki haberi söyler, süresi dolan balonu kapatır. Saniyede bir, iş varken daha sık çağrılır.
    pub(super) fn haber_bak(&mut self) -> Result<()> {
        let l: Vec<Olan> = self.haber.al.iter().flat_map(|a| a.try_iter().flatten()).collect();
        for o in l { self.olan(o)?; }
        let s = Instant::now();
        if self.haber.giden.as_ref().is_some_and(|g| s > g.1) && let Some((v, _)) = self.haber.giden.take() { sok_(&v)?; }
        if self.haber.isik.is_some_and(|t| t.elapsed().as_secs() >= 4) { self.olan(Olan::Haber(Haber { no: PENCERE, ne: Ne::Cagiriyor, ad: String::new() }))?; }
        if self.haber.okunmamis() && self.claude_onde() { return self.haber_okundu(); }
        let engel = self.gizli || self.mesgul() || self.gez.is_some();
        let konusuyor = self.maskot_konusuyor();
        if let Some(k) = &mut self.haber.kart {
            // maskot erken indiyse balon da çok kalmaz
            if k.yanda && !konusuyor { k.bitis = k.bitis.min((k.acildi + EN_AZ).max(s + Duration::from_millis(250))); }
            let ustunde = matches!(&k.icerik, Icerik::Soru(a) if a.ustunde);
            if engel || self.inik { self.kart_kes()?; } else if s > k.bitis && !ustunde { self.kart_kapat()?; }
        }
        if self.haber.kart.is_none() && bostaki_sn() < 3 {
            for n in std::mem::take(&mut self.haber.donunce) { if !self.haber.sira.contains(&n) { self.haber.sira.push_back(n); } }
        }
        if self.haber.kart.is_none() && !engel && !self.haber.sira.is_empty() { self.haber_soyle(s)?; }
        self.kalan_bak()?;
        let h = &self.haber;
        let suruyor = h.kart.is_some() || (!engel && !h.sira.is_empty());
        if suruyor {
            // inen çubuk söz bitene kadar yukarıda kalır
            if self.ortulu { let en_az = s + Duration::from_millis(1400); self.cikar = Some(self.cikar.map_or(en_az, |t| t.max(en_az))); if self.inik { self.in_cik()?; } }
            sayac(T_HABER, 90);
        } else if h.giden.is_some() { sayac(T_HABER, 90); }
        Ok(())
    }
    fn haber_soyle(&mut self, s: Instant) -> Result<()> {
        let Some(h) = self.haber.sira.front().and_then(|n| self.haber.okunmamis.iter().find(|h| h.no == *n)).cloned() else { self.haber.sira.pop_front(); return Ok(()) };
        // aşağıdaki çubuk önce çıkar
        if self.inik { return Ok(()); }
        let gecen = s - *self.haber.bas.get_or_insert(s);
        // fare çubuktayken araya girmez ama orada unutulduysa da susmaz
        if (self.genis && gecen.as_secs() < 5) || pen::tam_ekran(self.ana, self.mon) { return Ok(()); }
        let g = if h.ne == Ne::Bitti { Gosteri::Sevin } else { Gosteri::Cagir };
        let soz = if self.claude_simgesi().is_none() { Soz::Olmaz } else { self.haber_oyna(g, CLAUDE, gecen.as_secs() < 5) };
        match soz {
            Soz::Geliyor if gecen.as_secs() < 14 => return Ok(()),
            Soz::Konusuyor => self.kart_ac(&h, true)?,
            _ => { self.haber_vazgec(); self.kart_ac(&h, false)?; }
        }
        self.haber.sira.pop_front();
        self.haber.bas = None;
        if bostaki_sn() >= 60 { self.haber.donunce.push(h.no); }
        Ok(())
    }

    // ---------- balon ----------
    fn kart_ac(&mut self, h: &Haber, yanda: bool) -> Result<()> {
        self.kart_kapat()?;
        self.etiket_kaldir()?;
        let e = self.ekran;
        let (en, boy) = balon_boyu(&self.c, h, e)?;
        let solda = yanda && self.haber_orta() + self.haber_ara() + en + 8.0 * e > (self.ana.right - self.ana.left) as f32;
        let kuyruk = if !yanda { Kuyruk::Alt } else if solda { Kuyruk::Sag } else { Kuyruk::Sol };
        let pay = (PAY * e).round();
        let (te, tb) = (en + 2.0 * pay, boy + 2.0 * pay);
        let f = self.c.yuzey(te, tb, |dc| balon_ciz(&self.c, dc, h, e, (en, boy), kuyruk))?;
        self.kart_goster(Icerik::Claude(h.no), (en, boy), kuyruk, f)
    }
    pub(super) fn soru_goster(&mut self, soru: kalan::Soru) -> Result<()> {
        self.etiket_kaldir()?;
        let f = soru.firca(&self.c, self.ekran)?;
        self.kart_goster(Icerik::Soru(soru), kalan::boyut(self.ekran), Kuyruk::Alt, f)
    }
    fn kart_goster(&mut self, icerik: Icerik, (en, boy): (f32, f32), kuyruk: Kuyruk, f: CompositionSurfaceBrush) -> Result<()> {
        let pay = (PAY * self.ekran).round();
        let v = self.c.parca(&f.cast()?, 0.0, 0.0, en + 2.0 * pay, boy + 2.0 * pay)?;
        // kuyruğunun ucundan büyüyerek açılır
        v.SetCenterPoint(match kuyruk { Kuyruk::Sol => v3(pay, pay + boy * 0.72), Kuyruk::Sag => v3(pay + en, pay + boy * 0.72), Kuyruk::Alt => v3(pay + en / 2.0, pay + boy) })?;
        self.kok.Children()?.InsertAtTop(&v)?;
        let k = &self.c.comp;
        let yay = k.CreateCubicBezierEasingFunction(v2(0.2, 0.9), v2(0.25, 1.12))?;
        let a = k.CreateVector3KeyFrameAnimation()?;
        a.InsertKeyFrame(0.0, Vector3 { X: 0.6, Y: 0.6, Z: 1.0 })?;
        a.InsertKeyFrameWithEasingFunction(1.0, Vector3 { X: 1.0, Y: 1.0, Z: 1.0 }, &yay)?;
        a.SetDuration(sure(if oyun::hareketsiz() { 1 } else { 260 }))?;
        v.StartAnimation(&HSTRING::from("Scale"), &a)?;
        let a = k.CreateScalarKeyFrameAnimation()?;
        a.InsertKeyFrame(0.0, 0.0)?;
        a.InsertKeyFrame(1.0, 1.0)?;
        a.SetDuration(sure(140))?;
        v.StartAnimation(&HSTRING::from("Opacity"), &a)?;
        let s = Instant::now();
        let sure = if matches!(icerik, Icerik::Soru(_)) { Duration::from_secs(20) } else { DURUS };
        self.haber.kart = Some(Kart { icerik, v, en, boy, yanda: kuyruk != Kuyruk::Alt, solda: kuyruk == Kuyruk::Sag, acildi: s, bitis: s + sure, yer: RECT::default() });
        if let Err(e) = self.kart_yerles() { self.kart_kapat()?; return Err(e); }
        Ok(())
    }
    /// Claude simgesinin ortası; simgesi çubukta yoksa maskotun yuvası
    fn haber_orta(&self) -> f32 { self.claude_simgesi().map_or(self.yuva_x, |i| self.ogeler[i].x + self.sb() * self.ogeler[i].olcek / 2.0) }
    /// Maskotun ortasından balona kadar
    fn haber_ara(&self) -> f32 { self.px(36.0) + 7.0 * self.ekran }
    pub(super) fn kart_yerles(&mut self) -> Result<()> {
        if !self.haber.kart_var() { return Ok(()); }
        let orta = if !self.haber.soru_var() { self.haber_orta() }
            else if self.yuva_en() > 0.0 { self.yuva_x } else { self.cubuk_x + self.cubuk_en / 2.0 };
        let (ara, pay, e) = (self.haber_ara(), (PAY * self.ekran).round(), self.ekran);
        let (cubuk, mon) = (self.px(150.0), (self.ana.right - self.ana.left) as f32);
        let Some(k) = &mut self.haber.kart else { return Ok(()) };
        let x = if !k.yanda { orta - k.en / 2.0 } else if k.solda { orta - ara - k.en } else { orta + ara };
        let x = x.clamp(6.0 * e, (mon - k.en - 6.0 * e).max(6.0 * e)).round();
        let y = (cubuk - k.boy - if k.yanda { 6.0 * e } else { 13.0 * e }).round();
        k.v.SetOffset(v3(x - pay, y - pay))?;
        let (sol, ust) = (self.ana.left + x as i32, self.alt - self.px(70.0) as i32 - self.px(150.0) as i32 + y as i32);
        let yer = RECT { left: sol, top: ust, right: sol + k_en(&self.haber), bottom: ust + k_boy(&self.haber) };
        if self.haber.kart.as_ref().is_some_and(|k| k.yer == yer) { return Ok(()); }
        if let Some(k) = &mut self.haber.kart { k.yer = yer; }
        let h = match self.haber.pencere {
            Some(h) => h,
            None => {
                let h = pencere_ac(w!("PervazHaber"), Some(olay::haber_proc), WS_EX_LAYERED | WS_EX_NOACTIVATE)?;
                unsafe { SetLayeredWindowAttributes(h, COLORREF(0), 1, LWA_ALPHA)?; }
                self.haber.pencere = Some(h);
                h
            }
        };
        unsafe { SetWindowPos(h, Some(HWND_TOPMOST), yer.left, yer.top, yer.right - yer.left, yer.bottom - yer.top, SWP_NOACTIVATE | SWP_SHOWWINDOW) }
    }
    pub(super) fn kart_kapat(&mut self) -> Result<()> {
        let Some(k) = self.haber.kart.take() else { return Ok(()) };
        if matches!(k.icerik, Icerik::Soru(_)) { self.kalan_liste(); }
        if let Some(h) = self.haber.pencere { unsafe { let _ = ShowWindow(h, SW_HIDE); } }
        if let Some((v, _)) = self.haber.giden.take() { sok_(&v)?; }
        let a = self.c.comp.CreateScalarKeyFrameAnimation()?;
        a.InsertKeyFrame(1.0, 0.0)?;
        a.SetDuration(sure(150))?;
        k.v.StartAnimation(&HSTRING::from("Opacity"), &a)?;
        self.haber.giden = Some((k.v, Instant::now() + Duration::from_millis(190)));
        sayac(T_HABER, 200);
        Ok(())
    }
    /// Araya menü, tam ekran ya da çubuğun baştan çizilmesi girdi: yeni açılmış balon okunmamıştır, sonra yeniden söylenir.
    pub(super) fn kart_kes(&mut self) -> Result<()> {
        let kisa = self.haber.kart.as_ref().is_some_and(|k| k.acildi.elapsed() < OKUMA);
        if kisa && let Some(Kart { icerik: Icerik::Soru(s), .. }) = &mut self.haber.kart { let d = std::mem::take(&mut s.duzen); self.kalan.geri(d); }
        let h = &mut self.haber;
        if let Some(n) = h.kart.as_ref().filter(|k| k.acildi.elapsed() < OKUMA).and_then(Kart::no)
            && h.okunmamis.iter().any(|x| x.no == n) { h.sira.push_front(n); h.bas = None; }
        self.kart_kapat()
    }
    /// Yalnız deneme: 1 biten, 2 cevap, 3 izin bekleyen, 4 haberi geçen, 5 pencerenin yanıp sönmesi
    pub(super) fn haber_dene(&mut self, n: usize) -> Result<()> {
        let h = |no, ne, ad: &str| Olan::Haber(Haber { no, ne, ad: ad.into() });
        match n {
            1 => self.olan(h(11, Ne::Bitti, "Örnek oturum"))?,
            2 => self.olan(h(12, Ne::Cevap, "Ana sayfanın tasarımını baştan yapma ve bütün ekranlarda deneme"))?,
            3 => self.olan(h(13, Ne::Izin, "Örnek oturum"))?,
            4 => self.olan(Olan::Gecti(11))?,
            _ => self.claude_yandi(),
        }
        self.haber_bak()
    }
}
pub(super) const PAY: f32 = 16.0;
fn k_en(h: &Haberci) -> i32 { h.kart.as_ref().map_or(0, |k| k.en as i32) }
fn k_boy(h: &Haberci) -> i32 { h.kart.as_ref().map_or(0, |k| k.boy as i32) }
fn sok_(v: &SpriteVisual) -> Result<()> { if let Ok(p) = v.Parent() { p.Children()?.Remove(v)?; } Ok(()) }

/// Balonun yazıya göre eni ve boyu, nokta
fn balon_boyu(c: &Cizer, h: &Haber, e: f32) -> Result<(f32, f32)> {
    let ad = if h.ad.is_empty() { 0.0 } else { c.olc(&h.ad, &c.bicim(12.0 * e, 400, DWRITE_TEXT_ALIGNMENT_LEADING)?)?.min(230.0 * e) };
    let en = c.olc(sozu(h.ne), &c.bicim(13.0 * e, 600, DWRITE_TEXT_ALIGNMENT_LEADING)?)?.max(ad).ceil() + 2.0;
    Ok((en + (26.0 * e).round(), (if h.ad.is_empty() { 30.0 } else { 45.0 } * e).round()))
}
pub(super) fn soru_zemini(dc: &ID2D1DeviceContext, e: f32) -> Result<()> {
    balon_zemini(dc, e, kalan::boyut(e), Kuyruk::Alt)
}
/// Balon, çevresinde gölgesine ve kuyruğuna yer bırakılarak çizilir
fn balon_zemini(dc: &ID2D1DeviceContext, e: f32, (en, boy): (f32, f32), kuyruk: Kuyruk) -> Result<()> {
    let px = |x: f32| (x * e).round();
    let pay = px(PAY);
    unsafe {
        let yol = balon(dc, dik(pay + 0.5, pay + 0.5, pay + en - 0.5, pay + boy - 0.5), px(12.0), px(7.0), kuyruk)?;
        // gölge dışa doğru azalarak söner; kuyruğun ucunda da yuvarlak kalır
        let uc = dc.GetFactory()?.CreateStrokeStyle(&D2D1_STROKE_STYLE_PROPERTIES { lineJoin: D2D1_LINE_JOIN_ROUND, ..Default::default() }, None)?;
        let f = dc.CreateSolidColorBrush(&renk(0, 1.0), None)?;
        for i in 1..=16 {
            f.SetOpacity(if tema().acik { 0.012 } else { 0.03 } * (1.0 - i as f32 / 17.0));
            dc.DrawGeometry(&yol, &f, i as f32 * e, &uc);
        }
        f.SetOpacity(1.0);
        f.SetColor(&renk(tema().zemin, 1.0));
        dc.FillGeometry(&yol, &f, None);
        f.SetColor(&renk(tema().ortu, if tema().renksiz { 0.24 } else { 0.17 }));
        dc.DrawGeometry(&yol, &f, 1.0, None);
    }
    Ok(())
}
fn balon_ciz(c: &Cizer, dc: &ID2D1DeviceContext, h: &Haber, e: f32, (en, boy): (f32, f32), kuyruk: Kuyruk) -> Result<()> {
    balon_zemini(dc, e, (en, boy), kuyruk)?;
    let px = |x: f32| (x * e).round();
    let pay = px(PAY);
    let (sol, sag) = (pay + px(13.0), pay + en - px(13.0));
    let b1 = c.bicim(13.0 * e, 600, DWRITE_TEXT_ALIGNMENT_LEADING)?;
    if h.ad.is_empty() { return yaz(dc, sozu(h.ne), &b1, dik(sol, pay, sag, pay + boy - 1.0), murekkep()); }
    yaz(dc, sozu(h.ne), &b1, dik(sol, pay + px(5.0), sag, pay + px(23.0)), murekkep())?;
    yaz(dc, &h.ad, &c.bicim(12.0 * e, 400, DWRITE_TEXT_ALIGNMENT_LEADING)?, dik(sol, pay + px(22.0), sag, pay + px(39.0)), silik())
}
#[derive(Clone, Copy, PartialEq)]
enum Kuyruk { Sol, Sag, Alt }
/// Yuvarlak köşeli balon, kuyruğuyla tek parça
fn balon(dc: &ID2D1DeviceContext, r: D2D_RECT_F, k: f32, uc: f32, kuyruk: Kuyruk) -> Result<ID2D1PathGeometry> {
    // sağa bakan balon soldakinin aynasıdır
    let ayna = kuyruk == Kuyruk::Sag;
    let p = |x: f32, y: f32| v2(if ayna { r.left + r.right - x } else { x }, y);
    let yon = if ayna { D2D1_SWEEP_DIRECTION_COUNTER_CLOCKWISE } else { D2D1_SWEEP_DIRECTION_CLOCKWISE };
    unsafe {
        let g = dc.GetFactory()?.CreatePathGeometry()?;
        let s = g.Open()?;
        let kose = |x: f32, y: f32| s.AddArc(&D2D1_ARC_SEGMENT { point: p(x, y), size: D2D_SIZE_F { width: k, height: k }, rotationAngle: 0.0, sweepDirection: yon, arcSize: D2D1_ARC_SIZE_SMALL });
        let egri = |a: (f32, f32), b: (f32, f32)| s.AddQuadraticBezier(&D2D1_QUADRATIC_BEZIER_SEGMENT { point1: p(a.0, a.1), point2: p(b.0, b.1) });
        s.BeginFigure(p(r.left, r.top + k), D2D1_FIGURE_BEGIN_FILLED);
        kose(r.left + k, r.top);
        s.AddLine(p(r.right - k, r.top));
        kose(r.right, r.top + k);
        s.AddLine(p(r.right, r.bottom - k));
        kose(r.right - k, r.bottom);
        if kuyruk == Kuyruk::Alt {
            let m = (r.left + r.right) / 2.0;
            s.AddLine(p(m + uc * 1.05, r.bottom));
            egri((m + uc * 0.35, r.bottom + uc * 0.15), (m, r.bottom + uc));
            egri((m - uc * 0.35, r.bottom + uc * 0.15), (m - uc * 1.05, r.bottom));
            s.AddLine(p(r.left + k, r.bottom));
            kose(r.left, r.bottom - k);
        } else {
            // köşeden konuşana doğru uzanır
            s.AddLine(p(r.left + k, r.bottom));
            kose(r.left + k * 0.18, r.bottom - k * 0.42);
            egri((r.left - uc * 0.3, r.bottom - k * 0.32), (r.left - uc, r.bottom - k * 0.36));
            egri((r.left - uc * 0.05, r.bottom - k * 0.72), (r.left, r.bottom - k * 1.35));
        }
        s.EndFigure(D2D1_FIGURE_END_CLOSED);
        s.Close()?;
        Ok(g)
    }
}

/// Elle: balonları bellekte çizip resmini yazar. PERVAZ_RESIM klasörü gösterir.
#[test]
#[ignore]
fn balon_resmi() {
    let k = std::env::var("PERVAZ_RESIM").unwrap();
    let c = Cizer::yeni().unwrap();
    let l = [(Ne::Bitti, "Örnek oturum", Kuyruk::Sol), (Ne::Cevap, "Ana sayfanın tasarımını baştan yapma ve bütün ekranlarda deneme", Kuyruk::Sol), (Ne::Izin, "Örnek oturum", Kuyruk::Sag), (Ne::Bitti, "Örnek oturum", Kuyruk::Alt), (Ne::Cagiriyor, "", Kuyruk::Sol), (Ne::Cagiriyor, "", Kuyruk::Alt)];
    for t in [0, 1, 6, 8] {
        tema_sec(t);
        for (i, (ne, ad, kuyruk)) in l.iter().enumerate() {
            for e in [1.0f32, 1.5] {
                let h = Haber { no: 1, ne: *ne, ad: ad.to_string() };
                let (en, boy) = balon_boyu(&c, &h, e).unwrap();
                let p = (PAY * e).round();
                let (te, tb) = ((en + 2.0 * p) as u32, (boy + 2.0 * p) as u32);
                let v = c.bellekte(te, tb, |dc| balon_ciz(&c, dc, &h, e, (en, boy), *kuyruk)).unwrap();
                std::fs::write(format!("{k}/b-{t}-{i}-{e}-{te}x{tb}.raw"), v).unwrap();
            }
        }
    }
}
