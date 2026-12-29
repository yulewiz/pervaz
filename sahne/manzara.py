# Hareketli temaların manzaraları. Blender içinde çalışır:
#   blender -b --factory-startup -P manzara.py -- kiyi cikti_klasoru pk ornek [parca,parca]
# Ölçü: 1 birim = çubuğun 1 tasarım noktası. Manzara 2880 birim geniş, 100 birim yüksek; çubuk alttaki 70 birimi gösterir, boydan boya şerit biraz fazlasını. Kamera koşut bakar, hafifçe aşağı.
import bpy, sys, os, math, numpy as np
from math import sin, cos, pi, radians
from mathutils import Vector

EN, BOY, EGIM = 2880, 100, radians(3.2)
a = sys.argv[sys.argv.index('--') + 1:]
SAHNE, YOL, PK, ORNEK = a[0], a[1], float(a[2]), int(a[3])
PARCA = a[4].split(',') if len(a) > 4 else None
os.makedirs(YOL, exist_ok=True)

# ---------- gürültü ----------
def degerler(tohum, n): return np.random.default_rng(tohum).random((n, n)).astype(np.float32)
def gurultu(x, y, tohum):
    """Yumuşak değer gürültüsü, -1..1"""
    T = degerler(tohum, 256); xi, yi = np.floor(x).astype(int), np.floor(y).astype(int); fx, fy = x - xi, y - yi
    fx, fy = fx ** 3 * (fx * (fx * 6 - 15) + 10), fy ** 3 * (fy * (fy * 6 - 15) + 10); m = 255
    g = lambda i, j: T[(xi + i) & m, (yi + j) & m]
    return ((g(0, 0) * (1 - fx) + g(1, 0) * fx) * (1 - fy) + (g(0, 1) * (1 - fx) + g(1, 1) * fx) * fy) * 2 - 1
def sirt(x, y, tohum, kat=6, bosluk=2.03, kuvvet=.52):
    """Sırtlı çok katlı gürültü: dağ sırtları gibi keskin, 0..1"""
    t, g, a, ag = 0, 1., 1., 1.
    for k in range(kat):
        n = 1 - np.abs(gurultu(x * g + 17.3 * k, y * g + 9.1 * k, tohum + k)); n = n * n * ag
        t = t + n * a; ag = np.clip(n * 1.6, 0, 1); g *= bosluk; a *= kuvvet
    return t / 1.75

# ---------- Blender yardımcıları ----------
def dugum(m): m.use_nodes = True; t = m.node_tree; t.nodes.clear(); return t, t.nodes, t.links
def ag_yap(ad, v, f, mat=None, yumusak=True):
    me = bpy.data.meshes.new(ad); v = np.asarray(v, np.float32); f = np.asarray(f, np.int32)
    me.vertices.add(len(v)); me.vertices.foreach_set('co', v.ravel())
    me.loops.add(f.size); me.loops.foreach_set('vertex_index', f.ravel())
    me.polygons.add(len(f)); me.polygons.foreach_set('loop_start', np.arange(len(f)) * f.shape[1]); me.polygons.foreach_set('loop_total', np.full(len(f), f.shape[1]))
    if yumusak: me.polygons.foreach_set('use_smooth', np.ones(len(f), bool))
    me.update(); o = bpy.data.objects.new(ad, me); bpy.context.collection.objects.link(o)
    if mat: me.materials.append(mat)
    return o
def izgara(nx, ny):
    i, j = np.meshgrid(np.arange(nx - 1), np.arange(ny - 1), indexing='ij'); a = (i * ny + j).ravel(); return np.stack([a, a + ny, a + ny + 1, a + 1], 1)
def onaltilik(h): h = h.lstrip('#'); c = [int(h[i:i + 2], 16) / 255 for i in (0, 2, 4)]; return tuple((x / 12.92 if x <= .04045 else ((x + .055) / 1.055) ** 2.4) for x in c) + (1,)

def dag_malzeme(ad, kaya, sis, taban, tepe, en_az, en_cok, kar=None):
    """Kaya, yukarıdan aşağı kalınlaşan pusla karışır; pus ışık almaz, yalnız kendi rengindedir."""
    m = bpy.data.materials.new(ad); t, n, l = dugum(m)
    c = n.new('ShaderNodeOutputMaterial'); mx = n.new('ShaderNodeMixShader'); d = n.new('ShaderNodeBsdfDiffuse'); e = n.new('ShaderNodeEmission')
    g = n.new('ShaderNodeNewGeometry'); sp = n.new('ShaderNodeSeparateXYZ'); mr = n.new('ShaderNodeMapRange'); mr.interpolation_type = 'SMOOTHSTEP'
    nt = n.new('ShaderNodeTexNoise'); nt.inputs['Scale'].default_value = .012; nt.inputs['Detail'].default_value = 3
    ek = n.new('ShaderNodeMath'); ek.operation = 'MULTIPLY_ADD'; ek.inputs[1].default_value = (tepe - taban) * .55; ek.inputs[2].default_value = -(tepe - taban) * .27
    tp = n.new('ShaderNodeMath'); tp.operation = 'ADD'
    l.new(g.outputs['Position'], sp.inputs[0]); l.new(g.outputs['Position'], nt.inputs['Vector']); l.new(nt.outputs[0], ek.inputs[0])
    l.new(sp.outputs['Z'], tp.inputs[0]); l.new(ek.outputs[0], tp.inputs[1]); l.new(tp.outputs[0], mr.inputs['Value'])
    mr.inputs['From Min'].default_value = taban; mr.inputs['From Max'].default_value = tepe; mr.inputs['To Min'].default_value = en_cok; mr.inputs['To Max'].default_value = en_az
    d.inputs['Color'].default_value = kaya; e.inputs['Color'].default_value = sis
    if kar:
        nr = n.new('ShaderNodeSeparateXYZ'); l.new(g.outputs['Normal'], nr.inputs[0]); k1 = n.new('ShaderNodeMapRange'); k1.inputs['From Min'].default_value = .42; k1.inputs['From Max'].default_value = .62; l.new(nr.outputs['Z'], k1.inputs['Value'])
        k2 = n.new('ShaderNodeMapRange'); k2.inputs['From Min'].default_value = kar; k2.inputs['From Max'].default_value = kar + 9; l.new(sp.outputs['Z'], k2.inputs['Value'])
        cp = n.new('ShaderNodeMath'); cp.operation = 'MULTIPLY'; l.new(k1.outputs[0], cp.inputs[0]); l.new(k2.outputs[0], cp.inputs[1])
        rk = n.new('ShaderNodeMix'); rk.data_type = 'RGBA'; rk.inputs[6].default_value = kaya; rk.inputs[7].default_value = (.62, .68, .78, 1); l.new(cp.outputs[0], rk.inputs[0]); l.new(rk.outputs[2], d.inputs['Color'])
    l.new(mr.outputs[0], mx.inputs[0]); l.new(d.outputs[0], mx.inputs[1]); l.new(e.outputs[0], mx.inputs[2]); l.new(mx.outputs[0], c.inputs[0]); return m

