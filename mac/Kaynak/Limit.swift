// Claude ve ChatGPT'nin kalan limiti. Codex bunu kendi oturum kaydına yazar, yalnız o satır okunur.
// Claude'unki Claude Code'un kendi `/usage` komutundan gelir: soru sormaz, kotadan harcamaz, hesap anahtarına dokunulmaz.
import Foundation

struct Pencere: Codable, Equatable { var dakika: Int, kalan: Int, yenilenme: Double, ek: String }
struct Limit: Codable, Equatable { var pencereler: [Pencere], okundu: Double }

func cozCodex(_ metin: String, _ simdi: Double) -> [Pencere]? {
    for s in metin.split(separator: "\n").reversed() {
        guard let i = s.range(of: "\"rate_limits\":{\"limit_id\":\"codex\",") else { continue }
        let l = s[i.lowerBound...]
        func sayi(_ b: Substring, _ ad: String) -> Double? { b.range(of: "\"\(ad)\":").flatMap { Double(b[$0.upperBound...].prefix { $0 != "," && $0 != "}" }.trimmingCharacters(in: .whitespaces)) } }
        let p: [Pencere] = ["primary", "secondary"].compactMap { a in
            guard let r = l.range(of: "\"\(a)\":{"), let son = l[r.upperBound...].firstIndex(of: "}") else { return nil }
            let b = l[r.upperBound...son]
            guard let y = sayi(b, "resets_at"), let dk = sayi(b, "window_minutes"), let dolu = y <= simdi ? 0 : sayi(b, "used_percent") else { return nil }
            return Pencere(dakika: Int(dk), kalan: min(100, max(0, Int((100 - dolu).rounded()))), yenilenme: y, ek: "")
        }
        if !p.isEmpty { return p }
    }
    return nil
}
/// Kayıttaki son dolu limit satırı ve yazıldığı an
func sonLimit(_ b: Data) -> (an: Double?, satir: String)? {
    let im = Data("\"rate_limits\":{\"limit_id\":\"codex\",".utf8); var son = b.endIndex
    while let r = b.range(of: im, options: .backwards, in: b.startIndex..<son) {
        let bas = b[..<r.lowerBound].lastIndex(of: 10).map { $0 + 1 } ?? b.startIndex
        let l = String(decoding: b[r.lowerBound..<min(r.lowerBound + 2000, b[r.lowerBound...].firstIndex(of: 10) ?? b.endIndex)], as: UTF8.self)
        if cozCodex(l, 0) != nil {
            let ilk = String(decoding: b[bas..<min(bas + 60, r.lowerBound)], as: UTF8.self), f = ISO8601DateFormatter(); f.formatOptions = [.withInternetDateTime, .withFractionalSeconds]
            let an = ilk.hasPrefix("{\"timestamp\":\"") ? f.date(from: String(ilk.dropFirst(14).prefix { $0 != "\"" })) : nil
            return (an?.timeIntervalSince1970, l)
        }
        son = r.lowerBound
    }
    return nil
}
private var okunan: [String: (n: UInt64, son: (an: Double, satir: String)?)] = [:]
func codexUnut() { okunan = [:] }
/// Codex açılınca eski sohbetlerin sonuna da boş limit yazar, dosya saati bir şey söylemez.
/// O yüzden son günlerin bütün kayıtlarına bakılır, en geç yazılmış dolu limit alınır. Büyümeyen dosya yeniden okunmaz. Aynı anda iki kez çağrılmaz.
func codexLimiti() -> Limit? {
    let fm = FileManager.default, kok = fm.homeDirectoryForCurrentUser.appendingPathComponent(".codex/sessions"), simdi = Date().timeIntervalSince1970
    func alt(_ u: URL, _ n: Int) -> [URL] { ((try? fm.contentsOfDirectory(at: u, includingPropertiesForKeys: nil)) ?? []).filter { !$0.lastPathComponent.hasPrefix(".") }.sorted { $0.path > $1.path }.prefix(n).map { $0 } }
    let d = alt(kok, 2).flatMap { alt($0, 2) }.flatMap { alt($0, 14) }.prefix(14).flatMap { alt($0, 500) }.filter { $0.pathExtension == "jsonl" }
        .compactMap { u in ((try? u.resourceValues(forKeys: [.contentModificationDateKey]))?.contentModificationDate).map { ($0, u) } }.sorted { $0.0 > $1.0 }.prefix(120)
    let yollar = Set(d.map { $0.1.path }); okunan = okunan.filter { yollar.contains($0.key) }
    for (t, u) in d {
        guard let f = try? FileHandle(forReadingFrom: u), let n = try? f.seekToEnd() else { continue }
        defer { try? f.close() }
        if okunan[u.path]?.n == n { continue }
        try? f.seek(toOffset: n > 700_000 ? n - 700_000 : 0)
        guard let b = try? f.readToEnd() else { continue }
        // büyüyen kayıtta sona yalnız boş limit eklendiyse önceki geçerli kalır
        okunan[u.path] = (n, sonLimit(b).map { ($0.an ?? t.timeIntervalSince1970, $0.satir) } ?? okunan[u.path]?.son)
    }
    guard let s = okunan.values.compactMap(\.son).max(by: { $0.an < $1.an }), let p = cozCodex(s.satir, simdi) else { return nil }
    return Limit(pencereler: p, okundu: min(s.an, simdi))
}

