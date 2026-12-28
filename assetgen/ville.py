"""Ville des années 1930-1940 : façades, toits, ornements, ouvrages d'industrie et enseignes du catalogue (sim/batiments.json)."""
import json; from PIL import ImageDraw, ImageFont
from world import *; from decor import bk
ICI = os.path.dirname(os.path.abspath(__file__))
W.update({'torchis':('#c9c9c9',.95,'',1), 'cimb':('#a39f94',.93), 'cimb2':('#8d897e',.95), 'bois':('#a8a8a8',.6,'',1), 'or':('#c9a862',.45), 'toile':('#c4c4c4',.9,'',1), 'ecru':('#d6cdb6',.9), 'goudron':('#4a4846',.97), 'pain':('#b0793e',.8), 'rayon':('#3b2c20',.9), 'fonte':('#3d3f42',.5), 'rouille':('#7c4a2e',.8), 'laitier':('#6b5a4e',.95), 'lave':('#e0762a',.7), 'charbon':('#232226',.75), 'sciure':('#c29a5c',.98), 'grume':('#7a5a3c',.95), 'aubier':('#c8a06a',.9), 'planche':('#a97f4e',.9), 'cadran':('#e4decb',.6), 'eau':('#4f6f78',.15), 'gaz':('#6e7f78',.5,'paint')})
grain = lambda s, a: lambda x, y, z: a*noise(x, y, z, s)
def fin(S, name, C=None, tris=(1400, 320, 90), size=512, lap=.8, span=(-1,1), **k): S.bake(name, W, wash=(.05,.16), post=scorch(C), zen=.12, clip={0:span} if span else None, lap=lap if span else 0, tris=tris, size=size, **k)
def beton(S, C, top=None, hi=2.62, w=1.4):
    """Mur de béton banché : lignes de coffrage tous les 65 cm, trous de banche."""
    clip = (lambda x, y: np.maximum(np.maximum(-w-x, x-w), np.maximum(-y, y-hi))) if top is None else (lambda x, y: np.maximum(-y, y-top(x)))
    f = lambda x, y, z: np.maximum(np.maximum(clip(x, y), z), -z-T_)+.012*(np.abs((y/.65) % 1-.5) > .485)+.006*noise(x, y, z, .3)
    S.cut = C; S.put(f, (-w,0,-T_), (w,hi,.02), 'cimt'); S.cut = None
def pans(S, C, kind, hi=2.6):
    """Colombage : sablières, poteaux et écharpes de chêne sur torchis teinté."""
    S.cut = C; o = dict(r=.012, disp=grain(.2, .008))
    [S.box((0,y,.01), (1.4,.075,.055), 'beam', **o) for y in (.08,hi-.08)]; [S.box((x,hi/2,.01), (.07,hi/2,.05), 'beam', **o) for x in (-1,1)]
    if kind == 'solid': S.box((0,1.3,.0), (.06,1.2,.045), 'beam', **o); [S.box((s*.5,1.3,-.005), (.055,1.28,.04), 'beam', rot=(0,0,s*.36), **o) for s in (1,-1)]
    elif kind == 'window': [S.box((s*.56,1.3,.0), (.055,1.25,.05), 'beam', **o) for s in (1,-1)]; [S.box((s*.3,.4,-.005), (.045,.4,.04), 'beam', rot=(0,0,s*.7), **o) for s in (1,-1)]
    else: [S.box((s*.66,1.3,.0), (.055,1.25,.05), 'beam', **o) for s in (1,-1)]
    S.cut = None
MURS = {'solid':None, 'window':(1.45,.62,.42), 'door':(1.0,1.0,.5), 'tall':(1.42,.92,.6)}
@modular()
def mur(name, kind, skin, st, k):
    """Panneau de 2 x 2,6 m ; habillages de world.py, plus colombage (half) et béton (conc)."""
    S = Sculpt((-1.5,-.12,-.42), (1.5,2.8,.5), .0165); C = blasts(*HOLES['window' if kind == 'tall' else kind][k]) if st == 1 else None
    if st == 2: C = lambda x, y, z: .5+.28*noise(x, y*0, z*0, .9)+.1*noise(x, y, z, .3)-y
    beton(S, C) if skin == 'conc' else shell(S, 'plaster' if skin == 'half' else skin, C, (-1.4,0), (1.4,2.62))
    if skin == 'half': pans(S, C, kind)
    elif st == 0 and kind == 'tall': S.box((0,2.56,.01), (1.4,.05,.05), 'cimb' if skin == 'conc' else 'stone2', r=.015)
    if MURS[kind] and st < 2:
        y, h, w = MURS[kind]; trim = {'half':'beam', 'conc':'cimb2'}.get(skin, 'stone2'); opening(S, C, 'door' if kind == 'door' else 'window', trim, y, h, w, shut=skin == 'half' and kind == 'window', k=k)
        if kind == 'tall':
            on = lambda x, y: ok_(C, x, y, 0, m=.1); [S.box((x,y,-.15), (.02,h,.028), 'frame', r=.008) for x in (-.3,.3) if on(x, y)]; [S.box((0,v,-.15), (w,.02,.028), 'frame', r=.008) for v in (y-.6,y+.55) if on(0, v)]
            if skin == 'brick': [S.box((np.sin(a)*1.5,1.0+np.cos(a)*1.5,.02), (.06,.13,.05), 'brick2', r=.01, rot=(0,0,-a)) for a in np.linspace(-.46,.46,11) if on(np.sin(a)*1.5, 2.45)]
    fin(S, name, C, (900, 220, 60) if kind == 'solid' else (1900, 420, 110))
@modular()
def verriere(name, st, k):
    """Bandeau vitré d'usine moderne."""
    S = Sculpt((-1.5,-.12,-.42), (1.5,2.8,.5), .0165); C = blasts(*HOLES['window'][k]) if st else None; beton(S, C); S.box((0,1.5,-.15), (1.6,.72,.3), None, sub=True, r=.01); on = lambda x, y: ok_(C, x, y, 0, m=.12)
    for i in range(5):
        for j in range(3): x, y = -.8+i*.4, 1.02+j*.48; on(x, y) and (i*5+j*3+st+k*4)%(4 if st else 13) and S.box((x,y,-.17), (.19,.23,.012), 'glass', r=.004)
    [S.box((x,1.5,-.15), (.018,.72,.025), 'fonte', r=.006) for x in np.arange(-1.,1.01,.4) if on(x, 1.5)]; [S.box((0,y,-.15), (1.4,.018,.025), 'fonte', r=.006) for y in (.78,1.26,1.74,2.22) if on(0, y)]; S.box((0,.74,.04), (1.4,.045,.1), 'cimb2', r=.015); S.box((0,2.3,.06), (1.4,.05,.14), 'cimb2', r=.015); fin(S, name, C, (1500, 340, 90))