def dag(ad, y0, derin, yuk, olcek, tohum, mat, dx=1.0, bicim=None, kat=7):
    """y0 uzaklığında bir sıradağ. bicim(x): 0..1, nerede yükselip nerede alçalacağı"""
    nx, ny = int((EN + 80) / dx) + 1, max(12, int(derin / (dx * 1.6))); x = np.linspace(-EN / 2 - 40, EN / 2 + 40, nx); y = np.linspace(0, derin, ny); X, Y = np.meshgrid(x, y, indexing='ij')
    h = sirt(X / olcek, Y / olcek + 3.7, tohum, kat); k = np.sin(np.clip(Y / derin, 0, 1) * pi) ** .8
    b = bicim(X) if bicim is not None else 1
    Z = (h * .85 + .15 * h * h) * k * yuk * b - 1.5
    o = ag_yap(ad, np.stack([X, Y + y0, Z], -1).reshape(-1, 3), izgara(nx, ny), mat); return o, X, Y + y0, Z

def camlar(yuzey, adet, tohum, mat, az, cok, boy=(3, 6), egimli=1.2):
    """Arazinin üstüne çam ağaçları serper. az..cok: hangi yükseklikler arasında"""
    _, X, Y, Z = yuzey; r = np.random.default_rng(tohum); gz = np.abs(np.gradient(Z, axis=0)) / (X[1, 0] - X[0, 0]); aday = np.argwhere((Z > az) & (Z < cok) & (gz < egimli))
    if len(aday) == 0: return
    k = aday[r.integers(0, len(aday), adet)]; yer = np.stack([X[k[:, 0], k[:, 1]], Y[k[:, 0], k[:, 1]], Z[k[:, 0], k[:, 1]]], 1); yer[:, 0] += r.normal(0, .5, adet)
    # öbek öbek dursunlar
    ob = gurultu(yer[:, 0] / 26, yer[:, 1] / 26, tohum); yer = yer[ob > -.12]; ob = ob[ob > -.12]; n = len(yer); h = r.uniform(*boy, n) * (.72 + .4 * np.clip(ob, 0, 1)); v, f = [], []; K = 6
    for kat, (z0, z1, gen) in enumerate(((.10, .52, .20), (.34, .78, .145), (.60, 1.0, .09))):
        for i in range(K):
            t0, t1 = 2 * pi * i / K + kat, 2 * pi * (i + 1) / K + kat; b = sum(len(q) for q in v)
            u = lambda t: np.stack([yer[:, 0] + h * gen * np.cos(t), yer[:, 1] + h * gen * np.sin(t), yer[:, 2] + h * z0], 1)
            tp = yer + np.stack([0 * h, 0 * h, h * z1], 1); v += [u(t0), u(t1), tp]; f.append(np.stack([b + np.arange(n), b + n + np.arange(n), b + 2 * n + np.arange(n)], 1))
    return ag_yap('cam', np.vstack(v), np.vstack(f), mat, False)

def dalgali(x, *t):
    """Birkaç geniş dalganın toplamı, 0..1 arasına oturtulmuş"""
    s = sum(a * np.sin(x / u + f) for a, u, f in t); return np.clip(.5 + s, 0, 1)

def gok(ust, alt, guc=1):
    """Ufuktan yukarı koyulaşan arka perde; ışık almaz"""
    m = bpy.data.materials.new('gok'); t, n, l = dugum(m); c = n.new('ShaderNodeOutputMaterial'); e = n.new('ShaderNodeEmission'); r = n.new('ShaderNodeValToRGB'); g = n.new('ShaderNodeNewGeometry'); s = n.new('ShaderNodeSeparateXYZ'); mr = n.new('ShaderNodeMapRange')
    l.new(g.outputs['Position'], s.inputs[0]); # suya vuran ışın ufku yukarıda, kamera aşağıda görür
    lp = n.new('ShaderNodeLightPath'); km = n.new('ShaderNodeMath'); km.operation = 'MULTIPLY_ADD'; km.inputs[1].default_value = 2 * -GOK_Z0; l.new(lp.outputs['Is Camera Ray'], km.inputs[0]); km.inputs[2].default_value = 2 * GOK_Z0; tz = n.new('ShaderNodeMath'); tz.operation = 'ADD'
    l.new(s.outputs['Z'], tz.inputs[0]); l.new(km.outputs[0], tz.inputs[1]); l.new(tz.outputs[0], mr.inputs['Value']); mr.inputs['From Min'].default_value = GOK_Z0; mr.inputs['From Max'].default_value = GOK_Z0 + GOK_BOY
    r.color_ramp.interpolation = 'EASE'; r.color_ramp.elements[0].color = alt; r.color_ramp.elements[1].color = ust; l.new(mr.outputs[0], r.inputs[0]); l.new(r.outputs[0], e.inputs[0]); e.inputs[1].default_value = guc; l.new(e.outputs[0], c.inputs[0])
    return ag_yap('gok', [(-EN, GOK_Y, -300), (EN, GOK_Y, -300), (EN, GOK_Y, 300), (-EN, GOK_Y, 300)], [(0, 1, 2, 3)], m, False)
GOK_Y = 900; GOK_Z0 = 0; GOK_BOY = 52

def gok_ayir(ad):
    """Gökyüzü ayrı katman olur: önce tek başına çekilir, sonra yalnız suda yansır. Ay, yıldız ve bulut araya girer"""
    s = bpy.context.scene; g = bpy.data.objects['gok']; ob = [o for o in bpy.data.objects if o.type == 'MESH' and o != g]
    if ister(ad):
        for o in ob: o.hide_render = True
        n = s.cycles.samples; s.cycles.samples = 4; s.cycles.use_denoising = False; cek(ad); s.cycles.samples = n; s.cycles.use_denoising = True
        for o in ob: o.hide_render = False
    g.visible_camera = False; s.render.film_transparent = True

