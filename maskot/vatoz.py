# Manta: çubuğun üstünde görünmeyen suda yüzen maskot. Yulewiz'in simgesindeki mantadır. (Dosyanın adı vatoz: Blender'ın içinde manta adlı başka bir modül var.)
# Eli, ayağı, yüzü yoktur: eşyaları kuyruğu, kanat ucu ve akıntıyla tutar. Hareketleri manta_hareket.js yazar, m ile başlayan kanallar yalnız ona aittir.
# Gövde kendi ölçüsünde kurulur (burundan kuyruk dibine 1, +x burun, +y sol kanat, +z sırt), sonra ekrana çevrilir:
# mA, mP, mY sıfırken başı yukarı, sırtı bize dönüktür.
from iskelet import *
from esya import donus

GB = 16.0                                                              # gövdenin boyu, model birimi
MDUR = dict(mX=0, mZ=19, mA=0, mP=.10, mY=0, mF=0, mG=.75, mKa=0, mKb=0, mUa=0, mUb=0, mS=0, mB=.12, mTx=0, mTz=0, mI=.7, mTut=0, mTk=0, mWa=0, mWb=0, mZer=-1, mVar=1, mSu=-99, mSuX=0, mHal=-1, mDam=-1, mUk=0, mUx=0, mUy=-8, mUz=16, mUe=1, mUi=0, mZt=0)
ACIK = 1.16                                                            # yarım kanat açıklığı
ONK = [(0, .43), (.07, .445), (.13, .43), (.20, .365), (.32, .315), (.46, .265), (.60, .175), (.74, .035), (.88, -.165), (1, -.43)]
ARKA = [(0, -.55), (.05, -.52), (.13, -.41), (.24, -.285), (.38, -.185), (.52, -.135), (.66, -.135), (.80, -.20), (.92, -.32), (1, -.435)]
NK, NH, KBOY = 48, 12, 1.40                                            # kuyruk boyunca nokta, çevresi, boyu
# eşyaların mantaya göre boyu ve kuyruğun dolandığı sap: (sapın ortası, boyu, iki yarı kalınlığı), eşyanın kendi ölçüsünde
OLCEK = {'anahtar': .56}
SAP = {'anahtar': ((0, 0, 13.0), (0, 0, 1), (1, 0, 0), 1.85, 1.35), 'firca': ((0, 0, 17.5), (0, 0, 1), (1, 0, 0), 1.75, 1.75), 'fircaB': ((0, 0, 17.5), (0, 0, 1), (1, 0, 0), 1.75, 1.75), 'cubuk': ((-1.6, 0, 0), (1, 0, 0), (0, 0, 1), .45, .45)}
M0 = np.array([[0, -1, 0], [0, 0, -1], [1, 0, 0]], float)              # gövdenin eksenleri ekranda

def kubik(x, d):
    """Verilen noktalardan taşmadan geçen yumuşak eğri"""
    X, Y = np.array([p[0] for p in d], float), np.array([p[1] for p in d], float); h = np.diff(X); m = np.diff(Y) / h; t = np.zeros(len(X)); t[0], t[-1] = m[0], m[-1]
    for i in range(1, len(X) - 1): t[i] = 0 if m[i - 1] * m[i] <= 0 else 3 * (h[i - 1] + h[i]) / ((2 * h[i] + h[i - 1]) / m[i - 1] + (h[i] + 2 * h[i - 1]) / m[i])
    i = np.clip(np.searchsorted(X, x, 'right') - 1, 0, len(h) - 1); s = (x - X[i]) / h[i]; a, b = s * s * (3 - 2 * s), s * (1 - s) ** 2
    return Y[i] * (1 - a) + Y[i + 1] * a + h[i] * (b * t[i] - s * s * (1 - s) * t[i + 1])
def kanat(f, g_, ek, uc, n):
    """Kanadın açıklık boyunca bükülüşü: boyu değişmez, ucu gövdeden geç kalır. (sıra, y, z, açı)"""
    s = np.linspace(0, 1, n + 1); g = .5 - .5 * np.cos(np.clip(s / .22, 0, 1) * pi)
    a = g * (.10 + g_ * ((.26 + .54 * s) * np.sin(f - 1.25 * s) + .13 * s * np.sin(2 * f - 1.9 * s + .5)) + ek * (.35 + .65 * s) + uc * np.clip((s - .45) / .55, 0, 1) ** 1.5); ds = ACIK / n
    c, z = np.cos(a), np.sin(a); y = np.concatenate([[0], np.cumsum((c[1:] + c[:-1]) / 2 * ds)]); z = np.concatenate([[0], np.cumsum((z[1:] + z[:-1]) / 2 * ds)]); return s, y, z, a
