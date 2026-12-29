# Maskot prototipleri için heykel araçları. Gövdeler uzaklık işlevleriyle (SDF) yazılır: parçalar birbirine kaynar, dikiş izi kalmaz.
# Ölçü, kamera ve ışık Fitil'inkiyle aynıdır (fitil/model.py): boy 31 birim, yerde z=0, kamera -Y'den bakar.
import bpy, sys, os, math, numpy as np
from math import sin, cos, pi
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'fitil'))
from model import kure, boru, egri, izgara, yumusak, sahne, cek, kadraj, K, EN, BOY, TABAN

A = lambda *x: np.array(x, float)
# ---------- uzaklık işlevleri: P (n,3) ----------
def boy(v): return np.sqrt((v * v).sum(-1))
def top(P, c, r): return boy(P - A(*c)) - r
def elips(P, c, r):
    q = P - A(*c); r = A(*r); a = boy(q / r); return a * (a - 1) / (boy(q / (r * r)) + 1e-9)
def kapsul(P, a, b, ra, rb):
    a, b = A(*a), A(*b); d = b - a; t = np.clip(((P - a) @ d) / (d @ d + 1e-9), 0, 1); return boy(P - a - t[:, None] * d) - (ra + (rb - ra) * t)
def kutu(P, c, b, r):
    q = np.abs(P - A(*c)) - (A(*b) - r); return boy(np.maximum(q, 0)) + np.minimum(q.max(-1), 0) - r
def yol(P, n, r):
    """Kırık çizgi boyunca kalınlığı değişen boru; noktalar sıksa pürüzsüzdür"""
    d = np.full(len(P), 1e9)
    for i in range(len(n) - 1): d = np.minimum(d, kapsul(P, n[i], n[i + 1], r[i], r[i + 1]))
    return d
def ekle(a, b, k): h = np.clip(.5 + .5 * (b - a) / k, 0, 1); return b * (1 - h) + a * h - k * h * (1 - h)
def cikar(a, b, k): return -ekle(-a, b, k)
def kes(a, b, k): return -ekle(-a, -b, k)
def cokgen(p, n):
    """İki boyutta çokgene uzaklık, içi eksi"""
    n = np.asarray(n, float); d = ((p - n[0]) ** 2).sum(-1); s = np.ones(len(p)); j = len(n) - 1
    for i in range(len(n)):
        e = n[j] - n[i]; w = p - n[i]; b = w - e * np.clip((w @ e) / (e @ e), 0, 1)[:, None]; d = np.minimum(d, (b * b).sum(-1))
        c = np.stack([p[:, 1] >= n[i][1], p[:, 1] < n[j][1], e[0] * w[:, 1] > e[1] * w[:, 0]]); s = np.where(c.all(0) | (~c).all(0), -s, s); j = i
    return s * np.sqrt(d)

def egim(f, P, e=.04):
    g = np.stack([f(P + A(*(e if i == j else 0 for j in range(3)))) - f(P - A(*(e if i == j else 0 for j in range(3)))) for i in range(3)], 1) / (2 * e); return g