def su(renk, puruz=.16, kabar=.05, on=-900, arka=200, olcek=.09):
    m = bpy.data.materials.new('su'); t, n, l = dugum(m); c = n.new('ShaderNodeOutputMaterial'); p = n.new('ShaderNodeBsdfPrincipled'); g = n.new('ShaderNodeNewGeometry'); mp = n.new('ShaderNodeMapping'); nt = n.new('ShaderNodeTexNoise'); b = n.new('ShaderNodeBump')
    p.inputs['Base Color'].default_value = renk; p.inputs['Roughness'].default_value = puruz; p.inputs['IOR'].default_value = 1.6; mp.inputs['Scale'].default_value = (olcek, olcek * 3.2, 1)
    nt.inputs['Scale'].default_value = 1; nt.inputs['Detail'].default_value = 5; b.inputs['Strength'].default_value = 1; b.inputs['Distance'].default_value = kabar
    l.new(g.outputs['Position'], mp.inputs[0]); l.new(mp.outputs[0], nt.inputs['Vector']); l.new(nt.outputs[0], b.inputs['Height']); l.new(b.outputs[0], p.inputs['Normal']); l.new(p.outputs[0], c.inputs[0])
    return ag_yap('su', [(-EN, on, 0), (EN, on, 0), (EN, arka, 0), (-EN, arka, 0)], [(0, 1, 2, 3)], m, False)

def gunes(yon, guc, renk, aci=2):
    l = bpy.data.lights.new('gunes', 'SUN'); l.energy = guc; l.color = renk[:3]; l.angle = radians(aci); o = bpy.data.objects.new('gunes', l); o.rotation_euler = Vector(yon).to_track_quat('-Z', 'Y').to_euler(); bpy.context.collection.objects.link(o); return o
def nokta(yer, guc, renk, r=2):
    l = bpy.data.lights.new('nokta', 'POINT'); l.energy = guc; l.color = renk[:3]; l.shadow_soft_size = r; o = bpy.data.objects.new('nokta', l); o.location = yer; bpy.context.collection.objects.link(o); return o
def ortam(renk, guc):
    w = bpy.data.worlds.new('d'); bpy.context.scene.world = w; w.use_nodes = True; b = next(n for n in w.node_tree.nodes if n.type == 'BACKGROUND'); b.inputs[0].default_value = renk; b.inputs[1].default_value = guc

def kamera(ufuk, en=EN, boy=BOY, x=0, egim=EGIM, uzak=1500):
    """ufuk: y=0'daki yerin görüntüde alttan yüksekliği"""
    cd = bpy.data.cameras.new('k'); cd.type = 'ORTHO'; cd.ortho_scale = max(en, boy); cd.clip_end = 6000; o = bpy.data.objects.new('k', cd); bpy.context.collection.objects.link(o)
    yon = Vector((0, cos(egim), -sin(egim))); yukari = Vector((0, sin(egim), cos(egim)))
    o.location = Vector((x, 0, 0)) - yon * uzak + yukari * (boy / 2 - ufuk); o.rotation_euler = yon.to_track_quat('-Z', 'Y').to_euler(); bpy.context.scene.camera = o; return o

def ayarla(en=EN, boy=BOY, saydam=False, gurultusuz=True):
    s = bpy.context.scene; s.render.engine = 'CYCLES'; c = s.cycles; c.samples = ORNEK; c.use_adaptive_sampling = False; c.device = 'GPU'; c.max_bounces = 6; c.volume_bounces = 2; c.use_denoising = gurultusuz
    pr = bpy.context.preferences.addons['cycles'].preferences
    for tur in ('OPTIX', 'CUDA'):
        try: pr.compute_device_type = tur; pr.get_devices(); break
        except Exception: pass
    for d in pr.devices: d.use = d.type != 'CPU'
    s.render.film_transparent = saydam; s.render.resolution_x, s.render.resolution_y = round(en * PK), round(boy * PK); s.render.resolution_percentage = 100
    s.view_settings.view_transform = 'Standard'; im = s.render.image_settings; im.file_format = 'OPEN_EXR'; im.color_depth = '16'; im.color_mode = 'RGBA'; s.render.filter_size = 1.2
def cek(ad):
    s = bpy.context.scene; s.render.filepath = os.path.join(YOL, ad + '.exr'); bpy.ops.render.render(write_still=True)
    i = bpy.data.images.load(s.render.filepath); w, h = i.size; p = np.empty(w * h * 4, np.float32); i.pixels.foreach_get(p); p = p.reshape(h, w, 4)[::-1]; np.save(os.path.join(YOL, ad + '.npy'), p); bpy.data.images.remove(i); os.remove(s.render.filepath)
    print('PARCA', ad, w, h, 'en parlak %.3f ortalama %.4f' % (p[..., :3].max(), p[..., :3].mean()), flush=True)
def temiz():
    for o in list(bpy.data.objects): bpy.data.objects.remove(o)
ister = lambda ad: PARCA is None or ad in PARCA

# ---------- KIYI: göl, siyah dağlar, ay ----------
def kiyi():
    global GOK_Z0
    ufuk = 25; kamera(ufuk); GOK_Z0 = -GOK_Y * math.tan(EGIM)
    ortam((.16, .22, .36, 1), .22); ayarla()
    gok(onaltilik('#070a11'), onaltilik('#394a60'))
    dag('uzak', 250, 130, 37, 120, 11, dag_malzeme('u', (.060, .072, .095, 1), onaltilik('#2f3f55'), -2, 34, .10, 1, kar=13), .8, lambda x: .40 + .60 * dalgali(x, (.3, 260, .4), (.25, 147, 2.0)), 8)
    om = dag_malzeme('o', (.030, .036, .050, 1), onaltilik('#223047'), -3, 26, .04, .95)
    camlar(dag('orta', 110, 110, 38, 90, 23, om, .7, lambda x: .22 + .78 * dalgali(x, (.34, 310, 2.7), (.2, 121, .3)) ** 1.3, 8), 5200, 5, om, 2, 17, (2.4, 4.2))
    ym = dag_malzeme('y', (.012, .015, .020, 1), onaltilik('#101824'), -1, 12, .0, .45)
    camlar(dag('yakin', 6, 60, 24, 52, 37, ym, .6, lambda x: .02 + .98 * dalgali(x, (.45, 240, 4.4), (.25, 97, 1.2)) ** 2), 2600, 9, ym, .3, 13, (3.2, 6.4))
    su((.004, .006, .010, 1), .09, .10, arka=30, olcek=.05)
    ay = gunes((-.62, -.52, -.42), 7.5, (.74, .84, 1.0), 3); gunes((.55, .6, -.5), .10, (.5, .65, 1.0), 20)
    gok_ayir('gokK')
    if ister('ay1'): cek('ay1')
    ay.data.energy = .5
    if ister('ay0'): cek('ay0')

