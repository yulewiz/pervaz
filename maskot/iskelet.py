# Maskotların ortak iskeleti. Fitil'in poz dilini konuşur (fitil/hareket.js): aynı hareket listesi her maskotu oynatır.
# Gövde ve tüyler bir kez kurulur; her karede yalnız noktaların yeri değişir. Eşyalar, kül, duman, ışıklar fitil/model.py'den gelir.
from kalip import *
import model
from model import Fitil, buk, YAW, DUR as FDUR
from maskotlar import SIM

def derinlik(f, x0, x1, z0, z1, h=.3):
    """f'nin kameraya bakan yüzü: (x, z) -> y. Bir kez ölçülür, sonra ara değer alınır."""
    xs, zs = np.arange(x0, x1 + h, h), np.arange(z0, z1 + h, h); X, Z = np.meshgrid(xs, zs, indexing='ij'); Y = onde(f, X.ravel(), Z.ravel()).reshape(X.shape)
    def y(x, z):
        i = np.clip((np.asarray(x, float) - x0) / h, 0, len(xs) - 1.001); j = np.clip((np.asarray(z, float) - z0) / h, 0, len(zs) - 1.001); a, b = i.astype(int), j.astype(int); u, w = i - a, j - b
        return (Y[a, b] * (1 - u) + Y[a + 1, b] * u) * (1 - w) + (Y[a, b + 1] * (1 - u) + Y[a + 1, b + 1] * u) * w
    return y

def cati(e):
    """Eğri boyunca eksenler (n, 3, 3): yan, ön, boy"""
    T = np.gradient(e, axis=0); T /= boy(T)[:, None] + 1e-9; N = np.cross(T, A(0, 1, 0)); N /= boy(N)[:, None] + 1e-9; return np.stack([N, np.cross(N, T), T], 1)
def egriye(X, e):
    """Tüyleri (n, k, 3) eğrinin en yakın noktasına bağlar: (sıra, yerel ölçü)"""
    i = ((X[:, None, 0] - e[None]) ** 2).sum(2).argmin(1); return i, np.einsum('nkj,nij->nki', X - e[i][:, None], cati(e)[i])

