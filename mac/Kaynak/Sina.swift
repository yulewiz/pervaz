// Denemeler: --sina kuralları denetler, --cek kareleri resme döker, --panel paneli çizer.
import AppKit
import Metal
import SwiftUI

/// FITIL_DENEME=klasor,muzik ile açılırsa sırayla onları oynar, karelerin aralığını sayar; FITIL_CEK=klasör verilirse pencereye çizileni resme de döker
final class Deneme {
    private var sira: [String], cek: String?, once = 0.0, aralik: [Double] = [], kim = "", n = 0
    let panel: Bool, canli: Bool
    /// sahte durum dosyalarının klasörü; gerçeğine dokunulmaz
    let haber: String?
    var bekleyen: Bool { !sira.isEmpty }
    init?() {
        let o = ProcessInfo.processInfo.environment
        guard let l = o["FITIL_DENEME"] else { return nil }
        sira = l.split(separator: ",").map(String.init); cek = o["FITIL_CEK"]; panel = o["FITIL_PANEL"] != nil; canli = o["FITIL_GEZ"] != nil; haber = o["FITIL_HABER"]
    }
    /// FITIL_TIK=n: n'inci balona iki saniye sonra tıklar, Claude öne geldi mi bakar
    private var balonNo = 0
    func balonTik(_ w: NSWindow, _ yer: CGRect) {
        balonNo += 1
        guard ProcessInfo.processInfo.environment["FITIL_TIK"].flatMap(Int.init) == balonNo else { return }
        DispatchQueue.main.asyncAfter(deadline: .now() + 2) {
            w.sendEvent(NSEvent.mouseEvent(with: .leftMouseDown, location: CGPoint(x: yer.midX, y: yer.midY), modifierFlags: [], timestamp: ProcessInfo.processInfo.systemUptime, windowNumber: w.windowNumber, context: nil, eventNumber: 0, clickCount: 1, pressure: 1)!)
            DispatchQueue.main.asyncAfter(deadline: .now() + 2) { let b = NSWorkspace.shared.frontmostApplication?.bundleIdentifier ?? ""; print("onde", Kim.allCases.filter { $0.paketler.contains(b) }) }
        }
    }
    /// Paneli açar, göründüğü gibi resme döker, kapatır; odak öncekine döndü mü bakar
    func panelDene(_ ac: @escaping () -> Void, _ p: NSPopover) {
        func son(_ t: Double, _ f: @escaping () -> Void) { DispatchQueue.main.asyncAfter(deadline: .now() + t, execute: f) }
        var once: pid_t = 0
        son(2) { once = NSWorkspace.shared.frontmostApplication?.processIdentifier ?? 0; ac() }
        son(3.5) {
            guard let v = p.contentViewController?.view, let w = v.window, let r = v.bitmapImageRepForCachingDisplay(in: v.bounds) else { return print("panel acilmadi") }
            v.cacheDisplay(in: v.bounds, to: r); yaz(r.cgImage!, "/tmp/fitil-panel.png")
            print("panel", w.frame, "odakta", w.isKeyWindow, "ekranda", NSScreen.main!.frame.contains(w.frame)); p.performClose(nil)
        }
        son(5) { print("panel kapandi", !p.isShown, "odak dondu", NSWorkspace.shared.frontmostApplication?.processIdentifier == once) }
    }
    /// Sırada maskot adı varsa ona geçer (pati,klasor)
    func siradaki(_ m: Motor) -> Gosteri? {
        guard !sira.isEmpty, m.zaman > 3 else { return nil }
        let k = sira.removeFirst()
        if OLANLAR.contains(where: { $0.kod == k }) { print("maskot", k); Ayar.bir.maskot = k; return nil }
        return Gosteri(rawValue: k)
    }
    func kare(_ s: Double, _ m: Motor, _ d: Dosya, _ b: Boyaci, _ k: Kare, _ r: Renk, _ t: MTLTexture, _ balon: (CGImage, CGRect)?) {
        let ad = m.oynayan?.rawValue ?? ""
        if ad != kim {
            if !kim.isEmpty, aralik.count > 60 { let l = aralik.sorted(); print(kim, "kare", l.count, "orta", String(format: "%.1f", l[l.count / 2] * 1000), "ms  %99", String(format: "%.1f", l[l.count * 99 / 100] * 1000), "en uzun", String(format: "%.1f", l.last! * 1000), "geciken", l.filter { $0 > 0.025 }.count, "bellek", d.boyut / 1_000_000, "MB") }
            print("oynayan", ad.isEmpty ? "-" : ad)
            kim = ad; aralik = []; once = 0
        }
        if once > 0 { aralik.append(s - once); if s - once > 0.025, !ad.isEmpty { print("  gec", String(format: "%.0f ms", (s - once) * 1000), m.klip, Int(m.kare), aralik.count) } }
        once = s; n += 1
        if let cek, n % 40 == 0 {
            let q = MTLTextureDescriptor.texture2DDescriptor(pixelFormat: .bgra8Unorm, width: t.width, height: t.height, mipmapped: false); q.usage = [.renderTarget, .shaderRead]
            let h = b.g.makeTexture(descriptor: q)!
            if b.ciz(d, k, renk: r, hedef: h, zemin: MTLClearColorMake(0.10, 0.11, 0.14, 1)) {
                // balon ayrı katmandır, ekranda göründüğü yere burada konur; taşan kısmı da görünsün diye resim genişler
                let r = resim(h), c = CGContext(data: nil, width: r.width + 500, height: r.height, bitsPerComponent: 8, bytesPerRow: 0, space: CGColorSpace(name: CGColorSpace.sRGB)!, bitmapInfo: CGImageAlphaInfo.noneSkipFirst.rawValue)!
                c.draw(r, in: CGRect(x: 0, y: 0, width: r.width, height: r.height)); if let (g, y) = balon { c.draw(g, in: y) }
                yaz(c.makeImage()!, String(format: "%@/%04d.png", cek, n / 40))
            }
        }
    }
}

