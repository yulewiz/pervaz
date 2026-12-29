// Simge tepsisinin çubuktaki yüzü: son uygulamayla limitlerin arasındaki ok ve açtığı panel.
use super::*;
use crate::tepsi;
use windows::Win32::Graphics::Direct2D::ID2D1Bitmap1;

pub(super) const OK: usize = 1004;
/// Çubuğa sabitlenmiş tepsi simgelerinin sıra numarası buradan başlar
pub(super) const SABIT: usize = 1010;
const EN_COK: usize = 8;

struct Sabit { no: u32, sira: u32, ad: String, kap: ContainerVisual, kutu: SpriteVisual }
/// Sürüklenen tepsi simgesi: imleçle giden görüntüsü ve başlamadan önceki sabitler
struct Cek { no: u32, kimlik: String, hayalet: Hayalet, eski: Vec<String> }
/// Fareyi hiç tutmayan, imlecin altında duran küçük resim
struct Hayalet { h: HWND, n: i32 }
impl Hayalet {
    fn yeni(r: &pen::Resim) -> Result<Self> {
        unsafe {
            let h = pencere_ac(w!("PervazHayalet"), Some(olay::bos_proc), WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE)?;
            let (en, boy) = (r.en as i32, r.boy as i32);
            let bi = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: en, biHeight: -boy, biPlanes: 1, biBitCount: 32, ..Default::default() }, ..Default::default() };
            let mut bitler = std::ptr::null_mut();
            let b = CreateDIBSection(None, &bi, DIB_RGB_COLORS, &mut bitler, None, 0)?;
            std::ptr::copy_nonoverlapping(r.veri.as_ptr(), bitler as *mut u8, r.veri.len().min((en * boy * 4) as usize));
            let dc = CreateCompatibleDC(None);
            let eski = SelectObject(dc, b.into());
            let kat = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, SourceConstantAlpha: 255, AlphaFormat: AC_SRC_ALPHA as u8, ..Default::default() };
            let s = UpdateLayeredWindow(h, None, None, Some(&SIZE { cx: en, cy: boy }), Some(dc), Some(&POINT::default()), COLORREF(0), Some(&kat), ULW_ALPHA);
            SelectObject(dc, eski);
            let _ = DeleteDC(dc);
            let _ = DeleteObject(b.into());
            s.map(|_| Self { h, n: en })
        }
    }
    fn tasi(&self, p: POINT) { unsafe { let _ = SetWindowPos(self.h, Some(HWND_TOPMOST), p.x - self.n / 2, p.y - self.n / 2, 0, 0, SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW); } }
}
impl Drop for Hayalet { fn drop(&mut self) { unsafe { let _ = DestroyWindow(self.h); } } }

/// Simgenin üstüne gelince yazan: ipucunun ilk dolu satırı
fn adi(x: &tepsi::Simge) -> String { x.ipucu.lines().map(str::trim).find(|l| !l.is_empty()).unwrap_or("").to_string() }
/// Bırakılacak yere göre yeni sabitler. `ortalar`: çubukta görünen öbür sabitler ve ortaları.
fn yerlestir(l: &[String], kim: &str, yer: Option<(i32, &[(String, i32)])>) -> Vec<String> {
    let mut l: Vec<String> = l.iter().filter(|k| *k != kim).cloned().collect();
    let Some((x, ortalar)) = yer else { return l };
    if l.len() >= EN_COK { return l; }
    // açık olmayan uygulamaların sabitleri de listede durur, görünen komşuya göre araya girilir
    let i = ortalar.iter().find(|(k, o)| k != kim && x < *o).and_then(|(k, _)| l.iter().position(|y| y == k)).unwrap_or(l.len());
    l.insert(i, kim.to_string());
    l
}

