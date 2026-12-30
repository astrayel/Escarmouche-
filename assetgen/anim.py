"""Animations : poses-clés résolues par cinématique inverse, exportées en textures d'os (3 texels RGBA32F par os)."""
import json
from scipy.spatial.transform import Rotation as Q3
from units import *
S01 = lambda t: t*t*(3-2*t)
def norm(p): p = dict(p); p.setdefault('hip', sway(p['lean'], p.get('yaw', 0), p.get('roll', 0))); p.setdefault('up', (0,1,0)); p['feet'] = [(tuple(f)+(None, 0.)[len(f)-2:])[:4] for f in p['feet']]; return p
def grip(p, k, sabre=False):
    """Main de la pose : celle imposée, sinon la prise par défaut (voir `solve`)."""
    if p.get(k) is not None: return p[k]
    if sabre: T = euler(p['lean'], p.get('yaw', 0), p.get('roll', 0)); return (A(p['wp']), basis(p['wd'])) if k == 'right' else (T@A((-.12,.22,.33))+A(p['pel']), T@basis((0,.1,1)))
    return on(p, *((0,-.035,-.02) if k == 'right' else (0,-.012,.33)))
def on(p, x, y, z): W = basis(p['wd']); return A(p['wp'], float)+W@A((x,y,z)), W
def slerp(a, b, t): return a[0]+(b[0]-a[0])*t, a[1]@Q3.from_rotvec(Q3.from_matrix(a[1].T@b[1]).as_rotvec()*t).as_matrix()
def mix(a, b, t, sabre=False):
    m = lambda x, y: None if x is None or y is None else tuple(m(i, j) for i, j in zip(x, y)) if isinstance(x, (tuple, list)) else x+(y-x)*t
    a, b = norm(a), norm(b); H = {k for k in ('left', 'right') if a.get(k) is not None or b.get(k) is not None}
    return {**{k: m(a.get(k, 0), b.get(k, 0)) for k in {*a, *b}-{'left', 'right'}}, **{k: slerp(grip(a, k, sabre), grip(b, k, sabre), t) for k in H}}
def flow(ks, n, sabre=False):
    """Comme `keys`, mais le geste traverse les poses-clés sans s'y arrêter (courbe d'Hermite) ; une pose répétée marque un arrêt."""
    T, K = [k[0] for k in ks], [norm(k[1]) for k in ks]; H = {k for k in ('left', 'right') if any(p.get(k) is not None for p in K)}; Q = [{**p, **{k: grip(p, k, sabre)[0] for k in H}} for p in K]; o = []
    def tan(i): return {} if i in (0, len(K)-1) or ks[i][1] is ks[i-1][1] or ks[i][1] is ks[i+1][1] else {i+1: 1/(T[i+1]-T[i-1]), i-1: -1/(T[i+1]-T[i-1])}
    def total(L):
        if any(v is None for v, _ in L): return None
        if isinstance(L[0][0], (tuple, list)): return tuple(total([(v[j], w) for v, w in L]) for j in range(len(L[0][0])))
        return sum(v*w for v, w in L)
    for t in np.linspace(0, 1, n):
        i = min(max(j for j, a in enumerate(T) if a <= t+1e-9), len(T)-2); d = T[i+1]-T[i]; u = (t-T[i])/d; W = {i: 2*u**3-3*u*u+1, i+1: 3*u*u-2*u**3}
        for j, h in ((i, u**3-2*u*u+u), (i+1, u**3-u*u)):
            for q, w in tan(j).items(): W[q] = W.get(q, 0)+w*h*d
        L = [(Q[j], w) for j, w in W.items()]; p = {k: total([(q.get(k, 0), w) for q, w in L]) for k in set().union(*Q)-H}; o.append({**p, **{k: (total([(q[k], w) for q, w in L]), slerp(grip(K[i], k, sabre), grip(K[i+1], k, sabre), u)[1]) for k in H}})
    return o
def keys(ks, n, sabre=False):
    """ks : [(instant 0..1, pose)] -> n poses."""
    o = []
    for t in np.linspace(0, 1, n):
        i = max(j for j, k in enumerate(ks) if k[0] <= t+1e-9); o.append(ks[i][1] if i == len(ks)-1 else mix(ks[i][1], ks[i+1][1], S01((t-ks[i][0])/(ks[i+1][0]-ks[i][0])), sabre))
    return o
pose = lambda **k: k
def aloft(d): d = A(d, float); d = d/np.linalg.norm(d); return dict(wd=tuple(d), up=tuple(A((0,1,0))-d[1]/(1+d[2])*(d+A((0,0,1)))))  # arme pointée vers `d` sans demi-tour du poignet au passage de la verticale
AIM = pose(pel=(0,.9,-.02), lean=.1, hp=.06, feet=[((.13,.0,-.2),0,(.3,0,1),.6),((-.12,0,.22),0,(-.1,0,1),0.)], wp=(.105,1.475,.34), wd=(0,0,1), yaw=.3, hyaw=-.3)
KNEEL = pose(pel=(0,.52,-.06), lean=.12, hp=.06, feet=[((.13,.09,-.4),.95,(.2,-.6,1),.2),((-.13,0,.33),0,(0,1,.5),0.)], wp=(.105,1.1,.3), wd=(0,0,1), yaw=.25, hyaw=-.25)
PRONE = pose(pel=(0,.18,-.5), lean=1.14, hip=(1.42,0,0), hp=.02, feet=[((.27,.13,-1.38),1.5,(.6,-.3,0),0.),((-.22,.13,-1.39),1.5,(-.6,-.3,0),0.)], wp=(.1,.36,.27), wd=(0,0,1), yaw=-.06, hyaw=.06)
def port(b=0, lk=0): return pose(pel=(.012*lk,.915+b*.004,0), hip=(.02,.05*lk,-.03*lk), lean=.04+b*.012, hp=.03, hyaw=lk, feet=[((.13,0,-.06),0,(.25,0,1),.3),((-.13,0,.1),0,(-.2,0,1),-.15)], wp=(.13,1.1+b*.01,.26), wd=(-.62,.5,.6))
STEP, WALK, LOCO = 1.95, 1.35, 20  # mètres par cycle de course et de marche, images par cycle
def feet(ph, step=STEP, duty=.36, lift=.2, wide=.085, back=.03, toe=.95):
    """Appui de durée `duty`, à la vitesse exacte du sol (le pied ne glisse pas), pivot sur les orteils, puis retour du pied, talon à la fesse."""
    o = []; a = step*duty/2; ps = -.12 if duty < .5 else -.28
    for i, sx in enumerate((1, -1)):
        f = (ph+i*.5) % 1
        if f < duty: q = f/duty; z = a*(1-2*q); p = ps*max(0, 1-q*4)**2+toe*max(0, (q-.5)*2)**1.7; y = 0.
        else: q = (f-duty)/(1-duty); m = -step*(1-duty)*.8; z = -a*(2*q**3-3*q*q+1)+a*(3*q*q-2*q**3)+m*(2*q**3-3*q*q+q); y = lift*np.sin(np.pi*q**.8)**1.25; p = toe*(1-q)**2+(1.25 if duty < .5 else .35)*np.sin(np.pi*min(1, q*1.25))**1.3+ps*q**3
        o.append(((sx*wide, float(y+(.066*np.sin(p) if p > 0 else -.08*np.sin(p))), float(z-back+.066*(1-np.cos(p))*(p > 0))), float(p), (sx*.12,0,1), sx*.06))
    return o
