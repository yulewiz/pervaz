// node maskot/manta_hareket.js cikti.json
// 60 Hz. Zamanlar sıfır tabanlı. Sahne ve olaylar Fitil'in kendi CLI çıktısıdır.
// Geçici dosya yalnız çağıranın çalışma klasöründe, diğer maskotlar ayrı süreçte.
'use strict';
const fs = require('node:fs'), path = require('node:path');
const {execFileSync} = require('node:child_process');
const {sin,cos,PI,abs,min,max,hypot} = Math, TAU = PI*2;
function temel(kim='fitil') {
  const dir=fs.mkdtempSync(path.resolve('.manta-'));
  const file=path.join(dir,'kaynak.json');
  try {
    execFileSync(process.execPath,[path.join(__dirname,'../fitil/hareket.js'),file,kim]);
    return fs.readFileSync(file);
  } finally {
    fs.rmSync(file,{force:true});
    fs.rmdirSync(dir);
  }
}
const mDUR={mX:0,mZ:19,mA:0,mP:.10,mY:0,mF:0,mG:.75,mKa:0,mKb:0,mUa:0,mUb:0,
  mS:0,mB:.12,mTx:0,mTz:0,mI:.7,mTut:0,mTk:0,mWa:0,mWb:0,mZer:-1,mVar:1,
  mSu:-99,mHal:-1,mDam:-1,mSuX:0,
  // kuyruğunun ucu: mUk tutuş, (mUx,mUy,mUz) hedef (p.x,p.y'ye göre değil, dünya), mUe kavis yönü, mUi ucundaki ışık
  mUk:0,mUx:0,mUy:-8,mUz:16,mUe:1,mUi:0,mZt:0};
// Kendi bedeniyle oynadığı sahneler (anahtar, kalem, fırça, kalkan yok)
const {temiz,egri}=require('./manta_ortak.js');
// zerreler dağılır, asılı kalır, sonra siluetini kurar
const DOGUS=[[0,.42],[46,.27],[84,.25],[130,.42],[170,.78],[200,1]];
const YENI={...require('./manta_beden.js'),...require('./manta_sahne.js')};
const kis=(v,a=0,b=1)=>min(b,max(a,v));
const kar=(a,b,u)=>a+(b-a)*u;
function gec(t,a,b) {
  const u=kis((t-a)/(b-a));
  return u*u*u*(10+u*(-15+6*u));
}
const penc=(t,a,b,c,d)=>gec(t,a,b)*gec(t,d,c);
const tepe=(t,i,r,s=r)=>penc(t,i-r,i,i,i+s);
function yay(t,...l) {
  let v=l[1];
  for(let i=2;i<l.length;i+=2) v+=(l[i+1]-l[i-1])*gec(t,l[i-2],l[i]);
  return v;
}
function ekle(p,h,k=1) {for(const n in h) p[n]+=k*h[n]}
function cek(p,h,k=1) {for(const n in h) p[n]=kar(p[n],h[n],k)}
// Dalgayı sol ve sağ kökte ayrı yürüt. Açıkça verilen uç jesti bunun üzerine biner.
function kanat(p,a,b=a) {p.mKa+=a; p.mKb+=b}
function yat(p,a) {p.mA+=a; p.mY+=a*.53; kanat(p,.36*a,-.36*a)}
function balon(p,t,i,x,z,r,omur=42) {
  const u=(t-i)/omur;
  if(u<=0||u>=1)return;
  (p.cis??=[]).push(['kabar',p.x+x+2.3*sin(u*4),-10,p.y+z+13*u,0,0,0,
    r*penc(u,0,.22,.77,1)]);
}

// Faz 0 iki klibin arasındaki örnek. Fitil'de ilk döngü karesi 1/N, sonuncusu 1.
function dongu(ad,p,i,n) {
  const f=TAU*(i+1)/n,s=sin(f),h=sin(2*f),c=1-cos(f);
  p.mF=f;
  if(/^(kos|yur)[RL]$/.test(ad)){
    const d=ad.endsWith('R')?1:-1, hiz=ad.startsWith('kos');
    Object.assign(p,{mA:d*(PI/2+.036*s),mY:d*(.61+.065*h),mP:.22+.04*s,
      mX:d*(4.6+.25*s),mZ:19+(hiz?.38:.68)*s-p.y,mG:hiz?.19:.28,
      mS:(hiz?.81:.56)+.046*s,mI:.8+.055*s,mB:.33+.06*s,
      mTx:d*.26*s,mTz:.13*h});
    p.q=.008*h;
    return;
  }
  switch(ad){
    case 'dur':
      ekle(p,{mZ:1.2*s,mX:.74*h,mA:.085*s+.055*c,mY:.12*h,mP:.052*c,
        mB:.046*h,mI:.09*s,mTx:.22*h,mTz:.24*s});
      p.q=.006*h; break;
    case 'oturur':
      ekle(p,{mZ:-11+.38*s,mA:.085*s,mP:.89+.085*h,mY:.15*s,mG:-.45,
        mUa:-.86+.23*s,mUb:-.86-.23*s,mTx:1.05*h,mTz:.38*c,mI:.07*h});
      kanat(p,-.27+.09*h,-.27-.09*h); break;
    case 'uyur':
      ekle(p,{mZ:-12+.45*s,mA:-.21+.045*s,mY:-.18+.055*h,mP:1.13+.065*s,
        mB:.74-.06*s,mG:-.57,mS:.29+.05*s,mTx:1.12+.2*h,mTz:.47+.1*s,
        mI:-.48+.095*s,mUa:.4+.08*h,mUb:.49+.07*s});
      kanat(p,-.22+.07*s); break;
    case 'tutuyor':
      ekle(p,{mZ:-12.3+.22*h,mP:1.01+.042*h,mG:-.42,mB:.51,mTx:.32*s,
        mA:.048*s,mI:.14+.1*h,mUa:1.21+.15*h,mUb:1.21-.15*h});
      kanat(p,-.34+.11*h,-.34-.11*h); break;
    case 'ritim': case 'muzik': {
      const t=i+1,j=ad==='muzik',w=4*f,v=sin(w),k=penc(t,0,16,224,240);
      p.mF=j?2*f:2*(f-.5*sin(2*f));
      p.mZ-=(1-k)*p.ikY;
      if(j){
        // Simgenin vuruşu keskin, burguya giriş ve çıkış yumuşak.
        const r=kis((t-180)/42);
        p.mZ+=5.5*(sin(PI*r)**2-sin(PI*r)**.8);
      }
      ekle(p,{mA:.19*v,mX:1.6*v,mZ:-1.15*cos(2*w),mY:.36*v,mB:-.17*cos(w),
        mTx:.58*sin(w-.6),mI:.28*cos(2*w),mUa:.85*sin(w-.75),mUb:-.85*sin(w-.75)},k);
      kanat(p,.48*k*v,-.48*k*v);
      if(j){
        p.mY+=TAU*gec(t,178,222);
        p.mS=.63*tepe(t,199,23);
        p.mUb+=.83*penc(t,0,28,94,120);
        p.mUa+=.83*penc(t,120,141,173,192);
      }
      break;
    }
    default: throw Error(ad);
  }
}

