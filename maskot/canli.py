# Hareket eden maskotlar. Biçimleri maskotlar.py'deki onaylı prototiplerle aynıdır.
from iskelet import *

def birlestir(l):
    """[(v, y, ...)] -> tek ağ ve her noktanın kaçıncı parçaya ait olduğu"""
    v, y, k, n = [], [], [], 0
    for i, (a, b) in enumerate(l): v.append(a); y += [tuple(q + n for q in f) for f in b]; k.append(np.full(len(a), i)); n += len(a)
    return np.vstack(v), y, np.concatenate(k)

# ==================== PERVANE ====================
class Pervane(Maskot):
    KRA, BERE = (0, -6.4, 12.7, .80), (-1.5, -1.2, 23.4, .78, -.22); MIG = (0, -.6, 22.6, .86, 1, .74, 1.0, 1); SIP = 0 # kravatın düğümü ve berenin oturduğu yer
    POZ = 1.28; TUYBOY = .55
    BAS, AMP, ON, BIY = (.80, .74, .66, 19.4), (0, -.2, 26.6), .8, (16.3, .62)
    def kur(self):
        pel = mal('peluş', .8, .3); h = .3 if self.SEYREK >= 1 else .42
        fg = lambda P: ekle(elips(P, (0, .5, 9.4), (5.1, 4.6, 6.0)), top(P, (0, .3, 5.8), 4.4), 2); v, y = yuzey(fg, (-7, -6, 0), (7, 7, 17), h); self.ag('p_govde', v, y, pel, .85)
        self.tuyle('t_govde', v, y, 26000, 1.05, .05, lambda P: .66 + .32 * yumusak(3, 11, P[:, 2]), lambda P: A(0, -.1, -.85), .24, obek=.12, tohum=3)
        fb = lambda P: ekle(ekle(elips(P, (0, -.6, 20.2), (7.3, 6.0, 5.7)), top(P, (-4.2, -2.6, 18.2), 3.2), 2.4), top(P, (4.2, -2.6, 18.2), 3.2), 2.4); v, y = yuzey(fb, (-9, -8, 13), (9, 7, 27), h); self.ag('p_bas', v, y, pel, .9); self.yz = derinlik(fb, -8, 8, 13, 26.5); self.yuz_y = lambda x, z: float(self.yz(x, z)) - .5; self.kul_kur(v, y, 21.0)
        self.tuyle('t_bas', v, y, 46000, lambda P: .55 + .75 * yumusak(20, 25, P[:, 2]) + .5 * yumusak(5, 8, np.abs(P[:, 0])), .045, .98, lambda P: np.stack([P[:, 0] * .11, 0 * P[:, 0] - .1, .1 * (P[:, 2] - 20)], 1), .26, obek=.18, tohum=5)
        fy = lambda P: elips(P, (0, 0, 13.7), (6.6, 5.2, 2.0)); v, y = yuzey(fy, (-8, -7, 11), (8, 7, 17.5), h); self.ag('p_yaka', v, y, pel, .9); self.tuyle('t_yaka', v, y, 24000, 1.45, .05, .98, lambda P: np.stack([P[:, 0] * .12, P[:, 1] * .10, 0 * P[:, 0] - .30], 1), .24, obek=.10, tohum=8)
        el = mal('el_', .55, .3, ss=.2)
        for k in 'ab': self.boyat('kol' + k, pel, .7); self.boyat('bacak' + k, pel, .62); self.boyat('el' + k, el, .60); self.boyat('bot' + k, el, .50)
        self.kol_tuyu(5200, .62); self.duyarga(); self.kanatlar(); self.tel_kur()
    # duyargalar: kıvrık sap, iki yana ince tüyler, uçta ışık
    def duyarga(self):
        self.duy = {}; sap = mal('sap', .6, .2)
        for k, s in (('a', -1), ('b', 1)):
            e = egri([(s * 1.9, -3.0, 25.0), (s * 2.9, -3.8, 27.2), (s * 5.0, -4.2, 28.9), (s * 7.6, -4.2, 29.3), (s * 9.5, -4.0, 28.0), (s * 9.7, -3.9, 26.4)], 9); n = len(e); w = np.linspace(0, 1, n); l = [boru(e, .34 - .12 * w, 12)]; wl = [np.repeat(w, 12)]; T = np.gradient(e, axis=0); T /= boy(T)[:, None]; M = np.cross(T, A(0, 1, 0)); M /= boy(M)[:, None]; zr = np.random.default_rng(9)
            for i in range(7, n - 3, 2):
                uz = (1.95 * sin(pi * min(1, (i - 5) / (n - 7)) ** .8) + .2) * (.84 + .3 * zr.random())
                for q_ in (-1, 1): q = np.linspace(0, 1, 7)[:, None]; b = boru(e[i] + (M[i] * q_ * (.95 * q - .22 * q ** 2.5) + T[i] * (.35 * q + .55 * q ** 2)) * uz + A(0, .15, 0) * q, .19 * (1 - .82 * q[:, 0] ** 1.3), 6); l.append(b); wl.append(np.full(len(b[0]), w[i]))
            v, y, kac = birlestir(l); self.ag('duy' + k, v, y, sap, np.where(kac == 0, .34, .66)); self.duy[k] = (s, np.concatenate(wl), e)
            self.ag('opal' + k, *kure(1, 1, 1, 36, 24), isik_mal('opal', 1.5, .62, cam=.10), 1, 'alev', golge=False, hep=False)
    def duy_buk(self, v, w, s, p):
        """Sallanma ve kısılma: dibinden ucuna artan dönme"""
        yakin = max(0, -s * sin(p['yon'] * YAW)) * max(0, cos(p['tur'])); a = (p['fit'] - .14) * 1.05 * w ** .8 + s * np.clip(1 - p['dik'] - .62 * yakin + .42 * (1 - cos(p['tak'])), -.8, .95) * 1.15 * w ** .5; k = A(s * 1.9, -3, 25); q = v - k; c, d = np.cos(a), np.sin(a); return np.stack([q[:, 0] * c + q[:, 2] * d, q[:, 1], q[:, 2] * c - q[:, 0] * d], 1) + k
    # kanatlar
    def kanatlar(self):
        self.kn = {}; kad = mal('kadife', .75, .55, doku=.12, olcek=40)
        for ad, N, kok, y0, taban, cz, ben, th in (('u', [(3, 13.2), (6.2, 19.2), (10.8, 22.6), (15.0, 22.2), (16.4, 18.6), (14.6, 14.2), (10.2, 11.2), (5.6, 10.8)], (2.6, 13.4), 3.0, .13, 7, (12.2, 18.4, 1.75), 31), ('d', [(3, 11.4), (7.6, 12.4), (12.2, 11.2), (14.4, 7.6), (13.2, 3.8), (10.0, 2.4), (6.6, 4.6)], (2.6, 11.6), 3.9, .10, 6, (10.8, 6.6, 1.15), 33)):
            d = egri(np.vstack([N, N[:1]]), 44 if self.SEYREK >= 1 else 22)[:-1]; nu, nv = len(d), 90 if self.SEYREK >= 1 else 46; r = np.linspace(0, 1, nv); dis = A(*kok); C = d.mean(0) * .55 + dis * .45; q = (C[None, None] + (d[None] - C) * r[:, None, None]).reshape(-1, 2); rr = np.repeat(r, nu); ac = np.arctan2(q[:, 1] - dis[1], q[:, 0] - dis[0]); uzk = boy(q - dis); dam = np.abs(np.sin(ac * cz)) ** .35
            dy = y0 + .15 * np.maximum(q[:, 0], 0) + .34 * np.sin(uzk * .32) + .16 * (1 - dam) * (rr < .97); kal = .20 * np.sqrt(np.clip(1 - rr ** 6, 0, 1)) + .02; kenar = yumusak(.80, .90, rr); ren = taban * (1 + .8 * yumusak(.3, .8, rr)) * (.72 + .28 * dam); ren = ren * (1 - kenar) + .60 * kenar; bx, bz, br = ben; kar = lambda x, y, m: x * (1 - m) + y * m
            e = boy((q - A(bx, bz)) * A(1, .86)); ren = kar(ren, .74, yumusak(br + .1, br - .1, e)); ren = kar(ren, .04, yumusak(br * .66 + .1, br * .66 - .1, e)); ren = kar(ren, .85, yumusak(br * .26 + .08, br * .26 - .08, boy(q - A(bx + .12, bz + .2)))); f = np.array(izgara(nu, nv)); ren = np.concatenate([ren, ren])
            for k, s in (('a', -1), ('b', 1)):
                V = np.vstack([np.stack([q[:, 0], dy - kal, q[:, 1]], 1), np.stack([q[:, 0], dy + kal, q[:, 1]], 1)]); f1, f2 = f, f[:, ::-1] + nu * nv
                if s > 0: f1, f2 = f1[:, ::-1], f2[:, ::-1]
                self.ag('kn' + ad + k, V * [s, 1, 1], np.vstack([f1, f2]), kad, ren); self.kn[ad + k] = (s, V, ren)
                ke = np.arange(nu) + nu * (nv - 2); bant = np.array([(a, b, b + nu, a + nu) for a, b in zip(ke, np.roll(ke, -1))])
                def disa(P, C=C, y0=y0): h = P - A(C[0], y0 + 1.4, C[1]); h[:, 1] *= .2; return h / (boy(h)[:, None] + 1e-6) * 3.2
                self.tuyle('t_kn' + ad + k, V, bant, 3600, .95, .05, .80, disa, .16, tohum=th + (s > 0)); o = self.o['t_kn' + ad + k]; b = np.zeros(len(self.tuyler['t_kn' + ad + k]), np.float32); o.data.attributes['renk'].data.foreach_get('value', b); self.kn['t' + ad + k] = b
    def govdesi(self, p, B):
        for k in ('p_govde', 'p_bas', 'p_yaka'): self.yaz(k, B(self.taban[k]))
        for k in ('t_govde', 't_yaka'): self.bukt(k, B)
        # kanat: kökü x=2'dedir, arkaya katlanır; ezilince yana az taşar
        q = p['q']; dar = (1 + .3 * max(q, 0)) / (1 + 1.05 * max(q, 0)); sol = 1 - .72 * float(yumusak(.15, 1.0, p['kan']))
        for ad in 'ud':
            f = (p['kan'] if ad == 'u' else p['kan'] * .82) * .95 - .12; c, d = cos(f), sin(f); kat = lambda V, s: np.stack([s * (2 + (V[..., 0] - 2) * c) * dar, V[..., 1] + (V[..., 0] - 2) * d, V[..., 2]], -1)
            for k in 'ab': s, V, ren = self.kn[ad + k]; self.yaz('kn' + ad + k, B(kat(V, s))); self.renkle('kn' + ad + k, ren * sol); self.bukt('t_kn' + ad + k, B, kat(self.tuyler['t_kn' + ad + k], s)); self.renkle('t_kn' + ad + k, self.kn['t' + ad + k] * sol)
        self.uclar = []
        for k in 'ab': s, w, e = self.duy[k]; self.yaz('duy' + k, B(self.duy_buk(self.taban['duy' + k], w, s, p))); self.uclar.append(self.yer(self.don(B(self.duy_buk(e[-1:], np.ones(1), s, p))))[0])
    def isigi(self, p, B):
        """Alevin parlaklığı duyarga uçlarına geçer; gövdesi yokken köz, külün tepesindedir"""
        a = p['alev']; r = 1.25 * (.70 + .30 * min(1, a)) if a < 1 else 1.25 * a ** .95; yerler = []
        for i, k in enumerate('ab'):
            v = p['var'] or i == 0 and a > .015; self.o['opal' + k].hide_render = not v; c = self.uclar[i] + [p['alX'] * (1 if i else -1), 0, p['alY']]
            if not p['var']: c = np.array([.3, -3.2, 7.4 * p['kul'] + .9 + a]); r = .35 + 1.5 * a ** .6
            self.yaz('opal' + k, self.taban['opal' + k] * r * (1 + .03 * p['kv']) + c, True); self.renkle('opal' + k, .05 + .95 * min(1, a) ** 1.4 * (.96 + .3 * p['bv'])); yerler.append(c + [0, -1.0, 0])
        self.isk = yerler[1]; self.yisk = yerler[0]
        self.lambalar(yerler, 20 * min(a, 1.9) ** 1.5 * p['iv'] * (1 if p['var'] else .8)); self.tel(p, B)