def gait(ph, step, duty, lift, y0, bob, sway=.012, turn=.16, tip=.05, **k):
    """Cycle complet : le bassin monte, tourne et bascule avec les jambes, le buste compense, l'arme suit avec retard."""
    c = lambda d=0., m=1: float(np.cos((ph-duty/2-d)*m*6.2832)); fast = duty < .5; up = lambda d=0.: -c(d, 2) if fast else c(d, 2); s = float(np.cos(ph*6.2832)); p = dict(pel=(sway*c(),y0+bob*up(),.012*c(.1, 2)), hip=(.12 if fast else .03,-turn*s,tip*c()), yaw=.75*turn*s, roll=-.35*tip*c(), hyaw=-.75*turn*s, hr=.2*tip*c(), feet=feet(ph, step, duty, lift))
    return {**p, 'lean':.27, 'hp':.02*up(.1), 'wp':(.14+.03*s,1.09+y0-.9+1.35*bob*up(.09),.31+.012*s), 'wd':(-.55,.42+.05*up(.16),.75), **k}
def run(ph, **k): return gait(ph, STEP, .36, .2, .885, .032, **k)
def kick(P): return [dict(P, wp=(P['wp'][0]+.006*r, P['wp'][1]+.016*r, P['wp'][2]-.075*r), wd=(.02*r,.085*m,1), lean=P['lean']-.055*b, yaw=P.get('yaw', 0)+.05*b, hp=P['hp']-.05*b, pel=(P['pel'][0],P['pel'][1]-.006*b,P['pel'][2]-.02*b)) for r, m, b in ((0,0,0),(1,.75,.5),(.7,1,1),(.38,.7,.95),(.15,.4,.65),(.03,.18,.35),(0,.05,.14),(0,0,0))]
LOOP = 8  # images de respiration en fin de tir, jouées en boucle
def fire(P, act=None):
    """Recul, geste de rechargement (culasse à main droite ou chargeur à main gauche), puis respiration."""
    x, y, z = P['wp']; low = dict(P, wp=(x,y-.05,z), wd=(-.06,.1,1), hp=P['hp']+.1); belt = euler(P['lean'], P.get('yaw', 0))@A((-.2,.1,.16))+A(P['pel']); R = basis(P['wd'])
    if act == 'bolt': b = lambda dx, dy, dz: dict(low, right=on(low, dx, dy, dz)); g = keys([(0,P),(.2,b(.055,.0,.03)),(.32,b(.05,.04,.03)),(.48,b(.05,.04,-.09)),(.64,b(.05,.04,.03)),(.76,b(.055,.0,.03)),(1,P)], 20)
    elif act == 'mag': b = lambda *o: dict(low, wd=(-.25,.18,1), left=on(low, *o)); g = keys([(0,P),(.14,b(-.04,-.1,.13)),(.26,b(-.06,-.24,.1)),(.45,dict(low, wd=(-.25,.18,1), left=(belt, R))),(.55,dict(low, wd=(-.25,.18,1), left=(belt, R))),(.74,b(-.05,-.2,.12)),(.82,b(-.04,-.09,.13)),(1,P)], 32)
    else: g = []
    return kick(P)+g[1:]+[dict(P, wp=(x+.004*np.sin(a),y+.006*np.sin(2*a),z), lean=P['lean']+.012*np.sin(a), hyaw=P.get('hyaw', 0)+.05*np.sin(a)) for a in np.arange(LOOP)/LOOP*6.283]
FL = lambda x, z, p=0., y=0.: ((x,y,z),p,(x,.3,1),0.)
DEADB = pose(pel=(0,.13,-.45), lean=-1.34, hp=-1.15, hip=(-1.45,0,0), feet=[FL(.2,.4,-1.2,.05),FL(-.26,.33,-1.1,.05)], wp=(.55,.07,-.7), wd=(.3,.02,1), right=(A((.62,.08,-.75)), np.eye(3)), left=(A((-.6,.08,-1.0)), np.eye(3)))
DEADF = pose(pel=(0,.15,.35), hip=(1.4,0,0), lean=1.5, hp=1.35, feet=[((.18,.07,-.5),1.5,(.6,-.3,0),0.),((-.25,.07,-.42),1.5,(-.6,-.3,0),0.)], wp=(.42,.06,1.0), wd=(.5,.02,1), right=(A((.42,.08,1.15)), np.eye(3)), left=(A((-.4,.08,1.2)), np.eye(3)))
arm = lambda x, y, z, d=(0,0,1): (A((x,y,z)), basis(d))
def tumble(d, end, *ks):
    """Chute dans le sens `d` (1 : en avant) : impact, armes lâchées, perte d'appui, choc au sol avec rebond, puis `end`."""
    drop = lambda y, z, q: dict(wp=(.42,y,z), wd=(.25,q,1)); hit = pose(pel=(0,.86,d*.05), lean=d*.32, hp=-d*.35, yaw=.35, hyaw=-.1, hip=(d*.1,.1,0), feet=[FL(.14,-.12),FL(-.14,.17)], **drop(1.12, .36, .45), right=arm(.42,1.22,.34,(.4,.5,.8)), left=arm(-.4,1.3,.3,(-.4,.6,.7)))
    b = dict(end, pel=(end['pel'][0],end['pel'][1]+.045,end['pel'][2]), hp=end['hp']+.12*d, feet=[((f[0][0],f[0][1]+q,f[0][2]),*f[1:]) for f, q in zip(end['feet'], (.09,.05))]); return [(0,dict(AIMS[1], hp=.05)), (.15,hit), *ks, (.72,end), (.82,b), (.92,end), (1,end)]
