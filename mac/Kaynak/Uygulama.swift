// Pencere, menü çubuğu simgesi ve Fitil'in ne zaman ne yapacağı.
import AppKit
import SwiftUI
import Combine
import QuartzCore

/// Fitil'in sahnesi: saydam, tıklamayı alttakine bırakan bir pencere
final class Sahnesi: NSView {
    let metal = CAMetalLayer()
    var basildi: ((NSEvent) -> Void)?, suruklendi: ((NSEvent) -> Void)?, birakildi: ((NSEvent) -> Void)?, sagdan: (() -> Void)?
    init(_ g: MTLDevice) {
        super.init(frame: .zero)
        layer = CALayer(); wantsLayer = true; layer!.addSublayer(metal)
        metal.device = g; metal.pixelFormat = .bgra8Unorm; metal.isOpaque = false; metal.framebufferOnly = true
        metal.colorspace = CGColorSpace(name: CGColorSpace.sRGB); metal.maximumDrawableCount = 3
    }
    required init?(coder: NSCoder) { nil }
    override func acceptsFirstMouse(for event: NSEvent?) -> Bool { true }
    override func mouseDown(with e: NSEvent) { basildi?(e) }
    override func mouseDragged(with e: NSEvent) { suruklendi?(e) }
    override func mouseUp(with e: NSEvent) { birakildi?(e) }
    override func rightMouseDown(with e: NSEvent) { sagdan?() }
}

final class Uygulama: NSObject, NSApplicationDelegate, NSPopoverDelegate {
    private let deneme = Deneme()
    private var dosya: Dosya, motor: Motor
    private let boyaci: Boyaci, ayar = Ayar.bir
    private var portreRenk = ""
    private let portreSira = DispatchQueue(label: "fitil.portre", qos: .userInitiated)
    private var pencere: NSPanel!, sahne: Sahnesi!, bag: NSObject?, menu: NSStatusItem!, acilir = NSPopover()
    private var izler: Set<AnyCancellable> = [], fareIzi: [Any] = [], simgeAnahtari = ""
    /// `sahnedeki`: gösteri sürerken simge değişmez, öne başka uygulama gelse de
    private var son = 0.0, ondeki: NSRunningApplication?, sahnedeki: NSImage?, cesit: Cesit?, ondeBas = 0.0, tepki = false
    /// uygulamanın simgesiyle en son ne zaman oynadı, dakikayla değil motorun saatiyle
    private var oynanan: [String: Double] = [:], adimYeri = CGRect.zero
    private var gosteri = 90.0, kucuk = 35.0, bakis = 0.0, topla = 0.0
    /// Dock'tan okunan yerler, ne zaman ve hangi ekran için
    private var dockYerleri: (an: Double, ekran: NSRect, l: [String: CGFloat]?) = (-1, .zero, nil), dockOkunuyor: Double?, tikBekler = false
    private let dockKuyrugu = DispatchQueue(label: "fitil.dock", qos: .userInitiated)
    private var sonBoy = 0.0, dockHali = "", dockBakis = 0.0, kapandi = 0.0, paneldenOnce: NSRunningApplication?
    private var menuLimit: (Limit?, Limit?, Bool, Bool) = (nil, nil, true, true)
    private var izleyiciler: [Kim: Izler] = [:], okunmamis: [Haber] = [], haberSirasi: [Int32] = [], donunce: [Int32] = []
    /// sıradaki haberin beklemeye başladığı an
    private var siraBas: (no: Int32, an: Double)?
    private var kart: (no: Int32, katman: CALayer, yer: CGRect, yanda: Bool, acildi: Double, bitis: Double)?
    private var ev = CGPoint.zero, tutus: (x: CGFloat, konum: CGFloat, oynadi: Bool)?, cizilen = ""
    /// pencerenin eni, boyu ve evin solunda kalan yer, birim: en geniş hareket sola 97, sağa 102, yukarı 111 birim gider
    static let EN: CGFloat = 232, BOY: CGFloat = 122, SOL: CGFloat = 118

    init?(_ d: Dosya, _ b: Boyaci) { d.uyandir(Ayar.bir.gorunur); (dosya, boyaci, motor) = (d, b, Motor(d)); super.init() }

    func applicationDidFinishLaunching(_ n: Notification) {
        sahne = Sahnesi(boyaci.g)
        pencere = NSPanel(contentRect: .zero, styleMask: [.borderless, .nonactivatingPanel], backing: .buffered, defer: false)
        pencere.isOpaque = false; pencere.backgroundColor = .clear; pencere.hasShadow = false; pencere.ignoresMouseEvents = true
        pencere.hidesOnDeactivate = false; pencere.canHide = false; pencere.isReleasedWhenClosed = false; pencere.animationBehavior = .none
        pencere.level = NSWindow.Level(rawValue: Int(CGWindowLevelForKey(.dockWindow)) + 1)
        pencere.collectionBehavior = [.canJoinAllSpaces, .stationary, .ignoresCycle, .fullScreenNone]
        pencere.contentView = sahne
        pencere.setAccessibilityLabel(MASKOTLAR.first { $0.kod == dosya.kod }?.ad)
        sahne.basildi = { [unowned self] e in if balonda(pencere.convertPoint(toScreen: e.locationInWindow)) { return kartTik() }; tutus = (NSEvent.mouseLocation.x, ev.x + CGFloat(motor.x) * u, false) }
        sahne.suruklendi = { [unowned self] _ in surukle() }
        sahne.birakildi = { [unowned self] _ in if tutus?.oynadi == false { tikla() }; tutus = nil }
        sahne.sagdan = { [unowned self] in panelAc() }
        menuKur(); yerlestir()
        let m = NSWorkspace.shared.notificationCenter
        m.addObserver(forName: NSWorkspace.didActivateApplicationNotification, object: nil, queue: .main) { [unowned self] n in onde(n.userInfo?[NSWorkspace.applicationUserInfoKey] as? NSRunningApplication) }
        m.addObserver(forName: NSWorkspace.activeSpaceDidChangeNotification, object: nil, queue: .main) { [unowned self] _ in yerlestir() }
        m.addObserver(forName: NSWorkspace.accessibilityDisplayOptionsDidChangeNotification, object: nil, queue: .main) { [unowned self] _ in sadelik() }
        NotificationCenter.default.addObserver(forName: NSApplication.didChangeScreenParametersNotification, object: nil, queue: .main) { [unowned self] _ in yerlestir() }
        ayar.objectWillChange.receive(on: DispatchQueue.main).sink { [unowned self] in degisti() }.store(in: &izler)
        // izin verilince ya da geri alınınca yerler hemen yeniden okunur
        DistributedNotificationCenter.default().addObserver(forName: Notification.Name("com.apple.accessibility.api"), object: nil, queue: .main) { [unowned self] _ in dockYerleri = (-1, .zero, nil); DispatchQueue.main.asyncAfter(deadline: .now() + 0.5) { [self] in ayar.izneBak(); dockYerleri = (-1, .zero, nil) } }
        onde(NSWorkspace.shared.frontmostApplication)
        sadelik(); degisti()
        if !motor.sade { motor.gel() }
        ayar.yenile(0)
        if let deneme, deneme.panel { deneme.panelDene({ [unowned self] in panelAc() }, acilir) }
        Timer.scheduledTimer(withTimeInterval: 600, repeats: true) { [unowned self] _ in ayar.yenile(540) }.tolerance = 60
    }
    private func sadelik() { motor.sade = NSWorkspace.shared.accessibilityDisplayShouldReduceMotion; if motor.sade { motor.eve() } }
    private var u: CGFloat { CGFloat(ayar.boy) }

