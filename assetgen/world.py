"""Décor : modules de bâtiments, ponts, obstacles, végétation. Dimensions alignées sur sim/src/build.rs."""
from units import *
W = {**PAL, 'plaster':('#c9c9c9',.95,'',1), 'plaster2':('#cf9f78',.95), 'plaster3':('#b9bfae',.95), 'inn':('#b7a98c',.95), 'brick':('#9a4a32',.95), 'stone':('#8f8878',.9), 'stone2':('#a59c88',.9), 'brick2':('#7d3b29',.95), 'brick3':('#b06a50',.95), 'gravat':('#8d7d69',.98), 'gravat2':('#b3a58f',.97), 'tile':('#a9492b',.8), 'tile2':('#8c3c26',.8), 'tile3':('#bd6236',.8), 'slate':('#565c69',.6), 'slate2':('#484d5a',.6),
  'shut':('#4c6f7c',.7), 'shut2':('#56704a',.7), 'plank':('#6f4c2f',.9), 'beam':('#4b3322',.9), 'frame':('#ddd2b8',.7), 'zinc':('#7b8488',.4), 'bark':('#54402e',.95), 'sack':('#a08c62',.95), 'wire':('#4a3a30',.5), 'fabric':('#6e7443',.7), 'fab2':('#c9b98c',.8), 'iron':('#6d6a66',.55), 'straw':('#b39a55',.95), 'smoke':('#5d554d',1), 'fire':('#ff8a20',1), 'dirt':('#5d432c',.95),
  # parements teintés par l'instance (sim/materiaux.json) : gris de même valeur, quatrième champ à 1
  'briq':('#c9c9c9',.95,'',1), 'pier':('#c9c9c9',.9,'',1), 'planc':('#c9c9c9',.9,'',1), 'tole':('#c9c9c9',.5,'',1), 'crepi':('#c9c9c9',.95,'',1), 'cimt':('#c9c9c9',.93,'',1), 'ecaille':('#c9c9c9',.75,'',1)}
def modular(span=2.):
    """Module juxtaposé en x : bruit raccordable d'un voisin à l'autre ; le dernier argument est le numéro de variante."""
    def deco(f):
        def g(*a):
            with seamless(a[-1], span): return f(*a)
        return g
    return deco
def blasts(*bs):
    def cut(x, y, z):
        d = 1e9
        for cx, cy, cz, r in bs: d = np.minimum(d, np.sqrt((x-cx)**2+(y-cy)**2+(z-cz)**2)-r)
        return d+.32*noise(x, y, z, 1.3)+.12*noise(x, y, z, .4)
    return cut if bs else None
def scorch(cut):
    def f(p, n, c, r, kind):
        if cut is None: d = np.full(len(p), 9.)
        else: d = cut(*p.T)
        x, y, z = p.T; k = np.clip(1-d/1.7, 0, 1)*.75*np.clip(.7+.4*noise(x, y, z, .6), 0, 1)*(d > -.4); c = c*(1-k[:,None])+np.array([.022,.018,.015])*k[:,None]
        g = np.clip(.55-y/1.3+.25*noise(x, y, z, .5), 0, 1)*.6*(y < 1.4); c = c*(1-g[:,None])+np.array([.13,.095,.055])*g[:,None]
        st = np.clip(noise(x, y*.25, z*3, .5, sx=3)-.9, 0, 1)*.35*(np.abs(n[:,1]) < .4); return c*(1-st[:,None]), r
    return f
def groove(u, y, w, h, g=.02, dep=.018):
    row = np.floor(y/h); a = (u/w+.5*(row%2)) % 1; b = (y/h) % 1; e = np.minimum(np.minimum(a, 1-a)*w, np.minimum(b, 1-b)*h); return dep*np.clip(1-e/g, 0, 1)

rot3 = lambda g: tuple(g.uniform(-3, 3, 3)); T_ = .26
SKINS = {'plaster':'brick', 'stone':'pier', 'brick':'briq', 'wood':'planc', 'iron':'tole'}
def paroi(fam):
    """Matière teintable et relief d'un ouvrage massif ; les assises sont dessinées par model.gdshader, plus fines que les voxels."""
    m, a, k = {'brick':('briq',.008,.2), 'stone':('pier',.022,.3), 'plaster':('crepi',.012,.5), 'conc':('cimt',.01,.4), 'wood':('planc',.008,.25), 'iron':('tole',.004,.5)}[fam]; return m, lambda x, y, z: a*noise(x, y, z, k)
def shell(S, skin, C, lo, hi, top=None):
    """Mur : parement extérieur (z=0) selon l'habillage, coeur, enduit intérieur."""
    clip = (lambda x, y: np.maximum(np.maximum(lo[0]-x, x-hi[0]), np.maximum(lo[1]-y, y-hi[1]))) if top is None else (lambda x, y: np.maximum(lo[1]-y, y-top(x)))
    base = {'plaster':lambda x, y, z: groove(x, y, .25, .1), 'brick':lambda x, y, z: groove(x, y, .25, .1, .016, .014), 'stone':lambda x, y, z: groove(x, y, .5, .26, .03, .03)+.012*noise(x, y, z, .28), 'wood':lambda x, y, z: .02*(np.abs((x/.2) % 1-.5) > .455)+.004*noise(x, y*.4, z, .2, sx=6), 'iron':lambda x, y, z: .02+.02*np.sin(x*31.416)+.014*(((y+.02)/1.3) % 1 < .025)}[skin]; dp = .03 if skin == 'plaster' else 0.; bw, bh = {'stone':(.5,.26), 'wood':(.2,3.)}.get(skin, (.25,.1))
    def core(x, y, z):
        d = np.maximum(np.maximum(clip(x, y), z+dp), -(z+T_-.03))+base(x, y, z)
        if C: row = np.floor(y/bh); u = (np.floor(x/bw+.5*(row%2))+.5-.5*(row%2))*bw; d = np.where(C(u, (row+.5)*bh, z*0-.1) < 0, np.maximum(d, .05), d)
        return d
    def coat(x, y, z):
        r = np.maximum(clip(x, y), np.maximum(-z-T_, z+T_-.05)); pat = noise(x, y, z, 1.1)+1.9
        if skin == 'plaster': r = np.minimum(r, np.maximum(clip(x, y), np.maximum(z, -z-.06)))+.005*noise(x, y, z, .25)
        if C: pat = np.minimum(pat, C(x, y, z)*1.6-.4+.3*noise(x, y, z, .5))
        return np.maximum(r, -pat*.12)
    L, H = (lo[0]-.02, lo[1]-.02, -T_-.02), (hi[0]+.02, hi[1]+.02, .03); S.put(core, L, H, SKINS[skin]); S.put(coat, L, H, 'plaster' if skin == 'plaster' else 'inn')
