"""Fantassin : tête, mains, tenue et équipement, sculptés autour d'un squelette de NB os."""
import numpy as np
from sculpt import *
A = np.array
PAL = dict(coat=('#8c8c8c',.9,'',1), trou=('#756d5c',.92,'',.45), putt=('#8f8468',.95,'',.12), helm=('#5f6254',.5,'paint',.5), skin=('#d8a688',.6,'skin'), hair=('#4a2d1a',.8), leath=('#6e4527',.5), boot=('#3a2619',.45), canv=('#8f7e58',.95), bag=('#8d7c55',.95),
  wood=('#80502b',.5), steel=('#53565a',.3), brass=('#b98f42',.3), dark=('#1c1a19',.7), tin=('#7c8084',.35), base=('#6a5136',.95), grass=('#7b8a3c',.95), net=('#646c3a',.95), eye=('#e4dccf',.35), iris=('#4d6470',.3), lip=('#bd8068',.5,'skin'),
  horse=('#7a4a2a',.55), mane=('#2a1c15',.8), hoof=('#2d2622',.5), sock=('#cdb8a0',.7), blank=('#7d7d7d',.95,'',1), mark=('#a0a0a0',.6,'',1),
  camo=('#5f6b39',.6,'camo',.22), camo2=('#94783f',.6), camo3=('#573a28',.6), camol=('#2b2722',.6), green=('#58643a',.6,'paint',.22), track=('#57504a',.45), rub=('#2f2c2a',.8), rust=('#7a4526',.85), plank=('#6f4c2f',.9), tarp=('#9c8c66',.95), rope=('#b59a68',.95), glass=('#26323a',.12), lamp=('#e8dcae',.15), white=('#e8e2d0',.6), red=('#b23a2c',.6), blue=('#3f66a0',.6))
RED = {**PAL, 'camo':('#86623f',.6,'camo',.22), 'camo2':('#8b7f52',.6), 'camo3':('#5e3128',.6), 'green':('#8d5a3c',.6,'paint',.22)}

def fold(a, sy=.45, sz=.075):
    a *= 1.9; return lambda x, y, z: a*(1.25-2.1*np.abs(noise(x, y*sy, z, sz*2.1)))*.8+a*.35*noise(x, y, z, sz)
unit = lambda v: v/np.linalg.norm(v)
def folds(*fs): return lambda x, y, z: sum(f(x, y, z) for f in fs)
def crease(p, u, a=.005, r=.09, w=.021):
    """Plis en travers d'un membre d'axe `u`, tassés autour de `p`."""
    def f(x, y, z): X, Y, Z = x-p[0], y-p[1], z-p[2]; t = X*u[0]+Y*u[1]+Z*u[2]; return a*np.sin(t/w*3.1416+2.2*noise(x, y, z, .06)+X*18)*np.exp(-(t/r)**2)
    return f
def weapon(S, w):
    L = {'rifle':.72, 'sniper':.76, 'lmg':.72, 'smg':.42}.get(w, 0)
    if w == 'flame':  # lance : poignée, tube, brûleur
        S.box((0,-.03,-.02), (.016,.05,.022), 'wood', r=.01); S.cyl((0,.012,-.1), (0,.012,.66), .022, 'steel'); S.cyl((0,.012,.6), (0,.012,.78), .04, 'brass', r2=.055, rd=.01); S.cyl((0,.012,.75), (0,.012,.8), .038, 'dark', sub=True); S.tor((0,.012,.3), .03, .012, 'red', (0,0,1)); S.cyl((0,-.035,.36), (0,-.035,.66), .026, 'tin'); S.tube([(0,.0,-.1),(.03,-.12,-.2),(.02,-.22,-.28)], .018, 'rub'); return
    if w == 'nade':  # charge groupée : manche et têtes ceinturées
        S.cyl((0,0,-.12), (0,0,.26), .018, 'wood'); [S.cyl((np.cos(a)*.047,np.sin(a)*.047,.2), (np.cos(a)*.047,np.sin(a)*.047,.38), .032, 'steel', rd=.01) for a in np.arange(6)*1.047]; S.cyl((0,0,.18), (0,0,.4), .033, 'steel', rd=.01); [S.tor((0,0,z), .082, .007, 'rope', (0,0,1)) for z in (.24,.34)]; return
    if w == 'case': S.box((0,-.035,.155), (.075,.115,.105), 'white', r=.014); S.box((0,.02,.155), (.078,.004,.108), 'leath', r=.002); [S.tube([(0,-.035,z),(0,-.0,z+d*.03),(0,-.012,z+d*.115),(0,-.05,z+d*.115),(0,-.1,z)], .012, 'leath') for z, d in ((.258,1),(.052,-1))]; [S.box((s*.0755,-.045,.155), e, 'red', r=.002) for s in (1,-1) for e in ((.003,.06,.019),(.003,.019,.06))]; return

    S.ext([(-.36,-.12),(-.36,-.01),(-.1,.015),(.0,.02),(.02,-.02),(-.05,-.045),(-.12,-.05)], -.019, .019, 'wood', r=.009)
    S.box((0,.012,.08), (.018,.024,.11), 'steel', r=.007); S.tor((0,-.035,.03), .024, .0045, 'steel', (1,0,0))
    if w in ('rifle', 'sniper'):
        S.box((0,-.003,.29), (.018,.021,.22), 'wood', r=.012); S.cyl((0,.018,.1), (0,.018,L), .011, 'steel', rd=.003)
        for z in (.33, .5): S.box((0,.004,z), (.021,.027,.009), 'brass' if z > .4 else 'steel', r=.004)
        S.cap((.0,.03,.03), (.055,.015,.03), .006, 'steel'); S.ell((.058,.012,.03), (.012,)*3, 'steel'); S.box((0,.035,L-.03), (.004,.012,.01), 'steel', r=.003)
        S.tube([(-.016,-.05,-.22),(-.03,-.1,-.05),(-.03,-.09,.2),(-.016,-.02,.42)], .008, 'leath')
        if w == 'rifle': S.ext([(L-.03,.03),(L+.26,.022),(L+.31,.032),(L-.03,.044)], -.005, .005, 'tin', r=.003)
        else: S.cyl((0,.065,-.03), (0,.065,.24), .015, 'steel'); S.cyl((0,.065,.2), (0,.065,.26), .022, 'steel'); S.cyl((0,.065,.262), (0,.065,.255), .018, 'glass')
    elif w == 'lmg':
        S.cyl((0,.015,.18), (0,.015,.6), .036, 'steel'); [S.tor((0,.015,z), .036, .005, 'dark', (0,0,1)) for z in np.arange(.22,.6,.05)]; S.cyl((0,.015,.6), (0,.015,L), .02, 'steel', r2=.026)
        S.cyl((0,.05,.1), (0,.085,.1), .098, 'steel'); S.cyl((0,.085,.1), (0,.092,.1), .06, 'dark'); [S.cap((0,0,.55), (x,-.24,.6), .009, 'steel') for x in (-.13,.13)]
    else: S.cyl((0,.015,.15), (0,.015,L), .023, 'steel'); [S.ell((x,.015,z), (.01,.008,.012), 'dark') for z in np.arange(.2,.4,.045) for x in (-.02,.02)]; S.cyl((-.04,-.0,.12), (-.09,-.0,.12), .062, 'steel')

