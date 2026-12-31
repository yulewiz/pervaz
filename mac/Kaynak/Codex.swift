// ChatGPT uygulamasındaki Codex'in çalışıp çalışmadığı. Codex her işin kaydını ~/.codex içinde tutar; yalnız "başladı, bitti,
// durduruldu, soru sordu" satırlarının türüne ve işin adına bakılır, sohbetin içi hiçbir yere alınmaz. Kurallar src/codex.rs ile aynı:
// başka programların arkada çalıştırdığı Codex işleri ve alt ajanlar sayılmaz.
import Foundation
import CoreServices

enum Kayit: Equatable { case basladi, bitti, /** yarıda kaldı: limit doldu, bağlantı koptu */ hata, durdu, /** cevabı bu numarayla dönecekse numarası */ soru(String?), yanit(String), cevap }
private let ISO: ISO8601DateFormatter = { let f = ISO8601DateFormatter(); f.formatOptions = [.withInternetDateTime, .withFractionalSeconds]; return f }()
/// Uzun satırlar çözülmeden elenir: aranan türlerden hiçbiri geçmiyorsa bakılmaz
private let TURLER = ["\"task_started\"", "\"task_complete\"", "\"turn_aborted\"", "\"request_user_input", "\"function_call_output\"", "<send_user_message_question_reply"].map { Data($0.utf8) }
func cozKayit(_ d: Data) -> (an: Int, ne: Kayit)? {
    guard TURLER.contains(where: { d.range(of: $0) != nil }), let o = try? JSONSerialization.jsonObject(with: d) as? [String: Any],
          let tur = o["type"] as? String, let p = o["payload"] as? [String: Any], let ic = p["type"] as? String, let an = (o["timestamp"] as? String).flatMap(ISO.date(from:)) else { return nil }
    let ne: Kayit
    switch (tur, ic) {
    case ("event_msg", "task_started"): ne = .basladi
    case ("event_msg", "task_complete"): ne = p["error"] == nil || p["error"] is NSNull ? .bitti : .hata
    case ("event_msg", "turn_aborted"): ne = .durdu
    case ("response_item", "function_call"):
        switch p["name"] as? String {
        case "request_user_input": guard let k = p["call_id"] as? String else { return nil }; ne = .soru(k)
        // sorup çalışmayı sürdürür, cevap sonradan sohbete düşer
        case "request_user_input_async": ne = .soru(nil)
        default: return nil
        }
    case ("response_item", "function_call_output"): guard let k = p["call_id"] as? String else { return nil }; ne = .yanit(k)
    case ("response_item", "message"):
        guard p["role"] as? String == "user", let c = (p["content"] as? [[String: Any]])?.first?["text"] as? String, c.hasPrefix("<send_user_message_question_reply") else { return nil }
        ne = .cevap
    default: return nil
    }
    return (Int((an.timeIntervalSince1970 * 1000).rounded()), ne)
}

