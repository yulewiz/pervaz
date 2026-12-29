// PERVAZ_ESKI ve PERVAZ_KARELER klasörleriyle cargo test --release kare_kiyas -- --ignored --nocapture
use super::*;
use std::{io::Write, path::Path, time::Duration};

fn piksel(p: &Pismis, f: usize, x: usize, y: usize) -> [u8;3] {
    let j = (f/p.kol*(p.boy+1)+y)*p.resim.en as usize + f%p.kol*(p.en+1)+x;
    let v = &p.resim.veri[4*j..][..4];
    // Çizimdeki gibi önceden örtüyle çarpılmış renkler ve koyu zemin.
    std::array::from_fn(|i| v[2-i].saturating_add(((255-v[3] as u16)*[14,15,19][i]/255) as u8))
}
fn goruntu(m: &crate::video::Ortam, a: &mut Dosya, b: &mut Dosya, i: usize, ad: &str, say: &mut [u64;256]) {
    let boya = |d: &mut Dosya| pisir(d, Some(m), i, 1.4, "kor", 0).unwrap();
    let (x,y) = (boya(a),boya(b));
    assert_eq!((x.en,x.boy,x.sol,x.tep), (y.en,y.boy,y.sol,y.tep));
    let n = x.sahne.len();
    let mut dosya = std::fs::File::create(format!("target/kiyas/{ad}-{}.rgb",x.ad)).unwrap();
    writeln!(dosya, "{} {}", x.en,x.boy).unwrap();
    for f in 0..n {
        let sec = (0..6).any(|j| (2*j+1)*n/12 == f);
        let mut satir = vec![];
        for h in 0..x.boy { for w in 0..x.en {
            let (p,q) = (piksel(&x,f,w,h), piksel(&y,f,w,h));
            for j in 0..3 { say[p[j].abs_diff(q[j]) as usize] += 1; }
            if sec { satir.extend(p); satir.extend(q); }
        } }
        if sec { dosya.write_all(&satir).unwrap(); }
    }
}
#[test]
#[ignore]
fn kare_kiyas() {
    let m = crate::video::baslat().unwrap();
    let eski = std::env::var("PERVAZ_ESKI").unwrap();
    std::fs::create_dir_all("target/kiyas").unwrap();
    let mut toplam = [0u64;256];
    for (ad, ..) in MASKOTLAR {
        if std::env::var("MASKOT").is_ok_and(|s| !s.split(',').any(|a| a == ad)) { continue; }
        let mut a = Dosya::oku(Path::new(&eski).join(format!("{ad}.bin"))).unwrap();
        let mut b = Dosya::ac(ad).unwrap();
        assert!(!a.video && b.video);
        assert_eq!((a.en,a.boy,a.pk,a.klipler.len()), (b.en,b.boy,b.pk,b.klipler.len()));
        let mut say = [0u64;256];
        let (mut t1,mut t2) = (Duration::ZERO, Duration::ZERO);
        let mut kare = 0;
        for i in 0..a.klipler.len() {
            let (k,l) = (&a.klipler[i],&b.klipler[i]);
            assert_eq!((&k.ad,k.n,k.yan,k.ust,k.alt,k.vur,k.dongu),(&l.ad,l.n,l.yan,l.ust,l.alt,l.vur,l.dongu));
            let adim = k.ad.clone();
            let gor = matches!(adim.as_str(), "kosR" | "dur" | "yanma");
            if !gor && std::env::var_os("KISA").is_some() { continue; }
            kare += k.n;
            let kanal = |d: &mut Dosya| {
                let k = &d.klipler[i];
                d.f.seek(SeekFrom::Start(d.bas+k.yer)).unwrap();
                let mut s = vec![0;k.kanal];
                d.f.read_exact(&mut s).unwrap(); s
            };
            assert_eq!(kanal(&mut a),kanal(&mut b));
            let t = Instant::now();
            let (x,p) = a.kareler(None, i).unwrap();
            let u = Instant::now();
            let (y,q) = b.kareler(Some(&m), i).unwrap();
            let v = Instant::now();
            t1 += u-t; t2 += v-u;
            assert_eq!(x.len(),y.len());
            assert_eq!(p.map(|j| j.min(65535)),q);
            for (&r,&s) in x[2*x.len()/3..].iter().zip(&y[2*y.len()/3..]) {
                assert_eq!(r == 0, s == 0, "{ad}/{adim}");
            }
            drop((x,y));
            if gor {
                println!("{ad}/{adim} {:?} {:?}",u-t,v-u);
                goruntu(&m, &mut a,&mut b,i,ad,&mut say);
            }
        }
        for (t,s) in toplam.iter_mut().zip(say) { *t += s; }
        let n = say.iter().sum::<u64>();
        let ort = say.iter().enumerate().map(|(i,x)| i as u64*x).sum::<u64>() as f64/n as f64;
        let p999 = (0..256).find(|i| say[..=*i].iter().sum::<u64>()*1000 >= 999*n).unwrap();
        println!("{ad} {kare} kare, {t1:?} -> {t2:?}, {n} renk, ort {ort:.4} p999 {p999}");
        assert!(ort < 1.0 && p999 <= 25);
    }
    let n = toplam.iter().sum::<u64>();
    let hata = toplam.iter().enumerate().map(|(i,x)| i as u64*x).sum::<u64>();
    let p = (0..256).find(|i| toplam[..=*i].iter().sum::<u64>()*1000 >= 999*n).unwrap();
    println!("Toplam {n} renk, ort {:.4} p999 {p}",hata as f64/n as f64);
}

