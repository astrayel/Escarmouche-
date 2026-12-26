"""Immeuble mansardé : pièces de sim/src/plan.rs (`mansard`). Façade en z=0, l'intérieur vers -z ; cotes en mètres."""
from basilique import *
P.update({'taille':('#bfb49b',.9,'bs'), 'crepi':('#7f6f5f',.95), 'crepi2':('#b9b19f',.95), 'beton':('#8d877b',.95), 'plaque':('#69727a',.5), 'tasseau':('#939ba1',.45), 'bois':('#3b4a3e',.75), 'cadre':('#d8d0bd',.7), 'mitron':('#a4532f',.85)})
def fini(S, name, clip=None, tris=(3200,1100,300), size=1024): S.D += .03*S.h*np.random.default_rng(1).standard_normal(S.n).astype('f4'); S.bake(name, P, wash=(.1,.35), post=patine, zen=.12, tris=tris, size=size, clip=clip, lap=.8 if clip else 0)
def fenetre(S, x, y, w, h, n=2, m='cadre', dep=.28, imposte=.45, appui=True):
    """Croisée de bois à `n` vantaux et imposte, dans une baie aux angles arrondis."""
    with S.at((x,y,0)):
        S.box((0,h/2,0), (w/2,h/2,dep), None, sub=True, r=.12); S.box((0,h/2,-dep), (w/2,h/2,.03), 'glass'); [S.box((s*(w/2-.03),h/2,-dep+.05), (.05,h/2,.05), m) for s in (-1,1)]; [S.box((0,v,-dep+.05), (w/2,.05,.05), m) for v in (.04,h-imposte,h-.05)]
        [S.box((-w/2+w*i/n,(h-imposte)/2,-dep+.05), (.045,(h-imposte)/2,.05), m) for i in range(1, n)]; appui and S.box((0,-.08,.06), (w/2+.14,.08,.16), 'moulure', r=.02)
def boite(S, x0, x1, y0, y1, d, m):
    """Mur de façade, plancher haut et bas."""
    S.box(((x0+x1)/2,(y0+y1)/2,-.24), ((x1-x0)/2,(y1-y0)/2,.24), m); [S.box(((x0+x1)/2,y,-d/2), ((x1-x0)/2,.12,d/2), 'plank') for y in (y0+.12,y1-.14)]
def devanture(S, x0, x1):
    """Boutique de bois peint, tableau d'enseigne nu, fenêtres d'entresol."""
    c, w = (x0+x1)/2, (x1-x0)/2; S.box((c,3.2,0), (w,3.,.42), None, sub=True); S.box((c,3.45,-.2), (w,.32,.12), 'bois'); S.cap((x0,3.8,-.05), (x1,3.8,-.05), .07, 'bois'); S.box((c,.3,-.2), (w,.32,.12), 'bois'); n = 3
    S.box((c,1.9,-.34), (w,1.4,.03), 'glass'); S.box((c,5.3,-.34), (w,1.,.03), 'glass'); S.box((c,4.15,-.22), (w,.24,.14), 'taille')
    for i in range(n+1): x = x0+.06+(x1-x0-.12)*i/n; S.box((x,1.85,-.24), (.07,1.35,.1), 'bois'); S.box((x,5.3,-.26), (.06,.95,.08), 'cadre')
    S.box((c,2.65,-.24), (w,.05,.08), 'bois'); [S.box((c,y,-.26), (w,.05,.08), 'cadre') for y in (4.42,5.75,6.2)]
def bas_(name, k):
    c = (-3.375,3.375)[k]; S = Sculpt((-3.75,-.35,-6.8), (3.75,7.3,.5), .036)
    with S.at((-c,0,0)):
        boite(S, -6.75, 6.75, 0, 6.9, 6.4, 'taille'); S.box((0,.2,.04), (6.75,.3,.08), 'stone2'); devanture(S, -4.5, -.95); devanture(S, .95, 4.6)
        [S.box((x,3.2,.05), (.24,3.2,.08), 'taille', r=.02) for x in (-6.5,-4.8,-.7,.7,4.88,6.5)]; S.box((0,5.2,.02), (.42,.95,.05), 'moulure'); S.box((-5.65,5.2,.02), (.6,.95,.05), 'moulure')
        S.box((-5.65,1.4,0), (.62,1.45,.4), None, sub=True); S.box((-5.65,1.3,-.34), (.62,1.35,.04), 'chene'); [S.box((-5.65+s*.3,1.1,-.29), (.22,.8,.03), 'chene') for s in (-1,1)]; S.box((-5.65,2.55,-.28), (.6,.22,.02), 'glass'); S.box((-5.65,3.05,.1), (.8,.1,.2), 'moulure'); S.box((5.65,3.2,.02), (.5,2.6,.05), 'moulure')
        S.box((0,6.62,.1), (6.75,.1,.2), 'moulure', r=.03); S.box((0,6.82,.04), (6.75,.1,.12), 'moulure', r=.03)
    fini(S, name, {0:(-3.375,3.375)}, (4200,1300,320))
