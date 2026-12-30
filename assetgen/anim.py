"""Animations : poses-clés résolues par cinématique inverse, exportées en textures d'os (3 texels RGBA32F par os)."""
import json
from scipy.spatial.transform import Rotation as Q3
from units import *
S01 = lambda t: t*t*(3-2*t)
def norm(p): p = dict(p); p['feet'] = [(tuple(f)+(None, 0.)[len(f)-2:])[:4] for f in p['feet']]; return p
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
def keys(ks, n, sabre=False):
    """ks : [(instant 0..1, pose)] -> n poses."""
    o = []
    for t in np.linspace(0, 1, n):
        i = max(j for j, k in enumerate(ks) if k[0] <= t+1e-9); o.append(ks[i][1] if i == len(ks)-1 else mix(ks[i][1], ks[i+1][1], S01((t-ks[i][0])/(ks[i+1][0]-ks[i][0])), sabre))
    return o
pose = lambda **k: k
AIM = pose(pel=(0,.9,-.02), lean=.1, hp=.06, feet=[((.13,.0,-.2),0,(.3,0,1),.6),((-.12,0,.22),0,(-.1,0,1),0.)], wp=(.105,1.475,.34), wd=(0,0,1), yaw=.3, hyaw=-.3)
KNEEL = pose(pel=(0,.52,-.06), lean=.12, hp=.06, feet=[((.13,.09,-.4),.95,(.2,-.6,1),.2),((-.13,0,.33),0,(0,1,.5),0.)], wp=(.105,1.1,.3), wd=(0,0,1), yaw=.25, hyaw=-.25)
PRONE = pose(pel=(0,.17,-.42), lean=1.38, hp=-.05, feet=[((.27,.07,-1.31),1.5,(.6,-.3,0),0.),((-.22,.07,-1.32),1.5,(-.6,-.3,0),0.)], wp=(.1,.38,.26), wd=(0,0,1))
def port(b=0, lk=0): return pose(pel=(0,.91+b*.006,0), lean=.04+b*.012, hp=.03, hyaw=lk, feet=[((.13,0,-.06),0,(.25,0,1),.3),((-.13,0,.1),0,(-.2,0,1),-.15)], wp=(.13,1.1+b*.01,.26), wd=(-.62,.5,.6))
def feet(ph, st=.46, lift=.3):
    o = []
    for i, sx in enumerate((1, -1)):
        f = (ph+i*.5) % 1
        if f < .38: q = f/.38; z, y, p = st*(1-2*q)*.9, 0., -.25*(1-q)**3
        else: q = (f-.38)/.62; z, y, p = -st*.9*np.cos(q*np.pi), lift*np.sin(q*np.pi)**1.2+.0, 1.15*np.sin(min(q*1.6, 1)*np.pi)-.3*q
        o.append(((sx*.1, float(y), float(z)), float(p), (sx*.1,0,1), 0.))
    return o