def isikli(ad, renk, guc):
    m = bpy.data.materials.new(ad); t, n, l = dugum(m); c = n.new('ShaderNodeOutputMaterial'); e = n.new('ShaderNodeEmission'); e.inputs[0].default_value = renk; e.inputs[1].default_value = guc; l.new(e.outputs[0], c.inputs[0]); return m
def yuzey_malzeme(ad, renk, puruz=.8, gecir=0, parlak=.3):
    m = bpy.data.materials.new(ad); t, n, l = dugum(m); c = n.new('ShaderNodeOutputMaterial'); p = n.new('ShaderNodeBsdfPrincipled'); p.inputs['Base Color'].default_value = renk; p.inputs['Roughness'].default_value = puruz; p.inputs['Specular IOR Level'].default_value = parlak
    if gecir:
        tr = n.new('ShaderNodeBsdfTranslucent'); tr.inputs[0].default_value = renk; mx = n.new('ShaderNodeMixShader'); mx.inputs[0].default_value = gecir; l.new(p.outputs[0], mx.inputs[1]); l.new(tr.outputs[0], mx.inputs[2]); l.new(mx.outputs[0], c.inputs[0])
    else: l.new(p.outputs[0], c.inputs[0])
    return m
def kutular(ad, l, mat):
    """l: (x0, x1, y0, y1, z0, z1) kutuları"""
    v, f = [], []
    for x0, x1, y0, y1, z0, z1 in l:
        b = len(v); v += [(x, y, z) for x in (x0, x1) for y in (y0, y1) for z in (z0, z1)]; f += [(b + i, b + j, b + k, b + m) for i, j, k, m in ((0, 1, 3, 2), (4, 6, 7, 5), (0, 4, 5, 1), (2, 3, 7, 6), (1, 5, 7, 3), (0, 2, 6, 4))]
    return ag_yap(ad, v, f, mat, False)