/// Paneldeki simgeye sağ tıklandı: uygulamanın kendi menüsü bekleniyor ya da ekranda duruyor
struct Menude { sahip: u32, bas: Instant, once: Vec<isize>, gordu: bool }
#[derive(Debug, PartialEq)]
enum Karar { Bekle, Dur, Kapan }
/// Menü açıkken panel durur. Menü bitince fare hâlâ paneldeyse panel kalır, değilse kapanır.
/// `onde`: odak panelde. `pencere`: uygulama kendi penceresini öne getirdi. Menü hiç görülmezse bir buçuk saniye beklenir;
/// odak yine de başkasındaysa orada tanınmayan bir menü olabilir, elinden alınmaz.
fn menu_karari(acik: bool, gordu: bool, gecen: u128, icinde: bool, onde: bool, pencere: bool) -> Karar {
    if acik || (!gordu && gecen < 1500 && !pencere) { Karar::Bekle } else if onde || (gordu && icinde && !pencere) { Karar::Dur } else { Karar::Kapan }
}
struct Ok_ { kap: ContainerVisual, kutu: SpriteVisual, ok: SpriteVisual }
#[derive(Default)]
pub(super) struct Arka {
    ok: Option<Ok_>,
    pub x: f32,
    acik: bool,
    /// Windows çubuğunun son görülen penceresi
    gezgin: isize,
    /// simgenin sırası, istenen boy, çizilmiş hâli
    resimler: HashMap<u32, (u32, u32, Option<ID2D1Bitmap1>)>,
    sabit: Vec<Sabit>,
    cek: Option<Cek>,
    /// çubukta basılan sabit ve basıldığı yer
    bas: Option<(u32, POINT)>,
    son_tik: Option<(u32, Instant)>,
    menude: Option<Menude>,
    /// yalnız deneme: gerçek fare yerine
    pub sinama: Option<POINT>,
}

impl Cubuk {
    /// Ok, uygulamalarla limitler arasındaki ayracın yerine geçer.
    pub(super) fn ok_en(&self) -> f32 { if self.arka.ok.is_some() { self.px(30.0) } else { 0.0 } }
    fn sabit_en(&self) -> f32 { self.px(30.0) }
    /// Okla yanındaki sabitlerin tuttuğu yer
    pub(super) fn arka_en(&self) -> f32 { let n = self.arka.sabit.len() as f32; if self.ok_var() { self.ok_en() + n * self.sabit_en() + if n > 0.0 { self.px(5.0) } else { 0.0 } } else { 0.0 } }
    pub(super) fn sabit_sayi(&self) -> usize { self.arka.sabit.len() }
    pub(super) fn arka_ogesi(&self, x: f32) -> usize {
        let i = ((x - self.arka.x - self.ok_en()) / self.sabit_en()).floor();
        if i < 0.0 || self.arka.sabit.is_empty() { OK } else { SABIT + (i as usize).min(self.arka.sabit.len() - 1) }
    }
    pub(super) fn sabit_orta(&self, i: usize) -> f32 { self.arka.x + self.ok_en() + (i as f32 + 0.5) * self.sabit_en() }
    pub(super) fn sabit_adi(&self, i: usize) -> Option<String> { self.arka.sabit.get(i).map(|s| s.ad.clone()).filter(|a| !a.is_empty()) }
    pub(super) fn ok_var(&self) -> bool { self.arka.ok.is_some() }
    pub(super) fn ok_yerles(&mut self, x: f32, y: f32) -> Result<()> {
        self.arka.x = x;
        if let Some(o) = &self.arka.ok { o.kap.SetOffset(v3(x, y))?; }
        for (i, s) in self.arka.sabit.iter().enumerate() { s.kap.SetOffset(v3((self.sabit_orta(i) - self.sabit_en() / 2.0).round(), y))?; }
        Ok(())
    }

