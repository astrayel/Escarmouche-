"""Animations : poses-clés résolues par cinématique inverse, exportées en textures d'os (3 texels RGBA32F par os)."""
import json
from units import *
S01 = lambda t: t*t*(3-2*t)
def norm(p): p = dict(p); p['feet'] = [(tuple(f)+(None, 0.)[len(f)-2:])[:4] for f in p['feet']]; return p
def mix(a, b, t):
    m = lambda x, y: None if x is None or y is None else tuple(m(i, j) for i, j in zip(x, y)) if isinstance(x, (tuple, list)) else x+(y-x)*t
    a, b = norm(a), norm(b); return {k: m(a.get(k, 0), b.get(k, 0)) if k not in ('left', 'right') else (b if t > .5 else a).get(k) for k in {*a, *b}}
def keys(ks, n):
    """ks : [(instant 0..1, pose)] -> n poses."""
    o = []
    for t in np.linspace(0, 1, n):
        i = max(j for j, k in enumerate(ks) if k[0] <= t+1e-9); o.append(ks[i][1] if i == len(ks)-1 else mix(ks[i][1], ks[i+1][1], S01((t-ks[i][0])/(ks[i+1][0]-ks[i][0]))))
    return o
W_ = 'rifle'; pose = lambda **k: k
AIM = pose(pel=(0,.9,-.02), lean=.1, hp=.06, feet=[((.13,.0,-.2),0,(.3,0,1),.6),((-.12,0,.22),0,(-.1,0,1),0.)], wp=(.105,1.475,.34), wd=(0,0,1), yaw=.3, hyaw=-.3)
KNEEL = pose(pel=(0,.52,-.06), lean=.12, hp=.06, feet=[((.13,.09,-.4),.95,(.2,-.6,1),.2),((-.13,0,.33),0,(0,1,.5),0.)], wp=(.105,1.1,.3), wd=(0,0,1), yaw=.25, hyaw=-.25)
PRONE = pose(pel=(0,.17,-.42), lean=1.38, hp=-.05, feet=[((.26,.07,-1.2),1.5,(.6,-.3,0),0.),((-.22,.07,-1.23),1.5,(-.6,-.3,0),0.)], wp=(.1,.38,.26), wd=(0,0,1))
def port(b=0, lk=0): return pose(pel=(0,.91+b*.006,0), lean=.04+b*.012, hp=.03, hyaw=lk, feet=[((.13,0,-.06),0,(.25,0,1),.3),((-.13,0,.1),0,(-.2,0,1),-.15)], wp=(.13,1.1+b*.01,.26), wd=(-.62,.5,.6))
def feet(ph, st=.46, lift=.3):
    o = []
    for i, sx in enumerate((1, -1)):
        f = (ph+i*.5) % 1
        if f < .38: q = f/.38; z, y, p = st*(1-2*q)*.9, 0., -.25*(1-q)**3
        else: q = (f-.38)/.62; z, y, p = -st*.9*np.cos(q*np.pi), lift*np.sin(q*np.pi)**1.2+.0, 1.15*np.sin(min(q*1.6, 1)*np.pi)-.3*q
        o.append(((sx*.1, float(y), float(z)), float(p), (sx*.1,0,1), 0.))
    return o