def yuzey(f, lo, hi, h=.3):
    """İşlevin sıfır yüzeyini örer (surface nets), sonra noktaları tam yüzeye oturtur"""
    ek = [np.arange(lo[i], hi[i] + h, h) for i in range(3)]; G = np.stack(np.meshgrid(*ek, indexing='ij'), -1); s = G.shape[:3]; G = G.reshape(-1, 3)
    d = np.concatenate([f(G[i:i + 400000]) for i in range(0, len(G), 400000)]).reshape(s); ic = d < 0
    top_, say = np.zeros([x - 1 for x in s] + [3]), np.zeros([x - 1 for x in s]); kose = [(i, j, k) for i in (0, 1) for j in (0, 1) for k in (0, 1)]
    al = lambda a, o: a[o[0]:s[0] - 1 + o[0], o[1]:s[1] - 1 + o[1], o[2]:s[2] - 1 + o[2]]
    for o in kose:
        for e in range(3):
            if o[e]: continue
            u = tuple(1 if q == e else o[q] for q in range(3)); a, b = al(d, o), al(d, u); m = (a < 0) != (b < 0); t = np.where(m, a / np.where(m, a - b, 1), 0)
            for q in range(3): top_[..., q] += m * (o[q] + (t if q == e else 0))
            say += m
    ak = say > 0; no = np.full(say.shape, -1); no[ak] = np.arange(ak.sum()); v = np.stack(np.nonzero(ak), 1) + top_[ak] / say[ak][:, None]; v = v * h + A(*(x[0] for x in ek)); y = []
    for e in range(3):
        a, b = [q for q in range(3) if q != e]; dl = [slice(None)] * 3; dl[e] = slice(0, -1); d2 = [slice(None)] * 3; d2[e] = slice(1, None); m = ic[tuple(dl)] != ic[tuple(d2)]; I = np.stack(np.nonzero(m), 1); I = I[(I[:, a] > 0) & (I[:, b] > 0) & (I[:, a] < s[a] - 1) & (I[:, b] < s[b] - 1)]
        def n_(da, db): J = I.copy(); J[:, a] -= da; J[:, b] -= db; return no[J[:, 0], J[:, 1], J[:, 2]]
        q = np.stack([n_(1, 1), n_(0, 1), n_(0, 0), n_(1, 0)], 1); ters = ic[I[:, 0], I[:, 1], I[:, 2]] == (e == 1); q[ters] = q[ters][:, ::-1]; y.append(q)
    y = np.vstack(y); y = y[(y >= 0).all(1)]
    for _ in range(4): g = egim(f, v); v = v - np.clip(f(v)[:, None] * g / (np.maximum((g * g).sum(1), .2))[:, None], -h, h)
    return v, y
def onde(f, x, z, y0=-24, y1=6):
    """Verilen (x, z)'de yüzeyin kameraya bakan noktası"""
    x, z = np.broadcast_arrays(np.atleast_1d(np.asarray(x, float)), np.atleast_1d(np.asarray(z, float))); y = np.full(x.shape, float(y0))
    for _ in range(70): y = np.minimum(y + np.clip(f(np.stack([x, y, z], 1)), 0, None) * .8, y1)
    return y
def torna(prof, nu=160, dal=None):
    th = np.linspace(0, 2 * pi, nu, endpoint=False); v = []
    for r, z in prof: v.append(np.stack([r * np.sin(th), -r * np.cos(th), np.full(nu, z)], 1))
    return np.vstack(v), izgara(nu, len(prof))
def donx(a): c, s = cos(a), sin(a); return np.array([[1, 0, 0], [0, c, -s], [0, s, c]])
def dony(a): c, s = cos(a), sin(a); return np.array([[c, 0, s], [0, 1, 0], [-s, 0, c]])
def donz(a): c, s = cos(a), sin(a); return np.array([[c, -s, 0], [s, c, 0], [0, 0, 1]])
def cevir(v, R, m=(0, 0, 0), kay=(0, 0, 0)): return (np.asarray(v, float) - A(*m)) @ R.T + A(*m) + A(*kay)

# ---------- malzemeler ----------
_m = {}
def _bas(ad):
    m = bpy.data.materials.new(ad); m.use_nodes = True; return m, m.node_tree.nodes, m.node_tree.links
def _maske(n, l, kaynak=None, sabit=1):
    a = n.new('ShaderNodeOutputAOV'); a.aov_name = 'maske'
    if kaynak is None: a.inputs['Value'].default_value = sabit
    else: r = n.new('ShaderNodeMapRange'); l.new(kaynak, r.inputs[0]); r.inputs[1].default_value = .12; r.inputs[2].default_value = .5; l.new(r.outputs[0], a.inputs['Value'])