# ---------------------------------------------------------------- tête
def helmet(S, m, c, e, low, lip, rim, t=.0065):
    """Bombe elliptique de centre `c` et demi-axes `e`, creuse ; `low(z, x)` : bord inférieur, `lip` : débord, sur `rim` de haut."""
    c, e = A(c), A(e); R = (e[0]+e[2])/2
    def shape(x, y, z):
        u, v = x/e[0], (z-c[2])/e[2]; rho = np.sqrt(u*u+v*v)+1e-6; y0 = low(z, x); h = np.clip((y-y0)/rim, 0, 1); up = np.maximum(y-c[1], 0)/e[1]
        d = (np.sqrt(rho*rho+up*up)-1)*np.minimum(R, e[1])*.95-lip*(1-h)**2; return d, y0-y
    def shell(x, y, z): d, b = shape(x, y, z); return np.maximum(np.maximum(d, b), -np.maximum(d+t, b-.03))
    lo, hi = c-e-A((.05,.09,.05)), c+e+A((.05,.01,.05)); S.put(shell, lo, hi, m)
    k = 1+lip/(min(R, e[1])*.95); q = [(np.sin(a)*e[0]*k, c[2]+np.cos(a)*e[2]*k) for a in np.linspace(0, 6.2832, 49)]; S.tube([(x*.985, low(z, x)+.002, c[2]+(z-c[2])*.985) for x, z in q], .0042, m, k=.004)  # bord roulé
    S.put(lambda x, y, z: np.maximum(shape(x, y, z)[0]+t+.001, low(z, x)+.012-y), lo, hi, 'leath')  # coiffe, assez haute pour laisser voir le front
def face(S, sd):
    k = 'skin'; e, c = S.ell, S.cap
    e((0,.045,-.012), (.077,.09,.096), k); e((0,-.008,.026), (.061,.082,.062), k, k=.03); c((0,-.05,-.021), (0,-.01,-.018), .0515, k, r2=.05, k=.03); S.bone -= HEAD-TOR; c((0,-.135,-.03), (0,-.06,-.022), .055, k, r2=.052, k=.01); S.bone += HEAD-TOR  # la base du cou reste au buste; c((0,.034,.08), (0,.034,.08), .012, k, k=.02)
    c((0,-.078,.06), (0,-.082,.066), .017, k, k=.022)
    for x in (-1, 1):
        e((x*.044,-.036,.036), (.022,.034,.034), k, k=.02); c((x*.05,-.04,.0), (x*.014,-.08,.06), .019, k, k=.025); c((x*.05,-.02,-.03), (x*.02,-.085,.012), .011, k, k=.02); e((x*.043,-.009,.063), (.019,.014,.019), k, k=.018); c((x*.012,.034,.0885), (x*.045,.032,.068), .0085, k, k=.012)
        e((x*.031,.012,.097), (.0165,.0095,.016), None, sub=True, k=.01); e((x*.031,.0125,.0765), (.0135,)*3, 'eye'); e((x*.030,.012,.0895), (.0062,.0062,.005), 'iris', paint=True); e((x*.030,.012,.0905), (.003,.003,.004), 'dark', paint=True)
        S.tube([(x*.0165,.0125,.0855),(x*.024,.0205,.0905),(x*.036,.0205,.0885),(x*.0455,.012,.077)], .0034, k, k=.003); S.tube([(x*.0165,.0115,.085),(x*.026,.0045,.0895),(x*.037,.0055,.0865),(x*.0455,.0115,.077)], .003, k, k=.004); S.tube([(x*.0175,.0125,.0885),(x*.024,.0178,.0935),(x*.036,.0178,.0915),(x*.0465,.0105,.080)], .0021, 'hair', paint=True)
        S.tube([(x*.012,.036,.098),(x*.03,.0415,.0935),(x*.047,.034,.077)], .0052, 'hair', k=.003, disp=lambda x, y, z: .0012*noise(x, y*.4, z, .008)); e((x*.0105,-.018,.105), (.0075,.0068,.0095), k, k=.006); e((x*.0065,-.0245,.108), (.0033,.002,.0045), 'dark', paint=True); c((x*.022,-.026,.094), (x*.032,-.045,.082), .0025, None, sub=True, k=.008)
        e((x*.079,.004,-.012), (.0085,.031,.019), k, rot=(-.2,x*.35,0), k=.006); e((x*.087,.006,-.008), (.005,.019,.0105), None, rot=(-.2,x*.35,0), sub=True, k=.004); e((x*.076,-.021,-.004), (.007,.009,.007), k, k=.004)
    c((0,.028,.0925), (0,-.01,.1125), .0072, k, r2=.0098, k=.012); e((0,-.0145,.1135), (.0112,.0092,.0105), k, k=.006)
    S.tube([(-.019,-.0465,.088),(-.007,-.0418,.0965),(.007,-.0418,.0965),(.019,-.0465,.088)], .0042, 'lip', k=.004); S.tube([(-.015,-.05,.0895),(0,-.0525,.0955),(.015,-.05,.0895)], .0048, 'lip', k=.004); S.tube([(-.017,-.0478,.092),(0,-.0468,.1005),(.017,-.0478,.092)], .0014, 'hair', paint=True)
    hs = lambda a: (lambda x, y, z: a*noise(x*.5, y*2.5, z*.5, .012))  # mèches
    S.put(lambda x, y, z: np.maximum((np.sqrt((x/.0805)**2+((y-.045)/.092)**2+((z+.013)/.1)**2)-1)*.08, np.maximum(z*.9-.03+np.maximum(.02-y, 0)*1.1, -.05-y)), (-.1,-.06,-.13), (.1,.14,.09), 'hair', disp=hs(.0014))
    if sd%2 or sd == 8: [S.tube([(0,-.0305,.1065),(x*.012,-.0335,.1045),(x*.025,-.0385,.0955),(x*.0335,-.0405,.0885)][i:i+2], r, 'hair', k=.004, disp=hs(.0013)) for x in (-1,1) for i, r in enumerate((.0072,.006,.0034))]
    if sd%5 in (1,3) and sd > 1: [S.tube([(x*.066,-.015,.012),(x*.05,-.052,.04),(x*.02,-.083,.068),(0,-.088,.076)], .0215, 'hair', k=.008, disp=hs(.0022)) for x in (-1,1)]
