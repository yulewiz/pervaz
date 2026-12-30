#!/bin/bash
# kartlar.sh cikti.bin hareket_fitil.json maskot=hareket.json ... : ayarlardaki maskot kartlarının resimleri (her maskottan tek poz, iki kat büyük)
D="$(dirname "$(realpath "$0")")"; O=$(cygpath -m "$1"); shift; G="$O.gecici"; mkdir -p "$G"; L=()
for x in "$@"; do ad=${x%%=*}; h=$(cygpath -m "${x#*=}")
  python -c "import json,sys; H=json.load(open(sys.argv[1])); k=H['dur']; json.dump({sys.argv[2]:{'kare':[{**k['kare'][0],'yon':0,**({'mZ':k['kare'][0]['mZ']+4.5} if sys.argv[2]=='manta' else {})}],'dongu':False,'kadraj':[0,0],'olay':{}}},open(sys.argv[3],'w'))" "$h" $ad "$G/$ad.json"
  if [ $ad = fitil ]; then bash "$D/../fitil/uret.sh" "$G/$ad.json" "$G/$ad.npz" 6 256 1 $ad; else bash "$D/uret.sh" $ad "$G/$ad.json" "$G/$ad.npz" 6 256 1 $ad; fi | tail -1; L+=("$G/$ad.npz")
done
python -c "import json,sys; o={}; [o.update(json.load(open(f))) for f in sys.argv[2:]]; json.dump(o,open(sys.argv[1],'w'))" "$G/hepsi.json" "${L[@]/.npz/.json}"
python "$D/../fitil/paket.py" "$G/hepsi.json" "$O" 6 --kartlar "${L[@]}"
