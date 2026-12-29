import AppKit
import Metal

setvbuf(stdout, nil, _IONBF, 0)
let ARG = CommandLine.arguments
/// denemede hangi maskot: kim=pati
let KIM = ARG.last.flatMap { $0.hasPrefix("kim=") ? String($0.dropFirst(4)) : nil }
/// Seçili maskot açılmazsa sağlam olan ilki
func maskotAc() -> Dosya {
    for k in [KIM ?? Ayar.bir.maskot] + OLANLAR.map(\.kod) { if let d = Dosya(k) { return d } }
    print("kareler acilmadi"); exit(1)
}
guard let boyaci = Boyaci() else { print("ekran karti acilmadi"); exit(1) }
if ARG.count > 1 { sina(ARG.filter { !$0.hasPrefix("kim=") }, maskotAc(), boyaci); exit(0) }
// ikinci kez açılırsa ilki kalır
if let k = Bundle.main.bundleIdentifier, NSRunningApplication.runningApplications(withBundleIdentifier: k).count > 1 { exit(0) }
let uygulama = NSApplication.shared
uygulama.setActivationPolicy(.accessory)
// ilk dosya burada tutulmaz: maskot değişince belleği boşalsın
let temsilci = Uygulama(maskotAc(), boyaci)!
uygulama.delegate = temsilci
uygulama.run()