private func resim(_ t: MTLTexture) -> CGImage {
    var b = [UInt8](repeating: 0, count: t.width * t.height * 4)
    t.getBytes(&b, bytesPerRow: t.width * 4, from: MTLRegionMake2D(0, 0, t.width, t.height), mipmapLevel: 0)
    let c = CGContext(data: &b, width: t.width, height: t.height, bitsPerComponent: 8, bytesPerRow: t.width * 4, space: CGColorSpace(name: CGColorSpace.sRGB)!, bitmapInfo: CGImageAlphaInfo.noneSkipFirst.rawValue | CGBitmapInfo.byteOrder32Little.rawValue)!
    return c.makeImage()!
}
func yaz(_ r: CGImage, _ y: String) { try? NSBitmapImageRep(cgImage: r).representation(using: .png, properties: [:])!.write(to: URL(fileURLWithPath: y)) }
private func bekle(_ d: Dosya, _ k: Klip, _ i: Int) { for _ in 0..<2000 where !d.var_mi(k, i) { d.iste(k, i); usleep(2000) } }

func sina(_ a: [String], _ d: Dosya, _ b: Boyaci) {
    switch a[1] {
    case "--sina":
        var hata = 0
        func e(_ ad: String, _ x: Bool) { if !x { hata += 1; print("HATA", ad) } }
        for (p, n, t, c) in [("com.apple.Safari", "Safari", nil, Cesit.tarayici), ("com.google.Chrome", "Google Chrome", nil, .tarayici), ("com.google.Chrome.app.abc", "YouTube Music", nil, .muzik), ("com.spotify.client", "Spotify", nil, .muzik), ("com.apple.finder", "Finder", nil, .klasor), ("com.valvesoftware.steam", "Steam", nil, .oyun),
            ("com.openai.chat", "ChatGPT", nil, .zeka), ("com.anthropic.claudefordesktop", "Claude", nil, .zeka), ("com.apple.systempreferences", "Sistem Ayarları", nil, .ayar), ("com.apple.dt.Xcode", "Xcode", nil, .kod), ("net.whatsapp.WhatsApp", "WhatsApp", nil, .mesaj), ("com.obsproject.obs-studio", "OBS", nil, .kurgu), ("bilinmeyen.oyun", "Zork", "public.app-category.action-games", .oyun), ("com.bitwarden.desktop", "Bitwarden", nil, .guvenlik), ("com.apple.iWork.Numbers", "Numbers", nil, .tablo), ("com.apple.Preview", "Önizleme", nil, .okuma)] as [(String, String, String?, Cesit)] { e("tani \(n)", tani(paket: p, ad: n, tur: t) == c) }
        e("tanimaz", tani(paket: "x.y", ad: "Zork") == nil)
        let s = 1_798_190_000.0
        let l = cozClaude("Current session: 12% used · resets 11:30pm (Europe/Istanbul)\nCurrent week (all models): 3% used · day 5 of 7 · resets Dec 28, 6am (Europe/Istanbul)\nCurrent week (Fable): 0% used · resets Jan 2, 6am (Europe/Istanbul)\nLast 24h", s)
        e("claude", l.map { "\($0.dakika) \($0.kalan) \($0.ek)" } == ["300 88 ", "10080 97 ", "10080 100 Fable"] && l.allSatisfy { $0.yenilenme > s } && l[0].yenilenme - s <= 86400)
        // eksik, yarım ya da başka işe ait dosya maskot sayılmaz
        e("dosya yok", Dosya("yok") == nil); e("baska dosya", Dosya("kartlar") == nil && Dosya("kartlar", sart: []) != nil)
        let yarim = NSTemporaryDirectory() + "yarim-" + UUID().uuidString; try? Data(contentsOf: kareYolu("fitil"), options: .alwaysMapped).prefix(200_000).write(to: URL(fileURLWithPath: yarim + ".bin")); e("yarim dosya", Dosya(yarim) == nil); try? FileManager.default.removeItem(atPath: yarim + ".bin")
        // maskot kapalıyken bellekte kare durmaz, yoldaki de girmez; açılınca geri gelir
        if let g = Dosya("fitil"), let k = g.klipler["dur"] {
            g.iste(k, 0); g.uyandir(false); _ = Motor(g); Thread.sleep(forTimeInterval: 0.5)
            e("kapaliyken bos", g.boyut == 0); g.uyandir(true); g.iste(k, 0); bekle(g, k, 0); e("acilinca dolar", g.boyut > 0)
        }
        for m in MASKOTLAR { e("\(m.kod) kareleri", Dosya(m.kod)?.saglam == true) }
        e("claude bos", cozClaude("Not logged in", s).isEmpty)
        // yıl sonunda yılı da yazar; gün sanılmasın
        for m in ["Jan 2, 2027, 6am", "Jan 2, 2027 at 6am", "Jan 2 2027 6:00am"] { e(m, tarih(m, s).map { Calendar(identifier: .gregorian).dateComponents([.year, .month, .day, .hour], from: Date(timeIntervalSince1970: $0)) } == DateComponents(year: 2027, month: 1, day: 2, hour: 6)) }
        let c = "{\"rate_limits\":{\"limit_id\":\"codex\",\"primary\":{\"used_percent\":56.0,\"window_minutes\":10080,\"resets_at\":200},\"secondary\":null}}\n{\"rate_limits\":{\"limit_id\":\"baska\"}}"
        let eski = Limit(pencereler: [Pencere(dakika: 300, kalan: 5, yenilenme: 10, ek: "")], okundu: Date().timeIntervalSince1970 - 60)
        e("taze", Ayar.taze(eski)?.pencereler[0].kalan == 100 && Ayar.taze(Limit(pencereler: [], okundu: 0)) == nil)
        e("codex", cozCodex(c, 100) == [Pencere(dakika: 10080, kalan: 44, yenilenme: 200, ek: "")] && cozCodex(c, 300)?[0].kalan == 100 && cozCodex("bozuk", 0) == nil)
        // Codex açılınca sona boş limit yazar, önceki geçerlidir
        let bos = sonLimit(Data(("{\"timestamp\":\"2026-12-26T23:53:07.788Z\"," + c.split(separator: "\n")[0].dropFirst() + "\n{\"timestamp\":\"2026-12-27T00:51:00.000Z\",\"rate_limits\":null}\n").utf8))
        // Dock: 22 sabit, ayraç, 4 açık, ayraç, çöp. Örnek ölçü: iki pencere küçültülmüş, 23. ve 26. simgeye bakılır
        let dk = { (i: Int, d: (sol: CGFloat, en: CGFloat, boy: CGFloat)) in Uygulama.dockOrtasi(i, 27, [22, 26], d) }
        e("dock yeri", abs(dk(22, (35, 1609, 72)) - 1266.3) < 1.5 && abs(dk(25, (35, 1609, 72)) - 1425.9) < 1.5 && abs(dk(21, (35, 1609, 72)) - 1188.8) < 1.5)
        // ölçülen dört Dock boyu: küçültülmüş pencere yok, iki, üç, dört
        for (d, n) in [((39, 1602, 76), 27), ((35, 1609, 72), 29), ((34, 1612, 71), 30), ((34, 1612, 69), 31)] as [((CGFloat, CGFloat, CGFloat), Int)] {
            let o = (sol: d.0, en: d.1, boy: d.2); e("dock \(n) yer", abs(d.1 / (dk(1, o) - dk(0, o)) - CGFloat(n) - 1.188) < 0.01)
        }
        ajanSina(e)
        codexSina(e)
        e("codex bos", bos.map { Int($0.an ?? 0) == 1_798_329_187 && cozCodex($0.satir, 100)?[0].kalan == 44 } == true && sonLimit(Data("bozuk".utf8)) == nil)
        for g in Gosteri.allCases { for (k, _) in g.klipler(1) { e("klip \(g) \(k)", d.klipler[k] != nil) } }
        // her gösteri baştan sona oynar, evinde ve sakin biter; yerler atlamaz
        for (g, yer, uzak) in Gosteri.allCases.map({ ($0, Float(200), Float(0)) }) + [(.yanma, 56, 0), (.koz, 26, 0), (.selam, 20, 0), (.klasor, 84, -1400), (.kutuk, 84, -400), (.muzik, 84, -120), (.mujde, 56, -114), (.cagir, 56, -76), (.klasor, 56, 12), (.sevin, 56, -4)] {
            let m = Motor(d); m.sagYer = yer; m.solYer = 1500; var enSol: Float = 0; var enSag: Float = 0; var once: Float = 0, bas = false, sn: Float = 0
            m.basla(g, uzak)
            for _ in 0..<6000 {
                if let k = d.klipler[m.klip] { bekle(d, k, Int(m.kare) / d.parca) }
                m.adim(1 / 60); sn += 1 / 60
                if m.oynayan != nil { bas = true }
                if abs(m.x - once) > (m.klip.hasPrefix("dalis") ? 90 : 6.5) { e("\(g) atladi \(once) \(m.x) \(m.klip)", false) }
                once = m.x; enSag = max(enSag, m.x); enSol = min(enSol, m.x)
                if bas && m.bosta { break }
            }
            e("\(g) bitmedi \(m.klip) x \(m.x) \(sn)", bas && m.bosta && abs(m.x) < 0.01)
            e("\(g) alanindan tasti \(enSol) \(enSag) / \(m.uzanti)", enSol > m.uzanti.0 - 100 && enSag < m.uzanti.1 + 106 && (uzak == 0 || enSol < uzak))
            if yer < 60 { e("\(g) saga tasti \(enSag) / \(yer)", enSag < yer - 8) }
            print(g, "\(Int(sn)) sn", terminator: "  ")
            d.topla(1)
        }
        print(hata == 0 ? "\nTAMAM" : "\n\(hata) HATA")
    case "--cek":
        // --cek cikti.png renk paket adım klip...
        let r = RENKLER.first { $0.kod == a[3] }!, u: Float = 3, W = 420, H = 330
        let ic = NSWorkspace.shared.urlForApplication(withBundleIdentifier: a[4]).map { NSWorkspace.shared.icon(forFile: $0.path) }
        b.simgeVer(ic, u: u)
        let n = Int(a[5])!, kl = a[6...]
        let t = MTLTextureDescriptor.texture2DDescriptor(pixelFormat: .bgra8Unorm, width: W, height: H, mipmapped: false); t.usage = [.renderTarget, .shaderRead]
        let c = CGContext(data: nil, width: W * n, height: H * kl.count, bitsPerComponent: 8, bytesPerRow: 0, space: CGColorSpace(name: CGColorSpace.sRGB)!, bitmapInfo: CGImageAlphaInfo.noneSkipFirst.rawValue)!
        for (j, ad) in kl.enumerated() { guard let k = d.klipler[ad] else { print("yok", ad); continue }
            for i in 0..<n {
                let f = min(k.n - 1, (k.n * i + k.n / 2) / n); bekle(d, k, f / d.parca)
                let h = b.g.makeTexture(descriptor: t)!, s = k.sahne[f]
                let yalniz = ["dur", "etraf", "selam", "hapsir", "inat", "nobet", "yanma", "dogus", "koz1", "koz2", "uyur", "uyuBas"].contains(ad)
                _ = b.ciz(d, Kare(klip: k, f: f, ayak: [Float(W) / 2 + s.x * u, Float(H) - 30 - s.y * u], u: u, sahne: s, simge: [Float(W) / 2, Float(H) - 30 - 2.4 * u], simgeBoyu: yalniz ? 0 : 1), renk: r, hedef: h, zemin: MTLClearColorMake(0.10, 0.11, 0.14, 1))
                c.draw(resim(h), in: CGRect(x: W * i, y: H * (kl.count - 1 - j), width: W, height: H))
            }
            d.topla(0)
        }
        yaz(c.makeImage()!, a[2])
    case "--kadraj":
        // penceresinden taşan var mı: her klibin gerçekten boyanan yeri, evine göre birim
        var (sol, sag, ust, alt) = (Float(0), Float(0), Float(0), Float(0)), kim = ["", "", "", ""]
        for g in Gosteri.allCases { (sol, sag, ust, alt) = (0, 0, 0, 0); defer { print(g, "sol", sol, kim[0], "sag", sag, kim[1], "ust", ust, kim[2], "alt", alt, kim[3]) }; for (ad, _) in g.klipler(1) { let k = d.klipler[ad]!, o: Float = g.simgesiz ? 0 : Motor.SIMGE
            for f in stride(from: 0, to: k.n, by: 4) {
                bekle(d, k, f / d.parca)
                let s = k.sahne[f]
                _ = d.kare(k, f) { p, adim in for y in 0..<k.boy { for x in 0..<k.en where p[2 * adim + y * k.en + x] > 6 || p[adim + y * k.en + x] > 20 {
                    let bx = Float(x) / d.pk - Dosya.en / 2 - k.yan + s.x + o, by = Dosya.taban + k.ust - Float(y) / d.pk + s.y
                    if bx < sol { sol = bx; kim[0] = ad }; if bx > sag { sag = bx; kim[1] = ad }; if by > ust { ust = by; kim[2] = ad }; if by < alt { alt = by; kim[3] = ad }
                } } }
            }
            d.topla(0)
        } }
    case "--balon":
        let l = [(Ne.bitti, "Örnek oturum", Kuyruk.sol), (.cevap, "Ana sayfanın tasarımını baştan yapma ve bütün ekranlarda deneme", .sol), (.izin, "Örnek oturum", .sag), (.bitti, "", .alt)]
        let c = CGContext(data: nil, width: 1500, height: 460, bitsPerComponent: 8, bytesPerRow: 0, space: CGColorSpace(name: CGColorSpace.sRGB)!, bitmapInfo: CGImageAlphaInfo.noneSkipFirst.rawValue)!
        for (j, koyu) in [true, false].enumerated() {
            c.setFillColor(koyu ? CGColor(srgbRed: 0.16, green: 0.18, blue: 0.24, alpha: 1) : CGColor(srgbRed: 0.80, green: 0.84, blue: 0.90, alpha: 1)); c.fill([CGRect(x: 0, y: 230 * j, width: 1500, height: 230)])
            var x = 10.0
            for (i, (ne, ad, k)) in l.enumerated() { let r = BalonResmi(Haber(no: (i + j) % 2 == 0 ? 1 : -1, ne: ne, ad: ad), koyu: koyu), g = r.ciz(k, 2)!; c.draw(g, in: CGRect(x: x, y: Double(230 * j + 30), width: Double(g.width), height: Double(g.height))); x += Double(g.width) - 20 }
        }
        yaz(c.makeImage()!, a[2])
    case "--menu":
        // menü çubuğundaki resim: iki limit, tek limit, okunmamış, hepsi kapalı
        let c = CGContext(data: nil, width: 1000, height: 160, bitsPerComponent: 8, bytesPerRow: 0, space: CGColorSpace(name: CGColorSpace.sRGB)!, bitmapInfo: CGImageAlphaInfo.noneSkipFirst.rawValue)!
        c.setFillColor(CGColor(gray: 0.92, alpha: 1)); c.fill([CGRect(x: 0, y: 0, width: 1000, height: 160)])
        NSGraphicsContext.current = NSGraphicsContext(cgContext: c, flipped: false); var x = 40.0
        for l in [[58, 84], [84], [nil, 84], []] as [[Int?]] { let r = Uygulama.menuResmi(l); r.draw(in: NSRect(x: x, y: 32, width: r.size.width * 6, height: 96)); x += r.size.width * 6 + 60 }
        yaz(c.makeImage()!, a[2])
    case "--panel":
        let u = NSApplication.shared; u.setActivationPolicy(.prohibited)
        u.appearance = NSAppearance(named: a[3] == "koyu" ? .darkAqua : .aqua)
        if Ayar.bir.codexAcik { Ayar.bir.codex = codexLimiti() }; if let k = Dosya("kartlar", sart: []) { for m in OLANLAR { Ayar.bir.portreler[m.kod] = b.portre(k, m.kod, renk: a.count > 4 ? RENKLER.first { $0.kod == a[4] }! : Ayar.bir.renkler, nokta: PORTRE) } }
        let h = NSHostingView(rootView: Panel().background(Color(nsColor: .windowBackgroundColor)))
        h.frame = NSRect(origin: .zero, size: h.fittingSize)
        let w = NSWindow(contentRect: h.frame, styleMask: [.borderless], backing: .buffered, defer: false); w.contentView = h
        RunLoop.main.run(until: Date().addingTimeInterval(0.6))
        let p = NSBitmapImageRep(bitmapDataPlanes: nil, pixelsWide: Int(h.bounds.width * 2), pixelsHigh: Int(h.bounds.height * 2), bitsPerSample: 8, samplesPerPixel: 4, hasAlpha: true, isPlanar: false, colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0)!
        p.size = h.bounds.size
        h.cacheDisplay(in: h.bounds, to: p)
        yaz(p.cgImage!, a[2])
    case "--film":
        // --film klasör paket:gosteri:renk ...  gösterileri baştan sona, saniyede 30 kare resme döker
        let u: Float = 3, W = 660, H = 366; var no = 0
        let td = MTLTextureDescriptor.texture2DDescriptor(pixelFormat: .bgra8Unorm, width: W, height: H, mipmapped: false); td.usage = [.renderTarget, .shaderRead]
        let h = b.g.makeTexture(descriptor: td)!, sira = DispatchQueue(label: "yaz", attributes: .concurrent), grup = DispatchGroup(), hak = DispatchSemaphore(value: 6)
        for q in a[3...] {
            let p = q.split(separator: ":").map(String.init), m = Motor(d), r = RENKLER.first { $0.kod == p[2] }!
            b.simgeVer(NSWorkspace.shared.urlForApplication(withBundleIdentifier: p[0]).map { NSWorkspace.shared.icon(forFile: $0.path) }, u: u)
            m.sagYer = 60; m.basla(Gosteri(rawValue: p[1])!)
            var bas = false
            for i in 0..<3000 {
                bekle(d, d.klipler[m.klip]!, Int(m.kare) / d.parca); m.adim(1 / 60)
                if m.oynayan != nil { bas = true }
                if bas && m.bosta { break }
                guard i % 2 == 0 else { continue }
                let k = d.klipler[m.klip]!, f = min(Int(m.kare), k.n - 1); bekle(d, k, f / d.parca)
                let o = Float(W) * 0.62, y = Float(H) - 24
                _ = b.ciz(d, Kare(klip: k, f: f, ayak: [o + m.x * u, y - m.sahne.y * u], u: u, sahne: m.sahne, simge: [o + Motor.SIMGE * u, y - Boyaci.simgeAlt * u], simgeBoyu: m.cikis), renk: r, hedef: h, zemin: MTLClearColorMake(0.085, 0.09, 0.115, 1))
                let g = resim(h), ad = String(format: "%@/%05d.png", a[2], no); no += 1
                hak.wait(); sira.async(group: grup) { yaz(g, ad); hak.signal() }
            }
            d.topla(0)
        }
        grup.wait(); print(no, "kare")
    case "--limit":
        print("claude", claudeLimiti()); print("codex", codexLimiti()?.pencereler ?? [])
    default: print("bilinmeyen", a[1])
    }
}