    // ---------- yeri ----------
    /// Dock'un bulunduğu ekran; yoksa ana ekran
    private var ekran: NSScreen {
        let l = NSScreen.screens
        return l.first { $0.visibleFrame.minY > $0.frame.minY + 4 } ?? l.first { $0.visibleFrame.width < $0.frame.width - 4 } ?? l.first ?? NSScreen.main!
    }
    /// Dock'takilerin soldan sağa sırası ve hangi sıralardan önce ayraç durduğu: ayarından ve açık uygulamalardan bulunur, izin gerekmez
    private func dockSirasi() -> (sira: [String], ayrac: [Int], sabit: Int) {
        let d = UserDefaults(suiteName: "com.apple.dock")
        func l(_ k: String) -> [String] { ((d?.array(forKey: k) as? [[String: Any]]) ?? []).map { ($0["tile-data"] as? [String: Any])?["bundle-identifier"] as? String ?? "" } }
        let kalici = ["com.apple.finder"] + l("persistent-apps"), sonda = l("persistent-others").map { _ in "" } + [""]
        let acik = NSWorkspace.shared.runningApplications.filter { $0.activationPolicy == .regular && !kalici.contains($0.bundleIdentifier ?? "") }.sorted { ($0.launchDate ?? .distantPast) < ($1.launchDate ?? .distantPast) }.map { $0.bundleIdentifier ?? "" }
        // son kullanılanlar açıkken sabit olmayanlar kendi bölümünde, Dock'un tuttuğu sırayla durur
        let bolum = d?.object(forKey: "show-recents") as? Bool ?? true, sonlar = bolum ? l("recent-apps").filter { !kalici.contains($0) } : []
        let orta = sonlar + acik.filter { !sonlar.contains($0) }
        return (kalici + orta + sonda, (bolum && !orta.isEmpty ? [kalici.count] : []) + [kalici.count + orta.count], kalici.count)
    }
    private func dockAltta(_ e: NSScreen) -> Bool { e.visibleFrame.minY > e.frame.minY + 4 }
    private static let dockSor: (@convention(c) (UnsafeMutablePointer<CGRect>) -> Void)? = dlsym(UnsafeMutableRawPointer(bitPattern: -2), "CoreDockGetRect").map { unsafeBitCast($0, to: (@convention(c) (UnsafeMutablePointer<CGRect>) -> Void).self) }
    /// Dock'un gerçek yeri: soldan başladığı nokta, eni, boyu. macOS söylemezse simge sayısından bulunur.
    private func dockKutusu(_ e: NSScreen) -> (sol: CGFloat, en: CGFloat, boy: CGFloat) {
        let boy = e.visibleFrame.minY - e.frame.minY
        var r = CGRect.zero; Self.dockSor?(&r)
        if r.width > r.height, r.height > 20, abs(r.height - boy) < 12, r.minX >= e.frame.minX - 1, r.maxX <= e.frame.maxX + 1 { return (r.minX, r.width, r.height) }
        let d = dockSirasi(), en = min(e.frame.width - 68, (boy - Self.PAY) * (CGFloat(d.sira.count) + Self.bosluk(d.ayrac.count)))
        return (e.frame.midX - en / 2, en, boy)
    }
    /// Dock'un sağ ucu
    private func dockUcu(_ e: NSScreen) -> CGFloat { guard dockAltta(e) else { return e.visibleFrame.midX }; let k = dockKutusu(e); return k.sol + k.en }
    /// Dock'taki uygulama simgelerinin gerçek yerleri, hem yoluyla hem kimliğiyle. Erişilebilirlik izni ister. Ana iş parçacığında çağrılmaz: takılan bir Dock maskotu durdurmasın.
    private static func dockOku() -> [String: CGFloat]? {
        guard let d = NSRunningApplication.runningApplications(withBundleIdentifier: "com.apple.dock").first else { return nil }
        let k = AXUIElementCreateApplication(d.processIdentifier), bas = ProcessInfo.processInfo.systemUptime
        func al(_ e: AXUIElement, _ l: [String]) -> [AnyObject]? {
            guard ProcessInfo.processInfo.systemUptime - bas < 0.4 else { return nil }
            AXUIElementSetMessagingTimeout(e, 0.15)
            var c: CFArray?; return AXUIElementCopyMultipleAttributeValues(e, l as CFArray, [], &c) == .success ? c as? [AnyObject] : nil
        }
        var yerler: [String: CGFloat] = [:]
        for l in al(k, [kAXChildrenAttribute])?.first as? [AXUIElement] ?? [] { for o in al(l, [kAXChildrenAttribute])?.first as? [AXUIElement] ?? [] {
            // okunurken kapanan bir simge öbürlerini bozmaz; küçültülmüş pencereler uygulama sayılmaz
            guard let v = al(o, [kAXSubroleAttribute, kAXURLAttribute, kAXPositionAttribute, kAXSizeAttribute]), v.count == 4, v[0] as? String == "AXApplicationDockItem", let y = v[1] as? URL,
                  CFGetTypeID(v[2]) == AXValueGetTypeID(), CFGetTypeID(v[3]) == AXValueGetTypeID() else { continue }
            var n = CGPoint.zero, s = CGSize.zero
            guard AXValueGetValue(v[2] as! AXValue, .cgPoint, &n), AXValueGetValue(v[3] as! AXValue, .cgSize, &s), s.width > 4 else { continue }
            // Safari gibi uygulamalar Dock'ta başka yolla görünür, onları kimliği buldurur
            let kimlik = (CFBundleCopyInfoDictionaryInDirectory(y as CFURL) as? [String: Any])?["CFBundleIdentifier"] as? String
            for a in [y.path, kimlik].compactMap({ $0 }) where yerler[a] == nil { yerler[a] = n.x + s.width / 2 }
        } }
        return yerler.isEmpty ? nil : yerler
    }
    /// Simgelerin yeri şu an için biliniyor mu? Eskidiyse arkada okutur, karar bir sonraki bakışa kalır.
    private func dockHazir() -> Bool {
        let e = ekran, s = ProcessInfo.processInfo.systemUptime
        guard dockAltta(e), AXIsProcessTrusted() else { dockYerleri = (-1, .zero, nil); return true }
        if dockYerleri.ekran == e.visibleFrame, s - dockYerleri.an < 1 { return true }
        // okuma takılırsa (kopmuş bir ağ diski gibi) maskot onu beklemez, izinsiz hâldeki gibi davranır
        if let b = dockOkunuyor { if s - b > 1.5 { dockYerleri = (-1, .zero, nil); return true } }
        else {
            dockOkunuyor = s; let f = e.visibleFrame
            dockKuyrugu.async { [weak self] in
                let l = Self.dockOku()
                DispatchQueue.main.async { guard let self else { return }; self.dockOkunuyor = nil; self.dockYerleri = (ProcessInfo.processInfo.systemUptime, f, l) }
            }
        }
        return false
    }
    /// Uygulamanın Dock'ta durduğu yer; bilinmiyorsa boş döner, uydurulmaz
    private func dockYeri(_ a: NSRunningApplication) -> CGFloat? {
        let e = ekran
        guard dockAltta(e) else { return nil }
        if let l = dockYerleri.l, dockYerleri.ekran == e.visibleFrame { return (a.bundleURL.flatMap { l[$0.path] } ?? a.bundleIdentifier.flatMap { l[$0] }).flatMap { $0 > e.frame.minX && $0 < e.frame.maxX ? $0 : nil } }
        // İzin yokken yalnız Dock'a sabitlenenlerin yeri kesindir. Sabit olmayanların sırasını macOS dosyasına geç yazar.
        let d = dockSirasi()
        guard let k = a.bundleIdentifier, let i = d.sira.prefix(d.sabit).firstIndex(of: k) else { return nil }
        return Self.dockOrtasi(i, d.sira.count, d.ayrac, dockKutusu(e))
    }
    // Dock'un kendi resminden ölçüldü, simge aralığı 1 sayılır: uçta 0,14, ayraçta 0,454 boşluk. Dock'un boyu simge aralığından 19 fazladır.
    static let UC: CGFloat = 0.14, AYRAC: CGFloat = 0.454, PAY: CGFloat = 19
    private static func bosluk(_ ayrac: Int) -> CGFloat { 2 * UC + AYRAC * CGFloat(ayrac) }
    /// Simgeler Dock'un enini tam doldurur
    static func dockOrtasi(_ i: Int, _ adet: Int, _ ayrac: [Int], _ d: (sol: CGFloat, en: CGFloat, boy: CGFloat)) -> CGFloat {
        let bos = bosluk(ayrac.count)
        // küçültülmüş pencereler de sağda yer tutar; sayıları Dock'un boyundan anlaşılır, bilinenden az olamaz
        let n = max(CGFloat(max(1, adet)), (d.en / max(12, d.boy - PAY) - bos).rounded()), t = d.en / (n + bos)
        return d.sol + t * (UC + AYRAC * CGFloat(ayrac.filter { $0 <= i }.count) + CGFloat(i) + 0.5)
    }
    private func dockOlcusu() -> String { "\(ekran.visibleFrame) \(NSWorkspace.shared.runningApplications.filter { $0.activationPolicy == .regular }.count)" }
    private func yerlestir() {
        dockHali = dockOlcusu()
        // Dock yandaysa onun bittiği yer ekranın ucu sayılır
        let e = ekran, f = NSRect(x: e.visibleFrame.minX, y: e.frame.minY, width: e.visibleFrame.width, height: e.frame.height)
        var x = f.maxX - CGFloat(ayar.konum), taban = f.minY + max(9, 6 * u)
        let uc = dockUcu(e)
        if ayar.konum < 0 {
            // Dock ile ekranın ucu arasındaki boş yerin ortası
            let genis = f.maxX - uc
            x = genis > 118 * u ? uc + genis / 2 + 20 * u : f.maxX - 56 * u
        }
        x = min(max(x, f.minX + 100 * u), f.maxX - 26 * u)
        let ustunde = x - 72 * u < uc && x > f.midX - (uc - f.midX) - 20 * u
        if ustunde { taban = max(taban, e.visibleFrame.minY - 1) }
        let eskiEv = ev
        ev = CGPoint(x: x.rounded(), y: taban)
        // simge evinin solunda çıkar
        motor.sagYer = Float((f.maxX - ev.x) / u)
        // Dock'un üstündeyse onun sol ucuna, altta Dock yoksa ekranın ucuna kadar gezer; yanında duruyorsa gezmez
        let sol = !dockAltta(e) ? f.minX : ustunde ? max(f.minX, 2 * f.midX - uc) : ev.x
        motor.solYer = Float((ev.x - sol) / u)
        // pencere altta boydan boyadır, çizilen katman yalnız gittiği yer kadar
        let yeni = NSRect(x: f.minX, y: f.minY, width: f.width, height: (Self.BOY * u).rounded() + taban - f.minY)
        // ekran gerçekten değiştiyse yarım kalan yol eski yerlere göredir, evine döner
        if motor.oynayan != nil, pencere.frame.width != yeni.width || pencere.frame.minX != yeni.minX || abs(eskiEv.x - ev.x) > 4 || abs(eskiEv.y - ev.y) > 4 { motor.eve() }
        if pencere.frame != yeni { kartKapat(); pencere.setFrame(yeni, display: false) }
        sahne.metal.contentsScale = e.backingScaleFactor
        if deneme != nil { print("yer", pencere.frame, "ev", ev, "dock ucu", uc, "gorunen", e.visibleFrame) }
        if tutus == nil { cizilen = "" }
        simgele()
    }
    /// Bu gösteride boyanacak yer, pencerenin içinde
    private func katman() -> CGRect {
        let (a, b) = motor.oynayan == nil ? (0, 0) : motor.uzanti, x = ev.x - pencere.frame.minX
        let sol = max(0, (x + (CGFloat(a) - Self.SOL) * u).rounded(.down)), sag = min(pencere.frame.width, (x + (CGFloat(b) + Self.EN - Self.SOL) * u).rounded(.up))
        return CGRect(x: sol, y: 0, width: max(1, sag - sol), height: pencere.frame.height)
    }
    private func degisti() {
        motor.oyuncu = ayar.oyuncu
        // gizliyken değiştirilirse görünür olunca yüklenir
        if ayar.gorunur, dosya.kod != ayar.maskot {
            guard let d = Dosya(ayar.maskot) else { ayar.maskot = dosya.kod; return }
            // yenisi yerden fırlayıp gelir, eskisinin kareleri bellekten gider
            dosya.uyandir(false); dosya = d; motor = Motor(d); motor.oyuncu = ayar.oyuncu; sahnedeki = nil; simgeAnahtari = ""; oynanan = [:]; (ondeBas, gosteri, kucuk) = (0, 60, 25)
            pencere.setAccessibilityLabel(MASKOTLAR.first { $0.kod == d.kod }?.ad); sadelik(); if !motor.sade { motor.gel() }
        }
        if portreRenk != ayar.renk {
            // arkada boyanır, ekrandaki hareket beklemez
            let kod = ayar.renk, renk = ayar.renkler; portreRenk = kod
            portreSira.async { [weak self] in
                guard let k = Dosya("kartlar", sart: []), let b = Boyaci() else { return }
                let l = Dictionary(uniqueKeysWithValues: OLANLAR.compactMap { m in b.portre(k, m.kod, renk: renk, nokta: PORTRE).map { (m.kod, $0) } })
                DispatchQueue.main.async { if self?.ayar.renk == kod { self?.ayar.portreler = l } }
            }
        }
        haberKur()
        if sonBoy != ayar.boy { if sonBoy != 0 { motor.eve() }; sonBoy = ayar.boy }
        yerlestir()
        if menuLimit != (ayar.claude, ayar.codex, ayar.claudeAcik, ayar.codexAcik) { menuLimit = (ayar.claude, ayar.codex, ayar.claudeAcik, ayar.codexAcik); menuCiz() }
        if ayar.gorunur, bag == nil {
            dosya.uyandir(true); pencere.orderFrontRegardless(); son = 0
            if #available(macOS 14, *) {
                let b = sahne.displayLink(target: self, selector: #selector(kare(_:)))
                b.add(to: .main, forMode: .common); bag = b
            } else { saat(60) }
            fareIzle(true)
        } else if !ayar.gorunur, let b = bag {
            if #available(macOS 14, *), let link = b as? CADisplayLink { link.invalidate() }
            (b as? Timer)?.invalidate()
            bag = nil; fareIzle(false); pencere.orderOut(nil); motor.eve(); dosya.uyandir(false)
        }
    }

