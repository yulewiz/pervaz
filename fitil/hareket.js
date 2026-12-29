// Fitil'in ve öbür maskotların hareketleri. node hareket.js cikti.json [maskot]
// Saniyede 60 kare. Uzunluk birimi modelin birimi (boyu 31). Her klip sakin duruşta başlar ve biter,
// koşu ve yürüyüş ise birbirine karesi karesine bağlanan üç parçadır: başla, döngü, dur.
const fs = require('fs'), PI = Math.PI, sin = Math.sin, cos = Math.cos;
// maskotun kendi ölçüleri: ağzının ve yüzünün yüksekliği, tepesinin Fitil'inkinden farkı, ışığı sönünce dumanın çıktığı yerler, kanadı var mı, karesi hangi harekette iki yana genişler
const KIM = process.argv[3] || 'fitil', OLCU = { fitil: { ag: 9.6, yuz: 14.5, ust: 0, isk: [.8, 31.5], dum: [[.5, 27], [0, 27], [.5, 27]] }, pervane: { arka: 28, in: 1, cok: .30, kb: 1.28, usta: -.5, okx: 7, tutus: 1.15, ag: 16.5, yuz: 19.6, ust: 3.2, isk: [9.7, 25], yisk: [-9.7, 25], dum: [[-9.6, 28], [9.6, 28], [-9.2, 28]], kanat: 1, genis: { gecit: 2, kule: 6, bumerang: 3, inat: 2, tekme: 3, tutSon: 3, domino: 3, sandvic: 3 } },
  tuplu: { cek: [11, -9], arka: 33, in: 0, usta: -2.5, okx: 6.5, tutus: 1.1, ag: 19.2, yuz: 20.4, ust: 6, isk: [11.5, 33.9], ekran: 1, dum: [[-3, 31], [4, 31], [-1, 31]], genis: { sandvic: 7, kota: 1, tutSon: 7, halter: 1, kutuk: 3, trambolin: 5, pencere: 1, miknatis: 1, kule: 5, bumerang: 2, gecit: 2, domino: 7, inat: 1, tekme: 1 }, uzun: { koruma: 9, sandvic: 7, tutSon: 1, domino: 1, muzBas: 5, muzSon: 5 } },
  pati: { cek: [9, -9], ort: [-19.2, 22.2], in: 2, usta: 0, okx: 6, tutus: 1, firca: 6, ag: 15.0, yuz: 18.2, ust: 3, isk: [16.6, 24.6], yisk: [-19.2, 22.2], dum: [[16.6, 27], [17, 28], [16, 27]], kuyruk: 1, genis: { yonetmen: 3, ressam: 5, kosDurL: 5, tekme: 8, halter: 3, yapisti: 5, tutuyor: 2, tutBas: 2, tutSon: 3, garson: 3, kule: 5, bumerang: 5, gecit: 3, hapsir: 5, domino: 1, kosBasR: 2, kosBasL: 2, kosDurR: 1, nobet: 2, inat: 1, sandvic: 3, kutuk: 3 } },
  filiz: { klaket: .82, kalkan: .82, okx: 3.5, tutus: .9, kitap: { nZ: 2.2 }, kitapS: .76, ag: 9.9, yuz: 12.4, ust: 3, isk: [6.2, 28.7], dum: [[2.6, 31], [3, 32], [2.4, 31]], cicek: 1, genis: { kule: 7, bumerang: 5, sandvic: 4, tutSon: 5, halter: 2, domino: 4, trambolin: 1, gecit: 2, yapisti: 1, pencere: 1, garson: 1, inat: 2 }, uzun: { sandvic: 4 } },
  pof: { uzun: { koruma: 4 }, kle: -.75, kx: 2.6, cek: [11, 3], klaket: .84, acik: .6, in: 3, cok: .31, kb: 1.3, okx: 6.5, tutus: 1.1, ag: 14.0, yuz: 16.0, ust: 1, isk: [.1, 7.2], dum: [[-6, 24], [6, 22], [-1, 26]], kizgin: { inat: 1, tekme: .8, sus: .45, kutuk: .6 }, genis: { ressam: 4, bak: 2, kota: 4, tekme: 1, cik: 2, in: 2, sevin: 1, sandvic: 2, sus: 2, tutBas: 2, tutSon: 3, halter: 4, yapisti: 3, kutuk: 4, trambolin: 3, kilik: 3, pencere: 4, garson: 4, miknatis: 3, kule: 8, bumerang: 5, gecit: 6, domino: 3, inat: 4, uyan: 1, gel: 3, muzBas: 2, muzSon: 2, ampul: 4 } } }[KIM];
if (!OLCU) throw new Error('bilinmeyen maskot: ' + KIM);
const DUR = { x: 0, y: 0, yon: .12, eg: 0, bk: 0, q: 0, bakX: 0, bakY: 0, goz: 1, gul: 0, ag: 0, sag: .3, sol: .3, sagU: 1, solU: 1, sagO: 0, solO: 0, aX: 0, aY: 0, aE: 0, bX: 0, bY: 0, bE: 0, fit: .14, alev: 1, dik: 1, otur: 0, tak: 0,
  // yanınca: gövdesi var mı, boyu, kül yığını, külün üstündeki iki gözü (açıklık, yükseklik), alevin fitilden kopması, fitilin inadı
  var: 1, by: 1, ic: 0, kul: 0, kafa: 0, g1: 0, g2: 0, g1y: 0, g2y: 0, alX: 0, alY: 0, fitE: 0, yigin: 0,
  // başlayalı kaç saniye oldu (-1: yok): patlama, elden çıkan duman, silkelenme, yağan kül, üstüne dökülen kül
  toz: -1, duman: -1, silk: -1, yag: -1, dok: -1,
  // sahne: tuttuğu şey (yer, açı, ezilme, boy, dönme merkezi), ikinci şey, halkanın doluluğu, ses dalgası, Başlat'ın dört camı, öndelik
  ikX: 0, ikY: 0, ikE: 0, ikQ: 0, ikS: 1, ikM: 0, ik2X: 0, ik2Y: 0, ik2E: 0, ik2Q: 0, ik2S: 1, halka: 1, dal: 1, c0: 0, c1: 0, c2: 0, c3: 0, on: 0,
  // eşya: kendi çevresinde dönüşü, elindeki (ne, yeri, açıları, boyu, iki elin tutması), başındaki, dizüstünün kapağı, ampul ve ışınları, bıyık
  tur: 0, ne: '', nX: 0, nY: -13, nZ: 5, nE: 0, nD: 0, nK: 0, nS: 1, tuL: 0, tuR: 0, bs: '', bsY: 0, bsS: 1, bsE: 0, bsD: 0, syf: -1, vis: 1, kap: 1, amp: 0, isn: 0, biy: 0,
  // kravat (boyu, sallanması, düğümün aşağıda duruşu), ellerin tuttuğu havadaki eşya
  kra: 0, krE: 0, krZ: 0, tcL: '', tcR: '',
  // klakete sıkışan ışık: ipliğin kalınlığı, ağızdaki alev, titremesi, ne kadarı uzanmış
  lif: 0, lifA: 0, lifT: 0, lifU: 1,
  // boş kenar sahneleri: kamp ateşi (boyu, yatması, yeri), marşmelov (boyu, alevi, alevinin yatması, yanığı), kıvılcımın yolu, ışığın yerine konan yıldız, gölgenin gözleri
  ates: 0, atE: 0, atX: 25, mms: 0, mar: 0, marE: 0, yanik: 0, kvA: 0, kvN: 0, yil: 0, yilE: 0, gg: 0 };
// havada uçan eşyalar (yerleri klibin kendi yerinde, simgenin tepesi TEPE) ve duman topları [x, y, z, yarıçap, koyuluk]
const C = [], DM = [], yeni = (t, x, y, z, o = {}) => { const c = { t, x, y, z, e: 0, d: 0, k: 0, s: 1, ...o }; C.push(c); return c; };
let P, G;
const ara = t => t < .5 ? 4 * t * t * t : 1 - Math.pow(-2 * t + 2, 3) / 2, yum = t => t * t * (3 - 2 * t), cik = t => 1 - Math.pow(1 - t, 3), gir = t => t * t * t, gir2 = t => t * t, cik2 = t => 1 - (1 - t) * (1 - t), duz = t => t,
  geri = t => 1 + 2.4 * Math.pow(t - 1, 3) + 1.4 * Math.pow(t - 1, 2), yay = t => t >= 1 ? 1 : 1 - Math.exp(-6.2 * t) * cos(11 * t);
const KARE = 1000 / 60;
function* poz(ms, h, e = yum) { const n = Math.max(1, Math.round(ms / KARE)), b = {}; for (const k in h) b[k] = P[k]; for (let i = 1; i <= n; i++) { const o = e(i / n); for (const k in h) P[k] = b[k] + (h[k] - b[k]) * o; yield; } }
function* bekle(ms) { for (let i = Math.round(ms / KARE); i > 0; i--) yield; }
function* sonra(ms, g) { yield* bekle(ms); yield* g; }
function* ayni(...l) { let a = l; while (a.length) { a = a.filter(g => !g.next().done); if (a.length) yield; } }
function* esyaya(c, ms, h, e = yum) { const n = Math.max(1, Math.round(ms / KARE)), b = {}; for (const k in h) b[k] = c[k]; for (let i = 1; i <= n; i++) { const o = e(i / n); for (const k in h) c[k] = b[k] + (h[k] - b[k]) * o; yield; } }
function* surer(ms, f) { const n = Math.round(ms / KARE); for (let i = 1; i <= n; i++) { f(i * KARE, i / n); yield; } }
// göz kırpma: hızlı kapanır, yavaş açılır
function* kirp(d = 0) { yield* bekle(d); yield* poz(50, { goz: .05 }, gir2); yield* bekle(33); yield* poz(84, { goz: 1 }, cik2); }
// önce gözler, sonra baş döner
function* don(y, bx = Math.sign(y) * .8, by = 0, ms = 190) { yield* ayni(poz(80, { bakX: bx, bakY: by }, cik2), sonra(50, poz(ms, { yon: y }, ara))); }
const EL = { sag: .3, sol: .3, sagU: 1, solU: 1, sagO: 0, solO: 0 }, AYAK = { aX: 0, aY: 0, aE: 0, bX: 0, bY: 0, bE: 0 };
const SAKIN = { ...EL, ...AYAK, yon: .12, eg: 0, q: 0, y: 0, bakX: 0, bakY: 0, goz: 1, ag: 0, alev: 1, dik: 1 };
function* yerles(ms = 260) { yield* poz(ms, SAKIN, ara); }

// ---------- koşu ve yürüyüş ----------
const ADIM = { kos: { n: 20, yol: 50, basma: .25, kalk: 5.4, hop: 3.3, eg: .2, kol: 1.0, yon: 1, q: .085 }, yur: { n: 32, yol: 20, basma: .6, kalk: 2.6, hop: .9, eg: .035, kol: .6, yon: .85, q: .025 } };
function ayak(f, c, k) {
  f = ((f % 1) + 1) % 1; const A = c.yol * c.basma / 2;
  if (f < c.basma) { const u = f / c.basma; return [(A - 2 * A * u) * k, 0, (-.32 * Math.pow(1 - u, 3) + .55 * Math.pow(u, 4)) * k]; }
  const u = (f - c.basma) / (1 - c.basma), z = Math.pow(sin(PI * Math.pow(u, .8)), .9);
  return [(-A + 2 * A * yum(u)) * k, c.kalk * z * k, (.55 * (1 - u) * (1 + 1.2 * sin(PI * u)) - .32 * u * u) * k];
}
function adimla(c, d, f, k) {
  const a = ayak(f, c, k), b = ayak(f + .5, c, k), z = (1 - cos(4 * PI * (f - c.basma / 2))) / 2, s = sin(2 * PI * f);
  Object.assign(P, { aX: d * a[0], aY: a[1], aE: d * a[2], bX: d * b[0], bY: b[1], bE: d * b[2], y: c.hop * z * k });
  P.q = c.q * (.75 - z * 1.25) * k; P.eg = d * c.eg * k + (c === ADIM.yur ? .045 * s * k : 0); P.yon = d * (.12 * d + (c.yon - .12 * d) * k); P.bakX = d * .45 * k;
  const w = d * cos(2 * PI * (f - .02)) * c.kol * k; P.sol = .3 * (1 - k * .4) + w; P.sag = .3 * (1 - k * .4) + w; // kol kendi yanındaki bacağın tersine gider
  P.solU = P.sagU = 1 - .06 * k; P.solO = P.sagO = .1 * k;
}
const klipler = {};
function kaydet(ad, g, o = {}) {
  P = { ...DUR, ...(o.bas || {}) }; G = { ...DUR }; C.length = DM.length = 0; const l = [], l2 = [], al = () => { if (o.golge) { P.ikX = G.x; P.ikY = G.y; P.ik2X += (G.x - P.ik2X) * .1; l2.push({ ...G, x: 0, y: 0 }); } const k = { ...P }, c = C.filter(c => c.s > .015), d = DM.filter(d => d[4] > .005); if (c.length) k.cis = c.map(c => [c.t, c.x, c.y, c.z, c.e, c.d, c.k, c.s]); if (d.length) k.dum = d.map(d => [...d]); l.push(k); };
  if (o.ilk) al(); while (!g.next().done) al();
  klipler[ad] = { kare: l, dongu: !!o.dongu, kadraj: o.kadraj || [0, 0], olay: o.olay ? o.olay(l) : {} };
  if (o.golge) klipler[o.golge] = { kare: l2, dongu: false, kadraj: o.gkadraj, olay: {}, siluet: true };
}
for (const [ad, c] of Object.entries(ADIM)) for (const [yn, d] of [['R', 1], ['L', -1]]) {
  const V = c.yol / c.n, N = c.n * (ad === 'kos' ? 1 : 1);
  kaydet(ad + 'Bas' + yn, (function* () {
    if (ad === 'kos') { yield* ayni(poz(80, { bakX: d * .85 }, cik2), poz(190, { yon: d * .55, eg: -d * .13, q: .14, sol: .3 - d * .5, sag: .3 + d * .5 }, yum)); yield* bekle(34); }
    else yield* ayni(poz(80, { bakX: d * .7 }, cik2), poz(130, { yon: d * .5 }, yum));
    const b = { ...P }; yield* surer(N * KARE, (_, u) => { const k = yum(Math.min(1, u * 1.15)), x = P.x; adimla(c, d, u, 1); for (const n in P) if (n !== 'x' && typeof P[n] === 'number') P[n] = b[n] + (P[n] - b[n]) * k; P.x = x + d * V * (ad === 'kos' ? cik2(u) : yum(Math.min(1, u * 1.4))); });
    adimla(c, d, 1, 1);
  })());
  const son = { ...P, x: 0 };
  kaydet(ad + yn, (function* () { yield* surer(c.n * KARE, (_, u) => { adimla(c, d, u, 1); P.x = d * c.yol * u; }); })(), { bas: son, dongu: true });
  kaydet(ad + 'Dur' + yn, (function* () {
    const h = { ...SAKIN }; yield* surer(c.n * KARE, (_, u) => { const x = P.x; adimla(c, d, u, 1); const k = yum(Math.max(0, (u - .15) / .85)); for (const n in h) P[n] += (h[n] - P[n]) * k; if (ad === 'kos') { P.eg -= d * .3 * sin(PI * u) ** 2 * (u > .3 ? 1 : u / .3); P.q += .09 * sin(PI * u) ** 2; P.sol += .5 * sin(PI * u); P.sag += .5 * sin(PI * u); } P.x = x + d * V * (1 - gir2(u)); });
    if (ad === 'kos') { yield* poz(110, { q: .08, eg: -d * .05, yon: d * .3 }, cik2); yield* poz(240, SAKIN, geri); } else yield* yerles(170);
  })(), { bas: son });
}

// ---------- sakin duruş ----------
kaydet('dur', surer(4000, (t, u) => { P.q = .017 * (1 - cos(2 * PI * u * 2)) / 2 - .004; P.sol = P.sag = .3 + .05 * (1 - cos(2 * PI * u * 2)) / 2; }), { dongu: true });
kaydet('kirp', kirp());
kaydet('etraf', (function* () { yield* don(-.75, -.9); yield* bekle(420); yield* kirp(); yield* bekle(260); yield* ayni(don(.85, .9, -.15, 260), kirp(60)); yield* bekle(520); yield* ayni(poz(160, { dik: 1.18, bakY: -.55 }, cik)); yield* bekle(420); yield* yerles(300); })());
kaydet('selam', (function* () { yield* don(.05, 0, 0, 120); P.gul = 1; yield* poz(200, { sag: 2.45, sagU: 1.1, eg: -.06, q: -.02 }, geri); yield* surer(900, (t, u) => { P.sag = 2.45 + .32 * sin(2 * PI * 3 * u); P.eg = -.06 + .02 * sin(2 * PI * 3 * u); }); P.gul = 0; yield* yerles(280); })());

// ---------- Claude'un simgesini kaldırıp altına bakar (simgenin arkasında, kendi yerinde) ----------
kaydet('bak', (function* () {
  yield* poz(230, { yon: 0, q: .16, sol: 2.55, sag: 2.55, solU: 1.2, sagU: 1.2, bakY: -.5 }, ara);
  for (const [h, e] of [[2.4, .05], [3.4, -.065]]) { yield* ayni(poz(100, { ikY: h, ikE: e, q: .1 }, cik2), poz(100, { eg: e * -.8 }, cik2)); yield* poz(110, { ikY: 0, ikE: 0, q: .17, eg: 0 }, gir2); yield* bekle(90); }
  yield* poz(110, { q: .2 }, cik2);
  yield* ayni(poz(330, { ikY: 25, sol: 2.96, sag: 2.96, solU: 1.86, sagU: 1.86, q: -.09, bakY: -1, dik: .55 }, cik2)); yield* poz(130, { ikY: 23.4, q: .03, solU: 1.72, sagU: 1.72 }, ara); yield* poz(110, { ikY: 23.9, q: 0, solU: 1.76, sagU: 1.76 }, ara);
  const sal = surer(2700, (t, u) => { const o = Math.min(1, t / 350) * Math.min(1, (2700 - t) / 300); P.ikE = o * (sin(t / 230) * .055 + sin(t / 41) * .007); P.ikX = o * sin(t / 230) * 1.2; P.eg = -o * sin(t / 230) * .05; });
  yield* ayni(sal, (function* () {
    yield* bekle(300); yield* poz(110, { bakY: 1 }, cik2); yield* poz(150, { yon: -.5, bakX: -.6 }, ara); yield* bekle(330); yield* ayni(poz(230, { yon: .55, bakX: .6 }, ara), kirp(40)); yield* bekle(360);
    yield* ayni(poz(120, { bakY: 0, bakX: 0 }, cik2), sonra(40, poz(200, { yon: 0 }, ara))); yield* bekle(180); yield* kirp(); yield* bekle(130); yield* kirp();
    yield* poz(120, { yon: .22 }, yum); yield* poz(130, { yon: -.22 }, yum); yield* poz(110, { yon: 0 }, yum);
  })());
  yield* poz(90, { ikY: 25, q: -.05, bakY: -.8 }, cik2);
  yield* poz(190, { ikY: 0, solU: 1, sagU: 1, sol: 1.7, sag: 1.7, q: .2, goz: .3, dik: .9 }, gir2);
  yield* poz(80, { ikY: 2.6, q: .1 }, cik2); yield* poz(100, { ikY: 0, goz: 1 }, gir2); yield* yerles(240);
})());

// ---------- kota şakası: %0 kartını başının üstüne kaldırıp kahkaha atar; kartı çubuk çizer ----------
const KART = { sol: 2.72, sag: 2.72, solU: 1.72, sagU: 1.72 };
function* kahkaha(ms, f = 5.4) {
  P.gul = 1; const b = { sol: P.sol, sag: P.sag, q: P.q, iy: P.ikY };
  yield* surer(ms, (t, u) => { const o = Math.min(1, t / 140) * Math.min(1, (ms - t) / 170), z = sin(2 * PI * f * t / 1000); P.ag = o * (.86 + .14 * z); P.q = b.q + o * (.045 + .055 * z); P.eg = o * (sin(t / 1000 * 6.3) * .07); P.yon = o * sin(t / 1000 * 3.1) * .12; P.y = o * Math.max(0, -z) * 1.1; P.bakY = -.35 * o; P.ikY = b.iy - o * 1.3 * z; P.ikE = o * sin(t / 1000 * 6.3 - .5) * .075; P.ikX = o * sin(t / 1000 * 6.3) * 1.5; });
  P.gul = 0;
}
kaydet('kota', (function* () {
  P.on = 1; P.ikS = 0; P.ikY = -12; yield* don(-1, -.9, -.35); yield* poz(120, { dik: 1.22 }, cik); yield* bekle(300); yield* kirp(); yield* bekle(160);
  yield* ayni(don(.1, .25, 0, 200), poz(200, { dik: 1 })); yield* bekle(110); yield* poz(90, { bakX: -.5 }, cik2); yield* bekle(140); yield* poz(90, { bakX: .5 }, cik2); yield* bekle(150);
  yield* poz(170, { q: .2, sol: -.5, sag: -.5, solU: .8, sagU: .8, bakX: 0, bakY: .5, yon: 0 }, cik2); yield* bekle(50);
  yield* ayni(poz(200, { q: -.1, ...KART, bakY: -.2, ikY: 1.6 }, cik2), poz(170, { ikS: 1 }, geri), sonra(60, poz(320, { halka: 0 }, cik)));
  yield* poz(150, { q: 0, ikY: 0 }, ara); yield* bekle(380); yield* kirp(); yield* bekle(120); yield* kahkaha(1700); yield* bekle(90);
  yield* ayni(poz(190, { ikS: 0, ikY: -14, q: .13, sol: .2, sag: .2, solU: 1, sagU: 1 }, gir2), sonra(60, poz(480, { halka: 1 }, ara)), sonra(180, yerles(280)));
  P.ikS = 0;
})());

// ---------- saate uçan tekme; 'vur' karesi dakikanın değiştiği an ----------
kaydet('tekme', (function* () {
  P.on = 1; yield* don(1, .9, -.4); yield* poz(120, { dik: 1.18 }, cik);
  for (let i = 0; i < 3; i++) { yield* poz(110, { bE: -.42, bY: .5, eg: .015 }, cik2); yield* poz(90, { bE: 0, bY: 0, eg: 0 }, gir2); yield* bekle(130); }
  yield* ayni(poz(260, { x: -5, q: .2, eg: .13, sol: 1.05, sag: -.75, bakY: -.1, dik: .9 }, ara)); yield* bekle(130);
  yield* poz(150, { x: 9, y: 11.5, q: -.1, eg: -.2, bX: 6, bY: 4, bE: -.5, aX: -3, aY: 3.4, aE: .5, sol: 1.2, sag: .4, dik: 1 }, cik2);
  yield* poz(84, { x: 14, y: 12.4, eg: -.46, bX: 10.8, bY: 6.6, bE: -.95, aX: -2.5, aY: 2, sol: 1.75, sag: 1.2, ag: .6, q: -.03 }, gir2);
  P.vur = 1; yield; P.vur = 0;
  yield* ayni(bekle(640), (function* () {
    yield* bekle(50); yield* poz(260, { x: 2, y: 0, eg: .06, bX: 1.5, bY: 0, bE: 0, aX: 0, aY: 0, aE: 0, ag: 0, sol: 1.5, sag: 1.5 }, gir2); yield* poz(80, { ...AYAK, q: .2, x: 0, sol: 1.1, sag: 1.1, eg: 0 }, cik2); yield* poz(220, { q: 0, sol: .3, sag: .3 }, geri);
  })());
  yield* don(.05, 0, 0, 150); P.gul = 1; yield* poz(170, { sol: .95, sag: .95, solU: .8, sagU: .8, eg: -.05, q: -.04, dik: 1.12 }, geri); yield* bekle(720); P.gul = 0; yield* yerles(260);
})(), { olay: l => ({ vur: l.findIndex(k => k.vur) }) });

// ---------- simgenin tepesine çıkış ve iniş ----------
const TEPE = 34.6;
kaydet('cik', (function* () {
  yield* poz(170, { yon: 0, q: .19, sol: -.4, sag: -.4, bakY: -.8 }, cik2); yield* bekle(34);
  yield* poz(230, { y: 44.5, q: -.11, sol: 2.3, sag: 2.3, bakY: -.2 }, cik2); P.on = 1; yield* poz(130, { y: TEPE, sol: 1.5, sag: 1.5, q: -.03, bakY: .5 }, gir2);
  yield* poz(84, { q: .18, sol: .8, sag: .8, ikY: -1.9, y: TEPE - 1.9 }, cik2); yield* poz(230, { q: 0, sol: .3, sag: .3, ikY: 0, y: TEPE, bakY: 0, yon: .12 }, geri);
})());
const UST = { y: TEPE, on: 1 };
kaydet('in', (function* () {
  yield* poz(80, { bakY: .8 }, cik2); yield* poz(140, { q: .17, sol: -.3, sag: -.3, ikY: -1.4, y: TEPE - 1.4 }, cik2);
  yield* poz(190, { y: 44, q: -.09, sol: 2, sag: 2, ikY: 0 }, cik2); P.on = 0; yield* poz(240, { y: 0, sol: 2.5, sag: 2.5 }, gir2); yield* poz(84, { q: .19, sol: .9, sag: .9 }, cik2); yield* yerles(280);
})(), { bas: UST });
const OTUR = { ...UST, y: TEPE - 1.6, otur: 1, sol: .5, sag: .5, bakY: .35 };
kaydet('oturBas', (function* () { yield* poz(140, { q: .15, sol: .8, sag: .8, bakY: .5 }, cik2); yield* poz(130, { otur: 1, y: TEPE - 1.6, q: .1, sol: .7, sag: .7 }, ara); yield* poz(220, { q: 0, sol: .5, sag: .5, bakY: .35 }, geri); })(), { bas: UST });
kaydet('oturur', surer(4000, (t, u) => { const f = 2 * PI * u; P.aE = Math.max(0, sin(f * 5)) * .75; P.bE = Math.max(0, -sin(f * 5)) * .75; P.eg = .05 * sin(f * 1); P.yon = .12 + .5 * sin(f) * Math.abs(sin(f)); P.bakX = .55 * sin(f + .5) - .55 * sin(.5); P.bakY = .35 - .45 * (1 - cos(f)) / 2; P.q = .012 * (1 - cos(f * 2)); const g = t - 2500; P.goz = g > 0 && g < 170 ? (g < 50 ? 1 - g / 50 * .95 : g < 85 ? .05 : .05 + (g - 85) / 85 * .95) : 1; }), { bas: OTUR, dongu: true });
kaydet('sevin', (function* () {
  yield* poz(110, { dik: 1.25, goz: 1.12, q: -.05, bakY: 0, sol: .7, sag: .7 }, cik2); yield* bekle(130); yield* poz(130, { otur: 0, y: TEPE, q: .2, goz: 1, sol: -.3, sag: -.3 }, ara); P.gul = 1;
  for (let i = 0; i < 3; i++) { yield* poz(170, { y: TEPE + 9.5 - i * 1.8, q: -.11, sol: 2.7, sag: 2.7, ag: .9, alev: 1.18 }, cik2); yield* poz(150, { y: TEPE, q: -.02, ag: .6 }, gir2); yield* poz(68, { q: .17, ikY: -1.6, y: TEPE - 1.6, sol: 2.1, sag: 2.1 }, cik2); yield* poz(50, { ikY: 0, y: TEPE, q: .05 }, cik2); }
  yield* poz(120, { q: 0, ag: .3 }, cik2); P.gul = 0; yield* poz(260, { ...SAKIN, y: TEPE }, ara);
})(), { bas: OTUR });
kaydet('kalk', (function* () { yield* poz(150, { otur: 0, y: TEPE, q: .13, sol: .8, sag: .8, bakY: 0 }, ara); yield* poz(260, { ...SAKIN, y: TEPE }, geri); })(), { bas: OTUR });
// müzik: 120 vuruş, simge de vuruşla iner
kaydet('ritim', surer(4000, (t, u) => { const f = 2 * PI * u * 4, o = 1, s = sin(f), z = Math.abs(s), k = Math.min(1, t / 200) * Math.min(1, (4000 - t) / 200); P.gul = t > 120 && t < 3880 ? 1 : 0; P.q = k * (.11 * (1 - z) - .03); P.eg = k * s * .13; P.yon = .12 + k * s * .4; P.sol = .3 + k * 1.7 * Math.max(0, s); P.sag = .3 + k * 1.7 * Math.max(0, -s); P.aY = k * 1.9 * Math.max(0, s); P.bY = k * 1.9 * Math.max(0, -s); P.ag = k * .3; P.ikY = -k * 1.7 * (1 - z); P.y = TEPE + P.ikY; }), { bas: UST, dongu: true });

// ---------- iki simgenin arasına girip iter, simgeler geri çarpar, yukarı fırlar ----------
const titre = (t, h = 17) => sin(t / h);
kaydet('sandvic', (function* () {
  yield* poz(200, { yon: 0, q: -.14, sol: 1.2, sag: 1.2, solU: .7, sagU: .7, bakY: 0 }, ara); yield* bekle(80);
  yield* poz(140, { ikX: 4.5, ik2X: 4.5, sol: 1.45, sag: 1.45, solU: .85, sagU: .85, q: -.05, goz: .5 }, cik2); yield* poz(130, { ikX: 2.8, ik2X: 2.8, q: -.09 }, ara); yield* bekle(70);
  yield* poz(400, { ikX: 13.5, ik2X: 13.5, sol: 1.62, sag: 1.62, solU: 1.04, sagU: 1.04, q: .09, goz: .05 }, ara); yield* poz(110, { goz: 1, q: 0, dik: 1.12 }, cik2);
  P.gul = 1; yield* poz(160, { q: -.03 }, geri); yield* bekle(430); P.gul = 0;
  yield* surer(640, (t, u) => { const o = u * u, z = titre(t); P.ikX = 13.5 - 5.5 * o + z * .8 * u; P.ik2X = 13.5 - 5.5 * o - z * .8 * u; P.q = -.03 - .1 * o; P.goz = Math.max(.05, 1 - 1.6 * u); P.solU = P.sagU = 1.04 - .3 * o; P.eg = .035 * z * u; P.dik = 1.12 - .3 * u; });
  yield* poz(60, { goz: 1.12, eg: 0 }, cik2);
  yield* poz(84, { ikX: -1.8, ik2X: -1.8, q: -.40, sol: .1, sag: .1, solU: .55, sagU: .55, alev: .72, dik: .8, goz: 1.12 }, gir2);
  yield* surer(330, (t, u) => { const z = sin(t / 26) * Math.exp(-t / 120); P.ikX = P.ik2X = -1.8 + 1.8 * u + z * 1.6; P.q = -.40 - z * .03; });
  yield* poz(90, { q: -.3, y: -1 }, cik2);
  // fırlar, takla atar, sağdaki simgenin tepesine konar
  yield* ayni(poz(270, { y: 56 }, cik2), poz(120, { q: -.2, sol: 2.7, sag: 2.7, solU: 1, sagU: 1, ag: .75, alev: 1, dik: 1 }, cik2), sonra(70, poz(420, { tak: 2 * PI, x: 19.6 }, yum)), (function* () { yield* bekle(150); P.on = 1; yield* bekle(135); yield* poz(200, { y: TEPE, q: -.05 }, gir2); })());
  P.tak = 0; yield* poz(84, { q: .24, ik2Q: .16, y: TEPE - 5.1, sol: 1.2, sag: 1.2, ag: 0, goz: .3 }, cik2); yield* poz(240, { q: 0, ik2Q: 0, y: TEPE, goz: 1, sol: .3, sag: .3 }, geri);
  yield* sersem(620); yield* poz(130, { q: .17, sol: -.3, sag: -.3, bakY: .5, bakX: -.4 }, cik2);
  yield* ayni(poz(400, { x: 0 }, duz), (function* () { yield* poz(170, { y: 43, q: -.09, sol: 2, sag: 2 }, cik2); P.on = 0; yield* poz(230, { y: 0, sol: 2.4, sag: 2.4 }, gir2); })());
  yield* poz(84, { q: .19, sol: .9, sag: .9 }, cik2); yield* yerles(280);
})());
// başı döner: gözleri ve tepesi daire çizer
function* sersem(ms) { const e0 = P.eg; yield* surer(ms, (t, u) => { const o = Math.min(1, t / 120) * Math.min(1, (ms - t) / 200), f = 2 * PI * t / 310; P.bakX = o * .9 * cos(f); P.bakY = o * .7 * sin(f); P.eg = e0 * (1 - u) + o * .10 * sin(f * .5); P.goz = 1 - .35 * o; }); }

// ---------- hoparlörün ağzını kapatır, içinde birikir, patlar ----------
kaydet('sus', (function* () {
  P.on = 1; yield* don(-.85, -.95, -.35);
  for (let i = 0; i < 3; i++) { yield* poz(66, { ikS: 1.15 + .05 * i, ikE: -.05, eg: .05 + .035 * i, goz: .42, q: -.02, sol: .5, sag: .5 }, cik2); yield* poz(170, { ikS: 1, ikE: 0, eg: .015, goz: .85, q: 0 }, ara); }
  yield* poz(90, { bakX: 0, yon: -.3, goz: .42 }, cik2); yield* bekle(200); yield* poz(140, { yon: -.85, bakX: -.95, eg: .12, q: .13, sol: -.2, sag: .7, goz: .6 }, cik2);
  yield* poz(105, { eg: -.13, q: -.03, sol: 2.2, solU: 1.32, solO: .12, sag: -1.75, sagU: 1.5, sagO: .45, dal: 0, ikS: .9, goz: .05 }, gir2);
  yield* surer(1000, (t, u) => { const z = titre(t), b = u * u; P.ikS = .9 + .24 * b + z * .03 * (.3 + u); P.ikE = z * .055 * u; P.eg = -.13 + z * .02 * (.4 + u); P.q = -.03 + .06 * b; });
  yield* poz(200, { ikS: .93, ikE: 0, eg: -.06, q: 0 }, ara); yield* poz(170, { yon: -.35, bakX: 0, goz: 1 }, ara); P.gul = 1; yield* bekle(480); P.gul = 0;
  yield* poz(60, { goz: 1.15, ikS: .84 }, cik2); yield* bekle(60);
  yield* ayni(poz(66, { dal: 1, ikS: 1.38 }, cik2), sonra(90, poz(300, { ikS: 1 }, geri)), poz(440, { x: 20 }, cik2), surer(440, (t, u) => { P.tak = 2 * PI * yum(u); P.y = 10 * sin(PI * u); }), poz(130, { sol: 1.9, sag: 1.9, solU: 1, sagU: 1, solO: 0, sagO: 0, eg: 0, ag: .75, alev: .45, yon: 0 }, cik2));
  P.tak = 0; P.y = 0; yield* poz(100, { otur: 1, q: .2, ag: .15, sol: .8, sag: .8 }, cik2); yield* poz(150, { q: 0, ag: 0 }, geri); yield* ayni(sersem(1000), poz(900, { alev: 1 }, ara));
  yield* poz(200, { otur: 0, q: .1, goz: 1, eg: 0 }, ara); yield* don(-.7, -.9, 0, 170); yield* poz(120, { goz: .45, q: 0 }, cik2); yield* bekle(420); yield* yerles(260);
})());

