# Beş yeni maskot prototipi: Pervane, Tüplü, Pati, Filiz, Pof. Her biri bir poz sözlüğü alır ve sahneye kendini kurar.
from kalip import *
DUR = dict(t=0, eg=0, yon=0, z=0, goz=1, gul=0, bakX=0, bakY=0, sag=.35, sol=.35, sagO=.25, solO=.25, kan=0, ac=.35, uf=0, kuy=0, sap=0, yag=-1, kiz=0, isik=1)
E1 = lambda v: float(yumusak(0, 1, np.array(v)))

def uzuv(om, uc, r0, r1, sark=(0, 0, -.6), n=18):
    """Omuzdan ele yumuşak kavis"""
    om, uc = A(*om), A(*uc); w = np.linspace(0, 1, n)[:, None]; o = (om + uc) / 2 + A(*sark); return (1 - w) ** 2 * om + 2 * w * (1 - w) * o + w ** 2 * uc, np.linspace(r0, r1, n)
def el_yeri(om, L, a, s, one): return A(*om) + A(s * sin(a) * math.sqrt(1 - one * one), -one, -cos(a) * math.sqrt(1 - one * one)) * L

# ==================== PERVANE: ışığa âşık gece kelebeği ====================
def pervane(p):
    R = dony(p['eg']) @ donz(p['yon']); bas = lambda v: cevir(v, dony(p['eg'] * .8), (0, 0, 14), (0, 0, p['z'])); gv = lambda v: cevir(v, dony(p['eg'] * .3), (0, 0, 4), (0, 0, p['z'])); g = lambda x, a=.80: x * 0 + a
    # gövde ve yaka
    fg = lambda P: ekle(elips(P, (0, .5, 9.4), (5.1, 4.6, 6.0)), top(P, (0, .3, 5.8), 4.4), 2)
    v, y = yuzey(fg, (-7, -6, 0), (7, 7, 17), .3); koy(gv(v), y, mal('peluş', .8, .3), .85); ton = lambda P: .66 + .32 * yumusak(3, 11, P[:, 2] - p['z'])
    tuy(gv(v), y, 26000, 1.05, .05, ton, lambda P: A(0, -.1, -.85), .24, obek=.12, tohum=3)
    # baş
    fb = lambda P: ekle(ekle(elips(P, (0, -.6, 20.2), (7.3, 6.0, 5.7)), top(P, (-4.2, -2.6, 18.2), 3.2), 2.4), top(P, (4.2, -2.6, 18.2), 3.2), 2.4)
    v, y = yuzey(fb, (-9, -8, 13), (9, 7, 27), .3); gx, gz = 3.75, 19.5
    koy(bas(v), y, mal('peluş', .8, .3), .9); ters = lambda P: (P - A(0, 0, p['z'] + 14)) @ dony(p['eg'] * .8) + A(0, 0, 14)
    def goze(P): q = ters(P); return ((np.abs(q[:, 0]) - gx) / 2.35) ** 2 + ((q[:, 2] - gz) / 2.75) ** 2 < 1.0
    olmaz = lambda P: goze(P) & (ters(P)[:, 1] < 0) & (p['goz'] * (1 - p['gul']) > .25)
    tuy(bas(v), y, 42000, lambda P: .55 + .75 * yumusak(20, 25, ters(P)[:, 2]) + .5 * yumusak(5, 8, np.abs(ters(P)[:, 0])), .045, lambda P: .98 + 0 * P[:, 0], lambda P: np.stack([P[:, 0] * .11, 0 * P[:, 0] - .1, .25 * (P[:, 2] - p['z'] - 20) * .4], 1), .26, obek=.18, olmaz=lambda P: olmaz(P) | ((np.abs(ters(P)[:, 0]) < 1.5) & (np.abs(ters(P)[:, 2] - 16.7) < .75) & (ters(P)[:, 1] < 0)), tohum=5)
    # kabarık yaka
    fy = lambda P: elips(P, (0, 0, 13.7), (6.6, 5.2, 2.0)); v, y = yuzey(fy, (-8, -7, 11), (8, 7, 17.5), .3); koy(gv(v), y, mal('peluş', .8, .3), .9)
    tuy(gv(v), y, 24000, 1.45, .05, .98, lambda P: np.stack([P[:, 0] * .12, P[:, 1] * .10, 0 * P[:, 0] - .30], 1), .24, obek=.10, tohum=8)
    # gözler
    for s in (-1, 1):
        yy = float(onde(fb, s * gx, gz)[0]); ac = p['goz'] * (1 - p['gul'])
        if ac > .25:
            v, y = kure(2.15, 1.25, 2.6 * min(1, ac), 48, 30); koy(bas(cevir(v, donz(s * .42)) + A(s * gx, yy + .35, gz)), y, goz_mal(), .006)
            for dx, dz, r in ((-.62, 1.0, .66), (.68, -1.05, .30)): parlak(bas(A(s * gx + dx + p['bakX'] * .3, yy - .95, gz + dz * min(1, ac))[None])[0], r)
        else:
            u = np.linspace(-1, 1, 15); x, z = s * gx + u * 2.0, gz - .7 + 1.7 * (1 - u * u); cizgi(bas(np.stack([x, onde(fb, x, z) - .35, z], 1)), uclu(15, .5), goz_mal(), .008)
    u = np.linspace(-1, 1, 11); x, z = u * 1.0, 16.5 + .55 * u * u; cizgi(bas(np.stack([x, onde(fb, x, z) - .75, z], 1)), uclu(11, .24), mal('ince', .7), .012)
    # duyargalar: kıvrık sap, iki yana ince tüyler, uçta ışık
    for s in (-1, 1):
        sal = .25 * sin(p['t'] * 5 + s) * (.4 + p['kan']); N = [(s * 1.9, -3.0, 25.0), (s * 2.9, -3.8, 27.2), (s * 5.0, -4.2, 28.9 + sal), (s * 7.6, -4.2, 29.3 + sal * 1.4), (s * 9.5, -4.0, 28.0 + sal * 1.6), (s * 9.7, -3.9, 26.4 + sal * 1.6)]
        e = egri(N, 9); n = len(e); w = np.linspace(0, 1, n); cizgi(bas(e), .34 - .12 * w, mal('sap', .6, .2), .34)
        T = np.gradient(e, axis=0); T /= boy(T)[:, None]; M = np.cross(T, A(0, 1, 0)); M /= boy(M)[:, None]
        zr = np.random.default_rng(9)
        for i in range(7, n - 3, 2):
            uz = (1.95 * sin(pi * min(1, (i - 5) / (n - 7)) ** .8) + .2) * (.84 + .3 * zr.random())
            for k in (-1, 1): q = np.linspace(0, 1, 7)[:, None]; cizgi(bas(e[i] + (M[i] * k * (.95 * q - .22 * q ** 2.5) + T[i] * (.35 * q + .55 * q ** 2)) * uz + A(0, .15, 0) * q), .19 * (1 - .82 * q[:, 0] ** 1.3), mal('sap', .6, .2), .66, n=6)
        uc = bas(e[-1:])[0]; v, y = kure(1.25, 1.25, 1.25, 36, 24); koy(v + uc, y, isik_mal('opal', 1.5, .62), p['isik'], 'alev', golge=False); lamba(uc, 9 * p['isik'])
    # kanatlar
    def kanat(N, kok, y0, taban, sira, cz, ben):
        d = egri(np.vstack([N, N[:1]]), 44)[:-1]; nu, nv = len(d), 90; r = np.linspace(0, 1, nv); dis = A(*kok)
        for s in (-1, 1):
            C = d.mean(0) * .55 + dis * .45; q = (C[None, None] + (d[None] - C) * r[:, None, None]).reshape(-1, 2); rr = np.repeat(r, nu); ac = np.arctan2(q[:, 1] - dis[1], q[:, 0] - dis[0]); uzk = boy(q - dis); dam = np.abs(np.sin(ac * cz)) ** .35
            dy = y0 + .15 * np.maximum(q[:, 0], 0) + .34 * np.sin(uzk * .32) + .16 * (1 - dam) * (rr < .97); kal = .20 * np.sqrt(np.clip(1 - rr ** 6, 0, 1)) + .02
            cz_ = -s * (p['kan'] * .9 - .12); cc, ss = cos(p['kan'] * .9 - .12), sin(p['kan'] * .9 - .12); x = 2.0 + (q[:, 0] - 2.0) * cc - (dy - y0) * ss * 0; yk = dy + (q[:, 0] - 2.0) * ss
            kenar = yumusak(.80, .90, rr); ren = taban * (1 + .8 * yumusak(.3, .8, rr)) * (.72 + .28 * dam); ren = ren * (1 - kenar) + .60 * kenar
            for bx, bz, br in ben:
                kar = lambda x, y, m: x * (1 - m) + y * m
                e = boy((q - A(bx, bz)) * A(1, .86)); ren = kar(ren, .74, yumusak(br + .1, br - .1, e)); ren = kar(ren, .04, yumusak(br * .66 + .1, br * .66 - .1, e)); ren = kar(ren, .85, yumusak(br * .26 + .08, br * .26 - .08, boy(q - A(bx + .12, bz + .2))))
            on = np.stack([s * x, yk - kal, q[:, 1]], 1); ar = np.stack([s * x, yk + kal, q[:, 1]], 1); f = np.array(izgara(nu, nv)); f2 = f[:, ::-1] + nu * nv
            if s > 0: f = f[:, ::-1]; f2 = f2[:, ::-1]
            ren = ren * (1 - .72 * yumusak(.15, 1.0, p['kan'])); V = gv(np.vstack([on, ar])); koy(V, np.vstack([f, f2]), mal('kadife', .75, .55, doku=.12, olcek=40), np.concatenate([ren, ren]))
            # kenar püskülü
            ke = np.arange(nu) + nu * (nv - 2); bant = np.array([(a, b, b + nu, a + nu) for a, b in zip(ke, np.roll(ke, -1))]); m = np.stack([s * C[0] + 0 * x, yk * 0 + y0 + 1.4, 0 * x + C[1] + p['z']], 1)
            def disa(P): h = P - A(s * C[0], y0 + 1.4, C[1] + p['z']); h[:, 1] *= .2; return h / (boy(h)[:, None] + 1e-6) * 3.2
            tuy(V, bant, 3600, .95, .05, .80 * (1 - .72 * yumusak(.15, 1.0, p['kan'])), disa, .16, tohum=sira + 20)
    kanat([(3, 13.2), (6.2, 19.2), (10.8, 22.6), (15.0, 22.2), (16.4, 18.6), (14.6, 14.2), (10.2, 11.2), (5.6, 10.8)], (2.6, 13.4), 3.0, .13, 11, 7, [(12.2, 18.4, 1.75)])
    kanat([(3, 11.4), (7.6, 12.4), (12.2, 11.2), (14.4, 7.6), (13.2, 3.8), (10.0, 2.4), (6.6, 4.6)], (2.6, 11.6), 3.9, .10, 13, 6, [(10.8, 6.6, 1.15)])
    # kollar, ayaklar
    for s, a, o in ((-1, p['sol'], p['solO']), (1, p['sag'], p['sagO'])):
        om = (s * 4.4, -2.6, 12.0); uc = el_yeri(om, 6.6, a, s, o); e, r = uzuv(om, uc, 1.25, 1.45, (s * .7, -.3, -.5)); v, y = boru(e, r, 24); koy(gv(v), y, mal('peluş', .8, .3), .7); tuy(gv(v), y, 5200, .62, .045, .96, lambda P: (uc - A(*om)) * .12 + A(0, 0, -.1), .26, obek=.2, tohum=30 + s)
        v, y = kure(1.75, 1.6, 1.9, 32, 20); koy(gv(v + uc), y, mal('el', .55, .3, ss=.2), .60)
        v, y = kure(2.2, 3.0, 1.75, 40, 24); v[:, 2] = np.where(v[:, 2] < 0, v[:, 2] * .55, v[:, 2]); koy(v + A(s * 2.7, -2.1, 1.0 + p['z'] * .9), y, mal('el', .55, .3, ss=.2), .50)