@modular()
def vitrine(name, st, k):
    """Devanture de bois peinte : bandeau d'enseigne, vitre à petits bois, étalage propre à chaque variante."""
    S = Sculpt((-1.5,-.12,-.75), (1.5,2.8,.5), .0165); C = blasts(*HOLES['window'][k]) if st else None; on = lambda x, y: ok_(C, x, y, 0, m=.1); S.cut = C
    S.box((0,.3,-.1), (1.4,.3,.12), 'bois', r=.012); S.box((0,2.3,-.06), (1.4,.3,.16), 'bois', r=.015); S.box((0,2.57,.05), (1.4,.045,.16), 'bois', r=.015); S.box((0,.05,-.04), (1.4,.06,.16), 'stone2', r=.015); [S.box((x,1.3,-.03), (.1,1.3,.13), 'bois', r=.02) for x in (-1,1)]
    [S.box((x,.32,.03), (.32,.17,.02), 'bois', r=.012) for x in (-.45,.45)]; S.box((0,.64,.0), (1.4,.04,.17), 'bois', r=.015); S.box((0,1.3,-.68), (1.4,1.3,.03), 'rayon', r=.005); S.box((0,.62,-.42), (1.4,.03,.28), 'planche', r=.008); S.cut = None
    [S.box((x,1.32,-.12), (.02,.66,.03), 'bois', r=.006) for x in (0,) if on(x, 1.3)]; on(0, 1.72) and S.box((0,1.72,-.12), (.9,.02,.03), 'bois', r=.006); g = np.random.default_rng(k)
    for i in range(7):
        x = -.78+i*.26; m = (('pain','ecru','brass'),('green','zinc','rouille'),('ecru','leath','shut'))[k][i%3]; h = g.uniform(.08,.26); on(x, .9) and (S.ell((x,.66+h*.6,-.4), (.11,h*.6,.12), m) if (i+k)%2 else S.box((x,.66+h,-.42), (.09,h,.09), m, r=.02))
    [S.box((x,1.5,-.6), (.3,.02,.07), 'planche', r=.006) for x in (-.5,.5) if on(x, 1.5)]
    fin(S, name, C, (2000, 420, 90))
@modular()
def entree(name, st, k):
    """Porte de magasin à imposte, dans la même menuiserie que la vitrine."""
    S = Sculpt((-1.5,-.12,-.6), (1.5,2.8,.5), .0165); C = blasts(*HOLES['door'][0]) if st else None; S.cut = C; S.box((0,2.3,-.06), (1.4,.3,.16), 'bois', r=.015); S.box((0,2.57,.05), (1.4,.045,.16), 'bois', r=.015); [S.box((x,1.3,-.03), (.1,1.3,.13), 'bois', r=.02) for x in (-1,1)]; [S.box((s*.72,1.0,-.12), (.2,1.02,.09), 'bois', r=.015) for s in (1,-1)]; [S.box((s*.72,1.35,-.02), (.11,.5,.02), 'glass', r=.006) for s in (1,-1)]
    S.box((0,.45,-.35), (.5,.45,.03), 'bois', r=.012); [S.box((s*.46,1.2,-.35), (.05,.85,.035), 'bois', r=.01) for s in (1,-1)]; S.box((0,1.0,-.35), (.5,.04,.035), 'bois', r=.01); S.box((0,1.98,-.35), (.5,.05,.035), 'bois', r=.01); S.box((0,1.4,-.37), (.45,.6,.01), 'glass', r=.004); S.box((0,1.3,-.5), (1.,1.3,.03), 'rayon', r=.005); S.ell((.38,1.0,-.29), (.035,)*3, 'or'); S.box((0,.06,.0), (.85,.07,.4), 'stone2', r=.02); S.cut = None; fin(S, name, C, (1300, 300, 80))
@modular()
def portail(name, st, k):
    """Portail : porte cochère de bois (0) ou vantaux de tôle sur rail (1), encadrement de pierre."""
    S = Sculpt((-1.5,-.12,-.42), (1.5,2.8,.5), .0165); C = blasts((.6,1.7,-.1,.8),(-.75,.5,0,.4)) if st else None; S.cut = C; S.box((0,2.5,-.13), (1.4,.12,.15), 'stone', r=.02, disp=lambda x, y, z: groove(x, y+.1, .5, .3, .03, .03)); [S.box((s*.97,1.25,-.13), (.13,1.27,.15), 'stone', r=.02, disp=lambda x, y, z: groove(x*0, y, 9, .325, .03, .03)) for s in (1,-1)]; S.box((0,.02,-.05), (1.,.04,.2), 'stone2', r=.02)
    if k: S.put(lambda x, y, z: np.maximum(np.maximum(np.abs(z+.14)-.02-.014*np.sin(x*52), np.abs(x)-.86), np.abs(y-1.2)-1.18)*.8, (-.9,0,-.2), (.9,2.4,-.08), 'bois'); [S.box((x,1.2,-.1), (.03,1.18,.03), 'fonte', r=.008) for x in (-.84,-.02,.02,.84)]; S.box((0,2.36,-.05), (1.3,.035,.04), 'fonte', r=.008)
    else: S.box((0,1.2,-.16), (.88,1.2,.04), 'bois', r=.01, disp=lambda x, y, z: .014*(np.abs((x*6) % 1-.5) > .44)); [S.box((s*.44,y,-.11), (.4,.07,.025), 'bois', r=.01) for s in (1,-1) for y in (.2,1.15,2.2)]; [S.box((s*.6,y,-.08), (.24,.025,.012), 'fonte', r=.006) for s in (1,-1) for y in (.35,2.05)]; S.box((0,1.2,-.1), (.025,1.2,.03), 'fonte', r=.006)
    S.cut = None; fin(S, name, C, (1500, 320, 80))