// Yol klibinin x'i motorun mesafeye ölçeklediği yol. Görünür iki yayın
// arasında hızın çoğu su altında. Yerel kesit sadece tepeye varınca devreye girer.
function dalis(p,t,d){
  const su=penc(t,3,29,94,119);
  // Görünen iki yayın yatayı gövdenin kendi payında: yol kaç birim olursa
  // olsun sıçrayış aynı, su halkaları da yerinde kalır. Yolun kendisi su altında geçer.
  p.x=100*d*gec(t,60,81);
  p.mX=d*(12*gec(t,0,41)-24*gec(t,60,81)+12*gec(t,87,119));
  p.y=43.4*su; p.on=+(t>=24&&t<98);
  p.mSu=t>=30&&t<=97?0:-99;
  p.mZ=yay(t,0,19,9,16,31,27,56,-35,69,-35,97,29,119,19);
  p.mA=d*yay(t,0,0,10,.72,21,.26,45,PI,76,TAU,96,TAU+.58,119,TAU);
  p.mY=d*(.45*tepe(t,14,14)+.61*tepe(t,34,13)-.57*tepe(t,96,19));
  p.mP=.1+.42*tepe(t,31,13)+.28*tepe(t,95,13);
  p.mS=.91*tepe(t,11,11,15)+.93*penc(t,31,42,79,97);
  p.mG=.75+.44*tepe(t,17,10)-.64*penc(t,30,41,78,91)+.4*tepe(t,94,9);
  p.mF=TAU*(.54*gec(t,0,32)+.46*gec(t,75,119));
  p.mI=(.7+.53*tepe(t,25,14)+.61*tepe(t,97,13))*gec(p.mZ,-2,24);
  kanat(p,.53*tepe(t,87,11)-.45*tepe(t,16,9));
  p.mB+=.67*penc(t,33,42,78,86)-.28*tepe(t,91,10);
  // İki temasın saati birbirinden bağımsız.
  const age=t<75?t-41:t-82;
  if(age>=0&&age<=(t<75?19:26)){
    // Girişte yüzey dünya z=43.4'te sabit. Çıkışta yalnız kuyruktan
    // savrulan damlalar Manta'yla aşağı iner, halka kameraya yapışmaz.
    if(t<75){
      // Yol ölçeklenebilir. İlk temasta halka aynı yerde açılsın, uzun
      // yatay geçişe başlamadan yarıçap ve saydamlık sonuna yaklaşsın.
      p.mHal=age/60+.55*gec(age,5,21);
      p.mDam=age/60+.45*gec(age,5,21);
      p.mSuX=12*d-p.x;
    }else{
      p.mDam=age/60+.37*gec(age,10,26);
      p.mSuX=88*d-p.x;  // yol bitti: p.x=100*d
    }
  }
}

