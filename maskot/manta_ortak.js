// Mantanın el aleti kullanmadan, kendi bedeniyle oynadığı sahnelerin ortak araçları.
// Sahne: (p,t,n) her karede bütün kanalları kendisi kurar. p, temiz() sonrası dinlenme pozudur: simgenin üstünde, y=34.6, mZ=19.
'use strict';
const {sin,cos,PI,abs,min,max}=Math;
const kis=(v,a=0,b=1)=>min(b,max(a,v)), kar=(a,b,u)=>a+(b-a)*u;
function gec(t,a,b){const u=kis((t-a)/(b-a));return u*u*u*(10+u*(-15+6*u))}
const penc=(t,a,b,c,d)=>gec(t,a,b)*(1-gec(t,c,d));                 // a-b açılır, c-d kapanır
// Anahtar karelerden taşmadan geçen yumuşak eğri (PCHIP). [[kare,değer],...]. Aralarda durmaz, tepede durur.
const bellek=new WeakMap();
function egri(t,k){
  let m=bellek.get(k);const n=k.length;
  if(!m){
    const h=[],d=[];for(let i=0;i<n-1;i++){h[i]=k[i+1][0]-k[i][0];d[i]=(k[i+1][1]-k[i][1])/h[i]}
    m=Array(n).fill(0);
    for(let i=1;i<n-1;i++)m[i]=d[i-1]*d[i]<=0?0:3*(h[i-1]+h[i])/((2*h[i]+h[i-1])/d[i-1]+(h[i]+2*h[i-1])/d[i]);
    bellek.set(k,m);
  }
  if(t<=k[0][0])return k[0][1];if(t>=k[n-1][0])return k[n-1][1];
  let i=0;while(t>k[i+1][0])i++;
  const h=k[i+1][0]-k[i][0],s=(t-k[i][0])/h,a=s*s*(3-2*s);
  return k[i][1]*(1-a)+k[i+1][1]*a+h*(s*(1-s)**2*m[i]-s*s*(1-s)*m[i+1]);
}
// Birden çok kanal: yol(t,{mX:[[..]],mZ:[[..]]}) -> {mX,mZ}
function yol(t,k){const o={};for(const a in k)o[a]=egri(t,k[a]);return o}
// Sönen sallantı: i karesinde başlar, ilk yöne g kadar gider
const salla=(t,i,g,sure=16,f=.55)=>t<i?0:g*Math.exp(-(t-i)/sure)*sin((t-i)*f);
// Temelden kalan eşyayı ve Fitil'e ait kanalları siler. tut: korunacak cis adları (ör. ['palet'])
function temiz(p,tut=[]){
  p.cis=(p.cis||[]).filter(c=>tut.includes(c[0]));
  if(!tut.includes(p.ne))Object.assign(p,{ne:'',nX:0,nY:-13,nZ:5,nE:0,nD:0,nK:0,nS:1});
  Object.assign(p,{tcL:'',tcR:'',x:0,y:34.6,ikX:0,ikY:0,ikE:0,ikQ:0,q:0,by:1,lif:0,lifA:0,lifT:0,gg:0,kul:0});
  if('dum' in p)p.dum=[];if('duman' in p)p.duman=-1;if('mar' in p)p.mar=0;
  return p;
}
// Simgeyi kendi ortasından e kadar çevir (saat yönü artı). Programda simge alt kenarının ortasından döner, farkı ikX/ikY kapatır.
function simgeDondur(p,e){p.ikE=e;p.ikX=-16.1*sin(e);p.ikY=16.1*(1-cos(e))}
// Simgenin yüzünde, ortasına göre (u,v) noktası e kadar dönünce p'ye göre nerede: {mX,mZ} cinsinden
function simgeNokta(p,u,v,e=p.ikE){const c=cos(e),s=sin(e);return [u*c+v*s-p.x,18.5+v*c-u*s-p.y]}
// Parlama yıldızı: i karesinde, r boyunda, sure kare
function parla(p,t,i,x,z,r,sure=16){const u=(t-i)/sure;if(u>0&&u<1)p.cis.push(['flas',p.x+x,-14,p.y+z,.3+.4*u,0,0,r*sin(PI*min(1,.15+.85*u))+.001])}
module.exports={kis,kar,gec,penc,egri,yol,salla,temiz,simgeDondur,simgeNokta,parla};