# ==================== TÜPLÜ: duygusunu saklayamayan eski televizyon ====================
def tuplu(p):
    M = (0, 0, 12); Rb = donz(p['yon']) ; Re = dony(p['eg']); bas = lambda v: cevir(cevir(v, Rb), Re, M, (0, 0, p['z'])); gv = lambda v: cevir(cevir(v, donz(p['yon'] * .5)), dony(p['eg'] * .25), (0, 0, 4), (0, 0, p['z'])); gz0 = 20.4
    G, Hh, Y = 13.2, 8.3, 5.2
    def fkasa(P):
        # önü geniş, arkaya doğru toplanan tüp
        a = yumusak(1.5, 9.5, P[:, 1]); Q = P.copy(); Q[:, 0] = P[:, 0] * (1 + .42 * a); Q[:, 2] = gz0 + (P[:, 2] - gz0) * (1 + .48 * a); d = kutu(Q, (0, 1.6, gz0), (G, 6.8, Hh), 3.4) * .82
        d = cikar(d, kutu(P, (0, -6.4, gz0), (G - 1.55, 2.6, Hh - 1.55), 2.9), .5)
        for i in range(3): d = cikar(d, kapsul(P, (-2.2 + 0, 5.5 + i * 1.1, gz0 + Hh - .4), (2.2, 5.5 + i * 1.1, gz0 + Hh - .4), .22, .22), .15) if False else d
        return d
    v, y = yuzey(fkasa, (-15, -8, 10), (15, 11, 30), .24); koy(bas(v), y, mal('saten', .30, kaplama=.35, kappur=.18, doku=.02, olcek=60), lambda V: .105 + 0 * V[:, 0])
    # ön çerçevede ince açık çizgi
    th = np.linspace(0, 2 * pi, 181); ust = lambda a, b, n: np.stack([np.sign(np.cos(th)) * a * np.abs(np.cos(th)) ** (2 / n), 0 * th, np.sign(np.sin(th)) * b * np.abs(np.sin(th)) ** (2 / n)], 1)
    h = ust(G - 1.42, Hh - 1.42, 5.2) + A(0, -4.95, gz0); cizgi(bas(h), .17, mal('krom', .2, metal=1), .75, n=10)
    # ekran: bombeli cam, görüntü noktaların ışığında
    nx, nz = 260, 170; a, b = G - 1.75, Hh - 1.75; X, Z = np.meshgrid(np.linspace(-1, 1, nx), np.linspace(-1, 1, nz)); q = np.stack([X.ravel(), Z.ravel()], 1); u = q.copy()
    n = 5.0; m = np.abs(q).max(1) + 1e-9; k = m / ((np.abs(q) ** n).sum(1) ** (1 / n) + 1e-9); u = q * k[:, None]; x, z = u[:, 0] * a, u[:, 1] * b; r2 = np.clip(u[:, 0] ** 2 * .6 + u[:, 1] ** 2 * .6, 0, 1); yy = -4.1 - 1.25 * (1 - r2)
    gx = 4.7 + 0; ac = p['goz'] * (1 - p['gul']); ox, oz = p['bakX'] * 1.2, .5 - p['bakY'] * 1.0; kis = p['uf']  # uyku: görüntü ince çizgiye iner
    P2 = np.stack([x, z], 1); d = np.full(len(x), 9.0); yum = .16
    if kis < .98:
        zz = z / max(1 - kis, .03)
        for s in (-1, 1):
            c = np.stack([x - s * gx - ox, zz - oz], 1)
            if ac > .25: h2 = max(.0, 1.75 * min(1, ac)); e = np.sqrt(c[:, 0] ** 2 + np.maximum(np.abs(c[:, 1]) - h2, 0) ** 2) - 1.35
            else: e = np.abs(np.sqrt(c[:, 0] ** 2 + (c[:, 1] + 1.0) ** 2) - 2.0) - .48; e = np.where(c[:, 1] < -.55, np.sqrt((np.abs(c[:, 0]) - 1.95) ** 2 + (c[:, 1] + .55) ** 2) - .48, e)
            d = np.minimum(d, e)
        c = np.stack([x - ox, zz - oz + 1.7], 1); e = np.abs(np.sqrt(c[:, 0] ** 2 + (c[:, 1] - .2) ** 2) - 1.25) - .30; e = np.where(c[:, 1] > .0, np.sqrt((np.abs(c[:, 0]) - 1.23) ** 2 + c[:, 1] ** 2) - .30, e); d = np.minimum(d, e)
    dz = d * (1 - kis * .8); cz = np.abs(z) - .16; cx = np.abs(x) - (a - 1.6) * (1 if kis > .5 else 0); d2 = np.maximum(cz, cx); par = yumusak(yum, -yum, dz) * (1 - yumusak(.75, .98, kis)) + yumusak(.14, -.14, d2) * yumusak(.6, 1, kis)
    hale = np.exp(-np.clip(d, 0, None) / 1.1) * .10 * (1 - kis); tara = .80 + .20 * np.cos(z * 2 * pi / .62); isik = (par * 1.42 * tara + hale * (.7 + .3 * tara) + .012 * (1 - r2)) * p['isik']
    f = np.array(izgara(nx, nz, False)); koy(bas(np.stack([x, yy, z + gz0], 1)), f[:, ::-1], ekran_mal(), .02, 'alev', isik); lamba(bas(A(0, -9.5, gz0)[None])[0], 13 * p['isik'], .8)
    # taşıma kulpu ve eğik anten
    u = np.linspace(0, 1, 40); s_ = u * 2 - 1; e = np.stack([s_ * 5.6, 0 * u + 1.2, gz0 + Hh - .5 + 2.35 * np.clip(1 - np.abs(s_) ** 4.5, 0, 1) ** .8], 1); cizgi(bas(e), .62, mal('deri', .5, .1), .30, n=20)
    for s in (-1, 1): v, y = kure(1.05, 1.05, .7, 28, 18); koy(bas(v + A(s * 5.5, 1.2, gz0 + Hh - .1)), y, mal('krom', .2, metal=1), .7)
    kk = bas(A(8.4, 2.2, gz0 + Hh - .3)[None])[0]; sal = .10 * sin(p['t'] * 6) + p['sap']; uc = kk + A(sin(.42 + sal), 0, cos(.42 + sal)) * 7.6; w = np.linspace(0, 1, 16)[:, None]; e = kk * (1 - w) + uc * w; cizgi(e, np.where(w[:, 0] < .5, .34, .23), mal('krom', .2, metal=1), .85, n=14); v, y = kure(.72, .72, .72, 26, 18); koy(v + uc, y, mal('krom', .2, metal=1), .9); v, y = kure(1.5, 1.5, .9, 32, 20); koy(v + kk, y, mal('deri', .5, .1), .10)
    # gövde
    fg = lambda P: kutu(np.stack([P[:, 0] * (1 + .018 * (P[:, 2] - 4)), P[:, 1], P[:, 2]], 1), (0, .8, 8.1), (6.4, 4.4, 4.3), 2.6)
    v, y = yuzey(fg, (-8, -6, 2), (8, 7, 14), .24); koy(gv(v), y, mal('saten', .30, kaplama=.35, kappur=.18, doku=.02, olcek=60), lambda V: .105 + .50 * yumusak(6.75, 6.65, V[:, 2] - p['z']))
    fku = lambda P: np.maximum(fg(P) - .13, np.abs(P[:, 2] - 6.7) - .17); v, y = yuzey(fku, (-7, -4.4, 6.2), (7, 6, 7.2), .11); koy(gv(v), y, mal('krom', .2, metal=1), .72)
    dy_ = float(onde(fg, -1.9, 9.5)[0]); dug = lambda v: gv(v @ np.array([[1, 0, 0], [0, 0, 1], [0, -1, 0]]).T * A(1, 1, 1) + A(-1.9, dy_, 9.5))
    v, y = torna(egri([(.02, .62), (.75, .60), (1.05, .45), (1.12, .1), (1.12, -.2)], 8), 60); koy(dug(v), y, mal('deri', .5, .1), .06); v, y = torna(egri([(1.22, -.2), (1.22, .16), (1.40, .24), (1.58, .14), (1.62, -.2)], 6), 60); koy(dug(v), y, mal('krom', .2, metal=1), .8)
    cizgi(gv(np.stack([-1.9 + np.linspace(.1, .55, 6), np.full(6, dy_ - .66), 9.5 + np.linspace(.12, .66, 6)], 1)), .12, mal('lastik', .42, .15, kaplama=.15, kappur=.3), .85, n=8)
    for i in range(3): x = np.linspace(1.0, 4.0, 14); cizgi(gv(np.stack([x, onde(fg, x, 0 * x + 8.55 + i * .95) - .02, 0 * x + 8.55 + i * .95], 1)), uclu(14, .20), mal('deri', .5, .1), .012, n=8)
    # kollar, bacaklar: boğumlu metal boru
    bog = lambda n, r: r * (1 + .17 * np.cos(np.arange(n) * 2 * pi / 6))
    for s, a, o in ((-1, p['sol'], p['solO']), (1, p['sag'], p['sagO'])):
        om = (s * 6.0, .2, 10.4); uc = el_yeri(om, 8.2, a, s, o); e, _ = uzuv(om, uc, 1, 1, (s * 1.9, -.4, -1.2), 96); cizgi(gv(e), bog(96, .72), mal('krom', .2, metal=1), .62, n=18); v, y = kure(1.15, 1.15, 1.15, 28, 18); koy(gv(v + A(*om)), y, mal('deri', .5, .1), .12)
        T = e[-1] - e[-6]; T /= np.linalg.norm(T); fe = lambda P: ekle(ekle(top(P, uc + T * .9, 1.75), kapsul(P, uc + T * .6 + A(-s * .9, -.5, .2), uc + T * 1.4 + A(-s * 2.1, -.7, .5), .75, .62), .5), kapsul(P, uc - T * .7, uc + T * .3, 1.25, 1.35), .3); v, y = yuzey(fe, uc - 4, uc + 5, .2); koy(gv(v), y, mal('lastik', .42, .15, kaplama=.15, kappur=.3), .74)
        e = np.stack([0 * np.linspace(0, 1, 60) + s * 3.2, 0 * np.linspace(0, 1, 60) + .3, np.linspace(5, 1.4, 60)], 1) + A(0, 0, p['z'] * .8); cizgi(e, bog(60, .8), mal('krom', .2, metal=1), .62, n=18)
        v, y = yuzey(lambda P: cikar(ekle(elips(P, (s * 3.4, -1.3, .9), (2.5, 3.5, 1.9)), top(P, (s * 3.3, .3, 1.5), 1.6), .8), P[:, 2] + .05, .3), (s * 3.4 - 4, -6, -1), (s * 3.4 + 4, 4, 5), .2); koy(v + A(0, 0, p['z'] * .8), y, mal('lastik', .42, .15, kaplama=.15, kappur=.3), .55)

