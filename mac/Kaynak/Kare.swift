// Maskotların kareleri: her birinin kendi dosyasından parça parça açılır, bellekte yalnız yakında gerekecek olanlar durur.
import Foundation
import Compression

/// Simgenin hâli: kayması, açısı, ezilmesi, boyu; `m` ortasından, yoksa tabanından döner
struct Tut { var x: Float = 0, y: Float = 0, e: Float = 0, q: Float = 0, s: Float = 1; var m = false }
struct Sahne { var x: Float = 0, y: Float = 0, ik = Tut(), on = false }

final class Klip {
    let ad: String, n: Int, dongu: Bool, yan: Float, ust: Float, alt: Float, en: Int, boy: Int
    let sahne: [Sahne], parcalar: [Range<Int>]
    init(ad: String, n: Int, dongu: Bool, yan: Float, ust: Float, alt: Float, en: Int, boy: Int, sahne: [Sahne], parcalar: [Range<Int>]) {
        (self.ad, self.n, self.dongu, self.yan, self.ust, self.alt, self.en, self.boy, self.sahne, self.parcalar) = (ad, n, dongu, yan, ust, alt, en, boy, sahne, parcalar)
    }
    var son: Float { sahne.last?.x ?? 0 }
}

struct Maskot { let kod: String, ad: String, en: Float }
/// Seçilebilen maskotlar; `en` birim olarak genişliği. Dosyası olmayan panelde görünmez.
let MASKOTLAR = [Maskot(kod: "fitil", ad: "Fitil", en: 33.6), Maskot(kod: "pervane", ad: "Pervane", en: 40.6), Maskot(kod: "tuplu", ad: "Tüplü", en: 37.8), Maskot(kod: "pati", ad: "Pati", en: 37.8), Maskot(kod: "filiz", ad: "Filiz", en: 36.4), Maskot(kod: "pof", ad: "Pof", en: 37.8), Maskot(kod: "manta", ad: "Manta", en: 42)]
func kareYolu(_ kod: String) -> URL {
    let ek = kod == "kartlar" ? "ftm" : "bin"
    return Bundle.main.url(forResource: kod, withExtension: ek) ?? URL(fileURLWithPath: "\(kod).\(ek)")
}
let OLANLAR = MASKOTLAR.filter { FileManager.default.fileExists(atPath: kareYolu($0.kod).path) }

final class Dosya: @unchecked Sendable {
    /// Kare 46 birim en, 50 birim boydur; ortası x=0, ayağının bastığı çizgi yukarıdan 45
    static let en: Float = 46, boy: Float = 50, taban: Float = 45
    let kod: String, pk: Float, parca: Int, klipler: [String: Klip]
    private let veri: Data, video: Bool
    private var bellek: [String: (v: [UInt8], son: Double)] = [:]
    private var yolda: Set<String> = [], uyanik = true
    private let kilit = NSLock()
    private let sira = DispatchQueue(label: "fitil.kare", qos: .userInitiated)

    /// `sart`: olmazsa olmaz klipler. Biri eksikse maskot hiç açılmaz, ortada kalmaz.
    init?(_ kod: String, sart: [String] = Motor.HEPSI) {
        guard let d = try? Data(contentsOf: kareYolu(kod), options: .alwaysMapped), d.count > 16 else { return nil }
        let yeni = d.prefix(4) == Data("FTL3".utf8)
        guard yeni || d.prefix(4) == Data("FTM1".utf8) else { return nil }
        video = yeni
        func u8(_ i: Int) -> Int { Int(d[i]) }
        func u16(_ i: Int) -> Int { u8(i) | u8(i + 1) << 8 }
        func u32(_ i: Int) -> Int { u16(i) | u16(i + 2) << 16 }
        func i16(_ i: Int) -> Float { Float(Int16(truncatingIfNeeded: u16(i))) }
        pk = Float(bitPattern: UInt32(u32(8)))
        guard pk > 0.5, pk < 50 else { return nil }
        let n = yeni ? u32(12) : u16(12); parca = yeni ? 120 : u16(14)
        let bas = 16 + 30 * n
        guard n <= 200, d.count > bas, parca > 0 else { return nil }
        var l: [String: Klip] = [:]
        for k in 0..<n {
            let o = 16 + 30 * k
            let a = o + (yeni ? 10 : 12)
            let ad = String(decoding: d[o..<a].prefix { $0 != 0 }, as: UTF8.self)
            let kn = u16(a), pn = (kn + parca - 1) / parca
            let yan = Float(u8(a+3)), ust = Float(u8(a+6)), alt = Float(u8(a+7))
            let e = yeni ? u16(4) + Int((2 * yan * pk).rounded()) : u16(o+20)
            let h = yeni ? u16(6) + Int(((ust + alt) * pk).rounded()) : u16(o+22)
            var y = bas + u32(o + (yeni ? 18 : 26))
            guard kn > 0, (1...2048).contains(e), (1...2048).contains(h),
                  min(parca,kn)*e*h*3 <= 1 << 28, y + kn*40 <= d.count,
                  (yeni ? u32(o+22) == kn*40 : u16(o+24) == pn) else { return nil }
            let sahne = (0..<kn).map { f -> Sahne in
                let v = { (i: Int) in i16(y + (f * 20 + i) * 2) }
                return Sahne(x: v(0) / 100, y: v(1) / 100, ik: Tut(x: v(2) / 100, y: v(3) / 100, e: v(4) / 500, q: v(5) / 1000, s: v(6) / 1000, m: v(7) != 0), on: v(19) != 0)
            }
            y += kn * 40
            var p: [Range<Int>] = []
            if yeni {
                let son = y + u32(o+26)
                guard son <= d.count else { return nil }
                y += 8 // Windows parıltı payları
                for ilk in stride(from: 0, to: kn, by: parca) {
                    guard y + 4 <= son else { return nil }
                    let adet = min(parca, kn-ilk)
                    let dizin = y + 4 + u32(y) // önce boş yerlerin maskesi
                    var z = dizin + 4 * adet
                    guard z <= son else { return nil }
                    for i in 0..<adet { z += u32(dizin+4*i) & 0xffffff }
                    guard z <= son else { return nil }
                    p.append(y..<z); y = z
                }
                guard y == son else { return nil }
            } else {
                var z = y + pn*4
                guard z <= d.count else { return nil }
                for i in 0..<pn { let b = u32(y + i*4); p.append(z..<z+b); z += b }
                guard z <= d.count else { return nil }
            }
            l[ad] = Klip(ad: ad, n: kn, dongu: d[a+2] != 0, yan: yan, ust: ust, alt: alt, en: e, boy: h, sahne: sahne, parcalar: p)
        }
        guard sart.allSatisfy({ l[$0] != nil }), Motor.ADIMLAR.allSatisfy({ !sart.contains($0) || l[$0]!.son != 0 }) else { return nil }
        self.kod = kod
        klipler = l
        veri = d
    }

