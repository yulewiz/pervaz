# Hareketleri kare kare çizer. blender -b --factory-startup -P uret.py -- maskot hareket.json cikti.npz pk ornek adim [klip,klip]
# klip yerine klip:12+40+90 yazılırsa yalnız o kareler çizilir
import sys, os, json, time, numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import canli, model
from kalip import sahne, cek, kadraj
a = sys.argv[sys.argv.index('--') + 1:]; H = json.load(open(a[1])); pk = float(a[3]); sahne(pk, int(a[4])); C = canli.MASKOT[a[0]]; C.SEYREK = 1.0 if pk > 7 else .7; f = C(); d = {}; b = time.time(); n = 0; hz = 0
sec = a[6].split(',') if len(a) > 6 else list(H); print('KURULDU', len(H), flush=True); b = time.time()
kod = lambda x: (np.where(x <= .0031308, x * 12.92, 1.055 * np.clip(x, 1e-9, None) ** (1 / 2.4) - .055))
for s in sec:
    ad, *kr = s.split(':'); l = []; kadraj(*H[ad].get('kadraj', (0, 0))); ka = [int(x) for x in kr[0].split('+')] if kr else range(0, len(H[ad]['kare']), int(a[5]))
    for i in ka:
        p = {**H[ad]['kare'][i], 't': i / 60}; n += 1; model._yol[0] = a[2] + '.exr'
        if H[ad].get('siluet'): k = model.siluet(f, p)
        else: t = time.time(); f.poz(p); hz += time.time() - t; k = cek(a[2] + '.exr'); k[:, :, 0] *= C.POZ
        l.append((np.stack([kod(k[:, :, 0] / 2), kod(k[:, :, 1] / 2), k[:, :, 3]], 2).clip(0, 1) * 255 + .5).astype(np.uint8))
    d[ad] = np.stack(l); print('KLIP', ad, len(l), round((time.time() - b) / n, 3), 'sn/kare, hazirlik', round(hz / n, 3), flush=True)
np.savez_compressed(a[2], **d)
