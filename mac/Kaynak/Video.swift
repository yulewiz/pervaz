// FTL3'te her parça bir IDR ile başlar. VideoToolbox'a kareleri çözme
// sırasıyla ver, Y düzlemini dizindeki gösterim sırasına yerleştir.
import Foundation
import VideoToolbox
import CoreMedia
import CoreVideo

final class Video {
    private let en: Int, boy: Int, n: Int
    private var veri: [UInt8], geldi: [Bool]
    private init(_ e: Int, _ h: Int, _ adet: Int) {
        en = e; boy = h; n = adet
        veri = Array(repeating: 0, count: 3*e*h*adet)
        geldi = Array(repeating: false, count: adet)
    }

    private func ekle(_ resim: CVPixelBuffer, _ i: Int) {
        guard i >= 0, i < n, !geldi[i],
              CVPixelBufferGetPixelFormatType(resim) == kCVPixelFormatType_420YpCbCr8BiPlanarFullRange,
              CVPixelBufferGetWidthOfPlane(resim, 0) == (en+15)/16*16,
              CVPixelBufferGetHeightOfPlane(resim, 0) == (3*boy+15)/16*16,
              CVPixelBufferLockBaseAddress(resim, .readOnly) == kCVReturnSuccess else { return }
        defer { CVPixelBufferUnlockBaseAddress(resim, .readOnly) }
        let satir = CVPixelBufferGetBytesPerRowOfPlane(resim, 0)
        guard satir >= en, let p = CVPixelBufferGetBaseAddressOfPlane(resim, 0) else { return }
        veri.withUnsafeMutableBytes { (v: UnsafeMutableRawBufferPointer) in
            for kat in 0..<3 {
                let a = v.baseAddress!.advanced(by: (kat*n+i)*boy*en)
                for y in 0..<boy {
                    memcpy(a.advanced(by: y*en), p.advanced(by: (kat*boy+y)*satir), en)
                }
            }
        }
        geldi[i] = true
    }

    // Annex-B başlangıçlarını bul. NAL içindeki 00 00 03 dizileri veri olarak kalır.
    private static func ayir(_ b: [UInt8], _ r: Range<Int>) -> [Range<Int>] {
        var l: [Range<Int>] = [], a = r.lowerBound, sifir = 0
        for j in r {
            if b[j] == 1 && sifir >= 2 {
                if a < j-sifir { l.append(a..<j-sifir) }
                a = j+1
            }
            sifir = b[j] == 0 ? sifir+1 : 0
        }
        if a < r.upperBound { l.append(a..<r.upperBound) }
        return l
    }

    private static func bicim(_ b: [UInt8], _ l: [Range<Int>]) -> CMVideoFormatDescription? {
        guard let s = l.first(where: { b[$0.lowerBound] & 31 == 7 }),
              let p = l.first(where: { b[$0.lowerBound] & 31 == 8 }) else { return nil }
        var tur: CMFormatDescription?
        let durum = b.withUnsafeBufferPointer { v in
            CMVideoFormatDescriptionCreateFromH264ParameterSets(allocator: kCFAllocatorDefault,
                parameterSetCount: 2, parameterSetPointers: [v.baseAddress! + s.lowerBound, v.baseAddress! + p.lowerBound],
                parameterSetSizes: [s.count, p.count], nalUnitHeaderLength: 4, formatDescriptionOut: &tur)
        }
        return durum == noErr ? tur : nil
    }

    private static func ornek(_ b: [UInt8], _ l: [Range<Int>], _ tur: CMVideoFormatDescription, _ i: Int, _ j: Int) -> CMSampleBuffer? {
        var v: [UInt8] = []
        for r in l where [1,5].contains(b[r.lowerBound] & 31) {
            withUnsafeBytes(of: UInt32(r.count).bigEndian) { v.append(contentsOf: $0) }
            v.append(contentsOf: b[r])
        }
        var blok: CMBlockBuffer?
        guard !v.isEmpty, CMBlockBufferCreateWithMemoryBlock(allocator: kCFAllocatorDefault, memoryBlock: nil,
            blockLength: v.count, blockAllocator: kCFAllocatorDefault, customBlockSource: nil, offsetToData: 0,
            dataLength: v.count, flags: 0, blockBufferOut: &blok) == noErr, let blok else { return nil }
        let r = v.withUnsafeBytes { (p: UnsafeRawBufferPointer) in
            CMBlockBufferReplaceDataBytes(with: p.baseAddress!, blockBuffer: blok, offsetIntoDestination: 0, dataLength: p.count)
        }
        var zaman = CMSampleTimingInfo(duration: CMTime(value: 1, timescale: 60),
            presentationTimeStamp: CMTime(value: Int64(i), timescale: 60),
            decodeTimeStamp: CMTime(value: Int64(j-1), timescale: 60))
        var ornek: CMSampleBuffer?, boy = v.count
        guard r == noErr, CMSampleBufferCreateReady(allocator: kCFAllocatorDefault, dataBuffer: blok,
            formatDescription: tur, sampleCount: 1, sampleTimingEntryCount: 1, sampleTimingArray: &zaman,
            sampleSizeEntryCount: 1, sampleSizeArray: &boy, sampleBufferOut: &ornek) == noErr else { return nil }
        return ornek
    }

