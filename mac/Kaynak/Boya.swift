// Fitil'i ve simgeyi ekran kartında boyar. Gövde, alev ışığı ve örtü ayrı katmandır; renk burada verilir.
import AppKit
import Metal
import simd

// Swift'in Float16 türü Intel Mac'te kullanılamıyor.
#if arch(x86_64)
private typealias Isik = Float
private let isikBicimi = MTLPixelFormat.r32Float
#else
private typealias Isik = Float16
private let isikBicimi = MTLPixelFormat.r16Float
#endif

struct Renk { let kod: String, tr: String, govde: SIMD3<Float>, alev: SIMD3<Float>, oz: Float }
let RENKLER: [Renk] = [
    Renk(kod: "kor", tr: "Kor", govde: [1.10, 0.98, 0.90], alev: [1.40, 0.44, 0.08], oz: 0.55),
    Renk(kod: "sefer", tr: "Son Sefer", govde: [1.04, 0.99, 0.95], alev: [1.38, 0.68, 0.12], oz: 0.55),
    Renk(kod: "aksam", tr: "Akşam", govde: [1.08, 0.96, 0.99], alev: [1.42, 0.36, 0.27], oz: 0.55),
    Renk(kod: "sakura", tr: "Sakura", govde: [1.06, 0.96, 1.02], alev: [1.38, 0.38, 0.68], oz: 0.55),
    Renk(kod: "firtina", tr: "Fırtına", govde: [0.94, 1.0, 1.12], alev: [0.54, 0.44, 1.50], oz: 0.55),
    Renk(kod: "gece", tr: "Gece", govde: [0.90, 0.98, 1.16], alev: [0.16, 0.44, 1.50], oz: 0.55),
    Renk(kod: "kiyi", tr: "Kıyı", govde: [0.92, 1.0, 1.14], alev: [0.12, 0.74, 1.28], oz: 0.55),
    Renk(kod: "orman", tr: "Orman", govde: [0.95, 1.06, 0.91], alev: [0.42, 1.02, 0.20], oz: 0.55),
    Renk(kod: "full", tr: "Beyaz", govde: [1, 1, 1], alev: [1, 1, 1], oz: -1),
]
func srgb(_ x: Float) -> Float { x <= 0.0031308 ? x * 12.92 : 1.055 * pow(x, 1 / 2.4) - 0.055 }
func dogrusal(_ x: Float) -> Float { x <= 0.04045 ? x / 12.92 : pow((x + 0.055) / 1.055, 2.4) }
extension Renk { var duz: NSColor { let b = alev.max(); return NSColor(srgbRed: CGFloat(srgb(alev.x / b)), green: CGFloat(srgb(alev.y / b)), blue: CGFloat(srgb(alev.z / b)), alpha: 1) } }

