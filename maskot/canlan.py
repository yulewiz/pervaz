# Her maskotun kısa tanıtım hareketi: el sallar, sonra kendine özgü işini yapar, başa döner. blender ... -P canlan.py -- cikti.npz pk ornek fps maskot
import sys, os, time, math, numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import kalip as k, maskotlar as m
from math import sin, cos, pi
SURE = 4.0
def g(a, b, t): x = min(1, max(0, (t - a) / (b - a))); return x * x * (3 - 2 * x)
def ara(a, b, c, d, t): return g(a, b, t) * (1 - g(c, d, t))
def yay(t, a, hiz=9, son=5): return 0 if t < a else math.exp(-(t - a) * son) * sin((t - a) * hiz * 2)
def poz(kim, t):
    n = sin(2 * pi * t / SURE * 2); el = ara(.25, .55, 1.45, 1.75, t); sal = sin((t - .5) * 2 * pi * 2.5); p = dict(t=2 * pi * t / SURE, eg=.02 * n + .06 * el * (1 + .4 * sal), sag=.35 + el * (1.95 + .30 * sal), sol=.35 + .05 * n, sagO=.25 + .1 * el); p['t'] = t
    kirp = lambda a: ara(a, a + .07, a + .10, a + .2, t); p['goz'] = 1 - max(kirp(1.72), kirp(3.72)) * .98
    o = ara(2.0, 2.3, 3.3, 3.65, t)
    if kim == 'pervane': kan = o * (.34 - .34 * cos((t - 2) * 2 * pi * 2.5)); h = ara(2.15, 2.6, 2.95, 3.4, t); p.update(kan=kan, z=6.2 * h + .5 * h * sin((t - 2) * 2 * pi * 2.5), sag=p['sag'] + 1.2 * o, sol=p['sol'] + 1.2 * o, gul=1 if 2.25 < t < 3.3 else 0)
    if kim == 'tuplu': u = ara(2.25, 2.5, 3.1, 3.22, t); p.update(sagO=.25 + .47 * el, sag=.35 + el * (1.6 + .22 * sal), uf=u, eg=p['eg'] + .13 * ara(1.95, 2.6, 3.08, 3.2, t) - .10 * yay(t, 3.12, 5, 5), sap=.25 * yay(t, 3.12, 9, 4) + .12 * yay(t, .5, 8, 3), goz=p['goz'] * (1 - .55 * ara(1.95, 2.2, 2.4, 2.6, t)))
    if kim == 'pati': p.update(sagO=.25 + .35 * el + .45 * o, sag=.35 + el * (1.7 + .28 * sal) + o * (1.55 + .35 * sin((t - 2.2) * 2 * pi * 2)), kuy=.9 * ara(2.3, 2.45, 2.65, 2.8, t) + .9 * ara(2.8, 2.95, 3.15, 3.35, t), yon=.34 * o, bakX=.9 * o, eg=p['eg'] + .08 * o, kul=.5 * ara(2.0, 2.15, 2.3, 2.5, t), gul=1 if 3.32 < t < 3.72 else 0)
    if kim == 'filiz': a = ara(2.05, 2.75, 3.35, 3.85, t); p.update(ac=.12 + .95 * a, gul=1 if 2.25 < t < 3.55 else 0, sag=p['sag'] + 2.0 * o + .15 * o * sin(t * 14), sol=p['sol'] + 2.0 * o - .15 * o * sin(t * 14), z=1.4 * abs(sin((t - 2.2) * 2 * pi * 1.4)) * o, sap=.12 * sin(t * 9) * o, isik=.85 + .35 * a)
    if kim == 'pof': kz = ara(1.95, 2.25, 3.0, 3.2, t); p.update(kiz=kz, yag=(t - 2.25) * .72 if 2.25 < t < 3.45 else -1, sag=p['sag'] + .25 * kz, sol=p['sol'] + .25 * kz, eg=p['eg'] + .03 * kz * sin(t * 40), gul=1 if 3.22 < t < 3.75 else 0, isik=1 + .5 * kz * (sin(t * 30) > 0))
    return p
if __name__ == '__main__':
    a = sys.argv[sys.argv.index('--') + 1:]; k.sahne(float(a[1]), int(a[2])); k.isiklar(); k.bpy.context.scene.render.use_persistent_data = False; kim = a[4]; n = round(SURE * float(a[3])); l = []; b = time.time()
    for i in range(n): k.temizle(); getattr(m, kim)({**m.DUR, **poz(kim, i / float(a[3]))}); r = k.cek(a[0] + '.exr'); r[:, :, 0] *= m.POZ.get(kim, 1); l.append(r.astype(np.float16))
    np.savez(a[0], k=np.stack(l)); print('KARE', kim, n, round((time.time() - b) / n, 2), 'sn/kare', flush=True)
