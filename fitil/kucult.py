# Windows: python fitil/kucult.py eski.bin yeni.bin [crf] [klip,klip]
import ctypes as C
import mmap, sys
import numpy as np
from pathlib import Path
from paket import BAS, KALITE, KLIP, kodla, yaz

cab = C.WinDLL('cabinet.dll', use_last_error=True)

def ac(b, n, h, w):
    d, m = C.c_void_p(), C.c_size_t()
    q = np.empty((3,n,h,w), np.uint8)
    if not cab.CreateDecompressor(5, None, C.byref(d)): raise C.WinError(C.get_last_error())
    try:
        if not cab.Decompress(d, b, C.c_size_t(len(b)), C.c_void_p(q.ctypes.data), C.c_size_t(q.size), C.byref(m)) or m.value != q.size:
            raise ValueError('FTL2 klibi açılamadı')
    finally:
        cab.CloseDecompressor(d)
    np.cumsum(q, axis=1, dtype=np.uint8, out=q)
    return q

def cevir(eski, yeni, crf=KALITE, tek=None):
    if Path(eski).resolve() == Path(yeni).resolve(): raise ValueError('Yeni dosyaya farklı yol ver')
    with open(eski, 'rb') as f, mmap.mmap(f.fileno(), 0, access=mmap.ACCESS_READ) as b:
        im, en, boy, pk, n = BAS.unpack_from(b)
        if im != b'FTL2' or not 0 < n <= 200 or not (8 <= en <= 2048 and 8 <= boy <= 2048 and .5 <= pk <= 50): raise ValueError('FTL2 bekleniyor')
        bas = BAS.size + n*KLIP.size
        def klip(i):
            *k, yer, ch, s = KLIP.unpack_from(b, BAS.size+i*KLIP.size)
            _, kn, _, yan, _, ust, alt = k
            a = bas+yer
            h, w = boy+int((ust+alt)*pk+.5), en+int(2*yan*pk+.5)
            if not kn or ch != kn*40 or a+ch+s > len(b) or kn*h*w*3 > 256 << 20: raise ValueError(k)
            q = ac(b[a+ch:a+ch+s], kn, h, w)
            return k, b[a:a+ch], kodla(q, crf)
        ad = lambda i: KLIP.unpack_from(b, BAS.size+i*KLIP.size)[0].rstrip(b'\0').decode()
        yaz(yeni, en, boy, pk, [i for i in range(n) if not tek or ad(i) in tek], klip)

if __name__ == '__main__':
    cevir(sys.argv[1], sys.argv[2], int(sys.argv[3]) if len(sys.argv)>3 else KALITE, sys.argv[4].split(',') if len(sys.argv)>4 else None)