# ==================== TÜPLÜ ====================
def bogum(n, k=6): return 1 + .17 * np.cos(np.arange(n) * 2 * pi / k)
class Tuplu(Maskot):
    KRA, BERE = (0, -4.7, 10.9, .74), (-8.5, -1.0, 27.6, .95, -.28); MIG = (0, -.6, 25.9, 1.14, 1.15, .74, 1.22, -1); SIP = 0 # kravatın düğümü ve berenin oturduğu yer
    POZ = 1.0; TUYBOY = .1; GZ = 20.4; G, HH = 13.2, 8.3
    BAS, AMP, ON, BIY = (1.24, 1.0, 1.0, 21.0), (0, -.2, 30.2), 1, (18.9, .62)
    OMUZ = (6.0, .2, 10.4); DIS = (2.4, 0); KOLN = 66; KOL = (.72, .72); KOLP = bogum(66); EL = (1, 1, 1)
    AYAK, AYAKX, AYAKY, ADIM, KALCA, BACAK = (2.5, 3.5, 1.9), 3.4, -1.3, .55, (3.2, .3, 5.0), .80; BACN = 42; BACP = bogum(42) / np.linspace(1.1, 1, 42)
    AGIZ, AGIZB = 19.2, .8
    def kur(self):
        ince = self.SEYREK >= 1; h = .24 if ince else .34; gz, G, HH = self.GZ, self.G, self.HH; sat, krom, deri, las = mal('saten', .30, kaplama=.35, kappur=.18, doku=.02, olcek=60), mal('krom', .2, metal=1), mal('deri', .5, .1), mal('lastik', .42, .15, kaplama=.15, kappur=.3)
        for k in 'ab':
            for a in ('goz', 'par', 'pir', 'kapali'): bpy.data.objects.remove(self.o.pop(a + k)); self.govdem.remove(a + k)
        for a in ('agiz', 'dil', 'gulus'): bpy.data.objects.remove(self.o.pop(a)); self.govdem.remove(a)
        def fkasa(P): # önü geniş, arkaya doğru toplanan tüp
            a = yumusak(1.5, 9.5, P[:, 1]); Q = P.copy(); Q[:, 0] = P[:, 0] * (1 + .42 * a); Q[:, 2] = gz + (P[:, 2] - gz) * (1 + .48 * a)
            return cikar(kutu(Q, (0, 1.6, gz), (G, 6.8, HH), 3.4) * .82, kutu(P, (0, -6.4, gz), (G - 1.55, 2.6, HH - 1.55), 2.9), .5)
        v, y = yuzey(fkasa, (-15, -8, 10), (15, 11, 30), h); self.ag('k_kasa', v, y, sat, .105); self.kul_kur(v, y, 27.0)
        th = np.linspace(0, 2 * pi, 181); us = 2 / 5.2; a, b = G - 1.42, HH - 1.42; self.boru_ag('k_cizgi', np.stack([np.sign(np.cos(th)) * a * np.abs(np.cos(th)) ** us, 0 * th - 4.95, gz + np.sign(np.sin(th)) * b * np.abs(np.sin(th)) ** us], 1), .17, krom, .75, 10)
        # ekran: bombeli cam. Yüz, her karede noktaların ışığıyla çizilir
        nx, nz = (260, 170) if ince else (150, 98); a, b = G - 1.75, HH - 1.75; X, Z = np.meshgrid(np.linspace(-1, 1, nx), np.linspace(-1, 1, nz)); q = np.stack([X.ravel(), Z.ravel()], 1); m = np.abs(q).max(1) + 1e-9; u = q * (m / ((np.abs(q) ** 5).sum(1) ** .2 + 1e-9))[:, None]; self.sx, self.sz = u[:, 0] * a, u[:, 1] * b; self.sr = np.clip((u ** 2).sum(1) * .6, 0, 1)
        self.ag('k_ekran', np.stack([self.sx, -4.1 - 1.25 * (1 - self.sr), self.sz + gz], 1), np.array(izgara(nx, nz, False))[:, ::-1], ekran_mal(), .02, 'alev'); self.o['k_ekran'].data.attributes.new('isik', 'FLOAT', 'POINT')
        self.yz = lambda x, z, a=a, b=b: -4.1 - 1.25 * (1 - .6 * ((np.asarray(x) / a) ** 2 + ((np.asarray(z) - gz) / b) ** 2)); self.yuz_y = lambda x, z: float(self.yz(x, z)) + .05
        # taşıma kulpu, anten
        s_ = np.linspace(-1, 1, 40); self.boru_ag('k_kulp', np.stack([s_ * 5.6, 0 * s_ + 1.2, gz + HH - .5 + 2.35 * np.clip(1 - np.abs(s_) ** 4.5, 0, 1) ** .8], 1), .62, deri, .30, 20)
        for k, s in (('a', -1), ('b', 1)): v, y = kure(1.05, 1.05, .7, 28, 18); self.ag('k_pim' + k, v + A(s * 5.5, 1.2, gz + HH - .1), y, krom, .7)
        v, y = kure(1.5, 1.5, .9, 32, 20); self.KK = A(8.4, 2.2, gz + HH - .3); self.ag('k_yuva', v + self.KK, y, deri, .10); w = np.linspace(0, 1, 16); self.boru_ag('k_anten', np.stack([0 * w, 0 * w, w], 1), np.where(w < .5, .34, .23), krom, .85, 14); self.ag('k_uc', *kure(.72, .72, .72, 26, 18), krom, .9)
        # gövde, kuşak, düğme, ızgara
        fg = lambda P: kutu(np.stack([P[:, 0] * (1 + .018 * (P[:, 2] - 4)), P[:, 1], P[:, 2]], 1), (0, .8, 8.1), (6.4, 4.4, 4.3), 2.6); v, y = yuzey(fg, (-8, -6, 2), (8, 7, 14), h); self.ag('k_govde', v, y, sat, lambda V: .105 + .50 * yumusak(6.75, 6.65, V[:, 2]))
        fku = lambda P: np.maximum(fg(P) - .13, np.abs(P[:, 2] - 6.7) - .17); v, y = yuzey(fku, (-7, -4.4, 6.2), (7, 6, 7.2), .11 if ince else .14); self.ag('k_kusak', v, y, krom, .72)
        dy = float(onde(fg, -1.9, 9.5)[0]); dug = lambda v: v @ np.array([[1, 0, 0], [0, 0, 1], [0, -1, 0]]).T + A(-1.9, dy, 9.5)
        v, y = torna(egri([(.02, .62), (.75, .60), (1.05, .45), (1.12, .1), (1.12, -.2)], 8), 60); self.ag('k_dug', dug(v), y, deri, .06); v, y = torna(egri([(1.22, -.2), (1.22, .16), (1.40, .24), (1.58, .14), (1.62, -.2)], 6), 60); self.ag('k_dugc', dug(v), y, krom, .8)
        self.boru_ag('k_ibre', np.stack([-1.9 + np.linspace(.1, .55, 6), np.full(6, dy - .66), 9.5 + np.linspace(.12, .66, 6)], 1), .12, las, .85, 8)
        x = np.linspace(1.0, 4.0, 14)
        for i in range(3): self.boru_ag(f'k_iz{i}', np.stack([x, onde(fg, x, 0 * x + 8.55 + i * .95) - .02, 0 * x + 8.55 + i * .95], 1), uclu(14, .20), deri, .012, 8)
        # eldiven: kolun ekseni z, başparmak +x yanında; bot: kesik burunlu kauçuk
        fe = lambda P: ekle(ekle(top(P, (0, 0, .28), 1.75), kapsul(P, (.9, -.5, -.05), (2.1, -.7, .95), .75, .62), .5), kapsul(P, (0, 0, -1.32), (0, 0, -.32), 1.25, 1.35), .3); ve, ye = yuzey(fe, (-3.5, -3.5, -4), (4, 3.5, 3.5), .2 if ince else .28)
        fb = lambda P: cikar(ekle(elips(P, (0, -1.3, .9), (2.5, 3.5, 1.9)), top(P, (0, .3, 1.5), 1.6), .8), P[:, 2] + .05, .3); vb, yb = yuzey(fb, (-4, -6, -1), (4, 4, 5), .2 if ince else .28); a_, d_, h_ = self.AYAK; z = vb[:, 2] - h_ * .55; vb = np.stack([vb[:, 0] / a_, (vb[:, 1] - self.AYAKY) / d_, np.where(z < 0, z / (.55 * h_), z / h_)], 1)
        for k in 'ab':
            for a, v, y, m, r in (('el', ve, ye, las, .74), ('bot', vb, yb, las, .55)): bpy.data.objects.remove(self.o.pop(a + k)); self.govdem.remove(a + k); self.hep.remove(a + k); self.ag(a + k, v, y, m, r)
            self.boyat('kol' + k, krom, .62); self.boyat('bacak' + k, krom, .62); v, y = kure(1.15, 1.15, 1.15, 28, 18); self.ag('k_omuz' + k, v + A(*self.OMUZ) * [-1 if k == 'a' else 1, 1, 1], y, deri, .12)
            # külden bakan gözler de ekrandaki gibi yanar; bıyık ekrana ışıkla çizilir
            self.boyat('ak' + k, isik_mal('kulgoz', 1.5, 1.2), 1); self.o['ak' + k].lightgroup = 'alev'; self.boyat('biyik' + k, isik_mal('kulgoz', 1.5, 1.2), 1); self.o['biyik' + k].lightgroup = 'alev'
        self.BEBEK = ((.001, .001, .001), (0, 0), 'yok'); self.koz_kur(); self.tel_kur()
        self.kati = [k for k in self.o if k.startswith('k_') and k not in ('k_anten', 'k_uc')]
    def boru_ag(self, ad, yolu, r, m, renk, n=12): v, y = boru(yolu, r if np.ndim(r) else np.full(len(yolu), r), n); self.ag(ad, v, y, m, renk)
    def govdesi(self, p, B):
        for k in self.kati: self.yaz(k, B(self.taban[k]))
        # anten alevin yatışıyla sallanır, korkunca içeri çekilir
        a = .42 + (p['fit'] - .14) * .9; uz = 7.6 * (.35 + .65 * min(1.12, p['dik'])); w = np.linspace(0, 1, 16)[:, None]; Y_ = A(sin(a), 0, cos(a))
        z0, z1 = self.yer(self.don(B(np.stack([self.KK, self.KK + Y_ * uz]))))[:, 2] # baş aşağı dönünce yere değmeden içeri girer
        if z1 < .9: uz *= float(np.clip((z0 - .9) / max(z0 - z1, .01), .06, 1))
        e = self.KK + Y_ * uz * w; self.yaz('k_anten', B(boru(e, np.where(w[:, 0] < .5, .34, .23), 14)[0])); self.yaz('k_uc', B(self.taban['k_uc'] + e[-1])); self.antuc = self.yer(self.don(B(e[-1][None])))[0]
    GZB = (4.7, GZ + .5, 3.6, 1)
    def gozluk_y(self): return -6.4
    def yuzu(self, p, B):
        """Yüz, ekrandaki ışıktır. Alev kısıldıkça görüntü solar, sönünce ortada ince bir çizgi kalıp söner"""
        a = p['alev']; kis = float(yumusak(.03, .0, a)); x, z = self.sx, self.sz / max(1 - kis, .03); kapali = p['goz'] < .22 or p['gul'] > .5; gul = p['gul'] > .5; gk = 1.0 if gul else float(yumusak(.5, .2, p['goz'])); ox, oz = p['bakX'] * 1.25, .5 - p['bakY'] * 1.05; g = min(p['goz'], 1.16); ag = p['ag']; d = np.full(len(x), 9.0)
        for s in (-1, 1):
            cx, cz = x - s * (4.7 + .5 * gk) - ox, z - oz - .55 * gk # kavisli gözler ağızla karışmasın diye biraz açılır
            if not kapali: e = np.sqrt(cx ** 2 + np.maximum(np.abs(cz) - 1.75 * g, 0) ** 2) - 1.35 * min(1, .55 + .5 * g)
            else: # gülünce yukarı, uyurken aşağı kavis
                cz = cz + 1.0 if gul else -(cz + .3) * 1.35 + .4; e = np.where(cz < .45, np.sqrt((np.abs(cx) - 1.95) ** 2 + (cz - .45) ** 2), np.abs(np.sqrt(cx ** 2 + cz ** 2) - 2.0)) - .48
            d = np.minimum(d, e)
        cx, cz = x - ox, z - oz + 1.7 + .75 * gk
        if ag > .06: en, by = .75 + 1.25 * ag, .32 + 1.45 * ag; cz = cz + .25 + .8 * ag; cz = np.where(cz > 0, cz * 1.7, cz); q = np.sqrt((cx / en) ** 2 + (cz / by) ** 2); e = (q - 1) * min(en, by)
        else: e = np.where(cz > 0, np.sqrt((np.abs(cx) - 1.23) ** 2 + cz ** 2), np.abs(np.sqrt(cx ** 2 + (cz - .2) ** 2) - 1.25)) - .30
        d = np.minimum(d, e) * (1 - .9 * kis); z = self.sz; tara = .80 + .20 * np.cos(z * 2 * pi / .62) if self.SEYREK >= 1 else .82
        if kis > 0: cizgi_ = yumusak(.32, .0, np.abs(z)) * yumusak((9.5 * (1 - kis) + .6), (9.5 * (1 - kis) + .1), np.abs(x)) * (1 - kis) ** .5 * 1.2
        else: cizgi_ = 0
        par = yumusak(.17, -.17, d); hale = np.exp(-np.clip(d, 0, None) / 1.1) * .11; guc = (.34 + .66 * min(1, a)) * (1 + .30 * max(0, min(a, 2) - 1)) * (1 - kis) + .11 * kis
        isik = (par * 1.45 * tara + hale * (.7 + .3 * tara) + .012 * (1 - self.sr)) * guc * (1 + .05 * p['kv']) + cizgi_ + max(0, min(a, 2.2) - 1.05) * .10 * (1 - self.sr)
        if a > 1.3: # çok parlayınca yayın karlanır
            r = np.random.default_rng(int(p['t'] * 30) + 7); g_ = r.random((40, 60)); kar = g_[np.clip((z / .42 + 20).astype(int), 0, 39), np.clip((x / .42 + 30).astype(int), 0, 59)]; isik = isik + (kar > .55) * kar * .75 * min(1, (a - 1.3) / .7) * (1 - par)
        self.yaz('k_ekran', B(self.taban['k_ekran'])); self.o['k_ekran'].data.attributes['isik'].data.foreach_set('value', np.broadcast_to(np.asarray(isik, np.float32), (len(x),)).copy())
    def eli(self, k, s, c, R, y2):
        """Başparmak hep başa bakan yanda durur; kol yandan geçerken öne döner"""
        a = pi / 2 * (1 - float(np.clip(-R[0][0] * s * 1.8, -1, 1))); ca, sa = cos(a), sin(a); v = self.taban['el' + k]; self.yaz('el' + k, np.stack([v[:, 0] * ca + v[:, 1] * sa, v[:, 1] * ca - v[:, 0] * sa, v[:, 2]], 1) @ R + c)
    def isigi(self, p, B):
        a = p['alev']; c = self.yer(self.don(B(np.array([[0, -9.5, self.GZ]]))))[0]; k = self.koz(p, c, 9.5); self.isk = self.antuc + [0, -1, 0]
        if k is not None: c = k + [0, -1, 0]
        self.lambalar([c, c], 7 * min(a, 1.9) ** 1.4 * p['iv']); self.al.data.shadow_soft_size = self.al2.data.shadow_soft_size = .8 if k is None else .25; self.tel(p, B)