def blush(o, sd):
    """Teint : nez, joues et oreilles rougis, barbe de trois jours, crasse."""
    def f(p, n, c, rough, kind):
        x, y, z = (p-o).T; k = kind == 'skin'; g = np.exp(-((np.abs(x)-.043)/.02)**2-((y+.012)/.02)**2-((z-.075)/.03)**2)+np.exp(-(x/.013)**2-((y+.012)/.014)**2-((z-.115)/.02)**2)+np.exp(-((np.abs(x)-.083)/.012)**2)
        b = np.clip((-.022-y)/.02, 0, 1)*np.clip((z-.0)/.03, 0, 1)*np.clip((y+.105)/.02, 0, 1)*(.32 if sd%2 == 0 else .2)*(1+.5*noise(x, y, z, .006)); d = np.clip(noise(x, y, z, .05)-.5, 0, 1)*.35
        c = c*(1+k[:,None]*g[:,None]*np.array([.07,-.13,-.13])); return c*(1-k[:,None]*(b+d)[:,None]*np.array([.75,.7,.6])), rough
    return f
def head(S, fac, sd, hat=None):
    face(S, sd); L = 'leath'
    if hat != 'hood':  # jugulaire
        for x in (-1, 1): S.tube([(x*.083,.045,.012),(x*.0735,-.02,.03),(x*.052,-.064,.05),(x*.018,-.097,.066),(0,-.0985,.068)], .0042, L, k=.002)
        S.box((.0745,-.012,.029), (.004,.007,.007), 'brass', r=.002)
    if hat == 'cap' and fac == 'b':  # képi
        S.cyl((0,.045,.0), (0,.145,-.004), .1, 'coat', r2=.088, sx=.86, rd=.006); S.cyl((0,.143,-.004), (0,.15,-.004), .082, 'coat', sx=.86, rd=.003, sub=True); S.cyl((0,.045,0), (0,.075,0), .1035, 'helm', r2=.1, sx=.86, rd=.003); [S.cyl((0,y,0), (0,y+.005,0), .1045-.0025*i, 'brass', sx=.86, rd=.002, hole=.075) for i, y in enumerate((.079,.089,.142))]
        S.put(lambda x, y, z: np.maximum(np.abs(y-.054+.3*(z-.09)+1.6*x*x)-.0022, np.maximum(np.sqrt((x/.074)**2+((z-.075)/.075)**2)*.074-.074, .07-z)), (-.09,-.01,.06), (.09,.08,.17), 'dark'); S.ell((0,.108,.097), (.012,.014,.005), 'brass')
    elif hat == 'cap':  # casquette à visière
        S.cyl((0,.045,0), (0,.095,0), .1, 'coat', r2=.101, sx=.88, rd=.005); S.put(lambda x, y, z: (np.sqrt((x/.128)**2+((y-.112-.1*z)/.03)**2+((z-.004)/.142)**2)-1)*.028, (-.13,.07,-.15), (.13,.18,.16), 'coat', disp=fold(.002)); S.cyl((0,.052,0), (0,.09,0), .1025, 'mark', sx=.88, rd=.003); S.tube([(np.sin(t)*.128,.112+.0145*np.cos(t),.004+np.cos(t)*.142) for t in np.linspace(0, 6.283, 41)], .003, 'mark')
        S.put(lambda x, y, z: np.maximum(np.abs(y-.054+.32*(z-.09)+1.6*x*x)-.0024, np.maximum(np.sqrt((x/.076)**2+((z-.075)/.082)**2)*.076-.076, .07-z)), (-.09,-.03,.06), (.09,.08,.18), 'dark'); S.ell((0,.071,.103), (.011,.011,.004), 'brass'); S.ell((0,.112,.141), (.012,.0095,.005), 'tin'); S.tube([(-.085,.054,.045),(-.045,.05,.098),(0,.049,.112),(.045,.05,.098),(.085,.054,.045)], .004, L)
    elif hat == 'hood':  # filet de camouflage
        g = np.random.default_rng(3); S.ell((0,.05,-.02), (.108,.115,.118), 'net', disp=lambda x, y, z: .012*noise(x, y, z, .04)); S.ell((0,.0,.1), (.058,.056,.075), None, sub=True); face(S, sd); S.cap((0,-.06,-.05), (0,-.13,-.04), .1, 'net', r2=.15, k=.04, disp=lambda x, y, z: .014*noise(x, y, z, .05)); S.ell((0,-.03,.1), (.05,.05,.075), None, sub=True); face(S, sd)
        for _ in range(110): a, e = g.uniform(.75,5.53), g.uniform(-.4,1.4); d = A((np.sin(a)*np.cos(e),np.sin(e),np.cos(a)*np.cos(e))); p = A((0,.05,-.02))+d*.105; S.cap(p, p+d*.04+A((0,g.uniform(-.05,.05),0)), .0058, ['net','canv','green'][g.integers(3)], r2=.0022)
    elif fac == 'b':  # casque Adrian : bombe, visières, cimier, grenade
        C, E, low = (0,.062,-.002), (.1,.1,.121), lambda z, x: .056-.07*np.abs(z)-.55*z*z; helmet(S, 'helm', C, E, low, .03, .024)
        a = np.linspace(.42, 2.75, 15); arc = lambda q: [(0,.062+(E[1]+q)*np.sin(t),-.002+(E[2]+q)*np.cos(t)) for t in a]; S.tube(arc(.0), .0095, 'helm', k=.004); S.tube(arc(.009), .006, 'helm'); S.tube([(np.sin(t)*.1015,.0615-.1*abs(np.cos(t)*.121),-.002+np.cos(t)*.123) for t in np.linspace(0, 6.283, 41)], .0032, 'helm', k=.002)
        S.ell((0,.093,.1145), (.0125,.0125,.005), 'brass', rot=(-.32,0,0)); [S.cap((0,.103,.1125), (q*.013,.124-abs(q)*.004,.1045), .0045, 'brass', r2=.0015) for q in (-1,-.5,0,.5,1)]
    else:  # casque d'acier : visière, couvre-nuque, ergots d'aération
        C, E = (0,.066,-.004), (.106,.1,.124); low = lambda z, x: .036-.062*np.clip((.075-z)/.075, 0, 1)**1.5; helmet(S, 'helm', C, E, low, .024, .05)
        S.tube([(np.sin(t)*.1075,.066,-.004+np.cos(t)*.1255) for t in np.linspace(0, 6.283, 41)], .0022, 'helm', k=.004); [(S.cyl((x*.098,.088,.03), (x*.122,.088,.03), .0095, 'helm', rd=.003), S.cyl((x*.116,.088,.03), (x*.125,.088,.03), .005, 'dark', sub=True), S.ell((x*.1065,.062,-.05), (.004,)*3, 'helm')) for x in (-1,1)]
