# Hareketleri kare kare çizer. blender -b --factory-startup -P uret.py -- hareket.json cikti.npz pk ornek adim [klip,klip]
# klip yerine klip:12+40+90 yazılırsa yalnız o kareler çizilir
import sys, os, json, time, numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import model as m
a = sys.argv[sys.argv.index('--') + 1:]; H = json.load(open(a[0])); m.sahne(float(a[2]), int(a[3])); f = m.Fitil(); d = {}; b = time.time(); n = 0
sec = a[5].split(',') if len(a) > 5 else list(H)
kod = lambda x: (np.where(x <= .0031308, x * 12.92, 1.055 * np.clip(x, 1e-9, None) ** (1 / 2.4) - .055))
for ad in sec:
    ad, *kr = ad.split(':'); l = []; m.kadraj(*H[ad].get('kadraj', (0, 0)))
    for i in ([int(x) for x in kr[0].split('+')] if kr else range(0, len(H[ad]['kare']), int(a[4]))):
        p = {**H[ad]['kare'][i], 't': i / 60}; n += 1; m._yol[0] = a[1] + '.exr'
        if H[ad].get('siluet'): k = m.siluet(f, p)
        else: f.poz(p); k = m.cek(a[1] + '.exr')
        l.append((np.stack([kod(k[:, :, 0] / 2), kod(k[:, :, 1] / 2), k[:, :, 3]], 2).clip(0, 1) * 255 + .5).astype(np.uint8))
    d[ad] = np.stack(l); print('KLIP', ad, len(l), round((time.time() - b) / n, 3), 'sn/kare', flush=True)
np.savez_compressed(a[1], **d)