def ok_(C, *p, m=.05): return C is None or C(*[A([float(v)]) for v in p])[0] > m
def opening(S, C, kind, trim, y, hh, ww, x0=0, shut=True, k=0):
    S.box((x0,y,-.15), (ww,hh,.3), None, sub=True, r=.01)
    if not ok_(C, x0, y, 0): return
    with S.at((x0,0,0)):
        S.box((0,y+hh+.09,-.02), (ww+.16,.1,.09), trim, r=.02); [S.box((s*(ww+.07),y,-.03), (.075,hh,.07), trim, r=.02) for s in (1,-1)]
        if kind == 'door':
            S.box((0,y,-.17), (ww,hh,.035), 'plank', r=.01, disp=lambda x, y, z: .014*(np.abs((x*8) % 1-.5) > .44)); [S.box((0,y+v,-.12), (ww-.05,.05,.02), 'beam', r=.01) for v in (-.6,.6)]; S.ell((.35,y,-.11), (.035,)*3, 'brass'); S.box((0,.05,.2), (.75,.08,.24), 'stone', r=.03); return
        S.box((0,y,-.19), (ww,hh,.015), 'glass', r=.004); S.box((0,y,-.15), (.03,hh,.03), 'frame', r=.008); [S.box((0,y+v,-.15), (ww,.022,.028), 'frame', r=.008) for v in (-.2,.2)]; [S.box((s*(ww-.03),y,-.15), (.035,hh,.035), 'frame', r=.008) for s in (1,-1)]; [S.box((0,y+s*(hh-.03),-.15), (ww,.035,.035), 'frame', r=.008) for s in (1,-1)]
        S.box((0,y-hh-.05,.05), (ww+.14,.05,.14), trim, r=.02)
        for s in (1, -1):
            if not shut or C is not None and s == 1: continue
            with S.at((s*(ww+.05),y,.06), 0, -s*(.75 if k and s == 1 else .3 if k else .08), .03 if C else 0): S.box((s*.2,0,0), (.2,hh+.02,.018), 'shut', r=.008); [S.box((s*.2,v,.02), (.16,.03,.02), 'shut', r=.01, rot=(.6,0,0)) for v in np.arange(-hh+.12, hh-.05, .115)]; [S.box((s*.2,v,.022), (.2,.035,.022), 'shut', r=.01) for v in (-hh+.04,0,hh-.04)]; [S.box((s*v,0,.022), (.03,hh,.022), 'shut', r=.01) for v in (.03,.37)]
HOLES = {'solid':(((-.5,2.1,0,.85),(.75,.9,0,.4)), ((.35,.75,0,.7),(-.75,1.9,0,.4)), ((.15,2.5,0,.95),(-.8,.5,0,.3))), 'window':(((.75,2.0,0,.75),(-.8,.6,0,.35)), ((-.8,2.2,0,.7),(.75,.45,0,.4)), ((.85,.75,0,.7),(-.55,2.45,0,.4))), 'door':(((-.85,2.2,0,.75),),)}
@modular()
def panel(name, kind, skin, st, k):
    """Panneau de 2 x 2,6 m. st : 0 intact, 1 endommagé, 2 moignon."""
    S = Sculpt((-1.5,-.12,-.42), (1.5,2.8,.5), .0165); C = blasts(*HOLES[kind][k]) if st == 1 else None; trim = 'beam' if skin in ('wood','iron') else 'stone2'
    if st == 2: C = lambda x, y, z: .5+.28*noise(x, y*0, z*0, .9)+.1*noise(x, y, z, .3)-y
    shell(S, skin, C, (-1.4,0), (1.4,2.62))
    if skin == 'wood': [S.box((x,1.3,.0), (.07,1.3,.05), 'beam', r=.012) for x in (-1,1) if st != 2]; st == 0 and S.box((0,2.52,.0), (1.4,.08,.05), 'beam', r=.012)
    elif st == 0: S.box((0,2.56,.01), (1.4,.05,.05), trim, r=.015)
    if kind != 'solid' and st < 2: opening(S, C, kind, trim, *((1.0,1.0,.5) if kind == 'door' else (1.45,.62,.42)), shut=skin in ('plaster','brick'), k=k)
    S.bake(name, W, wash=(.05,.16), post=scorch(C), zen=.12, clip={0:(-1,1)}, lap=.8, tris=(900 if kind == 'solid' else 2000, 200 if kind == 'solid' else 420), size=512)
def corner(name, m):
    S = Sculpt((-.5,-.1,-.5), (.3,2.8,.3), .0165)
    if m == 'beam': S.box((-.06,1.3,-.06), (.12,1.31,.12), m, r=.012, disp=lambda x, y, z: .006*noise(x*3, y*.4, z*3, .2))
    else: [S.box((-(a-.045),.1625+i*.325,-(b-.045)), (a,.152,b), m, r=.03, disp=lambda x, y, z: .008*noise(x, y, z, .15)) for i in range(8) for a, b in [((.19,.12),(.12,.19))[i%2]]]
    S.bake(name, W, zen=.12, tris=(260, 60), size=256)
@modular()
def plinth(name, k): S = Sculpt((-1.4,-.8,-.3), (1.4,.45,.25), .02); [S.box((x,-.55+j*.24,-.02+.02*(j%2)), (.235,.11,.13), 'stone', r=.03, disp=lambda x, y, z: .01*noise(x, y, z, .2)) for j in range(4) for x in np.arange(-1.5+.25*(j%2), 1.6, .5)]; S.bake(name, W, clip={0:(-1,1)}, lap=.8, tris=(420, 80), size=256, mud=.3)
RISE = 2.2
def gable(name, skin, st):
    S = Sculpt((-3.3,-.12,-.42), (3.3,2.5,.35), .021); C = blasts((-1.1,1.5,0,1.0),(1.9,.5,0,.5)) if st else None; shell(S, skin, C, (-3,0), (3,RISE), top=lambda x: RISE*(1-np.abs(x)/3)-.03); opening(S, C, 'window', 'beam' if skin in ('wood','iron') else 'stone2', .75, .42, .3, shut=False); S.bake(name, W, wash=(.05,.16), post=scorch(C), zen=.12, tris=(1500, 300), size=512)