def hand(S, p, R, side):
    k = 'skin'; s = side
    with S.at(p, R=R):
        S.box((s*.03,-.012,-.002), (.012,.032,.038), k, r=.011); S.cap((s*.03,-.011,-.06), (s*.03,-.012,-.02), .0245, k, r2=.025, k=.016)
        for i, r in enumerate((.0088,.0098,.0102,.0096)): z = -.0295+i*.0205; S.tube([(s*.034,-.036,z),(s*.012,-.05+.002*(i%3),z)], r, k, k=.005); S.tube([(s*.012,-.05+.002*(i%3),z),(-s*.015,-.045,z),(-s*.0245,-.024,z)], r*.94, k, k=.002); S.cap((-s*.0245,-.024,z), (-s*.0185,-.006,z-.001), r*.88, k, r2=r*.76, k=.002); S.ell((s*.0385,-.033,z), (.0075,.0085,.0085), k, k=.006)
        S.tube([(s*.032,.002,-.026),(s*.026,.0245,-.01)], .0135, k, k=.012); S.tube([(s*.026,.0245,-.01),(s*.007,.034,.008)], .0112, k, k=.004); S.cap((s*.007,.034,.008), (-s*.0095,.0305,.02), .0102, k, r2=.0085, k=.003)
# ---------------------------------------------------------------- squelette
BONES = ['torso','head','uaR','faR','haR','uaL','faL','haL','arme','cuR','tiR','piR','cuL','tiL','piL','bassin','orR','orL']; TOR, HEAD, WPN, PEL, TOE, NB = 0, 1, 8, 15, 16, 18
ANK, BALL = A((0,.075,-.03)), A((0,.022,.066))  # cheville et racine des orteils, repère du pied
sway = lambda lean, yaw=0, roll=0: (lean*(.45 if abs(lean) < 1.2 else 1),yaw*.45,roll*.4)
def solve(w, pel, lean, hp, feet, wp, wd, yaw=0, roll=0, sabre=False, hyaw=0, up=(0,1,0), left=None, right=None, hr=0, hip=None):
    """Pose -> articulations et repères des NB os (rotation, origine). `hip` : tangage, lacet et roulis du bassin, qui suit sinon le buste à demi."""
    pel = A(pel, float); T = euler(lean, yaw, roll); W = basis(wd, up); wp = A(wp, float); tw = lambda p: T@A(p)+pel; P = euler(*(hip or sway(lean, yaw, roll))); J = dict(T=T, P=P, pel=pel, tw=tw, W=W, wp=wp, legs=[], arms=[]); B = {TOR:(T, pel), WPN:(W, wp), PEL:(P, pel)}
    for i, sx in enumerate((1, -1)):
        ft, pit = A(feet[i][0], float), feet[i][1]; pole = feet[i][2] if len(feet[i]) > 2 and feet[i][2] else tuple(P@A((sx*.15,0,1))); hip_ = P@A((sx*.095,-.02,0))+pel; F = euler(pit, feet[i][3] if len(feet[i]) > 3 else yaw*.5)
        an = ft+F@ANK; kn, an, hg = ik(hip_, an, .44, .43, pole); ft = an-F@ANK; b = 9+i*3; ball = ft+F@BALL; B[b] = (basis(kn-hip_, hg), hip_); B[b+1] = (basis(an-kn, hg), kn); B[b+2] = (F, ft)
        B[TOE+i] = F@euler(-np.clip(pit, 0, .95)*np.clip((.13-ball[1])/.08, 0, 1)*(pit < 1.3)), ball; J['legs'].append((hip_, kn, an, ft, F))  # orteils à plat tant que l'avant du pied touche le sol
    nk = tw((0,.62,.035)); H = euler(hp, yaw+hyaw, hr); J['nk'], J['H'] = nk, H; B[HEAD] = (H, nk)
    if sabre: hands = [right or (wp, W), left or (tw((-.12,.22,.33)), T@basis((0,.1,1)))]
    else: hands = [right or (wp+W@A((0,-.035,-.02)), W), left or (wp+W@A((0,-.012,.33 if w != 'smg' else .22)), W)]
    fl = np.clip((lean-.9)/.3, 0, 1)  # couché, les coudes s'écartent au sol
    for i, ((p, R), sx) in enumerate(zip(hands, (1, -1))):
        sh = tw((sx*.19,.45,0)); p = A(p, float); wr = p+R@A((sx*.03,-.01,-.055)); el, wr2, hg = ik(sh, wr, .29, .26, (1-fl)*(T@A((sx*.75,-1,-.25)))+fl*A((sx,-.7,0))); p = p+wr2-wr; b = 2+i*3; B[b] = (basis(el-sh, hg), sh); B[b+1] = (basis(wr2-el, hg), el); B[b+2] = (R, p); J['arms'].append((sh, el, wr2, p, R))
    J['bones'] = B; return J
