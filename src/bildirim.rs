// Windows'un bildirim listesi. Yalnız okunur ve kullanıcı isterse silinir; içerik hiçbir yere yazılmaz.
use crate::dil;
use std::sync::{Mutex, MutexGuard};
use windows::UI::Notifications::Management::*;
use windows::UI::Notifications::*;
use windows::core::Result;

#[derive(Clone, PartialEq, Debug)]
pub struct Bildirim { pub no: u32, pub kimlik: String, pub ad: String, pub baslik: String, pub metin: String, pub zaman: i64 }
#[derive(Clone, PartialEq, Default)]
pub struct Bildirimler { pub kapali: bool, pub hepsi: Vec<Bildirim>, /** en yenisinin geliş zamanı */ pub son: i64 }

/// Okunamadıysa boş döner: elde ne varsa o kalır, izin yokmuş gibi davranılmaz.
pub fn oku() -> Option<Bildirimler> {
    let f = || -> Result<Bildirimler> {
        let l = UserNotificationListener::Current()?;
        if l.GetAccessStatus()? != UserNotificationListenerAccessStatus::Allowed { return Ok(Bildirimler { kapali: true, ..Default::default() }); }
        let ham: Vec<_> = l.GetNotificationsAsync(NotificationKinds::Toast)?.join()?.into_iter().collect();
        let son = en_yeni(&ham);
        let mut hepsi: Vec<_> = ham.iter().filter_map(|n| tek(n).ok()).collect();
        hepsi.sort_by_key(|b| std::cmp::Reverse((b.zaman, b.no)));
        Ok(Bildirimler { kapali: false, hepsi, son })
    };
    f().ok()
}

fn tek(n: &UserNotification) -> Result<Bildirim> {
    let a = n.AppInfo();
    let yazilar: Vec<String> = n.Notification()?.Visual().and_then(|v| v.GetBinding(&KnownNotificationBindings::ToastGeneric()?)).and_then(|b| b.GetTextElements())
        .map(|l| l.into_iter().filter_map(|t| t.Text().ok()).map(|t| t.to_string().split_whitespace().collect::<Vec<_>>().join(" ")).filter(|t| !t.is_empty()).collect()).unwrap_or_default();
    Ok(Bildirim {
        no: n.Id()?,
        kimlik: a.as_ref().ok().and_then(|a| a.AppUserModelId().ok()).map(|k| k.to_string()).unwrap_or_default(),
        ad: a.as_ref().ok().and_then(|a| a.DisplayInfo().and_then(|d| d.DisplayName()).ok()).map(|k| k.to_string()).filter(|k| !k.is_empty()).unwrap_or("Windows".into()),
        baslik: yazilar.first().cloned().unwrap_or(dil::c("Yeni bildirim").into()),
        metin: yazilar.get(1..).map(|l| l.join(" ")).unwrap_or_default(),
        zaman: n.CreationTime()?.UniversalTime / 10_000_000 - 11_644_473_600,
    })
}

fn en_yeni(l: &[UserNotification]) -> i64 { l.iter().filter_map(|n| Some(n.CreationTime().ok()?.UniversalTime)).max().unwrap_or(0) }

