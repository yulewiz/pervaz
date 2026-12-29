# Fitil'in uygulamalara göre eline aldığı şeyler. Ölçü birimi modelinkidir (Fitil'in boyu 31).
# Her eşya tek ağdır; y ekseni derinliktir, önü -y'ye bakar. Renkler gri tonludur, ışık temadan gelir.
import bpy, bmesh, math, numpy as np
from math import sin, cos, pi

def _al(bm, m, duzle=True):
    """bmesh -> (noktalar, yüzler, yumuşak mı, malzeme); düz yüzler düz kalır, kenarlar yumuşar"""
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces); bm.verts.index_update(); bm.normal_update()
    v = np.array([p.co[:] for p in bm.verts]); y = [tuple(p.index for p in f.verts) for f in bm.faces]
    s = [not (duzle and max(abs(c) for c in f.normal) > .9995 and f.calc_area() > .3) for f in bm.faces]; bm.free(); return v, y, s, m
def dikd(en, boy, r, n=7):
    """Köşesi yuvarlak dikdörtgenin çevresi (x, z)"""
    a, b, l = en / 2 - r, boy / 2 - r, []
    for k, (sx, sz) in enumerate(((1, 1), (-1, 1), (-1, -1), (1, -1))):
        for i in range(n + 1): t = (k + i / n) * pi / 2; l.append((sx * a + r * cos(t), sz * b + r * sin(t)))
    return l
def levha(cevre, kalin, r, m, yer=(0, 0, 0), seg=3, oyuk=False):
    """Çevresi verilen düz parça; kenarları r kadar yuvarlanır"""
    bm = bmesh.new(); f = bm.faces.new([bm.verts.new((x, -kalin / 2, z)) for x, z in cevre]); e = bmesh.ops.extrude_face_region(bm, geom=[f])
    for q in e['geom']:
        if isinstance(q, bmesh.types.BMVert): q.co.y += kalin
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces); bm.normal_update()
    k = [q for q in bm.edges if len(q.link_faces) == 2 and (abs(q.link_faces[0].normal.y) > .99) != (abs(q.link_faces[1].normal.y) > .99)]
    if r: bmesh.ops.bevel(bm, geom=k, offset=r, offset_type='OFFSET', segments=seg, profile=.5, affect='EDGES', clamp_overlap=True)
    if oyuk: # içe girintili çevrede ön ve arka yüz elle üçgenlenir
        from mathutils.geometry import tessellate_polygon
        bmesh.ops.recalc_face_normals(bm, faces=bm.faces); bm.normal_update()
        for f in [q for q in bm.faces if len(q.verts) > 8]:
            l = [q for q in f.verts]; n = f.normal.copy(); u = tessellate_polygon([[q.co.copy() for q in l]]); bm.faces.remove(f)
            for a in u:
                g = bm.faces.new([l[i] for i in a]); g.normal_update()
                if g.normal.dot(n) < 0: g.normal_flip()
    v, y, s, m = _al(bm, m); return v + np.array(yer), y, s, m
def top(a, b, c, m, yer=(0, 0, 0), nu=28, nv=18):
    v, y = [], []
    for j in range(nv):
        f = pi * (j + 1e-3) / (nv - 1 + 2e-3)
        for i in range(nu): t = 2 * pi * i / nu; v.append((a * sin(f) * sin(t), -b * sin(f) * cos(t), c * cos(f)))
    for j in range(nv - 1):
        for i in range(nu): p, q = j * nu + i, j * nu + (i + 1) % nu; y.append((p, q, q + nu, p + nu))
    return np.array(v) + np.array(yer), y, [True] * len(y), m
def torna(profil, m, yer=(0, 0, 0), nu=48, eksen='z', serit=None):
    """Kesiti (yarıçap, boy) verilen döner parça. serit: dilim başına malzeme"""
    v, y, ms = [], [], []
    for r, z in profil:
        for i in range(nu): t = 2 * pi * i / nu; v.append((r * sin(t), -r * cos(t), z))
    n = len(profil)
    for j in range(n - 1):
        for i in range(nu): p, q = j * nu + i, j * nu + (i + 1) % nu; y.append((p, q, q + nu, p + nu)); ms.append(serit(i / nu, j) if serit else m)
    v = np.array(v)
    if eksen == 'x': v = v[:, [2, 1, 0]] * [1, 1, -1]
    if eksen == 'y': v = v[:, [0, 2, 1]] * [1, 1, 1]
    return v + np.array(yer), y, [True] * len(y), ms if serit else m
def boru(yol, r, m, nu=16):
    yol = np.asarray(yol, float); n = len(yol); r = np.broadcast_to(r, n); T = np.gradient(yol, axis=0); T /= np.linalg.norm(T, axis=1)[:, None] + 1e-9; v, y = [], []; N = np.cross(T[0], [0.13, 1, .07]); N /= np.linalg.norm(N)
    for i in range(n):
        N = N - T[i] * (N @ T[i]); N /= np.linalg.norm(N); M = np.cross(N, T[i]); t = np.linspace(0, 2 * pi, nu, endpoint=False)[:, None]; v.append(yol[i] + r[i] * (np.cos(t) * N + np.sin(t) * M))
    for j in range(n - 1):
        for i in range(nu): p, q = j * nu + i, j * nu + (i + 1) % nu; y.append((p, q, q + nu, p + nu))
    b = len(np.vstack(v)); v = np.vstack(v + [yol[:1], yol[-1:]]); y += [(b, (i + 1) % nu, i) for i in range(nu)] + [(b + 1, (n - 1) * nu + i, (n - 1) * nu + (i + 1) % nu) for i in range(nu)]
    return v, y, [True] * len(y), m
def yastik(yari, H, us, m, yer=(0, 0, 0), nu=120, nv=22):
    """Şişkin parça: yari(açı) çevresi, H yarı kalınlığı, us büyüdükçe yüzü düzleşir"""
    v, y = [], []
    for s in (-1, 1):
        for j in range(nv):
            p = sin(pi / 2 * j / (nv - 1)) if j else 1e-3
            for i in range(nu): t = 2 * pi * i / nu; r = yari(t) * p; v.append((r * cos(t), s * H * max(0, 1 - p ** us) ** .5, r * sin(t)))
    for k in (0, 1):
        for j in range(nv - 1):
            for i in range(nu): a, b = k * nu * nv + j * nu + i, k * nu * nv + j * nu + (i + 1) % nu; f = (a, b, b + nu, a + nu); y.append(f if k else f[::-1])
    return np.array(v) + np.array(yer), y, [True] * len(y), m

def kol_yari(t):
    """Oyun kolunun çevresi: üstü düz, iki tutacağı aşağı iner"""
    x, z = abs(cos(t)), sin(t); g = math.atan2(z, x)
    return np.interp(g, [-pi / 2, -1.25, -.98, -.74, -.52, -.25, .05, .32, .62, 1.0, 1.3, pi / 2], [3.1, 3.7, 5.9, 10.1, 11.6, 10.7, 10.0, 9.4, 6.9, 5.2, 4.55, 4.45])
_KY = np.array([kol_yari(t) for t in np.linspace(0, 2 * pi, 720, endpoint=False)]); _g = np.exp(-np.arange(-24, 25) ** 2 / (2 * 9 ** 2)); _g /= _g.sum(); _KY = np.convolve(np.concatenate([_KY[-24:], _KY, _KY[:24]]), _g, 'valid')