# ---------------------------------------------------------------- soldat
def trooper(S, fac, w, sd, pose, sabre=False, gear=True, coat=1, b0=0, extra=None, hat=None):
    """Sculpte le soldat dans sa pose de référence ; b0 décale les indices d'os (cavalier). Tête, mains et arme : volumes plus fins."""
    J = solve(w, sabre=sabre, **pose); T, P, pel, tw, W, wp = (J[k] for k in ('T','P','pel','tw','W','wp')); jt = lambda a, b, j, d, r, *flat: S.joints.append((a+b0, b+b0, j, unit(d), r, *flat))
    for i, (sx, (hip, kn, *_)) in enumerate(zip((1, -1), J['legs'])):  # pans de capote : ourlet franc, plis qui s'ouvrent vers le bas
        if not coat: break
        v = unit(kn-hip); S.bone = b0+9+i*3; L = .3*coat; S.cyl(hip-v*.05, hip+v*L, .104, 'coat', r2=.134, rd=.007, k=.045, disp=lambda x, y, z: (.0065*np.sin(np.arctan2(y, x)*7+sd+3*sx+4*noise(x, y, z, .2))+.004*noise(x, y, z, .05))*np.clip(z/L+.6, 0, 1.3)); S.cyl(hip+v*(L-.006), hip+v*(L+.03), .121, None, sub=True, rd=.004)
    if coat:
        with S.at(pel, R=P): S.put(lambda x, y, z: np.maximum(np.abs(x)-.42*np.maximum(-.06-y, 0)-.002, .02-z)*.9, (-.12,-.4,0), (.12,-.05,.3), None, sub=True, k=.012)
    for i, (sx, (hip, kn, an, ft, F)) in enumerate(zip((1, -1), J['legs'])):  # jambes
        b = 9+i*3; u, v = unit(an-kn), unit(kn-hip); jt(PEL, b, hip+v*.06, v, .1); jt(b, b+1, kn, v+u, .06, 1); jt(b+1, b+2, an, F@A((0,-1,.3)), .03, 1); jt(b+2, TOE+i, ft+F@BALL, F@A((0,0,1)), .018, 1)
        S.bone = b0+b; S.cap(hip, kn, .092, 'trou', r2=.064, k=.04, disp=folds(fold(.005), crease(kn, v, .004))); S.ell(kn, (.067,.07,.067), 'trou', k=.025, disp=fold(.003,1,.05)); S.ell(kn+v*-.06, (.077,.07,.077), 'trou', k=.03, disp=fold(.004,1,.05)); S.bone = b0+b+1
        q = kn+u*.17-F@A((0,0,.012)); wrap = lambda x, y, z: -.0042*(((x-kn[0])*u[0]+(y-kn[1])*u[1]+(z-kn[2])*u[2]+.16*sx*(x-kn[0]))/.034 % 1); S.cap(kn+u*.045, q, .056, 'putt', r2=.0605, k=.012, disp=wrap); S.cap(q, an+u*.01, .0605, 'putt', r2=.043, k=.02, disp=wrap); S.cyl(kn+u*.055, kn+u*.075, .063, 'putt', rd=.006)
        with S.at(ft, R=F):
            B = 'boot'; C2 = lambda r0, r1, y0, y1, m, za=-.047, zb=.092: S.put(lambda x, y, z: (lambda t: np.maximum(np.sqrt((x-sx*.006*t)**2+(z-za-t*(zb-za))**2)-(r0+(r1-r0)*t), np.abs(y-(y0+y1)/2)-(y1-y0)/2))(np.clip((z-za)/(zb-za), 0, 1)), (-.06,y0,-.1), (.06,y1,.15), m)
            S.bone = b0+b+2; S.cap((0,.135,-.034), (0,.06,-.034), .0445, B, r2=.043, k=.015); S.ell((0,.042,-.048), (.037,.042,.04), B, k=.012); S.cap((0,.07,-.012), (0,.042,.05), .04, B, r2=.036, k=.022); C2(.034, .034, .0, .024, 'dark', -.05, -.03); C2(.036, .04, .012, .024, 'dark', -.045, .05); [S.cap((-.02,.092-.013*j,.018+.017*j), (.02,.092-.013*j,.018+.017*j), .0032, 'dark') for j in range(3)]
            S.bone = b0+TOE+i; S.ell((sx*.004,.037,.082), (.043,.029,.052), B, k=.016); C2(.041, .04, .004, .02, 'dark', .068, .088)
    with S.at(pel, R=P):
        S.bone = b0+PEL; S.cap((-.045,-.015,0), (.045,-.015,0), .118, 'coat', k=.05); S.ell((0,.05,0), (.152,.1,.122), 'coat', k=.05, disp=fold(.004))
    S.bone = b0+TOR; jt(PEL, TOR, pel+T@A((0,.075,0)), T@A((0,1,0)), .055, 1)
    with S.at(pel, R=T):
        cl = folds(fold(.0045,.7), lambda x, y, z: .004*np.sin(y*75+6*noise(x, y, z, .16)+np.abs(x)*22)*np.exp(-((y-.17)/.07)**2))
        S.cyl((0,.07,0), (0,.27,.006), .128, 'coat', r2=.143, sx=1.16, rd=.02, k=.04, disp=cl); S.ell((0,.335,.008), (.178,.15,.135), 'coat', k=.05, disp=cl); S.cap((-.125,.435,-.006), (.125,.435,-.006), .07, 'coat', k=.055, disp=fold(.003)); [S.cap((x*.135,.462,-.012), (x*.04,.535,-.01), .044, 'coat', r2=.05, k=.045) for x in (-1,1)]; S.ell((0,.4,-.05), (.15,.12,.085), 'coat', k=.05)
        S.cyl((0,.5,.008), (0,.578,.004), .082, 'coat', r2=.072, sx=1.04, rd=.004, k=.014); S.cyl((0,.55,.004), (0,.6,.004), .064, None, sx=1.04, sub=True, rd=.002); S.tor((0,.582,.01), .0585, .015, 'canv', disp=fold(.003,1,.04))
        with S.layer(.0035): S.box((.04,.3,.12), (.075,.27,.1), 'coat', r=.004); S.box((-.09,.38,.12), (.042,.018,.08), 'coat', r=.004, rot=(0,0,.06)); S.box((.09,.38,.12), (.042,.018,.08), 'coat', r=.004, rot=(0,0,-.06)); [S.box((x*.05,.545,.06), (.024,.017,.06), 'trou', r=.003, rot=(0,0,-x*.1)) for x in (-1,1)]
        with S.layer(.005): [S.box((x*.135,.5,-.005), (.062,.06,.02), 'coat', r=.004) for x in (-1,1)]
        nub = lambda x, y, m='brass', r=.0072: S.ell(S.hit((x,y,.32), (0,0,-1), .001), (r,r,.0045), m); [nub(x, y) for y in (.155,.23,.305,.38,.455) for x in ((-.022,.098) if y < .4 else (-.022,.085))]; [nub(x*.09, .378, r=.0055) for x in (-1,1)]; [S.ell((x*.09,.0,.0)+S.hit((x*.085,.7,-.005), (0,-1,0), -.001)*A((0,1,1)), (.006,.004,.006), 'brass') for x in (-1,1)]
        with S.layer(.0065): S.box((0,.1,0), (.3,.0215,.3), 'leath', r=.003)
        h = S.hit((0,.1,.32), (0,0,-1)); S.box(h, (.026,.0225,.006), 'brass', r=.005); S.box(h+A((0,0,.006)), (.016,.013,.003), 'leath', r=.002); S.box(h+A((0,0,.008)), (.004,.015,.003), 'brass', r=.001)
        if gear:
            for x in (-1, 1): strap(S, [(x*.085,.11,.15),(x*.088,.25,.155),(x*.092,.38,.15),(x*.1,.48,.085),(x*.1,.525,.0),(x*.09,.47,-.1),(x*.05,.3,-.15),(x*.03,.11,-.15)], .0165, .0045, 'leath')
            strap(S, [(-.12,.5,-.03),(-.12,.5,.04),(-.1,.45,.1),(-.03,.36,.15),(.06,.23,.16),(.15,.13,.11),(.2,.06,.02)], .0165, .0085, 'canv'); strap(S, [(-.12,.5,-.03),(-.06,.44,-.12),(.03,.32,-.15),(.12,.2,-.14),(.19,.06,-.06)], .0165, .0085, 'canv')
            for x in (-.092, .092, .0):  # cartouchières
                z = 1 if x else -1; h = S.hit((x,.08,z*.32), (0,0,-z)); q = (0,x*4.2,0) if x else (0,0,0)
                with S.at(h+A((0,0,z*.012)), *q): S.box((0,0,0), (.043,.034,.02), 'leath', r=.008); S.box((0,.012,z*.004), (.0455,.024,.0205), 'leath', r=.008); S.box((0,-.012,z*.0235), (.007,.02,.0025), 'leath', r=.002); S.ell((0,-.02,z*.0265), (.0052,)*3, 'brass')
            S.box((0,.325,-.205), (.132,.142,.066), 'bag', r=.022, disp=fold(.0035)); S.box((0,.39,-.236), (.137,.082,.05), 'bag', r=.02, disp=fold(.0025)); [S.box((x,.322,-.278), (.0105,.147,.013), 'leath', r=.003) for x in (-.072,.072)]; [(S.box((x,.285,-.2925), (.0145,.0125,.004), 'brass', r=.002), S.box((x,.285,-.2945), (.0085,.007,.004), 'leath', r=.002)) for x in (-.072,.072)]; S.tube([(-.128,.2,-.2),(.128,.2,-.2)], .009, 'leath')
            bl = [(-.158,.22,-.21),(-.165,.42,-.21),(-.15,.475,-.21),(-.105,.51,-.21),(.105,.51,-.21),(.15,.475,-.21),(.165,.42,-.21),(.158,.22,-.21)]; S.tube(bl, .043, 'canv', disp=folds(fold(.003,1,.05), lambda x, y, z: .0022*np.sin((np.where(np.abs(x) > .13, y, x))*95+5*noise(x, y, z, .08)))); [S.tor((x,.51,-.21), .0455, .0052, 'leath', (1,0,0)) for x in (-.072,.072)]; [S.tor((x*.163,.33,-.21), .0455, .0052, 'leath', (0,1,0)) for x in (-1,1)]
            S.cyl((0,.235,-.285), (0,.235,-.335), .058, 'tin', sx=1.3, rd=.008); S.cyl((0,.235,-.33), (0,.235,-.341), .061, 'tin', sx=1.3, rd=.004); S.tube([(-.05,.24,-.343),(0,.262,-.35),(.05,.24,-.343)], .0032, 'steel')
            S.bone = b0+PEL; S.box((.198,.0,-.05), (.04,.092,.075), 'canv', r=.018, disp=fold(.004)); S.box((.21,.042,-.05), (.036,.05,.078), 'canv', r=.012, disp=fold(.002)); S.ell((.247,.0,-.05), (.004,.008,.008), 'brass'); S.ell((-.198,.0,-.06), (.04,.076,.066), 'blank', disp=fold(.0015)); S.cyl((-.196,.068,-.06), (-.196,.097,-.06), .0145, 'dark', rd=.003); S.tor((-.198,.0,-.06), .062, .0045, 'leath', (1,0,0))
            S.cap((-.13,.05,-.15), (-.15,-.18,-.17), .0125, 'wood', r2=.0145); S.box((-.125,.085,-.165), (.052,.072,.0055), 'steel', r=.005); S.box((-.125,.05,-.163), (.056,.045,.0095), 'leath', r=.006); S.bone = b0+TOR
        if extra: extra(S)
    for i, (sx, (sh, el, wr, p, R)) in enumerate(zip((1, -1), J['arms'])):
        b = 2+i*3; u, v = unit(wr-el), unit(el-sh); jt(TOR, b, sh+v*.02, v, .06); jt(b, b+1, el, v+u, .05, 1); cuff = wr-u*.018
        S.bone = b0+b; S.ell(sh+v*.012, (.067,.067,.067), 'coat', k=.03, disp=fold(.003,1,.05)); S.cap(sh, el, .064, 'coat', r2=.053, k=.03, disp=folds(fold(.005,1,.06), crease(el, v, .0042))); S.ell(el, (.0535,)*3, 'coat', k=.012, disp=fold(.003,1,.04)); S.bone = b0+b+1; S.cap(el, wr-u*.06, .055, 'coat', r2=.046, k=.015, disp=folds(fold(.0045,1,.05), crease(el, u, .0042), crease(wr, u, .0025, .07, .016))); S.cyl(wr-u*.1, cuff, .046, 'coat', r2=.0475, rd=.004, k=.012)
        with S.layer(.0045): S.cyl(wr-u*.088, cuff+u*.003, .075, 'trou', rd=.002)
        S.cyl(cuff-u*.008, cuff+u*.02, .0375, None, sub=True, rd=.002)
        with S.layer(.003): S.cyl(wr-u*.106, wr-u*.097, .075, 'mark', rd=.001)
        H = S.part(p-.125, p+.125, .0024, (460, 80, 25, 6), 1.25); H.bone = b0+b+2; H.cap(wr-u*.035, p+R@A((sx*.03,-.011,-.05)), .027, 'skin', r2=.026, k=.012); hand(H, p, R, sx)
    jt(TOR, HEAD, J['nk']+J['H']@A((0,-.055,-.02)), J['H']@A((0,1,0)), .035, 1)
    H = S.part(J['nk']-.25, J['nk']+.25, .0025, (2300, 460, 135, 30), 1.7, blush(J['nk'], sd)); H.bone = b0+HEAD
    with H.at(J['nk'], R=J['H']): head(H, fac, sd+(fac == 'r')*(sd < 8), hat)
    if not w: return
    c = A([W@A((x,y,z))+wp for x in (-.13,.13) for y in (-.34,.15) for z in (-.42,1.08)]); G = S.part(c.min(0), c.max(0), .0036, (1100, 280, 85, 22), 1.15); G.bone = b0+WPN
    with G.at(wp, R=W):
        if sabre: G.cap((0,0,-.07), (0,0,.06), .014, 'dark'); [G.tor((0,0,z), .0145, .0018, 'brass', (0,0,1)) for z in np.arange(-.05,.06,.018)]; G.tube([(0,0,.07),(0,-.05,.05),(0,-.06,-.02),(0,-.01,-.08)], .0065, 'brass'); G.cyl((0,0,.062), (0,0,.072), .032, 'brass', sx=.7, rd=.003); [G.box((0,.09*(t*t),.07+t*.8), (.0045,.0165*(1.1-t*.6),.035), 'tin', r=.0025, rot=(-.22*t,0,0)) for t in np.linspace(.05,1,24)]
        else: weapon(G, w)
    S.bone = 0
