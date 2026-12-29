// Dil dosyalarının denetimi: her metin listede, her dilde karşılığı var, yer tutucular tutuyor, yazı yerine sığıyor.
use crate::cizim::Cizer;
use crate::dil::{DILLER, cevir, gunlu, satirlar, sozluk};

struct Yer { metin: String, punto: f32, kalin: i32, en: f32 }
/// `diller/liste.tsv`: Türkçesi, İngilizcesi, puntosu, kalınlığı, yerinin genişliği
fn liste() -> Vec<Yer> {
    std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/diller/liste.tsv")).unwrap().lines().filter(|l| !l.starts_with('#') && !l.is_empty()).map(|l| {
        let s: Vec<&str> = l.split('\t').collect();
        Yer { metin: s[0].into(), punto: s[2].parse().unwrap(), kalin: s[3].parse().unwrap(), en: s[4].parse().unwrap() }
    }).collect()
}
fn kaynak(yer: &str) -> String {
    std::fs::read_dir(format!("{}/{yer}", env!("CARGO_MANIFEST_DIR"))).unwrap().filter_map(|f| std::fs::read_to_string(f.unwrap().path()).ok()).collect()
}
/// c("…") ve d("…") içindekiler
fn kodda(k: &str, baslar: &[&str]) -> Vec<String> {
    let mut l = vec![];
    for bas in baslar {
        for (i, _) in k.match_indices(bas) {
            if k[..i].chars().next_back().is_some_and(|c| c.is_alphanumeric() || c == '_') { continue; }
            let k = &k[i + bas.len()..];
            l.push(k[..k.find('"').unwrap()].to_string());
        }
    }
    l
}

#[test]
fn diller_tam() {
    let mut l = kodda(&kaynak("src"), &[concat!("c", "(\""), concat!("d", "(\"")]);
    l.extend(kodda(&kaynak("kurulum/src"), &[concat!("dil::c", "(\""), concat!("dil::d", "(\"")]));
    l.extend(kodda(&kaynak("mac/Kaynak"), &[concat!("dil", "(\""), concat!("tr", ": \"")]));
    l.extend(crate::cizim::TEMALAR.iter().map(|t| t.ad.to_string()));
    l.extend(crate::ayarlar::metinler().into_iter().map(String::from));
    l.extend(crate::baslat::metinler().into_iter().map(String::from));
    l.retain(|x| !x.is_empty() && x != "…");
    l.sort();
    l.dedup();
    let liste: Vec<String> = liste().into_iter().map(|y| y.metin).collect();
    let mut kusur: Vec<String> = l.iter().filter(|k| !liste.contains(k)).map(|k| format!("listede yok: {k}")).collect();
    kusur.extend(liste.iter().filter(|k| !l.contains(k)).map(|k| format!("kodda yok: {k}")));
    let yerler = |t: &str| (0..4).filter(|i| t.contains(&format!("{{{i}}}"))).collect::<Vec<_>>();
    for (n, x) in DILLER.iter().enumerate().skip(1) {
        let s = sozluk(n);
        for k in &liste {
            let Some(v) = s.get(k.as_str()) else { if x.ana.is_empty() { kusur.push(format!("{}: eksik: {k}", x.kod)); } continue };
            let hal: Vec<&str> = v.split('|').collect();
            // tek sayıya ait hâlde sayı yazılmayabilir: "bir pencere"
            for h in &hal { if if hal.len() > 1 { yerler(h).iter().any(|i| !yerler(k).contains(i)) } else { yerler(k) != yerler(h) } { kusur.push(format!("{}: yer tutmuyor: {k}", x.kod)); } }
            if hal.len() > 1 && hal.len() != (0..200).map(x.cogul).max().unwrap() + 1 { kusur.push(format!("{}: hâl sayısı: {k}", x.kod)); }
        }
        for k in s.keys() { if !liste.iter().any(|x| x == k) { kusur.push(format!("{}: fazla: {k}", x.kod)); } }
        if satirlar(x.metin).count() != s.len() { kusur.push(format!("{}: iki kez yazılmış", x.kod)); }
    }
    assert!(kusur.is_empty(), "{} kusur\n{}", kusur.len(), kusur[..kusur.len().min(80)].join("\n"));
}

#[test]
fn inceleme_pil_satiri() {
    use crate::pano::panoag::{PIL_ALAN, pil_yazisi};
    assert_eq!(PIL_ALAN, (64.0, 212.0));
    let p = crate::pil::Pil { yuzde: 82, sarjda: false, takili: false, kalan_dk: Some(130) };
    assert!(pil_yazisi(&p).ends_with(&crate::dil::yan_yana("", &crate::dil::yuzde(82))));
}

/// Her metin her dilde yerine sığar; ölçü çizilen yazının kendisinden alınır
#[test]
fn yazilar_sigar() {
    let c = Cizer::yeni().unwrap();
    let mut tasan = vec![];
    use crate::pano::panoag::{PIL_ALAN, pil_yazisi};
    use crate::pil::Pil;
    use windows::Win32::Graphics::DirectWrite::{DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_TEXT_ALIGNMENT_TRAILING};
    let yerler: Vec<_> = liste().into_iter().map(|y| {
        let t: &'static str = Box::leak(y.metin.into_boxed_str());
        (t, y.punto, y.kalin, y.en)
    }).collect();
    for (n, x) in DILLER.iter().enumerate() {
        crate::dil::DENEME_DILI.set(Some(n));
        c.bicimleri_birak();
        let tarih = gunlu(x.etiket, false, 23, 9, 2026);
        let mut olc = |t: &str, punto: f32, kalin: i32, alan: f32, hiza| {
            for s in [1.0, 1.5, 2.0] {
                let b = c.bicim_(punto * s, kalin, hiza, if crate::dil::sagdan() { 4 } else { 0 }).unwrap();
                let en = c.olc(t, &b).unwrap();
                if en > alan * s { tasan.push(format!("{} ×{s}: {en} > {}: {t}", x.kod, alan * s)); }
            }
        };
        olc(cevir(n, "Pil"), 13.5, 400, PIL_ALAN.0, DWRITE_TEXT_ALIGNMENT_LEADING);
        for (yuzde, sarjda, takili, kalan_dk) in [(100, false, true, None), (99, true, true, None), (98, false, false, Some(1485)), (98, false, false, Some(45)), (100, false, false, None)] {
            let t = pil_yazisi(&Pil { yuzde, sarjda, takili, kalan_dk });
            olc(&t, 13.0, 400, PIL_ALAN.1, DWRITE_TEXT_ALIGNMENT_TRAILING);
        }
        for &(t, punto, kalin, en) in &yerler {
            if matches!(t, "Pil" | "Dolu" | "Şarj oluyor" | "{0} sa {1} dk kaldı" | "{0} dk kaldı") { continue }
            let (a, b) = match t { "{0} ile aç" => ("Visual Studio", ""), "{0}, {1} yenilenir" => (tarih.as_str(), "21:40"), "Bellekte {0} boş yer kaldı" => ("1,2 GB", ""), _ => ("24", "45") };
            for h in cevir(n, t).split('|') {
                olc(&h.replace("{0}", a).replace("{1}", b), punto, kalin, en, DWRITE_TEXT_ALIGNMENT_LEADING);
            }
        }
    }
    crate::dil::DENEME_DILI.set(None);
    assert!(tasan.is_empty(), "{} yazı sığmıyor\n{}", tasan.len(), tasan.join("\n"));
}
