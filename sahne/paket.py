# Çizilen manzaraları ve küçük parçaları çubuğun okuduğu tek dosyaya toplar.
# python paket.py <npy klasörü> sahne.bin [önizleme.png]
import sys, struct, ctypes as C, numpy as np
from PIL import Image
from bulut import fbm, yum, dg
W = sys.argv[1] + '/'; L = lambda k: np.load(W + k + '.npy'); r = np.random.default_rng(5); PK = 2; CIK = {}
s = lambda x: np.where(x <= .0031308, x * 12.92, 1.055 * np.clip(x, 1e-9, None) ** (1 / 2.4) - .055)
ds = lambda x: np.where(x <= .04045, x / 12.92, ((np.clip(x, 0, None) + .055) / 1.055) ** 2.4)
def koy(ad, a, pk, n=1): CIK[ad] = (np.asarray(a, np.float32), pk, n)
def kucult(p, k):
    h, w = round(p.shape[0] * k), round(p.shape[1] * k); return np.stack([np.asarray(Image.fromarray(p[..., i].astype(np.float32)).resize((w, h), Image.LANCZOS)) for i in range(p.shape[2])], 2)
def izgara(en, boy, pk): return np.meshgrid((np.arange(round(en * pk)) + .5) / pk - en / 2, (np.arange(round(boy * pk)) + .5) / pk)
def bulanik(a, q):
    k = np.exp(-np.arange(-3 * q, 3 * q + 1) ** 2 / (2 * q * q)); k /= k.sum()
    for e in (0, 1): a = np.apply_along_axis(lambda v: np.convolve(v, k, 'same'), e, a)
    return a

# ---- Kıyı ve Son Sefer: gökyüzü tek sütun, kara üstüne biner
for ad in ('gokK', 'gokS'): koy(ad, np.repeat(np.median(L(ad)[..., :3], 1)[:, None], 8, 1), PK)
for ad in ('ay1', 'ay0', 'arka', 'on'): koy(ad, L(ad), PK)
koy('tren', L('tren'), 4)
# ay ve çevresine yayılan ışık. Örtüsü sıfır olan parçalar yalnız ışık ekler
X, Y = izgara(76, 76, 4); R = np.hypot(X, Y - 38); hal = np.clip(.30 * np.exp(-np.clip(R - 6.5, 0, None) / 4.2) + .085 * np.exp(-R / 13) - .085 * np.exp(-38 / 13), 0, None) 
koy('hale', np.dstack([hal[..., None] * np.array((.56, .70, 1.0)), 0 * X]), 4); koy('ay', L('ay'), 6)
# ayın suda kırılan izi: 48 kare, her ışıltı kendi sırasında yanar
X, Y = izgara(56, 26, 3); m = 150; gy = r.random(m) ** .8 * 25; gx = r.normal(0, 1, m) * (1.6 + gy * .26); en = .9 + gy * .13 + r.random(m) * 1.2; ka = .24 + gy * .016; fa, hz = r.random(m), r.integers(1, 4, m); kr = []
for f in range(48):
    p = np.clip(np.sin(2 * np.pi * (f / 48 * hz + fa)), 0, 1) ** 2.2 * (1 - .55 * gy / 25); t = np.zeros(X.shape)
    for j in np.nonzero(p > .02)[0]: t += p[j] * np.exp(-((X - gx[j]) / en[j]) ** 4 - ((Y - gy[j]) / ka[j]) ** 2)
    kr.append(np.dstack([np.clip(t, 0, 1.2)[..., None] * np.array((.50, .62, .86)), np.zeros(X.shape)]))
koy('iz', np.concatenate(kr, 0), 3, 48)
# ince bulut: ayın önünden geçer
for ad, t in (('bulut1', 3), ('bulut2', 9)):
    X, Y = izgara(320, 34, PK); f = fbm(X / 60, Y / 9, t, 6, .55); g = fbm(X / 60 + .05, Y / 9 - .22, t, 6, .55); o = yum(-.22, .34, f + .28 - ((Y - 17) / 15) ** 2 * .55 - (np.abs(X) / 150) ** 4 * .8) * .93; i = np.clip(.45 + 1.5 * (f - g), 0, 1)[..., None]
    c = dg('#131b27') * (1 - i) + dg('#42536a') * i; koy(ad, np.dstack([c * o[..., None], o]), PK)
