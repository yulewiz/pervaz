// node maskot/manta_dene.js cikti.json
'use strict';
const fs=require('node:fs'),{createHash}=require('node:crypto'),assert=require('node:assert/strict');
const {temel,mDUR,erisim,sinirlar,nesne,kuyruk,YENI}=require('./manta_hareket');
const {abs,max,hypot,PI}=Math;
console.time('Denetim');
// Değişiklik öncesi node fitil/hareket.js <dosya> <ad> çıktısının ham baytları.
// Aynı kaynağın iki yeni çalıştırmasını birbirine kıyaslamak regresyonu gizler.
const izler={
  fitil:'f1ef91801cfec2f6bca31ad37ad2ba25f3d961a2f0584cd99dcb166e45d9da36',
  pati:'cc8f90721c1eb8e670df37743c3a03648b61e3b7341aa9fe9f1fa7673487bec1',
  pof:'3ae14ba811d02fc2a9bd9120a347c2e288aa0d6baaab0afabcb9a0490adcb0a1',
  pervane:'0d7ac4f5182cba8248ba158063686f162674cf6e788190cf048e81cb24de17b2',
  tuplu:'f4c7aca89175bb561e38a3d6d0ea6786235562834d9145f3db2a9b0160a92b26',
  filiz:'b6d68dffda6a7c41b2d5a1496be26ceab435e50958ea58aadf41c58f92fc539d'
};
function eski(a){
  const b=temel(a);
  assert.equal(createHash('sha256').update(b).digest('hex'),izler[a],a+' çıktısı değişti');
  return b;
}
const H=JSON.parse(fs.readFileSync(process.argv[2]||'cikti.json'));
const R=JSON.parse(eski('fitil'));
const adlar=Object.keys(R).filter(a=>a!=='havada').concat('dalisL','dalisR');
assert.deepEqual(Object.keys(H).sort(),adlar.sort());
const sahne='x y ikX ikY ikE ikQ ikS ikM ik2X ik2Y ik2E ik2Q ik2S on halka dal c0 c1 c2 c3'.split(' ');
const aralik={mG:[0,1.2],mKa:[-.6,.8],mKb:[-.6,.8],mUa:[-1.5,2],mUb:[-1.5,2],
  mTx:[-1.6,1.6],mTz:[-1.6,1.6],mB:[-.3,1],mI:[0,1.4],mZer:[-1,1],mS:[-1.6,1],mUi:[0,1.6],mUe:[-1.6,1.6],
  mP:[-PI,PI],mSu:[-99,45],mHal:[-1,2],mDam:[-1,2]};
