"""Textures procédurales raccordables : sols, eau, feuillages, explosion et fumée animées."""
import numpy as np, os
from PIL import Image, ImageDraw
from multiprocessing import Pool
from scipy.ndimage import gaussian_filter, map_coordinates
from sculpt import noise
OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), '../game/assets/textures'); os.makedirs(OUT, exist_ok=True); N = 512
def fbm(seed, beta=1.8, lo=2, hi=200, n=N):
    """Bruit spectral périodique centré réduit."""
    g = np.random.default_rng(seed); f = np.hypot(*np.meshgrid(np.fft.fftfreq(n)*n, np.fft.fftfreq(n)*n)); a = np.where((f >= lo)&(f <= hi), np.maximum(f, 1)**-(beta/2+.5), 0); x = np.fft.ifft2(np.fft.fft2(g.standard_normal((n, n)))*a).real; return (x-x.mean())/x.std()
S = lambda x: 1/(1+np.exp(-x)); wrap = lambda im, s: gaussian_filter(im, s, mode='wrap')
hexc = lambda h: np.array([int(h[i:i+2], 16)/255 for i in (1,3,5)]); lerp = lambda a, b, t: a+(b-a)*t[...,None]
def put(name, rgb, h=None):
    a = np.concatenate([rgb, (h if h is not None else np.ones(rgb.shape[:2]))[...,None]], -1); Image.fromarray((np.clip(a, 0, 1)*255+.5).astype('u1')).save(f'{OUT}/{name}.png'); print(name, flush=True)
def stamp(seed, n, r0, r1, flat=.6):
    """Cailloux : hauteur et teinte individuelles."""
    g = np.random.default_rng(seed); H = np.zeros((N, N)); T = np.zeros((N, N)); yy, xx = np.mgrid[-r1*2:r1*2+1, -r1*2:r1*2+1]
    for _ in range(n):
        r, a, e = g.uniform(r0, r1), g.uniform(0, 3.14), g.uniform(flat, 1); x, y = g.integers(0, N, 2); u, v = xx*np.cos(a)+yy*np.sin(a), (yy*np.cos(a)-xx*np.sin(a))/e; h = np.clip(1-(np.hypot(u, v)/r)**2.5, 0, 1)*r/r1; iy, ix = np.ix_((yy[:,0]+y) % N, (xx[0]+x) % N); m = h > H[iy, ix]; H[iy, ix] = np.where(m, h, H[iy, ix]); T[iy, ix] = np.where(m, g.uniform(-1, 1), T[iy, ix])
    return H, T
def blades(seed, n, ln, base, tip):
    g = np.random.default_rng(seed); im = Image.new('RGB', (N, N), tuple(int(c*255) for c in base*.6)); hh = Image.new('L', (N, N), 40); d, dh = ImageDraw.Draw(im), ImageDraw.Draw(hh); big = fbm(seed+9, 2.4, 1, 14)
    for i in range(n):
        x, y = g.integers(0, N, 2); a = g.uniform(0, 6.283); l = g.uniform(.5, 1.2)*ln; t = i/n; k = np.clip(t*.75+.15*big[y, x]+g.normal(0, .1), 0, 1.1); c = tuple(int(v*255) for v in np.clip(base*.6+(tip-base*.6)*k, 0, 1))
        for ox in (-N, 0, N):
            for oy in (-N, 0, N):
                if -20 < x+ox < N+20 and -20 < y+oy < N+20: q = (x+ox, y+oy, x+ox+np.cos(a)*l, y+oy+np.sin(a)*l); d.line(q, c, 2); dh.line(q, int(60+190*t), 2)
    return wrap(np.array(im)/255., (.5, .5, 0)), np.array(hh)/255.