def run(ph, **k): s = np.sin(ph*2*np.pi); return pose(pel=(.012*s,.86+.035*np.sin(ph*4*np.pi+.6),0), lean=.27, hp=.0, yaw=.13*s, hyaw=-.13*s, feet=feet(ph), **{**dict(wp=(.14+.02*s,1.09+.03*np.sin(ph*4*np.pi),.31), wd=(-.55,.42,.75)), **k})
def fire(P, n=8): return [dict(P, wp=(P['wp'][0], P['wp'][1]+.012*r, P['wp'][2]-.055*r), wd=(0,.05*r,1), lean=P['lean']-.035*r) for r in [0,1,.75,.5,.3,.15,.06,0]]
FL = lambda x, z, p=0., y=0.: ((x,y,z),p,(x,.3,1),0.)
DEADB = pose(pel=(0,.13,-.45), lean=-1.52, hp=-1.35, feet=[FL(.2,.4,-1.2,.05),FL(-.26,.33,-1.1,.05)], wp=(.55,.07,-.7), wd=(.3,.02,1), right=(A((.62,.08,-.75)), np.eye(3)), left=(A((-.6,.08,-1.1)), np.eye(3)))
DEADF = pose(pel=(0,.15,.35), lean=1.5, hp=1.35, feet=[((.18,.07,-.5),1.5,(.6,-.3,0),0.),((-.25,.07,-.42),1.5,(-.6,-.3,0),0.)], wp=(.42,.06,1.0), wd=(.5,.02,1), right=(A((.42,.08,1.15)), np.eye(3)), left=(A((-.4,.08,1.2)), np.eye(3)))
hit = lambda d: pose(pel=(0,.8,d*.1), lean=d*.35, hp=d*.3, feet=[FL(.14,-.1),FL(-.14,.15)], wp=(.3,1.25,.35), wd=(-.2,.5,.8))
fall = lambda d: pose(pel=(0,.42,d*.3), lean=d*.95, hp=d*.6, feet=[FL(.17,.12 if d < 0 else -.28,-.4*(d < 0)+.6*(d > 0),.02),FL(-.2,.18 if d < 0 else -.2,-.3*(d < 0)+.6*(d > 0),.02)], wp=(.45,.6,.2 if d < 0 else .7), wd=(.1,.2,1))
R3 = lambda *w: basis(w)
SW = lambda p, d, **k: pose(**{**dict(pel=(0,.9,0), lean=.08, hp=.02, feet=[FL(.14,-.18),FL(-.13,.2)]), **k, 'wp':p, 'wd':d})
GR = lambda R, wp=(-.1,1.0,.24), **k: pose(**{**dict(pel=(0,.9,0), lean=0, hp=.05, feet=[FL(.14,-.22),FL(-.13,.24)], wp=wp, wd=(-.5,.6,.5)), **k, 'right':(A(R), np.eye(3))})
FOOT_CLIPS = [('idle', [port(np.sin(t*6.283), .35*np.sin(t*6.283)) for t in np.arange(12)/12], 0), ('run', [run(t/14) for t in range(14)], 0), ('aim', fire(AIM), 0), ('kneel', fire(KNEEL), 0), ('prone', fire(PRONE), 0),
 ('throw', keys([(0,GR((.35,1.15,.2))),(.35,GR((.42,1.62,-.35), lean=-.22, yaw=.5, hyaw=-.45)),(.6,GR((.3,1.75,.35), lean=.3, yaw=-.35, hyaw=.3)),(.75,GR((.05,1.1,.5), lean=.42, yaw=-.5, hyaw=.4)),(1,port())], 14), 0),
 ('dig', [dict(KNEEL, lean=.75+.18*np.sin(t*6.283), hp=.6, wp=(.12,.42+.1*np.sin(t*6.283),.5), wd=(-.15,-.75,.65), yaw=.1, hyaw=0) for t in np.arange(12)/12], 0), ('deathb', keys([(0,hit(-1)),(.45,fall(-1)),(.85,DEADB),(1,DEADB)], 14), 0), ('deathf', keys([(0,hit(1)),(.45,fall(1)),(.85,DEADF),(1,DEADF)], 14), 0),
 ('sidle', [SW((.33,.98+.01*np.sin(t*6.283),.2), (.1,.75,.6), hyaw=.3*np.sin(t*6.283)) for t in np.arange(12)/12], 1), ('srun', [run(t/14, wp=(.36,1.05+.03*np.sin(t*.9),.1+.14*np.sin(t/14*6.283)), wd=(.05,.8,.6)) for t in range(14)], 1),
 ('sstrike', keys([(0,SW((.36,1.3,.15),(0,1,.3))),(.3,SW((.34,1.75,-.05),(.2,.8,-.6), lean=-.12, yaw=.4, hyaw=-.35)),(.55,SW((.12,1.25,.52),(-.2,-.1,1), lean=.32, yaw=-.3, hyaw=.25)),(.7,SW((-.12,.95,.42),(-.7,-.5,.5), lean=.3, yaw=-.4, hyaw=.3)),(1,SW((.33,.98,.2),(.1,.75,.6)))], 12), 1)]