def etage(name, k):
    c = (k-1)*4.5; S = Sculpt((-2.65,-.3,-6.8), (2.65,5.4,1.1), .032)
    with S.at((-c,0,0)):
        boite(S, -6.75, 6.75, 0, 5.1, 6.4, 'taille')
        for x, w in ((-4.05,1.25),(4.05,1.25),(0,1.3),(-1.1,.55),(1.1,.55)): fenetre(S, x, .55, w, 2.35, 2 if w > 1 else 1)
        for x in (-4.05-.62,-4.05+.62,4.05-.62,4.05+.62,-1.38,1.38): s = 1 if x in (-4.05+.62,4.05+.62,1.38) else -1; [S.box((x+s*(.16+.05*(i%2)),.75+i*.36,.02), (.15+.05*(i%2),.165,.05), 'taille', r=.03) for i in range(6)]
        for x in (-4.05,0,4.05): S.ext([(-.02,2.98),(.12,2.98),(.17,3.45),(-.02,3.45)], x-.12, x+.12, 'moulure'); [S.box((x+i*.42,3.34,.3), (.12,.1,.3), 'moulure', r=.03) for i in np.arange(-1.5,1.6)]
        [S.box((x,2.95,.02), (.72,.05,.04), 'moulure') for x in (-2.5,2.5)]
        S.ext([(-.1,3.42),(.35,3.42),(.72,3.6),(.75,3.78),(-.1,3.95)], -6.75, 6.75, 'moulure'); S.box((0,3.99,.3), (6.75,.03,.4), 'plaque')
        S.box((0,4.5,.0), (6.75,.5,.08), 'taille'); [S.box((x,4.42,.09), (w,.13,.04), 'moulure', r=.02) for x, w in ((-4.6,.38),(-3.6,.38),(-1.1,.32),(-.35,.32),(.4,.32),(1.1,.32),(3.6,.38),(4.6,.38))]; [S.box((x,4.92,.12), (w,.07,.14), 'moulure', r=.02) for x, w in ((-4.4,1.7),(0,2.4),(4.4,1.7))]; [S.box((s*6.5,4.7,.05), (.26,.6,.16), 'moulure', r=.03) for s in (-1,1)]
    fini(S, name, {0:(-2.25,2.25)}, (4200,1300,320))
def comble_(name, k):
    """Brisis de zinc à tasseaux côté place, ardoise sur les flancs et l'arrière, terrasson de zinc."""
    c = (k-1)*4.5; S = Sculpt((-2.6,-.3,-7.4), (2.6,6.7,.35), .034); H = 5.9
    vol = lambda x, y, z: np.maximum(np.maximum(np.maximum((z+.35+y*.33)*.95, (-z-6.9+y*.3)*.95), (np.abs(x)-6.62+y*.22)*.97), np.maximum(y-H, -y))
    with S.at((-c,0,0)):
        S.put(vol, (-6.75,0,-6.95), (6.75,H,0), 'ardoise'); S.put(lambda x, y, z: np.maximum(np.maximum(vol(x, y, z)-.05, -(z+.75+y*.33)), np.abs(x)-6.55+y*.22), (-6.75,.05,-3.4), (6.75,H,0), 'plaque')
        nb = 19; [S.cap((x,.08,-.32), (x,H-.15,-.32-(H-.23)*.33), .05, 'tasseau') for x in np.linspace(-6.2,6.2,nb) if abs(x) < 5.25]; [S.cap((x,.08,-.32), (x,(6.5-abs(x))/.22,-.32-(6.5-abs(x))/.22*.33), .05, 'tasseau') for x in np.linspace(-6.2,6.2,nb) if 5.25 <= abs(x) < 6.4]
        [S.cap((-6.6+y*.22,y,-.31-y*.33), (6.6-y*.22,y,-.31-y*.33), .025, 'tasseau') for y in (1.9,3.9,5.3)]; [S.cap((s*6.6,.1,-.36), (s*(6.6-H*.22),H,-.36-H*.33), .09, 'tasseau') for s in (-1,1)]
        S.cap((-5.4,H,-2.25), (5.4,H,-2.25), .16, 'tasseau'); S.cap((-5.4,H,-5.15), (5.4,H,-5.15), .13, 'tasseau'); [S.cap((s*5.35,H,-2.25), (s*5.35,H,-5.15), .13, 'tasseau') for s in (-1,1)]
        S.put(lambda x, y, z: np.maximum(np.maximum(np.abs(z+3.7)*.2+y-H-.32, np.abs(x)-5.3), H-.1-y), (-5.3,H-.1,-5.2), (5.3,H+.35,-2.2), 'plaque'); S.box((0,.06,-.15), (6.7,.07,.22), 'zinc')
        for x in (-3.98,3.98):
            with S.at((x,1.25,-.32-1.25*.33), -.32): S.box((0,0,.03), (.4,.48,.08), 'dark'); S.box((0,0,.09), (.32,.4,.05), 'glass')
    fini(S, name, {0:(-2.25,2.25)}, (2600,800,240), 512)