@modular()
def poteaux(name, st, k):
    """Travée ouverte : poteaux, liens et garde-corps de planches."""
    S = Sculpt((-1.5,-.12,-.42), (1.5,2.8,.4), .0165); C = blasts((.7,2.,0,.7)) if st else None; S.cut = C; o = dict(r=.015, disp=grain(.2, .01)); [S.box((x,1.3,-.1), (.1,1.32,.1), 'beam', **o) for x in (-1,1)]; S.box((0,2.48,-.1), (1.4,.12,.1), 'beam', **o); [S.box((s*.72,2.12,-.1), (.055,.42,.06), 'beam', rot=(0,0,s*-.78), **o) for s in (1,-1)]
    k and [S.box((0,.2+i*.24,-.02), (1.4,.1,.018), 'plank', r=.008, disp=grain(.3, .008)) for i in range(4)]; S.cut = None; fin(S, name, C, (700, 180, 50))

# ---------------------------------------------------------------- toits ; demi-profondeur de 3 m, faîte en z=0
@modular()
def terrasse(name, st, k):
    S = Sculpt((-1.5,-.45,-.1), (1.5,1.0,3.5), .024); C = blasts((.3,.1,1.5,.9),(-.7,.1,.6,.45)) if st else None; S.cut = C; S.box((0,-.1,1.6), (1.4,.13,1.62), 'goudron', r=.01, disp=lambda x, y, z: .014*(np.abs((x+1) % 1-.5) > .47)+.012*noise(x, y, z, .4)); S.box((0,.25,3.02), (1.4,.33,.12), 'cimb', r=.015, disp=grain(.3, .006)); S.box((0,.6,3.02), (1.4,.05,.2), 'cimb2', r=.015); S.box((0,-.08,3.2), (1.4,.07,.14), 'cimb2', r=.02); S.cut = None
    if k and not st: S.box((0,.12,1.3), (.4,.16,.55), 'cimb', r=.02); S.box((0,.3,1.3), (.36,.05,.5), 'glass', r=.01); [S.box((x,.35,1.3), (.02,.02,.52), 'zinc', r=.006) for x in (-.36,0,.36)]
    fin(S, name, C, (600, 160, 50), lap=2.4)
def bout_plat(name, st):
    S = Sculpt((-3.4,-.3,-.45), (3.4,.9,.45), .024); S.cut = C = blasts((-1.2,.5,0,.7),(1.8,.4,0,.4)) if st else None; S.box((0,.25,-.13), (3.14,.33,.13), 'cimb', r=.015, disp=grain(.3, .006)); S.box((0,.6,-.13), (3.2,.05,.2), 'cimb2', r=.015); S.box((0,-.08,.05), (3.2,.07,.14), 'cimb2', r=.02); S.cut = None; fin(S, name, C, (500, 120, 50), span=None)
DENT = 1.9; dent = lambda z: DENT-(DENT-.12)*np.clip(z/3, 0, 1)
@modular()
def shed(name, st, k):
    """Dent de scie : vitrage vertical en z=0, versant de tôle jusqu'en z=3."""
    S = Sculpt((-1.5,-.35,-.3), (1.5,2.4,3.4), .024); C = blasts((-.3,1.0,1.6,.85),(.9,1.6,.2,.5)) if st else None; an = np.arctan2(DENT-.12, 3); L = np.hypot(3, DENT-.12)/2+.1; S.cut = C
    with S.at((0,DENT,0), an): S.put(lambda x, y, z: np.maximum(np.maximum(y-.074-.022*np.sin(x*31.416), .005-y), np.abs(z-L+.1)-L)*.8, (-1.4,0,-.12), (1.4,.12,2*L), 'iron'); [S.box((x,-.06,L-.1), (.05,.07,L), 'beam', r=.01) for x in (-1,0,1)]
    S.box((0,.12,.02), (1.4,.14,.09), 'cimb', r=.015); S.box((0,DENT-.02,.02), (1.4,.07,.09), 'fonte', r=.012); S.cut = None; on = lambda x, y: ok_(C, x, y, 0, m=.1)
    for i in range(5):
        for j in range(3): x, y = -.8+i*.4, .5+j*.5; on(x, y) and (i*3+j*5+k*4+st)%(4 if st else 12) and S.box((x,y,.02), (.19,.235,.012), 'glass', r=.004)
    [S.box((x,1.0,.0), (.02,.8,.03), 'fonte', r=.006) for x in np.arange(-1.,1.01,.4) if on(x, 1.)]; [S.box((0,y,.0), (1.4,.018,.03), 'fonte', r=.006) for y in (.75,1.25) if on(0, y)]; S.cyl((-1.4,.05,3.12), (1.4,.05,3.12), .07, 'zinc'); fin(S, name, C, (1300, 320, 90), lap=2.4, size=1024 if not st and not k else 512)
def bout_shed(name, skin, m, st):
    """Pignon à deux dents ; `m` : -1 à l'est, 1 à l'ouest."""
    top = lambda x: dent(np.where(m*x < 0, m*x+3, m*x))-.02; S = Sculpt((-3.3,-.12,-.42), (3.3,2.2,.35), .021); C = blasts((-1.1,1.0,0,.8),(1.9,.4,0,.4)) if st else None
    beton(S, C, top, 2., 3.) if skin == 'conc' else shell(S, skin, C, (-3,0), (3,DENT), top=top); fin(S, name, C, (900, 220, 70), span=None)
BRIS = 2.15; bris = lambda z: np.where(z > 2.45, (3.1-z)*BRIS/.65, BRIS+(2.45-z)*.32)
@modular()
def mansarde(name, st, k):
    """Comble brisé : brisis d'ardoise à lucarne, terrasson de zinc."""
    S = Sculpt((-1.5,-.35,-.3), (1.5,3.2,3.75), .024); C = blasts((.5,1.2,2.7,.9),(-.6,2.6,1.2,.6)) if st else None; S.cut = C; a = np.arctan2(.65, BRIS)
    with S.at((0,0,3.1), -a):
        L = np.hypot(.65, BRIS); S.box((0,L/2,-.08), (1.4,L/2,.05), 'slate2', r=.008)
        for r in range(8): [S.box(((i+.5)*.25+(r%2)*.125,(r+.5)*L/8,-.02), (.121,.175,.016), ['slate','slate2'][(i*5+r*3+k)%4 == 0], r=.006, rot=(-.07,0,0), mg=.02) for i in range(-6, 6)]
    b = np.arctan(.32)
    with S.at((0,BRIS,2.45), b): S.box((0,.02,-1.3), (1.4,.03,1.36), 'zinc', r=.008); [S.cap((x,.06,.02), (x,.06,-2.62), .03, 'zinc') for x in np.arange(-1,1.01,.5)]
    S.box((0,BRIS+.03,2.47), (1.4,.07,.09), 'zinc', r=.02); S.box((0,-.04,3.2), (1.4,.09,.2), 'stone2', r=.02); S.cyl((-1.4,.08,3.34), (1.4,.08,3.34), .07, 'zinc'); S.cut = None
    if not st:  # lucarne : fronton courbe ou triangulaire selon la variante
        S.box((0,1.05,2.72), (.5,.8,.42), 'stone2', r=.015); S.box((0,1.05,3.1), (.34,.62,.12), None, sub=True); S.box((0,1.05,3.0), (.34,.62,.015), 'glass', r=.004); S.box((0,1.05,3.03), (.025,.62,.03), 'frame', r=.006); [S.box((0,y,3.03), (.34,.02,.03), 'frame', r=.006) for y in (.85,1.3)]
        if k: S.ext([(2.2,1.82),(3.22,1.82),(3.22,1.9),(2.2,1.9)], -.6, .6, 'zinc', r=.02); [S.box((s*.3,2.02,2.75), (.34,.035,.47), 'zinc', r=.01, rot=(0,0,-s*.42)) for s in (1,-1)]; S.box((0,1.95,2.75), (.3,.1,.4), 'stone2', r=.02)
        else: S.cyl((0,1.62,2.3), (0,1.62,3.2), .56, 'zinc', rd=.03, sx=1.); S.cyl((0,1.62,3.0), (0,1.62,3.24), .42, 'stone2', rd=.03)
    fin(S, name, C, (2400, 520, 130), lap=2.4, size=1024)