# ---------------------------------------------------------------- cheval
LEN = [(np.linalg.norm(A(a)-A(b)), np.linalg.norm(A(b)-A(d))) for a, b, d in HLEGS]
def horse(ph=None, t=0, die=0, graze=0):
    """Os 15..30 ; renvoie aussi le mouvement du corps (R, pivot, translation)."""
    piv = A((0,1.24,0)); g = ph is not None; s = np.sin((ph or 0)*2*np.pi)
    R = euler(.075*np.sin((ph or 0)*6.283+.8) if g else 0, 0, die*1.45); mv = A((die*.55,(.05*np.sin(ph*6.283-.6) if g else .008*np.sin(t*6.283))-die*.86,0)); bd = lambda p: R@(A(p)-piv)+piv+mv
    B = {HB:(R, bd(piv))}; nr = R@euler((.14*np.sin(ph*6.283+2.6) if g else .1+.07*np.sin(t*6.283))+die*.35+graze); n0 = A((0,1.42,.6)); B[HB+1] = (nr, bd(n0)); h0 = bd(n0)+nr@(A((0,1.86,1.0))-n0); B[HB+2] = (nr@euler(-.05 if g else .05*np.sin(t*12.566)), h0); B[HB+3] = (R@euler((.55+.2*s) if g else .05, 0, .12*np.sin(t*6.283)), bd((0,1.47,-.86)))
    for i, (a, b, d) in enumerate(HLEGS):
        A0 = bd(a); front = i < 2; pole = R@A((0,0,1 if front else -1))
        if g:
            f = (ph+(0,.13,.52,.4)[i]) % 1
            if f < .3: q = f/.3; dz, dy, p = .5*(1-2*q), 0., .25*q**2-.25*(1-q)**2
            else: q = (f-.3)/.7; dz, dy, p = -.5*np.cos(q*np.pi), .36*np.sin(q*np.pi)**1.3, 1.5*np.sin(min(1, q*1.45)*np.pi)**1.0-.25*q**2
            tg = A((d[0], d[1]+dy, a[2]+dz+(.05 if front else -.12)))
        elif die: tg = bd(A(d)+A((0,die*.22*(1+i%2),die*(.25 if front else -.2)))); p = .6*die
        else: tg, p = A(d), 0.
        kn, en, hg = ik(A0, tg, *LEN[i], pole); q = HB+4+i*3; fr = (R if die else np.eye(3))@euler(p); B[q] = (basis(kn-A0, hg), A0); B[q+1] = (basis(en-kn, hg), kn); B[q+2] = (fr, en)
    return B, R, piv, mv
hbind = lambda: horse()[0]
RD = lambda wp, wd, lean=.1, **k: dict(SEAT, lean=lean, hp=0, wp=wp, wd=wd, **k); REIN = (A((-.1,1.98,.32)), basis((0,.1,1)))
rs = lambda ph=0: RD((.42,1.98+.03*np.sin(ph*6.283),.1), (.12,.95,.35), .12, left=REIN); rr = lambda ph=0: RD((.12,2.0+.03*np.sin(ph*6.283),.3), (-.6,.5,.6), .12); ra = RD((.105,2.31,.32), (0,0,1), .06, yaw=.3, hyaw=-.3)
strike = lambda n: keys([(0,rs()),(.3,RD((.42,2.75,-.05),(.2,.9,-.4), -.08, yaw=.3, hyaw=-.25, left=REIN)),(.55,RD((.52,1.95,.45),(.35,-.35,.9), .35, yaw=-.15, hyaw=.1, roll=-.12, left=REIN)),(.72,RD((.5,1.7,.0),(.4,-.6,-.4), .3, left=REIN)),(1,rs())], n)
CAV_CLIPS = [('sidle', [(None, t/12, rs(t/12)) for t in range(12)], 1), ('sgallop', [(t/14, 0, rs(t/14)) for t in range(14)], 1), ('sstrike', [(None, t/12, p) for t, p in enumerate(strike(12))], 1), ('sgstrike', [(t/14, 0, p) for t, p in enumerate(strike(14))], 1),
 ('ridle', [(None, t/12, rr(t/12)) for t in range(12)], 0), ('rgallop', [(t/14, 0, rr(t/14)) for t in range(14)], 0), ('raim', [(None, 0, p) for p in fire(ra)], 0), ('rgaim', [(t/14, 0, fire(ra)[max(0, min(7, t))] if t < 8 else ra) for t in range(14)], 0), ('death', [(None, 0, rr(), S01(min(1, t/10))) for t in range(12)], 0),
 ("graze", [(None, t/16, rr(), 0, 1.02+.06*np.sin(t/16*12.566)) for t in range(16)], 0)]
