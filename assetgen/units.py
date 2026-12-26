import sys, numpy as np
from multiprocessing import Pool
from sculpt import *
A = np.array
PAL = dict(coat=('#8c8c8c',.9,'',1), trou=('#756d5c',.92,'',.45), putt=('#8f8468',.95,'',.12), helm=('#5f6254',.5,'paint',.5), skin=('#dba27c',.6,'skin'), hair=('#4a2d1a',.8), leath=('#6e4527',.5), boot=('#3a2619',.45), canv=('#8f7e58',.95), bag=('#8d7c55',.95),
  wood=('#80502b',.5), steel=('#53565a',.3), brass=('#b98f42',.3), dark=('#1c1a19',.7), tin=('#7c8084',.35), base=('#6a5136',.95), grass=('#7b8a3c',.95), eye=('#f0e6d8',.5),
  horse=('#7a4a2a',.55), mane=('#2a1c15',.8), hoof=('#2d2622',.5), sock=('#cdb8a0',.7), blank=('#7d7d7d',.95,'',1), mark=('#a0a0a0',.6,'',1),
  camo=('#5f6b39',.6,'camo',.22), camo2=('#94783f',.6), camo3=('#573a28',.6), camol=('#2b2722',.6), green=('#58643a',.6,'paint',.22), track=('#57504a',.45), rub=('#2f2c2a',.8), rust=('#7a4526',.85), plank=('#6f4c2f',.9), tarp=('#9c8c66',.95), rope=('#b59a68',.95), glass=('#26323a',.12), lamp=('#e8dcae',.15), white=('#e8e2d0',.6), red=('#b23a2c',.6), blue=('#3f66a0',.6))
RED = {**PAL, 'camo':('#86623f',.6,'camo',.22), 'camo2':('#8b7f52',.6), 'camo3':('#5e3128',.6), 'green':('#8d5a3c',.6,'paint',.22)}

def weapon(S, w):
    L = {'rifle':.72, 'sniper':.76, 'lmg':.72, 'smg':.42}.get(w, 0)
    if w == 'flame':  # lance : poignée, tube, brûleur
        S.box((0,-.03,-.02), (.016,.05,.022), 'wood', r=.01); S.cyl((0,.012,-.1), (0,.012,.66), .022, 'steel'); S.cyl((0,.012,.6), (0,.012,.78), .04, 'brass', r2=.055, rd=.01); S.cyl((0,.012,.75), (0,.012,.8), .038, 'dark', sub=True); S.tor((0,.012,.3), .03, .012, 'red', (0,0,1)); S.cyl((0,-.035,.36), (0,-.035,.66), .026, 'tin'); S.tube([(0,.0,-.1),(.03,-.12,-.2),(.02,-.22,-.28)], .018, 'rub'); return
    if w == 'nade':  # charge groupée : manche et têtes ceinturées
        S.cyl((0,0,-.12), (0,0,.26), .018, 'wood'); [S.cyl((np.cos(a)*.047,np.sin(a)*.047,.2), (np.cos(a)*.047,np.sin(a)*.047,.38), .032, 'steel', rd=.01) for a in np.arange(6)*1.047]; S.cyl((0,0,.18), (0,0,.4), .033, 'steel', rd=.01); [S.tor((0,0,z), .082, .007, 'rope', (0,0,1)) for z in (.24,.34)]; return
    if w == 'case': S.box((0,-.02,.16), (.09,.12,.17), 'white', r=.02); S.box((.0,.105,.16), (.02,.02,.07), 'leath', r=.01); [S.box((s*.09,-.02,.16), e, 'red', r=.003) for s in (1,-1) for e in ((.006,.075,.024),(.006,.024,.075))]; return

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

def head(S, fac, sd):
    S.cap((0,-.1,-.005), (0,0,0), .055, 'skin'); S.ell((0,.03,-.004), (.082,.1,.096), 'skin', k=.02); S.ell((0,-.035,.032), (.056,.05,.056), 'skin', k=.03); S.ell((0,-.07,.07), (.022,.017,.018), 'skin', k=.02)
    for x in (-1, 1):
        S.ell((x*.03,.017,.092), (.018,.012,.016), None, sub=True); S.ell((x*.03,.016,.08), (.013,.009,.011), 'eye'); S.ell((x*.029,.016,.089), (.006,.0065,.005), 'dark')
        S.cap((x*.014,.036,.093), (x*.046,.034,.08), .0075, 'hair' if sd%2 else 'skin', k=.005); S.ell((x*.084,.0,-.005), (.012,.026,.017), 'skin', k=.01); S.ell((x*.043,-.012,.066), (.019,.017,.02), 'skin', k=.015); S.cap((x*.086,.05,0), (x*.05,-.075,.05), .006, 'leath')
    S.cap((0,.022,.092), (0,-.012,.112), .009, 'skin', r2=.0145, k=.012); S.cap((-.02,-.045,.083), (.02,-.045,.083), .006, 'dark' if sd%3 == 0 else 'skin', k=.004)
    if sd%2: S.cap((0,-.03,.097), (-.036,-.038,.078), .01, 'hair', r2=.005); S.cap((0,-.03,.097), (.036,-.038,.078), .01, 'hair', r2=.005)
    S.cap((0,-.076,.066), (0,-.076,.066), .01, 'leath')
    if fac == 'cap':  # casquette d'officier
        S.cyl((0,.045,0), (0,.1,0), .108, 'trou', sx=.9, rd=.01); S.cyl((0,.1,.0), (0,.14,.01), .118, 'helm', r2=.15, sx=.92, rd=.02); S.ell((0,.14,.01), (.138,.03,.15), 'helm'); S.box((0,.05,.13), (.078,.008,.045), 'dark', r=.008, rot=(.38,0,0)); S.ell((0,.105,.118), (.022,.026,.01), 'brass', rot=(-.2,0,0)); S.tor((0,.06,0), .104, .008, 'brass')
    elif fac == 'hood':  # filet de camouflage
        g = np.random.default_rng(3); S.ell((0,.05,-.02), (.12,.125,.13), 'grass', k=.02, disp=lambda x, y, z: .018*noise(x, y, z, .05)); S.ell((0,.0,.1), (.062,.075,.07), None, sub=True); S.cap((0,-.05,-.04), (0,-.14,-.03), .14, 'grass', r2=.2, k=.05, disp=lambda x, y, z: .02*noise(x, y, z, .06))
        for _ in range(46): a, e = g.uniform(.5,5.78), g.uniform(-.4,1.4); d = A((np.sin(a)*np.cos(e),np.sin(e),np.cos(a)*np.cos(e))); p = A((0,.05,-.02))+d*.115; S.cap(p, p+d*.05+A((0,g.uniform(-.05,.06),0)), .009, ['grass','canv','green'][g.integers(3)], r2=.004)
    elif fac == 'b':
        S.cyl((0,.052,.006), (0,.062,.006), .15, 'helm', r2=.128, sx=.86, rd=.004); S.ell((0,.066,-.002), (.108,.098,.126), 'helm', k=.012)
        S.cap((0,.155,.075), (0,.17,-.03), .011, 'helm'); S.cap((0,.17,-.03), (0,.13,-.1), .011, 'helm'); S.ell((0,.095,.117), (.02,.024,.008), 'brass', rot=(-.35,0,0))
    else:
        S.ell((0,.062,-.004), (.112,.1,.126), 'helm'); S.cyl((0,-.005,-.022), (0,.05,-.004), .15, 'helm', r2=.13, sx=.88, rd=.006, k=.02); S.box((0,.02,.125), (.07,.018,.022), 'helm', r=.008, rot=(.35,0,0), k=.02); [S.cap((x*.1,.075,.02), (x*.125,.075,.02), .012, 'helm') for x in (-1,1)]

