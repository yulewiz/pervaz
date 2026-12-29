# python paket.py hareket.json fitil.bin pk a.npz [b.npz ...]
import json, os, re, struct, subprocess, sys
from concurrent.futures import ThreadPoolExecutor
import numpy as np

# FTL3: FTL2 ile aynı dizin ve sahne kanalları. Her klibin görüntü
# bölümünde önce 4×u16 parıltı payı, sonra kapalı GOP'lar bulunur.
# GOP: boş yerlerin maskesinin bayt sayısı ve maske, kare dizini
# (gösterim sırası << 24 | bayt sayısı), Annex-B akışı.
# Tüm sayılar küçük uçlu, paylardan sonra u32.
BAS = struct.Struct('<4sHHfI')
KLIP = struct.Struct('<10sHBBhBBIII')
PARCA = 120  # Mac her kapalı GOP'u tek başına açabilir.

KALITE = 14

# Örtünün sıfır olduğu yerler kayıpsız saklanır: dış çizgide video izi kalmaz, duman gibi soluk yerler de kesilmez.
# Her karenin maskesi bir öncekinden farkıdır. Bütün parça tek dizi olur, art arda aynı olanların sayısı LEB128 ile yazılır, ilki 0'larındır.
def maske(m):
    x = m.reshape(len(m), -1)
    x = np.vstack([x[:1], x[1:] ^ x[:-1]]).ravel()
    d = np.flatnonzero(np.diff(x.astype(np.int8), prepend=0))
    b = bytearray()
    for r in np.diff(np.concatenate([[0], d, [x.size]])).tolist():
        while r > 127: b.append(r & 127 | 128); r >>= 7
        b.append(r)
    return bytes(b)

# Ayar kartları tek poz. Önceki FTL2 yazımı, video gerektirmez.
def kart(f):
    import ctypes as C
    cab = C.WinDLL('cabinet.dll', use_last_error=True)
    h, n = C.c_void_p(), C.c_size_t()
    if not cab.CreateCompressor(5, None, C.byref(h)): raise C.WinError(C.get_last_error())
    try:
        b = f.tobytes()
        cab.Compress(h, b, C.c_size_t(len(b)), None, C.c_size_t(0), C.byref(n))
        o = C.create_string_buffer(n.value)
        if not cab.Compress(h, b, C.c_size_t(len(b)), o, n, C.byref(n)): raise C.WinError(C.get_last_error())
        return o.raw[:n.value]
    finally:
        cab.CloseCompressor(h)


def ffmpeg(veri, *ayar):
    komut = [os.getenv('FFMPEG', 'ffmpeg'), '-v', 'error', '-threads', '1', '-filter_threads', '1']
    return subprocess.run(komut + list(ayar) + ['pipe:1'], input=veri, stdout=subprocess.PIPE, check=True).stdout

def paylar(alev):
    # fitil.rs: doğrusal ışık > 0,75
    y, x = np.where(alev.max(axis=0) >= 165)
    if not x.size: return (65535,) * 4
    return x.min(), alev.shape[2]-1-x.max(), y.min(), alev.shape[1]-1-y.max()