/// Claude'un ne zaman haber verdiği
private func ajanSina(_ e: (String, Bool) -> Void) {
    func j(_ s: String) -> Oturum? { cozOturum(Data(s.utf8)) }
    e("oturum", j("{\"pid\":42,\"name\":\"Pano \\u00e7ubu\\u011fu\\n son\",\"status\":\"waiting\",\"waitingFor\":\"permission prompt\",\"statusUpdatedAt\":1798329255735,\"entrypoint\":\"claude-desktop\"}") == Oturum(no: 42, ad: "Pano çubuğu son", hal: .bekliyor, izin: true, an: 1_798_329_255_735))
    e("oturum degil", j("{}") == nil && j("{\"pid\":7,\"status\":\"idle\",\"statusUpdatedAt\":9,\"entrypoint\":\"cli\"}") == nil && j("{\"pid\":7,\"stat") == nil && j("{\"pid\":7,\"status\":\"idle\",\"statusUpdatedAt\":9,\"entrypoint\":\"claude-desktop\"}")?.ad == "")
    e("yasiyor", yasiyor(getpid()) && !yasiyor(999_999))
    var t = Takip()
    func b(_ h: Hal?, _ an: Int, _ s: Int, yasar: Bool = false) -> ([Olan], Bool) { t.bak(h.map { [Oturum(no: 1, ad: "iş", hal: $0, izin: false, an: an)] } ?? [], s, yasar: { _ in yasar }) }
    func d(_ ad: String, _ x: ([Olan], Bool), _ o: [Olan], _ k: Bool) { e("takip " + ad, x.0 == o && x.1 == k) }
    let g: [Olan] = [.gecti(1)]; func h(_ n: Ne) -> [Olan] { [.haber(Haber(no: 1, ne: n, ad: "iş"))] }
    d("bosta susar", b(.bos, 0, 90_000), [], false); d("baslar", b(.calisiyor, 100_000, 100_000), g, false); d("kisa", b(.bos, 102_000, 109_000), [], false)
    _ = b(.calisiyor, 200_000, 200_000)
    d("bekler", b(.bos, 260_000, 260_100), [], true); d("bitti", b(.bos, 260_000, 263_000), h(.bitti), false); d("bir kez", b(.bos, 260_000, 300_000), [], false); d("eskir", b(.calisiyor, 310_000, 310_000), g, false)
    d("soru bekler", b(.bekliyor, 315_000, 315_200), [], true); d("hemen cevap", b(.calisiyor, 315_900, 316_000), [], false)
    _ = b(.bekliyor, 318_000, 318_000); d("soru", b(.bekliyor, 318_000, 320_000), h(.cevap), false); d("cevaplandi", b(.calisiyor, 330_000, 330_000), g, false)
    _ = b(.bos, 331_000, 331_000); d("ara", b(.calisiyor, 332_000, 332_000), [], false); _ = b(.bos, 334_000, 334_000); d("ayni is", b(.bos, 334_000, 337_000), h(.bitti), false)
    _ = b(.calisiyor, 400_000, 400_000); _ = b(.bekliyor, 420_000, 420_000); _ = b(.bekliyor, 420_000, 422_000); d("durduruldu", b(.bos, 430_000, 440_000), g, false)
    _ = b(.bekliyor, 450_000, 452_000); d("kapandi", b(nil, 0, 453_000), g, false)
    _ = b(.bekliyor, 500_000, 502_000); d("yeni soru", b(.bekliyor, 510_000, 512_000), h(.cevap), false); _ = b(.calisiyor, 520_000, 520_000)
    d("okunamadi", b(nil, 0, 521_000, yasar: true), [], false); d("sonra bitti", b(.bos, 530_000, 533_000), h(.bitti), false)
}