    // ---------- her kare ----------
    private func saat(_ f: Float) {
        (bag as? Timer)?.invalidate()
        let b = Timer(timeInterval: 1 / Double(f), target: self, selector: #selector(kare(_:)), userInfo: nil, repeats: true)
        RunLoop.main.add(b, forMode: .common); bag = b
    }
    @objc private func kare(_ b: NSObject) {
        let s: Double
        if #available(macOS 14, *), let link = b as? CADisplayLink { s = link.timestamp }
        else { s = CACurrentMediaTime() }
        let dt = son == 0 ? 0 : min(0.1, s - son)
        son = s
        guard pencere.occlusionState.contains(.visible) || cizilen.isEmpty else { return hiz(b, 4) }
        motor.adim(motor.sade ? 0 : Float(dt))
        fareyeBak()
        if s - bakis > 0.1 { bakis = s; kararVer() }
        if s - dockBakis > 2, motor.bosta, tutus == nil { dockBakis = s; if dockOlcusu() != dockHali { yerlestir() } }
        if s - topla > 2 { topla = s; dosya.topla(motor.oynayan == nil ? 12 : 5) }
        let k = dosya.klipler[motor.klip]!, i = min(Int(motor.kare), k.n - 1), olcek = Float(sahne.metal.contentsScale), bu = Float(u) * olcek
        let yer = katman(), anahtar = "\(k.ad)/\(i)/\(motor.x)/\(motor.cikis)/\(ev.x - pencere.frame.minX - yer.minX)/\(ev.y)"
        let boyut = CGSize(width: yer.width * CGFloat(olcek), height: yer.height * CGFloat(olcek))
        if anahtar == cizilen, yer != adimYeri, boyut == sahne.metal.drawableSize {
            // sürüklenirken resim aynıdır, yalnız katman taşınır
            CATransaction.begin(); CATransaction.setDisableActions(true); adimYeri = yer; sahne.metal.frame = yer; CATransaction.commit()
        } else if anahtar != cizilen || yer != adimYeri || boyut != sahne.metal.drawableSize, dosya.var_mi(k, i / dosya.parca) { ciz(k, i, yer, boyut, anahtar, s, olcek, bu) }
        hiz(b, motor.canli || tutus != nil ? 60 : ProcessInfo.processInfo.isLowPowerModeEnabled || motor.uyuyor ? 12 : 20)
    }
    private func ciz(_ k: Klip, _ i: Int, _ yer: CGRect, _ boyut: CGSize, _ anahtar: String, _ s: Double, _ olcek: Float, _ bu: Float) {
        // katmanın yeri ile içindeki resim aynı anda değişmezse maskot bir kare zıplar
        let m = sahne.metal, kaydi = yer != adimYeri || boyut != m.drawableSize
        CATransaction.begin(); CATransaction.setDisableActions(true); defer { CATransaction.commit() }
        if m.presentsWithTransaction != kaydi { m.presentsWithTransaction = kaydi }
        if kaydi { adimYeri = yer; m.frame = yer; m.drawableSize = boyut }
        guard let c = m.nextDrawable() else { return }
        let tabanY = Float(c.texture.height) - Float(ev.y - pencere.frame.minY) * olcek, ox = Float(ev.x - pencere.frame.minX - yer.minX) * olcek
        var ayak = SIMD2<Float>(ox + motor.x * bu, tabanY - motor.sahne.y * bu)
        if !motor.canli { ayak = ayak.rounded(.toNearestOrAwayFromZero) }
        let q = Kare(klip: k, f: i, ayak: ayak, u: bu, sahne: motor.sahne, simge: [ox + motor.simgeYeri * bu, tabanY - Boyaci.simgeAlt * bu], simgeBoyu: motor.cikis)
        if boyaci.ciz(dosya, q, renk: ayar.renkler, hedef: c.texture, sun: c, esit: kaydi) { cizilen = anahtar; deneme?.kare(s, motor, dosya, boyaci, q, ayar.renkler, c.texture, kart.map { let f = $0.katman.frame; return ($0.katman.contents as! CGImage, CGRect(x: (f.minX - yer.minX) * CGFloat(olcek), y: f.minY * CGFloat(olcek), width: f.width * CGFloat(olcek), height: f.height * CGFloat(olcek))) }) }
    }
    private func hiz(_ b: NSObject, _ f: Float) {
        if #available(macOS 14, *), let link = b as? CADisplayLink {
            if link.preferredFrameRateRange.preferred != f { link.preferredFrameRateRange = CAFrameRateRange(minimum: min(f, 10), maximum: f, preferred: f) }
        } else if let t = b as? Timer, abs(t.timeInterval - 1 / Double(f)) > 0.00001 { saat(f) }
    }