def bout_mansarde(name, skin, st):
    S = Sculpt((-3.4,-.12,-.42), (3.4,3.3,.35), .023); C = blasts((-1.1,1.8,0,1.0),(1.9,.5,0,.5)) if st else None; shell(S, skin, C, (-3.05,0), (3.05,2.95), top=lambda x: bris(np.abs(x))-.02); [S.box((s*1.1,3.1,-.13), (.36,.35,.16), 'brick', r=.02, disp=bk) for s in (1,-1) if not st]; fin(S, name, C, (1100, 260, 80), span=None)
def pignon(name, skin, st):
    """Pignon triangulaire en colombage ou en béton."""
    S = Sculpt((-3.3,-.12,-.42), (3.3,2.5,.35), .021); C = blasts((-1.1,1.5,0,1.0),(1.9,.5,0,.5)) if st else None; top = lambda x: RISE*(1-np.abs(x)/3)-.03
    if skin == 'conc': beton(S, C, top, RISE, 3.)
    else:
        shell(S, 'plaster', C, (-3,0), (3,RISE), top=top); S.cut = C; o = dict(r=.012, disp=grain(.2, .008)); S.box((0,.08,.01), (2.9,.075,.055), 'beam', **o); S.box((0,1.25,.01), (1.25,.06,.05), 'beam', **o); [S.box((x,h/2,.0), (.06,h/2,.05), 'beam', **o) for x, h in ((0,2.05),(-1.2,1.25),(1.2,1.25),(-2.1,.6),(2.1,.6))]; an = np.arctan2(RISE, 3); [S.box((s*1.5,RISE/2-.1,.015), (np.hypot(3,RISE)/2-.1,.08,.055), 'beam', rot=(0,0,-s*an), **o) for s in (1,-1)]; S.cut = None
    opening(S, C, 'window', 'beam' if skin == 'half' else 'cimb2', .72, .36, .3, x0=.0 if skin == 'conc' else -.6, shut=False); fin(S, name, C, (1500, 340, 90), span=None)

# ---------------------------------------------------------------- ornements
def balcon(name):
    S = Sculpt((-.95,-.3,-.1), (.95,1.15,.85), .014); S.box((0,-.02,.33), (.82,.05,.36), 'stone2', r=.015); [S.ext([(0.,-.25),(.0,-.05),(.45,-.05)], x-.05, x+.05, 'stone2') for x in (-.6,.6)]; [S.box((0,y,.65), (.8,.016,.016), 'fonte', r=.005) for y in (.1,.92)]; [S.box((s*.8,y,.35), (.016,.016,.31), 'fonte', r=.005) for s in (1,-1) for y in (.1,.92)]
    [S.cap((x,.05,.65), (x,.92,.65), .012, 'fonte') for x in np.arange(-.8,.81,.133)]; [S.cap((s*.8,.05,z), (s*.8,.92,z), .012, 'fonte') for s in (1,-1) for z in (.2,.42)]; [S.tor((x,.5,.65), .055, .01, 'fonte', (0,0,1)) for x in np.arange(-.665,.67,.266)]; fin(S, name, None, (1700, 260, 40), 256, span=None)
@modular()
def store(name, k):
    """Banne de toile rayée, tendue (0) ou à demi relevée (1)."""
    S = Sculpt((-1.3,-1.0,-.1), (1.3,.25,1.6), .02); a = .95 if k else .5; L = 1.05 if k else 1.45
    with S.at((0,.05,.12), a): S.box((0,0,L/2), (1.2,.014,L/2), 'toile', r=.006, disp=lambda x, y, z: .02*np.sin(z*3)); [S.box((x,.0,L/2), (.125,.03,L/2), 'ecru', paint=True) for x in np.arange(-1.25,1.3,.5)]
    y, z = .05-np.sin(a)*L, .12+np.cos(a)*L; S.box((0,y-.09,z), (1.2,.1,.012), 'toile', r=.005, disp=lambda x, y, z: .02*np.abs(np.sin(x*12.566))); [S.box((x,y-.09,z), (.125,.12,.03), 'ecru', paint=True) for x in np.arange(-1.25,1.3,.5)]; S.cyl((-1.2,.05,.1), (1.2,.05,.1), .05, 'bois'); [S.cap((x,-.5,.02), (x,y,z), .013, 'fonte') for x in (-.9,.9)]; fin(S, name, None, (500, 160, 40), 512)
def lucarne(name):
    """Lucarne à fronton, posée sur un versant (origine au nez du linteau)."""
    S = Sculpt((-.85,-.5,-1.7), (.85,1.75,.35), .02); S.box((0,.35,-.7), (.55,.75,.75), 'torchis', r=.015); S.box((0,.45,.0), (.33,.45,.14), None, sub=True); S.box((0,.45,-.1), (.33,.45,.015), 'glass', r=.004); S.box((0,.45,-.07), (.022,.45,.025), 'frame', r=.006); S.box((0,.45,-.07), (.33,.02,.025), 'frame', r=.006); [S.box((s*.4,.45,.03), (.06,.55,.05), 'beam', r=.01) for s in (1,-1)]; [S.box((0,y,.03), (.46,.05,.06), 'beam', r=.01) for y in (-.05,1.)]
    [S.box((s*.36,1.27,-.68), (.46,.04,.85), 'slate', r=.01, rot=(0,0,-s*.72)) for s in (1,-1)]; S.ext([(-1.4,1.05),(.04,1.05),(.04,1.12),(-1.4,1.12)], -.55, .55, 'torchis'); S.box((0,1.2,-.68), (.24,.2,.7), 'torchis', r=.02); S.cap((0,1.58,.12), (0,1.58,-1.5), .05, 'zinc'); fin(S, name, None, (1100, 260, 60), 512, span=None)