def isiklar(yuzey, adet, tohum, az, cok, mat, r=.42, obek=70):
    """Yamaçlara tek tük pencere ışığı serper"""
    _, X, Y, Z = yuzey; g = np.random.default_rng(tohum); mrk = g.uniform(-EN / 2, EN / 2, max(1, adet // 5)); l = []
    while len(l) < adet:
        x = g.choice(mrk) + g.normal(0, obek / 4); i = int(np.clip((x - X[0, 0]) / (X[1, 0] - X[0, 0]), 0, X.shape[0] - 1)); on = np.argwhere((Z[i, :-1] > az) & (Z[i, :-1] < cok) & (Z[i, 1:] > Z[i, :-1])).ravel()
        if len(on) == 0: mrk[g.integers(len(mrk))] = g.uniform(-EN / 2, EN / 2); continue
        j = g.choice(on[:max(1, len(on) // 2)]); k = r * g.uniform(.7, 1.15); l.append((x - k, x + k, Y[i, j] - 1.2, Y[i, j] - .6, Z[i, j] + .3, Z[i, j] + .3 + 2 * k))
    return kutular('isik', l, mat)

# ---------- FIRTINA: bulutlar, uzak tepeler ----------
YILDIRIM = (-930, -330, 330, 930)
def simsek(x, z0, z1, tohum):
    """Çatallı yol: her adımda sapar, arada kollar ayrılır. Dönen: (noktalar, kalınlık) listesi"""
    r = np.random.default_rng(tohum); l = []
    def kol(p, son, kalin, der):
        n = max(5, int(abs(son[1] - p[1]) / 1.5)); q = np.linspace(p, son, n); s = np.zeros(n)
        for o in (1, 2, 4, 8, 16):
            m = r.normal(0, 1, o + 2); s += np.interp(np.linspace(0, o + 1, n), np.arange(o + 2), m) * 5.2 / o ** .85 * (abs(son[1] - p[1]) / 45) ** .6
        s -= np.linspace(s[0], s[-1], n) * (1 if der else .7); q[:, 0] += s; l.append((q, kalin * np.linspace(1, .55 if der == 0 else .12, n)))
        if der < 2:
            for _ in range(4 - der):
                i = r.integers(int(n * .12), int(n * .75)); yon = r.choice([-1, 1]); u = r.uniform(.25, .55) * abs(son[1] - p[1]); kol(q[i], np.array([q[i][0] + yon * u * r.uniform(.5, 1.1), q[i][1] - u]), kalin * .42, der + 1)
    kol(np.array([x, z1]), np.array([x + r.uniform(-7, 7), z0]), .46, 0); return l
def simsek_ag(l, y, mat):
    v, f = [], []
    for q, k in l:
        d = np.gradient(q, axis=0); d /= np.linalg.norm(d, axis=1, keepdims=True) + 1e-9; nr = np.stack([-d[:, 1], d[:, 0]], 1) * k[:, None] * .5; b = len(v)
        for a, c in zip(q - nr, q + nr): v += [(a[0], y, a[1]), (c[0], y, c[1])]
        f += [(b + 2 * i, b + 2 * i + 1, b + 2 * i + 3, b + 2 * i + 2) for i in range(len(q) - 1)]
    return ag_yap('simsek', v, f, mat, False)
def ova(ad, l):
    """Uzaklaştıkça pusun rengine karışan düzlük. l: (uzaklık, renk) basamakları"""
    m = bpy.data.materials.new(ad); t, n, k = dugum(m); c = n.new('ShaderNodeOutputMaterial'); e = n.new('ShaderNodeEmission'); g = n.new('ShaderNodeNewGeometry'); s = n.new('ShaderNodeSeparateXYZ'); mr = n.new('ShaderNodeMapRange'); r = n.new('ShaderNodeValToRGB'); y0, y1 = l[0][0], l[-1][0]
    mr.inputs['From Min'].default_value = y0; mr.inputs['From Max'].default_value = y1; q = r.color_ramp.elements
    while len(q) < len(l): q.new(.5)
    for i, (y, h) in enumerate(l): q[i].position = (y - y0) / (y1 - y0); q[i].color = onaltilik(h)
    k.new(g.outputs['Position'], s.inputs[0]); k.new(s.outputs['Y'], mr.inputs['Value']); k.new(mr.outputs[0], r.inputs[0]); k.new(r.outputs[0], e.inputs[0]); k.new(e.outputs[0], c.inputs[0])
    return ag_yap(ad, [(-EN, y0, 0), (EN, y0, 0), (EN, y1, 3), (-EN, y1, 3)], [(0, 1, 2, 3)], m, False)
def firtina():
    """Yalnız yeryüzü ve şimşek yolu; gökyüzünü bulut.py boyar"""
    kamera(9); ortam((.20, .25, .34, 1), .30); ayarla(saydam=True)
    dag('uzak', 170, 120, 27, 150, 71, dag_malzeme('u', (.020, .024, .030, 1), onaltilik('#2a3440'), -6, 24, .06, .98), .9, lambda x: .30 + .70 * dalgali(x, (.3, 330, .9), (.22, 170, 3.0)))
    om = dag_malzeme('o', (.008, .010, .013, 1), onaltilik('#121820'), -4, 11, .0, .7); o = dag('on', 20, 80, 18, 95, 83, om, .8, lambda x: .15 + .85 * dalgali(x, (.36, 280, 5.0), (.2, 110, 2.2))); camlar(o, 5200, 3, om, .2, 13, (2.4, 5.0)); ag_yap('yer', [(-EN, -900, 0), (EN, -900, 0), (EN, 30, 0), (-EN, 30, 0)], [(0, 1, 2, 3)], om, False)
    ova('yer2', ((25, '#0f151d'), (150, '#27303c'), (330, '#46556a'))); gunes((-.75, .30, -.42), 2.6, (.62, .74, .95), 12)
    if ister('tepe'): cek('tepe')
    # şimşeğin kendisi: öndeki tepeler onu örter
    bm = isikli('b', (.70, .80, 1, 1), 1)
    for ob in bpy.data.objects: ob.is_holdout = ob.type == 'MESH'
    for i, x in enumerate(YILDIRIM): simsek_ag(simsek(x, -4, 66, (52, 47, 61, 43)[i]), 425, bm)
    s = bpy.context.scene; s.cycles.use_denoising = False; s.cycles.samples = 64
    if ister('simsek'): cek('simsek')

# ---------- SON SEFER: viyadük, pus, gece treni ----------
def viyaduk(y, ust, adim, mat, alt=-30, kemer=9.5, ayak=3.6, derin=5):
    x = np.arange(-EN / 2 - 60, EN / 2 + 60, .25); u = (x / adim) % 1 * adim; yari = (adim - ayak) / 2; o = np.abs(u - adim / 2); ac = o < yari
    z = np.where(ac, ust - 3.0 - kemer * (1 - np.sqrt(np.clip(1 - (o / yari) ** 2, 0, 1))), alt); z = np.where(ac & (o > yari - .3), alt, z); n = len(x)
    v = np.concatenate([np.stack([x, np.full(n, yy), zz], 1) for yy, zz in ((y, np.full(n, ust)), (y, z), (y + derin, z), (y + derin, np.full(n, ust)))]); i = np.arange(n - 1); f = np.vstack([np.stack([k * n + i, k * n + i + 1, (k + 1) * n + i + 1, (k + 1) * n + i], 1) for k in range(3)] + [np.stack([3 * n + i, 3 * n + i + 1, i + 1, i], 1)])
    ag_yap('viyaduk', v, f, mat, False); kutular('korkuluk', [(-EN / 2 - 60, EN / 2 + 60, y - .5, y, ust - .9, ust + .25)], mat)
def sefer():
    global GOK_Z0, GOK_BOY
    kamera(8); GOK_Z0 = -GOK_Y * math.tan(EGIM); GOK_BOY = 66; ortam((.17, .22, .32, 1), .26); ayarla()
    gok(onaltilik('#070a10'), onaltilik('#3d4b5e'))
    dag('uzak', 330, 130, 36, 135, 131, dag_malzeme('u', (.055, .066, .085, 1), onaltilik('#36455a'), -2, 36, .12, 1, kar=15), .9, lambda x: .45 + .55 * dalgali(x, (.3, 290, 1.4), (.25, 163, 4.0)), 8)
    om = dag_malzeme('o', (.030, .037, .050, 1), onaltilik('#28364a'), 2, 24, .04, .92); o = dag('orta', 170, 120, 34, 100, 147, om, .8, lambda x: .20 + .80 * dalgali(x, (.36, 270, 3.9), (.2, 131, 1.0)) ** 1.2, 8); camlar(o, 5200, 7, om, 5, 20, (2.4, 4.4)); isiklar(o, 46, 4, 4, 15, isikli('p', (1, .56, .20, 1), 1.5))
    viyaduk(70, 23, 27, dag_malzeme('v', (.052, .060, .074, 1), onaltilik('#223044'), 1, 21, .0, .93)); ag_yap('sis', [(-EN, 30, 0), (EN, 30, 0), (EN, 420, 4), (-EN, 420, 4)], [(0, 1, 2, 3)], isikli('ss', onaltilik('#1d2838'), 1), False)
    ay = gunes((.55, -.50, -.46), 5.0, (.72, .82, 1.0), 3); gunes((-.4, .6, -.55), .22, (.5, .65, 1.0), 25)
    nm = dag_malzeme('n', (.012, .015, .020, 1), onaltilik('#141d29'), -2, 15, .0, .72); y = dag('yakin', 8, 50, 26, 64, 163, nm, .6, lambda x: .03 + .97 * dalgali(x, (.45, 250, 1.8), (.25, 103, 5.2)) ** 2); c = camlar(y, 3200, 13, nm, .3, 15, (3.2, 6.2)); yl = isiklar(y, 12, 21, 1, 9, isikli('p2', (1, .58, .22, 1), 1.6), .5)
    yer = ag_yap('yer', [(-EN, -900, -.5), (EN, -900, -.5), (EN, 40, -.5), (-EN, 40, -.5)], [(0, 1, 2, 3)], nm, False); on = [y[0], c, yl, yer]
    for q in on: q.visible_camera = False
    gok_ayir('gokS')
    for q in on: q.visible_camera = False
    if ister('arka'): cek('arka')
    for ob in bpy.data.objects:
        if ob.type == 'MESH': ob.visible_camera = ob in on
    bpy.context.scene.render.film_transparent = True
    if ister('on'): cek('on')

def tren():
    """Gece treni: lokomotif ve beş vagon, yandan. 200 x 14 birim"""
    kamera(3, 200, 14, 100, radians(2)); ortam((.2, .26, .36, 1), .35); ayarla(200, 14, True, False); gunes((.55, .30, -.6), 1.4, (.72, .82, 1.0), 6)
    gv = yuzey_malzeme('g', (.030, .036, .050, 1), .35, parlak=.6); cat = yuzey_malzeme('c', (.055, .062, .078, 1), .5); alt = yuzey_malzeme('a', (.006, .007, .009, 1), .9); cam = isikli('w', (1, .62, .27, 1), 1.25); far = isikli('f', (1, .86, .62, 1), 3)
    G, C, A, W = [], [], [], []; x = 12
    for i in range(6):
        L = 30; G.append((x, x + L, 0, 3, 1.0, 5.0)); C.append((x + .5, x + L - .5, .25, 2.75, 5.0, 5.7)); A.append((x + 1.5, x + L - 1.5, .4, 2.6, .35, 1.0)); A.append((x + L, x + L + 1, .7, 2.3, 1.3, 4.4)); A += [(x + k, x + k + 1.7, -.1, .2, 0, 1.2) for k in (2.5, 5, L - 6.7, L - 4.2)]
        if i < 5:
            k = 2.2
            while k < L - 3: W.append((x + k, x + k + 1.75, -.12, -.02, 2.7, 4.15)); k += 2.55
        else: W += [(x + 3, x + 4.6, -.12, -.02, 2.9, 4.1), (x + 24.5, x + 26.6, -.12, -.02, 3.1, 4.4)]
        x += L + 1
    kutular('g', G, gv); kutular('c', C, cat); kutular('a', A, alt); kutular('w', W, cam); kutular('f', [(x - 1.1, x - .85, -.2, .5, 1.7, 2.3)], far); cek('tren')

# ---------- SAKURA: dal, çiçekler, uzakta korular ----------
def cicek_ag(yer, yon, boy, r, mat_t, mat_o, ad, acik=1.0):
    """Beş taç yapraklı çiçekler, tek ağda. Her yaprak 3x3 nokta, ucu çentikli"""
    u = np.array([-1, 0, 1]); w = np.array([0, .55, 1.0]); L, F, O, OF = [], [], [], []; kare = np.array([(i * 3 + j, i * 3 + j + 1, i * 3 + j + 4, i * 3 + j + 3) for i in range(2) for j in range(2)])
    for p, d, b in zip(yer, yon, boy):
        d = d / np.linalg.norm(d); t = np.cross(d, (0, 0, 1) if abs(d[2]) < .9 else (1, 0, 0)); t /= np.linalg.norm(t); s = np.cross(d, t); f0 = r.uniform(0, 2 * pi)
        for k in range(5):
            a = f0 + 2 * pi * k / 5 + r.normal(0, .07); e = t * cos(a) + s * sin(a); n = np.cross(d, e); kv = r.uniform(.10, .34) * acik; g = []
            for j, q in enumerate(w):
                gen = (.10, .36, .27)[j] * b
                for i in u: g.append(p + e * b * (.52 * q - (.05 if j == 2 and i == 0 else 0)) + n * gen * i + d * b * (kv * q * q + .05 * i * i * q))
            F.append(kare + 9 * len(L)); L.append(np.array(g))
        c = p + d * b * .06; m = 6; b0 = len(O); O += [c + d * b * .10] + [c + (t * cos(2 * pi * i / m) + s * sin(2 * pi * i / m)) * b * .085 for i in range(m)]; OF += [(b0, b0 + 1 + i, b0 + 1 + (i + 1) % m) for i in range(m)]
    a = ag_yap(ad, np.vstack(L), np.vstack(F), mat_t); a.modifiers.new('s', 'SUBSURF').render_levels = 2; ag_yap(ad + 'o', O, OF, mat_o)
def dal_ciz(bas, yon, uz, kalin, r, der=0):
    """Kıvrıla kıvrıla ilerleyen dal; (noktalar, yarıçaplar) ve çiçek uçlarını biriktirir"""
    n = max(5, int(uz / 3)); p = [np.array(bas, float)]; d = np.array(yon, float); d /= np.linalg.norm(d)
    for i in range(n):
        d = d + r.normal(0, .13, 3) * (1, .5, .9) + np.array((.02, 0, .022 if der else -.006)); d /= np.linalg.norm(d); p.append(p[-1] + d * uz / n)
    p = np.array(p); k = kalin * np.linspace(1, .32, n + 1) * (1 + r.normal(0, .06, n + 1)); DALLAR.append((p, k)); 
    if der < 3:
        for _ in range((7, 4, 3)[der]):
            i = r.integers(int(n * (.16 if der == 0 else .3)), n); yo = p[min(i + 1, n)] - p[i]; ya = np.array((yo[0] * .9, r.normal(0, .4) * uz / n, r.choice([-1, 1], p=(.60, .40)) * uz / n * r.uniform(.22, .55))); dal_ciz(p[i], ya, uz * r.uniform(.26, .46), k[i] * .58, r, der + 1)
    for i in range(1, n + 1):
        if der >= 1 and r.random() < (.0, .22, .50, .72)[der]: UCLAR.append((p[i], k[i]))
def boru(l, mat, m=10):
    v, f = [], []; b = 0
    for p, k in l:
        d = np.gradient(p, axis=0); d /= np.linalg.norm(d, axis=1, keepdims=True); t = np.cross(d, (0, 1, 0)); t /= np.linalg.norm(t, axis=1, keepdims=True); s = np.cross(d, t); n = len(p); a = 2 * pi * np.arange(m) / m
        v.append((p[:, None] + (t[:, None] * np.cos(a)[None, :, None] + s[:, None] * np.sin(a)[None, :, None]) * k[:, None, None]).reshape(-1, 3)); i, j = np.meshgrid(np.arange(n - 1), np.arange(m), indexing='ij'); i, j = i.ravel(), j.ravel(); f.append(np.stack([b + i * m + j, b + i * m + (j + 1) % m, b + (i + 1) * m + (j + 1) % m, b + (i + 1) * m + j], 1)); b += n * m
    return ag_yap('dal', np.vstack(v), np.vstack(f), mat)
PEMBE = onaltilik('#f6cdd9')
def dal():
    """Soldan uzanan çiçekli dal. 330 x 110 birim; çubuğun üst kenarı alttan 78 birimde"""
    global DALLAR, UCLAR
    for ad, tohum, bas, yon, uz, kalin, x, en in (('dal1', 6, (-14, 0, 60), (1, 0, -.02), 250, 3.1, 155, 330), ('dal2', 15, (-10, 0, 74), (1, 0, -.20), 130, 2.0, 90, 200)):
        if not ister(ad): continue
        temiz(); DALLAR, UCLAR = [], []; r = np.random.default_rng(tohum); dal_ciz(bas, yon, uz, kalin, r)
        k = kamera(0, en, 110, x, 0); ortam((.42, .34, .46, 1), .30); ayarla(en, 110, True, True); kabuk = yuzey_malzeme('k', (.030, .020, .022, 1), .75); boru(DALLAR, kabuk)
        yer, yon2, boy = [], [], []
        for p, w in UCLAR:
            for _ in range(r.integers(1, 4)): e = r.normal(0, 1, 3) * (1, .8, 1); e /= np.linalg.norm(e); e[1] -= .55; yer.append(p + e * (w + r.uniform(1.0, 3.6))); yon2.append(e + (0, -.5, 0)); boy.append(r.uniform(5.2, 8.0))
        print('PARCA', ad, 'dal', len(DALLAR), 'cicek', len(yer)); yer, yon2, boy = map(np.array, (yer, yon2, boy)); ayr = r.random(len(yer)) < .22
        cicek_ag(yer[~ayr], yon2[~ayr], boy[~ayr], r, yuzey_malzeme('t', PEMBE, .6, .42), yuzey_malzeme('o', onaltilik('#8e3350'), .7), 'cicek'); cicek_ag(yer[ayr], yon2[ayr], boy[ayr] * .62, r, yuzey_malzeme('t2', onaltilik('#d58ba4'), .6, .4), yuzey_malzeme('o2', onaltilik('#6e2540'), .7), 'gonca', 3.2)
        gunes((-.45, .55, -.70), 2.9, (.96, .92, 1.0), 8); gunes((.7, -.45, .1), .8, (1, .62, .72), 20); cek(ad)
def yaprak():
    """Havada dönen taç yaprağı: üç biçim, 48'er kare, 16 x 16 birim"""
    temiz(); r = np.random.default_rng(3); kamera(8, 16, 16, 0, 0); ortam((.5, .42, .52, 1), .42); ayarla(16, 16, True, False); gunes((-.5, .45, -.75), 1.7, (.9, .88, 1), 8); gunes((.6, .5, .3), .5, (1, .66, .75), 20)
    m = yuzey_malzeme('t', onaltilik('#eebccb'), .55, .40); n = 13; u, v = np.meshgrid(np.linspace(-1, 1, n), np.linspace(0, 1, n), indexing='ij'); l = []
    for b in range(3):
        gen = (.46, .40, .52)[b] * np.sin(np.clip(v, .02, 1) ** .72 * pi * .80 + .10) ** .8; x = u * gen; y = v - .10 * np.exp(-(u / .22) ** 2) * (v > .8) * (v - .8) / .2 - .5; z = (.22, .34, .14)[b] * (u * u * .7 + (v - .35) ** 2 * (1.1, .6, 1.6)[b]) - .05 + .05 * np.sin(5 * v + b) * u
        o = ag_yap('y%d' % b, np.stack([x, z, y], -1).reshape(-1, 3) * 8.6, izgara(n, n), m); o.location.z = 0; o.modifiers.new('s', 'SUBSURF').render_levels = 2; o.hide_render = True; l.append(o)
    for b, o in enumerate(l):
        o.hide_render = False; kr = []; s = bpy.context.scene
        for k in range(48):
            a = 2 * pi * k / 48; o.rotation_mode = 'XYZ'; o.rotation_euler = ((a, .5 * sin(a), .7 * sin(a + .6)), (.7 * sin(a), .4 * cos(a), a), (a, .9 * sin(2 * a) * .4, a))[b]; s.render.filepath = YOL + '/_.exr'; bpy.ops.render.render(write_still=True); i = bpy.data.images.load(s.render.filepath); w, h = i.size; p = np.empty(w * h * 4, np.float32); i.pixels.foreach_get(p); kr.append(p.reshape(h, w, 4)[::-1].copy()); bpy.data.images.remove(i)
        np.save(YOL + '/yaprak%d.npy' % b, np.stack(kr)); print('PARCA yaprak', b, np.stack(kr).shape, flush=True); o.hide_render = True
def koru(y0, yuk, adet, tohum, mat, zemin=0, boy=(9, 15)):
    """Uzaktaki kiraz ağaçları: küçük yaprak öbeklerinden taçlar"""
    r = np.random.default_rng(tohum); L = []
    # ağaçlar eşit aralıkla değil öbek öbek durur; öbeğin ortası gür, kenarı seyrek ve küçüktür
    dg = np.arange(-EN / 2 - 60, EN / 2 + 160, 74.); dy = r.random(len(dg)); x = r.uniform(-EN / 2 - 20, EN / 2 + 20, adet * 14); g = np.clip((np.interp(x, dg, dy) - .46) / .54, 0, 1); s = r.random(len(x)) < g ** 1.3; x, g = x[s][:adet], g[s][:adet]; sr = np.argsort(x)
    for q, gu in zip(x[sr], g[sr]):
        h = r.uniform(*boy) * (.72 + .5 * gu); m = r.integers(5, 9); mr = np.stack([r.normal(0, h * .42, m), r.normal(0, h * .3, m), h * (.62 + .30 * r.random(m))], 1); yc = h * r.uniform(.20, .34, m); k = 1500; i = r.integers(0, m, k); d = r.normal(0, 1, (k, 3)); d /= np.linalg.norm(d, axis=1, keepdims=True); L.append(np.array((q, y0 + r.uniform(0, 26), zemin + yuk(q))) + mr[i] + d * yc[i][:, None] * r.uniform(.72, 1.04, (k, 1)) * (1, 1, .8))
    c = np.vstack(L); n = len(c); e1 = r.normal(0, 1, (n, 3)); e1 /= np.linalg.norm(e1, axis=1, keepdims=True); e2 = np.cross(e1, r.normal(0, 1, (n, 3))); e2 /= np.linalg.norm(e2, axis=1, keepdims=True); s = r.uniform(.28, .55, (n, 1)); v = np.stack([c - e1 * s - e2 * s, c + e1 * s - e2 * s, c + e1 * s + e2 * s, c - e1 * s + e2 * s], 1).reshape(-1, 3); return ag_yap('koru', v, np.arange(4 * n).reshape(-1, 4), mat, False)
def pagoda(x, y, z, b, mat):
    v, f = [], []; h = 0
    for i in range(5):
        w = b * (1 - .115 * i); g = w * .56; k = b * .50; kt = [(g, h), (g, h + k * .55), (w, h + k * .50), (w * 1.04, h + k * .60), (g * .80, h + k)]
        for q0, q1 in zip(kt, kt[1:]):
            c = len(v); v += [(x + sx * q[0], y + sy * q[0], z + q[1]) for q in (q0, q1) for sx, sy in ((-1, -1), (1, -1), (1, 1), (-1, 1))]; f += [(c + j, c + (j + 1) % 4, c + 4 + (j + 1) % 4, c + 4 + j) for j in range(4)]
        h += k
    ag_yap('pagoda', v, f, mat, False); kutular('alem', [(x - .22, x + .22, y - .2, y + .2, z + h - .5, z + h + b * .62)], mat)
def sakura():
    global GOK_Z0, GOK_BOY
    kamera(15); GOK_Z0 = -GOK_Y * math.tan(EGIM); GOK_BOY = 62; ortam((.34, .26, .36, 1), .42); ayarla(); gok(onaltilik('#0b070d'), onaltilik('#4d3548'))
    dag('uzak', 330, 130, 33, 170, 211, dag_malzeme('u', (.060, .046, .062, 1), onaltilik('#402b3c'), -2, 34, .22, 1), 1.0, lambda x: .40 + .60 * dalgali(x, (.3, 310, 2.2), (.25, 171, .4)))
    om = dag_malzeme('o', (.030, .021, .030, 1), onaltilik('#2f1f2f'), -2, 24, .08, 1); o = dag('orta', 160, 110, 24, 120, 223, om, .8, lambda x: .25 + .75 * dalgali(x, (.36, 260, 1.1), (.2, 137, 4.6))); camlar(o, 3000, 31, om, 3, 16, (2.2, 4.0)); _, X, Y, Z = o
    for px, b in ((-905, 7.6), (842, 8.6), (-352, 6.4)): i = int((px - X[0, 0]) / (X[1, 0] - X[0, 0])); j = int(np.argmax(Z[i])); pagoda(px, Y[i, j], Z[i, j] - 1.5, b, om)
    isiklar(o, 22, 6, 2, 10, isikli('p', (1, .50, .26, 1), 1.1), .4)
    yk = lambda q: 3.2 * dalgali(np.float64(q), (.4, 190, .3), (.2, 77, 2.0)); koru(70, lambda q: 1.5, 84, 5, dag_malzeme('k1', (.62, .33, .43, 1), onaltilik('#4a3145'), -2, 17, .30, .85), 0, (7, 11)); km = dag_malzeme('k2', (.70, .36, .47, 1), onaltilik('#2a1826'), -3, 8, .0, .75); koru(8, lambda q: -2 + yk(q), 56, 8, km, 0, (8, 13)); kum = dag_malzeme('ky', (.020, .014, .019, 1), onaltilik('#1c1019'), -2, 6, .1, .6); dag('kiyi', 2, 60, 5.5, 70, 61, kum, .8, lambda x: .35 + .65 * dalgali(x, (.4, 190, .3), (.2, 77, 2.0))); ag_yap('sis', [(-EN, 60, 0), (EN, 60, 0), (EN, 330, 4), (-EN, 330, 4)], [(0, 1, 2, 3)], isikli('ss', onaltilik('#372334'), 1), False); su((.006, .004, .006, 1), .08, .10, arka=20, olcek=.05)
    gunes((-.62, .30, -.60), 4.6, (.96, .84, .96), 4); gunes((.5, .55, -.35), 1.1, (1, .70, .80), 20); gunes((.5, .6, -.5), .25, (1, .66, .8), 25)
    if ister('zemin'): cek('zemin')

def ay():
    """Dolunay: 20 x 20 birim, içinde 14 birimlik küre"""
    kamera(10, 20, 20, 0, 0); ortam((0, 0, 0, 1), 0); ayarla(20, 20, True, False); m = bpy.data.materials.new('ay'); t, n, l = dugum(m); c = n.new('ShaderNodeOutputMaterial'); d = n.new('ShaderNodeEmission'); g = n.new('ShaderNodeTexCoord'); a1 = n.new('ShaderNodeTexNoise'); a1.inputs['Scale'].default_value = .21; a1.inputs['Detail'].default_value = 6; a1.inputs['Roughness'].default_value = .60; a1.inputs['Distortion'].default_value = .3; r = n.new('ShaderNodeValToRGB'); r.color_ramp.elements[0].position = .38; r.color_ramp.elements[1].position = .60; r.color_ramp.elements[0].color = onaltilik('#8f97a6'); r.color_ramp.elements[1].color = onaltilik('#f1f3f6')
    l.new(g.outputs['Object'], a1.inputs['Vector']); l.new(a1.outputs[0], r.inputs[0]); l.new(r.outputs[0], d.inputs[0]); l.new(d.outputs[0], c.inputs[0]); bpy.ops.mesh.primitive_uv_sphere_add(segments=96, ring_count=48, radius=7, location=(0, 0, 0)); bpy.context.object.data.materials.append(m); cek('ay')

SAHNELER = dict(kiyi=kiyi, firtina=firtina, sefer=sefer, tren=tren, sakura=sakura, dal=dal, yaprak=yaprak, ay=ay)
if __name__ == '__main__':
    temiz(); SAHNELER[SAHNE]()
