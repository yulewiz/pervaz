#!/bin/zsh
# Fitil.app'i derler. ./derle.sh
set -e
kare=${1:-${0:h}}
kare=${kare:A}
cd "${0:h}" || exit 1
A=Fitil.app/Contents; mkdir -p $A/MacOS $A/Resources
swiftc -O -swift-version 5 -target $(uname -m)-apple-macos13.0 Kaynak/*.swift -o $A/MacOS/Fitil || exit 1
for f in fitil.bin pervane.bin tuplu.bin pati.bin filiz.bin pof.bin manta.bin kartlar.ftm; do
    cp -X "$kare/$f" "$A/Resources/"
done
# dil dosyaları Windows sürümüyle ortaktır
rm -rf $A/Resources/diller; mkdir -p $A/Resources/diller
cp -X "${DILLER:-../diller}"/*.txt $A/Resources/diller/
[[ -e Fitil.icns ]] && cp Fitil.icns $A/Resources/
cp Info.plist $A/Info.plist
codesign --force --sign - Fitil.app
echo derlendi
