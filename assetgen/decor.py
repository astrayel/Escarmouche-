"""Décor ajouté : usines, casemates, cheminées, château d'eau, moulin, mobilier rural et urbain."""
import world; from world import *
W.update({'conc':('#9b978c',.95), 'conc2':('#868277',.95), 'fuel':('#a5382a',.5,'paint'), 'hay':('#c2a24e',.98), 'moss':('#667043',.98), 'rock':('#8a847a',.95), 'rock2':('#77736c',.95), 'paint':('#5b7a78',.6,'paint')})
bk = lambda x, y, z: groove(x+z, y, .25, .1, .016, .014)
@modular()
def bay(name, st, k):
    """Travée vitrée d'atelier, même gabarit que les panneaux de 2 m."""
    S = Sculpt((-1.5,-.12,-.42), (1.5,2.8,.5), .0165); C = blasts(*HOLES['window'][k]) if st else None; shell(S, 'brick', C, (-1.4,0), (1.4,2.62)); S.box((0,1.42,-.15), (.8,.92,.3), None, sub=True, r=.01); ok = lambda x, y: ok_(C, x, y, 0, m=.12)
    [S.box((s*.95,1.31,.05), (.1,1.31,.06), 'brick', r=.01, disp=bk) for s in (1,-1)]; S.box((0,2.42,.03), (.98,.08,.09), 'conc', r=.015); S.box((0,.44,.05), (.92,.06,.12), 'conc', r=.02)
    for i in range(4):
        for j in range(4): x, y = -.6+i*.4, .73+j*.46; ok(x, y) and (i*7+j*3+st+k*3)%(5 if st else 11) and S.box((x,y,-.17), (.19,.22,.012), 'glass', r=.004)
    [S.box((x,1.42,-.15), (.018,.92,.025), 'iron', r=.006) for x in np.arange(-.8,.81,.4) if ok(x, 1.42)]; [S.box((0,y,-.15), (.8,.018,.025), 'iron', r=.006) for y in np.arange(.5,2.4,.46) if ok(0, y)]
    S.bake(name, W, wash=(.05,.16), post=scorch(C), zen=.12, clip={0:(-1,1)}, lap=.8, tris=(1900, 380), size=512)
def bunker(name, st):
    S = Sculpt((-2.7,-.6,-2.7), (2.7,2.5,2.7), .034); C = blasts((1.7,1.7,1.6,1.1),(-1.9,.8,1.9,.6)) if st else None; S.cut = C; S.ext([(-2.5,-.6),(-2.15,1.75),(-1.7,2.15),(1.7,2.15),(2.15,1.75),(2.5,-.6)], -2.3, 2.3, 'conc', r=.2, disp=lambda x, y, z: .012*noise(x, y, z, .3)+.01*(np.abs((y/.22) % 1-.5) > .46)); S.cut = None
    for q in range(4):
        with S.at((0,0,0), 0, q*np.pi/2): S.box((0,1.3,2.3), (.95 if q else .8,.25,.8), None, sub=True, r=.02); S.box((0,1.3,1.75), (.94,.26,.1), 'dark', r=.01); S.box((0,1.64,2.34), (1.15,.07,.22), 'conc2', r=.03); S.box((0,.96,2.4), (1.1,.06,.18), 'conc2', r=.03)
    S.box((-1.6,.75,-2.25), (.45,.85,.2), None, sub=True); S.box((-1.6,.72,-2.1), (.42,.82,.05), 'iron', r=.01); g = np.random.default_rng(4); [S.ell((g.uniform(-1.6,1.6),2.16,g.uniform(-1.6,1.6)), (g.uniform(.2,.5),.05,g.uniform(.2,.5)), 'moss', disp=lambda x, y, z: .04*noise(x, y, z, .15)) for _ in range(9)]
    for a in np.arange(16)*.3927: S.box((np.sin(a)*2.55,.08+.09*(int(a*3)%2),np.cos(a)*2.55), (.28,.11,.17), 'sack', r=.1, rot=(0,a,0), disp=lambda x, y, z: .012*noise(x, y, z, .12))
    S.bake(name, W, wash=(.08,.3), post=scorch(C) if C else None, zen=.15, tris=(4200, 900), size=1024)