    pub(super) fn tepsi_kur(&mut self) -> Result<()> {
        self.ok_sil()?;
        if self.arka.gezgin == 0 { self.gezgin_yeni(); }
        if self.ad.is_some() { return Ok(()); }
        if self.ayar.tepsi { tepsi::ac(self.girdi); } else { tepsi::kapat(); self.arka.resimler.clear(); }
        self.ok_kur()
    }
    /// Windows'un çubuğu değişti mi? Değiştiyse gezgin gerçekten yeniden başlamıştır.
    pub(super) fn gezgin_yeni(&mut self) -> bool {
        let g = guvence::ana_cubuk().map_or(0, |h| h.0 as isize);
        std::mem::replace(&mut self.arka.gezgin, g) != g
    }
    fn ok_sil(&mut self) -> Result<()> {
        for k in self.arka.ok.take().map(|o| o.kap).into_iter().chain(self.arka.sabit.drain(..).map(|s| s.kap)) { if let Ok(p) = k.Parent() { p.Children()?.Remove(&k)?; } }
        Ok(())
    }
    /// Sabitlenen simgeleri okun sağına dizer. Uygulaması açık olmayanın yeri tutulmaz.
    fn sabit_kur(&mut self) -> Result<()> {
        for k in std::mem::take(&mut self.arka.sabit) { if let Ok(p) = k.kap.Parent() { p.Children()?.Remove(&k.kap)?; } }
        if !self.ok_var() || self.ayar.tepsi_sabit.is_empty() { return Ok(()); }
        let (en, boy, s) = (self.sabit_en(), self.px(46.0), self.s);
        let n = (20.0 * self.yazi_olcek()).round().min(en - 4.0 * s);
        let kutu = self.c.yuzey(en, boy, |dc| unsafe {
            let f = dc.CreateSolidColorBrush(&renk(tema().ortu, 0.07), None)?;
            dc.FillRoundedRectangle(&yuvar(dik(0.0, 0.0, en, boy), 11.0 * s), &f);
            Ok(())
        })?;
        let l = tepsi::liste();
        for k in &self.ayar.tepsi_sabit {
            let Some(x) = l.iter().find(|x| x.kimlik() == *k && !self.arka.sabit.iter().any(|s| s.no == x.no)) else { continue };
            let Some(b) = x.ikon.as_ref().and_then(|i| tepsi::resim(i, n as u32)).and_then(|r| self.c.simge(&r).ok()) else { continue };
            // küçük simge gerilmez, tam piksele oturur
            let e = (unsafe { b.GetPixelSize() }.width as f32).min(n);
            let f = self.c.yuzey(e, e, |dc| unsafe { dc.DrawBitmap(&b, Some(&dik(0.0, 0.0, e, e)), 1.0, D2D1_INTERPOLATION_MODE_HIGH_QUALITY_CUBIC, None, None); Ok(()) })?;
            let kap = self.c.comp.CreateContainerVisual()?;
            let isik = self.c.parca(&kutu.cast()?, 0.0, 0.0, en, boy)?;
            isik.SetOpacity(0.0)?;
            let r = self.c.parca(&f.cast()?, ((en - e) / 2.0).round(), ((boy - e) / 2.0).round(), e, e)?;
            // henüz bırakılmadıysa soluk durur
            if self.arka.cek.as_ref().is_some_and(|c| c.no == x.no) { r.SetOpacity(0.35)?; }
            kap.Children()?.InsertAtTop(&isik)?;
            kap.Children()?.InsertAtTop(&r)?;
            self.kok.Children()?.InsertBelow(&kap, &self.g.sag)?;
            self.arka.sabit.push(Sabit { no: x.no, sira: x.sira, ad: adi(x), kap, kutu: isik });
        }
        Ok(())
    }
    pub(super) fn sabit_parla(&self, i: Option<usize>) -> Result<()> {
        for (k, s) in self.arka.sabit.iter().enumerate() { s.kutu.SetOpacity(if i == Some(SABIT + k) { 1.0 } else { 0.0 })?; }
        Ok(())
    }
    pub(super) fn sabit_tikla(&mut self, i: usize, t: tepsi::Tus) {
        let Some(no) = self.arka.sabit.get(i).map(|s| s.no) else { return };
        let cift = matches!(t, tepsi::Tus::Sol) && self.arka.son_tik.take().is_some_and(|(k, t)| k == no && t.elapsed().as_millis() < unsafe { GetDoubleClickTime() } as u128);
        if matches!(t, tepsi::Tus::Sol) && !cift { self.arka.son_tik = Some((no, Instant::now())); }
        let mut p = self.imlec();
        if self.arka.sinama.is_none() && olay::DENEME.load(std::sync::atomic::Ordering::Relaxed) { p = POINT { x: self.ana.left + self.sabit_orta(i) as i32, y: self.alt - self.px(35.0) as i32 }; }
        tepsi::bildir(no, if cift { tepsi::Tus::Cift } else { t }, p.x, p.y);
    }

