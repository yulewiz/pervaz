# Fırtına göğü: kat kat yumuşak bulut, ufukta soluk aydınlık, uzakta yağmur perdeleri; şimşekte içten aydınlanma.
# python bulut.py klasor pk  ->  gok.npy (h, w, 3 doğrusal renk) ve parla1..4.npy (yalnız eklenen ışık)
import sys, numpy as np
EN, BOY, UFUK = 2880, 100, 29.5
YILDIRIM = (-930, -330, 330, 930)
def T(t): return np.random.default_rng(t).random((256, 256)).astype(np.float32)
def g(x, y, t):
    a = T(t); xi, yi = np.floor(x).astype(int), np.floor(y).astype(int); fx, fy = x - xi, y - yi; fx, fy = [f ** 3 * (f * (f * 6 - 15) + 10) for f in (fx, fy)]; k = lambda i, j: a[(xi + i) & 255, (yi + j) & 255]
    return ((k(0, 0) * (1 - fx) + k(1, 0) * fx) * (1 - fy) + (k(0, 1) * (1 - fx) + k(1, 1) * fx) * fy) * 2 - 1
def fbm(x, y, t, n=6, kv=.5, kabarik=0):
    s, w, top = 0, 1., 0
    for i in range(n): q = g(x * 2.03 ** i + 7.7 * i, y * 2.03 ** i + 3.1 * i, t + i); s = s + w * (q if not kabarik else (1 - kabarik) * q + kabarik * (1 - 2.6 * np.abs(q))); top += w; w *= kv
    return s / top
yum = lambda a, b, x: (lambda t: t * t * (3 - 2 * t))(np.clip((x - a) / (b - a), 0, 1))
dg = lambda h: np.array([((c / 12.92) if c <= .04045 else ((c + .055) / 1.055) ** 2.4) for c in (int(h[i:i + 2], 16) / 255 for i in (1, 3, 5))], np.float32)
def kur(pk):
    w, h = round(EN * pk), round(BOY * pk); x = (np.arange(w) + .5) / pk - EN / 2; z = BOY - (np.arange(h) + .5) / pk - UFUK; X, Z = np.meshgrid(x, z); X, Z = X.astype(np.float32), Z.astype(np.float32); Zp = np.maximum(Z, .0)
    # tavan ufka doğru basıklaşır
    V = 26 * np.log1p(Zp / 9.); U = X
    def yogun(U, V):
        a = U + 26 * fbm(U / 95, V / 34, 11, 3); b = V + 9 * fbm(U / 70 + 4, V / 30, 17, 3)
        return .62 * fbm(a / 150, b / 30, 23, 4, .5) + .38 * fbm(a / 62, b / 17, 31, 6, .55, .75)
    f = yogun(U, V); isik = yogun(U + 7, V - 5); ince = yogun(U + 2.2, V - 1.8)
    kabart = np.clip((f - isik) * 1.5 + (f - ince) * 1.9, -1, 1)           # alttan ve soldan gelen soluk ışık
    alt = 5.5 + 6 * fbm(X / 260, 0 * X, 41, 2) + 9 * -f                     # bulut tabanı
    kapali = yum(-2.5, 9, Zp - alt)
    ufuk = dg('#8296ab') * np.exp(-Zp / 15)[..., None] + dg('#3c4a5b') * (1 - np.exp(-Zp / 15))[..., None]
    orta, koyu, acik = dg('#2b3644'), dg('#0b1018'), dg('#67788c')
    yuk = yum(2, 40, Zp)[..., None]; bc = orta * (1 - yuk) + dg('#161d28') * yuk; k = kabart[..., None]
    bc = np.where(k > 0, bc + (acik - bc) * np.clip(k, 0, 1) * (.85 - .45 * yuk), bc + (koyu - bc) * np.clip(-k * 1.25, 0, 1)); bc = bc * (1 - .45 * yum(.0, .5, f))[..., None]
    c = ufuk + (bc - ufuk) * kapali[..., None]
    # yağmur perdeleri: tabandan ufka eğik iner
    e = X + .55 * Zp; perde = yum(.12, .55, fbm(e / 120, 0 * X + 1, 61, 3)) * (.65 + .35 * fbm(e / 5, Zp / 90, 67, 3)) * yum(26, 6, Zp); c = c + (dg('#27323f') - c) * (.80 * perde)[..., None]
    p = []
    for i, x0 in enumerate(YILDIRIM):
        r2 = ((X - x0) / 62) ** 2 + ((Zp - 20) / 17) ** 2; r3 = ((X - x0) / 190) ** 2 + ((Zp - 26) / 30) ** 2; ic = np.exp(-r2) * 1.0 + np.exp(-r3) * .30
        doku = np.clip(.50 + 1.5 * f + 1.1 * kabart, .06, 1.7) * (.35 + .65 * kapali); ay = (ic * doku * (Z > 0))[..., None] * dg('#b9cdff'); p.append(ay.astype(np.float32) * .85)
    return c.astype(np.float32), p
if __name__ == '__main__':
    c, p = kur(float(sys.argv[2])); np.save(sys.argv[1] + '/gok.npy', c)
    for i, q in enumerate(p): np.save(sys.argv[1] + '/parla%d.npy' % (i + 1), q)
    np.save(sys.argv[1] + '/gp.npy', c + p[1])
