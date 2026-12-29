# Her klipte maskotun kareden taşıp taşmadığını noktalardan ölçer. blender -b -P olcu.py -- maskot hareket.json cikti.json adim klip,klip
import sys, os, json, time, numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import canli, model
from kalip import *
a = sys.argv[sys.argv.index('--') + 1:]; H = json.load(open(a[1])); sahne(3, 1); C = canli.MASKOT[a[0]]; C.SEYREK = .06; f = C(); cam = bpy.context.scene.camera; o = {}
from bpy_extras.object_utils import world_to_camera_view as wc
import mathutils
kadraj(0, 0); bpy.context.view_layer.update(); r = bpy.context.scene.render; M = cam.matrix_world.inverted(); sc = cam.data.ortho_scale if cam.data.type == 'ORTHO' else 0; print('KLIP kamera', cam.data.type, sc, r.resolution_x, r.resolution_y, flush=True)
M = np.array(M); en, boy_ = r.resolution_x / 3, r.resolution_y / 3; b0 = None
def izdus(v):
    q = v @ M[:3, :3].T + M[:3, 3]
    if cam.data.type == 'ORTHO': return q[:, 0], q[:, 1]
    return q[:, 0] / -q[:, 2], q[:, 1] / -q[:, 2]
for ad in (a[4].split(',') if len(a) > 4 else H):
    kk = H[ad]['kare']; B = [9e9, -9e9, 9e9, -9e9]; kim = ['', '', '', '']
    for i in range(0, len(kk), int(a[3])):
        f.poz({**kk[i], 't': i / 60})
        for n, x in f.o.items():
            if x.hide_render or n not in f.govdem or x.type != 'MESH' or len(x.data.vertices) == 0: continue
            v = np.empty(len(x.data.vertices) * 3, np.float32); x.data.vertices.foreach_get('co', v); X, Y = izdus(v.reshape(-1, 3))
            for j, (d, e) in enumerate(((X.min(), 0), (X.max(), 1), (Y.min(), 0), (Y.max(), 1))):
                if (d < B[j]) if j % 2 == 0 else (d > B[j]): B[j] = float(d); kim[j] = f'{n}@{i}'
    o[ad] = dict(b=[round(x / K if cam.data.type == 'ORTHO' else x, 4) for x in B], kim=kim, kadraj=H[ad].get('kadraj', (0, 0))); print('KLIP', ad, o[ad], flush=True)
json.dump(o, open(a[2], 'w'))