def hand(S, p, R, side):
    with S.at(p, R=R):
        S.box((side*.022,-.012,0), (.017,.033,.04), 'skin', r=.014, k=.008)
        for i in range(4): z = -.03+i*.02; S.tube([(side*.03,-.035,z),(0,-.045,z),(-side*.026,-.022,z),(-side*.022,.0,z)], .0098, 'skin', k=.003)
        S.cap((side*.026,.012,-.02), (side*.004,.036,.02), .0115, 'skin')

def fold(a, sy=.45, sz=.075):
    a *= 1.9; return lambda x, y, z: a*(1.25-2.1*np.abs(noise(x, y*sy, z, sz*2.1)))*.8+a*.35*noise(x, y, z, sz)
BONES = ['torso','head','uaR','faR','haR','uaL','faL','haL','arme','cuR','tiR','piR','cuL','tiL','piL']; TOR, HEAD, WPN = 0, 1, 8
unit = lambda v: v/np.linalg.norm(v)
def solve(w, pel, lean, hp, feet, wp, wd, yaw=0, roll=0, sabre=False, hyaw=0, up=(0,1,0), left=None, right=None, hr=0):
    """Pose -> articulations et repères des 15 os (rotation, origine)."""
    pel = A(pel, float); T = euler(lean, yaw, roll); W = basis(wd, up); wp = A(wp, float); tw = lambda p: T@A(p)+pel; J = dict(T=T, pel=pel, tw=tw, W=W, wp=wp, legs=[], arms=[]); B = {TOR:(T, pel), WPN:(W, wp)}
    for i, sx in enumerate((1, -1)):
        ft, pit = A(feet[i][0], float), feet[i][1]; pole = feet[i][2] if len(feet[i]) > 2 and feet[i][2] else tuple(T@A((sx*.15,0,1))); hip = tw((sx*.095,-.02,0)); F = euler(pit, feet[i][3] if len(feet[i]) > 3 else yaw*.5)
        an = ft+F@A((0,.075,-.03)); kn, an, hg = ik(hip, an, .44, .43, pole); ft = an-F@A((0,.075,-.03)); b = 9+i*3; B[b] = (basis(kn-hip, hg), hip); B[b+1] = (basis(an-kn, hg), kn); B[b+2] = (F, ft); J['legs'].append((hip, kn, an, ft, F))
    nk = tw((0,.62,.035)); H = euler(hp, yaw+hyaw, hr); J['nk'], J['H'] = nk, H; B[HEAD] = (H, nk)
    if sabre: hands = [(wp, W), left or (tw((-.12,.22,.33)), T@basis((0,.1,1)))]
    else: hands = [right or (wp+W@A((0,-.035,-.02)), W), left or (wp+W@A((0,-.012,.33 if w != 'smg' else .22)), W)]
    for i, ((p, R), sx) in enumerate(zip(hands, (1, -1))):
        sh = tw((sx*.19,.45,0)); p = A(p, float); wr = p+R@A((sx*.03,-.01,-.055)); el, wr2, hg = ik(sh, wr, .29, .26, T@A((sx*.75,-1,-.25)) if lean < 1.2 else A((sx,-.7,0))); p = p+wr2-wr; b = 2+i*3; B[b] = (basis(el-sh, hg), sh); B[b+1] = (basis(wr2-el, hg), el); B[b+2] = (R, p); J['arms'].append((sh, el, wr2, p, R))
    J['bones'] = B; return J
