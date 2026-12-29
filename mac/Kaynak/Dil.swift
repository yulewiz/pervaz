// Arayüzün dili. Metinler kodda Türkçe durur, karşılıkları Windows sürümüyle ortak: diller/<kod>.txt, her satır "Türkçesi = karşılığı".
import Foundation

enum Dil {
    /// Seçili dilin kodu, Windows'taki listeyle aynı
    static let kod = uyan(Locale.preferredLanguages.first ?? "en")
    static let yerel = Locale(identifier: kod == "es-419" ? "es_MX" : kod == "sr" ? "sr-Latn" : kod)
    static let sagdan = ["ar", "fa", "he", "ur"].contains(kod)
    private static let sozluk: [String: String] = {
        // bölgenin dosyasında yalnız farklar durur, kalanı ana dilinden gelir
        let ana = ["en-GB": "en", "es-419": "es", "fr-CA": "fr"][kod]
        return (ana.map(oku) ?? [:]).merging(oku(kod)) { $1 }
    }()
    static func oku(_ kod: String) -> [String: String] {
        guard let y = Bundle.main.url(forResource: kod, withExtension: "txt", subdirectory: "diller"), let t = try? String(contentsOf: y, encoding: .utf8) else { return [:] }
        return coz(t)
    }
    static func coz(_ t: String) -> [String: String] {
        var s: [String: String] = [:]
        for l in t.split(whereSeparator: \.isNewline) where !l.hasPrefix("#") {
            guard let r = l.range(of: " = ") else { continue }
            s[l[..<r.lowerBound].trimmingCharacters(in: .whitespaces)] = l[r.upperBound...].trimmingCharacters(in: .whitespaces)
        }
        return s
    }
    static func cevir(_ t: String) -> String { sozluk[t] ?? t }

    /// "es-AR" gibi bir etikete en yakın dil: önce bölgesi, sonra dilin kendisi
    static func uyan(_ etiket: String) -> String {
        let p = etiket.lowercased().replacingOccurrences(of: "_", with: "-").split(separator: "-").map(String.init)
        guard let k = p.first else { return "en" }
        let var_ = { (l: [String]) in p.dropFirst().contains { l.contains($0) } }
        switch k {
        case "en": return p.count == 1 || var_(["us"]) ? "en" : "en-GB"
        case "es": return p.count == 1 || var_(["es"]) ? "es" : "es-419"
        case "fr": return var_(["ca"]) ? "fr-CA" : "fr"
        case "pt": return p.count == 1 || var_(["br"]) ? "pt-BR" : "pt-PT"
        case "zh": return var_(["hant", "tw", "hk", "mo"]) ? "zh-TW" : "zh-CN"
        // Mac'te Sırpça düz yazılınca Kiril'dir
        case "sr": return var_(["latn"]) ? "sr" : "sr-Cyrl"
        case "no", "nn": return "nb"
        case "iw": return "he"
        case "in": return "id"
        case "tl": return "fil"
        default: return DILLER.contains(k) ? k : "en"
        }
    }
    static let DILLER: Set<String> = Set("tr ar az bg bn bs ca cs da de el et eu fa fi fil he hi hr hu hy id is it ja ka kk ko lt lv mk ms nb nl pl ro ru sk sl sq sv th uk ur uz vi".split(separator: " ").map(String.init))

    /// Sayıya göre "|" ile ayrılmış hâllerden hangisi. Kurallar src/dil.rs ile aynı.
    static func hal(_ kod: String, _ n: Int) -> Int {
        let (o, y) = (n % 10, n % 100)
        let slav = o == 1 && y != 11 ? 0 : (2...4).contains(o) && !(12...14).contains(y) ? 1 : 2
        switch kod {
        case "bn", "fa", "fr", "fr-CA", "hi", "hy", "pt-BR": return n > 1 ? 1 : 0
        case "bs", "hr", "ru", "sr", "sr-Cyrl", "uk": return slav
        case "pl": return n == 1 ? 0 : slav == 1 ? 1 : 2
        case "cs", "sk": return n == 1 ? 0 : (2...4).contains(n) ? 1 : 2
        case "sl": return y == 1 ? 0 : y == 2 ? 1 : y == 3 || y == 4 ? 2 : 3
        case "lt", "lv": return (11...19).contains(y) || o == 0 ? 2 : o == 1 ? 0 : 1
        case "ro": return n == 1 ? 0 : n == 0 || (1...19).contains(y) ? 1 : 2
        case "ar": return n < 3 ? n : (3...10).contains(y) ? 3 : y > 10 ? 4 : 5
        case "he": return n == 1 ? 0 : n == 2 ? 1 : 2
        case "is", "mk": return o == 1 && y != 11 ? 0 : 1
        default: return n == 1 ? 0 : 1
        }
    }
    static func doldur(_ kod: String, _ metin: String, _ n: Int) -> String {
        let l = metin.components(separatedBy: "|")
        return l[min(hal(kod, n), l.count - 1)].replacingOccurrences(of: "{0}", with: "\(n)")
    }
}
func dil(_ t: String) -> String { Dil.cevir(t) }
/// İçinde sayı geçen metin
func dil(_ t: String, _ n: Int) -> String { Dil.doldur(Dil.kod, Dil.cevir(t), n) }
/// Yüzde işareti dilin yazdığı yerde durur: %62, 62 %, 62%
func yuzde(_ k: Int) -> String {
    let f = NumberFormatter()
    (f.locale, f.numberStyle, f.maximumFractionDigits) = (Dil.yerel, .percent, 0)
    return f.string(from: NSNumber(value: Double(k) / 100)) ?? "\(k)%"
}
