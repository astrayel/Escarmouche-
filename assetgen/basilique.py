"""Basilique de Saint-Nicolas-de-Port : pièces de sim/src/plan.rs (`parts`). Repère d'une pièce : façade vers +z, base en y=0 ; cotes en mètres."""
from world import *
P = {**W, 'pierre':('#b8aa8a',.9,'bs'), 'moulure':('#a89a7c',.9,'bs'), 'ombre':('#1d2228',.35), 'vitrail':('#2c3a4c',.22), 'plomb':('#3a3d40',.5), 'abat':('#4d5358',.75), 'ardoise':('#5a5a58',.7,'sl'), 'chene':('#54351f',.85)}
def patine(p, n, c, r, kind, sl=(.4,.3)):
    """Assises de pierre, rangs d'ardoise, coulures et salissures, communs à toutes les pièces."""
    x, y, z = p.T; u = np.where(np.abs(n[:,0]) > np.abs(n[:,2]), z, x)
    def tile(w, h, g, amp, k):
        row = np.floor(y/h); a = u/w+.5*(row%2); f = np.minimum(np.minimum(a%1, 1-a%1)*w, np.minimum(y/h%1, 1-y/h%1)*h); t = np.sin(np.floor(a)*127.1+row*311.7)*43758.5; return (1+amp*((t%1)-.5))*(1-k*np.clip(1-f/g, 0, 1))
    m = np.where(kind == 'bs', tile(.95, .45, .05, .26, .3), np.where(kind == 'sl', tile(*sl, .2*sl[1], .4, .35), 1.)); c = c*m[:,None]
    s = (kind == 'bs')*np.clip(noise(x*2.2, y*.22, z*2.2, 1.1)-.25, 0, 1)*.5*(np.abs(n[:,1]) < .5); c = c*(1-s[:,None])+np.array([.06,.055,.045])*s[:,None]; g = (kind == 'bs')*np.clip(n[:,1], 0, 1)*.45; return c*(1-g[:,None])+np.array([.09,.095,.07])*g[:,None], r
def fini(S, name, tris=(6000,2200,600), size=1024):
    S.D += .03*S.h*np.random.default_rng(1).standard_normal(S.n).astype('f4')  # des faces rigoureusement planes bloquent la simplification
    S.bake(name, P, wash=(.18,.6), post=patine, zen=.12, tris=tris, size=size)
def ogive(w, y0, ys):
    """Baie en tiers-point : demi-largeur, appui, naissance de l'arc ; la clé est à ys + 1,73 w."""
    return lambda x, y, z=0: np.maximum(np.where(y < ys, np.abs(x)-w, np.sqrt((np.abs(x)+w)**2+(y-ys)**2)-2*w), y0-y)