def parcalar():
    """ad -> parça listesi"""
    E = {}
    # oyun kolu: eni 22
    k = [yastik(lambda t: _KY[int(round(t / (2 * pi) * 720)) % 720], 2.5, 4, 'acik')]
    for x in (-1, 1): k += [torna([(.01, 0), (1.95, 0), (1.95, .5), (1.55, .9), (.01, .75)], 'koyu', (x * 3.1, -2.2, -1.75), 32, 'y')]
    k = [(p[0] * ([1, 1, 1]), *p[1:]) for p in k]
    for i, x in enumerate((-1, 1)): v, y, s, m = k[1 + i]; v = v.copy(); v[:, 1] = -2.1 - (v[:, 1] + 2.2); k[1 + i] = (v, y, s, m)
    k += [levha([(-.7, -2.1), (.7, -2.1), (.7, -.7), (2.1, -.7), (2.1, .7), (.7, .7), (.7, 2.1), (-.7, 2.1), (-.7, .7), (-2.1, .7), (-2.1, -.7), (-.7, -.7)], 1.1, .18, 'koyu', (-6.6, -2.25, 1.3))]
    for x, z in ((0, 1.75), (1.75, 0), (0, -1.75), (-1.75, 0)): k.append(top(.98, .7, .98, 'koyu', (6.6 + x, -2.35, 1.3 + z), 20, 12))
    k += [levha(dikd(2.6, 1.1, .5), .8, .15, 'koyu', (0, -2.35, 1.9))]; E['kol'] = k
    # telefon: arkası öne bakar
    E['telefon'] = [levha(dikd(7.4, 13.4, 1.7), 1.5, .5, 'acik'), levha(dikd(3.0, 5.0, 1.2), .5, .2, 'koyu', (-1.5, -.9, 3.3)), top(.9, .4, .9, 'orta', (-1.5, -1.1, 4.4), 20, 12), top(.9, .4, .9, 'orta', (-1.5, -1.1, 2.3), 20, 12)]
    # dizüstü: alt parça ve menteşesi altta olan kapak; kapağın dışı öne bakar
    E['klavye'] = [levha(dikd(19, 11, 1.4), 1.1, .35, 'acik')]
    v, y, s, m = E['klavye'][0]; E['klavye'] = [(v[:, [0, 2, 1]] * [1, 1, -1], y, s, m)]
    alev = [(0, 3.0), (.55, 1.9), (1.3, .8), (1.7, -.3), (1.45, -1.4), (.7, -2.0), (0, -2.15), (-.7, -2.0), (-1.45, -1.4), (-1.6, -.3), (-1.0, .9), (-.35, 1.9)]
    E['kapak'] = [levha(dikd(19, 11.4, 1.4), .9, .35, 'ak', (0, 0, 5.7)), levha(alev, .5, .12, 'koyu', (0, -.42, 5.6)), levha(dikd(17.4, 9.8, .7), .12, 0, 'ekran', (0, .47, 5.7))]
    # mısır kovası ve taneleri
    kova = [(.01, 0), (3.9, 0), (4.2, .3), (5.7, 9.4), (6.05, 9.7), (5.95, 10.1), (5.5, 10.0), (5.3, 9.0), (.01, 8.6)]
    E['kova'] = [torna(kova, 'acik', nu=80, serit=lambda u, j: 'koyu' if int(u * 20 + .5) % 2 and 1 < j < 4 else 'kagit')]
    r = np.random.default_rng(5); tane = lambda q, b: [top(b * w, b * w, b * w, 'kagit', np.array(q) + b * np.array(o), 14, 9) for w, o in ((.62, (0, 0, 0)), (.55, (.62, -.1, .2)), (.52, (-.5, -.15, .38)), (.5, (.05, -.35, .66)), (.46, (-.25, -.2, -.52)), (.3, (.4, -.55, -.3)))]
    for i in range(17): a = i * 2.4; q = 4.3 * math.sqrt((i + .5) / 17); E['kova'] += tane((q * cos(a), q * sin(a), 10.3 + 1.9 * (1 - (q / 4.6) ** 2) + .4 * r.random()), 1.45)
    E['misir'] = tane((0, 0, 0), 1.9)
    # kalem: ucu başlangıçta, boyu 42
    ks = lambda u, j: 'orta' if int(u * 12) % 2 else 'acik'
    E['kalem'] = [torna([(.01, 0), (.35, .3), (.95, 2.4)], 'koyu'), torna([(.95, 2.4), (2.9, 8.3)], 'kagit'), torna([(2.9, 8.3), (3.05, 8.7), (3.05, 34)], 'acik', nu=48, serit=ks), torna([(3.05, 34), (3.3, 34.2), (3.3, 35), (3.0, 35.2), (3.3, 35.4), (3.3, 36.2), (3.0, 36.4)], 'koyu'), torna([(2.95, 36.4), (2.95, 40), (2.6, 41.2), (1.6, 41.9), (.01, 42)], 'kagit')]
    # kâğıt: hafif kıvrık, üstünde üç satır
    def kiv(p): v = p[0].copy(); v[:, 1] += .035 * v[:, 0] ** 2 + .02 * v[:, 2] ** 2; return (v, *p[1:])
    def ince(en, boy, kal, m, yer): # kıvrılabilsin diye ızgara
        n, q = 9, 9; v, y = [], []
        for s in (-1, 1):
            for j in range(q):
                for i in range(n): v.append((en * (i / (n - 1) - .5), s * kal / 2, boy * (j / (q - 1) - .5)))
        for s in (0, 1):
            for j in range(q - 1):
                for i in range(n - 1): a = s * n * q + j * n + i; f = (a, a + 1, a + n + 1, a + n); y.append(f if not s else f[::-1])
        return np.array(v) + np.array(yer), y, [True] * len(y), m
    E['kagit'] = [kiv(ince(9, 11.5, .3, 'kagit', (0, 0, 0)))] + [kiv(ince(w, 1.0, .1, 'orta', (x, -.24, z))) for x, z, w in ((0, 3.2, 6), (0, .8, 6), (-1, -1.6, 4))]
    E['kagitc'] = E['kagit'] + [kiv(ince(9.9, 12.4, .2, 'koyu', (0, .32, 0)))] # açık renkli maskotun yüzünde de seçilsin diye koyu kenarlı
    # dosya: sekmeli arka, öne eğik ön kapak, arasında kâğıt
    ar = [(-6.5, -5), (6.5, -5), (6.5, 3.6), (.6, 3.6), (-.6, 5), (-6.5, 5)]
    E['dosya'] = [levha(ar, .9, .3, 'orta', (0, .7, 0)), levha(dikd(11.4, 8.4, .5), .5, .1, 'kagit', (0, .05, .1)), levha(dikd(13, 7.8, .9), .9, .35, 'acik', (0, -.65, -1.1))]
    # tarayıcı penceresi: koyu başlık, üç nokta, çarpı, iki satır
    ust = [(x, z) for x, z in dikd(23.4, 15.4, 1.6) if z > 3.0] ; ust = [(11.7, 3.4)] + [q for q in ust if q[1] > 3.4] + [(-11.7, 3.4)]
    E['pencere'] = [levha(dikd(24, 16, 1.9), 1.2, .4, 'kagit'), levha(ust, .3, .05, 'koyu', (0, -.62, 0))] + [top(.85, .3, .85, 'acik', (-9.2 + 2.5 * i, -.8, 5.5), 18, 10) for i in range(3)]
    for a in (1, -1): b = np.linspace(-1, 1, 5)[:, None] * [1.15, 0, 1.15 * a] + [9.0, -.85, 5.5]; E['pencere'].append(boru(b, .42, 'kagit', 10))
    E['pencere'] += [levha(dikd(9, 6.6, .9), .3, .08, 'orta', (-5.6, -.62, -1.9)), levha(dikd(8, 1.5, .7), .3, .08, 'orta', (5.2, -.62, .2)), levha(dikd(8, 1.5, .7), .3, .08, 'orta', (5.2, -.62, -2.6))]
    # kulaklık: başın üstünden geçen yay, iki yanda kulak
    a = np.linspace(0, pi, 40); yay = np.stack([12.0 * np.cos(a), -1.4 + 0 * a, 14.5 + 12.3 * np.sin(a) ** .86], 1); w = 1.0 + .5 * np.sin(a) ** 2
    kf = [boru(yay, w, 'acik')]
    for s in (-1, 1):
        dis = torna([(.01, 2.6), (3.6, 2.5), (4.9, 1.9), (5.4, .9), (5.4, -.1), (4.9, -.6)], 'acik', nu=48); yst = torna([(4.6, -.4), (5.0, -.9), (4.8, -1.9), (3.6, -2.3), (.01, -2.3)], 'koyu', nu=48); ort = torna([(.01, 2.9), (1.9, 2.85), (2.3, 2.5)], 'koyu', nu=36)
        for v, y, sm, m in (dis, yst, ort): v = np.stack([v[:, 2] * s, v[:, 1], v[:, 0]], 1); kf.append((v + [s * 12.3, -1.9, 13.6], y, sm, m))
    E['kulaklik'] = kf
    b = np.linspace(0, 1, 18)[:, None]; mk = (1 - b) ** 2 * [-13.2, -5.6, 10.2] + 2 * b * (1 - b) * [-13.4, -12.2, 5.6] + b ** 2 * [-5.4, -12.6, 7.6]
    E['mikrofon'] = kf + [boru(mk, .62, 'acik', 12), top(2.0, 1.7, 1.7, 'koyu', (-4.7, -12.8, 7.7))]
    # ampul: duyu fitile geçer, camı alevi içine alır; ışınları ayrıdır
    cam = [(1.9, 2.2), (2.3, 3.2), (4.0, 5.2), (5.8, 7.8), (6.4, 10.4), (5.9, 13.2), (4.2, 15.5), (2.0, 16.7), (.01, 17)]; c2 = []
    q = np.array(cam); t = np.linspace(0, len(q) - 1, 60); c2 = list(zip(np.interp(t, range(len(q)), q[:, 0]), np.interp(t, range(len(q)), q[:, 1]))); g = np.exp(-np.arange(-4, 5) ** 2 / 8.); g /= g.sum(); s = np.pad(np.array(c2), ((4, 4), (0, 0)), 'edge'); c2 = np.stack([np.convolve(s[:, i], g, 'valid') for i in (0, 1)], 1)
    E['cam'] = [torna([(max(a, .01), b) for a, b in c2], 'cam', nu=64)]; E['camyan'] = [torna([(max(a, .01), b) for a, b in c2], 'camyan', nu=64)]; E['duy'] = [torna([(1.4, -1.6), (2.0, -1.3), (2.5, -.9), (2.1, -.4), (2.55, .1), (2.15, .6), (2.6, 1.1), (2.2, 1.6), (2.5, 2.2), (2.0, 2.6)], 'acik', nu=40)]
    E['isin'] = [boru(np.linspace(0, 1, 6)[:, None] * [0, 0, 4.2], [.75, .95, 1.0, .95, .85, .6], 'isin', 14)]
    E['flas'] = [top(1, .3, 1, 'isin', (0, 0, 0), 40, 14)] + [boru(np.array([[0, 0, 0], [cos(a) * 1.0, 0, sin(a) * 1.0], [cos(a) * 2.6, 0, sin(a) * 2.6]]), [.3, .3, .02], 'isin', 10) for a in np.arange(8) * pi / 4]
    # notalar ve kod işaretleri: alevin rengindedir
    q = np.linspace(0, 1, 12)[:, None]; bas = lambda x, z: (lambda v: (np.stack([(v[0][:, 0] * cos(.45) + v[0][:, 2] * sin(.45)) + x, v[0][:, 1], (v[0][:, 2] * cos(.45) - v[0][:, 0] * sin(.45)) * 1 + z], 1), *v[1:]))(top(2.1, 1.1, 1.55, 'isin', nu=24, nv=14))
    bas_ = lambda x, z: (lambda v: (v[0] * [1, 1, 1] , *v[1:]))(bas(x, z)); dal = (1 - q) ** 2 * [1.75, 0, 9.2] + 2 * q * (1 - q) * [2.6, 0, 6.9] + q ** 2 * [4.6, 0, 5.0]
    E['nota'] = [bas_(0, 0), boru(np.linspace(0, 1, 5)[:, None] * [0, 0, 9.0] + [1.75, 0, .3], .5, 'isin', 12), boru(dal, np.linspace(.85, .35, 12), 'isin', 12)]
    E['nota2'] = [bas_(-3.2, -.6), bas_(3.2, .6)] + [boru(np.linspace(0, 1, 5)[:, None] * [0, 0, 8.0] + [x, 0, z], .5, 'isin', 12) for x, z in ((-1.45, -.3), (4.95, .9))] + [boru(np.array([[-1.6, 0, 7.6], [1.7, 0, 8.2], [5.1, 0, 8.9]]), 1.0, 'isin', 14)]
    E['kodA'] = [boru(np.array(l, float), .62, 'isin', 12) for l in ([[-3.0, 0, 3], [-6.2, 0, 0]], [[-6.2, 0, 0], [-3.0, 0, -3]], [[1.4, 0, 4], [-1.4, 0, -4]], [[3.0, 0, 3], [6.2, 0, 0]], [[6.2, 0, 0], [3.0, 0, -3]])]
    kiv_ = lambda s: np.array([[s * 2.0, 0, 4.4], [s * 3.3, 0, 4.1], [s * 3.6, 0, 2.9], [s * 3.6, 0, 1.5], [s * 4.0, 0, .5], [s * 5.0, 0, 0], [s * 4.0, 0, -.5], [s * 3.6, 0, -1.5], [s * 3.6, 0, -2.9], [s * 3.3, 0, -4.1], [s * 2.0, 0, -4.4]], float)
    E['kodB'] = [boru(kiv_(s), .62, 'isin', 12) for s in (-1, 1)] + [top(.8, .5, .8, 'isin', (x, 0, 0), 14, 10) for x in (-1.1, 1.1)]
    # ---------- boş kenar sahneleri ----------
    # odun: kabuğu koyu, kesik uçları açık, üstünde bir budak
    E['odun'] = [torna([(.01, -6.6), (1.55, -6.55), (1.75, -6.35)], 'kagit', nu=40, eksen='x'), torna([(1.75, -6.35), (2.0, -6.2), (2.12, -3), (1.98, .5), (2.1, 3.6), (2.0, 6.2), (1.75, 6.35)], 'orta', nu=40, eksen='x', serit=lambda u, j: 'koyu' if int(u * 40) % 5 == 0 and 0 < j < 5 else 'orta'), torna([(1.75, 6.35), (1.55, 6.55), (.01, 6.6)], 'kagit', nu=40, eksen='x'), torna([(.95, 1.4), (.9, 2.9), (.7, 3.05), (.01, 3.1)], 'orta', (1.8, 0, 0), 24)]
    # marşmelov çubuğu: elin tuttuğu yer başlangıçta, ucu 15 birim sağda; marşmelovun arkası kızarmış
    E['cubuk'] = [boru(np.array([[-3.2, 0, -.1], [1, 0, .05], [6, 0, -.12], [11, 0, .1], [18.4, 0, 0]]), np.array([.62, .62, .56, .5, .34]), 'orta', 12)]
    ms = [(.01, -3.3), (2.3, -3.3), (3.05, -3.0), (3.4, -2.3), (3.5, -1), (3.5, 1), (3.4, 2.3), (3.05, 3.0), (2.3, 3.3), (.01, 3.3)]
    E['mars'] = [torna(ms, 'kagit', nu=48, eksen='x', serit=lambda u, j: 'kagit' if u < .27 or u > .73 else 'kizar')]; E['marsK'] = [torna(ms, 'kizar', nu=48, eksen='x', serit=lambda u, j: 'koyu' if j in (2, 3, 7, 8) else 'kizar')]
    # alev dili: Fitil'in alevinin biçimi, dibi başlangıçta
    h = np.linspace(0, 1, 34); r = 4.35 * h ** 1.25 * np.sqrt(np.clip(1 - h ** 3.6, 0, 1)); E['dil'] = [torna([(max(a, .01), (1 - b) * 8.4 - .9) for a, b in zip(r, h)][::-1], 'alev', nu=36)]
    # yıldız: beş köşesi yumuşak, ortası şişkin
    a = np.linspace(0, 2 * pi, 720, endpoint=False); k = (a - pi / 2) % (2 * pi / 5); k = np.minimum(k, 2 * pi / 5 - k); R1, R2 = 5.9, 2.75; yr = R1 * R2 * sin(pi / 5) / (R2 * np.sin(pi / 5 - k) + R1 * np.sin(k)); g = np.exp(-np.arange(-20, 21) ** 2 / (2 * 8 ** 2)); g /= g.sum(); yr = np.convolve(np.concatenate([yr[-20:], yr, yr[:20]]), g, 'valid')
    E['yildiz'] = [yastik(lambda t: yr[int(round(t / (2 * pi) * 720)) % 720], 1.9, 1.35, 'alev', nu=180)]
    # teleskop: başlangıcı ayağın başı, merceği sağda, göz yeri solda
    E['teleskop'] = [torna(p_, m_, nu=56, eksen='x') for p_, m_ in (([(.01, 17.6), (3.3, 17.6), (3.95, 17.9), (4.35, 18.6), (4.35, 14.6), (4.1, 14.2), (3.6, 14.0)][::-1], 'koyu'), ([(3.6, 14.0), (3.5, 3.0), (3.35, 2.6)][::-1], 'acik'), ([(3.35, 2.6), (3.75, 2.2), (3.75, .4), (3.2, .0)][::-1], 'koyu'), ([(3.2, 0), (2.65, -.4), (2.6, -7.6), (2.4, -7.9)][::-1], 'ak'), ([(2.4, -7.9), (2.75, -8.2), (2.75, -9.4), (1.7, -9.8), (1.6, -11.4), (2.2, -11.9), (2.2, -12.7), (.01, -12.8)][::-1], 'koyu'))]
    E['teleskop'] += [top(1.2, 1.2, 1.2, 'koyu', (6.6, -1.2, 4.2), 20, 12), boru(np.array([[3.2, -1.2, 4.6], [6.5, -1.2, 4.75], [10.2, -1.2, 4.6]]), .95, 'orta', 14)]
    E['ucayak'] = [top(1.9, 1.9, 1.6, 'koyu', (0, 0, -.6), 24, 14)] + [boru(np.array([[0, 0, -1], [x * .55, y * .55, -10.6], [x, y, -19.6]]), np.array([.85, .72, .6]), 'acik', 12) for x, y in ((-6.6, -2.2), (6.4, -2.6), (.8, 5.5))] + [top(.95, .95, .6, 'koyu', (x, y, -19.5), 16, 10) for x, y in ((-6.6, -2.2), (6.4, -2.6), (.8, 5.5))] + [torna([(.01, -9.2), (1.25, -9.2), (1.35, -9.8), (1.1, -10.6), (.01, -10.6)][::-1], 'koyu', nu=24)]
    # ---------- toplantı, tamirci, ressam ----------
    # kravat: düğümü başlangıçta, ucu aşağıda; iki yanında gömlek yakası. Kumaşı ışığın rengindedir
    def bomb(p, g=.035): v = p[0].copy(); v[:, 1] += g * v[:, 0] ** 2; return (v, *p[1:])
    # kravat: arkasında ince koyu bir kenar; ışığın rengi beyaz olan temada beyaz göğüste de seçilir
    E['kravat'] = [bomb(levha([(-1.35, -2.0), (1.35, -2.0), (2.75, -8.6), (0, -11.6), (-2.75, -8.6)], 1.0, .3, 'boyak', (0, .15, 0))), bomb(levha([(-1.75, 1.0), (-1.2, 1.35), (1.2, 1.35), (1.75, 1.0), (1.15, -1.75), (.8, -2.0), (-.8, -2.0), (-1.15, -1.75)], 1.7, .45, 'boyak', (0, -.35, 0)), .06),
                   bomb(levha([(-1.85, -1.4), (1.85, -1.4), (3.3, -8.75), (0, -12.3), (-3.3, -8.75)], .7, .2, 'koyu', (0, .75, 0))), bomb(levha([(-2.25, 1.15), (-1.45, 1.85), (1.45, 1.85), (2.25, 1.15), (1.6, -1.9), (-1.6, -1.9)], .8, .3, 'koyu', (0, .45, 0)))]
    for z in (-4.3, -7.0): E['kravat'].append(bomb(levha([(-1.95 - .10 * (-z - 4), z - .75), (1.95 + .10 * (-z - 4), z + .75), (1.95 + .10 * (-z - 4), z + 1.75), (-1.95 - .10 * (-z - 4), z + .25)], .22, .05, 'koyu', (0, -.42, 0))))
    # masa mikrofonu: tabanı başlangıçta, başı sola, konuşanın ağzına eğik
    bs = np.linspace(0, 1, 18)[:, None]; sap = (1 - bs) ** 2 * [0, 0, 1.2] + 2 * bs * (1 - bs) * [2.6, 0, 6.4] + bs ** 2 * [-.9, 0, 9.4]
    hap = [(.01, -4.6), (1.6, -4.45), (2.6, -3.8), (3.15, -2.7), (3.25, -1.7)], [(3.45, -1.7), (3.6, -1.45), (3.6, -.65), (3.45, -.4)], [(3.3, -.4), (3.35, .8), (3.25, 2.2), (2.75, 3.5), (1.75, 4.4), (.01, 4.75)]
    def egik(p, a, yer): v = p[0]; c, s = cos(a), sin(a); return (np.stack([v[:, 0] * c + v[:, 2] * s, v[:, 1], v[:, 2] * c - v[:, 0] * s], 1) + np.array(yer), *p[1:])
    q = np.array(hap[2]); t = np.linspace(0, 5, 41); ince_ = [(float(np.interp(a, range(6), q[:, 0])) - (.16 if i % 4 in (2, 3) else 0), float(np.interp(a, range(6), q[:, 1]))) for i, a in enumerate(t)]
    E['masamik'] = [torna([(.01, 1.5), (2.4, 1.45), (4.1, 1.05), (4.6, .55), (4.6, .15), (4.3, 0), (.01, 0)][::-1], 'acik', nu=56), torna([(4.62, .15), (4.75, .3), (4.62, .5)][::-1], 'koyu', nu=56), boru(sap, .72, 'acik', 14)] + [egik(torna(p_, m_, nu=48), -.42, (-2.2, 0, 12.6)) for p_, m_ in ((hap[0], 'kizar'), (hap[1], 'ak'), ([(max(a, .01), b) for a, b in ince_], 'koyu'))]
    # çarpı: koyu çerçeveli iki kalın çubuk
    cub = lambda a, r, m, y: (lambda v: v)(egik(levha(dikd(2 * r, 13.0 + 2 * (r - 1.35), r * .98), 1.6, .5, m, (0, y, 0)), a, (0, 0, 0)))
    E['carpi'] = [cub(a, 2.15, 'koyu', .9) for a in (pi / 4, -pi / 4)]; E['carpiI'] = [cub(a, 1.35, 'isin', -.35) for a in (pi / 4, -pi / 4)]
    # konuşma balonu: kuyruğu sağ altta, iki yüzünde de üç nokta
    ov = [(5.6 * cos(a) * (1 + .10 * sin(2 * a) ** 2), 3.9 * sin(a) * (1 + .10 * sin(2 * a) ** 2)) for a in np.linspace(0, 2 * pi, 44, endpoint=False)]; i0 = min(range(44), key=lambda i: abs((np.linspace(0, 2 * pi, 44, endpoint=False)[i]) - 5.15)); ov[i0 - 1:i0 + 2] = [ov[i0 - 2], (4.6, -5.9), ov[i0 + 2]]
    ov = [p_ for i, p_ in enumerate(ov) if i == 0 or p_ != ov[i - 1]]; E['balon'] = [levha(ov, 1.5, .4, 'kagit')] + [top(.85, .35, .85, 'koyu', (x, y, 0), 18, 10) for x in (-2.7, 0, 2.7) for y in (-.8, .8)]
    # İngiliz anahtarı: ağzı başlangıçta ve aşağı bakar, sapı yukarı 24 birim, öbür ucu halka
    R_, a0, ag_ = 6.4, .34, 3.5; ya = [(R_ * sin(a), R_ * cos(a)) for a in np.linspace(a0, pi - math.asin(ag_ / R_), 22)]; ic_ = [(ag_, -1.2)] + [(ag_ * cos(a), -1.2 + 2.3 * sin(a)) for a in np.linspace(.25, pi - .25, 11)] + [(-ag_, -1.2)]
    E['anahtar'] = [levha([(1.85, 21.5)] + ya + ic_ + [(-x, z) for x, z in ya[::-1]] + [(-1.85, 21.5)], 2.6, .5, 'ak', oyuk=True), levha(dikd(1.5, 9.6, .7), .5, .12, 'orta', (0, -1.25, 13.4)), levha(dikd(1.5, 9.6, .7), .5, .12, 'orta', (0, 1.25, 13.4))]
    a = np.linspace(0, 2 * pi, 17); E['anahtar'] += [torna([(3.75 + 1.35 * sin(b), 1.45 * cos(b)) for b in a], 'ak', (0, 0, 24.2), 48, 'y')]
    # bere: şişkin, bir yana yatık; tepesinde sapı. Kumaşı ışığın rengindedir
    q = np.array([(.01, .2), (5.0, .2), (5.5, .6), (5.6, 1.3), (6.1, 1.8), (7.6, 2.3), (8.7, 3.5), (8.9, 5.0), (8.1, 6.6), (6.3, 7.8), (4.0, 8.5), (1.7, 8.8), (.01, 8.85)]); t = np.linspace(0, len(q) - 1, 60); q = np.stack([np.interp(t, range(len(q)), q[:, i]) for i in (0, 1)], 1); g = np.exp(-np.arange(-4, 5) ** 2 / 6.); g /= g.sum(); w = np.pad(q, ((4, 4), (0, 0)), 'edge'); q = np.stack([np.convolve(w[:, i], g, 'valid') for i in (0, 1)], 1)
    be = torna([(max(a, .01), b) for a, b in q], 'boya', nu=96); v = be[0].copy(); k = np.clip((v[:, 2] - 1.4) / 6.5, 0, 1); a = np.arctan2(v[:, 0], v[:, 1]); r_ = np.hypot(v[:, 0], v[:, 1]); v[:, 2] += .20 * np.sin(4 * a + 1) * np.clip(r_ / 8, 0, 1) * k; v[:, 0] -= 3.0 * k; v[:, 2] += .13 * k * (v[:, 0] + 3)
    E['bere'] = [(v, *be[1:]), boru(np.array([[-3.0, 0, 8.2], [-3.1, 0, 9.8], [-3.7, 0, 10.9]]), [.8, .75, .62], 'boya', 12), torna([(5.35, .0), (5.75, .05), (5.85, .6), (5.8, 1.3), (5.45, 1.5)], 'koyu', nu=64)]
    # palet: böbrek biçimi, başparmak deliği ve beş boya
    pr = lambda t: 1 / math.sqrt((cos(t) / 8.6) ** 2 + (sin(t) / 6.4) ** 2) * (1 - .30 * math.exp(-((t - 5.35) / .33) ** 2)); E['palet'] = [levha([(pr(t) * cos(t), pr(t) * sin(t)) for t in np.linspace(0, 2 * pi, 64, endpoint=False)], 1.1, .4, 'acik'), top(1.35, .5, 1.05, 'koyu', (2.0, -.35, -2.6), 24, 12)]
    for x, z, r_, m_ in ((-5.2, -1.7, 1.65, 'koyu'), (-4.9, 2.1, 1.7, 'isin'), (-1.2, 4.0, 1.65, 'ak'), (2.9, 3.4, 1.6, 'boya'), (5.6, .8, 1.45, 'orta')): E['palet'] += [top(r_, .95, r_ * .86, m_, (x, -.5, z), 26, 16), top(r_ * .62, .8, r_ * .56, m_, (x + r_ * .52, -.45, z - r_ * .42), 20, 12)]
    # iri fırça: ucu başlangıçta, sapı yukarı; boyalısının kılları ışıklıdır
    kil = [(.01, -.6), (.55, .1), (1.5, 1.7), (2.45, 3.9), (2.75, 5.6), (2.6, 7.2)]; bo = [(.01, -.75), (.65, 0), (1.62, 1.7), (2.58, 3.9), (2.9, 5.3), (2.6, 5.75)]
    sp_ = [torna([(2.6, 7.1), (2.8, 7.3), (2.8, 7.9), (2.45, 8.2), (2.45, 9.3), (2.7, 9.6), (2.5, 10.4), (1.9, 11.0)], 'ak', nu=44), torna([(1.75, 10.9), (1.6, 12), (1.95, 15.5), (1.75, 20), (1.15, 25), (1.2, 26), (.9, 26.9), (.01, 27.1)], 'kizar', nu=40), torna([(1.87, 13.2), (1.98, 13.4), (2.08, 15.6), (1.97, 15.8)], 'ak', nu=40)]
    tel = lambda u, j: 'kagit' if int(u * 24) % 2 else 'acik'; E['firca'] = [torna(kil, 'kagit', nu=48, serit=tel)] + sp_; E['fircaB'] = [torna(kil, 'kagit', nu=48, serit=tel), torna(bo, 'isin', nu=48)] + sp_
    # ---------- okur, hesap, sıkıştırma ----------
    def dondur(p, a, yer=(0, 0, 0)): v = p[0]; c, s = cos(a), sin(a); return (np.stack([v[:, 0] * c - v[:, 1] * s, v[:, 0] * s + v[:, 1] * c, v[:, 2]], 1) + np.array(yer), *p[1:])
    # kitap: sırtı başlangıçta ve dışarı bakar, kapakları okuyana doğru açıktır; kapağı ışığın renginde
    E['kitap'] = []
    for s in (-1, 1):
        k_ = lambda en, boy, kal, r, m, x, y, z=0, yv=.14: dondur(levha(dikd(en, boy, r), kal, min(.3, kal * .4), m, (x, y, z)), s * .30, (s * .55, .1, 0))
        E['kitap'] += [k_(9.8, 13.6, .75, 1.0, 'boya', s * 4.9, 0), k_(10.1, 13.9, .35, 1.1, 'koyu', s * 4.95, .42), k_(9.0, 12.9, 1.5, .5, 'kagit', s * 4.6, 1.25), k_(6.6, .85, .25, .4, 'koyu', s * 5.0, -.42, 4.9), k_(6.6, .85, .25, .4, 'koyu', s * 5.0, -.42, -4.9)]
    E['kitap'] += [levha(dikd(2.3, 13.9, .7), 1.5, .5, 'koyu', (0, -.15, 0))]
    # çevrilen sayfa: sırttan dışarı, ucu hafif kıvrık
    p_ = ince(8.9, 12.4, .22, 'kagit', (4.45, 0, 0)); v = p_[0].copy(); v[:, 1] += .020 * v[:, 0] ** 2 - .10 * v[:, 0]; E['sayfa'] = [(v, *p_[1:])]
    # uyku baloncuğu
    E['kabar'] = [top(1, 1, 1, 'cam', nu=48, nv=30), top(.17, .08, .24, 'par', (-.42, -.86, .40), 18, 12)]
    # grafik: tabanı, boyu değişen sütun ve ışıklı tepesi, eğilip bükülen ok
    E['taban'] = [levha(dikd(30, 1.9, .9), 9.5, .5, 'koyu', (0, 0, .95)), levha(dikd(28.6, .5, .24), .3, .08, 'orta', (0, -4.8, 1.05))]
    yat_ = lambda p: (p[0][:, [0, 2, 1]] * [1, 1, 1], p[1], p[2], p[3]) # düz levhayı yere yatırır
    E['sutun'] = [yat_(levha(dikd(8.2, 8.2, 1.5, 9), 1.0, 0, 'orta', (0, .5, 0))), yat_(levha(dikd(5.2, .3, .14), 1.0, 0, 'kizar', (0, .5, -4.1)))]
    E['tepe'] = [yat_(levha(dikd(9.0, 9.0, 1.9, 9), 1.7, .55, 'boya', (0, .85, 0), 4)), yat_(levha(dikd(8.7, 8.7, 1.8, 9), .5, .1, 'koyu', (0, -.05, 0)))]
    E['cizgi'] = [torna([(1.05, 0), (1.05, 1)], 'isin', nu=24), torna([(1.75, 0), (1.75, 1)], 'koyu', (0, 1.6, 0), 24)]; E['bogum'] = [top(1.05, 1.05, 1.05, 'isin', nu=24, nv=16), top(1.75, 1.0, 1.75, 'koyu', (0, 1.6, 0), 24, 16)]
    uc_ = lambda b, z: [(0, 5.4 * b + z), (-.55 * b, 5.0 * b + z), (-4.0 * b, -.3 * b + z), (-3.6 * b, -1.0 * b + z), (3.6 * b, -1.0 * b + z), (4.0 * b, -.3 * b + z), (.55 * b, 5.0 * b + z)]
    E['okuc'] = [levha(uc_(1, 0), 1.9, .5, 'isin'), levha(uc_(1.26, -.42), 1.2, .35, 'koyu', (0, 1.3, 0))]
    # kutu: üstü açık; kapağı ayrı, kemeri ışığın renginde
    KE, KD, KB = 17.0, 12.0, 12.4
    E['kutu'] = [levha(dikd(KE, KB, .8), .9, .3, 'kizar', (0, y, KB / 2)) for y in (-KD / 2, KD / 2)] + [dondur(levha(dikd(KD - .4, KB, .6), .9, .3, 'kizar', (0, 0, KB / 2)), pi / 2, (x, 0, 0)) for x in (-KE / 2 + .45, KE / 2 - .45)] + [yat_(levha(dikd(KE - .6, KD - .4, .5), .8, 0, 'orta', (0, .5, 0)))]
    E['kutu'] += [levha(dikd(5.0, 3.0, .6), .3, .08, 'kagit', (4.4, -KD / 2 - .5, 3.4))]
    E['kkapak'] = [yat_(levha(dikd(KE + 1.6, KD + 1.8, 1.3, 9), 3.0, .7, 'acik', (0, 1.5, 0), 4)), yat_(levha(dikd(KE + 1.0, KD + 1.2, 1.2, 9), .4, 0, 'koyu', (0, -.1, 0)))]
    dd, kh = KD / 2 + 1.15, KB + 3.0; E['kemer'] = [levha(dikd(3.4, kh + .5, .5), .8, .25, 'boya', (0, -dd, kh / 2)), yat_(levha(dikd(3.4, 2 * dd + .8, .5), .9, .25, 'boya', (0, kh + .2, 0))), levha(dikd(5.2, 4.4, 1.2), 1.2, .4, 'ak', (0, -dd - .4, kh * .56)), levha(dikd(2.4, 1.7, .5), .5, .15, 'koyu', (0, -dd - 1.05, kh * .56))]
    # ---------- yönetmen, koruma ----------
    # klaket: açık renkli çerçeve, koyu yüz, ortasında oynat işareti; üst kolu ayrıdır, menteşesi sağ uçtadır
    cz_ = lambda x, a, b, y, z0, z1: levha([(x, z0), (x + 2.0, z0), (x + 2.0 + a, z1), (x + a, z1)], .35, .06, 'koyu', (0, y, 0))
    E['klaket'] = [levha(dikd(17.0, 11.6, 1.6), .6, .12, 'koyu', (0, .95, 0)), levha(dikd(16.0, 10.6, 1.2), 1.6, .4, 'ak'), levha(dikd(14.0, 8.2, .7), .35, .1, 'koyu', (0, -.85, -.3)), levha([(-1.75, -2.7), (-1.35, -2.85), (2.75, -.35), (2.75, .35), (-1.35, 2.85), (-1.75, 2.7)], .6, .15, 'boya', (0, -1.15, -.3))]
    E['klaket'] += [levha(dikd(3.0, .8, .4), .25, .06, 'orta', (x, -1.05, z)) for x in (-4.7, 4.7) for z in (1.4, -.3, -2.0)]
    E['klaket'] += [levha(dikd(17.0, 3.8, 1.0), .6, .12, 'koyu', (0, .95, 6.8)), levha(dikd(16.0, 3.0, .7), 1.8, .35, 'ak', (0, 0, 6.8))] + [cz_(-6.9 + 4 * i, 1.3, 0, -.95, 5.5, 8.1) for i in range(4)]
    E['klkol'] = [levha(dikd(17.0, 3.8, 1.0), .6, .12, 'koyu', (-7.4, .95, 1.6)), levha(dikd(16.0, 3.0, .7), 1.8, .35, 'ak', (-7.4, 0, 1.6))] + [cz_(-13.2 + 4 * i, -1.3, 0, -.95, .3, 2.9) for i in range(4)] + [top(.95, .5, .95, 'orta', (0, -1.1, .3), 22, 12)]
    # kalkan: koyu kenar, açık çerçeve, ışığın renginde yüz, üstünde alev
    def kc(b, n=26):
        s = [(7.5, 7.0), (7.35, 7.7), (6.8, 8.1)] + [(x, 8.1 + .75 * (1 - abs(x) / 6.8) ** 1.4) for x in (4.5, 2.2, 0, -2.2, -4.5)] + [(-6.8, 8.1), (-7.35, 7.7), (-7.5, 7.0)]
        a = [(7.5 * (1 - ((1 - z) / 11.2) ** 1.9) ** .62, z) for z in 1 - 11.2 * np.linspace(0, 1, n) ** .8]; a[-1] = (0, a[-1][1])
        return [(x * b[0], (z + 1) * b[1] - 1) for x, z in s + [(-x, z) for x, z in a] + a[-2::-1]][::-1]
    E['kalkan'] = [bomb(p, .016) for p in (levha(kc((1.10, 1.09)), 1.0, .2, 'koyu', (0, .6, 0)), levha(kc((1, 1)), 1.7, .45, 'ak'), levha(kc((.79, .80)), .6, .15, 'boya', (0, -.8, 0)), levha([(x * 1.62, z * 1.62) for x, z in alev], .7, .2, 'ak', (0, -1.15, -.6)))]
    return E