def mal(ad, puruz=.6, sheen=0, kaplama=0, kappur=.08, doku=0, olcek=26, ss=0, metal=0, benek=0):
    """Rengi noktaların 'renk' özelliğinden alan malzeme"""
    if ad in _m: return _m[ad]
    m, n, l = _bas(ad); b = next(x for x in n if x.type == 'BSDF_PRINCIPLED'); g = b.inputs; o = n.new('ShaderNodeAttribute'); o.attribute_name = 'renk'; son = o.outputs['Fac']
    k = n.new('ShaderNodeTexCoord')
    if benek: # taş hamurundaki koyu zerreler
        w = n.new('ShaderNodeTexVoronoi'); w.inputs['Scale'].default_value = benek; l.new(k.outputs['Object'], w.inputs['Vector']); r = n.new('ShaderNodeMapRange'); l.new(w.outputs['Distance'], r.inputs[0]); r.inputs[1].default_value = .10; r.inputs[2].default_value = .19; r.inputs[3].default_value = .35; r.inputs[4].default_value = 1
        s = n.new('ShaderNodeTexNoise'); s.inputs['Scale'].default_value = benek * .8; l.new(k.outputs['Object'], s.inputs['Vector']); c = n.new('ShaderNodeMath'); c.operation = 'GREATER_THAN'; l.new(s.outputs[0], c.inputs[0]); c.inputs[1].default_value = .55; q = n.new('ShaderNodeMath'); q.operation = 'MAXIMUM'; l.new(r.outputs[0], q.inputs[0]); d = n.new('ShaderNodeMath'); d.operation = 'SUBTRACT'; d.inputs[0].default_value = 1; l.new(c.outputs[0], d.inputs[1]); l.new(d.outputs[0], q.inputs[1]); c2 = n.new('ShaderNodeMath'); c2.operation = 'MULTIPLY'; l.new(son, c2.inputs[0]); l.new(q.outputs[0], c2.inputs[1]); son = c2.outputs[0]
    l.new(son, g['Base Color']); g['Roughness'].default_value = puruz; g['Metallic'].default_value = metal
    if ss: g['Subsurface Weight'].default_value = ss; g['Subsurface Radius'].default_value = (.22, .22, .22); g['Subsurface Scale'].default_value = .5
    if sheen: g['Sheen Weight'].default_value = sheen; g['Sheen Roughness'].default_value = .42; g['Sheen Tint'].default_value = (1, 1, 1, 1)
    if kaplama: g['Coat Weight'].default_value = kaplama; g['Coat Roughness'].default_value = kappur
    if doku:
        t = n.new('ShaderNodeTexNoise'); t.inputs['Scale'].default_value = olcek; t.inputs['Detail'].default_value = 5; l.new(k.outputs['Object'], t.inputs['Vector']); u = n.new('ShaderNodeBump'); u.inputs['Strength'].default_value = doku; u.inputs['Distance'].default_value = .02; l.new(t.outputs[0], u.inputs['Height']); l.new(u.outputs[0], g['Normal'])
    _maske(n, l, o.outputs['Fac']); _m[ad] = m; return m
def isik_mal(ad, orta=1.35, kenar=.55, cam=0):
    """Temanın rengini alan ışıklı parça: ortası parlak, kenarı yumuşak; 'renk' özelliği gücünü çarpar"""
    if ad in _m: return _m[ad]
    m, n, l = _bas(ad); n.clear(); o = n.new('ShaderNodeOutputMaterial'); e = n.new('ShaderNodeEmission'); w = n.new('ShaderNodeLayerWeight'); w.inputs['Blend'].default_value = .42; r = n.new('ShaderNodeMapRange'); l.new(w.outputs['Facing'], r.inputs[0]); r.inputs[1].default_value = .1; r.inputs[2].default_value = .95; r.inputs[3].default_value = orta; r.inputs[4].default_value = kenar
    a = n.new('ShaderNodeAttribute'); a.attribute_name = 'renk'; c = n.new('ShaderNodeMath'); c.operation = 'MULTIPLY'; l.new(r.outputs[0], c.inputs[0]); l.new(a.outputs['Fac'], c.inputs[1]); l.new(c.outputs[0], e.inputs['Strength'])
    if cam: p = n.new('ShaderNodeBsdfGlossy'); p.inputs['Roughness'].default_value = .08; t = n.new('ShaderNodeMixShader'); t.inputs[0].default_value = cam; l.new(e.outputs[0], t.inputs[1]); l.new(p.outputs[0], t.inputs[2]); l.new(t.outputs[0], o.inputs[0])
    else: l.new(e.outputs[0], o.inputs[0])
    _maske(n, l, sabit=0); _m[ad] = m; return m
