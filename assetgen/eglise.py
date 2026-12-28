"""Églises et clochers : travées à lancettes, contreforts, portail, chevet à pans, beffroi et couvertures de clocher. Assemblage : bridge/src/eglise.rs."""
from ville import *; from basilique import P as BP, cordon, faces, gable_, garde, octo, ogive, patine, pinacle, prisme
W.update({k: BP[k] for k in ('vitrail', 'moulure', 'ombre', 'plomb', 'chene', 'pierre')}); W.update({'tuile':('#a9492b',.8,'sl'), 'ardoise':('#565c69',.65,'sl')})
def cintre(w, y0, ys): return lambda x, y, z=0: np.maximum(np.where(y < ys, np.abs(x)-w, np.sqrt(x*x+(y-ys)**2)-w), y0-y)
# demi-largeur, appui, naissance de l'arc ; une baie haute court sur plusieurs étages : pied, milieu, tête
BAIES = {'vit':(ogive, .46, .5, 1.5), 'vitb':(ogive, .46, .5, 9), 'vitm':(ogive, .46, -1, 9), 'vith':(ogive, .46, -1, 1.35), 'porte':(ogive, .62, -.2, 1.15), 'fente':(cintre, .17, .75, 1.75), 'baie':(ogive, .56, .5, 1.42)}
@modular()
def travee(name, kind, skin, st, k):
    """Panneau de 2 x 2,6 m percé d'une baie en pierre de taille."""
    S = Sculpt((-1.5,-.12,-.42), (1.5,2.8,.5), .0165); C = blasts(*HOLES['door' if kind == 'porte' else 'window'][k]) if st else None; shell(S, skin, C, (-1.4,0), (1.4,2.62))
    arc, w, y0, ys = BAIES[kind]; f = arc(w, y0, ys); a, b = max(y0, -.12)-.12, min(ys+1.74*w, 2.7)+.12; big = w > .3; S.cut = C
    prisme(S, lambda x, y, z: np.maximum(f(x, y)-.13, y0-.02-y), w+.13, a, b, -.06, .045, 'moulure'); prisme(S, f, w, a, b, -.34, .1, 'moulure', True)
    big and prisme(S, lambda x, y, z: np.abs(f(x, y)-.1)-.03, w+.14, a, b, .02, .075, 'moulure')
    y0 > 0 and S.ext([(-.2,y0-.14),(.13,y0-.14),(.13,y0-.08),(-.05,y0+.03),(-.2,y0+.03)], -w-.16, w+.16, 'moulure')
    m = {'porte':'chene', 'fente':'ombre', 'baie':'ombre'}.get(kind, 'vitrail'); prisme(S, f, w, a, b, -.26, -.2, m)
    if kind.startswith('vit'):
        S.put(lambda x, y, z: np.maximum(np.maximum(np.abs(x)-.035, f(x, y)), np.abs(z+.17)-.06), (-.04,a,-.24), (.04,b,-.1), 'moulure'); [S.box((0,y,-.19), (w,.012,.02), 'plomb', r=.004) for y in np.arange(max(y0, 0)+.32, min(ys, 2.6), .433)]
        if ys < 3: S.put(lambda x, y, z: np.maximum(np.maximum(np.minimum(np.abs(np.sqrt(x*x+(y-ys-.33)**2)-.15), np.abs(np.sqrt((np.abs(x)-w/2)**2+np.maximum(y-ys+.12, 0)**2)-w/2)+.5*(y < ys-.12))-.03, f(x, y)), np.abs(z+.17)-.05), (-w,a,-.24), (w,b,-.1), 'moulure')
    if kind == 'baie':
        for y in np.arange(y0+.12, b-.2, .24): S.put(lambda x, Y, z, y=y: np.maximum(np.maximum(np.abs(Y-y+(z+.1)*.8)-.024, np.abs(z+.1)-.13), f(x, Y)), (-w,y-.2,-.24), (w,y+.2,.04), 'chene')
    if kind == 'porte': S.box((0,1.0,-.19), (.012,1.2,.02), 'dark', r=.003); [S.box((s*.32,y,-.18), (.25,.03,.015), 'dark', r=.006) for s in (-1,1) for y in (.4,1.2)]; S.box((0,.05,.12), (.85,.08,.24), 'stone', r=.03)
    if skin != 'stone': [S.box((s*(w+.17+.05*(i%2)),y,.012), (.1+.05*(i%2),.13,.03), 'moulure', r=.015) for s in (-1,1) for i, y in enumerate(np.arange(max(y0, 0)+.14, min(ys, 2.6), .28))] if big else None
    S.cut = None; fin(S, name, C, (2000, 480, 130))
