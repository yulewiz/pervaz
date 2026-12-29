#!/bin/bash
# tam.sh maskot hareket.json klasör iş_sayısı parça_no
# Maskotun karelerini parça parça çizer. Yarıda kalırsa kaldığı yerden sürer.
D="$(dirname "$(realpath "$0")")"; cd "$D"; mkdir -p "$3"; H=$(cygpath -m "$2"); C=$(cygpath -m "$3")
python - "$H" "$C" "$4" "$5" <<'P' | tr -d '\r' | while read -r ad klip; do
import json,sys
H=json.load(open(sys.argv[1])); n=int(sys.argv[3]); a=[[] for _ in range(24)]; w=[0]*24
for k in sorted(H,key=lambda k:-len(H[k]['kare'])): j=w.index(min(w)); a[j].append(k); w[j]+=len(H[k]['kare'])
for j,l in enumerate(a):
    if j%n==int(sys.argv[4]): print(f'p{j:02d}',','.join(l))
P
  [ -f "$3/$ad.npz" ] && continue
  nice -n 15 bash uret.sh "$1" "$H" "$C/gecici$5.npz" 3 96 1 "$klip" < /dev/null | tail -1; [ -f "$3/gecici$5.npz" ] && mv "$3/gecici$5.npz" "$3/$ad.npz"
done
echo BITTI $5
