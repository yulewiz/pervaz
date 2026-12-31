// Fitil'in davranışı: nerede duruyor, ne oynuyor, sırada ne var. Yerler birimdir, evi 0'dadır, sağ artıdır.
import Foundation

enum Gosteri: String, CaseIterable {
    case selam, etraf, gez, hapsir, inat, nobet
    case yanma, koz, otur, ritim, sevin, trambolin, kutuk, bak, yapisti, garson, bumerang, semsiye
    /// Dock'un üstünde boydan boya gezinti
    case tur
    /// Claude'un ya da ChatGPT'nin haberi: işi bitti ya da seni bekliyor
    case mujde, cagir
    case klasor, sohbet, muzik, kol, sekme, ampul, ozcekim, kod, misir, kalem, toplanti, tamirci, ressam, okur, hesap, sikistir, yonetmen, koruma
    static let kucukler: [Gosteri] = [.selam, .etraf, .gez, .hapsir, .inat, .nobet]
    static let buyukler: [Gosteri] = [.yanma, .koz, .otur, .ritim, .sevin, .trambolin, .kutuk, .bak, .yapisti, .garson, .bumerang, .semsiye]
    var kucuk: Bool { Self.kucukler.contains(self) }
    var simgesiz: Bool { kucuk || self == .yanma || self == .koz || self == .tur }
    var haberci: Bool { self == .mujde || self == .cagir }
    var uygulamali: Bool { !kucuk && !Self.buyukler.contains(self) && self != .tur && !haberci }
    static func uygulama(_ c: Cesit?) -> Gosteri? {
        switch c {
        case .klasor, .posta, .indirme: .klasor
        case .sohbet: .sohbet
        case .muzik: .muzik
        case .oyun: .kol
        case .tarayici: .sekme
        case .zeka: .ampul
        case .mesaj, .sosyal, .foto: .ozcekim
        case .toplanti: .toplanti
        case .kod, .uzak: .kod
        case .film: .misir
        case .kurgu: .yonetmen
        case .yazi: .kalem
        case .okuma: .okur
        case .tablo: .hesap
        case .arsiv: .sikistir
        case .cizim: .ressam
        case .ayar, .kati: .tamirci
        case .guvenlik: .koruma
        case .magaza, nil: nil
        }
    }
    /// Aynı gösteri en az kaç saniye sonra yeniden gelir
    func ara(_ oyuncu: Bool) -> Double { uygulamali ? (oyuncu ? 720 : 1800) : self == .yanma ? (oyuncu ? 3600 : 7200) : self == .tur ? (oyuncu ? 240 : 480) : kucuk ? 60 : (oyuncu ? 1800 : 3600) }
    /// klip ve kaç kez
    func klipler(_ tur: Int) -> [(String, Int)] {
        switch self {
        case .gez: [("etraf", 1)]
        case .tur: [("etraf", 1), ("selam", 1)]
        case .yanma: [("yanma", 1), ("dogus", 1)]
        case .koz: [("koz1", 1), ("koz2", 1)]
        case .otur: [("cik", 1), ("oturBas", 1), ("oturur", tur + 1), ("kalk", 1), ("in", 1)]
        case .ritim: [("cik", 1), ("ritim", tur + 1), ("in", 1)]
        case .sevin: [("cik", 1), ("oturBas", 1), ("sevin", 1), ("in", 1)]
        case .mujde: [("cik", 1), ("oturBas", 1), ("sevin", 1), ("selam", 2), ("in", 1)]
        case .cagir: [("cik", 1), ("selam", 4), ("in", 1)]
        case .trambolin: [("cik", 1), ("trambolin", 1), ("in", 1)]
        case .kutuk: [("cik", 1), ("kutuk", 1)]
        case .klasor: [("cik", 1), ("klasor", 1), ("klasor2", 1), ("in", 1)]
        case .muzik: [("cik", 1), ("muzBas", 1), ("muzik", 2), ("muzSon", 1), ("in", 1)]
        case .toplanti: [("cik", 1), ("toplanti", 1)]
        case .selam, .etraf, .hapsir, .inat, .nobet, .bak, .yapisti, .garson, .bumerang, .semsiye: [(rawValue, 1)]
        default: [("cik", 1), (rawValue, 1), ("in", 1)]
        }
    }
}

