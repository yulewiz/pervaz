// Claude'un çalışıp çalışmadığı. Claude Code her oturum için ~/.claude/sessions içinde küçük bir durum dosyası tutar;
// yalnız durumu ve oturumun adı okunur. Yanındaki .key dosyalarına ve sohbetlerin içine hiç bakılmaz.
import Foundation
import CoreServices

enum Hal { case calisiyor, bekliyor, bos }
/// Boşa nasıl düştü; Claude bunu yazmaz
enum Son { case bitti, /** yarıda kaldı */ hata, /** kullanıcı durdurdu */ durdu }
struct Oturum: Equatable { var no: Int32, ad: String, hal: Hal, izin: Bool, an: Int, son: Son? = nil }
/// Haberi veren. Codex'in işlerinin numarası eksidir, Claude oturumlarınınki artı.
enum Kim: CaseIterable {
    case claude, codex
    init(_ no: Int32) { self = no < 0 ? .codex : .claude }
    var paketler: [String] { self == .claude ? ["com.anthropic.claudefordesktop"] : ["com.openai.codex", "com.openai.chat"] }
}
protocol Izler: AnyObject { func dur() }
enum Ne { case bitti, cevap, izin, /** neden çağırdığı belli değil */ cagiriyor }
struct Haber: Equatable { var no: Int32, ne: Ne, ad: String }
enum Olan: Equatable { case haber(Haber), /** yeniden çalışmaya başladı ya da kapandı: haberi eskidi */ gecti(Int32) }

/// Yalnız Claude uygulamasının oturumları: terminalde çalışanın haberi yanlış pencereyi gösterirdi.
func cozOturum(_ d: Data) -> Oturum? {
    guard let o = try? JSONSerialization.jsonObject(with: d) as? [String: Any], (o["entrypoint"] as? String)?.hasPrefix("claude-desktop") == true,
          let no = o["pid"] as? Int, let s = o["status"] as? String, let hal = ["busy": Hal.calisiyor, "waiting": .bekliyor, "idle": .bos][s], let an = o["statusUpdatedAt"] as? Int else { return nil }
    let ad = ((o["name"] as? String) ?? "").split(whereSeparator: \.isWhitespace).joined(separator: " ")
    return Oturum(no: Int32(truncatingIfNeeded: no), ad: ad, hal: hal, izin: ["permission prompt", "sandbox request"].contains(o["waitingFor"] as? String ?? ""), an: an)
}
/// Çöken bir oturumun dosyası geride kalabilir
func yasiyor(_ no: Int32) -> Bool { no > 0 && (kill(no, 0) == 0 || errno == EPERM) }