/// Codex'in açık bir işi
struct CodexIsi {
    /// ilk görüldüğünde bundan eski olan soru çoktan unutulmuştur
    static let eskiSoru = 600_000
    let yol: String
    var okunan: UInt64 = 0, /** son bakıştaki boyu */ boy: UInt64 = 0, hal = Hal.bos, an = 0, son = Son.bitti, soru: String?, /** son başladığı an */ bas: Int?, kilitsiz: Int?
    /// son bakıştan beri sırayla geçtiği hâller: arada başlayıp biten iş de kaçmaz
    var gecis: [(hal: Hal, an: Int, son: Son)] = []
    /// Durum değiştiyse doğru
    @discardableResult mutating func isle(_ an: Int, _ k: Kayit) -> Bool {
        switch k {
        case .basladi: (hal, bas) = (.calisiyor, an)
        case .bitti: (hal, son) = (.bos, .bitti)
        case .hata: (hal, son) = (.bos, .hata)
        case .durdu: (hal, son) = (.bos, .durdu)
        case .soru(let no): (hal, soru) = (.bekliyor, no)
        case .yanit(let no): guard hal == .bekliyor, soru == no else { return false }; hal = .calisiyor
        case .cevap: guard hal == .bekliyor, soru == nil else { return false }; hal = .calisiyor
        }
        self.an = an
        return true
    }
    private static func oku(_ f: FileHandle, _ bas: UInt64, _ n: UInt64) -> Data? { (try? f.seek(toOffset: bas)).flatMap { try? f.read(upToCount: Int(n - bas)) } }
    /// Kaydın sonundan geriye doğru son duruma bakar
    init?(_ yol: String, _ simdi: Int) {
        guard let f = FileHandle(forReadingAtPath: yol), let n = try? f.seekToEnd() else { return nil }
        defer { try? f.close() }
        self.yol = yol
        var pay: UInt64 = 512 << 10
        while true {
            let bas = n > pay ? n - pay : 0
            guard let b = n == 0 ? Data() : Self.oku(f, bas, n) else { return nil }
            let sonu = b.lastIndex(of: 10).map { b.distance(from: b.startIndex, to: $0) + 1 } ?? 0
            var var_ = false
            // ortasından başlanan satır atlanır
            for s in b.prefix(sonu).split(separator: 10, omittingEmptySubsequences: false).dropFirst(bas > 0 ? 1 : 0) {
                guard let (an, k) = cozKayit(s) else { continue }
                switch k { case .yanit, .cevap: break; default: var_ = true }
                isle(an, k)
            }
            if !var_, bas > 0, pay < 64 << 20 { pay = min(pay * 8, 64 << 20); continue }
            if hal == .bekliyor, simdi - an > Self.eskiSoru { hal = .calisiyor }
            (okunan, boy) = (bas + UInt64(sonu), n)
            // geçmişi söylenmez, yalnız süren işin ne zaman başladığı ve sorusu bilinir; başı bu kadar geride kalan iş uzundur
            if hal != .bos { gecis.append((.calisiyor, self.bas ?? 0, son)) }
            if hal == .bekliyor { gecis.append((hal, an, son)) }
            return
        }
    }
    /// Son bakıştan beri eklenen satırlar; yarım satır sonraki bakışa kalır
    mutating func oku(_ simdi: Int) {
        guard let f = FileHandle(forReadingAtPath: yol) else { return }
        defer { try? f.close() }
        guard let n = try? f.seekToEnd(), n != boy else { return }
        if n < okunan || n - okunan > 64 << 20 { let k = kilitsiz; if let y = CodexIsi(yol, simdi) { self = y; kilitsiz = k }; return }
        guard let b = Self.oku(f, okunan, n) else { return }
        boy = n
        guard let s = b.lastIndex(of: 10) else { return }
        for l in b[..<s].split(separator: 10) { if let (an, k) = cozKayit(l), isle(an, k) { gecis.append((hal, self.an, son)) } }
        okunan += UInt64(b.distance(from: b.startIndex, to: s)) + 1
    }
}
/// Uygulamadan başlatılan bir iş mi? Kaydın ilk satırı daha yazılmadıysa bilinmez.
private func uygulamadan(_ yol: String) -> Bool? {
    guard let f = FileHandle(forReadingAtPath: yol) else { return nil }
    defer { try? f.close() }
    guard let b = try? f.read(upToCount: 4 << 20), let s = b.firstIndex(of: 10), let o = try? JSONSerialization.jsonObject(with: b[..<s]) as? [String: Any], let p = o["payload"] as? [String: Any], let k = p["originator"] as? String else { return nil }
    // alt ajanın kaynağı yazı değil nesnedir
    return k == "Codex Desktop" && p["source"] is String
}