def strap(S, ps, w, t, m):
    """Sangle plate de demi-largeur `w`, plaquée sur la surface au plus près des points."""
    q = A([a+(b-a)*k for a, b in zip(A(ps, float), A(ps[1:], float)) for k in np.linspace(0, 1, 8, endpoint=False)]+[ps[-1]], float)@S.R.T+S.t
    for _ in range(12): d = S.smp(q); g = np.stack([S.smp(q+o)-S.smp(q-o) for o in np.eye(3)*S.h], 1); q = q-g/(np.linalg.norm(g, axis=1, keepdims=True)+1e-9)*np.clip(d, -.03, .03)[:,None]
    q = (q-S.t)@S.R
    with S.layer(t): S.tube(q, w, m)
BIND = dict(pel=(0,.93,0), lean=0, hp=0, feet=[((.17,0,0),0,None,.12),((-.17,0,0),0,None,-.12)], wp=(0,1.15,1.05), wd=(0,0,1), right=(A((.545,1.02,.09)), np.eye(3)), left=(A((-.545,1.02,.09)), np.eye(3)))
MEN = (5400, 1800, 520, 115)
def man(name, fac, w, sd, extra=None, hat=None, late=None, pack=True):
    S = Sculpt((-.72,-.03,-.6), (.72,1.62,.36), .0046); trooper(S, fac, w, sd, BIND, sabre=w == 'sabre', extra=extra, hat=hat, gear=pack and w != 'sabre'); late and late(S); S.bake(name, PAL if fac == 'b' else RED, wash=(.02,.06), mud=.22, tris=MEN, size=1024)