def fronton(name):
    """Fronton classique de 4 m à horloge."""
    S = Sculpt((-2.4,-.4,-.4), (2.4,2.0,.45), .021); S.box((0,-.1,.02), (2.15,.16,.24), 'stone2', r=.02); S.ext([(-.25,0),(.12,0),(.12,.01)], -.1, .1, 'stone'); S.put(lambda x, y, z: np.maximum(np.maximum(np.abs(x)*.62+y-1.45, -y)*.85, np.abs(z+.05)-.16), (-2.2,0,-.3), (2.2,1.5,.2), 'stone'); [S.box((s*1.1,.78,.05), (1.32,.09,.27), 'stone2', r=.02, rot=(0,0,-s*.555)) for s in (1,-1)]
    S.cyl((0,.62,.0), (0,.62,.16), .46, 'stone2', rd=.03); S.cyl((0,.62,.1), (0,.62,.19), .37, 'cadran', rd=.01); [S.box((np.sin(a)*.31,.62+np.cos(a)*.31,.19), (.012,.035,.012), 'dark', r=.003, rot=(0,0,-a)) for a in np.arange(12)*.5236]; S.cap((0,.62,.2), (.13,.78,.2), .016, 'dark'); S.cap((0,.62,.2), (-.05,.88,.2), .013, 'dark'); S.ell((0,1.55,.0), (.13,.2,.13), 'stone2'); fin(S, name, None, (1700, 380, 90), 512, span=None)
def clocheton(name):
    S = Sculpt((-.95,-.9,-.95), (.95,4.0,.95), .024); S.box((0,-.1,0), (.7,.8,.7), 'slate', r=.02, disp=lambda x, y, z: groove(x+z, y, .2, .2)); S.box((0,.74,0), (.8,.07,.8), 'zinc', r=.02); [S.box((x,1.25,z), (.08,.5,.08), 'frame', r=.015) for x in (-.58,.58) for z in (-.58,.58)]; [S.box((x,1.62,z), (.6 if z else .06,.1,.06 if z else .6), 'frame', r=.015) for x, z in ((0,.58),(0,-.58),(.58,0),(-.58,0))]; S.cyl((0,1.0,0), (0,1.45,0), .32, 'brass', r2=.12, rd=.03); S.box((0,1.78,0), (.8,.06,.8), 'zinc', r=.02)
    S.put(lambda x, y, z: np.maximum(np.maximum(np.abs(x), np.abs(z))*.93+(y-1.8)*.42-.76, 1.8-y), (-.85,1.8,-.85), (.85,3.6,.85), 'slate', disp=lambda x, y, z: groove(x+z, y, .2, .18)); S.ell((0,3.55,0), (.08,.1,.08), 'or'); S.cap((0,3.5,0), (0,3.95,0), .018, 'fonte'); fin(S, name, None, (1700, 380, 90), 512, span=None)
def lanterneau(name):
    S = Sculpt((-1.4,-.5,-.95), (1.4,1.0,.95), .022); [S.box((0,.1,s*.55), (1.3,.42,.03), 'fonte', r=.008) for s in (1,-1)]; [S.box((0,-.15+i*.17,s*.6), (1.3,.012,.075), 'iron', r=.006, rot=(s*.6,0,0)) for s in (1,-1) for i in range(4)]; [S.box((0,.66,s*.42), (1.3,.025,.48), 'iron', r=.008, rot=(s*.38,0,0), disp=lambda x, y, z: .012*np.sin(x*31.416)) for s in (1,-1)]; fin(S, name, None, (600, 160, 50), 512, span=None)
def tuyau(name): S = Sculpt((-.45,-1.6,-.45), (.45,4.3,.45), .022); S.cyl((0,-1.5,0), (0,3.6,0), .24, 'rouille', rd=.01); [S.tor((0,y,0), .25, .025, 'fonte') for y in (.2,1.3,2.4,3.5)]; S.cyl((0,3.3,0), (0,3.7,0), .19, None, sub=True); [S.cap((np.sin(a)*.2,3.5,np.cos(a)*.2), (np.sin(a)*.24,3.85,np.cos(a)*.24), .015, 'fonte') for a in np.arange(3)*2.09]; S.cyl((0,3.8,0), (0,4.1,0), .36, 'rouille', r2=.05, rd=.01); fin(S, name, None, (520, 140, 40), 256, span=None)
def scie(name):
    """Banc de sciage : grume sur chariot, lame circulaire, volant et tas de sciure."""
    S = Sculpt((-3.1,-.1,-1.2), (3.1,1.9,1.3), .024); [S.box((0,.18,z), (3.,.05,.05), 'fonte', r=.01) for z in (-.35,.35)]; S.box((-.9,.42,0), (1.5,.07,.45), 'beam', r=.015); [S.cyl((x,.28,z), (x,.28,z+.06), .13, 'fonte') for x in (-2,-.9,.2) for z in (-.38,.32)]; S.cyl((-2.4,.86,0), (.6,.86,0), .36, 'grume', r2=.31, disp=grain(.15, .03)); S.cyl((-2.44,.86,0), (-2.36,.86,0), .33, 'aubier'); S.cyl((.9,.85,-.02), (.9,.85,.02), .72, 'steel', rd=.004); S.box((.9,.5,-.55), (.35,.5,.2), 'fonte', r=.03); S.cyl((1.0,.8,-.9), (1.0,.8,-.75), .5, 'fonte', hole=.4); [S.box((1.0,.8,-.82), (.46,.03,.03), 'fonte', rot=(0,0,a)) for a in (0,1.05,2.1)]
    [S.box((2.,.3+i*.09,.05), (.95,.035,.4), 'planche', r=.008, rot=(0,.03*(i%3-1),0)) for i in range(5)]; S.ell((1.0,.0,.75), (.8,.38,.42), 'sciure', disp=grain(.2, .04)); fin(S, name, None, (2200, 460, 110), 512, span=None)