def prisme(S, f, w, y0, y1, z0, z1, m, sub=False): S.put(lambda x, y, z: np.maximum(f(x, y, z), np.abs(z-(z0+z1)/2)-(z1-z0)/2), (-w,y0,z0), (w,y1,z1), m, sub=sub)
def baie(S, x, z, w, y0, ys, n=2, m='vitrail', dep=.6, crochet=True):
    """Fenêtre à meneaux et remplage flamboyant, percée dans un mur dont le nu est en z."""
    f = ogive(w, y0, ys); top = ys+1.74*w; k = .075
    with S.at((x,0,z)):
        for i, e in enumerate((.3,.12)): prisme(S, lambda X, Y, Z, e=e: f(X, Y)-e, w+e+.05, y0-.4, top+.7, -.18-.25*i, .3, 'moulure', True)
        prisme(S, f, w, y0, top, -dep, .3, 'moulure', True); prisme(S, f, w, y0, top, -dep-.05, -dep+.1, m)
        cel = 2*w/n; l = [ogive(cel/2, y0, ys-cel*.35) for _ in range(n)]
        def trame(X, Y, Z):
            d = np.minimum.reduce([np.abs(l[i](X+w-cel*(i+.5), Y))-k for i in range(n)]); r = w*.36; cy = ys+w*.62
            d = np.minimum(d, np.abs(np.sqrt(X*X+(Y-cy)**2)-r)-k)
            for s in (-1, 1): d = np.minimum(d, np.abs(np.sqrt((X-s*w*.42)**2+(Y-ys-w*.12)**2)-w*.24)-k*.8)
            return np.maximum(np.maximum(d, f(X, Y)), np.abs(Z+dep-.16)-.12)
        S.put(trame, (-w,y0,-dep), (w,top,-dep+.35), 'moulure')
        if m == 'abat':
            for y in np.arange(y0+.3, top-.4, .55): S.put(lambda X, Y, Z, y=y: np.maximum(np.maximum(np.abs(Y-y+(Z+dep-.2)*.9)-.05, np.abs(Z+dep-.2)-.22), f(X, y+0*Y)), (-w,y-.4,-dep), (w,y+.4,-dep+.45), 'chene')
        else: [S.box((0,y,-dep+.1), (w*.98 if y < ys else w*.55,.03,.04), 'plomb') for y in np.arange(y0+1.2, ys, 1.4)]
        S.ext([(-.2,y0-.45),(.32,y0-.45),(.32,y0-.3),(-.1,y0+.05)], -w-.35, w+.35, 'moulure')
        if crochet: gable_(S, w+.15, ys+w*.75, w*1.75)
def gable_(S, w, y, h, z=.28):
    """Gâble ajouré à crochets et fleuron."""
    for s in (-1, 1): S.cap((s*w,y,z), (0,y+h,z), .13, 'moulure', r2=.1); [S.ell((s*w*(1-t)+s*.12,y+h*t+.1,z), (.14,.12,.14), 'moulure') for t in np.arange(.15,.95,.2)]
    S.cap((0,y+h,z), (0,y+h+.8,z), .1, 'moulure', r2=.05); S.ell((0,y+h+.55,z), (.26,.13,.2), 'moulure')
def cordon(S, w, y, z, h=.22, d=.3): S.ext([(z-.3,y-h),(z+d*.4,y-h),(z+d,y),(z+d,y+h*.6),(z-.3,y+h)], -w, w, 'moulure')
def pinacle(S, p, a, h):
    x, y, z = p; S.box((x,y+h*.22,z), (a,h*.22,a), 'pierre', r=.03); S.box((x,y+h*.45,z), (a*1.25,h*.02+.05,a*1.25), 'moulure')
    S.put(lambda X, Y, Z: np.maximum(np.maximum(np.abs(X-x), np.abs(Z-z))-a*(1-(Y-y-h*.45)/(h*.52)), y+h*.45-Y), (x-a,y+h*.45,z-a), (x+a,y+h,z+a), 'moulure')
    for t in (.15,.38,.6): e = a*(1-t); [S.ell((x+i*e,y+h*(.45+.52*t),z+j*e), (.11,)*3, 'moulure') for i in (-1,1) for j in (-1,1)]
    S.ell((x,y+h*.97,z), (.15,.11,.15), 'moulure')
def garde(S, w, y, z, h=1.2):
    """Balustrade ajourée."""
    S.box((0,y+.1,z), (w,.1,.16), 'moulure'); S.box((0,y+h,z), (w,.09,.16), 'moulure'); n = max(2, round(2*w/.62)); c = 2*w/n
    S.put(lambda x, y_, Z: np.maximum(np.maximum(.07-np.abs(np.sqrt(((x+w)%c-c/2)**2+(y_-y-h*.55)**2)-c*.4)*-1-.14, np.abs(Z-z)-.1), np.abs(x)-w), (-w,y+.1,z-.1), (w,y+h,z+.1), 'moulure')