def satchel(S):  # grenadier : musette et grenades à manche
    S.box((-.2,.13,.1), (.05,.1,.08), 'canv', r=.02); [(S.cap((x,.12,.17), (x,.24,.185), .012, 'wood'), S.cyl((x,.24,.185), (x,.31,.19), .026, 'steel')) for x in (-.13,-.07,.07,.13)]
def spade(S):  # sapeur : pelle et mines plates sur le dos
    S.cap((.1,.05,-.33), (.1,.6,-.33), .016, 'wood'); S.box((.1,.68,-.33), (.08,.11,.009), 'steel', r=.006); [S.cyl((-.05,.3,-.31-i*.05), (-.05,.3,-.35-i*.05), .13, 'green', rd=.012) for i in range(2)]
def ghillie(S):
    """Tireur : cape de filet garnie de lanières tombantes."""
    g = np.random.default_rng(8)
    with S.layer(.02): S.box((0,.28,0), (.3,.36,.3), 'net', r=.02, disp=lambda x, y, z: .03*noise(x, y, z, .07))
    for _ in range(420):
        a, y = g.uniform(0, 6.283), g.uniform(-.06,.54); d = A((np.sin(a),0,np.cos(a))); p = S.hit((0,y,0)+d*.33, -d, -.004)
        if np.hypot(p[0], p[2]) > .03: S.cap(p, p+d*.03+A((g.uniform(-.02,.02),g.uniform(-.1,-.03),0)), .0085, ['net','canv','green','leath','net'][g.integers(5)], r2=.003)