    // ---------- ne yapacağı ----------
    private func onde(_ a: NSRunningApplication?) {
        guard let a, a.bundleIdentifier != Bundle.main.bundleIdentifier else { return }
        (ondeki, cesit, ondeBas, tepki) = (a, tani(a), motor.zaman, false)
        // Claude'a ya da ChatGPT'ye geçen onun haberini görmüştür
        if deneme?.haber == nil { for k in Kim.allCases where k.paketler.contains(a.bundleIdentifier ?? "") { haberOkundu(k) } }
    }
    /// Simge tam o noktada çıksın diye maskotun gideceği yer; ekranın ucuna sığmıyorsa boş döner
    private func varis(_ x: CGFloat) -> Float? {
        let b = Float((x - ev.x) / u) - Motor.SIMGE, k = min(max(b, 72 - Float((ev.x - pencere.frame.minX) / u)), max(0, motor.sagYer - 22))
        return abs(CGFloat(b - k) * u) < 6 ? k : nil
    }
    /// Maskot Dock'un üstünde geziyorsa simge ancak gerçek yeri bilinirse çıkar
    private var yerGerek: Bool { motor.solYer > 0 && dockAltta(ekran) }
    /// `a`: hangi uygulamanın simgesiyle. Dock'un üstündeyken simge hep o uygulamanın kendi yerinde çıkar.
    private func oyna(_ g: Gosteri, _ a: NSRunningApplication? = nil) {
        var b: Float = 0
        if !g.simgesiz, let a {
            if yerGerek {
                // Dock'ta olmayan uygulamanın simgesi başkasının üstünde çıkmasın
                guard let v = dockYeri(a).flatMap(varis) else { if let k = motor.sec(Gosteri.kucukler) { motor.basla(k) }; return }
                b = v
            } else if motor.solYer > 0 {
                b = min(max(-Float.random(in: 0...1) * motor.solYer - Motor.SIMGE, 72 - Float((ev.x - pencere.frame.minX) / u)), max(0, motor.sagYer - 22))
            }
            sahnedeki = a.icon; simgeAnahtari = ""; simgele()
        }
        if let deneme, deneme.canli { print("oyna", g, a?.bundleIdentifier ?? "-", "simge", Int(ev.x + CGFloat(b + Motor.SIMGE) * u), "dock", a.flatMap(dockYeri).map { Int($0) } ?? -1) }
        motor.basla(g, b)
        if !g.simgesiz, !g.haberci, let k = a?.bundleIdentifier, motor.oynayan == g { oynanan[k] = motor.zaman }
    }
    /// Açık uygulamalar; en uzun süredir oynamadığı en başta
    private func aciklar() -> [NSRunningApplication] {
        let gerek = yerGerek
        return NSWorkspace.shared.runningApplications.filter { $0.activationPolicy == .regular && !$0.isTerminated && $0.bundleIdentifier != nil && $0.bundleIdentifier != Bundle.main.bundleIdentifier && $0.icon != nil && (!gerek || dockYeri($0).flatMap(varis) != nil) }
            .shuffled().sorted { oynanan[$0.bundleIdentifier!] ?? -1 < oynanan[$1.bundleIdentifier!] ?? -1 }
    }
    /// Sırası gelen uygulama ve ona yakışan hareket: kendi hareketi yeni oynandıysa genel bir şaka
    private func sirali(tik: Bool = false) -> (Gosteri, NSRunningApplication)? {
        let l = aciklar(), yeni = motor.sonlar.filter { !$0.0.kucuk }.suffix(3).map(\.0)
        for a in l.prefix(3) { if let g = Gosteri.uygulama(tani(a)), !yeni.contains(g), tik || motor.dinlendi(g) { return (g, a) } }
        guard let a = l.first, let g = motor.sec(Gosteri.buyukler.filter { !$0.simgesiz }) else { return nil }
        return (g, a)
    }
    /// Simgeyi yalnız kendisi ya da boyu değişince yeniden hazırlar
    private func simgele() {
        let k = Float(u * sahne.metal.contentsScale), a = "\(k)"
        if a != simgeAnahtari { simgeAnahtari = a; boyaci.simgeVer(sahnedeki, u: k) }
    }
    private func kararVer() {
        let bos = CGEventSource.secondsSinceLastEventType(.combinedSessionState, eventType: CGEventType(rawValue: ~0)!)
        if haberBak(bos) { return }
        if motor.uyuyor { if bos < 2 || deneme?.bekleyen == true { motor.uyan() }; return }
        guard motor.bosta, tutus == nil, !acilir.isShown else { return }
        if tikBekler || deneme != nil { guard dockHazir() else { return } }
        if tikBekler { tikBekler = false; return tikOyna() }
        if let g = deneme?.siradaki(motor) { if g.simgesiz { return oyna(g) }; let a = deneme!.canli ? sirali()?.1 : ondeki; return oyna(g, a) }
        if bos > 300, deneme == nil { return motor.uyu() }
        let t = motor.zaman, og = Gosteri.uygulama(cesit)
        // uygulamaya yeni geçildi ve ona özel hareketi çoktandır yapmadı
        if !tepki, t - ondeBas > 4 {
            let olur = og.map { motor.hicOlmadi($0) || motor.dinlendi($0) } ?? false && motor.sonGosteriden > (ayar.oyuncu ? 25 : 90)
            if olur, !dockHazir() { return }
            tepki = true
            if olur, let og { return oyna(og, ondeki) }
        }
        if t > gosteri {
            guard dockHazir() else { return }
            gosteri = t + .random(in: ayar.oyuncu ? 75...150 : 300...540)
            let z = Double.random(in: 0..<1)
            if z < 0.35, motor.solYer > 260, motor.dinlendi(.tur) { return oyna(.tur) }
            if z > 0.9, let g = motor.sec([.yanma, .koz]), motor.dinlendi(g) { return oyna(g) }
            if let (g, a) = sirali() { return oyna(g, a) }
        }
        if t > kucuk { kucuk = t + .random(in: ayar.oyuncu ? 20...45 : 45...100); if let g = motor.sec(Gosteri.kucukler) { oyna(g) } }
    }
    private func tikla() {
        if motor.uyuyor { return motor.uyan() }
        guard motor.bosta else { return }
        if dockHazir() { tikOyna() } else { tikBekler = true }
    }
    private func tikOyna() {
        // her tıkta sıradaki uygulama
        if let (g, a) = sirali(tik: true) { oyna(g, a) } else if let g = motor.sec(Gosteri.buyukler) { oyna(g, ondeki) }
    }