def ground(k):
    if k == 'grass': c, h = blades(1, 26000, 15, hexc('#5c6b2a'), hexc('#a4ab4e')); return put(k, c, h)
    if k == 'dry': c, h = blades(2, 20000, 17, hexc('#7d7038'), hexc('#c4b069')); return put(k, c, h)
    a, b, f = fbm(3, 2, 1, 30), fbm(4, 1.6, 4), fbm(5, 1, 30)
    if k == 'mud': H, T = stamp(6, 260, 2, 7); h = S(b*1.1)*.6; c = lerp(hexc('#503620'), hexc('#8b6340'), S(b*1.3+a*.6+f*.4)); m = H > .1; c = np.where(m[...,None], lerp(hexc('#6f5a44'), hexc('#9b8a72'), T*.5+.5)*(.6+.5*H[...,None]), c); h = np.maximum(h, H*.9)
    elif k == 'road': H, T = stamp(7, 900, 2, 6); h = S(b)*.45; c = lerp(hexc('#8f7650'), hexc('#bfa57b'), S(b+a*.8+f*.5)); m = H > .1; c = np.where(m[...,None], lerp(hexc('#87775f'), hexc('#c9bca2'), T*.5+.5)*(.65+.45*H[...,None]), c); h = np.maximum(h, H*.8)
    elif k == 'field': y = np.arange(N)[:,None]/N*8*2*np.pi; r = .5+.5*np.sin(y+.25*a); h = np.clip(r*.75+.09*b, 0, 1); c = lerp(hexc('#5a3f26'), hexc('#96704a'), np.clip(h+.12*f, 0, 1)); g, gh = blades(8, 5200, 11, hexc('#7d7a35'), hexc('#c3b25c')); m = np.clip((gh-.3)*4, 0, 1)*np.clip(r*2-.8, 0, 1); c = lerp(c, g, m)
    elif k == 'cobble':
        n = 14; yy, xx = np.mgrid[0:N, 0:N]/N*n; g = np.random.default_rng(9); off = g.uniform(.2, .8, (n, n, 2)); tint = g.uniform(-1, 1, (n, n)); D = np.full((2, N, N), 9.); I = np.zeros((N, N))
        for dy in (-1, 0, 1):
            for dx in (-1, 0, 1): cy, cx = np.floor(yy)+dy, np.floor(xx)+dx; iy, ix = cy.astype(int) % n, cx.astype(int) % n; q = np.hypot(yy-cy-off[iy,ix,0], xx-cx-off[iy,ix,1]); m = q < D[0]; D[1] = np.where(m, D[0], np.minimum(D[1], q)); I = np.where(m, tint[iy,ix], I); D[0] = np.where(m, q, D[0])
        e = np.clip((D[1]-D[0])*3.2, 0, 1)**.6; h = e*(.85+.06*b); c = lerp(hexc('#6e675c'), hexc('#a89f8e'), np.clip(I*.4+.5+.12*f, 0, 1))*(.35+.65*e[...,None])
    else: h = S(b*1.5); c = lerp(hexc('#6c665c'), hexc('#a49b8a'), S(b+f*.5))
    put(k, c, h)
def misc(_):
    a, b, c, d = (fbm(20+i, 1.8, 2, 90) for i in range(4)); put('noise', np.stack([S(a), S(b), S(c)], -1), S(d)); h = fbm(30, 2.2, 3, 60)+.35*fbm(31, 1.6, 20, 120); gx, gy = np.roll(h, -1, 1)-np.roll(h, 1, 1), np.roll(h, -1, 0)-np.roll(h, 1, 0); n = np.stack([-gx*2.2, -gy*2.2, np.ones_like(h)], -1); n /= np.linalg.norm(n, axis=-1, keepdims=True); put('water_n', n*.5+.5, S(h))