def contrefort(S, x, z0, z1, h, a=.7, fin=True):
    """Trois ressauts à glacis."""
    for i, (y0, y1) in enumerate(((0,.42),(.42,.75),(.75,1.))):
        e = (z1-z0)*(1-.2*i); S.ext([(z0-.2,h*y0-.05),(z0+e,h*y0-.05),(z0+e,h*y1-.7),(z0+e*.78,h*y1),(z0-.2,h*y1)], x-a*(1-.08*i), x+a*(1-.08*i), 'pierre'); S.ext([(z0+e*.5,h*y1-.35),(z0+e+.1,h*y1-.85),(z0+e+.1,h*y1-.7),(z0+e*.7,h*y1+.05),(z0+e*.5,h*y1+.05)], x-a, x+a, 'moulure')
    S.box((x,.55,(z0+z1)/2), (a+.14,.6,(z1-z0)/2+.14), 'pierre', r=.05)
faces = lambda S, n=4: (S.at((0,0,0), 0, i*2*np.pi/n) for i in range(n))
def statue(S, p, h, m='pierre'): x, y, z = p; S.cap((x,y,z), (x,y+h*.72,z), h*.17, m, r2=h*.12); S.ell((x,y+h*.84,z), (h*.075,h*.1,h*.08), m); S.cap((x,y+h*.9,z), (x,y+h*1.03,z), h*.075, m, r2=h*.02); S.cap((x+h*.2,y,z+.05), (x+h*.2,y+h*.95,z+.05), h*.02, m); S.cap((x+h*.1,y+h*.6,z+.05), (x+h*.2,y+h*.62,z+.08), h*.05, m)
def porte(S, w, ys, z, double):
    """Portail à voussures : ébrasement par retraits, tympan, vantaux."""
    f = ogive(w, 0, ys); top = ys+1.74*w
    for i in range(4): e = .28*(3-i); prisme(S, lambda X, Y, Z, e=e: f(X, Y)-e, w+e, -.1, top+e*1.8+.1, z-.35*(i+1), z+.6, 'moulure', True); prisme(S, lambda X, Y, Z, e=e: np.maximum(np.abs(f(X, Y)-e)-.07, .5-Y), w+e+.1, .5, top+e*1.8+.2, z-.35*(i+1), z-.35*i-.08, 'moulure')
    b = z-1.4; prisme(S, f, w, 0, top, b-.05, b+.12, 'pierre'); S.box((0,ys*.5,b+.12), (w*.96,ys*.5,.05), 'chene', disp=lambda x, y, z: .03*(np.abs((x*3) % 1-.5) > .42)); [S.box((0,y,b+.18), (w*.94,.06,.03), 'dark') for y in (ys*.2,ys*.55,ys*.85)]; S.box((0,ys+.08,b+.2), (w,.16,.14), 'moulure')
    if double: S.box((0,ys*.5,b+.3), (.2,ys*.5,.2), 'moulure'); statue(S, (0,ys*.42,b+.55), ys*.42); [statue(S, (x,ys+.25,b+.3), .95) for x in (-.9,0,.9)]
    else: [statue(S, (x,ys+.25,b+.25), .8) for x in (-.5,.5)]
    [S.box((s*(w+.75),1.,z+.12), (.2,1.,.2), 'pierre') for s in (-1,1)]; [statue(S, (s*(w+.75),2.05,z+.14), 1.5) for s in (-1,1)]