BACK = pose(pel=(0,.6,-.2), lean=-.72, hp=.35, yaw=.2, hyaw=0, hip=(-.35,.1,0), feet=[FL(.16,-.18,-.1),FL(-.16,.28,-.35,.03)], wp=(.46,.62,.12), wd=(.3,-.1,1), right=arm(.55,1.02,.12,(.6,.5,.5)), left=arm(-.6,1.12,.05,(-.6,.6,.4)))
FRONT = pose(pel=(0,.56,.2), lean=.78, hp=.1, yaw=-.15, hyaw=0, hip=(.4,-.05,0), feet=[((.15,.03,-.3),.75,(.25,-.2,1),.1),((-.16,.02,-.05),.4,(-.2,0,1),-.1)], wp=(.44,.45,.62), wd=(.35,-.25,1), right=arm(.36,.72,.85,(.2,-.3,1)), left=arm(-.38,.8,.8,(-.3,-.2,1)))
SW = lambda p, d, **k: pose(**{**dict(pel=(0,.9,0), lean=.08, hp=.02, feet=[FL(.14,-.18),FL(-.13,.2)]), **k, 'wp':p, **aloft(d)})
TH = lambda p, d, l, heel=0., **k: pose(**{**dict(pel=(0,.89,0), lean=.02, hp=.03, feet=[((.14,.066*np.sin(heel),-.26),heel,(.2,-.1,1),.35),FL(-.13,.28)]), **k, 'wp':p, **aloft(d), 'left':arm(*l, (.2,.4,1))})  # la charge suit la main droite, `gone` l'efface une fois lancée
# Variantes de tenue au tir ; la première sert de référence aux autres clips
AIMS = [AIM, dict(AIM, pel=(0,.8,-.05), lean=.24, hp=-.02, feet=[((.17,.0,-.3),.1,(.4,0,1),.6),((-.14,0,.32),0,(-.1,0,1),0.)], wp=(.105,1.33,.38)), dict(AIM, pel=(0,.92,0), lean=.02, yaw=.62, hyaw=-.62, feet=[FL(.15,-.13),FL(-.1,.13)], wp=(.1,1.5,.33))]
KNEELS = [KNEEL, dict(KNEEL, pel=(0,.43,-.16), lean=.2, feet=[((.13,.1,-.36),1.1,(.35,-.5,1),.2),((-.17,0,.4),0,(-.1,1,.5),0.)], wp=(.105,1.02,.28)), dict(KNEEL, pel=(0,.47,-.1), lean=.24, feet=[((.2,0,-.06),0,(.6,.4,1),.4),((-.17,0,.24),0,(-.3,.6,1),-.1)], wp=(.105,1.02,.33))]
PRONES = [PRONE, dict(PRONE, feet=[((.46,.13,-1.09),1.5,(1,-.1,.2),.4),((-.14,.13,-1.4),1.5,(-.6,-.3,0),0.)], roll=.06)]
def cyc(f, n=12): return [f(t/n*2*np.pi) for t in range(n)]
P0 = port(); HANG = lambda sx, x=.3, y=.86, z=.04: (A((sx*x,y,z)), basis((0,-1,.12), (0,0,1)))
# gestes d'attente : partent de la pose de repos et y reviennent
fid = lambda n, *ks, end=P0, sabre=False: keys([(0,end), *ks, (1,end)], n, sabre)
hold = lambda a, b, p, q=None: [(a,p),(b,q or p)]
REST = pose(pel=(.02,.92,0), lean=.0, hp=.05, feet=[FL(.15,-.03),FL(-.15,.05)], wp=(.27,.4,.12), wd=(-.06,1,.06), left=HANG(-1)); REST = dict(REST, right=(A((.25,.98,.17)), basis((-.5,.1,.9))))
HELM = lambda b=0: dict(port(), hp=.12, hyaw=.1+b, left=(A((-.13,1.71,.1)), basis((.5,.35,.8))))
CHECK = lambda b=0: pose(pel=(-.02,.91,0), lean=.08, hp=.38, yaw=.1, hyaw=.05, feet=[FL(.15,-.08),FL(-.13,.12)], wp=(.1,1.14,.27), wd=(-.75+b,.1,.55))
CROUCH = lambda lk: dict(KNEELS[1], lean=.12, hp=.02, yaw=0, hyaw=lk, wp=(.14,.82,.24), wd=(-.6,.55,.6))
SHIFT = lambda s, lk: dict(port(), pel=(.05*s,.89,0), roll=-.05*s, hyaw=lk, feet=[FL(.17,-.05 if s > 0 else .06),FL(-.17,.1)])
OFF = pose(pel=(0,.92,0), lean=0, hp=.02, feet=[FL(.13,-.06),FL(-.13,.08)], wp=(.35,.8,.09), wd=(.1,-.45,.85), left=HANG(-1))
SPY = lambda y: dict(OFF, lean=-.04, yaw=y, hyaw=y*.4, wp=(.34,.84,.13), left=(euler(0, y*1.4)@A((-.035,1.62,.17)), euler(0, y*1.4)@basis((0,.2,1))))
POINT = lambda y: dict(OFF, lean=.1, yaw=-.2, hyaw=y+.2, left=(A((-.42+.1*y,1.52,.52)), basis((-.4+.2*y,.1,1))))
SLOPE = lambda lk: pose(pel=(0,.92,0), lean=-.02, hp=.02, hyaw=lk, feet=[FL(.13,-.05),FL(-.13,.07)], wp=(.2,1.36,.26), wd=(.05,.6,-1), right=(A((.19,1.28,.31)), basis((-.2,.6,.6))), left=HANG(-1))
ASIDE = lambda lk: dict(OFF, hyaw=lk, pel=(-.03,.91,0), roll=.04)
# servants, mains libres : `at_` place les deux mains
at_ = lambda P, r, l, rd=(0,0,1), ld=(0,0,1): dict(P, right=(A(r), basis(rd)), left=(A(l), basis(ld)))
GUNNER = lambda a: at_(dict(KNEELS[0], yaw=0, hyaw=.12*np.sin(a), lean=.2, hp=.05), (.17+.02*np.cos(a),.92+.03*np.sin(a),.38), (-.16,.98,.42))
SHELL = lambda y, z, l=.12, h=0.: at_(dict(KNEELS[2], yaw=0, lean=l, hyaw=h), (.09,y,z), (-.09,y,z+.05), (-1,.2,.4), (1,.2,.4))
GLASS = lambda y: at_(dict(KNEELS[1], lean=.04, yaw=y, hyaw=y*.4), euler(0, y*1.4)@A((.05,1.14,.06)), euler(0, y*1.4)@A((-.05,1.14,.06)), ld=(.1,.2,1))
WAIT = lambda lk: at_(dict(KNEELS[1], lean=.16, yaw=0, hyaw=lk), (.14,.62,.26), (-.14,.66,.3))
def haul(ph): return at_(dict(run(ph), lean=.5, hp=-.3, yaw=0, hyaw=0), (.24,1.05,.55), (-.24,1.05,.55), (0,.5,1), (0,.5,1))
MEND = lambda a: at_(dict(KNEELS[1], lean=.5, hp=.35, yaw=0, hyaw=.06*np.sin(a), wp=(.42,.12,.12), wd=(0,0,1)), (.13+.05*np.cos(a),.42+.05*np.sin(a),.46), (-.12+.03*np.sin(2*a),.42+.04*np.cos(a),.48))
loco = lambda f: [f(t/LOCO) for t in range(LOCO)]
def arms(p, ph, k=1., **o):
    """Arme tenue au creux de la main droite, bras qui balancent à l'opposé des jambes."""
    s, h = np.cos(ph*6.2832), p['pel'][1]-.885; e = np.cos((ph-.06)*6.2832); return {**p, 'wp':(.345,.85+h+.03*k*abs(e),.1-.13*k*e), 'wd':(.03,.1-.12*k*e,1), 'left':(A((-.28+.05*k*max(0, e),1.02+h+.06*k*e,.12+.22*k*e)), basis((.12+.25*k*max(0, e),.3+.55*k*e,1))), **o}