struct Takip {
    /// Bundan kısa süren işin bittiği söylenmez
    static let enAz = 3_000
    /// Biten işin ardından hemen yenisi başlayabilir, izin kendiliğinden verilebilir: biraz beklenir
    static let bittiBekle = 2_500, izinBekle = 1_500
    private struct Durum { var hal: Hal, bas: Int?, an: Int, soylendi: Bool }
    private var l: [Int32: Durum] = [:]
    /// Oturumun yeni hâlini işler, söylenecek yeni bir şey varsa bir sonraki `bak` söyler
    mutating func gec(_ o: Oturum, _ olan: inout [Olan]) {
        // ilk görüldüğünde boşta olan oturumun söyleyeceği bir şey yoktur
        var d = l[o.no] ?? Durum(hal: o.hal, bas: o.hal == .calisiyor ? o.an : nil, an: o.an, soylendi: o.hal != .bekliyor)
        defer { l[o.no] = d }
        // cevap verilip hemen yeni bir şey sorulduysa bu yeni bir haberdir
        if d.hal == .bekliyor, o.hal == .bekliyor, d.an != o.an { (d.an, d.soylendi) = (o.an, false) }
        if d.hal == o.hal { return }
        if o.hal == .calisiyor {
            // cevap verilince ya da hemen ardından süren iş aynı iştir
            if d.hal == .bos && (d.soylendi || o.an - d.an > Self.bittiBekle) || d.bas == nil { d.bas = o.an }
            if d.soylendi { olan.append(.gecti(o.no)) }
        }
        // beklerken boşa düştüyse kullanıcı kendisi durdurmuştur
        let durdu = o.hal == .bos && (o.son.map { $0 == .durdu } ?? (d.hal == .bekliyor))
        if durdu && d.soylendi { olan.append(.gecti(o.no)) }
        let kisa = o.hal == .bos && (d.bas.map { o.an - $0 < Self.enAz } ?? true)
        (d.hal, d.an, d.soylendi) = (o.hal, o.an, durdu || kisa)
    }
    /// Yeni duruma göre söylenecekler ve söylenmek için süresi dolmayı bekleyen var mı?
    mutating func bak(_ o: [Oturum], _ simdi: Int, yasar: (Int32) -> Bool = yasiyor) -> ([Olan], Bool) {
        var olan: [Olan] = [], bekleyen = false
        for (no, d) in l where !o.contains(where: { $0.no == no }) && !yasar(no) {
            // biten işin haberi oturum kapansa da durur
            if d.soylendi && d.hal == .bekliyor { olan.append(.gecti(no)) }
            l[no] = nil
        }
        for o in o {
            gec(o, &olan)
            guard let d = l[o.no] else { continue }
            if d.soylendi || d.hal == .calisiyor { continue }
            if simdi - d.an < (d.hal == .bekliyor ? Self.izinBekle : Self.bittiBekle) { bekleyen = true; continue }
            l[o.no]!.soylendi = true
            olan.append(.haber(Haber(no: o.no, ne: d.hal == .bos ? (o.son == .hata ? .cagiriyor : .bitti) : o.izin ? .izin : .cevap, ad: o.ad)))
        }
        return (olan, bekleyen)
    }
}

/// Durum dosyaları değiştikçe haber verir. Değişiklik yokken uyur, işlemci harcamaz.
final class Izleyici: Izler {
    private let yol: String, ver: ([Olan]) -> Void, sira = DispatchQueue(label: "fitil.ajan", qos: .utility)
    private var akis: FSEventStreamRef?, takip = Takip(), yarimlar = 0, sonraki: DispatchWorkItem?, bitti = false, /** yalnız ana yolda: kapandıktan sonra yoldaki haber verilmez */ kapali = false
    init(_ yol: String, _ ver: @escaping ([Olan]) -> Void) {
        (self.yol, self.ver) = (yol, ver)
        var c = FSEventStreamContext(version: 0, info: Unmanaged.passUnretained(self).toOpaque(), retain: nil, release: nil, copyDescription: nil)
        let f: FSEventStreamCallback = { _, i, _, _, _, _ in Unmanaged<Izleyici>.fromOpaque(i!).takeUnretainedValue().bak() }
        if let a = FSEventStreamCreate(nil, f, &c, [yol] as CFArray, FSEventStreamEventId(kFSEventStreamEventIdSinceNow), 0.1, FSEventStreamCreateFlags(kFSEventStreamCreateFlagFileEvents | kFSEventStreamCreateFlagNoDefer)) {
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
        var l: [Oturum] = [], yarim = false
        for ad in (try? FileManager.default.contentsOfDirectory(atPath: yol)) ?? [] where ad.hasSuffix(".json") && ad.dropLast(5).allSatisfy(\.isNumber) {
            let y = yol + "/" + ad
            // o an yazılan tek dosya öbür oturumları susturmaz, az sonra yeniden bakılır
            guard let d = FileManager.default.contents(atPath: y) else { yarim = yarim || FileManager.default.fileExists(atPath: y); continue }
            guard (try? JSONSerialization.jsonObject(with: d)) != nil else { yarim = true; continue }
            if let o = cozOturum(d), yasiyor(o.no) { l.append(o) }
        }
        yarimlar = yarim ? yarimlar + 1 : 0
        let (o, bekleyen) = takip.bak(l, Int(Date().timeIntervalSince1970 * 1000))
        if !o.isEmpty { DispatchQueue.main.async { [weak self] in if let self, !self.kapali { self.ver(o) } } }
        let s = DispatchWorkItem { [weak self] in self?.bak() }; sonraki = s
        sira.asyncAfter(deadline: .now() + (yarim && yarimlar < 12 ? 0.3 : bekleyen ? 0.5 : 30), execute: s)
    }
}