def stack(name):
    S = Sculpt((-1.3,-.4,-1.3), (1.3,17.3,1.3), .036); S.box((0,.9,0), (1.05,1.2,1.05), 'brick', r=.03, disp=lambda x, y, z: groove(x+z, y, .25, .1)); S.box((0,2.12,0), (1.13,.09,1.13), 'conc', r=.03); S.cyl((0,2.1,0), (0,16.6,0), .86, 'brick', r2=.56, rd=.02, disp=lambda x, y, z: groove(np.arctan2(x, z)*.75, y, .25, .12, .03, .02)); [S.cyl((0,y,0), (0,y+.22,0), r, 'conc2', rd=.03) for y, r in ((15.4,.7),(16.45,.72))]; [S.tor((0,y,0), .88-.0207*(y-2.1), .03, 'iron') for y in np.arange(4,15.,2.)]; S.cyl((0,15.5,0), (0,17,0), .42, 'dark', sub=True); [S.cap((.92-.0207*y,y,0), (.92-.0207*(y+.3),y,0), .02, 'iron') for y in np.arange(2.4,16,.4)]
    S.bake(name, W, wash=(.08,.3), post=scorch(None), zen=.12, tris=(2600, 500), size=1024)
def watertower(name):
    S = Sculpt((-2.4,-.3,-2.4), (2.4,12.3,2.4), .037)
    for a in np.arange(4)*1.5708+.7854: p = A((np.sin(a)*2.0,0,np.cos(a)*2.0)); q = A((np.sin(a)*1.35,7.4,np.cos(a)*1.35)); S.cap(p, q, .1, 'iron'); S.box(tuple(p), (.3,.2,.3), 'conc', r=.03); b = a+1.5708; w = lambda t, k: A((np.sin(k)*(2-.65*t),7.4*t,np.cos(k)*(2-.65*t))); [(S.cap(w(t,a), w(t+.33,b), .05, 'iron'), S.cap(w(t+.33,a), w(t,b), .05, 'iron'), S.cap(w(t+.33,a), w(t+.33,b), .05, 'iron')) for t in (0,.33,.66)]
    S.cyl((0,0,0), (0,7.6,0), .16, 'iron'); S.cyl((0,7.4,0), (0,7.6,0), 2.05, 'plank', rd=.02); S.cyl((0,7.55,0), (0,10.4,0), 1.85, 'plank', rd=.04, disp=lambda x, y, z: .025*(np.abs((np.arctan2(x, z)*5.1) % 1-.5) > .44)); [S.tor((0,y,0), 1.87, .04, 'iron') for y in (7.9,8.6,9.4,10.2)]; S.cyl((0,10.35,0), (0,11.8,0), 2.1, 'zinc', r2=.1, disp=lambda x, y, z: .02*(np.abs((np.arctan2(x, z)*3.2) % 1-.5) > .46)); S.ell((0,11.85,0), (.14,)*3, 'zinc'); [S.cap((s*.2,0,2.2), (s*.2,7.5,2.0), .025, 'iron') for s in (1,-1)]; [S.cap((-.2,y,2.2-.027*y), (.2,y,2.2-.027*y), .018, 'iron') for y in np.arange(.4,7.4,.45)]
    S.bake(name, W, wash=(.08,.3), post=scorch(None), zen=.12, tris=(4200, 900), size=1024)