walk = lambda ph: gait(ph, WALK, .62, .075, .925, .014, sway=.02, turn=.1, tip=.05, lean=.06)
flee = lambda ph: arms(gait(ph, STEP*1.05, .33, .26, .88, .04), ph, 1.3, lean=.34, hp=-.05)
TRAIL = lambda ph: arms(run(ph), ph, .85, lean=.22)
low = lambda ph: (lambda w: gait(ph, STEP*.9, .42, .15, .78, .016, turn=.12, lean=.52, hp=-.28, wp=(.17+.02*w,.93+.012*np.cos(ph*12.566),.27), wd=(-.12,.06,1)))(np.cos(ph*6.2832))
sprint = lambda ph: gait(ph, STEP*1.05, .33, .25, .88, .038, turn=.2, lean=.44, hp=-.22, wp=(.12+.03*np.cos(ph*6.2832),.88-.045*np.cos((ph-.255)*12.566),.4), wd=(-.2,.2,.95))
def shoulder(ph): p = arms(run(ph), ph, .85, lean=.14); y = 1.33-.03*np.cos((ph-.24)*12.566); return dict(p, wp=(.21,y,.27), wd=(.05,.5,-1), right=(A((.2,y-.06,.32)), basis((-.2,.6,.6))))
S0 = SW((.33,.98,.2), (.1,.75,.6)); SHOULD = lambda lk: SW((.27,1.1,.2), (.05,.75,-.55), lean=0, hyaw=lk, up=(0,0,-1))
LAST = lambda p: [(.86,p),(1,p)]
KNEES = lambda d: pose(pel=(0,.5,-.02), lean=.18+.22*d, hp=.45+.15*d, yaw=0, hyaw=.1, hip=(.05,0,0), feet=[((.15,.07,-.42),1.35,(.2,-.6,1),.1),((-.15,.07,-.4),1.35,(-.2,-.6,1),-.1)], wp=(.42,.05,.35), wd=(.3,.0,1), right=arm(.3,.62,.2,(.1,-.7,.6)), left=arm(-.02,.98,.2,(1,.35,.1)))
SIDE = lambda d: pose(pel=(.12,.16,d*.2), lean=d*1.42, hp=d*.9, roll=-.5, yaw=.75, feet=[((.42,.06,-d*.5),1.2*d,(.8,.1,.5),.5),((.0,.12,-d*.62),1.2*d,(.8,.1,.4),.5)], wp=(.6,.06,d*.6), wd=(.8,.02,.6), right=(A((.62,.08,d*.7)), np.eye(3)), left=(A((.1+.2*d,.1,.325+.625*d if d > 0 else -.3)), np.eye(3)))
# (nom, poses, sabre, images bouclées en fin de clip, images par seconde ou, pour une course, mètres par cycle)
IDLE = 12/3.2
FOOT_CLIPS = [('idle', cyc(lambda a: port(np.sin(a), .35*np.sin(a))), 0, 12, IDLE), ('look', fid(24, *hold(.2,.42,port(0,.75),port(1,.8)), *hold(.62,.82,port(0,-.8),port(1,-.7))), 0, 24, 5),
 *[(n, fid(60, *hold(.09,.4,f(0),f(.5)), *hold(.6,.91,f(-.5),f(0))), 0, 60, 6) for n, f in (('rest', lambda y: dict(REST, hyaw=y)), ('crouch', CROUCH), ('slope', SLOPE), ('aside', ASIDE))], ('helmet', fid(20, *hold(.3,.45,HELM(),HELM(.15)), (.65,HELM(-.1))), 0, 20, 8), ('check', fid(28, *hold(.2,.4,CHECK(),CHECK(.2)), *hold(.6,.8,CHECK(-.1),CHECK(.1))), 0, 28, 7),
 ('shift', fid(28, *hold(.2,.45,SHIFT(1,.3),SHIFT(1,-.1)), *hold(.65,.85,SHIFT(-1,-.4),SHIFT(-1,.1))), 0, 28, 5),
 ('wipe', fid(24, *hold(.25,.5,HELM(.2),HELM(-.15)), (.75, port(0, .25))), 0, 24, 7),
 ('stretch', fid(30, *hold(.22,.52,dict(REST, lean=-.14, hp=-.2, hyaw=.35), dict(REST, lean=-.1, hp=-.15, hyaw=-.35)), (.8, port(0, 0))), 0, 30, 6),
 ('lead', cyc(lambda a: dict(OFF, lean=.012*np.sin(a), hyaw=.4*np.sin(a))), 0, 12, IDLE), ('spy', fid(40, *hold(.14,.3,SPY(0),SPY(.35)), *hold(.6,.86,SPY(-.4),SPY(0)), end=OFF), 0, 40, 7), ('point', fid(28, *hold(.2,.5,POINT(0),POINT(.1)), *hold(.65,.82,POINT(-.5),POINT(-.4)), end=OFF), 0, 28, 8),
 ('salute', fid(26, *hold(.2,.68,dict(OFF, lean=-.04, hyaw=.05, right=(A((.16,1.62,.18)), basis((-.3,.9,.2)))), dict(OFF, lean=-.02, hyaw=0, right=(A((.16,1.63,.18)), basis((-.3,.9,.2))))), end=OFF), 0, 26, 8),
 *[(n, loco(f), 0, LOCO, d) for n, f, d in (('run', run, STEP), ('trail', TRAIL, STEP), ('low', low, STEP*.9), ('shoulder', shoulder, STEP), ('flee', flee, STEP*1.05), ('haul', haul, STEP), ('sprint', sprint, STEP*1.05), ('walk', walk, WALK), ('stroll', lambda ph: arms(walk(ph), ph, .55), WALK))],
 ('reload', fire(AIM, 'mag')[8:], 0, LOOP, 16),
 *[(f'{n}{b}{i or ""}', fire(P, {'':'mag', 'b':'bolt'}[b]), 0, LOOP, 18) for n, Ps in (('aim', AIMS), ('kneel', KNEELS), ('prone', PRONES)) for b in ('', 'b') for i, P in enumerate(Ps)],
 ('throw', flow([(0,P0),(.12,TH((.3,.98,.16), (.1,.6,.8), (-.2,1.12,.3))),(.36,TH((.44,1.5,-.4), (.2,.8,-.6), (-.34,1.5,.42), pel=(.03,.85,-.12), lean=-.2, yaw=.65, hyaw=-.6, hip=(-.05,.45,0))),(.54,TH((.32,1.78,.22), (-.05,.7,.7), (-.36,1.25,.2), pel=(0,.87,.1), lean=.22, yaw=-.15, hyaw=.1, hip=(.1,-.05,0), heel=.7)),(.6,TH((.24,1.6,.5), (-.1,.1,1), (-.34,1.05,.05), pel=(0,.86,.14), lean=.36, yaw=-.35, hyaw=.3, hip=(.15,-.2,0), heel=.9, gone=1)),(.74,TH((-.06,1.0,.5), (-.4,-.5,.8), (-.32,.95,-.05), pel=(0,.84,.15), lean=.45, yaw=-.5, hyaw=.45, hip=(.15,-.25,0), heel=.95, gone=1)),(.9,TH((.2,.95,.2), (-.3,.4,.8), (-.12,1.05,.3), pel=(0,.89,.05), lean=.12, gone=.5)),(1,P0)], 20), 0, 0, 21.4),
 ('lob', flow([(0,P0),(.12,TH((.3,.98,.16), (.1,-.5,.8), (-.2,1.12,.3))),(.36,TH((.4,.78,-.42), (.05,-.85,-.5), (-.32,1.1,.4), pel=(.02,.76,-.08), lean=.32, yaw=.4, hyaw=-.35, hip=(.1,.3,0))),(.54,TH((.3,1.1,.5), (0,.1,1), (-.36,1.05,.1), pel=(0,.86,.06), lean=.14, yaw=-.15, hyaw=.1, hip=(.1,0,0), heel=.4)),(.6,TH((.26,1.4,.52), (0,.9,.5), (-.36,1.0,.02), pel=(0,.9,.08), lean=.04, yaw=-.22, hyaw=.2, hip=(.05,-.1,0), heel=.6, gone=1)),(.74,TH((.2,1.78,.36), (0,1,.1), (-.34,.95,-.02), pel=(0,.92,.08), lean=-.06, yaw=-.3, hyaw=.25, hip=(0,-.1,0), heel=.6, gone=1)),(.9,TH((.2,1.0,.24), (-.3,.4,.8), (-.12,1.05,.3), pel=(0,.9,.03), lean=.04, gone=.5)),(1,P0)], 20), 0, 0, 21.4),
 ('dig', cyc(lambda a: dict(KNEEL, lean=.75+.18*np.sin(a), hp=.6, wp=(.12,.42+.1*np.sin(a),.5), wd=(-.15,-.75,.65), yaw=.1, hyaw=0)), 0, 12, 15), ('scoop', cyc(lambda a: dict(AIMS[1], pel=(0,.72,-.1), lean=.8+.16*np.sin(a), hp=.35, wp=(.1+.12*max(0, np.sin(a)),.5+.16*np.sin(a),.5), wd=(-.2,-.8,.6), yaw=.3*np.sin(a), hyaw=0), 16), 0, 16, 13), ('mend', cyc(MEND, 16), 0, 16, 10),
 ('gunner', cyc(GUNNER), 0, 12, IDLE), ('loader', keys([(0,SHELL(.95,.3)),(.18,SHELL(.95,.55,.4)),(.3,SHELL(.95,.5,.3)),(.55,SHELL(.42,.3,.62,.3)),(.7,SHELL(.42,.3,.62,.3)),(1,SHELL(.8,.28))], 28)+cyc(lambda a: SHELL(.8+.01*np.sin(a),.28,.12,.3*np.sin(a)), LOOP), 0, LOOP, 14),
 ('spotter', keys([(0,GLASS(-.3)),(.45,GLASS(.35)),(.6,GLASS(.3)),(1,GLASS(-.3))], 32), 0, 32, 6), ('wait', cyc(lambda a: WAIT(.6*np.sin(a)), 16), 0, 16, 3.5),
 ('deathb', flow(tumble(-1, DEADB, (.42,BACK)), 26), 0, 0, 24), ('knelb', flow(tumble(-1, DEADB, (.3,KNEES(-1)), (.42,KNEES(-1)), (.58,dict(KNEES(-1), lean=-.7, hp=-.3, pel=(0,.34,-.2), right=arm(.5,.5,-.2), left=arm(-.5,.6,-.2)))), 36), 0, 0, 24), ('sideb', flow(tumble(-1, SIDE(-1), (.42,dict(BACK, roll=-.3, yaw=.55))), 26), 0, 0, 24),
 ('deathf', flow(tumble(1, DEADF, (.42,FRONT)), 26), 0, 0, 24), ('knelf', flow(tumble(1, DEADF, (.28,KNEES(0)), (.46,KNEES(1)), (.6,dict(FRONT, pel=(0,.36,.12), lean=1.05))), 38), 0, 0, 24), ('sidef', flow(tumble(1, SIDE(1), (.42,dict(FRONT, roll=-.3, yaw=.45))), 26), 0, 0, 24),
 ('sidle', cyc(lambda a: SW((.33,.98+.01*np.sin(a),.2), (.1,.75,.6), hyaw=.3*np.sin(a))), 1, 12, IDLE), ('sshoulder', fid(32, *hold(.18,.45,SHOULD(.4),SHOULD(.1)), *hold(.65,.84,SHOULD(-.5),SHOULD(0)), end=dict(S0, up=(0,0,-1)), sabre=True), 1, 32, 6),
 ('flourish', fid(28, (.2,SW((.42,1.2,.35), (.7,.5,.5))), (.4,SW((.4,1.1,.42), (.3,-.6,.8), lean=.12)), (.6,SW((.34,1.15,.4), (-.7,.2,.7), lean=.1)), (.8,SW((.33,1.3,.35), (0,1,.2))), end=S0, sabre=True), 1, 28, 14), ('edge', fid(28, *hold(.25,.75,SW((.22,1.12,.36), (-.85,.35,.3), hp=.3, left=(A((-.2,1.3,.42)), basis((-.8,.3,.3)))),SW((.24,1.14,.36), (-.8,.42,.3), hp=.3, left=(A((-.3,1.38,.42)), basis((-.8,.3,.3))))), end=S0, sabre=True), 1, 28, 7),
 ('scrouch', fid(28, *hold(.2,.75,SW((.34,.82,.26),(.15,.4,.85), pel=(0,.78,0), lean=.28, hyaw=.3), SW((.34,.84,.26),(.1,.45,.85), pel=(0,.79,0), lean=.25, hyaw=-.3)), end=S0, sabre=True), 1, 28, 6),
 ('srun', [run(t/14, wp=(.36,1.05+.03*np.sin(t*.9),.1+.14*np.sin(t/14*6.283)), wd=(.05,.8,.6)) for t in np.arange(LOCO)*14/LOCO], 1, LOCO, STEP), ('sraise', [run(t/14, wp=(.34,1.68+.03*np.sin(t/14*12.566),.1), wd=(.1,.9,.35), hp=-.1) for t in np.arange(LOCO)*14/LOCO], 1, LOCO, STEP), ('slevel', [run(t/14, wp=(.3,1.1+.02*np.sin(t/14*12.566),.34), wd=(-.08,.12,1), lean=.36) for t in np.arange(LOCO)*14/LOCO], 1, LOCO, STEP),
 ('sstrike', flow([(0,SW((.36,1.3,.15),(0,1,.3))),(.3,SW((.34,1.75,-.05),(.2,.8,-.6), lean=-.12, yaw=.4, hyaw=-.35)),(.55,SW((.12,1.25,.52),(-.2,-.1,1), lean=.32, yaw=-.3, hyaw=.25)),(.7,SW((-.12,.95,.42),(-.7,-.5,.5), lean=.3, yaw=-.4, hyaw=.3)),(1,S0)], 16, True), 1, 0, 26),
 ('sback', flow([(0,SW((.2,1.2,.3),(-.3,1,.3))),(.3,SW((-.16,1.42,.28),(-.8,.5,-.3), lean=.05, yaw=-.5, hyaw=.45)),(.55,SW((.28,1.3,.52),(.3,.05,1), lean=.25, yaw=.05, hyaw=0)),(.7,SW((.55,1.2,.25),(1,.0,.2), lean=.2, yaw=.4, hyaw=-.3)),(1,S0)], 16, True), 1, 0, 26),
 ('sthrust', flow([(0,SW((.33,1.1,.15),(0,.3,1))),(.3,SW((.34,1.2,-.12),(-.05,.05,1), lean=-.05, yaw=.45, hyaw=-.4)),(.5,SW((.14,1.3,.62),(-.03,.02,1), pel=(0,.8,.1), lean=.38, yaw=-.35, hyaw=.3, feet=[FL(.14,-.4,.3),FL(-.13,.42)])),(.65,SW((.14,1.28,.58),(-.03,.0,1), pel=(0,.8,.1), lean=.35, yaw=-.3, hyaw=.25, feet=[FL(.14,-.4,.3),FL(-.13,.42)])),(1,S0)], 16, True), 1, 0, 26),
 ('slunge', flow([(0,SW((.35,1.2,.1),(.2,.6,.7))),(.28,SW((.42,1.55,-.15),(.5,.7,-.4), lean=-.1, yaw=.5, hyaw=-.4)),(.55,SW((.05,1.15,.58),(-.4,-.2,.88), pel=(0,.78,.12), lean=.4, yaw=-.4, hyaw=.3)),(1,S0)], 16, True), 1, 0, 26)]