// Hareket cümleleri. a,b,c,d: hazırlan, tut, bırak. Vuruşun öncesi ve
// sonrası ayrı uzunlukta. Kareler doğrudan Fitil zaman çizgisinden.
function oyna(ad,p,t,n){
  const g=(a,b)=>gec(t,a,b),w=(...z)=>penc(t,...z),v=(...z)=>tepe(t,...z),
    seri=(r,...l)=>l.reduce((a,i)=>a+v(i,r),0),
    f=TAU*t/240, s=sin(f),h=sin(2*f),d=ad.endsWith('L')?-1:1;
  if(ad.startsWith('dalis'))return dalis(p,t,d);
  if(/^(kos|yur)/.test(ad)){
    const kos=ad.startsWith('kos'),bas=ad.includes('Bas'),u=t/(n-1);
    const k=bas?g(3,n-7):g(n-7,0),it=bas?v(kos?17:19,11,14):v(12,12,19);
    p.q=.064*it;
    Object.assign(p,{mA:d*(PI/2*k+(bas?-.18*v(7,7):.29*it)),
      mY:d*(.61*k+(bas?.25:-.79)*it),mX:d*(4.6*k+(bas?-1:2.2)*it),
      mZ:19-p.y+(bas?2.3:-1.65)*it,mS:k*(kos?.81:.56),
      mG:.75+.42*it,mI:.7+.37*it,mB:.12+.32*it,
      mTx:d*(bas?-.28:.73)*it,mF:TAU*(bas?u*u:1-(1-u)**2)});
    kanat(p,(bas?-.41:.49)*it+d*.17*it,(bas?-.41:.49)*it-d*.17*it);
    return;
  }
  // Nefes ve çevreye bakış. Çırpışın fazını sonradan vuruşların altında ilerlet.
  ekle(p,{mZ:.72*s-1.65*p.q,mX:.52*h,mA:.052*s+.17*p.eg,mY:.105*h+.17*(p.yon-.12),
    mP:.055*(1-cos(f)),mG:.09*h,mI:.065*s+.28*(p.alev-1),
    mB:.052*h+.29*(1-p.goz),mTx:.19*h,mTz:.21*s});
  const it=(k)=>{kanat(p,-.47*k); p.mG+=.34*k; p.mI+=.24*k; p.mZ-=1.8*k};
  const merak=(k)=>{yat(p,.48*k);p.mB-=.35*abs(k);p.mUa+=.79*k;p.mUb-=.79*k};
  // Tam boy simge: cubuk.rs sb() 46 px / oyun.rs birim() 1.4286 = 32.2.
  // Alt orta dönme noktası, ikM ise merkez. Altı (62-70+12)/1.4286=2.8, üstü 35. TEPE 34.6 oturma çizgisi.
  const alt=2.8+p.ikY+(p.ikM?16.1*(1-(1-p.ikQ)*cos(p.ikE)):0)-p.y;
  const kaldir=k=>{kanat(p,.51*k);p.mUa+=.94*k;p.mUb+=.94*k;p.mP+=.44*k};
  let a,b;
  switch(ad){
    case 'kirp': p.mB+=.86*v(4,4,5); p.mI-=.16*v(5,5,4); break;
    case 'etraf': merak(-w(0,18,58,78)+w(62,84,142,167));p.mZ+=2*v(126,25,38); break;
    case 'selam':
      a=w(4,21,71,92);yat(p,-.23*a);
      p.mUb+=1.03*a+.88*seri(13,29,55);p.mKb+=.31*a+.39*seri(13,34,60);
      p.mKa-=.27*a;p.mTx+=.49*v(58,30);break;
    case 'uyuBas':
      p.mZ-=10*g(28,132);p.mP+=.91*g(41,132);yat(p,-.33*v(69,54,79));
      p.mTx+=.97*g(67,139);p.mI-=.44*g(16,132);p.mG-=.5*g(29,133);p.mB+=.5*g(47,118);break;
    case 'uyan':
      p.mZ+=-12*g(64,20)+3*v(67,24,29);p.mP+=1.05*g(63,16);p.mB+=.55*g(36,11);
      p.mTx+=g(50,12);kanat(p,.68*v(36,20)-.42*v(54,12));
      p.mY+=.27*sin(t*.42)*w(32,46,60,79);p.mI+=.46*v(52,24);break;
    case 'gel': p.mS=.78*v(8,8,18);kaldir(v(16,10,14));it(v(25,8,16));break;
    case 'cik':
      it(v(12,11,13));p.mS=.74*v(20,10,16);p.mP+=.61*v(34,14,17);kanat(p,.49*v(29,10));it(v(38,8,13));break;
    case 'in':
      it(v(12,10));p.mX+=9*v(32,23,26);yat(p,.92*v(23,17)-.54*v(43,16));
      p.mS=.73*v(33,12);kaldir(v(42,9,16));break;
    case 'oturBas': p.mZ-=11*g(4,27);p.mP+=.9*g(2,24);kanat(p,-.38*g(7,25)); break;
    case 'kalk': p.mZ-=11*g(22,1);p.mP+=.9*g(18,1);it(v(10,9));break;
    case 'sevin':
      p.mZ+=-11*g(30,11)+3*v(50,23,36);p.mP+=.9*g(29,10);
      p.mY+=PI*w(20,46,57,91);p.mS=.65*seri(13,34,74);
      it(seri(9,21,45,71,97));p.mI+=.36*v(53,34,57);break;
    case 'bak':
      it(seri(8,13,31,56,273));kaldir(w(53,68,255,277));
      a=w(61,78,254,270);b=-w(104,126,142,166)+w(151,175,192,218);
      merak(b);p.mX+=3.5*b; p.mY+=.26*b;
      cek(p,{mZ:alt-7-.9*cos(2*f),mP:.48+.19*b},a);p.mB+=.34*seri(6,224,241);break;
    case 'kota':
      merak(w(15,39,75,112));it(v(121,14,15));kaldir(w(117,142,287,311));
      // Kart merkezi z=34+ikY, boyu 18. Burun 8 birim önde.
      cek(p,{mA:p.ikE,mX:p.ikX-8*sin(p.ikE),mP:.17,
        mZ:34+p.ikY-9*p.ikS*cos(p.ikE)-7.9-p.y},w(121,137,299,309));
      p.mI+=.42*(1-p.halka);break;
    case 'tekme':
      // Saatin ilk rakamı +29. Vuruşta gövde solda, kuyruk sağa açılır.
      a=v(119,30,41);yat(p,.59*v(84,27)-1.06*a);p.mX-=7.3*a-5.8*v(118,12,10);p.mZ-=5.4*a;
      p.mP+=.35*a;p.mS=.77*v(101,23);it(v(106,14));p.mTx+=.82*v(103,16,13)-.66*v(118,14,16);
      merak(-.6*v(186,26));break;
    case 'sandvic':
      a=w(9,24,132,154);p.mP+=a*.93;kanat(p,.54*a,-.44*a);
      p.mS=.96*v(156,25);p.mY+=TAU*g(164,207);it(v(209,9,20));yat(p,.6*v(272,37));break;
    case 'sus':
      a=w(55,82,204,219);p.mX+=8*a;yat(p,.46*a);p.mUa+=1.64*a;p.mKa+=.54*a;
      p.mB+=.48*(1-p.dal);p.mY-=TAU*g(206,239);p.mS=.85*v(219,15,25);
      merak(-w(251,281,323,368));break;
    case 'tutBas':
      merak(.7*v(21,18));it(v(43,12));p.mS=.72*v(52,9,17);
      a=g(54,76);p.mP+=1.03*a;p.mZ-=12.3*a;p.mUa+=1.11*a;p.mUb+=1.11*a;
      kanat(p,-.31*a);p.mB+=.41*a;break;
    case 'tutSon':
      a=g(17,4);p.mP+=1.01*a;p.mZ-=12.3*a;p.mUa+=1.23*a;p.mUb+=1.23*a;
      kanat(p,-.35*a+.65*v(13,9));p.mY-=TAU*g(6,53);p.mS=.75*v(32,21);
      it(v(54,11,23));merak(.86*v(112,39));break;
    case 'halter':
      a=w(36,64,261,283);kaldir(a);p.mP+=.39*a;
      p.mZ+=.51*p.ikY-3.8*a;kanat(p,.35*v(182,15,40));it(seri(10,109,169,281));
      p.mY+=.19*sin(t*.49)*w(182,208,260,278);merak(-.6*v(343,28));break;
    case 'yapisti':
      kaldir(w(8,28,176,206));p.mP+=.49*seri(16,81,116);
      p.mA+=.037*p.ikX;p.mY+=TAU*g(211,262);p.mS=.68*v(250,21,25);
      it(v(259,10,12));p.mZ-=5*v(315,18,36);merak(v(363,25));break;
    case 'kutuk':
      a=w(10,45,186,208);p.mP+=.95*a;yat(p,a*(.32+.41*sin(t*.102)));
      p.mTx+=a*.63*sin(t*.152);p.mA-=TAU*g(194,234);it(v(232,9,21));merak(.6*v(277,25));break;
    case 'trambolin':
      it(seri(9,27,58,85,122,171));p.mS=.61*seri(10,66,95,132);p.mY+=TAU*g(125,166);
      cek(p,{mG:.07,mP:.05,mKa:0,mKb:0,mI:1.31},v(145,12));p.mUa+=.76*v(188,16);break;
    case 'kilik':
      a=w(6,29,286,311);cek(p,{mZ:16.1+p.ikY,mP:.32,mY:.76,mS:.95,mG:.13,mI:.21},a);
      p.mTx+=a*.89*sin(t*.123);p.mA+=.41*w(163,183,204,232);break;
    case 'pencere':
      // Sağ üst, sağ alt, ikisi birden. Son sıra 0,1,3,2.
      for(const [i,x,z] of [[49,9,24],[86,9,10],[133,0,25],[209,-9,25],[216,9,25],[223,9,10],[230,-9,10]]){
        a=v(i,i<200?16:7,i<200?15:7);b=x<0?-.79:.79;
        cek(p,{mX:x-p.x-8*sin(b),mZ:z-8*cos(b),mA:b,mB:-.23},a);
      }
      p.mY+=1.4*v(144,10,40);p.mS=.58*w(185,200,231,260);merak(-v(279,36));break;
    case 'yanma':
      p.mI+=.31*(p.alev-1);a=seri(7,99,114,129,312,331,350);
      kanat(p,.74*a);p.mUa+=1.22*a;p.mUb+=1.22*a;
      yat(p,1.14*(w(184,207,227,245)-w(227,246,265,286)));
      p.mKb+=.64*w(277,290,371,389);p.mUb+=p.ikE*1.5;
      p.mZ+=3*v(419,25);p.mI=min(1.4,p.mI+.42*v(428,14))*g(438,423);
      p.mZer=t<424?-1:1-.58*g(424,448);p.mVar=g(438,429);break;
    case 'dogus':
      // Fitil'in görünmezken bir karede küçülen gövdesi burada zerrelerin
      // hedefi. Silueti toplarken boyu yavaşça değişsin.
      p.by=1-.45*g(139,204)+.25*g(301,317)+.20*g(322,338);
      p.mZer=t>224?-1:egri(t,DOGUS);p.mVar=g(209,225);
      p.mI=.7*g(143,221)+.47*v(218,13,21)+.08*sin(t*.19)*w(159,178,286,337);
      p.mZ+=4*v(218,14)-3*v(234,11,32);p.mY+=.28*sin(t*.55)*w(265,272,290,303);
      kanat(p,.54*v(341,11),.54*v(354,11));break;
    case 'garson':
      // Leğen gibi açılmış sırt, eğilen tabanın orta noktasının altında.
      a=w(13,31,329,345);
      cek(p,{mX:(p.ikX-p.x)*.84,mZ:alt-4.45,mP:1.02,mY:.11*sin(t*.12),
        mA:p.ikE,mG:.32,mUa:.66-1.6*p.ikE,mUb:.66+1.6*p.ikE},a);
      kanat(p,.29*a);p.mTx-=.63*sin(t*.12)*a;it(seri(9,12,345));break;
    case 'miknatis':
      kaldir(w(10,28,296,324));a=w(65,96,271,301);
      yat(p,a*.32*sin(t*.11));p.mTx+=.84*a*sin(t*.11-1);p.mX-=4*a;
      p.mUa+=.85*seri(12,110,189,220,279);it(v(292,11));merak(v(383,41));break;
    case 'kule':
      kaldir(w(9,25,53,77));it(seri(10,55,81,448));merak(-w(79,118,242,287));
      p.mKa+=.43*w(84,107,224,255);p.mY+=.36*sin(t*.088)*w(121,144,200,229);
      yat(p,1.43*w(330,386,442,480));p.mS=.65*v(453,22);break;
    case 'bumerang':
      kaldir(w(9,30,48,68));p.mA-=1.16*v(73,33,24);
      p.mTx+=-1.3*v(62,15,10)+1.39*v(75,10,18);merak(w(95,117,149,173));
      p.mP+=1.13*v(189,23,33);p.mZ-=9*v(189,23,38);p.mKa+=.75*v(281,19,44);
      p.mUa+=1.8*v(283,24,36);yat(p,-.67*v(290,22,27));it(v(329,14));break;
    case 'semsiye':
      a=w(7,29,354,382);kaldir(a);cek(p,{mZ:alt-6.5,mA:p.ikE},a);
      p.mUb+=.37*sin(t*.136)*a;p.mB+=.53*v(284,23,52);
      yat(p,.49*v(264,19)-.65*v(356,29));it(seri(11,277,420));break;
    case 'gecit':
      a=w(48,71,243,262);p.mP+=a*.69;yat(p,1.27*a);p.mZ-=4*a;
      kanat(p,.62*v(43,19),.67*v(126,18));p.mS=.67*a;
      // 3. simgenin sol kenarı 3*39.2-16.1. Burnu c0'ın tepesinde orada.
      cek(p,{mA:1.46,mX:1.9,mP:.13,mB:.92},v(269,13,11));
      p.mY-=2.4*v(283,14,44);merak(.8*v(355,38));it(v(391,12));break;
    case 'domino':
      it(seri(13,80,118,264,307));p.mKb+=.75*v(117,13,26);p.mUb+=1.51*v(121,14,28);
      merak(w(143,173,217,257));p.mY+=TAU*g(264,304);p.mS=.71*v(285,22);break;
    case 'hapsir':
      p.mB+=.27*sin(.78*t)*w(8,24,49,55)-.27*v(43,23,9)+.76*v(55,5,17);
      yat(p,-.28*v(44,29,10)+.51*v(56,8,22));it(v(55,6,16));
      balon(p,t,55,4,24,2.85,62);p.mP-=.22*v(90,30);break;
    case 'inat':
      p.mTx+=.96*p.fitE;yat(p,.51*(w(0,14,29,44)-w(29,44,56,73)+w(59,78,92,109)));
      p.mUa+=1.49*seri(8,137,148);p.mKa+=.6*seri(9,139,150);merak(-v(195,18));break;
    case 'nobet':
      a=w(43,118,130,146);p.mI-=.32*a;p.mP+=.92*a;p.mZ-=11*a;
      p.mS=.44*a;yat(p,.37*a);it(v(131,9,8));kanat(p,.69*v(139,7,21));merak(.62*v(184,27));break;
    case 'klasor':
      merak(.6*(v(22,10)-v(35,10)));it(v(48,9));
      a=g(51,77);p.mA+=PI*a+PI*g(207,246);p.mZ-=10*a;cek(p,{mZ:15-p.y},g(216,240));p.mS=.58*a+.32*g(216,240);p.mI*=1-.12*a;
      // Bir sağ bir sol, 105 ms arayla fırlayan kâğıtlar.
      p.mTx+=.68*cos(PI*(t-94)/6.3)*w(81,92,179,198);p.mVar=g(241,213);break;
    case 'klasor2':
      p.mVar=g(39,53);p.mS=.87*g(77,37);p.mZ-=9*g(69,42);
      p.mTx+=.89*seri(9,18,31);it(seri(9,47,84,312,334));
      yat(p,.34*v(126,31)-.52*v(191,43));
      p.mY+=TAU*g(228,277);p.mP+=.5*v(259,24);p.mUa+=1.37*v(272,16);break;
    case 'sohbet':
      a=w(39,64,369,390);p.mB+=.29*a*sin(t*.36);
      for(const i of [63,76,101,180,192,222,284,326,345])balon(p,t,i,5,22,1.42,33);
      yat(p,.88*p.tak);p.mTx+=.57*sin(t*.16)*w(130,158,247,285);
      p.mP+=.57*v(406,24,60);p.mZ-=4*v(448,35);kanat(p,.56*v(485,20));break;
    case 'muzBas':
      p.mB+=.68*v(38,24,18);p.mUa+=1.32*v(32,19);p.mUb+=1.32*v(35,19);
      p.mKb+=.56*seri(10,72,94);p.mTx+=.46*seri(10,78,100);break;
    case 'muzSon':
      p.mKa+=.62*v(24,19);p.mUa+=1.4*v(29,18);p.mB-=.31*v(40,14);
      p.mTx+=.93*v(76,16)-.82*v(106,16);p.mI+=.3*seri(12,71,101);break;
    case 'kol':
      yat(p,.092*p.x);p.mP+=.66*w(28,62,275,307);
      p.mTx+=.91*seri(14,100,182,274);it(seri(10,199,231,297,346,414));
      p.mY+=1.65*v(385,36);p.mS=.82*v(417,21);merak(-v(504,48));break;
    case 'sekme':
      p.mKb+=.67*v(69,19);p.mUb+=1.61*v(72,16);merak(-v(121,22)+v(184,29));
      p.mS=.87*w(213,264,310,329);p.mZ-=6*v(287,70);p.mA+=TAU*g(305,352);
      it(v(336,9));p.mB+=.47*v(410,28);p.mUa+=1.38*v(455,18);break;
    case 'ampul':
      p.mI+=.49*w(96,130,149,177)-.51*w(216,250,357,382)+.39*v(390,12,48);
      p.mP-=.31*v(147,38);p.mB+=.51*seri(9,215,227,238);merak(-v(291,49));
      p.mUb+=1.65*v(378,22,16);p.mKb+=.77*v(380,18);it(v(413,10));break;
    case 'ozcekim':
      merak(v(87,33));a=w(109,143,166,181);
      cek(p,{mA:0,mY:0,mP:.08,mG:.1,mI:1.36,mB:-.26,mUa:.38,mUb:.38},a);
      p.mP-=.93*v(183,17,43);p.mZ-=3*v(182,14,46);p.mY+=.71*v(226,42);
      p.mUa+=1.4*v(272,25);break;
    case 'kod':
      a=w(85,109,249,269);p.mP+=a*1.55;p.mZ-=11*a;p.mA+=a*.39*sin(t*.19);
      p.mB+=a*.46*sin(t*.71);p.mTx+=1.29*v(267,13,14);it(v(268,8));
      merak(-v(344,41));p.mP+=.51*v(380,23);p.mS=.7*v(462,46);kanat(p,.67*v(560,13));break;
    case 'misir':
      a=seri(18,108,163);p.mP+=1.44*a;p.mZ-=10*a;p.mUa+=1.4*a;
      p.mB-=.36*a;p.mY+=1.23*v(254,13,27);it(v(243,8));p.mI-=.37*v(300,33);
      p.mP+=.49*v(366,42);merak(.61*v(420,27));break;
    case 'kalem':
      yat(p,-.48*w(39,83,254,289));p.mP+=.33*w(66,100,212,237);
      p.mTx-=.62*v(272,24);p.mS=.73*w(278,298,349,379);p.mY+=TAU*g(295,355);
      p.mZ+=2*v(367,19,34);merak(-.91*v(439,41)+.79*v(508,44));break;
    case 'toplanti':
      a=w(60,84,328,361);yat(p,1.16*a);p.mX+=6*a;p.mZ-=5.5*a;
      p.mB+=.41*a*sin(.33*t);p.mKa+=.46*a*sin(.091*t);p.mUb+=1.25*v(337,20);
      p.mS=.86*w(425,481,601,650);p.mI-=.46*w(432,462,622,658);break;
    case 'tamirci':
      a=w(87,124,242,260);p.mA-=a*.34;p.mB+=a*.48;
      p.mY+=.46*sin(t*.11)*a;
      // Anahtarın çevresindeki yörüngeyi x/y çizer.
      p.mA+=2*TAU*g(255,335);p.mS=.89*w(237,261,321,351);
      it(seri(11,171,258,363));merak(v(444,45));p.mUb+=1.31*v(540,18);break;
    case 'ressam':
      yat(p,-.44*v(184,37)+.31*sin(t*.12)*w(226,238,284,309));
      p.mI-=.52*w(344,370,548,576);p.mKa+=.46*v(403,47);p.mUb+=1.13*v(471,32);
      it(v(500,13));p.mI+=.55*v(577,14,27);p.mB+=.55*v(592,12);break;
    case 'okur':
      a=w(111,144,316,359);p.mA+=.19*sin(t*.112)*a;p.mP+=.62*a;
      p.mUa+=1.37*v(191,16);p.mUb+=1.28*v(211,17);
      a=w(279,374,512,539);p.mP+=1.12*a;p.mG-=.59*a;p.mI-=.34*a;p.mZ-=7*a;
      kanat(p,.63*v(527,12));it(v(540,9));merak(-v(602,29));break;
    case 'hesap':
      yat(p,-.55*v(22,22)+.82*w(35,54,104,134));it(seri(9,33,75,117,236,420));
      p.mKa+=.61*v(181,28);p.mP+=.76*v(307,37);p.mTx-=1.19*v(395,36);
      p.mI+=.45*v(423,18);merak(-v(507,52));break;
    case 'sikistir':
      p.mUa+=1.22*seri(16,50,89,123);p.mUb+=1.26*seri(16,74,112,143);
      p.mP+=1.14*w(175,219,329,376);p.mZ-=11*w(184,223,328,364);
      it(seri(11,223,273,323,394,541));merak(v(470,45));p.mY-=TAU*g(541,578);
      p.mS=.86*w(565,600,657,703);p.mUb+=1.36*v(738,36);break;
    case 'yonetmen':
      p.mTx+=1.06*seri(9,56,87,147,592);p.mB+=.53*seri(9,56,87,147,400);
      p.mI-=.45*p.lif;yat(p,-.58*w(207,265,386,405));
      p.mS=.64*v(383,43);it(v(418,12));merak(v(508,45));p.mUa+=1.11*v(604,32);break;
    case 'koruma':
      a=w(107,144,574,610);p.mX+=a*3.9*sin(t*.051);yat(p,a*.46*sin(t*.051+.7));
      p.mTx+=a*.99*sin(t*.064);it(seri(13,330,349,425));p.mY-=PI*v(548,50,39);
      p.mI+=.54*v(584,19);p.mS=.95*w(664,716,788,835);p.mP+=.94*w(650,709,795,830);
      p.mZ-=12*w(657,724,789,828);break;
    case 'koz1':
      merak(.79*v(71,38));p.mI-=.52*g(81,103);
      p.mP+=.56*w(157,212,286,341);yat(p,.37*v(292,39)-.46*v(332,34));
      kanat(p,.64*v(399,18)-.53*v(417,17));p.mUb+=1.41*v(408,18);
      p.mI*=g(429,405);p.mS=.54*g(456,516);break;
    case 'koz2':
      p.mI=(.81+.075*s)*g(96,111)+.58*v(114,11,27);
      p.mS=.54*g(91,38);p.mP+=.34*v(64,40);p.mB-=.32*v(104,19);
      kanat(p,.46*v(173,18));yat(p,.42*v(214,43)-.33*v(265,36));p.mUa+=1.22*v(378,20);break;
    case 'yildiz':
      merak(.64*v(94,41));a=w(151,194,313,354);
      cek(p,{mA:1.47+p.nE,mX:1.2,mZ:17.2+10*sin(p.nE),mP:.22},a);
      p.mA+=.72*v(351,24)-.48*v(387,27);
      p.mZ+=10*v(404,26,47);p.mI+=.38*p.yil;it(v(460,11));p.mUb+=1.23*v(536,24);break;
    case 'golge':
      p.mUb+=1.35*seri(19,87,128);merak(-v(199,47)+v(289,32));
      yat(p,1.26*w(332,370,407,435)-1.24*w(407,440,496,528));
      p.mS=.7*w(357,382,506,536);p.mP+=1.17*v(553,25,57);p.mZ-=10*v(553,24,67);
      it(v(558,12));merak(.86*v(669,42));break;
    case 'golge2':
      p.mUa+=1.47*seri(18,91,132,173,214);p.mTx+=1.21*sin(t*.17)*w(203,231,331,358);
      yat(p,1.34*w(314,349,390,417)-1.36*w(391,423,491,533));
      p.mY+=TAU*g(466,519);p.mS=.91*v(553,31,73);p.mUb+=1.32*v(703,26);break;
    default: throw Error('Eksik hareket '+ad);
  }
}