final class Motor {
    /// simgenin tepesi yerden 34,6 birim yukarıdadır
    static let TEPE: Float = 34.6, SIMGE: Float = -46.2, SAKIN = ["dur", "kirp", "etraf"], UYKU = ["uyuBas", "uyur", "uyan"]
    static let ADIMLAR = ["yur", "kos"].flatMap { k in ["Bas", "", "Dur"].flatMap { [k + $0 + "L", k + $0 + "R"] } }
    /// Bir maskotta bulunması gereken bütün klipler
    static let HEPSI = Array(Set(SAKIN + UYKU + ADIMLAR + ["gel"] + Gosteri.allCases.flatMap { $0.klipler(1).map(\.0) }))
    private enum Adim { case oyna(String, Int), git(Float), simge(Bool), bekle(Double) }
    private struct Yol { var a: Float, b: Float, l: [(String, Float, Float)], i = 0 }

    let d: Dosya
    private(set) var klip = "dur", kare: Float = 0, sahne = Sahne()
    private var tekrar = 0, yer: Float = 0, kay: Float = 0, yol: Yol?, adimlar: [Adim] = []
    private(set) var oynayan: Gosteri?, uyuyor = false
    /// simgenin tepesinde, haberini söylüyor
    var konusuyor: Bool { oynayan?.haberci == true && ["oturBas", "sevin", "selam"].contains(klip) }
    /// Boş gezintiyi keser, evine döner; başladığı oyunu yarıda bırakmaz
    func toparla() { if oynayan == .tur || oynayan == .gez, !adimlar.isEmpty { adimlar = [.git(0)] } }
    /// simge yerden ne kadar çıktı ve nereye gidiyor
    private(set) var cikis: Float = 0
    private var cikisHizi: Float = 0, cikacak = false
    private var kirp = 3.0, bakin = 20.0, saat = 0.0, beklenen: Double?
    private(set) var sonlar: [(Gosteri, Double)] = []
    var oyuncu = false, sade = false
    /// sıradaki yolu dalarak mı gidecek (yalnız Manta)
    private var dalacak = false
    /// evinden ekranın sağ ucuna kalan yer, birim
    var sagYer: Float = 200
    /// evinin solunda gezebileceği yer, birim; Dock'un yanındaysa yoktur
    var solYer: Float = 0
    /// simgenin çıktığı yer ve bu gösteride gidilen en sol, en sağ nokta
    private(set) var simgeYeri = Motor.SIMGE, uzanti: (Float, Float) = (0, 0)
    var zaman: Double { saat }

    init(_ d: Dosya) { self.d = d; for k in Self.SAKIN { onden(k) } }

