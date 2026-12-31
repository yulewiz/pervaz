// Menü çubuğundan açılan panel: limitler, ışığın rengi, boyu ve huyu.
import SwiftUI
import ServiceManagement

final class Ayar: ObservableObject {
    static let bir = Ayar()
    private let u = UserDefaults.standard
    @Published var maskot: String { didSet { u.set(maskot, forKey: "maskot") } }
    @Published var portreler: [String: NSImage] = [:]
    @Published var renk: String { didSet { u.set(renk, forKey: "renk") } }
    @Published var boy: Double { didSet { u.set(boy, forKey: "boy") } }
    @Published var oyuncu: Bool { didSet { u.set(oyuncu, forKey: "oyuncu") } }
    @Published var gorunur: Bool { didSet { u.set(gorunur, forKey: "gorunur") } }
    @Published var haber: Bool { didSet { u.set(haber, forKey: "haber") } }
    /// ChatGPT'deki Codex'in haberleri
    @Published var haberGpt: Bool { didSet { u.set(haberGpt, forKey: "haberGpt") } }
    /// Limitler ayrı ayrı kapanır. Kapalıyken okunmaz, sorulmaz, saklanan son bilgi de silinir.
    @Published var claudeAcik: Bool { didSet { u.set(claudeAcik, forKey: "claudeAcik"); nesil.gec(); if claudeAcik { yenile(0) } else { claude = nil; claudeHali = .bilinmiyor; u.removeObject(forKey: "claude") } } }
    @Published var codexAcik: Bool { didSet { u.set(codexAcik, forKey: "codexAcik"); if codexAcik { yenile(540) } else { codex = nil; if !okunuyor { codexUnut() } } } }
    /// sağ kenardan uzaklığı, nokta; eksiyse yerini kendi bulur
    @Published var konum: Double { didSet { u.set(konum, forKey: "konum") } }
    @Published var claude: Limit?
    @Published var codex: Limit?
    @Published var claudeHali = ClaudeHali.bilinmiyor
    /// Dock'taki simgelerin gerçek yeri okunabiliyor mu (Erişilebilirlik izni)
    @Published var yerIzni = AXIsProcessTrusted()
    func izneBak() { let v = AXIsProcessTrusted(); if v != yerIzni { yerIzni = v } }
    /// macOS'un kendi izin penceresini açar; izni kullanıcı verir
    func izinIste() { _ = AXIsProcessTrustedWithOptions([kAXTrustedCheckOptionPrompt.takeUnretainedValue() as String: true] as CFDictionary) }
    init() {
        u.register(defaults: ["maskot": "fitil", "renk": "kor", "boy": 1.5, "oyuncu": false, "gorunur": true, "haber": true, "haberGpt": true, "claudeAcik": true, "codexAcik": true, "konum": -1.0])
        let m = u.string(forKey: "maskot")!; maskot = OLANLAR.contains { $0.kod == m } ? m : OLANLAR.first?.kod ?? "fitil"
        (claudeAcik, codexAcik, haberGpt) = (u.bool(forKey: "claudeAcik"), u.bool(forKey: "codexAcik"), u.bool(forKey: "haberGpt"))
        (haber, renk, boy, oyuncu, gorunur, konum) = (u.bool(forKey: "haber"), u.string(forKey: "renk")!, u.double(forKey: "boy"), u.bool(forKey: "oyuncu"), u.bool(forKey: "gorunur"), u.double(forKey: "konum"))
        // Claude'a sormak birkaç saniye sürer; açılırken son bilinen gösterilir
        if claudeAcik, let d = u.data(forKey: "claude"), let l = try? JSONDecoder().decode(Limit.self, from: d) { claude = Self.taze(l) }
    }
    /// Yenilenme saati geçen pencere doludur; bir haftadan eski bilgi gösterilmez
    static func taze(_ l: Limit?) -> Limit? {
        let s = Date().timeIntervalSince1970
        guard var l, s - l.okundu < 7 * 86400 else { return nil }
        for i in l.pencereler.indices where l.pencereler[i].yenilenme > 0 && l.pencereler[i].yenilenme <= s { l.pencereler[i].kalan = 100; l.pencereler[i].yenilenme = 0 }
        return l
    }
    var renkler: Renk { RENKLER.first { $0.kod == renk } ?? RENKLER[0] }
    private var soruluyor = false, okunuyor = false
    private let nesil = Nesil()
    func yenile(_ eskiyse: Double) {
        let s = Date().timeIntervalSince1970
        let t = Self.taze(claude); if t != claude { claude = t }
        if codexAcik, !okunuyor {
            okunuyor = true
            DispatchQueue.global(qos: .utility).async { let c = codexLimiti(); DispatchQueue.main.async {
                self.okunuyor = false
                if !self.codexAcik { codexUnut() } else if c != self.codex { self.codex = c }
            } }
        }
        guard claudeAcik, !soruluyor, s - (claude?.okundu ?? 0) > eskiyse else { return }
        soruluyor = true
        let nesil = nesil, no = nesil.no
        DispatchQueue.global(qos: .utility).async {
            let (l, h) = claudeLimiti { nesil.no == no }
            DispatchQueue.main.async {
                self.soruluyor = false
                // cevap gelene kadar kapatıldıysa atılır, yeniden açıldıysa baştan sorulur
                guard nesil.no == no else { if self.claudeAcik { self.yenile(0) }; return }
                if h != self.claudeHali { self.claudeHali = h }
                if let l { self.claude = l; self.u.set(try? JSONEncoder().encode(l), forKey: "claude") }
                else if h == .oturumsuz || h == .yok { self.claude = nil; self.u.removeObject(forKey: "claude") }
                else { let t = Self.taze(self.claude); if t != self.claude { self.claude = t } }
            }
        }
    }
}