// ---------- dakika değişmesin diye saatin son rakamına yukarıdan basar ----------
const BAS = { y: TEPE, on: 1, yon: 0, q: .21, sol: .22, sag: .22, solU: 1.28, sagU: 1.28, solO: .25, sagO: .25, bakY: .95, goz: .55, eg: 0 };
kaydet('tutBas', (function* () {
  P.on = 1; yield* don(.05, 0, -.9, 120); yield* poz(120, { dik: 1.2 }, cik); yield* bekle(260); yield* poz(170, { yon: 0, q: .2, sol: -.4, sag: -.4, dik: 1 }, cik2); yield* bekle(30);
  yield* poz(230, { y: 45, q: -.11, sol: 2.3, sag: 2.3, bakY: .2 }, cik2); yield* poz(140, { y: TEPE, sol: 1.5, sag: 1.5, q: -.03, bakY: .8 }, gir2); yield* poz(84, { q: .2, sol: .9, sag: .9 }, cik2); yield* poz(220, { q: 0, sol: .4, sag: .4 }, geri);
  yield* bekle(150); yield* surer(240, t => { P.ikY = .7 * Math.abs(sin(t / 24)); }); P.ikY = 0; yield* poz(80, { goz: 1.13, dik: 1.2 }, cik2); yield* bekle(120); yield* poz(190, { ...BAS, dik: .85 }, geri);
})());
kaydet('tutuyor', surer(2000, (t, u) => { const z = sin(2 * PI * 14 * u), y = sin(2 * PI * u); P.ikY = .45 * z; P.q = .21 + .012 * z + .02 * y; P.eg = .014 * z + .03 * y; P.goz = .55 - .25 * Math.max(0, y); }), { bas: { ...BAS, dik: .85 }, dongu: true });
kaydet('tutSon', (function* () {
  yield* poz(66, { q: .3, ikY: -.8, goz: .05 }, cik2); P.vur = 1; yield; P.vur = 0; P.ikY = 0;
  yield* ayni((function* () { yield* poz(350, { y: TEPE + 36 }, cik2); yield* poz(400, { y: 0 }, gir2); })(), poz(740, { x: -42 }, duz), sonra(40, poz(640, { tak: -2 * PI }, yum)), poz(110, { q: -.2, sol: 2.6, sag: 2.6, solU: 1, sagU: 1, solO: 0, sagO: 0, ag: .85, goz: 1.12, bakY: 0, dik: 1 }, cik2));
  P.tak = 0; yield* poz(84, { q: .27, sol: 1.3, sag: 1.3, ag: 0, goz: .3 }, cik2); yield* poz(230, { q: 0, sol: .4, sag: .4, goz: 1 }, geri);
  yield* don(.9, .95, -.7, 190); yield* bekle(320); yield* kirp(); yield* don(.05, 0, 0, 170); yield* poz(170, { sol: 1.15, sag: 1.15, solU: .85, sagU: .85, eg: .06, q: -.03 }, geri); yield* bekle(420); yield* yerles(260);
})(), { bas: { ...BAS, dik: .85 }, olay: l => ({ vur: l.findIndex(k => k.vur) }) });

// ---------- iki limit halkasını halter yapar ----------
kaydet('halter', (function* () {
  P.on = 1; P.ik2S = 0; yield* don(-.7, -.9, -.4, 150); yield* bekle(170); yield* don(.7, .9, -.4, 230); yield* bekle(170); yield* don(0, 0, 0, 150);
  yield* poz(90, { q: .1, sol: -.3, sag: -.3 }, cik2); yield* poz(230, { ik2S: 1, sol: 2.42, sag: 2.42, solU: 1.18, sagU: 1.18, q: .04 }, geri); yield* bekle(130);
  yield* poz(190, { q: .15, goz: .4 }, ara); yield* surer(460, (t, u) => { const z = titre(t, 15); P.ikY = 3.4 * cik2(u) + z * .35 * u; P.q = .15 - .1 * cik2(u) + z * .012; P.goz = .05; P.eg = z * .014 * u; }); yield* poz(110, { ikY: 0, q: .12, eg: 0 }, gir2); yield* poz(120, { goz: 1, ag: .3 }, cik2); yield* bekle(190); yield* poz(90, { ag: 0 }, cik2);
  yield* poz(230, { q: .26, goz: .05, ikY: -2 }, ara); yield* poz(330, { ikY: 13.5, q: -.07, sol: 2.86, sag: 2.86, solU: 1.72, sagU: 1.72 }, geri); yield* poz(90, { goz: 1 }, cik2); P.gul = 1;
  yield* surer(1050, (t, u) => { const o = Math.min(1, t / 250), z = sin(t / 105); P.ikE = o * z * .055; P.ikX = o * z * 1.3; P.eg = -o * z * .055; P.ikY = 13.5 + .25 * titre(t, 13) * u; P.gul = u < .72 ? 1 : 0; if (u > .72) P.goz = 1.13; });
  yield* surer(260, (t, u) => { const z = titre(t, 11); P.ikY = 13.5 - 2.5 * u + z * .5; P.ikE *= .8; P.eg *= .8; P.q = -.07 + .1 * u; P.goz = 1.13; });
  yield* poz(105, { ikY: -5.5, ikX: 0, ikE: .03, q: .47, solU: .8, sagU: .8, sol: 2.0, sag: 2.0, dik: .7, alev: .6, goz: .05, eg: 0 }, gir2);
  yield* surer(300, t => { const z = sin(t / 28) * Math.exp(-t / 100); P.ikE = .03 * Math.exp(-t / 110) * cos(t / 40); P.ikY = -5.5 + z * 1.4; P.q = .47 - z * .04; });
  yield* poz(90, { goz: 1 }, cik2); yield* poz(110, { bakX: -.9 }, cik2); yield* bekle(230); yield* poz(140, { bakX: .9 }, ara); yield* bekle(230); yield* poz(110, { bakX: 0 }, cik2); yield* kirp(40);
  yield* ayni(poz(250, { ikY: 0, ikE: 0, q: -.09, sol: 2.2, sag: 2.2, solU: 1, sagU: 1, alev: 1, dik: 1 }, geri), sonra(150, poz(180, { ik2S: 0 }, gir2)));
  yield* yerles(300);
})());

// ---------- simge eline yapışır, silkeleyince havaya uçup tepesine iner ----------
const KALDIR = { sol: 2.96, sag: 2.96, solU: 1.76, sagU: 1.76 };
kaydet('yapisti', (function* () {
  yield* poz(220, { yon: 0, q: .17, sol: 2.55, sag: 2.55, solU: 1.2, sagU: 1.2, bakY: -.5 }, ara);
  yield* poz(300, { ikY: 24.6, ...KALDIR, q: -.08, bakY: -1, dik: .55 }, cik2); yield* poz(150, { ikY: 23.6, q: .02 }, ara); yield* bekle(160); yield* poz(110, { bakY: .2 }, cik2); yield* bekle(150);
  for (let i = 0; i < 2; i++) { yield* poz(190, { ikY: 5, sol: 2.5, sag: 2.5, solU: 1.15, sagU: 1.15, q: .16, bakY: -.6 }, gir2); yield* bekle(90); yield* poz(170, { ikY: 24.6, ...KALDIR, q: -.07 }, geri); yield* poz(80, { ikY: 23.6, q: .01 }, ara); yield* bekle(70); }
  yield* poz(90, { bakY: -1, goz: 1.12 }, cik2); yield* bekle(170); yield* kirp(); yield* poz(90, { bakY: 0 }, cik2); yield* kirp(90); yield* poz(100, { goz: .05, q: .08 }, cik2);
  let f = 0; yield* surer(1150, (t, u) => { f += (2.1 + 3.4 * u) / 60; const o = Math.min(1, t / 160), z = sin(2 * PI * f); P.ikX = o * z * (5 + 3.5 * u); P.ikE = o * z * .23; P.eg = -o * z * .17; P.x = -o * z * 2.4; P.ikY = 23.6 - o * 1.2 * Math.abs(z); P.q = .08 - .05 * Math.abs(z); });
  // kopar: döne döne yükselir, bakakalır, tepesine iner
  P.ikM = 0; const e0 = P.ikE; yield* poz(60, { ikE: 0, ikX: 0, x: 0, eg: 0, ikY: 21, q: .16 }, gir2); P.ikM = 1;
  yield* ayni(poz(430, { ikY: 74 }, cik2), poz(860, { ikE: 2 * PI }, duz), poz(130, { q: -.09, goz: 1.12, bakY: -1, dik: 1 }, cik2), sonra(200, poz(200, { sol: 1.2, sag: 1.2, solU: 1, sagU: 1, q: 0 }, geri)), sonra(400, poz(60, { goz: 1.12 }, duz)), sonra(430, poz(430, { ikY: 0 }, gir2)));
  P.ikE = 0; P.ikM = 0; yield* poz(66, { ikQ: .22, q: .5, goz: .05, sol: .5, sag: .5, alev: .6, bakY: 0 }, cik2); yield* poz(260, { ikQ: 0 }, geri); yield* bekle(360);
  for (const y of [3, 4.4]) { yield* poz(80, { ikY: y, ikE: y === 3 ? .05 : -.06, q: .42 }, cik2); yield* poz(90, { ikY: 0, ikE: 0, q: .5 }, gir2); yield* bekle(170); }
  yield* poz(260, { q: 0, alev: 1, goz: 1, dik: 1 }, ara); yield* yerles(200);
})());

// ---------- yuvarlak simgenin tepesinde koşar, simge ayağının altında döner ----------
kaydet('kutuk', (function* () {
  P.ikM = 1; const R = 16.1, c = ADIM.kos; yield* poz(130, { bakY: .8, q: .06 }, cik2); yield* bekle(160); let f = 0, aci = 0, hz = 0; const b = { ...P };
  yield* surer(3000, (t, u) => {
    hz = .9 + 2.5 * yum(Math.min(1, u / .72)); f += hz / 60; const k = .42 + .3 * Math.min(1, u / .6), g = Math.min(1, t / 260), y = Math.max(0, (u - .66) / .34); adimla(c, 1, f, k); for (const n of ['eg', 'q', 'yon', 'sol', 'sag', 'bakX', 'aX', 'aY', 'aE', 'bX', 'bY', 'bE']) P[n] = b[n] + (P[n] - b[n]) * g;
    aci -= g * c.yol * k * hz / 60 / R; P.ikE = aci; P.y = TEPE + c.hop * .25 * Math.abs(sin(2 * PI * f)) * k * g; P.bakY = .8 * (1 - g) - .1; P.goz = 1 + .12 * y; P.ag = .5 * y;
    // yetişemez: geri kayar, kolları savrulur
    P.x = -9 * y * y; P.eg -= .36 * y * y; P.sol += y * (1.1 + .7 * sin(t / 38)); P.sag += y * (1.1 + .7 * sin(t / 38 + 2)); });
  const sonE = -2 * PI * Math.ceil(-aci / (2 * PI) + .3), h0 = -c.yol * .72 * hz / R, d = Math.abs((sonE - aci) / h0) * 3000;
  yield* ayni(surer(d, (t, u) => { P.ikE = aci + (sonE - aci) * (1 - Math.pow(1 - u, 3)); }), (function* () {
    yield* ayni(poz(520, { x: -30 }, duz), surer(520, (t, u) => { P.tak = -2 * PI * yum(u); }), poz(120, { ...AYAK, sol: 2.2, sag: 2.2, eg: 0, ag: .8, yon: 0, q: -.06 }, cik2), (function* () { yield* poz(190, { y: TEPE + 10 }, cik2); P.on = 0; yield* poz(330, { y: 0 }, gir2); })());
    P.tak = 0; yield* poz(84, { q: .27, sol: 1.2, sag: 1.2, ag: 0, goz: .3 }, cik2); yield* poz(230, { q: 0, sol: .4, sag: .4, goz: 1 }, geri); yield* don(.75, .95, -.35, 190); yield* bekle(520); yield* kirp(); yield* bekle(180); yield* yerles(260);
  })());
  P.ikE = 0;
})(), { bas: UST });

// ---------- simgeyi trambolin yapar ----------
const ust = Q => ({ ikQ: Q, y: TEPE - 32.2 * Q });
kaydet('trambolin', (function* () {
  yield* poz(120, { bakY: .8 }, cik2); for (const Q of [.05, .08]) { yield* poz(110, { ...ust(Q), q: .08 }, cik2); yield* poz(120, { ...ust(0), q: 0 }, ara); } yield* poz(120, { goz: 1.12, bakY: 0, dik: 1.15 }, cik2); yield* bekle(140);
  yield* poz(150, { ...ust(.12), q: .2, sol: -.4, sag: -.4, goz: 1 }, cik2);
  for (const [h, ms, Q, tak] of [[11, 190, .17, 0], [23, 270, .25, 0], [44, 370, .32, 1]]) {
    if (h > 11) P.gul = 1;
    yield* ayni((function* () { yield* poz(60, { ikQ: 0 }, gir2); yield* poz(80, { ikQ: -.07 }, cik2); yield* poz(170, { ikQ: 0 }, ara); })(), (function* () { yield* poz(ms, { y: TEPE + h }, cik2); yield* poz(ms, { y: TEPE }, gir2); })(), poz(120, { q: -.1, sol: 2.6, sag: 2.6, ag: h > 11 ? .8 : 0 }, cik2), ...(tak ? [sonra(90, poz(ms * 2 - 180, { tak: 2 * PI }, yum))] : []));
    if (tak) P.tak = 0; yield* poz(90, { ...ust(Q), q: .22, sol: 1.3, sag: 1.3 }, cik2);
  }
  yield* poz(110, { ...ust(-.05), q: -.05, ag: .2 }, cik2); yield* poz(170, { ...ust(0), q: 0, sol: 2.3, sag: 2.3, ag: 0 }, geri); yield* bekle(620); P.gul = 0; yield* poz(240, { ...SAKIN, y: TEPE }, ara);
})(), { bas: UST });

// ---------- simgenin içine saklanıp yandakinin yerine yürür, bakınır, koşarak döner ----------
kaydet('kilik', (function* () {
  yield* poz(210, { yon: 0, q: .17, sol: 2.55, sag: 2.55, solU: 1.2, sagU: 1.2, bakY: -.5, dik: .6 }, ara);
  P.on = 1; const T = { sol: 2.5, sag: 2.5, solU: 1.15, sagU: 1.15 }; yield* poz(170, { ikY: 6.2, q: .05, ...T, bakY: 0 }, geri); yield* bekle(330);
  const git = (n, ms, c, d, x0, L, kk) => surer(ms, (t, u) => { const o = Math.min(1, t / 130) * Math.min(1, (ms - t) / 130), f = n * u; adimla(c, d, f, kk * o); Object.assign(P, T); P.eg *= .4; P.q = .05; P.x = x0 + d * L * u; P.ikX = P.x; P.ikY = 6.2 + 1.5 * Math.abs(sin(2 * PI * f)) * o; P.ikE = .07 * sin(2 * PI * f) * o; P.y = 0; });
  yield* git(3, 1500, ADIM.yur, 1, 0, 39.2, .7);
  Object.assign(P, { ...AYAK, eg: 0, ikE: 0 }); yield* poz(90, { ikY: 1.6, q: .18, yon: 0 }, gir2); yield* bekle(420);
  yield* ayni(poz(210, { ikY: 22.5, ...KALDIR, q: 0, bakY: 0 }, geri)); yield* poz(110, { bakX: -.95, yon: -.4 }, cik2); yield* bekle(330); yield* poz(150, { bakX: .95, yon: .4 }, ara); yield* bekle(330); yield* poz(90, { bakX: 0, yon: 0, goz: 1.13 }, cik2); yield* bekle(170);
  yield* poz(110, { ikY: 6.2, ...T, q: .1, goz: 1 }, gir2);
  yield* git(3, 560, ADIM.kos, -1, 39.2, 39.2, .55); Object.assign(P, { ...AYAK, eg: 0, ikE: 0, x: 0, ikX: 0 });
  P.on = 0; yield* poz(80, { ikY: 0, q: .2, yon: 0 }, gir2); yield* poz(66, { ikQ: .14 }, cik2); yield* poz(220, { ikQ: 0 }, geri); yield* yerles(240);
})());

// ---------- Başlat'ın camlarını düzeltir, biri girince öbürü çıkar ----------
kaydet('pencere', (function* () {
  P.on = 1; yield* don(-.8, -.95, -.25); const vur = function* (h, sol) { yield* poz(120, { sol: sol - .9, solU: .8, eg: .08, q: .05 }, cik2); yield* poz(76, { sol, solU: 1.42, eg: -.14, q: -.02, ...h }, gir2); };
  yield* ayni(poz(120, { c1: 1 }, geri), sonra(40, poz(90, { goz: 1.12, q: -.05 }, cik2))); yield* bekle(260); yield* poz(90, { goz: 1, q: 0 }, ara);
  yield* vur({ c1: 0 }, 2.35); yield* poz(110, { c3: 1, c1: 0 }, geri); yield* poz(100, { bakY: .3, sol: 1.4, solU: 1, eg: 0 }, cik2); yield* bekle(170);
  yield* vur({ c3: 0 }, 1.95); yield* ayni(poz(120, { c0: 1, c1: 1, bakY: -.4 }, geri)); yield* poz(90, { sol: 1.4, solU: 1, eg: 0, goz: 1.12 }, cik2); yield* bekle(200);
  yield* poz(170, { sol: .6, sag: -.4, eg: .14, q: .14, goz: .05 }, cik2); yield* poz(84, { sol: 2.3, solU: 1.45, sag: -1.75, sagU: 1.5, sagO: .45, eg: -.2, q: -.04, c0: 0, c1: 0 }, gir2); yield* bekle(130);
  yield* ayni(poz(130, { c0: 1.6, c1: 1.6, c2: 1.6, c3: 1.6 }, geri), (function* () { yield* poz(120, { y: 7, x: 5, eg: .1, sol: 2.3, sag: 2.3, solU: 1, sagU: 1, sagO: 0, goz: 1.13, ag: .7, bakY: 0 }, cik2); yield* poz(120, { y: 0, x: 7 }, gir2); yield* poz(84, { q: .2, ag: 0 }, cik2); yield* poz(170, { q: 0, sol: .5, sag: .5, eg: 0 }, geri); })());
  yield* bekle(200);
  // yüzünü kapatır, camlar kendiliğinden yerine oturur
  yield* poz(230, { yon: -.1, sol: -1.9, sag: -1.9, solO: .46, sagO: .46, solU: 1.36, sagU: 1.36, q: .1, bakX: 0, bakY: .2, goz: .05 }, ara);
  yield* ayni(surer(900, t => { P.yon = -.1 + .10 * sin(t / 95) * Math.min(1, t / 100) * Math.min(1, (900 - t) / 200); }), ...['c0', 'c1', 'c3', 'c2'].map((k, i) => sonra(260 + 120 * i, poz(190, { [k]: 0 }, geri))));
  yield* poz(170, { sol: .4, solO: 0, solU: 1, goz: 1, bakX: -.9, yon: -.5 }, ara); yield* bekle(260); yield* kirp(); yield* poz(170, { sag: .4, sagO: 0, sagU: 1, bakX: 0, yon: 0 }, ara); P.gul = 1; yield* bekle(430); P.gul = 0; yield* yerles(260);
})());

// ---------- alevi büyür, söndüremez, kül olur, külünden doğar ----------
const sure = (k, ms) => surer(ms, t => { P[k] = t / 1000; });
function* kosar(ms, x0, x1, kk, f) { const d = Math.sign(x1 - x0), c = ADIM.kos, tur = Math.abs(x1 - x0) / c.yol; yield* surer(ms, (t, u) => { const k = kk * Math.min(1, t / 70) * Math.min(1, (ms - t) / 90 + .25), al = P.alev; adimla(c, d, tur * u, k); P.x = x0 + (x1 - x0) * (u < .5 ? 2 * u * u * .35 + u * .65 : u * .65 + (1 - 2 * (1 - u) * (1 - u)) * .35); P.alev = al; if (f) f(t, u, d); }); }
kaydet('yanma', (function* () {
  P.on = 1;  yield* poz(190, { alev: 1.38 }, geri); yield* bekle(140); yield* poz(230, { alev: 1.85 }, geri); yield* bekle(60);
  yield* ayni(poz(110, { bakY: -1 }, cik2), sonra(50, poz(220, { eg: -.11, yon: 0 }, ara))); yield* bekle(250); yield* kirp(); yield* poz(70, { goz: 1.14 }, cik2); yield* bekle(80);
  yield* poz(110, { sol: 2.55, sag: 2.55, solU: 1.4, sagU: 1.4, eg: 0, goz: 1 }, cik2);
  for (let i = 0; i < 3; i++) { yield* poz(66, { sol: 2.92, sag: 2.92, solU: 2.3, sagU: 2.3, alev: .72, dik: .55, q: .08, goz: .3 }, gir2); yield* bekle(34); yield* poz(150, { sol: 2.5, sag: 2.5, solU: 1.5, sagU: 1.5, alev: 1.9 + .14 * i, dik: 1, q: -.02, goz: 1.05 }, geri); }
  // eli yanar, bakar
  yield* poz(130, { sol: 1.02, sag: 1.02, solU: 1.05, sagU: 1.05, solO: .42, sagO: .42, bakY: .75, goz: 1, q: .03 }, cik2); yield* ayni(sure('duman', 640), (function* () { yield* poz(100, { bakX: -.7 }, cik2); yield* bekle(150); yield* poz(130, { bakX: .7 }, ara); })()); P.duman = -1;
  yield* poz(80, { goz: 1.15, ag: .85, bakX: 0, bakY: 0, sol: 2.6, sag: 2.6, solO: 0, sagO: 0, q: -.07, alev: 2.15 }, cik2); yield* bekle(70);
  const pan = (t, u, d) => { P.sol = 2.6 + .45 * sin(t / 26); P.sag = 2.6 + .45 * sin(t / 26 + 2); P.ag = .8; P.goz = 1.13; P.alev = 2.1 + .18 * sin(t / 37); };
  yield* kosar(620, 0, 88, 1, pan); yield* poz(90, { eg: -.16, q: .09 }, cik2); yield* kosar(560, 88, 0, 1, pan); Object.assign(P, { ...AYAK, y: 0 });
  // yandaki simgeyi kapıp yelpaze yapar: simge −38'de elinin üstündedir
  yield* poz(120, { yon: .3, eg: -.05, q: .08, sol: 1.2, sag: 1.45, sagU: 1.2, ag: .3, bakX: .8, goz: 1, x: 0 }, cik2); yield* poz(90, { sag: 1.7, sagU: 1.5 }, cik2);
  yield* poz(230, { ikX: -13, ikY: 12, ikE: .16, sag: 1.75, sagU: 1.35, sagO: .1, yon: .12, bakY: -.7, bakX: 0, ag: 0 }, geri); yield* bekle(60);
  for (const a of [2.45, 2.85, 3.25]) { yield* poz(110, { ikE: .42, ikX: -10, ikY: 13, sag: 1.95, eg: .06, fitE: .25 }, ara); yield* ayni(poz(100, { ikE: -.55, ikX: -18, ikY: 15, sag: 2.05, eg: -.05, fitE: -.55 }, gir2), sonra(50, poz(150, { alev: a }, geri))); }
  yield* poz(110, { ikE: 0, fitE: 0, eg: 0, goz: 1.12 }, ara); yield* bekle(130);
  yield* poz(250, { ikX: 0, ikY: 0, sag: .8, sagU: 1, sagO: 0, goz: 1 }, ara); yield* poz(110, { sol: .3, sag: .3, yon: .12, bakY: 0 }, ara);
  // kendi yaptığını anlar: kameraya bakar, kımıldamaz
  yield* poz(150, { yon: 0, bakX: 0, bakY: 0, q: 0 }, ara); yield* bekle(430); yield* kirp(); yield* bekle(170);
})(), { kadraj: [9, 24] });
kaydet('dogus', (function* () {
  P.yon = 0; P.var = 0; P.alev = 0; P.g1 = P.g2 = 1; P.g1y = P.g2y = 12.6; const olc = surer(1500, t => { P.toz = t / 1000; });
  yield* ayni(olc, poz(170, { kul: 1 }, cik2), sonra(230, poz(170, { g1y: 5.6, g2y: 5.6 }, gir2)), sonra(400, poz(120, { g1y: 6.3, g2y: 6.3 }, cik2)), sonra(760, (function* () { yield* poz(50, { g1: .06, g2: .06 }, gir2); yield* bekle(50); yield* poz(90, { g1: 1, g2: 1 }, cik2); })()), sonra(1160, poz(240, { g2y: 1.9, g2: .75 }, gir2)));
  P.toz = -1; yield* poz(50, { g2: 0 }, gir2); yield* bekle(220); yield* poz(230, { g1y: 1.9, g1: .75 }, gir2); yield* poz(50, { g1: 0 }, gir2); P.g1 = 0; yield* bekle(620);
  // köz
  yield* poz(170, { alev: .20 }, cik2); yield* poz(190, { alev: .07 }, ara); yield* bekle(90); yield* poz(170, { alev: .32 }, cik2); yield* poz(150, { alev: .16 }, ara); yield* bekle(60);
  P.var = 1; P.by = .30; P.alev = .5; P.goz = .05; P.q = .1; P.sol = P.sag = 2.6; P.ic = -2; P.kul = .92; P.kafa = .8;
  yield* ayni(poz(190, { ic: 13, by: .55, q: -.14 }, cik2), poz(160, { kul: .62 }, cik2)); yield* poz(170, { ic: 0 }, gir2); yield* poz(76, { q: .24, sol: 1.1, sag: 1.1 }, cik2); yield* poz(170, { q: 0, sol: .4, sag: .4, goz: 1 }, geri); yield* bekle(150); yield* kirp(); yield* bekle(90);
  yield* ayni(sure('silk', 640), surer(460, (t, u) => { const o = Math.min(1, t / 60) * Math.min(1, (460 - t) / 110); P.yon = o * .85 * sin(t / 25); P.sol = .4 + o * (.9 + .5 * sin(t / 25)); P.sag = .4 + o * (.9 - .5 * sin(t / 25)); P.goz = o > .3 ? .05 : 1; }), poz(420, { kul: 0 }, ara), sonra(60, poz(300, { kafa: 0 }, ara))); P.silk = -1; P.kul = P.kafa = 0;
  yield* poz(150, { by: .80, q: -.06, alev: .8 }, geri); yield* bekle(110); yield* poz(190, { by: 1, q: -.03, alev: 1 }, geri); yield* poz(90, { q: 0 }, ara);
  // üstünü başını düzeltir, hiçbir şey olmamış gibidir
  for (const s of [1, -1]) yield* poz(120, { sol: s > 0 ? -.7 : .3, sag: s > 0 ? .3 : -.7, solO: s > 0 ? .5 : 0, sagO: s > 0 ? 0 : .5, bakY: .6, bakX: -.4 * s }, ara); yield* poz(130, { ...EL, bakX: 0, bakY: 0 }, ara); yield* bekle(170); yield* kirp(); yield* yerles(260);
})(), { kadraj: [9, 6] });

// ---------- garson: simgeyi başında taşır, devrilmesin diye altında koşturur ----------
const TEPSI = { dik: .25, alev: .5, bakY: -.55 };
kaydet('garson', (function* () {
  yield* poz(210, { yon: 0, q: .17, sol: 2.55, sag: 2.55, solU: 1.2, sagU: 1.2, bakY: -.5 }, ara);
  yield* poz(290, { ikY: 27.5, ...KALDIR, solU: 1.95, sagU: 1.95, q: -.07, bakY: -1, dik: .5 }, cik2); yield* poz(130, { ikY: 26.4, q: 0, ...TEPSI }, ara); yield* bekle(150);
  yield* poz(210, { sol: 1.62, sag: 1.62, solU: 1.05, sagU: 1.05, bakY: 0 }, geri); P.gul = 1; yield* bekle(430); P.gul = 0;
  P.on = 1; // adımlarken simge geriden gelir; açı ve kayma yaylı
  let e = 0, he = 0; const KOL = t => { P.sol = 1.62 + Math.max(-.6, Math.min(.6, -P.ikE * 1.5)); P.sag = 1.62 + Math.max(-.6, Math.min(.6, P.ikE * 1.5)); };
  const git = (ms, x0, x1, c, k, e1, kay1) => { const d = Math.sign(x1 - x0), e0 = P.ikE, k0 = P.ikX - P.x, tur = Math.abs(x1 - x0) / c.yol; return surer(ms, (t, u) => { adimla(c, d, tur * u, k * Math.min(1, t / 90) * Math.min(1, (ms - t) / 90)); Object.assign(P, TEPSI); P.bakX = Math.sign(e1 || d) * .5; P.x = x0 + (x1 - x0) * (c === ADIM.yur ? u : ara(u) * .5 + u * .5); P.ikE = e0 + (e1 - e0) * yum(u) + .02 * sin(t / 45); P.ikX = P.x + k0 + (kay1 - k0) * yum(u); P.ikY = 26.4 + .8 * Math.abs(sin(2 * PI * tur * u)) - 5 * Math.abs(P.ikE) ** 1.5; KOL(t); }); };
  yield* git(760, 0, 20, ADIM.yur, 1, .10, 1.5); yield* git(260, 20, 25, ADIM.yur, 1, .40, 8); P.goz = 1.14; yield* git(300, 25, 44, ADIM.kos, .8, -.05, -1); yield* git(210, 44, 46, ADIM.yur, .6, -.42, -9); yield* git(430, 46, 6, ADIM.kos, .9, .06, 2); yield* git(200, 6, 4, ADIM.yur, .6, .40, 9); yield* git(230, 4, 12, ADIM.kos, .6, -.12, -2); yield* git(210, 12, 0, ADIM.kos, .5, .10, 1);
  Object.assign(P, AYAK); P.y = 0; yield* surer(520, (t, u) => { const o = Math.exp(-t / 170); P.ikE = .10 * o * cos(t / 48); P.ikX = 1 * o * cos(t / 48); P.ikY = 26.4; P.eg = -.05 * o * cos(t / 48); P.q *= .8; P.yon *= .8; P.bakX *= .9; KOL(t); });
  Object.assign(P, { ikE: 0, ikX: 0, eg: 0 }); yield* poz(120, { goz: 1, bakX: 0, yon: 0, bakY: 0, sol: .5, sag: 1.62 }, ara); yield* kirp(); P.gul = 1; yield* bekle(330); P.gul = 0;
  P.on = 0; // selam verince tepsi önüne düşer, tam yerine
  yield* poz(260, { eg: .16, q: .17, sol: -.75, solO: .5, sag: .9, goz: .05 }, ara); yield* ayni(poz(210, { ikY: 0 }, gir2), poz(150, { ikE: .10 }, cik2)); yield* poz(60, { ikQ: .2, ikE: 0, q: .32 }, cik2); yield* poz(90, { ikY: 2.6, ikQ: 0 }, cik2); yield* poz(90, { ikY: 0 }, gir2); yield* poz(200, { eg: 0, q: .05, goz: 1, dik: 1, alev: 1 }, ara); yield* yerles(240);
})());

// ---------- mıknatıs: kaldırdığı simgeye yandaki gelip yapışır ----------
const AR = 39.2;
kaydet('miknatis', (function* () {
  yield* poz(210, { yon: 0, q: .17, sol: 2.55, sag: 2.55, solU: 1.2, sagU: 1.2, bakY: -.5 }, ara); yield* poz(290, { ikY: 24.6, ...KALDIR, q: -.08, bakY: -1, dik: .5 }, cik2); yield* poz(140, { ikY: 23.6, q: .01 }, ara); yield* poz(110, { bakY: 0 }, cik2); yield* bekle(240);
  // yandaki titrer, kopar, uçar, yapışır
  yield* ayni(surer(560, (t, u) => { P.ik2X = -3.2 * u * u + .7 * u * sin(t / 14); P.ik2E = -.10 * u * u + .03 * u * sin(t / 17); P.ik2Y = 1.2 * u * Math.abs(sin(t / 30)); }), sonra(180, poz(130, { bakX: .95, yon: .35 }, ara)));
  yield* ayni(poz(230, { ik2Y: 23.6, ik2X: 33 - AR }, gir2), poz(230, { ik2E: 0 }, ara), sonra(120, poz(90, { goz: 1.14 }, cik2)));
  yield* poz(66, { ikX: -5, ik2X: 28 - AR, ikE: -.05, ik2E: -.05, eg: -.10, q: .13, goz: .05, ikY: 22, ik2Y: 22 }, cik2); yield* poz(230, { ikX: 2, ik2X: 35 - AR, ikE: .09, ik2E: .09, ikY: 23.6, ik2Y: 20.6, eg: .13, q: .06, goz: 1 }, geri); yield* bekle(260);
  yield* ayni(poz(160, { ikX: 0, ik2X: 33 - AR, ikE: 0, ik2E: 0, ik2Y: 23.6, eg: 0 }, ara), poz(130, { bakX: 0, bakY: -.7, yon: 0 }, ara)); yield* kirp(); yield* bekle(120);
  // iki eliyle ayırmaya çalışır, her seferinde geri yapışır
  for (const [g, ms] of [[7, 300], [11, 360]]) {
    yield* ayni(surer(ms, (t, u) => { const o = cik2(u), z = sin(t / 13) * u; P.ikX = -g * .5 * o + z * .4; P.ik2X = 33 - AR + g * .5 * o - z * .4; P.ikE = -.12 * o; P.ik2E = .12 * o; P.q = .12 * o; P.goz = 1 - .95 * Math.min(1, u * 3); P.eg = .03 * z; P.sol = 2.96 - .22 * o; P.sag = 2.96 - .22 * o; }));
    yield* poz(60, { ikX: 1, ik2X: 32 - AR, ikE: .03, ik2E: -.03, sol: 2.96, sag: 2.96, q: -.03, goz: 1.14 }, gir2); yield* poz(110, { ikX: 0, ik2X: 33 - AR, ikE: 0, ik2E: 0, q: .02 }, geri); yield* bekle(170);
  }
  yield* poz(170, { q: .2, goz: .05, ikY: 20, ik2Y: 20 }, ara); yield* surer(420, (t, u) => { const z = sin(t / 11) * u; P.ikX = -7 * u + z * .7; P.ik2X = 33 - AR + 9 * u - z * .7; P.ikE = -.2 * u; P.ik2E = .2 * u; P.eg = -.10 * u + .02 * z; });
  // kopar: simgeler yerlerine savrulur, kendisi geriye oturur
  yield* ayni((function* () { yield* poz(150, { ikY: 30, ikX: -5 }, cik2); yield* poz(200, { ikY: 0, ikX: 0, ikE: 0 }, gir2); yield* poz(60, { ikQ: .14 }, cik2); yield* poz(150, { ikQ: 0 }, geri); })(), (function* () { yield* poz(170, { ik2Y: 32, ik2X: 3, ik2E: .5 }, cik2); yield* poz(220, { ik2Y: 0, ik2X: 0, ik2E: 0 }, gir2); yield* poz(60, { ik2Q: .14 }, cik2); yield* poz(150, { ik2Q: 0 }, geri); })(),
    (function* () { yield* poz(100, { eg: -.3, sol: 2.2, sag: 2.2, solU: 1, sagU: 1, goz: 1.14, ag: .6, y: 5, dik: 1 }, cik2); yield* poz(130, { y: 0, otur: 1, eg: -.1, q: .22, ag: 0 }, gir2); yield* poz(200, { q: .04, sol: .8, sag: .8, eg: 0 }, geri); })());
  yield* bekle(260); yield* poz(120, { ikX: .8, ik2X: -.8 }, ara); yield* surer(330, (t, u) => { P.ikX = .8 + 1.2 * u + .5 * sin(t / 12); P.ik2X = -.8 - 1.2 * u - .5 * sin(t / 12); });
  yield* poz(60, { ikX: 3.5, ik2X: -3.5 }, gir2); yield* poz(60, { ikQ: -.05, ik2Q: -.05, q: .1 }, cik2); yield* poz(130, { ikQ: 0, ik2Q: 0 }, geri); yield* bekle(420);
  yield* poz(170, { ikX: 0, ik2X: 0 }, geri); yield* poz(190, { otur: 0, q: .1 }, ara); yield* yerles(260);
})());