# ---------------------------------------------------------------- ouvrages
def fourneau(name, fam):
    """Haut fourneau de fonderie : cuve cerclée, plate-forme de gueulard, monte-charge incliné, trou de coulée."""
    S = Sculpt((-3.2,-.3,-3.2), (3.2,12.2,3.3), .05); m, d = paroi(fam); S.box((0,.7,0), (2.5,.9,2.5), m, r=.05, disp=d); S.box((0,1.65,0), (2.6,.1,2.6), 'cimb2', r=.03); S.cyl((0,1.6,0), (0,8.2,0), 1.9, 'laitier', r2=1.25, rd=.04, disp=grain(.4, .03)); [S.tor((0,y,0), 1.93-.0985*(y-1.6), .06, 'fonte') for y in np.arange(2.1,8.2,.75)]; S.cyl((0,8.1,0), (0,8.3,0), 2.1, 'fonte', rd=.03); [S.cap((np.sin(a)*2.02,8.3,np.cos(a)*2.02), (np.sin(a)*2.02,9.2,np.cos(a)*2.02), .035, 'fonte') for a in np.arange(12)*.5236]; S.tor((0,9.2,0), 2.02, .035, 'fonte'); S.cyl((0,8.2,0), (0,9.7,0), 1.0, 'rouille', r2=.55, rd=.04); S.cyl((0,9.6,0), (0,11.7,0), .34, 'rouille'); S.cyl((0,11.6,0), (0,11.9,0), .5, 'fonte', r2=.3)
    S.tube([(.4,9.3,0),(1.9,9.9,0),(2.55,9.3,0),(2.6,1.6,0)], .3, 'rouille'); [S.tor((2.58,y,0), .32, .05, 'fonte') for y in (3,5,7)]
    a = A((0,.3,-3.0)); b = A((0,8.7,-1.6)); [S.cap(a+A((s*.45,0,0)), b+A((s*.45,0,0)), .07, 'fonte') for s in (1,-1)]; [S.cap(a+(b-a)*t+A((-.45,0,0)), a+(b-a)*t+A((.45,0,0)), .035, 'fonte') for t in np.arange(.05,1.,.075)]; S.box(tuple(a+(b-a)*.55+A((0,.1,-.2))), (.4,.4,.35), 'rouille', r=.03, rot=(-.16,0,0))
    S.box((0,.6,2.5), (.55,.55,.4), None, sub=True); S.box((0,.35,2.2), (.45,.3,.1), 'lave', r=.02); S.box((0,.08,2.9), (.35,.1,.35), 'fonte', r=.02); S.cyl((-2.1,2.9,0), (-2.1,2.9,.01), .1, 'fonte'); S.tor((0,2.6,0), 2.15, .14, 'rouille'); [S.cap((np.sin(a)*2.15,2.6,np.cos(a)*2.15), (np.sin(a)*1.75,2.2,np.cos(a)*1.75), .07, 'fonte') for a in np.arange(8)*.7854]; fin(S, name, None, (4600, 1000, 240), 1024, span=None)
def silo(name, fam):
    m, d = paroi(fam); S = Sculpt((-2.3,-.3,-2.3), (2.3,13.9,2.3), .05); [S.box((x,1.0,z), (.2,1.1,.2), 'cimb2', r=.03) for x in (-1.45,1.45) for z in (-1.45,1.45)]; S.cyl((0,.9,0), (0,2.2,0), .4, 'cimb', r2=1.7, rd=.03); S.cyl((0,2.1,0), (0,11.6,0), 1.9, m, rd=.03, disp=d); fam == 'wood' and [S.tor((0,y,0), 1.92, .04, 'fonte') for y in np.arange(2.8,11.5,1.4)]; S.cyl((0,11.6,0), (0,11.8,0), 2.02, 'cimb2', rd=.03); S.box((0,12.5,0), (1.1,.75,.9), m, r=.03); S.box((0,13.3,0), (1.25,.08,1.05), 'zinc', r=.02); [S.box((x,12.6,.88), (.25,.35,.08), 'dark', r=.01) for x in (-.55,.55)]
    [S.cap((s*.2,0,2.02), (s*.2,11.8,2.02), .03, 'fonte') for s in (1,-1)]; [S.cap((-.2,y,2.02), (.2,y,2.02), .02, 'fonte') for y in np.arange(.4,11.8,.5)]; S.cyl((-1.95,.2,-.5), (-1.95,12.4,-.5), .16, 'rouille'); fin(S, name, None, (2200, 480, 130), 1024, span=None)
def gazometre(name, fam):
    """Gazomètre à cloche télescopique dans sa cage de guidage."""
    S = Sculpt((-4.2,-.3,-4.2), (4.2,9.3,4.2), .055); m, d = paroi(fam); S.cyl((0,-.2,0), (0,1.4,0), 3.7, m, rd=.04, disp=d); S.cyl((0,1.35,0), (0,1.5,0), 3.82, 'cimb2', rd=.03); S.cyl((0,1.4,0), (0,5.2,0), 3.35, 'gaz', rd=.05, disp=lambda x, y, z: .02*(np.abs((np.arctan2(x, z)*3.82) % 1-.5) > .47)+.02*(np.abs((y/.95) % 1-.5) > .47)); S.ell((0,5.15,0), (3.3,.75,3.3), 'gaz'); [S.tor((0,y,0), 3.37, .06, 'fonte') for y in (3.3,5.15)]
    n = 10; P = lambda i, y: A((np.sin(i*2*np.pi/n)*3.82,y,np.cos(i*2*np.pi/n)*3.82)); [S.cap(P(i, 1.4), P(i, 8.9), .1, 'fonte') for i in range(n)]; [S.cap(P(i, y), P(i+1, y), .06, 'fonte') for i in range(n) for y in (5.1,8.75)]; [S.cap(P(i, 5.1), P(i+1, 8.75), .03, 'fonte') for i in range(n)]; fin(S, name, None, (4200, 900, 220), 1024, span=None)