# ==================== PATİ ====================
class Pati(Maskot):
    KRA, BERE = (0, -5.3, 11.4, .80), (-1.0, -2.2, 24.0, .72, -.20); MIG = (0, -1.0, 22.8, .84, 1, .80, 1.05, 1); SIP = 0 # kravatın düğümü ve berenin oturduğu yer
    POZ = 1.30; TUYBOY = .5; HZ = 18.4; FUM = .30
    BAS, AMP, ON, BIY = (1.02, .92, .84, 18.6), (0, -.2, 25.4), .9, (14.9, .66)
    OMUZ, KOL, EL = (4.3, -1.9, 10.4), (1.55, 1.6), (1, 1, 1); DIS = (.6, .6)
    AYAK, AYAKX, AYAKY, ADIM, KALCA, BACAK, BACU = (2.35, 3.0, 1.95), 3.0, -1.5, .55, (2.6, .6, 5.4), 1.7, (1, 0, .9)
    GOZ, GOZX, GOZZ, GOZG, GOZY, BAK = (2.45, 1.25, 2.8), 4.35, 18.05, .42, .30, (.6, .55)
    PAR = ((-.72, 1.05, .78), (.78, -.95, .34)); AGIZ, AGIZB, GULN = 15.0, .74, 31
    def kur(self):
        ince = self.SEYREK >= 1; hz, FUM = self.HZ, self.FUM; ked = mal('kedi', .8, .4); KB = 6.7; kulak = [((s * 5.3, .3, hz + 4.6), (s * 7.9, .5, hz + 10.6)) for s in (-1, 1)]
        def kul_yer(P, i): a, b = A(*kulak[i][0]), A(*kulak[i][1]); T = (b - a) / np.linalg.norm(b - a); Q = P - a; return Q @ T, Q @ np.cross(A(0, 1, 0), T), Q[:, 1]
        en_ = lambda t: 3.75 * np.clip(1 - (np.clip(t, 0, KB) / KB) ** 1.25, .0004, 1) ** .66
        def fkul(P, i): t, w, d = kul_yer(P, i); g = en_(t); kal = 1.25 - .5 * np.clip(t / KB, 0, 1); e = np.sqrt((w / g) ** 2 + (d / kal) ** 2 + 1e-9); dd = (e - 1) * np.minimum(g, kal) * .75; oy = top(P, A(*kulak[i][0]) + A((-1 if i == 0 else 1) * .7, -2.3, 2.2), 1.9); return cikar(np.maximum(dd, np.maximum(-t - 2, t - KB)), oy, .6)
        def fb(P):
            d = elips(P, (0, 0, hz + .3), (9.3, 7.2, 7.1))
            for s in (-1, 1): d = ekle(d, elips(P, (s * 5.2, -1.8, hz - 2.6), (4.6, 4.2, 3.7)), 2.6)
            return ekle(d, elips(P, (0, -5.9, hz - 2.9), (2.7, 1.7, 1.7)), 1.6)
        ft = lambda P: ekle(fb(P), np.minimum(fkul(P, 0), fkul(P, 1)), 1.3); v, y = yuzey(ft, (-13, -9, hz - 8), (13, 9, hz + 12), .27 if ince else .38)
        def ren(q): # duman rengi, ağız çevresi ve alın akıtması beyaz, kulak içi açık, alında ve yanakta çizgiler
            x, z = np.abs(q[:, 0]), q[:, 2] - hz; on = q[:, 1] < 0; ag = yumusak(1.12, .86, np.sqrt((x / 4.7) ** 2 + ((z + 4.3) / 3.5) ** 2)); ag = np.maximum(ag, yumusak(.40, -.40, x - 1.45 * np.sqrt(np.clip(1 - (z + 2.5) / 6.6, 0, 1))) * (z > -3.5) * (z < 4.2)) * on; ic = np.zeros(len(q))
            for i in (0, 1): t, w, d = kul_yer(q, i); ic = np.maximum(ic, yumusak(.84, .50, np.abs(w) / np.maximum(en_(t), .3)) * yumusak(.9, 3.0, t) * yumusak(KB - .6, KB - 2.0, t) * (d < .1))
            cz = yumusak(.42, .05, np.abs(x - 3.1 - .14 * z)) * yumusak(3.6, 4.4, z) * (z < 7.6) * on; cz = np.maximum(cz, yumusak(.42, .05, np.abs(z - .55 + .16 * (x - 8))) * (x > 7.6) * on); cz = np.maximum(cz, yumusak(.42, .05, np.abs(z + 1.35 + .16 * (x - 8))) * (x > 7.9) * on)
            return (FUM * (1 - .62 * cz)) * (1 - ag) * (1 - ic) + ag + .62 * ic * (1 - ag)
        self.ag('p_bas', v, y, ked, lambda V: ren(V) * .8); self.kul_kur(v, y, 21.4)
        def uz(q): x, z = np.abs(q[:, 0]), q[:, 2] - hz; on = q[:, 1] < -2; return (.80 - .34 * on * yumusak(8, 5, x)) + .75 * yumusak(6.5, 9.5, x) * yumusak(3, -1, z) * yumusak(-7, -3, z) + .55 * yumusak(5.5, 7.2, z) * yumusak(3.2, 1.0, x)
        self.tuyle('t_bas', v, y, 72000, uz, .043, ren, lambda q: np.stack([q[:, 0] * .10, 0 * q[:, 0] + .15, (q[:, 2] - hz + 1.5) * .05], 1), .22, obek=.13, tohum=4, olmaz=lambda q: (np.abs(q[:, 0]) < .75) & (np.abs(q[:, 2] - hz + 2.05) < .5) & (q[:, 1] < -5))
        self.yz = derinlik(fb, -10, 10, 10.5, 26); self.yuz_y = lambda x, z: float(self.yz(x, z)) - .5
        for k in 'ab': self.yerine('goz' + k, *kure(1, 1, 1, *((110, 76) if ince else (64, 44))), goz_mal(), .005)
        g = self.taban['goza']; self.gr = np.sqrt(g[:, 0] ** 2 + g[:, 2] ** 2)
        v, y = yuzey(lambda P: ekle(elips(P, (0, 0, .12), (.82, .5, .40)), top(P, (0, 0, -.24), .28), .5), (-2, -1.5, -1.5), (2, 1.5, 1.5), .11); self.ag('p_burun', v + A(0, float(onde(fb, 0, hz - 2.05)[0]) - .32, hz - 2.0), y, mal('burun', .28, kaplama=.5), .05); l = []
        for s in (-1, 1):
            for dz, eg in ((.25, .10), (-.55, -.07)): w = np.linspace(0, 1, 16); X = s * 5.6; b0 = A(X, float(onde(fb, X, hz - 3.2 + dz)[0]) - .3, hz - 3.2 + dz); l.append(boru(b0 + np.stack([s * 5.4 * w, -.7 * w + 1.2 * w * w, eg * 5.4 * w - .9 * w * w], 1), .07 * (1 - .75 * w), 6))
        self.ag('p_biyik', *birlestir(l)[:2], mal('biyik', .4), .9)
        fg = lambda P: ekle(elips(P, (0, .8, 6.9), (5.5, 4.8, 5.9)), elips(P, (0, .2, 10.8), (4.2, 3.8, 3.6)), 2.2); go = lambda P: FUM + (1 - FUM) * yumusak(1.12, .84, np.sqrt((P[:, 0] / 3.3) ** 2 + ((P[:, 2] - 8.2) / 4.9) ** 2)) * (P[:, 1] < 0)
        v, y = yuzey(fg, (-8, -6, 0), (8, 7, 16), .28 if ince else .4); self.ag('p_govde', v, y, ked, lambda V: go(V) * .8); self.tuyle('t_govde', v, y, 30000, lambda P: .68 + .35 * (go(P) > .7), .046, go, lambda P: A(0, 0, -.75), .22, obek=.14, tohum=11)
        # kollar: bilekten sonrası beyaz. Pati: üç parmak; önü -y, kaldırınca yastıkları görünür
        ko = np.repeat(np.linspace(0, 1, 16), 20); ak = lambda t: FUM + (1 - FUM) * yumusak(.72, .86, t); fe = lambda P: ekle(ekle(kapsul(P, (0, 0, -1.6), (0, 0, -.3), 1.62, 1.6), top(P, (0, 0, .2), 2.05), .9), np.minimum(np.minimum(top(P, (-1.15, 0, 1.45), .95), top(P, (0, 0, 1.8), 1.0)), top(P, (1.15, 0, 1.45), .95)), .55); v, y = yuzey(fe, (-3.5, -3.5, -4.2), (3.5, 3.5, 4), .24 if ince else .32)
        l = []
        for x, z, b_, h_ in ((0, -.15, 1.05, .80), (-1.12, 1.30, .46, .50), (0, 1.65, .46, .50), (1.12, 1.30, .46, .50)): a, b = kure(b_, .34, b_ * h_ / .62 * .82 if b_ > .9 else b_, 30, 20); l.append((a + A(x, float(onde(fe, x, z, -6, 0)[0]), z), b))
        self.yk = l; ys = lambda P: np.min([np.sqrt((P[:, 0] - x) ** 2 + (P[:, 2] - z) ** 2) - b_ for x, z, b_ in ((0, -.15, 1.05), (-1.12, 1.30, .46), (0, 1.65, .46), (1.12, 1.30, .46))], 0)
        self.kol_tuyu(8200, .42, .040, ak, .22, .45)
        for k, s in (('a', -1), ('b', 1)):
            self.boyat('kol' + k, ked, ak(ko) * .85); self.boyat('bacak' + k, ked, FUM * .85); self.yerine('el' + k, v, y, ked, .85); X, r, c = tuy_hesap(v, y, int(6500 * self.SEYREK), .42, .040 / self.SEYREK ** .5, 1.0, lambda P: A(0, 0, .45), .22, obek=.10, tohum=30 + s, nokta=4, olmaz=lambda P: P[:, 2] < -2.2); self.tuy_ekle('t_el' + k, X, r, c)
            self.yks = (ys(X[:, 0]) < .12) & (X[:, 0, 1] < -.3) if s < 0 else (self.yks, (ys(X[:, 0]) < .12) & (X[:, 0, 1] < -.3)); self.ag('yast' + k, *birlestir(self.yk)[:2], mal('yastik', .45, .2, ss=.3), .26)
            fa = lambda P: cikar(ekle(ekle(elips(P, (s * 3.0, -1.5, 1.5), (2.35, 3.0, 1.95)), np.minimum(np.minimum(top(P, (s * 3.0 - 1.2, -3.9, 1.15), 1.0), top(P, (s * 3.0, -4.25, 1.2), 1.05)), top(P, (s * 3.0 + 1.2, -3.9, 1.15), 1.0)), .55), kapsul(P, (s * 2.9, .4, 1.8), (s * 2.9, .4, 3.4), 1.9, 1.9), 1.0), P[:, 2] + .05, .3); fr = lambda P: FUM + (1 - FUM) * yumusak(3.6, 2.6, P[:, 2])
            va, ya = yuzey(fa, (s * 3.0 - 4.4, -7, -1), (s * 3.0 + 4.4, 4, 7), .24 if ince else .32); self.yerine('bot' + k, self.ayak_dili(va, s), ya, ked, fr(va) * .85); X, r, c = tuy_hesap(va, ya, int(9000 * self.SEYREK), .40, .040 / self.SEYREK ** .5, fr, lambda P: A(0, -.25, -.15), .22, obek=.10, tohum=50 + s, nokta=4, olmaz=lambda P: P[:, 2] < .25); self.tuy_ekle('t_bot' + k, self.ayak_dili(X, s), r, c)
        # kuyruk: ucu kürkün içinden ışıldar
        e = self.kuy_yolu(0); self.kn = n = len(e); fr = np.arange(n) / (n - 1); self.kr = r = np.interp(fr, [0, .15, .5, .68, .82, .93, 1], [1.5, 1.5, 1.6, 2.0, 2.15, 1.35, .3]); T = np.gradient(e, axis=0); T /= boy(T)[:, None]; self.kk = int(n * .64); sic = lambda w: yumusak(.54, .74, w); zr = np.random.default_rng(77)
        ix = lambda P: ((P[:, None] - e[None, ::2]) ** 2).sum(2).argmin(1) * 2; w_ = lambda P: fr[np.clip(ix(P), 0, n - 1)]; v, y = boru(e[:self.kk], r[:self.kk], 28); self.ag('p_kuy', v, y, ked, .28); v, y = boru(e[self.kk - 1:], r[self.kk - 1:], 28); self.kc = np.repeat(sic(fr[self.kk - 1:]), 28); self.ag('p_isik', v, y, isik_mal('kuyruk', .85, .55), .5, 'alev', golge=False)
        v, y = boru(e, r, 28); yat = lambda P: T[np.clip(ix(P), 0, n - 1)] * (.85 + 2.6 * yumusak(.80, .97, w_(P)))[:, None]; bant = lambda P: FUM * (1 - .45 * yumusak(.25, .75, np.cos(w_(P) * 2 * pi * 6.5)) * (w_(P) > .12)); self.kt = {}
        for ad, a, k, m, g in (('t_kuy', (26000, lambda P: .95 + .55 * sic(w_(P)), .045, bant, yat, .24), dict(obek=.14, tohum=17, olmaz=lambda P: zr.random(len(P)) < sic(w_(P)) ** 1.4), None, None), ('t_isik', (28000, lambda P: 1.0 + .85 * sic(w_(P)) + .8 * yumusak(.90, 1.0, w_(P)), .05, lambda P: sic(w_(P)), yat, .25), dict(obek=.18, tohum=18, olmaz=lambda P: zr.random(len(P)) > sic(w_(P))), isik_mal('kuytuy', 1.0, .80), 'alev')):
            self.tuyle(ad, v, y, *a, m=m, grup=g, **k); X = self.tuyler[ad]; self.kt[ad] = egriye(X, e)
        b = np.zeros(len(self.tuyler['t_isik']), np.float32); self.o['t_isik'].data.attributes['renk'].data.foreach_get('value', b); self.ki = b; self.koz_kur(); self.tel_kur()
    def kuy_yolu(self, sal, yan=1): return egri([(x * yan if i else x, y + (1 - yan * yan) * min(1, i / 3) * 1.5, z + 9.5 * (1 - yan * yan) * (i / 8) ** 1.3) for i, (x, y, z) in enumerate([(1.5 * yan, 4.0, 3.8), (5.6, 5.2, 3.2), (9.6, 5.0, 4.8), (11.8 + sal * .2, 4.6, 8.4), (12.2 + sal * .5, 4.2, 12.4), (13.4 + sal * .8, 3.8, 16.2), (15.0 + sal, 3.4, 19.6), (15.2 + sal * 1.1, 3.2, 22.8), (16.6 + sal * 1.2, 3.0, 26.0)])], 14)
    def gulus_yolu(self, mx, mz, b): u = np.linspace(-1, 1, self.GULN); a = np.abs(u); return mx + 1.35 * u, mz + .45 - .62 * np.sin(a * pi * .92) ** .9 + .10 * a, .165 * (1 - a ** 5 * .5)
    def yuzu(self, p, B):
        super().yuzu(p, B)
        if not (p['goz'] < .22 or p['gul'] > .5): # altta açık iris hilali
            g = self.taban['goza']; be = np.sqrt((g[:, 0] - p['bakX'] * .10) ** 2 + (g[:, 2] - .06 + p['bakY'] * .08) ** 2); r = .005 + .30 * yumusak(.56, .70, be) * yumusak(.93, .80, self.gr) * yumusak(.35, -.75, g[:, 2])
            for k in 'ab': self.renkle('goz' + k, r)
    def eli(self, k, s, c, R, y2):
        self.yaz('el' + k, self.taban['el' + k] @ R + c); a = float(yumusak(-.45, .13, y2[2])); self.goster('yast' + k, a > .02); X = self.tuyler['t_el' + k]
        if a > .02: self.yaz('yast' + k, (self.taban['yast' + k] + A(0, 1.0 * (1 - a), 0)) @ R + c); m = self.yks[0 if s < 0 else 1]; X = X.copy(); X[m] = X[m][:, :1] + (X[m] - X[m][:, :1]) * (1 - a) + A(0, .5 * a, 0)
        self.tuy_yaz('t_el' + k, (X.reshape(-1, 3) @ R + c).reshape(X.shape))
    def govdesi(self, p, B):
        for k in ('p_bas', 'p_burun', 'p_biyik', 'p_govde'): self.yaz(k, B(self.taban[k]))
        self.bukt('t_govde', B)
        # kuyruk hep gidişin arkasında kalır: sağa dönünce soluna geçer
        yan = 1 - 2 * max(float(yumusak(.34, .58, p['yon'])), p['kyn']); e = self.kuy_yolu(p['kuy'] * 2 + (p['fit'] - .14) * 2.4, yan); e = buk(e, {**p, 'yon': p['yon'] * .45}) + [0, 0, p['otur'] * -1.4]
        if p['tak']: # takla atarken kuyruk yere değmeden toplanır
            zz = self.yer(self.don(e))[:, 2]; j = int(zz.argmin())
            if zz[j] < 2.2 and zz[0] > 2.6: e = e[0] + (e - e[0]) * float(np.clip((zz[0] - 2.2) / (zz[0] - zz[j]), .35, 1))
        C = cati(e); kab = 1 + .22 * max(0, min(p['alev'], 3) - 1); r = self.kr * kab; self.uc = e[-1]; self.kl = e[int(self.kn * .86)]
        self.yaz('p_kuy', boru(e[:self.kk], r[:self.kk], 28)[0]); self.yaz('p_isik', boru(e[self.kk - 1:], r[self.kk - 1:], 28)[0])
        for ad, (i, L) in self.kt.items(): self.tuy_yaz(ad, e[i][:, None] + np.einsum('nki,nij->nkj', L * [kab, kab, 1], C[i]))
    def isigi(self, p, B):
        a = p['alev']; g = (.05 + .95 * min(1, a) ** 1.8 + .35 * max(0, min(a, 2) - 1)) * (1 + .05 * p['kv']); self.renkle('p_isik', (.12 + .75 * self.kc) * g); self.renkle('t_isik', (.12 + self.ki) * g)
        self.isk = self.yer(self.don(self.uc[None]))[0]; k = self.koz(p, self.isk); c = self.yer(self.don((self.kl + A(-2.6 if self.uc[0] > 0 else 2.6, -3.4, 0))[None]))[0] if k is None else k + [0, -1, 0]; self.lambalar([c, c], (5.5 if k is None else 10) * min(a, 1.9) ** 1.4 * p['iv']); self.al.data.shadow_soft_size = self.al2.data.shadow_soft_size = .7 if k is None else .25; self.tel(p, B)

