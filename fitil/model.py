# Fitil'in üç boyutlu modeli. Blender içinde çalışır, elle çizilmiş hiçbir şey yoktur.
# Ölçü birimi: boyu 31, yerde z=0. Kamera -Y'den bakar. Bütün parçalar aynı bükme işlevinden geçer,
# bu yüzden eğilince, ezilince, dönünce yüzü, kolları ve fitili birlikte ve yumuşakça uyar.
import bpy, math, numpy as np
from math import sin, cos, pi
from esya import Esyalar, TUT, CUBUK, BOYLU, EZILEN, donus, gozluk, migfer, siper

K = 0.1  # model birimi -> Blender birimi
DUR = dict(yon=0, eg=0, bk=0, q=0, bakX=0, bakY=0, goz=1, gul=0, ag=0, sag=.16, sol=.16, sagU=1, solU=1, sagO=0, solO=0,
           aX=0, aY=0, aE=0, bX=0, bY=0, bE=0, fit=.14, alev=1, dik=1, otur=0, tak=0, kv=0, bv=0, iv=1,
           var=1, by=1, ic=0, kul=0, kafa=0, g1=0, g2=0, g1y=0, g2y=0, alX=0, alY=0, yigin=0, toz=-1, duman=-1, silk=-1, yag=-1, dok=-1, ikX=0, ikY=0, ikE=0, t=0,
           # eşya: x, y klipteki yeri; ne/bs elindeki ve başındaki şey, n* elindekinin yeri, tuL/tuR elin ona yapışması, cis havadakiler, dum duman topları
           x=0, y=0, tur=0, ne='', nX=0, nY=-12, nZ=5, nE=0, nD=0, nK=0, nS=1, tuL=0, tuR=0, bs='', bsY=0, bsS=1, bsE=0, bsD=0, syf=-1, vis=1, lif=0, lifA=0, lifT=0, lifU=1, kap=1, amp=0, isn=0, biy=0, cis=(), dum=(),
           # boş kenar sahneleri: kamp ateşi (boyu, yatması, yeri), çubuktaki marşmelov (boyu, alevi, alevin yatması, yanığı), kıvılcımın yolu (0-1; kvN 0: kendi ışığından ateşe, 1: marşmelovdan kendi ışığına), ışığın yerine konan yıldız, gölgenin gözleri
           # kravat (boyu, sallanması, düğümün aşağıda duruşu), elin tuttuğu havadaki eşya (sol, sağ)
           kra=0, krE=0, krZ=0, tcL='', tcR='',
           ates=0, atE=0, atX=25, mms=0, mar=0, marE=0, yanik=0, kvA=0, kvN=0, yil=0, yilE=0, gg=0)

def yumusak(a, b, x):
    x = np.clip((x - a) / (b - a), 0, 1); return x * x * (3 - 2 * x)

# ---------- parçaların duruştaki noktaları ----------
def egri(nokta, n):
    """Noktalardan geçen yumuşak eğri (Catmull-Rom, merkezcil)."""
    P = np.array(nokta, float); P = np.vstack([2 * P[0] - P[1], P, 2 * P[-1] - P[-2]]); d = []
    for i in range(1, len(P) - 2):
        p0, p1, p2, p3 = P[i - 1:i + 3]; t = np.linspace(0, 1, n, endpoint=False)[:, None]
        d.append(.5 * ((2 * p1) + (-p0 + p2) * t + (2 * p0 - 5 * p1 + 4 * p2 - p3) * t ** 2 + (-p0 + 3 * p1 - 3 * p2 + p3) * t ** 3))
    return np.vstack(d + [P[-2:-1]])

YZ, YA, YB = 13.5, 8.3, 6.9  # yüz açıklığı: orta yükseklik, yarı en, yarı boy
def govde_yari(z):
    """z yüksekliğindeki yarıçap"""
    return np.interp(z, _PZ, _PR)
_P = egri([(8.9, 2.7), (10.2, 3.1), (10.85, 4.9), (10.95, 7.8), (10.65, 11.2), (10.1, 14.8), (8.95, 18.3), (6.7, 21.2), (3.9, 23.2), (1.8, 24.6), (1.05, 25.9), (.0, 26.3)], 14)
_i = np.argsort(_P[:, 1]); _PZ, _PR = _P[_i, 1], _P[_i, 0]

def izgara(nu, nv, kapali_u=True):
    y = []
    for j in range(nv - 1):
        for i in range(nu if kapali_u else nu - 1):
            a, b = j * nu + i, j * nu + (i + 1) % nu; y.append((a, b, b + nu, a + nu))
    return y

def oyuk(x, y, z):
    """Kukuletanın ağzı: içeri çöker, kenarı kalın bir dudak gibi kabarır. Dönen: dışa doğru itme miktarı"""
    e = np.sqrt((x / YA) ** 2 + ((z - YZ) / YB) ** 2); on = yumusak(0, -3, y)
    dudak = np.exp(-((e - 1.10) / .085) ** 2) * .62
    return on * (dudak - 2.3 * (1 - yumusak(.93, 1.06, e)))

def govde():
    nu, ic = 192, _P[::-1]
    alt = egri([(8.9, 2.7), (8.2, 3.1), (7.4, 4.4), (6, 5.2), (.01, 5.4)], 6)[1:]
    prof = np.vstack([_P[::-1], alt]); th = np.linspace(0, 2 * pi, nu, endpoint=False); v = []
    for r, z in prof:
        x, y = r * np.sin(th), -r * np.cos(th)
        # eteğin hafif dalgası, kumaş gibi dursun
        dal = yumusak(9, 3, z) * (.30 * np.sin(5 * th + .6) + .16 * np.sin(8 * th + 2)); rr = r + dal * (r > 7)
        x, y = rr * np.sin(th), -rr * np.cos(th)
        if z > 4: it = oyuk(x, y, np.full(nu, z)); x, y = x * (1 + it / max(r, 1)), y * (1 + it / max(r, 1)) * 1.0
        v.append(np.stack([x, y * .96, np.full(nu, z)], 1))
    return np.vstack(v), izgara(nu, len(prof))

def yuz():
    nu, nv = 72, 26; v = []
    for j in range(nv):
        e = 1.05 * j / (nv - 1) + 1e-3
        for i in range(nu):
            a = 2 * pi * i / nu; x, z = YA * e * sin(a), YZ + YB * e * cos(a)
            v.append((x, yuz_y(x, z), z))
    return np.array(v), izgara(nu, nv)
def yuz_y(x, z):
    """Yüzün o noktadaki derinliği: hafif bombeli"""
    e2 = (x / YA) ** 2 + ((z - YZ) / YB) ** 2
    r = float(govde_yari(z)); taban = -math.sqrt(max(r * r - x * x, 1)) * .96
    return taban + 1.05 - .55 * (1 - min(e2, 1))

def kure(a, b, c, nu=40, nv=24):
    v = []
    for j in range(nv):
        f = pi * (j + 1e-3) / (nv - 1 + 2e-3)
        for i in range(nu): t = 2 * pi * i / nu; v.append((a * sin(f) * sin(t), -b * sin(f) * cos(t), c * cos(f)))
    return np.array(v), izgara(nu, nv)

def boru(yol, r, nu=20):
    """Yol boyunca kalınlığı değişen boru, uçları kapalı"""
    yol = np.asarray(yol, float); n = len(yol); T = np.gradient(yol, axis=0); T /= np.linalg.norm(T, axis=1)[:, None] + 1e-9
    B = np.array([0, 1.0, 0]); v = []
    for i in range(n):
        N = np.cross(T[i], B); N /= np.linalg.norm(N) + 1e-9; M = np.cross(N, T[i])
        t = np.linspace(0, 2 * pi, nu, endpoint=False)[:, None]; v.append(yol[i] + r[i] * (np.cos(t) * N + np.sin(t) * M))
    return np.vstack(v), izgara(nu, n)

# ---------- bükme: gövdeyle birlikte her şey buradan geçer ----------
YAW = 0.92
def buk(v, p):
    v = np.array(v, float); z = np.clip(v[:, 2], 0, 40) / 26
    a = p['yon'] * YAW * (.72 + .28 * yumusak(.1, .8, z)); c, s = np.cos(a), np.sin(a)
    x, y = v[:, 0] * c - v[:, 1] * s, v[:, 0] * s + v[:, 1] * c
    q = p['q']; x, y = x * (1 + q * (1.35 - .6 * z)), y * (1 + q * (1.35 - .6 * z)); zz = v[:, 2] * (1 - q)
    # eğilme: tabanda az, tepede çok
    e = p['eg'] * .55 + (p['eg'] * .9 + p['bk']) * z * .5
    return np.stack([x * np.cos(e) + zz * np.sin(e), y, zz * np.cos(e) - x * np.sin(e)], 1)