    // Örtünün sıfır olduğu yerler, kayıpsız: art arda aynı olanların LEB128 sayıları, her kare bir öncekinden fark
    private static func maske(_ b: ArraySlice<UInt8>, _ boy: Int, _ kare: Int) -> [Bool]? {
        var m = [Bool](repeating: false, count: boy), yer = 0, n = 0, kay = 0, bos = false
        return m.withUnsafeMutableBufferPointer { p -> Bool in
            for x in b {
                guard kay <= 28 else { return false }
                n |= Int(x & 127) << kay
                kay += 7
                guard x < 128 else { continue }
                guard n <= boy-yer else { return false }
                if bos { for i in yer..<yer+n { p[i] = true } }
                yer += n; n = 0; kay = 0; bos.toggle()
            }
            guard yer == boy, kay == 0 else { return false }
            if kare < boy { for i in kare..<boy { p[i] = p[i] != p[i-kare] } }
            return true
        } ? m : nil
    }

    static func ac(_ b: [UInt8], _ e: Int, _ h: Int, _ n: Int) -> [UInt8]? {
        func u32(_ a: Int) -> Int {
            let x = Int(b[a]) | Int(b[a+1]) << 8
            return x | Int(b[a+2]) << 16 | Int(b[a+3]) << 24
        }
        guard b.count >= 8, n > 0 else { return nil }
        let kat = e*h*n, dizin = 4 + u32(0)
        var y = dizin + 4*n
        guard y <= b.count, let bos = maske(b[4..<dizin], kat, e*h) else { return nil }
        let ilk = y + (u32(dizin) & 0xffffff)
        guard ilk <= b.count, let tur = bicim(b, ayir(b, y..<ilk)) else { return nil }
        let v = Video(e,h,n)
        var geri = VTDecompressionOutputCallbackRecord(decompressionOutputCallback: { p, f, durum, _, resim, _, _ in
            guard durum == noErr, let p, let f, let resim else { return }
            Unmanaged<Video>.fromOpaque(p).takeUnretainedValue().ekle(resim, Int(bitPattern: f)-1)
        }, decompressionOutputRefCon: Unmanaged.passUnretained(v).toOpaque())
        let ayar = [kCVPixelBufferPixelFormatTypeKey as String: kCVPixelFormatType_420YpCbCr8BiPlanarFullRange] as CFDictionary
        var oturum: VTDecompressionSession?
        guard VTDecompressionSessionCreate(allocator: kCFAllocatorDefault, formatDescription: tur,
            decoderSpecification: nil, imageBufferAttributes: ayar, outputCallback: &geri,
            decompressionSessionOut: &oturum) == noErr, let oturum else { return nil }
        defer { VTDecompressionSessionInvalidate(oturum); withExtendedLifetime(v) {} }
        for j in 0..<n {
            let q = u32(dizin + j*4), i = q >> 24, z = y + (q & 0xffffff)
            guard i < n, z <= b.count, let s = ornek(b, ayir(b, y..<z), tur, i, j),
                  VTDecompressionSessionDecodeFrame(oturum, sampleBuffer: s, flags: [],
                    frameRefcon: UnsafeMutableRawPointer(bitPattern: i+1), infoFlagsOut: nil) == noErr else { return nil }
            y = z
        }
        guard y == b.count, VTDecompressionSessionFinishDelayedFrames(oturum) == noErr,
              VTDecompressionSessionWaitForAsynchronousFrames(oturum) == noErr, v.geldi.allSatisfy({ $0 }) else { return nil }
        v.veri.withUnsafeMutableBufferPointer { p in bos.withUnsafeBufferPointer { m in
            for i in 0..<kat {
                let a = p[2*kat+i]
                p[2*kat+i] = m[i] ? 0 : a >= 253 ? 255 : max(a, 1)
            }
        } }
        return v.veri
    }
}