GAIT = ['run','trail','low','shoulder','flee','haul','sprint','walk','stroll','srun','sraise','slevel']  # cadence donnée en mètres par cycle
# Jeux de variantes tirés par le rendu (scene.rs) ; le premier clip est le plus courant à l'attente
FOOT_SETS = dict(idle=['idle','look','rest','helmet','check','crouch','shift','slope','aside','wipe','stretch'], idle_short=['idle','look','helmet','check','crouch','shift','aside','wipe','stretch'], idle_lead=['lead','spy','point','salute'], run=['run','trail','low','shoulder','sprint'], run_fight=['low','sprint','run','trail'], walk=['walk','stroll'], flee=['flee'], haul=['haul'],
 **{n+b: [f'{n}{b}{i or ""}' for i in range(k)] for n, k in (('aim', 3), ('kneel', 3), ('prone', 2)) for b in ('', 'b')}, throw=['throw','lob'], dig=['dig','scoop'], mend=['mend'], gunner=['gunner'], loader=['loader'], spotter=['spotter','wait'], deathb=['deathb','knelb','sideb'], deathf=['deathf','knelf','sidef'],
 sidle=['sidle','sshoulder','flourish','edge','scrouch'], srun=['srun','sraise','slevel'], sstrike=['sstrike','sback','sthrust','slunge'])