# ==================== PATİ: her şeyi merak eden yavru kedi ====================
def pati(p):
    M = (0, .5, 12.0); Rb = dony(p['eg']) @ donz(p['yon']); bas = lambda v: cevir(v, Rb, M, (0, 0, p['z'])); ters = lambda P: (P - A(0, 0, p['z']) - A(*M)) @ Rb + A(*M); gv = lambda v: cevir(v, dony(p['eg'] * .3) @ donz(p['yon'] * .4), (0, 0, 3), (0, 0, p['z'])); hz = 18.4
    ku = p.get('kul', 0.0); kulak = [((s * 5.3, .3, hz + 4.6), (s * (7.9 + ku * .8), .5, hz + 10.6 - ku * 1.2)) for s in (-1, 1)]; KB = 6.7
    def kul_yer(P, i): a, b = A(*kulak[i][0]), A(*kulak[i][1]); T = (b - a) / np.linalg.norm(b - a); Q = P - a; return Q @ T, Q @ np.cross(A(0, 1, 0), T), Q[:, 1]
    en_ = lambda t: 3.75 * np.clip(1 - (np.clip(t, 0, KB) / KB) ** 1.25, .0004, 1) ** .66
    def fkul(P, i): t, w, d = kul_yer(P, i); g = en_(t); kal = 1.25 - .5 * np.clip(t / KB, 0, 1); e = np.sqrt((w / g) ** 2 + (d / kal) ** 2 + 1e-9); dd = (e - 1) * np.minimum(g, kal) * .75; oy = top(P, A(*kulak[i][0]) + A((-1 if i == 0 else 1) * .7, -2.3, 2.2), 1.9); return cikar(np.maximum(dd, np.maximum(-t - 2, t - KB)), oy, .6)
    def fb(P):
        d = elips(P, (0, 0, hz + .3), (9.3, 7.2, 7.1))
        for s in (-1, 1): d = ekle(d, elips(P, (s * 5.2, -1.8, hz - 2.6), (4.6, 4.2, 3.7)), 2.6)
        return ekle(d, elips(P, (0, -5.9, hz - 2.9), (2.7, 1.7, 1.7)), 1.6)
    ft = lambda P: ekle(fb(P), np.minimum(fkul(P, 0), fkul(P, 1)), 1.3); ac = p['goz'] * (1 - p['gul']); gx, gz = 4.35, hz - .35; fum, ak = .30, 1.0
    v, y = yuzey(ft, (-13, -9, hz - 8), (13, 9, hz + 12), .27)
    def ren(P):
        q = ters(P); x, z = np.abs(q[:, 0]), q[:, 2] - hz; on = q[:, 1] < 0; ag = yumusak(1.12, .86, np.sqrt((x / 4.7) ** 2 + ((z + 4.3) / 3.5) ** 2)); ag = np.maximum(ag, yumusak(.40, -.40, x - 1.45 * np.sqrt(np.clip(1 - (z + 2.5) / 6.6, 0, 1))) * (z > -3.5) * (z < 4.2)) * on; ic = np.zeros(len(q))
        for i in (0, 1): t, w, d = kul_yer(q, i); ic = np.maximum(ic, yumusak(.84, .50, np.abs(w) / np.maximum(en_(t), .3)) * yumusak(.9, 3.0, t) * yumusak(KB - .6, KB - 2.0, t) * (d < .1))
        cz = yumusak(.42, .05, np.abs(x - 3.1 - .14 * z)) * yumusak(3.6, 4.4, z) * (z < 7.6) * on; cz = np.maximum(cz, yumusak(.42, .05, np.abs(z - .55 + .16 * (x - 8))) * (x > 7.6) * on); cz = np.maximum(cz, yumusak(.42, .05, np.abs(z + 1.35 + .16 * (x - 8))) * (x > 7.9) * on)
        return (fum * (1 - .62 * cz)) * (1 - ag) * (1 - ic) + ak * ag + .62 * ic * (1 - ag)
    koy(bas(v), y, mal('kedi', .8, .4), lambda V: ren(V) * .8)
    bur = lambda q: (np.abs(q[:, 0]) < .75) & (np.abs(q[:, 2] - hz + 2.05) < .5) & (q[:, 1] < -5); agz = lambda q: (np.abs(q[:, 0]) < 1.6) & (np.abs(q[:, 2] - hz + 3.35) < .55) & (q[:, 1] < -5); gol = lambda q: ((np.abs(q[:, 0]) - gx) / 2.5) ** 2 + ((q[:, 2] - gz) / 2.85) ** 2 < 1
    def boyu_(P): q = ters(P); x, z = np.abs(q[:, 0]), q[:, 2] - hz; on = q[:, 1] < -2; return (.80 - .34 * on * yumusak(8, 5, x)) + .75 * yumusak(6.5, 9.5, x) * yumusak(3, -1, z) * yumusak(-7, -3, z) + .55 * yumusak(5.5, 7.2, z) * yumusak(3.2, 1.0, x)
    tuy(bas(v), y, 72000, boyu_, .043, ren, lambda P: (lambda q: np.stack([q[:, 0] * .10, 0 * q[:, 0] + .15, (q[:, 2] - hz + 1.5) * .05], 1))(ters(P)), .22, obek=.13, olmaz=lambda P: (lambda q: ((gol(q) & (ac > .25)) | bur(q) | agz(q)) & (q[:, 1] < 0))(ters(P)), tohum=4)
    # gözler: iri, parlak, altta açık iris hilali
    for s in (-1, 1):
        X = s * gx; yy = float(onde(fb, X, gz)[0])
        if ac > .25:
            v, y = kure(2.45, 1.25, 2.8, 110, 76); vx, vz = v[:, 0] / 2.45, v[:, 2] / 2.8; rr = np.sqrt(vx ** 2 + vz ** 2); be = np.sqrt((vx - p['bakX'] * .10) ** 2 + (vz - .06 + p['bakY'] * .08) ** 2)
            r_ = .005 + .30 * yumusak(.56, .70, be) * yumusak(.93, .80, rr) * yumusak(.35, -.75, vz); v[:, 2] *= min(1, ac); koy(bas(cevir(v, donz(s * .42)) + A(X, yy + .30, gz)), y, goz_mal(), r_)
            for dx, dz, r in ((-.72, 1.05, .78), (.78, -.95, .34), (-.95, -.55, .17)): parlak(bas(A(X + dx + p['bakX'] * .35, yy - .98, gz + dz * min(1, ac))[None])[0], r)
        else: u = np.linspace(-1, 1, 17); yk = 1 if p['gul'] > .5 else -.55; x, z = X + u * 2.1, gz - .3 * yk - .4 + 1.6 * yk * (1 - u * u); cizgi(bas(np.stack([x, onde(fb, x, z) - .55, z], 1)), uclu(17, .46), goz_mal(), .008)
    # burun, küçük kedi ağzı, kısa bıyıklar
    v, y = yuzey(lambda P: ekle(elips(P, (0, 0, .12), (.82, .5, .40)), top(P, (0, 0, -.24), .28), .5), (-2, -1.5, -1.5), (2, 1.5, 1.5), .11); by = float(onde(fb, 0, hz - 2.05)[0]); koy(bas(v + A(0, by - .32, hz - 2.0)), y, mal('burun', .28, kaplama=.5), .05)
    u = np.linspace(0, 1, 16)
    for s in (-1, 1): x, z = s * 1.35 * u, hz - 2.95 - .62 * np.sin(u * pi * .92) ** .9 + .10 * u; cizgi(bas(np.stack([x, onde(fb, x, z) - .46, z], 1)), .155 * (1 - u ** 5 * .5), mal('ince', .7), .015)
    for s in (-1, 1):
        for dz, eg_ in ((.25, .10), (-.55, -.07)): w = np.linspace(0, 1, 16); X = s * 5.6; b0 = A(X, float(onde(fb, X, hz - 3.2 + dz)[0]) - .3, hz - 3.2 + dz); e = b0 + np.stack([s * 5.4 * w, -.7 * w + 1.2 * w * w, eg_ * 5.4 * w - .9 * w * w], 1); cizgi(bas(e), .07 * (1 - .75 * w), mal('biyik', .4), .9, n=6)
    # tombul gövde, beyaz göbek
    fg = lambda P: ekle(elips(P, (0, .8, 6.9), (5.5, 4.8, 5.9)), elips(P, (0, .2, 10.8), (4.2, 3.8, 3.6)), 2.2); go = lambda P: (lambda k: fum * (1 - k) + ak * k)(yumusak(1.12, .84, np.sqrt((P[:, 0] / 3.3) ** 2 + ((P[:, 2] - p['z'] - 8.2) / 4.9) ** 2)) * (P[:, 1] < 0))
    v, y = yuzey(fg, (-8, -6, 0), (8, 7, 16), .28); koy(gv(v), y, mal('kedi', .8, .4), lambda V: go(V) * .8); tuy(gv(v), y, 30000, lambda P: .68 + .35 * (go(P) > .7), .046, go, lambda P: A(0, 0, -.75), .22, obek=.14, tohum=11)
    # kollar ve patiler: kendi tüyüyle beyaz, kaldırınca yastıkları görünür
    for s, a, o in ((-1, p['sol'], p['solO']), (1, p['sag'], p['sagO'])):
        om = (s * 4.3, -1.9, 10.4); uc = el_yeri(om, 6.6, a, s, o); e, r = uzuv(om, uc, 1.55, 1.6, (s * .9, -.2, -.4)); T = e[-1] - e[-3]; T /= np.linalg.norm(T); x2 = np.cross(A(0, 1, 0), T); x2 /= np.linalg.norm(x2); on = np.cross(T, x2); on = on if on[1] < 0 else -on
        fe = lambda P: ekle(ekle(yol(P, e[::3], r[::3]), top(P, uc + T * .5, 2.05), .9), np.minimum(np.minimum(top(P, uc + T * 1.75 - x2 * 1.15, .95), top(P, uc + T * 2.1, 1.0)), top(P, uc + T * 1.75 + x2 * 1.15, .95)), .55); kr = lambda P: fum + (ak - fum) * yumusak(-1.7, -.9, (P - gv(uc[None])[0]) @ T)
        v, y = yuzey(fe, np.minimum(e.min(0), uc) - 3.8, np.maximum(e.max(0), uc) + 3.8, .24); koy(gv(v), y, mal('kedi', .8, .4), lambda V: kr(V) * .85)
        ya = float(yumusak(1.1, 1.7, a)); yst = [(T * .15, 1.05, .80)] + [(T * 1.95 + x2 * k * 1.12 - T * abs(k) * .35, .46, .50) for k in (-1, 0, 1)]; yu = lambda P: np.min([np.linalg.norm((P - (gv(uc[None])[0] + q)) - np.outer((P - (gv(uc[None])[0] + q)) @ on, on), axis=1) - b_ for q, b_, _ in yst], 0)
        tuy(gv(v), y, 11500, .42, .040, kr, lambda P: T * .45, .22, obek=.10, tohum=30 + s, olmaz=(lambda P: (yu(P) < .12) & ((P - gv(uc[None])[0]) @ on > .3)) if ya > .02 else None)
        if ya > .02:
            for q, b_, h_ in yst: k_ = uc + q; g_ = np.linspace(0, 4, 90)[:, None]; dd = fe(k_ + on * g_); yz_ = k_ + on * float(g_[np.argmax(dd > 0)][0]); v, y = kure(b_ * ya, .34 * ya, b_ * h_ / .62 * .82 * ya if b_ > .9 else b_ * ya, 30, 20); koy(gv(v @ np.stack([x2, -on, T]) + yz_), y, mal('yastik', .45, .2, ss=.3), .26)
        fa = lambda P: cikar(ekle(ekle(elips(P, (s * 3.0, -1.5, 1.5), (2.35, 3.0, 1.95)), np.minimum(np.minimum(top(P, (s * 3.0 - 1.2, -3.9, 1.15), 1.0), top(P, (s * 3.0, -4.25, 1.2), 1.05)), top(P, (s * 3.0 + 1.2, -3.9, 1.15), 1.0)), .55), kapsul(P, (s * 2.9, .4, 1.8), (s * 2.9, .4, 4.4), 1.9, 2.0), 1.0), P[:, 2] + .05, .3); fr_ = lambda P: fum + (ak - fum) * yumusak(3.6, 2.6, P[:, 2] - p['z'] * .8)
        v, y = yuzey(fa, (s * 3.0 - 4.4, -7, -1), (s * 3.0 + 4.4, 4, 7), .24); v = v + A(0, 0, p['z'] * .8); koy(v, y, mal('kedi', .8, .4), lambda V: fr_(V) * .85); tuy(v, y, 9000, .40, .040, fr_, lambda P: A(0, -.25, -.15), .22, obek=.10, tohum=50 + s, olmaz=lambda P: P[:, 2] - p['z'] * .8 < .25)
    # kabarık kuyruk: ucu kürkün içinden ışıldar
    k, t = p['kuy'], p['t']; sal = .42 * sin(t * 2.6) + k * 2.0; N = [(1.5, 4.0, 3.8), (5.6, 5.2, 3.2), (9.6, 5.0, 4.8), (11.8 + sal * .2, 4.6, 8.4), (12.2 + sal * .5, 4.2, 12.4), (13.4 + sal * .8, 3.8, 16.2), (15.0 + sal, 3.4, 19.6), (15.2 + sal * 1.1, 3.2, 22.8), (16.6 + sal * 1.2, 3.0, 26.0)]
    e = egri(N, 14); n = len(e); fr = np.arange(n) / (n - 1); r = np.interp(fr, [0, .15, .5, .68, .82, .93, 1], [1.5, 1.5, 1.6, 2.0, 2.15, 1.35, .3]); T = np.gradient(e, axis=0); T /= boy(T)[:, None]; kes_ = int(n * .64); zz_ = A(0, 0, p['z'])
    ix = lambda P: (((P - zz_)[:, None] - e[None, ::2]) ** 2).sum(2).argmin(1) * 2; yer2 = lambda P: fr[np.clip(ix(P), 0, n - 1)]; sic = lambda P: yumusak(.54, .74, yer2(P)); zr = np.random.default_rng(77)
    v, y = boru(e[:kes_], r[:kes_], 28); koy(v + zz_, y, mal('kedi', .8, .4), .28); v, y = boru(e[kes_ - 1:], r[kes_ - 1:], 28); koy(v + zz_, y, isik_mal('kuyruk', .85, .55), lambda V: .12 + .75 * sic(V) * p['isik'], 'alev', golge=False)
    v, y = boru(e, r, 28); yat = lambda P: T[np.clip(ix(P), 0, n - 1)] * (.85 + 2.6 * yumusak(.80, .97, yer2(P)))[:, None]; bant = lambda P: fum * (1 - .45 * yumusak(.25, .75, np.cos(yer2(P) * 2 * pi * 6.5)) * (yer2(P) > .12))
    tuy(v + zz_, y, 26000, lambda P: .95 + .55 * sic(P), .045, bant, yat, .24, obek=.14, tohum=17, olmaz=lambda P: zr.random(len(P)) < sic(P) ** 1.4)
    tuy(v + zz_, y, 28000, lambda P: 1.0 + .85 * sic(P) + .8 * yumusak(.90, 1.0, yer2(P)), .05, lambda P: (.12 + 1.0 * sic(P)) * p['isik'], yat, .25, obek=.18, tohum=18, olmaz=lambda P: zr.random(len(P)) > sic(P), m=isik_mal('kuytuy', 1.0, .80), grup='alev')
    lamba(e[int(n * .86)] + A(-2.6, -3.4, p['z']), 11 * p['isik'], .7)