def tanks(S):  # lance-flammes : réservoirs dorsaux
    [(S.cyl((x,.08,-.24), (x,.52,-.24), .088, 'red' if x > 0 else 'green', rd=.05), S.tor((x,.18,-.24), .09, .008, 'steel'), S.tor((x,.42,-.24), .09, .008, 'steel'), S.cyl((x,.52,-.24), (x,.58,-.24), .02, 'brass')) for x in (-.095,.095)]; S.cap((-.095,.57,-.24), (.095,.57,-.24), .014, 'brass'); S.ell((0,.3,-.33), (.05,.05,.05), 'tin'); S.tube([(.1,.1,-.3),(.24,.0,-.2),(.27,-.02,.02),(.24,.12,.2)], .017, 'rub'); [S.tube([(x*.1,.1,.15),(x*.105,.4,.14),(x*.105,.52,.0),(x*.1,.4,-.14)], .014, 'leath') for x in (-1,1)]
def _ep(S):
    with S.layer(.0085): [S.box((x*.135,.5,-.005), (.055,.07,.03), 'brass', r=.004) for x in (-1,1)]
def staff(S):  # officier : baudrier, jumelles, sabretache
    S.tube([(-.16,.48,.06),(-.05,.34,.16),(.1,.18,.16),(.18,.08,.08)], .014, 'leath'); [S.cyl((x,.3,.15), (x,.3,.24), .028, 'dark', r2=.036) for x in (-.04,.04)]; S.tube([(-.05,.32,.16),(-.09,.45,.12),(-.06,.54,-.03),(.06,.54,-.03),(.09,.45,.12),(.05,.32,.16)], .006, 'leath'); S.box((-.22,-.03,.0), (.02,.1,.08), 'leath', r=.015); _ep(S); S.cap((-.21,.05,.05), (-.27,-.5,-.12), .014, 'tin')
def cross(S):
    """Infirmier : brassards, casque et sac marqués d'une croix."""
    J = solve(None, **BIND); H = A((0,1.55,.035)); plus = lambda q, a, z=.05: [q.box((0,0,0), e, 'red', paint=True, r=.002) for e in ((a,a*.32,z),(a*.32,a,z))]
    for sx, (sh, el, *_) in zip((1, -1), J['arms']):
        v = unit(el-sh); m = (sh+el)/2-v*.02; S.cyl(m-v*.05, m+v*.05, .1, 'white', paint=True)
        with S.at(m, R=basis(unit(np.cross(v, (0,0,1))), v)): plus(S, .034, .1)
    with S.parts[2].at(H+A((0,.105,.11)), rx=-.35): S.parts[2].cyl((0,0,-.05), (0,0,.05), .036, 'white', paint=True); plus(S.parts[2], .024)
    with S.at((0,1.26,-.3)): S.box((0,0,0), (.1,.085,.06), 'white', paint=True); plus(S, .06)
FOOT = {'sabre':('sabre',), 'rifle':('rifle',), 'smg':('smg',), 'lmg':('lmg',), 'sniper':('sniper',ghillie,'hood',None,False), 'grenadier':('nade',satchel), 'sapper':('rifle',spade), 'flamer':('flame',tanks,None,None,False), 'officer':('smg',staff,'cap',None,False), 'medic':('case',None,None,cross), 'crew':(None,None,None,None,False)}
