// Fitil'in konuşma balonu: ne olduğu, altında oturumun adı.
import AppKit
import QuartzCore

enum Kuyruk { case sol, sag, alt }
func sozu(_ h: Haber) -> String {
    switch (Kim(h.no), h.ne) {
    case (.claude, .bitti): dil("Claude bitirdi")
    case (.claude, .cevap): dil("Claude cevap bekliyor")
    case (.claude, .izin): dil("Claude izin bekliyor")
    case (.claude, .cagiriyor): dil("Claude seni çağırıyor")
    case (.codex, .bitti): dil("ChatGPT bitirdi")
    // Codex izin istediğini yazmaz
    case (.codex, .cevap), (.codex, .izin): dil("ChatGPT cevap bekliyor")
    case (.codex, .cagiriyor): dil("ChatGPT seni çağırıyor")
    }
}

/// Balonun çizilmiş hali. `ic`: gölgesi ve kuyruğu dışında kalan gövdesi
struct BalonResmi {
    static let pay: CGFloat = 18, uc: CGFloat = 7, yuvar: CGFloat = 13
    let h: Haber, koyu: Bool, ic: CGSize
    private let ust: NSAttributedString, alt: NSAttributedString?
    init(_ h: Haber, koyu: Bool) {
        (self.h, self.koyu) = (h, koyu)
        let p = NSMutableParagraphStyle(); p.lineBreakMode = .byTruncatingTail
        let r = koyu ? NSColor.white : .black
        ust = NSAttributedString(string: sozu(h), attributes: [.font: NSFont.systemFont(ofSize: 13, weight: .semibold), .foregroundColor: r.withAlphaComponent(koyu ? 0.96 : 0.88), .paragraphStyle: p])
        alt = h.ad.isEmpty ? nil : NSAttributedString(string: h.ad, attributes: [.font: NSFont.systemFont(ofSize: 11.5), .foregroundColor: r.withAlphaComponent(koyu ? 0.62 : 0.58), .paragraphStyle: p])
        let en = max(ust.size().width, min(alt?.size().width ?? 0, 230)).rounded(.up) + 1
        ic = CGSize(width: en + 26, height: alt == nil ? 30 : 45)
    }
    var boyut: CGSize { CGSize(width: ic.width + 2 * Self.pay, height: ic.height + 2 * Self.pay) }
    /// Kuyruğun ucu, resmin içinde birim olarak
    func uc(_ k: Kuyruk) -> CGPoint {
        let b = boyut
        switch k {
        case .sol: return CGPoint(x: (Self.pay - Self.uc) / b.width, y: (Self.pay + 5) / b.height)
        case .sag: return CGPoint(x: 1 - (Self.pay - Self.uc) / b.width, y: (Self.pay + 5) / b.height)
        case .alt: return CGPoint(x: 0.5, y: (Self.pay - Self.uc) / b.height)
        }
    }
    private func yol(_ k: Kuyruk) -> CGPath {
        let r = CGRect(origin: CGPoint(x: Self.pay, y: Self.pay), size: ic).insetBy(dx: 0.5, dy: 0.5), k0 = Self.yuvar, uc = Self.uc
        // sağa bakan balon soldakinin aynasıdır
        func p(_ x: CGFloat, _ y: CGFloat) -> CGPoint { CGPoint(x: k == .sag ? r.minX + r.maxX - x : x, y: y) }
        let y = CGMutablePath()
        y.move(to: p(r.minX, r.maxY - k0))
        y.addArc(tangent1End: p(r.minX, r.maxY), tangent2End: p(r.minX + k0, r.maxY), radius: k0)
        y.addArc(tangent1End: p(r.maxX, r.maxY), tangent2End: p(r.maxX, r.maxY - k0), radius: k0)
        y.addArc(tangent1End: p(r.maxX, r.minY), tangent2End: p(r.maxX - k0, r.minY), radius: k0)
        if k == .alt {
            y.addLine(to: p(r.midX + uc * 1.05, r.minY))
            y.addQuadCurve(to: p(r.midX, r.minY - uc), control: p(r.midX + uc * 0.35, r.minY - uc * 0.15))
            y.addQuadCurve(to: p(r.midX - uc * 1.05, r.minY), control: p(r.midX - uc * 0.35, r.minY - uc * 0.15))
            y.addArc(tangent1End: p(r.minX, r.minY), tangent2End: p(r.minX, r.minY + k0), radius: k0)
        } else {
            // köşeden konuşana doğru uzanır
            y.addLine(to: p(r.minX + k0, r.minY))
            y.addQuadCurve(to: p(r.minX + k0 * 0.18, r.minY + k0 * 0.42), control: p(r.minX + k0 * 0.42, r.minY))
            y.addQuadCurve(to: p(r.minX - uc, r.minY + k0 * 0.36), control: p(r.minX - uc * 0.3, r.minY + k0 * 0.32))
            y.addQuadCurve(to: p(r.minX, r.minY + k0 * 1.35), control: p(r.minX - uc * 0.05, r.minY + k0 * 0.72))
        }
        y.closeSubpath()
        return y
    }
    func ciz(_ k: Kuyruk, _ olcek: CGFloat) -> CGImage? {
        let b = boyut
        guard let c = CGContext(data: nil, width: Int((b.width * olcek).rounded(.up)), height: Int((b.height * olcek).rounded(.up)), bitsPerComponent: 8, bytesPerRow: 0, space: CGColorSpace(name: CGColorSpace.sRGB)!, bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue) else { return nil }
        c.scaleBy(x: olcek, y: olcek)
        let y = yol(k)
        c.saveGState()
        c.setShadow(offset: CGSize(width: 0, height: -2 * olcek), blur: 11 * olcek, color: CGColor(gray: 0, alpha: koyu ? 0.45 : 0.22))
        c.addPath(y); c.setFillColor(koyu ? CGColor(srgbRed: 0.105, green: 0.108, blue: 0.118, alpha: 1) : CGColor(srgbRed: 0.985, green: 0.985, blue: 0.99, alpha: 1)); c.fillPath()
        c.restoreGState()
        c.addPath(y); c.setStrokeColor(koyu ? CGColor(gray: 1, alpha: 0.17) : CGColor(gray: 0, alpha: 0.11)); c.setLineWidth(1); c.strokePath()
        NSGraphicsContext.saveGraphicsState(); NSGraphicsContext.current = NSGraphicsContext(cgContext: c, flipped: false); defer { NSGraphicsContext.restoreGraphicsState() }
        let x = Self.pay + 13, en = ic.width - 26
        func satir(_ s: NSAttributedString, _ orta: CGFloat) { let h = s.size().height; s.draw(with: NSRect(x: x, y: Self.pay + orta - h / 2, width: en, height: h), options: [.usesLineFragmentOrigin, .truncatesLastVisibleLine]) }
        if let alt { satir(ust, 30.5); satir(alt, 14.5) } else { satir(ust, ic.height / 2) }
        return c.makeImage()
    }
}
