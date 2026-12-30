#!/bin/bash
# macOS 13+, Xcode komut satırı araçları. bash paket/mac.sh "/karelerin yolu"
set -euo pipefail
export COPYFILE_DISABLE=1
if [[ $# != 1 || ! -d "$1" ]]; then
    echo 'Kullanım: bash paket/mac.sh <kare klasörü>' >&2
    exit 2
fi
kare=$(cd -- "$1" && pwd -P)
koku=$(cd -- "$(dirname "$0")/.." && pwd -P)
mac="$koku/mac"
cikti="$koku/target/surum"
mkdir -p "$cikti"
gecici=$(mktemp -d "$cikti/.fitil.XXXXXXXX")
trap 'rm -rf "$gecici"' EXIT
icerik="$gecici/disk/Fitil.app/Contents"
mkdir -p "$icerik/MacOS" "$icerik/Resources"

for ad in fitil pervane tuplu pati filiz pof manta kartlar; do
    f="$kare/$ad.bin"; im=FTL3
    if [[ "$ad" == kartlar ]]; then f="$kare/kartlar.ftm"; im=FTM1; fi
    if [[ ! -f "$f" || -L "$f" || $(head -c 4 "$f") != "$im" || $(stat -f %z "$f") -le 46 ]]; then
        echo "Eksik veya geçersiz kare dosyası: $f" >&2
        exit 1
    fi
    cp -X "$f" "$icerik/Resources/"
done
# dil dosyaları Windows sürümüyle ortak
mkdir "$icerik/Resources/diller"
cp -X "$koku"/diller/*.txt "$icerik/Resources/diller/"
cp -X "$koku/LICENSE" "$icerik/Resources/"
plutil -lint "$mac/Info.plist"
cp -X "$mac/Info.plist" "$icerik/"

# Depodaki 1024 px simgeden Finder için tüm boyları üret.
ikon="$gecici/Fitil.iconset"
mkdir "$ikon"
for n in 16 32 128 256 512; do
    sips -z "$n" "$n" "$mac/ikon/ikon.png" --out "$ikon/icon_${n}x${n}.png" >/dev/null
    sips -z "$((2*n))" "$((2*n))" "$mac/ikon/ikon.png" --out "$ikon/icon_${n}x${n}@2x.png" >/dev/null
done
iconutil -c icns "$ikon" -o "$icerik/Resources/Fitil.icns"

for mimari in arm64 x86_64; do
    echo "Fitil ($mimari)"
    xcrun --sdk macosx swiftc -O -swift-version 5 -target "$mimari-apple-macos13.0" \
        "$mac"/Kaynak/*.swift -o "$gecici/$mimari"
done
lipo -create "$gecici/arm64" "$gecici/x86_64" -output "$icerik/MacOS/Fitil"
for mimari in arm64 x86_64; do lipo "$icerik/MacOS/Fitil" -verify_arch "$mimari"; done
codesign --force --sign - "$gecici/disk/Fitil.app"
codesign --verify --strict "$gecici/disk/Fitil.app"
# Paketin içindeki uygulama bütün kareleri kendi çözebiliyor mu
"$icerik/MacOS/Fitil" --sina | tee "$gecici/sina.txt"
grep -qx TAMAM "$gecici/sina.txt"
ln -s /Applications "$gecici/disk/Applications"
hdiutil create -volname Fitil -fs HFS+ -format UDRO -srcfolder "$gecici/disk" "$gecici/Fitil-Mac.dmg"
hdiutil verify "$gecici/Fitil-Mac.dmg"
cd "$gecici"
shasum -a 256 Fitil-Mac.dmg | tee Fitil-Mac.dmg.sha256
# yarıda kalırsa eski özet yeni paketin yanında durmasın
rm -f "$cikti/Fitil-Mac.dmg.sha256"
mv Fitil-Mac.dmg "$cikti/"
mv Fitil-Mac.dmg.sha256 "$cikti/"