# ---------- malzemeler ----------
def malzeme(ad, renk, puruz, maske, ss=0, sheen=0, kaplama=0, doku=0):
    m = bpy.data.materials.new(ad); m.use_nodes = True; n = m.node_tree.nodes; l = m.node_tree.links
    b = next(x for x in n if x.type == 'BSDF_PRINCIPLED'); g = b.inputs
    g['Base Color'].default_value = (renk, renk, renk, 1); g['Roughness'].default_value = puruz
    if ss: g['Subsurface Weight'].default_value = ss; g['Subsurface Radius'].default_value = (.22, .22, .22); g['Subsurface Scale'].default_value = .5
    if sheen: g['Sheen Weight'].default_value = sheen; g['Sheen Roughness'].default_value = .42; g['Sheen Tint'].default_value = (1, 1, 1, 1)
    if kaplama: g['Coat Weight'].default_value = kaplama; g['Coat Roughness'].default_value = .06
    if doku:
        t = n.new('ShaderNodeTexNoise'); t.inputs['Scale'].default_value = 26; t.inputs['Detail'].default_value = 5
        k = n.new('ShaderNodeTexCoord'); l.new(k.outputs['Object'], t.inputs['Vector'])
        u = n.new('ShaderNodeBump'); u.inputs['Strength'].default_value = doku; u.inputs['Distance'].default_value = .02
        l.new(t.outputs[0], u.inputs['Height']); l.new(u.outputs[0], g['Normal'])
    a = n.new('ShaderNodeOutputAOV'); a.aov_name = 'maske'; a.inputs['Value'].default_value = maske
    return m

def isikli(ad, guc, maske):
    m = bpy.data.materials.new(ad); m.use_nodes = True; n = m.node_tree.nodes; l = m.node_tree.links; n.clear()
    o = n.new('ShaderNodeOutputMaterial'); e = n.new('ShaderNodeEmission'); e.inputs['Strength'].default_value = guc; l.new(e.outputs[0], o.inputs[0])
    a = n.new('ShaderNodeOutputAOV'); a.aov_name = 'maske'; a.inputs['Value'].default_value = maske
    return m

def boyali(ad, guc):
    """Işığın renginde kumaş ve boya: alev ışığının kanalına yazılır, gölgesi yüzeyin yönünden gelir"""
    m = bpy.data.materials.new(ad); m.use_nodes = True; n = m.node_tree.nodes; l = m.node_tree.links; n.clear()
    o = n.new('ShaderNodeOutputMaterial'); e = n.new('ShaderNodeEmission'); g = n.new('ShaderNodeNewGeometry'); d = n.new('ShaderNodeVectorMath'); d.operation = 'DOT_PRODUCT'; d.inputs[1].default_value = (-.42, -.68, .60); l.new(g.outputs['Normal'], d.inputs[0])
    r = n.new('ShaderNodeMapRange'); r.interpolation_type = 'SMOOTHSTEP'; r.inputs[1].default_value = -.55; r.inputs[2].default_value = 1.0; r.inputs[3].default_value = .12; r.inputs[4].default_value = 1.0; l.new(d.outputs['Value'], r.inputs[0])
    a = n.new('ShaderNodeAmbientOcclusion'); a.inputs['Distance'].default_value = .5; a.samples = 8; c = n.new('ShaderNodeMath'); c.operation = 'MULTIPLY'; l.new(r.outputs[0], c.inputs[0]); l.new(a.outputs['AO'], c.inputs[1]); k = n.new('ShaderNodeMath'); k.operation = 'MULTIPLY'; l.new(c.outputs[0], k.inputs[0]); k.inputs[1].default_value = guc
    l.new(k.outputs[0], e.inputs['Strength']); l.new(e.outputs[0], o.inputs[0]); return m

def alev_malzeme():
    m = bpy.data.materials.new('alev'); m.use_nodes = True; n = m.node_tree.nodes; l = m.node_tree.links; n.clear()
    o = n.new('ShaderNodeOutputMaterial'); e = n.new('ShaderNodeEmission'); w = n.new('ShaderNodeLayerWeight'); w.inputs['Blend'].default_value = .42
    r = n.new('ShaderNodeMapRange'); l.new(w.outputs['Facing'], r.inputs[0]); r.inputs[1].default_value = .1; r.inputs[2].default_value = .95; r.inputs[3].default_value = 1.35; r.inputs[4].default_value = .5
    l.new(r.outputs[0], e.inputs['Strength']); l.new(e.outputs[0], o.inputs[0])
    a = n.new('ShaderNodeOutputAOV'); a.aov_name = 'maske'; a.inputs['Value'].default_value = 0
    return m

def camli(ad='cam', ic=.05, kenar=.92, guc=.85):
    """Ampulün camı: ortası saydam, kenarı parlak; yanarken içi de dolar"""
    m = bpy.data.materials.new(ad); m.use_nodes = True; n = m.node_tree.nodes; l = m.node_tree.links; n.clear()
    o = n.new('ShaderNodeOutputMaterial'); k = n.new('ShaderNodeMixShader'); s = n.new('ShaderNodeBsdfTransparent'); b = n.new('ShaderNodeEmission'); b.inputs['Strength'].default_value = guc
    w = n.new('ShaderNodeLayerWeight'); w.inputs['Blend'].default_value = .5; g = n.new('ShaderNodeMath'); g.operation = 'POWER'; l.new(w.outputs['Facing'], g.inputs[0]); g.inputs[1].default_value = 3.0
    r = n.new('ShaderNodeMapRange'); l.new(g.outputs[0], r.inputs[0]); r.inputs[3].default_value = ic; r.inputs[4].default_value = kenar; l.new(r.outputs[0], k.inputs[0]); l.new(s.outputs[0], k.inputs[1]); l.new(b.outputs[0], k.inputs[2])
    p = n.new('ShaderNodeBsdfGlossy'); p.inputs['Roughness'].default_value = .12; t = n.new('ShaderNodeMixShader'); t.inputs[0].default_value = .10; l.new(k.outputs[0], t.inputs[1]); l.new(p.outputs[0], t.inputs[2]); l.new(t.outputs[0], o.inputs[0]); return m

def dumanli():
    """Kenara doğru saydamlaşan yumuşak bulut; her topun yoğunluğu noktalarında yazılıdır"""
    m = bpy.data.materials.new('duman'); m.use_nodes = True; n = m.node_tree.nodes; l = m.node_tree.links; n.clear()
    o = n.new('ShaderNodeOutputMaterial'); k = n.new('ShaderNodeMixShader'); s = n.new('ShaderNodeBsdfTransparent'); b = n.new('ShaderNodeBsdfDiffuse'); b.inputs[0].default_value = (.38, .38, .38, 1)
    w = n.new('ShaderNodeLayerWeight'); w.inputs['Blend'].default_value = .5; r = n.new('ShaderNodeMapRange'); r.interpolation_type = 'SMOOTHERSTEP'; l.new(w.outputs['Facing'], r.inputs[0]); r.inputs[1].default_value = .95; r.inputs[2].default_value = .12; r.inputs[3].default_value = 0; r.inputs[4].default_value = 1
    a = n.new('ShaderNodeAttribute'); a.attribute_name = 'yog'; c = n.new('ShaderNodeMath'); c.operation = 'MULTIPLY'; g = n.new('ShaderNodeMath'); g.operation = 'POWER'; l.new(r.outputs[0], g.inputs[0]); g.inputs[1].default_value = 2.2; l.new(g.outputs[0], c.inputs[0]); l.new(a.outputs['Fac'], c.inputs[1])
    l.new(c.outputs[0], k.inputs[0]); l.new(s.outputs[0], k.inputs[1]); l.new(b.outputs[0], k.inputs[2]); l.new(k.outputs[0], o.inputs[0]); return m