# ==================== FİLİZ: ilgi gördükçe açan utangaç saksı ====================
def filiz(p):
    M = (0, 0, 3); bas = lambda v: cevir(v, dony(p['eg'] * .6) @ donz(p['yon']), M, (0, 0, p['z']))
    # saksı: kalın dudaklı, el yapımı seramik. Üstü parlak sır, altı çıplak hamur
    pr = egri([(.02, 3.2), (4.6, 3.2), (6.1, 3.4), (6.75, 4.3), (7.5, 8.6), (8.45, 14.2), (8.85, 16.2), (9.9, 16.55), (10.35, 17.4), (10.4, 19.0), (10.05, 20.0), (9.35, 20.25), (8.75, 19.8), (8.6, 18.6), (8.4, 17.6)], 40)
    v, y = torna(pr, 220); v[:, :2] *= (1 + .006 * np.sin(np.arctan2(v[:, 1], v[:, 0]) * 3 + v[:, 2] * .8))[:, None]
    def ren(P):
        a = np.arctan2(P[:, 0], -P[:, 1]); sinir = 6.75 - .85 * np.cos(a * 3) + .22 * np.sin(a * 7 + .9) + .14 * np.sin(a * 13); return .40 + .46 * yumusak(sinir - .12, sinir + .12, P[:, 2])
    y = np.array(y); alt = v[y][:, :, 2].mean(1) < 6.9; koy(bas(v), y, mal('sir', .30, kaplama=.75, kappur=.06, benek=9, ss=.15), ren(v))
    # toprak
    tx, ty = kure(8.7, 8.7, 1.5, 120, 60); h_ = lambda q: .22 * np.sin(q[:, 0] * 3.1 + 1) * np.cos(q[:, 1] * 2.7) + .16 * np.sin(q[:, 0] * 6.3 + q[:, 1] * 5.1) + .10 * np.sin(q[:, 0] * 11 - q[:, 1] * 13); tx[:, 2] = 18.2 + tx[:, 2] * .8 + h_(tx); koy(bas(tx), ty, mal('toprak', .95, doku=.9, olcek=14), .045)
    z = np.random.default_rng(3)
    for _ in range(26): a, r = z.random() * 6.28, 8.0 * z.random() ** .5; v, y = kure(*(.22 + .30 * z.random(3)), 14, 10); koy(bas(v + A(r * cos(a), r * sin(a), 19.35 + .3 * (1 - (r / 8) ** 2))), y, mal('toprak', .95, doku=.9, olcek=14), .05 + .28 * (z.random() > .72))
    # yüz: sırın üstünde
    dz_ = pr[120:240]
    yz = lambda x, zz: -np.sqrt(np.maximum(np.interp(zz, dz_[:, 1], dz_[:, 0]) ** 2 - np.asarray(x) ** 2, .1)); gx, gz = 3.6, 11.9; ac = p['goz'] * (1 - p['gul'])
    for s in (-1, 1):
        X = s * gx + p['bakX'] * .8; Z = gz - p['bakY'] * .6; yy = float(yz(X, Z))
        if ac > .25: v, y = kure(1.62, .6, 2.2 * min(1, ac), 40, 26); koy(bas(cevir(v, donz(s * .40)) + A(X, yy + .02, Z)), y, goz_mal(), .006); parlak(bas(A(X - .42, yy - .56, Z + .75)[None])[0], .48); parlak(bas(A(X + .42, yy - .48, Z - .8)[None])[0], .20)
        else: u = np.linspace(-1, 1, 15); x, zz = X + u * 1.55, Z - .5 + 1.35 * (1 - u * u); cizgi(bas(np.stack([x, yz(x, zz) - .12, zz], 1)), uclu(15, .38), goz_mal(), .008)
        th = np.linspace(0, 2 * pi, 40, endpoint=False); q = np.vstack([np.stack([s * 5.55 + 1.15 * r_ * np.sin(th), 9.45 + .72 * r_ * np.cos(th)], 1) for r_ in np.linspace(.02, 1, 14)]); koy(bas(np.stack([q[:, 0], yz(q[:, 0], q[:, 1]) - .10, q[:, 1]], 1)), izgara(40, 14), mal('yanak', .5, kaplama=.4), .52)
    u = np.linspace(-1, 1, 13); x, zz = u * 1.05 + p['bakX'] * .6, 10.0 + .55 * u * u; cizgi(bas(np.stack([x, yz(x, zz) - .08, zz], 1)), uclu(13, .24), goz_mal(), .01)
    # sap: koşarken geride kalır, rüzgârda salınır
    t = p['t']; sal = .55 * sin(t * 2.4) + p['sap'] * 5 - p['eg'] * 6; N = [(0, 0, 18.6), (-.6, 0, 20.8), (-.6 + sal * .25, -.2, 23.4), (.7 + sal * .7, -.6, 25.9), (2.6 + sal, -1.0, 27.4)]; e = egri(N, 16); n = len(e); w = np.linspace(0, 1, n); cizgi(bas(e), .72 - .22 * w, mal('sap', .5, .25, ss=.2), .42, n=18)
    T = np.gradient(e, axis=0); T /= boy(T)[:, None]
    # yapraklar: damarlı, oluklu, uçları sarkık
    def yaprak(k, s, uz, gen, dik, sark, on):
        nu, nv = 60, 40; U, V_ = np.meshgrid(np.linspace(0, 1, nu), np.linspace(-1, 1, nv)); U, V_ = U.ravel(), V_.ravel(); ge = gen * np.sin(pi * U ** .72) ** .85 * (1 - .15 * U); d = U * uz; ac_ = dik - sark * U ** 1.4; q = np.linspace(0, 1, 200); cx, cz = np.cumsum(np.cos(dik - sark * q ** 1.4)) / 200 * uz, np.cumsum(np.sin(dik - sark * q ** 1.4)) / 200 * uz
        X, Z = np.interp(U, q, cx), np.interp(U, q, cz); oluk = .42 * np.abs(V_) ** 1.5 * ge * .55; dam = np.abs(V_) * 5.0 - U * 9; dalga = .07 * np.cos(dam * 2 * pi / 1.6) * (1 - np.abs(V_) ** 4) + .10 * np.sin(U * 17) * np.abs(V_) ** 3
        kd = .95; ny, nd = V_ * ge * cos(kd), V_ * ge * sin(kd) + oluk * .7 + dalga; P = np.stack([s * (X - np.sin(ac_) * nd), on * U - ny + .5 * oluk, Z + np.cos(ac_) * nd], 1); ren_ = .50 + .22 * yumusak(.10, .0, np.abs(V_)) + .10 * np.cos(dam * 2 * pi / 1.6) * (np.abs(V_) < .92); return P + k, np.array(izgara(nu, nv, False)), ren_
    for k, s, uz, gen, dik, sark, on in ((e[int(n * .30)], -1, 9.8, 2.8, .72, 1.45, -2.0), (e[int(n * .46)], 1, 8.4, 2.4, .38, 1.10, -3.0)):
        v, y, r = yaprak(k, s, uz, gen, dik + .10 * sin(t * 2.4 + s), sark, on); o = koy(bas(v), y, mal('yaprak', .42, .35, kaplama=.25, kappur=.25, ss=.25), r); md = o.modifiers.new('k', 'SOLIDIFY'); md.thickness = .022
    # tomurcuk: iç içe taç yapraklar; ac 0 kapalı, 1 açık
    uc, D_ = e[-1], T[-1]; x2 = np.cross(A(0, 1, 0), D_); x2 /= np.linalg.norm(x2); R = np.stack([x2, np.cross(D_, x2), D_], 1); cic = p['ac']
    v, y = kure(1, 1, 1, 30, 20); koy(bas((v * A(1.35, 1.35, 1.2)) @ R.T + uc), y, mal('sap', .5, .25, ss=.2), .42)
    def tac(k, ac_, uz, gen, ic, gu):
        nu, nv = 26, 30; F, H = np.meshgrid(np.linspace(-1, 1, nu), np.linspace(0, 1, nv)); F, H = F.ravel(), H.ravel(); g = gen * np.sin(pi * np.clip(H * .86 + .10, 0, 1)) ** .75 * F; q = np.linspace(0, 1, 120); egri_ = ac_ * (1.35 * q ** .55) + (1 - ac_) * (.95 * (1 - q * 1.75)); rr, hh = np.cumsum(np.sin(egri_)) / 120 * uz + ic, np.cumsum(np.cos(egri_)) / 120 * uz
        r = np.interp(H, q, rr); h = np.interp(H, q, hh); a = k + g / np.maximum(r + .8, 1.0) * (1 - .45 * ac_); r = r + .25 * ac_ * F ** 2; P = np.stack([r * np.sin(a), -r * np.cos(a), h], 1); return P @ R.T + uc + D_ * .35, np.array(izgara(nu, nv, False)), gu * (.62 + .55 * (1 - H) ** 1.2 + .10 * np.cos(F * 3))
    for i in range(5): v, y, r = tac(i * 2 * pi / 5 + .3, cic, 7.2, 3.8, .95, 1.25); o = koy(bas(v), y, isik_mal('tac', 1.15, .66, .05), r * p['isik'], 'alev', golge=False); md = o.modifiers.new('k', 'SOLIDIFY'); md.thickness = .015
    for i in range(4): v, y, r = tac(i * 2 * pi / 4 + .9, cic * .55, 6.3, 3.0, .60, 1.7); koy(bas(v), y, isik_mal('tac2', 1.25, .9), r * p['isik'], 'alev', golge=False)
    v, y = kure(1.3, 1.3, 1.75, 26, 20); koy(bas((v + A(0, 0, 2.2)) @ R.T + uc), y, isik_mal('oz', 1.6, 1.1), 1.2 * p['isik'], 'alev', golge=False)
    lamba(bas((uc + D_ * 2.4 + A(0, -4.0, 0))[None])[0], 11 * p['isik'], .5); lamba(bas((uc + D_ * 2.4)[None])[0], 8 * p['isik'], .3)
    # kollar: esnek filiz, ucunda dolgun yaprak el; ayaklar: hamurdan minik ayak
    for s, a, o in ((-1, p['sol'], p['solO']), (1, p['sag'], p['sagO'])):
        om = (s * 7.7, -1.6, 12.6); uc_ = el_yeri(om, 6.4, a, s, o); e2, r2 = uzuv(om, uc_, .85, .95, (s * 1.0, -.3, -.7)); cizgi(bas(e2), r2, mal('sap', .5, .25, ss=.2), .42, n=20); T2 = e2[-1] - e2[-3]; T2 /= np.linalg.norm(T2); x3 = np.cross(A(0, 1, 0), T2); x3 /= np.linalg.norm(x3)
        fe = lambda P: ekle(ekle(elips(cevir(P - uc_ - T2 * 1.2, np.stack([x3, np.cross(T2, x3), T2])), (0, 0, 0), (1.75, 1.35, 2.05)), top(P, uc_ - T2 * .2, 1.0), .6), kapsul(P, uc_ + T2 * .6, uc_ + T2 * 1.3 - x3 * s * 1.7 + A(0, -.4, 0), .75, .60), .4); v, y = yuzey(fe, uc_ - 4.5, uc_ + 4.5, .2); koy(bas(v), y, mal('yaprak', .42, .35, kaplama=.25, kappur=.25, ss=.25), .55)
        fa = lambda P: cikar(ekle(elips(P, (s * 3.5, -1.4, 1.0), (2.5, 3.3, 1.9)), kapsul(P, (s * 3.4, 0, 4.2), (s * 3.4, 0, 1.6), 1.3, 1.5), 1.0), P[:, 2] + .05, .3); v, y = yuzey(fa, (s * 3.5 - 4, -6, -1), (s * 3.5 + 4, 4, 6), .2); koy(v + A(0, 0, p['z'] * .8), y, mal('sir2', .55, kaplama=.2, kappur=.3, benek=9), .44)