    private func onden(_ k: String, _ parca: Int = 0) { if let k = d.klipler[k] { d.iste(k, parca) } }
    var bosta: Bool { oynayan == nil && adimlar.isEmpty && yol == nil && !uyuyor && klip != "uyan" && cikis == 0 }
    /// Hızlı akan bir hareket mi var, yoksa seyrek bakmak yeter mi?
    var canli: Bool { yol != nil || (klip != "dur" && klip != "uyur") || (cikis > 0 && cikis < 1) || cikisHizi != 0 || !adimlar.isEmpty }
    var x: Float = 0
    func dinlendi(_ g: Gosteri) -> Bool { sonlar.last { $0.0 == g }.map { saat - $0.1 > g.ara(oyuncu) } ?? true }
    func hicOlmadi(_ g: Gosteri) -> Bool { !sonlar.contains { $0.0 == g } }
    var sonGosteriden: Double { sonlar.last { !$0.0.kucuk }.map { saat - $0.1 } ?? 1e9 }
    func sec(_ l: [Gosteri]) -> Gosteri? {
        let u = l.filter { dinlendi($0) }
        return u.randomElement() ?? sonlar.first { l.contains($0.0) && $0.0 != .yanma }?.0
    }
    /// `b`: gösterinin yapılacağı yer. Uzaksa önce oraya gider, bitince evine döner.
    func basla(_ g: Gosteri, _ b: Float = 0) {
        guard bosta, !sade else { return }
        if g == .tur && solYer < 260 { return }
        let l = g.klipler(Int.random(in: 1...3))
        guard l.allSatisfy({ d.klipler[$0.0] != nil }) else { return }
        for (k, _) in l { onden(k) }
        dalacak = d.klipler["dalisR"] != nil && Int.random(in: 0..<5) == 0
        if dalacak { onden("dalisR"); onden("dalisL") }
        for k in ["yurBasL", "yurL", "yurDurL", "yurBasR", "yurR", "yurDurR"] where !g.simgesiz || g == .gez { onden(k) }
        simgeYeri = b + Self.SIMGE; uzanti = (min(0, b), max(0, b))
        if g == .tur {
            // iki üç yerde durup bakınır; duraklar birbirinden uzak olsun
            let uc = -solYer + 24, orta = uc / 2
            var l = [Float.random(in: uc...(uc * 0.75)), Float.random(in: (orta - 60)...(orta + 60))]
            if Bool.random() { l.reverse() }
            if Bool.random() { l.insert(Float.random(in: (uc * 0.3)...(uc * 0.2)), at: 0) }
            uzanti.0 = l.min()!
            adimlar = l.flatMap { [.git($0), .oyna(Bool.random() ? "etraf" : "selam", 1)] } + [.git(0)]
        }
        else if g == .gez { 
            // Dock'un üstündeyse biraz açılır, dar yerde evinin önünde dolanır
            let nere = solYer > 260 ? -Float.random(in: 130...min(solYer - 24, 520)) : Float(([-58, -34] + (sagYer > 56 ? [30] : [])).randomElement()!)
            uzanti.0 = min(0, nere); adimlar = [.git(nere), .oyna("etraf", 1), .git(0)]
        }
        else if g.simgesiz {
            // sağa koştuğu gösteride ekrandan çıkmasın diye önce sola açılır
            let k = max(-90, sagYer - (g == .yanma ? 106 : g == .koz ? 42 : 24))
            adimlar = l.map { .oyna($0.0, $0.1) }
            if k < -3 { adimlar = [.git(k)] + adimlar + [.git(0)] }
        }
        else {
            adimlar = [.simge(true), .bekle(0.35), .git(simgeYeri)] + l.map { .oyna($0.0, $0.1) } + [.git(b), .simge(false)]
            if b != 0 { adimlar = (abs(b) > 500 && Bool.random() ? [.git(b * .random(in: 0.4...0.6)), .oyna("etraf", 1)] : []) + [.git(b)] + adimlar + [.git(0)] }
        }
        oynayan = g
        sonlar.removeAll { $0.0 == g }; sonlar.append((g, saat))
        if klip == "dur" { tekrar = 0; siradaki() }
    }
    func uyu() {
        guard bosta, !sade else { return }
        Self.UYKU.forEach { onden($0) }
        if klip == "dur", Self.UYKU.allSatisfy({ d.var_mi(d.klipler[$0]!, 0) }) { uyuyor = true; oynat("uyuBas", 1) }
    }
    func uyan() { if uyuyor && klip == "uyur" { uyuyor = false; oynat("uyan", 1) } }
    /// Ekrana ilk gelişi: yerden fırlar
    func gel() { eve(); if d.klipler["gel"] != nil { oynat("gel", 1) } }
    func eve() { adimlar = []; yol = nil; oynayan = nil; uyuyor = false; yer = 0; kay = 0; cikis = 0; cikisHizi = 0; cikacak = false; oynat("dur", 1); sahne = Sahne(); x = 0; uzanti = (0, 0) }

    private func oynat(_ k: String, _ n: Int) { (klip, kare, tekrar) = (k, 0, max(0, n - 1)); onden(k); onden(k, 1) }
    private func siradaki() {
        if uyuyor { return oynat("uyur", 1) }
        if case .oyna(let k, let n)? = adimlar.first { adimlar.removeFirst(); oynat(k, n); if case .oyna(let s, _)? = adimlar.first { onden(s) }; return }
        if adimlar.isEmpty { oynayan = nil }
        oynat("dur", 1)
    }
    /// Bir yerden bir yere: başlama, tam sayıda adım, durma. Artan mesafe bütün yola yayılır, ayak kaymaz.
    private func yolaCik(_ b: Float) {
        let fark = b - yer - kay
        if abs(fark) < 1.5 { yer = b; kay = 0; return siradaki() }
        // Manta uzağa kimi zaman dalarak gider: Dock'un üstünden suya girer, varacağı yerde çıkar. Eve hep yüzerek döner.
        let dal = fark > 0 ? "dalisR" : "dalisL", dalsin = dalacak; dalacak = false
        if dalsin, abs(fark) > 100, abs(fark) < 900, !adimlar.isEmpty, d.klipler[dal] != nil { oynat(dal, 1); yol = Yol(a: yer, b: b, l: [(dal, 0, 1)]); return }
        let y = fark > 0 ? "R" : "L", kos = abs(fark) > 82 ? "kos" : "yur"
        let (ba, de, du) = (kos + "Bas" + y, kos + y, kos + "Dur" + y)
        func en(_ k: String) -> Float { abs(d.klipler[k]?.son ?? 1) }
        let n = max(0, Int(((abs(fark) - en(ba) - en(du)) / en(de)).rounded())), top = en(ba) + en(du) + Float(n) * en(de)
        var l = [(ba, Float(0), en(ba) / top)]
        for i in 0..<n { let a = (en(ba) + Float(i) * en(de)) / top; l.append((de, a, a + en(de) / top)) }
        l.append((du, 1 - en(du) / top, 1))
        l.forEach { onden($0.0) }
        oynat(ba, 1)
        yol = Yol(a: yer, b: b, l: l)
    }
    private func simgeyi(_ dt: Float) {
        guard cikacak ? cikis != 1 || cikisHizi != 0 : cikis != 0 else { return }
        if cikacak {
            // yayla çıkar, hafifçe taşıp oturur
            cikisHizi += ((1 - cikis) * 420 - cikisHizi * 25) * dt; cikis += cikisHizi * dt
            if abs(1 - cikis) < 0.002 && abs(cikisHizi) < 0.05 { cikis = 1; cikisHizi = 0 }
        } else { cikisHizi = 0; cikis = max(0, cikis - dt * (1.5 + 6 * (1 - cikis))) }
    }

