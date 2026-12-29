# Paketteki birkaç klibi yenisiyle değiştirir, pakette olmayanı sona ekler, ötekilere dokunmaz.
# python birlestir.py eski.bin yeni.bin cikti.bin
import sys, struct
B = '<10sHBBhBBIII'; N = struct.calcsize(B)
def oku(y):
    b = open(y, 'rb').read(); im, en, boy, pk, n = struct.unpack_from('<4sHHfI', b); assert im in (b'FTL2', b'FTL3'); v = 16 + N * n; l = []
    for i in range(n):
        *k, yer, ch, s = struct.unpack_from(B, b, 16 + N * i); l.append((k, b[v + yer:v + yer + ch], b[v + yer + ch:v + yer + ch + s]))
    return (im, en, boy, pk), l
(h, eski), (h2, yeni) = oku(sys.argv[1]), oku(sys.argv[2]); assert h == h2
Y = {k[0]: (k, ch, s) for k, ch, s in yeni}; adlar = {x[0][0] for x in eski}; ek = [x for x in yeni if x[0][0] not in adlar]; bas, veri, yer = b'', [], 0
for x in eski + ek:
    k, ch, s = Y.pop(x[0][0], x); assert k[1] == x[0][1], k  # kare sayısı aynı kalmalı
    bas += struct.pack(B, *k, yer, len(ch), len(s)); veri += [ch, s]; yer += len(ch) + len(s)
assert not Y, Y.keys()
open(sys.argv[3], 'wb').write(struct.pack('<4sHHfI', *h, len(eski) + len(ek)) + bas + b''.join(veri)); print(len(yeni) - len(ek), 'klip değişti,', len(ek), 'eklendi,', len(eski) + len(ek), 'klip')
