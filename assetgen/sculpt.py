"""Sculpture procédurale par champs de distance + peinture façon figurine."""
import numpy as np, fast_simplification, xatlas, os
from PIL import Image
from scipy.spatial import cKDTree
from contextlib import contextmanager
from scipy.ndimage import map_coordinates, gaussian_filter, distance_transform_edt
from skimage.measure import marching_cubes
OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), '../game/assets/models'); os.makedirs(OUT, exist_ok=True)
_v = gaussian_filter(np.random.default_rng(1).standard_normal((64,)*3), 1., mode='wrap').astype('f4'); _v /= _v.std()
_seam = None
@contextmanager
def seamless(k=0, span=2.):
    """Bruit raccordable en x sur `span` mètres : bords communs à toutes les variantes `k`, milieu propre à chacune."""
    global _seam; o, _seam = _seam, (k, span)
    try: yield
    finally: _seam = o
def _noise(x, y, z, size):
    f = 2.5/size; b = np.broadcast_arrays(x*f+31, y*f+17, z*f+5)
    return map_coordinates(_v, [a.ravel() for a in b], order=1, mode='grid-wrap').reshape(b[0].shape)
def noise(x, y, z, size, sx=1):
    """`sx` : resserrement en x, à passer ici plutôt que dans `x` pour rester raccordable."""
    if _seam is None: return _noise(x*sx, y, z, size)
    k, L = _seam; a = 2*np.pi*x/L; r = L*sx/(2*np.pi); u, v, s = np.cos(a)*r, y-.8*z, np.sin(a)*r; n = _noise(u, v, s, size)
    if not k: return n
    w = .5+.5*np.cos(a); return (n*(1-w)+_noise(u+7.3*k, v+3.1*k, s, size)*w)/np.sqrt((1-w)**2+w*w)
def euler(rx=0, ry=0, rz=0):
    c, s = np.cos, np.sin
    X = np.array([[1,0,0],[0,c(rx),-s(rx)],[0,s(rx),c(rx)]]); Y = np.array([[c(ry),0,s(ry)],[0,1,0],[-s(ry),0,c(ry)]]); Z = np.array([[c(rz),-s(rz),0],[s(rz),c(rz),0],[0,0,1]])
    return Y@X@Z
def basis(z, up=(0,1,0)):
    z = np.array(z, float); z /= np.linalg.norm(z); x = np.cross(up, z); x /= np.linalg.norm(x); return np.stack([x, np.cross(z, x), z], 1)
def ik(a, b, l1, l2, pole):
    a, b, pole = map(lambda v: np.array(v, float), (a, b, pole)); d = b-a; L = np.linalg.norm(d); u = d/L; L = min(L, (l1+l2)*.999)
    t = (l1*l1-l2*l2+L*L)/(2*L); p = pole-u*pole.dot(u); p /= np.linalg.norm(p); return a+u*t+p*np.sqrt(max(l1*l1-t*t, 1e-5)), a+u*L, np.cross(u, p)