    // ---------- sürükleyerek sabitleme ----------
    fn imlec(&self) -> POINT {
        let mut p = POINT::default();
        unsafe { let _ = GetCursorPos(&mut p); }
        self.arka.sinama.unwrap_or(p)
    }
    pub(super) fn cekiliyor(&self) -> bool { self.arka.cek.is_some() || self.arka.bas.is_some() }
    /// Çubuktaki sabite basıldı: kıpırdarsa sürüklenir, kıpırdamazsa tıklamadır.
    pub(super) fn sabit_basildi(&mut self, i: Option<usize>) { self.arka.bas = i.and_then(|i| i.checked_sub(SABIT)).and_then(|i| self.arka.sabit.get(i)).map(|s| (s.no, self.imlec())); }
    pub(super) fn sabit_kimildadi(&mut self) -> Result<bool> {
        let Some((no, b)) = self.arka.bas else { return Ok(false) };
        let p = self.imlec();
        if self.arka.cek.is_none() && ((p.x - b.x) as f32).hypot((p.y - b.y) as f32) < 6.0 * self.ekran { return Ok(false); }
        self.etiket_kaldir()?;
        self.cek_yurut(no)?;
        Ok(true)
    }
    pub(super) fn cek_yurut(&mut self, no: u32) -> Result<()> {
        let p = self.imlec();
        if self.arka.cek.is_none() {
            let Some(x) = tepsi::liste().into_iter().find(|x| x.no == no) else { return Ok(()) };
            let Some(r) = x.ikon.as_ref().and_then(|i| tepsi::resim(i, (24.0 * self.ekran).round() as u32)) else { return Ok(()) };
            self.arka.cek = Some(Cek { no, kimlik: x.kimlik(), hayalet: Hayalet::yeni(&r)?, eski: self.ayar.tepsi_sabit.clone() });
        }
        let c = self.arka.cek.as_ref().unwrap();
        c.hayalet.tasi(p);
        let sol = self.ana.left + self.cubuk_x as i32;
        let ustunde = p.y >= self.alt - self.px(84.0) as i32 && p.y < self.ana.bottom && p.x >= sol && p.x < sol + self.cubuk_en as i32;
        let l = tepsi::liste();
        let ortalar: Vec<(String, i32)> = self.arka.sabit.iter().enumerate().filter_map(|(i, s)| Some((l.iter().find(|x| x.no == s.no)?.kimlik(), self.ana.left + self.sabit_orta(i) as i32))).collect();
        let yeni = yerlestir(&self.ayar.tepsi_sabit, &c.kimlik, ustunde.then_some((p.x, &ortalar[..])));
        self.sabitleri_koy(yeni)
    }
    pub(super) fn sabitleri_koy(&mut self, l: Vec<String>) -> Result<()> {
        if l == self.ayar.tepsi_sabit { return Ok(()); }
        self.ayar.tepsi_sabit = l;
        self.sabit_kur()?;
        self.sigdir()?;
        self.dinlen()
    }
    /// Simge bırakıldı ya da vazgeçildi. Sürükleme yoksa yanlış döner.
    pub(super) fn cek_bitir(&mut self, birakildi: bool) -> Result<bool> {
        self.arka.bas = None;
        let Some(c) = self.arka.cek.take() else { return Ok(false) };
        if !birakildi { self.sabitleri_koy(c.eski.clone())?; }
        self.sabit_kur()?;
        self.dinlen()?;
        if self.ayar.tepsi_sabit != c.eski { self.ayar_yaz(); }
        drop(c);
        self.tepsi_geldi()?;
        Ok(true)
    }