def run(ph, **k): s = np.sin(ph*2*np.pi); return {**pose(pel=(.012*s,.86+.035*np.sin(ph*4*np.pi+.6),0), lean=.27, hp=.0, yaw=.13*s, hyaw=-.13*s, feet=feet(ph), wp=(.14+.02*s,1.09+.03*np.sin(ph*4*np.pi),.31), wd=(-.55,.42,.75)), **k}
def kick(P): return [dict(P, wp=(P['wp'][0], P['wp'][1]+.012*r, P['wp'][2]-.055*r), wd=(0,.05*r,1), lean=P['lean']-.035*r) for r in [0,1,.75,.5,.3,.15,.06,0]]
LOOP = 8  # images de respiration en fin de tir, jouées en boucle
def fire(P, act=None):
    """Recul, geste de rechargement (culasse à main droite ou chargeur à main gauche), puis respiration."""
    x, y, z = P['wp']; low = dict(P, wp=(x,y-.05,z), wd=(-.06,.1,1), hp=P['hp']+.1); belt = euler(P['lean'], P.get('yaw', 0))@A((-.2,.1,.16))+A(P['pel']); R = basis(P['wd'])
    if act == 'bolt': b = lambda dx, dy, dz: dict(low, right=on(low, dx, dy, dz)); g = keys([(0,P),(.2,b(.055,.0,.03)),(.32,b(.05,.04,.03)),(.48,b(.05,.04,-.09)),(.64,b(.05,.04,.03)),(.76,b(.055,.0,.03)),(1,P)], 20)
    elif act == 'mag': b = lambda *o: dict(low, wd=(-.25,.18,1), left=on(low, *o)); g = keys([(0,P),(.14,b(-.04,-.1,.13)),(.26,b(-.06,-.24,.1)),(.45,dict(low, wd=(-.25,.18,1), left=(belt, R))),(.55,dict(low, wd=(-.25,.18,1), left=(belt, R))),(.74,b(-.05,-.2,.12)),(.82,b(-.04,-.09,.13)),(1,P)], 32)
    else: g = []
    return kick(P)+g[1:]+[dict(P, wp=(x+.004*np.sin(a),y+.006*np.sin(2*a),z), lean=P['lean']+.012*np.sin(a), hyaw=P.get('hyaw', 0)+.05*np.sin(a)) for a in np.arange(LOOP)/LOOP*6.283]