// fitil/esya.py TUT. Modelin donus(e,d,k) sırası ve kuyruk kökünün
// vatoz.py içindeki başlangıcı (-.26, 0, .006) ve +.12 merkez kayması.
const tut={
  kol:[9.6,-.2,-4.3],dizustu:[6,1,1.6],kalem:[-2.6,-3,15],
  cubuk:[15.9,0,0],anahtar:[-1.2,-2.2,9],okuc:[0,-1.6,-5.2],
  klaket:[-7.2,-1.4,-3.4],firca:[0,-1.8,14.5],fircaB:[0,-1.8,14.5]
};
// Modelin önce tcL/tcR, sonra ne seçimi. Klaketin ağzı ve fırçanın
// ışığı cis içinde hesaplandığından bu parçalar orada kalmalı.
function nesne(p){
  const ad=(p.mTk?p.tcR:p.tcL)||p.tcL||p.tcR;
  const c=ad&&p.cis?.find(c=>c[0]===ad);
  return c?yerel(p,c):p;
}
function yerel(p,[ne,x,nY,z,nE,nD,nK,nS]){
  return {ne,nX:x-p.x,nY,nZ:z-p.y,nE,nD,nK:ne==='okuc'?0:nK,nS};
}
function hedef(p){
  const o=nesne(p);
  let [x,y,z]=tut[o.ne],{nK:k,nD:d,nE:e,nS:s}=o;
  if(o.ne==='anahtar')s*=.56;
  [y,z]=[y*cos(k)-z*sin(k),y*sin(k)+z*cos(k)];
  [x,y]=[x*cos(d)-y*sin(d),x*sin(d)+y*cos(d)];
  return [o.nX+s*(x*cos(e)+z*sin(e)),(o===p&&!['anahtar','klaket','firca','fircaB','okuc'].includes(o.ne) ? .8 : 1)*o.nY+s*y,o.nZ+s*(z*cos(e)-x*sin(e))];
}
// Dönüş sırası M0, -mY, mP, mA. Yerel eksenler burun, sol, sırt.
function eksen(p){
  const ca=cos(p.mA),sa=sin(p.mA),cp=cos(p.mP),sp=sin(p.mP),cy=cos(p.mY),sy=sin(p.mY);
  return (x,y,z)=>{
    const u=-y*cy-z*sy,w=y*sy-z*cy,v=x*cp+w*sp;
    return [p.mX+(ca*u+sa*v)*(1+.8*p.q)*p.by,
      (w*cp-x*sp)*(1+.3*p.q)*p.by,p.mZ+(ca*v-sa*u)*(1-p.q)*p.by];
  };
}
function kok(p){return eksen(p)(-2.24,0,.096)}
function erisim(p){
  const h=hedef(p),o=kok(p);
  return h.map((x,i)=>x-o[i]);
}
// cis dünya koordinatında. Tek bir yerel hesap için geçici olarak
// ne'ye taşı. geri() sonunda cis ve tcL/tcR'yi yeniden kurar.
function al(p,tip){
  const i=p.cis?.findIndex(c=>tip.includes(c[0]));
  if(i==null||i<0)return;
  const [c]=p.cis.splice(i,1);
  if(c[0]==='okuc')p.okAralik=c[6];
  if(p.ne)p.cis.push([p.ne,p.x+p.nX,p.nY,p.y+p.nZ,p.nE,p.nD,p.nK,p.nS]);
  Object.assign(p,yerel(p,c));p.tcL=p.tcR='';
}
function imza(p,t){
  // Kalemin tabanı uç. Y'nin iki kolu ve aşağı inen sapı.
  const w=penc(t,106,122,206,225),r=gec(t,238,209);
  const ciz=(i,j,x,z,u,v)=>{
    const a=gec(t,i,j),l=hypot(u-x,v-z);
    if(a*r>.002)(p.cis??=[]).push(['cizgi',x,-9,34.6+z,Math.atan2(u-x,v-z),0,l*a/.47,.47*r]);
    return [kar(x,u,a),kar(z,v,a)];
  };
  const sol=ciz(122,145,4,12,10,6),sag=ciz(145,166,10,6,16,12),sap=ciz(183,206,10,6,10,0);
  const [x,z]=t<145?sol:t<166?sag:t<183?[16-6*gec(t,166,183),12-6*gec(t,166,183)]:sap;
  cek(p,{nX:x,nZ:z,nY:-9+3*tepe(t,174,8),nE:-.32+.15*sin(t*.09)},w);
  p.nX-=p.x*gec(t,279,295);p.nZ-=(p.y-34.6)*gec(t,279,295);
}
function esya(ad,p,t){
  const w=(...l)=>penc(t,...l),g=(a,b)=>gec(t,a,b);
  function kuyruk(k,sag=0){p.mTut=k;p.mTk=k>0?sag:0}
  function kanatlar(k){p.mWa=p.mWb=k}
  switch(ad){
    case 'koz1': case 'koz2':
      {
        // Sopa yok: marşmelov kuyruğunun ucunda belirir, uç ateşe kıvrılır. Dönüşte aynı yoldan geri gelir.
        const k=ad==='koz1'?g(188,218):g(254,224),a=ad==='koz1'?1:g(256,226);
        kuyruk(ad==='koz1'?g(184,198):g(262,250),1);
        p.mX+=8.5*k;
        if(ad==='koz1'&&t<184||ad==='koz2'&&t>261){p.ne='';p.mTut=0;break}
        const e1=ad==='koz1'?-.36:t>224?-.57:p.nE,x1=ad==='koz1'?8.5:t>224?8.6:p.nX,z1=ad==='koz1'?(t<340?8.5:p.nZ):t>224?9.5:p.nZ;
        const L=15.9,u0=p.mX+4,v0=p.mZ-21,e0=1.15;
        const u=kar(u0,x1+L*cos(e1),k),v=kar(v0,z1-L*sin(e1),k)-3.5*sin(PI*k),e=kar(e0,e1,k);
        if(k<1)Object.assign(p,{ne:'cubuk',nX:u-L*cos(e),nZ:v+L*sin(e),nE:e,nD:0,nK:0,nY:kar(-7,p.nY,k)});
        p.nS=1;p.mms=(p.mms||1)*(ad==='koz1'?g(197,211):g(249,233));p.nY+=4*k;
      }break;
    case 'yildiz':p.mWb=w(167,193,300,330);break;
    case 'sohbet':{
      kanatlar(w(134,151,264,278));p.nZ+=5*p.mWa;p.nY+=3*p.mWa;
      // Başlıktan ayrılan mikrofonun ölçüsü ve dönüş merkezi de
      // vatoz.basi ile aynı. Gövde savrulurken o bir an yerinde kalır.
      const c=p.cis?.find(x=>x[0]==='mikrofon');
      if(c){
        const h=w(386,411,475,485),e=c[4]+.24*g(477,485);
        c[7]=.36;c[4]=e;c[6]=.62;
        c[1]=.31-14*.36*sin(e)*cos(.62);
        c[2]=1.4;c[3]=54.3+.85*(c[3]-36.5)+1.8*g(477,485);
        c[3]+=h*.4*sin(t*.16);
      }
      break;
    }
    case 'kol':
      kanatlar(w(20,41,322,348)+w(449,472,557,576));p.nZ+=4*p.mWa;p.nY+=4*p.mWa;
      kuyruk(w(249,271,281,295),1);p.mWb*=1-p.mTut;break;
    case 'ozcekim':p.mWb=.75*w(31,53,307,363);p.nY+=3*p.mWb;break;
    case 'kod':
      kanatlar(w(46,70,531,570));p.nY+=4*p.mWa;
      kuyruk(w(249,267,279,301),1);p.mWb*=1-p.mTut;break;
    case 'okur':kanatlar(w(109,132,638,664));p.nY+=3*p.mWa;
      p.nZ+=p.mWa*(4+6*w(300,353,523,541));break;
    case 'misir':
      p.mWa=w(41,55,225,244)+w(387,411,422,435);p.nY+=3*p.mWa;
      for(const c of p.cis||[]){
        const u=t<190?g(t<130?96:151,t<130?110:165):g(294,321);
        if(t<190||t>294){
          c[1]=kar(c[1],p.x+p.mX+7*sin(p.mA)*cos(p.mP),u)+1.1*sin(TAU*u);
          c[3]=kar(c[3],p.y+p.mZ+7*cos(p.mA)*cos(p.mP),u)+1.8*sin(PI*u);
        }
      }break;
    case 'kalem':if(p.ne){imza(p,t);kuyruk(w(20,39,343,357))}break;
    case 'klasor2':
      if(p.ne){const k=g(251,213);p.nZ+=k*(p.mZ-14.5);p.nY+=8*k;p.nE+=k*p.mA}
      kanatlar(w(185,218,251,272));break;
    case 'tamirci':
      al(p,['anahtar']);kuyruk(w(12,36,514,544));
      p.mX+=4.7*tepe(t,19,18,18)+2.9*tepe(t,535,15,14);break;
    case 'ressam':
      al(p,['firca','fircaB']);kuyruk(w(134,153,600,642));
      if(p.ne.startsWith('firca')){
        // Fırçanın başlangıcı kılların ucu, omuz hizasına indir.
        const k=w(206,235,287,317)+w(326,341,367,389)+w(532,552,577,592);
        p.nZ-=k*10;p.nY+=k*5;p.nX+=3*k;
      }break;
    case 'hesap':if(t>=300&&t<=485)al(p,['okuc']);kuyruk(w(350,376,437,463),1);break;
    case 'yonetmen':p.mX+=1.65*tepe(t,547,24,17);al(p,['klaket']);kuyruk(w(28,47,191,224)+w(542,573,607,638));break;
    case 'koruma':al(p,['kalkan']);p.mWa=w(95,110,800,825);p.mWb=w(648,687,798,820);break;
  }
  // Yakında gövde de tutuşa doğru süzülür. Sabit anahtarın ve klaket
  // menteşesinin ekran koordinatını koru. Derinlik tek başına yetmiyorsa
  // aleti biraz öne çek. Son denetim süzme ve dikişlerden SONRA yapılır.
  if(p.mTut){
    let [x,y,z]=erisim(p);
    const k=kis((hypot(x,y,z)-15)/10)*gec(p.mTut,0,.82);
    p.mX+=.48*k*x;p.mZ+=.41*k*z;
    p.nY-=.28*k*y;
    if(ad==='yonetmen')for(const c of p.cis)if(c[0]==='klkol')c[2]-=.28*k*y;
  }
}