def kabuk(aci, ust, alt, r, m, kal=.55, nu=40, nv=10, sis=0):
    """Öne bakan kavisli levha: açısı, üst ve alt kenarı (açının işlevi), yarıçapı; sis: ortası ne kadar öne şişer"""
    v, y = [], []; n = nu * nv
    for k in (0, 1):
        for j in range(nv):
            for i in range(nu): t = aci * (2 * i / (nu - 1) - 1); w = j / (nv - 1); R = r - kal * k + sis * (1 - (2 * w - 1) ** 2) * cos(t) ** 2; v.append((R * sin(t), -R * cos(t), ust(t) + (alt(t) - ust(t)) * w))
    for k in (0, 1):
        for j in range(nv - 1):
            for i in range(nu - 1): a = k * n + j * nu + i; f = (a, a + nu, a + nu + 1, a + 1); y.append(f if not k else f[::-1])
    kn = [i for i in range(nu)] + [j * nu + nu - 1 for j in range(1, nv)] + [(nv - 1) * nu + i for i in range(nu - 2, -1, -1)] + [j * nu for j in range(nv - 2, 0, -1)]
    for a, b in zip(kn, kn[1:] + kn[:1]): y.append((a, b, b + n, a + n))
    return np.array(v), y, [True] * len(y), m