# ==================== POF: çabuk küsen, çabuk barışan fırtına bulutu ====================
SIM = [(1.25, 6.2), (-2.55, .55), (-.55, .55), (-1.75, -4.6), (2.75, 1.75), (.60, 1.75), (3.0, 6.2)]
def pof(p):
    s_ = 1 + .10 * p['kiz']; M = (0, 0, 14); bas = lambda v: cevir(cevir(np.asarray(v, float), dony(p['eg']) @ donz(p['yon']), M) * 1.0, np.eye(3), M, (0, 0, p['z'])); ters = lambda P: (P - A(0, 0, p['z'] + 14)) @ (dony(p['eg']) @ donz(p['yon'])) + A(0, 0, 14)
    L = [((-9.6, .4, 12.6), 5.9), ((-1.8, .4, 17.6), 8.4), ((8.8, .4, 14.0), 6.7), ((-.4, -.4, 11.6), 7.4), ((-4.8, -.1, 9.4), 4.9), ((5.4, -.1, 9.4), 5.0)]
    def fc(P):
        d = None
        for c, r in L: q = top(P * A(1, 1.12, 1), (c[0] * s_, c[1], 13 + (c[2] - 13) * s_), r * s_); d = q if d is None else ekle(d, q, 2.3)
        return d
    bx, bz, bo = .1, 8.8, .56  # karnındaki şimşek
    poly = np.array(SIM) * bo; f2 = lambda P: cokgen(np.stack([P[:, 0] - bx, P[:, 2] - bz], 1), poly)
    yb = float(onde(fc, bx, bz)[0]); f = lambda P: cikar(fc(P), np.maximum(f2(P) - .75, np.abs(P[:, 1] - yb) - 1.5), .5)
    v, y = yuzey(f, (-19, -10, 1), (20, 12, 31), .34); alt = lambda P: .24 + .72 * yumusak(4.5, 19, ters(P)[:, 2] + .12 * ters(P)[:, 0]); koy(bas(v), y, mal('pamuk', .9, .4), lambda V: alt(V) * .95)
    gx, gz = 4.0, 16.4; ac = p['goz'] * (1 - p['gul']); ox = -.5
    def olmaz(P): q = ters(P); g = ((ac > .25) & (((np.abs(q[:, 0] - ox) - gx) / 2.05) ** 2 + ((q[:, 2] - gz) / 2.6) ** 2 < 1)) | ((np.abs(q[:, 0] - ox) < 1.5) & (np.abs(q[:, 2] - 14.15) < .62)); return ((f2(q) < .62) | g) & (q[:, 1] < 0)
    tuy(bas(v), y, 110000, lambda P: .62 + .10 * np.sin(P[:, 0] * 1.3 + P[:, 2]), .042, alt, None, .34, obek=.10, dalga=.15, olmaz=olmaz, tohum=2)
    # yüz
    for s in (-1, 1):
        X = ox + s * gx + p['bakX'] * .5; yy = float(onde(fc, X, gz)[0])
        if ac > .25:
            v, y = kure(1.95, 1.0, 2.5 * min(1, ac), 44, 28); koy(bas(cevir(v, donz(s * .30)) + A(X, yy - .15, gz)), y, goz_mal(), .006); parlak(bas(A(X - .5, yy - 1.12, gz + .85)[None])[0], .55); parlak(bas(A(X + .5, yy - 1.05, gz - .9)[None])[0], .24)
        else: u = np.linspace(-1, 1, 15); x, z = X + u * 1.8, gz - .6 + 1.6 * (1 - u * u); cizgi(bas(np.stack([x, onde(fc, x, z) - .85, z], 1)), uclu(15, .44), goz_mal(), .008)
        if p['kiz'] > .05: w = np.linspace(-1, 1, 12); x = X + w * 1.9; z = gz + 3.1 + s * w * .75 * p['kiz']; cizgi(bas(np.stack([x, onde(fc, x, z) - 1.15, z], 1)), uclu(12, .42 * min(1, p['kiz'] * 2)), mal('ince', .7), .03)
    u = np.linspace(-1, 1, 13); x, z = ox + u * 1.05, 14.0 + .55 * u * u * (1 - 2.2 * p['kiz']) + .5 * p['kiz']; cizgi(bas(np.stack([x, onde(fc, x, z) - .85, z], 1)), uclu(13, .25), mal('ince', .7), .012)
    # şimşek: gömülü, yuvarlak kenarlı, kalın
    fs = lambda P: (lambda a, b: np.minimum(np.maximum(a, b), 0) + np.sqrt(np.maximum(a, 0) ** 2 + np.maximum(b, 0) ** 2) - .42)(f2(P) + .30, np.abs(P[:, 1] - yb - .1) - .5); v, y = yuzey(fs, (bx - 3.5, yb - 2.5, bz - 5), (bx + 3.5, yb + 2.5, bz + 5.5), .13); koy(bas(v), y, isik_mal('simsek', 1.5, .8, .05), p['isik'], 'alev', golge=False); lamba(bas(A(bx, yb - 3.6, bz)[None])[0], 17 * p['isik'], .7); lamba(bas(A(bx, yb - 1.0, bz - 4)[None])[0], 4 * p['isik'], .3)
    # kollar, botlar
    for s, a, o in ((-1, p['sol'], p['solO']), (1, p['sag'], p['sagO'])):
        om = (s * 12.6, -3.2, 10.6); uc = el_yeri(om, 5.4, a, s, o); e, r = uzuv(om, uc, 1.55, 1.6, (s * .6, -.3, -.4)); fk = lambda P: ekle(yol(P, e[::3], r[::3]), top(P, e[-1], 2.0), .5); v, y = yuzey(fk, np.minimum(e.min(0), uc) - 3.4, np.maximum(e.max(0), uc) + 3.4, .28); koy(bas(v), y, mal('pamuk', .9, .4), .82); tuy(bas(v), y, 11000, .5, .042, .92, None, .34, obek=.14, dalga=.08, tohum=40 + s)
        fa = lambda P: ekle(cikar(elips(P, (s * 3.7, -1.2, 1.1), (2.35, 3.3, 2.0)), P[:, 2] + .05, .3), kapsul(P, (s * 3.6, .1, 1.6), (s * 3.6, .1, 5.2), 1.7, 1.75), .8); v, y = yuzey(fa, (s * 3.7 - 4, -6, -1), (s * 3.7 + 4, 4, 8), .2); koy(v + A(0, 0, p['z'] * .8), y, mal('bot', .32, kaplama=.5, kappur=.15), lambda V: .10 + .42 * yumusak(.62, .55, V[:, 2] - p['z'] * .8))
    if p['yag'] >= 0:
        for i, x in enumerate((-6.5, .6, 7.2)):
            u = p['yag'] * 1.5 - i * .22
            if 0 < u < 1: z = 24 + i % 2 * 2 + 12 * (1 - u); w = np.linspace(0, 1, 30); pr = np.stack([.62 * np.sin(pi * w ** .62) ** .9 * (1 - .15 * w) + .001, (1 - w) * 0 + w * 2.6], 1)[::-1]; v, y = torna(pr, 26); koy(v + A(x, -9, z), y, isik_mal('damla', .95, .45, .25), 1.0, 'alev', golge=False)
POZ = dict(pervane=1.28, pof=1.12, pati=1.30)
