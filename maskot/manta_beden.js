// Tamirci, kalem, ressam: manta anahtarı, kalemi, fırçayı tutmaz. Kendisi anahtar olur, kuyruğunun ışıklı ucuyla çizer.
'use strict';
const {gec,penc,egri,yol,salla,simgeDondur,simgeNokta,parla,kis,kar}=require('./manta_ortak.js');
const {sin,cos,PI,abs,max,min}=Math,TAU=2*PI;

// ---------- tamirci: simge yamulur, manta köşesine sarılıp çevirmeye çalışır, elinden kurtulur, sonunda kuyruğuyla bir fiske ----------
const KOSE=-2.36;                                                       // burnu sağ üst köşeye dönük: sola yukarıdan aşağı
const T={
  e:[[14,0],[24,.20],[31,.125],[38,.155],[46,.14],[150,.14],[164,.085],[176,.14],[190,.14],[206,.06],[222,.135],[236,.10],[262,.035],[268,.03]],
  mX:[[0,0],[22,0],[40,-5],[62,-1],[82,8],[100,24],[118,30],[134,21.5],[150,18.6]],
  mZ:[[0,19],[16,18],[30,23.5],[46,19],[62,19.5],[82,27],[100,27],[118,14],[134,5.6],[150,3.4]],
  mA:[[0,0],[18,0],[40,-.42],[62,.20],[82,.75],[100,1.75],[118,3.0],[134,3.75],[150,TAU+KOSE]],
};
const S2={
  mX:[[262,19.2],[272,28],[286,22],[302,-6],[318,-20],[336,-14],[356,2],[376,3],[398,-2],[420,1],[446,12],[466,19],[492,20],[520,9],[548,0]],
  mZ:[[262,3.4],[272,14],[286,32],[302,37],[318,27],[336,20],[356,22.5],[376,20],[398,21.5],[420,20.5],[446,19],[466,14.6],[492,13.6],[520,21],[548,20.5],[580,19]],
  mA:[[262,0],[276,.9],[300,5.1],[322,8.4],[342,10.6],[360,4*PI-.30],[380,4*PI+.24],[400,4*PI-.13],[424,4*PI],[446,4*PI-.10],[468,4*PI-.34],[492,4*PI-.20],[520,4*PI+.16],[552,4*PI]],
};
const TX=[[448,15],[470,30],[479,31.5],[487,17.8],[492,18.7],[518,22]],TZ=[[448,31],[470,31.6],[479,31.6],[487,27],[492,27.4],[518,33]];
function tamirci(p,t){
  p.on=1;
  if(t<262){
    const e=egri(t,T.e)+(t>222&&t<262?.006*sin(t*1.25)*penc(t,226,236,256,262):0);simgeDondur(p,e);
    const w=gec(t,128,150),[x,z]=simgeNokta(p,14.6,14.6,e),a=KOSE+(e-.14)*1.0;
    // köşeye tutunmuşken bütün gövdesi simgeyle birlikte döner
    const d=5.9,kx=x-sin(a)*d,kz=z-cos(a)*d;
    p.mX=kar(egri(t,T.mX),kx,w);p.mZ=kar(egri(t,T.mZ),kz,w);p.mA=kar(egri(t,T.mA),a+TAU,w);
    p.mY=.30*sin(t*.035)*penc(t,20,50,96,128)+.42*penc(t,74,100,112,140);p.mP=.10+.22*penc(t,18,34,52,70);
    const asil=penc(t,152,164,168,178)+penc(t,192,206,211,223)+1.25*penc(t,226,240,258,264);
    p.mS=-.72*w-.10*asil+.35*penc(t,80,96,108,124);p.mKa=p.mKb=.30*w+.12*asil;p.mUa=p.mUb=.45*w+.25*asil;p.mB=.12+.50*w+.22*asil;
    p.mG=.75-.42*w+.35*asil;p.mI=.7+.22*asil-.18*w;p.mTx=.30*sin(t*.05)*(1-w)+w*(.42*sin(t*.075)+.65*asil*(t>224?-1:1));p.mTz=.25*w;
    p.q=.05*asil;p.ikQ=.018*penc(t,146,152,154,160);
    parla(p,t,18,12,2,1.1,14);
  } else {
    // elinden kurtulur: o savrulur, simge öteki yana zıplayıp yine yamuk kalır
    const e=t<486?.14+(.03-.14)*Math.exp(-(t-262)/3.2)+salla(t,263,.115,15,.42):.14*(1-gec(t,486,490))+salla(t,488,-.045,7,.62);simgeDondur(p,e);
    Object.assign(p,yol(t,S2));p.mA+=KOSE+TAU*1.0;p.mA=kar(p.mA,egri(t,S2.mA)+0,gec(t,300,352));
    const sers=penc(t,336,352,392,424);
    p.mY=1.0*penc(t,264,276,300,330)+.30*sin(t*.12)*sers;p.mP=.10+.24*sers*cos(t*.12)+.30*penc(t,430,452,484,500);
    p.mS=-.80*(1-gec(t,262,270))+.45*penc(t,264,274,300,326);p.mKa=.30*(1-gec(t,262,274))+.22*sin(t*.12)*sers;p.mKb=.30*(1-gec(t,262,274))-.22*sin(t*.12)*sers;
    p.mUa=p.mUb=.5*(1-gec(t,262,276));p.mG=.75+.35*penc(t,266,280,310,340)-.25*penc(t,440,456,496,512);
    p.mB=.12+.5*(1-gec(t,262,272))+.38*sin(t*.33)*sers;p.mI=.7-.38*sers+.55*penc(t,424,434,440,456)+.75*penc(t,486,494,510,548);
    p.mTx=.5*sin(t*.16)*sers;
    // tek fiske: kuyruğunun ucu simgenin sağ üst yanına dokunur, simge yerine oturur
    p.mUk=penc(t,448,470,494,516);const [vx,vz]=simgeNokta(p,17.2,8.5,0);
    p.mUx=egri(t,TX);p.mUz=egri(t,TZ);p.mUy=-6.5;p.mUe=-.9;p.mUi=.55*penc(t,452,470,490,506);
    p.ikQ=.05*penc(t,486,489,491,500);parla(p,t,486,vx+.5,vz,1.7,18);
    // bitirince keyifli bir yan dönüş
    p.mY+=TAU*gec(t,516,574);p.mUa+=.5*penc(t,512,528,556,584);p.mUb+=.5*penc(t,512,528,556,584);
  }
}