private let GOLGE = """
#include <metal_stdlib>
using namespace metal;
struct V { float4 p [[position]]; float2 k; };
struct Ciz { float4 yer; float4 kaynak; float2 ekran; float2 oran; float4 govde; float4 alev; };
vertex V tepe(uint i [[vertex_id]], constant Ciz &c [[buffer(0)]]) {
    float2 t = float2(i & 1, i >> 1);
    float2 q = mix(c.yer.xy, c.yer.zw, t);
    V o; o.p = float4(q.x / c.ekran.x * 2 - 1, 1 - q.y / c.ekran.y * 2, 0, 1); o.k = mix(c.kaynak.xy, c.kaynak.zw, t); return o;
}
static float dogrusal(float x) { return x <= 0.04045 ? x / 12.92 : pow((x + 0.055) / 1.055, 2.4); }
static float3 srgb(float3 x) { x = saturate(x); return select(1.055 * pow(max(x, 1e-6), 1 / 2.4) - 0.055, x * 12.92, x <= 0.0031308); }
static float sinc(float x) { x *= M_PI_F; return abs(x) < 1e-4 ? 1.0 : sin(x) / x; }
static float yum(float a, float b, float x) { float t = saturate((x - a) / (b - a)); return t * t * (3 - 2 * t); }
fragment float4 boya(V v [[stage_in]], constant Ciz &c [[buffer(0)]], texture2d_array<float> kat [[texture(0)]], texture2d<float> par [[texture(1)]]) {
    // Lanczos: küçültürken de büyütürken de keskin kalır, tam boyda noktası noktasına aynıdır
    float2 t = max(c.oran, 1.0);
    int2 a = int2(floor(v.k - 2 * t)), b = int2(ceil(v.k + 2 * t));
    int2 en = int2(kat.get_width(), kat.get_height());
    a = max(a, 0); b = min(b, en);
    float3 s = 0;
    for (int y = a.y; y < b.y; y++) {
        float dy = (y + 0.5 - v.k.y) / t.y;
        if (abs(dy) >= 2) continue;
        float wy = sinc(dy) * sinc(dy / 2) / t.y;
        for (int x = a.x; x < b.x; x++) {
            float dx = (x + 0.5 - v.k.x) / t.x;
            if (abs(dx) >= 2) continue;
            float w = wy * sinc(dx) * sinc(dx / 2) / t.x;
            uint2 n = uint2(x, y);
            s += w * float3(dogrusal(kat.read(n, 0).r) * 2, dogrusal(kat.read(n, 1).r) * 2, kat.read(n, 2).r);
        }
    }
    float g = max(s.x, 0.0), al = max(s.y, 0.0), ort = saturate(s.z);
    constexpr sampler dogru(filter::linear, address::clamp_to_zero);
    float p = par.sample(dogru, (v.k + 32) / 2 / float2(par.get_width(), par.get_height())).r;
    float3 r;
    if (c.alev.w < 0) { float3 q = g * c.govde.rgb + al * c.alev.rgb; r = q / (1 + max(q - 0.55, 0.0) * 0.62) + p * c.alev.rgb; }
    else {
        float w = c.alev.w * yum(0.80, 1.40, al), l = al * (1 + 1.2 * (1 - yum(0.2, 0.7, al)));
        float3 q = g * c.govde.rgb + l * (c.alev.rgb * (1 - w) + (c.alev.rgb * 0.35 + 0.75) * w);
        r = q / (1 + max(max(q.r, max(q.g, q.b)) - 0.8, 0.0) * 0.75) + p * c.alev.rgb;
    }
    return float4(srgb(r), ort) * c.govde.w;
}
struct Simge { float4 a; float4 b; float2 ekran; float2 guc; };
vertex V stepe(uint i [[vertex_id]], constant Simge &c [[buffer(0)]]) {
    float2 t = float2(i & 1, i >> 1);
    float2 q = float2(dot(c.a.xyz, float3(t, 1)), dot(c.b.xyz, float3(t, 1)));
    V o; o.p = float4(q.x / c.ekran.x * 2 - 1, 1 - q.y / c.ekran.y * 2, 0, 1); o.k = t; return o;
}
fragment float4 sboya(V v [[stage_in]], constant Simge &c [[buffer(0)]], texture2d<float> r [[texture(0)]]) {
    constexpr sampler dogru(filter::linear, address::clamp_to_zero);
    return r.sample(dogru, v.k) * c.guc.x;
}
"""
private struct Ciz { var yer: SIMD4<Float>, kaynak: SIMD4<Float>, ekran: SIMD2<Float>, oran: SIMD2<Float>, govde: SIMD4<Float>, alev: SIMD4<Float> }
private struct SimgeCiz { var a: SIMD4<Float>, b: SIMD4<Float>, ekran: SIMD2<Float>, guc: SIMD2<Float> }

/// Bir karede çizilecekler; yerler noktadır, y aşağı doğru
struct Kare {
    var klip: Klip, f: Int
    /// ayağının bastığı nokta
    var ayak: SIMD2<Float>
    /// bir birimin nokta sayısı
    var u: Float
    var sahne: Sahne
    /// simgenin tabanının ortası, büyüklüğü (0 görünmez)
    var simge: SIMD2<Float> = .zero, simgeBoyu: Float = 0
}

final class Boyaci {
    let g: MTLDevice, sira: MTLCommandQueue
    private let fitil: MTLRenderPipelineState, simgeli: MTLRenderPipelineState
    private var kat: MTLTexture?, par: MTLTexture?, cizili = ""
    var simge: MTLTexture?
    static let simgeEn: Float = 32.2, simgeAlt: Float = 2.4, pay: Float = 1024.0 / 824.0
    private let coz: [Float] = (0..<256).map { max(dogrusal(Float($0) / 255) * 2 - 0.75, 0) }