// İki kutup, her biri üç kare grup gecikmesi. Yoldaki sabit hız bir
// sapma yaratmasın diye döngüde yatay göçü çıkar. Dört tur ısınır.
function iz(l,dongu){
  const n=l.length,son=l[n-1];
  function gecikme(fn,oran,adim=0) {
    let a=fn(l[0]),b=a;
    const c=[];
    for(let j=dongu?-4*n:0;j<n;j++){
      const q=fn(l[(j+4*n)%n])+Math.floor(j/n)*adim;
      a+=oran*(q-a);b+=oran*(a-b);
      if(j>=0)c.push(b-q);
    }
    return c;
  }
  const x=gecikme(p=>p.x+p.mX,.25,dongu?son.x:0),z=gecikme(p=>p.mZ+p.y,.25),
    a=gecikme(p=>p.mA,.25),ka=gecikme(p=>p.mKa,.34),kb=gecikme(p=>p.mKb,.34);
  l.forEach((p,i)=>{
    const u=cos(p.mA)*x[i]-sin(p.mA)*z[i];
    p.mTx-=.84*Math.tanh((u+ (dongu?6*son.x/n*cos(p.mA):0))/13-1.14*a[i]);
    p.mTz+=.44*Math.tanh(z[i]/11);
    p.mUa+=.78*(p.mKa+ka[i]);p.mUb+=.78*(p.mKb+kb[i]);
  });
}
const sinir={mG:[0,1.2],mKa:[-.6,.8],mKb:[-.6,.8],mUa:[-1.5,2],mUb:[-1.5,2],
  mTx:[-1.6,1.6],mTz:[-1.6,1.6],mI:[0,1.4],mB:[-.3,1],mS:[-1.6,1],mUk:[0,1],mUi:[0,1.6],mUe:[-1.6,1.6]};