# ---------- kül, duman ----------
_z = np.random.default_rng(7); NZ, ND = 90, 26
def _yirmi():
    f = (1 + 5 ** .5) / 2; v = np.array([(-1, f, 0), (1, f, 0), (-1, -f, 0), (1, -f, 0), (0, -1, f), (0, 1, f), (0, -1, -f), (0, 1, -f), (f, 0, -1), (f, 0, 1), (-f, 0, -1), (-f, 0, 1)], float) / math.sqrt(1 + f * f)
    return v, [(0, 11, 5), (0, 5, 1), (0, 1, 7), (0, 7, 10), (0, 10, 11), (1, 5, 9), (5, 11, 4), (11, 10, 2), (10, 7, 6), (7, 1, 8), (3, 9, 4), (3, 4, 2), (3, 2, 6), (3, 6, 8), (3, 8, 9), (4, 9, 5), (2, 4, 11), (6, 2, 10), (8, 6, 7), (9, 8, 1)]
Z = {k: _z.random(NZ) for k in 'abcdefg'}  # her zerrenin değişmez rastgele sayıları
def _don3(n):
    q = _z.normal(size=(n, 4)); q /= np.linalg.norm(q, axis=1)[:, None]; w, x, y, z = q.T
    return np.stack([np.stack([1 - 2 * (y * y + z * z), 2 * (x * y - z * w), 2 * (x * z + y * w)], 1), np.stack([2 * (x * y + z * w), 1 - 2 * (x * x + z * z), 2 * (y * z - x * w)], 1), np.stack([2 * (x * z - y * w), 2 * (y * z + x * w), 1 - 2 * (x * x + y * y)], 1)], 1)
def cogalt(v, y, n):
    v = np.asarray(v); return np.vstack([v] * n), [tuple(i + k * len(v) for i in f) for k in range(n) for f in y]
def tumsek(nu=96, nv=40):
    """Kül tümseği: yarıçapı 1, boyu 1"""
    v = []
    for j in range(nv):
        r = (j / (nv - 1)) ** .8 + 1e-3
        for i in range(nu):
            a = 2 * pi * i / nu; x, y = r * cos(a), r * sin(a); kab = .08 * sin(5 * x + 2) * cos(6 * y + 1) + .035 * sin(13 * x + 4 * y) + .02 * cos(17 * y - 6 * x + 1) + .012 * sin(29 * x + 23 * y)
            v.append((x * (1 + .07 * sin(3 * a + 1) + .04 * sin(7 * a)), y, max(0, max(0, 1 - r ** 1.7) ** 1.15 * (1 + kab * 1.5) + kab * .5 * (1 - r))))
    return np.array(v), izgara(nu, nv)
def kepce():
    """Kukuletanın tepesine biriken kül: gövdenin üst bölümü, kalınlığı sonradan verilir"""
    nu = 160; prof = [(r, z) for r, z in egri([(10.4, 13.5), (9.2, 17.6), (7.6, 20.2), (5.2, 22.4), (3.0, 23.8), (1.5, 25.1), (.01, 25.6)], 10)]; th = np.linspace(0, 2 * pi, nu, endpoint=False)
    return np.vstack([np.stack([r * np.sin(th), -r * np.cos(th), np.full(nu, z)], 1) for r, z in prof]), izgara(nu, len(prof))