struct Halka: View {
    let kalan: Int?, renk: Color, en: CGFloat
    var body: some View {
        ZStack {
            Circle().stroke(.primary.opacity(0.1), lineWidth: en * 0.12)
            Circle().trim(from: 0, to: CGFloat(kalan ?? 0) / 100).stroke(renk, style: StrokeStyle(lineWidth: en * 0.12, lineCap: .round)).rotationEffect(.degrees(-90))
            if let kalan { Text("\(kalan)").font(.system(size: en * 0.34, weight: .semibold, design: .rounded)).monospacedDigit() }
            else { Image(systemName: "minus").font(.system(size: en * 0.24, weight: .semibold)).foregroundStyle(.tertiary) }
        }.frame(width: en, height: en)
    }
}
private func sureAdi(_ p: Pencere) -> String {
    let a = p.dakika >= 10080 ? dil("Haftalık") : p.dakika >= 1440 ? dil("{0} günlük", p.dakika / 1440) : dil("{0} saatlik", p.dakika / 60)
    return p.ek.isEmpty ? a : p.ek
}
private func yenilenme(_ t: Double) -> String {
    guard t > 0 else { return "" }
    let f = DateFormatter(); f.locale = Dil.yerel
    let g = Date(timeIntervalSince1970: t)
    f.setLocalizedDateFormatFromTemplate(Calendar.current.isDateInToday(g) ? "Hm" : t - Date().timeIntervalSince1970 < 6 * 86400 ? "EEEEHm" : "dMMMM")
    return f.string(from: g)
}
struct LimitKart: View {
    let ad: String, limit: Limit?, renk: Color, yok: String
    var body: some View {
        HStack(spacing: 12) {
            Halka(kalan: limit?.pencereler.map(\.kalan).min(), renk: renk, en: 46)
            VStack(alignment: .leading, spacing: 3) {
                Text(ad).font(.system(size: 13, weight: .semibold))
                if let limit {
                    ForEach(Array(limit.pencereler.prefix(3).enumerated()), id: \.offset) { _, p in
                        HStack(spacing: 6) {
                            Text(sureAdi(p)).foregroundStyle(.secondary)
                            Text(yuzde(p.kalan)).monospacedDigit()
                            Spacer(minLength: 4)
                            Text(yenilenme(p.yenilenme)).foregroundStyle(.tertiary).monospacedDigit()
                        }.font(.system(size: 11)).lineLimit(1)
                    }
                } else { Text(yok).font(.system(size: 11)).foregroundStyle(.secondary) }
            }.frame(maxWidth: .infinity, alignment: .leading)
        }.padding(12).background(.primary.opacity(0.05), in: RoundedRectangle(cornerRadius: 14, style: .continuous))
    }
}
/// Maskot kutusunun kenarı; yedi kutu yan yana sığsın diye küçülür
let PORTRE: CGFloat = OLANLAR.count > 6 ? 31 : 36
struct Panel: View {
    @ObservedObject var a = Ayar.bir
    @State private var acilis = SMAppService.mainApp.status == .enabled
    var kapat: () -> Void = {}
    static let TURUNCU = Color(red: 0.85, green: 0.47, blue: 0.34)
    var body: some View {
        VStack(alignment: .leading, spacing: 14) {
            if a.claudeAcik || a.codexAcik { VStack(spacing: 8) {
                if a.claudeAcik { LimitKart(ad: "Claude", limit: a.claude, renk: Self.TURUNCU, yok: a.claudeHali == .yok ? dil("Claude Code bulunamadı") : a.claudeHali == .oturumsuz ? dil("Claude Code'da oturum açık değil") : dil("Henüz okunmadı")) }
                if a.codexAcik { LimitKart(ad: "Codex", limit: a.codex, renk: .primary, yok: dil("Codex kaydı bulunamadı")) }
            } }
            if OLANLAR.count > 1 {
                VStack(alignment: .leading, spacing: 7) {
                    HStack { Text(dil("Maskot")); Spacer(); Text(OLANLAR.first { $0.kod == a.maskot }?.ad ?? "").foregroundStyle(.secondary) }.font(.system(size: 13))
                    HStack(spacing: 0) {
                        ForEach(Array(OLANLAR.enumerated()), id: \.element.kod) { i, m in
                            if i > 0 { Spacer(minLength: 0) }
                            Button { a.maskot = m.kod } label: {
                                Group { if let r = a.portreler[m.kod] { Image(nsImage: r) } else { Color.clear } }.frame(width: PORTRE, height: PORTRE)
                                    .background(Color(red: 0.075, green: 0.08, blue: 0.10)).clipShape(RoundedRectangle(cornerRadius: 10, style: .continuous))
                                    .overlay(RoundedRectangle(cornerRadius: 12.5, style: .continuous).strokeBorder(.primary.opacity(a.maskot == m.kod ? 0.7 : 0), lineWidth: 1.5).padding(-3))
                                    .contentShape(Rectangle())
                            }.buttonStyle(.plain).help(m.ad).accessibilityLabel(m.ad).accessibilityAddTraits(a.maskot == m.kod ? .isSelected : [])
                        }
                    }
                }
            }
            VStack(alignment: .leading, spacing: 7) {
                Text(dil("Işık")).font(.system(size: 13))
                HStack(spacing: 0) {
                    ForEach(Array(RENKLER.enumerated()), id: \.element.kod) { i, r in
                        if i > 0 { Spacer(minLength: 0) }
                        Button { a.renk = r.kod } label: {
                            Circle().fill(Color(nsColor: r.duz)).frame(width: 17, height: 17)
                                .overlay(Circle().strokeBorder(.primary.opacity(0.15), lineWidth: 0.5))
                                .padding(3).overlay(Circle().strokeBorder(.primary.opacity(a.renk == r.kod ? 0.8 : 0), lineWidth: 1.5))
                                .contentShape(Circle())
                        }.buttonStyle(.plain).help(dil(r.tr)).accessibilityLabel(dil(r.tr)).accessibilityAddTraits(a.renk == r.kod ? .isSelected : [])
                    }
                }.padding(.horizontal, -3)
            }
            secim(dil("Boy"), $a.boy, [(dil("Küçük"), 1.25), (dil("Orta"), 1.5), (dil("Büyük"), 2.0)])
            secim(dil("Huy"), $a.oyuncu, [(dil("Sakin"), false), (dil("Oyuncu"), true)])
            VStack(spacing: 9) {
                if !a.yerIzni {
                    HStack { Text(dil("Dock simgelerini tam bulsun")).font(.system(size: 13)); Spacer(); Button(dil("İzin ver")) { a.izinIste() }.controlSize(.small) }
                }
                anahtar(dil("Ekranda görünsün"), $a.gorunur)
                anahtar(dil("Claude haber versin"), $a.haber).disabled(!a.gorunur)
                anahtar(dil("ChatGPT haber versin"), $a.haberGpt).disabled(!a.gorunur)
                anahtar(dil("Claude limiti"), $a.claudeAcik)
                anahtar(dil("Codex limiti"), $a.codexAcik)
                anahtar(dil("Mac açılınca gelsin"), Binding(get: { acilis }, set: { v in
                    try? v ? SMAppService.mainApp.register() : SMAppService.mainApp.unregister(); acilis = SMAppService.mainApp.status == .enabled }))
            }
            Divider()
            HStack {
                Button(dil("Yerini sıfırla")) { a.konum = -1 }.disabled(a.konum < 0)
                Spacer()
                Button(dil("Çık")) { NSApp.terminate(nil) }
            }.buttonStyle(.plain).foregroundStyle(.secondary).font(.system(size: 12))
        }.padding(16).frame(width: 292).environment(\.layoutDirection, Dil.sagdan ? .rightToLeft : .leftToRight)
    }
    private func secim<T: Hashable>(_ ad: String, _ b: Binding<T>, _ l: [(String, T)]) -> some View {
        HStack { Text(ad).font(.system(size: 13)); Spacer(); Picker(ad, selection: b) { ForEach(Dil.sagdan ? l.reversed() : l, id: \.1) { Text($0.0).tag($0.1) } }.pickerStyle(.segmented).labelsHidden().fixedSize() }
    }
    private func anahtar(_ ad: String, _ b: Binding<Bool>) -> some View { HStack { Text(ad).font(.system(size: 13)); Spacer(); Toggle("", isOn: b).labelsHidden().toggleStyle(.switch).controlSize(.small) } }
}