def poser(S, name, C=None, tris=(1400,420,120), size=512, wash=(.08,.3), **k):
    S.D += .03*S.h*np.random.default_rng(1).standard_normal(S.n).astype('f4'); brule = scorch(C)
    def post(p, n, c, r, kind): c, r = patine(p, n, c, r, kind, (.25,.2)); return brule(p, n, c, r, kind) if C else (c, r)
    S.bake(name, W, wash=wash, zen=.12, post=post, tris=tris, size=size, **k)
def contrefort(name, tete):
    """Un étage de contrefort ; la tête finit en glacis sous l'égout."""
    S = Sculpt((-.4,-.15,-.15), (.4,2.75,.75), .016); S.ext([(-.05,-.05),(.5,-.05),(.5,1.55),(.02,2.3),(-.05,2.3)] if tete else [(-.05,-.05),(.55,-.05),(.55,2.2),(.4,2.6),(-.05,2.62)], -.18, .18, 'pierre', disp=lambda x, y, z: .012*(np.abs((y/.325) % 1-.5) > .46))
    S.ext([(.42,1.5),(.56,1.5),(.56,1.58),(.04,2.36),(-.05,2.36)] if tete else [(.4,2.15),(.62,2.15),(.62,2.22),(.42,2.6),(.3,2.6)], -.215, .215, 'moulure'); poser(S, name, tris=(420,120,50), size=256)
def portail_(name):
    """Portail à voussures en saillie sous gâble."""
    S = Sculpt((-1.5,-.2,-.2), (1.5,4.2,.8), .02); w, ys = .72, 1.55; f = ogive(w, -.2, ys); top = ys+1.74*w; S.put(lambda x, y, z: np.maximum(np.maximum(np.abs(x)-1.28, (np.abs(x)*1.35+y-3.75)*.6), np.maximum(-.1-y, np.abs(z-.2)-.28)), (-1.3,-.1,-.08), (1.3,3.75,.5), 'pierre')
    for i in range(3): e = .13*(2-i); prisme(S, lambda x, y, z, e=e: f(x, y)-e, w+e, -.1, top+e*1.8, .36-.12*i, .7, 'moulure', True); prisme(S, lambda x, y, z, e=e: np.abs(f(x, y)-e)-.035, w+e+.04, 0, top+e*1.8+.1, .36-.12*i, .43-.12*i, 'moulure')
    prisme(S, f, w, -.1, top, .04, .1, 'pierre'); S.box((0,.76,.11), (w*.97,.78,.04), 'chene', disp=lambda x, y, z: .012*(np.abs((x*6) % 1-.5) > .43)); S.box((0,.76,.15), (.015,.78,.02), 'dark', r=.004); [S.box((s*.36,y,.16), (.3,.03,.015), 'dark', r=.006) for s in (-1,1) for y in (.35,1.2)]; S.box((0,ys+.04,.16), (w,.07,.08), 'moulure')
    [S.cap((s*1.3,2.02,.34), (0,3.8,.34), .07, 'moulure') for s in (-1,1)]; S.box((0,3.98,.34), (.04,.2,.04), 'moulure'); S.box((0,4.02,.34), (.14,.04,.04), 'moulure'); S.cap((0,2.98,.42), (0,3.0,.56), .14, 'moulure', r2=.1); [S.box((0,-.02+.1*i,.62-.14*i), (1.25-.12*i,.06,.16), 'stone', r=.02) for i in range(2)]; poser(S, name, tris=(2600,700,180))
def rose(name):
    S = Sculpt((-1.2,-1.2,-.12), (1.2,1.2,.25), .014); S.cyl((0,0,-.06), (0,0,.06), .86, 'vitrail'); S.tor((0,0,.08), .9, .09, 'moulure', (0,0,1)); S.tor((0,0,.04), 1.04, .06, 'moulure', (0,0,1)); S.tor((0,0,.07), .26, .035, 'moulure', (0,0,1))
    for i in range(8): a = i*np.pi/4; c, s = np.cos(a), np.sin(a); S.cap((c*.26,s*.26,.07), (c*.86,s*.86,.07), .028, 'moulure'); a += np.pi/8; S.tor((np.cos(a)*.62,np.sin(a)*.62,.07), .17, .026, 'moulure', (0,0,1))
    poser(S, name, tris=(1500,380,90), size=256)