def tour(name, h, k):
    S = Sculpt((-7.3,-.3,-7.3), (7.3,h+(3.6 if k == 2 else .5),7.3), .066); S.box((0,h/2,0), (5.75,h/2+.05,5.75), 'pierre', r=.03)
    for q, R in enumerate(faces(S)):
        with R:
            a = (1.05,.95,.8)[k]; z1 = (6.95,6.6,6.3)[k]; [S.box((s*(5.75-a+.2),h/2,z1-1), (a,h/2+.02,1.), 'pierre', r=.04) for s in (-1,1)]
            for y in ([h*.55,h-.35] if k < 2 else [h-.35]): cordon(S, 5.9, y, 5.85, d=.42)
            [S.ext([(z1-.3,y-.5),(z1+.18,y-.5),(z1+.18,y-.3),(z1-.25,y+.35)], s*(5.95-a)-a-.08, s*(5.95-a)+a+.08, 'moulure') for s in (-1,1) for y in (h*.55,h-.3)]
            if k == 0:
                S.box((0,.6,5.9), (5.9,.65,.3), 'pierre', r=.06)
                if q == 0: S.box((0,4.2,5.9), (3.3,4.2,.55), 'pierre'); porte(S, 1.55, 3.6, 6.45, False); gable_(S, 2.7, 6., 4.4, 6.5); cordon(S, 3.3, 8.4, 6.4)
                baie(S, 0, 5.75, 1.75, 13.2, 16.2, 3) if q == 0 else baie(S, 0, 5.75, 1.75, 3.2, 7.2, 3, 'pierre', .35); q and baie(S, 0, 5.75, 1.75, 12.8, 16.2, 3, 'pierre', .35)
            elif k == 1: [baie(S, x, 5.75, 1.15, 13.2, 17.4, 2, 'abat', .6) for x in (-1.9,1.9)]; baie(S, 0, 5.75, 1.6, 2.4, 7.2, 3)
            else: [baie(S, x, 5.75, 1.3, 3.2, 14.8, 2, 'abat', .7) for x in (-1.95,1.95)]; garde(S, 5.6, h, 5.75)
    if k == 2: [pinacle(S, (x,h-.4,z), .48, 3.9) for x in (-5.8,5.8) for z in (-5.8,5.8)]
    fini(S, name, (9000,3600,900), 2048)
def octo(x, z): return np.maximum(np.maximum(np.abs(x), np.abs(z)), (np.abs(x)+np.abs(z))*.7071)
def lanterne(name):
    S = Sculpt((-5.6,-.2,-5.6), (5.6,8.4,5.6), .055); S.put(lambda x, y, z: np.maximum(octo(x, z)-4.5, np.abs(y-4)-4.05), (-4.6,-.1,-4.6), (4.6,8.1,4.6), 'pierre')
    for i, R in enumerate(faces(S, 8)):
        with R: baie(S, 0, 4.5, .95, 1.4, 4.6, 2, 'abat', .5, False); cordon(S, 2.05, .4, 4.5); cordon(S, 2.15, 7.75, 4.55, .3, .55)
        with S.at((0,0,0), 0, (i+.5)*np.pi/4): S.box((0,3.9,4.85), (.3,3.8,.35), 'pierre')
    fini(S, name, (5000,1800,500), 512)
def bulbe(name):
    """Couverture d'ardoise de 1725 : bulbe, lanternon, petit bulbe, croix."""
    ys = [0,.35,1.2,2.4,3.6,4.8,5.9,6.8,7.3,7.5,9.4,9.6,9.9,10.5,11.1,11.7,12.3,13.]; rs = [5.15,5.2,5.45,5.5,5.1,4.2,3.1,2.2,1.85,1.35,1.35,1.9,2.05,2.1,1.6,.8,.35,.12]
    S = Sculpt((-5.8,-.2,-5.8), (5.8,15.2,5.8), .058); S.put(lambda x, y, z: np.maximum((octo(x, z)-np.interp(y, ys, rs))*.72, np.abs(y-6.5)-6.5), (-5.7,0,-5.7), (5.7,13.,5.7), 'ardoise')
    for i in range(8):
        with S.at((0,0,0), 0, (i+.5)*np.pi/4): [S.cap((0,ys[j],rs[j]*1.075), (0,ys[j+1],rs[j+1]*1.075), .09, 'zinc') for j in range(len(ys)-2) if j not in (8,9,10)]
        with S.at((0,0,0), 0, i*np.pi/4): S.box((0,8.4,1.3), (.33,.8,.22), 'ombre', r=.05); S.box((.5,8.45,1.42), (.09,.95,.1), 'zinc')
    [S.put(lambda x, y, z: np.maximum(octo(x, z)-r, np.abs(y-h)-.12), (-r,h-.12,-r), (r,h+.12,r), 'zinc') for h, r in ((.1,5.45),(7.4,2.05),(9.55,2.1))]
    S.cyl((0,12.8,0), (0,15.,0), .07, 'dark'); S.ell((0,13.1,0), (.26,)*3, 'brass'); S.box((0,14.3,0), (.55,.06,.06), 'dark'); fini(S, name, (5000,1800,500), 512)
