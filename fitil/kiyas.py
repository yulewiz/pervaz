# kare_kiyas denemesinin çıktısı: üstte eski, altta yeni ve mutlak fark ×8.
import struct, zlib
from pathlib import Path
import numpy as np

def blok(ad, veri):
    return struct.pack('>I', len(veri)) + ad + veri + struct.pack('>I', zlib.crc32(ad+veri))

def png(yol, rgb):
    h,w,_ = rgb.shape
    satir = b''.join(b'\0'+s.tobytes() for s in rgb)
    yol.write_bytes(b'\x89PNG\r\n\x1a\n' + blok(b'IHDR', struct.pack('>2I5B',w,h,8,2,0,0,0))
                    + blok(b'IDAT', zlib.compress(satir)) + blok(b'IEND', b''))

for yol in Path('target/kiyas').glob('*.rgb'):
    with yol.open('rb') as f:
        e,h = map(int, f.readline().split())
        v = np.frombuffer(f.read(),np.uint8).reshape(6,h,e,2,3)
    x,y = (np.concatenate(v[:,:,:,i],axis=1) for i in range(2))
    d = (np.abs(x.astype(np.int16)-y)*8).clip(0,255).astype(np.uint8)
    r = np.concatenate((x,y,d))
    png(yol.with_suffix('.png'),r)
    png(yol.with_name(yol.stem+'-4x.png'),r.repeat(4,0).repeat(4,1))