def ekran_mal():
    """Tüplü ekran: koyu, bombeli cam; 'isik' özelliği yanan yerleri söyler"""
    if 'ekran' in _m: return _m['ekran']
    m, n, l = _bas('ekran'); b = next(x for x in n if x.type == 'BSDF_PRINCIPLED'); g = b.inputs; g['Base Color'].default_value = (.012, .012, .012, 1); g['Roughness'].default_value = .16; g['Coat Weight'].default_value = 1; g['Coat Roughness'].default_value = .03
    a = n.new('ShaderNodeAttribute'); a.attribute_name = 'isik'; g['Emission Color'].default_value = (1, 1, 1, 1); l.new(a.outputs['Fac'], g['Emission Strength']); _maske(n, l, sabit=1); _m['ekran'] = m; return m
def tuy_mal(ad='tuy', puruz=.55):
    if ad in _m: return _m[ad]
    m, n, l = _bas(ad); b = next(x for x in n if x.type == 'BSDF_PRINCIPLED'); g = b.inputs; o = n.new('ShaderNodeAttribute'); o.attribute_name = 'renk'; l.new(o.outputs['Fac'], g['Base Color']); g['Roughness'].default_value = puruz; g['Specular IOR Level'].default_value = .25; g['Sheen Weight'].default_value = .25; _maske(n, l, o.outputs['Fac']); _m[ad] = m; return m

# ---------- sahneye koyma ----------
_p = []
def temizle():
    for o in _p:
        d = o.data; bpy.data.objects.remove(o)
        if isinstance(d, bpy.types.Mesh): bpy.data.meshes.remove(d)
        elif isinstance(d, bpy.types.Light): bpy.data.lights.remove(d)
        else: bpy.data.hair_curves.remove(d)
    _p.clear()
def _oz(me, ad, deger, alan='POINT'): a = me.attributes.new(ad, 'FLOAT', alan); n = len(a.data); a.data.foreach_set('value', np.broadcast_to(np.asarray(deger, np.float32), (n,)).copy())
def koy(v, y, m, renk=.5, grup=None, isik=None, golge=True):
    v = np.asarray(v, float); me = bpy.data.meshes.new('p'); y = np.asarray(y); me.from_pydata((v * K).tolist(), [], y.tolist()); me.materials.append(m); me.polygons.foreach_set('use_smooth', [True] * len(me.polygons))
    _oz(me, 'renk', renk(v) if callable(renk) else renk)
    if isik is not None: _oz(me, 'isik', isik)
    o = bpy.data.objects.new('p', me); bpy.context.collection.objects.link(o); _p.append(o)
    if grup: o.lightgroup = grup
    if not golge: o.visible_shadow = o.visible_diffuse = False
    return o
def normaller(v, y):
    y = np.asarray(y); n = np.zeros_like(v); f = np.cross(v[y[:, 2]] - v[y[:, 0]], v[y[:, 3]] - v[y[:, 1]])
    for i in range(4): np.add.at(n, y[:, i], f)
    return n / (boy(n)[:, None] + 1e-9), f