const surekli=Object.keys(mDUR).filter(k=>!['mSu','mSuX','mDam','mHal','mZer','mTk','mZt'].includes(k));
function suz(l){
  // Simetrik çekirdek: vuruşun karesini ötelemez. Sahne koordinatının
  // keskin köşelerini gövdenin yerel payında karşıla.
  for(const k of [...surekli,'q']){
    if(['mF','mWa','mWb','mTut','mVar'].includes(k))continue;
    const s=k==='mX'?'x':k==='mZ'?'y':null;
    const a=l.map(p=>p[k]+(s?p[s]:0));
    const r=s?4:3;
    l.forEach((p,i)=>{
      let toplam=0;
      for(let j=-r;j<=r;j++)toplam+=(r+1-abs(j))*a[kis(i+j,0,l.length-1)];
      p[k]=toplam/(r+1)**2-(s?p[s]:0);
    });
  }
}
const once={uyan:'uyur',sevin:'oturur',kalk:'oturur',tutSon:'tutuyor',muzSon:'muzik'};
const sonra={uyuBas:'uyur',oturBas:'oturur',tutBas:'tutuyor',muzBas:'muzik'};
for(const a of ['kos','yur'])for(const d of 'RL'){
  once[a+'Dur'+d]=a+d;sonra[a+'Bas'+d]=a+d;
}
const gecis={
  klasor:{...mDUR,mVar:0,mZ:21,mI:0,mS:.91},
  klasor2:{...mDUR,mVar:0,mZ:12,mI:0,mS:.91},
  koz1:{...mDUR,mI:0,mS:.54,mX:10.5,mTut:1,mTk:1,mZ:17,mP:.43},
  yanma:{...mDUR,mI:0,mVar:0,mZer:.42}
};
gecis.koz2=gecis.koz1;gecis.dogus=gecis.yanma;
const acilar=['mF','mY','mA'];
function bagla(H,ad,l){
  // Uzatılan komşu döngü örneklerine C2 ağırlıkla geç. Fazı ve tam
  // dönüşleri açarak karıştır, son karede geriye sarma olmasın.
  for(const bas of [true,false]){
    const a=(bas?once:sonra)[ad],loop=a&&H[a].kare;
    const sabit=(bas?['klasor2','koz2','dogus']:['klasor','koz1','yanma']).includes(ad)?gecis[ad]:mDUR;
    const m=min((l.length-1)/2,ad==='tutSon'&&bas?6:ad==='hesap'&&bas?5:loop?14:12);

    for(let j=0;j<m;j++){
      const p=bas?l[j]:l.at(-1-j);
      const o=loop?(bas?loop[j]:loop.at(-1-j)):sabit;
      for(const k of [...surekli,'q']){
        let b=o[k]??0;
        if(acilar.includes(k)){
          const don=bas?0:Math.round(l.at(-1)[k]/TAU);
          if(loop&&k==='mF')b+=(don-(bas?0:Math.round(loop.at(-1).mF/TAU)))*TAU;
          else if(loop&&k==='mY'&&!bas)b+=(don-Math.round(loop.at(-1).mY/TAU))*TAU;
          else b+=don*TAU;
        }
        // Kalkış ve frenin y kanalında adım süzülerek kaybolur.
        if(loop&&k==='mZ'&&/^(kos|yur|muz)/.test(ad))b+=o.y-p.y;
        if(ad==='klasor'&&!bas&&k==='mZ')b=15-p.y;
        p[k]=kar(p[k],b,gec(j,m,0));
      }
    }
  }
}