class Fitil:
    # maskottan maskota değişenler: kulaklığın boyu ve orta yüksekliği, ampulün yeri, eşyaların öne uzaklığı, bıyığın yeri ve boyu, külden bakan gözler (bebeğin boyu ve kayması), külün tepesindeki ışık
    BAS, AMP, ON, BIY, BEBEK = (1, 1, 1, 14), (0, -.2, 25.0), 1, (10.35, 1), ((.95, .5, 1.25), (-.15, .15))
    # kravatın düğümü (x, y, z, boy) ve berenin yeri (x, y, z, boy, yatıklık)
    KRA, BERE = (0, -11.6, 6.6, .78), (-5.0, -1.2, 19.6, .92, -.42); yuz_y = staticmethod(yuz_y)
    def __init__(self):
        M = self.M = dict(kumas=malzeme('kumas', .05, .8, 0, sheen=.32, doku=.1), dudak=malzeme('kol', .06, .8, 0, sheen=.34, doku=.1), yuz=malzeme('yuz', .86, .5, 1, ss=.4), el=malzeme('el', .80, .55, 1, ss=.3),
                          bot=malzeme('bot', .44, .5, 1), goz=malzeme('goz', .004, .12, 1, kaplama=1), goz2=malzeme('goz2', .006, .7, 1), agiz=malzeme('agiz', .012, .5, 1), dil=malzeme('dil', .30, .5, 1), ip=malzeme('ip', .045, .9, 0), alev=alev_malzeme(), par=isikli('par', 1.0, 1),
                          kul=malzeme('kul', .34, .95, 1, doku=.5), zerre=malzeme('zerre', .50, .9, 1), duman=dumanli(),
                          acik=malzeme('acik', .60, .34, 1, kaplama=.5), orta=malzeme('orta', .17, .5, 1), kizar=malzeme('kizar', .30, .6, 1), koyu=malzeme('koyu', .010, .32, 1, kaplama=.4), kagit=malzeme('kagit', .84, .7, 1), ekran=isikli('ekran', 2.6, 1), cam=camli(), camyan=camli('camyan', .52, .97, 1.15), ak=malzeme('ak', .86, .36, 1, kaplama=.4), isin=isikli('isin', 1.25, 1), boya=boyali('boya', .95), boyak=boyali('boyak', 0.589))
        self.o, self.taban = {}, {}
        self.koy('govde', *govde(), 'kumas'); self.koy('yuz', *yuz(), 'yuz')
        for k in 'ab':
            self.koy('goz' + k, *kure(1, 1, 1), 'goz'); self.koy('par' + k, *kure(1, 1, 1, 20, 12), 'par'); self.koy('pir' + k, *kure(1, 1, 1, 16, 10), 'par'); self.koy('kapali' + k, *boru(np.zeros((13, 3)) + np.arange(13)[:, None], np.ones(13), 12), 'goz')
            self.koy('kol' + k, *boru(np.zeros((16, 3)) + np.arange(16)[:, None], np.ones(16)), 'dudak'); self.koy('el' + k, *kure(1, 1, 1), 'el'); self.koy('par2' + k, *kure(1, 1, 1, 20, 12), 'el'); self.koy('bot' + k, *kure(1, 1, 1, 44, 26), 'bot')
        self.koy('agiz', *kure(1, 1, 1), 'agiz'); self.koy('dil', *kure(1, 1, 1), 'dil')
        self.koy('ip', *boru(np.zeros((9, 3)) + np.arange(9)[:, None], np.ones(9), 12), 'ip'); self.koy('alev', *kure(1, 1, 1, 36, 40), 'alev')
        self.o['alev'].lightgroup = 'alev'
        for k in ('para', 'parb', 'pira', 'pirb'): self.o[k].lightgroup = 'ana'; self.o[k].visible_diffuse = self.o[k].visible_glossy = False
        self.o['alev'].visible_diffuse = False; self.o['alev'].visible_shadow = False
        t, ty = tumsek(); self.koy('kul', t, ty, 'kul'); self.koy('yig', t, ty, 'kul'); self.koy('kepce', *kepce(), 'kul')
        for k in 'ab': self.koy('ak' + k, *kure(1, 1, 1), 'yuz'); self.koy('bebek' + k, *kure(1, 1, 1), 'goz')
        self.zv, zy = _yirmi(); self.zd = np.einsum('nij,mj->nmi', _don3(NZ), self.zv * [1, .45, .75]); self.koy('zerre', *cogalt(self.zv, zy, NZ), 'zerre'); self.kv, ky = kure(1, 1, 1, 24, 14); self.koy('duman', *cogalt(self.kv, ky, ND), 'duman')
        self.o['duman'].data.attributes.new('yog', 'FLOAT', 'POINT'); self.o['duman'].visible_shadow = False
        self.E = Esyalar(M, K)
        for k in ('kulaklik', 'mikrofon', 'bere'):
            o = bpy.data.objects.new('bs' + k, self.E.ag[k].copy()); bpy.context.collection.objects.link(o); self.o['bs' + k] = o; self.taban['bs' + k] = self.E.P[k]; o.lightgroup = 'alev' if k == 'bere' else 'ana'
        self.gozlugu_kur(); self.migfer_kur()
        self.koy('lif', *boru(np.stack([np.arange(26.), np.zeros(26), np.arange(26.)], 1), np.ones(26), 14), 'isin'); o = self.o['lif']; o.lightgroup = 'alev'; o.visible_diffuse = o.visible_shadow = o.visible_glossy = False; self.agz = np.zeros(3)
        for k in 'ab': self.koy('biyik' + k, *boru(np.zeros((18, 3)) + np.arange(18)[:, None], np.ones(18), 12), 'agiz')
        for ad, kay in (('yil', 'yildiz'), ('kiv', 'dil')): self.koy(ad, self.E.P[kay], [tuple(f.vertices) for f in self.E.ag[kay].polygons], 'alev'); b = self.o[ad]; b.lightgroup = 'alev'; b.visible_diffuse = b.visible_shadow = False
        self.marsuc = None; self.isk = None
        self.tur = 0; self.tak = 0; self.by = 1; self.ic = 0; self.govdem = ['govde', 'yuz', 'ip', 'agiz', 'dil'] + [a + b for a in ('goz', 'par', 'pir', 'kapali', 'kol', 'el', 'par2', 'bot') for b in 'ab']; self.isiklar()

    GZL = (3.45, YZ - .55, 3.05, 0) # gözlüğün gözleri: yanı, yüksekliği, halkası, açık renkli mi
    # miğferin yeri (x, y, z), boyu, en ve boy çarpanı, siperin boyu, tüyünün yattığı yan (0: yok)
    MIG = (0, .2, 18.6, .92, 1, .84, 1.42, 0); SIP = .42 # siperin alta doğru öne açılması
    
    def parcali(self, ad, l):
        v, y, s, m, n = [], [], [], [], 0
        for pv, py, ps, pm in l: v.append(pv); y += [tuple(i + n for i in f) for f in py]; s += ps; m += pm if isinstance(pm, list) else [pm] * len(py); n += len(pv)
        self.koy(ad, np.vstack(v), y, 'ak'); me = self.o[ad].data; ms = sorted(set(m)); me.materials.clear()
        for a in ms: me.materials.append(self.M[a])
        me.polygons.foreach_set('material_index', [ms.index(a) for a in m]); me.polygons.foreach_set('use_smooth', s); me.update(); self.o[ad].lightgroup = 'alev'
    def migfer_kur(self): self.parcali('bsmigfer', migfer(self.MIG[7])); self.parcali('bssiper', siper())
    def migferi(self, p, B, kal):
        v = p['bs'] == 'migfer'; self.goster('bsmigfer', v); self.goster('bssiper', v)
        if not v: return
        x, y, z, b, en, bz, vz, _ = self.MIG; R = donus(p['bsE']).T; f = lambda q: B(q * [b * en, b, b * bz] @ R * p['bsS'] + [x, y, z + p['bsY']]) + kal; self.yaz('bsmigfer', f(self.taban['bsmigfer']))
        q = (self.taban['bssiper'] - [0, 0, 1]) * [1, 1, vz]; q[:, 1] -= getattr(self, 'SIP', 0) * np.clip(-q[:, 2], 0, 99) * np.clip(-q[:, 1] / 9, 0, 1); a = 1.22 * p['vis']; c, s = cos(a), sin(a); self.yaz('bssiper', f(np.stack([q[:, 0], q[:, 1] * c + q[:, 2] * s, q[:, 2] * c - q[:, 1] * s + 1], 1)))
    def gozlugu_kur(self):
        gx, gz, r, acik = self.GZL; v, y, m, n = [], [], [], 0
        for pv, py, ps, pm in gozluk(gx, r, acik): v.append(pv); y += [tuple(i + n for i in f) for f in py]; m += [pm] * len(py); n += len(pv)
        self.koy('bsgozluk', np.vstack(v), y, m[0]); me = self.o['bsgozluk'].data; ms = sorted(set(m)); me.materials.clear()
        for a in ms: me.materials.append(self.M[a])
        me.polygons.foreach_set('material_index', [ms.index(a) for a in m]); me.update(); self.o['bsgozluk'].lightgroup = 'ana'
    def gozluk_y(self): return yuz_y(self.GZL[0], self.GZL[1]) - 1.5
    def koy(self, ad, v, y, m):
        me = bpy.data.meshes.new(ad); me.from_pydata([tuple(p) for p in v], [], y); me.materials.append(self.M[m])
        me.polygons.foreach_set('use_smooth', [True] * len(me.polygons)); o = bpy.data.objects.new(ad, me); bpy.context.collection.objects.link(o); self.o[ad] = o; self.taban[ad] = np.array(v, float)
    def don(self, v):
        """Takla: bütün parçalar gövdenin ortasından döner"""
        v = np.array(v, float); c, s = cos(self.tak), sin(self.tak)
        if self.tur: a, b = cos(self.tur), sin(self.tur); v[..., 0], v[..., 1] = v[..., 0] * a - v[..., 1] * b, v[..., 0] * b + v[..., 1] * a
        x, z = v[..., 0].copy(), v[..., 2] - 16
        v[..., 0], v[..., 2] = x * c + z * s, z * c - x * s + 16; return v
    def yer(self, v): return np.asarray(v) * self.by + [0, 0, self.ic]
    def yaz(self, ad, v, duz=False):
        if (self.tak or self.tur) and not duz: v = self.don(v)
        if not duz: v = self.yer(v)
        me = self.o[ad].data; me.vertices.foreach_set('co', (np.asarray(v) * K).astype(np.float32).ravel()); me.update()
    def goster(self, ad, a): self.o[ad].hide_render = not a

    def isik(self, ad, tur, yer, guc, boy, hedef=(0, 0, 1.3), grup='ana'):
        d = bpy.data.lights.new(ad, tur); d.energy = guc; o = bpy.data.objects.new(ad, d); bpy.context.collection.objects.link(o); o.location = yer
        if ad != 'ana': o.visible_glossy = False
        if tur == 'AREA': d.shape = 'DISK'; d.size = boy
        else: d.shadow_soft_size = boy
        from mathutils import Vector
        o.rotation_euler = (Vector(hedef) - Vector(yer)).to_track_quat('-Z', 'Y').to_euler(); o.lightgroup = grup; return o
    def isiklar(self):
        self.isik('ana', 'AREA', (-3.0, -4.6, 5.4), 330, 2.2)
        self.isik('dolgu', 'AREA', (4.4, -4.4, 1.0), 46, 3.5)
        self.isik('kenarS', 'AREA', (-4.0, 2.6, 2.5), 560, 1.2)
        self.isik('kenarR', 'AREA', (4.0, 2.4, 2.8), 760, 1.2)
        self.al = self.isik('alevisik', 'POINT', (0, 0, 3), 26, .22, grup='alev'); self.al2 = self.isik('alevon', 'POINT', (0, -.9, 3), 5, .3, grup='alev'); self.al3 = self.isik('atesisik', 'POINT', (2.5, -.9, .8), 0, .35, grup='alev')

    def poz(self, P):
        p = {**DUR, **P}; B = lambda v: buk(v, p); self.tak, self.tur, self.by, self.ic = p['tak'], p['tur'], p['by'], p['ic']
        kal = np.array([0, 0, p['otur'] * -1.4])
        self.yaz('govde', B(self.taban['govde']) + kal); self.yaz('yuz', B(self.taban['yuz']) + kal)
        # gözler: bakışla yüzün üstünde kayar
        kapali = p['goz'] < .18 or p['gul'] > .5
        for k, s in (('a', -1), ('b', 1)):
            gx, gz = s * 3.45 + p['bakX'] * .95, YZ - .55 + p['bakY'] * -.95
            gy = yuz_y(gx, gz); g = max(p['goz'], .18)
            self.goster('goz' + k, not kapali); self.goster('par' + k, not kapali and p['goz'] > .45); self.goster('kapali' + k, kapali); self.goster('pir' + k, False)
            if not kapali:
                self.yaz('goz' + k, B(self.taban['goz' + k] * [1.98, .66, 2.95 * min(g, 1.1)] + [gx, gy + .05, gz]) + kal)
                self.yaz('par' + k, B(self.taban['par' + k] * [.72, .2, .78 * min(1, g)] + [gx - .55, gy - .6, gz + 1.15 * g]) + kal); self.goster('pir' + k, not kapali and p['goz'] > .6); self.yaz('pir' + k, B(self.taban['pir' + k] * [.34, .15, .36] + [gx + .62, gy - .56, gz - 1.25 * g]) + kal)
            else:
                u = np.linspace(-1, 1, 13); yuk = 1.75 if p['gul'] > .5 else -.8
                yol = np.stack([gx + u * 1.95, 0 * u, gz - .5 + yuk * (1 - u * u) - (yuk * .3)], 1); yol[:, 1] = [yuz_y(a, c) - .12 for a, _, c in yol]
                r = .56 * np.sqrt(np.clip(1.04 - u ** 2, .02, 1)) ** .6; v, _ = boru(yol, r, 12); self.yaz('kapali' + k, B(v) + kal)
        # ağız
        a = p['ag']; self.goster('agiz', a > .06); self.goster('dil', a > .45)
        if a > .06:
            mx, mz = p['bakX'] * .8, YZ - 3.5 - 1.2 * a; my = yuz_y(mx, mz); v = self.taban['agiz'] * [.75 + 1.65 * a, .5, 1.9 * a + .25]; v[:, 2] = np.where(v[:, 2] > 0, v[:, 2] * .34, v[:, 2])
            self.yaz('agiz', B(v + [mx, my + .1, mz + .7 * a]) + kal)
            self.yaz('dil', B(self.taban['dil'] * [1.15 * a, .32, .62 * a] + [mx, my - .22, mz - .75 * a]) + kal)
        el = self.elindeki(p, kal, B)
        # kollar: omuz gövdeyle gider, el ekran düzleminde sallanır. O: öne uzanma
        for k, s, ac, u, one in (('a', -1, p['sol'], p['solU'], p['solO']), ('b', 1, p['sag'], p['sagU'], p['sagO'])):
            om = B(np.array([[s * 9.0, -2.6, 11.4]]))[0] + kal; L = 6.6 * u; c1 = p['eg'] * .5
            yn = np.array([s * sin(ac) * cos(c1), 0, -cos(ac)]); one_ = min(.95, .30 + one); yn = yn * math.sqrt(1 - one_ ** 2) + np.array([0, -one_, 0]); uc = om + yn * L
            w = p['tuL'] if s < 0 else p['tuR']
            if w > 0 and el is not None: # eli eşyanın tutulacak yerine gider
                h = el[0 if s < 0 else 1]; yon_ = h - om; uc = uc + (h - yon_ / (np.linalg.norm(yon_) + 1e-6) * 1.5 - uc) * w
            sark = np.array([s * .9, -.25, -.55]) * (1 - .4 * abs(sin(ac))); orta = (om + uc) / 2 + sark
            if w > 0 and p['tcL' if s < 0 else 'tcR']: orta = orta + self.altan(w, s, uc)
            if w > 0 and s < 0 and p['tcL'] == 'nokta': orta = orta + np.array([-14, 0, 2]) * w # ışığını örten kolun dirseği
            w = np.linspace(0, 1, 16)[:, None]; yol = (1 - w) ** 2 * om + 2 * w * (1 - w) * orta + w ** 2 * uc; w = w[:, 0]
            r = 1.65 + .2 * np.sin(w * pi) + .62 * yumusak(.45, .95, w); r[-1] *= .8; v, _ = boru(yol, r); self.yaz('kol' + k, v)
            y2 = uc - yol[-3]; y2 /= np.linalg.norm(y2); x2 = np.cross([0, 1.0, 0], y2); x2 /= np.linalg.norm(x2) + 1e-9; R = np.stack([x2, np.cross(y2, x2), y2])
            setattr(self, 'el' + k, uc + y2 * 1.25); v = self.taban['el' + k].copy(); v[:, 2] = -v[:, 2]; v = v * [2.0, 1.65, 2.3]; v[:, 0] *= 1 + .10 * v[:, 2] / 2.35; self.yaz('el' + k, v @ R + uc + y2 * 1.25)
            ic = 1 if (x2[0] * -s) > 0 or abs(x2[0]) < .2 and x2[2] > 0 else -1; self.yaz('par2' + k, self.taban['par2' + k] * [.95, .9, 1.25] @ R + uc + y2 * .95 + x2 * ic * 1.75 + np.array([0, -.5, 0]))
        # botlar
        yw = p['yon'] * YAW * .8
        for k, s, x, y, e in (('a', -1, p['aX'], p['aY'], p['aE']), ('b', 1, p['bX'], p['bY'], p['bE'])):
            v = self.taban['bot' + k] * [3.0, 4.1, 2.35]; v[:, 1] -= 1.9; v[:, 2] = np.where(v[:, 2] < 0, v[:, 2] * .6, v[:, 2]); v[:, 2] += 1.41
            # otururken taban öne döner; ayakta ile oturma arası kesintisizdir
            o = p['otur']; v = v * (1 - o * np.array([.08, .08, .12]))
            if o > 0: c, d = cos(-.95 * o), sin(-.95 * o); v = np.stack([v[:, 0], v[:, 1] * c - v[:, 2] * d, v[:, 1] * d + v[:, 2] * c], 1); v[:, 2] -= v[:, 2].min(); v[:, 1] -= 8.6 * o
            a = yw + s * .22 * (1 - o); c, d = cos(a), sin(a); v[:, 0] += s * 4.9 * o; v = np.stack([v[:, 0] * c - v[:, 1] * d, v[:, 0] * d + v[:, 1] * c, v[:, 2]], 1)
            b = e * (1 - o); c, d = cos(b), sin(b); v = np.stack([v[:, 0] * c + v[:, 2] * d, v[:, 1], v[:, 2] * c - v[:, 0] * d], 1)
            c, d = cos(yw), sin(yw); self.yaz('bot' + k, v + [(s * 4.6 * c + x) * (1 - o), (s * 4.6 * d - .6) * (1 - o), y + o * (.15 + max(0, e) * 1.8)])
        # fitil ve alev
        uz = 3.3 * p['dik']; w = np.linspace(0, 1, 9); fa = p['fit'] * w
        ad = np.stack([np.cumsum(np.sin(fa)) * uz / 9, 0 * w, 25.3 + np.cumsum(np.cos(fa)) * uz / 9], 1); ad = np.vstack([[0, 0, 24.9], ad[1:]]); g = B(ad) + kal
        v, _ = boru(g, np.linspace(.95, .62, 9), 12); self.yaz('ip', v); tepe = g[-1]; e = p['fit'] * 1.35 + p['eg']; a = p['alev']
        v = self.taban['alev'].copy(); h = (1 - v[:, 2]) / 2  # 0 tepe, 1 dip
        r = np.sqrt(np.clip(v[:, 0] ** 2 + v[:, 1] ** 2, 1e-9, None)); prof = 4.35 * (h ** 1.25) * np.sqrt(np.clip(1 - h ** 3.6, 0, 1)); x, y = v[:, 0] / r * prof, v[:, 1] / r * prof; z = (1 - h) * 8.4 - .9
        kiv = (1 - h) ** 1.5; x = x + kiv * p['kv'] * 1.15 + .4 * p['kv'] * np.sin((1 - h) * 3); z = z * (1 + p['bv'])
        # büyüdükçe uzar ve dalgalanır
        cos_ = max(0, a - 1.15); u = 1 - h; x = x + cos_ * .85 * u ** 1.3 * np.sin(u * 4.6 - p['t'] * 21) + cos_ * .35 * u ** 1.5 * np.sin(u * 8.5 - p['t'] * 33 + 1); x = x * (1 + cos_ * .10 * np.sin(u * 7 - p['t'] * 27)); z = z * (1 + .06 * cos_ * sin(p['t'] * 19))
        en_, boy_ = (a if a < 1.15 else 1.15 + (a - 1.15) * .80), a
        x, y, z = x * en_, y * en_, z * boy_; e2 = e * (.75 + .5 * (1 - h))
        # gövde yokken köz külün tepesindedir
        dip = self.yer(self.don(tepe + [0, 0, .2])) + [p['alX'], 0, p['alY']] if p['var'] else np.array([.3, -2.2, 8.6 * p['kul'] + .3]); e2 = e2 + (self.tak if p['var'] else 0)
        self.goster('alev', a > .015); self.yaz('alev', np.stack([x * np.cos(e2) + z * np.sin(e2), y, z * np.cos(e2) - x * np.sin(e2)], 1) + dip, True)
        e3 = e + (self.tak if p['var'] else 0); yer = dip + np.array([sin(e3) * 3 * a, 0, cos(e3) * 3 * a]); ti = p['iv']; g2 = min(a, 1 + (a - 1) * .45) if a > 1 else a
        self.al.location = yer * K; self.al2.location = (yer + [0, -11, -1]) * K; self.al.data.energy = 120 * g2 * ti; self.al2.data.energy = 14 * g2 * ti
        if not p['var']:
            for k in self.govdem: self.goster(k, False)
        else:
            for k in ('govde', 'yuz', 'ip', 'kola', 'kolb', 'ela', 'elb', 'par2a', 'par2b', 'bota', 'botb'): self.goster(k, True)
        self.isk = yer + [0, -.6, 1.2 * a]; self.kuller(p, kal, B); self.sahnesi(p)

    def elindeki(self, p, kal, B):
        """Başındaki, elindeki ve havadaki eşyaları yerine koyar; ellerin tutacağı iki noktayı verir"""
        E = self.E; E.basla()
        for k in ('kulaklik', 'mikrofon'):
            v = p['bs'] == k; self.goster('bs' + k, v)
            if v: c, s = cos(p['bsE']), sin(p['bsE']); q = (self.taban['bs' + k] - [0, 0, 14]) * self.BAS[:3] * p['bsS']; q = np.stack([q[:, 0] * c + q[:, 2] * s, q[:, 1], q[:, 2] * c - q[:, 0] * s], 1); self.yaz('bs' + k, B(q + [0, 0, self.BAS[3] + p['bsY']]) + kal)
        v = p['bs'] == 'bere'; self.goster('bsbere', v)
        if v: bx, by, bz, bb, be = self.BERE; self.yaz('bsbere', B(self.taban['bsbere'] @ donus(be + p['bsE']).T * bb * p['bsS'] + [bx, by, bz + p['bsY']]) + kal)
        v = p['bs'] == 'gozluk'; self.goster('bsgozluk', v)
        if v: self.yaz('bsgozluk', B(self.taban['bsgozluk'] @ donus(p['bsE']).T * p['bsS'] + [getattr(self, 'YX', 0) + p['bakX'] * .3, self.gozluk_y() * (1 - p['bsD']) + (p['nY'] * self.ON - 2.6) * p['bsD'], self.GZL[1] + p['bsY']]) + kal) # bsD: elindekinin önünde
        self.migferi(p, B, kal)
        def cerceve(a): # gövdenin o noktadaki yeri ve eksenleri: eşya bükülmez, onunla döner
            q = B(np.array([a, a + [.5, 0, 0], a + [0, 0, .5]])) + kal; q = self.yer(self.don(q)); x = q[1] - q[0]; x /= np.linalg.norm(x); z = q[2] - q[0]; z = z - x * (z @ x); z /= np.linalg.norm(z); return q[0], np.stack([x, np.cross(z, x), z], 1)
        def icten(q): # el gövdenin kendi ölçüsünde aranır: takla ve dönüş sonradan eklenir
            c, s_ = cos(self.tak), sin(self.tak); q = q - [0, 0, 16]; x = q[:, 0] * c - q[:, 2] * s_; z = q[:, 2] * c + q[:, 0] * s_; a, b = cos(-self.tur), sin(-self.tur); y = q[:, 1]; return np.stack([x * a - y * b, x * b + y * a, z + 16], 1)
        el = None
        if p['ne'] and p['nS'] > .02:
            o, R = cerceve(np.array([p['nX'], p['nY'] * self.ON, p['nZ']], float)); R = R @ donus(p['nE'], p['nD'], p['nK']); s = p['nS']; tut = np.array(TUT[p['ne']], float) * s @ R.T + o
            if p['ne'] == 'dizustu':
                E.koy('klavye', o, R, s); E.koy('kapak', o + R @ np.array([0, -5.4, .55]) * s, R @ donus(0, 0, -pi / 2 + p['kap'] * (pi / 2 + .24)), s)
            else: E.koy(p['ne'], o, R, s)
            if p['ne'] == 'kitap' and 0 <= p['syf'] <= 1: a = pi * p['syf']; ca, sa = cos(a), sin(a); g = .60 + .40 * abs(ca); Q = donus(p['nE'] + .42 * ca * (1 - .3 * sa), 0, p['nK'] * (1 - .75 * sa)); E.koy('sayfa', o + np.array([4.1 * ca, 4.8, 5.9 * sa + .9]) * s - Q @ np.array([4.45 * g, 0, 0]) * s, Q * [g, 1, 1], s) # sayfa kitabın üstünden yay çizerek geçer, hep okunur kalır
            if p['ne'] == 'cubuk':
                uc = self.marsuc = o + R @ np.array([CUBUK, 0, 0]) * s
                if p['mms'] > .02: E.koy('marsK' if p['yanik'] > .5 else 'mars', uc, R, p['mms'])
                if p['mar'] > .02:
                    for i, (x, z, b) in enumerate(((-2.0, 1.2, .52), (2.0, 1.0, .48), (.1, 1.9, .80))): w = p['t'] * (17 + 3 * i) + i * 2; E.koy('dil', uc + np.array([x, -1.2 - .5 * (i == 2), z]) * p['mms'], donus(p['marE'] * (.8 + .2 * i) + .16 * sin(w)), p['mar'] * b * (1 + .12 * sin(w * 1.7 + 1)))
            el = icten(tut)
        if p['kra'] > .02:
            kx, ky, kz, kb = self.KRA; o, R = cerceve(np.array([kx, ky, kz + p['krZ']])); s = kb * p['kra']; E.koy('kravat', o, R @ donus(p['krE']), s)
            if p['tcL'] == 'kravat': el = icten(np.array([(-3.4, -1.6, -1.2), (3.4, -1.6, -1.2)]) @ R.T + o)
        if p['amp'] > .02:
            o, R = cerceve(np.array(self.AMP)); R = R @ donus(p['fit'] * .45); s = p['amp']; E.koy('duy', o, R, s); E.koy('camyan' if p['alev'] > .5 and p['isn'] > .02 else 'cam', o, R, s)
            if p['isn'] > .02:
                for a in (-1.25, -.62, 0, .62, 1.25): D_ = donus(a); m = o + R @ (np.array([0, 0, 10.3]) * s + D_ @ np.array([0, 0, 7.6 + 1.6 * p['isn']])); E.koy('isin', m, R @ D_, min(1, p['isn'] * 1.4) * .92)
        # kamp ateşi: üç dil ayrı ayrı oynar
        if p['ates'] > .02:
            for i, (x, y, z, b) in enumerate(((-2.7, -1.0, 3.4, .62), (2.7, -1.2, 3.2, .68), (0, -2.4, 3.6, 1.08), (.4, 1.0, 5.2, .74))): w = p['t'] * (13 + 2.3 * i) + i * 1.9; E.koy('dil', np.array([p['atX'] - p['x'] + x, y - 2, z - p['y']]), donus(p['atE'] * (.75 + .25 * b) + .13 * sin(w)), p['ates'] * b * (1 + .10 * sin(w * 1.6 + i) + .05 * sin(w * 2.9)))
        for t, x, y, z, e, d, k, s in p['cis']:
            o, R = np.array([x - p['x'], y, z - p['y']]), donus(e, d, 0 if t in BOYLU or t in EZILEN or t == 'okuc' else k); R = R * [1, 1, k] if t in BOYLU else R * [1 + .5 * k, 1 + .5 * k, 1 - k] if t in EZILEN else R
            if t not in ('nokta', 'arka'): E.koy(t, o, R, s)
            if t == 'klaket': self.agz = o + R @ np.array([-5.4, -1.0, 8.45]) * s
            for i, h in enumerate((p['tcL'], p['tcR'])):
                if h == t: el = np.zeros((2, 3)) if el is None else el; u_ = np.array(TUT[t], float); u_[0, 2] -= 6.5 * k if t == 'okuc' else 0; el[i] = icten(u_ * s @ R.T + o)[i] # okta k: iki elin arası
            # fırçanın ucuna geçen ışık
            if t.startswith('firca') and p['mar'] > .02:
                uc = self.marsuc = o + R @ np.array([0, 0, 1.6]) * s
                for i, (x_, y_, z_, b) in enumerate(((-1.7, -1.4, 0, .50), (1.8, -1.4, .2, .46), (0, -1.8, -.4, 1.0))): w = p['t'] * (15 + 3 * i) + i * 2; E.koy('dil', uc + np.array([x_, y_, z_]) * s, donus(p['marE'] * (.8 + .2 * i) + .07 * sin(w)), p['mar'] * b * s * (1 + .06 * sin(w * 1.7 + 1)))
        E.bitir()
        # yüzüne çizilen bıyık
        for k, s in (('a', -1), ('b', 1)):
            v = p['biy'] > (0 if s < 0 else .5); self.goster('biyik' + k, v)
            if v: u = np.linspace(0, 1, 18) * min(1, (p['biy'] - (0 if s < 0 else .5)) * 2 + .02); bz, bb = self.BIY; x = s * (.35 + 4.6 * np.sin(u * 2.1) ** .9 + .25 * u) * bb; z = bz + (- .9 * np.sin(u * pi * .9) + 2.3 * u ** 2.6) * bb; q = np.stack([x, [self.yuz_y(a, b) - .25 for a, b in zip(x, z)], z], 1); r, _ = boru(q, .52 * bb * np.sqrt(np.clip(1.03 - u ** 3, .05, 1)), 12); self.yaz('biyik' + k, B(r) + kal)
        return el

    def sahnesi(self, p):
        """Işığın yerine konan yıldız, sıçrayan kıvılcım, kamp ateşinin çevreye verdiği ışık"""
        ates = np.array([p['atX'] - p['x'], -3.5, 6.0 - p['y']]); al = self.al3; al.data.energy = 0
        # klakete sıkışan ışık: kendi yerinden klaketin ağzına uzanan iplik, ağızdan taşan alev
        v = p['lif'] > .02; self.goster('lif', v)
        if v:
            a = np.asarray(self.isk, float) + [0, -1.5, 0]; b = a + (self.agz + [0, -.6, 0] - a) * p['lifU']; d = b - a; L = np.linalg.norm(d) + 1e-6; n = np.array([-d[2], 0, d[0]]) / L; u = np.linspace(0, 1, 26); y = a + d * u[:, None] + n * (p['lifT'] * np.sin(2 * pi * u) + .10 * L * np.sin(pi * u) * -np.sign(n[2] + 1e-6) * (1 - min(1, L / 26)))[:, None]
            r = p['lif'] * (.50 + .85 * np.abs(2 * u - 1) ** 2.2) * min(1.25, (9 / (L + 3)) ** .28 + .1); self.yaz('lif', boru(y, r, 14)[0], True)
        if p['lifA'] > .02:
            for i, (x, z, e, b) in enumerate(((-1.0, .5, -.85, .60), (.9, .9, .60, .46), (-.1, 1.0, -.12, .80))): w = p['t'] * (16 + 3 * i) + i * 2; self.E.koy('dil', self.agz + np.array([x, -1.6 - .3 * i, z]), donus(e + .16 * sin(w)), p['lifA'] * b * (1 + .10 * sin(w * 1.7 + 1)))
            al.location = (self.agz + [0, -6, 1]) * K; al.data.energy = 48 * p['lifA'] * (1 + .1 * sin(p['t'] * 17))
        v = p['yil'] > .02; self.goster('yil', v)
        if v: self.yaz('yil', self.taban['yil'] @ donus(p['yilE']).T * p['yil'] + (yk := getattr(self, 'yisk', self.isk)) + [0, -1.5, 0], True); al.location = (yk + [0, -7, 1]) * K; al.data.energy = 60 * p['yil']
        v = 0 < p['kvA'] < 1; self.goster('kiv', v)
        if v:
            a, b = (self.isk, ates) if p['kvN'] < .5 else (self.marsuc + [0, -2, 3], self.isk); u = p['kvA']; q = a + (b - a) * u + [0, -3 * sin(pi * u), 7 * sin(pi * u)]; h = (b - a) + [0, 0, 7 * pi * cos(pi * u)]
            self.yaz('kiv', self.taban['kiv'] @ donus(math.atan2(-h[0], -h[2])).T * .44 + q, True); al.location = (q + [0, -3, 0]) * K; al.data.energy = 26
        w = p['t'] * 11; g = 1 + .10 * sin(w) + .06 * sin(w * 1.7 + 1)
        if p['ates'] > .02: al.location = (ates + [0, -5, 3]) * K; al.data.energy = 150 * p['ates'] * g
        elif p['mar'] > .02 and not v: al.location = (self.marsuc + [0, -5, 3]) * K; al.data.energy = 55 * p['mar'] * g

    def altan(self, w, s, uc): return np.array([0, -3.5, -1.15 * max(0, self.KRA[2] + 2.5 - 1)]) * w * float(yumusak(4, -6, uc[0] * s)) # karşı yana uzanan kol yüzün önünden değil altından geçer
    def basakul(self, p, kal, B):
        """Başına dökülen kül"""
        k = p['kafa']; self.goster('kepce', k > .02 and p['var'])
        if k > .02:
            v = self.taban['kepce'].copy(); a = np.arctan2(v[:, 0], -v[:, 1]); kab = .5 * np.sin(4 * a + 1) + .35 * np.sin(9 * a + 2) + .25 * np.sin(17 * a) ; alt = 18.2 + 1.3 * kab + 3.6 * np.clip(np.cos(a), 0, 1) ** 1.5 - 1.6 * (k - .6)
            kal_ = (yumusak(-.4, 2.0, v[:, 2] - alt) * (1.7 + .35 * np.sin(6 * a + v[:, 2]) + .3 * np.sin(11 * a - v[:, 2] * 2)) * k + .3 - 3.4 * (1 - yumusak(-1.2, .6, v[:, 2] - alt))); r = np.sqrt(v[:, 0] ** 2 + v[:, 1] ** 2) + 1e-6; v[:, 0] *= 1 + kal_ / np.maximum(r, 2.2); v[:, 1] *= 1 + kal_ / np.maximum(r, 2.2); v[:, 2] += np.maximum(kal_, -.4) * .75; self.yaz('kepce', B(v) + kal)
    def kuller(self, p, kal, B):
        k = p['kul']; self.goster('kul', k > .02)
        if k > .02: self.yaz('kul', self.taban['kul'] * [10.5 * (.55 + .45 * k), 7.5 * (.55 + .45 * k), 7.6 * k] + [0, -1.5, -.25], True)
        for n, s, g, z in (('a', -1, p['g1'], p['g1y']), ('b', 1, p['g2'], p['g2y'])):
            v = g > .02; self.goster('ak' + n, v); self.goster('bebek' + n, v and g > .15)
            if v: self.yaz('ak' + n, self.taban['ak' + n] * [2.15, 1.0, 2.7 * max(g, .16)] + [s * 3.3, -19.6, z + 1.35], True); self.yaz('bebek' + n, self.taban['bebek' + n] * self.BEBEK[0] * [1, 1, min(1, g)] + [s * 3.3 + (s if len(self.BEBEK) < 3 else 1) * self.BEBEK[1][0], -20.5, z + 1.35 + self.BEBEK[1][1] * (1 if len(self.BEBEK) < 3 else min(1, g))], True)
        self.basakul(p, kal, B)
        # simgenin üstünde biriken: simgeyle birlikte yatar
        k = p['yigin']; self.goster('yig', k > .02)
        if k > .02:
            v = self.taban['yig'] * [13.6, 6, 6.2 * k] + [0, 3, 15.4]; c, s = cos(p['ikE']), sin(p['ikE']); x, z = v[:, 0].copy(), v[:, 2].copy(); kay = 9 * max(0, sin(p['ikE'])) * (1 - k); x = x + kay
            v[:, 0], v[:, 2] = x * c + z * s + p['ikX'], z * c - x * s + p['ikY'] + 16.1; self.yaz('yig', v, True)
        # zerreler: yer, boy (0 ise görünmez)
        yz, bz = np.zeros((NZ, 3)), np.zeros(NZ); a, b, c, d, e, f, g = (Z[i] for i in 'abcdefg'); yd, bd, od = np.zeros((ND, 3)), np.zeros(ND), np.zeros(ND)
        if p['toz'] >= 0:
            t = p['toz']; x0, z0 = (a - .5) * 17, 3 + b * 23; vx, vz = x0 * 2.6 + (c - .5) * 26, 8 + (z0 - 8) * 1.7 + d * 26; s = .22 * (1 - math.exp(-t / .22)); yz = np.stack([x0 + vx * s * 1.5, -6 + 8 * (e - .5), np.maximum(.3, z0 + vz * s * 1.5 - 30 * t * t * (.6 + e))], 1); bz = (.42 + .55 * f) * np.clip((1.45 - t - .35 * g) / .3, 0, 1)
            a, b, c, d = a[:ND], b[:ND], c[:ND], d[:ND]; x0, z0 = (a - .5) * 13, 3 + b * 22; s = 1 - math.exp(-t / .26); yd = np.stack([x0 * (1 + 1.1 * s), 1 - 5 * c, z0 + s * ((z0 - 10) * .35 + 3) + 5 * t], 1); bd = (6.2 + 3.4 * d) * (.75 + .75 * s); od = np.full(ND, .95) * np.exp(-t / (.20 + .16 * c)) * np.clip((1.3 - t) / .3, 0, 1)
        if p['duman'] >= 0:
            t = p['duman']; u = t / .64; n = 10
            for i, el in enumerate((self.ela, self.elb)):
                w = np.arange(n) * 2 * pi / n; r = 1.3 + 2.4 * cik(u); j = slice(i * n, i * n + n); yd[j] = np.stack([el[0] + r * np.cos(w), el[1] - 1 + r * .6 * np.sin(w), el[2] + 2.5 + 10 * cik(u) + r * .34 * np.sin(w)], 1); bd[j] = 1.7 + 1.2 * u; od[j] = .75 * (1 - u) ** 1.2 * min(1, t / .05)
        if p['silk'] >= 0:
            t = p['silk']; n = 46; w = (a - .5) * 2.6; t1 = np.clip(t - b * .30, 0, None); h = 22 + d * 22; o = self.by; x0, z0 = np.sin(w) * 7.5 * o, (17 + 7 * np.cos(w)) * o
            yz = np.stack([x0 + np.sin(w) * h * t1, -5 - 4 * e, np.maximum(.3, z0 + (np.cos(w) * h * .8 + 6) * t1 - 75 * t1 * t1)], 1); bz = (.34 + .42 * f) * np.clip((.34 - t1) / .1, 0, 1) * (t1 > 0); bz[n:] = 0
        if p['yag'] >= 0:
            t = p['yag']; t1 = t - np.arange(NZ) / NZ * 2.65; x = (a - .5) * 44 + 1.6 * np.sin(t1 * 5 + b * 6); z = 80 - (30 + 10 * c) * t1; yz = np.stack([x, 2 - 9 * d, z], 1); kon = np.where(np.abs(x) < 15.5, 57, .8); bz = (.45 + .5 * f) * np.clip(t1 / .22, 0, 1) * np.clip((z - kon) / 1.5, 0, 1)
        if p['dok'] >= 0:
            t = p['dok']; t1 = np.clip(t - a * .30, 0, None); x0 = -1 + 7 * b; z = 45 + 4 * c - 20 * t1 - 170 * t1 * t1; kon = 27.5 - .11 * x0 ** 2; t2 = np.clip(t1 - .26, 0, None); don_ = z < kon; yon = np.sign(d - .45); x = x0 + don_ * yon * t2 * (18 + 22 * e); z = np.where(don_, kon + 14 * t2 - 90 * t2 * t2, z)
            yz = np.stack([x, -4 - 5 * e, z], 1); bz = (.55 + .65 * f) * (t1 > 0) * np.clip((.24 - t2) / .1, 0, 1)
        v = bz.max() > 0; self.goster('zerre', v)
        if v: self.yaz('zerre', (self.zd * (bz + 1e-4)[:, None, None] + yz[:, None]).reshape(-1, 3), True)
        for i, (x, y, z, r, o) in enumerate(p['dum'][:ND]): yd[i] = (x - p['x'], y, z - p['y']); bd[i] = r; od[i] = o
        v = od.max() > .01; self.goster('duman', v)
        if v: self.yaz('duman', (self.kv[None] * (bd * (od > .01) + 1e-4)[:, None, None] + yd[:, None]).reshape(-1, 3), True); self.o['duman'].data.attributes['yog'].data.foreach_set('value', np.repeat(od, len(self.kv)).astype(np.float32))