    // ---------- Claude'un ve ChatGPT'nin haberi ----------
    private func haberKur() {
        for k in Kim.allCases {
            let ac = (k == .claude ? ayar.haber : ayar.haberGpt) && ayar.gorunur
            guard ac != (izleyiciler[k] != nil) else { continue }
            izleyiciler.removeValue(forKey: k)?.dur()
            guard ac else { haberOkundu(k); continue }
            let ver: ([Olan]) -> Void = { [weak self] l in guard let self, self.izleyiciler[k] != nil else { return }; l.forEach(self.olan) }
            // denemede ikisi de aynı sahte klasöre bakar
            izleyiciler[k] = k == .claude ? Izleyici(deneme?.haber ?? NSHomeDirectory() + "/.claude/sessions", ver) : CodexIzleyici(deneme?.haber ?? NSHomeDirectory() + "/.codex", ver)
        }
    }
    private func olan(_ o: Olan) {
        let no: Int32 = switch o { case .haber(let h): h.no; case .gecti(let n): n }
        okunmamis.removeAll { $0.no == no }; haberSirasi.removeAll { $0 == no }; donunce.removeAll { $0 == no }
        if kart?.no == no { kartKapat() }
        if case .haber(let h) = o, deneme?.haber != nil || !onunde(Kim(no)) { okunmamis.append(h); haberSirasi.append(no) }
        if deneme?.haber != nil { switch o { case .haber(let h): print("haber", Kim(no), h.ne); case .gecti: print("haber eskidi", Kim(no)) } }
    }
    private func onunde(_ k: Kim) -> Bool { k.paketler.contains(NSWorkspace.shared.frontmostApplication?.bundleIdentifier ?? "") }
    /// Uygulama açıldı: onun söyleyeceği bir şey kalmadı, öbürününki durur
    private func haberOkundu(_ k: Kim) {
        okunmamis.removeAll { Kim($0.no) == k }; haberSirasi.removeAll { Kim($0) == k }; donunce.removeAll { Kim($0) == k }
        if let n = kart?.no, Kim(n) == k { kartKapat() }
    }
    /// Sıradaki haberi söyler, süresi dolan balonu kapatır. Dönen: haberle uğraşıyor, başka işe başlamasın.
    private func haberBak(_ bos: Double) -> Bool {
        guard !okunmamis.isEmpty || kart != nil else { return false }
        if deneme?.haber == nil { for k in Kim.allCases where onunde(k) { haberOkundu(k) }; if okunmamis.isEmpty, kart == nil { return false } }
        let s = ProcessInfo.processInfo.systemUptime
        if var k = kart {
            // indiyse balon da çok kalmaz
            if k.yanda, !motor.konusuyor { k.bitis = min(k.bitis, max(k.acildi + 4.5, s + 0.25)); kart = k }
            if s > k.bitis || acilir.isShown { kartKapat() }
            return true
        }
        // başında kimse yokken söylenenler, dönünce bir kez daha söylenir
        if bos < 2, !donunce.isEmpty { haberSirasi += donunce.filter { !haberSirasi.contains($0) }; donunce = [] }
        guard let no = haberSirasi.first, tutus == nil, !acilir.isShown else { return false }
        guard let h = okunmamis.first(where: { $0.no == no }), let c = Kim(no).paketler.lazy.compactMap({ NSRunningApplication.runningApplications(withBundleIdentifier: $0).first }).first else { haberSirasi.removeFirst(); siraBas = nil; return false }
        if siraBas?.no != no { siraBas = (no, s) }
        guard dockHazir() else { return true }
        // simgenin yeri bilinmiyorsa haberi olduğu yerde verir
        if motor.bosta, yerGerek, dockYeri(c).flatMap(varis) == nil { if !motor.sade { motor.basla(.selam) }; kartAc(h, c); haberSirasi.removeFirst(); siraBas = nil; if bos >= 60 { donunce.append(no) }; return true }
        // başka bir oyunun ortasındaysa beş saniyeden çok bekletmez, balon simgenin üstünde onsuz açılır; yeri bilinmiyorsa eve dönmesi beklenir
        let gecikti = dockYeri(c) != nil && s - siraBas!.an > 5 && !motor.bosta && motor.oynayan?.haberci != true
        if motor.konusuyor || motor.sade || gecikti { kartAc(h, c); haberSirasi.removeFirst(); siraBas = nil; if bos >= 60 { donunce.append(no) }; return true }
        if motor.uyuyor { motor.uyan(); return true }
        if motor.bosta { oyna(h.ne == .bitti ? .mujde : .cagir, c) } else { motor.toparla() }
        return true
    }
    private func kartAc(_ h: Haber, _ c: NSRunningApplication) {
        kartKapat()
        let r = BalonResmi(h, koyu: NSApp.effectiveAppearance.bestMatch(from: [.aqua, .darkAqua]) == .darkAqua), f = pencere.frame, yanda = motor.konusuyor
        // hareketsizken balon simgenin üstünde açılır
        let orta = yanda ? ev.x + CGFloat(motor.simgeYeri) * u : dockYeri(c) ?? ev.x, ara = 27 * u + 9
        let kuyruk: Kuyruk = !yanda ? .alt : orta + ara + r.ic.width + 8 > f.maxX ? .sag : .sol
        var x = kuyruk == .alt ? orta - r.ic.width / 2 : kuyruk == .sag ? orta - ara - r.ic.width : orta + ara
        x = min(max(x, f.minX + 6), f.maxX - r.ic.width - 6).rounded() - f.minX
        // orada başka bir oyun oynuyorsa balon onun üstünden açılır
        let yer = (motor.oynayan == nil ? [motor.x] : [motor.x, motor.simgeYeri]).map { ev.x + CGFloat($0) * u }, dolu = !yanda && yer.contains { abs($0 - orta) < r.ic.width / 2 + 30 * u }
        let y = min(ev.y - f.minY + (yanda ? CGFloat(Motor.TEPE) * u + 4 : dolu ? (motor.oynayan?.simgesiz ?? true ? 46 : 88) * u : 11), f.height - r.ic.height - 8).rounded()
        let olcek = sahne.metal.contentsScale, b = CALayer(), uc = r.uc(kuyruk)
        guard let resim = r.ciz(kuyruk, olcek) else { return }
        CATransaction.begin(); CATransaction.setDisableActions(true)
        b.contents = resim; b.contentsScale = olcek; b.anchorPoint = uc
        b.bounds = CGRect(origin: .zero, size: r.boyut)
        b.position = CGPoint(x: x - BalonResmi.pay + uc.x * r.boyut.width, y: y - BalonResmi.pay + uc.y * r.boyut.height)
        sahne.layer!.addSublayer(b); CATransaction.commit()
        // kuyruğunun ucundan büyüyerek açılır
        if !motor.sade { let a = CASpringAnimation(keyPath: "transform.scale"); (a.fromValue, a.toValue, a.damping, a.stiffness, a.mass) = (0.6, 1, 21, 420, 1); a.duration = a.settlingDuration; b.add(a, forKey: "ac") }
        let g = CABasicAnimation(keyPath: "opacity"); (g.fromValue, g.toValue, g.duration) = (0, 1, 0.14); b.add(g, forKey: "gor")
        let s = ProcessInfo.processInfo.systemUptime
        kart = (h.no, b, CGRect(x: x, y: y, width: r.ic.width, height: r.ic.height), yanda, s, s + 6.2)
        NSAccessibility.post(element: pencere!, notification: .announcementRequested, userInfo: [.announcement: sozu(h), .priority: NSAccessibilityPriorityLevel.medium.rawValue])
        if deneme?.haber != nil { deneme!.balonTik(pencere, kart!.yer) }
        if deneme?.haber != nil { print("balon", dolu ? "yuksek" : "", kart!.yer.offsetBy(dx: f.minX, dy: f.minY), kuyruk, "simge", Int(orta)) }
    }
    private func kartKapat() {
        guard let b = kart?.katman else { return }
        kart = nil
        CATransaction.begin(); CATransaction.setCompletionBlock { b.removeFromSuperlayer() }
        CATransaction.setAnimationDuration(0.15); b.opacity = 0; CATransaction.commit()
    }
    /// Balona tıklanınca haberi veren öne gelir; açık olan, olmayandan önce
    private func kartTik() {
        guard let n = kart?.no else { return }
        let l = Kim(n).paketler
        haberOkundu(Kim(n))
        guard let y = l.lazy.compactMap({ NSRunningApplication.runningApplications(withBundleIdentifier: $0).first?.bundleURL }).first ?? l.lazy.compactMap({ NSWorkspace.shared.urlForApplication(withBundleIdentifier: $0) }).first else { return }
        let a = NSWorkspace.OpenConfiguration(); a.activates = true
        if deneme != nil { print("balona tiklandi") }
        NSWorkspace.shared.openApplication(at: y, configuration: a)
    }
    private func balonda(_ f: CGPoint) -> Bool { kart.map { $0.yer.offsetBy(dx: pencere.frame.minX, dy: pencere.frame.minY).insetBy(dx: -4, dy: -4).contains(f) } ?? false }