// vatoz.py kanat ve kuyruk eğrilerinin seyrek örnekleri. Kamera
// dikeyde 4 derece eğik. Kenar payı kalınlık ve örnekler arası için.
function kuyruk(p,nokta){
  const D=eksen(p),g=.35+.65*min(1,p.mG/.75);
  let x=-2.24,y=0,z=.096,uc;
  for(let i=1;i<=47;i++){
    const u=i/47,a=p.mTx*u**1.1,b=p.mTz*u**1.1;
    x-=22.4/47*cos(a)*cos(b);y+=22.4/47*sin(a);z+=22.4/47*sin(b)*cos(a);
    uc=D(x,y+g*.48*sin(p.mF-3*u+.6)*u**1.2,z+g*1.36*sin(p.mF+1.9-2.6*u)*u**1.5-.8*u*u);
    if(nokta)nokta(uc,.58+.94*(1-u)**2);
  }
  return uc;
}
// vatoz.py kuyruk_n içindeki hedefe giden yolun aynısı
function ucyol(p,nokta){
  const D=eksen(p),O=D(0,0,0),B=[D(1,0,0),D(0,1,0),D(0,0,1)].map(v=>v.map((a,i)=>a-O[i]));
  const w=[p.mUx-p.x,p.mUy,p.mUz-p.y].map((v,i)=>v-O[i]),h0=B.map(b=>b.reduce((s,v,i)=>s+v*w[i],0)/b.reduce((s,v)=>s+v*v,0));
  const a=[-2.24,0,.096],d=h0.map((v,i)=>v-a[i]),l=hypot(...d)+1e-6,L=min(l,21.73),h=d.map((v,i)=>a[i]+v*L/l);
  const bol=.55*Math.sqrt(max(0,22.4**2-L*L)),m=hypot(d[0],d[1])+1e-6,yan=[-d[1]/m*p.mUe-.5,d[0]/m*p.mUe,0];
  const c1=a.map((v,i)=>v+(i?0:-6.72)+yan[i]*bol*.5),c2=h.map((v,i)=>v-d[i]/l*L*.22+yan[i]*bol*.8);
  for(let i=1;i<=16;i++){const t=i/16,s=1-t;nokta(D(...a.map((v,k)=>s**3*v+3*t*s*s*c1[k]+3*t*t*s*c2[k]+t**3*h[k])),1.1)}
  return l;
}
function sinirlar(p){
  let x=0,z=-Infinity,alt=Infinity;
  function nokta([u,y,h],r){
    if(h+r<p.mSu)return;
    const v=20+(h-20)*.99756+y*.06976;
    x=max(x,abs(u)+r);z=max(z,v+r);alt=min(alt,v-r);
  }
  if(p.mHal>=0&&p.mHal<.9){
    const r=3+17*(1-Math.exp(-3.4*p.mHal));
    x=max(x,abs(p.mSuX)+r+.38);
  }
  if(p.mVar>.01){
    const D=eksen(p);
    nokta(D(0,0,0),8.3);
    for(const d of [1,-1]){
      nokta(D(11,d*2.5,-.9),1.3);
      const [k,b]=d>0?[p.mKa,p.mUa]:[p.mKb,p.mUb];
      let y=0,h=0;
      for(let i=1;i<=20;i++){
        const s=(i-.5)/20,g=.5-.5*cos(PI*min(1,s/.22));
        const a=g*(.1+p.mG*((.26+.54*s)*sin(p.mF-1.25*s)+.13*s*sin(2*p.mF-1.9*s+.5))+
          k*(.35+.65*s)+b*kis((s-.45)/.55)**1.5);
        y+=.928*cos(a);h+=.928*sin(a);
        const v=i/20,t=-9.92*p.mS*v**1.5,u=d*y*(1-.22*p.mS*v);
        const on=8.8-5.3*v-8.55*v**5,arka=-6.88+6.8*sin(v*PI)-1.2*v*(1-v)+1.84*v;
        const pay=1.4+1.3*(1-v);
        nokta(D(on+t,u,h),pay);nokta(D(arka+t,u,h),pay);
      }
    }
    if(p.mUk>.02)ucyol(p,nokta);
    if(p.mUk<.98)kuyruk(p,nokta);
    if(p.mTut)nokta(hedef(p),1.3);
  }
  return [x-23,z-45,-5-alt];
}
// Çalışma sırasında yerel hesaplanan parçayı dünya koordinatlarına döndür.
function geri(p,ad){
  if(!p.ne||!['anahtar','klaket','firca','fircaB','okuc','kalkan'].includes(p.ne))return;
  const c=[p.ne,p.x+p.nX,p.nY,p.y+p.nZ,p.nE,p.nD,p.nK,p.nS];
  if(p.ne==='okuc'){c[6]=p.okAralik;delete p.okAralik}
  p.tcL=p.tcR=p.ne;
  (p.cis??=[]).unshift(c);
  const i=ad==='ressam'?p.cis.findIndex(x=>x[0]==='palet'):-1;
  if(i>=0)Object.assign(p,yerel(p,p.cis.splice(i,1)[0]));
  else Object.assign(p,{ne:'',nX:0,nY:-13,nZ:5,nE:0,nD:0,nK:0,nS:1});
}
function bitir(k,ad){
  const pad=[...k.kadraj,0].slice(0,3);
  for(const p of k.kare){
    if(p.mTut){
      // Serbest uçta model, yayın yönünü mTx işaretinden seçiyor.
      // Tutuş boyunca dal değiştirme. Gevşeyince doğal iz geri gelir.
      if(!['anahtar','firca','fircaB','cubuk'].includes(p.ne)){
        const d=p.mTk?-1:1;
        p.mTx=kar(p.mTx,d*.26+.13*p.mTx,gec(p.mTut,0,.95));
      }
      const [x,y,z]=erisim(p),r=hypot(x,y,z);
      // Erişimin son 2 biriminde yumuşak sınır. Eşya ekrandaki yerini korur.
      if(r>19){
        const w=(1-(19+2*Math.tanh((r-19)/2))/r)*gec(p.mTut,0,.56);
        p.mX+=x*w;p.mZ+=z*w;p.nY-=y*w;
        if(p.ne==='klaket')for(const c of p.cis)if(c[0]==='klkol')c[2]-=y*w;
        // Kısmi tutuşun ilk/son karelerinde bile 22'yi geçme.
        const [u,v,h]=erisim(p),fazla=hypot(u,v,h)-21.8;
        if(fazla>0){
          const pay=fazla/(fazla+21.8);
          p.mX+=pay*u;p.mZ+=pay*h;p.nY-=pay*v;
          if(p.ne==='klaket')for(const c of p.cis)if(c[0]==='klkol')c[2]-=pay*v;
        }
      }
    }
    for(const [a,r] of Object.entries(sinir))p[a]=kis(p[a],...r);
    geri(p,ad);
    for(const a in p)if(typeof p[a]==='number'){
      if(!Number.isFinite(p[a]))throw Error(a);
      p[a]=Math.round(p[a]*1e5)/1e5;
    }
    sinirlar(p).forEach((v,i)=>pad[i]=max(pad[i],Math.ceil(v)));
  }
  if(ad==='ozcekim')pad[2]+=5;  // parıltının alt ışınları
  k.kadraj=pad;
}
function uret(){
  const H=JSON.parse(temel());
  delete H.havada;
  for(const d of 'RL')H['dalis'+d]={kare:Array.from({length:120},()=>({...H.dur.kare.at(-1),q:0})),
    dongu:false,kadraj:[0,0,0],olay:{}};
  for(const [ad,k] of Object.entries(H)){
    const l=k.kare,n=l.length;
    l.forEach((p,i)=>{
      Object.assign(p,mDUR);
      if(/^(yanma|dogus)$/.test(ad))Object.assign(p,{duman:-1,toz:-1,silk:-1,kul:0,dum:[],mZt:(ad==='yanma'?i-n:i)/60});  // külü değil, ışık zerreleri var
      if(k.dongu)dongu(ad,p,i,n);
      else if(YENI[ad]){temiz(p,YENI[ad].tut);YENI[ad](p,i,n)}
      else {oyna(ad,p,i,n);esya(ad,p,i)}
    });
    if(!k.dongu&&!/^(dalis|kos|yur)/.test(ad)){
      // Faz hızı itişte artar, süzülüşte düşer. Kısa jestler geniş
      // kanat turuna zorlanmaz. Uçlar faz sıfıra yumuşakça döner.
      const tur=Math.round(n/213);
      let f=0;
      for(const p of l){f+=.45+p.mG**2+.48*abs(p.mKa+p.mKb);p.mF=f}
      l.forEach((p,i)=>p.mF=tur?TAU*tur*p.mF/f:.5*n/110*sin(PI*i/(n-1))**2);
      suz(l);
    }
    iz(l,k.dongu);
    if(ad==='dur'||ad==='ritim'){
      // İki yönde komşusu mDUR olan döngülerin süzgeç sapmasını sıfırla.
      for(const k of ['mTx','mTz','mUa','mUb']){const d=l.at(-1)[k];for(const p of l)p[k]-=d}
    }
  }
  for(const [ad,k] of Object.entries(H)){
    if(!k.dongu)bagla(H,ad,k.kare);
    if(ad==='kirp')k.kare.forEach((p,t)=>p.mB=.12+.85*sin(PI*t/9)**2);
    bitir(k,ad);
  }
  // Marşmelovun derinliği iki klibin dikişinde aynı olsun
  const l=H.koz1.kare,d=H.koz2.kare[0].nY-l.at(-1).nY;
  for(let j=0;j<20;j++){const p=l.at(-1-j);p.nY=Math.round((p.nY+d*gec(j,20,0))*1e5)/1e5}
  return H;
}
module.exports={temel,mDUR,erisim,sinirlar,nesne,kuyruk,uret,YENI};
if(require.main===module){
  const H=uret();
  fs.writeFileSync(process.argv[2]||'cikti.json',JSON.stringify(H));
  console.log(Object.keys(H).length,'klip,',Object.values(H).reduce((n,k)=>n+k.kare.length,0),'kare');
}