def cik(u): return 1 - (1 - min(1, max(0, u))) ** 3

GOZLER = ('goza', 'gozb', 'kapalia', 'kapalib', 'agiz')
def siluet(f, p):
    """Duvara vuran gölge: gövdenin koyu örtüsü. gg açıkken gözleri ve ağzı ışık geçiren boşluklardır."""
    c = bpy.context.scene.cycles; n = c.samples; c.samples = 20; f.poz(p); a = cek_son(); A = a[:, :, 3]
    if p['gg'] > .02:
        if hasattr(f, 'sx'): E = yumusak(.35, .75, a[:, :, 1]) # Tüplü'nün yüzü ekrandaki ışıktır
        else:
            sak = [(o, o.hide_render) for o in bpy.data.objects if o.type not in ('LIGHT', 'CAMERA')]; go = {f.o[k].name for k in GOZLER}
            for o, _ in sak: o.hide_render = o.hide_render or o.name not in go
            E = cek_son()[:, :, 3]
            for o, h in sak: o.hide_render = h
        A = A * (1 - np.clip(E, 0, 1) * min(1, p['gg']))
    c.samples = n; return np.stack([A * .012, A * 0, A * 0, A], 2)
_yol = ['']
def cek_son(): return cek(_yol[0])

EN, BOY, TABAN = 46, 50, -5  # karenin kapsadığı alan, model birimi
def sahne(pk, ornek=192):
    """pk: model birimi başına piksel"""
    for o in list(bpy.data.objects): bpy.data.objects.remove(o)
    s = bpy.context.scene; s.render.engine = 'CYCLES'; c = s.cycles; c.samples = ornek; c.use_denoising = False; c.use_adaptive_sampling = False; c.max_bounces = 5; c.transparent_max_bounces = 64; c.device = 'GPU'
    pr = bpy.context.preferences.addons['cycles'].preferences
    for tur in ('OPTIX', 'CUDA'):
        try: pr.compute_device_type = tur; pr.get_devices(); break
        except Exception: pass
    for d in pr.devices: d.use = d.type != 'CPU'
    s.render.film_transparent = True; s.render.use_persistent_data = True; s.render.resolution_x, s.render.resolution_y = round(EN * pk), round(BOY * pk); s.render.resolution_percentage = 100; s['pk'] = pk
    c.pixel_filter_type = 'BLACKMAN_HARRIS'; c.filter_width = 1.5
    s.view_settings.view_transform = 'Standard'
    w = bpy.data.worlds.new('d') if not bpy.data.worlds else bpy.data.worlds[0]; s.world = w; w.use_nodes = True
    bg = next(n for n in w.node_tree.nodes if n.type == 'BACKGROUND'); bg.inputs[0].default_value = (1, 1, 1, 1); bg.inputs[1].default_value = .10
    vl = bpy.context.view_layer
    for a in ('ana', 'alev'):
        if a not in vl.lightgroups: vl.lightgroups.add(name=a)
    w.lightgroup = 'ana'
    a = vl.aovs.add(); a.name = 'maske'; a.type = 'VALUE'
    k = bpy.data.cameras.new('k'); k.type = 'ORTHO'; k.ortho_scale = max(EN, BOY) * K; o = bpy.data.objects.new('k', k); bpy.context.collection.objects.link(o)
    eg = math.radians(4); m = (TABAN + BOY / 2) * K; o.location = (0, -20 * cos(eg), m + 20 * sin(eg)); o.rotation_euler = (pi / 2 - eg, 0, 0); s.camera = o
    im = s.render.image_settings
    if hasattr(im, 'media_type'): im.media_type = 'MULTI_LAYER_IMAGE'
    im.file_format = 'OPEN_EXR_MULTILAYER'; im.color_depth = '16'