def tasi(P):
    """Eğri boyunca burulmadan taşınan iki yan eksen"""
    T = np.gradient(P, axis=0); T /= np.linalg.norm(T, axis=1, keepdims=True) + 1e-9; n = np.array([0, 0, 1.0]); N = np.zeros_like(P)
    for i in range(len(P)): n = n - T[i] * (n @ T[i]); n /= np.linalg.norm(n) + 1e-9; N[i] = n
    return N, np.cross(T, N)
def ince_boru(P, r, yass=1.0, n=NH):
    N, Y = tasi(P); t = np.arange(n) / n * 2 * pi; r = np.asarray(r)[:, None, None]; return (P[:, None] + r * (Y[:, None] * np.cos(t)[None, :, None] + N[:, None] * np.sin(t)[None, :, None] * yass)).reshape(-1, 3)
def halkalar(a, n): return [(i * n + j, i * n + (j + 1) % n, (i + 1) * n + (j + 1) % n, (i + 1) * n + j) for i in range(a - 1) for j in range(n)]
def yuzler(a, b, ters):
    q = [(i * b + j, (i + 1) * b + j, (i + 1) * b + j + 1, i * b + j + 1) for i in range(a - 1) for j in range(b - 1)]; return [t[::-1] for t in q] if ters else q
yum = lambda u: (lambda x: x * x * (3 - 2 * x))(np.clip(u, 0, 1))

# ---------- deri ----------
def deri(ad='deri', kenarli=True):
    """Simsiyah sırt. Omuzdaki iki leke ve ön kenarın ince ışığı temanın rengindedir."""
    m = bpy.data.materials.new(ad); m.use_nodes = True; t = m.node_tree; t.nodes.clear(); n, l = t.nodes, t.links; cik_ = n.new('ShaderNodeOutputMaterial'); p = n.new('ShaderNodeBsdfPrincipled')
    def oz(ad_, k='Fac'): a = n.new('ShaderNodeAttribute'); a.attribute_name = ad_; return a.outputs[k]
    def mat(i, *g, kis=False):
        k = n.new('ShaderNodeMath'); k.operation = i; k.use_clamp = kis
        for j, x in enumerate(g):
            if hasattr(x, 'links'): l.new(x, k.inputs[j])
            else: k.inputs[j].default_value = x
        return k.outputs[0]
    def deger(ad_, v): a = n.new('ShaderNodeValue'); a.name = ad_; a.outputs[0].default_value = v; return a.outputs[0]
    yer = oz('yer', 'Vector')
    def gur(olcek, ayrinti, uzat=(1, 1, 1)):
        mp = n.new('ShaderNodeMapping'); mp.inputs['Scale'].default_value = uzat; l.new(yer, mp.inputs[0]); g = n.new('ShaderNodeTexNoise'); g.inputs['Scale'].default_value = olcek; g.inputs['Detail'].default_value = ayrinti; g.inputs['Roughness'].default_value = .62; l.new(mp.outputs[0], g.inputs['Vector']); return g.outputs[0]
    def esik(x, a, b, tur='SMOOTHSTEP'): r = n.new('ShaderNodeMapRange'); r.interpolation_type = tur; r.inputs['From Min'].default_value = a; r.inputs['From Max'].default_value = b; l.new(x, r.inputs['Value']); return r.outputs[0]
    leke = esik(mat('ADD', oz('leke'), mat('MULTIPLY_ADD', gur(9, 7, (.55, 1.5, 1)), 1.1, -.55)), .04, .72)
    acik = mat('MAXIMUM', mat('MULTIPLY', leke, .5), mat('MULTIPLY', oz('karin'), .62)); mx = n.new('ShaderNodeMix'); mx.data_type = 'RGBA'; mx.inputs[6].default_value = (.0125,) * 3 + (1,); mx.inputs[7].default_value = (.42,) * 3 + (1,); l.new(acik, mx.inputs[0]); l.new(mx.outputs[2], p.inputs['Base Color'])
    p.inputs['Roughness'].default_value = .38; p.inputs['Specular IOR Level'].default_value = .26; b = n.new('ShaderNodeBump'); b.inputs['Strength'].default_value = .14; b.inputs['Distance'].default_value = .012; l.new(gur(26, 5), b.inputs['Height']); l.new(b.outputs[0], p.inputs['Normal'])
    # suyun yüzeyinden sırta düşen ışık ağı, çok silik
    g = n.new('ShaderNodeNewGeometry'); mp = n.new('ShaderNodeMapping'); mp.inputs['Scale'].default_value = (.62, .10, .62); mp.name = 'kay'; l.new(g.outputs['Position'], mp.inputs[0]); ag_ = None
    for i, olc in enumerate((2.3, 3.4)):
        w = n.new('ShaderNodeTexNoise'); w.noise_dimensions = '4D'; w.inputs['Scale'].default_value = olc; w.inputs['Detail'].default_value = 1.2; w.name = 'dalga%d' % i; l.new(mp.outputs[0], w.inputs['Vector']); r = esik(mat('ABSOLUTE', mat('SUBTRACT', w.outputs[0], .5)), .034, 0, 'SMOOTHERSTEP'); ag_ = r if ag_ is None else mat('ADD', ag_, r)
    sirt = mat('SUBTRACT', 1, oz('karin'), kis=True); isik = mat('MULTIPLY_ADD', leke, deger('isik', .7), mat('MULTIPLY', mat('MULTIPLY', ag_, sirt), .020))
    lw = n.new('ShaderNodeLayerWeight'); lw.inputs['Blend'].default_value = .5; ken = mat('MULTIPLY', mat('MULTIPLY_ADD', oz('kenar'), .52, mat('MULTIPLY', mat('POWER', lw.outputs['Facing'], 3.2), .34)), deger('kenar', 1))
    p.inputs['Emission Color'].default_value = (1, 1, 1, 1); l.new(mat('ADD', isik, ken), p.inputs['Emission Strength'])
    s = n.new('ShaderNodeBsdfTransparent'); k = n.new('ShaderNodeMixShader'); ay = n.new('ShaderNodeSeparateXYZ'); l.new(g.outputs['Position'], ay.inputs[0]); l.new(mat('MULTIPLY', deger('gor', 1), mat('MULTIPLY_ADD', mat('SUBTRACT', ay.outputs[2], deger('su', -9)), 12, .5, kis=True)), k.inputs[0]); l.new(s.outputs[0], k.inputs[1]); l.new(p.outputs[0], k.inputs[2]); l.new(k.outputs[0], cik_.inputs[0])
    return m