// ---------- kule: iki simgeyi üst üste dizer, kule durur, kendisi devrilir ----------
kaydet('kule', (function* () {
  yield* poz(210, { yon: 0, q: .17, sol: 2.55, sag: 2.55, solU: 1.2, sagU: 1.2, bakY: -.5 }, ara); yield* poz(290, { ikY: 24.6, ...KALDIR, q: -.08, bakY: -1, dik: .5 }, cik2); yield* poz(130, { ikY: 23.8, q: .01 }, ara);
  yield* poz(150, { yon: -.45, bakX: -.8, bakY: -.4 }, ara); yield* poz(150, { q: .13, ikY: 22, eg: .03 }, ara);
  // atar, üstüne konar
  yield* ayni(poz(370, { ikX: -AR }, duz), (function* () { yield* poz(200, { ikY: 44 }, cik2); yield* poz(170, { ikY: 32.2 }, gir2); })(), poz(370, { ikE: -2 * PI }, yum), poz(130, { q: -.08, sol: 2.2, sag: 2.2, solU: 1.1, sagU: 1.1, eg: -.07, dik: 1 }, cik2)); P.ikE = 0;
  yield* poz(60, { ik2Q: .10, ikY: 29, q: .02 }, cik2); yield* poz(150, { ik2Q: 0, ikY: 32.2, sol: .5, sag: .5, eg: 0 }, geri); yield* bekle(170);
  // kule e açısıyla sallanınca üstteki de onunla gider
  const kule = e => { P.ik2E = e; P.ikE = e * 1.55; P.ikX = -AR + 32.2 * sin(e) * 1.0 + 3 * e; P.ikY = 32.2 * cos(e) - 1.5 * Math.abs(e); };
  const salla = (ms, e0, e1, E = yum) => surer(ms, (t, u) => kule(e0 + (e1 - e0) * E(u)));
  yield* ayni(salla(420, 0, .17, gir2), sonra(170, poz(110, { goz: 1.14 }, cik2))); yield* ayni(salla(90, .17, .15), poz(90, { sol: 1.9, solU: 1.6, solO: .1, sag: .9, eg: -.12, x: -2, goz: 1 }, cik2)); yield* bekle(60); yield* ayni(salla(420, .15, -.02), poz(420, { eg: -.17, solU: 1.75 }, ara));
  yield* ayni(salla(330, -.02, -.19, gir2), sonra(120, poz(110, { goz: 1.14, eg: -.05, solU: 1.3 }, cik2))); yield* ayni(poz(120, { sol: 1.75, solU: 1.95, sagO: .1, eg: -.22, x: -5, goz: .05 }, cik2), salla(120, -.19, -.17)); yield* bekle(90); yield* ayni(salla(420, -.17, .03), poz(420, { eg: .04, x: -1, solU: 1.6 }, ara));
  yield* surer(620, t => kule(.05 * Math.exp(-t / 190) * cos(t / 60))); kule(0); P.ikE = 0;
  // el çeker, bekler, rahatlar
  yield* poz(160, { sol: .9, solU: 1, solO: .2, sag: .9, sagO: .2, eg: 0, x: 0, goz: 1.1 }, ara); yield* bekle(420); yield* poz(150, { ...EL, goz: 1, yon: 0, bakX: 0, bakY: 0 }, ara); P.gul = 1; yield* poz(170, { sol: 1.05, sag: 1.05, solU: .85, sagU: .85, q: -.04 }, geri); yield* bekle(560); P.gul = 0;
  // kendisi kalas gibi devrilir
  yield* poz(120, { goz: 1.1, sol: .3, sag: .3, q: 0 }, ara); yield* surer(560, (t, u) => { const a = PI / 2 * Math.pow(u, 2.6); P.tak = a; P.x = 14 * sin(a); P.y = -7.6 * (1 - cos(a)); }); yield* surer(260, (t, u) => { const z = Math.abs(sin(PI * 2 * u)) * (1 - u); P.tak = PI / 2 - .12 * z; P.y = -7.6 + 1.6 * z; }); P.tak = PI / 2; P.goz = 1; yield* bekle(330); yield* kirp(); yield* bekle(200);
  // üstteki simge yuvarlanıp yerine, onun üstüne düşer
  yield* ayni(poz(400, { ikX: 0 }, duz), poz(400, { ikE: 2 * PI }, yum), (function* () { yield* poz(170, { ikY: 41 }, cik2); yield* poz(230, { ikY: 0 }, gir2); })(), sonra(230, (function* () { P.goz = .05; yield* poz(150, { x: 0, tak: 0, y: 0 }, ara); })())); P.ikE = 0;
  yield* poz(60, { ikQ: .2, q: .34 }, cik2); yield* poz(220, { ikQ: 0 }, geri); yield* bekle(260); yield* poz(230, { q: 0, goz: 1 }, ara); yield* yerles(230);
})());

// ---------- bumerang: fırlattığı simge döner, başını sıyırır, ikincide yakalar ----------
kaydet('bumerang', (function* () {
  yield* poz(210, { yon: 0, q: .17, sol: 2.55, sag: 2.55, solU: 1.2, sagU: 1.2, bakY: -.5 }, ara); yield* poz(280, { ikY: 24.6, ...KALDIR, q: -.08, bakY: -1, dik: .5 }, cik2); yield* poz(130, { ikY: 23.8, q: .01 }, ara); yield* poz(130, { yon: .5, bakX: .9, bakY: -.4 }, ara); yield* bekle(110);
  P.ikM = 1; yield* poz(290, { ikX: -13, ikY: 22, ikE: -.55, eg: -.2, q: .12, sol: 2.2, sag: -2.8, goz: .6 }, ara); yield* bekle(90);
  const uc = (ms, x0, x1, y0, tepe, y1, a0, a1, ex = duz) => surer(ms, (t, u) => { P.ikX = x0 + (x1 - x0) * ex(u); P.ikY = y0 + (y1 - y0) * u + tepe * 4 * u * (1 - u); P.ikE = a0 + (a1 - a0) * u; });
  yield* ayni(uc(620, -13, 175, 22, 20, 46, -.55, 13, cik2), poz(110, { eg: .22, q: -.05, sag: 1.7, sagU: 1.35, sol: .2, solU: 1, goz: 1, dik: 1 }, gir2), sonra(160, poz(260, { eg: .02, sag: .6, sagU: 1, q: 0 }, geri)));
  // gurur duyar; simge geri gelmektedir
  yield* ayni(uc(1180, 175, 60, 46, 5, 34, 13, 31, gir2), (function* () { yield* poz(110, { yon: 0, bakX: 0, bakY: 0 }, ara); P.gul = 1; for (let i = 0; i < 2; i++) { yield* poz(90, { sol: -.35, sag: -.35, solO: .5, sagO: .5 }, cik2); yield* poz(90, { sol: .2, sag: .2 }, ara); } yield* poz(150, { sol: 1.05, sag: 1.05, solU: .85, sagU: .85, solO: 0, sagO: 0, q: -.04 }, geri); yield* bekle(200); P.gul = 0; yield* poz(90, { bakX: .95 }, cik2); yield* poz(80, { goz: 1.15, dik: 1.2 }, cik2); })());
  // son anda eğilir
  yield* ayni(uc(420, 60, -120, 34, 0, 26, 31, 42), poz(120, { q: .5, sol: 1.9, sag: 1.9, solU: 1, sagU: 1, dik: .4, alev: .5, goz: .05 }, cik2));
  yield* ayni(uc(1000, -120, -60, 26, 24, 30, 42, 53, u => u < .5 ? -.75 * sin(PI * u) : -.75 + 1.75 * gir2((u - .5) * 2)), (function* () { yield* bekle(170); yield* poz(120, { q: .3, goz: 1, bakX: .9, yon: .2 }, ara); yield* bekle(180); yield* poz(190, { q: 0, sol: .4, sag: .4, dik: 1, alev: 1, bakX: .8 }, geri); yield* poz(120, { bakX: -.2, yon: 0 }, ara); P.gul = 1; })());
  // öbür yandan gelir, tam yerine, üstüne iner
  yield* ayni(uc(230, -60, 0, 30, 3, 14, 53, 18 * PI, duz), sonra(110, (function* () { P.gul = 0; yield* poz(60, { goz: 1.15, bakX: -.9 }, cik2); })())); P.ikE = 0; yield* poz(80, { ikY: 0, q: .3, goz: .05 }, gir2); P.ikM = 0;
  yield* poz(66, { ikQ: .22, q: .48, sol: .5, sag: .5, alev: .6, bakX: 0 }, cik2); yield* poz(240, { ikQ: 0 }, geri); yield* bekle(420); yield* poz(90, { ikY: 3, ikE: .05, q: .4 }, cik2); yield* poz(90, { ikY: 0, ikE: 0, q: .46 }, gir2); yield* bekle(200); yield* poz(260, { q: 0, alev: 1, goz: 1 }, ara); yield* yerles(220);
})());

// ---------- şemsiye: üstüne kül yağınca simgeyi başına tutar, sonra hepsini kendine döker ----------
kaydet('semsiye', (function* () {
  yield* poz(210, { yon: 0, q: .17, sol: 2.55, sag: 2.55, solU: 1.2, sagU: 1.2, bakY: -.5 }, ara); yield* poz(300, { ikY: 25, ...KALDIR, solU: 1.8, sagU: 1.8, q: -.07, bakY: -.9, dik: .5 }, cik2); yield* poz(130, { ikY: 24, q: 0 }, ara); yield* poz(140, { sag: .8, sagU: 1, bakY: 0 }, ara);
  yield* ayni(surer(3000, t => { P.yag = t / 1000; }), sonra(500, poz(2300, { yigin: 1 }, duz)), (function* () { yield* bekle(330); yield* poz(120, { bakY: -.8, bakX: .3 }, ara); yield* bekle(260); P.gul = 1; yield* poz(120, { bakY: 0, bakX: 0 }, ara); yield* surer(1000, t => { P.eg = .05 * sin(t / 160); P.ikE = -.03 * sin(t / 160); P.ikX = 1.0 * sin(t / 160); }); P.gul = 0; yield* poz(110, { eg: 0, ikE: 0, ikX: 0 }, ara);
    // elini uzatıp bakar: dindi mi?
    yield* poz(150, { sag: 1.75, sagU: 1.5, bakX: .9, yon: .3 }, ara); yield* bekle(330); yield* poz(130, { sag: .8, sagU: 1, bakX: 0, yon: 0 }, ara); })()); P.yag = -1;
  yield* kirp(); yield* bekle(110); yield* poz(120, { sag: 2.96, sagU: 1.8 }, ara);
  // silkelemek için yana yatırır; kül öne, başına iner
  yield* ayni(poz(230, { ikE: .42, ikX: -14, ikY: 25, eg: -.06 }, ara), sonra(120, poz(200, { yigin: 0 }, gir2)), sonra(110, surer(760, t => { P.dok = t / 1000; })), sonra(330, poz(90, { goz: .05, q: .16 }, cik2)), sonra(400, poz(170, { kafa: 1, alev: .3 }, cik2)));
  P.dok = -1; yield* poz(90, { goz: 1 }, cik2); yield* bekle(520); yield* kirp(); yield* bekle(160);
  yield* poz(190, { ikE: 0, ikX: 0, ikY: 24, eg: 0 }, ara);
  yield* ayni(surer(640, t => { P.silk = t / 1000; }), surer(480, (t, u) => { const o = Math.min(1, t / 60) * Math.min(1, (480 - t) / 110); P.yon = o * .8 * sin(t / 25); P.goz = o > .3 ? .05 : 1; P.ikE = o * .05 * sin(t / 25); }), sonra(60, poz(300, { kafa: 0 }, ara))); P.silk = -1; P.kafa = 0;
  yield* poz(190, { ikY: 0, solU: 1, sagU: 1, sol: 1.7, sag: 1.7, q: .2, goz: .3, dik: .9 }, gir2); yield* poz(80, { ikY: 2.6, q: .1 }, cik2); yield* poz(100, { ikY: 0, goz: 1 }, gir2); yield* yerles(240);
})(), { kadraj: [9, 34] });

// ---------- geçit: simgeleri kaldırıp altlarından geçer, üçüncüsünü unutur. c0 çarptığı simgenin sarsılması ----------
kaydet('gecit', (function* () {
  P.on = 1; const yuru = (ms, x0, x1, tut) => { const tur = Math.abs(x1 - x0) / 20, d = Math.sign(x1 - x0); return surer(ms, (t, u) => { const k = .9 * Math.min(1, t / 100) * Math.min(1, (ms - t) / 110), e = { sol: P.sol, sag: P.sag, solU: P.solU, sagU: P.sagU, bakX: P.bakX, bakY: P.bakY }; adimla(ADIM.yur, d, tur * u, k); P.x = x0 + (x1 - x0) * u; Object.assign(P, e, tut(u)); }); };
  yield* yuru(520, 0, 12.5, u => ({ sol: .3 + .3 * sin(u * 9), sag: .3 - .3 * sin(u * 9), bakX: .8, bakY: 0 })); Object.assign(P, AYAK); P.y = 0;
  yield* poz(150, { yon: .5, q: .16, sag: 1.35, sagU: 1.05, bakY: .4, eg: .05 }, ara); yield* poz(280, { ikY: 25.5, sag: 2.55, sagU: 1.75, q: -.04, bakY: -.5, eg: 0, dik: .35, alev: .55 }, geri); yield* bekle(130);
  yield* yuru(760, 12.5, 39.2, u => ({ sag: 2.55 + .4 * u, sagU: 1.75, sol: .3 + 2.6 * yum(u), solU: 1 + .78 * yum(u), bakX: .7, bakY: -.2 })); Object.assign(P, AYAK); P.y = 0;
  yield* poz(170, { yon: .5, q: .13, sag: 1.5, sagU: 1.35, bakY: .3, sol: 2.8 }, ara); yield* poz(270, { ik2Y: 25.5, sag: 2.55, sagU: 1.75, q: -.04, bakY: -.4 }, geri); yield* bekle(90);
  yield* ayni(yuru(1050, 39.2, 78.4, u => ({ sag: 2.55 + .41 * u, sagU: 1.76, sol: u < .42 ? 2.9 - 1.0 * u : 2.48 - 1.9 * yum((u - .42) / .3 > 1 ? 1 : (u - .42) / .3), solU: 1.78 - .7 * yum(u), bakX: .7, bakY: -.2 })), sonra(440, (function* () { yield* poz(190, { ikY: 0 }, gir2); yield* poz(60, { ikQ: .16 }, cik2); yield* poz(90, { ikQ: 0, ikY: 2.4 }, cik2); yield* poz(90, { ikY: 0 }, gir2); })())); Object.assign(P, AYAK); P.y = 0;
  // kendinden memnun: kameraya bakar, gözü kapalı yürür
  yield* poz(170, { yon: 0, bakX: 0, bakY: 0, sol: .95, solU: .85, eg: 0, q: 0 }, geri); P.gul = 1; yield* bekle(430);
  yield* yuru(430, 78.4, 90.5, u => ({ sag: 2.96 + .1 * u, sagU: 1.76, sol: .5 - .5 * u, solU: 1, bakX: 0, bakY: -.1 })); Object.assign(P, AYAK); P.y = 0;
  P.gul = 0; yield* poz(50, { x: 91.8, q: -.16, eg: .09, goz: .05, c0: 1, sag: 1.9, sagU: 1.1, dik: .8 }, gir2);
  const tit = surer(620, (t, u) => { P.c0 = Math.exp(-t / 150) * cos(t / 34); }), as = surer(760, (t, u) => { P.ik2Y = 25.5 + .8 * sin(t / 60) * (1 - u); P.ik2E = .07 * sin(t / 95) * u; });
  yield* ayni(tit, as, (function* () { yield* poz(130, { x: 84, y: 5, eg: -.26, q: -.05, sol: 1.9, sag: 1.9, goz: 1.12, ag: .6 }, cik2); yield* poz(140, { x: 78.4, y: 0, otur: 1, eg: -.08, q: .22, ag: 0 }, gir2); yield* poz(180, { q: .04, sol: .8, sag: .8, eg: 0 }, geri); yield* sersem(300); })()); P.c0 = 0;
  // elinden bıraktığı simge hâlâ havadadır; bakar, düşer
  yield* poz(110, { bakX: 0, bakY: -1, goz: 1.14 }, cik2); yield* bekle(260); P.on = 0; yield* poz(150, { ik2Y: 0, ik2E: 0 }, gir2); yield* poz(66, { ik2Q: .2, q: .5, goz: .05, bakY: 0, alev: .5, dik: .6 }, cik2); yield* poz(230, { ik2Q: 0 }, geri); yield* bekle(420);
  yield* poz(90, { ik2Y: 3, ik2E: .05 }, cik2); yield* poz(90, { ik2Y: 0, ik2E: 0 }, gir2); yield* bekle(240); yield* poz(260, { otur: 0, q: 0, alev: 1, dik: 1, goz: 1 }, ara); yield* yerles(200);
})());

// ---------- domino: tepesinde zıplar, simgeler sırayla hoplar, dalga dönüp onu da atar. c0 giden, c1 dönen dalga ----------
kaydet('domino', (function* () {
  yield* poz(120, { bakY: .7 }, cik2); yield* bekle(130); yield* poz(130, { bakX: -.8, bakY: .1, yon: -.3 }, ara); yield* bekle(150); yield* poz(170, { bakX: .8, yon: .3 }, ara); yield* bekle(150); P.gul = 1; yield* poz(120, { bakX: 0, yon: 0 }, ara); yield* bekle(170); P.gul = 0;
  yield* poz(160, { ...ust(.12), q: .22, sol: -.5, sag: -.5 }, cik2); yield* bekle(50);
  yield* ayni((function* () { yield* poz(60, { ikQ: 0 }, gir2); yield* poz(90, { ikQ: -.05 }, cik2); yield* poz(140, { ikQ: 0 }, ara); })(), (function* () { yield* poz(310, { y: TEPE + 27 }, cik2); yield* poz(60, {}, duz); yield* poz(190, { y: TEPE }, gir2); })(), poz(140, { q: -.12, sol: 2.7, sag: 2.7 }, cik2), sonra(360, poz(130, { q: .1, sol: 2.2, sag: 2.2, goz: .4 }, cik2)));
  yield* ayni(poz(1050, { c0: 1 }, duz), (function* () { yield* poz(66, { ...ust(.30), q: .28, sol: 1.2, sag: 1.2 }, cik2); yield* poz(90, { ...ust(-.04), q: 0, goz: 1 }, cik2); yield* poz(130, { ...ust(0), sol: .6, sag: .6 }, ara); yield* poz(110, { bakX: .95, yon: .4 }, ara); yield* bekle(200); P.gul = 1; yield* poz(170, { bakX: 0, yon: 0, sol: 1.05, sag: 1.05, solU: .85, sagU: .85, q: -.03 }, geri); })());
  yield* bekle(330); P.gul = 0;
  yield* ayni(poz(980, { c1: 1 }, duz), (function* () { yield* bekle(170); yield* poz(90, { bakX: -.95, yon: -.35 }, cik2); yield* bekle(200); yield* poz(120, { bakX: .95, yon: .35 }, ara); yield* bekle(130); yield* poz(90, { goz: 1.15, dik: 1.25, bakX: 0, yon: 0 }, cik2); yield* poz(110, { sol: 1.7, sag: 1.7, solU: 1, sagU: 1, q: .08 }, cik2); })());
  // kendi altındaki de hoplar
  yield* ayni((function* () { yield* poz(110, { ikY: 13 }, cik2); yield* poz(150, { ikY: 0 }, gir2); yield* poz(60, { ikQ: .1 }, cik2); yield* poz(150, { ikQ: 0 }, geri); })(), (function* () { yield* poz(400, { y: TEPE + 47 }, cik2); yield* poz(370, { y: TEPE }, gir2); })(), sonra(40, poz(690, { tak: 2 * PI }, yum)), poz(110, { q: -.18, sol: 2.8, sag: 2.8, ag: .85 }, cik2)); P.tak = 0;
  yield* poz(80, { ...ust(.22), q: .3, sol: 1.2, sag: 1.2, ag: 0, goz: .3 }, cik2); yield* poz(220, { ...ust(0), q: 0, sol: .4, sag: .4, goz: 1 }, geri); yield* sersem(560); yield* poz(200, { ...SAKIN, y: TEPE }, ara); P.c0 = P.c1 = 0;
})(), { bas: UST });

// ---------- küçük alev huyları ----------
kaydet('hapsir', (function* () {
  yield* poz(170, { goz: .5, bakY: -.4, eg: -.05 }, ara); yield* bekle(120); yield* poz(130, { eg: -.12, ag: .35, goz: .3, q: -.03, sol: .7, sag: .7 }, cik2); yield* bekle(90); yield* poz(210, { eg: -.21, ag: .6, q: -.08, goz: .05, sol: 1.1, sag: 1.1, dik: 1.15 }, cik2); yield* bekle(130);
  yield* ayni(poz(76, { eg: .24, q: .22, ag: .15, sol: -.5, sag: -.5, dik: .8 }, gir2), poz(110, { alY: 11, alX: 4, alev: .8 }, cik2)); yield* ayni(poz(230, { q: .04, eg: .08, ag: 0, sol: .4, sag: .4, goz: 1 }, geri), poz(260, { alY: 12.5, alX: 2 }, ara));
  yield* poz(110, { eg: 0, bakY: -1, goz: 1.12, dik: 1 }, cik2); yield* surer(420, t => { P.alY = 12.5 + .7 * sin(t / 70); P.alX = 2 * (1 - yum(t / 420)); }); yield* poz(190, { alY: 0, alX: 0 }, gir2); yield* poz(70, { q: .13, goz: .05, alev: 1.2, dik: .8 }, cik2); yield* poz(200, { q: 0, goz: 1, alev: 1, dik: 1, bakY: 0 }, geri); yield* yerles(170);
})(), { kadraj: [2, 12] });
kaydet('inat', (function* () {
  for (const [s, ms] of [[1, 230], [-1, 200], [1, 150]]) { yield* ayni(poz(ms, { yon: .6 * s, bakX: .8 * s }, ara), sonra(70, poz(ms, { fitE: -1.0 * s }, geri))); yield* bekle(ms + 60); if (s < 0) yield* poz(80, { bakY: -.8 }, cik2); }
  yield* poz(110, { bakX: 0, yon: 0, goz: .45, bakY: 0 }, ara); yield* bekle(330); yield* poz(130, { bakY: -.9, sol: 2.5, solU: 1.6, goz: .8 }, cik2);
  yield* poz(90, { sol: 2.86, solU: 2.15, fitE: .1, q: .05 }, gir2); yield* poz(90, { solU: 1.8, sol: 2.7 }, ara); yield* poz(80, { sol: 2.86, solU: 2.15, fitE: 0, q: .06, alev: .85 }, gir2); yield* poz(170, { sol: .3, solU: 1, q: 0, alev: 1, bakY: 0, goz: 1 }, ara); yield* bekle(380);
  yield* poz(110, { fitE: -.9 }, geri); yield* bekle(90); yield* poz(90, { bakY: -.9, bakX: -.5 }, cik2); yield* poz(120, { fitE: 0 }, geri); yield* poz(120, { bakY: 0, bakX: 0, goz: .5 }, ara); yield* bekle(260); yield* yerles(200);
})());
kaydet('nobet', (function* () {
  yield* poz(520, { goz: .45, alev: .7, eg: .03, dik: .9 }, ara); yield* poz(140, { goz: .8, eg: 0 }, cik2); yield* bekle(160); yield* poz(620, { goz: .05, alev: .36, eg: .13, dik: .7, q: .03, bakY: .3 }, ara); yield* bekle(330); yield* poz(420, { eg: .33, alev: .28, q: .06 }, gir2);
  yield* ayni(poz(90, { alev: 1.9, dik: 1.25, goz: 1.15, eg: -.12, q: -.10, sol: 1.6, sag: 1.6, bakY: 0 }, geri), poz(130, { y: 5 }, cik2)); yield* poz(130, { y: 0 }, gir2); yield* poz(76, { q: .13, eg: 0 }, cik2); yield* poz(190, { q: 0, alev: 1.1, dik: 1.05, sol: .4, sag: .4 }, geri); yield* poz(120, { bakX: -.9, goz: 1.05 }, cik2); yield* bekle(210); yield* poz(130, { bakX: .9 }, ara); yield* bekle(230); yield* poz(110, { bakX: 0 }, ara); yield* kirp(); yield* yerles(260);
})(), { kadraj: [2, 12] });

// ---------- uyku ----------
const UYKU = { otur: 1, goz: .05, eg: -.17, yon: -.3, sol: .42, sag: .2, alev: .52, dik: .8, q: .045, on: 1, y: 0 };
kaydet('uyuBas', (function* () {
  P.on = 1; yield* ayni(poz(240, { q: -.05, dik: 1.05, ag: .55, goz: .3, sol: .7, sag: .7, bakY: -.4 }, ara)); yield* bekle(260); yield* poz(200, { q: 0, ag: 0, goz: .7, sol: .3, sag: .3, bakY: 0 }, ara);
  yield* poz(160, { q: .15 }, cik2); yield* poz(130, { otur: 1, q: .11 }, ara); yield* poz(220, { q: .02, sol: .5, sag: .4 }, geri);
  yield* poz(420, { goz: .42, eg: -.1, yon: -.2, alev: .8 }, ara); yield* poz(130, { goz: .8, eg: -.03 }, cik2); yield* bekle(200); yield* poz(620, UYKU, ara);
})());
kaydet('uyur', surer(4000, (t, u) => { const n = (1 - cos(2 * PI * u)) / 2; P.q = .045 + .045 * n * 0 + .035 * (cos(2 * PI * u) - 1) / 2; P.eg = -.17 + .02 * n; P.alev = .52 + .06 * n; P.ag = .16 * Math.max(0, sin(2 * PI * u)); P.sol = .42 + .08 * n; }), { bas: UYKU, dongu: true });
kaydet('uyan', (function* () {
  yield* poz(150, { goz: 1.1, eg: 0, q: -.07, dik: 1.25, alev: 1.15, yon: 0, sol: .8, sag: .8 }, yum); yield* bekle(200); yield* kirp(); yield* poz(150, { otur: 0, q: .14 }, ara); yield* poz(90, { q: .1, alev: 1 }, yum);
  yield* poz(420, { q: -.13, sol: 2.75, sag: 2.75, solU: 1.12, sagU: 1.12, ag: .7, goz: .05, dik: 1.1 }, ara); yield* bekle(240); yield* poz(330, SAKIN, ara);
})(), { bas: UYKU });

// ---------- çubuk inerken havada kalır, sonra düşer; çubuk gelince onunla fırlar ----------
kaydet('havada', (function* () {
  P.on = 1; yield* poz(170, { sol: 1.45, sag: 1.45, goz: 1.14, dik: 1.25, yon: 0 }, cik2); yield* poz(120, { bakY: 1 }, cik2); yield* bekle(240); yield* poz(110, { bakY: -.05 }, cik2); yield* bekle(260); yield* kirp();
  yield* ayni(poz(120, { sol: 2.85, sag: 2.85, q: -.13, ag: .55 }, cik2), poz(300, { y: -104 }, gir2));
})());
kaydet('gel', (function* () {
  P.on = 1; yield* poz(200, { y: 15, q: -.12, sol: 2.5, sag: 2.5, ag: .55, dik: 1.15, yon: 0 }, cik2); yield* poz(200, { y: 0, q: -.04, sol: 2.7, sag: 2.7 }, gir2); yield* poz(84, { q: .21, sol: 1.1, sag: 1.1, ag: 0 }, cik2); yield* yerles(320);
})(), { bas: { y: -2, on: 1 } });

// ---------- uygulamalara özel gösteriler: simgenin tepesinde başlar ve biter ----------
// Eşyayı arkasından çıkarır: gövdesinin yanından dolanıp önüne gelir. koy: aynı yoldan geri saklar
const YER = { kol: { nX: 0, nY: -13, nZ: 5, nE: 0, nD: 0, nK: 0 }, telefon: { nX: 9, nY: -12, nZ: 9, nE: 0, nD: 0, nK: 0 }, kitap: { nX: 0, nY: -13.5, nZ: 5, nE: 0, nD: 0, nK: .62 }, dizustu: { nX: 0, nY: -13.5, nZ: 1.4, nE: 0, nD: 0, nK: 0 }, kova: { nX: -2.5, nY: -13, nZ: 1.6, nE: 0, nD: 0, nK: 0 } };
function dolan(h, s, yan, u) { P.nX = h.nX + yan * 13.5 * sin(PI * Math.min(1, u * 1.02)) * (1 - .25 * u); P.nY = 7 + (h.nY - 7) * u; P.nZ = 9 + (h.nZ - 9) * u + 2.5 * sin(PI * u); P.nS = s * (.25 + .75 * Math.min(1, u * 1.35)); P.nE = yan * .5 * sin(PI * u) + (h.nE || 0) * u; }
function* cikar(ne, s = 1, o = {}, yan = 1, ms = 330) {
  const h = { ...YER[ne], ...o }, el = yan > 0 ? 'R' : 'L'; yield* poz(130, { [yan > 0 ? 'sag' : 'sol']: -.2, [yan > 0 ? 'sagO' : 'solO']: -.95, yon: .35 * yan, bakX: .8 * yan, q: .07 }, cik2); yield* bekle(60);
  P.ne = ne; P['tu' + el] = 1; dolan(h, s, yan, 0); yield* ayni(surer(ms, (t, u) => dolan(h, s, yan, cik2(u))), poz(ms * .8, { q: -.05, yon: .06, bakX: 0, sagO: 0, solO: 0 }, ara), sonra(ms * .5, poz(ms * .5, { tuL: 1, tuR: 1 }, yum))); Object.assign(P, h); yield* poz(120, { q: .05 }, cik2); yield* poz(130, { q: 0 }, ara);
}
function* sakla(yan = -1, ms = 280) { const h = { nX: P.nX, nY: P.nY, nZ: P.nZ, nE: P.nE }, s = P.nS; yield* ayni(surer(ms, (t, u) => dolan(h, s, yan, 1 - yum(u))), poz(ms * .6, { tuL: 0, tuR: 0, yon: .3 * yan, bakX: .7 * yan }, ara)); P.ne = ''; P.nS = 1; P.nE = 0; }
const YT = () => ({ ...SAKIN, y: TEPE });
// başına takar: iki eliyle yukarıda belirir, iner, oturur
function* tak(bs, ms = 300) { yield* poz(150, { q: .1, sol: 1.2, sag: 1.2, bakY: -.6 }, cik2); P.bs = bs; P.bsY = 15; P.bsS = .05; yield* ayni(poz(190, { bsS: 1 }, geri), poz(190, { sol: 2.75, sag: 2.75, solU: 1.5, sagU: 1.5, q: -.07, bakY: -1 }, cik2)); yield* bekle(90); yield* poz(ms * .6, { bsY: 0, sol: 2.0, sag: 2.0, solU: 1.15, sagU: 1.15, bakY: 0, dik: .9 }, gir2); yield* poz(70, { q: .13, bsY: -.8, goz: .3 }, cik2); yield* poz(200, { q: 0, bsY: 0, goz: 1 }, geri); }
function* cikart(ms = 260) { yield* poz(120, { sol: 2.0, sag: 2.0, solU: 1.15, sagU: 1.15, q: .06 }, cik2); yield* poz(ms, { bsY: 15, sol: 2.75, sag: 2.75, solU: 1.5, sagU: 1.5, q: -.06, bakY: -.7, dik: 1 }, cik2); yield* poz(140, { bsS: .02 }, gir2); P.bs = ''; P.bsS = 1; P.bsY = 0; }
// kendi yerinde gülme: gövdesi zıplar, y taban
function* gul(ms, y0, k = 1) { P.gul = 1; const b = { q: P.q, eg: P.eg }; yield* surer(ms, (t, u) => { const o = Math.min(1, t / 120) * Math.min(1, (ms - t) / 160), z = sin(2 * PI * 5.6 * t / 1000); P.ag = o * k * (.8 + .16 * z); P.q = b.q + o * k * (.04 + .055 * z); P.y = y0 + o * k * Math.max(0, -z) * 1.1; P.eg = b.eg + o * .06 * k * sin(t / 150); P.bakY = -.3 * o; }); P.ag = 0; P.gul = 0; P.y = y0; }
// iki ayağının üstünde yana yatar (dönme merkezi ayakları)
const yat = a => { P.tak = a; P.x = 16 * sin(a); return 16 * (cos(a) - 1); };
const SARS = (ms, g, h = 17) => surer(ms, (t, u) => { P.ikE = g * (1 - u) * sin(t / h); });