def rel(P, B0, n):
    """Matrices 3x4 ramenant chaque os de la pose de référence à la pose animée."""
    M = np.zeros((n, 3, 4), 'f4'); M[:,:3,:3] = np.eye(3)
    for b, (R, o) in P.items(): R0, o0 = B0[b]; Q = R@R0.T; M[b,:,:3] = Q; M[b,:,3] = o-Q@o0
    return M
def save_tab(name, rows, clips, bones, meta):
    np.stack(rows).astype('<f4').tofile(f'{OUT}/{name}.bones'); meta[name] = dict(bones=bones, frames=len(rows), clips=clips); print(name, len(rows), 'images')
def main():
    meta = {}; B0 = solve('rifle', **BIND)['bones']; B0s = solve('rifle', sabre=True, **BIND)['bones']; rows, clips = [], {}
    for n, ps, sb in FOOT_CLIPS: clips[n] = [len(rows), len(ps)]; rows += [rel(solve('rifle', sabre=bool(sb), **{k: v for k, v in p.items() if v is not None})['bones'], B0s if sb else B0, 15) for p in ps]
    save_tab('foot', rows, clips, 15, meta); rows, clips = [], {}; H0 = hbind()
    for n, ps, sb in CAV_CLIPS:
        clips[n] = [len(rows), len(ps)]
        for ph, t, p, *d in ps:
            B, R, piv, mv = horse(ph, t, *d); J = solve('rifle', sabre=bool(sb), **{k: v for k, v in p.items() if v is not None})['bones']; J = {b: (R@r, R@(o-piv)+piv+mv) for b, (r, o) in J.items()}; rows.append(rel({**J, **B}, {**solve('rifle', sabre=bool(sb), **RBIND)['bones'], **H0}, 31))
    save_tab('horse', rows, clips, 31, meta)
    for n, wh in (('tank', [(.29, -1.45+i*.48) for i in range(7)]+[(.76,1.93),(.72,-1.78)]), ('truck', [(.5,z) for z in (1.75,-.95,-2.05)]), ('acar', [(.5,1.45),(.5,-1.3)]), ('ltank', [(.25,-1.0+i*.4) for i in range(6)]+[(.74,1.36),(.56,-1.4)]), ('htank', [(.31,-2.1+i*.5) for i in range(9)]+[(1.2,2.7),(1.12,-2.68)]), ('gun', [(.56,0)]), ('atgun', [(.42,0)]), ('flak', [(.36,-.1)]), ('sidecar', [(.34,.95),(.34,-.75),(.34,-.35)]+[(0,0)]*30)):
        rows = []
        for f in range(16): rows.append(rel({**{0:(np.eye(3),A((0,0,0.))), 1:(np.eye(3),A((0,0,0.)))}, **{2+i:(euler(f/16*2*np.pi*(y > 0)), A((0,y,z))) for i, (y, z) in enumerate(wh)}}, {i:(np.eye(3), A((0,*((0,0.) if i < 2 else wh[i-2])))) for i in range(2+len(wh))}, 2+len(wh)))
        save_tab(n, rows, {'roll':[0,16]}, 2+len(wh), meta)
    json.dump(meta, open(f'{OUT}/anims.json', 'w'))
if __name__ == '__main__': main()