# ---------------------------------------------------------------- cheval
LEN = [(np.linalg.norm(A(a)-A(b)), np.linalg.norm(A(b)-A(d))) for a, b, d in HLEGS]
def horse(ph=None, t=0, die=0, graze=0, side=1, nod=0, turn=0, paw=0):
    """Os 15..30 ; renvoie aussi le mouvement du corps (R, pivot, translation). `side` : flanc de chute ; `paw` : antérieur droit levé."""
    piv = A((0,1.24,0)); g = ph is not None; s = np.sin((ph or 0)*2*np.pi)
    R = euler(.075*np.sin((ph or 0)*6.283+.8) if g else 0, 0, side*die*1.45); mv = A((side*die*.55,(.05*np.sin(ph*6.283-.6) if g else .008*np.sin(t*6.283))-die*.86,0)); bd = lambda p: R@(A(p)-piv)+piv+mv
    B = {HB:(R, bd(piv))}; nr = R@euler((.14*np.sin(ph*6.283+2.6) if g else .1+.07*np.sin(t*6.283))+die*.35+graze+nod, turn); n0 = A((0,1.42,.6)); B[HB+1] = (nr, bd(n0)); h0 = bd(n0)+nr@(A((0,1.86,1.0))-n0); B[HB+2] = (nr@euler(-.05 if g else .05*np.sin(t*12.566)-nod*.5, turn*.6), h0); B[HB+3] = (R@euler((.55+.2*s) if g else .05, 0, .12*np.sin(t*6.283)), bd((0,1.47,-.86)))
    for i, (a, b, d) in enumerate(HLEGS):
        A0 = bd(a); front = i < 2; pole = R@A((0,0,1 if front else -1))
        if g:
            f = (ph+(0,.13,.52,.4)[i]) % 1
            if f < .3: q = f/.3; dz, dy, p = .5*(1-2*q), 0., .25*q**2-.25*(1-q)**2
            else: q = (f-.3)/.7; dz, dy, p = -.5*np.cos(q*np.pi), .36*np.sin(q*np.pi)**1.3, 1.5*np.sin(min(1, q*1.45)*np.pi)**1.0-.25*q**2
            tg = A((d[0], d[1]+dy, a[2]+dz+(.05 if front else -.12)))
        elif die: tg = bd(A(d)+A((0,die*.22*(1+i%2),die*(.25 if front else -.2)))); p = .6*die
        else: k = paw if i == 0 else 0; tg, p = A(d)+A((0,.3*k,.22*k)), .9*k
        kn, en, hg = ik(A0, tg, *LEN[i], pole); q = HB+4+i*3; fr = (R if die else np.eye(3))@euler(p); B[q] = (basis(kn-A0, hg), A0); B[q+1] = (basis(en-kn, hg), kn); B[q+2] = (fr, en)
    return B, R, piv, mv
hbind = lambda: horse()[0]
RD = lambda wp, wd, lean=.1, **k: dict(SEAT, lean=lean, hp=0, wp=wp, **aloft(wd), **k); REIN = (A((-.1,1.98,.32)), basis((0,.1,1)))
rs = lambda ph=0: RD((.42,1.98+.03*np.sin(ph*6.283),.1), (.12,.95,.35), .12, left=REIN); rr = lambda ph=0: RD((.12,2.0+.03*np.sin(ph*6.283),.3), (-.6,.5,.6), .12); ra = RD((.105,2.31,.32), (0,0,1), .06, yaw=.3, hyaw=-.3)
strike = lambda n, *ks: keys([(0,rs()), *ks, (1,rs())], n, True)
CUTS = [('strike', (.3,RD((.55,2.7,-.05),(.2,.9,-.4), -.08, yaw=.3, hyaw=-.25, left=REIN)), (.55,RD((.52,1.95,.45),(.35,-.35,.9), .35, yaw=-.15, hyaw=.1, roll=-.12, left=REIN)), (.72,RD((.55,1.75,.15),(.6,-.6,.45), .3, left=REIN))),
 ('cut', (.3,RD((.1,2.6,.12),(-.7,.7,-.2), .0, yaw=-.35, hyaw=.3, left=REIN)), (.55,RD((.45,2.1,.5),(.2,-.15,1), .35, yaw=.05, hyaw=0, left=REIN)), (.72,RD((.68,2.05,.1),(1,-.1,.0), .22, yaw=.35, hyaw=-.3, left=REIN))),
 ('pierce', (.3,RD((.42,2.2,-.15),(.05,.05,1), -.02, yaw=.35, hyaw=-.3, left=REIN)), (.52,RD((.36,2.0,.62),(.05,-.2,1), .5, yaw=-.25, hyaw=.2, left=REIN)), (.68,RD((.36,2.02,.58),(.05,-.18,1), .46, yaw=-.2, hyaw=.15, left=REIN)))]