// ---------- klasör: içine dalar, eşeler, kâğıtlar ve dosyalar iki yana uçar, yüzünde dosyayla çıkar ----------
kaydet('klasor', (function* () {
  yield* poz(150, { bakY: .95, eg: .05, q: .06 }, ara); yield* bekle(170); for (const s of [1, -1]) { yield* poz(90, { bakX: .5 * s, bakY: .9 }, ara); yield* bekle(80); }
  yield* poz(150, { q: .2, bakX: 0, sol: -.4, sag: -.4, ikQ: .05, y: TEPE - 1.6 }, cik2); yield* bekle(40);
  yield* ayni((function* () { yield* poz(200, { y: TEPE + 17 }, cik2); P.on = 0; yield* poz(230, { y: 9.5 }, gir2); })(), sonra(70, poz(320, { tak: PI }, yum)), sonra(300, poz(130, { alev: .02, dik: .4 }, cik2)), poz(170, { q: -.12, sol: 2.7, sag: 2.7, goz: .5 }, cik2), poz(200, { ikQ: 0 }, geri));
  yield* poz(66, { ikQ: .13, y: 7.5 }, cik2); yield* poz(170, { ikQ: -.03, y: 9.5 }, geri);
  // eşeleme: ayakları havada tepinir, her tekmede bir şey fırlar
  const tur = ['dosya', 'dosya', 'kagit', 'dosya', 'dosya', 'kagit', 'kagit', 'dosya', 'dosya', 'dosya', 'kagit', 'dosya', 'dosya', 'kagit'], r = (i, a) => { const v = sin(i * 12.9898 + a * 78.233) * 43758.5453; return v - Math.floor(v); };
  const at = function* (i) { const yon = i % 2 ? 1 : -1, c = yeni(tur[i], yon * 5, 6 + 3 * r(i, 1), TEPE - 7, { s: .7 }), ms = 860 + 260 * r(i, 2), x1 = yon * (22 + 21 * r(i, 3)), tepe = 58 + 24 * r(i, 4), z0 = c.z, vz = (tepe - z0), e1 = yon * (2.2 + 4 * r(i, 5)), d1 = (r(i, 6) - .5) * 1.7; yield* surer(ms, (t, u) => { c.x = yon * 5 + (x1 - yon * 5) * (1 - Math.pow(1 - u, 1.35)); const w = u < .42 ? cik2(u / .42) : 1 - gir2((u - .42) / .58) * 1.42; c.z = z0 + vz * w; c.e = e1 * u; c.d = d1 * u; c.k = .5 * sin(u * 5 + i); c.s = (tur[i] === 'dosya' ? 1.02 : .98) * Math.min(1, .75 + u * 2) * Math.min(1, (1 - u) / .14); }); c.s = 0; };
  yield* ayni(...tur.map((_, i) => sonra(60 + i * 105, at(i))), surer(1680, (t, u) => { const o = Math.min(1, t / 90) * Math.min(1, (1680 - t) / 160), f = t / 52; P.aE = o * .85 * sin(f); P.bE = -o * .85 * sin(f); P.aY = o * 2.4 * Math.max(0, sin(f)); P.bY = o * 2.4 * Math.max(0, -sin(f)); P.ikE = o * .075 * sin(t / 52 + .7); P.ikQ = o * .045 * sin(t / 26); P.x = o * 1.5 * sin(t / 104); P.y = 9.5 + o * 1.2 * sin(t / 52 + 1); }));
  Object.assign(P, AYAK, { ikE: 0, ikQ: 0, x: 0 }); yield* bekle(130);
  yield* poz(240, { y: -6, q: .45, alev: 0 }, gir2); Object.assign(P, { var: 0, tak: 0, eg: 0, ikE: 0 }); yield* bekle(60);
})(), { bas: UST, kadraj: [34, 37] });
kaydet('klasor2', (function* () {
  yield* bekle(260);
  for (const e of [.05, -.06]) { yield* poz(70, { ikE: e, ikQ: -.03 }, cik2); yield* poz(80, { ikE: 0, ikQ: 0 }, gir2); yield* bekle(60); }
  // ağzına kadar dolan simgeden fırlar; yüzünde dosya vardır, önünü göremez
  yield* poz(110, { ikQ: .14 }, cik2); Object.assign(P, { var: 1, y: 3, ne: 'dosya', nX: 0, nY: -13, nZ: OLCU.yuz, nE: .1, nS: 1.62, sol: 2.6, sag: 2.6, q: -.05, dik: 1, alev: .3 });
  yield* ayni((function* () { yield* poz(330, { y: TEPE + 13 }, cik2); P.on = 1; yield* poz(180, { y: TEPE }, gir2); })(), poz(200, { alev: 1 }, ara), poz(120, { ikQ: -.08 }, cik2), sonra(130, poz(170, { ikQ: 0 }, ara))); yield* poz(80, { ...ust(.09), q: .2, sol: 1.3, sag: 1.3 }, cik2); yield* poz(200, { ...ust(0), q: 0 }, geri); yield* bekle(170);
  const c = ADIM.yur; for (const [x0, x1, ms] of [[0, 6.5, 420], [6.5, -7, 620]]) { const d = Math.sign(x1 - x0), n = Math.abs(x1 - x0) / 9; yield* surer(ms, (t, u) => { adimla({ ...c, yol: 9 }, d, n * u, .8 * Math.min(1, t / 80) * Math.min(1, (ms - t) / 80)); P.y += TEPE; P.x = x0 + (x1 - x0) * u; P.yon = .1 * d; P.sol = 1.35 + .3 * sin(t / 60); P.sag = 1.35 + .3 * sin(t / 60 + 2); P.nE = .1 + .06 * sin(t / 90); }); }
  Object.assign(P, AYAK); P.y = TEPE; yield* surer(430, (t, u) => { const o = sin(PI * u); P.eg = -.24 * o; P.aY = 3.4 * o; P.aX = -1.5 * o; P.sol = 1.35 + .8 * o * sin(t / 34); P.sag = 1.35 + .9 * o + .3 * sin(t / 34); }); Object.assign(P, AYAK);
  yield* poz(230, { x: 0, eg: 0, sol: 1.2, sag: 1.2 }, ara); yield* poz(130, { tuL: 1, tuR: 1, q: .08 }, cik2); yield* bekle(90); yield* poz(170, { nZ: OLCU.yuz - .9, q: .14 }, ara); yield* poz(150, { nZ: OLCU.yuz + 16.5, nY: -9, nE: 0, q: -.09, alev: .35, dik: .5 }, cik2); P.goz = 1.13; yield* bekle(110); yield* kirp(); yield* bekle(150);
  // arkasına, simgenin içine geri atar
  yield* poz(110, { q: .1, nZ: OLCU.yuz + 13.5 }, cik2); const kz = OLCU.yuz + 17.5, k = yeni('dosya', P.nX, P.nY + 4, TEPE + kz, { s: 1.62 }); P.ne = ''; P.tuL = P.tuR = 0; P.sol = P.sag = 2.75; P.solU = P.sagU = 1.75; P.on = 0;
  yield* ayni(surer(560, (t, u) => { k.z = TEPE + kz + 14 * 4 * u * (1 - u) - (kz + 15) * gir2(u); k.y = -8 + 22 * Math.min(1, u * 1.6); k.e = 2 * PI * yum(u); k.s = 1.62 - .75 * u; }), poz(140, { q: -.06, alev: 1, dik: 1, bakY: -1 }, cik2), sonra(150, poz(200, { sol: 1.0, sag: 1.0, solU: 1, sagU: 1, q: 0, bakY: 0 }, ara)));
  C.length = 0; yield* poz(60, { ikQ: .1, y: TEPE - 3 }, cik2); yield* poz(170, { ikQ: 0, y: TEPE }, geri); P.on = 1;
  // ellerini çırpar
  for (let i = 0; i < 2; i++) { yield* poz(90, { sol: -.75, sag: -.75, solO: .5, sagO: .5, solU: 1.2, sagU: 1.2 }, cik2); yield* poz(90, { sol: -.35, sag: -.35 }, ara); } P.gul = 1; yield* poz(140, { ...EL, q: -.03 }, geri); yield* bekle(330); P.gul = 0; yield* poz(240, YT(), ara);
})(), { bas: { var: 0, alev: 0, on: 0, y: 3 }, kadraj: [6, 20] });

// ---------- sesli sohbet: mikrofonlu kulaklık, elinde oyun kolu, konuşarak oynar, gülmekten sallanır, kulaklık havada kalır ----------
const OY = TEPE - 1.6; // otururken tabanı
kaydet('sohbet', (function* () {
  yield* tak('mikrofon'); yield* poz(120, { sol: 2.0, sag: .4, sagU: 1, bakX: -.7, bakY: .3 }, ara); yield* surer(420, (t, u) => { P.ag = Math.max(0, .5 * sin(t / 36)); P.eg = .04 * sin(t / 90); }); P.ag = 0; yield* poz(110, { ...EL, bakX: 0, bakY: 0, eg: 0 }, ara);
  yield* poz(120, { q: .14 }, cik2); yield* poz(130, { otur: 1, y: OY, q: .1 }, ara); yield* poz(150, { q: 0 }, geri); yield* cikar('kol', .8, { nZ: 4.6 }, 1, 260);
  // oynar: gövdesi virajla gider, arada konuşur
  yield* surer(1500, (t, u) => { const o = Math.min(1, t / 150) * Math.min(1, (1500 - t) / 150), a = sin(t / 195) + .4 * sin(t / 83); P.eg = .13 * a * o; P.nE = .24 * a * o; P.nZ = 4.6 + .35 * o * sin(t / 21); P.bakY = .55 * o; P.bakX = .45 * a * o; P.yon = .15 * a * o; const s = t > 420 && t < 1230 ? 1 : 0; P.ag = s * Math.max(0, .55 * sin(t / 41) + .15 * sin(t / 23)); P.goz = 1 - .15 * o; P.aE = .5 * o * Math.max(0, sin(t / 70)); P.bE = .5 * o * Math.max(0, -sin(t / 70)); });
  Object.assign(P, { ag: 0, aE: 0, bE: 0 }); yield* poz(90, { goz: 1.13, eg: 0, nE: 0, nZ: 4.6, yon: .05, bakX: 0, bakY: 0, q: -.03 }, cik2); yield* bekle(200);
  P.gul = 1; yield* ayni(gul(520, OY, .7), sonra(120, sakla(-1, 250))); P.gul = 1;
  // iki eli kulaklıkta, dibinin üstünde geriye yuvarlanır, ayakları havada
  yield* ayni(poz(140, { sol: 1.85, sag: 1.85, solU: 1.12, sagU: 1.12, solO: .1, sagO: .1 }, ara), surer(1500, (t, u) => { const o = Math.min(1, t / 220), a = -.62 * sin(t / 1500 * 3 * PI) * (.55 + .45 * u) * o; const dy = yat(a); P.x = 9 * sin(a); P.y = OY + dy * .35 + 2.2 * Math.abs(sin(a)); P.ag = .8 + .15 * sin(t / 28); P.q = .05 + .05 * sin(t / 28); P.aE = .7 * o * (.6 + .4 * sin(t / 45)); P.bE = .7 * o * (.6 - .4 * sin(t / 45)); }));
  // son savruluşta kulaklık havada asılı kalır
  P.bs = ''; const k = yeni('mikrofon', 0, 0, OY + 3); P.gul = 1; const a0 = P.tak; yield* ayni(surer(430, (t, u) => { const a = a0 + (.72 - a0) * cik2(u); const dy = yat(a); P.x = 10 * sin(a); P.y = OY + dy * .35 + 2.4 * Math.abs(sin(a)); P.ag = .85; }), surer(430, (t, u) => { k.z = OY + 3 + 6 * cik2(u); k.e = -.12 * u; }), poz(140, { sol: 2.3, sag: 2.3, solO: 0, sagO: 0 }, ara));
  P.gul = 0; yield* ayni(surer(330, (t, u) => { const a = .72 * (1 - ara(u)); const dy = yat(a); P.x = 10 * sin(a); P.y = OY + dy * .35 + 2.4 * Math.abs(sin(a)); }), poz(250, { ag: 0, aE: 0, bE: 0, q: 0, sol: .9, sag: .9, solU: 1, sagU: 1 }, ara), surer(330, t => { k.z = OY + 9 + .5 * sin(t / 60); })); P.tak = 0; P.x = 0; P.y = OY;
  yield* ayni((function* () { yield* poz(110, { bakX: -.8 }, cik2); yield* bekle(110); yield* poz(130, { bakX: .8 }, ara); yield* bekle(110); yield* poz(110, { bakX: 0, bakY: -1, goz: 1.12 }, cik2); yield* bekle(150); })(), surer(720, t => { k.z = OY + 9 + .6 * sin(t / 75 + 5); k.e = -.12 + .05 * sin(t / 90); }));
  yield* esyaya(k, 130, { z: OY + .3, e: .05 }, gir2); C.length = 0; P.bs = 'mikrofon'; P.bsY = -1; P.bsE = .24;
  yield* poz(66, { q: .26, goz: .05, sol: 1.3, sag: 1.3, bakY: 0, alev: .7 }, cik2); yield* poz(230, { q: 0, bsY: 0, goz: 1, sol: .4, sag: .4, alev: 1 }, geri); yield* bekle(230); yield* kirp(); yield* poz(160, { sag: 1.95, sagU: 1.12 }, ara); yield* poz(150, { bsE: 0, sag: 2.0 }, geri); P.gul = 1; yield* bekle(420); P.gul = 0;
  yield* poz(160, { otur: 0, y: TEPE, q: .1, sag: .3, sagU: 1 }, ara); yield* cikart(200); yield* poz(260, YT(), ara);
})(), { bas: UST, kadraj: [8, 10] });

// ---------- müzik: iri kulaklık, gözü kapalı dans; bitince alevi iki vuruş daha oynar ----------
const VUR = 500, MUZ = { ...UST, bs: 'kulaklik', gul: 1, yon: .05, eg: 0 };
kaydet('muzBas', (function* () {
  yield* tak('kulaklik'); yield* poz(130, { ...EL, bakX: .5, bakY: -.3 }, ara); for (let i = 0; i < 2; i++) { yield* poz(150, { bE: -.5, bY: .4, eg: .03, goz: .85 - .2 * i }, cik2); yield* poz(100, { bE: 0, bY: 0, eg: 0 }, gir2); yield* bekle(120); }
  P.gul = 1; yield* poz(170, { bakX: 0, bakY: 0, goz: 1, yon: .05 }, ara);
})(), { bas: UST, kadraj: [0, 6] }); // kulaklık başın üstünden iner
kaydet('muzik', surer(VUR * 8, (t, u) => {
  const v = t / VUR, f = v % 1, n = Math.floor(v) % 8, s = sin(PI * v), z = Math.abs(cos(PI * v)), d = v < 4 ? 1 : -1, o = Math.min(1, t / 160) * Math.min(1, (VUR * 8 - t) / 160), vur = Math.exp(-f * 4.2);
  P.gul = 1; P.eg = .15 * s * o; P.q = o * (.10 * z - .035); P.yon = .05 + o * .3 * s; P.ikY = -1.6 * z * o; P.y = TEPE + P.ikY; P.alev = 1 + .30 * vur * o; P.ag = .25 * o * (.5 + .5 * s);
  // bir eli kulaklıkta, öbürü havada; ikinci yarıda değişir
  const ust = 2.38 + .3 * sin(2 * PI * v), kul = 1.95, g = yum(Math.min(1, Math.max(0, (v % 4) / .5))) , h = v % 4 > 3.5 ? 1 - yum((v % 4 - 3.5) / .5) : g;
  const A = .3 + (ust - .3) * h, B = .3 + (kul - .3) * h; P.sag = d > 0 ? A : B; P.sol = d > 0 ? B : A; P.sagU = 1 + (d > 0 ? .95 : .12) * h; P.solU = 1 + (d > 0 ? .12 : .95) * h;
  P.aY = o * 2.2 * Math.max(0, s); P.bY = o * 2.2 * Math.max(0, -s);
  // son iki vuruşta kendi çevresinde döner
  if (v >= 6 && v < 7.4) { const w = (v - 6) / 1.4; P.tur = 2 * PI * ara(w); P.y += 5.5 * Math.pow(sin(PI * w), .8); P.aY = P.bY = 0; P.eg *= .3; } else P.tur = 0;
  // her vuruşta bir nota, iki yandan sırayla; döngü biterken hepsi uçmuş olur
  C.length = 0; for (let k = 0; k < 7; k++) { const a = (v - k) / 1.45; if (a <= 0 || a >= 1) continue; const yo = k % 2 ? -1 : 1; yeni(k % 3 === 1 ? 'nota2' : 'nota', yo * (17 + 5 * a + 2.2 * sin(a * 7)), -6, TEPE + 17 + 24 * cik(a), { e: .22 * sin(a * 7 + 1), s: .92 * Math.min(1, a * 6) * Math.min(1, (1 - a) / .22) }); }
}), { bas: MUZ, dongu: true, kadraj: [8, 8] });
kaydet('muzSon', (function* () {
  yield* poz(150, { q: .05 }, cik2); P.gul = 0; yield* cikart(230); yield* poz(170, { ...EL, q: 0, bakY: 0 }, ara); yield* bekle(170);
  // alevi durmaz
  yield* ayni(surer(1150, (t, u) => { const s = sin(PI * t / 287); P.fitE = .95 * s * Math.min(1, (1150 - t) / 120); P.alev = 1 + .28 * Math.abs(s); }), sonra(330, (function* () { yield* poz(110, { bakY: -1, goz: 1.1 }, cik2); yield* bekle(330); yield* kirp(); })()));
  P.fitE = 0; P.alev = 1; yield* poz(110, { bakY: 0, goz: .55 }, cik2); yield* bekle(360); yield* poz(260, YT(), ara);
})(), { bas: MUZ, kadraj: [0, 6] });

// ---------- oyun: dev oyun kolu, gövdesiyle viraj alır, kazanır, kolu havaya atar, başına yer ----------
const viraj = a => { P.ikE = a * .28; const e = P.ikE; P.x = 32.2 * sin(e) + 3.5 * a; P.y = TEPE - 32.2 * (1 - cos(e)); P.eg = a * .62; P.nE = a * .95; P.nX = a * 2.5; P.yon = a * .3; P.bakX = a * .7; };
kaydet('kol', (function* () {
  yield* cikar('kol', 1.12, { nZ: 5.6 }, 1, 360); yield* poz(90, { q: .16, nZ: 3.4, goz: .7 }, cik2); yield* poz(200, { q: 0, nZ: 5.6, goz: 1 }, geri); yield* poz(120, { goz: .72, bakY: .3, eg: .02 }, ara); yield* bekle(200);
  let a = 0; const don_ = (hedef, ms) => { const a0 = a; return surer(ms, (t, u) => { a = a0 + (hedef - a0) * ara(u); viraj(a); P.nZ = 5.6 + .4 * sin(t / 19) * Math.min(1, Math.abs(a) * 3); P.q = .03 + .02 * sin(t / 19); }); };
  yield* don_(.5, 330); yield* bekle(130); yield* don_(-.56, 420); yield* bekle(110); yield* don_(.42, 330); yield* don_(-.36, 290); yield* don_(0, 190); viraj(0);
  // rampa
  yield* poz(110, { ...ust(.08), q: .18 }, cik2); yield* ayni((function* () { yield* poz(230, { y: TEPE + 13 }, cik2); yield* poz(220, { y: TEPE }, gir2); })(), poz(90, { ikQ: 0 }, geri), poz(200, { q: -.1, aY: 1.5, bY: 1.5, aE: .5, bE: -.4, goz: 1.13, ag: .5, nZ: 8 }, cik2)); Object.assign(P, AYAK); yield* poz(80, { ...ust(.1), q: .2, nZ: 4.6, ag: 0 }, cik2); yield* poz(190, { ...ust(0), q: 0, nZ: 5.6, goz: .8 }, geri);
  yield* surer(560, (t, u) => { P.nZ = 5.6 + .9 * Math.abs(sin(t / 27)); P.q = .05 * Math.abs(sin(t / 27)); P.eg = .03 * sin(t / 40); P.goz = .8 - .35 * u; }); yield* poz(80, { goz: 1.14, eg: 0, nZ: 5.6, q: 0 }, cik2); yield* bekle(170);
  // kazandı
  P.gul = 1; for (let i = 0; i < 2; i++) { yield* poz(70, { q: .16, nZ: i ? 30 + OLCU.ust : 7 }, cik2); yield* ayni(poz(180, { y: TEPE + 9 }, cik2), poz(170, { nZ: 34 + OLCU.ust, nY: -7, q: -.09, ag: .8, dik: .6 }, cik2)); yield* poz(160, { y: TEPE }, gir2); } P.gul = 0;
  yield* poz(120, { q: .2, nZ: 27 + OLCU.ust * 1.6, ag: 0, goz: .7 }, cik2); const s = P.nS, tz = 23 + OLCU.ust, k = yeni('kol', 0, -7, TEPE + tz + 11, { s }); P.ne = ''; P.tuL = P.tuR = 0; Object.assign(P, { sol: 2.8, sag: 2.8, solU: 1.9, sagU: 1.9 });
  // döne döne çıkar; bekler, ellerini açar, tutamaz
  yield* ayni(surer(1040, (t, u) => { k.z = TEPE + tz + 11 + 31 * (1 - Math.pow(2 * u / .96 - 1, 2)) + (u > .96 ? -1 : 0); k.e = 4 * PI * u; k.y = -7 + 4 * u; }), (function* () { yield* poz(130, { q: -.1, goz: 1.1, bakY: -1, dik: 1 }, cik2); yield* poz(140, { q: 0, sol: 2.35, sag: 2.35, solU: 1.35, sagU: 1.35 }, ara); yield* ayni(poz(260, { x: 5, bakX: .3 }, ara), poz(260, { aY: 0 }, duz)); yield* poz(300, { x: -4, bakX: -.3 }, ara); yield* poz(140, { x: 0, bakX: 0, goz: 1.15 }, ara); })());
  k.e = 0; k.z = TEPE + tz + 9; yield* ayni(esyaya(k, 60, { z: TEPE + tz }, gir2), poz(66, { q: .42, goz: .05, sol: 1.0, sag: 1.0, solU: .9, sagU: .9, alev: .45, dik: .5, ...{ ikQ: .08, y: TEPE - 2.6 } }, cik2));
  // sekip kucağına düşer
  yield* ayni(surer(560, (t, u) => { k.z = TEPE + tz + (5 - tz + .5) * u + 25 * 4 * u * (1 - u); k.y = -3 - 11 * u; k.e = -2 * PI * u; }), poz(190, { ikQ: 0, y: TEPE, q: .05, alev: 1, dik: 1 }, geri), sonra(170, (function* () { yield* poz(130, { q: .12 }, cik2); yield* poz(130, { otur: 1, y: OY }, ara); })()));
  C.length = 0; Object.assign(P, { ne: 'kol', nS: s, nX: 0, nY: -14, nZ: 5.6, nE: 0 }); yield* poz(70, { q: .16, nZ: 4.2, tuL: 1, tuR: 1 }, cik2); yield* poz(180, { q: 0, nZ: 5 }, geri); yield* sersem(900); yield* kirp(); P.gul = 1; yield* poz(130, { nE: .1, eg: .05 }, geri); yield* bekle(360); P.gul = 0;
  yield* poz(170, { otur: 0, y: TEPE, q: .1, eg: 0, nE: 0 }, ara); yield* sakla(-1, 270); yield* poz(260, YT(), ara);
})(), { bas: UST, kadraj: [8, 36] });

// ---------- tarayıcı: bir pencere kapatır, iki tane açılır; altında kalır, hepsini savurur ----------
const PS = .74; // pencere boyu
kaydet('sekme', (function* () {
  const ac = (x, z, e, y = -14) => { const c = yeni('pencere', x, y, TEPE + z, { e: e * 2.2, s: .02 }); c.son = e; return c; };
  const patla = c => ayni(esyaya(c, 210, { s: PS, e: c.son }, geri));
  const kapa = c => ayni(esyaya(c, 60, { s: PS * 1.12 }, cik2), sonra(60, esyaya(c, 120, { s: .01, e: c.son + .5 }, gir2)));
  const vur = function* (sag, z) { const k = sag ? 'sag' : 'sol', U = k + 'U', O = k + 'O'; yield* poz(95, { [k]: .5, [U]: .8, [O]: .3, yon: .5 * (sag ? 1 : -1), eg: sag ? -.06 : .06, q: .05 }, cik2); yield* poz(65, { [k]: 1.35 + z, [U]: 1.6, [O]: .35, eg: sag ? .14 : -.14, q: -.02 }, gir2); };
  const cek = sag => poz(120, sag ? { sag: .4, sagU: 1, sagO: 0, eg: 0 } : { sol: .4, solU: 1, solO: 0, eg: 0 }, ara);
  yield* bekle(120); const a = ac(18, 17, .06); yield* ayni(patla(a), sonra(60, poz(90, { bakX: .95, yon: .4, goz: 1.12, q: -.04 }, cik2))); yield* bekle(260); yield* poz(110, { goz: .8, q: 0 }, ara); yield* kirp();
  yield* vur(1, .3); yield* ayni(kapa(a), cek(1)); P.gul = 1; yield* poz(110, { yon: 0, bakX: 0, goz: 1 }, ara); yield* bekle(170); P.gul = 0;
  const b = ac(-18, 18, -.07), c = ac(18, 10, .05); yield* ayni(patla(b), sonra(80, patla(c)), sonra(40, poz(80, { goz: 1.13, bakX: -.9 }, cik2)), sonra(200, poz(90, { bakX: .9 }, cik2))); yield* bekle(110);
  yield* vur(0, .3); yield* ayni(kapa(b), cek(0)); const d = ac(-19, 9, -.10), e = ac(-13, 25, .08);
  yield* ayni(patla(d), sonra(70, patla(e)), (function* () { yield* vur(1, 0); yield* ayni(kapa(c), cek(1)); })()); const f = ac(19, 19, .09), g = ac(16, 6, -.06, -15), h = ac(-15, 4, .07, -16);
  // baş edemez: her yandan açılır, önüne yığılır
  const son = [f, g, h]; const kal = [[6, 5.4, -.09, -17], [-6, 5, .05, -18], [12, 2.4, .08, -19], [-12, 2.2, -.07, -20], [0, 2.2, .02, -21]];
  yield* ayni(...son.map((q, i) => sonra(i * 80, patla(q))), surer(620, (t, u) => { const o = Math.min(1, t / 80) * Math.min(1, (620 - t) / 100); P.sol = .3 + o * (1.6 + .8 * sin(t / 38)); P.sag = .3 + o * (1.6 + .8 * sin(t / 38 + 2)); P.solU = P.sagU = 1 + .2 * o; P.yon = o * .4 * sin(t / 75); P.bakX = o * .9 * sin(t / 75); P.goz = 1.13; P.ag = .5 * o; }),
    ...kal.map((q, i) => sonra(300 + i * 75, (function* () { const w = ac(q[0], q[1], q[2], q[3]); yield* patla(w); })())), sonra(420, poz(220, { q: .03 }, ara)));
  Object.assign(P, { ag: 0, yon: 0, sol: .3, sag: .3, solU: 1, sagU: 1 }); yield* poz(120, { bakX: 0, goz: 1.05, bakY: -.2 }, ara); yield* bekle(260); yield* kirp(); yield* poz(110, { bakX: -.9 }, cik2); yield* bekle(190); yield* poz(130, { bakX: .9 }, ara); yield* bekle(190); yield* poz(100, { bakX: 0, goz: .5 }, ara); yield* bekle(160);
  // gerilir, hepsini savurur
  yield* ayni(poz(260, { q: .27, goz: .3, alev: .7 }, ara), ...C.filter(w => w.s > .1).map(w => esyaya(w, 260, { z: w.z - .4, x: w.x * .94 }, ara))); yield* bekle(50);
  yield* ayni(poz(120, { q: -.14, sol: 2.4, sag: 2.4, solU: 1.3, sagU: 1.3, goz: 1.1, ag: .85, alev: 1.35 }, cik2), (function* () { yield* bekle(330); yield* poz(76, { ...ust(.09), q: .16, ag: 0 }, cik2); yield* poz(190, { ...ust(0), q: 0, alev: 1, sol: .5, sag: .5, solU: 1, sagU: 1, goz: 1 }, geri); })(),
    ...C.filter(w => w.s > .1).map((w, i) => { const yo = Math.sign(w.x || (i % 2 - .5)), x0 = w.x, z0 = w.z, e0 = w.e, ms = 560 + 40 * (i % 4); return surer(ms, (t, u) => { w.x = x0 + yo * (17 + 5 * (i % 3)) * cik2(u); w.z = z0 + (22 + 7 * (i % 3)) * 4 * u * (1 - u) * .8 - 6 * u; w.e = e0 + yo * 3.4 * u; w.s = PS * (1 - gir2(Math.max(0, (u - .35) / .65))); }); }));
  C.length = 0; yield* surer(420, (t, u) => { P.q = .05 * Math.abs(sin(t / 67)); P.ag = .3 * Math.abs(sin(t / 67)); P.sol = P.sag = .5; }); P.ag = 0; yield* bekle(130);
  // bir tane daha
  const z = ac(15, 24, .05); yield* ayni(esyaya(z, 200, { s: .5, e: .05 }, geri), sonra(110, poz(110, { bakX: .9, bakY: -.4 }, cik2))); yield* bekle(260); yield* poz(140, { bakX: 0, bakY: 0, yon: 0, goz: .45, q: .03 }, ara); yield* bekle(420); yield* kirp(); P.goz = .5; yield* bekle(120); yield* esyaya(z, 130, { s: .01, e: .6 }, gir2); C.length = 0; yield* poz(260, YT(), ara);
})(), { bas: UST, kadraj: [32, 18] });

// ---------- yapay zekâ: düşünür, alevinin çevresinde ampul belirir, söner, vurunca daha çok yanar ----------
kaydet('ampul', (function* () {
  const CENE = { sag: -1.0, sagU: 1.62, sagO: .50, sol: -.95, solU: 1.35, solO: .52 };
  yield* poz(230, { ...CENE, eg: .05, yon: .12, bakX: -.6, bakY: -.8, goz: .85 }, ara);
  const vurus = surer(1500, (t, u) => { P.bE = -.45 * Math.pow(Math.max(0, sin(t / 80)), 2) * Math.min(1, (1500 - t) / 100); P.fitE = .16 * sin(t / 240); }); yield* ayni(vurus, (function* () { yield* bekle(420); yield* poz(200, { bakX: .7, eg: -.05, yon: -.05 }, ara); yield* bekle(330); yield* kirp(); yield* poz(200, { bakX: 0, bakY: -.95, eg: 0, goz: .6 }, ara); })()); P.fitE = 0; P.bE = 0;
  yield* poz(170, { alev: .3 }, ara); yield* bekle(80); P.amp = .02; yield* poz(190, { amp: 1, alev: .45 }, geri); yield* poz(70, { alev: .25 }, cik2); yield* poz(60, { alev: .6 }, cik2); yield* poz(60, { alev: .3 }, cik2);
  const yan = (k = 1) => ayni(poz(130, { alev: .96, goz: 1.14, bakY: 0, q: -.1, sol: 1.75, sag: 1.75, solU: 1.15, sagU: 1.15, solO: .05, sagO: .05, ag: .55, yon: 0 }, cik2), poz(190, { isn: k }, geri), (function* () { yield* poz(140, { y: TEPE + 7 * k }, cik2); yield* poz(150, { y: TEPE }, gir2); yield* poz(76, { q: .13 }, cik2); yield* poz(170, { q: 0 }, geri); })());
  yield* yan(); P.gul = 1; yield* surer(620, (t, u) => { P.isn = 1 + .22 * sin(t / 50); P.eg = .05 * sin(t / 90); }); P.gul = 0; P.ag = 0; P.isn = 1; P.eg = 0;
  // titrer, söner
  for (const [al, ms] of [[.4, 60], [.9, 70], [.3, 50], [.75, 80], [.12, 60]]) { yield* poz(ms, { alev: al, isn: al > .5 ? .8 : .02, goz: 1 }, cik2); yield* bekle(40); } yield* poz(120, { alev: .05, isn: 0 }, cik2); P.isn = 0;
  yield* poz(150, { sol: .6, sag: .6, solU: 1, sagU: 1, solO: 0, sagO: 0 }, ara); yield* bekle(260); yield* poz(120, { bakY: -1 }, cik2); yield* bekle(240); yield* poz(100, { goz: .5 }, ara); yield* bekle(120);
  // eliyle vurur
  for (const s of [0, 1]) { yield* poz(130, { sag: 2.35, sagU: 2.2, eg: -.05 }, cik2); yield* poz(66, { sag: 2.78, sagU: 3.0, eg: .03, q: .03 }, gir2); yield* ayni(poz(60, { fitE: -.55, alev: s ? .5 : .2 }, cik2), poz(110, { sag: 2.45, sagU: 2.4 }, ara)); yield* poz(200, { fitE: 0, alev: s ? .7 : .05 }, geri); if (!s) yield* bekle(150); }
  yield* poz(70, { sag: 1.0, sagU: 1, goz: 1 }, ara); yield* ayni(yan(1.35), sonra(60, SARS(300, .05)), poz(150, { alev: 1.08 }, geri)); P.gul = 1; yield* surer(760, (t, u) => { P.isn = 1.35 + .3 * sin(t / 48); P.eg = .07 * sin(t / 95); P.sol = 1.75 + .5 * sin(t / 95); P.sag = 1.75 + .5 * sin(t / 95); P.y = TEPE + 1.6 * Math.abs(sin(t / 95)); }); P.y = TEPE;
  yield* poz(110, { isn: 0 }, gir2); P.isn = 0; yield* poz(80, { amp: 1.12 }, cik2); yield* poz(120, { amp: .02, alev: 1.35 }, gir2); P.amp = 0; yield* bekle(200); P.gul = 0; yield* poz(280, YT(), ara);
})(), { bas: UST, kadraj: [2, 16] });

// ---------- mesajlaşma: özçekim. poz verir, flaş patlar, alevi yamulur, düzeltir ----------
kaydet('ozcekim', (function* () {
  yield* cikar('telefon', 1.05, { nX: 7, nY: -12.5, nZ: 8 }, 1, 280); P.tuL = 0; yield* poz(110, { ...EL, bakX: .4, bakY: .5 }, ara);
  // alevini düzeltir
  yield* poz(150, { sol: 2.7, solU: 1.95, bakX: -.2, bakY: -.8, q: .03 }, cik2); for (const s of [.3, -.25]) yield* poz(100, { fitE: s, sol: 2.7 + s * .2 }, ara); yield* poz(120, { fitE: 0, sol: .3, solU: 1, bakY: 0, bakX: 0 }, ara);
  const KAL = { nX: 17.5, nY: -10, nZ: 23, nE: .22, nD: -.35 }; yield* poz(250, { ...KAL, yon: .32, bakX: .7, bakY: -.5, eg: -.07 }, geri); yield* bekle(130);
  // üç ayrı poz
  P.gul = 1; yield* poz(140, { eg: .12, sol: 2.5, solU: 1.12, ag: .5 }, geri); yield* bekle(240); P.gul = 0; yield* poz(140, { eg: -.13, sol: 1.0, solU: .85, ag: 0, goz: .55 }, geri); yield* bekle(240); P.gul = 1; yield* poz(140, { eg: .05, yon: .15, bakX: .3, bakY: 0, goz: 1, sol: 2.2, solU: 1.2, ag: .75, q: -.04 }, geri); yield* bekle(200);
  const f = yeni('flas', KAL.nX - 1, -16, TEPE + KAL.nZ + 4.5, { s: .1 }); yield* esyaya(f, 50, { s: 7.5 }, cik2); P.gul = 0; P.goz = .05; P.ag = 0;
  yield* ayni(esyaya(f, 190, { s: .01, e: .5 }, yum), poz(76, { eg: -.2, q: .06, fitE: -1.15, alev: .62, sol: 1.5, x: -1.5, yon: 0, bakX: 0 }, cik2)); C.length = 0; yield* poz(190, { eg: -.05, q: 0, sol: .8, x: 0 }, geri);
  yield* poz(90, { goz: 1.14 }, cik2); yield* sersem(620); yield* poz(120, { bakX: 0, bakY: -1, goz: 1, eg: 0 }, ara); yield* surer(300, t => { P.fitE = -1.15 + .12 * sin(t / 24); });
  yield* poz(150, { sol: 2.62, solU: 2.0, q: .03 }, cik2); yield* poz(120, { fitE: .25, sol: 2.95, alev: .9 }, gir2); yield* poz(150, { fitE: 0, alev: 1 }, geri); yield* poz(130, { sol: .3, solU: 1, q: 0, bakY: 0 }, ara);
  // çektiğine bakar
  yield* ayni(poz(260, { nX: 0, nY: -14.5, nZ: 2.9, nE: 0, nD: 0, nK: -1.05, tuL: 1 }, ara), sonra(120, poz(140, { bakY: .9, bakX: 0, eg: .03 }, ara))); yield* bekle(260); yield* poz(80, { goz: 1.12 }, cik2); yield* bekle(170); yield* gul(720, TEPE, .8); yield* sakla(-1, 260); yield* poz(260, YT(), ara);
})(), { bas: UST, kadraj: [14, 10] });