def migfer(tuy):
    """Miğfer: kâsesi, kenarı, tepeliği. tuy: tepesindeki tüyün yattığı yan; 0 ise tepesi açıktır, ışığı oradan çıkar"""
    q = np.array([(9.25, 0), (9.4, .8), (9.25, 2.6), (8.5, 5.0), (7.0, 7.1), (4.9, 8.6), (2.8, 9.35), (1.9, 9.5)]); t = np.linspace(0, len(q) - 1, 50); q = np.stack([np.interp(t, range(len(q)), q[:, i]) for i in (0, 1)], 1); g = np.exp(-np.arange(-4, 5) ** 2 / 8.); g /= g.sum(); q = np.stack([np.convolve(np.pad(q[:, i], 4, 'edge'), g, 'valid') for i in (0, 1)], 1)
    l = [torna([(max(a, .01), b) for a, b in q], 'acik', nu=80), torna([(8.9, -.5), (10.0, -.45), (10.3, .1), (10.3, .9), (10.0, 1.45), (9.2, 1.5)], 'koyu', nu=80), torna([(9.3, 1.45), (9.95, 1.5), (10.0, 1.9), (9.3, 2.1)], 'ak', nu=80)]
    a = np.linspace(.30, 1.22, 14); s = np.stack([0 * a, -9.9 * np.cos(a) ** .9, 9.75 * np.sin(a)], 1); l.append(boru(s, 1.15 - .25 * np.linspace(0, 1, 14), 'boya', 14))
    l.append(torna([(1.75, 9.1), (2.35, 9.3), (2.4, 9.9), (1.9, 10.3), (1.6 if not tuy else .01, 10.35)], 'koyu', nu=40))
    if tuy:
        for (y0, b, dx) in ((1.0, 1, 0), (1.9, .80, -1.3)):
            e = np.array([(0, .2, 9.6), (-.5, y0, 13.0), (.9, y0 + .5, 16.2), (4.0, y0 + .8, 17.6), (7.2, y0 + .8, 16.4), (8.7, y0 + .8, 13.6)]); u = np.linspace(0, 5, 44); e = np.stack([np.interp(u, range(6), e[:, i]) for i in range(3)], 1); e = np.stack([np.convolve(np.pad(e[:, i], 6, 'edge'), np.ones(13) / 13, 'valid') for i in range(3)], 1); e[:, 0] = (e[:, 0] * b + dx * np.linspace(0, 1, 44)) * tuy; e[:, 2] = 9.6 + (e[:, 2] - 9.6) * b
            r = np.interp(np.linspace(0, 1, 44), [0, .12, .4, .7, .9, 1], [.75, 1.3, 2.25, 2.35, 1.5, .15]) * (.6 + .4 * b); l.append(boru(e, r, 'boya', 18))
    return l