def leaf(k):
    """Atlas 2x2 de rameaux, rendu 2x puis réduit ; RGB = teinte relative, A = découpe."""
    Q, g = 1024, np.random.default_rng(k); im = np.zeros((Q*2, Q*2, 4))
    for t in range(4):
        L = Image.new('RGBA', (Q, Q)); d = ImageDraw.Draw(L)
        def lf(x, y, a, l, w, sh):
            n = 12; u = np.linspace(0, 1, n); r = w*np.sin(u**.8*np.pi)**.8; ca, sa = np.cos(a), np.sin(a); P = [(x+ca*l*i-sa*j, y+sa*l*i+ca*j) for i, j in [*zip(u, r), *zip(u[::-1], -r[::-1])]]; col = lambda s: (int(np.clip(s, 0, 1)*225), int(np.clip(s, 0, 1)*255), int(np.clip(s, 0, 1)*150), 255); d.polygon(P, col(sh)); d.polygon(P[:n]+[(x+ca*l, y+sa*l), (x, y)], col(sh*.84)); d.line((x, y, x+ca*l*.95, y+sa*l*.95), col(sh*1.12), 4)
        if k == 0:
            for i in range(95): q = Q*.36*np.sqrt(g.random()); a = g.uniform(0, 6.283); lf(Q/2+np.cos(a)*q, Q/2+np.sin(a)*q, a+g.normal(0, .8), Q*g.uniform(.1, .15), Q*g.uniform(.028, .042), .5+.45*i/95+g.normal(0, .05))
        else:
            for i in range(13): 
                a0 = i/13*6.283+g.normal(0, .15); R = Q*g.uniform(.36, .47); d.line((Q/2, Q/2, Q/2+np.cos(a0)*R, Q/2+np.sin(a0)*R), (120,110,70,255), 9)
                for j in np.linspace(.12, 1, 34):
                    for s in (-1, 1): l = Q*.085*(1.15-j*.5); x, y = Q/2+np.cos(a0)*R*j, Q/2+np.sin(a0)*R*j; b = a0+s*g.normal(.75, .12); v = .55+.4*g.random(); d.line((x, y, x+np.cos(b)*l, y+np.sin(b)*l), (int(200*v), int(255*v), int(170*v), 255), 8)
        im[(t//2)*Q:(t//2)*Q+Q, (t%2)*Q:(t%2)*Q+Q] = np.array(L)/255.
    al = im[...,3]; c = im[...,:3]*al[...,None]; w = al.copy()
    for s in (3, 12, 50): c += 1e-3*gaussian_filter(c, (s, s, 0)); w += 1e-3*gaussian_filter(w, s)
    c = np.where(w[...,None] > 1e-9, c/np.maximum(w, 1e-9)[...,None], .6); a = np.concatenate([c, al[...,None]], -1).reshape(N*2, Q*2//(N*2), N*2, Q*2//(N*2), 4).mean((1, 3)); put(f'leaf{k}', a[...,:3], a[...,3])
def march(dens, emit, Q, light=(-.45, .75, .45)):
    """Volume vu de face : absorption, diffusion d'une lumière directionnelle, émission."""
    l = np.array(light); sh = np.zeros_like(dens); n = dens.shape[2]; idx = np.indices(dens.shape).astype('f4')
    for k in range(1, 6): sh += map_coordinates(dens, [idx[0]-l[1]*k*5, idx[1]+l[0]*k*5, idx[2]+l[2]*k*1.7], order=1, mode='constant')
    lit = .22+.78*np.exp(-sh*.55); T = np.ones((Q, Q)); C = np.zeros((Q, Q, 3)); al = np.zeros((Q, Q)); ce = np.array([1., .42, .1]); hot = np.array([1., .86, .5])
    for z in range(n-1, -1, -1): a = 1-np.exp(-dens[:,:,z]*.55); e = emit[:,:,z][...,None]; s = (lit[:,:,z]*.62)[...,None]*np.array([.62, .57, .52])*(1-np.clip(e, 0, 1))+(ce+(hot-ce)*np.clip(e-.5, 0, 1)*2)*np.clip(e*1.5, 0, 1.4); C += (T*a)[...,None]*s; al += T*a; T *= 1-a
    return C/np.maximum(al, 1e-3)[...,None], al
Q = 128; g3 = np.stack(np.meshgrid(*[np.linspace(-1, 1, n) for n in (Q, Q, 44)], indexing='ij'))
def frame(a):
    kind, i = a; y, x, z = -g3[0], g3[1], g3[2]
    if kind == 'boom':
        t = i/63; R = .30+.52*t**.45; yy = y-.22*t; w = noise(x*1.1, yy*1.1-t*.7, z*1.1+3, .55)*.5+noise(x*1.05, yy-t*.4, z+7, .24)*.3+noise(x, yy, z, .11)*.17; r = np.sqrt(x*x+yy*yy*1.05+z*z); d = np.clip((1-r/R)*3.2+w*1.5-.1, 0, 1)*np.clip((.97-np.sqrt(x*x+y*y))*6, 0, 1); d *= 2.6*(1-t)**1.1; e = np.clip(1.5*(1-t*2.5)+.9*w-(r/R)*.75, 0, 1.4)*(t < .6)
    else: s = i*7.3; r = np.sqrt(x*x+y*y+z*z); w = noise(x+s, y, z, .75)*.5+noise(x+s, y, z, .32)*.33+noise(x+s, y, z, .14)*.17; d = np.clip((1-r/.62)*2.2+w*1.35, 0, 1)*np.clip((.96-np.sqrt(x*x+y*y))*4, 0, 1)*1.5; e = d*0
    return march(d.astype('f4'), e.astype('f4'), Q)
def main():
    with Pool(4) as p:
        r = [p.map_async(ground, ('grass','dry','mud','road','field','cobble','rock'), 1), p.map_async(leaf, (0, 1), 1), p.map_async(misc, (0,))]; [q.get() for q in r]
        for kind, n in (('boom', 8), ('smoke', 4)): F = p.map(frame, [(kind, i) for i in range(n*n)], 1); T = lambda k: np.concatenate([np.concatenate([F[r*n+c][k] for c in range(n)], 1) for r in range(n)], 0); put(kind, T(0)**(1/1.6), T(1))
if __name__ == '__main__': main()