// ---------- kod: dizüstünde deli gibi yazar, son tuşa basar, duman çıkar, kapatınca duman alevinden çıkar ----------
const puf = (x, y, z, r, ms, yuk, kay = 0, o = .95) => { const d = [x, y, z, r * .4, 0]; return (function* () { DM.push(d); yield* surer(ms, (t, u) => { d[0] = x + kay * u + 1.2 * sin(u * 5 + x); d[2] = z + yuk * cik2(u); d[3] = r * (.45 + .75 * cik2(u)); d[4] = o * Math.min(1, u * 9) * Math.pow(1 - u, 1.1); }); d[4] = 0; })(); };
kaydet('kod', (function* () {
  yield* poz(120, { q: .14 }, cik2); yield* poz(130, { otur: 1, y: OY, q: .1 }, ara); yield* poz(150, { q: 0 }, geri); P.kap = 0; yield* cikar('dizustu', .92, {}, 1, 300); yield* bekle(80); yield* poz(240, { kap: 1, bakY: .5, q: -.02 }, geri); yield* poz(110, { goz: .8 }, ara); yield* bekle(160);
  // eller sırayla kalkıp iner, gittikçe hızlanır
  let f = 0; const EL_ = { sol: 1.95, sag: 1.95, solU: 1.12, sagU: 1.12, solO: .42, sagO: .42 }; yield* poz(110, EL_, ara);
  yield* surer(1750, (t, u) => { f += (4.2 + 5.2 * u) / 60; const o = Math.min(1, t / 110), s = sin(2 * PI * f); P.tuL = 1 - o * .62 * Math.max(0, s); P.tuR = 1 - o * .62 * Math.max(0, -s); P.nZ = 1.4 + .28 * Math.abs(s) * o; P.eg = .035 * s * o; P.bakX = .75 * sin(t / 95) * o; P.bakY = .55; P.q = .03 * Math.abs(s) * o; P.goz = .8 + .3 * u; P.ikY = -.35 * Math.abs(s) * o; P.fitE = .15 * sin(t / 41) * u; C.length = 0; for (let k = 0; k < 7; k++) { const a = (t - 240 - 175 * k) / 620; if (a <= 0 || a >= 1) continue; const yo = k % 2 ? -1 : 1; yeni(k % 3 === 1 ? 'kodB' : 'kodA', yo * (13 + 9 * cik2(a)), -15, OY + 9 + 27 * cik(a), { e: yo * .3 * a, s: .8 * Math.min(1, .2 + a * 5) * Math.min(1, (1 - a) / .25) }); } });
  C.length = 0;  Object.assign(P, { ikY: 0, fitE: 0 }); yield* poz(110, { tuL: 1, tuR: 1, bakX: 0, eg: 0, nZ: 1.4, q: 0 }, ara); yield* bekle(150);
  // son tuş
  yield* poz(260, { tuR: 0, sag: 2.8, sagU: 1.55, sagO: .1, eg: -.09, q: -.07, goz: .55, bakY: .2 }, ara); yield* bekle(240); yield* poz(76, { tuR: 1, eg: .1, q: .14, goz: .05 }, gir2); yield* ayni(poz(66, { ikQ: .09, y: OY - 2.6, nZ: .6 }, cik2), SARS(200, .03)); yield* poz(190, { ikQ: 0, y: OY, nZ: 1.4, q: 0, eg: 0 }, geri); P.gul = 1; yield* poz(150, { goz: 1, sol: .3, solU: 1, solO: 0 }, ara); Object.assign(P, { sag: .3, sagU: 1, sagO: 0 }); yield* bekle(380); P.gul = 0;
  // duman
  const z = OY + 13; yield* ayni(puf(-3, -13, z, 3.6, 900, 15, -2), sonra(150, puf(3.5, -13, z, 3.9, 900, 16, 2)), sonra(330, puf(-1, -13, z, 4.4, 900, 17, 1)), sonra(500, puf(4, -13, z, 4.2, 800, 15, -1)), sonra(620, puf(-4, -13, z, 4.2, 800, 15, 0)), (function* () { yield* bekle(210); yield* poz(90, { bakY: .3, goz: 1.1 }, cik2); yield* bekle(260); yield* poz(80, { goz: 1.16, q: -.05, ag: .5 }, cik2); yield* bekle(130); yield* poz(90, { ag: 0, tuL: 1, tuR: 1 }, ara); yield* poz(90, { kap: 0, q: .16 }, gir2); yield* poz(60, { nZ: .7 }, cik2); yield* poz(130, { nZ: 1.4, q: .04 }, geri); })());
  yield* poz(90, { bakX: -.8, bakY: 0, goz: 1 }, cik2); yield* bekle(200); yield* poz(130, { bakX: .8 }, ara); yield* bekle(200); yield* poz(90, { bakX: 0, goz: .7 }, ara); yield* bekle(130);
  // alevi söner, duman tepesinden çıkar
  yield* poz(110, { alev: .3 }, cik2); yield* poz(70, { alev: .6 }, cik2); yield* poz(90, { alev: 0 }, gir2); const T = OLCU.dum; yield* ayni(puf(T[0][0], -2, OY + T[0][1], 3.0, 900, 13, 1.5), sonra(220, puf(T[1][0], -2, OY + T[1][1], 3.4, 900, 14, -1.5)), sonra(470, puf(T[2][0], -2, OY + T[2][1], 3.0, 800, 13, 1)), (function* () { yield* bekle(260); yield* poz(110, { bakY: -1, goz: 1.1 }, cik2); yield* bekle(420); yield* poz(120, { bakY: 0, goz: .45 }, ara); yield* bekle(260); })());
  DM.length = 0; yield* poz(100, { q: .09 }, cik2); yield* poz(150, { alev: 1.2, q: -.05, goz: 1.1 }, geri); yield* poz(130, { alev: 1, q: 0, goz: 1 }, ara); yield* sakla(-1, 270); yield* poz(170, { otur: 0, y: TEPE, q: .1 }, ara); yield* poz(260, YT(), ara); P.kap = 1;
})(), { bas: UST, kadraj: [12, 8] });

// ---------- film: patlamış mısır yer, korkar, mısırlar uçar, sonuncusu ağzına düşer ----------
kaydet('misir', (function* () {
  yield* poz(120, { q: .14 }, cik2); yield* poz(130, { otur: 1, y: OY, q: .1 }, ara); yield* poz(150, { q: 0 }, geri); yield* cikar('kova', .82, { nX: -7, nZ: .3 }, 1, 300); yield* poz(130, { tuR: 0, sag: .3, bakX: .8, bakY: -.1, yon: .22 }, ara); yield* bekle(170);
  const agiz = { sag: -1.05, sagU: 1.5, sagO: .53 };
  for (let i = 0; i < 2; i++) { yield* poz(150, { tuR: .8, sag: .2, sagU: 1.1, sagO: .3, bakY: .35 }, ara); const m = yeni('misir', -1, -15.5, OY + 9, { s: .62, e: i }); yield* poz(60, { q: .03 }, duz); yield* ayni(poz(180, { tuR: 0, ...agiz, bakY: -.1, ag: .6 }, ara), esyaya(m, 180, { x: 1.6, z: OY + OLCU.ag }, ara)); m.s = 0; yield* poz(60, { ag: 0 }, gir2); yield* ayni(poz(150, { sag: .3, sagU: 1, sagO: 0 }, ara), surer(360, t => { P.ag = .14 * Math.max(0, sin(t / 29)); P.q = .025 * Math.max(0, sin(t / 29)); })); P.ag = 0; P.q = 0; if (!i) yield* bekle(90); }
  // gerilim
  yield* poz(420, { goz: 1.12, eg: .07, bakX: .95, tuR: 1 }, ara); yield* surer(420, (t, u) => { P.q = .03 + .03 * u; P.eg = .07 + .012 * sin(t / 16) * u; P.nZ = .3 + .25 * sin(t / 16) * u; });
  // korkar
  const r = (i, a) => { const v = sin(i * 41.17 + a * 19.7) * 9341.13; return v - Math.floor(v); }, x0 = P.nX, at = function* (i) { const yo = i % 2 ? 1 : -1, c = yeni('misir', x0 + yo * 2, -14 + 2 * r(i, 1), OY + 12, { s: .85 }), X = x0 + yo * (6 + 19 * r(i, 2)), H = 17 + 23 * r(i, 3), ms = 720 + 160 * r(i, 4); yield* surer(ms, (t, u) => { c.x = x0 + yo * 2 + (X - x0 - yo * 2) * u; c.z = OY + 12 + H * 4 * u * (1 - u) - 10 * u * u; c.e = yo * (3 + 5 * r(i, 5)) * u; c.s = .85 * Math.min(1, (1 - u) / .16); }); c.s = 0; };
  const sonm = yeni('misir', x0, -14.5, OY + 12, { s: 0 }); P.tuR = 0;
  yield* ayni(poz(90, { eg: -.24, q: -.12, sol: 2.2, sag: 2.3, solU: 1.2, sagU: 1.2, goz: 1.18, ag: .9, alev: .45, dik: 1.25, bakX: .4, yon: 0, tuL: 0 }, cik2), (function* () { yield* poz(150, { y: OY + 7 }, cik2); yield* poz(150, { y: OY }, gir2); yield* poz(80, { q: .12 }, cik2); yield* poz(170, { q: 0 }, geri); })(),
    surer(520, (t, u) => { P.nZ = .3 + 28 * u * (1 - u) + 4.4 * u; P.nE = -1.5 * yum(Math.min(1, u * 1.3)); P.nX = x0 + 1.5 * u; }), ...Array.from({ length: 13 }, (_, i) => sonra(i * 12, at(i))),
    surer(1330, (t, u) => { sonm.s = .95; sonm.x = x0 + (.2 - x0) * Math.min(1, u * 1.6); sonm.z = OY + 12 + 40 * 4 * u * (1 - u) - (11 - OLCU.ag) * u; sonm.e = 9 * u; }), sonra(420, (function* () { yield* poz(170, { eg: -.05, sol: 1.2, sag: 1.2, ag: .25 }, ara); yield* bekle(120); yield* poz(120, { bakX: 0, bakY: -1, goz: 1.1, dik: 1, alev: .8, eg: 0 }, cik2); yield* poz(160, { ag: 1, bakY: -.8 }, ara); })()));
  sonm.s = 0; C.length = 0; yield* poz(60, { ag: 0, q: .13, goz: .3 }, gir2); yield* poz(170, { q: 0, goz: 1, bakY: 0, alev: 1, sol: .5, sag: .5, solU: 1, sagU: 1 }, geri); yield* bekle(130); yield* surer(520, t => { P.ag = .15 * Math.max(0, sin(t / 30)); P.q = .03 * Math.max(0, sin(t / 30)); }); P.ag = 0; P.q = 0; P.gul = 1; yield* poz(140, { eg: .06, sol: .95, sag: .95, solU: .85, sagU: .85 }, geri); yield* bekle(430); P.gul = 0;
  // devrilen kovayı toplar
  yield* poz(170, { yon: -.3, bakX: -.7, bakY: .5, sol: .6, eg: 0, tuL: 1, solU: 1 }, ara); yield* poz(190, { nE: 0, nX: x0, nZ: .3, yon: 0 }, geri); yield* sakla(-1, 260); yield* poz(170, { otur: 0, y: TEPE, q: .1 }, ara); yield* poz(260, YT(), ara);
})(), { bas: UST, kadraj: [14, 14] });

// ---------- yazı: dev kalem, ağırlığına yenilir, çevresinde döner, yüzüne bıyık çizilir ----------
kaydet('kalem', (function* () {
  const K = { nX: 11.5, nY: -8, nZ: 0, nE: .1 }; yield* poz(130, { sag: -.2, sagO: -.95, yon: .35, bakX: .8, q: .07 }, cik2); yield* bekle(60);
  Object.assign(P, { ne: 'kalem', nX: 8, nY: 6, nZ: -16, nE: .1, nS: .95, tuR: 1 }); yield* poz(330, { nX: 13, nZ: 7, q: -.08, bakY: -.5, sagO: 0 }, cik2); yield* poz(190, { ...K, q: .06, sol: .9, yon: .3, bakY: 0 }, ara); yield* ayni(poz(60, { ikQ: .06, y: TEPE - 1.9 }, cik2)); yield* poz(150, { ikQ: 0, y: TEPE }, geri);
  // ağır gelir, iki yana sallanır
  yield* poz(260, { nE: .42, eg: .13, x: 1, goz: 1.13, bakX: .9, sol: 1.9 }, gir2); yield* poz(300, { nE: -.12, eg: -.16, x: -2, goz: .5, sol: .9 }, ara); yield* poz(220, { ...K, eg: 0, sol: .55, x: 0, goz: .75, bakX: .8, bakY: .7 }, ara); yield* bekle(130);
  // yazar: ucu küçük halkalar çizer
  yield* surer(1500, (t, u) => { const o = Math.min(1, t / 120) * Math.min(1, (1500 - t) / 150), f = t / 47; P.nX = 11.5 + o * (-3 + 5.5 * u + 1.5 * sin(f)); P.nZ = o * .7 * Math.max(0, cos(f)); P.nE = .1 + o * .13 * sin(f + .5); P.eg = .035 * o * sin(f); P.q = .02 * o * Math.abs(sin(f)); P.ikE = .010 * o * sin(f); P.bakX = .8 + .1 * o * sin(f); });
  Object.assign(P, { ikE: 0 }); yield* poz(130, { ...K, eg: 0, bakX: 0, bakY: 0, yon: .1, goz: 1 }, ara); P.gul = 1; yield* poz(150, { eg: -.04, q: -.04 }, geri); yield* bekle(360); P.gul = 0;
  // kaleme yaslanır; kalem döner, ayakları kesilir
  yield* poz(240, { eg: .16, nE: .2, bakX: .3, goz: .6, q: 0 }, ara); yield* bekle(260); yield* poz(130, { nE: .36, eg: .24 }, gir2); yield* poz(90, { goz: 1.16, bakX: .9 }, cik2);
  const px = P.nX + P.x; const s0 = { eg: P.eg, nE: P.nE }; let once = 0;
  yield* surer(1250, (t, u) => { const w = 6 * PI * (u < .5 ? 2 * u * u * .8 + u * .2 : 1 - (2 * (1 - u) * (1 - u) * .8 + (1 - u) * .2)), o = Math.min(1, t / 130) * Math.min(1, (1250 - t) / 190); P.tur = w; P.x = px - (P.nX * cos(w) - P.nY * sin(w)) ; P.x = P.x * o + (px - P.nX) * (1 - o); P.y = TEPE + 5.5 * o; P.eg = s0.eg * (1 - Math.min(1, u * 4)); P.nE = s0.nE * (1 - Math.min(1, u * 4)); P.aX = -1.5 * o; P.bX = 1.5 * o; P.aE = .6 * o; P.bE = .6 * o; P.q = -.05 * o; P.ag = .6 * o; P.goz = 1.13; P.sol = .55 + 1.35 * o; if (u > .45) P.biy = 1; });
  Object.assign(P, { tur: 0, ...AYAK, ag: 0, x: 0, y: TEPE, ikX: 0 });
  // kalem elinden kayar, arkaya düşer
  const k = yeni('kalem', P.nX, P.nY, TEPE, { e: P.nE, s: .95 }); P.ne = ''; P.tuL = P.tuR = 0; Object.assign(P, { sol: 1.4, sag: 1.6 }); P.on = 0;
  yield* ayni(surer(420, (t, u) => { k.y = -8 + 16 * u; k.x = 11.5 - 6 * u; k.z = TEPE + 8 * 4 * u * (1 - u) - 34 * gir2(u); k.e = .3 * u; }), poz(100, { q: .2 }, cik2), sonra(100, poz(170, { q: 0 }, geri))); C.length = 0; P.on = 1; yield* sersem(720);
  yield* poz(150, { ...EL, bakX: 0, bakY: 0, eg: 0, goz: 1, yon: 0 }, ara); yield* bekle(330); yield* kirp(); P.gul = 1; yield* poz(150, { sol: -.35, sag: -.35, solO: .5, sagO: .5, q: -.04 }, geri); yield* bekle(420); P.gul = 0;
  // ne olduğunu anlar, siler
  yield* poz(110, { bakY: .9, goz: 1.1, ...EL, q: 0 }, cik2); yield* bekle(330); yield* poz(80, { goz: 1.15 }, cik2); const SIL = { sag: -.98, sagU: 1.72, sagO: .53 }; yield* poz(140, { ...SIL, goz: .05, bakY: 0 }, ara); for (let i = 0; i < 3; i++) { yield* poz(70, { sag: -1.2, yon: -.12 }, yum); if (i === 1) P.biy = 0; yield* poz(70, { sag: -.8, yon: .12 }, yum); }
  yield* poz(150, { ...EL, yon: .05, goz: 1 }, ara); yield* bekle(130); yield* kirp(); yield* poz(250, YT(), ara);
})(), { bas: UST, kadraj: [14, 4] });

// ---------- boş kenar sahneleri: çubuk boydan boyayken yanlarda oynar. Uzağa uzanan ışığı, yıldızları ve gölgeyi çubuk çizer: ---------
// ik2 ışık havuzu (yeri, gücü) ya da yıldızların görünürlüğü; ik kayan yıldız ya da gölge (yeri, açısı, görünürlüğü)
const ISK = OLCU.isk, YERDEN = 1.4; // ışığının otururkenki yeri; ayakta bu kadar yükselir
// ---------- toplantı: kravatını takar, mikrofonuna coşkuyla konuşur; mikrofon kapalıymış. Söyledikleri yere düşer, utanıp simgenin arkasına çöker ----------
// arkasından çıkardığını simgenin üstüne koyar; c havadaki eşyadır
function* koy(c, ms, h) { const s = h.s ?? 1, x0 = P.x; yield* surer(ms, (t, u) => { const w = cik2(u); c.x = x0 + (h.x - x0) * w + 8 * sin(PI * w); c.y = 7 + (h.y - 7) * w; c.z = P.y + 9 + (h.z - P.y - 9) * w + (h.yuk ?? 4) * sin(PI * w); c.s = s * (.2 + .8 * Math.min(1, w * 1.4)); c.e = (h.e || 0) + (h.don ?? .5) * sin(PI * w); }); }
kaydet('toplanti', (function* () {
  const M = { x: 11, s: 1, ...OLCU.mik }, X0 = OLCU.sola ?? -4.5, AGZ = TEPE + OLCU.ag;
  // kravat: takar, düğümünü sıkar
  yield* poz(120, { sag: -.2, sagO: -.95, yon: .3, bakX: .7, q: .07 }, cik2); yield* bekle(40); P.kra = .05; P.krZ = -1.6; P.krE = .6; P.tcL = 'kravat';
  yield* ayni(poz(190, { kra: 1 }, geri), poz(190, { tuL: 1, tuR: 1, sag: .3, sagO: 0, yon: 0, bakX: 0, bakY: .75, q: .03 }, ara), poz(240, { krE: -.14 }, ara));
  yield* ayni(poz(120, { krZ: .5, bakY: -.35, q: -.06, goz: .5 }, cik2), poz(160, { krE: 0 }, ara)); yield* poz(130, { krZ: 0, q: 0, goz: 1, bakY: 0 }, geri); yield* poz(120, { tuL: 0, tuR: 0 }, ara); P.tcL = '';
  // mikrofonu önüne çeker
  yield* poz(110, { sag: -.2, sagO: -.95, yon: .35, bakX: .8, q: .07 }, cik2); const m = yeni('masamik', 4, 7, TEPE + 9, { s: .1 }); P.tcR = 'masamik'; P.tuR = 1;
  yield* ayni(koy(m, 320, { x: M.x, y: -14, z: TEPE + .5, s: M.s, yuk: 9 }), poz(300, { x: X0, yon: .16, bakX: .6, bakY: .2, sagO: .1, q: -.04 }, ara)); yield* ayni(poz(60, { ikQ: .03, y: TEPE - 1, q: .06 }, cik2), esyaya(m, 60, { z: TEPE - .5 }, cik2)); yield* ayni(poz(150, { ikQ: 0, y: TEPE, q: 0 }, geri), esyaya(m, 120, { z: TEPE + .5 }, ara), poz(170, { tuR: 0, ...EL, bakY: 0 }, ara)); P.tcR = '';
  // konuşur: her cümle bir balon olup havada kalır, coşkusu gittikçe artar
  const B = [], BY = [[X0 - 17, 14, .06, .92], [ISK[0] > 3 ? 17.5 : 13.5, ISK[0] > 15 ? 31.5 : 28, -.05, .98], [X0 - 15.5, 27, -.07, 1.06], [X0 + 2, 43, .04, 1.12]], balon = i => { const [x, z, e, s] = BY[i], sol = x < X0, c = yeni('balon', X0 + (sol ? -5 : 5), -15, AGZ + 2, { s: .05, d: sol ? 0 : PI, e: e * 4 }); B.push(c); return ayni(esyaya(c, 230, { s: s * .96 }, geri), esyaya(c, 290, { x, z: TEPE + z + OLCU.ust * (i ? 1 : .4), e }, cik2)); };
  yield* ayni(surer(2150, (t, u) => {
    const o = Math.min(1, t / 120) * Math.min(1, (2150 - t) / 90), k = .75 + .5 * u, h = 2 * PI * t / 1000, s = sin(h * 1.95), ss = sin(h * 3.9);
    P.ag = o * Math.max(0, (.42 + .20 * u) + .38 * sin(h * 6.1) + .16 * sin(h * 9.7 + 1)); P.eg = o * k * (.085 * s + .03 * ss) + .03 * o; P.yon = .16 + o * k * .24 * sin(h * 1.15); P.bakX = .30 + .35 * o * sin(h * 1.15 + .4); P.bakY = -.2 * o; P.q = o * .035 * ss; P.y = TEPE + o * u * 1.6 * Math.max(0, ss); P.goz = 1 + .08 * o * u; P.krE = o * (.22 * sin(h * 1.95 - .9) + .06 * ss) * k; P.alev = 1 + .22 * u * o;
    P.sol = .3 + o * k * (1.25 + .75 * sin(h * 1.95 + .5)); P.sag = .3 + o * k * (.95 + .8 * sin(h * 1.95 + 2.4)); P.solU = 1 + .12 * o; P.sagU = 1 + .05 * o; P.solO = P.sagO = .12 * o;
  }), ...[120, 680, 1220, 1740].map((t, i) => sonra(t, balon(i))));
  // bitirdi: alkış bekler, ses yok
  P.ag = 0; P.gul = 1; yield* poz(160, { sol: 1.5, sag: 1.35, solU: 1.1, sagU: 1.05, eg: -.03, yon: .1, q: -.05, y: TEPE, krE: 0, bakX: 0, alev: 1.1 }, geri); yield* bekle(380); P.gul = 0;
  yield* poz(100, { bakX: -.85, bakY: 0, goz: 1 }, cik2); yield* bekle(150); yield* ayni(poz(120, { bakX: .85, bakY: .15 }, ara), poz(240, { ...EL, q: 0, alev: 1 }, ara)); yield* bekle(80);
  // mikrofona vurur: tık tık
  P.tcR = 'masamik'; for (let i = 0; i < 2; i++) { yield* poz(100, { tuR: .72, eg: .05 }, ara); yield* ayni(poz(50, { tuR: 1, eg: .07 }, gir2), sonra(30, esyaya(m, 45, { e: .10 }, cik2))); yield* ayni(poz(80, { tuR: .7 }, cik2), esyaya(m, 130, { e: 0 }, geri)); } yield* poz(140, { tuR: 0, eg: .12, goz: .6 }, ara); P.tcR = ''; yield* bekle(150);
  // kocaman çarpı: mikrofon kapalıymış
  const zc = TEPE + 11.5 * M.s, xc = M.x - 1.6 * M.s, a = yeni('carpi', xc, -19, zc, { s: .05, e: -.9 }), b = yeni('carpiI', xc, -19, zc, { s: .05, e: -.9 }), ik = (ms, h, e) => ayni(esyaya(a, ms, h, e), esyaya(b, ms, h, e));
  yield* ayni((function* () { yield* ik(120, { s: 1.34, e: .12 }, cik2); yield* ik(110, { s: .92, e: 0 }, ara); })(), sonra(40, poz(90, { goz: 1.2, ag: .55, eg: -.12, q: -.09, sol: 1.2, sag: 1.0, alev: .8, krE: .3 }, cik2)), sonra(90, SARS(260, .02)));
  yield* poz(160, { q: 0, eg: -.05, krE: -.12, ag: .2 }, geri); yield* poz(120, { krE: 0 }, ara); yield* bekle(460);
  // söyledikleri havadan düşer; sonuncusu başına
  const dus = (c, i) => (function* () { const z0 = c.z, e0 = c.e, yo = i === 1 ? 1 : -1; yield* esyaya(c, 60, { z: z0 + .8 }, cik2); yield* surer(420, (t, u) => { c.z = z0 + .8 - (z0 - TEPE + 13) * gir2(u); c.e = e0 + yo * .9 * gir2(u); c.x += yo * .05; c.s = BY[i][3] * (1 - gir(Math.max(0, (u - .6) / .4))); }); c.s = 0; })(), BAS = TEPE + 28 + OLCU.ust;
  yield* ayni(dus(B[0], 0), sonra(170, dus(B[1], 1)), sonra(90, dus(B[2], 2)), poz(180, { sol: .15, sag: .15, solU: .95, sagU: .95, goz: 1.08 }, ara), (function* () { yield* poz(90, { bakX: -.9, bakY: -.4 }, cik2); yield* poz(280, { bakX: -.6, bakY: .8 }, ara); yield* poz(100, { bakX: .7 }, ara); })(),
    sonra(430, (function* () { const c = B[3], z0 = c.z; yield* esyaya(c, 60, { z: z0 + .8 }, cik2); yield* esyaya(c, 200, { z: BAS, e: .1 }, gir2); yield* ayni(poz(60, { q: .19, goz: .05, alev: .4, eg: .03 }, cik2), esyaya(c, 60, { z: BAS - 4 }, cik2)); yield* ayni(poz(230, { q: 0, goz: .6, alev: .7, eg: -.02, bakX: 0, bakY: .3 }, geri), surer(520, (t, u) => { c.x = X0 + 2 - 21 * u; c.z = BAS - 4 + 7 * 4 * u * (1 - u) - (BAS - TEPE + 8) * gir(u); c.e = .1 - 2.6 * u; c.s = BY[3][3] * (1 - gir(Math.max(0, (u - .7) / .3))); })); c.s = 0; })()));
  yield* bekle(130);
  // yavaşça simgenin arkasına çöker, gözleri kenarda kalır
  P.on = 0; const GZ = TEPE - (OLCU.goz ?? OLCU.yuz) + 3.4; yield* poz(950, { y: GZ, q: .08, alev: .45, bakY: .1, sol: .1, sag: .1, eg: 0 }, yum); P.kra = 0; P.ag = 0; yield* bekle(120); yield* poz(90, { bakX: -.85, goz: .8 }, cik2); yield* bekle(170); yield* poz(120, { bakX: .85 }, ara); yield* bekle(170); yield* poz(290, { y: 2, q: .14, x: 0 }, gir2); yield* poz(170, { q: 0 }, ara);
  // eli uzanır, mikrofonu da aşağı alır
  P.tcR = 'masamik'; yield* poz(150, { tuR: 1 }, cik2); yield* bekle(90); yield* esyaya(m, 80, { e: -.1 }, cik2); yield* ayni(esyaya(m, 280, { z: -3, x: M.x - 3, e: -.25 }, gir2), sonra(30, ik(240, { s: .02, e: -.6 }, gir2))); C.length = 0; P.tcR = ''; P.tuR = 0; P.y = 0;
  yield* poz(90, { goz: 1, bakX: 0, bakY: 0, alev: 1 }, ara); yield* poz(240, SAKIN, ara);
})(), { bas: UST, kadraj: [7, 34, 9] });

// ---------- tamirci: koca anahtarı simgenin köşesine geçirir, bütün gücüyle çevirir; simge değil kendisi döner ----------
kaydet('tamirci', (function* () {
  const PX = 14.2, PZ = TEPE + 1.7, G = OLCU.tut ?? OLCU.ag - 3.4, RO = OLCU.ro ?? 15, XT = OLCU.usta ?? 1.5;
  yield* poz(120, { sag: -.2, sagO: -.95, yon: .35, bakX: .8, q: .07 }, cik2); yield* bekle(50);
  // arkasından çıkarır, yanına diker
  const c = yeni('anahtar', 6, 7, TEPE - 2, { s: .3, e: .3 }), DIK = { x: 14.8, y: -13, z: TEPE + 6.6, e: .06 }; P.tcR = 'anahtar'; P.tuR = 1;
  yield* ayni(surer(330, (t, u) => { const w = cik2(u); c.x = 6 + (DIK.x - 6) * w + 5 * sin(PI * w); c.y = 7 - 20 * w; c.z = TEPE - 2 + 9.6 * w + 8 * sin(PI * w); c.s = .3 + .7 * Math.min(1, w * 1.4); c.e = .3 + .6 * sin(PI * w) - .24 * w; }), poz(300, { x: -1.5, yon: .15, sagO: .1, bakY: -.4, q: -.06 }, cik2)); yield* ayni(esyaya(c, 70, { z: TEPE + 5.4 }, gir2), poz(70, { q: .09 }, cik2), sonra(50, SARS(170, .03))); yield* ayni(poz(130, { q: 0, bakY: 0 }, geri), esyaya(c, 110, { z: DIK.z }, cik2));
  P.gul = 1; yield* poz(120, { eg: -.07, q: -.03 }, geri); yield* bekle(260); P.gul = 0;
  // köşeye geçirir: tak
  yield* ayni(esyaya(c, 200, { x: PX + 4, z: PZ + 9, e: .55 }, ara), poz(180, { bakX: .9, bakY: .5, eg: -.03, q: -.05, yon: .3 }, ara)); yield* ayni(esyaya(c, 76, { x: PX, z: PZ, e: .22 }, gir2), poz(76, { eg: .06, q: .05 }, gir2)); yield* ayni(SARS(230, .045), surer(200, (t, u) => { P.ikX = .8 * (1 - u) * sin(t / 14); })); P.ikE = P.ikX = 0;
  // iki eliyle asılır; simge kıpırdamaz
  P.tcL = 'anahtar'; yield* ayni(poz(170, { tuL: 1, x: XT, yon: .55, eg: .05, bakY: 0, goz: .9 }, ara), esyaya(c, 170, { e: .12 }, ara)); yield* bekle(60);
  yield* ayni(poz(190, { eg: -.20, q: .06, goz: .35, x: XT - 2, aX: 1.2, bX: 2.2, aE: -.12, bE: -.12 }, ara), esyaya(c, 190, { e: -.10 }, ara));
  yield* surer(700, (t, u) => { const o = Math.min(1, t / 100), z = sin(t / 13); c.e = -.10 - .12 * u + .012 * z * o; P.eg = -.20 - .10 * u + .012 * z * o; P.q = .06 + .035 * u + .012 * z * o; P.ikE = -.030 * u + .004 * z * o; P.goz = .35 - .12 * u; P.alev = 1 + .55 * u; P.ag = .16 * o; });
  yield* ayni(poz(110, { eg: .05, q: -.03, goz: 1.1, ikE: 0, alev: 1, ag: .45, ...AYAK }, cik2), esyaya(c, 160, { e: .16 }, geri)); yield* poz(140, { ag: 0, goz: 1, eg: 0, q: .04 }, ara); yield* bekle(130); yield* poz(90, { goz: .5, bakY: .2 }, ara); yield* bekle(150);
  // öbür yana yüklenir: ayakları yerinde koşar, sonra anahtar boşa döner
  yield* ayni(poz(160, { eg: .16, q: .03, bakY: 0, x: XT }, ara), esyaya(c, 160, { e: .22 }, ara));
  yield* surer(640, (t, u) => { const o = Math.min(1, t / 90), z = sin(t / 12), A_ = { yol: 26, basma: .5, kalk: 3 }, a = ayak(t / 210, A_, o), b = ayak(t / 210 + .5, A_, o); Object.assign(P, { aX: a[0] * .7, aY: a[1], aE: a[2], bX: b[0] * .7, bY: b[1], bE: b[2] }); P.eg = .16 + .12 * u + .01 * z; P.goz = .5 - .25 * u; P.alev = 1 + .8 * u; c.e = .22 + .07 * u + .012 * z; P.ikE = .025 * u + .004 * z; P.ag = .2 * o; });
  // döner: gövdesi anahtara sarılı, ayakları arkada savrulur
  const b0 = { x: P.x, y: P.y, eg: P.eg, yon: P.yon }, t0 = c.e, t1 = 4 * PI - PI / 2, MS = 1150; P.goz = 1.2; P.ag = .8; c.y = -14;
  yield* surer(MS, (t, u) => {
    const w = u < .22 ? u * u / .22 * .5 / .89 : (u - .11) / .89, th = t0 + (t1 - t0) * w, k = yum(Math.min(1, t / 210)), tk = (th + PI / 2) * k, dx = sin(th), dz = cos(th), l = 16 - G;
    c.e = th; const ox = PX + RO * dx + l * sin(tk), oz = PZ + RO * dz + l * cos(tk) - 16; P.tak = tk; P.x = b0.x + (ox - b0.x) * k; P.y = b0.y + (oz - b0.y) * k; P.eg = b0.eg * (1 - k); P.yon = b0.yon * (1 - k); P.q = -.05 * k; const f = t / 31; P.aX = -1.5 * k; P.bX = 1.5 * k; P.aE = k * .55 * sin(f); P.bE = -k * .55 * sin(f); P.aY = P.bY = 0; P.alev = 1.8 - .5 * k; P.ikE = .025 * (1 - k) + .018 * k * sin(th); P.ag = .8;
  });
  // anahtar köşeden kurtulur, onunla birlikte havaya fırlar, simgenin tepesine çakılır
  P.tak = 0; P.ikE = 0; const e0 = c.e - 4 * PI, X1 = -1.5; c.e = e0;
  yield* ayni((function* () { yield* poz(270, { y: TEPE + 17 }, cik2); yield* poz(230, { y: TEPE }, gir2); })(), poz(500, { x: X1, ...AYAK }, yum), poz(260, { sol: 2.5, q: -.1 }, cik2), poz(110, { tuL: 0 }, ara), surer(500, (t, u) => { const w = yum(Math.min(1, u * 1.25)); c.e = e0 + (.10 - e0) * w; c.x = PX + (DIK.x - PX) * w; c.z = PZ + (P.y + 6.6 - PZ) * Math.min(1, u * 2.2); }), SARS(300, .04)); P.tcL = ''; c.e = .10; c.y = -13;
  yield* ayni(poz(76, { ikQ: .10, y: TEPE - 3.2, q: .30, goz: .05, ag: 0, sol: 1.2, alev: .55 }, cik2), esyaya(c, 76, { z: TEPE + 3.2 }, cik2)); yield* ayni(poz(240, { ikQ: 0, y: TEPE, q: 0, sol: .7, alev: 1 }, geri), esyaya(c, 200, { z: DIK.z }, geri)); yield* sersem(700); yield* kirp();
  // anahtarı inceler, suç anahtarda
  yield* ayni(esyaya(c, 240, { x: 16.2, z: TEPE + 11, e: -.12, y: -15 }, ara), poz(220, { bakX: .9, bakY: -.3, yon: .42, goz: .6, eg: .06, sol: .3 }, ara)); yield* bekle(150); yield* esyaya(c, 260, { d: PI }, ara); yield* poz(120, { eg: .10, goz: .5 }, ara); yield* bekle(220);
  for (let i = 0; i < 2; i++) { yield* poz(115, { yon: -.42, bakX: -.3 }, ara); yield* poz(120, { yon: .48, bakX: .5 }, ara); } yield* poz(110, { yon: .1, bakX: 0, bakY: 0, eg: 0, goz: .75 }, ara);
  // omzunun üstünden arkaya atar
  yield* ayni(esyaya(c, 120, { z: TEPE + 7, e: .3 }, cik2), poz(120, { q: .08 }, cik2)); P.on = 0; const f0 = { x: c.x, y: c.y, z: c.z, e: c.e }; P.sag = 1.9; P.sagU = 1.3;
  yield* ayni(surer(560, (t, u) => { const OR = 12, x0 = f0.x + OR * sin(f0.e), z0 = f0.z + OR * cos(f0.e), x = x0 - (x0 - 1) * cik2(u), z = z0 + 11 * 4 * u * (1 - u) - (z0 - TEPE + 17) * u * u; c.e = f0.e - (2 * PI + f0.e) * cik2(Math.min(1, u * 1.15)); c.y = f0.y + 28 * Math.min(1, u * 2); c.x = x - OR * sin(c.e); c.z = z - OR * cos(c.e); }), poz(120, { sag: 2.7, sagU: 1.2, q: -.06 }, cik2), poz(90, { tuR: 0 }, yum), sonra(190, poz(200, { ...EL, q: 0, x: 0 }, ara))); C.length = 0; P.on = 1; P.tcR = '';
  // ellerini çırpar
  for (let i = 0; i < 2; i++) { yield* poz(85, { sol: -.75, sag: -.75, solO: .5, sagO: .5, solU: 1.2, sagU: 1.2, goz: .9 }, cik2); yield* poz(85, { sol: -.35, sag: -.35 }, ara); } P.gul = 1; yield* poz(130, { ...EL, q: -.03, goz: 1 }, geri); yield* bekle(260); P.gul = 0; yield* poz(240, YT(), ara);
})(), { bas: UST, kadraj: [21, 26, 7] });