def siper():
    """Miğferin inip kalkan yüz siperi; menteşesi iki yanında, z = 1'de"""
    l = [kabuk(1.36, lambda t: 1.6, lambda t: -6.2 - 1.3 * cos(t) ** 3, 10.3, 'ak', sis=.9), kabuk(.92, lambda t: -1.0, lambda t: -2.35, 11.55, 'koyu', .5, sis=0), kabuk(.86, lambda t: .75, lambda t: .15, 11.1, 'orta', .4)]
    for t in (-.42, -.21, 0, .21, .42): l.append(top(.42, .3, .85, 'koyu', (11.2 * sin(t), -11.2 * cos(t), -4.6), 16, 10))
    return l + [top(.7, 1.3, 1.3, 'koyu', (s * 10.35, -1.9, .9), 20, 12) for s in (-1, 1)]

def gozluk(gx, r, acik, a=.22):
    """Yuvarlak gözlük: iki halkası gözlerin önünde. Başlangıcı iki gözün ortası; açık renkli çerçevenin arkasında koyu bir kenar olur"""
    m = 'ak' if acik else 'koyu'; t = np.linspace(0, 2 * pi, 17); l = []; c, s_ = cos(a), sin(a)
    for s in (-1, 1):
        def yer(p, dy=0): v = p[0] + [0, dy, 0]; x = v[:, 0]; return (np.stack([x * c + v[:, 1] * -s * s_ + s * gx, v[:, 1] * c + s * x * s_, v[:, 2]], 1), *p[1:])
        l.append(yer(torna([(r + .62 * sin(b), .62 * cos(b)) for b in t], m, eksen='y', nu=56)))
        if acik: l.append(yer(torna([(r + 1.0 * sin(b), .5 * cos(b)) for b in t], 'koyu', eksen='y', nu=56), .55))
        b = np.linspace(2.05, 2.75, 9); l.append(yer(boru(np.stack([np.cos(b) * (r - 1.15), 0 * b - .1, np.sin(b) * (r - 1.15)], 1), .24 * np.sqrt(np.clip(1.05 - np.linspace(-1, 1, 9) ** 2, .05, 1)), 'par', 8)))
        u = np.linspace(0, 1, 9)[:, None]; l.append(boru(np.array([s * (gx + r * .98), .4, .5]) + u * [s * 1.5, 7.5, .3], .5, m, 12))
    u = np.linspace(-1, 1, 11); w = max(.5, gx - r * .92); l.append(boru(np.stack([u * w, -.1 + 0 * u, .55 + .55 * (1 - u * u)], 1), .58, m, 12)); return l

