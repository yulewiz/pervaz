# Uygulama simgesi: i.npz -> ikon.png (1024). python ikon.py klip sıra cikti
import sys, numpy as np
from PIL import Image
def gaussian_filter(a,s):
    r=int(s*3+.5); w=np.exp(-(np.arange(-r,r+1)/s)**2/2); w/=w.sum(); n=a.shape[0]+2*r; f=np.fft.rfft(w,n)
    for _ in 0,1: a=np.fft.irfft(np.fft.rfft(a,n,axis=0)*f[:,None],n,axis=0)[r:r+a.shape[0]].T
    return a
coz=lambda x: np.where(x<=.04045,x/12.92,((x+.055)/1.055)**2.4)
kod=lambda x: np.where(x<=.0031308,x*12.92,1.055*np.clip(x,1e-9,None)**(1/2.4)-.055)
yum=lambda a,b,x:(lambda t:t*t*(3-2*t))(np.clip((x-a)/(b-a),0,1))
G,A,OZ=np.array([1.10,.98,.90]),np.array([1.40,.44,.08]),.55
N=1024; H=2*N
k=np.load('ikon/i.npz')[sys.argv[1]][int(sys.argv[2])].astype(float)/255; g,al,c=coz(k[...,0])*2,coz(k[...,1])*2,k[...,2]
# çalışma tuvali 1024, içindeki kare 824 (Apple ölçüsü), köşesi sürekli eğri
yy,xx=np.mgrid[0:H,0:H]/2.0+.25
def kose(cx,cy,r,n=5.0): return (np.abs((xx-cx)/r)**n+np.abs((yy-cy)/r)**n)**(1/n)
d=(kose(512,512,412)-1)*412; kare=np.clip(.5-d*2,0,1)
u=(yy-100)/824; ust,alt=np.array([.020,.017,.026]),np.array([.0045,.0038,.0065])
zem=ust*(1-u[...,None]).clip(0,1)+alt*u[...,None].clip(0,1)
s=float(sys.argv[4]) if len(sys.argv)>4 else 660/800
im=lambda a:np.asarray(Image.fromarray(a.astype(np.float32),'F').resize((round(a.shape[1]*s*2),round(a.shape[0]*s*2)),Image.LANCZOS)).astype(float)
g,al,c=im(g).clip(0),im(al).clip(0),im(c).clip(0,1); h,w=g.shape; x0=H//2-w//2+int(2*float(sys.argv[5]) if len(sys.argv)>5 else 0); y1=int((float(sys.argv[6]) if len(sys.argv)>6 else 860)*2); y0=y1-round(h*45/50)
def koy(a):
    o=np.zeros((H,H)); ya,yb=max(0,y0),min(H,y0+h); xa,xb=max(0,x0),min(H,x0+w); o[ya:yb,xa:xb]=a[ya-y0:yb-y0,xa-x0:xb-x0]; return o
g,al,c=map(koy,(g,al,c)); p=np.maximum(al-.75,0); hb=50*16*s*2
def kucuk(a,sg):
    b=gaussian_filter(a.reshape(H//4,4,H//4,4).mean((1,3)),sg/4)
    return np.asarray(Image.fromarray(np.ascontiguousarray(b,np.float32),'F').resize((H,H),Image.BICUBIC)).astype(float).clip(0)
isik=kucuk(p,.03*hb)*.352+kucuk(p,.085*hb)*.636; oda=kucuk(p,.24*hb)*1.5
w_=OZ*yum(.80,1.40,al); l=al*(1+1.2*(1-yum(.2,.7,al))); W=w_[...,None]
r=g[...,None]*G+l[...,None]*(A*(1-W)+(A*.35+.75)*W); r=r/(1+np.maximum(r.max(-1)-.8,0)*.75)[...,None]
# zemine düşen ışık, yerdeki yansıması ve gölgesi
yer=np.exp(-((xx-512)/330)**2-((yy-y1/2-10)/80)**2); golge=np.exp(-(((xx-512)/190)**2+((yy-y1/2+4)/26)**2))
z=zem+oda[...,None]*A*.62+yer[...,None]*np.array([.12,.055,.022])*.9; z=z*(1-.75*golge[...,None])
o=z*(1-c[...,None])+r*1.0+isik[...,None]*A
# üst kenarda ince parıltı
kenar=np.clip(1-np.abs(d+2.2)/2.2,0,1)*(1-u).clip(0,1)**2; o+=kenar[...,None]*np.array([.16,.13,.12])
R=np.concatenate([kod(o.clip(0,1))*kare[...,None],kare[...,None]],-1)
R=R.reshape(N,2,N,2,4).mean((1,3)); a=R[...,3:]; R[...,:3]=np.where(a>0,R[...,:3]/np.maximum(a,1e-6),0)
Image.fromarray((R.clip(0,1)*255+.5).astype(np.uint8),'RGBA').save(sys.argv[3])