// ---------- ressam: beresini takar, kendi ışığını boyar; son dokunuşta ışığı fırçada kalır, sürüp geri alır ----------
kaydet('ressam', (function* () {
  const T = [ISK[0], TEPE + ISK[1] + (ISK[1] > 15 ? 1.5 : 0)], KARIN = ISK[1] < 15, PL = { nX: -13.5, nY: -13, nZ: 5.6, nE: -.12, ...OLCU.palet }, FX = OLCU.firca ?? 0, SON = OLCU.ekran ? .2 : 0, BEKLE = (z = 24) => ({ ...uc(18.5 + FX, TEPE + z, 15 + FX * .8, TEPE + z - 14), y: -14 });
  const uc = (x, z, hx, hz) => { let e = Math.atan2(hx - x, hz - z); if (e < -.6) e += 2 * PI; return { x, z, e }; };
  yield* tak('bere', 260); yield* poz(110, { sol: 1.95, solU: 1.12, sag: .4, sagU: 1, bakX: -.5, bakY: -.5 }, ara); yield* poz(90, { bsE: -.12, eg: -.05 }, ara); yield* poz(190, { bsE: 0, eg: 0, ...EL, bakX: 0, bakY: 0 }, yum);
  // palet bir elinde, iri fırça öbüründe
  yield* cikar('palet', .92, PL, -1, 280); yield* poz(140, { tuR: 0, sag: -.2, sagO: -.95, yon: .35, bakX: .8, q: .06 }, yum);
  const c = yeni('firca', 5, 7, TEPE + 4, { s: .2, e: PI }), h0 = BEKLE(); P.tcR = 'firca'; P.tuR = 1;
  yield* ayni(surer(310, (t, u) => { const w = cik2(u); c.x = 5 + (h0.x - 5) * w + 4 * sin(PI * w); c.y = 7 - 21 * w; c.z = TEPE + 4 + (h0.z - TEPE - 4) * w; c.s = .2 + .8 * Math.min(1, w * 1.4); c.e = PI + (h0.e - PI) * w + .35 * sin(PI * w); }), poz(270, { yon: .05, bakX: .5, bakY: -.6, sagO: .1, q: -.05 }, ara)); yield* poz(120, { q: 0 }, geri);
  // boyaya batırır, karıştırır; fırçası yüzünün altından uzanır
  const BX = PL.nX - 4.2, BZ = TEPE + PL.nZ + 2.0; yield* ayni(surer(380, (t, u) => { const w = yum(u), h = uc(BX, BZ, 5, TEPE + 3.2); c.x = h0.x + (h.x - h0.x) * w; c.z = h0.z + (h.z - h0.z) * w - 5 * sin(PI * w); c.e = h0.e + (h.e - h0.e) * w; c.y = -14 - 4 * w; }), poz(240, { bakX: -.8, bakY: .5, yon: -.15, eg: -.03 }, ara)); const k0 = { x: c.x, z: c.z };
  yield* surer(460, (t, u) => { const f = 2 * PI * 2.2 * u, o = Math.min(1, t / 80) * Math.min(1, (460 - t) / 80); c.x = k0.x + 1.5 * o * cos(f); c.z = k0.z + 1.0 * o * sin(f); P.eg = -.03 + .02 * sin(f); P.nZ = PL.nZ + .25 * sin(f + 1); if (u > .5) { c.t = 'fircaB'; P.tcR = 'fircaB'; } });
  // ışığını boyar: her sürüşte büyür
  const HX = KARIN ? T[0] + 14 : Math.max(11, Math.min(15, T[0] + 11)), HZ = KARIN ? T[1] - 6 : T[1] - 13, bk = KARIN ? .55 : -.95, bx = KARIN ? .1 : Math.max(-.5, Math.min(.85, T[0] / 14)), g = (dx, dz) => uc(T[0] + dx, T[1] + dz, HX + dx * .5, HZ + dz * .4);
  const git = (ms, h, y, yay_ = 0) => { const a = { x: c.x, y: c.y, z: c.z, e: c.e }; return surer(ms, (t, u) => { const w = yum(u); c.x = a.x + (h.x - a.x) * w + yay_ * sin(PI * w); c.z = a.z + (h.z - a.z) * w; c.e = a.e + (h.e - a.e) * w; c.y = a.y + (y - a.y) * w; }); };
  yield* ayni(git(400, g(5, -1), -12, 9), poz(260, { bakX: bx, bakY: bk, yon: .08, eg: -.04, goz: .85 }, ara));
  const sur = (a, b, al, ms) => ayni(surer(ms, (t, u) => { const w = ara(u); Object.assign(c, g(a[0] + (b[0] - a[0]) * w, a[1] + (b[1] - a[1]) * w + 2.6 * sin(PI * u))); }), poz(ms, { alev: al, eg: .055 * Math.sign(b[0] - a[0]), fitE: KARIN ? 0 : .30 * Math.sign(b[0] - a[0]), q: .02 }, ara));
  yield* sur([5, -1], [-4, .5], 1.15, 240); yield* sur([-4, .5], [4.5, 2.5], 1.32, 240); yield* sur([4.5, 2.5], [-3, 4.5], 1.5, 230); yield* ayni(poz(150, { fitE: 0, eg: 0 }, geri), git(180, g(8, -2), -12));
  // geri çekilip bakar, beğenir
  yield* ayni(poz(180, { eg: -.13, goz: .6, x: -1.2, q: -.03 }, ara), git(200, BEKLE(), -14)); P.gul = 1; yield* surer(380, t => { P.eg = -.13 + .05 * sin(t / 60); }); P.gul = 0; yield* poz(80, { goz: 1.05, eg: -.05 }, cik2); yield* bekle(90);
  // son bir dokunuş: ışığı fırçaya yapışır
  yield* ayni(git(240, g(3, 0), -12), poz(230, { goz: .7, eg: .03, x: 0 }, ara)); yield* ayni(git(100, g(0, .5), -12), poz(100, { q: .04 }, gir2)); yield* bekle(70);
  yield* surer(170, (t, u) => { Object.assign(c, g(4.5 * u, 3.5 * u)); P.fitE = KARIN ? 0 : .5 * u; P.alev = 1.5 * (1 - .55 * u); P.mar = .55 * u; P.marE = -.7 * (1 - u); }); P.fitE = 0; const D = OLCU.dum;
  yield* ayni(poz(60, { alev: SON }, gir2), poz(200, { mar: 1.12 }, geri), poz(240, { marE: 0 }, geri), git(260, BEKLE(), -14), poz(200, { q: 0, goz: 1, bakX: 0, bakY: 0, eg: -.04, yon: .05 }, ara), puf(D[0][0], -2, TEPE + D[0][1] - 1, 2.8, 800, 11, 1.4), sonra(230, puf(D[1][0], -2, TEPE + D[1][1], 2.6, 800, 11, -1.2)));
  // farkında değil, gururla poz verir
  P.gul = 1; yield* poz(150, { sol: .3, eg: -.09, q: -.05 }, geri); yield* bekle(400); P.gul = 0; P.goz = 1; yield* ayni(poz(120, { bakX: bx * .6, bakY: bk, eg: -.02, q: 0 }, cik2)); yield* bekle(260); yield* kirp();
  yield* poz(100, { bakX: .95, bakY: -.3, yon: .3 }, cik2); yield* bekle(90); yield* ayni(poz(90, { goz: 1.2, ag: .7, q: -.1, eg: -.12 }, cik2), (function* () { yield* poz(120, { y: TEPE + 5 }, cik2); yield* poz(120, { y: TEPE }, gir2); yield* poz(76, { q: .12 }, cik2); yield* poz(140, { q: 0, ag: .25 }, geri); })(), surer(420, (t, u) => { c.z = h0.z + 4 * sin(PI * Math.min(1, u * 1.6)); P.marE = .25 * sin(t / 45) * (1 - u); })); yield* bekle(80);
  // fırçayı ışığının yerine sürer: bir, iki, üç, yeniden yanar
  yield* ayni(git(240, g(4, .5), -12), poz(230, { goz: .5, ag: 0, bakX: bx * .5, bakY: 0, yon: .05, eg: 0 }, ara));
  for (let i = 0; i < 3; i++) { const s = i % 2 ? 1 : -1; yield* surer(130, (t, u) => { const w = yum(u); Object.assign(c, g(-s * 4 + s * 8 * w, .3 - .8 * sin(PI * u))); P.q = .07 * sin(PI * u); P.eg = .05 * s * (2 * w - 1); P.bsE = .06 * s * sin(PI * u); P.marE = -s * .8 * sin(PI * u); P.mar = 1.12 - .24 * (i + w); P.alev = Math.max(SON, .12 * (i + w)); }); }
  yield* ayni(poz(110, { mar: 0 }, gir2), poz(300, { alev: 1.85 }, geri), poz(120, { goz: 1.18, q: -.1, ag: .5, eg: 0, sol: 1.3, bsY: 2.2, bsE: 0 }, cik2), git(220, BEKLE(21), -14)); P.mar = 0; P.marE = 0; yield* ayni(poz(220, { alev: 1, q: 0, ag: 0, goz: 1, bsY: 0, bsE: .16 }, geri), poz(200, { bakX: 0, bakY: 0 }, ara)); P.gul = 1; yield* surer(560, (t, u) => { const o = Math.min(1, t / 120) * Math.min(1, (560 - t) / 120); P.eg = .07 * sin(t / 89) * o; P.q = .02 * o * (1 - cos(t / 44)); }); P.gul = 0;
  // toplar
  yield* ayni((function* () { const f = { x: c.x, y: c.y, z: c.z }; yield* surer(250, (t, u) => { const w = yum(u); c.x = f.x + (5 - f.x) * w + 4 * sin(PI * w); c.y = f.y + (7 - f.y) * w; c.z = f.z + (TEPE + 4 - f.z) * w; c.s = 1 - .8 * w; }); c.s = 0; P.tcR = ''; P.tuR = 0; })(), poz(240, { yon: .3, bakX: .7 }, ara)); C.length = 0; P.sag = -.1; P.sagO = -.6; yield* ayni(sakla(-1, 240), poz(150, { sag: .3, sagO: 0 }, ara)); yield* poz(100, { yon: 0, bakX: 0 }, ara); yield* cikart(190); yield* poz(240, YT(), ara);
})(), { bas: UST, kadraj: [11, 24, 11] });

// ---------- okur: gözlüğünü takar, koca kitabını açar, okurken uyuyakalır; kitap yüzüne kapanır, gözlüğü kitabın dışında kalır ----------
kaydet('okur', (function* () {
  const YUZ = OLCU.goz ?? OLCU.yuz, KIT = { nX: 0, nY: -19, nZ: 5.0, nE: 0, nD: 0, nK: .62, ...OLCU.kitap }, S = OLCU.kitapS ?? .94, FZ = YUZ - .6;
  yield* poz(110, { q: .14 }, cik2); yield* poz(130, { otur: 1, y: OY, q: .1 }, ara); yield* poz(150, { q: 0 }, geri);
  // gözlüğü tepesinden indirir, burnuna oturtur
  yield* poz(140, { q: .08, sol: 1.2, sag: 1.2, bakY: -.6 }, cik2); P.bs = 'gozluk'; P.bsY = 15; P.bsS = .05;
  yield* ayni(poz(180, { bsS: 1.12 }, geri), poz(180, { sol: 2.75, sag: 2.75, solU: 1.5, sagU: 1.5, q: -.06, bakY: -1 }, cik2)); yield* bekle(60);
  yield* poz(170, { bsY: 0, bsS: 1, sol: 1.9, sag: 1.9, solU: 1.12, sagU: 1.12, solO: .35, sagO: .35, bakY: 0 }, gir2); yield* poz(60, { q: .10, bsY: -.7, goz: .3 }, cik2); yield* poz(170, { q: 0, bsY: 0, goz: 1.06 }, geri); yield* bekle(130); yield* poz(130, { ...EL, goz: 1 }, ara);
  // kitabı çıkarır, kucağına dayar
  P.nK = KIT.nK; yield* cikar('kitap', S, KIT, 1, 320); yield* poz(120, { bakY: .8, goz: .85, eg: 0 }, ara); yield* ayni(poz(260, { bakX: -.55 }, ara)); yield* poz(420, { bakX: .55 }, ara);
  // sayfayı çevirir
  yield* poz(130, { tuL: .35, sol: 1.9, solO: .5, bakX: -.6 }, ara); P.syf = 0.999; yield* ayni(surer(480, (t, u) => { P.syf = .999 * (1 - ara(u)); P.nZ = KIT.nZ + .35 * sin(PI * u); P.nE = -.03 * sin(PI * u); }), poz(480, { bakX: .5, sol: 1.2 }, ara), poz(240, { eg: .03 }, ara)); P.syf = -1; yield* poz(130, { tuL: 1, eg: 0, ...{ sol: .3, solO: 0 } }, ara);
  yield* ayni(poz(300, { bakX: -.4 }, ara), poz(300, { goz: .62 }, ara));
  // içi geçer, silkinir
  yield* poz(420, { goz: .3, q: .07, eg: .07, nE: .05, nZ: KIT.nZ - .5, bakX: 0, alev: .75, bsE: .04, bsY: -.4 }, yum); yield* bekle(50); yield* poz(90, { goz: 1.1, q: -.05, eg: -.03, nE: -.02, nZ: KIT.nZ + .5, alev: 1.05, bsE: 0, bsY: .4 }, cik2); yield* poz(150, { goz: .8, q: 0, eg: 0, nE: 0, nZ: KIT.nZ, alev: 1, bsY: 0 }, ara); yield* bekle(170);
  // bu kez iyice dalar: başı düşer, kitap yüzüne kapanır, gözlük kitabın dışında kalır
  yield* poz(560, { goz: .04, q: .12, eg: .09, nE: .07, nZ: KIT.nZ - .8, bakY: .9, alev: .55, bsE: .07, bsY: -.6 }, yum); yield* bekle(60); yield* poz(90, { q: -.03, eg: .02, nZ: KIT.nZ + 1 }, cik2);
  yield* poz(120, { nK: -.05, nZ: FZ + 1.2, nE: 0, q: .16, eg: 0, bsE: -.05 }, gir2); P.bsD = 1; P.bsY = .8; yield* ayni(SARS(160, .02), poz(60, { nZ: FZ - .5, q: .20, bsY: 3.0, bsE: .16 }, cik2)); yield* poz(150, { nZ: FZ, q: .07, bsY: -.35, bsE: -.05 }, ara); yield* poz(130, { bsY: 0, bsE: 0, q: .05 }, ara);
  // uyur: kitap nefesiyle kalkıp iner, yanında baloncuk büyür küçülür
  const b = yeni('kabar', 0, -15, 0, { s: .02 }), BB = [9.0, FZ - 4.6], bal = r => { b.s = r; b.x = P.x + BB[0] + r * .62; b.z = P.y + BB[1] - 1.4 + r * .55; };
  yield* surer(2350, (t, u) => { const T = 940, v = t / T, n = (1 - cos(2 * PI * v)) / 2, o = Math.min(1, t / 200); P.nZ = FZ + 1.1 * n * o; P.q = .05 - .075 * n * o; P.bsY = 1.0 * n * o; P.bsE = .035 * sin(2 * PI * v) * o; P.nE = -.02 * sin(2 * PI * v) * o; P.alev = .5 + .14 * n; bal(v < 2 ? .5 + (2.6 + .9 * Math.floor(v)) * n : .5 + 5.6 * ara((v - 2) / .5)); P.ikY = -.25 * n * o; });
  // baloncuk patlar, sıçrayarak uyanır; kitap kucağına düşer, gözlüğü yamulur
  const dm = [[-1, .5], [.3, 1.2], [1, .1], [.2, -.9]].map(([x, z]) => { const c = yeni('kabar', b.x + x * 3, -15, b.z + z * 3, { s: 1.1 }); return [c, x, z]; }), b0 = { x: b.x, z: b.z }; b.s = 0; P.ikY = 0;
  yield* ayni(surer(230, (t, u) => { for (const [c, x, z] of dm) { c.x = b0.x + x * (3 + 5 * cik2(u)); c.z = b0.z + z * (3 + 5 * cik2(u)) - 3 * u * u; c.s = 1.1 * (1 - u); } }), (function* () {
    yield* bekle(45); P.bsD = 0; P.goz = 1.2; yield* ayni(poz(130, { y: OY + 5.5, q: -.10, alev: 1.7, ag: .55, sol: 1.5, sag: 1.5, tuL: .3, tuR: .3, bakY: 0, bsE: .42, bsY: 2.2 }, cik2), poz(170, { nZ: KIT.nZ - 1, nK: KIT.nK }, gir2));
  })());
  C.length = 0; yield* poz(130, { y: OY, bsY: -1.9, bsE: .34 }, gir2); yield* ayni(poz(70, { q: .15, ikQ: .06, y: OY - 1.8, nZ: KIT.nZ - 1.6 }, cik2)); yield* poz(200, { q: 0, ikQ: 0, y: OY, ag: 0, alev: 1, nZ: KIT.nZ, tuL: 1, sol: .3 }, geri); yield* bekle(240); yield* poz(60, { goz: .05 }, ara); yield* poz(80, { goz: 1.05 }, ara); yield* bekle(150);
  // gözlüğünü ciddi ciddi düzeltir, okumaya döner
  yield* poz(170, { tuR: 0, sag: -.98, sagU: 1.72, sagO: .53, ...OLCU.elgoz }, ara); yield* ayni(poz(150, { bsE: 0, bsY: .5, q: -.03, goz: .7 }, geri), poz(150, { sagU: 1.8 }, ara)); yield* poz(90, { bsY: 0, q: 0 }, ara); yield* poz(170, { tuR: 1, sag: .3, sagU: 1, sagO: 0 }, ara);
  yield* poz(120, { bakY: .8, bakX: -.5, goz: .7 }, ara); yield* poz(560, { bakX: .5 }, ara); yield* bekle(80);
  // toplanır
  yield* ayni(sakla(-1, 260), poz(130, { bakY: 0 }, ara)); P.nK = 0; yield* poz(110, { sol: 2.0, sag: 2.0, solU: 1.15, sagU: 1.15, solO: .3, sagO: .3, yon: 0, bakX: 0, goz: 1 }, cik2); yield* poz(180, { bsY: 15, sol: 2.75, sag: 2.75, solU: 1.5, sagU: 1.5, solO: 0, sagO: 0, bakY: -.6 }, cik2); yield* poz(110, { bsS: .02 }, gir2); P.bs = ''; P.bsS = 1; P.bsY = 0;
  yield* poz(150, { otur: 0, y: TEPE, q: .1, ...EL }, ara); yield* poz(240, YT(), ara);
})(), { bas: UST, kadraj: [6, 14, 4] });

// ---------- hesap: yükselen sütunları merdiven gibi çıkar, grafik çöker; oku zorla yukarı büker, sütunlar da mecbur kalkar ----------
kaydet('hesap', (function* () {
  const BZ = TEPE + 1.7, SX = [-9.4, 0, 9.4], H = [.2, .2, .2], YS = 7.5, W = OLCU.ust || 0, tab = yeni('taban', 0, YS, TEPE - .1, { s: .02 }), sut = SX.map(x => [yeni('sutun', x, YS, BZ, { s: .02, k: .2 }), yeni('tepe', x, YS, BZ, { s: .02 })]);
  const kur = () => sut.forEach(([g, t], i) => { g.k = Math.max(.05, H[i]) / Math.max(.02, g.s); t.z = BZ + H[i]; }), Y = i => BZ + H[i] + 1.6;
  const boyla = (ms, h, e, bin = -1) => { const a = [...H]; return surer(ms, (t, u) => { const w = e(u); for (let i = 0; i < 3; i++) if (h[i] != null) H[i] = Math.max(0, a[i] + (h[i] - a[i]) * w); kur(); if (bin >= 0) P.y = Y(bin); }); };
  const ac = (i, ms) => surer(ms, (t, u) => { sut[i][0].s = sut[i][1].s = .02 + .98 * geri(u); kur(); });
  // zıplar, tabanı altından çıkar; ilk sütuna konar
  yield* poz(120, { q: .17, sol: -.3, sag: -.3, bakX: -.6, bakY: .3, yon: -.15 }, cik2);
  const hop = (i, ms, yuk) => { const x0 = P.x, y0 = P.y, q0 = P.q, k0 = P.sol; return surer(ms, (t, u) => { const f = yum(Math.min(1, u * 3.6)); P.x = x0 + (SX[i] - x0) * u; P.y = y0 + (Y(i) - y0) * u + 4 * yuk * u * (1 - u); P.q = q0 * (1 - f) - .09 * sin(PI * u) * f; P.sol = P.sag = k0 * (1 - f) + (.3 + 1.5 * sin(PI * u)) * f; P.eg = Math.sign(SX[i] - x0) * .10 * sin(PI * u); }); };
  yield* ayni(hop(0, 330, 9), surer(260, (t, u) => { tab.s = .02 + .98 * geri(u); }), sonra(70, ac(0, 200)), sonra(130, ac(1, 200)), sonra(190, ac(2, 200)));
  // her konuşta altındaki sütun onu yukarı iter, bir sonraki belirir
  const kon = function* (i, h) { yield* poz(66, { q: .17, sol: .9, sag: .9, eg: 0 }, cik2); const y = Math.min(1, 1); yield* ayni(boyla(230, h, geri, i), poz(230, { q: -.03 * y, sol: .3, sag: .3, bakX: i < 2 ? .7 : 0, bakY: i < 2 ? -.35 : 0, yon: i < 2 ? .25 : 0 }, geri)); };
  yield* kon(0, [5, 8, null]); yield* bekle(40); yield* poz(80, { q: .13, sol: -.2, sag: -.2 }, cik2); yield* hop(1, 280, 7); yield* kon(1, [null, 11.5, 15]); yield* bekle(30); yield* poz(80, { q: .13, sol: -.2, sag: -.2 }, cik2); yield* hop(2, 290, 8); yield* kon(2, [null, null, 19]);
  // ok: soldan yükselir
  const OX = OLCU.okx ?? 0, TU = OLCU.tutus ?? 0, A = [[-17.5, 9], [-13, 20], [-9.5, 15.5], [-5.5 - OX * .5, 38]], KZ = (OLCU.goz ?? OLCU.yuz) + (OLCU.kafa ?? 8.4) + 2, B = [[-18, KZ - 6], [-13.6, KZ + 7.5], [-8.6, KZ + 3.6], [SX[2] + 11.4 + 3.4 * TU, KZ - 1.4 - .4 * TU]], cz = [0, 1, 2].map(() => yeni('cizgi', 0, -12, 0, { s: .02, k: 1 })), bg = [0, 1, 2].map(() => yeni('bogum', 0, -12, 0, { s: .02 })), uc = yeni('okuc', 0, -12, 0, { s: .02, k: TU }); let N = A.map(p => [...p]), kal = 1;
  const ok = (p = 1) => { const uz = [0, 1, 2].map(i => Math.hypot(N[i + 1][0] - N[i][0], N[i + 1][1] - N[i][1])), T = uz[0] + uz[1] + uz[2]; let k = p * T; for (let i = 0; i < 3; i++) { const l = Math.max(0, Math.min(uz[i], k)), dx = (N[i + 1][0] - N[i][0]) / uz[i], dz = (N[i + 1][1] - N[i][1]) / uz[i], v = k > .01 && kal > .02; Object.assign(cz[i], { x: N[i][0], z: BZ + N[i][1], e: Math.atan2(dx, dz), s: v ? kal : .001, k: l / Math.max(.02, kal) }); Object.assign(bg[i], { x: N[i][0], z: BZ + N[i][1], s: v ? kal : .001 }); if (v) Object.assign(uc, { x: N[i][0] + dx * l, z: BZ + N[i][1] + dz * l, e: Math.atan2(dx, dz), s: kal * Math.min(1, .25 + p * 3) * 1.08 }); k -= uz[i]; } if (kal <= .02) uc.s = .001; };
  const buk = (ms, H_, e) => { const a = N.map(p => [...p]); return surer(ms, (t, u) => { const w = e(u); N = a.map((p, i) => [p[0] + (H_[i][0] - p[0]) * w, p[1] + (H_[i][1] - p[1]) * w]); ok(); }); };
  // zirvede kollarını açar, gururlanır
  yield* ayni(surer(420, (t, u) => ok(cik2(u))), poz(200, { sol: 2.3, sag: 2.3, solU: 1.15, sagU: 1.15, eg: -.05, q: -.06 }, geri), sonra(60, (function* () { P.gul = 1; })()));
  yield* surer(620, (t, u) => { const o = Math.min(1, t / 100) * Math.min(1, (620 - t) / 90); P.y = Y(2) + 1.8 * Math.abs(sin(t / 99)) * o; P.sol = 2.3 + .22 * sin(t / 70); P.sag = 2.3 + .22 * sin(t / 70 + 1); }); P.gul = 0; P.y = Y(2);
  // altı titrer, sonra çöker; o da onunla düşer
  yield* ayni(surer(260, (t, u) => { H[2] = 19 + .35 * sin(t / 9) * u; kur(); P.y = Y(2); }), poz(110, { goz: 1.18, bakY: .9, bakX: -.2, sol: 1.3, sag: 1.3, q: .02, eg: 0 }, cik2));
  yield* ayni(boyla(250, [19, 11, .4], gir2, 2), poz(230, { sol: 2.7, sag: 2.7, q: -.12, ag: .6, bakY: -.4 }, cik2)); yield* ayni(poz(66, { q: .30, goz: .05, ag: 0, sol: 1.2, sag: 1.2, alev: .7, ikQ: .04 }, cik2), SARS(200, .03)); yield* ayni(poz(210, { q: 0, goz: 1, sol: .4, sag: .4, alev: 1, ikQ: 0 }, geri), boyla(210, [18, 10.5, .4], ara, 2)); yield* bekle(90); yield* poz(80, { bakX: -.8, bakY: -.7, goz: 1.08 }, cik2); yield* bekle(130);
  // ok da kırılır, ucu kafasına iner
  yield* buk(110, A.map((p, i) => [p[0], p[1] + (i === 3 ? 4 : 1)]), cik2); yield* buk(230, B, gir2);
  yield* ayni(poz(70, { q: .24, goz: .05, eg: .07, alev: .35, bakY: 0 }, cik2), surer(300, (t, u) => { const z = 4.2 * 4 * u * (1 - u); N = B.map((p, i) => i === 3 ? [p[0], p[1] + z * 1.7] : i === 2 ? [p[0], p[1] + z * .5] : p); ok(); }), SARS(170, .025), sonra(75, poz(230, { q: .02, goz: .8, eg: .02 }, geri))); yield* sersem(430);
  // oka bakar, sinirlenir
  yield* poz(100, { bakX: -.7, bakY: -.7, goz: .62, eg: -.03 }, cik2); yield* ayni(poz(220, { alev: 1.6, q: .05 }, ara), bekle(260));
  // iki eliyle altından kavrar, halter gibi kaldırır; sütunlar önce direnir
  P.tcL = P.tcR = 'okuc'; yield* poz(200, { tuL: 1, tuR: 1, sol: 2.6, sag: 2.6, solU: 1.4, sagU: 1.4, q: .13, eg: 0, yon: 0, bakX: 0, bakY: -.8 }, ara); yield* bekle(90); const n0 = N.map(p => [...p]);
  yield* surer(800, (t, u) => { const o = Math.min(1, t / 90), z = sin(t / 12), k = cik(u); P.eg = -.05 * u + .014 * z * o; P.q = .13 - .09 * k + .014 * z * o; P.goz = .5 - .3 * u; P.alev = 1.6 + .5 * u; P.ag = .18 * o; N = n0.map((p, i) => i === 3 ? [p[0] - .8 * k, p[1] + 5.2 * k + .3 * z * o] : i === 2 ? [p[0], p[1] + 1.2 * k + .1 * z * o] : p); ok(); H[2] = .4 + .7 * u + .22 * z * o; H[0] = 18 - .5 * u + .15 * z * o; kur(); P.y = Y(2); P.ikE = .004 * z * o; }); P.ikE = 0;
  // birden kalkar; sol eli okta kalır
  const D = [[-17.5, 9], [-12 - OX * .15, 20.5], [-5.5 - OX * .5, 15.5], [-.7 - OX, 44.5]]; P.tcR = ''; yield* ayni(boyla(280, [5, 11.5, 21], cik2, 2), buk(280, D, cik2), esyaya(uc, 280, { k: 0 }, cik2), poz(110, { tuR: 0 }, cik2), poz(170, { eg: .03, q: -.12, goz: 1.15, ag: .5, alev: 1.2, sol: 1.35, solU: 1.1, sag: 2.4, sagU: 1.15, bakY: -.3 }, cik2)); yield* ayni(boyla(200, [5, 11.5, 19], ara, 2), poz(200, { q: .03, eg: 0, ag: 0, goz: 1, alev: 1, yon: .05, sag: .3, sagU: 1 }, geri), buk(200, D.map((p, i) => i === 3 ? [p[0], p[1] - 2] : p), ara));
  // oku tutmayı bırakmadan masum masum bakar
  yield* poz(120, { bakX: 0, bakY: 0 }, ara); yield* bekle(240); yield* poz(90, { bakX: -.85, goz: .85 }, cik2); yield* bekle(230); yield* poz(130, { bakX: .85 }, ara); yield* bekle(230); yield* poz(90, { bakX: 0, goz: 1 }, ara); P.gul = 1; yield* poz(150, { eg: -.05, q: -.04 }, geri); yield* bekle(560); P.gul = 0;
  // toplar: ok sönerken sütunlar onu simgeye indirir
  yield* poz(140, { tuL: 0, tuR: 0, ...EL, eg: 0, q: .03 }, ara); P.tcL = P.tcR = ''; yield* ayni(surer(240, (t, u) => { kal = 1 - yum(u); ok(); }), boyla(400, [.2, .2, .2], yum, 2), sonra(150, (function* () { yield* poz(80, { q: .08 }, cik2); })()));
  const y1 = P.y; yield* ayni(surer(300, (t, u) => { P.x = SX[2] * (1 - u); P.y = y1 + (TEPE - y1) * u + 4 * 5 * u * (1 - u); P.q = -.06 * sin(PI * u); P.sol = P.sag = .3 + 1.1 * sin(PI * u); }), sonra(60, surer(210, (t, u) => { const k = 1 - yum(u); tab.s = .02 + .98 * k; for (const [g, t_] of sut) g.s = t_.s = .02 + .98 * k; sut.forEach(([g, t_], i) => { g.x = t_.x = SX[i] * k; }); kur(); }))); C.length = 0; Object.assign(P, { x: 0, y: TEPE }); yield* poz(70, { q: .14 }, cik2); yield* poz(240, YT(), geri);
})(), { bas: UST, kadraj: [9, 5, 24] });