/// Codex'in kaydı nasıl okunuyor, ne zaman haber veriyor. Geçici klasörde, gerçeğine dokunmadan.
private func codexSina(_ e: (String, Bool) -> Void) {
    let A = "01a2c71a-fdbb-7db2-a5ca-b4ea1cec0088", no = CodexIsleri.numara(A), sifir = 1_798_624_800_000
    func s(_ an: String, _ tur: String, _ p: String) -> String { "{\"timestamp\":\"2026-12-30T10:00:\(an)Z\",\"ordinal\":7,\"type\":\"\(tur)\",\"payload\":\(p)}\n" }
    func o(_ an: String, _ ad: String, _ ek: String = "") -> String { s(an, "event_msg", "{\"type\":\"\(ad)\"\(ek)}") }
    func soru(_ an: String, _ ad: String = "request_user_input_async") -> String { s(an, "response_item", "{\"type\":\"function_call\",\"name\":\"\(ad)\",\"arguments\":\"{}\",\"call_id\":\"c1\"}") }
    func cevap(_ an: String, _ bas: String = "") -> String { s(an, "response_item", "{\"type\":\"message\",\"role\":\"user\",\"content\":[{\"type\":\"input_text\",\"text\":\"\(bas)<send_user_message_question_reply>evet\"}]}") }
    func c(_ t: String, _ sn: Double, _ k: Kayit) -> Bool { cozKayit(Data(t.utf8)).map { $0.an == sifir + Int(sn * 1000) && $0.ne == k } ?? false }
    e("kayit", c(o("01.250", "task_started"), 1.25, .basladi) && c(o("02.000", "task_complete", ",\"error\":null"), 2, .bitti) && c(o("02.000", "task_complete", ",\"error\":{\"message\":\"x\"}"), 2, .hata) && c(o("02.000", "turn_aborted"), 2, .durdu))
    e("kayit soru", c(soru("03.000"), 3, .soru(nil)) && c(soru("03.000", "request_user_input"), 3, .soru("c1")) && c(cevap("04.000"), 4, .cevap))
    e("kayit degil", [cevap("04.000", "bak: "), o("05.000", "item_completed", ",\"item\":{\"type\":\"task_complete\"}"), "", "{", "null", "{\"type\":\"event_msg\",\"payload\":{\"type\":\"task_sta"].allSatisfy { cozKayit(Data($0.utf8)) == nil })
    e("numara", no < 0 && Kim(no) == .codex && Kim(getpid()) == .claude)
    let fm = FileManager.default, kok = NSTemporaryDirectory() + "fitil-codex-\(getpid())", gun = kok + "/sessions/2026/12/30", kilit = kok + "/thread-writer-locks"
    defer { try? fm.removeItem(atPath: kok) }
    for y in [gun, kilit] { try? fm.createDirectory(atPath: y, withIntermediateDirectories: true) }
    try? "{\"id\":\"\(A)\",\"thread_name\":\"eski\"}\n{\"id\":\"\(A)\",\"thread_name\":\"\\u00d6rnek  i\\u015f\"}\n".write(toFile: kok + "/session_index.jsonl", atomically: true, encoding: .utf8)
    func dosya(_ k: String) -> String { gun + "/rollout-2026-12-30T10-00-00-\(k).jsonl" }
    func ac(_ k: String, _ kim: String, _ kaynak: String) { fm.createFile(atPath: "\(kilit)/\(k).lock", contents: nil); fm.createFile(atPath: dosya(k), contents: Data(s("00.000", "session_meta", "{\"id\":\"\(k)\",\"originator\":\"\(kim)\",\"source\":\(kaynak)}").utf8)) }
    func ekle(_ k: String, _ t: String) { guard let f = FileHandle(forWritingAtPath: dosya(k)) else { return }; _ = try? f.seekToEnd(); f.write(Data(t.utf8)); try? f.close() }
    var i = CodexIsleri(kok)
    func b(_ sn: Int) -> ([Olan], Double) { i.bak(sifir + sn * 1000) }
    func h(_ n: Ne) -> [Olan] { [.haber(Haber(no: no, ne: n, ad: "Örnek iş"))] }
    func d(_ ad: String, _ x: ([Olan], Double), _ l: [Olan], _ ara: Double) { e("codex " + ad, x.0 == l && x.1 == ara) }
    d("bos", b(0), [], 30)
    fm.createFile(atPath: "\(kilit)/\(A).lock", contents: nil); d("kaydi yok", b(0), [], 1)
    ac(A, "Codex Desktop", "\"vscode\""); ekle(A, o("01.000", "task_started")); d("basladi", b(1), [], 1)
    let y = soru("05.000"); ekle(A, String(y.prefix(60))); d("yarim satir", b(8), [], 1); ekle(A, String(y.dropFirst(60))); d("soru", b(9), h(.cevap), 1)
    ekle(A, cevap("20.000")); d("cevap", b(20), [.gecti(no)], 1)
    ekle(A, o("30.000", "task_complete")); d("bekler", b(31), [], 0.5); d("bitti", b(33), h(.bitti), 3); d("bir kez", b(40), [], 3)
    ekle(A, o("41.000", "task_started") + soru("42.000")); d("ikinci soru", b(44), [.gecti(no)] + h(.cevap), 1); ekle(A, o("50.000", "task_complete")); d("sorulu bitti", b(53), h(.bitti), 3)
    ekle(A, o("54.000", "task_started")); _ = b(54); ekle(A, o("58.000", "turn_aborted")); d("durduruldu", b(62), [], 3)
    ekle(A, o("20.000", "task_started") + o("26.000", "task_complete")); d("arada biten", b(27), [.gecti(no)], 0.5); d("arada biten soylenir", b(29), h(.bitti), 3)
    ekle(A, o("30.000", "task_started") + o("36.000", "task_complete")); _ = b(37); ekle(A, o("37.000", "task_started") + o("38.000", "turn_aborted")); d("hemen durdurulan", b(38), [], 3); d("hemen durdurulan susar", b(45), [], 3)
    ekle(A, o("55.000", "task_started")); _ = b(63); ekle(A, o("59.000", "task_complete", ",\"error\":{}")); d("yarida kaldi", b(64), h(.cagiriyor), 3)
    for (n, (kim, kaynak)) in [("codex_exec", "\"exec\""), ("Claude Code", "\"vscode\""), ("Codex Desktop", "{\"subagent\":{}}")].enumerated() { let k = A.dropLast() + "\(n + 1)"; ac(String(k), kim, kaynak); ekle(String(k), o("10.000", "task_started")) }
    e("codex sayilmayan", b(65).0 == [] && i.l.count == 1 && i.degil.count == 3)
    let C = A.dropLast() + "4", cn = CodexIsleri.numara(String(C)); var y2 = CodexIsleri(kok)
    ac(String(C), "Codex Desktop", "\"vscode\""); ekle(String(C), o("10.000", "task_started") + soru("11.000"))
    e("codex ilk bakista soru", y2.bak(sifir + 14_000).0 == [.haber(Haber(no: cn, ne: .cevap, ad: ""))])
    ekle(String(C), o("40.000", "task_complete")); e("codex sonra biten", y2.bak(sifir + 44_000).0 == [.haber(Haber(no: cn, ne: .bitti, ad: ""))]); try? fm.removeItem(atPath: "\(kilit)/\(C).lock")
    ekle(A, o("56.000", "task_started")); _ = b(66); ekle(A, o("59.900", "task_complete")); try? fm.removeItem(atPath: kilit)
    e("codex kapaninca", b(61).0 == [] && b(63).0 == h(.bitti) && b(70).0 == [] && i.l.isEmpty && i.degil.isEmpty)
    fm.createFile(atPath: dosya(A), contents: Data((o("00.000", "task_started") + soru("01.000") + String(repeating: "x", count: 900_000)).utf8))
    e("codex eski soru", CodexIsi(dosya(A), sifir + 5_000)?.hal == .bekliyor && CodexIsi(dosya(A), sifir + 5_000 + CodexIsi.eskiSoru)?.hal == .calisiyor)
    fm.createFile(atPath: dosya(A), contents: Data((o("00.000", "task_started") + String(repeating: "x", count: 600_000) + "\n" + soru("01.000", "request_user_input")).utf8))
    var u = CodexIsi(dosya(A), sifir + 5_000); ekle(A, cevap("02.000")); u?.oku(sifir + 6_000)
    e("codex uzun is", u?.hal == .bekliyor && u?.gecis.map(\.an) == [0, sifir + 1_000])
}