# alçak pus
for ad, renk, t in (('pusK', '#4a5f7a', 21), ('pusS', '#4b5e78', 33), ('pusP', '#7c5870', 45)):
    X, Y = izgara(420, 24, PK); o = yum(-.45, .75, fbm(X / 95, Y / 14, t, 4)) * np.exp(-((Y - 12) / 5.2) ** 2) * np.clip(1 - (np.abs(X) / 205) ** 3, 0, 1) * .55; koy(ad, np.dstack([dg(renk) * o[..., None], o]), PK)
# yıldız ve kayan yıldız
X, Y = izgara(6, 6, 8); R = np.hypot(X, Y - 3); koy('yildiz', np.dstack([(np.exp(-(R / .62) ** 2) + .05 * np.exp(-R / .9))[..., None] * np.array((.86, .92, 1)) * (R < 2.9)[..., None], np.zeros(X.shape)]), 8)
X, Y = izgara(44, 5, 6); u = (X + 22) / 44; koy('kayan', np.dstack([((np.clip(u / .93, 0, 1) ** 2.4 * (u < .945)) * np.exp(-((Y - 2.5) / (.16 + .22 * u)) ** 2) + .8 * np.exp(-((X - 19) ** 2 + (Y - 2.5) ** 2) / .5))[..., None] * np.array((.80, .89, 1)), np.zeros(X.shape)]), 6)
# trenin önüne düşen ışık
X, Y = izgara(70, 16, 4); u = (X + 35) / 70; koy('far', np.dstack([(np.exp(-((Y - 8 - u * 1.5) / (.8 + 5 * u)) ** 2) * np.clip(1 - u, 0, 1) ** 2.2 * np.clip(u * 30, 0, 1) * .40)[..., None] * np.array((1, .80, .52)), np.zeros(X.shape)]), 4)

# ---- Sakura
koy('zemin', L('zemin')[..., :3], PK); koy('dal1', L('dal1'), 3); koy('dal2', L('dal2'), 3)
for i in range(3): koy('yaprak%d' % i, L('yaprak%d' % i).reshape(-1, 64, 4), 4, 48)

# ---- Fırtına: şimşeğin ışığı ekrana eklenecek fark olarak saklanır
g, t, b = L('gok'), L('tepe'), L('simsek')[..., 3]; koy('gokF', g, PK); koy('tepe', t, PK); h = g.shape[0]
for i, x in enumerate((-930, -330, 330, 930)):
    p = L('parla%d' % (i + 1)); c = (1440 + x) * PK; q = slice(max(c - 960, 0), c + 960); g0, g1 = g[:, q], g[:, q] + p[:, q] * .8; fa = np.clip(1.06 - np.abs(np.arange(g0.shape[1]) - (c - q.start)) / 960, 0, 1) ** .5
    koy('parla%d' % (i + 1), np.dstack([ds((s(np.clip(g1, 0, 1)) - s(g0)) * fa[:, None]), np.zeros(g0.shape[:2])]), PK)
    q = slice(c - 240, c + 240); m = b[:, q] * (np.abs(np.arange(480) - 240) < 200) * np.clip((np.arange(h) + 4) / 40, 0, 1)[:, None]; f = g[:, q] + p[:, q] * .8; hl = bulanik(m, 3) * 1.1 + bulanik(m, 11) * 1.6
    y = f + hl[..., None] * np.array((.42, .55, 1)) + m[..., None] * np.array((.85, .92, 1)) * 2.6; fa = np.clip((240 - np.abs(np.arange(480) - 239.5)) / 40, 0, 1)[:, None]
    koy('simsek%d' % (i + 1), np.dstack([ds((s(np.clip(y, 0, 1)) - s(np.clip(f, 0, 1))) * fa), np.zeros(m.shape)]), PK)

# ---- ayar sayfasındaki resimler: 200 x 100 birimlik birer köşe, sRGB üstünde dizilir
def ser(z, p, x, y, guc=1):
    al = np.clip(p[..., 3:4], 0, 1) if p.shape[2] > 3 else np.ones((*p.shape[:2], 1)); k = np.where(al > 1e-3, s(np.clip(p[..., :3] / np.maximum(al, 1e-3), 0, 1)) * al, s(np.clip(p[..., :3], 0, 1))) * guc; x, y = round(x), round(y)
    x0, y0, x1, y1 = max(x, 0), max(y, 0), min(x + p.shape[1], z.shape[1]), min(y + p.shape[0], z.shape[0]); d = (slice(y0 - y, y1 - y), slice(x0 - x, x1 - x)); z[y0:y1, x0:x1] = z[y0:y1, x0:x1] * (1 - al[d] * guc) + k[d]