// ---------- sıkıştırma: kutuyu ağzına kadar doldurur, üstünde zıplayıp küçültür; başardım derken kutu patlar ----------
kaydet('sikistir', (function* () {
  const KX = 10.4, KY = -12, X0 = OLCU.kutux ?? -9, S0 = .85, KB = 12.4, YUZ = OLCU.goz ?? OLCU.yuz; let s = S0, q = 0, kz = TEPE - .2;
  yield* poz(120, { sag: -.2, sagO: -.95, yon: .35, bakX: .8, q: .07 }, cik2); yield* bekle(40);
  const k = yeni('kutu', 4, 7, TEPE + 6, { s: .1 }), kp = yeni('kkapak', 0, 7, 0, { s: .001 }), ke = yeni('kemer', 0, KY, 0, { s: .001 }); P.tcR = 'kutu'; P.tuR = 1;
  yield* ayni(koy(k, 330, { x: KX, y: KY, z: kz + 1, s: S0, yuk: 9 }), poz(310, { x: X0, yon: .2, bakX: .7, bakY: .3, sagO: .1, q: -.04 }, ara)); yield* ayni(poz(60, { ikQ: .03, y: TEPE - 1, q: .06 }, cik2), esyaya(k, 60, { z: kz - .8, k: .06 }, cik2)); yield* ayni(poz(150, { ikQ: 0, y: TEPE, q: 0 }, geri), esyaya(k, 130, { z: kz, k: 0 }, ara), poz(150, { tuR: 0, ...EL }, ara)); P.tcR = '';
  // üç klasörü ardı ardına içine atar
  const DS = [[-.6, -1.6, -.16], [.9, .6, .13], [0, 2.4, -.04]].map(([x, y, e]) => { const c = yeni('dosya', X0, 7, TEPE + 8, { s: .001 }); return [c, KX + x, KY + y, e]; }), RZ = kz + KB * S0;
  const at = i => (function* () { const [c, x, y, e] = DS[i], x0 = X0 + 6, z0 = TEPE + 14, z1 = RZ + .6; c.s = .5; yield* surer(330, (t, u) => { c.x = x0 + (x - x0) * u; c.y = 6 + (y - 6) * Math.min(1, u * 1.4); c.z = z0 + (z1 - z0) * u + 4 * 13 * u * (1 - u); c.s = .92 * Math.min(1, .35 + 1.3 * u); c.e = e - 2 * PI * (1 - u) * (i % 2 ? -1 : 1); }); yield* ayni(surer(150, (t, u) => { c.z = z1 - 1.2 * sin(PI * u); }), surer(150, (t, u) => { k.k = .09 * sin(PI * u); })); })();
  const el = function* () { yield* poz(90, { sag: -.3, sagO: -.7, eg: -.05, q: .05 }, cik2); yield* poz(120, { sag: 2.0, sagU: 1.2, sagO: .1, eg: .08, q: -.03 }, cik2); yield* poz(80, { sag: 1.2, eg: .02 }, ara); };
  yield* ayni(el(), sonra(80, at(0)), sonra(270, el()), sonra(350, at(1)), sonra(540, el()), sonra(620, at(2)), poz(200, { yon: .3, bakX: .8, bakY: .2 }, ara)); yield* poz(120, { ...EL, eg: 0, q: 0 }, ara);
  // kapağı kapanmaz: bastırır, yaylanıp geri kalkar
  const KH = RZ + 5.4; kp.s = .3; yield* ayni(surer(300, (t, u) => { const w = cik2(u); kp.x = X0 + 4 + (KX - X0 - 4) * w; kp.y = 6 + (KY - 6) * Math.min(1, w * 1.3); kp.z = TEPE + 10 + (KH - TEPE - 10) * w + 8 * sin(PI * w); kp.s = S0 * Math.min(1, .3 + w); kp.e = .10 + .7 * (1 - w); }), poz(220, { sag: 1.9, sagU: 1.15, eg: .05, bakY: -.1 }, cik2));
  const ez = (ms, d, e) => { const z0 = kp.z, f = DS.map(d_ => d_[0].z), e0 = kp.e; return surer(ms, (t, u) => { const w = e(u); kp.z = z0 + (KH - d - z0) * w; kp.e = e0 + ((d ? .02 : .10) - e0) * w; DS.forEach((d_, i) => { d_[0].z = f[i] + (RZ + .6 - d * .95 - f[i]) * w; }); }); };
  yield* ayni(poz(110, { sag: 2.5, eg: -.05, q: -.05 }, cik2)); yield* ayni(poz(80, { sag: 1.45, sagU: 1.35, eg: .15, q: .06 }, gir2), sonra(35, ez(60, 3.4, cik2))); yield* ayni(surer(230, t => { P.eg = .15 + .01 * sin(t / 12); })); yield* ayni(ez(190, 0, geri), poz(110, { sag: 2.3, sagU: 1.15, eg: -.10, q: -.05, goz: 1.12 }, cik2)); yield* poz(130, { ...EL, eg: 0, q: 0, goz: .62 }, ara); yield* bekle(170);
  // üstüne zıplar, üç kez oturur; her seferinde kutu küçülür
  const UZ = () => kz + (KB * (1 - q) + 3.0 * (1 - q)) * s - 1.4, tas = () => { k.s = s; k.k = q; kp.s = s; kp.k = q; kp.z = kz + KB * (1 - q) * s; kp.e = 0; };
  const BOY = [.74, .62, .53]; yield* poz(110, { q: .17, sol: -.4, sag: -.4 }, cik2);
  for (let i = 0; i < 3; i++) {
    const x0 = P.x, y0 = P.y, q0 = P.q, k0 = P.sol, yt = i ? UZ() : KH + 3.0 * S0 - 1.4, ms = i ? 330 : 380, yk = i ? 9 : 13; yield* surer(ms, (t, u) => { const f_ = yum(Math.min(1, u * 3.6)); P.x = x0 + (KX - x0) * Math.min(1, u * 1.2); P.y = y0 + (yt - y0) * u + 4 * yk * u * (1 - u); P.otur = i ? .35 + .65 * Math.abs(2 * u - 1) : u; P.q = q0 * (1 - f_) - .09 * sin(PI * u) * f_; P.sol = P.sag = k0 * (1 - f_) + (.3 + 2.0 * sin(PI * u)) * f_; P.goz = 1; P.yon = .3 * (1 - u) * (i ? 0 : 1); P.bakX = 0; P.bakY = .5; }); P.otur = 1; P.on = 1;
    const s0 = i ? s : S0, s1 = BOY[i], yb = P.y, zb = kp.z, eb = kp.e, f = DS.map(d => d[0].z); P.goz = .05;
    yield* ayni(surer(80, (t, u) => { const w = cik2(u); q = .34 * w; s = s0 + (s1 - s0) * w * .6; tas(); P.y = yb + (UZ() - yb) * w; kp.z = zb + (kp.z - zb) * w; kp.e = eb * (1 - w); DS.forEach((d, j) => { d[0].z = f[j] + (kz + 5 - f[j]) * w; d[0].s = i ? 0 : .92 * (1 - .75 * w); }); }), poz(80, { q: .26, sol: 1.1, sag: 1.1, ikQ: .07 }, cik2)); if (!i) DS.forEach(d => { d[0].s = 0; });
    yield* ayni(surer(190, (t, u) => { const w = geri(u); q = .34 * (1 - w); s = s0 + (s1 - s0) * (.6 + .4 * Math.min(1, u * 1.5)); tas(); P.y = UZ(); }), poz(190, { q: 0, sol: .6, sag: .6, ikQ: 0, goz: 1 }, geri), SARS(200, .03), puf(KX - 9, KY - 3, TEPE + 1.5, 2.1, 420, 3, -3, .55), puf(KX + 9, KY - 3, TEPE + 1.5, 2.1, 420, 3, 3, .55));
  }
  // kemeri ışıkla kapanır
  const kem = () => Object.assign(ke, { x: k.x, y: k.y, z: k.z, e: k.e, k: k.k }), fl = yeni('flas', KX, KY - 9, kz + 4.4, { s: .1 }); ke.s = .02; kem(); yield* ayni(surer(170, (t, u) => { ke.s = s * (1.35 - .35 * cik2(u)) * Math.min(1, u * 4); kem(); }), surer(260, (t, u) => { fl.s = 3.4 * sin(PI * Math.min(1, u * 1.05)) + .01; fl.e = .5 * u; }), poz(90, { q: .09 }, cik2)); fl.s = 0; ke.s = s; P.gul = 1; yield* poz(150, { q: -.03 }, geri); yield* bekle(200); P.gul = 0;
  // iner, küçücük kalan kutuyu eline alıp gösterir
  { const x0 = P.x, y0 = P.y; yield* surer(330, (t, u) => { P.x = x0 + (-2 - x0) * u; P.y = y0 + (TEPE - y0) * u + 4 * 7 * u * (1 - u); P.otur = 1 - Math.min(1, u * 1.6); P.sol = P.sag = .6 + 1.3 * sin(PI * u); P.q = -.07 * sin(PI * u); P.bakX = .5 * u; }); P.otur = 0; yield* poz(70, { q: .15, sol: .8, sag: .8 }, cik2); yield* poz(150, { q: 0, ...EL, yon: .2, bakX: .8, bakY: .4 }, geri); }
  P.tcR = 'kutu'; yield* poz(130, { tuR: 1, eg: .06 }, ara); const E = { x: 14.8, z: TEPE + (OLCU.kutuz ?? 13), y: -13 }; yield* ayni((function* () { const a = { x: k.x, y: k.y, z: k.z }; yield* surer(330, (t, u) => { const w = ara(u); k.x = a.x + (E.x - a.x) * w + 2.5 * sin(PI * w); k.y = a.y + (E.y - a.y) * w; k.z = a.z + (E.z - a.z) * geri(u); kp.x = k.x; kp.y = k.y; kp.z = k.z + KB * s; kem(); }); })(), poz(300, { eg: -.06, bakY: -.2, q: -.04, yon: .15, sol: .75, solU: .85 }, ara)); kz = E.z; P.gul = 1; yield* poz(140, { eg: -.09, q: -.05 }, geri); yield* bekle(430); P.gul = 0; P.goz = 1;
  // kutu titrer; donup kalır, bir an hiç ses çıkmaz
  const tit = (g, h) => { k.e = g; k.x = E.x + h; for (const c of [kp]) { c.x = k.x + KB * s * sin(g); c.e = g; c.z = k.z + KB * s * cos(g); } kem(); };
  yield* ayni(surer(430, (t, u) => { tit(.09 * u * sin(t / 11), .35 * u * sin(t / 9)); }), sonra(140, poz(80, { bakX: .95, bakY: -.1, goz: 1.18, eg: -.02, q: 0 }, cik2))); tit(0, 0); yield* poz(60, { bakX: 0, bakY: 0, goz: 1.14 }, cik2); yield* bekle(500);
  // patlar
  k.s = kp.s = ke.s = 0; P.tcR = ''; P.tuR = 0; P.sag = 1.4; P.sagU = 1.1; const o = { x: E.x, z: E.z + 4 }, ucu = [[-24, 21, -5], [-5, 32, 4], [15, 17, 6]], X1 = OLCU.taklax ?? -5; kp.s = s;
  const kg = yeni('kagitc', o.x, -14, o.z, { s: .3 }), KG = YUZ + .5, HZ = 46;
  const pat = surer(900, (t, u) => { const w = cik2(u); kg.x = o.x + (X1 + 9 - o.x) * w + 5 * sin(PI * w); kg.z = o.z + (TEPE + HZ - o.z) * w; kg.e = -9 * (1 - w); kg.k = .8 * sin(u * 14) * (1 - .3 * u); kg.s = Math.min(1.12, .3 + u * 3); fl.s = t < 170 ? 5.2 * sin(PI * Math.min(1, t / 170 + .15)) : 0; fl.e = .4 + .5 * u; fl.x = o.x; fl.z = o.z; fl.y = -20; DS.forEach(([c], i) => { const [vx, vz, w] = ucu[i]; c.x = o.x + vx * cik2(Math.min(1, u * 1.1)) * 1.05; c.y = -10 + 6 * u; c.z = o.z + vz * 4 * u * (1 - u * 1.0) * .92 - 46 * u * u * u; c.e = w * u; c.s = Math.min(1.0, .45 + u * 3) * (1 - gir2(Math.max(0, Math.min(1, (u - .58) / .27)))); }); kp.x = o.x + 9 * u; kp.z = o.z + 5 + 30 * 4 * u * (1 - u) * .9 - 46 * u * u * u; kp.e = 9 * u; kp.s = s * (1 - gir2(Math.max(0, Math.min(1, (u - .58) / .27)))); });
  yield* ayni(pat, puf(o.x, -14, o.z, 5.0, 700, 8, -3), puf(o.x - 5, -14, o.z - 2, 4.0, 700, 5, -6), puf(o.x + 4, -14, o.z + 2, 4.2, 700, 7, 4), SARS(320, .05), (function* () { // geriye takla atar
    P.goz = 1.2; P.ag = .8; const x0 = P.x; yield* surer(520, (t, u) => { P.tak = -2 * PI * yum(Math.min(1, u * 1.05)); P.x = x0 + (X1 - x0) * u; P.y = TEPE + 4 * 13 * u * (1 - u); P.sol = P.sag = 1.6 + .6 * sin(PI * u); P.alev = 1 - .5 * u; P.eg = 0; P.q = -.05; P.yon = .15 * (1 - u); }); P.tak = 0;
    yield* poz(70, { q: .28, goz: .05, ag: 0, sol: 1.1, sag: 1.1, ikQ: .07, y: TEPE - 2.2, otur: .0 }, cik2); yield* poz(220, { q: 0, goz: 1, sol: .4, sag: .4, sagU: 1, ikQ: 0, y: TEPE }, geri); })()); DS.forEach(d => { d[0].s = 0; }); kp.s = 0;
  // kâğıt süzüle süzüle iner, yüzüne konar
  { const k0 = kg.k, z0 = kg.z; yield* ayni(sersem(420), surer(420, (t, u) => { kg.x = X1 + 9 * cos(PI * .5 * yum(u)); kg.z = z0 - 5 * u * u; kg.e = .42 * sin(PI * .5 * u); kg.k = k0 + (.75 - k0) * u; })); }
  yield* ayni(surer(900, (t, u) => { const a = 2 * PI * 1.25 * u, r = 9 * (1 - u); kg.x = X1 - r * sin(a); kg.z = TEPE + KG + (HZ - 5 - KG) * (1 - yum(u) * .6 - .4 * u); kg.e = .42 * (1 - u) * cos(a); kg.k = .75 * (1 - u); }), sonra(330, poz(140, { bakY: -.9, goz: 1.05, bakX: .2 }, cik2)), sonra(640, poz(160, { bakY: 0, bakX: 0 }, ara))); yield* ayni(poz(70, { q: .07 }, cik2), esyaya(kg, 70, { z: TEPE + KG - .8 }, cik2)); yield* ayni(poz(120, { q: 0, alev: 1 }, ara), esyaya(kg, 120, { z: TEPE + KG }, ara)); yield* bekle(480);
  // üfler: kâğıt pırpır eder, uçar gider
  P.goz = .5; yield* poz(200, { q: -.09, eg: -.05 }, ara); P.ag = .35; yield* ayni(poz(90, { q: .08, eg: .06 }, cik2), surer(260, (t, u) => { kg.k = -(.25 + .5 * u) - .14 * sin(t / 16); kg.z = TEPE + KG + 2.5 * u; kg.y = -14 - 2 * u; }));
  { const a = { x: kg.x, z: kg.z, k: kg.k }; yield* ayni(surer(620, (t, u) => { kg.x = a.x + 26 * gir(u) + 3 * sin(u * 9); kg.z = a.z + 30 * cik(u) - 8 * u * u; kg.e = 1.1 * u + .35 * sin(u * 12); kg.k = a.k - .4 * sin(u * 10); kg.s = 1.12 * (1 - gir(Math.max(0, (u - .7) / .3))); }), sonra(150, poz(110, { ag: 0, goz: 1, q: 0, eg: 0 }, ara)), sonra(170, poz(160, { bakX: .8, bakY: -.7 }, ara))); }
  C.length = 0; yield* poz(110, { bakX: 0, bakY: 0 }, ara); P.gul = 1; yield* poz(130, { q: -.04 }, geri); yield* bekle(330); P.gul = 0; yield* poz(260, { ...YT(), x: 0 }, ara);
})(), { bas: UST, kadraj: [20, 18, 20] });

// ---------- yönetmen: klaketini iki kez şaklatır, üçüncüsünü başının üstünde vurur; kendi ışığı araya sıkışır, çektikçe sakız gibi uzar ----------
kaydet('yonetmen', (function* () {
  const T = [ISK[0], TEPE + ISK[1] + (ISK[1] > 15 ? 1.5 : 0)], S = OLCU.klaket ?? .92, EV = { x: 12.5, z: TEPE + 5.6, e: .10, ...OLCU.klev }, CEK = OLCU.cek ?? [13, -5], KY = -13;
  yield* poz(120, { sag: -.2, sagO: -.95, yon: .35, bakX: .8, q: .07 }, cik2); yield* bekle(40);
  const k = yeni('klaket', 4, 7, TEPE + 5, { s: .1 }), ko = yeni('klkol', 0, 7, 0, { s: .1 }); let a = 0, gecik = 0;
  const kur = () => { const c = cos(k.e), s = sin(k.e), hx = 7.4 * k.s, hz = 8.4 * k.s; Object.assign(ko, { x: k.x + hx * c + hz * s, y: k.y, z: k.z + hz * c - hx * s, e: k.e + a, s: k.s }); };
  const agza = (x, z, e = 0) => { const c = cos(e), s = sin(e); return { x: x - (-5.4 * c + 8.3 * s) * S, z: z - (8.3 * c + 5.4 * s) * S, e }; };
  const git = (ms, h, e = yum, yay_ = 0) => { const b = { x: k.x, y: k.y, z: k.z, e: k.e, s: k.s }; h = { ...b, ...h }; return surer(ms, (t, u) => { const w = e(u); for (const n in b) k[n] = b[n] + (h[n] - b[n]) * w; k.x += yay_ * sin(PI * Math.min(1, w)); kur(); }); };
  const ac = (ms, h, e = cik2) => { const a0 = a; return surer(ms, (t, u) => { a = a0 + (h - a0) * e(u); kur(); }); };
  const fl = yeni('flas', 0, KY - 4, 0, { s: .001 }), parla = (x, z, r, ms = 190) => surer(ms, (t, u) => { fl.x = x; fl.z = z; fl.s = r * sin(PI * Math.min(1, .15 + .85 * u)) + .001; fl.e = .3 + .4 * u; }), agz = () => { const c = cos(k.e), s = sin(k.e); return [k.x + (-5.4 * c + 8.3 * s) * k.s, k.z + (8.3 * c + 5.4 * s) * k.s]; };
  P.tcR = 'klaket'; P.tuR = 1; yield* ayni(git(330, { ...EV, y: KY, s: S }, cik2, 7), poz(290, { yon: .1, bakX: .4, bakY: .3, sagO: .1, q: -.04 }, ara)); yield* poz(120, { q: 0, bakX: 0, bakY: 0 }, ara);
  // iki kez şaklatır
  yield* poz(90, { goz: .72 }, ara);
  for (let i = 0; i < 2; i++) { yield* ayni(ac(150, .80), poz(150, { q: -.03, eg: -.03 }, cik2)); yield* bekle(34); yield* ac(60, 0, gir2); const [x, z] = agz(); yield* ayni(parla(x + 1, z + 1.5, 1.7, 150), poz(60, { q: .07, eg: .02 }, cik2), git(60, { z: EV.z - .7 }, cik2)); yield* ayni(poz(80, { q: 0, eg: 0 }, ara), git(80, { z: EV.z }, ara)); yield* bekle(40); }
  // üçüncüsü gösterişli olsun diye kaldırır; ağzı ışığının iki yanındadır, haberi yoktur
  yield* poz(110, { q: .12, sol: -.2 }, cik2); const H = agza(T[0] + (OLCU.kx ?? -.6), T[1], OLCU.kle ?? 0);
  yield* ayni(git(300, H, cik, 5), sonra(60, ac(220, OLCU.acik ?? .92)), poz(290, { q: -.08, sol: 2.35, solU: 1.12, eg: -.03, goz: .95, yon: 0 }, cik2)); yield* surer(260, t => { a = (OLCU.acik ?? .92) + .03 * sin(t / 14); kur(); P.eg = -.03 + .006 * sin(t / 14); });
  // şak: kendi ışığını yakalar
  yield* ac(50, .22, gir2); Object.assign(P, { lif: .85, lifA: 1, alev: .30, goz: .05 }); { const [x, z] = agz(); yield* ayni(parla(x, z + 1, 3.6, 260), SARS(200, .035), ac(110, .17, geri), poz(70, { q: .13, eg: .04 }, cik2), puf(x - 3, KY - 2, z + 1, 2.3, 520, 7, -5, .7), puf(x + 3, KY - 2, z + 1, 2.1, 520, 7, 4, .7)); }
  yield* poz(150, { q: 0, eg: 0 }, geri); P.gul = 1; P.goz = 1; yield* surer(560, (t, u) => { const o = Math.min(1, t / 100) * Math.min(1, (560 - t) / 100); P.eg = -.06 * o + .02 * sin(t / 60) * o; P.sol = 2.35 + .2 * o * sin(t / 60); }); P.gul = 0;
  // indirmeye kalkar, ışığı da gelir
  const F = (d, e = 0) => { const h = agza(T[0] + CEK[0] * d, T[1] + CEK[1] * d, (OLCU.kle ?? 0) + .28 * d + e); return h; };
  yield* ayni(git(240, F(.55), ara), poz(230, { eg: .07, sol: .5, solU: 1, bakX: .3 }, ara)); yield* ayni(poz(80, { goz: .8, bakX: .9, bakY: -.5 }, cik2), titre(140, 1.0)); yield* bekle(90); yield* ayni(poz(90, { goz: 1.22, ag: .6, q: -.07, sol: 1.5 }, cik2), git(120, F(.40), ara)); yield* bekle(230);
  // iki kez çeker, geri yaylanır
  for (const [d, m, b] of [[.85, 170, .30], [1.05, 180, .34]]) { yield* ayni(git(m, F(d), cik2), poz(m, { eg: -.13, q: .05, ag: .15, goz: .55, sol: .9, x: -1.4 }, cik2)); yield* titre(130, 1.5); yield* ayni(git(150, F(b), geri), poz(150, { eg: .08, q: -.03, goz: 1, x: 0 }, geri), titre(150, 1.1)); }
  // bütün gücüyle asılır; iplik incelir
  yield* ayni(poz(150, { sol: -.35, q: .14, eg: .05, goz: .55 }, ara), git(150, F(.24), ara));
  { const l0 = P.lif; yield* surer(900, (t, u) => { const w = cik(u) * .8 + .2 * u, z = sin(t / 11) * Math.min(1, t / 120); Object.assign(k, F(.24 + 1.02 * w + .012 * z, .02 * z)); kur(); P.lif = l0 + (.42 - l0) * w; P.lifT = .5 * z * u; P.eg = .03 - .27 * w + .012 * z; P.x = -3.4 * w; P.q = .12 - .06 * w + .01 * z; P.goz = .55 - .35 * u; P.ag = .2 * u; P.ikE = -.012 * w + .005 * z; P.alev = .30 + .05 * z; P.sol = -.35 + 1.75 * w + .05 * z; }); }
  // kurtulur: ışığı yerine çarpar, o da popo üstü oturur
  const x0 = P.x; P.lifA = 0; P.ikE = 0; P.lifT = 0;
  yield* ayni(surer(100, (t, u) => { P.lifU = 1 - gir2(u); P.lif = .42 + .5 * u; }), ac(70, 1.0), git(210, { x: Math.min(20, k.x + 3), z: TEPE + 15, e: .75 }, cik2), poz(90, { goz: 1.2, ag: .8, eg: -.30, q: -.08, sol: 1.9 }, cik2)); P.lif = 0; P.lifU = 1;
  const oyna = surer(820, (t, u) => { const o = Math.exp(-t / 190) * (1 - u), f = t / 40; if (KIM === 'fitil') { P.alX = -7.5 * o * cos(f); P.alY = 2.6 * o * Math.abs(sin(f * .5)); } P.alev = 1 + 1.0 * Math.exp(-t / 260) * (1 - u); });
  yield* ayni(oyna, surer(260, (t, u) => { const c = cos(P.eg), s = sin(P.eg); fl.x = P.x + ISK[0] * c + ISK[1] * s; fl.z = P.y + ISK[1] * c - ISK[0] * s + 1; fl.s = 3.0 * sin(PI * Math.min(1, .15 + .85 * u)) + .001; fl.e = .3 + .4 * u; }), puf(T[0] + 4, -8, T[1], 3.0, 620, 9, 5), puf(T[0] - 4, -8, T[1], 2.7, 620, 9, -5), (function* () {
    yield* surer(230, (t, u) => { P.x = x0 + (-6 - x0) * u; P.y = TEPE + (OY - TEPE) * u + 4 * 5.5 * u * (1 - u); P.otur = yum(u); P.eg = -.30 * (1 - u) - .02; P.sol = 1.9; }); P.otur = 1;
    yield* ayni(poz(66, { q: .27, goz: .05, ag: 0, sol: 1.2, ikQ: .06, y: OY - 1.4 }, cik2), git(90, { x: 11.5, z: TEPE + 7.5, e: .16 }, gir2)); yield* ayni(poz(210, { q: 0, goz: 1, sol: .5, ikQ: 0, y: OY }, geri), SARS(170, .03), (function* () { yield* ac(80, .30, gir2); yield* ac(110, .72, cik2); yield* ac(110, .5, ara); })()); yield* sersem(380); })()); Object.assign(P, { alX: 0, alY: 0, alev: 1 });
  // klakete ters ters bakar, ışığını eliyle örter
  yield* poz(110, { bakX: .9, bakY: 0, goz: .62, eg: -.04 }, cik2); yield* bekle(280); const YI = OLCU.ort ?? ISK, AR = OLCU.arka, nk = yeni(AR ? 'arka' : 'nokta', P.x - 12, AR ? 0 : -11, OY + (AR ? 12 : 14), { s: 1 }); P.tcL = AR ? 'arka' : 'nokta'; if (AR) yield* ayni(poz(130, { tuL: 1, bakX: 0, goz: .9 }, ara), esyaya(nk, 150, { x: P.x - 9, y: 8, z: OY + AR }, ara));
  yield* ayni(esyaya(nk, 260, { x: P.x + YI[0] - (AR ? 1 : 1.5), y: AR ? -5 : -12, z: OY + YI[1] - (KIM === 'fitil' ? .6 : 0) }, ara), poz(220, { tuL: 1, bakX: OLCU.ort ? -.6 : 0, goz: .9 }, ara), OLCU.kuyruk ? (function* () { P.kyn = 0; yield* surer(300, (t, u) => { P.kyn = ara(u); }); })() : bekle(1)); yield* ayni(git(240, { x: 15.5, z: TEPE + 8.5, e: .22 }, ara), poz(200, { bakX: .9, eg: -.10 }, ara));
  // kolunu olabildiğince uzatıp ağır ağır kapatır
  { const a0 = a; yield* surer(1050, (t, u) => { const z = sin(t / 13); a = a0 + (.07 - a0) * u + .010 * z; k.e = .22 + .012 * z; kur(); P.goz = .9 - .75 * yum(u); P.eg = -.10 - .07 * u + .006 * z; P.q = .08 * u; }); P.goz = .05; } yield* bekle(200); yield* ac(36, 0, gir2); { const [x, z] = agz(); yield* ayni(parla(x + 1, z + 1.4, 1.2, 130), poz(70, { q: .17, y: OY }, cik2)); } yield* poz(120, { q: .03 }, geri); yield* bekle(240);
  yield* poz(90, { goz: .7 }, ara); yield* poz(90, { bakX: -.3, bakY: OLCU.ort ? 0 : -.7, goz: 1.05 }, cik2); yield* bekle(200); P.gul = 1; yield* ayni(poz(180, { tuL: 0, eg: 0, q: -.04, sol: .3, bakX: 0, bakY: 0 }, geri), OLCU.kuyruk ? surer(330, (t, u) => { P.kyn = 1 - ara(u); }) : bekle(1)); nk.s = 0; P.tcL = ''; yield* bekle(330); P.gul = 0; P.goz = 1;
  // saklar, kalkar
  yield* ayni(git(270, { x: 4, y: 7, z: TEPE + 4, e: 0, s: .1 }, yum, 9), poz(220, { yon: .3, bakX: .7 }, ara)); C.length = 0; P.tcR = ''; P.tuR = 0; P.sag = -.1; P.sagO = -.6; yield* poz(130, { sag: .3, sagO: 0 }, ara); yield* poz(200, { otur: 0, y: TEPE, x: 0, q: .1, yon: 0, bakX: 0 }, ara); yield* poz(240, YT(), ara);
  function titre(ms, g) { return surer(ms, (t, u) => { P.lifT = g * (1 - u) * sin(t / 9); }); }
})(), { bas: UST, kadraj: [25, 8, 2] });

// ---------- koruma: miğferi ve kalkanıyla nöbet tutar; arkasında dolaşan kıvılcımın kendi ışığı olduğunu öğrenince kalkanının arkasına saklanır ----------
kaydet('koruma', (function* () {
  const T = [ISK[0], TEPE + ISK[1] + (ISK[1] > 15 ? 1.5 : 0)], YUZ = TEPE + (OLCU.goz ?? OLCU.yuz), S = OLCU.kalkan ?? .92, KZ = TEPE + 9.8 * S, KX = OLCU.kalkanx ?? -12;
  // miğferini takar; siperi bir iner bir kalkar
  yield* tak('migfer', 260); yield* surer(260, (t, u) => { P.vis = 1 - .30 * Math.exp(-3 * u) * Math.abs(sin(t / 45)) * (1 - u); }); P.vis = 1; yield* poz(110, { ...EL, dik: 1 }, ara);
  // kalkanı arkasından çıkarır, simgeye vurur
  yield* poz(120, { sol: -.2, solO: -.95, yon: -.35, bakX: -.8, q: .07 }, cik2); yield* bekle(40); const k = yeni('kalkan', -4, 7, TEPE + 7, { s: .1 }); P.tcL = 'kalkan'; P.tuL = 1;
  const git = (ms, h, e = yum, yay_ = 0) => { const b = { x: k.x, y: k.y, z: k.z, e: k.e, d: k.d, s: k.s }; h = { ...b, ...h }; return surer(ms, (t, u) => { const w = e(u); for (const n in b) k[n] = b[n] + (h[n] - b[n]) * w; k.x += yay_ * sin(PI * Math.min(1, w)); }); };
  yield* ayni(git(320, { x: KX, y: -13, z: KZ + 3, s: S }, cik2, -7), poz(290, { yon: 0, bakX: 0, solO: .1, q: -.06 }, ara)); yield* git(70, { z: KZ }, gir2); yield* ayni(SARS(190, .03), poz(70, { q: .08, ikQ: .03 }, cik2)); yield* poz(170, { q: -.03, ikQ: 0, goz: .68, eg: 0 }, geri);
  // nöbet: ciddi ciddi iki yana bakar
  yield* poz(140, { bakX: -.8, yon: -.18 }, ara); yield* bekle(170); yield* poz(190, { bakX: .8, yon: .18 }, ara); yield* bekle(150);
  // ışığından bir kıvılcım ayrılır, arkasına dolanır
  const c = yeni('dil', T[0], 3, T[1], { s: .02 }), sar = v => Math.atan2(sin(v), cos(v)); let ho = 0;
  const uc = (ms, x1, z1, y1, bx, bz, e = yum) => { const x = c.x, z = c.z, y = c.y; let px = x, pz = z; return surer(ms, (t, u) => { const w = e(u), v = 1 - w; c.x = v * v * x + 2 * v * w * bx + w * w * x1; c.z = v * v * z + 2 * v * w * bz + w * w * z1; c.y = y + (y1 - y) * w; const dx = c.x - px, dz = c.z - pz, h = Math.hypot(dx, dz); px = c.x; pz = c.z; const he = h > .22 ? Math.atan2(-dx, -dz) : .2 * sin(t / 40); c.e += sar(he - c.e) * (h > .22 ? .45 : .2); }); };
  const dur = ms => { const x = c.x, z = c.z, f0 = ho; ho += ms; return surer(ms, t => { const f = (f0 + t) / 95, o = Math.min(1, t / 120); c.x = x + .9 * o * sin(f); c.z = z + 1.2 * o * sin(f * 1.7); c.e += sar(.22 * sin(f * 1.3) - c.e) * .22; }); };
  const SL = { x: -15 - (OLCU.kvx || 0), z: YUZ + 9 }, SR = { x: 15 + (OLCU.kvx || 0), z: YUZ + 5 }, KB = .64;
  yield* ayni(poz(120, { alev: 1.35 }, cik2), sonra(110, poz(200, { alev: .85 }, ara)), sonra(70, surer(150, (t, u) => { c.s = KB * geri(u); })), sonra(90, uc(420, SL.x, SL.z, 6, T[0] - 6, T[1] + 13)), poz(300, { bakX: 0, yon: 0 }, ara)); yield* ayni(dur(240), sonra(80, poz(80, { bakX: -.4 }, ara)));
  // o yana döner, kıvılcım öbür yana kaçar
  yield* ayni(uc(260, SR.x, SR.z, 7, 0, YUZ - 6), sonra(30, (function* () { yield* poz(70, { bakX: -.95, bakY: -.3, goz: 1.05 }, cik2); yield* poz(150, { yon: -.55, eg: -.05 }, ara); })())); yield* ayni(dur(330), sonra(150, poz(110, { goz: .7, bakY: 0 }, ara))); yield* ayni(dur(130), poz(100, { bakX: .3 }, ara));
  yield* ayni(uc(260, SL.x, SL.z, 7, 0, YUZ - 6), sonra(30, (function* () { yield* poz(70, { bakX: .95, bakY: -.2, goz: 1.05 }, cik2); yield* poz(170, { yon: .55, eg: .05 }, ara); })())); yield* ayni(dur(330), sonra(150, poz(110, { goz: .55 }, ara)));
  // önüne dönünce burun buruna gelirler: sıçrar, siperi kendiliğinden kapanır
  const ON = { x: 10.5, z: YUZ + 1 }; yield* ayni(uc(300, ON.x, ON.z, -18, 6, YUZ + 24), sonra(110, poz(190, { yon: 0, bakX: 0, eg: 0 }, ara))); yield* ayni(dur(190), poz(90, { bakX: .75, goz: .9 }, ara));
  yield* ayni(uc(230, ON.x + 5, ON.z + 5, -18, ON.x + 5, ON.z), poz(110, { goz: 1.22, ag: .8, q: -.12, sag: 1.7 }, cik2), sonra(10, poz(150, { y: TEPE + 7.5, bsY: 1.4 }, cik2)), git(150, { z: KZ + 9, e: -.12 }, cik2)); yield* ayni(poz(120, { y: TEPE, bsY: 3.0 }, gir2), git(120, { z: KZ, e: 0 }, gir2)); const fl = yeni('flas', 0, -20, YUZ + 3, { s: .001 });
  yield* ayni(surer(62, (t, u) => { P.vis = 1 - gir2(u); }), poz(62, { q: .20, ag: 0, bsY: -.6, sag: 1.0 }, cik2), SARS(180, .035)); P.goz = 1; yield* ayni(surer(230, (t, u) => { P.vis = .22 * Math.abs(sin(PI * 1.5 * u)) * (1 - u); fl.s = 2.6 * sin(PI * Math.min(1, .2 + u)) + .001; fl.e = .5 * u; fl.x = 6; }), poz(190, { q: 0, bsY: 0 }, geri), dur(230)); fl.s = 0; P.vis = 0;
  // hiçbir şey görmeden kalkanını savurur; kıvılcım her seferinde kaçar
  const sav = (ms, x, z, e, yo) => ayni(git(ms, { x, z, e, y: -16 }, ara), poz(ms, { yon: yo, eg: yo * .16, bakX: 0 }, ara)); yield* poz(90, { q: .10, sag: .5 }, cik2);
  yield* ayni(sav(210, 11, KZ + 7, .30, .5), sonra(40, uc(200, 1, YUZ + 17, -18, 14, YUZ + 17)), poz(200, { sol: 1.2, q: -.04 }, ara)); yield* ayni(sav(230, -9, KZ + 9, -.34, -.5), sonra(20, uc(240, 14, YUZ + 6, -18, 10, YUZ + 17))); yield* ayni(sav(240, 9, KZ + 5, .26, .4), sonra(50, uc(220, 0, YUZ + 19, -18, 12, YUZ + 19)));
  // sonunda kendi miğferine çarpar
  yield* git(110, { x: 14, z: KZ + 6, e: .5 }, cik2); yield* ayni(git(90, { x: 9.5, z: KZ + 8.5, e: -.42 }, gir2), poz(90, { yon: 0 }, gir2)); { fl.x = 3.5; fl.z = YUZ + 6; yield* ayni(surer(200, (t, u) => { fl.s = 3.0 * sin(PI * Math.min(1, .2 + u)) + .001; fl.e = .5 * u; }), poz(80, { eg: -.20, q: .07, bsE: -.26, alev: .7 }, cik2), sonra(45, git(200, { x: KX, z: KZ + 2, e: .05, y: -13 }, cik2))); fl.s = 0; }
  yield* ayni(surer(480, (t, u) => { const o = 1 - u, f = t / 62; P.eg = -.20 * o * cos(f); P.bsE = -.26 * o * cos(f * 1.1); P.vis = .05 * o * Math.abs(sin(f)); }), dur(480), git(260, { z: KZ, e: 0 }, ara)); Object.assign(P, { eg: 0, bsE: 0, vis: 0 }); yield* dur(90);
  // siperini eliyle yavaşça kaldırır, kıvılcım karşısındadır
  yield* ayni(uc(260, ON.x + 1, ON.z + 2, -18, 13, YUZ + 14), poz(200, { sag: -.98, sagU: 1.72, sagO: .53, ...OLCU.elgoz }, ara)); P.goz = .8; P.bakX = .1; yield* ayni(surer(430, (t, u) => { P.vis = ara(u); }), poz(400, { sagU: 2.0, q: -.03 }, ara), dur(430)); yield* ayni(poz(150, { ...{ sag: .3, sagU: 1, sagO: 0 }, bakX: .75, goz: 1.05 }, ara), dur(150)); yield* ayni(dur(220), sonra(40, kirp()));
  // kıvılcım selam verir, süzülüp onun ışığına karışır; gözleri arkasından gider
  yield* surer(300, (t, u) => { c.z = ON.z + 2 + 3.4 * Math.abs(sin(2 * PI * u)); c.e = .3 * sin(4 * PI * u); }); const g = KARIN_() ? [.1, .9] : [Math.max(-.5, Math.min(.85, T[0] / 14)), -.95];
  yield* ayni(uc(470, T[0], T[1] + 1, -14, ON.x + 9, T[1] + 6), poz(430, { bakX: g[0], bakY: g[1], goz: 1.1 }, ara)); c.s = 0; { fl.x = T[0]; fl.z = T[1] + 2; yield* ayni(surer(240, (t, u) => { fl.s = 3.2 * sin(PI * Math.min(1, .2 + u)) + .001; fl.e = .5 * u; }), poz(130, { alev: 1.8 }, geri)); fl.s = 0; } yield* poz(160, { alev: 1 }, ara); yield* bekle(60);
  // anlar; önce sana bakar, sonra kalkanının arkasına çöker
  yield* poz(100, { bakX: 0, bakY: 0, goz: 1 }, cik2); yield* bekle(150); yield* kirp(); yield* poz(90, { bakX: g[0], bakY: g[1], eg: .04 }, cik2); yield* bekle(170); yield* ayni(poz(110, { bakX: 0, bakY: 0, goz: .85, eg: 0 }, ara), poz(200, { q: .06 }, ara)); yield* bekle(130); P.tcR = 'kalkan'; const D = OLCU.cok ?? .25;
  yield* ayni(git(240, { x: 0, y: -19, z: KZ - 1 }, ara), poz(240, { tuR: 1, bakX: 0, yon: 0 }, ara)); yield* ayni(poz(260, { q: D, y: TEPE - 2, alev: .55, bakY: .6, goz: .7 }, ara), git(260, { z: KZ, s: S * (OLCU.kb ?? 1.15) }, ara)); yield* bekle(330);
  // yavaşça bakar; siper bir daha düşer
  yield* ayni(poz(300, { q: .04, y: TEPE, bakY: -.1, goz: 1 }, ara), git(300, { z: KZ - (OLCU.in ?? 5.5) }, ara)); yield* poz(90, { bakX: -.7 }, cik2); yield* bekle(130); yield* poz(120, { bakX: .7 }, ara); yield* bekle(130); yield* poz(90, { bakX: 0 }, ara); yield* bekle(90);
  yield* surer(70, (t, u) => { P.vis = 1 - gir2(u); }); yield* ayni(surer(190, (t, u) => { P.vis = .16 * Math.abs(sin(PI * 1.5 * u)) * (1 - u); }), poz(60, { q: .10 }, cik2)); yield* poz(120, { q: .04 }, ara); yield* bekle(340);
  // toplanır
  P.tcR = ''; yield* ayni(git(280, { x: -4, y: 7, z: TEPE + 6, s: .1, e: 0 }, yum, -10), poz(200, { tuR: 0, yon: -.25, alev: 1, q: 0 }, ara)); C.length = 0; P.tcL = ''; P.tuL = 0; P.sol = -.1; P.solO = -.6; yield* poz(120, { sol: .3, solO: 0, yon: 0 }, ara); yield* ayni(surer(170, (t, u) => { P.vis = yum(u); }), bekle(10)); yield* cikart(190); yield* poz(240, YT(), ara);
  function KARIN_() { return ISK[1] < 15; }
})(), { bas: UST, kadraj: [8, 16, 9] });
const arkadan = function* () { yield* poz(130, { sag: -.2, sagO: -.95, yon: .35, bakX: .8, bakY: 0, q: .07 }, cik2); yield* bekle(50); };
const savur = () => poz(170, { sag: 1.5, sagU: 1.15, sagO: .25, q: -.05, yon: .3 }, cik2);
// eşya arkasından çıkar, döne döne yerine konar, bir kez seker
function* kondur(c, ms, h, yuk, tur) { const x = c.x, y = c.y, z = c.z, s = h.s ?? 1, e = h.e || 0; yield* surer(ms, (t, u) => { c.x = x + (h.x - x) * u; c.y = y + (h.y - y) * Math.min(1, u * 1.6); c.z = z + (h.z - z) * u + 4 * yuk * u * (1 - u); c.s = s * Math.min(1, .25 + 1.5 * u); c.e = e + tur * (1 - u); c.d = (h.d || 0) * u; }); yield* surer(190, (t, u) => { c.z = h.z + (h.sek ?? 2) * 4 * u * (1 - u); c.e = e + .09 * sin(PI * u) * Math.sign(tur); }); c.z = h.z; c.e = e; }
const sicra = (n, ms) => (function* () { P.kvN = n; yield* surer(ms, (t, u) => { P.kvA = Math.min(.999, Math.max(.001, u)); }); P.kvA = 0; })();