class Maskot(Fitil):
    SEYREK = 1.0            # tüy sıklığı: küçük çizimde azalır, tüyler o oranda kalınlaşır
    POZ = 1.0               # gövde ışığının çarpanı
    OMUZ = (4.4, -2.6, 12.0); KOL = (1.25, 1.4); EL = (2.0, 1.85, 2.1)
    AYAK = (2.2, 3.0, 1.75); AYAKX, AYAKY, ADIM, KALCA = 2.7, -2.1, .55, (2.3, .2, 5.0); BACAK = 1.35
    GOZ, GOZX, GOZZ, GOZG, BAK = (2.15, 1.25, 2.6), 3.75, 19.5, .42, (.75, .7)
    GOZY, YX = .35, 0       # gözün yüzeye gömülmesi, yüzün orta ekseni
    DIS = (0, 0)            # geniş gövdelerde ellerin yana ve öne payı
    GULN = 11               # gülüş çizgisinin nokta sayısı
    PAR = ((-.62, 1.0, .66), (.68, -1.05, .30))
    AGIZ, AGIZB = 16.5, .72 # ağzın yeri ve boyu
    BACU = 1                # bacağın ayakta bittiği yer (ayağın ortasına çarpan)
    KOLN, KOLP, BACN, BACP = 16, 1, 8, 1 # kol ve bacak borusunun halka sayısı ile boğumları
    def __init__(self):
        super().__init__(); self.var = 1; self.tuyler = {}; self.kolt = {}; self.sonby = 1; self.hep = []
        for k in ('govde', 'yuz', 'ip', 'alev', 'par2a', 'par2b'): bpy.data.objects.remove(self.o.pop(k))
        self.govdem = [k for k in self.govdem if k in self.o]
        for m in ('acik', 'orta', 'kizar', 'kagit', 'ak', 'ekran'): # eşyalar, gövdenin ışık çarpanından etkilenmesin
            for n in self.M[m].node_tree.nodes:
                if n.type == 'BSDF_PRINCIPLED': g = n.inputs['Base Color']; g.default_value = [c / self.POZ for c in g.default_value[:3]] + [1]
                if n.type == 'EMISSION': n.inputs['Strength'].default_value /= self.POZ
        self.koy('gulus', *boru(np.zeros((self.GULN, 3)) + np.arange(self.GULN)[:, None], np.ones(self.GULN), 10), 'agiz'); self.govdem.append('gulus')
        for k in 'ab': n_ = self.BACN; self.koy('bacak' + k, *boru(np.zeros((n_, 3)) + np.arange(n_)[:, None], np.ones(n_), 18), 'el'); self.hep += ['bacak' + k, 'bot' + k, 'kol' + k, 'el' + k]; self.govdem.append('bacak' + k); self.boyat('ak' + k, self.M['goz']); self.boyat('bebek' + k, self.M['par']); e = self.o['bebek' + k]; e.lightgroup = 'ana'; e.visible_diffuse = e.visible_glossy = e.visible_shadow = False
        if self.KOLN != 16:
            for k in 'ab': bpy.data.objects.remove(self.o.pop('kol' + k)); self.koy('kol' + k, *boru(np.zeros((self.KOLN, 3)) + np.arange(self.KOLN)[:, None], np.ones(self.KOLN)), 'el')
        self.BEBEK = ((.78, .3, .86), (-.55, 1.05), 'parlak'); self.kur()

    GZB = None              # gözlüğün ölçüsü; verilmezse gözlerden bulunur
    def gozlugu_kur(self):
        g, x = self.GOZ, self.GOZX; self.GZL = self.GZB or (x, self.GOZZ, min(max(g[0] * 1.36, g[2] * 1.14), x - .6), 0); super().gozlugu_kur()
    def gozluk_y(self): return float(self.yz(self.YX + self.GOZX, self.GOZZ)) + self.GOZY - self.GOZ[1] - .8
    # ---------- parçalar ----------
    def boyat(self, ad, m, renk=None):
        me = self.o[ad].data; me.materials.clear(); me.materials.append(m)
        if renk is not None:
            if 'renk' not in me.attributes: me.attributes.new('renk', 'FLOAT', 'POINT')
            self.renkle(ad, renk)
    def renkle(self, ad, renk): d = self.o[ad].data.attributes['renk'].data; d.foreach_set('value', np.broadcast_to(np.asarray(renk, np.float32), (len(d),)).copy())
    def ag(self, ad, v, y, m, renk=.5, grup=None, golge=True, hep=True):
        """Kalıcı parça: noktaları her karede yaz() ile yerine konur"""
        me = bpy.data.meshes.new(ad); me.from_pydata(np.asarray(v, float).tolist(), [], np.asarray(y).tolist()); me.materials.append(m); me.polygons.foreach_set('use_smooth', [True] * len(me.polygons)); o = bpy.data.objects.new(ad, me); bpy.context.collection.objects.link(o)
        self.o[ad] = o; self.taban[ad] = np.array(v, float); self.boyat(ad, m, renk(np.asarray(v, float)) if callable(renk) else renk); self.govdem.append(ad)
        if hep: self.hep.append(ad)
        if grup: o.lightgroup = grup
        if not golge: o.visible_shadow = o.visible_diffuse = False
        return o
    def tuyle(self, ad, v, y, n, uz, kal=.05, *a, m=None, grup=None, **k):
        X, r, ren = tuy_hesap(v, y, int(n * self.SEYREK), uz, kal / self.SEYREK ** .5, *a, **{'nokta': 4 if self.SEYREK < 1 else 6, **k}); self.tuy_ekle(ad, X, r, ren, m, grup)
    def tuy_ekle(self, ad, X, r, ren, m=None, grup=None):
        o = tuy_koy(X, r, ren, m, ad); self.o[ad] = o; self.tuyler[ad] = X; o['r'] = [float(x) for x in r]; self.govdem.append(ad); self.hep.append(ad)
        if grup: o.lightgroup = grup; o.visible_shadow = o.visible_diffuse = False
    def tuy_yaz(self, ad, X):
        n, k = X.shape[:2]; v = X.reshape(-1, 3)
        if self.tak or self.tur: v = self.don(v)
        c = self.o[ad].data; c.points.foreach_set('position', (self.yer(v) * K).astype(np.float32).ravel())
        if self.by != self.sonby: c.points.foreach_set('radius', np.tile(np.array(self.o[ad]['r']) * K * self.by, n).astype(np.float32))
        c.update_tag()
    def bukt(self, ad, B, X=None): X = self.tuyler[ad] if X is None else X; self.tuy_yaz(ad, B(X.reshape(-1, 3)).reshape(X.shape))
    def goster(self, ad, a): self.o[ad].hide_render = not a or (not self.var and ad in self.govdem)

    def ayak_dili(self, v, s):
        """Dururken yerinde çizilmiş ayağı (ağ ya da tüy) ayaklar()'ın beklediği ölçüye çevirir"""
        a_, d_, h_ = self.AYAK; v = np.asarray(v, float); z = v[..., 2] - h_ * .55; return np.stack([(v[..., 0] - s * self.AYAKX) / a_, (v[..., 1] - self.AYAKY) / d_, np.where(z < 0, z / (.55 * h_), z / h_)], -1)
    def yerine(self, ad, v, y, m, renk):
        """Hazır parçanın yerine yenisini koyar"""
        bpy.data.objects.remove(self.o.pop(ad)); self.govdem.remove(ad)
        if ad in self.hep: self.hep.remove(ad)
        self.ag(ad, v, y, m, renk, hep=ad[:-1] in ('bot', 'el', 'kol', 'bacak'))
    # ---------- poz ----------
    def poz(self, P):
        p = {**FDUR, 'kan': 0, 'uc': 0, 'kuy': 0, 'kyn': 0, 'cic': .35, 'kiz': 0, **P}; self.tak, self.tur, self.by, self.ic, self.var = p['tak'], p['tur'], p['by'], p['ic'], p['var']; kal = np.array([0, 0, p['otur'] * -1.4]); B0 = lambda v: buk(v, p); B = lambda v: buk(v, p) + kal
        for k in self.hep: self.goster(k, True)
        self.govdesi(p, B); self.yuzu(p, B); self.kollar(p, B, self.elindeki(p, kal, B0)); self.ayaklar(p, B); self.isigi(p, B); self.kuller(p, kal, B0); self.sahnesi(p); self.sonby = self.by

    def yuzu(self, p, B):
        """İri parlak gözler, küçük ağız. Yüzdeki tüyler gözün ve ağzın üstünden çekilir."""
        kapali = p['goz'] < .22 or p['gul'] > .5; g = min(p['goz'], 1.14); a = p['ag']; mx = self.YX + p['bakX'] * .45; yer = []
        for k, s in (('a', -1), ('b', 1)):
            gx, gz = self.YX + s * self.GOZX + p['bakX'] * self.BAK[0], self.GOZZ - p['bakY'] * self.BAK[1]; gy = float(self.yz(gx, gz)); self.goster('goz' + k, not kapali); self.goster('kapali' + k, kapali); yer.append((gx, gz)); R = donz(s * self.GOZG)
            for ad, (dx, dz, r), v in (('par', self.PAR[0], g > .45), ('pir', self.PAR[1], g > .6)):
                self.goster(ad + k, not kapali and v)
                if not kapali: self.yaz(ad + k, B(self.taban[ad + k] * [r, r * .35, r * min(1, g)] + [gx + dx + p['bakX'] * .25, gy + self.GOZY - self.GOZ[1] - .06 + abs(dx) * .12, gz + dz * g]))
            if not kapali: self.yaz('goz' + k, B((self.taban['goz' + k] * [self.GOZ[0], self.GOZ[1], self.GOZ[2] * g]) @ R.T + [gx, gy + self.GOZY, gz]))
            else:
                u = np.linspace(-1, 1, 13); yk = 1 if p['gul'] > .5 else -.55; x, z = gx + u * self.GOZ[0] * .93, gz - .35 * yk - .35 + 1.7 * yk * (1 - u * u) * self.GOZ[2] / 2.6; q = np.stack([x, self.yz(x, z) - self.TUYBOY * .75, z], 1); self.yaz('kapali' + k, B(boru(q, uclu(13, .5), 12)[0]))
        self.goster('agiz', a > .06); self.goster('dil', a > .45); self.goster('gulus', a <= .06); b = self.AGIZB; mz = self.AGIZ
        if a > .06:
            z0 = mz - .5 * a * b; my = float(self.yz(mx, z0)); v = self.taban['agiz'] * [(.8 + 1.75 * a) * b, .55, (2.0 * a + .25) * b]; v[:, 2] = np.where(v[:, 2] > 0, v[:, 2] * .34, v[:, 2]); self.yaz('agiz', B(v + [mx, my - .1, z0]))
            self.yaz('dil', B(self.taban['dil'] * [1.2 * a * b, .32, .66 * a * b] + [mx, my - .42, z0 - 1.35 * a * b]))
        else: x, z, r = self.gulus_yolu(mx, mz, b); self.yaz('gulus', B(boru(np.stack([x, self.yz(x, z) - self.TUYBOY * .9, z], 1), r, 10)[0]))
        def olmaz(P):
            m = (np.abs(P[:, 0] - mx) < (1.9 + 1.6 * a) * b) & (np.abs(P[:, 2] - mz + 1.1 * a * b - .25) < (.95 + 1.5 * a) * b)
            if not kapali:
                for x, z in yer: m |= ((P[:, 0] - x) / (self.GOZ[0] + .22)) ** 2 + ((P[:, 2] - z) / ((self.GOZ[2] + .18) * g)) ** 2 < 1
            return m & (P[:, 1] < 0)
        self.yuz_tuyu(B, olmaz)
    def gulus_yolu(self, mx, mz, b): u = np.linspace(-1, 1, self.GULN); return mx + u * 1.4 * b, mz + .75 * b * u * u, uclu(self.GULN, .33 * b)
    def yuz_tuyu(self, B, olmaz):
        X = self.tuyler.get('t_bas')
        if X is None: return
        m = olmaz(X[:, 0]); X = X.copy(); X[m] = X[m][:, :1] * [.9, .82, 1] + [0, 0, self.GOZZ * 0]; self.bukt('t_bas', B, X)

    def kol_tuyu(self, n, uz, kal=.045, renk=.96, dag=.26, tara=.5, tohum=30):
        """Kolun tüyü: kolun kendi ölçüsünde (boy, açı) saklanır, kol nasıl kıvrılırsa öyle yatar"""
        n = int(n * self.SEYREK); z = np.random.default_rng(tohum); k = 4; s = np.linspace(0, 1, k); r = kal / self.SEYREK ** .5 * (1 - s ** 2 * .85)
        for i, a in enumerate('ab'):
            self.kolt[a] = (z.random(n) ** .9, z.random(n) * 2 * pi, z.normal(size=(n, 3)) * dag, uz * (.72 + .5 * z.random(n)), tara, s); t_ = self.kolt[a][0]; self.tuy_ekle('t_kol' + a, np.zeros((n, k, 3)), r, (renk(t_) if callable(renk) else renk) * (.88 + .24 * z.random(n)))
    DIR = (0, 0, 0) # ışığını örten kolun dirseği
    def kollar(self, p, B, el):
        for k, s, ac, u, one in (('a', -1, p['sol'], p['solU'], p['solO']), ('b', 1, p['sag'], p['sagU'], p['sagO'])):
            om, oF = B(np.array([[s * self.OMUZ[0], self.OMUZ[1], self.OMUZ[2]], [s * 9.0, -2.6, 11.4]])); L = 6.6 * u; c1 = p['eg'] * .5
            yn = np.array([s * sin(ac) * cos(c1), 0, -cos(ac)]); one_ = min(.95, .30 + one); yn = yn * math.sqrt(1 - one_ ** 2) + np.array([0, -one_, 0])
            # el, Fitil'in elinin gittiği yere gider: kaldırınca simgeyi tam yerinden tutar. Sarkarken kendi gövdesine, yüzünde kendi yüzüne yaklaşır
            uc = oF + yn * L + (om - oF) * float(yumusak(-.15, .85, np.cos(ac))) * .92; uc[2] += (self.AGIZ - 9.4) * float(yumusak(.34, .48, one) * yumusak(.72, .95, -ac))
            uc = uc + np.array([s * self.DIS[0], -self.DIS[1], 0]) * float(yumusak(1.0, -.2, np.cos(ac)) * yumusak(.5, .3, one)); w = p['tuL'] if s < 0 else p['tuR']
            if w > 0 and el is not None: h = el[0 if s < 0 else 1]; yo = h - om; uc = uc + (h - yo / (np.linalg.norm(yo) + 1e-6) * 1.2 - uc) * w
            sark = np.array([s * .7, -.25, -.55]) * (1 - .4 * abs(sin(ac))); o = (om + uc) / 2 + sark; o = o + self.altan(w, s, uc) if w > 0 and p['tcL' if s < 0 else 'tcR'] not in ('', 'arka') else o + np.array([-6.0, 24, 12]) * w if w > 0 and s < 0 and p['tcL'] == 'arka' else o; o = o + np.array(self.DIR) * w if w > 0 and s < 0 and p['tcL'] == 'nokta' else o; t = np.linspace(0, 1, self.KOLN)[:, None]; e = (1 - t) ** 2 * om + 2 * t * (1 - t) * o + t ** 2 * uc; r = np.linspace(*self.KOL, self.KOLN) * self.KOLP; self.yaz('kol' + k, boru(e, r)[0]); self.kol_yaz(k, e, r)
            y2 = uc - e[-1 - self.KOLN // 8]; y2 /= np.linalg.norm(y2) + 1e-9; x2 = np.cross([0, 1.0, 0], y2); x2 /= np.linalg.norm(x2) + 1e-9; R = np.stack([x2, np.cross(y2, x2), y2]); c = uc + y2 * self.EL[2] * .3; setattr(self, 'el' + k, c); self.eli(k, s, c, R, y2)
    def eli(self, k, s, c, R, y2): self.yaz('el' + k, (self.taban['el' + k] * self.EL) @ R + c); self.el_yaz(k, R, c)
    def el_yaz(self, k, R, c):
        X = self.tuyler.get('t_el' + k)
        if X is not None: self.tuy_yaz('t_el' + k, (X.reshape(-1, 3) @ R + c).reshape(X.shape))
    def kol_yaz(self, k, e, r):
        if k not in self.kolt: return
        t, a, dag, uz, tara, s = self.kolt[k]; m = len(e); i = t * (m - 1.001); j = i.astype(int); f = (i - j)[:, None]; T = np.gradient(e, axis=0); T /= boy(T)[:, None] + 1e-9; P = e[j] * (1 - f) + e[j + 1] * f; Q = T[j] * (1 - f) + T[j + 1] * f; N = np.cross(Q, A(0, 1, 0)); N /= boy(N)[:, None] + 1e-9; M = np.cross(N, Q)
        D = np.cos(a)[:, None] * N + np.sin(a)[:, None] * M; yo = D + dag + Q * tara; yo /= boy(yo)[:, None]; R = (r[j] * (1 - f[:, 0]) + r[j + 1] * f[:, 0] - .12)[:, None]; self.tuy_yaz('t_kol' + k, (P + D * R)[:, None] + yo[:, None] * (uz[:, None] * s)[:, :, None])

    def ayaklar(self, p, B):
        yw = p['yon'] * YAW * .8; o = p['otur']; a_, d_, h_ = self.AYAK; ad = self.ADIM
        for k, s, x, y, e in (('a', -1, p['aX'], p['aY'], p['aE']), ('b', 1, p['bX'], p['bY'], p['bE'])):
            v0 = self.taban['bot' + k]; X = self.tuyler.get('t_bot' + k); m = len(v0); v = (v0 if X is None else np.vstack([v0, X.reshape(-1, 3)])) * [a_, d_, h_]; v[:, 1] += self.AYAKY + .6; v[:, 2] = np.where(v[:, 2] < 0, v[:, 2] * .55, v[:, 2]) + h_ * .55
            if o > 0: c, d = cos(-.95 * o), sin(-.95 * o); v = np.stack([v[:, 0], v[:, 1] * c - v[:, 2] * d, v[:, 1] * d + v[:, 2] * c], 1); v[:, 2] -= v[:m, 2].min(); v[:, 1] -= 5.6 * o
            a = yw + s * .16 * (1 - o); c, d = cos(a), sin(a); v[:, 0] += s * (self.AYAKX + .5) * o; v = np.stack([v[:, 0] * c - v[:, 1] * d, v[:, 0] * d + v[:, 1] * c, v[:, 2]], 1); b = e * (1 - o); c, d = cos(b), sin(b); v = np.stack([v[:, 0] * c + v[:, 2] * d, v[:, 1], v[:, 2] * c - v[:, 0] * d], 1)
            c, d = cos(yw), sin(yw); yer = np.array([(s * self.AYAKX * c + x * ad) * (1 - o), (s * self.AYAKX * d - .6) * (1 - o), y * ad ** .5 + o * (.15 + max(0, e) * 1.6)]); self.yaz('bot' + k, v[:m] + yer)
            if X is not None: self.tuy_yaz('t_bot' + k, (v[m:] + yer).reshape(X.shape))
            h = B(np.array([[s * self.KALCA[0], self.KALCA[1], self.KALCA[2]]]))[0]; u = v[:m].mean(0) * self.BACU + yer + [0, .3, h_ * .2]; t = np.linspace(0, 1, self.BACN)[:, None]; self.yaz('bacak' + k, boru(h * (1 - t) + u * t, np.linspace(self.BACAK * 1.1, self.BACAK, self.BACN) * self.BACP, 18)[0])

    def basakul(self, p, kal, B):
        k = p['kafa']; self.goster('kepce', k > .02 and p['var'])
        if k > .02:
            v, N, alt0 = self.taban['kepce'], self.kepN, self.KUL; a = np.arctan2(v[:, 0], -v[:, 1]); kab = .5 * np.sin(4 * a + 1) + .35 * np.sin(9 * a + 2) + .25 * np.sin(17 * a); alt = alt0 + 1.0 * kab + 2.0 * np.clip(np.cos(a), 0, 1) ** 1.5 - 1.6 * (k - .6)
            c = yumusak(-.4, 1.6, v[:, 2] - alt) * (2.0 + .35 * np.sin(6 * a + v[:, 2]) + .3 * np.sin(11 * a - v[:, 2] * 2)) * k + .3 - 3.0 * (1 - yumusak(-1.2, .6, v[:, 2] - alt)); self.yaz('kepce', B(v + N * c[:, None]) + kal)
    def kul_kur(self, v, y, alt):
        """Başa dökülen kül başın kendi biçimini izler"""
        bpy.data.objects.remove(self.o.pop('kepce')); self.koy('kepce', v, np.asarray(y).tolist(), 'kul'); self.kepN = normaller(np.asarray(v, float), y)[0]; m = np.asarray(v).mean(0); self.kepN *= np.sign(((np.asarray(v) - m) * self.kepN).sum(1).mean()); self.KUL = alt
    # ampulün içindeki tel: alevi olmayan maskotlarda ışığı bu verir
    def tel(self, p, B):
        v = p['amp'] > .02 and p['alev'] > .02; self.goster('tel', v)
        if v: q = B(np.array([self.AMP[:3], [self.AMP[0], self.AMP[1], self.AMP[2] + 9.8 * p['amp']]])); a = min(1.3, p['alev']); self.yaz('tel', self.taban['tel'] * [2.1 * a * p['amp'], 1.6 * a * p['amp'], 2.7 * a * p['amp']] + q[1])
    def tel_kur(self): self.ag('tel', *kure(1, 1, 1, 30, 20), isik_mal('tel', 1.5, .7), 1, 'alev', golge=False, hep=False)
    # köz: gövdesi külken ya da ışığı yerinden fırlayınca görünen ışık topu
    def koz_kur(self): self.ag('koz', *kure(1, 1, 1, 36, 24), isik_mal('opal', 1.5, .62, cam=.10), 1, 'alev', golge=False, hep=False)
    def koz(self, p, c, dy=0):
        """Görünüyorsa yerini, görünmüyorsa None verir. c: ışığın kendi yeri"""
        a = p['alev']; uc = abs(p['alX']) + abs(p['alY']); v = a > .015 and (not p['var'] or uc > .4); self.o['koz'].hide_render = not v
        if not v: return None
        if p['var']: r = 1.7 * min(1, uc / 4) * a; yer = np.asarray(c) + [p['alX'], 0, p['alY'] + dy * min(1, uc / 6)]
        else: r = .35 + 1.5 * a ** .6; yer = np.array([.3, -3.2, 7.4 * p['kul'] + .9 + a])
        self.yaz('koz', self.taban['koz'] * r * (1 + .03 * p['kv']) + yer, True); self.renkle('koz', .05 + .95 * min(1, a) ** 1.4 * (.96 + .3 * p['bv'])); return yer
    def lambalar(self, yerler, guc):
        for l, y in zip((self.al, self.al2), yerler): l.location = np.asarray(y) * K; l.data.energy = guc; l.data.shadow_soft_size = .25