    /// Sıradaki klibi elinin altında tutar, geçişte beklenmesin
    private func hazirla() {
        if uyuyor { return onden("uyan") }
        onden("dur")
        for a in adimlar.prefix(3) {
            if case .oyna(let k, _) = a { return onden(k) }
            if case .git(let b) = a { let y = b > yer + kay ? "R" : "L", h = abs(b - yer - kay) > 82 ? "kos" : "yur"; for k in ["Bas", "", "Dur"] { onden(h + k + y) }; return }
        }
        if let l = yol?.l { for k in l { onden(k.0) } }
        if oynayan == nil { onden("kirp"); if saat > bakin - 1.5 { onden("etraf") } }
    }
    func adim(_ dt: Float) {
        saat += Double(dt)
        hazirla()
        var kalan = dt
        while kalan > 0 { let p = min(kalan, 1 / 120); simgeyi(p); kalan -= p }
        if klip == "dur" && yol == nil {
            switch adimlar.first {
            case .git(let b): adimlar.removeFirst(); yolaCik(b)
            case .simge(let c): adimlar.removeFirst(); cikacak = c
            case .bekle(let s): if beklenen == nil { beklenen = saat + s } else if saat >= beklenen! { beklenen = nil; adimlar.removeFirst() }
            case .oyna: siradaki()
            case nil:
                if oynayan != nil { oynayan = nil }
                if !uyuyor && !sade {
                    if saat > kirp { if kare < 2 || kare.truncatingRemainder(dividingBy: 120) < 5 { kirp = saat + .random(in: 2.4...6.5); oynat("kirp", 1) } }
                    else if saat > bakin { bakin = saat + .random(in: 28...70); oynat("etraf", 1) }
                }
            }
        }
        guard var k = d.klipler[klip] else { return eve() }
        // kareler daha açılmadıysa zaman durur, atlamaz
        let parca = Int(kare) / d.parca
        guard d.var_mi(k, parca) else { d.iste(k, parca); return }
        kare += dt * 60
        while kare >= Float(k.n) {
            kare -= Float(k.n)
            let kal = kare
            if yol != nil {
                yol!.i += 1
                if yol!.i < yol!.l.count { klip = yol!.l[yol!.i].0 } else { yer = yol!.b; yol = nil; kay = 0; siradaki(); kare = klip == "dur" ? 0 : kal }
            } else if tekrar > 0 { tekrar -= 1 }
            else { kay += k.son; siradaki(); kare = klip == "dur" ? 0 : kal }
            k = d.klipler[klip]!
        }
        if k.n > d.parca { let s = Int(kare) / d.parca + 1; onden(klip, s * d.parca < k.n ? s : (tekrar > 0 || k.dongu ? 0 : s)) }
        sahne = k.sahne[min(Int(kare), k.n - 1)]
        // Windows'ta çubuğun üst kenarına çıkar; burada zemin zaten Dock'un üst kenarıdır
        if klip.hasPrefix("dalis") { sahne.y = 0 }
        // haberini simgenin üstünde el sallayarak verir
        if klip == "selam", oynayan?.haberci == true { sahne.y += Self.TEPE }
        if let y = yol { let (_, a, b) = y.l[y.i]; let t = a + (b - a) * min(1, max(0, sahne.x / (k.son == 0 ? 1 : k.son))); x = y.a + (y.b - y.a) * t + kay * (1 - t) }
        else { x = yer + kay + sahne.x }
    }
}