// ---------- son köz: marşmelov kızartır, alev alınca öyle bir üfler ki her şey söner; kalan son közden yeniden yanar ----------
kaydet('sonkoz', (function* () {
  const X = 26, T = ISK, CB = { nX: 8.5, nY: -13, nZ: 8.5, nE: -.36 }; P.atX = X; P.ik2X = X; P.ik2Y = 7;
  yield* arkadan(); const o1 = yeni('odun', 5, 6, 12), o2 = yeni('odun', 5, 6, 12); o1.s = o2.s = .01;
  yield* ayni(savur(), kondur(o1, 340, { x: X - 1, y: -3.4, z: 2.2, d: .5, e: .10 }, 11, -5.5), sonra(190, kondur(o2, 340, { x: X + 1, y: -5.4, z: 3.4, d: -.5, e: -.13 }, 14, -5.2)));
  // kendi alevinden kıvılcım sıçratır
  yield* poz(150, { ...EL, bakX: .25, bakY: -.9, alev: 1.3, q: -.04, yon: .15 }, cik2); yield* bekle(120); yield* poz(140, { eg: -.15, q: .06, bakY: -.3 }, ara);
  yield* ayni(poz(110, { eg: .17, q: -.04, yon: .4 }, gir2), sonra(50, sicra(0, 360)), sonra(70, poz(140, { alev: .9, bakX: .9, bakY: .3 }, cik2)));
  yield* ayni(poz(280, { ates: 1.3 }, geri), poz(460, { ik2Q: 1 }), poz(170, { eg: -.07, goz: 1.1, alev: 1, ag: .3 }, cik2), puf(X, -2, 10, 2.2, 700, 12, 2, .5)); yield* poz(120, { goz: 1, ag: 0, eg: 0 }, ara);
  // oturur, çubuğunu çıkarır
  P.mms = .92; yield* poz(180, { otur: 1, q: .11 }, ara); yield* poz(140, { q: 0, bakY: 0 }, geri); yield* cikar('cubuk', 1, CB, 1, 330); yield* poz(150, { tuL: 0, sol: .75, solO: .2, bakX: .85, bakY: .25, yon: .32 }, ara);
  yield* bekle(120); P.gul = 1; yield* surer(1125, (t, u) => { const o = Math.min(1, t / 160) * Math.min(1, (1125 - t) / 160), a = sin(2 * PI * t / 750); P.eg = .06 * a * o; P.nE = CB.nE + .035 * a * o; P.nZ = CB.nZ + .5 * o * sin(2 * PI * t / 750 + 1); P.q = .018 * o * (1 - cos(4 * PI * t / 750)); }); P.gul = 0;
  // marşmelov alev alır
  P.yanik = 1; yield* ayni(poz(170, { mar: 1 }, geri), poz(100, { goz: 1.17, ag: .8, eg: -.12, q: -.07, bakX: .9, bakY: 0, sol: 1.7, solO: 0, alev: 1.15 }, cik2)); yield* bekle(220);
  // önce azıcık üfler: alev eğilir, geri gelir
  yield* poz(150, { ag: 0, eg: -.05, q: -.05, goz: .85, alev: 1, nX: 9, nZ: 10 }, ara); yield* ayni(poz(110, { ag: .28, eg: .07, q: .04 }, cik2), poz(130, { marE: .8, mar: .7 }, cik2)); yield* bekle(130); yield* ayni(poz(120, { ag: 0, eg: 0, q: 0 }, ara), poz(240, { marE: 0, mar: 1.15 }, geri)); yield* bekle(110);
  // derin bir soluk alır, bütün gücüyle üfler: hepsi söner
  yield* ayni(poz(520, { eg: -.22, q: -.19, sol: 1.25, goz: .62, ag: .55, alev: .8 }, ara), sonra(120, poz(400, { marE: -.45, atE: -.4, fitE: -.35 }, ara))); yield* bekle(90);
  yield* ayni(poz(80, { eg: .17, q: .09, goz: .3, ag: .3, sol: .7, bakX: .8 }, gir2), surer(640, (t, u) => { const s = .1 * sin(t / 13), k = Math.min(1, t / 70); P.marE = k * 1.25 + s; P.atE = k * 1.2 - s; P.fitE = k * .9 + s; P.mar = u < .75 ? 1.1 - .9 * cik2(u / .75) : .2; P.ates = 1.3 * (1 - yum(Math.min(1, u / .55))); P.alev = .85 * (1 - yum(Math.min(1, u / .7))); P.ik2Q = 1 - yum(Math.min(1, u / .75)); }),
    ...[0, 1, 2, 3].map(i => sonra(70 + 110 * i, puf(11 + i, -13, OLCU.ag - 1 + (i % 2) * 2, 1.5, 330, 1, 17, .4))), sonra(330, puf(X + 1, -2, 6, 3.4, 1100, 17, 3)), sonra(520, puf(X - 2, -2, 6, 3, 1100, 15, -1)));
  P.ates = P.alev = P.ik2Q = 0; P.marE = P.atE = 0; const D = OLCU.dum;
  yield* ayni(poz(190, { ag: 0, eg: 0, q: 0, goz: 1, fitE: 0, sol: .5, bakX: 0, nX: CB.nX, nZ: CB.nZ }, ara), puf(D[0][0], -2, D[0][1] - 1, 2.8, 900, 12, 1.5), sonra(260, puf(D[1][0], -2, D[1][1], 2.6, 900, 12, -1)), sonra(420, bekle(60)));
  // karanlıkta kalır, közü görür
  yield* kirp(); P.bol = 1; yield; P.bol = 0; yield* bekle(90); yield* poz(90, { bakX: -.8 }, cik2); yield* bekle(150); yield* poz(110, { bakX: .9, bakY: .2 }, cik2); yield* bekle(90); yield* poz(110, { goz: 1.16, q: -.05, mar: .32 }, cik2); yield* bekle(170);
  // közü ışığına götürür: ışığı yeniden yanar
  let hz = T[1] - Math.sqrt(225 - (T[0] - 12) ** 2), hx = 12; if (hz < 6) { hz = 10; hx = T[0] + Math.sqrt(225 - (T[1] - hz) ** 2); } let he = -Math.atan2(T[1] - hz, T[0] - hx); if (he > 1) he -= 2 * PI; // çubuk hep üstten döner
  yield* ayni(poz(620, { nX: hx, nZ: hz - 1, nE: he }, ara), poz(420, { bakY: T[1] > 15 ? -1 : .8, bakX: Math.max(-.2, Math.min(.8, T[0] / 14)), yon: .1, goz: 1.05, q: .03 }, ara)); yield* bekle(170);
  yield* sicra(1, 130); yield* ayni(poz(300, { alev: 1.75 }, geri), poz(240, { mar: 0 }, gir2), poz(420, { ik2Q: .3 }), poz(130, { goz: 1.2, q: -.08, sol: 1.6, ag: .5 }, cik2)); yield* poz(200, { alev: 1.2, q: 0, ag: 0, goz: 1, sol: .6 }, ara);
  // ateşi de yakar
  yield* poz(330, { ...CB, nE: -.55, nZ: 9.5, bakX: .5, bakY: -.3, yon: .3 }, ara); yield* poz(130, { eg: -.14, q: .05 }, ara); yield* ayni(poz(100, { eg: .15, q: -.03 }, gir2), sonra(50, sicra(0, 340)), sonra(70, poz(140, { alev: 1, bakX: .9, bakY: .3 }, cik2)));
  yield* ayni(poz(280, { ates: 1.3 }, geri), poz(420, { ik2Q: 1 }), poz(200, { eg: 0, goz: 1.05 }, geri)); yield* bekle(120);
  // marşmelovu yer
  yield* ayni(poz(420, { nX: 16.6, nZ: OLCU.ag - 1.4, nY: -14.5, nE: -2.98, goz: 1 }, ara), sonra(120, poz(300, { bakX: .1, bakY: .5, yon: .08, ag: .85 }, ara)));
  yield* poz(120, { nX: 14.2, ag: 1 }, ara); P.mms = .86; yield* poz(60, { ag: 0, q: .06 }, gir2); P.mms = 0;
  yield* ayni((function* () { yield* poz(150, { nX: 20, nZ: 8, nE: -1.9, q: 0 }, ara); yield* poz(170, { nX: 7, nY: 5, nZ: 7, nE: -1.2, nS: .05, tuR: 0 }, gir2); P.ne = ''; P.nS = 1; P.nE = 0; })(), surer(620, (t, u) => { P.ag = .17 * Math.max(0, sin(t / 27)) * (1 - .4 * u); P.q = .025 * Math.max(0, sin(t / 27)); })); P.ag = 0; P.gul = 1;
  yield* poz(150, { sol: .7, sag: .7, yon: .18, q: 0, bakX: 0, bakY: 0 }, geri); yield* surer(760, (t, u) => { const o = Math.min(1, t / 160) * Math.min(1, (760 - t) / 160); P.eg = .07 * sin(2 * PI * t / 760) * o; }); P.gul = 0;
  // kalkar, ortalığı toplar
  yield* poz(170, { otur: 0, q: .1, bakX: .8, bakY: .3, ...EL }, ara); yield* poz(130, { q: 0 }, geri);
  yield* ayni(poz(110, { ag: .28, eg: .08 }, cik2), poz(300, { ates: 0, atE: .7 }, gir2), poz(420, { ik2Q: 0 }), sonra(200, puf(X, -2, 5, 3.4, 800, 14, 2)), sonra(120, poz(170, { ag: 0, eg: 0 }, ara)), sonra(260, ayni(esyaya(o1, 200, { s: 0, z: .5 }, gir2), sonra(70, esyaya(o2, 200, { s: 0, z: .5 }, gir2))))); yield* poz(280, SAKIN, ara); yield* bekle(330);
})(), { kadraj: [14, 8] });

// ---------- yıldız gözlemcisi: teleskopla gökyüzünü tarar, kayan yıldız gelir, ışığının yerine konar ----------
kaydet('yildiz', (function* () {
  const PX = 17.5, PZ = OLCU.yuz + 4.6, s = PZ / 19.9, YER = OLCU.yisk || ISK, T = [YER[0], YER[1] + YERDEN]; // yıldız başka bir ucuna konabilir P.ikX = 190; P.ikY = 34;
  yield* ayni(poz(130, { bakY: -1, bakX: .3 }, cik2), sonra(60, poz(240, { eg: -.08, yon: .22 }, ara)), poz(800, { ik2Q: 1 }), sonra(330, poz(140, { ag: .22, goz: 1.1 }, cik2))); yield* bekle(120); yield* ayni(poz(120, { ag: 0, eg: 0, goz: 1 }, ara)); yield* kirp();
  // üçayağı, sonra teleskopu koyar
  yield* arkadan(); const a = yeni('ucayak', 4, 7, 12, { s: .01 }); yield* ayni(savur(), kondur(a, 380, { x: PX, y: -10, z: PZ, s, sek: 1.4 }, 9, 2.4));
  yield* arkadan(); const b = yeni('teleskop', 3, 7, 12, { s: .01 }); yield* ayni(savur(), kondur(b, 420, { x: PX, y: -12, z: PZ, e: -.35, sek: 1.8 }, 10, -6.28), sonra(420, surer(190, (t, u) => { a.z = PZ - .8 * sin(PI * u); })), sonra(200, poz(200, { ...EL, yon: .3, q: 0, bakY: -.3 }, ara)));
  C.splice(C.indexOf(b), 1); Object.assign(P, { ne: 'teleskop', nX: PX, nY: -12, nZ: PZ, nE: -.35, nS: 1 }); yield* bekle(60);
  // gözünü dayar, gökyüzünü tarar
  yield* ayni(poz(240, { tuR: 1, sol: .6, yon: .5, eg: .11, x: 0 }, ara), poz(200, { bakX: .6, bakY: 0, goz: .72 }, ara)); yield* bekle(140);
  const tara = [[-.62, 520, .09], [-.62, 260, .09], [-.14, 640, -.03], [-.14, 200, -.03], [-.44, 420, .04]]; for (const [e, ms, q] of tara) yield* poz(ms, { nE: e, q, eg: .11 - (e + .35) * .22 }, ara);
  // yıldızı görür: önce teleskopta, sonra gözüyle
  yield* poz(70, { q: -.05, eg: .16 }, cik2); yield* poz(110, { q: 0, eg: .11 }, ara); yield* bekle(110);
  const B = [[190, 30], [70, 47], [-34, 45], T], bz = (u, k) => { const v = 1 - u; return v * v * v * B[0][k] + 3 * v * v * u * B[1][k] + 3 * v * u * u * B[2][k] + u * u * u * B[3][k]; }, tv = (u, k) => 3 * ((1 - u) ** 2 * (B[1][k] - B[0][k]) + 2 * (1 - u) * u * (B[2][k] - B[1][k]) + u * u * (B[3][k] - B[2][k]));
  const uc = surer(1250, (t, u) => { const w = Math.min(.995, .5 * u + .5 * yum(u)); P.ikX = bz(w, 0); P.ikY = bz(w, 1); P.ikE = Math.atan2(tv(w, 1), tv(w, 0)); if (P.ikE < 0) P.ikE += 2 * PI; P.ikQ = Math.min(1, t / 160); });
  yield* ayni(uc, (function* () { yield* poz(110, { goz: 1.18, tuR: 0, eg: -.06, q: -.07, yon: .35, ag: .6, bakX: .9, bakY: -.7, sag: 2.3, sagU: 1.15, sol: .9 }, cik2); yield* bekle(330); yield* poz(330, { bakX: -.3, bakY: -1, yon: .05, sag: .9, sagU: 1, eg: -.09 }, ara); yield* bekle(150); yield* poz(200, { goz: 1.05, q: .03 }, ara); })(), sonra(1160, poz(80, { alev: 0 }, gir2)));
  // ışığının yerine konar
  P.ikQ = 0; P.alev = OLCU.ekran ? 1 : 0; P.yilE = -2.6; // ekranlı olanın yüzü açık kalır
  const isa = T[1] > 15 ? -1 : 1; yield* ayni(poz(260, { yil: 1.15 }, geri), poz(420, { yilE: 0 }, cik2), (function* () { yield* poz(80, { q: .15, goz: .1 }, cik2); yield* poz(240, { q: -.03, goz: 1.18, bakY: isa, bakX: T[0] / 18, sol: 1.3, sag: 1.3, eg: 0, ag: .4 }, geri); })()); yield* bekle(280); yield* poz(90, { ag: 0, goz: 1 }, ara); P.gul = 1;
  yield* surer(1050, (t, u) => { const o = Math.min(1, t / 140) * Math.min(1, (1050 - t) / 140), a = sin(2 * PI * t / 525); P.eg = .09 * a * o; P.yilE = -.22 * a * o; P.yil = 1.15 + .08 * o * Math.abs(a); P.y = 2.6 * o * Math.abs(sin(2 * PI * t / 525)); P.q = -.04 * o * Math.abs(a) + .05 * o * (1 - Math.abs(a)); }); P.y = 0; P.gul = 0;
  yield* poz(110, { yil: 1.4, q: .08, goz: .8, sol: .5, sag: .5, bakY: isa }, cik2); yield* ayni(poz(130, { yil: .02 }, gir2), sonra(70, poz(320, { alev: 1.7 }, geri)), sonra(60, poz(150, { q: -.05, goz: 1.15 }, cik2))); P.yil = 0; yield* poz(240, { alev: 1, q: 0, goz: 1, bakY: 0, bakX: .8, yon: .3, ...EL }, ara);
  // toplar
  yield* poz(120, { sag: 1.2, sagU: 1.1, q: .05 }, cik2); yield* ayni(poz(230, { nS: .02, nE: -3, nZ: PZ - 6 }, gir2), sonra(110, esyaya(a, 230, { s: 0, z: 3, e: -1.2 }, gir2)), sonra(180, puf(PX, -8, 9, 3.2, 700, 10, 1.5, .7)), poz(700, { ik2Q: 0 }), sonra(260, poz(240, SAKIN, ara))); P.ne = ''; P.nS = 1; yield* poz(120, SAKIN, ara); yield* bekle(330);
})(), { kadraj: [24, 8] });

// ---------- kaçak gölge: gölgesi el sallamayı bırakmaz, yakalanınca kaçar; peşinden koşar, üstüne atlar ----------
// Gölge ayrı bir kliptir: G onun pozudur, yeri (x, y) asıl klibin ik kanalına yazılır
function* golgede(g) { while (true) { const p = P; P = G; const r = g.next(); G = P; P = p; if (r.done) return; yield; } }
kaydet('golge', (function* () {
  const U = 19, SALLA = function* (n) { for (let i = 0; i < n; i++) { yield* poz(120, { sag: 2.8, eg: .03 }, ara); yield* poz(120, { sag: 2.25, eg: -.02 }, ara); } }, KALDIR = () => poz(190, { sag: 2.5, sagU: 1.12, yon: .03, bakX: 0 }, geri);
  G.x = U; P.ik2X = U; yield* ayni(poz(620, { ik2Q: 1, ikQ: 1 }), sonra(200, kirp())); yield* bekle(120);
  // el sallar, gölgesi de sallar
  yield* ayni((function* () { yield* KALDIR(); yield* SALLA(3); yield* poz(200, { ...EL, eg: 0 }, ara); yield* bekle(260); })(), sonra(50, golgede((function* () { yield* KALDIR(); yield* SALLA(5); })())));
  // o indirdi, gölge hâlâ sallıyor
  yield* ayni(golgede(ayni(SALLA(3), poz(130, { gg: 1 }))), sonra(120, poz(100, { bakX: .9 }, cik2)), sonra(380, poz(90, { goz: 1.14 }, cik2)));
  // döner bakar: gölge donup kalır, kolunu yavaşça indirir
  yield* ayni(poz(200, { yon: .62, eg: .05, goz: 1 }, ara), sonra(40, golgede(poz(60, { gg: 0, eg: 0 })))); yield* bekle(300); yield* ayni(poz(200, { eg: .13, goz: .62 }, ara), sonra(120, golgede(poz(620, { ...EL, yon: .5 }, ara)))); yield* bekle(260);
  yield* ayni(don(.0, 0, 0, 220), poz(220, { eg: 0, goz: .9 }, ara), sonra(80, golgede(poz(240, { yon: 0 }, ara)))); yield* bekle(260);
  // gölge gözünü açar, kıkırdar
  yield* golgede(poz(80, { gg: 1, bakX: -.9 }, cik2)); yield* ayni(golgede(surer(620, (t, u) => { const o = Math.min(1, t / 80) * Math.min(1, (620 - t) / 90), a = sin(t / 23); P.gul = 1; P.q = .07 * a * o; P.eg = -.06 * o; P.sag = .3 + .8 * o; P.sagO = 0; P.y = o * Math.max(0, -a) * 1.2; if (u === 1) P.gul = 0; })), sonra(260, poz(80, { bakX: .95, goz: 1.12 }, cik2)));
  // yakalar gibi döner, gölge sıçrar
  yield* ayni(poz(130, { yon: .85, eg: .12, ag: .55, sag: 1.4, sol: .9, goz: 1.1 }, cik2), sonra(50, golgede((function* () { yield* poz(130, { y: 7, q: -.12, sag: 2.6, sol: 2.6, bakX: -.9 }, cik2); yield* poz(120, { y: 0, q: .12 }, gir2); })()))); P.ag = .3;
  // kaçar, o da peşinden koşar
  const kac = (function* () { yield* kosar(760, U, 86, 1); yield* poz(90, { eg: -.17, q: .1, y: 0 }, cik2); yield* bekle(70); yield* kosar(980, 86, -34, 1); yield* poz(90, { eg: .16, q: .1, y: 0 }, cik2); Object.assign(P, { ...AYAK }); yield* poz(120, { ...EL, eg: 0, q: 0, yon: .3, bakX: .9 }, ara); yield* bekle(200); yield* poz(80, { sag: 2.4, sol: 2.4, q: -.06 }, cik2); })();
  const kov = (function* () { yield* bekle(110); yield* kosar(760, 0, 64, 1, () => { P.ag = .35; P.goz = 1.05; P.sag += .5; }); yield* poz(110, { eg: -.17, q: .1, y: 0, bakX: .5, goz: 1.15 }, cik2); yield* poz(120, { bakX: -.9, yon: -.4 }, cik2); yield* kosar(840, 64, -8, 1, () => { P.ag = .35; P.sol += .5; });
    // üstüne atlar
    Object.assign(P, AYAK); const x = P.x; yield* poz(70, { q: .16, eg: -.12, y: 0, sol: -.4, sag: -.4 }, cik2); yield* surer(330, (t, u) => { P.x = x + (-34 - x) * u; P.y = 15 * 4 * u * (1 - u); P.q = -.12 * (1 - u); P.eg = -.12 - .1 * sin(PI * u); P.sol = P.sag = -.4 + 3 * Math.min(1, u * 2.5); P.goz = 1.1; P.ag = .7; }); })();
  yield* ayni(golgede(kac), kov);
  // yakaladı: gölge ayaklarının altında yassılır, iki kez basar
  yield* ayni((function* () { yield* poz(80, { q: .2, y: 0, eg: 0, ag: 0, sol: 1.1, sag: 1.1, goz: .4 }, cik2); yield* poz(220, { q: 0, goz: 1, bakX: 0, bakY: .9, yon: -.05 }, geri); })(), poz(150, { ik2S: .13 }, cik2), golgede(poz(60, { gg: 0, ...EL, q: 0, eg: 0, yon: 0 })));
  for (let i = 0; i < 2; i++) { yield* poz(90, { bY: 4.2, q: -.03, eg: -.05 }, cik2); yield* poz(60, { bY: 0, q: .08, eg: .02 }, gir2); yield* poz(90, { q: 0, eg: 0 }, cik2); } yield* poz(150, { ikQ: 0 }); yield* bekle(120);
  // gölge uslu uslu yerine döner
  G.x = P.x + U; P.ik2S = 1; Object.assign(G, { ...SAKIN, yon: .1, gg: 0 }); yield* ayni(poz(320, { ikQ: 1 }), poz(200, { ...EL, bakY: 0, bakX: .9, yon: .35 }, ara)); yield* bekle(240); yield* poz(160, { goz: .6, eg: .06 }, ara); yield* bekle(240); yield* ayni(poz(260, { yon: .1, bakX: 0, goz: 1, eg: 0 }, ara)); P.gul = 1; yield* poz(130, { sol: .7, sag: .7, q: -.03 }, geri); yield* bekle(200);
  // o bakmazken son bir kez el sallar
  yield* ayni(golgede((function* () { yield* poz(80, { gg: 1, bakX: 0 }, cik2); yield* KALDIR(); yield* SALLA(2); yield* poz(140, { ...EL, eg: 0 }, ara); })()), sonra(500, bekle(1))); P.gul = 0;
  yield* ayni(poz(560, { ik2Q: 0, ikQ: 0 }), poz(260, SAKIN, ara)); yield* bekle(330);
})(), { kadraj: [2, 4], golge: 'golge2', gkadraj: [2, 4] });

// ---------- gecikmeli parçalar: tepesi ve fitili gövdeyi yayla izler, alev kendi kendine oynar ----------
const ALEV = [[1.5, .55], [2.5, .3], [3.5, .22]];
for (const [ad, k] of Object.entries(klipler)) {
  const l = k.kare, n = l.length, T = n / 60, tur = k.dongu ? 4 : 1; let [bk, vb, ft, vf, kl, vk] = ad.includes('Dur') ? klipler[ad.replace('Dur', '')].yay : [0, 0, 0, 0, 0, 0];
  const hiz = i => { const a = l[(i + n - 1) % n], b = l[i]; return i === 0 && ad.includes('Dur') ? l[0].x : i === 0 && !k.dongu ? 0 : i === 0 ? (l[1].x - l[0].x) : b.x - a.x; }, dusey = i => i === 0 ? 0 : l[i].y - l[i - 1].y;
  const cikti = l.map(() => ({}));
  for (let r = 0; r < tur; r++) for (let i = 0; i < n; i++) {
    const p = l[i], v = hiz(i) * 60, eg0 = p.eg, once = l[Math.max(0, i - 1)], h = 1 / 60 / 4, dv = dusey(i);
    const hb = -v * .0011 - (eg0 - (k.dongu && i === 0 ? l[n - 1].eg : once.eg)) * 2.2, hf = .14 - v * .0052 - eg0 * .55 + (p.yon) * -.0;
    for (let s = 0; s < 4; s++) { vb += ((hb - bk) * 330 - vb * 17) * h; bk += vb * h; vf += ((hf - ft) * 190 - vf * 11) * h; ft += vf * h; vk += ((Math.max(-.5, Math.min(.5, -dv * .16)) - kl) * 300 - vk * 19) * h; kl += vk * h; }
    if (r === 0 && i === 0 && !k.dongu && !ad.includes('Dur')) { ft = .14; vf = 0; }
    cikti[i] = { bk: Math.max(-.35, Math.min(.35, bk)), fit: Math.max(-1.05, Math.min(1.05, ft)), kl };
  }
  Object.defineProperty(k, 'yay', { value: [bk, vb, ft, vf, kl, vk] });
  l.forEach((p, i) => {
    Object.assign(p, { bk: cikti[i].bk, fit: cikti[i].fit + p.fitE }); p.sol += cikti[i].kl; p.sag += cikti[i].kl; const t = i / 60, u = i / n;
    const s = ALEV.map(([f, g], j) => sin(2 * PI * Math.max(1, Math.round(f * T)) * u + 0) * g * (j ? 1 : 1)); p.kv = s[0] + s[1]; p.bv = .055 * sin(2 * PI * Math.max(1, Math.round(1.9 * T)) * u) + .03 * sin(2 * PI * Math.max(2, Math.round(3.3 * T)) * u); p.iv = 1 + p.bv * .9; delete p.vur;
  });
}
// ---------- kanat: yavaş nefes alır, zıplarken ve koşarken çırpar, uyurken katlanır; klip uçlarında hep aynı yerdedir ----------
if (OLCU.kanat) for (const [ad, k] of Object.entries(klipler)) {
  const l = k.kare, n = l.length, uyku = { uyuBas: u => yum(Math.max(0, (u - .5) / .5)), uyur: () => 1, uyan: u => 1 - yum(Math.min(1, u / .45)) }[ad] || (() => 0), nef = Math.max(1, Math.round(n / 120));
  const dusey = l.map((p, i) => Math.min(1, Math.abs(i ? p.y - l[i - 1].y : 0) / 1.3)), dal = (w, i, t) => { let a = 0, b = 0; for (let j = -t; j <= t; j++) { const q = 1 - Math.abs(j) / (t + 1), v = w[i + j]; a += q * (v || 0); b += q; } return a / b; };
  const sas = l.map(p => p.var ? Math.max(0, Math.min(1, (p.goz - 1.06) / .1)) : 0), kos = ad.startsWith('kos'), yur = ad.startsWith('yur'); let f = 0;
  l.forEach((p, i) => {
    const u = i / n, uc = k.dongu ? 1 : Math.min(1, i / 10) * Math.min(1, (n - 1 - i) / 10), F = uyku(u); let a, faz;
    if (kos || yur) { const tam = kos ? 2 * Math.round(n / 20) : Math.max(1, Math.round(n / 32)); a = (kos ? .62 : .3) * (ad.includes('Bas') ? yum(Math.min(1, u * 1.4)) : ad.includes('Dur') ? 1 - yum(u) : 1); faz = tam * u; }
    else { a = .8 * uc * Math.min(1, 1.5 * dal(dusey, i, 9)); f += (4 + 2.6 * a) / 60; faz = f; }
    const cirp = a * (1 - cos(2 * PI * faz)) / 2, nefes = (kos || yur ? 0 : .12) * (1 - cos(2 * PI * nef * u)) / 2, ez = .5 * uc * Math.max(0, Math.min(1, (p.q - .22) / .35));
    p.kan = .05 + Math.max(cirp, ez, nefes * (1 - .5 * F) + F * .85) - .16 * uc * dal(sas, i, 5);
  });
}
// Pati'nin kuyruğu: durduğu yerde ağır ağır, yürürken adımla sallanır. Klip uçlarında ortadadır, bağlantılar atlamaz
if (OLCU.kuyruk) for (const [ad, k] of Object.entries(klipler)) {
  const l = k.kare, n = l.length, kos = ad.startsWith('kos'), yur = ad.startsWith('yur'), uyu = /^uyu/.test(ad), nef = Math.max(kos || yur ? 1 : 0, Math.round(n / (uyu ? 240 : 146))), G = kos ? .16 : yur ? .26 : uyu ? .12 : .30;
  l.forEach((p, i) => { p.kuy = G * sin(2 * PI * nef * i / n); });
  // teleskopun başındayken kuyruğunu öbür yana alır, yıldız arkada kalmaz
  if (ad === 'yildiz') { const a = l.findIndex(p => p.ne === 'teleskop'), b = l.findLastIndex(p => p.ne === 'teleskop'), y = x => { x = Math.max(0, Math.min(1, x)); return x * x * (3 - 2 * x); }; l.forEach((p, i) => { p.kyn = y((i - a) / 30) * (1 - y((i - b + 14) / 34)); }); }
}
// Filiz'in çiçeği: sevinince ve ışığı artınca açar, sönerken kapanır. Hedefi yumuşak bir ortalama izler
if (OLCU.cicek) for (const k of Object.values(klipler)) {
  const l = k.kare, n = l.length, h = l.map(p => Math.max(0, Math.min(1, .35 + .5 * p.gul + .45 * Math.max(0, p.alev - 1) - .35 * Math.max(0, 1 - p.alev)))), T = 16;
  l.forEach((p, i) => { let a = 0, b = 0; for (let j = -T; j <= T; j++) { const q = 1 - Math.abs(j) / (T + 1), m = i + j; a += q * (k.dongu ? h[((m % n) + n) % n] : m < 0 ? h[0] : m >= n ? h[n - 1] : h[m]); b += q; } p.cic = a / b; });
}
// Pof bazı hareketlerde kızar: kabarır, kaşlarını çatar
for (const [ad, g] of Object.entries(OLCU.kizgin || {})) { const l = klipler[ad].kare, n = l.length; l.forEach((p, i) => { const u = i / n; p.kiz = g * yum(Math.min(1, Math.max(0, (u - .12) / .12))) * (1 - yum(Math.min(1, Math.max(0, (u - .62) / .14)))) * (p.gul > .5 ? 0 : 1); }); }
// ---------- bağlantılar: klip uçları komşusunun pozuna denk gelsin diye fark birkaç karede eritilir ----------
const ALAN = Object.keys(DUR).filter(k => !['x', 'gul', 'otur', 'on', 'tak', 'halka', 'dal', 'c0', 'c1', 'c2', 'c3', 'var', 'by', 'ic', 'kul', 'kafa', 'g1', 'g2', 'g1y', 'g2y', 'alX', 'alY', 'fitE', 'yigin', 'toz', 'duman', 'silk', 'yag', 'dok', 'tur', 'ne', 'nX', 'nY', 'nZ', 'nE', 'nD', 'nK', 'nS', 'tuL', 'tuR', 'bs', 'bsY', 'bsS', 'bsE', 'bsD', 'syf', 'vis', 'lif', 'lifA', 'lifT', 'lifU', 'kap', 'amp', 'isn', 'biy', 'kra', 'krE', 'krZ', 'tcL', 'tcR', 'ates', 'atE', 'atX', 'mms', 'mar', 'marE', 'yanik', 'kvA', 'kvN', 'yil', 'yilE', 'gg'].includes(k) && !k.startsWith('ik'));
const SAK = { ...DUR, ...SAKIN, fit: .14, bk: 0 };
function bagla(ad, bas, son, N = 9) { const l = klipler[ad].kare, n = l.length, m = Math.min(N, n >> 1); for (const [h, i0, y] of [[bas, 0, 1], [son, n - 1, -1]]) { if (!h) continue; const f = {}; for (const a of ALAN) if (h[a] !== undefined) f[a] = h[a] - l[i0][a]; for (let j = 0; j < m; j++) { const w = 1 - yum(j / m); for (const a in f) l[i0 + y * j][a] += f[a] * w; } } }
const ilk = a => klipler[a].kare[0], sonu = a => klipler[a].kare.at(-1);
for (const c of ['kos', 'yur']) for (const y of 'RL') { bagla(c + 'Bas' + y, null, sonu(c + y), 7); bagla(c + 'Dur' + y, null, SAK, 12); }
for (const a of ['kirp', 'etraf', 'selam', 'bak', 'kota', 'tekme', 'uyan', 'gel', 'sandvic', 'sus', 'tutSon', 'halter', 'yapisti', 'kilik', 'pencere', 'kutuk', 'dogus', 'gecit', 'garson', 'miknatis', 'kule', 'bumerang', 'semsiye', 'hapsir', 'inat', 'nobet', 'sonkoz', 'yildiz', 'golge', 'toplanti']) bagla(a, null, SAK, 12);
for (const a of ['trambolin', 'domino', 'klasor2', 'sohbet', 'muzSon', 'kol', 'sekme', 'ampul', 'ozcekim', 'kod', 'misir', 'kalem', 'tamirci', 'ressam', 'okur', 'hesap', 'sikistir', 'yonetmen', 'koruma']) bagla(a, null, { ...SAK, y: TEPE }, 12);
for (const a of ['in']) bagla(a, null, SAK, 12);
for (const [a, h] of [['cik', { ...SAK, y: TEPE }], ['kalk', { ...SAK, y: TEPE }], ['sevin', { ...SAK, y: TEPE }]]) bagla(a, null, h, 12);
bagla('muzBas', null, ilk('muzik'), 12); bagla('oturBas', null, ilk('oturur'), 12); bagla('tutBas', null, ilk('tutuyor'), 12); bagla('uyuBas', null, ilk('uyur'), 14);
for (const [a, n] of Object.entries(OLCU.genis || {})) klipler[a].kadraj[0] += n;
for (const [a, n] of Object.entries(OLCU.uzun || {})) klipler[a].kadraj[1] += n;
// kamp ateşinin ışığı hafifçe oynar; uzun sahne, her şeyin söndüğü karede ikiye bölünür: çubuk bir seferde yarısını açar
{ const k = klipler.sonkoz, i = k.kare.findIndex(p => p.bol) + 1; k.kare.forEach((p, i) => { delete p.bol; p.ik2Q *= 1 + .05 * sin(i / 60 * 11) + .03 * sin(i / 60 * 18.7 + 1); }); delete klipler.sonkoz; klipler.koz1 = { ...k, kare: k.kare.slice(0, i) }; klipler.koz2 = { ...k, kare: k.kare.slice(i) }; }
let top = 0; for (const [a, k] of Object.entries(klipler)) { top += k.kare.length; for (const p of k.kare) for (const n in p) { const y = v => typeof v === 'number' ? Math.round(v * 1e4) / 1e4 : v; p[n] = Array.isArray(p[n]) ? p[n].map(l => l.map(y)) : y(p[n]); } const s = k.kare.at(-1); process.stdout.write(`${a}:${k.kare.length}${k.dongu ? '*' : ''}${s.x ? ' x' + s.x.toFixed(1) : ''}  `); }
console.log('\ntoplam', top); fs.writeFileSync(process.argv[2] || 'hareket.json', JSON.stringify(klipler));