    init?() {
        guard let g = MTLCreateSystemDefaultDevice(), let s = g.makeCommandQueue(), let k = try? g.makeLibrary(source: GOLGE, options: nil) else { return nil }
        func hat(_ a: String, _ b: String) -> MTLRenderPipelineState? {
            let d = MTLRenderPipelineDescriptor()
            (d.vertexFunction, d.fragmentFunction) = (k.makeFunction(name: a), k.makeFunction(name: b))
            let c = d.colorAttachments[0]!
            c.pixelFormat = .bgra8Unorm; c.isBlendingEnabled = true
            (c.sourceRGBBlendFactor, c.sourceAlphaBlendFactor, c.destinationRGBBlendFactor, c.destinationAlphaBlendFactor) = (.one, .one, .oneMinusSourceAlpha, .oneMinusSourceAlpha)
            return try? g.makeRenderPipelineState(descriptor: d)
        }
        guard let a = hat("tepe", "boya"), let b = hat("stepe", "sboya") else { return nil }
        (self.g, sira, fitil, simgeli) = (g, s, a, b)
    }

    /// Uygulamanın simgesini tam göründüğü boyda hazırlar
    func simgeVer(_ r: NSImage?, u: Float) {
        simge = nil
        guard let r else { return }
        let n = max(8, Int((Self.simgeEn * u * Self.pay).rounded()))
        guard let c = CGContext(data: nil, width: n, height: n, bitsPerComponent: 8, bytesPerRow: n * 4, space: CGColorSpace(name: CGColorSpace.sRGB)!, bitmapInfo: CGImageAlphaInfo.premultipliedFirst.rawValue | CGBitmapInfo.byteOrder32Little.rawValue) else { return }
        c.interpolationQuality = .high
        NSGraphicsContext.saveGraphicsState()
        NSGraphicsContext.current = NSGraphicsContext(cgContext: c, flipped: false)
        r.draw(in: NSRect(x: 0, y: 0, width: n, height: n), from: .zero, operation: .copy, fraction: 1)
        NSGraphicsContext.restoreGraphicsState()
        let d = MTLTextureDescriptor.texture2DDescriptor(pixelFormat: .bgra8Unorm, width: n, height: n, mipmapped: false)
        guard let t = g.makeTexture(descriptor: d), let v = c.data else { return }
        t.replace(region: MTLRegionMake2D(0, 0, n, n), mipmapLevel: 0, withBytes: v, bytesPerRow: n * 4)
        simge = t
    }

    /// Karenin katmanlarını ve alevin çevresine yayılan parıltıyı ekran kartına verir
    private func yukle(_ d: Dosya, _ k: Klip, _ f: Int) -> Bool {
        let ad = "\(d.kod)/\(k.ad)/\(f)"
        if ad == cizili { return true }
        // çizilen kare sürerken aynı doku değişmesin diye her karede yenisi
        let t = MTLTextureDescriptor(); (t.textureType, t.pixelFormat, t.width, t.height, t.arrayLength) = (.type2DArray, .r8Unorm, k.en, k.boy, 3)
        let (pe, pb) = ((k.en + 64) / 2, (k.boy + 64) / 2)
        let q = MTLTextureDescriptor.texture2DDescriptor(pixelFormat: isikBicimi, width: pe, height: pb, mipmapped: false)
        guard let kt = g.makeTexture(descriptor: t), let pt = g.makeTexture(descriptor: q) else { return false }
        let oldu: Void? = d.kare(k, f) { p, adim in
            for s in 0..<3 { kt.replace(region: MTLRegionMake2D(0, 0, k.en, k.boy), mipmapLevel: 0, slice: s, withBytes: p + s * adim, bytesPerRow: k.en, bytesPerImage: k.en * k.boy) }
            let h = parilti(p + adim, k.en, k.boy, pe, pb, d.pk)
            h.withUnsafeBytes { pt.replace(region: MTLRegionMake2D(0, 0, pe, pb), mipmapLevel: 0, withBytes: $0.baseAddress!, bytesPerRow: pe * MemoryLayout<Isik>.stride) }
        }
        guard oldu != nil else { return false }
        (kat, par, cizili) = (kt, pt, ad)
        return true
    }
    private func parilti(_ p: UnsafePointer<UInt8>, _ en: Int, _ boy: Int, _ pe: Int, _ pb: Int, _ pk: Float) -> [Isik] {
        var a = [Float](repeating: 0, count: pe * pb)
        var (x0, x1, y0, y1) = (pe, -1, pb, -1)
        for y in 0..<boy { for x in 0..<en {
            let v = coz[Int(p[y * en + x])]
            if v > 0 { let (i, j) = ((x + 32) / 2, (y + 32) / 2); a[j * pe + i] += v * 0.25; x0 = min(x0, i); x1 = max(x1, i); y0 = min(y0, j); y1 = max(y1, j) }
        } }
        var c = [Float](repeating: 0, count: pe * pb)
        guard x1 >= 0 else { return c.map { Isik($0) } }
        // biri dar biri geniş iki bulanıklık, yalnız ışığın vardığı yerde
        for (s, guc) in [(0.03 * 50 * pk / 2, Float(0.352)), (0.085 * 50 * pk / 2, Float(0.374 * 1.7))] {
            let r = Int((s * 2.6).rounded(.up))
            var w = (-r...r).map { exp(-pow(Float($0) / s, 2) / 2) }
            let top = w.reduce(0, +); w = w.map { $0 / top }
            let (bx0, bx1, by0, by1) = (max(0, x0 - r), min(pe - 1, x1 + r), max(0, y0 - r), min(pb - 1, y1 + r))
            var ara = [Float](repeating: 0, count: pe * pb)
            a.withUnsafeBufferPointer { a in ara.withUnsafeMutableBufferPointer { ara in w.withUnsafeBufferPointer { w in c.withUnsafeMutableBufferPointer { c in
                for y in y0...y1 { for x in bx0...bx1 { var t: Float = 0; for i in max(x0, x - r)...max(max(x0, x - r), min(x1, x + r)) { let k = i - x + r; if k >= 0 && k <= 2 * r { t += w[k] * a[y * pe + i] } }; ara[y * pe + x] = t } }
                for y in by0...by1 { let (i0, i1) = (max(y0, y - r), min(y1, y + r)); if i0 <= i1 { for i in i0...i1 { let k = w[i - y + r] * guc; for x in bx0...bx1 { c[y * pe + x] += k * ara[i * pe + x] } } } }
            } } } }
        }
        return c.map { Isik($0) }
    }