def horloge(name):
    S = Sculpt((-.85,-.85,-.1), (.85,.85,.2), .011); S.cyl((0,0,-.05), (0,0,.05), .62, 'cadran'); S.tor((0,0,.05), .66, .07, 'moulure', (0,0,1)); [S.box((np.sin(a)*.5,np.cos(a)*.5,.055), (.018 if i%3 else .03,.07,.012), 'dark', r=.004, rot=(0,0,-a)) for i, a in enumerate(np.arange(12)*np.pi/6)]
    [S.cap((0,0,.07), (np.sin(a)*l,np.cos(a)*l,.07), .024, 'dark', r2=.01) for a, l in ((.7,.44),(-2.1,.3))]; S.ell((0,0,.07), (.04,.04,.03), 'or'); poser(S, name, tris=(700,160,50), size=256)
def ceinture(name):
    """Cordon d'un étage de clocher."""
    S = Sculpt((-2.4,-.2,-2.4), (2.4,.25,2.4), .03)
    for R in faces(S):
        with R: cordon(S, 2.16, 0, 2.0, .09, .16)
    poser(S, name, tris=(260,90,40), size=256)
def croix(S, y, h=.55, coq=True):
    S.cyl((0,y-.3,0), (0,y+h*2,0), .035, 'dark'); S.box((0,y+h*1.25,0), (h*.55,.03,.03), 'dark', r=.01); S.ell((0,y,0), (.13,.13,.13), 'or')
    if coq: S.ell((0,y+h*2+.13,0), (.2,.1,.035), 'or'); S.cap((.14,y+h*2+.18,0), (.2,y+h*2+.32,0), .05, 'or', r2=.035); S.cap((-.14,y+h*2+.16,0), (-.27,y+h*2+.34,0), .06, 'or', r2=.02)
def pignon_(name, skin, st):
    """Pignon de nef : rampants découverts, oculus, croix. Largeur 6 m, faîte à 4,2 m."""
    H = 4.2; S = Sculpt((-3.5,-.12,-.42), (3.5,H+1.35,.35), .026); C = blasts((-1.1,2.1,0,1.1),(1.9,.6,0,.5)) if st else None; shell(S, skin, C, (-3,0), (3,H), top=lambda x: H*(1-np.abs(x)/3)-.03); S.cut = C
    with S.at((0,1.55,0)): S.cyl((0,0,-.35), (0,0,.1), .42, 'moulure', sub=True); S.cyl((0,0,-.26), (0,0,-.2), .42, 'vitrail'); S.tor((0,0,.02), .5, .07, 'moulure', (0,0,1)); [S.box((0,0,-.17), e, 'moulure') for e in ((.42,.03,.04),(.03,.42,.04))]
    for s in (-1,1):
        with S.at((s*1.5,H/2+.12,-.12), 0, 0, -s*np.arctan2(H, 3)): S.box((0,0,0), (np.hypot(3, H)/2+.08,.09,.26), 'moulure', r=.02)
        S.box((s*3.06,.12,-.12), (.2,.2,.28), 'moulure', r=.03)
    S.box((0,H+.24,-.12), (.17,.22,.17), 'moulure', r=.03); S.box((0,H+.82,-.12), (.055,.42,.055), 'moulure'); S.box((0,H+.92,-.12), (.26,.055,.055), 'moulure'); S.cut = None; S.bake(name, W, wash=(.05,.16), post=scorch(C), zen=.12, tris=(2000, 480, 130), size=512)