def trooper(S, fac, w, sd, pose, sabre=False, gear=True, coat=1, b0=0, extra=None, hat=None):
    """Sculpte le soldat dans sa pose de référence ; b0 décale les indices d'os (cavalier)."""
    J = solve(w, sabre=sabre, **pose); T, pel, tw, W, wp = (J[k] for k in ('T','pel','tw','W','wp')); jt = lambda a, b, j, d, r: S.joints.append((a+b0, b+b0, j, unit(d), r))
    for i, (sx, (hip, kn, an, ft, F)) in enumerate(zip((1, -1), J['legs'])):  # jambes
        b = 9+i*3; u = unit(an-kn); S.bone = b0+b; jt(TOR, b, hip+unit(kn-hip)*.06, kn-hip, .11); jt(b, b+1, kn, unit(kn-hip)+u, .07); jt(b+1, b+2, an, F@A((0,-1,.3)), .035)
        S.cap(hip, kn, .1, 'trou', r2=.068, k=.04, disp=fold(.006)); S.ell(kn+u*.03, (.07,.075,.07), 'trou', k=.03, disp=fold(.005,1,.05)); S.bone = b0+b+1; S.cap(kn+u*.07, an, .066, 'putt', r2=.048, k=.012, disp=lambda x, y, z: -.0045*(((x-kn[0])*u[0]+(y-kn[1])*u[1]+(z-kn[2])*u[2]+.18*x)/.037 % 1))
        S.bone = b0+b
        if coat: S.cap(hip, hip+(kn-hip)*.72*coat, .115, 'coat', r2=.135, k=.07, disp=fold(.011,.35,.09))
        S.bone = b0+b+2
        with S.at(ft, R=F): S.cap((0,.1,-.035), (0,.05,-.035), .05, 'boot', k=.02); S.ell((0,.045,.045), (.047,.043,.115), 'boot', k=.03); S.box((0,.012,.03), (.045,.012,.128), 'dark', r=.011); S.box((0,.018,-.06), (.038,.018,.032), 'dark', r=.008)
    S.bone = b0+TOR
    with S.at(pel, R=T):
        S.ell((0,.0,0), (.165,.13,.13), 'coat', k=.05); S.cap((0,.1,0), (0,.3,.01), .138, 'coat', r2=.15, k=.06, disp=fold(.007)); S.ell((0,.37,.012), (.19,.165,.138), 'coat', k=.06, disp=fold(.006,.6)); S.cap((-.17,.455,0), (.17,.455,0), .066, 'coat', k=.05); S.ell((0,.51,0), (.09,.05,.08), 'coat', k=.04)
        S.cyl((0,.51,.012), (0,.56,.018), .082, 'coat', r2=.076, hole=.05); [S.box((x*.045,.525,.082), (.024,.02,.006), 'trou', r=.004, rot=(-.2,x*.5,0)) for x in (-1,1)]
        S.cap((0,.12,.145), (0,.47,.147), .006, 'coat', k=.012); [S.ell((x,y,.152+(.006 if y > .25 else -.004)), (.009,.009,.006), 'brass') for y in (.18,.27,.36,.44) for x in (-.03,.03)]
        for x in (-1, 1): S.box((x*.16,.5,0), (.05,.007,.028), 'trou', r=.005, rot=(0,0,-x*.35))
        S.cyl((0,.075,0), (0,.115,0), .153, 'leath', sx=1.12, rd=.005); S.box((0,.095,.155), (.022,.021,.006), 'brass', r=.003)
        if gear:
            for x in (-.115, .115, .0): 
                if x: S.box((x,.085,.14), (.036,.033,.026), 'leath', r=.009, rot=(0,x*2.6,0)); S.box((x,.1,.155), (.038,.016,.02), 'leath', r=.006, rot=(0,x*2.6,0)); S.ell((x*1.03,.085,.17), (.006,)*3, 'brass')
            for x in (-1, 1): S.tube([(x*.09,.1,.15),(x*.098,.25,.158),(x*.1,.38,.15),(x*.105,.47,.09),(x*.105,.52,.0),(x*.1,.46,-.1),(x*.09,.12,-.15)], .0125, 'leath')
            S.tube([(-.15,.47,.075),(-.05,.35,.158),(.1,.2,.157),(.19,.05,.06)], .0115, 'canv')
            S.box((0,.33,-.215), (.14,.145,.065), 'bag', r=.028, disp=fold(.004)); S.box((0,.41,-.235), (.144,.07,.062), 'bag', r=.02); [S.box((x,.32,-.288), (.011,.15,.006), 'leath', r=.004) for x in (-.07,.07)]; [S.box((x,.29,-.297), (.014,.012,.004), 'brass', r=.002) for x in (-.07,.07)]
            S.tube([(-.165,.24,-.215),(-.17,.42,-.215),(-.11,.51,-.215),(.11,.51,-.215),(.17,.42,-.215),(.165,.24,-.215)], .046, 'canv', disp=lambda x, y, z: .003*np.sin((x+y)*160)); [S.tor((x,.51,-.215), .047, .006, 'leath', (1,0,0)) for x in (-.07,.07)]
            S.cyl((0,.22,-.285), (0,.22,-.33), .062, 'tin', sx=1.25); S.tor((0,.22,-.325), .055, .005, 'steel', (0,0,1))
            S.box((.2,.0,-.05), (.045,.095,.075), 'canv', r=.02, disp=fold(.004)); S.box((.214,.04,-.05), (.04,.05,.077), 'canv', r=.012); S.ell((-.205,.01,-.06), (.042,.075,.064), 'blank' ); S.cyl((-.2,.08,-.06), (-.2,.105,-.06), .016, 'dark')
            S.cap((-.13,.05,-.15), (-.15,-.18,-.17), .013, 'wood'); S.box((-.125,.09,-.165), (.05,.07,.008), 'steel', r=.006)
        if extra: extra(S)
    S.bone = b0+HEAD; jt(TOR, HEAD, J['nk']-J['H']@A((0,.08,0)), T@A((0,1,0)), .04)
    with S.at(J['nk'], R=J['H']): head(S, hat or fac, sd)
    for i, (sx, (sh, el, wr, p, R)) in enumerate(zip((1, -1), J['arms'])):
        b = 2+i*3; u = unit(wr-el); jt(TOR, b, sh+unit(el-sh)*.03, el-sh, .06); jt(b, b+1, el, unit(el-sh)+u, .055); jt(b+1, b+2, wr, u, .02)
        S.bone = b0+b; S.cap(sh, el, .073, 'coat', r2=.058, k=.04, disp=fold(.007,1,.06)); S.bone = b0+b+1; S.cap(el, wr, .06, 'coat', r2=.047, k=.025, disp=fold(.006,1,.05)); S.cap(wr-u*.055, wr-u*.012, .055, 'trou', r2=.057); S.bone = b0+b+2; S.cap(wr, p+R@A((sx*.02,-.01,-.02)), .031, 'skin', k=.01); hand(S, p, R, sx)
    S.bone = b0+WPN
    with S.at(wp, R=W):
        if sabre: S.cap((0,0,-.07), (0,0,.06), .014, 'dark'); S.tube([(0,0,.07),(0,-.05,.05),(0,-.06,-.02),(0,-.01,-.08)], .008, 'brass'); [S.box((0,.09*(t*t),.07+t*.8), (.006,.018*(1.1-t*.6),.06), 'tin', r=.003, rot=(-.22*t,0,0)) for t in np.linspace(.05,1,14)]
        elif w: weapon(S, w)
    S.bone = 0
BIND = dict(pel=(0,.93,0), lean=0, hp=0, feet=[((.17,0,0),0),((-.17,0,0),0)], wp=(0,1.15,.75), wd=(0,0,1), right=(A((.66,1.3,.08)), np.eye(3)), left=(A((-.66,1.3,.08)), np.eye(3)))
def man(name, fac, w, sd, extra=None, hat=None, late=None, pack=True):
    S = Sculpt((-.8,-.03,-.62), (.8,1.95,1.95 if w else .5), .0085); trooper(S, fac, w, sd, BIND, sabre=w == 'sabre', extra=extra, hat=hat, gear=pack and w != 'sabre'); late and late(S); S.bake(name, PAL if fac == 'b' else RED, wash=(.03,.07), mud=.22, tris=(3600, 800, 170), size=1024)
def satchel(S):  # grenadier : musette et grenades à manche
    S.box((-.2,.13,.1), (.05,.1,.08), 'canv', r=.02); [(S.cap((x,.12,.17), (x,.24,.185), .012, 'wood'), S.cyl((x,.24,.185), (x,.31,.19), .026, 'steel')) for x in (-.13,-.07,.07,.13)]
def spade(S):  # sapeur : pelle et mines plates sur le dos
    S.cap((.1,.05,-.33), (.1,.6,-.33), .016, 'wood'); S.box((.1,.68,-.33), (.08,.11,.009), 'steel', r=.006); [S.cyl((-.05,.3,-.31-i*.05), (-.05,.3,-.35-i*.05), .13, 'green', rd=.012) for i in range(2)]
def ghillie(S):
    g = np.random.default_rng(8); S.cap((0,.1,-.05), (0,.48,-.06), .21, 'grass', r2=.19, k=.05, disp=lambda x, y, z: .02*noise(x, y, z, .07))
    for _ in range(150): a, y = g.uniform(.7,5.58), g.uniform(-.22,.55); p = A((np.sin(a)*.2,y,np.cos(a)*.2-.05)); S.cap(p, p+A((np.sin(a)*.05,g.uniform(-.13,-.03),np.cos(a)*.05)), .011, ['grass','canv','green','leath'][g.integers(4)], r2=.004)
def tanks(S):  # lance-flammes : réservoirs dorsaux
    [(S.cyl((x,.08,-.24), (x,.52,-.24), .088, 'red' if x > 0 else 'green', rd=.05), S.tor((x,.18,-.24), .09, .008, 'steel'), S.tor((x,.42,-.24), .09, .008, 'steel'), S.cyl((x,.52,-.24), (x,.58,-.24), .02, 'brass')) for x in (-.095,.095)]; S.cap((-.095,.57,-.24), (.095,.57,-.24), .014, 'brass'); S.ell((0,.3,-.33), (.05,.05,.05), 'tin'); S.tube([(.1,.1,-.3),(.24,.0,-.2),(.27,-.02,.02),(.24,.12,.2)], .017, 'rub'); [S.tube([(x*.1,.1,.15),(x*.105,.4,.14),(x*.105,.52,.0),(x*.1,.4,-.14)], .014, 'leath') for x in (-1,1)]