# dizüstünün, kolun, kovanın... elle tutulduğu iki nokta (sol, sağ), eşyanın kendi ölçüsünde
TUT = {'nokta': ((0, 0, 0), (0, 0, 0)), 'arka': ((0, 0, 0), (0, 0, 0)), 'klaket': ((-7.2, -1.4, -3.4), (7.4, -1.4, -3.4)), 'kalkan': ((-4.6, 3.0, 1.0), (4.6, 3.0, 1.0)), 'kitap': ((-9.4, .2, -4.4), (9.4, .2, -4.4)), 'kutu': ((-8.6, -1.5, 5.0), (.5, -3.0, -.4)), 'okuc': ((0, -1.6, -16.4), (0, -1.6, -5.2)),
       'kol': ((-9.6, -.2, -4.3), (9.6, -.2, -4.3)), 'telefon': ((-4.6, 0, -2.5), (4.6, 0, -2.5)), 'dizustu': ((-6.0, 1.0, 1.6), (6.0, 1.0, 1.6)), 'kova': ((-5.6, -1.6, 4.6), (5.6, -1.6, 4.6)), 'kalem': ((-2.6, -3.0, 15), (2.6, -3.0, 19)), 'dosya': ((-6.8, -.5, -1), (6.8, -.5, -1)), 'cubuk': ((-2.2, 0, 0), (0, 0, 0)), 'teleskop': ((-8.8, -2.4, -2.0), (-4.6, -2.6, -2.4)),
       'masamik': ((-.2, -1.2, 5.0), (2.0, -1.2, 5.4)), 'anahtar': ((-1.2, -2.2, 9.0), (1.2, -2.2, 14.0)), 'palet': ((3.2, -.6, -4.2), (2.0, -.6, -4.0)), 'firca': ((0, -1.8, 14.5), (0, -1.8, 15.5)), 'fircaB': ((0, -1.8, 14.5), (0, -1.8, 15.5))}