# ==================== FİLİZ ====================
class Filiz(Maskot):
    KRA, BERE = (0, -9.0, 7.5, .62), (-6.5, -4.5, 18.9, .78, -.35); DIR = (-11, -1, 5); MIG = (0, -3.0, 17.0, .90, 1, .74, 1.34, -1); SIP = 0 # kravatın düğümü ve berenin oturduğu yer
    POZ = 1.0; TUYBOY = .14
    BAS, AMP, ON, BIY = (1.12, .96, .96, 15.2), (0, -.2, 30.0), .95, (10.9, .56)
    OMUZ, KOL, KOLN, KOLP, EL = (7.7, -1.6, 12.6), (.85, .95), 24, 1, (1, 1, 1); DIS = (1.2, .8)
    AYAK, AYAKX, AYAKY, ADIM, KALCA, BACAK, BACU = (2.5, 3.3, 1.9), 3.5, -1.4, .55, (3.3, 0, 4.6), 1.35, (1, 0, .9)
    GOZ, GOZX, GOZZ, GOZG, GOZY, BAK = (1.62, .6, 2.2), 3.6, 11.9, .40, .02, (.8, .6)
    PAR = ((-.42, .75, .48), (.42, -.8, .20)); AGIZ, AGIZB, GULN = 9.9, .74, 13
    def kur(self):
        ince = self.SEYREK >= 1; q_ = 220 if ince else 120
        pr = egri([(.02, 3.2), (4.6, 3.2), (6.1, 3.4), (6.75, 4.3), (7.5, 8.6), (8.45, 14.2), (8.85, 16.2), (9.9, 16.55), (10.35, 17.4), (10.4, 19.0), (10.05, 20.0), (9.35, 20.25), (8.75, 19.8), (8.6, 18.6), (8.4, 17.6)], 40 if ince else 20); v, y = torna(pr, q_); v[:, :2] *= (1 + .006 * np.sin(np.arctan2(v[:, 1], v[:, 0]) * 3 + v[:, 2] * .8))[:, None]
        def ren(P): a = np.arctan2(P[:, 0], -P[:, 1]); si = 6.75 - .85 * np.cos(a * 3) + .22 * np.sin(a * 7 + .9) + .14 * np.sin(a * 13); return .40 + .46 * yumusak(si - .12, si + .12, P[:, 2])
        self.ag('f_saksi', v, y, mal('sir', .30, kaplama=.75, kappur=.06, benek=9, ss=.15), ren)
        kp = egri([(9.0, 14.0), (10.2, 16.4), (10.5, 18.4), (9.9, 20.2), (7.5, 20.9), (4, 21.3), (.05, 21.5)], 9); self.kul_kur(*torna(kp, 90), 15.6)
        tx, ty = kure(8.7, 8.7, 1.5, 120, 60); tx[:, 2] = 18.2 + tx[:, 2] * .8 + .22 * np.sin(tx[:, 0] * 3.1 + 1) * np.cos(tx[:, 1] * 2.7) + .16 * np.sin(tx[:, 0] * 6.3 + tx[:, 1] * 5.1) + .10 * np.sin(tx[:, 0] * 11 - tx[:, 1] * 13); top_ = mal('toprak', .95, doku=.9, olcek=14); self.ag('f_toprak', tx, ty, top_, .045); z = np.random.default_rng(3); l, rl = [], []
        for _ in range(26): a, r = z.random() * 6.28, 8.0 * z.random() ** .5; l.append(kure(*(.22 + .30 * z.random(3)), 14, 10)); l[-1] = (l[-1][0] + A(r * cos(a), r * sin(a), 19.35 + .3 * (1 - (r / 8) ** 2)), l[-1][1]); rl.append(np.full(len(l[-1][0]), .05 + .28 * (z.random() > .72)))
        self.ag('f_cakil', *birlestir(l)[:2], top_, np.concatenate(rl)); i0 = 120 if ince else 60; dz = pr[i0:i0 * 2]; self.yz = lambda x, zz: -np.sqrt(np.maximum(np.interp(zz, dz[:, 1], dz[:, 0]) ** 2 - np.asarray(x) ** 2, .1)); self.yuz_y = lambda x, z: float(self.yz(x, z)) + .05; l = []
        for s in (-1, 1): th = np.linspace(0, 2 * pi, 40, endpoint=False); q = np.vstack([np.stack([s * 5.55 + 1.15 * r_ * np.sin(th), 9.45 + .72 * r_ * np.cos(th)], 1) for r_ in np.linspace(.02, 1, 14)]); l.append((np.stack([q[:, 0], self.yz(q[:, 0], q[:, 1]) - .10, q[:, 1]], 1), izgara(40, 14)))
        self.ag('f_yanak', *birlestir(l)[:2], mal('yanak', .5, kaplama=.4), .52)
        # sap, yapraklar, tomurcuk. Yerleri her karede sapın eğrisinden gelir
        sap = mal('sap', .5, .25, ss=.2); yap = mal('yaprak', .42, .35, kaplama=.25, kappur=.25, ss=.25); e = self.e0 = self.sap_yolu(0, 0); n = self.sn = len(e); self.sw = .72 - .22 * np.linspace(0, 1, n); self.ag('f_sap', *boru(e, self.sw, 18), sap, .42); self.yp = []
        for i, (kn, s, uz, gen, dik, sark, on) in enumerate(((.30, -1, 9.8, 2.8, .72, 1.45, -2.0), (.46, 1, 8.4, 2.4, .38, 1.10, -3.0))): v, y, r = self.yaprak(s, uz, gen, dik, sark, on); self.ag(f'f_yap{i}', v, y, yap, r); md = self.o[f'f_yap{i}'].modifiers.new('k', 'SOLIDIFY'); md.thickness = .022; self.yp.append((int(n * kn), s))
        self.ag('f_dip', *[a if i else a * A(1.35, 1.35, 1.2) for i, a in enumerate(kure(1, 1, 1, 30, 20))], sap, .42); self.tc = []
        for i in range(9):
            b = i < 5; v, y, r = self.tac(i * 2 * pi / 5 + .3 if b else (i - 5) * 2 * pi / 4 + .9, .35 * (1 if b else .55), *((7.2, 3.8, .95, 1.25) if b else (6.3, 3.0, .60, 1.7))); self.ag(f'f_tac{i}', v, y, isik_mal('tac', 1.15, .66, .05) if b else isik_mal('tac2', 1.25, .9), r, 'alev', golge=False); self.tc.append(r)
            if b: md = self.o[f'f_tac{i}'].modifiers.new('k', 'SOLIDIFY'); md.thickness = .015
        v, y = kure(1.3, 1.3, 1.75, 26, 20); self.ag('f_oz', v + A(0, 0, 2.2), y, isik_mal('oz', 1.6, 1.1), 1.2, 'alev', golge=False)
        for k, s in (('a', -1), ('b', 1)):
            fe = lambda P: ekle(ekle(elips(P, (0, 0, .9), (1.75, 1.35, 2.05)), top(P, (0, 0, -.5), 1.0), .6), kapsul(P, (0, 0, .3), (-s * 1.7, -.4, 1.0), .75, .60), .4); v, y = yuzey(fe, (-4, -3, -3), (4, 3, 4.5), .2 if ince else .28); self.yerine('el' + k, v, y, yap, .55); self.boyat('kol' + k, sap, .42)
            fa = lambda P: cikar(ekle(elips(P, (s * 3.5, -1.4, 1.0), (2.5, 3.3, 1.9)), kapsul(P, (s * 3.4, 0, 3.4), (s * 3.4, 0, 1.6), 1.3, 1.5), 1.0), P[:, 2] + .05, .3); v, y = yuzey(fa, (s * 3.5 - 4, -6, -1), (s * 3.5 + 4, 4, 6), .2 if ince else .28); sr = mal('sir2', .55, kaplama=.2, kappur=.3, benek=9); self.yerine('bot' + k, self.ayak_dili(v, s), y, sr, .44); self.boyat('bacak' + k, sr, .44)
        self.koz_kur(); self.tel_kur()
    def gulus_yolu(self, mx, mz, b): u = np.linspace(-1, 1, self.GULN); return mx + 1.62 * u, mz - .15 + 1.0 * u * u, uclu(self.GULN, .36)
    def sap_yolu(self, sal, kis): return egri([(0, 0, 18.6), (-.6, 0, 20.8 - .3 * kis), (-.6 + sal * .25, -.2, 23.4 - 1.0 * kis), (.7 + sal * .7, -.6, 25.9 - 2.4 * kis), (2.6 + sal + .6 * kis, -1.0, 27.4 - 4.2 * kis)], 16)
    def yaprak(self, s, uz, gen, dik, sark, on):
        """Damarlı, oluklu, ucu sarkık yaprak; dibi sıfırdadır"""
        nu, nv = 60, 40; U, V_ = np.meshgrid(np.linspace(0, 1, nu), np.linspace(-1, 1, nv)); U, V_ = U.ravel(), V_.ravel(); ge = gen * np.sin(pi * U ** .72) ** .85 * (1 - .15 * U); ac = dik - sark * U ** 1.4; q = np.linspace(0, 1, 200); cx, cz = np.cumsum(np.cos(dik - sark * q ** 1.4)) / 200 * uz, np.cumsum(np.sin(dik - sark * q ** 1.4)) / 200 * uz
        X, Z = np.interp(U, q, cx), np.interp(U, q, cz); oluk = .42 * np.abs(V_) ** 1.5 * ge * .55; dam = np.abs(V_) * 5.0 - U * 9; dalga = .07 * np.cos(dam * 2 * pi / 1.6) * (1 - np.abs(V_) ** 4) + .10 * np.sin(U * 17) * np.abs(V_) ** 3; ny, nd = V_ * ge * cos(.95), V_ * ge * sin(.95) + oluk * .7 + dalga
        return np.stack([s * (X - np.sin(ac) * nd), on * U - ny + .5 * oluk, Z + np.cos(ac) * nd], 1), np.array(izgara(nu, nv, False)), .50 + .22 * yumusak(.10, .0, np.abs(V_)) + .10 * np.cos(dam * 2 * pi / 1.6) * (np.abs(V_) < .92)
    def tac(self, k, ac, uz, gen, ic, gu):
        """Taç yaprağı: ac 0 kapalı tomurcuk, 1 açık"""
        nu, nv = 26, 30; F, H = np.meshgrid(np.linspace(-1, 1, nu), np.linspace(0, 1, nv)); F, H = F.ravel(), H.ravel(); g = gen * np.sin(pi * np.clip(H * .86 + .10, 0, 1)) ** .75 * F; q = np.linspace(0, 1, 120); eg = ac * (1.35 * q ** .55) + (1 - ac) * (.95 * (1 - q * 1.75)); rr, hh = np.cumsum(np.sin(eg)) / 120 * uz + ic, np.cumsum(np.cos(eg)) / 120 * uz
        r = np.interp(H, q, rr); a = k + g / np.maximum(r + .8, 1.0) * (1 - .45 * ac); r = r + .25 * ac * F ** 2; return np.stack([r * np.sin(a), -r * np.cos(a), np.interp(H, q, hh)], 1), np.array(izgara(nu, nv, False)), gu * (.62 + .55 * (1 - H) ** 1.2 + .10 * np.cos(F * 3))
    def govdesi(self, p, B):
        for k in ('f_saksi', 'f_toprak', 'f_cakil', 'f_yanak'): self.yaz(k, B(self.taban[k]))
        # çekinince boynunu büker; sap gidişin gerisinde kalır
        kis = max(0, 1 - p['dik']) * .9 + .35 * max(0, .5 - p['alev']); sal = (p['fit'] - .14) * 7.5; e = self.sap_yolu(sal, kis); aci = -.75 * p['yon'] * YAW; B1 = B; B = lambda v: B1(np.asarray(v, float) @ donz(aci).T)
        z0, z1 = self.yer(self.don(B(np.stack([A(0, 0, 19), e[-1] + (e[-1] - e[-3]) / np.linalg.norm(e[-1] - e[-3]) * 7.5]))))[:, 2] # takla atarken çiçek yere değmesin diye bitki toplanır
        if z1 < 2.6: f_ = float(np.clip((z0 - 2.6) / max(z0 - z1, .01), .25, 1)); B2 = B; B = lambda v: B2((np.asarray(v, float) - A(0, 0, 19)) * f_ + A(0, 0, 19))
        self.yaz('f_sap', B(boru(e, self.sw, 18)[0]))
        for i, (n, s) in enumerate(self.yp): self.yaz(f'f_yap{i}', B(self.taban[f'f_yap{i}'] @ dony((p['fit'] - .14) * .5 + s * .35 * (p['q'] - .12 * kis)).T + e[n]))
        D_ = e[-1] - e[-3]; D_ /= np.linalg.norm(D_); D_ = D_ + A(0, -1.25, .12) * float(yumusak(.38, .95, p['cic'])); D_ /= np.linalg.norm(D_); x2 = np.cross(A(0, 1, 0), D_); x2 /= np.linalg.norm(x2); R = np.stack([x2, np.cross(D_, x2), D_], 1); uc = e[-1]; ac = float(np.clip(p['cic'], 0, 1)); boyu = .86 + .14 * min(1, p['alev']) + .10 * max(0, min(p['alev'], 3) - 1); yer = lambda v: B(v * boyu @ R.T + uc + D_ * .35)
        self.yaz('f_dip', B(self.taban['f_dip'] @ R.T + uc)); self.yaz('f_oz', B(self.taban['f_oz'] * boyu @ R.T + uc))
        for i in range(9): b = i < 5; self.yaz(f'f_tac{i}', yer(self.tac(i * 2 * pi / 5 + .3 if b else (i - 5) * 2 * pi / 4 + .9, ac * (1 if b else .55), *((7.2, 3.8, .95, 1.25) if b else (6.3, 3.0, .60, 1.7)))[0]))
        self.uc = [self.yer(self.don(B((uc + D_ * h + A(0, y, 0))[None])))[0] for h, y in ((2.4, -4.0), (2.4, 0), (4.5, 0))]
    def isigi(self, p, B):
        self.isk = self.uc[2]
        a = p['alev']; g = (.05 + .95 * min(1, a) ** 1.7 + .30 * max(0, min(a, 2) - 1)) * (1 + .05 * p['kv']); self.renkle('f_oz', 1.2 * g)
        for i, r in enumerate(self.tc): self.renkle(f'f_tac{i}', r * g)
        k = self.koz(p, self.uc[2]); self.lambalar(self.uc[:2] if k is None else [k + [0, -1, 0]] * 2, 9.5 * min(a, 1.9) ** 1.4 * p['iv']); self.al.data.shadow_soft_size = .5 if k is None else .25; self.tel(p, B)