def staff(S):  # officier : baudrier, jumelles, sabretache
    S.tube([(-.16,.48,.06),(-.05,.34,.16),(.1,.18,.16),(.18,.08,.08)], .014, 'leath'); [S.cyl((x,.3,.15), (x,.3,.24), .028, 'dark', r2=.036) for x in (-.04,.04)]; S.tube([(-.05,.32,.16),(-.09,.45,.12),(-.06,.54,-.03),(.06,.54,-.03),(.09,.45,.12),(.05,.32,.16)], .006, 'leath'); S.box((-.22,-.03,.0), (.02,.1,.08), 'leath', r=.015); [S.box((x*.17,.505,0), (.055,.012,.04), 'brass', r=.006, rot=(0,0,-x*.3)) for x in (-1,1)]; S.cap((-.21,.05,.05), (-.27,-.5,-.12), .014, 'tin')
def cross(S):
    T = A((0,.93,0)); H = T+A((0,.62,.035)); S.ell(tuple(H+A((0,.12,0))), (.2,.045,.2), 'white', paint=True)
    for s in (1, -1): S.ell((s*.31,1.33,.03), (.045,.12,.12), 'white', paint=True); S.box((s*.31,1.33,.03), (.028,.12,.01), "red", paint=True); S.box((s*.31,1.33,.03), (.01,.12,.028), "red", paint=True)
    [S.box((0,H[1]+.12,H[2]+.12), e, 'red', paint=True) for e in ((.035,.012,.05),(.012,.035,.05))]; S.box((0,1.17,-.31), (.14,.13,.04), 'white', paint=True); [S.box((0,1.17,-.31), e, 'red', paint=True) for e in ((.09,.028,.05),(.028,.09,.05))]
HB = 15; HLEGS = [((x*.14,1.12,.5),(x*.14,.62,.53),(x*.14,.21,.5)) for x in (1,-1)]+[((x*.15,1.12,-.58),(x*.15,.63,-.74),(x*.15,.21,-.68)) for x in (1,-1)]
SEAT = dict(pel=(0,1.76,-.08), feet=[((.37,.95,.12),-.1,(.6,.2,1)),((-.37,.95,.12),-.1,(-.6,.2,1))])
RBIND = dict(SEAT, lean=.05, hp=0, wp=(0,2.95,0), wd=(0,0,1), right=(A((.66,2.14,.08)), np.eye(3)), left=(A((-.66,2.14,.08)), np.eye(3)))
def cav(name, fac, sabre, sd):
    P = dict(PAL if fac == 'b' else RED); P['horse'] = (['#7d4c2b','#4a3024','#8f6a48'][sd%3],.5)
    S = Sculpt((-.8,-.03,-1.75), (.8,3.3,1.85), .0125); S.bone = HB; H = 'horse'; e, c = S.ell, S.cap
    e((0,1.24,-.02), (.29,.31,.62), H); e((0,1.28,.46), (.25,.31,.33), H, k=.12); e((0,1.31,-.53), (.285,.29,.36), H, k=.12); [e((x*.13,1.16,.56), (.13,.2,.17), H, k=.06) for x in (-1,1)]; [e((x*.16,1.22,-.58), (.14,.24,.24), H, k=.07) for x in (-1,1)]
    S.bone = HB+1; c((0,1.4,.58), (0,1.86,1.02), .19, H, r2=.115, k=.14); S.bone = HB+2; c((0,1.84,.98), (0,1.95,1.08), .12, H, r2=.11, k=.06); c((0,1.94,1.1), (0,1.7,1.46), .105, H, r2=.062, k=.05); e((0,1.82,1.16), (.066,.1,.11), H, k=.05); e((0,1.66,1.48), (.058,.052,.066), 'mane' , k=.04)
    for x in (-1, 1):
        e((x*.074,1.92,1.17), (.018,.022,.026), 'dark'); c((x*.06,1.965,1.16), (x*.075,1.955,1.2), .013, H, k=.01); c((x*.055,2.02,1.03), (x*.068,2.17,1.04), .032, H, r2=.008, k=.02); e((x*.036,1.68,1.525), (.013,.016,.012), 'dark')
        S.tube([(x*.075,2.0,1.06),(x*.084,1.86,1.14),(x*.072,1.71,1.36),(x*.06,1.7,1.42)], .011, 'leath'); S.tube([(x*.095,1.97,1.09),(x*.1,1.86,1.06)], .01, 'leath'); S.tube([(x*.066,1.68,1.42),(x*.16,1.6,.95),(x*.13,1.8,.5),(-.1,1.98,.3)], .009, 'leath'); S.tor((x*.07,1.685,1.42), .02, .006, 'brass', (1,0,0))
    S.tor((0,1.73,1.4), .077, .01, 'leath', (0,-.55,.83)); S.tor((0,1.93,1.13), .108, .01, 'leath', (0,-.5,.86))
    S.bone = HB+1
    for i, t in enumerate(np.linspace(0,1,15)): z, y = 1.03-.58*t, 2.06-.56*t; c((.0,y,z-.05), (.09,y-.13,z-.1-.03*(i%2)), .034, 'mane', r2=.012)
    S.bone = HB+2; c((0,2.07,1.07), (0,1.93,1.2), .03, 'mane', r2=.01)
    S.bone = HB+3; S.tube([(0,1.47,-.86),(0,1.5,-1.02),(.02,1.38,-1.22)], .055, 'mane', k=.03); [c((.02,1.4,-1.2), (.02+.07*np.sin(i*2),.95+.06*(i%3),-1.45+.045*i), .045, 'mane', r2=.01, k=.02) for i in range(6)]
    S.joints += [(HB, HB+1, (0,1.42,.6), unit(A((0,1,.9))), .22), (HB+1, HB+2, (0,1.84,1.0), unit(A((0,.6,.8))), .09), (HB, HB+3, (0,1.47,-.86), A((0,0,-1.)), .06)]; legs = [(*l, 0.) for l in HLEGS]
    for i, (a, b, d, p) in enumerate(legs):
        a, b, d = A(a), A(b), A(d); q = HB+4+i*3; S.joints += [(HB, q, a-A((0,.02,0)), A((0,-1,0)), .14), (q, q+1, b, A((0,-1,0)), .05), (q+1, q+2, d, A((0,-1,0)), .035)]; S.bone = q; c(a, b, .125 if i < 2 else .15, H, r2=.062, k=.08); e(b, (.056,.064,.06), H, k=.03); S.bone += 1; c(b, d, .046, H, r2=.036, k=.03); S.bone += 1; e(d, (.042,.044,.046), H, k=.02); q = d+euler(p)@A((0,-.13,.05)); m = 'sock' if (i+sd)%3 == 0 else H; c(d, q, .036, m, r2=.04, k=.015); g = euler(p)@A((0,-.075,.02)); S.cyl(q, q+g, .046, 'hoof', r2=.064, rd=.01); c(d, d+euler(p)@A((0,-.05,-.05)), .025, 'mane', r2=.01)
    S.bone = HB; S.box((0,1.5,-.12), (.3,.05,.34), 'blank', r=.04, disp=lambda x, y, z: np.maximum(0, np.abs(x)-.12)*0); [S.box((x*.285,1.32,-.12), (.02,.2,.33), 'blank', r=.018, rot=(0,0,x*.16), disp=fold(.006)) for x in (-1,1)]; [S.box((x*.302,1.14,-.12), (.012,.012,.33), 'brass', r=.006, rot=(0,0,x*.16)) for x in (-1,1)]
    e((0,1.59,-.08), (.17,.07,.27), 'leath'); c((-.09,1.67,.14), (.09,1.67,.14), .045, 'leath', k=.05); c((-.11,1.69,-.31), (.11,1.69,-.31), .045, 'leath', k=.05); c((-.26,1.64,-.46), (.26,1.64,-.46), .085, 'canv', disp=lambda x, y, z: .004*np.sin(np.arctan2(y-1.64,z+.46)*2+x*0)); [S.tor((x,1.64,-.46), .087, .009, 'leath', (1,0,0)) for x in (-.15,.15)]
    for x in (-1, 1): S.box((x*.33,1.32,-.5), (.055,.13,.13), 'leath', r=.03); S.box((x*.35,1.38,-.5), (.05,.075,.133), 'leath', r=.02); S.ell((x*.4,1.31,-.5), (.008,.016,.016), 'brass'); S.tor((x*.37,.93,.13), .06, .01, 'steel', (0,.1,1)); c((x*.33,1.45,.02), (x*.37,1.0,.12), .012, 'leath')
    S.tor((0,1.24,.1), .305, .016, 'leath', (0,0,1))
    trooper(S, fac, 'sabre' if sabre else 'rifle', sd, RBIND, sabre=sabre, gear=not sabre, coat=.75)
    S.bone = HB
    if sabre: S.cap((-.27,1.72,-.05), (-.36,1.2,-.72), .02, 'steel')
    S.bake(name, P, wash=(.04,.1), mud=.5, tris=(5200, 1200, 300), size=1024)