for(const k of ['mTut','mTk','mWa','mWb','mVar','mUk'])aralik[k]=[0,1];
const aci=['mA','mY','mF'],kanal=[...Object.keys(mDUR),'q','otur','by'];
const hareket=kanal.filter(k=>!['mTk','mZer','mDam','mHal','mSu','mSuX','mZt','mUx','mUy','mUz','mUe','mUk','otur'].includes(k));
let hata=0,top=0,ek=0,temas=0,uzak=0,uc=0;
// Gövdenin kökü, vatoz.py ile aynı
function kok(p){
  const ca=Math.cos(p.mA),sa=Math.sin(p.mA),cp=Math.cos(p.mP),sp=Math.sin(p.mP),cy=Math.cos(p.mY),sy=Math.sin(p.mY),x=-2.24,z=.096;
  const u=-z*sy,w=-z*cy,v=x*cp+w*sp;return [p.mX+ca*u+sa*v,w*cp-x*sp,p.mZ+ca*v-sa*u];
}
// Serbest kuyruğun ucu simgenin üst kenarından kaç birim yukarıda ya da yanında
function ustte(p){const [x,,z]=kuyruk(p),X=p.x+x-p.ikX,Z=p.y+z-34.6-p.ikY;return max(Z,abs(X)-16.1)}
function sor(ok,mesaj){if(!ok&&++hata<=60)console.error(mesaj)}
function fark(a,b,k){
  let d=a[k]-b[k];
  if(k==='mZ')d+=a.y-b.y;
  if(aci.includes(k))d-=2*PI*Math.round(d/(2*PI));
  return d;
}
// Birim/kare². Sahnenin keskin yön değişiminde yerel mX/mZ bunu ters
// yönde karşılayabildiği için ekranda görünen merkezi ölç.
const sert={
  cik:[11],in:[37],sandvic:[175,292],tutBas:[44],tutSon:[4,49],kutuk:[228],
  trambolin:[85,122,171],kilik:[162,167],pencere:[209,222,230],
  domino:[118,256,306],klasor:[76],klasor2:[48],hesap:[6],sikistir:[222],...Object.fromEntries(Object.entries(YENI).map(([a,f])=>[a,f.sert||[]]))
};
function ivme(a,l){
  for(const k of hareket){
    const konum=k==='mZ'||k==='mX';
    const u=l.map(p=>p[k]+(k==='mX'?p.x:k==='mZ'?p.y:0));
    let once=0;
    for(let i=1;i<u.length-1;i++){
      const v=u[i+1]-2*u[i]+u[i-1],j=abs(v-once);
      const darbe=konum&&sert[a]?.some(t=>abs(i-t)<=5);
      const limit=konum?(darbe?1.55:.68):k==='mF'?.045:k==='mB'&&a==='kirp'?.21:.135;
      const sinir=konum?(darbe?1.16:.50):.16;
      if(k==='mX'&&l[i].mSu===0&&l[i].mZ<-14)continue;  // suyun altında, görünmüyor
      if(abs(v)>limit||(i>1&&j>sinir))sor(false,a+'@'+i+' '+k+' ivme '+v.toFixed(3)+' değişim '+j.toFixed(3));
      once=v;
    }
  }
}
for(const [a,k] of Object.entries(H)){
  const l=k.kare,r=R[a];
  assert.equal(l.length,r?.kare.length??120,a);
  assert.equal(k.dongu,r?.dongu??false,a);
  assert.deepEqual(k.olay,r?.olay??{},a);
  assert.equal(k.siluet,r?.siluet,a);
  assert(k.kadraj.length===3&&k.kadraj.every(v=>Number.isInteger(v)&&v>=0));
  top+=l.length;
  l.forEach((p,i)=>{
    const id=a+'@'+i;
    // Eski kliplerde izinli sahne farkı yok. Dalışa yeni x,y,on verildi.
    const ref=r?r.kare[i]:R.dur.kare.at(-1);
    // Kendi bedeniyle oynadığı sahnelerde simgenin yolu da yenidir: yalnız iki ucu dinlenmede olmalı.
    if(YENI[a]){
      if(!i||i===l.length-1)for(const n of sahne)assert(abs(p[n]-ref[n])<1e-4,id+' '+n);
      if(p.mUk>.5){const [x,y,z]=[p.mUx-p.x,p.mUy,p.mUz-p.y],[u,v,w]=kok(p),d=hypot(x-u,y-v,z-w);uc=max(uc,d);sor(d<21.9,id+' kuyruk ucu '+d.toFixed(1))}
      if(i&&p.on!==l[i-1].on)sor(ustte(p)>1,id+' önü arkası kuyruk simgenin üstündeyken değişti '+ustte(p).toFixed(1));
    } else {
    for(const n of sahne)if(r||!['x','y','on'].includes(n))assert.equal(p[n],ref[n],id+' '+n);
    for(const n of ['vur','bs','bsY','bsE','bsS','bsD','vis'])assert.equal(p[n],ref[n],id+' '+n);
    }
    if(p.mZer!==-1)assert(p.mZer>=0&&['yanma','dogus'].includes(a),id+' zerre');
    if(p.mSu!==-99||p.mDam!==-1||p.mHal!==-1)assert(!r,id+' su');
    if(!r)assert([0,1].includes(p.on)&&p.y>=0&&p.y<=43.4,id+' dalış');
    for(const n of kanal){
      const v=p[n],b=aralik[n];
      if(!Number.isFinite(v)||b&&(v<b[0]||v>b[1]))sor(false,id+' '+n+'='+v);
    }
    if(p.ne)for(const n of ['nX','nY','nZ','nE','nD','nK','nS'])assert(Number.isFinite(p[n]),id+' '+n);
    for(const c of p.cis||[])assert(c.length===8&&c.slice(1).every(Number.isFinite),id+' cis');
    if(p.mTut||p.mWa||p.mWb)assert(nesne(p).ne&&nesne(p).nS>.015,id+' boş tutuş');
    if(p.mTut){
      const d=hypot(...erisim(p));temas++;uzak=max(uzak,d);
      assert(d<=22&&[0,1].includes(p.mTk),id+' kuyruk '+d);
    }
    if(/^(yur|kos)[RL]$/.test(a))assert(p.mG>=.18&&p.mG<=.30&&p.mS>.45,id);
    sinirlar(p).forEach((v,j)=>{if(v>k.kadraj[j]+.001)sor(false,id+' taşma '+j+' '+v)});
  });
  ivme(a,l);
}
assert.equal(top,25495);
assert.equal(H.tekme.olay.vur,119);assert.equal(H.tutSon.olay.vur,4);
assert.equal(H.kod.kare.findIndex(p=>p.mTut===1),267);
assert(H.yanma.kare.at(-1).mVar===0&&H.dogus.kare[206].mZer===1);
// Simge sırt üstünde. Taşıma evresinde alt kenar gövdenin 4.45 birim
// üzerinde kalmalı. Hızlı dönüşlerde akıntının kaymasına pay bırak.
for(const p of H.garson.kare.slice(32,326)){
  assert(abs(p.mZ+p.y+4.45-2.8-p.ikY)<1.4&&p.mP>.95,'garson yükseklik');
  assert(abs(p.mX+p.x-p.ikX)<2.8,'garson merkez');
}
// Saatin ilk hanesinin sol sınırı. Önceki karede yetişmemiş olmalı.
for(const i of [118,119]){
  const p=H.tekme.kare[i],[x,y,z]=kuyruk(p);
  assert(i===118?p.x+x<29:p.x+x>=29&&p.x+x<31&&abs(p.y+z+.07*y-20)<3,'tekme@'+i);
}
console.log(adlar.length,'klip,',top,'kare. 20 sahne kanalı, döngü bayrakları, olaylar ve siluet aynı.');
console.log('Kendi bedeniyle:',Object.keys(YENI).join(', '),'. Kuyruk ucunun en uzak hedefi',uc.toFixed(1));
console.log(temas,'kuyruk tutuşu, en uzak hedef',uzak.toFixed(2),'/ 22 birim.');