RANGS = lambda x, y, z: .024*((y/.2) % 1)
def bandes(S, f, lo, hi, m): S.put(lambda x, y, z: f(x, y, z)+RANGS(x, y, z), lo, hi, m)
@modular()
def toiture(name, m, st, k):
    """Pan de nef de 2 m : faîte à 4,2 m en z=0, égout en z=3,3."""
    H = 4.2; q = H/3; c = 1/np.hypot(q, 1); S = Sculpt((-1.4,-.75,-.3), (1.4,H+.4,3.6), .024); C = blasts(*(((-.3,2.0,1.7,.9),(.9,3.7,.3,.45)), ((.35,3.0,.8,.85),(-.85,.7,2.5,.45)))[k]) if st else None; S.cut = None if C is None else (lambda x, y, z: C(x, y, z)+.35)
    [S.ext([(0,H-.12),(3.2,-.4),(3.2,-.55),(0,H-.3)], x-.05, x+.05, 'beam') for x in (-.667,0,.667)]; S.cut = C; bandes(S, lambda x, y, z: np.maximum(np.abs((y-H+z*q)*c)-.06, np.maximum(-.42-y, -z)), (-1.35,-.42,0), (1.35,H,3.35), m)
    S.cap((-1.35,H+.03,0), (1.35,H+.03,0), .1, 'zinc' if m == 'ardoise' else m); S.cyl((-1.35,-.5,3.34), (1.35,-.5,3.34), .06, 'zinc'); S.cut = None; poser(S, name, C, (1300,420,120), clip={0:(-1,1)}, lap=1.6)
def croupe_(name, m, st):
    """Pan de croupe du chevet : base de 2,6 m à 2,25 m de l'axe, sommet à 3,2 m."""
    H, a, t = 3.2, 2.25, np.tan(np.pi/6); k = H/a; c = 1/np.hypot(k, 1); S = Sculpt((-1.8,-.7,-.3), (1.8,H+.4,2.9), .024); C = blasts((.2,1.1,1.5,.9)) if st else None; S.cut = C
    bandes(S, lambda x, y, z: np.maximum(np.abs((y-H+z*k)*c)-.06, np.maximum((np.abs(x)-z*t-.02)*.87, np.maximum(-.42-y, -z))), (-1.6,-.42,0), (1.6,H,2.62), m); [S.cap((0,H,0), (s*2.6*t,H-2.6*k+.03,2.6), .07, 'zinc' if m == 'ardoise' else m) for s in (-1,1)]
    S.cyl((-1.46,-.5,2.6), (1.46,-.5,2.6), .06, 'zinc'); S.box((0,-.24,2.27), (1.34,.12,.07), 'moulure'); S.cut = None; poser(S, name, C, (1300,420,120))
def coiffe(name, f, st):
    """Couverture de clocher sur une base de 4 m, corniche à modillons comprise."""
    top = dict(fleche=10.2, pavillon=5.6, bulbe=8.2, batiere=5., terrasse=3.6)[f.__name__]; S = Sculpt((-2.6,-.55,-2.6), (2.6,top,2.6), .042); C = blasts((1.3,1.3,1.3,1.3)) if st else None; S.cut = C
    S.box((0,.02,0), (2.3,.12,2.3), 'moulure', r=.03); S.box((0,-.14,0), (2.16,.08,2.16), 'moulure', r=.02)
    for R in faces(S):
        with R: [S.box((x,-.32,2.1), (.08,.12,.1), 'moulure', r=.02) for x in np.arange(-1.8,1.9,.45)]
    f(S); S.cut = None; poser(S, name, C, (3400,1100,300), 1024)
def fleche(S):
    """Flèche octogonale d'ardoise à égouts retroussés, quatre lucarnes, coq."""
    bandes(S, lambda x, y, z: np.minimum(np.maximum(octo(x, z)-1.86*(1-(y-.1)/8.2), np.abs(y-4.2)-4.1)*.97, np.maximum((np.maximum(np.abs(x), np.abs(z))-2.3+(y-.1)*1.25-.25*np.clip(.5-y, 0, .5))*.62, .1-y)), (-2.4,.1,-2.4), (2.4,8.3,2.4), 'ardoise')
    for i in range(8):
        with S.at((0,0,0), 0, (i+.5)*np.pi/4): S.cap((0,1.0,1.79), (0,8.3,.04), .045, 'plomb', r2=.03)
    for R in faces(S):
        with R: S.box((0,2.35,1.22), (.27,.42,.42), 'ardoise', r=.02); S.box((0,2.3,1.63), (.17,.32,.03), 'ombre', r=.01); [S.box((0,y,1.65), (.17,.02,.03), 'chene', r=.005) for y in (2.08,2.22,2.36,2.5)]; S.put(lambda x, y, z: np.maximum(np.maximum((np.abs(x)*1.7+y-3.4)*.5, np.abs(z-1.2)-.55), 2.72-y), (-.4,2.72,.65), (.4,3.4,1.75), 'ardoise')
    croix(S, 8.4)