def kart(*p, x=0):
    z = np.zeros((200, 400, 3)); [ser(z, q[0], q[1] - (x if len(q) < 5 else 0), q[2], q[3] if len(q) > 3 else 1) for q in p]; return ds(np.asarray(Image.fromarray((z.clip(0, 1) * 255).astype('uint8')).resize((398, 204), Image.LANCZOS)) / 255.)
A = lambda k: CIK[k][0]; K2 = lambda k, pk: kucult(A(k), 2 / pk)
gk = np.repeat(A('gokK')[:, :1], 400, 1); iz = A('iz').reshape(48, 78, 168, 4)[7]
xk = 2960; koy('k_kiyi', kart((gk, 0, 0, 1, 1), (K2('hale', 4), 262 - 76, 46 - 76, 1, 1), (K2('ay', 6), 262 - 20, 46 - 20, 1, 1), (A('ay1'), 0, 0), (kucult(iz, 2 / 3), 262 - 56, 150, 1, 1), x=xk), 2)
koy('k_sakura', kart((A('zemin'), 0, 0), (kucult(A('dal1'), 1.5 / 3), -30, 200 - 156, 1, 1), *[(kucult(L('yaprak%d' % (i % 3))[7 * i + 3], .42), x, y, 1, 1) for i, (x, y) in enumerate(((250, 60), (292, 108), (340, 40), (222, 136), (366, 128)))], x=1560), 2)
xf = (1440 - 930) * 2 - 215; koy('k_firtina', kart((A('gokF'), 0, 0), (A('parla1'), (1440 - 930) * 2 - 960, 0), (A('simsek1'), (1440 - 930) * 2 - 240, 0), (A('tepe'), 0, 0), x=xf), 2)
xs = 2090; koy('k_sefer', kart((np.repeat(A('gokS')[:, :1], 400, 1), 0, 0, 1, 1), (A('arka'), 0, 0), (K2('tren', 4), xs - 60, 200 - 77 - 15), (A('on'), 0, 0), x=xs), 2)
if len(sys.argv) > 3: Image.fromarray(np.hstack([(s(A(k)) * 255).clip(0, 255).astype('uint8') for k in ('k_kiyi', 'k_sakura', 'k_firtina', 'k_sefer')])).save(sys.argv[3])

# ---- dosya: karekök kodlu renk, düz örtü; kanal kanal, yan yana fark, LZMS
cab = C.WinDLL('cabinet.dll')
def sik(b):
    h = C.c_void_p(); n = C.c_size_t(); assert cab.CreateCompressor(5, None, C.byref(h)); cab.Compress(h, b, C.c_size_t(len(b)), None, C.c_size_t(0), C.byref(n)); o = C.create_string_buffer(n.value)
    assert cab.Compress(h, b, C.c_size_t(len(b)), o, n, C.byref(n)); cab.CloseCompressor(h); return o.raw[:n.value]
bas, veri = b'', b''
for ad, (a, pk, n) in CIK.items():
    a = np.clip(a, 0, 1); kn = a.shape[2]; k = np.sqrt(a[..., :3]) * 255; k = np.where(k < .35, 0, np.floor(k + r.random(k.shape))); q = np.concatenate([k, np.round(a[..., 3:] * 255)], 2).clip(0, 255).astype(np.uint8).transpose(2, 0, 1).copy(); q[:, :, 1:] = q[:, :, 1:] - q[:, :, :-1]
    b = sik(q.tobytes()); bas += struct.pack('<10sHHHHfII', ad.encode(), q.shape[2], q.shape[1], n, kn, pk, len(veri), len(b)); veri += b; print('%-9s %5dx%-5d %7.0f KB' % (ad, q.shape[2], q.shape[1], len(b) / 1e3))
open(sys.argv[2], 'wb').write(struct.pack('<4sI', b'SHN1', len(CIK)) + bas + veri); print(len(CIK), 'parca', round((len(bas) + len(veri)) / 1e6, 1), 'MB')