def mill(name):
    S = Sculpt((-2.6,-.3,-2.6), (2.6,11.9,2.8), .037); S.cyl((0,-.3,0), (0,8.6,0), 2.25, 'stone', r2=1.55, rd=.03, disp=lambda x, y, z: groove(np.arctan2(x, z)*2, y, .5, .28, .03, .03)+.02*noise(x, y, z, .3)); S.cyl((0,8.5,0), (0,8.75,0), 1.72, 'beam', rd=.03); S.cyl((0,8.7,0), (0,10.9,0), 1.75, 'slate', r2=.2, disp=lambda x, y, z: groove(np.arctan2(x, z)*1.6, y, .22, .24, .03, .03)); S.box((0,9.1,1.1), (.55,.55,.8), 'plank', r=.03); S.cyl((0,9.1,1.6), (0,9.15,2.45), .15, 'beam')
    for a, y in ((0,.0),(1.5708,3.),(3.1416,2.6),(4.7124,3.),(0,5.4),(3.1416,5.8)):
        r = 2.25-.0787*y-.08
        with S.at((np.sin(a)*r,y,np.cos(a)*r), 0, a):
            if y == 0: S.box((0,1.0,0), (.5,1.0,.14), 'plank', r=.02); S.box((0,2.1,.03), (.65,.12,.18), 'stone2', r=.03)
            else: S.box((0,.5,0), (.36,.48,.13), 'dark', r=.02); S.box((0,.5,.08), (.03,.48,.03), 'frame', r=.01); S.box((0,.5,.08), (.36,.03,.03), 'frame', r=.01); S.box((0,-.02,.08), (.46,.05,.14), 'stone2', r=.02); S.box((0,1.05,.05), (.46,.08,.14), 'stone2', r=.02)
    S.bake(name, W, wash=(.08,.3), post=scorch(None), zen=.12, tris=(4200, 900), size=1024)
def sails(name):
    S = Sculpt((-4.6,-4.6,-.25), (4.6,4.6,.3), .034); S.cyl((0,0,-.2), (0,0,.25), .22, 'beam')
    for q in range(4):
        with S.at((0,0,0), 0, 0, q*np.pi/2): S.box((0,2.2,0), (.07,2.25,.06), 'beam', r=.02); [S.box((.42,y,.02), (.42,.025,.025), 'plank', r=.01) for y in np.arange(.9,4.4,.35)]; [S.box((x,2.6,.02), (.025,1.75,.025), 'plank', r=.01) for x in (.42,.83)]; S.box((.62,2.6,-.02), (.2,1.7,.014), 'sack', r=.008, disp=lambda x, y, z: .02*noise(x, y, z, .5))
    S.bake(name, W, tris=(1800, 420), size=512)
def fence(name, broken=False):
    S = Sculpt((-.5,-.2,-1.15), (.5,1.25,1.15), .014); g = np.random.default_rng(3); wob = lambda x, y, z: .008*noise(x*3, y*3, z*.5, .15)
    if broken: [S.box((g.normal(0,.15),.05+.03*i,g.uniform(-.6,.6)), (.045,.03,.5), 'plank', r=.012, rot=(0,g.normal(0,.7),g.normal(0,.2)), disp=wob) for i in range(5)]
    else: [S.box((0,.45,z), (.06,.62,.06), 'bark', r=.02, disp=wob) for z in (-.98,0.,.98)]; [S.box((.065,y,.0), (.02,.06,1.02), 'plank', r=.012, rot=(g.normal(0,.02),0,0), disp=wob) for y in (.38,.66,.93)]
    S.bake(name, W, tris=(420, 90), size=256, mud=.25)
def hay(name): S = Sculpt((-1.0,-.1,-.95), (1.0,1.6,.95), .017); g = np.random.default_rng(3); S.cyl((-.62,.7,0), (.62,.7,0), .72, 'hay', rd=.1, disp=lambda x, y, z: .02*np.sin(np.hypot(y-.7, z)*46)*(np.abs(x) > .5)+.02*noise(x, y*3, z*3, .1)); [S.tor((x,.7,0), .725, .012, 'rope', (1,0,0)) for x in (-.3,.3)]; [S.cap(p, p+A((g.normal(0,.1),g.uniform(-.03,.08),g.normal(0,.1))), .008, 'hay', r2=.003) for p in (A((g.uniform(-.75,.75),.02,g.uniform(-.75,.75))) for _ in range(60))]; S.bake(name, W, tris=(900, 180), size=512, mud=.12)
def boulder(name, sd):
    S = Sculpt((-1.5,-.6,-1.5), (1.5,1.9,1.5), .026); g = np.random.default_rng(sd)
    def f(x, y, z, P=[(A(v)/np.linalg.norm(v), g.uniform(.6,.95)) for v in g.normal(size=(15,3))]):
        d = np.sqrt(x*x+y*y+z*z)-1.05
        for n, o in P: d = np.maximum(d, x*n[0]+y*n[1]+z*n[2]-o)
        return d+.035*noise(x, y, z, .3)+.018*noise(x, y, z, .09)
    with S.at((0,.3,0)): S.put(f, (-1.1,)*3, (1.1,)*3, 'rock')
    with S.at((.85,.05,.55), 0, 1.): S.put(lambda x, y, z: f(x*2.2, y*2.2, z*2.2)/2.2, (-.5,)*3, (.5,)*3, 'rock2')
    S.ell((-.1,1.15,.0), (.7,.16,.6), 'moss', paint=True); S.bake(name, W, wash=(.06,.25), tris=(900, 160), size=512, mud=.2)