    // ---------- fare ----------
    private func fareIzle(_ ac: Bool) {
        fareIzi.forEach(NSEvent.removeMonitor); fareIzi = []
        if ac { fareIzi = [NSEvent.addGlobalMonitorForEvents(matching: .mouseMoved) { [unowned self] _ in fareyeBak() }, NSEvent.addLocalMonitorForEvents(matching: .mouseMoved) { [unowned self] e in fareyeBak(); return e }].compactMap { $0 } }
    }
    private func fareyeBak() {
        guard tutus == nil, bag != nil else { return }
        let f = NSEvent.mouseLocation, x = ev.x + CGFloat(motor.x) * u, y = ev.y + CGFloat(motor.sahne.y) * u
        let balonda = balonda(f)
        // üstündeyken kapanmaz
        if balonda { kart!.bitis = max(kart!.bitis, ProcessInfo.processInfo.systemUptime + 1.8) }
        let ustunde = balonda || abs(f.x - x) < CGFloat(MASKOTLAR.first { $0.kod == dosya.kod }!.en) * 0.42 * u && f.y > y - 1 && f.y < y + 34 * u
        if pencere.ignoresMouseEvents == ustunde { pencere.ignoresMouseEvents = !ustunde }
    }
    private func surukle() {
        guard var t = tutus else { return }
        let f = NSEvent.mouseLocation.x
        if !t.oynadi && abs(f - t.x) < 4 { return }
        if !t.oynadi { t.oynadi = true; tutus = t; motor.eve() }
        ayar.konum = Double(max(0, ekran.visibleFrame.maxX - (t.konum + f - t.x)))
    }