FL = lambda x, z, p=0., y=0.: ((x,y,z),p,(x,.3,1),0.)
DEADB = pose(pel=(0,.13,-.45), lean=-1.52, hp=-1.35, feet=[FL(.2,.4,-1.2,.05),FL(-.26,.33,-1.1,.05)], wp=(.55,.07,-.7), wd=(.3,.02,1), right=(A((.62,.08,-.75)), np.eye(3)), left=(A((-.6,.08,-1.1)), np.eye(3)))
DEADF = pose(pel=(0,.15,.35), lean=1.5, hp=1.35, feet=[((.18,.07,-.5),1.5,(.6,-.3,0),0.),((-.25,.07,-.42),1.5,(-.6,-.3,0),0.)], wp=(.42,.06,1.0), wd=(.5,.02,1), right=(A((.42,.08,1.15)), np.eye(3)), left=(A((-.4,.08,1.2)), np.eye(3)))
hit = lambda d: pose(pel=(0,.8,d*.1), lean=d*.35, hp=d*.3, feet=[FL(.14,-.1),FL(-.14,.15)], wp=(.3,1.25,.35), wd=(-.2,.5,.8))
fall = lambda d: pose(pel=(0,.42,d*.3), lean=d*.95, hp=d*.6, feet=[FL(.17,.12 if d < 0 else -.28,-.4*(d < 0)+.6*(d > 0),.02),FL(-.2,.18 if d < 0 else -.2,-.3*(d < 0)+.6*(d > 0),.02)], wp=(.45,.6,.2 if d < 0 else .7), wd=(.1,.2,1))
SW = lambda p, d, **k: pose(**{**dict(pel=(0,.9,0), lean=.08, hp=.02, feet=[FL(.14,-.18),FL(-.13,.2)]), **k, 'wp':p, 'wd':d})
GR = lambda R, wp=(-.1,1.0,.24), **k: pose(**{**dict(pel=(0,.9,0), lean=0, hp=.05, feet=[FL(.14,-.22),FL(-.13,.24)], wp=wp, wd=(-.5,.6,.5)), **k, 'right':(A(R), np.eye(3))})
# Variantes de tenue au tir ; la première sert de référence aux autres clips
AIMS = [AIM, dict(AIM, pel=(0,.8,-.05), lean=.24, hp=-.02, feet=[((.17,.0,-.3),.1,(.4,0,1),.6),((-.14,0,.32),0,(-.1,0,1),0.)], wp=(.105,1.33,.38)), dict(AIM, pel=(0,.92,0), lean=.02, yaw=.62, hyaw=-.62, feet=[FL(.15,-.13),FL(-.1,.13)], wp=(.1,1.5,.33))]
KNEELS = [KNEEL, dict(KNEEL, pel=(0,.43,-.16), lean=.2, feet=[((.13,.1,-.36),1.1,(.35,-.5,1),.2),((-.17,0,.4),0,(-.1,1,.5),0.)], wp=(.105,1.02,.28)), dict(KNEEL, pel=(0,.47,-.1), lean=.24, feet=[((.2,0,-.06),0,(.6,.4,1),.4),((-.17,0,.24),0,(-.3,.6,1),-.1)], wp=(.105,1.02,.33))]
PRONES = [PRONE, dict(PRONE, feet=[((.46,.07,-1.02),1.5,(1,-.1,.2),.4),((-.14,.07,-1.33),1.5,(-.6,-.3,0),0.)], roll=.06)]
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
def haul(ph): s = np.sin(ph*6.283); return at_(dict(run(ph), lean=.5, hp=-.3, yaw=.05*s, hyaw=0), (.24,1.05,.55), (-.24,1.05,.55), (0,.5,1), (0,.5,1))
MEND = lambda a: at_(dict(KNEELS[1], lean=.5, hp=.35, yaw=0, hyaw=.06*np.sin(a), wp=(.42,.12,.12), wd=(0,0,1)), (.13+.05*np.cos(a),.42+.05*np.sin(a),.46), (-.12+.03*np.sin(2*a),.42+.04*np.cos(a),.48))
def flee(ph): s = np.sin(ph*6.283); return dict(run(ph), lean=.36, wp=(.36,.9+.05*s,.1+.17*s), wd=(.1,-.12,1), yaw=.2*s, hyaw=-.2*s, left=(A((-.29,1.12-.08*s,.14-.24*s)), basis((.1,.45-.4*s,1))))
TRAIL = lambda ph: (lambda s: dict(run(ph), lean=.2, wp=(.34,.84+.03*s,.08+.1*s), wd=(.03,.1,1), left=(A((-.27,1.02-.06*s,.14-.2*s)), basis((.1,.35-.3*s,1)))))(np.sin(ph*6.283))
def low(ph): p = run(ph, wp=(.17,.95+.02*np.sin(ph*12.566),.27), wd=(-.12,.06,1)); return dict(p, pel=(p['pel'][0],p['pel'][1]-.12,0), lean=.52, hp=-.25, feet=feet(ph, .42, .24))
def shoulder(ph): s = np.sin(ph*6.283); p = run(ph); return dict(p, lean=.14, wp=(.21,1.33+.02*np.sin(ph*12.566),.27), wd=(.05,.5,-1), right=(A((.2,1.27+.02*np.sin(ph*12.566),.32)), basis((-.2,.6,.6))), left=(A((-.27,1.02-.06*s,.14-.2*s)), basis((.1,.35-.3*s,1))))
S0 = SW((.33,.98,.2), (.1,.75,.6)); SHOULD = lambda lk: SW((.27,1.1,.2), (.05,.75,-.55), lean=0, hyaw=lk, up=(0,0,-1))
LAST = lambda p: [(.86,p),(1,p)]
KNEES = lambda d: pose(pel=(0,.5,-.02), lean=.25+.15*d, hp=.5, feet=[((.15,.07,-.42),1.35,(.2,-.6,1),.1),((-.15,.07,-.4),1.35,(-.2,-.6,1),-.1)], wp=(.34,.5,.3), wd=(.3,-.1,1), left=(A((-.05,.85,.24)), basis((1,.2,.2))))
SIDE = lambda d: pose(pel=(.12,.16,d*.2), lean=d*1.42, hp=d*.9, roll=-.5, yaw=.75, feet=[((.42,.06,-d*.5),1.2*d,(.8,.1,.5),.5),((.0,.12,-d*.62),1.2*d,(.8,.1,.4),.5)], wp=(.6,.06,d*.6), wd=(.8,.02,.6), right=(A((.62,.08,d*.7)), np.eye(3)), left=(A((.2,.1,d*1.05)), np.eye(3)))
# (nom, poses, sabre, images bouclées en fin de clip, images par seconde ou, pour une course, mètres par cycle)
STEP = 1.95; IDLE = 12/3.2
FOOT_CLIPS = [('idle', cyc(lambda a: port(np.sin(a), .35*np.sin(a))), 0, 12, IDLE), ('look', fid(24, *hold(.2,.42,port(0,.75),port(1,.8)), *hold(.62,.82,port(0,-.8),port(1,-.7))), 0, 24, 5),
 *[(n, fid(60, *hold(.09,.4,f(0),f(.5)), *hold(.6,.91,f(-.5),f(0))), 0, 60, 6) for n, f in (('rest', lambda y: dict(REST, hyaw=y)), ('crouch', CROUCH), ('slope', SLOPE), ('aside', ASIDE))], ('helmet', fid(20, *hold(.3,.45,HELM(),HELM(.15)), (.65,HELM(-.1))), 0, 20, 8), ('check', fid(28, *hold(.2,.4,CHECK(),CHECK(.2)), *hold(.6,.8,CHECK(-.1),CHECK(.1))), 0, 28, 7),
 ('shift', fid(28, *hold(.2,.45,SHIFT(1,.3),SHIFT(1,-.1)), *hold(.65,.85,SHIFT(-1,-.4),SHIFT(-1,.1))), 0, 28, 5),
 ('wipe', fid(24, *hold(.25,.5,HELM(.2),HELM(-.15)), (.75, port(0, .25))), 0, 24, 7),
 ('stretch', fid(30, *hold(.22,.52,dict(REST, lean=-.14, hp=-.2, hyaw=.35), dict(REST, lean=-.1, hp=-.15, hyaw=-.35)), (.8, port(0, 0))), 0, 30, 6),
 ('lead', cyc(lambda a: dict(OFF, lean=.012*np.sin(a), hyaw=.4*np.sin(a))), 0, 12, IDLE), ('spy', fid(40, *hold(.14,.3,SPY(0),SPY(.35)), *hold(.6,.86,SPY(-.4),SPY(0)), end=OFF), 0, 40, 7), ('point', fid(28, *hold(.2,.5,POINT(0),POINT(.1)), *hold(.65,.82,POINT(-.5),POINT(-.4)), end=OFF), 0, 28, 8),
 ('salute', fid(26, *hold(.2,.68,dict(OFF, lean=-.04, hyaw=.05, right=(A((.16,1.62,.18)), basis((-.3,.9,.2)))), dict(OFF, lean=-.02, hyaw=0, right=(A((.16,1.63,.18)), basis((-.3,.9,.2))))), end=OFF), 0, 26, 8),
 *[(n, [f(t/14) for t in range(14)], 0, 14, d) for n, f, d in (('run', run, STEP), ('trail', TRAIL, STEP), ('low', low, STEP*.9), ('shoulder', shoulder, STEP), ('flee', flee, STEP*1.05), ('haul', haul, STEP), ('sprint', lambda ph: run(ph, lean=.44, hp=-.22, wp=(.12,.88+.03*np.sin(ph*12.566),.4), wd=(-.2,.2,.95)), STEP*1.05), ('walk', lambda ph: pose(pel=(.006*np.sin(ph*6.283),.90+.016*np.sin(ph*12.566+.5),0), lean=.07, hp=.02, yaw=.06*np.sin(ph*6.283), hyaw=-.06*np.sin(ph*6.283), feet=feet(ph, .30, .14), wp=(.14+.01*np.sin(ph*6.283),1.12+.015*np.sin(ph*12.566),.27), wd=(-.58,.48,.66)), 1.35))],
 ('reload', fire(AIM, 'mag')[8:], 0, LOOP, 16),
 *[(f'{n}{b}{i or ""}', fire(P, {'':'mag', 'b':'bolt'}[b]), 0, LOOP, 18) for n, Ps in (('aim', AIMS), ('kneel', KNEELS), ('prone', PRONES)) for b in ('', 'b') for i, P in enumerate(Ps)],
 ('throw', keys([(0,GR((.35,1.15,.2))),(.35,GR((.42,1.62,-.35), lean=-.22, yaw=.5, hyaw=-.45)),(.6,GR((.3,1.75,.35), lean=.3, yaw=-.35, hyaw=.3)),(.75,GR((.05,1.1,.5), lean=.42, yaw=-.5, hyaw=.4)),(1,P0)], 14), 0, 0, 15),
 ('lob', keys([(0,GR((.35,1.05,.2))),(.35,GR((.42,.72,-.38), lean=.3, yaw=.35, hyaw=-.3, pel=(0,.78,0))),(.6,GR((.3,1.3,.55), lean=.12, yaw=-.25, hyaw=.2)),(.75,GR((.2,1.75,.42), lean=-.04, yaw=-.35, hyaw=.3)),(1,P0)], 14), 0, 0, 15),
 ('dig', cyc(lambda a: dict(KNEEL, lean=.75+.18*np.sin(a), hp=.6, wp=(.12,.42+.1*np.sin(a),.5), wd=(-.15,-.75,.65), yaw=.1, hyaw=0)), 0, 12, 15), ('scoop', cyc(lambda a: dict(AIMS[1], pel=(0,.72,-.1), lean=.8+.16*np.sin(a), hp=.35, wp=(.1+.12*max(0, np.sin(a)),.5+.16*np.sin(a),.5), wd=(-.2,-.8,.6), yaw=.3*np.sin(a), hyaw=0), 16), 0, 16, 13), ('mend', cyc(MEND, 16), 0, 16, 10),
 ('gunner', cyc(GUNNER), 0, 12, IDLE), ('loader', keys([(0,SHELL(.95,.3)),(.18,SHELL(.95,.55,.4)),(.3,SHELL(.95,.5,.3)),(.55,SHELL(.42,.3,.62,.3)),(.7,SHELL(.42,.3,.62,.3)),(1,SHELL(.8,.28))], 28)+cyc(lambda a: SHELL(.8+.01*np.sin(a),.28,.12,.3*np.sin(a)), LOOP), 0, LOOP, 14),
 ('spotter', keys([(0,GLASS(-.3)),(.45,GLASS(.35)),(.6,GLASS(.3)),(1,GLASS(-.3))], 32), 0, 32, 6), ('wait', cyc(lambda a: WAIT(.6*np.sin(a)), 16), 0, 16, 3.5),
 ('deathb', keys([(0,hit(-1)),(.45,fall(-1)),(.85,DEADB),(1,DEADB)], 14), 0, 0, 15), ('knelb', keys([(0,hit(-1)),(.3,KNEES(-1)),(.45,KNEES(-1)),(.8,DEADB),(1,DEADB)], 22), 0, 0, 15), ('sideb', keys([(0,hit(-1)),(.4,fall(-1)),*LAST(SIDE(-1))], 16), 0, 0, 15),
 ('deathf', keys([(0,hit(1)),(.45,fall(1)),(.85,DEADF),(1,DEADF)], 14), 0, 0, 15), ('knelf', keys([(0,hit(1)),(.3,KNEES(0)),(.5,KNEES(1)),(.85,DEADF),(1,DEADF)], 24), 0, 0, 15), ('sidef', keys([(0,hit(1)),(.4,fall(1)),*LAST(SIDE(1))], 16), 0, 0, 15),
 ('sidle', cyc(lambda a: SW((.33,.98+.01*np.sin(a),.2), (.1,.75,.6), hyaw=.3*np.sin(a))), 1, 12, IDLE), ('sshoulder', fid(32, *hold(.18,.45,SHOULD(.4),SHOULD(.1)), *hold(.65,.84,SHOULD(-.5),SHOULD(0)), end=dict(S0, up=(0,0,-1)), sabre=True), 1, 32, 6),
 ('flourish', fid(28, (.2,SW((.42,1.2,.35), (.7,.5,.5))), (.4,SW((.4,1.1,.42), (.3,-.6,.8), lean=.12)), (.6,SW((.34,1.15,.4), (-.7,.2,.7), lean=.1)), (.8,SW((.33,1.3,.35), (0,1,.2))), end=S0, sabre=True), 1, 28, 14), ('edge', fid(28, *hold(.25,.75,SW((.22,1.12,.36), (-.85,.35,.3), hp=.3, left=(A((-.2,1.3,.42)), basis((-.8,.3,.3)))),SW((.24,1.14,.36), (-.8,.42,.3), hp=.3, left=(A((-.3,1.38,.42)), basis((-.8,.3,.3))))), end=S0, sabre=True), 1, 28, 7),
 ('scrouch', fid(28, *hold(.2,.75,SW((.34,.82,.26),(.15,.4,.85), pel=(0,.78,0), lean=.28, hyaw=.3), SW((.34,.84,.26),(.1,.45,.85), pel=(0,.79,0), lean=.25, hyaw=-.3)), end=S0, sabre=True), 1, 28, 6),
 ('srun', [run(t/14, wp=(.36,1.05+.03*np.sin(t*.9),.1+.14*np.sin(t/14*6.283)), wd=(.05,.8,.6)) for t in range(14)], 1, 14, STEP), ('sraise', [run(t/14, wp=(.34,1.68+.03*np.sin(t/14*12.566),.1), wd=(.1,.9,.35), hp=-.1) for t in range(14)], 1, 14, STEP), ('slevel', [run(t/14, wp=(.3,1.1+.02*np.sin(t/14*12.566),.34), wd=(-.08,.12,1), lean=.36) for t in range(14)], 1, 14, STEP),
 ('sstrike', keys([(0,SW((.36,1.3,.15),(0,1,.3))),(.3,SW((.34,1.75,-.05),(.2,.8,-.6), lean=-.12, yaw=.4, hyaw=-.35)),(.55,SW((.12,1.25,.52),(-.2,-.1,1), lean=.32, yaw=-.3, hyaw=.25)),(.7,SW((-.12,.95,.42),(-.7,-.5,.5), lean=.3, yaw=-.4, hyaw=.3)),(1,S0)], 12), 1, 0, 20),
 ('sback', keys([(0,SW((.2,1.2,.3),(-.3,1,.3))),(.3,SW((-.16,1.42,.28),(-.8,.5,-.3), lean=.05, yaw=-.5, hyaw=.45)),(.55,SW((.28,1.3,.52),(.3,.05,1), lean=.25, yaw=.05, hyaw=0)),(.7,SW((.55,1.2,.25),(1,.0,.2), lean=.2, yaw=.4, hyaw=-.3)),(1,S0)], 12), 1, 0, 20),
 ('sthrust', keys([(0,SW((.33,1.1,.15),(0,.3,1))),(.3,SW((.34,1.2,-.12),(-.05,.05,1), lean=-.05, yaw=.45, hyaw=-.4)),(.5,SW((.14,1.3,.62),(-.03,.02,1), pel=(0,.8,.1), lean=.38, yaw=-.35, hyaw=.3, feet=[FL(.14,-.4,.3),FL(-.13,.42)])),(.65,SW((.14,1.28,.58),(-.03,.0,1), pel=(0,.8,.1), lean=.35, yaw=-.3, hyaw=.25, feet=[FL(.14,-.4,.3),FL(-.13,.42)])),(1,S0)], 12), 1, 0, 20),
 ('slunge', keys([(0,SW((.35,1.2,.1),(.2,.6,.7))),(.28,SW((.42,1.55,-.15),(.5,.7,-.4), lean=-.1, yaw=.5, hyaw=-.4)),(.55,SW((.05,1.15,.58),(-.4,-.2,.88), pel=(0,.78,.12), lean=.4, yaw=-.4, hyaw=.3)),(1,S0)], 12), 1, 0, 20)]