def lamp(name): S = Sculpt((-.45,-.1,-.45), (.45,4.2,.45), .0165); S.cyl((0,0,0), (0,.5,0), .15, 'iron', r2=.09, rd=.02); S.cyl((0,.4,0), (0,3.2,0), .05, 'iron', r2=.04); [S.tor((0,y,0), .06, .02, 'iron') for y in (.55,1.6,3.1)]; S.cap((-.26,2.95,0), (.26,2.95,0), .018, 'iron'); S.cyl((0,3.25,0), (0,3.7,0), .12, 'lamp', r2=.17); S.cyl((0,3.7,0), (0,3.95,0), .24, 'iron', r2=.05); S.ell((0,4.,0), (.04,)*3, 'iron'); [S.cap((np.sin(a)*.12,3.24,np.cos(a)*.12), (np.sin(a)*.175,3.72,np.cos(a)*.175), .014, 'iron') for a in np.arange(4)*1.571]; S.bake(name, W, tris=(1100, 160), size=256)
def cart(name):
    S = Sculpt((-1.1,-.1,-1.6), (1.1,1.5,2.7), .017); [wheel(S, x*.88, .52, -.1, .52, .09, m='wood', spokes=10, sgn=x) for x in (-1,1)]; S.cyl((-.88,.52,-.1), (.88,.52,-.1), .05, 'iron'); S.box((0,.72,-.1), (.66,.04,1.25), 'plank', r=.01); [S.box((s*.68,.72+.17*i+.08,-.1), (.022,.07,1.25), 'plank', r=.01) for s in (1,-1) for i in range(3)]; [S.box((s*.71,.95,z), (.025,.28,.035), 'beam', r=.01) for s in (1,-1) for z in (-1.2,-.4,.4,1.0)]; [S.cap((s*.5,.66,1.1), (s*.42,.55,2.55), .035, 'wood') for s in (1,-1)]; S.ell((0,1.0,-.2), (.6,.38,1.05), 'hay', disp=lambda x, y, z: .05*noise(x, y, z, .15)); S.bake(name, W, tris=(1700, 340), size=512, mud=.35)
def fuel(name):
    S = Sculpt((-.5,-.1,-.5), (.5,1.15,.5), .0125); S.cyl((0,0,0), (0,.95,0), .32, 'fuel', rd=.02); [S.tor((0,q,0), .32, .02, 'fuel') for q in (.03,.33,.63,.92)]; S.cyl((0,.89,0), (0,.97,0), .28, None, sub=True); S.cyl((.14,.87,0), (.14,.94,0), .04, 'steel'); S.cyl((0,.42,0), (0,.54,0), .33, 'white', paint=True); S.bake(name, W, tris=(900, 110), size=256, mud=.2, chips=1)
JOBS = {'bunker0':(bunker,0), 'bunker1':(bunker,1), 'stack':(stack,), 'watertower':(watertower,), 'mill':(mill,), 'sails':(sails,), 'fence':(fence,), 'fence_x':(fence,True), 'hay':(hay,), 'boulder0':(boulder,3), 'boulder1':(boulder,8), 'lamp':(lamp,), 'cart':(cart,), 'fuel':(fuel,)}
for st in range(2): variants(JOBS, f'bay{st}', 3, bay, st)