BOYLU = ('sutun', 'cizgi') # k boyudur
EZILEN = ('kutu', 'kkapak', 'kemer') # k ne kadar ezildiğidir
ISIKLI = ('isin', 'flas', 'camyan', 'nota', 'nota2', 'kodA', 'kodB', 'dil', 'yildiz', 'carpiI')
RENKLI = ('klaket', 'kalkan', 'kitap', 'tepe', 'cizgi', 'bogum', 'okuc', 'kemer', 'kravat', 'bere', 'palet', 'firca', 'fircaB') # bir parçası ışığın renginde; gölgesi vardır
CUBUK = 15.0 # marşmelovun çubuktaki yeri
class Esyalar:
    """Eşyaların havuzu: aynı eşyadan çok sayıda, her karede yeri verilir"""
    def __init__(self, M, K):
        self.K, self.ag, self.havuz, self.sira = K, {}, {}, {}; self.P = parcalar()
        for ad, l in self.P.items():
            v, y, s, m, n = [], [], [], [], 0
            for pv, py, ps, pm in l: v.append(pv); y += [tuple(i + n for i in f) for f in py]; s += ps; m += pm if isinstance(pm, list) else [pm] * len(py); n += len(pv)
            v = np.vstack(v); me = bpy.data.meshes.new(ad); me.from_pydata([tuple(p) for p in v], [], y); ms = sorted(set(m))
            for a in ms: me.materials.append(M[a])
            me.polygons.foreach_set('material_index', [ms.index(a) for a in m]); me.polygons.foreach_set('use_smooth', s); me.update(); self.ag[ad] = me; self.havuz[ad] = []; self.P[ad] = v
    def basla(self): self.sira = {k: 0 for k in self.ag}
    def koy(self, ad, o, R, s=1):
        """o: yeri, R: eksenleri (sütunlar), s: boyu"""
        i = self.sira[ad]; self.sira[ad] += 1
        if i == len(self.havuz[ad]):
            b = bpy.data.objects.new(ad, self.ag[ad]); bpy.context.collection.objects.link(b); self.havuz[ad].append(b); b.lightgroup = 'alev' if ad in ISIKLI + RENKLI else 'ana'
            if ad in ISIKLI or ad in ('cam', 'kabar'): b.visible_shadow = False; b.visible_diffuse = False; b.visible_glossy = False
        b = self.havuz[ad][i]; b.hide_render = False; from mathutils import Matrix
        A = np.eye(4); A[:3, :3] = np.asarray(R) * s * self.K; A[:3, 3] = np.asarray(o) * self.K; b.matrix_world = Matrix(A.tolist())
    def bitir(self):
        for k, l in self.havuz.items():
            for b in l[self.sira[k]:]: b.hide_render = True

def donus(e, d=0, k=0):
    """Eksenler: önce öne yatma (k), sonra kendi çevresinde dönme (d), sonra ekranda yatma (e; sağa artı)"""
    A = np.array([[1, 0, 0], [0, cos(k), -sin(k)], [0, sin(k), cos(k)]]); B = np.array([[cos(d), -sin(d), 0], [sin(d), cos(d), 0], [0, 0, 1]]); C = np.array([[cos(e), 0, sin(e)], [0, 1, 0], [-sin(e), 0, cos(e)]]); return C @ B @ A