/// Çubuktaki zil. Hâli bütün ekranlarda ortaktır; yalnız en son bakılan bildirimin geliş zamanı saklanır.
#[derive(Default)]
struct Zil { okundu: bool, goren: i64, yazilan: i64, son: i64, yeni: bool }
static ZIL: Mutex<Zil> = Mutex::new(Zil { okundu: false, goren: 0, yazilan: 0, son: 0, yeni: false });
fn zil() -> MutexGuard<'static, Zil> {
    let mut z = ZIL.lock().unwrap_or_else(|e| e.into_inner());
    if !z.okundu {
        z.okundu = true;
        // Windows'un saati 1601'den başlar, saniyenin on milyonda biriyle sayar
        let simdi = std::time::UNIX_EPOCH.elapsed().map_or(0, |d| d.as_nanos() as i64 / 100 + 116_444_736_000_000_000);
        z.goren = zil_ilk(zil_yolu().and_then(|y| std::fs::read_to_string(y).ok()), simdi);
    }
    z
}
/// İlk çalışmada ya da dosya bozuksa o ana kadar gelenler görülmüş sayılır.
fn zil_ilk(t: Option<String>, simdi: i64) -> i64 { t.and_then(|t| t.trim().parse().ok()).filter(|g| (0..=simdi).contains(g)).unwrap_or(simdi) }
fn zil_yolu() -> Option<std::path::PathBuf> { Some(std::env::current_exe().ok()?.with_file_name("zil.txt")) }
impl Zil {
    /// Zilin görünüşü değiştiyse doğru.
    fn geldi(&mut self, son: i64) -> bool {
        self.son = son;
        self.bak()
    }
    /// Gecikmiş bir liste, ondan sonra gelen bildirimin noktasını söndürmez.
    fn gordu(&mut self, son: i64) -> bool {
        self.goren = self.goren.max(son);
        self.bak()
    }
    fn bak(&mut self) -> bool {
        let y = self.son > self.goren;
        std::mem::replace(&mut self.yeni, y) != y
    }
    /// Yazılamadıysa bir sonraki bakışta yeniden denenir.
    fn yaz(&mut self) {
        if self.yazilan != self.goren && let Some(y) = zil_yolu() && std::fs::write(y, self.goren.to_string()).is_ok() { self.yazilan = self.goren; }
    }
}
/// Bakılmamış bildirim var mı?
pub fn yeni_var() -> bool { zil().yeni }
/// Yalnız geliş zamanlarına bakar, içeriğe dokunmaz. Zil değiştiyse doğru.
pub fn zile_bak() -> bool {
    let f = || -> Result<Option<i64>> {
        let l = UserNotificationListener::Current()?;
        if l.GetAccessStatus()? != UserNotificationListenerAccessStatus::Allowed { return Ok(None); }
        Ok(Some(en_yeni(&l.GetNotificationsAsync(NotificationKinds::Toast)?.join()?.into_iter().collect::<Vec<_>>())))
    };
    let Ok(son) = f() else { return false };
    let mut z = zil();
    // okuma izni yoksa zil sönük durur
    let Some(son) = son else { z.son = 0; return z.bak() };
    let r = z.geldi(son);
    z.yaz();
    r
}
/// Liste gösterildi: içindekiler artık yeni değil. Zil değiştiyse doğru.
pub fn goruldu(son: i64) -> bool {
    let mut z = zil();
    let r = z.gordu(son);
    z.yaz();
    r
}

pub fn sil(l: &[u32]) {
    let Ok(d) = UserNotificationListener::Current() else { return };
    for n in l { let _ = d.RemoveNotification(*n); }
}

/// Uygulamaya göre kümeler: kümede de kümeler arasında da en yeni üstte
pub fn kumele(l: &[Bildirim]) -> Vec<Vec<&Bildirim>> {
    let mut k: Vec<Vec<&Bildirim>> = vec![];
    for b in l { match k.iter_mut().find(|x| x[0].kimlik == b.kimlik && x[0].ad == b.ad) { Some(x) => x.push(b), None => k.push(vec![b]) } }
    k
}

pub fn ne_zaman(sn: i64) -> String {
    match sn { ..60 => dil::c("şimdi").into(), 60..3600 => dil::d("{0} dk", &[&(sn / 60)]), 3600..86400 => dil::d("{0} sa", &[&(sn / 3600)]), _ => dil::d("{0} gün", &[&(sn / 86400)]) }
}

#[test]
fn kumeler() {
    let b = |no, k: &str, zaman| Bildirim { no, kimlik: k.into(), ad: k.into(), baslik: String::new(), metin: String::new(), zaman };
    let l = [b(4, "a", 40), b(3, "b", 30), b(2, "a", 20), b(1, "c", 10)];
    assert_eq!(kumele(&l).iter().map(|k| k.iter().map(|b| b.no).collect::<Vec<_>>()).collect::<Vec<_>>(), [vec![4, 2], vec![3], vec![1]]);
    assert_eq!([0, 59, 60, 7300, 200000].map(ne_zaman), ["şimdi", "şimdi", "1 dk", "2 sa", "2 gün"]);
}
#[test]
fn zil_ne_zaman_yanar() {
    let mut z = Zil { goren: zil_ilk(None, 50), ..Default::default() };
    assert_eq!((zil_ilk(Some("40".into()), 50), zil_ilk(Some("51".into()), 50), zil_ilk(Some("-1".into()), 50), zil_ilk(Some("x".into()), 50)), (40, 50, 50, 50));
    // ilk çalışmada eskiler için yanmaz, sonra gelen için yanar, bakılınca söner
    assert_eq!((z.geldi(50), z.yeni), (false, false));
    assert_eq!((z.geldi(60), z.yeni, z.geldi(60), z.yeni), (true, true, false, true));
    assert_eq!((z.gordu(60), z.yeni, z.geldi(60), z.yeni), (true, false, false, false));
    // başka yerden silinince de söner, eskiler kalınca yeniden yanmaz
    assert!(z.geldi(70) && z.geldi(55) && !z.yeni);
    assert!(!z.geldi(0) && !z.gordu(0) && z.goren == 60);
    // geç gelen eski liste yeninin noktasını söndürmez
    assert!(z.geldi(80) && !z.gordu(70) && z.yeni && z.gordu(80) && !z.yeni);
}