def wheel(S, x, y, z, r, w, m='green', spokes=0, sgn=1, bone=0):
    S.bone = bone
    S.cyl((x-w/2,y,z), (x+w/2,y,z), r, 'rub', rd=.03, hole=r*.68)
    for i in range(int(r*56)): a = i*6.283/int(r*56); S.box((x,y+np.cos(a)*r,z+np.sin(a)*r), (w*.42,.016,.018), 'rub', r=.006, rot=(a,0,0))
    if spokes:
        S.cyl((x-w*.3,y,z), (x+w*.3,y,z), r*.72, m, hole=r*.6)
        for i in range(spokes): a = i*6.283/spokes; S.cap((x,y,z), (x,y+np.cos(a)*r*.65,z+np.sin(a)*r*.65), .035, m, r2=.026, k=.02)
    else: S.cyl((x-w*.3,y,z), (x+w*.3,y,z), r*.7, m)
    S.cyl((x-w*.52,y,z), (x+w*.52,y,z), r*.28, m, rd=.02); [S.ell((x+sgn*w*(.52 if not spokes else .5),y+np.cos(a)*r*.18,z+np.sin(a)*r*.18), (.018,)*3, 'steel') for a in np.arange(6)*1.047]; S.bone = 0
def rivets(S, a, b, n, m='camo', r=.017):
    for t in np.linspace(0, 1, n): S.ell(A(a)+(A(b)-A(a))*t, (r,)*3, m)
def turret(S, C, R2):
    S.bone = 1
    with S.at((0,1.52,.12), 0, 0):
        if R2: S.ext([(-.85,.06),(.72,.06),(.62,.6),(-.35,.66),(-.85,.56)], -.62, .62, C, r=.05); [rivets(S, (s*.625,.12,-.75), (s*.625,.12,.6), 8) for s in (1,-1)]
        else: S.cyl((0,-.02,0), (0,.3,0), .84, C, r2=.8, rd=.05); S.cyl((0,.28,0), (0,.62,0), .8, C, r2=.6, rd=.12, k=.06); S.box((0,.3,-.7), (.42,.2,.28), C, r=.09, k=.06); [S.ell((np.sin(a)*.835,.1,np.cos(a)*.835), (.018,)*3, C) for a in np.arange(26)*.2417]
        S.cyl((0,.6,-.18), (0,.82,-.18), .34, C, r2=.31, rd=.03); S.cyl((0,.81,-.18), (0,.85,-.18), .27, C, rd=.015); S.cap((-.1,.86,-.18), (.1,.86,-.18), .015, 'steel'); [S.box((np.sin(a)*.34,.72,-.18+np.cos(a)*.34), (.075,.022,.02), 'dark', r=.006, rot=(0,a,0)) for a in np.arange(6)*1.047]; S.box((0,.83,-.5), (.1,.03,.05), 'steel', r=.01)
        S.cyl((-.32,.32,.72), (.32,.32,.72), .24, C, rd=.03, k=.03); S.box((0,.32,.86), (.2,.17,.1), C, r=.05, k=.03); S.cyl((0,.33,.9), (0,.345,1.35), .105, C, rd=.02); S.cyl((0,.345,1.3), (0,.37,2.35), .066, C, r2=.055); S.cyl((0,.37,2.3), (0,.375,2.52), .085, 'steel', rd=.02); S.cyl((0,.37,2.42), (0,.375,2.6), .04, 'dark', sub=True); [S.tor((0,.373,z), .085, .01, 'steel', (0,0,1)) for z in (2.36,2.44)]; S.cyl((.27,.32,.85), (.27,.33,1.3), .03, 'steel')
        for s in (1, -1): S.box((s*.8,.33,.12), (.02,.05,.12), C, r=.01, rot=(0,0,s*.15)); S.box((s*.82,.33,.12), (.01,.01,.08), 'dark', r=.004); S.tube([(s*.72,.42,-.45),(s*.8,.42,-.4),(s*.8,.42,-.15),(s*.73,.42,-.1)], .014, 'steel')
        with S.at((0,.36,-1.02)): S.cyl((-.36,0,0), (.36,0,0), .11, 'tarp', disp=fold(.008)); [S.tor((x,0,0), .115, .012, 'leath', (1,0,0)) for x in (-.2,.2)]
        for r, q in ((.21,'white'),(.17,'mark')):
            for s in (1,-1): S.cyl((s*.4,.36,-.32), (s*.95,.36,-.32), r, q, paint=True)
        S.cyl((0,.8,-.18), (0,.9,-.18), .28, 'mark', paint=True)
def deck(S):
    """Pont porté, replié sur le châssis (os 1, masqué une fois posé)."""
    S.bone = 0; S.box((0,1.62,.2), (.5,.12,.9), 'camo', r=.03); [S.cap((x*.6,1.5,1.3), (x*.6,2.0,1.9), .07, 'steel') for x in (-1,1)]; [S.cyl((x*.35,1.7,-.6), (x*.35,1.95,.4), .07, 'steel') for x in (-1,1)]; S.bone = 1
    for l in range(2):
        y = 2.02+l*.42
        for x in (-1, 1):
            S.box((x*.85,y,0), (.36,.035,2.65), 'plank', r=.012); [S.box((x*.85,y+.045,z), (.35,.015,.05), 'wood', r=.006) for z in np.arange(-2.5,2.6,.25)]
            for q in (-.33,.33): S.box((x*.85+q,y-.12,0), (.03,.035,2.6), 'green', r=.01); S.box((x*.85+q,y-.03,0), (.04,.03,2.62), 'green', r=.01); [S.cap((x*.85+q,y-.12,z), (x*.85+q,y-.03,z+.2), .016, 'green') for z in np.arange(-2.5,2.4,.4)]
        [S.cyl((-1.2,y-.07,z), (1.2,y-.07,z), .035, 'steel') for z in (-2.2,-.8,.8,2.2)]