// ---------- kalem: ışıklı kuyruk ucuyla Y çizer. Kendi biçimine benzediğini görür, Y'ye dönüşür, ışığı içine alır ----------
const Yf=[0,7.6],Yl=[-9,14.6],Yr=[9,14.6],Ya=[0,.9];                   // çatal, sol kol, sağ kol, ayak (simgenin üst kenarına göre)
const K={
  mX:[[0,0],[40,-3],[70,-7],[104,-4],[128,.5],[150,6],[172,1.5],[206,1.2],[232,8],[262,20],[300,22],[330,14],[352,2],[366,0]],
  mZ:[[0,19],[40,22],[70,29],[104,31],[128,28.5],[150,31],[172,27.5],[206,22.6],[232,28],[262,25],[300,21],[330,26],[352,28],[384,22.5],[430,21],[520,20],[560,19]],
  mA:[[0,0],[40,-.22],[70,-.30],[104,-.12],[128,.02],[150,.20],[172,.04],[206,.05],[232,.55],[262,.42],[290,-.46],[318,-.40],[344,.0],[366,0],[420,0]],
  ux:[[40,0],[70,-16],[88,-15],[102,Yl[0]],[104,Yl[0]],[128,Yf[0]],[130,Yf[0]],[139,5.5],[150,Yr[0]],[172,Yf[0]],[178,Yf[0]],[206,Ya[0]],[209,Ya[0]],[215,4],[224,11],[238,15]],
  uz:[[40,4],[70,13],[88,19],[102,Yl[1]],[104,Yl[1]],[128,Yf[1]],[130,Yf[1]],[139,15],[150,Yr[1]],[172,Yf[1]],[178,Yf[1]],[206,Ya[1]],[209,Ya[1]],[215,5],[224,11],[238,17]],
};
// Kuyruk ucunun hedefi manta_hareket.js içindeki suz() ile yumuşar. Çizgi de aynı noktaya uzar, uçtan ayrılmaz.
function ucta(k,t){let s=0;for(let j=-3;j<=3;j++)s+=(4-Math.abs(j))*egri(t+j,k);return s/16}
function kalem(p,t){
  p.on=1;
  Object.assign(p,yol(t,{mX:K.mX,mZ:K.mZ,mA:K.mA}));p.mY=.34*sin(t*.03)*penc(t,20,60,80,110)-.30*penc(t,216,240,262,300);p.mP=.10+.20*penc(t,60,100,200,226);
  p.mUk=penc(t,44,74,212,240);p.mUx=egri(t,K.ux);p.mUz=34.6+egri(t,K.uz);p.mUy=-8;p.mUe=egri(t,[[44,.9],[104,.7],[150,-.5],[172,-.3],[206,.5]]);
  const ciz=max(penc(t,100,106,125,131),penc(t,147,153,203,209));
  p.mUi=.55*penc(t,48,66,206,232)+.62*ciz;p.mI=.7-.28*penc(t,60,90,206,240)+.18*penc(t,262,282,320,340);p.mG=.75-.38*penc(t,84,104,200,226);
  // çizgiler: önce kuyruğun ardında uzar, sonra Y bir bütün olarak yükselip gövdeye karışır
  const k=gec(t,338,388),r=(1-gec(t,366,392))*(1+.35*penc(t,226,234,240,262)+.5*k),bx=1+.42*k,yuk=k*(p.mZ-2.0-Yf[1]);
  for(const [a,b,i,j] of [[Yl,Yf,104,128],[Yr,Yf,150,172],[Yf,Ya,176,206]]){
    // kuyruğun ucu nerede ise çizgi orada biter
    const dx=b[0]-a[0],dz=b[1]-a[1],u=kis(t<j?((ucta(K.ux,t)-a[0])*dx+(ucta(K.uz,t)-a[1])*dz)/(dx*dx+dz*dz):1);if(t<i||u<.02||r<.02)continue;
    const n=(v,s)=>Yf[s]+(v-Yf[s])*bx+(s?yuk:0),x0=n(a[0],0),z0=n(a[1],1),x1=n(kar(a[0],b[0],u),0),z1=n(kar(a[1],b[1],u),1),l=Math.hypot(x1-x0,z1-z0),s=.52*r;
    p.cis.push(['cizgi',x0,-9,34.6+z0,Math.atan2(x1-x0,z1-z0),0,l/s,s]);
    if(a!==Yf)p.cis.push(['bogum',x0,-9,34.6+z0,0,0,0,s]);
  }
  if(t>127&&r>.02)p.cis.push(['bogum',0,-9,34.6+Yf[1]+yuk,0,0,0,.52*r]);
  if(t>204&&r>.02)p.cis.push(['bogum',Yf[0],-9,34.6+Yf[1]+(Ya[1]-Yf[1])*bx+yuk,0,0,0,.52*r]);
  parla(p,t,207,0,1,1.5,18);
  // kendisi de Y olur
  const y=penc(t,336,378,432,486);p.mS=-1.5*y+.30*penc(t,222,240,262,290);p.mKa=p.mKb=-.10*y;p.mUa=p.mUb=.30*y;p.mG*=1-.72*y;p.mB=.12-.25*y;
  p.mI+=.70*penc(t,372,392,414,470);p.mTx=.55*penc(t,276,292,300,322)*sin(t*.11);
  // sevinçle döner
  p.mY+=TAU*gec(t,462,528);p.mUa+=.7*penc(t,452,470,510,540);p.mUb+=.7*penc(t,452,470,510,540);
}

