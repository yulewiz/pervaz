# blender -b --factory-startup -P cek.py -- cikti.npz pk ornek '{"ad":["maskot",{poz}]}'
import sys, os, json, time, numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import kalip as k, maskotlar as m
a = sys.argv[sys.argv.index('--') + 1:]; k.sahne(float(a[1]), int(a[2])); k.isiklar(); k.bpy.context.scene.render.use_persistent_data = False; d = {}; is_ = json.load(open(a[3], encoding='utf8'))
for ad, (kim, p) in is_.items():
    t = time.time(); k.temizle(); p = {**m.DUR, **p}; k.kadraj(*p.get('kad', (0, 0))); getattr(m, kim)(p); t1 = time.time(); r = k.cek(a[0] + '.exr'); r[:, :, 0] *= m.POZ.get(kim, 1); d[ad] = r.astype(np.float16); print('KARE', ad, 'kurma', round(t1 - t, 1), 'cizim', round(time.time() - t1, 1), flush=True)
np.savez(a[0], **d)