# Jeux de variantes tirés par le rendu (scene.rs) ; le premier clip est le plus courant à l'attente
FOOT_SETS = dict(idle=['idle','look','rest','helmet','check','crouch','shift','slope','aside','wipe','stretch'], idle_short=['idle','look','helmet','check','crouch','shift','aside','wipe','stretch'], idle_lead=['lead','spy','point','salute'], run=['run','trail','low','shoulder','sprint'], run_fight=['low','sprint','run','trail'], flee=['flee'], haul=['haul'],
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
RD = lambda wp, wd, lean=.1, **k: dict(SEAT, lean=lean, hp=0, wp=wp, wd=wd, **k); REIN = (A((-.1,1.98,.32)), basis((0,.1,1)))
rs = lambda ph=0: RD((.42,1.98+.03*np.sin(ph*6.283),.1), (.12,.95,.35), .12, left=REIN); rr = lambda ph=0: RD((.12,2.0+.03*np.sin(ph*6.283),.3), (-.6,.5,.6), .12); ra = RD((.105,2.31,.32), (0,0,1), .06, yaw=.3, hyaw=-.3)
strike = lambda n, *ks: keys([(0,rs()), *ks, (1,rs())], n, True)
CUTS = [('strike', (.3,RD((.42,2.75,-.05),(.2,.9,-.4), -.08, yaw=.3, hyaw=-.25, left=REIN)), (.55,RD((.52,1.95,.45),(.35,-.35,.9), .35, yaw=-.15, hyaw=.1, roll=-.12, left=REIN)), (.72,RD((.5,1.7,.0),(.4,-.6,-.4), .3, left=REIN))),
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
def body(p, sabre, B0): return ease(solve('rifle', sabre=bool(sabre), **{k: v for k, v in p.items() if v is not None})['bones'], B0)
def rel(P, B0, n):
    """Matrices 3x4 ramenant chaque os de la pose de référence à la pose animée."""
    M = np.zeros((n, 3, 4), 'f4'); M[:,:3,:3] = np.eye(3)
    for b, (R, o) in P.items(): R0, o0 = B0[b]; Q = R@R0.T; M[b,:,:3] = Q; M[b,:,3] = o-Q@o0
    return M
def save_tab(name, rows, clips, bones, meta, sets={}):
    np.stack(rows).astype('<f4').tofile(f'{OUT}/{name}.bones'); meta[name] = dict(bones=bones, frames=len(rows), clips=clips, sets=sets); print(name, len(rows), 'images')
def main():
    meta = {}; B0 = [solve('rifle', sabre=s, **BIND)['bones'] for s in (False, True)]; rows, clips = [], {}
    for n, ps, sb, loop, rate in FOOT_CLIPS: clips[n] = [len(rows), len(ps), loop, rate]; rows += [rel(body(p, sb, B0[sb]), B0[sb], 15) for p in ps]
    save_tab('foot', rows, clips, 15, meta, FOOT_SETS); rows, clips = [], {}; H0 = hbind(); B0 = [{**solve('rifle', sabre=s, **RBIND)['bones'], **H0} for s in (False, True)]
    for n, ps, sb, loop, rate in CAV_CLIPS:
        clips[n] = [len(rows), len(ps), loop, rate]
        for ph, t, p, *d in ps:
            B, R, piv, mv = horse(ph, t, *d); J = {b: (R@r, R@(o-piv)+piv+mv) for b, (r, o) in body(p, sb, B0[sb]).items()}; rows.append(rel({**J, **B}, B0[sb], 31))
    save_tab('horse', rows, clips, 31, meta, CAV_SETS)
    for n, wh in (('tank', [(.29, -1.45+i*.48) for i in range(7)]+[(.76,1.93),(.72,-1.78)]), ('truck', [(.5,z) for z in (1.75,-.95,-2.05)]), ('acar', [(.5,1.45),(.5,-1.3)]), ('ltank', [(.25,-1.0+i*.4) for i in range(6)]+[(.74,1.36),(.56,-1.4)]), ('htank', [(.31,-2.1+i*.5) for i in range(9)]+[(1.2,2.7),(1.12,-2.68)]), ('gun', [(.56,0)]), ('atgun', [(.42,0)]), ('flak', [(.36,-.1)]), ('sidecar', [(.34,.95),(.34,-.75),(.34,-.35)]+[(0,0)]*30), ('assault_boat', []), ('gunboat', []), ('monitor', [])):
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