// ---------- ressam: omuz ışığını söndürüp kuyruğunun ucuyla yeniden boyar, ışık ucunda kalır, silkeler, geri koyar ----------
const R={
  mX:[[0,0],[120,1],[150,3],[184,-3],[214,2],[300,1],[360,0],[430,0],[470,4],[500,-4],[530,1],[580,0]],
  mZ:[[0,19],[60,19.5],[120,20],[150,21],[184,20.5],[214,23],[300,23],[360,23],[430,22],[470,25],[500,25],[530,22.5],[600,20.5],[660,19]],
  mA:[[0,0],[120,-.06],[150,.16],[184,-.30],[214,-.06],[270,-.10],[300,.10],[350,.05],[430,0],[470,.30],[500,-.30],[530,.0],[600,0]],
};
function omuz(p,yon){const c=cos(p.mA),s=sin(p.mA),x=yon*5.9,z=3.9;return [p.mX+c*x+s*z,p.mZ+c*z-s*x]}   // yon -1: ekranda sol
function ressam(p,t){
  p.on=1;
  Object.assign(p,yol(t,R));p.mY=.10*sin(t*.05);p.mP=.10+.10*sin(t*.041);
  const bos=penc(t,128,150,214,222),sol=gec(t,216,262),sag=gec(t,284,322),kac=gec(t,356,364)*(1-gec(t,556,566));
  p.mI=.7*(1-gec(t,128,150))+.05*bos+kar(.05,1.15,(sol+sag)/2)*gec(t,214,222);
  p.mI=kar(p.mI,.0,kac);p.mI+=.45*penc(t,558,570,590,640);p.mI=kar(p.mI,.7,gec(t,610,680));
  // uç: palete batar, sol omza fırça darbeleri, sağ omza fırça darbeleri, son dokunuşta ışığı alır
  const [lx,lz]=omuz(p,-1),[rx,rz]=omuz(p,1),dar=(a,b,m)=>penc(t,a,a+8,b-8,b)*m;
  const nok=[[142,-2,8],[170,-14,9],[178,-14.5,6.6],[188,-14,8.5],[204,-15,18]];
  const px=t<204?egri(t,NX):null;
  const f=gec(t,206,222),g=gec(t,266,286),h=gec(t,326,350),son=gec(t,364,392),geri=gec(t,526,554);
  let x=kar(px??-15,lx+2.3*sin((t-216)*.42)*dar(216,266,1),f),z=kar(t<204?egri(t,NZ):18,lz+1.5*sin((t-216)*.84+1)*dar(216,266,1),f);
  x=kar(x,rx+2.3*sin((t-284)*.42)*dar(284,326,1),g);z=kar(z,rz+1.5*sin((t-284)*.84+1)*dar(284,326,1),g);
  // orta nokta: son bir dokunuş
  x=kar(x,p.mX+.5,h);z=kar(z,p.mZ+3.2,h);
  // ışık ucunda kaldı: şaşırıp uzaklaştırır, iki kez silkeler
  const si=penc(t,436,452,496,512),sx=p.mX+12.5+5.5*sin((t-436)*.34)*si,sz=p.mZ-5+4*cos((t-436)*.68)*si;
  x=kar(x,sx,son);z=kar(z,sz,son);x=kar(x,p.mX,geri);z=kar(z,p.mZ+3.4,geri);
  p.mUx=x;p.mUz=34.6+z;p.mUy=-9.5;p.mUk=penc(t,134,164,566,600);p.mUe=egri(t,[[134,.8],[204,.8],[262,.9],[290,-.9],[350,-.9],[392,-.7],[530,-.7]]);
  p.mUi=.75*penc(t,178,186,350,358)+(1.45+.12*sin(t*.4))*penc(t,356,364,556,566);
  parla(p,t,358,p.mX+.5,p.mZ+3.2,1.9,20);parla(p,t,556,p.mX,p.mZ+3.4,2.4,22);
  const sas=penc(t,392,406,424,440);p.mB=.12+.55*sas;p.mUa=.55*sas+.5*penc(t,600,624,646,680);p.mUb=.55*sas+.5*penc(t,600,624,646,680);
  p.mG=.75-.35*penc(t,196,216,340,360)-.3*sas;p.mKa=.12*penc(t,206,222,256,274);p.mKb=.12*penc(t,276,290,318,334);
  p.mY+=.30*sin((t-436)*.34)*si;
}
const NX=[[134,2],[150,-4],[170,-14],[178,-14.5],[188,-14],[204,-15]],NZ=[[134,2],[150,12],[170,10],[178,6.4],[188,8.5],[204,18]];
ressam.tut=['palet'];
module.exports={tamirci,kalem,ressam};