def kadraj(yan, ust, alt=0):
    """Kareyi iki yana, yukarı ve ayakların altına genişletir"""
    s = bpy.context.scene; en, boy = EN + 2 * yan, BOY + ust + alt; s.render.resolution_x, s.render.resolution_y = round(en * s['pk']), round(boy * s['pk'])
    s.camera.data.ortho_scale = max(en, boy) * K; eg = math.radians(4); m = (TABAN - alt + boy / 2) * K; s.camera.location = (0, -20 * cos(eg), m + 20 * sin(eg))

def cek(yol):
    """Çizer ve katmanları döndürür: ana ışık, alev ışığı, açık renkli yerler, saydamlık (doğrusal, çarpılmış)"""
    s = bpy.context.scene; s.render.filepath = yol; bpy.ops.render.render(write_still=True)
    import OpenImageIO as oi
    f = oi.ImageInput.open(yol if yol.endswith('.exr') else yol + '.exr'); d, ad, i = [], [], 0
    while f.seek_subimage(i, 0):
        sp = f.spec(); d.append(np.asarray(f.read_image(i, 0, 0, sp.nchannels, oi.FLOAT)).reshape(sp.height, sp.width, sp.nchannels)); ad += list(sp.channelnames); i += 1
    f.close(); d = np.concatenate(d, 2)
    def bul(*p):
        for i, a in enumerate(ad):
            if all(x.lower() in a.lower() for x in p): return d[:, :, i]
        raise KeyError((p, ad))
    return np.stack([bul('Combined_ana', '.R'), bul('Combined_alev', '.R'), bul('maske'), bul('Combined.A')], 2)