def portail(name):
    S = Sculpt((-3.1,-.3,-1.4), (3.1,40.5,2.4), .066); S.box((0,15.5,0), (2.95,15.55,.6), 'pierre'); S.box((0,5.5,.7), (2.95,5.5,.7), 'pierre'); porte(S, 1.75, 5., 1.4, True); gable_(S, 2.6, 7.6, 7., 1.45); garde(S, 2.9, 11., 1.2); cordon(S, 2.95, 10.8, 1.3)
    with S.at((0,20.2,.6)):  # rosace
        S.cyl((0,0,-.5), (0,0,.5), 2.5, 'moulure', sub=True); S.cyl((0,0,-.6), (0,0,-.42), 2.5, 'vitrail'); [S.tor((0,0,z), R, r, 'moulure', (0,0,1)) for z, R, r in ((-.1,2.5,.2),(.05,2.72,.12),(-.3,1.05,.1),(-.3,.45,.09))]
        for i in range(12): a = i*np.pi/6; c, s = np.cos(a), np.sin(a); S.cap((c*.45,s*.45,-.3), (c*2.5,s*2.5,-.3), .06, 'moulure'); a += np.pi/12; S.tor((np.cos(a)*1.85,np.sin(a)*1.85,-.3), .42, .065, 'moulure', (0,0,1))
    [baie(S, x, .6, .8, 13., 15., 2, 'pierre', .3, False) for x in (-1.3,1.3)]; cordon(S, 2.95, 24., .6); [baie(S, x, .6, .85, 25.2, 28., 2, crochet=False) for x in (-1.35,1.35)]; cordon(S, 2.95, 30.6, .6); garde(S, 2.9, 31., .7)
    S.ext([(-.45,30.9),(.45,30.9),(.45,31.),(-.45,31.)], -2.9, 2.9, 'pierre'); S.put(lambda x, y, z: np.maximum(np.maximum((np.abs(x)*2.6+y-38.5)*.36, np.abs(z)-.4), 30.9-y), (-2.9,30.9,-.4), (2.9,38.5,.4), 'pierre'); gable_(S, 2.9, 31.1, 7.5, .3); S.box((0,33.2,.35), (.5,.12,.35), 'moulure'); statue(S, (0,33.4,.5), 2.); fini(S, name, (9000,3400,900), 2048)
def bas(name):
    S = Sculpt((-3.8,-.3,6.2), (3.8,20.2,15.6), .06); S.box((0,8.4,13.4), (3.55,8.5,.6), 'pierre', r=.01); S.ext([(6.6,17.),(13.7,16.4),(13.7,16.9),(6.6,18.6)], -3.55, 3.55, 'ardoise'); S.box((0,.6,14.), (3.55,.65,.25), 'pierre'); baie(S, 0, 14., 1.95, 4., 10.4, 4); cordon(S, 3.55, 3., 14.); cordon(S, 3.55, 16.4, 14., .3, .4); garde(S, 3.5, 16.8, 14.1)
    for s in (-1, 1): contrefort(S, s*3.5, 14., 15.3, 16.4, .55); S.box((s*3.55,16.9,14.3), (.3,1.4,.55), 'pierre')
    fini(S, name, (6000,2000,500))