class Sculpt:
    def __init__(s, lo, hi, h):
        s.lo, s.h = np.array(lo, float), h; s.n = np.ceil((np.array(hi)-s.lo)/h).astype(int)+1
        s.D = np.full(s.n, 1., 'f4'); s.M = np.zeros(s.n, 'u1'); s.B = np.zeros(s.n, 'u1'); s.bone, s.joints = 0, []; s.R, s.t, s.mats, s.cut = np.eye(3), np.zeros(3), [], None
        s.parts, s.tris, s.gain, s.post, s.base = [], None, 1., None, None
    @contextmanager
    def at(s, p=(0,0,0), rx=0, ry=0, rz=0, R=None):
        o = s.R, s.t; s.t = s.R@np.array(p, float)+s.t; s.R = s.R@(euler(rx, ry, rz) if R is None else R); yield s; s.R, s.t = o
    def part(s, lo, hi, h, tris, gain=1., post=None):
        """Volume plus fin, cuit avec `s` : `tris` triangles par niveau, `gain` fois plus de texels au mètre."""
        q = Sculpt(lo, hi, h); q.mats, q.tris, q.gain, q.post = s.mats, tris, gain, post; s.parts.append(q); return q
    @contextmanager
    def layer(s, t):
        """Les formes posées dans ce bloc deviennent des pièces d'épaisseur `t` qui épousent la surface déjà sculptée."""
        s.base = s.D-np.float32(t)
        try: yield s
        finally: s.base = None
    def hit(s, p, d, off=0.):
        """Premier point de la surface en partant de `p` selon `d`, ressorti de `off`."""
        p, d = np.array(p, float), np.array(d, float)/np.linalg.norm(d); q = p+np.arange(0, .4, .001)[:,None]*d; i = np.argmax(s.smp(q@s.R.T+s.t) < 0); return q[i]-d*off
    def w(s, p): return s.R@np.array(p, float)+s.t
    def mid(s, m):
        if m not in s.mats: s.mats.append(m)
        return s.mats.index(m)
    def put(s, f, lo, hi, m, k=0, disp=None, sub=False, paint=False, mg=.05):
        lo, hi = np.array(lo, float), np.array(hi, float); c, e = (lo+hi)/2, (hi-lo)/2+mg
        wc, we = s.w(c), np.abs(s.R)@e; i0 = np.maximum(np.floor((wc-we-s.lo)/s.h), 0).astype(int); i1 = np.minimum(np.ceil((wc+we-s.lo)/s.h).astype(int)+1, s.n)
        if (i1 <= i0).any(): return
        sl = tuple(slice(a, b) for a, b in zip(i0, i1)); g = [(np.arange(a, b)*s.h+l-t).astype('f4') for a, b, l, t in zip(i0, i1, s.lo, s.t)]
        X, Y, Z = g[0][:,None,None], g[1][None,:,None], g[2][None,None,:]; R = s.R.astype('f4')
        x, y, z = (R[0,i]*X+R[1,i]*Y+R[2,i]*Z for i in range(3)); d = f(x, y, z)
        if disp: d = d+disp(x, y, z)
        if s.cut: d = np.maximum(d, -s.cut(X+s.t[0], Y+s.t[1], Z+s.t[2]))
        if s.base is not None: d = np.maximum(d, s.base[sl])
        D = s.D[sl]; mi = s.mid(m) if m else None
        if sub:
            q = -d > D; s.D[sl] = np.maximum(D, -d)+(np.maximum(k-np.abs(d+D), 0)**2/k*.25 if k else 0)
            if m: s.M[sl][q] = mi
            return
        if paint: s.M[sl][(d < 0)&(D > -.05)] = mi; return
        q = d < D
        if k: hh = np.maximum(k-np.abs(d-D), 0)/k; s.D[sl] = np.minimum(d, D)-hh*hh*k*.25
        else: s.D[sl] = np.minimum(d, D)
        s.M[sl][q] = mi; s.B[sl][q] = s.bone
    def box(s, c, e, m, r=.01, rot=None, **k):
        e = np.array(e, float); r = min(r, e.min()*.95)
        def f(x, y, z):
            q = [np.abs(a)-b+r for a, b in zip((x, y, z), e)]
            return np.sqrt(sum(np.maximum(a, 0)**2 for a in q))+np.minimum(np.maximum(np.maximum(q[0], q[1]), q[2]), 0)-r
        with s.at(c, *((0,0,0) if rot is None else rot)): s.put(f, -e, e, m, **k)
    def cap(s, a, b, r1, m, r2=None, **k):
        a, b = np.array(a, float), np.array(b, float); r2 = r1 if r2 is None else r2; d = b-a; l = d@d+1e-9; r = max(r1, r2)
        def f(x, y, z):
            x, y, z = x-a[0], y-a[1], z-a[2]; t = np.clip((x*d[0]+y*d[1]+z*d[2])/l, 0, 1)
            return np.sqrt((x-t*d[0])**2+(y-t*d[1])**2+(z-t*d[2])**2)-(r1+(r2-r1)*t)
        s.put(f, np.minimum(a, b)-r, np.maximum(a, b)+r, m, **k)
    def tube(s, ps, r, m, **k):
        for a, b in zip(ps, ps[1:]): s.cap(a, b, r, m, **k)
    def ell(s, c, e, m, rot=None, **k):
        e = np.array(e, float)
        def f(x, y, z):
            k0 = np.sqrt((x/e[0])**2+(y/e[1])**2+(z/e[2])**2); k1 = np.sqrt((x/e[0]**2)**2+(y/e[1]**2)**2+(z/e[2]**2)**2); return k0*(k0-1)/(k1+1e-6)
        with s.at(c, *((0,0,0) if rot is None else rot)): s.put(f, -e, e, m, **k)
    def cyl(s, a, b, r, m, r2=None, rd=.006, hole=0, sx=1, **k):
        a, b = np.array(a, float), np.array(b, float); L = np.linalg.norm(b-a)/2; r2 = r if r2 is None else r2; q = max(r, r2)
        def f(x, y, z):
            p = np.sqrt((x/sx)**2+y*y); w = p-(r+(r2-r)*(z/L*.5+.5))+rd
            if hole: w = np.maximum(w, hole-p+rd)
            v = np.abs(z)-L+rd; return np.sqrt(np.maximum(w, 0)**2+np.maximum(v, 0)**2)+np.minimum(np.maximum(w, v), 0)-rd
        z = (b-a)/L; up = (0,1,0) if abs(z[1]) < 1.9 else (0,0,1)
        with s.at((a+b)/2, R=basis(z, up)): s.put(f, (-q*max(sx,1), -q, -L), (q*max(sx,1), q, L), m, **k)
    def tor(s, c, R, r, m, ax=(0,1,0), **k):
        def f(x, y, z): return np.sqrt((np.sqrt(x*x+y*y)-R)**2+z*z)-r
        with s.at(c, R=basis(ax, (0,1,0) if abs(ax[1]) < .9 else (0,0,1))): s.put(f, (-R-r, -R-r, -r), (R+r, R+r, r), m, **k)
    def ext(s, poly, x0, x1, m, r=.012, **k):
        """Polygone (z,y) extrudé selon x."""
        P = np.array(poly, float); n = len(P)
        def f(x, y, z):
            d = np.full(np.broadcast(x, y, z).shape, 1e9, 'f4'); sg = np.ones_like(d)
            for i in range(n):
                a, b = P[i], P[i-1]; ex, ey = b-a; wx, wy = z-a[0], y-a[1]; t = np.clip((wx*ex+wy*ey)/(ex*ex+ey*ey), 0, 1)
                d = np.minimum(d, (wx-ex*t)**2+(wy-ey*t)**2); c1, c2, c3 = y >= a[1], y < b[1], ex*wy > ey*wx
                sg = np.where((c1&c2&c3)|(~c1&~c2&~c3), -sg, sg)
            d = np.sqrt(d)*sg+r; v = np.abs(x-(x0+x1)/2)-(x1-x0)/2+r
            return np.sqrt(np.maximum(d, 0)**2+np.maximum(v, 0)**2)+np.minimum(np.maximum(d, v), 0)-r
        s.put(f, (x0, P[:,1].min(), P[:,0].min()), (x1, P[:,1].max(), P[:,0].max()), m, **k)
    def smp(s, p): return map_coordinates(s.D, ((p-s.lo)/s.h).T, order=1, mode='nearest')
    def bake(s, name, pal, tris=(4000, 900, 220), size=1024, post=None, **k):
        L = [s, *s.parts]; C = [q.cloud(pal, near=[o for o in L if o is not q], post=q.post or post, **k) for q in L]; fit = lambda t: t if len(t) == len(tris) else (t[0], *t[1-len(tris):])
        *V, F, seen = zip(*C); export(name, *map(np.concatenate, V), F, s.joints, [fit(q.tris or tris) for q in L], size, [q.coarse for q in L], seen, [q.gain for q in L])
    def cloud(s, pal, wash=(.05,.10), mud=0, chips=0, zen=.22, post=None, clip=None, lap=0, near=()):
        """Surface dense peinte : sommets, normales, couleur, rugosité, masque d'équipe, os, faces, sommets hors des tranches de coupe."""
        D0 = s.D
        if clip:  # tranche nette sans fausse arête peinte : normales et occlusion viennent du volume complet ; `lap` : recouvrement entre voisins, en voxels
            g = np.ogrid[tuple(slice(0, k) for k in s.n)]; s.D = s.D.copy()
            for a, (lo, hi) in clip.items(): x = g[a]*s.h+s.lo[a]; s.D = np.maximum(s.D, np.maximum(lo-x, x-hi)-lap*s.h).astype('f4')
        for a in range(3):
            i = [slice(None)]*3
            for e in (0, -1): i[a] = e; s.D[tuple(i)] = np.maximum(s.D[tuple(i)], s.h*.5)
        v, F, _, _ = marching_cubes(s.D, 0.); p = (v*s.h+s.lo).astype('f4'); h = s.h
        s.D, D1 = D0, s.D; n = np.stack([s.smp(p+o)-s.smp(p-o) for o in np.eye(3)*h*1.1], 1); n /= np.linalg.norm(n, axis=1, keepdims=True)+1e-9; seen = s.smp(p) > -.5*h if clip else None
        q = np.clip(np.rint((p-n*h*.6-s.lo)/h).astype(int), 0, s.n-1); M = s.M[tuple(q.T)]
        C = np.array([[int(pal[m][0][i:i+2], 16)/255 for i in (1,3,5)] for m in s.mats])**2.2; ro = np.array([pal[m][1] for m in s.mats]); kind = np.array([pal[m][2] if len(pal[m]) > 2 else '' for m in s.mats])[M]
        c, rough = C[M], ro[M].copy(); x, y, z = p.T
        if (cm := kind == 'camo').any():
            a = noise(x, y*1.3, z, .75); a2 = noise(x+9, y*1.3, z+4, .8); pc = lambda k: np.array([int(pal[k][0][i:i+2], 16)/255 for i in (1,3,5)])**2.2
            st = lambda v, w=.05: (np.clip(v/w+.5, 0, 1)*cm)[:,None]; mx = lambda c, b, t: c+(b-c)*t
            c = mx(c, pc('camo2'), st(a-.35)); c = mx(c, pc('camol'), st(.07-np.abs(a-.35))); c = mx(c, pc('camo3'), st(a2-.75)); c = mx(c, pc('camol'), st(.07-np.abs(a2-.75)))
        ao = np.prod([np.clip(o.smp(p+n*wash[0])/wash[0], 0, 1)*.55+np.clip(o.smp(p+n*wash[1])/wash[1], 0, 1)*.45 for o in (s, *near)], 0)
        e = np.clip(1+s.smp(p-n*wash[0]*.45)/(wash[0]*.45), 0, 1); e = np.clip((e-.42)*2.1, 0, 1)
        c = c*(1+.10*noise(x, y, z, .12)+.07*noise(x, y, z, .03))[:,None].clip(.6, 1.5)*(1-zen*.55+zen*n[:,1:2])
        c = c*(np.array([.17,.12,.09])+(1-np.array([.17,.12,.09]))*ao[:,None]**1.7)
        hi = np.where(kind == 'skin', .15, .36)*e; c = c+(np.minimum(c*1.9+.035, 1)-c)*hi[:,None]
        if chips:
            ch = np.isin(kind, ['camo', 'paint'])*np.clip((e+.3*noise(x, y, z, .06)+.25*noise(x, y, z, .3)-1.12)*5, 0, 1); c = c+(np.array([.12,.105,.095])-c)*ch[:,None]; rough = rough+(.35-rough)*ch
            st = np.isin(kind, ['camo', 'paint'])*np.clip(noise(x*3.2, y*.35, z*3.2, .2)-1.1, 0, 1)*(np.abs(n[:,1]) < .5)*.5; c = c*(1-st[:,None])+np.array([.12,.05,.02])*st[:,None]
        if mud:
            k = np.clip((mud-y)/mud*1.6+.4*noise(x, y, z, .13)-.12, 0, 1)*.88; c = c*(1-k[:,None])+np.array([.155,.095,.052])*(1+.25*noise(x, y, z, .05))[:,None]*k[:,None]; rough = rough*(1-k)+.95*k
        if post: c, rough = post(p, n, c, rough, kind)
        s.D = D1; mask = np.array([pal[m][3] if len(pal[m]) > 3 else 0. for m in s.mats])[M]; return p, n, c, rough, mask, s.B[tuple(q.T)], F, np.ones(len(p), bool) if seen is None else seen
    def coarse(s, f):
        """Enveloppe grossière (fusionne les pièces disjointes) pour les niveaux lointains."""
        m = [-(-k//f)*f for k in s.n]; o = np.zeros(m, bool); o[:s.n[0],:s.n[1],:s.n[2]] = s.D < 0; o = np.pad(o.reshape(m[0]//f, f, m[1]//f, f, m[2]//f, f).any((1,3,5)).astype('f4'), 1); v, F, _, _ = marching_cubes(gaussian_filter(o, .55), .45); return ((v-1+.5)*s.h*f-s.h*.5+s.lo).astype('f4'), F[:,::-1].astype('i4')
def skin(p, bone, joints):
    """Deux os par sommet ; fondu autour de chaque articulation (parent, enfant, position, _, rayon)."""
    b0, b1, w = bone.astype(int).copy(), bone.astype(int).copy(), np.ones(len(p))
    for a, b, j, d, r, *flat in joints:
        near = ((p-np.array(j))**2).sum(1) < (2.1*r)**2; A, B = near&(bone == a), near&(bone == b)
        if not A.any() or not B.any(): continue
        if flat: m = A|B; t = np.clip((p[m]-np.array(j))@np.array(d)/(2*r)+.5, 0, 1); b0[m], b1[m], w[m] = a, b, 1-t*t*(3-2*t); continue  # membre : fondu selon l'axe `d`
        # poids 1/2 au contact des deux pièces, puis décroissance : un flanc du torse ne suit plus le bras
        for m, o, s in ((A, B, 1), (B, A, 0)): t = .5*np.exp(-(cKDTree(p[o]).query(p[m])[0]/(r*.75))**2); b0[m], b1[m], w[m] = a, b, 1-t if s else t
    return b0, b1, w
def export(name, p, n, c, rough, mask, bone, F, joints=(), tris=((4000, 900, 220),), size=1024, coarse=(None,), seen=None, gain=(1.,)):
    """Niveaux de détail : chacun reçoit son atlas (albédo+masque, normale objet+rugosité) cuit depuis les points `seen` du volume dense (sans les tranches de coupe). `F`, `tris`, `coarse`, `seen` et `gain` : un élément par pièce. `tris` : le premier niveau est exact, les suivants sont enrichis de 70 %."""
    N = np.cumsum([0]+[len(k) for k in seen]); far = np.repeat(np.arange(len(F)), np.diff(N))[:,None]*np.array([9., 0, 0]); b0, b1, w = skin(p, bone, joints)  # pièces écartées pendant la cuisson : aucune ne peint sa voisine
    prev = [(p[a:b].astype('f4'), f.astype('i4')) for a, b, f in zip(N, N[1:], F)]; p = p+far; p, n, c, rough, mask, b0, b1, w = (a[np.concatenate(seen)] for a in (p, n, c, rough, mask, b0, b1, w)); tree = cKDTree(p); lods = []; srgb = np.clip(c, 0, 1)**(1/2.2)
    for l in range(len(tris[0])):
        sz = lod_size(size, l)
        for i, t in enumerate(tris):
            nt = t[l] if l == 0 else int(t[l]*1.7); q, f = reduce(prev[i], nt)
            for _ in range(3 if l == 0 else 0):  # une seule passe s'arrête parfois loin du compte
                if len(f) > nt*1.2: q, f = reduce((q, f), nt)
            if l and coarse[i] and len(f) > nt*1.35: q, f = reduce(coarse[i](2+l), nt)
            prev[i] = (q, f)
        o = np.cumsum([0]+[len(q) for q, _ in prev]); q = np.concatenate([q for q, _ in prev]); f = np.concatenate([f+a for (_, f), a in zip(prev, o)]); part = np.repeat(np.arange(len(prev)), np.diff(o))[:,None]
        g = q[f]; ar = np.linalg.norm(np.cross(g[:,1]-g[:,0], g[:,2]-g[:,0]), axis=1); f = f[ar > 1e-10]
        vm, f, uv = atlas((q*np.array(gain)[part]).astype('f4'), f, sz); part = part[vm]*np.array([9., 0, 0]); q = (q[vm]+part).astype('f4')
        k = tree.query(q)[1]; nn = n[tree.query(q, 6)[1]].mean(1); nn /= np.linalg.norm(nn, axis=1, keepdims=True)+1e-9
        if l:  # pièces minces : le plus proche échantillon peut être sur l'autre face, la géométrie tranche
            g = q[f]; t = np.cross(g[:,1]-g[:,0], g[:,2]-g[:,0]); gn = np.zeros_like(nn)
            for i in range(3): np.add.at(gn, f[:,i], t)
            gn /= np.linalg.norm(gn, axis=1, keepdims=True)+1e-12; nn = np.where(((gn*nn).sum(1) < .3)[:,None], gn, nn)
        lods.append((q-part, nn, uv, np.concatenate([srgb[k], mask[k,None]], 1), np.stack([b0[k], b1[k], np.rint(w[k]*255)], 1), f))
        bake_tex(name, str(l or ''), q, uv, f, tree, srgb, mask, n, rough, sz)
    write(name, lods, size); print(name, [len(l[5]) for l in lods], flush=True)
def lod_size(s, l): return s if l == 0 else min(s//2, 256 if s <= 1024 else 512) >> (l-1)
def reduce(m, n): return fast_simplification.simplify(*m, target_count=n, agg=5) if len(m[1]) > n else m
def atlas(q, f, size):
    a = xatlas.Atlas(); a.add_mesh(q, f.astype('u4')); po = xatlas.PackOptions(); po.resolution, po.padding, po.bilinear = size, 3, True; a.generate(pack_options=po); vm, idx, uv = a[0]; return vm, idx.astype('i4'), uv
def bake_tex(name, sfx, q, uv, f, tree, srgb, mask, n, rough, S):
    P = np.zeros((S, S, 3), 'f4'); Q = P.copy(); hit = np.zeros((S, S), bool); T = uv*S-.5
    for t in f:
        a, b, c = T[t]; x0, y0 = np.maximum(np.floor(np.minimum(np.minimum(a, b), c)).astype(int), 0); x1, y1 = np.minimum(np.ceil(np.maximum(np.maximum(a, b), c)).astype(int)+1, S); d = (b[0]-a[0])*(c[1]-a[1])-(b[1]-a[1])*(c[0]-a[0])
        if abs(d) < 1e-9 or x1 <= x0 or y1 <= y0: continue
        X, Y = np.meshgrid(np.arange(x0, x1), np.arange(y0, y1)); u = ((X-a[0])*(c[1]-a[1])-(Y-a[1])*(c[0]-a[0]))/d; v = ((b[0]-a[0])*(Y-a[1])-(b[1]-a[1])*(X-a[0]))/d; m = (u >= -.02)&(v >= -.02)&(u+v <= 1.02)
        e = np.cross(q[t[1]]-q[t[0]], q[t[2]]-q[t[0]]); Q[Y[m],X[m]] = e/(np.linalg.norm(e)+1e-12); P[Y[m],X[m]] = q[t[0]]+u[m,None]*(q[t[1]]-q[t[0]])+v[m,None]*(q[t[2]]-q[t[0]]); hit[Y[m],X[m]] = True
    if sfx:  # maillage simplifié : seuls comptent les échantillons du côté visible, cherchés un peu au-dessus de la face
        dd, k = tree.query(P[hit]+Q[hit]*.03*int(sfx), 12); w = 1/(dd+1e-3)**2*np.clip((n[k]*Q[hit][:,None]).sum(2), .01, 1)**2
    else: dd, k = tree.query(P[hit], 8); w = 1/(dd+1e-4)**2*np.clip((n[k]*Q[hit][:,None]).sum(2), .03, 1)
    w /= w.sum(1, keepdims=True); mixv = lambda a: (a[k]*(w[...,None] if a.ndim > 1 else w)).sum(1); N = mixv(n); N /= np.linalg.norm(N, axis=1, keepdims=True)+1e-9
    ix = distance_transform_edt(~hit, return_distances=False, return_indices=True)
    for suf, v in (('a', np.concatenate([mixv(srgb), mixv(mask)[:,None]], 1)), ('n', np.concatenate([N*.5+.5, mixv(rough)[:,None]], 1))):
        im = np.zeros((S, S, 4)); im[hit] = v; Image.fromarray((np.clip(im[tuple(ix)], 0, 1)*255+.5).astype('u1')).save(f'{OUT}/{name}_{suf}{sfx}.png')
def vertices(name):
    """Sommets et os (os0, os1, poids) du premier niveau d'un .msh."""
    b = open(f'{OUT}/{name}.msh', 'rb').read(); n = int(np.frombuffer(b, 'u4', 1, 12)[0]); return np.frombuffer(b, '<f4', n*3, 20).reshape(-1, 3), np.frombuffer(b, 'u1', n*4, 20+n*36).reshape(-1, 4).astype(int)
def write(name, lods, tex):
    """Format .msh : 'MSH1', nb LOD, texturé ; par LOD nv, ni, pos, nrm, uv, couleur rgba8, os rgba8 (os0, os1, poids), indices."""
    with open(f'{OUT}/{name}.msh', 'wb') as o:
        o.write(b'MSH1'); np.array([len(lods), 1 if tex else 0], 'u4').tofile(o)
        for q, n, uv, c, b, f in lods:
            np.array([len(q), f.size], 'u4').tofile(o); q.astype('<f4').tofile(o); n.astype('<f4').tofile(o); uv.astype('<f4').tofile(o); (np.clip(c, 0, 1)*255+.5).astype('u1').tofile(o); np.concatenate([b, b[:,:1]*0+255], 1).astype('u1').tofile(o); f[:,::-1].astype('<u4').tofile(o)
