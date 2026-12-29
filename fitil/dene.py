# blender -b --factory-startup -P dene.py -- cikti.npz pk ornek '{"ad":{poz}}'
import sys, os, json, time, numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import model as m
a = sys.argv[sys.argv.index('--') + 1:]; m.sahne(float(a[1]), int(a[2])); f = m.Fitil(); d = {}
for ad, p in json.load(open(a[3], encoding='utf8')).items():
    t = time.time(); f.poz(p); d[ad] = m.cek(a[0] + '.exr').astype(np.float32); print('KARE', ad, round(time.time() - t, 2))
np.savez(a[0], **d)