    fn ok_kur(&mut self) -> Result<()> {
        if !self.ayar.tepsi || tepsi::liste().is_empty() { return Ok(()); }
        let (s, en, boy) = (self.s, self.px(30.0), self.px(46.0));
        let k = self.yazi_olcek();
        let ikon = self.c.bicim_((12.0 * k).round(), 400, DWRITE_TEXT_ALIGNMENT_CENTER, 1)?;
        let n = (24.0 * k).round();
        let ok = self.c.yuzey(n, n, |dc| yaz(dc, "\u{E70E}", &ikon, dik(0.0, 0.0, n, n), murekkep()))?;
        let kutu = self.c.yuzey(en, boy, |dc| unsafe {
            let f = dc.CreateSolidColorBrush(&renk(tema().ortu, 0.07), None)?;
            dc.FillRoundedRectangle(&yuvar(dik(0.0, 0.0, en, boy), 12.0 * s), &f);
            Ok(())
        })?;
        let kap = self.c.comp.CreateContainerVisual()?;
        let kutu = self.c.parca(&kutu.cast()?, 0.0, 0.0, en, boy)?;
        let ok = self.c.parca(&ok.cast()?, ((en - n) / 2.0).round(), ((boy - n) / 2.0).round(), n, n)?;
        ok.SetCenterPoint(v3(n / 2.0, n / 2.0))?;
        kutu.SetOpacity(0.0)?;
        ok.SetOpacity(0.62)?;
        if self.arka.acik { ok.SetRotationAngle(std::f32::consts::PI)?; }
        kap.Children()?.InsertAtTop(&kutu)?;
        kap.Children()?.InsertAtTop(&ok)?;
        self.kok.Children()?.InsertBelow(&kap, &self.g.sag)?;
        self.arka.ok = Some(Ok_ { kap, kutu, ok });
        self.sabit_kur()
    }
    pub(super) fn ok_parla(&self, ustunde: bool) -> Result<()> {
        let Some(o) = &self.arka.ok else { return Ok(()) };
        o.kutu.SetOpacity(if ustunde { 1.0 } else { 0.0 })?;
        o.ok.SetOpacity(if ustunde || self.arka.acik { 1.0 } else { 0.62 })
    }
    /// Panel açıkken ok aşağı bakar.
    pub(super) fn ok_dondur(&mut self) -> Result<()> {
        let acik = self.pano.as_ref().is_some_and(|p| p.acik(Tur::Tepsi));
        if acik == self.arka.acik { return Ok(()); }
        self.arka.acik = acik;
        let Some(o) = &self.arka.ok else { return Ok(()) };
        let a = self.c.comp.CreateScalarKeyFrameAnimation()?;
        a.InsertKeyFrameWithEasingFunction(1.0, if acik { std::f32::consts::PI } else { 0.0 }, &self.c.comp.CreateCubicBezierEasingFunction(v2(0.2, 0.8), v2(0.2, 1.0))?)?;
        a.SetDuration(windows::Foundation::TimeSpan { Duration: 2_200_000 })?;
        o.ok.StartAnimation(&"RotationAngle".into(), &a)?;
        self.ok_parla(false)
    }