def tracks(S, C, loop, pod, X0, n, zs, ends, tops, hw=.235, rr=.2):
    """Train chenillé : maillons le long de `loop`, caisson, galets (os 2..), barbotins."""
    pts = A(loop); seg = np.roll(pts, -1, 0)-pts; L = np.linalg.norm(seg, axis=1); cum = np.r_[0, np.cumsum(L)]; q0 = hw/.235; yr = min(p[1] for p in loop)+rr+.03
    for s in (1, -1):
        X = s*X0
        for a, b in zip(pts, np.roll(pts, -1, 0)): S.cap((X,*a[::-1]), (X,*b[::-1]), .03, 'track'); m = (a+b)/2; S.box((X,m[1],m[0]), (hw,.03,np.linalg.norm(b-a)/2+.012), 'track', r=.02, rot=(-np.arctan2((b-a)[1], (b-a)[0]),0,0))
        for i in range(n):  # patins : nervures en relief sur une bande continue, robustes à la décimation
            d = i/n*cum[-1]; j = min(np.searchsorted(cum, d, 'right')-1, len(L)-1); u = seg[j]/L[j]; p = pts[j]+u*(d-cum[j]); an = np.arctan2(-u[1], u[0])
            with S.at((X,p[1],p[0]), an): S.box((0,-.03,0), (hw+.012,.034,.036), 'track', r=.012)
        S.ext(pod, *sorted((s*(X0-.22*q0),s*(X0+.04))), C)
        for i, z in enumerate(zs):
            S.bone = 2+i; S.cyl((X-.15*q0,yr,z), (X+.15*q0,yr,z), rr, 'rub', rd=.02); S.cyl((X-.165*q0,yr,z), (X+.165*q0,yr,z), rr*.75, C, rd=.015); S.cyl((X-.19*q0,yr,z), (X+.19*q0,yr,z), .055, 'steel'); [S.ell((X+s*.165*q0,yr+np.cos(a)*rr*.5,z+np.sin(a)*rr*.5), (.013,)*3, 'steel') for a in np.arange(6)*1.047]
            S.bone = 0
            if i < len(zs)-1 and i%2 == 0: m = (zs[i+1]+z)/2; S.box((X+s*.12*q0,yr+.21,m), (.025,.03,.3), C, r=.02); [S.box((X+s*.12*q0,yr+.21+.045*q,m), (.02,.014,.24-.05*q), 'steel', r=.008) for q in (1,2,3)]
        for e, (z, y, r) in enumerate(ends):
            S.bone = 2+len(zs)+e; S.cyl((X-.1,y,z), (X+.1,y,z), r, C, hole=0); [S.box((X,y+np.cos(a)*r,z+np.sin(a)*r), (.03,.04,.022), 'steel', r=.008, rot=(a,0,0)) for a in np.arange(14)*.4488]; [S.cyl((X+s*.05,y+np.cos(a)*r*.6,z+np.sin(a)*r*.6), (X+s*.2,y+np.cos(a)*r*.6,z+np.sin(a)*r*.6), .045, None, sub=True) for a in np.arange(6)*1.047]; S.cyl((X-.16*q0,y,z), (X+.16*q0,y,z), .09, 'steel'); S.bone = 0
        [S.cyl((X-.13,ends[0][1]+.2,z), (X+.13,ends[0][1]+.2,z), .07, C) for z in tops]
def tank(name, fac, bridge=False):
    S = Sculpt((-1.5,-.03,-2.75), (1.5,2.75,2.95), .0145); C = 'camo'; R2 = fac == 'r'
    tracks(S, C, [(-2.05,.62),(-1.65,.06),(1.45,.06),(2.2,.62),(2.12,1.02),(1.8,1.14),(-1.75,1.1),(-2.08,.92)], [(-1.75,.56),(-1.5,.42),(1.5,.42),(1.9,.66),(1.75,.95),(-1.7,.95)], 1.02, 44, [-1.45+i*.48 for i in range(7)], ((1.93,.76,.27),(-1.78,.72,.28)), (-.9,0,.9))
    for s in (1, -1):
        S.box((s*1.04,1.21,-.05), (.29,.03,1.9), C, r=.01); S.box((s*1.04,1.12,2.0), (.29,.03,.24), C, r=.01, rot=(.6,0,0)); S.box((s*1.04,1.13,-2.05), (.29,.03,.2), C, r=.01, rot=(-.6,0,0)); S.box((s*1.325,1.17,-.05), (.012,.05,1.88), C, r=.008); rivets(S, (s*1.34,1.17,-1.8), (s*1.34,1.17,1.7), 15)
    S.ext([(-1.95,.55),(-1.7,.36),(1.6,.36),(2.05,.68),(1.85,.95),(.95,1.4),(.85,1.55),(-.95,1.55),(-1.95,1.28)], -.8, .8, C, r=.03)
    S.box((0,1.17,1.5), (.5,.3,.03), C, r=.02, rot=(-1.1,0,0)); rivets(S, (-.72,1.02,1.79), (.72,1.02,1.79), 9); rivets(S, (-.72,1.36,1.1), (.72,1.36,1.1), 9); [rivets(S, (s*.81,1.5,-.9), (s*.81,1.5,.8), 11) for s in (1,-1)]; [rivets(S, (s*.81,1.26,-1.85), (s*.81,1.26,1.1), 16) for s in (1,-1)]
    with S.at((.42,1.24,1.36), -.62): S.box((0,0,.02), (.2,.13,.06), C, r=.03); S.box((0,.03,.08), (.13,.012,.02), 'dark', r=.004); S.cyl((-.15,.13,.02), (.15,.13,.02), .025, 'steel')
    with S.at((-.42,1.24,1.4)): S.ell((0,0,0), (.16,.16,.16), C, k=.03); S.cyl((0,0,.1), (0,.02,.52), .034, 'steel'); S.tor((0,.01,.17), .05, .014, 'steel', (0,0,1))
    with S.at((0,1.42,-1.45), -.24): S.box((0,0,0), (.62,.05,.44), C, r=.02); [S.box((0,.05,-.36+i*.09), (.5,.014,.022), 'dark' if i%2 else 'steel', r=.006, rot=(.5,0,0)) for i in range(9)]; [S.box((x,.05,0), (.03,.03,.42), C, r=.01) for x in (-.55,0,.55)]
    S.cyl((.92,1.36,-1.75), (.92,1.36,-.65), .11, 'rust'); S.tube([(.92,1.36,-1.7),(.92,1.36,-1.95),(.92,1.5,-2.12)], .045, 'rust'); S.tube([(.92,1.36,-.7),(.92,1.38,-.5),(.7,1.4,-.45)], .04, 'rust'); [S.tor((.92,1.36,z), .115, .012, 'steel', (0,0,1)) for z in (-1.5,-.9)]
    S.box((-1.05,1.33,-1.2), (.2,.12,.42), C, r=.02); S.box((-1.05,1.45,-1.2), (.21,.014,.43), C, r=.008); [S.box((-.845,1.4,z), (.012,.03,.03), 'steel', r=.005) for z in (-1.45,-.95)]
    S.cap((-1.08,1.27,-.5), (-1.08,1.27,.75), .022, 'wood'); S.box((-1.08,1.27,.88), (.1,.012,.14), 'steel', r=.008); S.cap((-1.2,1.27,-.3), (-1.2,1.27,.6), .02, 'wood'); S.box((-1.2,1.27,.62), (.09,.02,.035), 'steel', r=.01); S.cyl((1.05,1.28,.55), (1.05,1.28,1.05), .075, 'tarp'); [S.tor((1.05,1.28,z), .078, .012, 'leath', (0,0,1)) for z in (.65,.95)]; S.box((1.05,1.32,.05), (.17,.1,.24), 'wood', r=.012); [S.box((1.05,1.32,z), (.175,.105,.018), 'steel', r=.006) for z in (-.1,.2)]
    S.tube([(-.6,1.0,1.93),(-.45,.84,2.02),(0,.78,2.05),(.45,.84,2.02),(.6,1.0,1.93)], .022, 'rope'); [S.tor((x,.62,2.06), .07, .022, 'steel', (1,0,0)) for x in (-.55,.55)]; S.cyl((.95,1.38,1.62), (.95,1.38,1.8), .1, 'green', rd=.02); S.cyl((.95,1.38,1.79), (.95,1.38,1.812), .082, 'lamp'); S.cap((.95,1.22,1.7), (.95,1.3,1.7), .02, 'steel')
    if bridge: deck(S)
    else: turret(S, C, R2)
    S.bake(name, PAL if fac == 'b' else RED, wash=(.05,.12), mud=1.0, chips=1, tris=(14000, 2600, 520), size=2048)