// Dikişi zaman ekseninde aç. Bir yolun x'i bitişte bir sonraki
// parçanın başlangıcına eklenir. Tepede selam oynarken +34.6 motorundur.
const baglar=[];
function zincir(...l){for(let i=1;i<l.length;i++)baglar.push([l[i-1],l[i]])}
for(const a of ['kos','yur'])for(const d of 'RL'){
  zincir(a+'Bas'+d,a+d,a+'Dur'+d);
  zincir(a+'Bas'+d,a+'Dur'+d); // sıfır adımlı kısa yol
}
for(const a of ['selam','ritim','trambolin','domino','sohbet','kol','sekme','ampul','ozcekim','kod',
  'misir','kalem','tamirci','ressam','okur','hesap','sikistir','yonetmen','koruma'])zincir('cik',a,'in');
zincir('cik','oturBas','oturur','kalk','in');zincir('oturBas','sevin','selam','selam');
zincir('sevin','in');zincir('uyuBas','uyur','uyan');zincir('tutBas','tutuyor','tutSon');
zincir('cik','muzBas','muzik','muzSon','in');zincir('cik','klasor','klasor2','in');
zincir('cik','kutuk');zincir('cik','toplanti');zincir('koz1','koz2');zincir('yanma','dogus');
for(const [a,k] of Object.entries(H)){
  if(k.dongu){
    zincir(a,a);
    const l=k.kare,delta=l[1].mF-l[0].mF;
    // Faz doğrusal olmak zorunda değil, çevrimin toplamı tam tur olmalı.
    const tur=({muzik:2,ritim:2})[a]||1;
    assert(abs(l.at(-1).mF-tur*2*PI)<.00002&&delta>=0&&l[0].mF>=0,a+' faz');
    for(let i=1;i<l.length;i++)assert(l[i].mF>=l[i-1].mF,a+' ters faz');
    continue;
  }
  // Bağımsız uçlar, tam tur farkı dışında mDUR.
  for(const bas of [true,false]){
    const o=bas?k.kare[0]:k.kare.at(-1);
    if((bas?['uyan','kalk','sevin','tutSon','muzSon','klasor2','koz2','dogus']:
      ['uyuBas','oturBas','tutBas','muzBas','klasor','koz1','yanma']).includes(a)||
      (bas?/^(kos|yur)Dur/:/^(kos|yur)Bas/).test(a))continue;
    for(const n in mDUR)if(n!=='mZt')sor(abs(fark(o,{...mDUR,y:o.y},n))<.00003,a+' '+(bas?'baş':'son')+' '+n);
  }
}
for(const [a,b] of baglar){
  const l=H[a].kare,r=H[b].kare,A=l.at(-1),B=r[0];
  const yol=/^(kos|yur)/.test(a),selam=a==='selam'||b==='selam';
  for(const k of [...hareket,'otur','mZer']){
    let d=fark(B,A,k);
    if(selam&&k==='mZ')d=B.mZ-A.mZ;
    if(yol&&k==='mX')d+=B.x;
    const hiz=(p,q)=>fark(p,q,k)+(yol&&k==='mX'?p.x-q.x:0);
    const v=hiz(A,l.at(-2)),u=hiz(r[1],B);
    const yer=k==='mX'||k==='mZ',esik=yer?.105:k==='otur'?.055:.038;
    // Konum adımı iki taraftaki hızla uyumlu mu? İlk ve son farkı da ölç.
    const hataV=max(abs(d-v),abs(u-d));
    if(hataV>esik||abs(d)>(yer?(yol?2.8:.26):k==='mF'?.32:.12))
      sor(false,a+' → '+b+' '+k+' hızlar '+[v,d,u].map(x=>x.toFixed(4)).join(' / '));
  }
  if(a==='koz1')for(const n of ['ne','nX','nY','nZ','nS','nE','mTk'])assert.equal(A[n],B[n],n);
  ek++;
}
for(const d of [1,-1]){
  const l=H[d===1?'dalisR':'dalisL'].kare;
  const gizli=l.filter(p=>p.mSu===0&&p.mZ<-30);
  assert(gizli.length>=12&&gizli.every(p=>p.mI===0&&p.y===43.4));
  assert((gizli.at(-1).x-gizli[0].x)*d>50);
  assert(l.some(p=>p.mHal===0)&&l.some(p=>p.mDam===0));
  // mSuX yerel bir hedef. Aktif olduğu sürece dünya konumunu denetle.
  for(const p of l)if(p.mHal>=0||p.mDam>=0)
    assert(abs(p.x+p.mSuX-d*(p.mHal>=0?12:88))<.001,'kayan su izi');
  // Motor p.x'i yolun boyuna göre uzatır. İz görünürken yol durmuş olmalı, yoksa uzun yolda kayar.
  l.forEach((p,i)=>assert(!i||!(p.mHal>=0||p.mDam>=0)||abs(p.x-l[i-1].x)<1e-6,'iz görünürken yol yürüyor '+i));
  assert(l.every((p,i)=>!i||(p.x-l[i-1].x)*d>=0));
}
// Marşmelov yalnız kuyruk onu tam tutarken görünür, kalemin çizgisi kuyruk ucunda biter
for(const a of ['koz1','koz2'])H[a].kare.forEach((p,i)=>assert(!(p.mms>.02&&p.ne==='cubuk')||p.mTut>.97,a+'@'+i+' marşmelov havada'));
H.kalem.kare.forEach((p,i)=>{
  const c=(p.cis||[]).filter(x=>x[0]==='cizgi').at(-1);
  if(!c)return;
  const l=c[6]*c[7],e=(H.kalem.kare[i-1].cis||[]).filter(x=>x[0]==='cizgi');
  // çizgi yalnız uzar, bitince kısalmaz
  if(i<222&&e.length===p.cis.filter(x=>x[0]==='cizgi').length)assert(l>e.at(-1)[6]*e.at(-1)[7]-.03,'kalem@'+i+' çizgi kısaldı');
  if(!(i>105&&i<128||i>152&&i<172||i>178&&i<206))return;
  const u=Math.hypot(c[1]+l*Math.sin(c[4])-p.mUx,c[3]+l*Math.cos(c[4])-p.mUz);
  assert(u<.45,'kalem@'+i+' çizgi uçtan '+u.toFixed(2)+' ayrı');
});
assert.equal(hata,0,'Manta denetimi');
console.log(ek,'bağlantı ve döngü dikişi, sınırlar, ivmeler, yaklaşık gövde/kanat/kuyruk kadrajı uygun.');
for(const a of Object.keys(izler).slice(1))eski(a);
console.log('6/6 maskotun JSON baytlarının SHA-256 özeti aynı.');
console.timeEnd('Denetim');