# ==================== POF ====================
class Pof(Maskot):
    KRA, BERE = (0, -8.4, 10.7, .64), (-3.2, -1.2, 23.9, .95, -.22); MIG = (0, -2.6, 22.6, 1.02, 1, .80, 1.45, 1); SIP = 0 # kravatın düğümü ve berenin oturduğu yer
    POZ = 1.12; TUYBOY = .6; YX = -.5
    BAS, AMP, ON, BIY = (1.36, 1.0, 1.0, 15.6), (-1.5, -.2, 26.2), 1.02, (14.9, .62)
    OMUZ, KOL, EL = (12.6, -3.2, 10.6), (1.55, 1.6), (2.0, 2.0, 2.0); DIS = (4.2, 3.2)
    AYAK, AYAKX, AYAKY, ADIM, KALCA, BACAK, BACU = (2.35, 3.3, 2.0), 3.7, -1.2, .55, (3.5, .1, 6.0), 1.65, (1, 0, .8)
    GOZ, GOZX, GOZZ, GOZG, GOZY, BAK = (1.95, 1.0, 2.5), 4.0, 16.4, .30, -.15, (.5, .6)
    PAR = ((-.5, .85, .55), (.5, -.9, .24)); AGIZ, AGIZB, GULN = 14.0, .75, 13
    def kur(self):
        ince = self.SEYREK >= 1; L = [((-9.6, .4, 12.6), 5.9), ((-1.8, .4, 17.6), 8.4), ((8.8, .4, 14.0), 6.7), ((-.4, -.4, 11.6), 7.4), ((-4.8, -.1, 9.4), 4.9), ((5.4, -.1, 9.4), 5.0)]; pam = mal('pamuk', .9, .4)
        def fc(P):
            d = None
            for c, r in L: q = top(P * A(1, 1.12, 1), c, r); d = q if d is None else ekle(d, q, 2.3)
            return d
        bx, bz = .1, 8.6; f2 = lambda P: cokgen(np.stack([P[:, 0] - bx, P[:, 2] - bz], 1), np.array(SIM) * .66); yb = float(onde(fc, bx, bz)[0]); f = lambda P: cikar(fc(P), np.maximum(f2(P) - .75, np.abs(P[:, 1] - yb) - 1.5), .5)
        v, y = yuzey(f, (-19, -10, 1), (20, 12, 31), .34 if ince else .46); alt = lambda q: .24 + .72 * yumusak(4.5, 19, q[:, 2] + .12 * q[:, 0]); self.ag('b_govde', v, y, pam, lambda V: alt(V) * .95); self.kul_kur(*yuzey(fc, (-19, -10, 1), (20, 12, 31), .55), 20.8)
        self.tuyle('t_bas', v, y, 110000, lambda P: .62 + .10 * np.sin(P[:, 0] * 1.3 + P[:, 2]), .042, alt, None, .34, obek=.10, dalga=.15, olmaz=lambda q: (f2(q) < .62) & (q[:, 1] < 0), tohum=2); self.yz = derinlik(fc, -11, 11, 8, 24); self.yuz_y = lambda x, z: float(self.yz(x, z)) - .8
        fs = lambda P: (lambda a, b: np.minimum(np.maximum(a, b), 0) + np.sqrt(np.maximum(a, 0) ** 2 + np.maximum(b, 0) ** 2) - .42)(f2(P) + .30, np.abs(P[:, 1] - yb - .1) - .5); v, y = yuzey(fs, (bx - 3.5, yb - 2.5, bz - 5), (bx + 3.5, yb + 2.5, bz + 5.5), .13 if ince else .18); self.sm = A(bx, yb, bz); self.ag('b_simsek', v, y, isik_mal('simsek', 1.5, .8, .05), 1, 'alev', golge=False)
        self.kol_tuyu(7600, .5, .042, .92, .34, .12)
        for k, s in (('a', -1), ('b', 1)):
            self.boyat('kol' + k, pam, .82); self.boyat('el' + k, pam, .82); u = kure(1, 1, 1, 32, 20); X, r, c = tuy_hesap(u[0] * self.EL, u[1], int(5200 * self.SEYREK), .5, .042 / self.SEYREK ** .5, .92, None, .34, obek=.14, dalga=.08, tohum=40 + s, nokta=4); self.tuy_ekle('t_el' + k, X, r, c)
            fa = lambda P: ekle(cikar(elips(P, (s * 3.7, -1.2, 1.1), (2.35, 3.3, 2.0)), P[:, 2] + .05, .3), kapsul(P, (s * 3.6, .1, 1.6), (s * 3.6, .1, 3.6), 1.7, 1.7), .8); v, y = yuzey(fa, (s * 3.7 - 4, -6, -1), (s * 3.7 + 4, 4, 8), .2 if ince else .28); bt = mal('bot', .32, kaplama=.5, kappur=.15); self.yerine('bot' + k, self.ayak_dili(v, s), y, bt, .10 + .42 * yumusak(.62, .55, v[:, 2])); self.boyat('bacak' + k, bt, .10)
            self.ag('kas' + k, *boru(np.zeros((12, 3)) + np.arange(12)[:, None], np.ones(12), 12), mal('ince', .7), .03, hep=False)
        self.koz_kur(); self.tel_kur()
    def gulus_yolu(self, mx, mz, b): u = np.linspace(-1, 1, self.GULN); return mx + 1.6 * u, mz - .25 + .98 * u * u * (1 - 1.9 * self.kiz) + .8 * self.kiz, uclu(self.GULN, .36)
    def poz(self, P):
        # kızınca kabarır
        self.kiz = P.get('kiz', 0); super().poz(P)
    def govdesi(self, p, B0_):
        s = 1 + .10 * self.kiz; self.kab = lambda v: (np.asarray(v, float) - A(0, 0, 13)) * A(s, 1, s) + A(0, 0, 13); self.yaz('b_govde', B0_(self.kab(self.taban['b_govde'])))
    def yuzu(self, p, B):
        BK = lambda v: B(self.kab(v)); super().yuzu(p, BK)
        for k, s in (('a', -1), ('b', 1)):
            v = self.kiz > .05; self.goster('kas' + k, v)
            if v: w = np.linspace(-1, 1, 12); x = self.YX + s * self.GOZX + p['bakX'] * .5 + w * 1.9; z = self.GOZZ - p['bakY'] * .6 + 3.1 + s * w * .75 * self.kiz; self.yaz('kas' + k, BK(boru(np.stack([x, self.yz(x, z) - 1.15, z], 1), uclu(12, .42 * min(1, self.kiz * 2)), 12)[0]))
    def isigi(self, p, B):
        a = p['alev']; g = (.05 + .95 * min(1, a) ** 1.7 + .35 * max(0, min(a, 2) - 1)) * (1 + .05 * p['kv']); bu = 1 + .10 * max(0, min(a, 3) - 1); self.yaz('b_simsek', B(self.kab((self.taban['b_simsek'] - self.sm) * bu + self.sm))); self.renkle('b_simsek', g)
        c = [self.yer(self.don(B(self.kab((self.sm + A(0, *q))[None]))))[0] for q in ((-3.6, 0), (-1.0, -4))]; self.isk = c[0]; k = self.koz(p, c[0], 10); self.lambalar(c if k is None else [k + [0, -1, 0]] * 2, 11 * min(a, 1.9) ** 1.4 * p['iv']); self.al.data.shadow_soft_size = .7 if k is None else .25
        if k is None: self.al2.data.energy *= .25
        self.tel(p, B)

from vatoz import Manta
MASKOT = dict(pervane=Pervane, tuplu=Tuplu, pati=Pati, filiz=Filiz, pof=Pof, manta=Manta)