def truck(name):
    S = Sculpt((-1.2,-.03,-2.95), (1.2,2.95,2.95), .0165); G = 'green'
    [S.box((x*.4,.72,-.1), (.05,.09,2.5), 'dark', r=.02) for x in (-1,1)]
    for x in (-1, 1):
        wheel(S, x*.86, .5, 1.75, .5, .2, spokes=10, sgn=x, bone=2); [wheel(S, x*.86, .5, z, .5, .3, spokes=10, sgn=x, bone=3+i) for i, z in enumerate((-.95,-2.05))]
        [S.box((x*.62,.68+.03*i,1.75), (.035,.014,.5-.09*i), 'steel', r=.01) for i in range(4)]; th = np.linspace(-.15,2.3,11); S.tube([(x*.88,.52+.64*np.sin(a),1.75+.64*np.cos(a)) for a in th], .03, G)
        for a in th: S.box((x*.88,.52+.64*np.sin(a),1.75+.64*np.cos(a)), (.2,.02,.1), G, r=.014, rot=(np.pi/2-a,0,0))
        S.box((x*.88,.6,.55), (.2,.025,.62), 'wood', r=.012); S.cyl((x*.55,1.32,2.42), (x*.55,1.32,2.62), .13, 'brass', rd=.02); S.cyl((x*.55,1.32,2.61), (x*.55,1.32,2.635), .105, 'lamp'); S.cap((x*.55,1.0,2.45), (x*.55,1.25,2.5), .025, 'steel')
    S.cyl((-.8,.5,1.75), (.8,.5,1.75), .05, 'steel'); [S.cyl((-.8,.5,z), (.8,.5,z), .07, 'steel') for z in (-.95,-2.05)]; S.ell((0,.5,-.95), (.2,.2,.2), 'steel')
    S.ext([(1.0,.8),(2.35,.8),(2.35,1.45),(2.2,1.53),(1.0,1.62)], -.46, .46, G, r=.06); [S.box((s*.465,1.12,1.25+i*.12), (.008,.2,.022), 'dark', r=.004, rot=(0,0,0)) for s in (1,-1) for i in range(8)]; S.cap((0,1.54,2.3), (0,1.63,1.0), .012, 'brass'); [S.tube([(s*.47,1.42,1.1),(s*.47,1.42,2.25)], .012, 'steel') for s in (1,-1)]
    S.box((0,1.12,2.42), (.4,.36,.06), 'brass', r=.05); S.box((0,1.1,2.47), (.33,.28,.03), 'dark', r=.01); [S.box((x,1.1,2.5), (.008,.28,.008), 'steel', r=.004) for x in np.linspace(-.3,.3,15)]; S.cyl((0,1.46,2.42), (0,1.56,2.42), .05, 'brass'); S.box((0,.72,2.68), (.85,.07,.03), G, r=.02); S.tube([(0,.68,2.55),(0,.6,2.75),(.12,.6,2.75)], .018, 'steel')
    S.box((0,1.3,.98), (.78,.52,.04), G, r=.02); S.box((0,.95,.45), (.78,.12,.55), G, r=.03); S.box((0,1.2,.1), (.72,.14,.22), 'leath', r=.06); S.box((0,1.5,-.12), (.72,.3,.08), 'leath', r=.06); [S.box((x*.77,1.2,.72), (.025,.3,.24), G, r=.015) for x in (-1,1)]; [S.cap((x*.75,1.8,.95), (x*.75,2.32,.85), .024, G) for x in (-1,1)]; [S.cap((x*.75,1.3,-.2), (x*.75,2.3,-.2), .024, 'wood') for x in (-1,1)]; S.tor((.38,1.62,.55), .19, .017, 'wood', (0,.6,-.8)); S.cap((.38,1.55,.6), (.38,1.2,.9), .02, 'steel'); S.cap((-.75,1.83,.95), (.75,1.83,.95), .02, G); S.box((0,2.36,.4), (.86,.035,.78), 'tarp', r=.03, disp=fold(.012,1,.25)); S.box((0,2.24,1.17), (.86,.07,.015), 'tarp', r=.01, disp=fold(.01,.3,.12))
    S.box((0,1.0,-1.35), (.95,.05,1.42), 'wood', r=.01); [S.box((0,.88,z), (.85,.06,.05), 'wood', r=.01) for z in (-2.4,-1.7,-1.0,-.3)]
    for x in (-1, 1): 
        for i in range(3): S.box((x*.95,1.13+i*.17,-1.35), (.022,.078,1.42), 'wood', r=.01, disp=lambda a, y, z: .003*noise(a, y*4, z*.3, .1))
        [S.box((x*.98,1.28,z), (.016,.26,.035), 'steel', r=.006) for z in (-2.6,-1.8,-.95,-.1)]
    [S.box((0,1.13+i*.17,-2.77), (.95,.078,.022), 'wood', r=.01) for i in range(3)]
    bows = np.linspace(-2.72,.02,5); arc = lambda t, g=1: (np.cos(t)*.98*g, 1.62+np.sin(t)*1.02*g)
    def tarp(x, y, z):
        sag = .05*np.sin((z-bows[0])/(bows[1]-bows[0])*np.pi)**2; yy = np.maximum(y-1.62, 0); r = np.sqrt((x/.98)**2+(yy/1.02)**2)*.98; d = np.abs(r-.98+sag+.012*noise(x, y, z*.4, .22))-.022
        return np.maximum(np.maximum(d, np.abs(z+1.35)-1.4), 1.42-y)
    S.put(tarp, (-1.02,1.4,-2.78), (1.02,2.7,.08), 'tarp'); [S.tube([(arc(t,1.0)[0],arc(t,1.0)[1],z) for t in np.linspace(0,np.pi,17)], .026, 'tarp', k=.03) for z in bows]; [S.tube([(x*1.0,1.46,z),(x*1.0,1.3,z+.05)], .012, 'rope') for x in (-1,1) for z in np.linspace(-2.6,-.1,9)]
    [S.box((x,1.27,z), (.3,.21,.26), 'canv', r=.02) for x, z in ((-.5,-2.4),(.35,-2.3))]
    [S.box((s*.8,1.2,.72), (.05,.2,.16), 'mark', r=.01, paint=True) for s in (1,-1)]; S.box((0,2.6,-1.35), (.35,.2,.35), 'mark', paint=True)
    S.bake(name, PAL, wash=(.05,.12), mud=.95, chips=1, tris=(9000, 2000, 450), size=2048)