def tuy_hesap(v, y, n, uz, kal=.05, renk=.5, tara=None, dag=.35, sark=0, olmaz=None, tohum=1, ic=.12, nokta=6, dalga=0, obek=0):
    """Yüzeye ekilecek kısa tüylerin noktaları (n, nokta, 3), kalınlıkları ve renkleri. uz, renk, tara, olmaz: nokta -> değer"""
    z = np.random.default_rng(tohum); v = np.asarray(v, float); y = np.asarray(y); N, f = normaller(v, y); w = boy(f); i = z.choice(len(y), n, p=w / w.sum()); a, b = z.random((2, n, 1)); q = y[i]
    har = lambda D: (D[q[:, 0]] * (1 - a) + D[q[:, 1]] * a) * (1 - b) + (D[q[:, 3]] * (1 - a) + D[q[:, 2]] * a) * b
    P, M = har(v), har(N); M /= boy(M)[:, None] + 1e-9
    if olmaz is not None: k = ~olmaz(P); P, M = P[k], M[k]
    n = len(P); u = (uz(P) if callable(uz) else np.full(n, float(uz))) * (.72 + .5 * z.random(n)); yon = M + z.normal(size=(n, 3)) * dag
    if obek: # komşu tüyler aynı yana yatar, tutam tutam durur
        yon = yon + obek * np.stack([np.sin(P[:, 0] * 1.9 + P[:, 2] * 1.3 + 1) * np.cos(P[:, 1] * 1.7), np.sin(P[:, 1] * 1.6 + P[:, 0] * 1.1), np.sin(P[:, 2] * 2.1 - P[:, 0] * 1.4 + 2)], 1)
    if tara is not None: yon = yon + tara(P)
    yon /= boy(yon)[:, None] + 1e-9; s = np.linspace(0, 1, nokta); X = P[:, None] - M[:, None] * ic + yon[:, None] * (u[:, None] * s)[:, :, None]; X[:, :, 2] -= sark * u[:, None] * s ** 2
    if dalga: fa = z.random((n, 1)) * 6.28; X[:, :, 0] += dalga * np.sin(s * 5 + fa) * s; X[:, :, 2] += dalga * np.cos(s * 5 + fa) * s
    return X, kal * (1 - s ** 2 * .85), (renk(P) if callable(renk) else np.full(n, float(renk))) * (.88 + .24 * z.random(n))
def tuy_koy(X, r, renk, m=None, ad='t'):
    n, nokta = X.shape[:2]; c = bpy.data.hair_curves.new(ad); c.add_curves([nokta] * n); c.points.foreach_set('position', (X * K).astype(np.float32).ravel()); c.points.foreach_set('radius', np.tile(r * K, n).astype(np.float32)); c.materials.append(m or tuy_mal())
    _oz(c, 'renk', renk, 'CURVE'); o = bpy.data.objects.new(ad, c); bpy.context.collection.objects.link(o); return o
def tuy(v, y, n, uz, *a, m=None, grup=None, **k):
    """Yüzeye kısa tüy eker"""
    o = tuy_koy(*tuy_hesap(v, y, n, uz, *a, **k), m); _p.append(o)
    if grup: o.lightgroup = grup; o.visible_shadow = o.visible_diffuse = False
    return o
def lamba(yer, guc, boyu=.25, grup='alev'):
    d = bpy.data.lights.new('l', 'POINT'); d.energy = guc; d.shadow_soft_size = boyu; o = bpy.data.objects.new('l', d); bpy.context.collection.objects.link(o); o.location = A(*yer) * K; o.lightgroup = grup; o.visible_glossy = False; _p.append(o)
def isiklar():
    from mathutils import Vector
    for ad, yer, guc, b in (('ana', (-3.0, -4.6, 5.4), 330, 2.2), ('dolgu', (4.4, -4.4, 1.0), 46, 3.5), ('kenarS', (-4.0, 2.6, 2.5), 560, 1.2), ('kenarR', (4.0, 2.4, 2.8), 760, 1.2)):
        d = bpy.data.lights.new(ad, 'AREA'); d.energy = guc; d.shape = 'DISK'; d.size = b; o = bpy.data.objects.new(ad, d); bpy.context.collection.objects.link(o); o.location = yer; o.rotation_euler = (Vector((0, 0, 1.3)) - Vector(yer)).to_track_quat('-Z', 'Y').to_euler(); o.lightgroup = 'ana'
        if ad != 'ana': o.visible_glossy = False

# ---------- ortak parçalar ----------
def goz_mal(): return mal('goz', .12, kaplama=1, kappur=.03)
def parlak(yer, r, basik=.35):
    v, y = kure(1, 1, 1, 20, 12); o = koy(v * [r, r * basik, r] + A(*yer), y, isik_mal('parla', 1, 1), 1.0, grup='ana', golge=False); o.visible_glossy = False; return o
def cizgi(yolu, r, m, renk, grup=None, n=12): v, y = boru(yolu, r if np.ndim(r) else np.full(len(yolu), r), n); return koy(v, y, m, renk, grup)
def uclu(n, a): return a * np.sqrt(np.clip(1.03 - np.linspace(-1, 1, n) ** 2, .02, 1)) ** .7  # iki ucu yuvarlak kalınlık