    /// Paneldeki küçük resim: kartlar.ftm'deki maskotu seçili ışıkla boyar
    func portre(_ d: Dosya, _ kod: String, renk: Renk, nokta: CGFloat) -> NSImage? {
        guard let k = d.klipler[kod] else { return nil }
        for _ in 0..<400 where !d.var_mi(k, 0) { d.iste(k, 0); usleep(500) }
        let n = Int(nokta * 2), t = MTLTextureDescriptor.texture2DDescriptor(pixelFormat: .bgra8Unorm, width: n, height: n, mipmapped: false)
        t.usage = [.renderTarget, .shaderRead]
        guard let h = g.makeTexture(descriptor: t) else { return nil }
        let u = Float(n) / 45
        guard ciz(d, Kare(klip: k, f: 0, ayak: [Float(n) / 2, Float(n) - 2.2 * u], u: u, sahne: Sahne()), renk: renk, hedef: h) else { return nil }
        var b = [UInt8](repeating: 0, count: n * n * 4)
        h.getBytes(&b, bytesPerRow: n * 4, from: MTLRegionMake2D(0, 0, n, n), mipmapLevel: 0)
        // parıltı örtüsüz ışıktır; resimde örtüsü kadarı kalsın diye örtü ışığa yükseltilir
        for i in stride(from: 0, to: b.count, by: 4) { b[i + 3] = max(b[i + 3], b[i], b[i + 1], b[i + 2]) }
        let r = b.withUnsafeMutableBytes { CGContext(data: $0.baseAddress, width: n, height: n, bitsPerComponent: 8, bytesPerRow: n * 4, space: CGColorSpace(name: CGColorSpace.sRGB)!, bitmapInfo: CGImageAlphaInfo.premultipliedFirst.rawValue | CGBitmapInfo.byteOrder32Little.rawValue)?.makeImage() }
        return r.map { NSImage(cgImage: $0, size: NSSize(width: nokta, height: nokta)) }
    }