/// Hareket hâlinde kıyas: yeni karenin eskisinden farkı kareden kareye oynuyorsa göz bunu titreme diye görür.
/// PERVAZ_ESKI, PERVAZ_KARELER, MASKOT; PERVAZ_RESIM verilirse YAZ=ad,ad kliplerini yan yana ham video olarak yazar.
#[test]
#[ignore]
fn kare_titreme() {
    let m = crate::video::baslat().unwrap();
    let eski = std::env::var("PERVAZ_ESKI").unwrap();
    let u: f32 = std::env::var("BOY").ok().and_then(|s| s.parse().ok()).unwrap_or(1.4);
    let yaz: Vec<String> = std::env::var("YAZ").map(|s| s.split(',').map(String::from).collect()).unwrap_or_default();
    for (ad, ..) in MASKOTLAR {
        if std::env::var("MASKOT").is_ok_and(|s| !s.split(',').any(|a| a == ad)) { continue; }
        let mut a = Dosya::oku(Path::new(&eski).join(format!("{ad}.bin"))).unwrap();
        let mut b = Dosya::ac(ad).unwrap();
        let mut l = vec![];
        let mut cok = [0u64;256];
        for i in 0..a.klipler.len() {
            let kad = a.klipler[i].ad.clone();
            if !yaz.is_empty() && !yaz.contains(&kad) { continue; }
            let Some(j) = b.klipler.iter().position(|k| k.ad == kad) else { continue };
            let (Some(x), Some(y)) = (pisir(&mut a, Some(&m), i, u, "kor", 0), pisir(&mut b, Some(&m), j, u, "kor", 0)) else { panic!("{ad}/{kad}") };
            let n = x.sahne.len();
            let mut dosya = std::env::var_os("PERVAZ_RESIM").is_some().then(|| std::fs::File::create(format!("{}/{ad}-{kad}-{}x{}.rgb", std::env::var("PERVAZ_RESIM").unwrap(), 2*x.en, x.boy)).unwrap());
            let mut once: Vec<([u8;3],[u8;3])> = vec![];
            // karenin en kötü yeri 8x8 karelerde aranır: bütün kareye yayılan ortalama küçük bir titremeyi saklar
            let (mut kotu, mut kotu_f, mut dur) = (0f32, 0, 0f32);
            for f in 0..n {
                let bu: Vec<_> = (0..x.boy).flat_map(|h| (0..x.en).map(move |w| (w, h))).map(|(w, h)| (piksel(&x,f,w,h), piksel(&y,f,w,h))).collect();
                if let Some(d) = &mut dosya {
                    let mut s = Vec::with_capacity(6 * bu.len());
                    for h in bu.chunks(x.en) { s.extend(h.iter().flat_map(|p| p.0)); s.extend(h.iter().flat_map(|p| p.1)); }
                    d.write_all(&s).unwrap();
                }
                if f > 0 {
                    let (gk, gb) = (x.en.div_ceil(8), x.boy.div_ceil(8));
                    let mut g = vec![[0f32;2]; gk * gb];
                    for (j, (o, y_)) in once.iter().zip(&bu).enumerate() {
                        let q = &mut g[(j / x.en / 8) * gk + j % x.en / 8];
                        for c in 0..3 {
                            let e = (y_.1[c] as i32 - y_.0[c] as i32) - (o.1[c] as i32 - o.0[c] as i32);
                            cok[e.unsigned_abs().min(255) as usize] += 1;
                            q[0] += e.abs() as f32 / 192.0;
                            q[1] += (y_.0[c] as i32 - o.0[c] as i32).abs() as f32 / 192.0;
                        }
                    }
                    for [e, asil] in g {
                        if e > kotu { (kotu, kotu_f) = (e, f); }
                        // yerinde duran yerde titreme çok daha kolay görünür
                        if asil < 0.5 { dur = dur.max(e); }
                    }
                }
                once = bu;
            }
            l.push((kotu, dur, kotu_f, n, kad));
        }
        l.sort_by(|p, q| q.0.total_cmp(&p.0));
        let t: u64 = cok.iter().sum();
        let ort = cok.iter().enumerate().map(|(i, x)| i as u64 * x).sum::<u64>() as f64 / t.max(1) as f64;
        let p = |k: u64| (0..256).find(|i| cok[..=*i].iter().sum::<u64>() * 10000 >= k * t).unwrap();
        println!("{ad} titreme ort {ort:.4} p99 {} p999 {} p9999 {} duran yerde en çok {:.2}", p(9900), p(9990), p(9999), l.iter().map(|x| x.1).fold(0f32, f32::max));
        for x in l.iter().take(4) { println!("   {ad}/{} kare {}/{}: 8x8 yerde {:.2}, duran yerde {:.2}", x.4, x.2, x.3, x.0, x.1); }
    }
}