def acar(name):
    S = Sculpt((-1.2,-.03,-2.4), (1.2,2.75,2.5), .0155); C = 'camo'
    for x in (-1, 1):
        wheel(S, x*.86, .5, 1.45, .5, .24, m=C, sgn=x, bone=2); wheel(S, x*.86, .5, -1.3, .5, .3, m=C, sgn=x, bone=3); [S.box((x*.6,.62+.03*i,z), (.035,.014,.45-.08*i), 'steel', r=.01) for i in range(4) for z in (1.45,-1.3)]
        for z0 in (1.45, -1.3):
            for a in np.linspace(.15,2.9,14): S.box((x*.88,.52+.63*np.sin(a),z0+.63*np.cos(a)), (.2,.018,.085), C, r=.012, rot=(np.pi/2-a,0,0))
        S.box((x*.88,.62,.08), (.18,.022,.6), 'steel', r=.01); S.box((x*.88,.76,.1), (.14,.12,.3), C, r=.02); S.cyl((x*.6,1.14,2.02), (x*.6,1.14,2.2), .11, C, rd=.02); S.cyl((x*.6,1.14,2.19), (x*.6,1.14,2.21), .09, 'lamp')
    S.box((0,.62,0), (.4,.08,2.0), 'dark', r=.02); S.cyl((-.8,.5,1.45), (.8,.5,1.45), .05, 'steel'); S.cyl((-.8,.5,-1.3), (.8,.5,-1.3), .06, 'steel')
    S.ext([(.7,.62),(2.05,.62),(2.12,.95),(1.95,1.2),(.7,1.36)], -.5, .5, C, r=.03); S.ext([(-2.0,.8),(-1.8,.62),(.95,.62),(.95,1.36),(.72,1.72),(-1.35,1.72),(-2.0,1.35)], -.76, .76, C, r=.035)
    [S.box((0,.72+.09*i,2.1-.01*i), (.38,.016,.05), 'steel', r=.008, rot=(.5,0,0)) for i in range(5)]; [S.box((s*.51,.95,1.05+i*.13), (.012,.14,.025), 'dark', r=.005) for s in (1,-1) for i in range(7)]; S.cap((0,1.22,1.95), (0,1.37,.8), .013, 'steel')
    with S.at((0,1.55,.86), -.56): [S.box((x*.34,0,.0), (.24,.12,.03), C, r=.015) for x in (-1,1)]; [S.box((x*.34,0,.035), (.15,.014,.012), 'dark', r=.004) for x in (-1,1)]; [S.cyl((x*.34-.1,.12,.02), (x*.34+.1,.12,.02), .02, 'steel') for x in (-1,1)]
    for s in (1, -1):
        rivets(S, (s*.77,.72,-1.7), (s*.77,.72,.85), 15); rivets(S, (s*.77,1.64,-1.25), (s*.77,1.64,.65), 12); rivets(S, (s*.51,1.18,.8), (s*.51,1.05,2.0), 8); S.box((s*.77,1.15,-.1), (.018,.42,.33), C, r=.012); S.cap((s*.8,1.1,.1), (s*.8,1.1,.2), .014, 'steel'); [S.box((s*.79,y,-.42), (.02,.05,.03), 'steel', r=.008) for y in (.9,1.4)]; S.box((s*.79,1.42,-.1), (.012,.016,.1), 'dark', r=.004); S.box((s*.77,1.42,-.95), (.02,.06,.13), C, r=.01); S.box((s*.785,1.42,-.95), (.01,.012,.08), 'dark', r=.003)
    S.cyl((.5,.95,-2.05), (.5,.95,-1.98), .3, 'rub', rd=.02); S.cyl((-.2,1.05,-2.18), (-.2,1.05,-1.98), .42, 'rub', rd=.05); S.cyl((-.2,1.05,-2.2), (-.2,1.05,-1.98), .27, C); S.cap((-.95,1.05,-.65), (-.95,1.05,.65), .02, 'wood')
    S.bone = 1
    with S.at((0,1.7,-.32)):
        S.cyl((0,0,0), (0,.5,0), .62, C, r2=.55, rd=.03); S.ell((0,.49,0), (.54,.13,.54), C, k=.03); S.cyl((0,.58,-.05), (0,.66,-.05), .24, C, rd=.02); [S.ell((np.sin(a)*.62,.06,np.cos(a)*.62), (.016,)*3, C) for a in np.arange(20)*.314]; S.box((0,.28,.56), (.24,.16,.05), C, r=.03)
        for x in (-.1, .1): S.cyl((x,.28,.55), (x,.29,1.02), .042, 'steel'); [S.tor((x,.285,z), .043, .006, 'dark', (0,0,1)) for z in np.arange(.68,1.0,.06)]; S.cyl((x,.29,1.0), (x,.29,1.16), .02, 'steel')
        for r, q in ((.16,'white'),(.13,'mark')): [S.cyl((s*.3,.3,-.12), (s*.75,.3,-.12), r, q, paint=True) for s in (1,-1)]
        S.cyl((0,.6,-.05), (0,.72,-.05), .2, 'mark', paint=True)
    S.bake(name, PAL, wash=(.045,.11), mud=.9, chips=1, tris=(8000, 2000, 450), size=2048)
FOOT = {'sabre':('sabre',), 'rifle':('rifle',), 'smg':('smg',), 'lmg':('lmg',), 'sniper':('sniper',ghillie,'hood',None,False), 'grenadier':('nade',satchel), 'sapper':('rifle',spade), 'flamer':('flame',tanks,None,None,False), 'officer':('smg',staff,'cap',None,False), 'medic':('case',None,None,cross), 'crew':(None,None,None,None,False)}
JOBS = {'bridger_b':(tank,'b',True), 'bridger_r':(tank,'r',True), 'tank_b':(tank,'b'), 'tank_r':(tank,'r'), 'truck':(truck,), 'acar':(acar,)}
for f in 'br':
    JOBS[f'cav_sabre_{f}'], JOBS[f'cav_rifle_{f}'] = (cav,f,True,0 if f == 'b' else 1), (cav,f,False,2 if f == 'b' else 0)
    for i, (n, (w, *o)) in enumerate(FOOT.items()): JOBS[f'{n}_{f}'] = (man, f, w, i, *o)