    /// `hedef` dokusuna çizer. Kare hazır değilse dokunmaz, yanlış döner.
    func ciz(_ d: Dosya, _ k: Kare, renk: Renk, hedef: MTLTexture, zemin: MTLClearColor = MTLClearColorMake(0, 0, 0, 0), sun: MTLDrawable? = nil, esit: Bool = false) -> Bool {
        guard yukle(d, k.klip, k.f), let kat, let par else { return false }
        let gecis = MTLRenderPassDescriptor()
        let c0 = gecis.colorAttachments[0]!
        (c0.texture, c0.loadAction, c0.storeAction, c0.clearColor) = (hedef, .clear, .store, zemin)
        guard let b = sira.makeCommandBuffer(), let e = b.makeRenderCommandEncoder(descriptor: gecis) else { return false }
        let ekran = SIMD2<Float>(Float(hedef.width), Float(hedef.height))
        let simgeyi = { [self] in
            guard let s = simge, k.simgeBoyu > 0.01 else { return }
            let t = k.sahne.ik, u = k.u, en = Self.simgeEn * u
            // resmin çevresindeki boşluk payıyla büyüklüğü; duran simge tam noktaya oturur
            let tam = Float(s.width), pay = (tam - en) / 2
            let (ox, oy) = (t.x * u, -t.y * u)
            let don: SIMD2<Float> = t.m ? [0, -en / 2] : [0, 0]
            let (sx, sy) = ((1 + 0.4 * t.q) * t.s, (1 - t.q) * t.s)
            let (cs, sn) = (cos(t.e), sin(t.e))
            // önce kendi hareketi, sonra yerden çıkışı
            func gec(_ p: SIMD2<Float>) -> SIMD2<Float> {
                let q = (p - don) * [sx, sy]
                let d = SIMD2<Float>(q.x * cs - q.y * sn, q.x * sn + q.y * cs) + don + [ox, oy]
                return d * k.simgeBoyu + k.simge
            }
            var o = gec([-en / 2 - pay, -en - pay]), x = gec([en / 2 + pay, -en - pay]), y = gec([-en / 2 - pay, pay])
            if t.e == 0 && t.q == 0 && t.s == 1 && k.simgeBoyu == 1 { let r = SIMD2<Float>(o.x.rounded(), o.y.rounded()) - o; o += r; x += r; y += r; x.x = o.x + tam; y.y = o.y + tam }
            var c = SimgeCiz(a: [x.x - o.x, y.x - o.x, o.x, 0], b: [x.y - o.y, y.y - o.y, o.y, 0], ekran: ekran, guc: [min(1, k.simgeBoyu * 1.6), 0])
            e.setRenderPipelineState(simgeli)
            e.setVertexBytes(&c, length: MemoryLayout<SimgeCiz>.stride, index: 0); e.setFragmentBytes(&c, length: MemoryLayout<SimgeCiz>.stride, index: 0)
            e.setFragmentTexture(s, index: 0)
            e.drawPrimitives(type: .triangleStrip, vertexStart: 0, vertexCount: 4)
        }
        if k.sahne.on { simgeyi() }
        let oran = d.pk / k.u
        let orta = SIMD2<Float>((Dosya.en / 2 + k.klip.yan) * d.pk, (Dosya.taban + k.klip.ust) * d.pk)
        let boy = SIMD2<Float>(Float(k.klip.en), Float(k.klip.boy))
        let sol = ((SIMD2<Float>(repeating: -30) - orta) / oran + k.ayak).rounded(.down), sag = ((boy + 30 - orta) / oran + k.ayak).rounded(.up)
        let kay = { (p: SIMD2<Float>) in (p - k.ayak) * oran + orta }
        let (ks, kg) = (kay(sol), kay(sag))
        var c = Ciz(yer: [sol.x, sol.y, sag.x, sag.y], kaynak: [ks.x, ks.y, kg.x, kg.y], ekran: ekran, oran: [oran, oran], govde: SIMD4(renk.govde, 1), alev: SIMD4(renk.alev, renk.oz))
        e.setRenderPipelineState(fitil)
        e.setVertexBytes(&c, length: MemoryLayout<Ciz>.stride, index: 0); e.setFragmentBytes(&c, length: MemoryLayout<Ciz>.stride, index: 0)
        e.setFragmentTexture(kat, index: 0); e.setFragmentTexture(par, index: 1)
        e.drawPrimitives(type: .triangleStrip, vertexStart: 0, vertexCount: 4)
        if !k.sahne.on { simgeyi() }
        e.endEncoding()
        // Ayrı belleği olan kartlarda getBytes öncesi CPU kopyasını yenile.
        if sun == nil && hedef.storageMode == .managed {
            guard let aktar = b.makeBlitCommandEncoder() else { return false }
            aktar.synchronize(resource: hedef)
            aktar.endEncoding()
        }
        // katmanın yeri de değişiyorsa resim onunla aynı anda ekrana gelir
        if let sun, esit { b.commit(); b.waitUntilScheduled(); sun.present(); return true }
        if let sun { b.present(sun) }
        b.commit()
        if sun == nil { b.waitUntilCompleted() }
        return true
    }
}