    private func ac(_ k: Klip, _ i: Int) -> [UInt8]? {
        let kare = k.en * k.boy, n = min(parca, k.n - i * parca), boy = kare * n * 3
        let r = k.parcalar[i]
        if video { return Video.ac(Array(veri[r]), k.en, k.boy, n) }
        var o = [UInt8](repeating: 0, count: boy)
        let yazilan = o.withUnsafeMutableBufferPointer { h in veri.withUnsafeBytes { s in
            compression_decode_buffer(h.baseAddress!, boy, s.bindMemory(to: UInt8.self).baseAddress! + r.lowerBound, r.count, nil, COMPRESSION_LZMA) } }
        guard yazilan == boy else { return nil }
        // kareler farkları toplanarak kurulur
        o.withUnsafeMutableBufferPointer { p in
            for kat in 0..<3 { let b = kat * n * kare; for j in stride(from: b + kare, to: b + n * kare, by: 1) { p[j] = p[j] &+ p[j - kare] } }
        }
        return o
    }
    /// Sınama için: bütün parçalar çözülüyor ve hiçbir klip boş çıkmıyor mu
    var saglam: Bool {
        klipler.values.allSatisfy { k in
            var dolu = false
            for i in k.parcalar.indices {
                guard autoreleasepool(invoking: { () -> Bool in
                    guard let v = ac(k, i) else { return false }
                    dolu = dolu || v.contains { $0 != 0 }; return true
                }) else { return false }
            }
            return dolu
        }
    }
    private func ad(_ k: Klip, _ i: Int) -> String { "\(k.ad)/\(i)" }
    private func simdi() -> Double { ProcessInfo.processInfo.systemUptime }

    /// Arkada hazırlanmasını ister
    func iste(_ k: Klip, _ i: Int) {
        guard i >= 0, i < k.parcalar.count else { return }
        let a = ad(k, i)
        kilit.lock(); defer { kilit.unlock() }
        if bellek[a] != nil { bellek[a]!.son = simdi(); return }
        guard uyanik, yolda.insert(a).inserted else { return }
        sira.async { [self] in
            kilit.lock(); let gerek = uyanik; if !gerek { yolda.remove(a) }; kilit.unlock()
            guard gerek else { return }
            // açılamayan parça boş geçilir, hareket orada takılıp kalmaz
            let v = ac(k, i) ?? [UInt8](repeating: 0, count: k.en * k.boy * 3 * min(parca, k.n - i * parca))
            kilit.lock(); yolda.remove(a); if uyanik { bellek[a] = (v, simdi()) }; kilit.unlock()
        }
    }
    func var_mi(_ k: Klip, _ i: Int) -> Bool { kilit.lock(); defer { kilit.unlock() }; return bellek[ad(k, i)] != nil }
    /// Karenin üç katmanı; hazır değilse boş
    func kare<R>(_ k: Klip, _ f: Int, _ is_: (UnsafePointer<UInt8>, Int) -> R) -> R? {
        let i = f / parca, a = ad(k, i)
        kilit.lock()
        guard let b = bellek[a] else { kilit.unlock(); iste(k, i); return nil }
        bellek[a]!.son = simdi()
        kilit.unlock()
        let n = min(parca, k.n - i * parca), kare = k.en * k.boy
        return b.v.withUnsafeBufferPointer { is_($0.baseAddress! + (f % parca) * kare, n * kare) }
    }
    /// Maskot kapalıyken bellekte tek kare durmaz: hazırdakiler bırakılır, yoldakiler atılır, yenisi istenmez.
    func uyandir(_ e: Bool) { kilit.lock(); uyanik = e; if !e { bellek = [:] }; kilit.unlock() }
    /// Çoktandır bakılmayan parçalar bellekten düşer
    func topla(_ sn: Double) { kilit.lock(); let s = simdi(); bellek = bellek.filter { s - $0.value.son < sn }; kilit.unlock() }
    var boyut: Int { kilit.lock(); defer { kilit.unlock() }; return bellek.values.reduce(0) { $0 + $1.v.count } }
}