    /// Bir uygulama simgesini ekledi, değiştirdi ya da sildi.
    pub(super) fn tepsi_geldi(&mut self) -> Result<()> {
        let l = tepsi::liste();
        if (self.ayar.tepsi && !l.is_empty()) != self.arka.ok.is_some() {
            self.ok_sil()?;
            self.ok_kur()?;
            self.sigdir()?;
            self.dinlen()?;
        } else if self.ok_var() && !self.ayar.tepsi_sabit.is_empty() {
            // sabitlenenlerden biri geldi, gitti ya da simgesini değiştirdi
            let olmali: Vec<(u32, u32)> = self.ayar.tepsi_sabit.iter().filter_map(|k| l.iter().find(|x| x.kimlik() == *k)).map(|x| (x.no, x.sira)).collect();
            if olmali != self.arka.sabit.iter().map(|s| (s.no, s.sira)).collect::<Vec<_>>() {
                let n = self.arka.sabit.len();
                self.sabit_kur()?;
                if n != self.arka.sabit.len() { self.sigdir()?; self.dinlen()?; } else { self.diz()?; }
            }
            // yalnız ipucu değişmiş olabilir
            for s in &mut self.arka.sabit { if let Some(x) = l.iter().find(|x| x.no == s.no) { s.ad = adi(x); } }
        }
        self.arka.resimler.retain(|n, _| l.iter().any(|s| s.no == *n));
        if !self.pano.as_ref().is_some_and(|p| p.acik(Tur::Tepsi)) { return Ok(()); }
        if l.is_empty() { return self.pano_kapat(); }
        self.tepsi_veri(l);
        self.pano_tazele()?;
        self.tepsi_yerleri();
        Ok(())
    }
    pub(super) fn tepsi_veri(&mut self, l: Vec<tepsi::Simge>) {
        let n = (20.0 * self.ekran).round() as u32;
        let mut cik = vec![];
        // çubukta duran simge panelde bir daha görünmez
        for s in l.into_iter().filter(|s| !self.arka.sabit.iter().any(|x| x.no == s.no)) {
            let var = self.arka.resimler.get(&s.no).filter(|r| (r.0, r.1) == (s.sira, n)).map(|r| r.2.clone());
            let b = var.unwrap_or_else(|| {
                if olay::DENEME.load(std::sync::atomic::Ordering::Relaxed) && let Some(i) = &s.ikon { kayit(&format!("tepsi simgesi: {}", tepsi::ozet(i, &s))); }
                let b = s.ikon.as_ref().and_then(|i| tepsi::resim(i, n)).and_then(|r| self.c.simge(&r).ok());
                self.arka.resimler.insert(s.no, (s.sira, n, b.clone()));
                b
            });
            cik.push((s.no, s.ipucu, b));
        }
        self.veri.tepsi = cik;
    }
    /// Uygulamalar simgelerinin yerini sorabilir: panel açıksa hücresi, değilse ok.
    pub(super) fn tepsi_yerleri(&self) {
        if self.ad.is_some() || !self.ok_var() { return; }
        let (x, y) = (self.ana.left + self.arka.x as i32, self.alt - self.px(58.0) as i32);
        let mut l = vec![(0, RECT { left: x, top: y, right: x + self.ok_en() as i32, bottom: y + self.px(46.0) as i32 })];
        for (i, s) in self.arka.sabit.iter().enumerate() {
            let (o, e) = (self.ana.left + self.sabit_orta(i) as i32, self.sabit_en() as i32 / 2);
            l.push((s.no, RECT { left: o - e, top: y, right: o + e, bottom: y + self.px(46.0) as i32 }));
        }
        if let Some(p) = self.pano.as_ref().filter(|p| p.acik(Tur::Tepsi)) { l.extend(p.tepsi_yerleri()); }
        tepsi::yerleri_yaz(l);
    }
    pub(super) fn tepsi_tikla(&mut self, no: u32, t: tepsi::Tus) {
        self.tepsi_yerleri();
        let mut p = POINT::default();
        unsafe { let _ = GetCursorPos(&mut p); }
        // klavyeden seçilince ya da denemede fare orada değildir, simgenin ortası verilir
        if let Some((_, r)) = self.pano.as_ref().map(|p| p.tepsi_yerleri()).unwrap_or_default().into_iter().find(|r| r.0 == no) && !(p.x >= r.left && p.x < r.right && p.y >= r.top && p.y < r.bottom) {
            p = POINT { x: (r.left + r.right) / 2, y: (r.top + r.bottom) / 2 };
        }
        // uygulama menüsünü açınca odak ona geçer, panel bu yüzden kapanmasın
        if t == tepsi::Tus::Sag && let Some(sahip) = tepsi::sahibi(no) {
            self.arka.menude = Some(Menude { sahip, bas: Instant::now(), once: pen::acilirlar(None), gordu: false });
            sayac(T_MENUDE, 60);
        }
        tepsi::bildir(no, t, p.x, p.y);
    }
    /// Menüyü simgenin sahibi açar, bazen de odağı alan yardımcı programı
    fn menu_sahipleri(&self, sahip: u32) -> Vec<u32> {
        let on = pen::sahibi(unsafe { GetForegroundWindow() }.0 as isize);
        if on == std::process::id() || on == 0 || on == sahip { vec![sahip] } else { vec![sahip, on] }
    }
    pub(super) fn menude(&self) -> bool { self.arka.menude.is_some() }
    pub(super) fn menude_birak(&mut self) { if self.arka.menude.take().is_some() { sayac(T_MENUDE, 0); } }
    pub(super) fn menude_bak(&mut self) -> Result<()> {
        let Some(sahip) = self.arka.menude.as_ref().map(|m| m.sahip) else { return Ok(()) };
        let Some(h) = self.pano.as_ref().filter(|p| p.acik(Tur::Tepsi)).map(|p| p.p.h) else { self.menude_birak(); return Ok(()) };
        let (on, acilir, mut p) = (unsafe { GetForegroundWindow() }, pen::acilirlar(Some(&self.menu_sahipleri(sahip))), POINT::default());
        let icinde = unsafe { GetCursorPos(&mut p).is_ok() } && self.pano.as_ref().is_some_and(|k| k.p.icinde(p));
        let m = self.arka.menude.as_mut().unwrap();
        let acik = acilir.iter().any(|k| !m.once.contains(k));
        m.gordu |= acik;
        let karar = menu_karari(acik, m.gordu, m.bas.elapsed().as_millis(), icinde, on == h, on != h && pen::uygun(on));
        if karar == Karar::Bekle { sayac(T_MENUDE, 60); return Ok(()); }
        self.menude_birak();
        // odak geri alınamazsa dışarı tıklama duyulmaz, panel asılı kalmasın
        if karar == Karar::Dur && (on == h || pen::odakla(h)) { return Ok(()); }
        self.pano_kapat()
    }
}