def souche(S, x, z, a, b, y0, y1, n): S.box((x,(y0+y1)/2,z), (a,(y1-y0)/2,b), 'crepi', r=.03); S.box((x,y1,z), (a+.1,.12,b+.1), 'stone2', r=.03); [S.cyl((x+(i-(n-1)/2)*.55*(a > b),y1+.1,z+(i-(n-1)/2)*.55*(a <= b)), (x+(i-(n-1)/2)*.55*(a > b),y1+.62,z+(i-(n-1)/2)*.55*(a <= b)), .19, 'mitron', r2=.14, hole=.1) for i in range(n)]
def flanc(name): S = Sculpt((-3.9,-.3,-2.6), (3.9,18.7,.6), .055); S.box((0,5.9,-.22), (3.5,5.95,.22), 'crepi'); S.box((0,11.85,-.15), (3.5,.1,.3), 'zinc'); souche(S, -2.2, .02, .75, .3, 0, 13.9, 2); souche(S, .9, -1.1, .45, .35, 11.5, 17.3, 1); S.box((-3.3,5.9,-.1), (.22,5.95,.18), 'taille'); fini(S, name, None, (3200,1100,300), 512)
def cour(name):
    S = Sculpt((-6.9,-.3,-13.4), (6.9,13.9,.5), .06); S.box((0,6.4,-6.4), (6.5,6.45,6.4), 'crepi2'); S.box((0,12.85,-6.4), (6.55,.14,6.45), 'beton'); S.box((0,13.2,-6.4), (6.5,.25,6.4), 'beton'); S.box((0,13.3,-6.4), (6.25,.22,6.15), 'beton', sub=True)
    [fenetre(S, x, y, 1.1, 1.7) for y in (1.,4.2,7.3,10.2) for x in (-4.4,-1.5,1.5,4.4)]
    for s in (-1, 1):
        with S.at((s*6.5,0,-6.4), 0, s*np.pi/2): [fenetre(S, x, y, 1., 1.6) for y in (4.2,7.3,10.2) for x in (-4,0,4)]
    fini(S, name, None, (6000,1800,360), 512)
def bloc(name, k):
    h = (7.2,7.3)[k]; S = Sculpt((-5.3,-.3,-18.4), (5.3,h+1.5,1.1), .07); wing = 5.8 if k else h; X = lambda x: x-4.6  # abscisses comptées depuis l'angle libre
    S.box((0,h/2,-6.2), (4.6,h/2,6.2), 'crepi'); S.box((X(2.85),wing/2,-15), (2.85,wing/2,3.), 'crepi')
    if k == 0:
        S.box((X(2.2),1.8,.02), (2.2,1.8,.04), 'crepi2'); S.box((0,3.62,.03), (4.6,.05,.06), 'stone2'); [fenetre(S, X(x), y, w, a, 2) for x, y, w, a in ((1.3,1.7,.8,1.2),(2.6,1.7,.8,1.2),(2.1,4.6,1.35,1.3))]
        with S.at((X(6.95),0,.06)): S.box((0,3.45,-.2), (2.25,3.45,.24), 'taille'); devanture(S, -1.75, 1.75); [S.box((s*2.02,3.2,.05), (.22,3.2,.08), 'taille') for s in (-1,1)]; S.box((0,6.62,.1), (2.25,.1,.2), 'moulure'); S.box((0,6.82,.04), (2.25,.1,.12), 'moulure')
    else:
        [fenetre(S, X(x), y, 1.35, 1.35) for x in (2.1,6.7) for y in (.55,3.6)]; S.box((0,h-.7,-6.0), (5.05,.13,6.7), 'beton', r=.03); S.box((0,h-.9,-6.1), (4.85,.1,6.4), 'beton'); S.box((0,h+.05,-6.2), (4.55,.75,6.15), 'crepi'); S.box((0,h+.6,-6.2), (4.3,.5,5.9), 'beton', sub=True); S.box((0,h+.82,-6.2), (4.62,.06,6.2), 'zinc'); S.box((0,h+.9,-6.2), (4.3,.3,5.9), None, sub=True); S.box((X(2.85),wing,-15), (2.95,.12,3.1), 'beton')
    with S.at((-4.6,0,-6.2), 0, -np.pi/2): [fenetre(S, x, y, 1.3, 1.35) for x in (-4,-.3,3.6) for y in ((1.6,4.6) if k == 0 else (.55,3.6))]
    fini(S, name, None, (4200,1400,360), 1024)
JOBS = {**{f'man_bas{k}':(bas_,k) for k in range(2)}, **{f'man_etage{k}':(etage,k) for k in range(3)}, **{f'man_comble{k}':(comble_,k) for k in range(3)}, 'man_flanc':(flanc,), 'man_cour':(cour,), 'man_bloc0':(bloc,0), 'man_bloc1':(bloc,1)}
