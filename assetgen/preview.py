"""Aperçu logiciel : `preview.py modèle clip[,clip] sortie.png` (projection simple, LOD0 à 2)."""
import sys, json; from sculpt import *
def load(n):
    b = open(f'{OUT}/{n}.msh','rb').read(); nl, tex = np.frombuffer(b, 'u4', 2, 4); o = 12; L = []
    for _ in range(nl):
        nv, ni = np.frombuffer(b, 'u4', 2, o); o += 8; r = []
        for k, t in ((3,'f4'),(3,'f4'),(2,'f4'),(4,'u1'),(4,'u1')): r.append(np.frombuffer(b, t, nv*k, o).reshape(nv, k)); o += nv*k*(4 if t == 'f4' else 1)
        r.append(np.frombuffer(b, 'u4', ni, o).reshape(-1, 3)); o += ni*4; L.append(r)
    return L
def draw(img, zb, p, n, uv, col, f, tex, cx, cy, s, ay=.7, ax=.45, tint=(.25,.4,.75)):
    R = euler(ax, 0)@euler(0, ay); q = p@R.T; nn = n@R.T; X, Y, Z = cx+q[:,0]*s, cy-q[:,1]*s, q[:,2]
    for t in f:
        x, y, z = X[t], Y[t], Z[t]; d = (x[1]-x[0])*(y[2]-y[0])-(y[1]-y[0])*(x[2]-x[0])
        if abs(d) < 1e-6: continue
        x0, x1, y0, y1 = max(int(x.min()), 0), min(int(x.max())+2, img.shape[1]), max(int(y.min()), 0), min(int(y.max())+2, img.shape[0])
        if x0 >= x1 or y0 >= y1: continue
        gx, gy = np.meshgrid(np.arange(x0, x1), np.arange(y0, y1)); u = ((gx-x[0])*(y[2]-y[0])-(gy-y[0])*(x[2]-x[0]))/d; v = ((x[1]-x[0])*(gy-y[0])-(y[1]-y[0])*(gx-x[0]))/d; w = 1-u-v; m = (u >= -.01)&(v >= -.01)&(w >= -.01); zz = w*z[0]+u*z[1]+v*z[2]; m &= zz > zb[gy,gx]
        if not m.any(): continue
        N = w[...,None]*nn[t[0]]+u[...,None]*nn[t[1]]+v[...,None]*nn[t[2]]
        if tex is not None: T = w[...,None]*uv[t[0]]+u[...,None]*uv[t[1]]+v[...,None]*uv[t[2]]; h = tex[0].shape[0]; ij = np.clip((T*h).astype(int), 0, h-1); c = tex[0][ij[...,1],ij[...,0]]/255.
        else: c = (w[...,None]*col[t[0]]+u[...,None]*col[t[1]]+v[...,None]*col[t[2]])/255.
        c3 = c[...,:3]**2.2; lum = c3.mean(-1, keepdims=True); c3 = c3+(lum*2.4*np.array(tint)-c3)*c[...,3:]; l = np.clip(N@unit3((-.5,.8,.6)), 0, 1)*1.1+.35; o = (np.clip(c3*l[...,None], 0, 1)**(1/2.2)*255); img[gy[m],gx[m]] = o[m]; zb[gy[m],gx[m]] = zz[m]
unit3 = lambda v: np.array(v)/np.linalg.norm(v)
def pose(L, tab, fr):
    p, n, uv, c, b, f = L; M = tab[fr]; w = b[:,2:3]/255.; P = np.concatenate([p, p[:,:1]*0+1], 1); q = np.einsum('nij,nj->ni', M[b[:,0]], P)*w+np.einsum('nij,nj->ni', M[b[:,1]], P)*(1-w); m = np.einsum('nij,nj->ni', M[b[:,0]][:,:,:3], n)*w+np.einsum('nij,nj->ni', M[b[:,1]][:,:,:3], n)*(1-w); return q, m, uv, c, f
if __name__ == '__main__':
    name, clips, out = sys.argv[1:4]; L = load(name); tex = [np.array(Image.open(f'{OUT}/{name}_{k}.png')) for k in 'an'] if os.path.exists(f'{OUT}/{name}_a.png') else None; meta = json.load(open(f'{OUT}/anims.json')); k = 'horse' if 'cav' in name else (lambda n: 'horse' if n in ('cow','sheep','deer') else 'tank' if n == 'bridger' else n if n in meta else 'foot')(name.split('_')[0]); m = meta[k]; tab = np.fromfile(f'{OUT}/{k}.bones', 'f4').reshape(-1, m['bones'], 3, 4); s = {'foot':110,'horse':75}.get(k, 62); cs = clips.split(','); W, H = 1500, 260*len(cs); img = np.full((H, W, 3), 120, 'u1'); zb = np.full((H, W), -1e9)
    for r, c in enumerate(cs):
        a, n = m['clips'][c][:2]
        for i in range(7 if k != 'tank' else 5): l = 0 if i < 5 else i-4; draw(img, zb, *pose(L[l], tab, a+int(i*n/7)), tex if l == 0 else None, 110+i*(210 if k in ('foot','horse') else 280), 215+260*r, s, ay=float(sys.argv[4]) if len(sys.argv) > 4 else .7)
    Image.fromarray(img).save(out)