@modular()
def roof(name, mat, st, k):
    """Pan de 2 m : faîte en z=0, égout en z=3,42."""
    S = Sculpt((-1.5,-.75,-.4), (1.5,2.7,3.75), .024); an = np.arctan2(RISE, 3); sl = np.hypot(3, RISE)+.45; C = blasts(*(((-.3,1.0,1.7,.85),(.9,2.0,.3,.45)), ((.35,1.6,.8,.8),(-.85,.4,2.5,.4)), ((-.1,.5,2.4,.95),(.6,1.7,.7,.35)))[k]) if st else None; cut2 = None if C is None else (lambda x, y, z: C(x, y, z)+.4)
    with S.at((0,RISE,0), an):
        S.cut = cut2; [S.box((x,-.1,sl/2), (.05,.08,sl/2), 'beam', r=.01) for x in np.arange(-1.333,1.4,.6667)]; S.cut = C; S.box((0,0,sl/2), (1.4,.022,sl/2), 'beam', r=.006); mat != 'iron' and S.box((0,.032,sl/2), (1.4,.014,sl/2), mat+'2', r=.004); S.cut = None; nr = 13
        if mat == 'iron': S.cut = C; S.put(lambda x, y, z: np.maximum(np.maximum(y-.074-.022*np.sin(x*31.416), .005-y), np.abs(z-sl/2)-sl/2-.02)*.8, (-1.4,0,-.05), (1.4,.12,sl+.05), 'iron'); S.cut = None; [S.ell((x,.09,z), (.018,)*3, 'rust') for x in np.arange(-1.35,1.4,.2) for z in np.arange(.2,sl,.7)]
        else:
            for r in range(nr):
                zc = sl-(r+.35)*sl/nr
                for i in range(-6, 6):
                    # les deux rangs de bord sont communs à toutes les variantes ; teintes et tuiles rapiécées viennent du nuanceur
                    x = (i+.5)*.25; e = i%8 in (3,4); g = np.random.default_rng((4, r, i%8, 0 if e else k)); pw = S.w((x,.05,zc)); j = g.normal(0, .008, 3); j[0] *= .3; u = g.random(2)
                    if not ok_(C, *pw) or not e and u[0] < (.06 if st else .008): continue
                    if not e and u[1] < .05: j += (0,.012,g.uniform(-.1,.1)); zz = zc+g.uniform(.03,.09)
                    else: zz = zc
                    if mat == 'tile': S.cap((x+j[0],.05+j[1],zz+.17), (x-j[2]*.4*(zz != zc),.035+j[1],zz-.2), .098, mat, r2=.08, mg=.02)
                    else: S.box((x+(r%2)*.125,.055+j[1],zz), (.121,.02,.24), mat, r=.008, rot=(.07,j[2]*(zz != zc),0), mg=.02)
    if mat != 'iron': [S.cap((x,RISE+.06,0), (x+.42,RISE+.05,0), .12, 'tile' if mat == 'tile' else 'zinc', r2=.1) for x in np.arange(-1.4,1.2,.4) if ok_(C, x, RISE, 0)]
    S.cut = C; S.cyl((-1.4,-.36,3.46), (1.4,-.36,3.46), .07, 'zinc'); S.cut = None
    S.bake(name, W, wash=(.05,.16), post=scorch(C) if C else None, zen=.12, clip={0:(-1,1)}, lap=2.4, tris=(2200, 1100 if mat == 'slate' else 420), size=1024)
@modular()
def slab(name, st, k):
    S = Sculpt((-1.3,-.35,-3.05), (1.3,.15,3.05), .024); C = blasts((.5,0,1.1,1.15)) if st else None; S.cut = None if C is None else (lambda x, y, z: C(x, y, z)+.25*(np.floor(x/.7)%2)); [S.box((x,-.13,0), (.07,.1,2.95), 'beam', r=.01) for x in (-.667,0,.667)]; S.cut = C; [S.box((0,0,z), (1.3,.03,.105), 'plank', r=.008) for z in np.arange(-2.85,2.9,.22)]; S.cut = None; S.bake(name, W, post=scorch(C) if C else None, clip={0:(-1,1)}, tris=(500, 80), size=512)
def chimney(name, fam):
    m, d = paroi(fam)
    if fam == 'iron': S = Sculpt((-.45,-1.6,-.45), (.45,2.3,.45), .02); S.cyl((0,-1.5,0), (0,1.75,0), .15, m, rd=.01); [S.tor((0,y,0), .155, .02, 'iron') for y in (-.6,.3,1.2)]; [S.cap((np.sin(a)*.13,1.7,np.cos(a)*.13), (np.sin(a)*.15,1.95,np.cos(a)*.15), .014, 'iron') for a in np.arange(3)*2.09]; S.cyl((0,1.92,0), (0,2.12,0), .26, m, r2=.03, rd=.01); S.bake(name, W, tris=(420, 90), size=256); return
    S = Sculpt((-.6,-1.6,-.6), (.6,2.0,.6), .02); S.box((0,0,0), (.4,1.45,.34), m, r=.02, disp=d); S.box((0,1.45,0), (.47,.08,.41), 'brick2' if fam == 'plaster' else 'stone2', r=.03); [S.cyl((o,1.48,0), (o,1.8,0), .11, 'tile', hole=.07) for o in (-.2,.2)]; S.bake(name, W, tris=(700, 120), size=256)