def haut(name):
    S = Sculpt((-3.8,-.2,5.6), (3.8,14.7,15.3), .06); S.box((0,6.5,6.7), (3.55,6.55,.4), 'pierre', r=.01); baie(S, 0, 7.1, 1.8, 1.6, 7.6, 4, crochet=False, dep=.5); cordon(S, 3.55, 12.7, 7.1, .28, .4); garde(S, 3.5, 13., 7.15)
    for s in (-1, 1):
        S.box((s*3.55,6.3,7.4), (.3,6.3,.5), 'pierre'); arc = lambda x, y, z, s=s: np.maximum(np.maximum(np.abs(np.sqrt((z-14.6)**2+(y-1.2)**2)-7.6)-.32, np.abs(x-s*3.55)-.28), np.maximum(z-14.2, 1.-y)); S.put(arc, (s*3.55-.3,1.,6.9), (s*3.55+.3,9.2,14.3), 'pierre')
        S.ext([(7.2,10.4),(14.2,4.4),(14.2,5.),(7.2,11.)], s*3.55-.3, s*3.55+.3, 'moulure'); [S.box((s*3.55,(9.9-(z-7.2)*.857+1.2+np.sqrt(max(0, 57.7-(z-14.6)**2)))/2,z), (.12,max(.1,(9.9-(z-7.2)*.857-1.2-np.sqrt(max(0, 57.7-(z-14.6)**2)))/2+.3),.12), 'moulure') for z in np.arange(8.2,12.4,.8)]
        S.box((s*3.55,1.9,14.2), (.5,2.1,.6), 'pierre'); pinacle(S, (s*3.55,3.6,14.2), .5, 5.)
    fini(S, name, (6000,2000,500))
def pan(S, f, lo, hi, e=.3): S.put(lambda x, y, z: np.maximum(np.abs(y-f(x, z)+e/2)*.55-e*.28, np.maximum(lo[1]-y, np.maximum(lo[2]-z, np.maximum(z-hi[2], np.abs(x)-hi[0])))), lo, hi, 'ardoise')
def comble(name):
    S = Sculpt((-3.8,-.8,-.4), (3.8,11.5,7.6), .055); pan(S, lambda x, z: 11-z*11/7, (-3.52,-.5,0), (3.52,11.,7.3)); S.cap((-3.5,11.,0), (3.5,11.,0), .16, 'zinc'); [S.box((x,11.35,0), (.03,.22,.03), 'dark') for x in np.arange(-3.2,3.3,.8)]
    with S.at((0,3.4,4.9)): S.box((0,.3,0), (.5,.6,.75), 'ardoise'); S.box((0,.25,.72), (.36,.42,.08), 'ombre'); S.put(lambda x, y, z: np.maximum(np.maximum(np.abs(x)*1.6+y-1.75, np.abs(z)-.9)*.6, .85-y), (-.7,.8,-.9), (.7,1.8,.9), 'ardoise')
    fini(S, name, (2200,800,240), 512)
def transept(name):
    S = Sculpt((-9.9,-.3,6.2), (9.9,35.4,16.2), .085); S.box((0,15.5,10.4), (8.75,15.55,4.), 'pierre', r=.03); S.box((0,.6,14.5), (8.9,.65,.25), 'pierre')
    for x in (-4.35,4.35): baie(S, x, 14.4, 2.35, 6.4, 20.5, 4, dep=.7)
    for y in (5.2,28.4): cordon(S, 8.8, y, 14.4, .3, .4)
    for x in (-8.5,0,8.5): contrefort(S, x, 14.4, 15.7, 29., .75); pinacle(S, (x,28.6,14.9), .6, 6.)
    cordon(S, 8.9, 30.7, 14.4, .3, .45); garde(S, 8.8, 31., 14.5, 1.3); fini(S, name, (8000,3000,800), 2048)
def croisee(name):
    S = Sculpt((-9.6,-.8,-.4), (9.6,11.4,15.6), .08); pan(S, lambda x, z: np.minimum(10.5-np.abs(x)*10.5/8.9, (14.6-z)*1.5), (-9.2,-.4,0), (9.2,10.5,14.9)); S.cap((0,10.5,0), (0,10.5,7.6), .17, 'zinc'); [S.cap((0,10.5,7.6), (s*8.9,0,14.6), .13, 'zinc') for s in (-1,1)]; S.cyl((0,10.4,7.6), (0,11.3,7.6), .06, 'dark'); fini(S, name, (3000,1000,300), 512)