struct CodexIsleri {
    /// kilidi kalkan iş bu kadar daha izlenir: biterken kapanan işin haberi kaybolmaz
    static let kilitsizSure = 6_000
    let kok: String
    private(set) var l: [String: CodexIsi] = [:], degil: Set<String> = [], kilitli: Set<String> = []
    private var aranan: [String: (ilk: Int, sonraki: Int)] = [:], takip = Takip()
    init(_ kok: String) { self.kok = kok }
    /// Hep aynı iş için aynı numara; eksidir, Claude oturumlarınınkiyle karışmaz
    static func numara(_ k: String) -> Int32 { Int32(bitPattern: (UInt32(k.suffix(8), radix: 16) ?? 1) | 1 << 31) }
    /// Kaydın dosyası: yıl/ay/gün klasörlerinde, en yeniden başlanır. `gun`: en çok kaç gün geriye bakılacağı.
    private func bul(_ k: String, _ gun: Int) -> String? {
        let fm = FileManager.default; var gun = gun
        func ic(_ y: String, _ kat: Int) -> String? {
            if gun == 0 { return nil }
            let a = (try? fm.contentsOfDirectory(atPath: y)) ?? []
            if kat == 0 { gun -= 1; return a.first { $0.hasSuffix(k + ".jsonl") }.map { y + "/" + $0 } }
            for x in a.sorted(by: >) { if let b = ic(y + "/" + x, kat - 1) { return b } }
            return nil
        }
        return ic(kok + "/sessions", 3)
    }
    /// İşin adı, uygulamanın kendi listesinden; adı değişen iş yeniden yazılır, sonuncusu geçerlidir
    func adi(_ k: String) -> String {
        guard let d = FileManager.default.contents(atPath: kok + "/session_index.jsonl") else { return "" }
        for s in d.split(separator: 10).reversed() where s.range(of: Data(k.utf8)) != nil {
            if let o = try? JSONSerialization.jsonObject(with: s) as? [String: Any], o["id"] as? String == k { return ((o["thread_name"] as? String) ?? "").split(whereSeparator: \.isWhitespace).joined(separator: " ") }
        }
        return ""
    }
    /// Söylenecekler ve bir sonraki bakışa kadar beklenecek süre
    mutating func bak(_ simdi: Int) -> ([Olan], Double) {
        // açık her işin bir kilit dosyası durur; içine bakılmaz
        let yer = kok + "/thread-writer-locks"
        if let a = try? FileManager.default.contentsOfDirectory(atPath: yer) { kilitli = Set(a.filter { $0.hasSuffix(".lock") }.map { String($0.dropLast(5)) }.filter { $0.count == 36 && $0.allSatisfy { $0.isHexDigit || $0 == "-" } }) }
        // o an okunamadıysa açık işler kapanmış sayılmaz
        else if !FileManager.default.fileExists(atPath: yer) { kilitli = [] }
        degil.formIntersection(kilitli)
        aranan = aranan.filter { kilitli.contains($0.key) }
        for k in kilitli where l[k] == nil && !degil.contains(k) && simdi >= aranan[k]?.sonraki ?? 0 {
            // yeni işin kaydı bugüne açılır: ilk bakıştan sonra bütün geçmiş yeniden taranmaz
            if let y = bul(k, aranan[k] == nil ? .max : 2), let u = uygulamadan(y) {
                if !u { degil.insert(k); aranan[k] = nil; continue }
                if let i = CodexIsi(y, simdi) { l[k] = i; aranan[k] = nil; continue }
            }
            // yeni işin kaydı kilidinden az sonra açılır
            let ilk = aranan[k]?.ilk ?? simdi
            aranan[k] = (ilk, simdi + (simdi - ilk < 30_000 ? 1_000 : 60_000))
        }
        for k in l.keys { l[k]!.oku(simdi); l[k]!.kilitsiz = kilitli.contains(k) ? nil : l[k]!.kilitsiz ?? simdi }
        l = l.filter { $0.value.kilitsiz.map { simdi - $0 < Self.kilitsizSure } ?? true }
        var olan: [Olan] = []
        for k in l.keys { for g in l[k]!.gecis { takip.gec(Oturum(no: Self.numara(k), ad: "", hal: g.hal, izin: false, an: g.an, son: g.son), &olan) }; l[k]!.gecis = [] }
        let (yeni, bekleyen) = takip.bak(l.map { Oturum(no: Self.numara($0.key), ad: "", hal: $0.value.hal, izin: false, an: $0.value.an, son: $0.value.son) }, simdi, yasar: { _ in false })
        olan = (olan + yeni).map { o in
            guard case .haber(var h) = o, let k = l.keys.first(where: { Self.numara($0) == h.no }) else { return o }
            h.ad = adi(k); return .haber(h)
        }
        return (olan, bekleyen ? 0.5 : !aranan.isEmpty || l.values.contains { $0.hal != .bos || $0.kilitsiz != nil } ? 1 : l.isEmpty ? 30 : 3)
    }
}

/// Açık iş yokken uyur, yeni bir iş açılınca uyanır. Açık iş varken yalnız o işlerin kaydının sonuna bakılır.
final class CodexIzleyici: Izler {
    private let ver: ([Olan]) -> Void, sira = DispatchQueue(label: "fitil.codex", qos: .utility)
    private var akis: FSEventStreamRef?, isler: CodexIsleri, sonraki: DispatchWorkItem?, bitti = false, /** yalnız ana yolda: kapandıktan sonra yoldaki haber verilmez */ kapali = false
    init(_ kok: String, _ ver: @escaping ([Olan]) -> Void) {
        (isler, self.ver) = (CodexIsleri(kok), ver)
        var c = FSEventStreamContext(version: 0, info: Unmanaged.passUnretained(self).toOpaque(), retain: nil, release: nil, copyDescription: nil)
        let f: FSEventStreamCallback = { _, i, _, _, _, _ in Unmanaged<CodexIzleyici>.fromOpaque(i!).takeUnretainedValue().bak() }
        if let a = FSEventStreamCreate(nil, f, &c, [kok + "/thread-writer-locks"] as CFArray, FSEventStreamEventId(kFSEventStreamEventIdSinceNow), 0.2, FSEventStreamCreateFlags(kFSEventStreamCreateFlagFileEvents | kFSEventStreamCreateFlagNoDefer)) {
            FSEventStreamSetDispatchQueue(a, sira); FSEventStreamStart(a); akis = a
        }
        sira.async { [weak self] in self?.bak() }
    }
    func dur() {
        kapali = true
        sira.sync { bitti = true; sonraki?.cancel(); if let a = akis { FSEventStreamStop(a); FSEventStreamInvalidate(a); FSEventStreamRelease(a); akis = nil } }
    }
    private func bak() {
        guard !bitti else { return }
        sonraki?.cancel()
        let (o, ara) = isler.bak(Int(Date().timeIntervalSince1970 * 1000))
        if !o.isEmpty { DispatchQueue.main.async { [weak self] in if let self, !self.kapali { self.ver(o) } } }
        let s = DispatchWorkItem { [weak self] in self?.bak() }; sonraki = s
        sira.asyncAfter(deadline: .now() + ara, execute: s)
    }
}