    // ---------- menü çubuğu ----------
    private func menuKur() {
        menu = NSStatusBar.system.statusItem(withLength: NSStatusItem.variableLength)
        menu.button?.target = self; menu.button?.action = #selector(menuye); menu.button?.sendAction(on: [.leftMouseDown, .rightMouseDown])
        let k = NSHostingController(rootView: Panel()); k.sizingOptions = .preferredContentSize
        acilir.contentViewController = k; acilir.behavior = .transient; acilir.animates = true; acilir.delegate = self
        menuCiz()
    }
    /// Açıkken düğmeye basınca panel kendiliğinden kapanır, aynı basış onu geri açmasın
    @objc private func menuye() { if acilir.isShown { acilir.performClose(nil) } else if ProcessInfo.processInfo.systemUptime - kapandi > 0.25 { panelAc() } }
    private func panelAc() {
        guard let b = menu.button, !acilir.isShown else { return }
        ayar.yenile(60); ayar.izneBak()
        paneldenOnce = NSWorkspace.shared.frontmostApplication
        acilir.show(relativeTo: b.bounds, of: b, preferredEdge: .minY)
        guard acilir.isShown else { return }
        NSApp.activate(ignoringOtherApps: true)
        acilir.contentViewController?.view.window?.makeKey()
    }
    /// Panel kapanınca klavye, panelden önceki uygulamaya döner
    func popoverDidClose(_ n: Notification) {
        kapandi = ProcessInfo.processInfo.systemUptime
        guard NSApp.isActive else { return }
        if let o = paneldenOnce, !o.isTerminated, o.processIdentifier != ProcessInfo.processInfo.processIdentifier {
            if #available(macOS 14, *) { NSApp.yieldActivation(to: o); o.activate() }
            else { o.activate(options: [.activateIgnoringOtherApps]) }
        } else { NSApp.hide(nil) }
    }
    /// Açık olan her limite bir halka; ikisi de kapalıysa Fitil'in alevi
    static func menuResmi(_ l: [Int?]) -> NSImage {
        let r = NSImage(size: NSSize(width: l.isEmpty ? 16 : 19 * l.count - 3, height: 16), flipped: false) { _ in
            if l.isEmpty {
                // ucu yana kıvrık, içi açık
                let a = NSBezierPath(), p = { (x: CGFloat, y: CGFloat) in NSPoint(x: x, y: y) }; a.windingRule = .evenOdd; a.move(to: p(9.9, 15.6))
                a.curve(to: p(13, 5.7), controlPoint1: p(9.5, 12.4), controlPoint2: p(13, 9.8)); a.curve(to: p(8, 0.8), controlPoint1: p(13, 2.8), controlPoint2: p(10.8, 0.8))
                a.curve(to: p(3, 5.7), controlPoint1: p(5.2, 0.8), controlPoint2: p(3, 2.8)); a.curve(to: p(5.1, 9.4), controlPoint1: p(3, 7.3), controlPoint2: p(4, 8.6))
                a.curve(to: p(9.9, 15.6), controlPoint1: p(7, 10.8), controlPoint2: p(7.4, 13.6)); a.close(); a.move(to: p(8.5, 7.9))
                a.curve(to: p(10.5, 4.4), controlPoint1: p(8.6, 6.7), controlPoint2: p(10.5, 6)); a.curve(to: p(8.1, 2.3), controlPoint1: p(10.5, 3.1), controlPoint2: p(9.4, 2.3))
                a.curve(to: p(5.8, 4.5), controlPoint1: p(6.8, 2.3), controlPoint2: p(5.8, 3.2)); a.curve(to: p(8.5, 7.9), controlPoint1: p(5.8, 6), controlPoint2: p(7.8, 6.5))
                a.close(); NSColor.black.setFill(); a.fill()
            }
            for (i, k) in l.enumerated() {
                let o = NSPoint(x: 8 + 19 * CGFloat(i), y: 8), y = NSBezierPath(); y.appendArc(withCenter: o, radius: 6, startAngle: 0, endAngle: 360); y.lineWidth = 2.4
                NSColor.black.withAlphaComponent(0.28).setStroke(); y.stroke()
                guard let k, k > 0 else { continue }
                let d = NSBezierPath(); d.appendArc(withCenter: o, radius: 6, startAngle: 90, endAngle: 90 - 360 * CGFloat(k) / 100, clockwise: true); d.lineWidth = 2.4; d.lineCapStyle = .round
                NSColor.black.setStroke(); d.stroke()
            }
            return true
        }
        r.isTemplate = true
        return r
    }
    private func menuCiz() {
        let l = [("Claude", ayar.claudeAcik, ayar.claude), ("Codex", ayar.codexAcik, ayar.codex)].filter(\.1).map { ($0.0, $0.2?.pencereler.map(\.kalan).min()) }
        menu.button?.image = Self.menuResmi(l.map(\.1))
        let y = l.map { "\($0.0) \($0.1.map(yuzde) ?? "–")" }
        menu.button?.toolTip = y.isEmpty ? "Fitil" : y.joined(separator: "   ")
        menu.button?.setAccessibilityLabel((["Fitil"] + y).joined(separator: ", "))
    }
}