def pavillon(S):
    """Toit en pavillon de tuiles, coyaux à l'égout."""
    bandes(S, lambda x, y, z: np.maximum((np.maximum(np.abs(x), np.abs(z))-np.interp(y, (.1,.6,4.0), (2.45,1.98,.02)))*.86, np.maximum(.1-y, y-4.)), (-2.5,.1,-2.5), (2.5,4.,2.5), 'tuile')
    for i in range(4):
        with S.at((0,0,0), 0, (i+.5)*np.pi/2): S.tube([(0,.14,3.44),(0,.62,2.79),(0,4.0,.03)], .08, 'tuile')
    croix(S, 4.1, .4)
def bulbe(S):
    """Clocher à bulbe : dôme galbé, lanternon ajouré, petit dôme."""
    ys = (.1,.5,1.0,1.6,2.2,2.8,3.3,3.6,4.8,4.9,5.2,5.6,6.0,6.5); rs = (2.1,1.9,1.98,2.0,1.72,1.2,.86,.8,.8,.98,.98,.8,.4,.04)
    bandes(S, lambda x, y, z: np.minimum(np.maximum((octo(x, z)-np.interp(y, ys, rs))*.7, np.abs(y-3.3)-3.2), np.maximum((np.maximum(np.abs(x), np.abs(z))-2.32+(y-.1)*1.6)*.53, .1-y)), (-2.35,.1,-2.35), (2.35,6.5,2.35), 'ardoise')
    for i in range(8):
        with S.at((0,0,0), 0, (i+.5)*np.pi/4): S.tube([(0,y,r*1.075) for y, r in zip(ys[1:8], rs[1:8])], .045, 'zinc'); S.tube([(0,y,r*1.075) for y, r in zip(ys[9:], rs[9:])], .035, 'zinc')
        with S.at((0,0,0), 0, i*np.pi/4): S.box((0,4.2,.74), (.19,.44,.12), 'ombre', r=.04)
    [S.put(lambda x, y, z: np.maximum(octo(x, z)-r, np.abs(y-h)-.06), (-r,h-.06,-r), (r,h+.06,r), 'zinc') for h, r in ((3.62,.95),(4.84,1.05))]; croix(S, 6.6, .42)
def batiere(S):
    """Toit en bâtière entre deux pignons de pierre."""
    bandes(S, lambda x, y, z: np.maximum((np.abs(z)*1.55+y-3.6)*.54, np.maximum(.1-y, np.abs(x)-1.95)), (-1.95,.1,-2.4), (1.95,3.6,2.4), 'tuile'); S.cap((-1.9,3.6,0), (1.9,3.6,0), .1, 'tuile')
    for s in (-1,1):
        S.put(lambda x, y, z: np.maximum((np.abs(z)*1.55+y-3.85)*.54, np.maximum(.1-y, np.abs(x-s*1.95)-.16)), (s*1.95-.16,.1,-2.42), (s*1.95+.16,3.85,2.42), 'pierre'); S.box((s*2.05,1.5,0), (.1,.5,.2), 'ombre', r=.05); S.box((s*1.95,4.15,0), (.05,.4,.05), 'moulure'); S.box((s*1.95,4.25,0), (.05,.05,.24), 'moulure')
def terrasse(S):
    """Terrasse de tour gothique : balustrade ajourée, pinacles."""
    S.box((0,.14,0), (2.1,.06,2.1), 'plomb', r=.01)
    for R in faces(S):
        with R: garde(S, 2.05, .1, 2.1, .85)
    [pinacle(S, (x,.05,z), .24, 2.9) for x in (-2.05,2.05) for z in (-2.05,2.05)]
JOBS = {'contrefort0':(contrefort,False), 'contrefort1':(contrefort,True), 'portail':(portail_,), 'rose':(rose,), 'horloge':(horloge,), 'ceinture':(ceinture,)}
for st in range(2):
    for s in ('plaster','stone','brick'): JOBS[f'pignon_{s}{st}'] = (pignon_, s, st); [variants(JOBS, f'{b}_{s}{st}', 1, travee, b, s, st) for b in BAIES]
    for f in (fleche, pavillon, bulbe, batiere, terrasse): JOBS[f'spire_{f.__name__}{st}'] = (coiffe, f, st)
    for m in ('ardoise','tuile'): variants(JOBS, f'toiture_{m}{st}', 2, toiture, m, st); JOBS[f'croupe_{m}{st}'] = (croupe_, m, st)