def pile(name, ms, frag, rx=1.25, rz=.85, hh=.62, n=150, beams=3, k=0):
    """Gravats : buttes irrégulières, pans de maçonnerie `frag`, débris `ms` et poussière. Chaque variante a sa propre silhouette (graine tirée du nom)."""
    big = rx > 2; S = Sculpt((-rx-.45,-.3,-rz-.45), (rx+.45,hh+.9,rz+.45), .032 if big else .022); g = np.random.default_rng(list(name.encode()))
    B = [(g.uniform(-.2,.2)*rx,g.uniform(-.2,.2)*rz,.8,g.uniform(.6,.85))]+[(np.cos(a)*.5*rx,np.sin(a)*.45*rz,g.uniform(.4,.58),g.uniform(.4,1.)) for a in g.uniform(0,6.283)+np.arange(3)*2.1]
    top = lambda x, z: max(h*hh*np.sqrt(max(0, 1-((x-cx)/(rx*q))**2-((z-cz)/(rz*q))**2)) for cx, cz, q, h in B)
    for cx, cz, q, h in B: S.ell((cx,-.06,cz), (rx*q*.95,hh*h*.95,rz*q*.95), 'gravat', k=.1, disp=lambda x, y, z: .07*noise(x, y, z, .35)+.03*noise(x, y, z, .12))
    def spot(e=1.): a, q = g.uniform(0, 6.283), g.random()**.6*e; x, z = np.cos(a)*q*rx, np.sin(a)*q*rz; return x, top(x, z), z
    E = {'brick':(.125,.05,.06), 'tile':(.11,.025,.17), 'plank':(.09,.02,.35), 'slate':(.12,.018,.2)}
    for i in range(n):
        x, y, z = spot(); m = ms[g.integers(len(ms))]; e = E.get(m.rstrip('23')) or g.uniform(.04,.15,3); e = (*e[:2],e[2]*g.uniform(.5,1.4)); S.box((x,max(0,y-.03)+g.uniform(0,.05),z), e, m, r=.015, rot=rot3(g), disp=None if m.rstrip('23') in E else lambda x, y, z: .02*noise(x, y, z, .12))
    if frag:
        w, h, d = {'brick':(.25,.1,.022), 'stone':(.4,.2,.03)}[frag]
        for i in range(n//16): x, y, z = spot(.75); S.box((x,max(0,y-.02),z), (g.uniform(.16,.34),g.uniform(.12,.24),.12), 'brick3' if frag == 'brick' and i%2 else frag, r=.02, rot=(g.uniform(-1.4,-.5),g.uniform(0,6.283),g.uniform(-.5,.5)), disp=lambda x, y, z: groove(x, y, w, h, .03, d)+.03*noise(x, y, z, .22))
    for _ in range(beams): x, y, z = spot(.55); S.box((x,y+.04,z), (.06,.06,g.uniform(.45,1.)), 'beam', r=.012, rot=(g.uniform(-.6,.3),g.uniform(0,6),0))
    def dust(p, nn, c, r, kind): x, y, z = p.T; t = np.clip(.35+.55*noise(x, y, z, .45)+.25*noise(x, y, z, .1), 0, 1)*np.clip(nn[:,1]*1.4, 0, 1)*.75; return c*(1-t[:,None])+np.array([.33,.27,.205])*t[:,None], r
    S.bake(name, W, wash=(.05,.14), post=dust, zen=.15, tris=(3200 if big else 1700, 300), size=1024 if big else 512)
BR = ('brick2','brick3','brick','brick3','tile2','gravat2','stone','plaster3'); ST = ('stone','stone2','stone','stone2','gravat2','slate'); WD = ('plank','plank','beam','iron')
@modular(4.)
def span(name, st, k):
    """Travée de 4 m (x) sur 6 m (z), tablier à y = 0,25."""
    S = Sculpt((-2.4,-3.0,-3.3), (2.4,1.4,3.3), .036); C = {0:None, 1:blasts((1.5,.5,2.9,1.2),(-1.4,.4,-3.,.8)), 2:blasts((0,.6,-1.5,1.9),(0,.5,1.5,2.0),(1.2,.4,0,1.6),(-1.1,.6,0,1.5))}[st]; q = lambda v, s: (np.floor(v/s)+.5)*s
    def body(x, y, z):
        xx = (x+2) % 4-2; d = np.maximum(np.abs(z)-2.95, y-.25); d = np.maximum(d, -(np.sqrt((xx/.95)**2+(np.maximum(y+1.75, 0)*1.05)**2)-1.62)); side = np.abs(z) > 2.85; d = d+np.where(side, groove(x, y, .5, .27, .035, .035), np.where(y > .15, groove(x, z, .25, .2, .035, .03), 0))+.01*noise(x, y, z, .25)
        return d if C is None else np.where(C(q(x,.36), q(y,.27), q(z,.36)) < 0, np.maximum(d, .06), d)
    S.put(body, (-2.4,-2.8,-2.95), (2.4,.25,2.95), 'stone')
    for s in (1, -1):
        for i in range(-5, 5):
            x = (i+.5)*.5
            for j in range(2): p = (x+.125*(j%2),.4+j*.27,s*2.8); ok_(C, *p, m=.1) and S.box(p, (.245,.13,.16), 'stone2', r=.03, disp=lambda x, y, z: .015*noise(x, y, z, .15))
            ok_(C, x, .9, s*2.8, m=.3) and S.box((x,.86,s*2.8), (.25,.06,.21), 'stone', r=.03)
        [ok_(C, np.cos(a)*1.75, -1.75+np.sin(a)*1.7, s*2.97) and S.box((np.cos(a)*1.72,-1.75+np.sin(a)*1.68,s*2.97), (.15,.2,.06), 'stone2', r=.02, rot=(0,0,a-np.pi/2)) for a in np.linspace(.12, np.pi-.12, 10)]
    if st == 2: g = np.random.default_rng(3); [S.box((g.normal(0,.9),g.uniform(-2.8,-1.5),g.normal(0,1.5)), g.uniform(.1,.36,3), ['stone','stone2'][i%2], r=.03, rot=rot3(g), disp=lambda x, y, z: .02*noise(x, y, z, .2)) for i in range(130)]
    S.bake(name, W, wash=(.05,.16), post=scorch(C) if C else None, zen=.15, clip={0:(-2,2)}, lap=.8, tris=(2600, 500), size=1024)
@modular(4.)
def tspan(name, k):
    S = Sculpt((-2.3,-.8,-2.3), (2.3,.5,2.3), .026)
    for z in (-1.1, 1.1): S.box((0,.2,z), (2.3,.035,.62), 'plank', r=.012, disp=lambda x, y, z: .012*(np.abs((x/.25) % 1-.5) > .45)); [S.box((0,.02,z+q), (2.3,.12,.05), 'green', r=.012) for q in (-.5,.5)]; [S.cap((x,.12,z+q), (x+.25,-.08,z+q), .03, 'steel') for x in np.arange(-2,2,.5) for q in (-.55,.55)]; [S.box((0,.27,z+q), (2.3,.05,.03), 'steel', r=.01) for q in (-.6,.6)]
    [S.cyl((x,0,-1.7), (x,0,1.7), .045, 'steel') for x in (-1.5,-.5,.5,1.5)]; S.bake(name, W, clip={0:(-2,2)}, lap=.8, tris=(1500, 260), size=512, mud=.2)
def bags(name, broken=False, k=0):
    S = Sculpt((-.75,-.1,-1.35), (.75,1.0,1.35), .0165); g = np.random.default_rng(5+10*k)
    for l in range(4):
        for z in np.arange(-.86+.2*(l%2), 1.0, .43):
            for x in ((-.17,.17) if l < 2 else (0,)):
                if broken: p, r = (x+g.normal(0,.25), max(.08, .1+l*.1+g.normal(0,.04)), z+g.normal(0,.15)), (g.normal(0,.3), g.normal(0,.8), g.normal(0,.3))
                else: p, r = (x+g.normal(0,.012), .1+l*.18, z), (g.normal(0,.05), g.normal(0,.07), g.normal(0,.05))
                if broken and g.random() < .35: continue
                S.box(p, (.16,.098,.235), 'sack', r=.093, rot=r, disp=lambda x, y, z: .012*noise(x, y, z, .12))
    if broken: S.ell((0,0,0), (.6,.12,1.1), 'dirt', disp=lambda x, y, z: .05*noise(x, y, z, .2))
    S.bake(name, W, wash=(.045,.12), mud=.25, tris=(1300, 220), size=512)
def dwall(name, broken=False, k=0):
    S = Sculpt((-.8,-.15,-1.4), (.8,1.15,1.4), .019); g = np.random.default_rng(6+10*k)
    if not broken:
        for l in range(5):
            for z in np.arange(-1.25+.125*(l%2), 1.3, .25): [S.box((x,.09+l*.17,z+g.normal(0,.015)), (.12,.083,.13), ['stone','stone2'][g.integers(2)], r=.035, rot=tuple(g.normal(0,.05,3)), disp=lambda x, y, z: .018*noise(x, y, z, .12)) for x in (-.11,.11)]
        [S.box((0,.93,z), (.25,.055,.19), 'stone2', r=.03, disp=lambda x, y, z: .02*noise(x, y, z, .15)) for z in np.arange(-1.2,1.3,.4)]
    else: [S.box((g.normal(0,.28),abs(g.normal(.05,.1)),g.uniform(-1.05,1.05)), g.uniform(.07,.16,3), ['stone','stone2'][i%2], r=.03, rot=rot3(g), disp=lambda x, y, z: .02*noise(x, y, z, .12)) for i in range(65)]
    S.bake(name, W, wash=(.05,.13), mud=.2, tris=(1300, 220), size=512, clip=None if broken else {2:(-1,1)}, lap=.8)
def wire(name):
    S = Sculpt((-.75,-.15,-1.3), (.75,1.35,1.3), .0125); g = np.random.default_rng(2); [S.cap((s*-.5,-.1,0), (s*.36,1.18,.02*s), .045, 'plank', r2=.035, disp=lambda x, y, z: .008*noise(x, y*.3, z, .08)) for s in (1,-1)]; [S.tor((0,.72,z), .06, .012, 'wire', (0,0,1)) for z in (-.02,.03)]
    for ph, r, cy in ((0,.46,.56),(2.1,.4,.62),(4,.5,.55)):
        P = [(np.cos(t*9.42*.6667+ph)*r+g.normal(0,.012),cy+np.sin(t*9.42*.6667+ph)*r*.95+g.normal(0,.012),t*1.0-1) for t in np.linspace(0,2,70)]; S.tube(P, .0125, 'wire')
        for p in P[::3]: v = g.normal(size=3); v *= .055/np.linalg.norm(v); S.cap(A(p)-v, A(p)+v, .01, 'steel')
    S.bake(name, W, wash=(.03,.06), tris=(5200, 1400), size=512)

def hedgehog(name):
    S = Sculpt((-1.0,-.1,-1.0), (1.0,1.7,1.0), .018); c = A((0,.72,0))
    for i in range(3):
        a = i*2.094; d = A((np.cos(a)*.72,.62,np.sin(a)*.72)); d /= np.linalg.norm(d)
        with S.at(c, R=basis(d, (0,1,0.01))): S.box((0,0,0), (.018,.1,1.02), 'rust', r=.006); [S.box((0,y,0), (.085,.016,1.02), 'iron', r=.006) for y in (-.09,.09)]
    S.box(tuple(c), (.17,.17,.17), 'iron', r=.02, rot=(.4,.3,.2)); S.bake(name, W, tris=(800, 160), size=512, mud=.3)
def crates(name):
    S = Sculpt((-1.3,-.1,-1.1), (1.3,1.7,1.1), .019)
    for p, e, r in (((-.5,.33,0),(.55,.32,.4),.05),((.6,.28,.15),(.42,.27,.4),-.2),((-.35,.94,.02),(.45,.28,.36),.25),((.65,.72,.1),(.33,.16,.3),.4)):
        with S.at(p, 0, r): S.box((0,0,0), e, 'plank', r=.012, disp=lambda x, y, z: .01*(np.abs((y/.16) % 1-.5) > .44)); [S.box((x*(e[0]-.05),0,0), (.05,e[1]+.015,e[2]+.015), 'wood', r=.008) for x in (-1,1)]; S.box((0,0,e[2]+.01), (.12,.09,.006), 'mark', r=.003)
    S.bake(name, W, tris=(900, 160), size=512, mud=.2)
def barrels(name):
    S = Sculpt((-1.2,-.1,-1.0), (1.2,2.0,1.0), .019)
    for x, y, z in ((-.62,0,0),(0,0,.2),(.62,0,-.05),(-.3,0,-.5),(.33,0,-.5),(-.02,.9,-.12)):
        S.cyl((x,y,z), (x,y+.88,z), .29, 'green', rd=.02); [S.tor((x,y+q,z), .29, .018, 'green', (0,1,0)) for q in (.03,.3,.58,.85)]; S.cyl((x,y+.8,z), (x,y+.865,z), .25, None, sub=True); S.cyl((x+.13,y+.79,z), (x+.13,y+.85,z), .035, 'steel'); S.cyl((x,y+.4,z), (x,y+.5,z), .3, 'mark', paint=True)
    S.bake(name, W, tris=(1500, 260), size=512, mud=.25, chips=1)
def pole(name): S = Sculpt((-.6,-.1,-.6), (.6,6.4,.6), .026); S.cyl((0,0,0), (0,.28,0), .5, 'stone', r2=.38, rd=.03, disp=lambda x, y, z: .01*noise(x, y, z, .15)); S.cyl((0,.2,0), (0,6.1,0), .06, 'wood', r2=.045); S.ell((0,6.18,0), (.1,)*3, 'brass'); S.bake(name, W, tris=(420, 120), size=256)
def small(name, k):
    S = Sculpt(*(((-.25,-.05,-.25),(.25,.2,.25),.006) if k == 'mine' else ((-.1,-.1,-.25),(.1,.1,.25),.004) if k == 'grenade' else ((-.35,-.35,-1.),(.35,.35,1.),.012)))
    if k == 'mine': S.cyl((0,0,0), (0,.09,0), .17, 'green', rd=.015); S.cyl((0,.08,0), (0,.12,0), .09, 'green', rd=.01); S.cyl((0,.1,0), (0,.14,0), .025, 'steel'); [S.box((np.cos(a)*.13,.09,np.sin(a)*.13), (.02,.008,.02), 'steel', r=.004) for a in np.arange(5)*1.2566]
    elif k == 'grenade': S.cyl((0,0,-.2), (0,0,.06), .017, 'wood'); S.cyl((0,0,.05), (0,0,.18), .038, 'steel', rd=.01)
    else: S.ell((0,0,.15), (.2,.2,.62), 'green'); S.cyl((0,0,-.75), (0,0,-.2), .06, 'green', r2=.16); [S.box((0,0,-.72), e, 'steel', r=.006) for e in ((.24,.012,.16),(.012,.24,.16))]; S.cyl((0,0,.7), (0,0,.82), .05, 'brass')
    S.bake(name, W, tris=(500, 90), size=256)
def plane(name):
    S = Sculpt((-5,-1.6,-3.8), (5,1.7,2.6), .03); F = 'fabric'
    S.cyl((0,0,-3.2), (0,0,1.3), .16, F, r2=.5, rd=.05); S.cyl((0,0,1.2), (0,0,1.85), .52, 'zinc', rd=.1); S.cyl((0,0,1.6), (0,0,2.0), .4, 'dark'); [S.cyl((np.cos(a)*.2,np.sin(a)*.2,1.8), (np.cos(a)*.42,np.sin(a)*.42,1.8), .075, 'steel') for a in np.arange(9)*.698]; S.cyl((0,0,1.7), (0,0,2.15), .09, 'steel')
    with S.at((0,0,2.1), 0, 0, .7): S.box((0,0,0), (1.25,.09,.03), 'wood', r=.025, disp=lambda x, y, z: .05*(np.abs(x) < .15))
    for y, L in ((-.38,4.2),(1.05,4.7)):
        S.put(lambda x, Y, z: np.sqrt(np.maximum(np.abs(x)-L+.3, 0)**2+0)*1.0*0+np.maximum(np.abs(Y-y-.05*np.cos((z-.5)*2)-.012*np.cos(x*np.pi/.2)**8)-.045*np.clip(1-((z-.5)/.75)**2, 0, 1)**.5, np.maximum(np.abs(z-.5)-.75, np.abs(x)-L)), (-L,y-.12,-.25), (L,y+.17,1.25), F)
        [S.cyl((s*3.4,y-.3,.5), (s*3.4,y+.4,.5), r, q, paint=True) for s in (1,-1) for r, q in ((.6,'white'),(.48,'mark'))]
    for s in (1, -1):
        [S.cap((s*x,-.33,z), (s*x,1.08,z), .04, 'wood') for x in (1.5,3.4) for z in (.05,.95)]; [S.cap((s*.35,.3,z), (s*.55,1.08,z), .035, 'wood') for z in (.1,.9)]; [S.cap((s*1.5,a,.5), (s*3.4,b,.5), .015, 'steel') for a, b in ((-.33,1.05),(1.05,-.33))]
        S.cap((s*.3,-.4,.9), (s*.75,-1.15,1.05), .04, 'wood'); S.cap((s*.3,-.4,.3), (s*.75,-1.15,1.05), .035, 'wood'); S.cyl((s*.78,-1.15,1.05), (s*.9,-1.15,1.05), .36, 'rub', rd=.05); S.cyl((s*.77,-1.15,1.05), (s*.92,-1.15,1.05), .24, 'fab2'); S.ell((s*.75,-.62,.35), (.13,.13,.5), 'steel')
    S.cap((-.8,-1.15,1.05), (.8,-1.15,1.05), .03, 'steel'); S.box((0,.08,-2.95), (1.4,.03,.4), F, r=.025); S.ext([(-3.45,.1),(-2.6,.1),(-2.95,.95),(-3.4,.95)], -.03, .03, F); [S.box((0,.5,-3.38+i*.17), (.05,.5,.085), q, r=.004, paint=True) for i, q in enumerate(('mark','white','mark'))]
    S.ell((0,.45,-.15), (.27,.2,.4), 'dark', sub=True); S.tor((0,.46,-.15), .27, .035, 'leath'); S.cap((0,.3,-.2), (0,.55,-.2), .16, 'leath'); S.ell((0,.76,-.18), (.13,.15,.14), 'leath'); S.ell((0,.74,-.09), (.09,.08,.07), 'skin'); [S.ell((x*.045,.77,-.03), (.04,.03,.02), 'glass') for x in (-1,1)]; S.cap((-.15,.55,.6), (-.15,.55,1.4), .035, 'steel'); S.bake(name, W, wash=(.04,.14), tris=(9000, 2000), size=2048)

W.update({'birch':('#d9d4c7',.9), 'pine_bark':('#72442c',.92)})
def tree(name, sd, H, kind):
    """Tronc sculpté + feuillage en cartes ; kind : rond, fuseau, conifere, mort, bouleau, pin, saule, cypres, buisson."""
    g = np.random.default_rng(sd); r0 = {'fuseau':1.6, 'cypres':1.25, 'bouleau':2.5, 'buisson':2.4}.get(kind, 3.4)*H/7; r0 = max(r0, 2.2 if kind == 'buisson' else 1.2)
    S = Sculpt((-r0,-.3,-r0), (r0,H+.8,r0), .04 if kind != 'buisson' else .03); tips, rads = [], []
    bmat = 'birch' if kind == 'bouleau' else 'pine_bark' if kind == 'pin' else 'bark'
    bark = lambda x, y, z: .02*noise(x, y*.25, z, .12)
    def br(p, d, L, r, lv, max_lv=3):
        for i in range(3): q = p+d*L/3; S.cap(p, q, r*(1-.12*i), bmat, r2=r*(1-.12*(i+1)), k=.05, disp=bark); p, d = q, d+g.normal(0,.16,3)+A((0,.06,0)); d /= np.linalg.norm(d)
        if lv >= max_lv-1: tips.append(p); rads.append(g.uniform(.6,.9)*H/7)
        if lv == max_lv: return
        if kind == 'mort' and lv >= 1 and g.random() < .45: return
        for i in range(3 if lv else 4): a = i*2.1+g.uniform(0,1.5)+lv; e = d*.55+A((np.cos(a),.35,np.sin(a)))*g.uniform(.6,.9); br(p-d*L*.12*i, e/np.linalg.norm(e), L*g.uniform(.5,.7), max(r*.52,.035), lv+1, max_lv)
    if kind in ('rond','mort'): br(A((0,-.2,0)), A((.04,1,.02)), H*.42, .2*H/7, 0)
    elif kind == 'bouleau':
        # Bouleau élancé à écorce blanche striée de noir et ramure légère
        S.cap((0,-.2,0), (0,H*.76,0), .14*H/7, 'birch', r2=.045, disp=bark)
        for y in np.arange(.5, H*.72, .45): a = g.uniform(0, 6.28); S.box((np.cos(a)*.12, y, np.sin(a)*.12), (.13, .025, .05), 'dark', rot=(0, a, 0), paint=True)
        for i in range(7):
            t = .35+.62*i/7; a = i*2.3+g.uniform(0,.4); p0 = A((0,H*t,0)); d0 = A((np.cos(a)*.55,.85,np.sin(a)*.55)); d0 /= np.linalg.norm(d0)
            br(p0, d0, H*.26*(1.15-t*.45), .06, 1, 2)
    elif kind == 'pin':
        # Pin parasol / maritime : long fût dégagé brun-rouge et couronne haute en ombrelle
        S.cap((0,-.2,0), (.18,H*.62,.1), .19*H/7, 'pine_bark', r2=.11*H/7, disp=bark)
        top = A((.18,H*.60,.1))
        for i in range(6):
            a = i*1.05+g.uniform(-.2,.2); out = A((np.cos(a),.52,np.sin(a))); out /= np.linalg.norm(out)
            p1 = top+out*H*.24; S.cap(top, p1, .09, 'pine_bark', r2=.045, disp=bark)
            for j in range(3):
                b = a+(j-1)*.55; q = p1+A((np.cos(b)*1.35, .55+g.uniform(-.15,.35), np.sin(b)*1.35))
                S.cap(p1, q, .045, 'pine_bark', r2=.02); tips.append(q); rads.append(g.uniform(.75,1.15))
        tips.append(top+A((0,H*.32,0))); rads.append(1.4)
    elif kind == 'saule':
        # Saule pleureur : tronc trapu incliné et rideaux pendants de rameaux
        S.cap((0,-.2,0), (.2,H*.36,0), .28*H/7, 'bark', r2=.2*H/7, disp=bark)
        top = A((.2,H*.34,0))
        for i in range(7):
            a = i*.9+g.uniform(-.15,.15); L = g.uniform(1.8,2.5)*H/7; p1 = top+A((np.cos(a)*L, H*.28+g.uniform(-.3,.4), np.sin(a)*L))
            S.cap(top, p1, .11, 'bark', r2=.045, disp=bark)
            for k in range(5):
                frac = .35+.65*k/4; base = top+(p1-top)*frac+A((g.normal(0,.25), 0, g.normal(0,.25)))
                for d_y in np.linspace(0, H*.42, 4): tips.append(base-A((0,d_y,0))); rads.append(.55)
    elif kind == 'cypres':
        # Cyprès méditerranéen : colonne étroite et très dense en flamme
        S.cap((0,-.2,0), (0,H*.94,0), .14*H/7, 'bark', r2=.03, disp=bark)
        for i in range(95):
            t = i/95; a = i*2.4; y = H*(.08+.90*t); q = (.68*np.sin((t*.88+.10)*np.pi)**.65+.08)*H/7
            tips.append(A((np.cos(a)*q*.5, y, np.sin(a)*q*.5))); rads.append(q*.48+.12)
    elif kind == 'buisson':
        # Buisson / haie d'aubépine : plusieurs tiges basses et feuillage dense étalé
        for i in range(6):
            a = i*1.05+g.uniform(-.25,.25); L = g.uniform(1.1,1.7); p1 = A((np.cos(a)*L*.85, H*g.uniform(.45,.82), np.sin(a)*L*.85))
            S.cap((0,-.1,0), p1, .07, 'bark', r2=.025, disp=bark); tips.append(p1); rads.append(.78)
            tips.append(p1*A((1.2,.65,1.2))); rads.append(.65)
        tips.append(A((0,H*.75,0))); rads.append(.85)
    else:
        S.cap((0,-.2,0), (0,H*.93,0), .17*H/7, 'bark', r2=.04, disp=bark)
        for i in range(70 if kind == 'fuseau' else 95):
            t = i/(70 if kind == 'fuseau' else 95); a = i*2.4; y = H*(.16+.82*t); q = (.85*np.sin((t*.86+.12)*np.pi)**.7 if kind == 'fuseau' else 2.05*(1-t)**.9+.1)*H/7; tips.append(A((np.cos(a)*q*.62,y-(q*.22 if kind == 'conifere' else 0),np.sin(a)*q*.62))); rads.append(q*.55+.14); kind == 'conifere' and i%4 == 0 and S.cap((0,y,0), (np.cos(a)*q*.9,y-q*.3,np.sin(a)*q*.9), .035, 'bark', r2=.015)
    if kind != 'buisson': [S.cap((0,.35,0), (np.cos(a)*.42*H/7,-.1,np.sin(a)*.42*H/7), .12*H/7, bmat, r2=.05, k=.12) for a in np.arange(5)*1.26]
    S.bake(name, W, wash=(.05,.12), tris=(1500 if kind == 'mort' else 700, 160), size=512)
    if kind == 'mort': return
    ctr = A((0,H*(.76 if kind == 'pin' else .62 if kind in ('rond','bouleau','buisson') else .5),0)); lods = []
    for n, sz in ((1000,.47),(480,.66),(200,.98)):
        if kind in ('conifere','cypres'): sz *= .92
        elif kind == 'saule': sz *= 1.08
        elif kind == 'buisson': sz *= 1.15
        k = g.integers(len(tips), size=n); d = g.normal(size=(n,3)); d /= np.linalg.norm(d, axis=1, keepdims=True)
        spread_v = .45 if kind == 'pin' else 1.25 if kind == 'saule' else .75
        p = A(tips)[k]+d*(A(rads)[k]*g.random(n)**.4)[:,None]*A((1.05,spread_v,1.05)); p[:,1] = np.maximum(p[:,1], .25 if kind in ('saule','buisson') else .8)
        o = p-ctr*A((1,.0,1))-A((0,1,0))*(ctr[1] if kind in ('rond','pin','bouleau','buisson') else p[:,1:2]*.93); o /= np.linalg.norm(o, axis=1, keepdims=True)+1e-6
        m = o*.7+d*.5+g.normal(0,.35,(n,3))+A((0,.35,0)); m /= np.linalg.norm(m, axis=1, keepdims=True); u = np.cross(m, g.normal(size=(n,3))); u /= np.linalg.norm(u, axis=1, keepdims=True); v = np.cross(m, u)
        scale_h = max(H/7, .55) if kind == 'buisson' else H/7
        s = (sz*g.uniform(.7,1.25,n)*scale_h)[:,None]*(.75 if kind in ('fuseau','cypres') else 1)
        P = np.stack([p-u*s-v*s, p+u*s-v*s, p+u*s+v*s, p-u*s+v*s], 1).reshape(-1,3); N = o*.8+d*.35+A((0,.3,0)); N /= np.linalg.norm(N, axis=1, keepdims=True); hy = np.clip(.5+.5*(o*A((.4,1,.4))).sum(1), 0, 1); dep = np.clip(np.linalg.norm((p-ctr)/A((2.6,2.6 if kind in ('rond','pin','bouleau','buisson') else H*.5,2.6)), axis=1)*7/max(H,3.5), .25, 1); sh = (.35+.75*hy)*(.45+.55*dep)*g.uniform(.82,1.18,n)
        q = g.integers(4, size=n); uv = np.stack([A([(0,0),(1,0),(1,1),(0,1)])*.5+A([(i%2)*.5,(i//2)*.5]) for i in q]).reshape(-1,2); c = np.repeat(np.clip(sh, 0, 1)[:,None], 4, 0)*np.ones(3); i = np.arange(n)[:,None]*4; lods.append((P, np.repeat(N, 4, 0), uv, np.concatenate([c, c[:,:1]*0+1], 1), np.zeros((n*4,3)), np.concatenate([i+A([a]) for a in ((0,1,2),(0,2,3))])))
    write(name+'_f', lods, 0)
def stump(name): S = Sculpt((-.7,-.2,-.7), (.7,1.1,.7), .018); g = np.random.default_rng(2); S.cap((0,-.1,0), (0,.45,0), .2, 'bark', r2=.17, disp=lambda x, y, z: .02*noise(x, y*.3, z, .1)); [S.cap((np.cos(a)*.1,.4,np.sin(a)*.1), (np.cos(a)*.13,g.uniform(.5,.9),np.sin(a)*.13), .05, 'straw', r2=.008) for a in np.arange(9)*.7]; [S.cap((0,.25,0), (np.cos(a)*.45,-.08,np.sin(a)*.45), .1, 'bark', r2=.04, k=.1) for a in np.arange(5)*1.26]; S.bake(name, W, tris=(420, 90), size=256)
def tuft(name, sd, n, hgt, spread, w):
    """Touffe d'herbe : lames triangulaires, couleur modulée par le terrain."""
    g = np.random.default_rng(sd); a = g.uniform(0, 6.283, n); q = spread*np.sqrt(g.random(n)); b = np.stack([np.cos(a)*q, 0*a-.02, np.sin(a)*q], 1); hh = hgt*g.uniform(.5,1.2,n); ln = np.stack([np.cos(a), 0*a, np.sin(a)], 1)*(hh*g.uniform(.15,.6,n))[:,None]; t = g.uniform(0, 6.283, n); s = np.stack([np.cos(t), 0*t, np.sin(t)], 1)*w; up = np.outer(hh, (0,1,0))
    P = np.stack([b-s, b+s, b+ln+up], 1).reshape(-1,3); N = np.tile(A((0,1,0.)), (n*3,1))+np.repeat(ln, 3, 0); N /= np.linalg.norm(N, axis=1, keepdims=True); c = np.tile(A([.55,.55,1.])[:,None]*np.ones(3), (n,1))*np.repeat(g.uniform(.8,1.,n), 3)[:,None]; i = np.arange(n)[:,None]*3; write(name, [(P, N, np.tile(A([(0,0),(1,0),(.5,1)]), (n,1)), np.concatenate([c, c[:,:1]*0+1], 1), np.zeros((n*3,3)), i+A([(0,1,2)]))], 0)
JOBS = {'plinth':(plinth,0), 'corner_stone':(corner,'stone2'), 'corner_beam':(corner,'beam'), 'slab0':(slab,0,0), 'slab1':(slab,1,0), **{f'chimney_{f}':(chimney,f) for f in ('brick','stone','plaster','iron')},
  'span0':(span,0,0), 'span1':(span,1,0), 'span2':(span,2,0), 'span_t':(tspan,0), 'wire':(wire,), 'hedgehog':(hedgehog,), 'crates':(crates,), 'barrels':(barrels,), 'pole':(pole,), 'mine':(small,'mine'), 'grenade':(small,'grenade'), 'bomb':(small,'bomb'), 'plane':(plane,), 'stump':(stump,),
  'tree0':(tree,3,7,'rond'), 'tree1':(tree,11,6.2,'rond'), 'tree2':(tree,5,9.5,'fuseau'), 'tree3':(tree,7,8.5,'conifere'), 'tree4':(tree,9,6.5,'mort'),
  'tree5':(tree,17,8.0,'bouleau'), 'tree6':(tree,23,9.0,'pin'), 'tree7':(tree,31,7.2,'saule'), 'tree8':(tree,37,9.2,'cypres'), 'tree9':(tree,43,2.9,'buisson'),
  'grass0':(tuft,1,26,.3,.34,.016), 'grass1':(tuft,2,18,.55,.25,.02), 'grass2':(tuft,3,34,.2,.42,.014)}
def variants(jobs, n, count, f, *a):
    """Variantes `n`, `n-1`, `n-2`… : le pont Rust en tire une par exemplaire."""
    for k in range(count): jobs[n if k == 0 else f'{n}-{k}'] = (f, *a, k)
for s in SKINS:
    for st in range(3): variants(JOBS, f'solid_{s}{st}', (1,3,3)[st], panel, 'solid', s, st)
    for st in range(2): variants(JOBS, f'window_{s}{st}', 3 if st else 2 if s in ('plaster','brick') else 1, panel, 'window', s, st); variants(JOBS, f'door_{s}{st}', 1, panel, 'door', s, st); JOBS[f'gable_{s}{st}'] = (gable, s, st)
for m in ('tile','slate','iron'):
    for st in range(2): variants(JOBS, f'roof_{m}{st}', 3 if st or m != 'iron' else 1, roof, m, st)
for n, f in (('sandbag', bags), ('wall', dwall)): variants(JOBS, n, 2, f, False); variants(JOBS, n+'_x', 2, f, True)
# la graine des gravats vient du nom : `k` ne sert qu'à le distinguer
for m, a, b in (('brick',(BR,'brick'),(420,8)), ('stone',(ST,'stone'),(380,5)), ('wood',(WD,None),(240,12))):
    variants(JOBS, f'pile_{m}', 4, pile, *a, 1.25, .85, *((.5,90,5) if m == 'wood' else (.62,150,3))); variants(JOBS, f'ruin_{m}', 3, pile, *a, 2.7, 2.5, .9 if m == 'wood' else 1.15, *b)