/// "Current week (all models): 3% used · day 5 of 7 · resets Dec 28, 6am (Europe/Istanbul)"
func cozClaude(_ m: String, _ simdi: Double) -> [Pencere] {
    m.split(separator: "\n").compactMap { s in
        let l = s.trimmingCharacters(in: .whitespaces)
        guard l.hasPrefix("Current "), let i = l.range(of: ": ") else { return nil }
        let ad = l[..<i.lowerBound].dropFirst(8), k = l[i.upperBound...]
        let dk = ad.hasPrefix("week") ? 10080 : ad.hasPrefix("session") ? 300 : 0
        guard dk > 0, let y = k.range(of: "% used"), let dolu = Double(k[..<y.lowerBound].trimmingCharacters(in: .whitespaces)) else { return nil }
        var ek = ad.firstIndex(of: "(").map { String(ad[ad.index(after: $0)...]).replacingOccurrences(of: ")", with: "") } ?? ""
        if ek == "all models" { ek = "" }
        let yen = k.range(of: "resets ").flatMap { tarih(String(k[$0.upperBound...]), simdi) } ?? 0
        return Pencere(dakika: dk, kalan: min(100, max(0, Int((100 - dolu).rounded()))), yenilenme: yen, ek: ek)
    }
}
/// "Dec 28, 6am (…)" ya da yalnız "6:30pm (…)": bu bilgisayarın saatine göre
func tarih(_ s: String, _ simdi: Double) -> Double? {
    let ay = ["jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec"]
    let t = Calendar(identifier: .gregorian), su = Date(timeIntervalSince1970: simdi)
    var c = t.dateComponents([.year, .month, .day], from: su), gunlu = false, saatli = false, yilli = false
    let buAy = c.month!
    for p in s.prefix(while: { $0 != "(" }).lowercased().split(whereSeparator: { $0 == " " || $0 == "," }) {
        if let a = ay.firstIndex(where: { p.hasPrefix($0) }) { c.month = a + 1 }
        else if p.hasSuffix("am") || p.hasSuffix("pm") {
            let q = p.dropLast(2).split(separator: ":")
            guard let sa = q.first.flatMap({ Int($0) }) else { return nil }
            c.hour = sa % 12 + (p.hasSuffix("pm") ? 12 : 0); c.minute = q.count > 1 ? Int(q[1]) ?? 0 : 0; saatli = true
        } else if let g = Int(p) { if g > 31 { c.year = g; yilli = true } else { c.day = g; gunlu = true } }
    }
    guard saatli else { return nil }
    if !yilli && c.month! < buAy { c.year! += 1 }
    guard let u = t.date(from: c)?.timeIntervalSince1970 else { return nil }
    return !gunlu && u <= simdi ? u + 86400 : u
}
/// Claude Code nerelerde olabilir: masaüstü uygulamasının getirdiği en yenisi, sonra elle kurulan
private func claudeYerleri() -> [String] {
    let ev = NSHomeDirectory(), fm = FileManager.default, k = "\(ev)/Library/Application Support/Claude/claude-code"
    let masa = ((try? fm.contentsOfDirectory(atPath: k)) ?? []).filter { $0.first?.isNumber == true }.sorted { $0.compare($1, options: .numeric) == .orderedDescending }.prefix(2)
        .flatMap { s in ["\(k)/\(s)"] + ((try? fm.contentsOfDirectory(atPath: "\(k)/\(s)")) ?? []).map { "\(k)/\(s)/\($0)" } }.map { "\($0)/claude.app/Contents/MacOS/claude" }
    return (masa + ["\(ev)/.local/bin/claude", "/opt/homebrew/bin/claude", "/usr/local/bin/claude", "\(ev)/.claude/local/claude"]).filter(fm.isExecutableFile)
}
private func claude(_ y: String, _ a: [String]) -> String {
    let p = Process(), b = Pipe()
    p.executableURL = URL(fileURLWithPath: y); p.arguments = a
    p.environment = ProcessInfo.processInfo.environment.merging(["DISABLE_AUTOUPDATER": "1", "DISABLE_TELEMETRY": "1", "DISABLE_ERROR_REPORTING": "1", "PATH": "/usr/bin:/bin:/usr/sbin:/sbin:/opt/homebrew/bin:/usr/local/bin"]) { $1 }
    p.currentDirectoryURL = veriKlasoru()
    (p.standardInput, p.standardOutput, p.standardError) = (FileHandle.nullDevice, b, FileHandle.nullDevice)
    p.qualityOfService = .utility
    // yanıt gelmezse en çok yarım dakika beklenir, sonra kesin kapatılır
    let kutu = Kutu(), bitti = DispatchSemaphore(value: 0), oku = b.fileHandleForReading
    oku.readabilityHandler = { kutu.ekle($0.availableData) }
    p.terminationHandler = { _ in bitti.signal() }
    guard (try? p.run()) != nil else { oku.readabilityHandler = nil; return "" }
    if bitti.wait(timeout: .now() + 30) == .timedOut {
        p.terminate()
        if bitti.wait(timeout: .now() + 1) == .timedOut { kill(p.processIdentifier, SIGKILL) }
    }
    usleep(150_000)
    oku.readabilityHandler = nil
    return kutu.metin
}
private final class Kutu: @unchecked Sendable {
    private var v = Data(), k = NSLock()
    func ekle(_ d: Data) { k.lock(); v.append(d); k.unlock() }
    var metin: String { k.lock(); defer { k.unlock() }; return String(decoding: v, as: UTF8.self) }
}
enum ClaudeHali: Equatable { case bilinmiyor, yok, oturumsuz, var_ }
/// Her açıp kapatmada ilerler: önceki sorunun cevabı kullanılmaz, kalan denemeleri yapılmaz
final class Nesil: @unchecked Sendable {
    private var n = 0, k = NSLock()
    var no: Int { k.lock(); defer { k.unlock() }; return n }
    func gec() { k.lock(); n += 1; k.unlock() }
}
func claudeLimiti(_ sur: () -> Bool = { true }) -> (Limit?, ClaudeHali) {
    let l = claudeYerleri()
    for y in l.prefix(3) where sur() {
        let p = cozClaude(claude(y, ["-p", "/usage", "--output-format", "text", "--no-session-persistence", "--strict-mcp-config", "--safe-mode"]), Date().timeIntervalSince1970)
        if !p.isEmpty { return (Limit(pencereler: p, okundu: Date().timeIntervalSince1970), .var_) }
    }
    guard let y = l.first else { return (nil, .yok) }
    guard sur() else { return (nil, .bilinmiyor) }
    // yalnız "oturum açık mı" bilgisine bakılır
    return (nil, claude(y, ["auth", "status"]).contains("\"loggedIn\": false") ? .oturumsuz : .bilinmiyor)
}
func veriKlasoru() -> URL {
    let u = FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask)[0].appendingPathComponent("Fitil")
    try? FileManager.default.createDirectory(at: u, withIntermediateDirectories: true)
    return u
}