def kodla(f, crf=KALITE):
    _, n, h, w = f.shape
    e, b = (w+15) & ~15, (3*h+15) & ~15
    yuv = np.full((n, b*3//2, e), 128, np.uint8)
    yuv[:, :b] = 0
    yuv[:, :3*h, :w].reshape(n, 3, h, w)[:] = f.transpose(1, 0, 2, 3)
    ayar = f'threads=1:lookahead-threads=1:aud=1:psy=0:aq-mode=2:b-pyramid=none:keyint={PARCA}:scenecut=0:repeat-headers=1'
    v = ffmpeg(memoryview(yuv), '-f','rawvideo','-pix_fmt','yuv420p','-s',f'{e}x{b}','-r','60','-color_range','pc','-i','-',  # girdide yazmazsa ffmpeg renkleri 16-235 sanıp gerer
               '-c:v','libx264','-preset','slower','-crf',str(crf),'-color_range','pc','-x264-params',ayar,'-f','h264')
    del yuv
    # AUD ile ayrılmış Annex-B kareleri. B piramidi kapalı: her I/P ardından gelen B'lerden sonra gösterilir.
    yer = [m.start() for m in re.finditer(b'\0\0\0\1\x09', v)] + [len(v)]
    if len(yer) != n+1 or yer[0]: raise ValueError('AUD sayısı')
    if any(v[yer[i]+5] >> 5 != 0 for i in range(0,n,PARCA)): raise ValueError('Bağımsız parça bekleniyor')
    cikti = bytearray(struct.pack('<4H', *paylar(f[1])))
    for a in range(0, n, PARCA):
        z = min(a+PARCA, n)
        m = maske(f[2,a:z] == 0)
        cikti += struct.pack('<I', len(m)) + m
        sira = list(range(z-a))
        ileri = 0
        for i in range(1, z-a):
            if v[yer[a+i]+5] >> 5 == 2: sira[ileri], sira[i] = i, i-1
            else: ileri = i
        for i, t in enumerate(sira, a):
            m = yer[i+1]-yer[i]
            if m >= 1<<24: raise ValueError('Kare çok büyük')
            cikti += struct.pack('<I', t<<24 | m)
        cikti += v[yer[a]:yer[z]]
    return cikti

def yaz(yol, en, boy, pk, klipler, hazirla, im=b'FTL3'):
    bas, veri = bytearray(), bytearray()
    with ThreadPoolExecutor(6) as w:
        for k, ch, s in w.map(hazirla, klipler):
            bas += KLIP.pack(*k, len(veri), len(ch), len(s))
            veri += ch
            veri += s
            if len(bas) % (10*KLIP.size) == 0: print(len(bas)//KLIP.size, len(veri), flush=True)
    with open(yol, 'wb') as out:
        out.write(BAS.pack(im, en, boy, pk, len(klipler)))
        out.write(bas)
        out.write(veri)
    print(yol, len(klipler), 'klip', os.path.getsize(yol), 'bayt')

if __name__ == '__main__':
    H = json.load(open(sys.argv[1])); pk = float(sys.argv[3]); D = {}
    kartlar = sys.argv[4] == '--kartlar'
    for y in sys.argv[5 if kartlar else 4:]:
        with np.load(y) as z: D.update({k: z[k] for k in z.files})
    ALAN = ['x', 'y', 'ikX', 'ikY', 'ikE', 'ikQ', 'ikS', 'ikM', 'ik2X', 'ik2Y', 'ik2E', 'ik2Q', 'ik2S', 'halka', 'dal', 'c0', 'c1', 'c2', 'c3', 'on']
    CARP = [100, 100, 100, 100, 500, 1000, 1000, 1, 100, 100, 500, 1000, 1000, 1000, 1000, 1000, 1000, 1000, 1000, 1]
    EN, BOY = round(46 * pk), round(50 * pk)
    def klip(x):
        ad, k = x; f = D[ad]; n, boy, en, _ = f.shape
        yan, ust, alt = (*k.get('kadraj', (0, 0)), 0)[:3]
        assert (n, boy, en) == (len(k['kare']), BOY + round((ust + alt) * pk), EN + round(2 * yan * pk)), (ad, f.shape)
        f = np.where(f[..., 2:] < 2, 0, f).astype(np.uint8)
        ch = np.array([[round(p.get(a, 0) * c) for a, c in zip(ALAN, CARP)] for p in k['kare']], '<i2').tobytes()
        q = f.transpose(3,0,1,2)
        if kartlar and n != 1: raise ValueError('Kartta tek kare olmalı')
        s = kart(q) if kartlar else kodla(q)
        return (ad.encode(), n, k['dongu'], yan, k['olay'].get('vur', -1), ust, alt), ch, s
    yaz(sys.argv[2], EN, BOY, pk, H.items(), klip, b'FTL2' if kartlar else b'FTL3')