def abside(name):
    S = Sculpt((-3.3,-.3,5.8), (3.3,35.2,9.4), .06); S.box((0,15.5,6.95), (2.42,15.55,.45), 'pierre', r=.01); baie(S, 0, 7.4, 1.5, 4.6, 22.4, 3); [cordon(S, 2.45, y, 7.4) for y in (3.4,30.6)]; S.box((0,.6,7.5), (2.45,.65,.2), 'pierre'); garde(S, 2.42, 31., 7.45)
    for s in (-1, 1):
        with S.at((s*2.404,0,7.4), 0, s*np.pi/10): contrefort(S, 0, -.1, 1.25, 29., .55); pinacle(S, (0,28.6,.45), .45, 5.8)
    fini(S, name, (6000,2200,600))
def croupe(name):
    S = Sculpt((-3.,-.8,-.5), (3.,11.5,8.), .055); t = np.tan(np.pi/10); S.put(lambda x, y, z: np.maximum(np.abs(y-11+z*11/7.4+.15)*.55-.085, np.maximum((np.abs(x)-z*t-.05)*.95, np.maximum(-.4-y, -z))), (-2.6,-.5,0), (2.6,11.,7.7), 'ardoise'); [S.cap((0,11.,0), (s*2.404,0,7.4), .12, 'zinc') for s in (-1,1)]; fini(S, name, (1400,500,160), 512)
def fleche(name):
    S = Sculpt((-1.5,-1.3,-1.5), (1.5,8.2,1.5), .03); S.put(lambda x, y, z: np.maximum(octo(x, z)-1.05, np.abs(y-.2)-1.2), (-1.1,-1.2,-1.1), (1.1,1.4,1.1), 'ardoise')
    for i in range(8):
        with S.at((0,0,0), 0, i*np.pi/4): S.box((.38,2.1,.95), (.07,.8,.07), 'zinc')
    S.box((0,2.1,0), (.5,.8,.5), 'ombre'); S.put(lambda x, y, z: np.maximum((octo(x, z)-1.2*np.clip(1-(y-2.9)/3.9, 0, 1)**1.4)*.8, np.abs(y-4.8)-1.9), (-1.25,2.9,-1.25), (1.25,6.75,1.25), 'ardoise'); S.cyl((0,6.4,0), (0,8.,0), .05, 'dark'); S.box((0,7.5,0), (.3,.04,.04), 'dark'); fini(S, name, (1800,600,180), 512)
@modular()
def rail(name, k):
    """Voie ferrée : tronçon de 2 m selon x, écartement de 1,435 m."""
    S = Sculpt((-1.4,-.25,-2.), (1.4,.42,2.), .018); g = np.random.default_rng(k); S.ext([(-1.75,-.2),(1.75,-.2),(1.2,.09),(-1.2,.09)], -1.4, 1.4, 'gravat', disp=lambda x, y, z: .05*noise(x, y, z, .12))
    [S.box((x,.1,0), (.115,.07,1.25), 'beam', r=.02, rot=(0,.02*g.normal(),0)) for x in np.arange(-1.25,1.3,.5)]
    for s in (-1, 1): S.box((0,.19,s*.7175), (1.4,.02,.065), 'rust', r=.008); S.box((0,.25,s*.7175), (1.4,.06,.014), 'rust', r=.006); S.box((0,.31,s*.7175), (1.4,.02,.035), 'iron', r=.01); [S.box((x,.2,s*.7175), (.05,.03,.11), 'dark', r=.01) for x in np.arange(-1.25,1.3,.5)]
    S.bake(name, W, clip={0:(-1,1)}, lap=.8, tris=(700,160), size=512)
JOBS = {'rail':(rail,0), 'rail-1':(rail,1), **{f'bas_tour{k}':(tour,h,k) for k, h in enumerate((21,22,22))}, 'bas_lanterne':(lanterne,), 'bas_bulbe':(bulbe,), 'bas_portail':(portail,), 'bas_bas':(bas,), 'bas_haut':(haut,), 'bas_comble':(comble,), 'bas_transept':(transept,), 'bas_croisee':(croisee,), 'bas_abside':(abside,), 'bas_croupe':(croupe,), 'bas_fleche':(fleche,)}