def fontaine(name, fam):
    m, d = paroi(fam); S = Sculpt((-2.1,-.2,-2.1), (2.1,3.7,2.1), .03); oct_ = lambda r: lambda x, z: np.maximum(np.maximum(np.abs(x), np.abs(z)), (np.abs(x)+np.abs(z))*.7071)-r
    S.put(lambda x, y, z: np.maximum(np.maximum(oct_(1.95)(x, z), -np.maximum(oct_(1.62)(x, z), .2-y)), np.maximum(y-.62, -y)), (-2,0,-2), (2,.65,2), m, disp=d); S.cyl((0,.2,0), (0,.46,0), 1.66, 'eau', rd=.01); S.box((0,.9,0), (.42,.85,.42), m, r=.04, disp=d); S.box((0,1.8,0), (.52,.09,.52), 'stone', r=.03); S.cyl((0,1.85,0), (0,2.6,0), .2, 'stone2', r2=.14); S.cyl((0,2.5,0), (0,2.75,0), .3, 'stone2', r2=.85, rd=.03); S.cyl((0,2.7,0), (0,2.8,0), .72, 'eau', rd=.01); S.cap((0,2.7,0), (0,3.25,0), .1, 'stone'); S.ell((0,3.35,0), (.17,.22,.17), 'stone2')
    [S.tube([(np.sin(a)*.42,1.35,np.cos(a)*.42),(np.sin(a)*.75,1.35,np.cos(a)*.75),(np.sin(a)*.8,1.25,np.cos(a)*.8)], .035, 'fonte') for a in np.arange(4)*1.5708]; fin(S, name, None, (2000, 420, 110), 512, span=None)

# ---------------------------------------------------------------- dépôts ; longueur selon z, comme les murets
def pile_bois(name, k):
    S = Sculpt((-1.5,-.15,-2.2), (1.5,1.9,2.2), .026); g = np.random.default_rng(70+k)
    for l in range(3):
        for i in range(4-l): r = g.uniform(.2,.27); x, y = (i-(3-l)/2)*.54, .27+l*.46; z = g.uniform(-.12,.12); S.cyl((x,y,z-1.9), (x+g.normal(0,.03),y,z+1.9), r, 'grume', r2=r*g.uniform(.85,1.), rd=.02, disp=grain(.14, .025)); [S.cyl((x,y,z+s*1.91), (x,y,z+s*1.94), r*.86, 'aubier') for s in (1,-1)]
    [S.cap((s*1.15,-.1,z), (s*1.02,1.1,z), .05, 'bark') for s in (1,-1) for z in (-1.1,1.1)]; fin(S, name, None, (1700, 360, 80), 512, span=None, mud=.2)
def pile_planches(name, k):
    S = Sculpt((-1.0,-.1,-2.2), (1.0,1.9,2.2), .024); g = np.random.default_rng(80+k); n = 11-3*k; [S.box((0,.06,z), (.8,.06,.06), 'beam', r=.01) for z in (-1.4,0,1.4)]
    for l in range(n):
        y = .16+l*.125; [S.box((x+g.normal(0,.012),y,g.normal(0,.05)), (.135,.028,1.95+g.normal(0,.05)), 'planche' if g.random() < .7 else 'aubier', r=.006) for x in np.arange(-.6,.61,.3)]; [S.box((0,y+.055,z), (.76,.025,.03), 'beam', r=.006) for z in (-1.4,0,1.4)]
    k and [S.box((g.uniform(-.4,.4),.16+n*.125,g.uniform(-.2,.2)), (.12,.025,1.8), 'planche', r=.006, rot=(0,g.normal(0,.12),0)) for _ in range(3)]; fin(S, name, None, (1500, 320, 60), 512, span=None, mud=.15)
def tas_charbon(name, k):
    S = Sculpt((-1.9,-.2,-1.9), (1.9,1.6,1.9), .028); g = np.random.default_rng(90+k)
    for _ in range(4): a, q = g.uniform(0,6.28), g.uniform(0,.55); r = g.uniform(.8,1.15); S.ell((np.cos(a)*q,-.1,np.sin(a)*q), (r,g.uniform(.8,1.3),r), 'charbon', k=.15, disp=lambda x, y, z: .09*noise(x, y, z, .16)+.05*noise(x, y, z, .07))
    for _ in range(70): a, q = g.uniform(0,6.28), g.uniform(.9,1.65); S.box((np.cos(a)*q,.05,np.sin(a)*q), g.uniform(.04,.11,3), 'charbon', r=.015, rot=rot3(g))
    k and S.cap((.5,1.2,.3), (1.3,.1,.9), .025, 'wood'); fin(S, name, None, (1300, 260, 50), 512, span=None)
def moulages(name):
    """Pièces de fonte brutes : châssis, roues, gueuses et tuyaux."""
    S = Sculpt((-1.5,-.1,-1.5), (1.5,1.5,1.5), .024); [S.box((-.75,.1+l*.18,-.95+i*.27), (.5,.075,.1), 'fonte', r=.03) for l in range(4) for i in range(4)]; S.cyl((.7,.35,.6), (.7,.35,.8), .38, 'rouille', hole=.27); S.cyl((.55,.55,-.6), (.55,.72,-.6), .55, 'rouille', hole=.42); [S.box((.55,.63,-.6), (.46,.05,.05), 'rouille', rot=(0,a,0)) for a in (0,1.05,2.1)]; S.box((.55,.25,-.6), (.6,.25,.6), 'fonte', r=.03); [S.cyl((-1.1+i*.34,.17+j*.3,.35), (-1.1+i*.34,.17+j*.3,1.35), .16, 'rouille', hole=.11) for i, j in ((0,0),(1,0),(2,0),(.5,1),(1.5,1),(1,2))]; fin(S, name, None, (1700, 340, 70), 512, span=None, mud=.2)
def etal(name, k):
    S = Sculpt((-1.5,-.1,-1.15), (1.5,2.7,1.25), .022); [S.box((x,1.15,z), (.04,1.2,.04), 'wood', r=.01) for x in (-1.25,1.25) for z in (-.7,.7)]; S.box((0,.85,.05), (1.3,.04,.62), 'planche', r=.01); S.box((0,.45,.62), (1.3,.36,.02), 'plank', r=.008)
    with S.at((0,2.32,0), .22): S.box((0,0,0), (1.42,.014,1.05), 'toile', r=.006, disp=lambda x, y, z: .03*np.sin(x*4.7)**2); [S.box((x,0,0), (.13,.06,1.1), 'ecru', paint=True) for x in np.arange(-1.3,1.4,.52)]
    g = np.random.default_rng(60+k)
    for i in range(5):
        x = -1.02+i*.51; m = (('green','rouille','pain'),('ecru','brick3','green'))[k][i%3]; S.box((x,.95,.05), (.22,.08,.42), 'wood', r=.01); [S.ell((x+g.uniform(-.15,.15),1.04+g.uniform(0,.05),.05+g.uniform(-.34,.34)), (.07,.06,.07), m) for _ in range(14)]
    fin(S, name, None, (1500, 300, 60), 512, span=None)