#[test]
fn menu_bitince_panel() {
    use Karar::*;
    // menü duruyorken fare nerede olursa olsun beklenir
    assert_eq!((menu_karari(true, true, 9000, false, false, false), menu_karari(true, false, 10, true, false, true)), (Bekle, Bekle));
    // menü bitti: fare paneldeyse durur, değilse ya da uygulama penceresini açtıysa kapanır
    assert_eq!((menu_karari(false, true, 900, true, false, false), menu_karari(false, true, 900, false, false, false), menu_karari(false, true, 900, true, false, true)), (Dur, Kapan, Kapan));
    // menü hiç gelmedi: odak panelde kaldıysa durur
    assert_eq!((menu_karari(false, false, 300, false, true, false), menu_karari(false, false, 1600, false, true, false), menu_karari(false, false, 1600, true, false, false)), (Bekle, Dur, Kapan));
}

#[test]
fn sabit_yerlestirme() {
    let v = |s: &str| s.split_whitespace().map(str::to_string).collect::<Vec<_>>();
    let l = v("a kapali b");
    let gorunen = [("a".to_string(), 100), ("b".to_string(), 130)];
    let koy = |l: &[String], k: &str, x: i32| yerlestir(l, k, Some((x, &gorunen)));
    assert_eq!((koy(&l, "c", 90), koy(&l, "c", 110), koy(&l, "c", 500)), (v("c a kapali b"), v("a kapali c b"), v("a kapali b c")));
    // sabitlenmiş olan kendi yerine göre değil komşularına göre taşınır, çubuğun dışında listeden çıkar
    assert_eq!((koy(&l, "a", 101), koy(&l, "a", 140), koy(&l, "b", 90)), (v("kapali a b"), v("kapali b a"), v("b a kapali")));
    assert_eq!((yerlestir(&l, "a", None), yerlestir(&l, "yok", None)), (v("kapali b"), l.clone()));
    let dolu = v("1 2 3 4 5 6 7 8");
    assert_eq!((koy(&dolu, "9", 0), koy(&dolu, "3", 0).len()), (dolu.clone(), 8));
}