def still(n, rider, **k):
    """Attente d'un cycle de n images : cavalier et gestes du cheval fonctions de t dans 0..1."""
    return [(None, t/n, rider(t/n), 0, 0, 1, *(k.get(q, lambda t: 0)(t/n) for q in ('nod', 'turn', 'paw'))) for t in range(n)]
bump = lambda t, a, b: np.sin(np.clip((t-a)/(b-a), 0, 1)*np.pi)**2
snort, glance, scrape = dict(nod=lambda t: -.3*bump(t, .1, .35)+.25*bump(t, .3, .55)-.18*bump(t, .5, .75)), dict(turn=lambda t: .5*bump(t, .05, .6)-.4*bump(t, .5, 1)), dict(nod=lambda t: .3*bump(t, 0, .9), paw=lambda t: abs(np.sin(np.clip((t-.1)/.6, 0, 1)*3*np.pi)))
gal = lambda f: [(t/14, 0, f(t/14)) for t in range(14)]
def die(side, r): return [(None, 0, r, S01(min(1, t/10)), 0, side) for t in range(12)]
rsa = lambda ph: RD((.42,2.55+.03*np.sin(ph*6.283),.12), (.08,.95,.3), .2, left=REIN); rsl = lambda ph: RD((.38,2.12+.03*np.sin(ph*6.283),.5), (0,.05,1), .42, left=REIN); rrl = lambda ph: dict(rr(ph), lean=.42, hp=-.15, wp=(.12,1.92+.03*np.sin(ph*6.283),.42)); rrb = lambda t: dict(rr(t), hyaw=.8*bump(t, .05, .5)-.8*bump(t, .5, .95))
pat = lambda t: (lambda k: dict(rr(t), lean=.12+.35*k, left=slerp(grip(rr(t), 'left'), (A((-.16,1.9,.62)), basis((0,.3,1))), k)))(bump(t, .05, .95)); rss = lambda t: mix(rs(t), RD((.3,2.12,.12), (.05,.8,-.5), .04, left=REIN), min(1, 3*bump(t, 0, 1)), True)
CAV_CLIPS = [('sidle', still(12, rs), 1, 12, IDLE), ('ssnort', still(20, rs, **snort), 1, 20, 6), ('sglance', still(24, rss, **glance), 1, 24, 5), ('sscrape', still(28, rs, **scrape), 1, 28, 8),
 ('sgallop', gal(rs), 1, 14, 5.2), ('sgraise', gal(rsa), 1, 14, 5.2), ('sglevel', gal(rsl), 1, 14, 5.2),
 *[(('s' if n == 0 else 'sg')+c, [((None, t/12) if n == 0 else (t/14, 0))+(p,) for t, p in enumerate(strike(14 if n else 12, *ks))], 1, 14*n, 5.2 if n else 20) for n in (0, 1) for c, *ks in CUTS],
 ('ridle', still(12, rr), 0, 12, IDLE), ('rsnort', still(20, rr, **snort), 0, 20, 6), ('rglance', still(28, rrb, **glance), 0, 28, 5), ('rscrape', still(28, rr, **scrape), 0, 28, 8), ('rpat', still(24, pat), 0, 24, 7), ('rgallop', gal(rr), 0, 14, 5.2), ('rglow', gal(rrl), 0, 14, 5.2),
 ('raim', [(None, 0, p) for p in fire(ra, 'bolt')], 0, LOOP, 18), ('rgaim', [(t/14, 0, kick(ra)[t] if t < 8 else ra) for t in range(14)], 0, 14, 5.2), ('death', die(1, rr()), 0, 0, 15), ('deathl', die(-1, rr()), 0, 0, 15),
 ("graze", [(None, t/16, rr(), 0, 1.02+.06*np.sin(t/16*12.566)) for t in range(16)], 0, 16, 4)]
CAV_SETS = dict(cidle_s=['sidle','ssnort','sglance','sscrape'], cgallop_s=['sgallop','sgraise','sglevel'], cstrike=['sstrike','scut','spierce'], cgstrike=['sgstrike','sgcut','sgpierce'], cidle_r=['ridle','rsnort','rglance','rscrape','rpat'], cgallop_r=['rgallop','rglow'], caim=['raim'], cgaim=['rgaim'], cdeath=['death','deathl'], graze=['graze'])
def ease(J, B0):
    """Partage la torsion du bras entre l'épaule et le coude : l'épaule ne se pince plus bras pendants."""
    for b in (2, 5):
        T, (R, o) = J[0][0], J[b]; Q = T.T@R@B0[b][0].T@B0[0][0]; a = B0[0][0].T@B0[b][0][:,2]; c = Q@a; w = np.cross(a, c); n = np.linalg.norm(w); swing = Q3.from_rotvec(w/max(n, 1e-9)*np.arctan2(n, a@c)).as_matrix()
        m = 90 if b == 2 else -90; t = (np.degrees(Q3.from_matrix(swing.T@Q).as_rotvec()@a)-m+180) % 360-180+m; J[b] = T@swing@Q3.from_rotvec(a*np.radians(t/2)).as_matrix()@B0[0][0].T@B0[b][0], o  # `m` : sens naturel, sans saut à un demi-tour
    return J
def limber(Js):
    """Adoucit le pivot du coude autour de l'axe épaule-poignet quand il bascule d'une image à l'autre ; mains et extrémités du geste ne changent pas."""
    for b in (2, 5):
        ax = [J[b+1][1]+J[b+1][0][:,2]*.26-J[b][1] for J in Js]; ax = [a/np.linalg.norm(a) for a in ax]; el = [J[b+1][1]-J[b][1] for J in Js]; el = [e-a*(e@a) for e, a in zip(el, ax)]; f = [0.]
        for a0, a1, e0, e1 in zip(ax, ax[1:], el, el[1:]): w = np.cross(a0, a1); r = Q3.from_rotvec(w/max(np.linalg.norm(w), 1e-9)*np.arctan2(np.linalg.norm(w), a0@a1)).apply(e0); f.append(np.arctan2(np.cross(r, e1)@a1, r@e1))
        if np.abs(f).max() < .5: continue
        f = np.cumsum(f); g = np.pad(f, 4, mode='reflect', reflect_type='odd')
        for _ in range(2): g = np.convolve(g, np.ones(5)/5, 'same')
        for J, a, d in zip(Js, ax, g[4:-4]-f): r = Q3.from_rotvec(a*d*1.).as_matrix(); (R0, o), (R1, e) = J[b], J[b+1]; J[b], J[b+1] = (r@R0, o), (r@R1, o+r@(e-o))
    return Js