# ---------------------------------------------------------------- enseignes
def enseigne(name, txt, cat):
    """Panneau de 3,6 m dont la texture est dessinée, donc nette ; `cat` règle le style : bandeau peint, pierre gravée ou tôle."""
    X, Y = 1024, 128; fond, encre, m = {'commerce':((.60,.60,.60),(.86,.77,.52),1.), 'ecole':((.62,.58,.50),(.20,.17,.14),0.), 'public':((.62,.58,.50),(.20,.17,.14),0.)}.get(cat, ((.72,.69,.60),(.17,.20,.27),0.))
    big = Image.new('L', (X, Y)); d = ImageDraw.Draw(big); f = next(ImageFont.truetype(f'{ICI}/../game/fonts/{n}', 82) for n in sorted(os.listdir(f'{ICI}/../game/fonts')) if n.endswith(('.ttf','.otf')))
    try: f.set_variation_by_axes([750] if len(f.get_variation_axes()) == 1 else [32, 750])
    except Exception: pass
    w = sum(d.textlength(c, f) for c in txt); gap = min(16, (X-90-w)/max(1, len(txt)-1)); t = Image.new('L', (int(w+max(gap, 0)*len(txt))+20, Y)); q = ImageDraw.Draw(t); x = 6
    for c in txt: q.text((x, Y/2), c, 255, f, anchor='lm'); x += d.textlength(c, f)+max(gap, 0)
    t = t.crop((0,0,int(x),Y)); t = t.resize((min(t.width, X-80), Y)); big.paste(t, ((X-t.width)//2, 0)); k = np.asarray(big)/255.; u, v = np.meshgrid(np.arange(X)/X*3.6, np.arange(Y)/Y*.45); n = noise(u, v, u*0+len(txt), .3)+.6*noise(u, v, u*0, .07); k = k*np.clip(1.25-.35*np.maximum(n, 0), .35, 1)
    e = np.minimum(np.minimum(u, 3.6-u), np.minimum(v, .45-v)); filet = ((e > .028)&(e < .042))*.8; k = np.maximum(k, filet*(cat == 'commerce')); a = 1-.16*np.clip(n, -1, 1.5)-.25*np.clip(1-e/.03, 0, 1); c = np.stack([(fond[i]*(1-k)+encre[i]*k)*a for i in range(3)]+[m*(1-k)], 2)
    c[:,:6] = c[:,6:7]*.7; Image.fromarray((np.clip(c, 0, 1)*255).astype('u1')).save(f'{OUT}/{name}_a.png'); nn = np.zeros((Y, X, 4)); gy, gx = np.gradient(k); nn[...,0] = .5+gx*.35; nn[...,1] = .5-gy*.35; nn[...,2] = .97; nn[...,3] = .7-.2*k*(cat == 'commerce'); Image.fromarray((np.clip(nn, 0, 1)*255).astype('u1')).save(f'{OUT}/{name}_n.png')
    P, N, U, F = [], [], [], []
    for n_, o, a_, b in ((A((0,0,1.)),A((0,0,.04)),A((1.8,0,0)),A((0,.225,0))), (A((0,1.,0)),A((0,.225,0)),A((1.8,0,0)),A((0,0,-.04))), (A((0,-1.,0)),A((0,-.225,0)),A((1.8,0,0)),A((0,0,.04))), (A((1.,0,0)),A((1.8,0,0)),A((0,0,-.04)),A((0,.225,0))), (A((-1.,0,0)),A((-1.8,0,0)),A((0,0,.04)),A((0,.225,0)))):
        i = len(P)*1; P += [o-a_-b, o+a_-b, o+a_+b, o-a_+b]; N += [n_]*4; U += [(0,1),(1,1),(1,0),(0,0)] if n_[2] else [(.002,.5)]*4; F += [(i,i+1,i+2),(i,i+2,i+3)]
    write(name, [(A(P), A(N), A(U), np.ones((len(P),4)), np.tile(A((0,0,255)), (len(P),1)), A(F))], 1)
JOBS = {'gable_flat0':(bout_plat,0), 'gable_flat1':(bout_plat,1), 'balcony':(balcon,), 'dormer':(lucarne,), 'pediment':(fronton,), 'cupola':(clocheton,), 'vent':(lanterneau,), 'flue':(tuyau,), 'sawbench':(scie,), **{f'{n}_{s}':(f, s) for n, f, l in (('furnace',fourneau,('brick','stone','conc')), ('silo',silo,('conc','brick','iron','wood')), ('gasometer',gazometre,('brick','stone','conc')), ('fountain',fontaine,('stone','brick','conc'))) for s in l}, 'castings':(moulages,), 'corner_conc':(corner,'cimb')}
for n, c, f in (('awning',2,store), ('logs',2,pile_bois), ('planks',2,pile_planches), ('coal',2,tas_charbon), ('stall',2,etal)): variants(JOBS, n, c, f)
for st in range(2):
    for n, c, f in (('shop',3,vitrine), ('shopdoor',1,entree), ('gate',2,portail), ('open',2,poteaux), ('cbay',2,verriere), ('roof_flat',2,terrasse), ('roof_shed',2,shed), ('roof_mans',2-st,mansarde)): variants(JOBS, f'{n}{st}', c, f, st)
    for s in ('plaster','stone','brick'): JOBS[f'gable_mans_{s}{st}'] = (bout_mansarde, s, st)
    for s in ('plaster','stone','brick','conc','iron'): variants(JOBS, f'tall_{s}{st}', 2 if st else 1, mur, 'tall', s, st)
    for s in ('half','conc'):
        JOBS[f'gable_{s}{st}'] = (pignon, s, st); variants(JOBS, f'window_{s}{st}', 2 if st or s == 'half' else 1, mur, 'window', s, st); variants(JOBS, f'door_{s}{st}', 1, mur, 'door', s, st)
    for s in ('brick','conc'): JOBS[f'gable_shed_{s}{st}'] = (bout_shed, s, -1, st); JOBS[f'gable_shed_{s}w{st}'] = (bout_shed, s, 1, st)
for s in ('half','conc'):
    for st in range(3): variants(JOBS, f'solid_{s}{st}', (1,2,2)[st], mur, 'solid', s, st)
for b in json.load(open(f'{ICI}/../sim/batiments.json')):
    if b.get('sign'): JOBS['sign_'+b['id']] = (enseigne, b['sign'], b['cat'])
