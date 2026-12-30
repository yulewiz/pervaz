# Windows: python mac/cevir.py target/surum/veri target/surum/mac
# Maskotlar iki sistemde de aynı. Yalnız kartlar.bin için LZMS yerine XZ gerekir.
from pathlib import Path
import sys, shutil
kaynak, hedef = map(Path, sys.argv[1:3])
if kaynak.is_dir():
    hedef.mkdir(parents=True, exist_ok=True)
    for ad in ('fitil','pervane','tuplu','pati','filiz','pof','manta'):
        f = kaynak/(ad+'.bin')
        with f.open('rb') as g:
            if g.read(4) != b'FTL3': raise ValueError(f)
        shutil.copyfile(f, hedef/f.name)
    kaynak, hedef = kaynak/'kartlar.bin', hedef/'kartlar.ftm'
else:
    with kaynak.open('rb') as f: video = f.read(4) == b'FTL3'
    if video:
        shutil.copyfile(kaynak, hedef)
        sys.exit()
import struct, lzma, ctypes as C, numpy as np
from concurrent.futures import ThreadPoolExecutor
B='<10sHBBhBBIII'; N=struct.calcsize(B); PARCA=60
cab=C.WinDLL('cabinet.dll')
def ac(b,m):
    h=C.c_void_p(); assert cab.CreateDecompressor(5,None,C.byref(h)); o=C.create_string_buffer(m); k=C.c_size_t()
    assert cab.Decompress(h,b,C.c_size_t(len(b)),o,C.c_size_t(m),C.byref(k)) and k.value==m; cab.CloseDecompressor(h); return o.raw
F=[{'id':lzma.FILTER_LZMA2,'preset':6,'dict_size':1<<23,'pb':0,'lc':4}]
def sik(b): return lzma.compress(b,format=lzma.FORMAT_XZ,check=lzma.CHECK_CRC32,filters=F)
ATLA={'havada','kota','tekme','sandvic','sus','tutBas','tutuyor','tutSon','halter','kilik','pencere','miknatis','kule','gecit','domino','yildiz','golge','golge2'}
b=kaynak.read_bytes(); im,en,boy,pk,n=struct.unpack_from('<4sHHfI',b); assert im == b'FTL2'; v0=16+N*n; tek=None if len(sys.argv)<4 else set(sys.argv[3].split(','))
def klip(i):
    ad,kn,d,yan,vur,ust,alt,yer,ch,s=struct.unpack_from(B,b,16+N*i); ad=ad.rstrip(b'\0').decode()
    if ad in ATLA or (tek and ad not in tek): return None
    e,h=en+round(2*yan*pk+1e-6),boy+round((ust+alt)*pk+1e-6); kanal=b[v0+yer:v0+yer+ch]
    q=np.frombuffer(ac(b[v0+yer+ch:v0+yer+ch+s],e*h*kn*3),np.uint8).reshape(3,kn,h,e); f=np.cumsum(q,axis=1,dtype=np.uint8); P=[]
    for a in range(0,kn,PARCA):
        p=f[:,a:a+PARCA].copy(); p[:,1:]=p[:,1:]-p[:,:-1]; P.append(sik(p.tobytes()))
    return ad,kn,d,yan,vur,ust,alt,e,h,kanal,P
with ThreadPoolExecutor(3) as w: L=[x for x in w.map(klip,range(n)) if x]
bas,veri,yer=b'',[],0
for ad,kn,d,yan,vur,ust,alt,e,h,kanal,P in L:
    bas+=struct.pack('<12sHBBhBBHHHI',ad.encode(),kn,d,yan,vur,ust,alt,e,h,len(P),yer); veri.append(kanal); yer+=len(kanal)
    t=struct.pack(f'<{len(P)}I',*map(len,P)); veri.append(t); yer+=len(t)
    for p in P: veri.append(p); yer+=len(p)
hedef.write_bytes(struct.pack('<4sHHfHH',b'FTM1',en,boy,pk,len(L),PARCA)+bas+b''.join(veri)); print(len(L),'klip',round((16+len(bas)+yer)/1e6,1),'MB')