def bodies(ps, sabre, B0): return [ease(J, B0) for J in limber([solve('rifle', sabre=bool(sabre), **{k: v for k, v in p.items() if v is not None and k != 'gone'})['bones'] for p in ps])]
def rel(P, B0, n, held=1):
    """Matrices 3x4 ramenant chaque os de la pose de référence à la pose animée ; `held` : taille de l'arme."""
    M = np.zeros((n, 3, 4), 'f4'); M[:,:3,:3] = np.eye(3)
    for b, (R, o) in P.items(): R0, o0 = B0[b]; Q = R@R0.T*(np.clip(held, .001, 1) if b == WPN and held < 1 else 1); M[b,:,:3] = Q; M[b,:,3] = o-Q@o0
    return M
def floor(rows, model):
    """Chutes : relève de ce qu'il faut, image par image, le corps puis l'arme lâchée qui passeraient sous le sol. Le sac, propre à certains modèles, peut s'y enfoncer."""
    q, b = vertices(model); keep = (b[:,0] >= NB)|~np.isin(b[:,0], (TOR, PEL))|(q[:,2] > -.13); arme = b[:,0] == WPN; w = b[:,2]/255
    for M in rows:
        y = lambda i: (M[b[:,i],1,:3]*q).sum(1)+M[b[:,i],1,3]; h = y(0)*w+y(1)*(1-w); up = [max(0., -h[m].min()) for m in (keep&~arme, arme)]; M[:,1,3] += up[0]; M[WPN,1,3] += up[1]-up[0]
    return rows
def rig(B0, horse=0):
    """Squelette de repos pour les logiciels 3D : nom, parent et repère de chaque os, axe y le long du membre."""
    up = lambda b: b in (TOR, HEAD, PEL) or b in (NB, NB+3); par = [PEL,TOR,TOR,2,3,TOR,5,6,4,PEL,9,10,PEL,12,13,NB if horse else -1,11,14]+([-1,NB,NB+1,NB]+[p for q in range(NB+4, NB+16, 3) for p in (NB,q,q+1)] if horse else [])
    names = BONES+(['corps','encolure','tete_ch','queue']+[a+b for b in ('AVD','AVG','ARD','ARG') for a in ('cuisse','canon','sabot')] if horse else [])
    return dict(names=names, parents=par, rest=[np.round(np.c_[R if up(b) else R@euler(np.pi/2), o], 5).ravel().tolist() for b, (R, o) in sorted(B0.items())])
def save_tab(name, rows, clips, bones, meta, sets={}, **k):
    np.stack(rows).astype('<f4').tofile(f'{OUT}/{name}.bones'); meta[name] = dict(bones=bones, frames=len(rows), clips=clips, sets=sets, **k); print(name, len(rows), 'images')
def main():
    meta = {}; B0 = [solve('rifle', sabre=s, **BIND)['bones'] for s in (False, True)]; rows, clips = [], {}
    for n, ps, sb, loop, rate in FOOT_CLIPS: clips[n] = [len(rows), len(ps), loop, rate]; M = [rel(J, B0[sb], NB, 1-p.get('gone', 0)) for J, p in zip(bodies(ps, sb, B0[sb]), ps)]; rows += floor(M, 'rifle_b') if n in FOOT_SETS['deathb']+FOOT_SETS['deathf'] else M
    save_tab('foot', rows, clips, NB, meta, FOOT_SETS, gait=GAIT, rig=rig(B0[0])); rows, clips = [], {}; H0 = hbind(); B0 = [{**solve('rifle', sabre=s, **RBIND)['bones'], **H0} for s in (False, True)]
    for n, ps, sb, loop, rate in CAV_CLIPS:
        clips[n] = [len(rows), len(ps), loop, rate]
        for (ph, t, _, *d), P in zip(ps, bodies([q[2] for q in ps], sb, B0[sb])):
            B, R, piv, mv = horse(ph, t, *d); J = {b: (R@r, R@(o-piv)+piv+mv) for b, (r, o) in P.items()}; rows.append(rel({**J, **B}, B0[sb], NB+16))
        if n in CAV_SETS['cdeath']: floor(rows[-len(ps):], 'cav_rifle_b')
    save_tab('horse', rows, clips, NB+16, meta, CAV_SETS, gait=[c for c in clips if c[:2] in ('sg', 'rg') and c != 'sglance' and c != 'rglance'], rig=rig(B0[0], 1))
    for n, wh in (('tank', [(.29, -1.45+i*.48) for i in range(7)]+[(.76,1.93),(.72,-1.78)]), ('truck', [(.5,z) for z in (1.75,-.95,-2.05)]), ('acar', [(.5,1.45),(.5,-1.3)]), ('ltank', [(.25,-1.0+i*.4) for i in range(6)]+[(.74,1.36),(.56,-1.4)]), ('htank', [(.31,-2.1+i*.5) for i in range(9)]+[(1.2,2.7),(1.12,-2.68)]), ('gun', [(.56,0)]), ('atgun', [(.42,0)]), ('flak', [(.36,-.1)]), ('sidecar', [(.34,.95),(.34,-.75),(.34,-.35)]+[(0,0)]*2*NB), ('assault_boat', []), ('gunboat', []), ('monitor', [])):
        rows = []
        for f in range(16): rows.append(rel({**{0:(np.eye(3),A((0,0,0.))), 1:(np.eye(3),A((0,0,0.)))}, **{2+i:(euler(f/16*2*np.pi*(y > 0)), A((0,y,z))) for i, (y, z) in enumerate(wh)}}, {i:(np.eye(3), A((0,*((0,0.) if i < 2 else wh[i-2])))) for i in range(2+len(wh))}, 2+len(wh)))
        save_tab(n, rows, {'roll':[0,16,16,16]}, 2+len(wh), meta)
    # Avions : os 2 (et 3 pour le bimoteur) tournent autour de l'axe Z (hélices)
    for n, ps in (('recon_plane', [(0,0.,1.66)]), ('fighter', [(0,.05,1.96)]), ('bomber', [(1.85,.04,2.08), (-1.85,.04,2.08)])):
        rows = []
        for f in range(16): rows.append(rel({**{0:(np.eye(3),A((0,0,0.))), 1:(np.eye(3),A((0,0,0.)))}, **{2+i:(euler(0, 0, f/16*2*np.pi), A(p)) for i, p in enumerate(ps)}}, {i:(np.eye(3), A((0,0,0.) if i < 2 else ps[i-2])) for i in range(2+len(ps))}, 2+len(ps)))
        save_tab(n, rows, {'roll':[0,16,16,32]}, 2+len(ps), meta)
    json.dump(meta, open(f'{OUT}/anims.json', 'w'))
if __name__ == '__main__': main()