class Manta(Fitil):
    POZ = 1.0; SEYREK = 1.0; BAS, ON = (.40, .40, .40, 14), .8
    GZL = (3.45, 11.45, 3.05, 1)
    KUCUK = .36                                                        # başına takılanların boyu
    def __init__(self):
        super().__init__(); self.var = 1; self.sx = 1; self.ela = self.elb = np.zeros(3); self.marsuc = np.array([0, -12, 20.0])
        for k in [k for k in self.o if k in ('govde', 'yuz', 'ip', 'alev', 'agiz', 'dil', 'kepce') or k[:-1] in ('goz', 'par', 'pir', 'kapali', 'kol', 'el', 'bot', 'par2', 'biyik')]: bpy.data.objects.remove(self.o.pop(k))
        self.govdem = []; self.kur()
        koy = self.E.koy; self.konan = {}
        def olculu(ad, o, R, s=1): s = s * OLCEK.get(ad, 1); self.konan[ad] = (np.asarray(o, float), np.asarray(R, float), s); return None if ad == 'cubuk' else koy(ad, o, R, s)
        self.E.koy = olculu
        for a, g_ in (('kenarS', .62), ('kenarR', .62)): o = bpy.data.objects[a]; o.lightgroup = 'alev'; o.data.energy *= g_
        self.al.data.shadow_soft_size = self.al2.data.shadow_soft_size = .35
    def goster(self, ad, a):
        if ad in self.o: self.o[ad].hide_render = not a
    def ekle_(self, ad, v, y, m, golge=True):
        me = bpy.data.meshes.new(ad); me.from_pydata(np.asarray(v, float).tolist(), [], [tuple(int(i) for i in f) for f in y]); me.materials.append(m); me.polygons.foreach_set('use_smooth', [True] * len(me.polygons)); o = bpy.data.objects.new(ad, me); bpy.context.collection.objects.link(o); self.o[ad] = o; o.lightgroup = 'alev'
        if not golge: o.visible_shadow = o.visible_diffuse = o.visible_glossy = False
        return o
    def kur(self):
        n = 1 if self.SEYREK >= 1 else .7; self.NS, self.NC = max(16, round(72 * n)), max(10, round(40 * n)); NS, NC = self.NS, self.NC; self.deri = deri(); self.dn = self.deri.node_tree.nodes; self.govdem += ['govde', 'kuyruk', 'boynuz0', 'boynuz1', 'goz0', 'goz1']
        s = self.sp = np.linspace(0, 1, NS + 1); self.onk, self.ark = kubik(s, ONK), kubik(s, ARKA); c = self.cv = .5 - .5 * np.cos(np.linspace(0, pi, NC + 1)); self.kal = .104 * np.exp(-(s / .19) ** 2) + .046 * (1.06 - np.sqrt(s * s + .0036)) ** .9
        pr = np.clip(2.6 * np.sqrt(c) * (1 - c) * (1 + .12 * np.sin(c * pi)), 0, None); self.prof = pr / pr.max(); self.S, self.C = np.meshgrid(np.arange(NS + 1), np.arange(NC + 1), indexing='ij'); self.X0 = self.onk[self.S] + (self.ark[self.S] - self.onk[self.S]) * c[self.C]
        P = self.govde_n(MDUR); q = (NS + 1) * (NC + 1); F = [tuple(i + q * k for i in f) for k in range(4) for f in yuzler(NS + 1, NC + 1, k in (0, 3))]
        _, self.tek, t = np.unique(np.round(P, 6), axis=0, return_index=True, return_inverse=True); t = t.ravel(); F = [tuple(dict.fromkeys(int(t[i]) for i in f)) for f in F]; self.ekle_('govde', P[self.tek], [f for f in F if len(f) > 2], self.deri); self.taban['govde'] = P[self.tek]
        ust = np.repeat([1, 0, 1, 0], q); S = np.tile(np.repeat(s, NC + 1), 4); Y = S * ACIK; X = P[:, 0]; yan = np.repeat([1, 1, -1, -1], q); a = math.radians(30); u = (X - .150) * cos(a) + (Y - .37) * sin(a); v = -(X - .150) * sin(a) + (Y - .37) * cos(a); u = u + .9 * v * v
        leke = 1 - np.sqrt((u / np.where(u > 0, .078, .132)) ** 2 + (v / .228) ** 2); on_ = np.exp(-self.cv[np.tile(np.arange(NC + 1), 4 * (NS + 1))] / .030) * np.clip(1.12 - S, 0, 1) ** .7 * np.clip(S / .10, 0, 1)
        for ad, tur, d in (('leke', 'FLOAT', np.where(ust > 0, leke, -9)), ('kenar', 'FLOAT', on_), ('karin', 'FLOAT', (1 - ust) * np.clip(1.15 - S * 1.05, 0, 1)), ('yer', 'FLOAT_VECTOR', np.stack([X, yan * Y, ust * .5], 1))): self.o['govde'].data.attributes.new(ad, tur, 'POINT').data.foreach_set('value' if tur == 'FLOAT' else 'vector', d[self.tek].astype(np.float32).ravel())
        self.lek = np.array([np.argmax(np.where((ust > 0) & (yan == k), leke, -9)) for k in (1, -1)])
        e = np.stack([np.linspace(0, -1, NK), np.zeros(NK), np.zeros(NK)], 1); self.ekle_('kuyruk', ince_boru(e, np.full(NK, .1)), halkalar(NK, NH), self.deri); b = np.stack([np.linspace(0, 1, 20), np.zeros(20), np.zeros(20)], 1)
        for i in range(2): f = halkalar(20, NH); self.ekle_('boynuz%d' % i, ince_boru(b, np.full(20, .1)), f if i == 0 else [t[::-1] for t in f], self.deri); self.ekle_('goz%d' % i, *kure(.022, .022, .022, 20, 12), self.M['goz']); self.taban['goz%d' % i] = kure(.022, .022, .022, 20, 12)[0]
        # kuyruk ve baş yüzgeçleri küçük boyda da okunsun: kenar ışığından pay alırlar
        for a, k0, k1 in (('kuyruk', .02, .24), ('boynuz0', .04, .16), ('boynuz1', .04, .16)): me = self.o[a].data; me.attributes.new('kenar', 'FLOAT', 'POINT').data.foreach_set('value', np.repeat(np.linspace(k0, k1, len(me.vertices) // NH), NH).astype(np.float32))
        # ışık zerreleri: gövdenin üstünden dağılır, yine orada toplanır
        z = np.random.default_rng(11); self.nz = 260; self.zy = z.integers(0, len(P), self.nz); self.zr = z.random((self.nz, 6)); self.zk = kure(1, 1, 1, 10, 6); w, y = model.cogalt(self.zk[0], self.zk[1], self.nz); self.ekle_('isikz', w, y, isik_mal('zerreis', 1.5, .8), False); self.renk('isikz', 1)
        # dalış: genişleyen halka, iki yana açılan su yayları, damlalar
        self.ekle_('halka_', *model.cogalt(boru(np.stack([np.arange(40.), np.zeros(40), np.arange(40.)], 1), np.ones(40), 8)[0], boru(np.stack([np.arange(40.), np.zeros(40), np.arange(40.)], 1), np.ones(40), 8)[1], 4), isik_mal('su', 1.25, .7), False); self.renk('halka_', 1)
        self.nd = 7; w, y = model.cogalt(*kure(1, 1, 1, 16, 10), self.nd); self.ekle_('damla', w, y, isik_mal('sudamla', .35, 1.5), False); self.renk('damla', 1); self.damv = kure(1, 1, 1, 16, 10)[0]
        self.ucv = kure(1, 1, 1, 24, 14)[0]; self.ekle_('ucisik', *kure(1, 1, 1, 24, 14), isik_mal('ucisik', 1.35, .5), False); self.renk('ucisik', 1) # kuyruğunun ışıklı ucu: kalem ve fırça yerine
        for k in ('isikz', 'halka_', 'damla', 'ucisik'): self.o[k].hide_render = True
        self.tel_ = None
    def renk(self, ad, r): me = self.o[ad].data; a = me.attributes.get('renk') or me.attributes.new('renk', 'FLOAT', 'POINT'); a.data.foreach_set('value', np.broadcast_to(np.asarray(r, np.float32), (len(me.vertices),)).copy())
    # ---------- biçim ----------
    def govde_n(self, p):
        s, S, C = self.sp, self.S, self.C; f = p['mF']; X = self.X0 - p['mS'] * .62 * s[S] ** 1.5; bur = p['mG'] * .30 * s ** 1.3 * np.cos(f - 1.25 * s - .35); dz = bur[S] * (X - (self.onk[S] * .72 + self.ark[S] * .28)); V = []
        for yon, ek, uc in ((1, p['mKa'], p['mUa']), (-1, p['mKb'], p['mUb'])):
            _, y, z, a = kanat(f, p['mG'], ek, uc, self.NS); y = y * (1 - .22 * p['mS'] * s)
            for ust in (1, -1): h = self.kal[S] * self.prof[C] * (1 if ust > 0 else -.62) + (.004 if ust > 0 else -.004) * np.sin(C / self.NC * pi); V.append(np.stack([X, yon * (y[S] - np.sin(a[S]) * h), z[S] + np.cos(a[S]) * h + dz], -1).reshape(-1, 3))
        return np.concatenate(V)
    def uc_n(self, p, yon, ek, uc):
        """Kanat ucunun yeri, gövde ölçüsünde"""
        _, y, z, a = kanat(p['mF'], p['mG'], ek, uc, 18); return np.array([self.onk[-1] - .62 * p['mS'], yon * y[-1] * (1 - .22 * p['mS']), z[-1]])
    def uzan(self, p, hedef, yon, w):
        """Kanat ucunu eşyaya doğru kıvırır: birkaç küçük adım, hep aynı yerden başladığı için kareden kareye sıçramaz"""
        a, b = ('mKa', 'mUa') if yon > 0 else ('mKb', 'mUb'); x = np.array([p[a], p[b]], float); x0 = x.copy(); f = lambda x: self.uc_n(p, yon, *x)
        for _ in range(7):
            r = f(x); J = np.stack([(f(x + [.02, 0]) - r) / .02, (f(x + [0, .02]) - r) / .02], 1); d = np.linalg.solve(J.T @ J + .03 * np.eye(2), J.T @ (hedef - r) - .03 * (x - x0) * .5); x = np.clip(x + d * .7, [-.75, -1.7], [1.15, 2.1])
        p[a], p[b] = x0 + (x - x0) * w
    def dolan(self, a, sap):
        """Kuyruğun sapa sarılan yolu, dünya ölçüsünde: köküden yumuşakça gelir, sapın çevresinde dolanıp ucunda biter"""
        o, ek, x, ra, rb = sap; y = np.cross(ek, x); d = a - o; r = .42; ra, rb = ra + r, rb + r; cev = 2 * pi * math.sqrt((ra * ra + rb * rb) / 2)
        uz = np.linalg.norm(d); tur = float(np.clip((KBOY * GB - max(0, uz - ra) * 1.18) / cev, .75, 2.1)); yon = -1.0 if (d @ x) * (ek @ np.array([0, 0, 1.0]) + .3) > 0 else 1.0
        t0 = math.atan2(d @ y / rb, d @ x / ra) - yon * 1.05; t = np.linspace(0, tur * 2 * pi, 90); th = t0 + yon * t; ad = 1.12 * t / (2 * pi) - .5 * tur; h = o + np.outer(ra * np.cos(th), x) + np.outer(rb * np.sin(th), y) + np.outer(ad * -np.sign(d @ ek + 1e-6), ek)
        t1 = h[1] - h[0]; t1 /= np.linalg.norm(t1); L = np.linalg.norm(h[0] - a); kok = self.R @ np.array([-1.0, 0, 0]); s = np.linspace(0, 1, 50)[:-1, None]; c1, c2 = a + kok * L * .38, h[0] - t1 * L * .42
        k = np.vstack([(1 - s) ** 3 * a + 3 * s * (1 - s) ** 2 * c1 + 3 * s * s * (1 - s) * c2 + s ** 3 * h[0], h]); s = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(k, axis=0), axis=1))]); u = np.linspace(0, 1, NK) * s[-1]; return np.stack([np.interp(u, s, k[:, i]) for i in range(3)], 1)
    def kuyruk_n(self, p, hedef=None, w=0, sap=None, uzat=1.6, giris=None, yan_=None):
        """Kuyruğun yolu ve kalınlığı. Hedef verilirse ucu oraya varır, giris verilirse o yönden girer."""
        f = p['mF']; g = .35 + .65 * min(1, p['mG'] / .75); u = np.linspace(0, 1, NK); du = KBOY / (NK - 1); ay, az = p['mTx'] * u ** 1.1, p['mTz'] * u ** 1.1; top_ = lambda q: np.concatenate([[0], np.cumsum(q[1:] * du)])
        x = -.26 - top_(np.cos(ay) * np.cos(az)); y = g * .030 * np.sin(f - 3.0 * u + .6) * u ** 1.2 + top_(np.sin(ay)); z = .006 + g * .085 * np.sin(f + 1.9 - 2.6 * u) * u ** 1.5 - .05 * u * u + top_(np.sin(az) * np.cos(ay)); e = np.stack([x, y, z], 1)
        if sap is not None and w > 0: e = e * (1 - w) + self.iceri(self.dolan(self.D(e[:1])[0], sap)) * w
        elif hedef is not None and w > 0:
            a = e[0]; d = hedef - a; d = d * (1 + uzat / GB / (np.linalg.norm(d) + 1e-6)); L = np.linalg.norm(d) + 1e-6; h = a + d * min(1, KBOY * .97 / L); L = min(L, KBOY * .97); bol = math.sqrt(max(0, KBOY ** 2 - L ** 2)) * .55; yan = np.array([-d[1], d[0], 0]) / (math.hypot(d[0], d[1]) + 1e-6); yan = yan * ((1 if p['mTx'] >= 0 else -1) if yan_ is None else yan_) + [-.5, 0, 0]
            c1, c2 = a + np.array([-.42, 0, 0]) + yan * bol * .5, h - (d / np.linalg.norm(d) if giris is None else giris) * L * (.22 if giris is None else .42) + yan * bol * (.8 if giris is None else .3); sirt = yum((d[0] - .05) / .35) * (giris is not None); c1[2] += .62 * sirt; c2[2] += .30 * sirt; t = u[:, None]; # öne uzanırken gövdeyi delmez, sırtın üstünden aşar
            k = (1 - t) ** 3 * a + 3 * t * (1 - t) ** 2 * c1 + 3 * t * t * (1 - t) * c2 + t ** 3 * h
            s = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(k, axis=0), axis=1))]); k = np.stack([np.interp(u * s[-1], s, k[:, i]) for i in range(3)], 1); e = e * (1 - w) + k * w
        kal = .031 * w * yum((u - .35) / .25) * np.sqrt(np.clip((1 - u) / .05, 0, 1)) if sap is not None else 0 # sarılan kısmı dolgun
        return e, np.maximum(kal, np.minimum(.066 * (1 - u) ** 2.4 + .0150 * (1 - u) + .0085, .003 + .19 * u) * np.sqrt(np.clip((1 - u) / .03, .02, 1)))
    def boynuz_n(self, p, yon):
        u = np.linspace(0, 1, 20); kv = p['mB'] * u ** 1.2 * 2.6; du = .270 / 19; top_ = lambda q: np.concatenate([[0], np.cumsum(q[1:] * du)]); x = .345 + top_(np.cos(kv)) - .035 * u ** 3; y = .118 + .075 * np.sin(u * pi * .62) - .058 * u ** 2.2; z = .010 - .035 * u - .055 * u ** 2 + .012 * sin(p['mF'] + .8) * u ** 2 - top_(np.sin(kv))
        return np.stack([x, y * yon, z], 1), .058 * (1 - u) ** .70 * (.66 + .34 * np.cos(u * pi * .5)) + .003
    # ---------- poz ----------
    def poz(self, P):
        p = {**FDUR, **MDUR, **P}; p['biy'] = 0; p['amp'] = p['amp'] * .62; self.tak = self.tur = 0; self.by, self.ic, self.var = 1, 0, 1; by = p['by'] * GB
        Ry, Rx, Rz = dony(p['mA']), donx(p['mP']), donz(-p['mY']); R = self.R = Ry @ Rx @ Rz @ M0; yer = np.array([p['mX'], 0, p['mZ']], float); q = p['q']; ez = np.array([1 + .8 * q, 1 + .3 * q, 1 - q])
        self.D = D = lambda v: ((np.asarray(v, float) + [.12, 0, 0]) * by @ R.T) * ez + yer
        self.iceri = ic = lambda v: ((np.asarray(v, float) - yer) / ez) @ R / by - [.12, 0, 0]
        bir = lambda v: np.array(v, float); kal = np.zeros(3); bs, p['bs'] = p['bs'], ''
        bas = D(np.array([[.40, 0, .03], [.46, 0, .05]])); self.KRA = (bas[0][0], bas[0][1] - 3.2, bas[0][2] - 1.0, .62); self.AMP = (bas[1][0], bas[1][1] - .2, bas[1][2] + 2.6); self.konan = {}; el = self.elindeki(p, kal, bir); p['bs'] = bs; tk = 1 if p['mTk'] > .5 else 0; sap = None
        ad = (p['tcR'] if tk else p['tcL']) or p['tcL'] or p['tcR'] or p['ne']
        if ad in self.konan and ad in model.TUT: # tutulacak yerler, eşyanın mantadaki boyuna göre
            o, R_, s = self.konan[ad]; el = np.array(model.TUT[ad], float) * s @ R_.T + o
            if ad in SAP: so, sek, sx_, ra, rb = SAP[ad]; sap = (o + R_ @ np.array(so, float) * s, R_ @ np.array(sek, float), R_ @ np.array(sx_, float), ra * s, rb * s)
        uc = None
        if ad == 'cubuk' and ad in self.konan: # marşmelov sopaya değil, kuyruğunun ucuna takılıdır
            o, R_, s = self.konan[ad]; sap = None; el = np.stack([self.marsuc + R_[:, 0] * .9 * s] * 2); uc = R_[:, 0]
        if el is not None:
            for k, yon, i in (('mWa', 1, 0), ('mWb', -1, 1)):
                if p[k] > 0: self.uzan(p, ic(el[i]), yon, p[k])
        gor = float(np.clip(p['mVar'], 0, 1)); v = gor > .01
        for k in self.govdem: self.goster(k, v)
        self.dn['gor'].outputs[0].default_value = gor; self.dn['su'].outputs[0].default_value = p['mSu'] * K; self.dn['isik'].outputs[0].default_value = max(0, p['mI']) * 1.35; self.dn['kenar'].outputs[0].default_value = (.45 + .55 * min(1.2, max(0, p['mI']) / .7)) * (1 - min(1, p['gg'])); w = p['mF']; self.dn['kay'].inputs['Location'].default_value = (.22 * cos(w), 0, .16 * sin(w))
        for i in range(2): self.dn['dalga%d' % i].inputs['W'].default_value = 3.1 * i + .55 * sin(w)
        G = self.govde_n(p); self.yaz('govde', D(G[self.tek]), True)
        if p['mUk'] > 0: e, r = self.kuyruk_n(p, ic([p['mUx'] - p['x'], p['mUy'], p['mUz'] - p['y']]), p['mUk'], None, 0, None, p['mUe'])
        else: e, r = self.kuyruk_n(p, ic(el[0]) * (1 - p['mTk']) + ic(el[1]) * p['mTk'] if el is not None and p['mTut'] > 0 else None, p['mTut'], sap, 0 if uc is not None else 1.6, uc @ R / 1 if uc is not None else None, -1.0 if tk else 1.0) # yayın yanı tutuş boyunca aynı, mTx sıfırdan geçince ters dönmesin
        self.yaz('kuyruk', D(ince_boru(e, r, .85)), True); self.kuc = D(e[-1:])[0]
        for i, yon in ((0, 1), (1, -1)):
            b, r = self.boynuz_n(p, yon); w_ = ince_boru(b * [1, yon, 1], r, .5) * [1, yon, 1]; self.yaz('boynuz%d' % i, D(w_), True); g_ = D(self.taban['goz%d' % i] + [.375, yon * .172, .030]); self.yaz('goz%d' % i, g_, True); self.goster('goz%d' % i, v and g_[:, 2].min() > p['mSu'])
        L = D(G[self.lek]); self.yisk, self.isk = L[0] + [0, -.8, 0], L[1] + [0, -.8, 0]; n = self.NS * (self.NC + 1); qn = (self.NS + 1) * (self.NC + 1); self.ela, self.elb = D(G[[n, n + 2 * qn]])
        for l, y in zip((self.al, self.al2), (self.yisk, self.isk)): l.location = (y + [0, -3, 0]) * K; l.data.energy = 9 * max(0, p['mI']) ** 1.5 * gor
        self.basi(p, bs if gor > .5 else ''); self.zerreler(p, D(G[self.zy]), gor); self.su(p); self.kuller({**p, 'g1': 0, 'g2': 0, 'kafa': 0}, kal, bir); self.sahnesi(p)
        r = p['mUi'] * gor; self.goster('ucisik', r > .02)
        if r > .02: self.yaz('ucisik', self.ucv * (.30 + .42 * r) + self.kuc + [0, -.5, 0], True)
    def basi(self, p, bs):
        """Kulaklık, mikrofon, bere, gözlük, miğfer: başın arkasından öne doğru yatık oturur"""
        for k in ('kulaklik', 'mikrofon', 'bere', 'gozluk', 'migfer'): self.goster('bs' + k, bs == k)
        self.goster('bssiper', bs == 'migfer')
        if not bs: return
        s = self.KUCUK * p['bsS'] * p['by']; yatik = {'gozluk': .12, 'bere': .55, 'migfer': .6}.get(bs, .62); c, d = cos(yatik), sin(yatik)
        # başın eksenleri: yan, yüzün baktığı yön, tepe (burun ile sırtın arası)
        yan = np.array([0, -1.0, 0]); tepe = np.array([c, 0, d]); on = np.cross(tepe, yan); E_ = np.stack([yan, on, tepe], 1); kon = {'gozluk': (.315, 0, .13), 'bere': (.40, 0, .07), 'migfer': (.33, 0, .02)}.get(bs, (.335, 0, .02)); Rb = donus(p['bsE'])
        f = lambda v, orta, k=1.0: self.D(((v - orta) * s * k @ Rb.T + [0, 0, p['bsY'] * self.KUCUK]) / GB @ E_.T + kon)
        if bs in ('kulaklik', 'mikrofon'): self.yaz('bs' + bs, f(self.taban['bs' + bs], [0, 0, 14]), True)
        elif bs == 'bere': self.yaz('bsbere', f(self.taban['bsbere'], [0, 0, 0], 1.15), True)
        elif bs == 'gozluk': self.yaz('bsgozluk', f(self.taban['bsgozluk'], [0, 0, 0], 1.45), True)
        else:
            self.yaz('bsmigfer', f(self.taban['bsmigfer'], [0, 0, 0], 1.0), True); q = (self.taban['bssiper'] - [0, 0, 1]) * [1, 1, 1.42]; a = 1.22 * p['vis']; ca, sa = cos(a), sin(a); self.yaz('bssiper', f(np.stack([q[:, 0], q[:, 1] * ca + q[:, 2] * sa, q[:, 2] * ca - q[:, 1] * sa + 1], 1), [0, 0, 0], 1.0), True)
    def zerreler(self, p, ev, gor):
        u = p['mZer']; v = u >= 0 and gor < .995 or 0 < u < 1; self.goster('isikz', v)
        if not v: return
        a, b, c, d, e, f = self.zr.T; k = np.clip(u * 1.35 - a * .35, 0, 1); k = yum(k); m = ev.mean(0); yon = ev - m; dag = np.stack([yon[:, 0] * 1.02 + (b - .5) * 8, yon[:, 1] * .5 - 4 * c, yon[:, 2] * .8 + 7 + 15 * d], 1) + m; t = p['mZt']; sal = np.stack([np.sin(t * (1.3 + e) + a * 9), 0 * a, np.cos(t * (1.1 + d) + b * 9)], 1) * (1.6 * (1 - k))[:, None]
        q = dag + (ev - dag) * k[:, None] + sal; q[:, 1] -= 1.5; q[:, 2] = np.maximum(q[:, 2], .4); r = (.16 + .34 * f ** 2) * yum(k / .16) * (1 - .92 * gor); self.yaz('isikz', (self.zk[0][None] * (r + 1e-4)[:, None, None] + q[:, None]).reshape(-1, 3), True)
    def su(self, p):
        z0 = p['mSu'] if p['mSu'] > -50 else 0; t = p['mHal']; v = 0 <= t < .9; self.goster('halka_', v)
        if v:
            l = []; u = t / .9; w = np.linspace(0, 1, 40)
            for yon in (-1, 1): # iki yana açılıp devrilen su yayı
                h = 7.5 * sin(min(1, t / .55) * pi) if t < .55 else 0; x = p['mSuX'] + yon * (2.2 + (5.5 + 9 * u) * w ** .9); l.append(boru(np.stack([x, 0 * w - 1, z0 + h * np.sin(pi * w) ** .8 * (1 - .35 * w) + .1], 1), .34 * np.sqrt(np.clip(np.sin(pi * w), 0, 1)) * max(0, 1 - t / .6) + 1e-3, 8)[0])
            for g, o in ((1, .0), (.55, .16)): # yüzeyde genişleyip sönen iki halka
                q = max(0, t - o); a = w * 2 * pi; ra = (3 + 17 * (1 - math.exp(-q * 3.4))) * g; l.append(boru(np.stack([p['mSuX'] + ra * np.cos(a), ra * .5 * np.sin(a) - 1, 0 * w + z0 + .15], 1), np.full(40, .26 * max(0, 1 - q / (.9 - o)) ** 1.3 * (q > 0) + 1e-3), 8)[0])
            self.yaz('halka_', np.concatenate(l), True)
        t = p['mDam']; v = 0 <= t < .8; self.goster('damla', v)
        if v:
            a, b, c = self.zr[:self.nd, 0], self.zr[:self.nd, 1], self.zr[:self.nd, 2]; vx = np.linspace(-1, 1, self.nd) * 17 + (a - .5) * 5; vz = 34 + 16 * b - 9 * np.abs(np.linspace(-1, 1, self.nd)); z = z0 + vz * t - 66 * t * t; r = (.34 + .42 * c) * np.clip((z - z0) / 1.2, 0, 1) * min(1, t / .05); self.yaz('damla', (self.damv[None] * (r + 1e-4)[:, None, None] + np.stack([p['mSuX'] + vx * t, -3 - 2 * c, z], 1)[:, None]).reshape(-1, 3), True)
