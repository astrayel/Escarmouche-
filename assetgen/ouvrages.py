"""Ouvrages déclinés par matériau : cheminées d'usine, châteaux d'eau (fût et tête séparés), moulins, roues à eau."""
from world import *; from decor import W
def fin(S, name, tris=(3200, 700), size=1024, **k): S.bake(name, W, wash=(.08,.3), post=scorch(None), zen=.12, tris=tris, size=size, **k)
ronde = lambda n, r=0.: [(np.sin(a), np.cos(a), a) for a in np.arange(n)*2*np.pi/n+r]
def echelle(S, x, y0, y1, r0, r1, m='iron'):
    """Échelle verticale sur la face avant, entre les rayons r0 (bas) et r1 (haut)."""
    z = lambda y: r0+(r1-r0)*(y-y0)/(y1-y0); [S.cap((x+s*.2,y0,z(y0)), (x+s*.2,y1,z(y1)), .025, m) for s in (1,-1)]; [S.cap((x-.2,y,z(y)), (x+.2,y,z(y)), .018, m) for y in np.arange(y0+.4, y1, .45)]
def baie(S, a, y, r, w=.36, h=.48, porte=False):
    """Fenêtre ou porte à encadrement de pierre dans une paroi ronde de rayon `r`."""
    with S.at((np.sin(a)*r,y,np.cos(a)*r), 0, a):
        if porte: S.box((0,1.0,-.02), (.5,1.0,.14), 'plank', r=.02, disp=lambda x, y, z: .014*(np.abs((x*6) % 1-.5) > .44)); S.box((0,2.1,.0), (.65,.12,.18), 'stone2', r=.03); [S.box((s*.58,1.0,.0), (.09,1.0,.16), 'stone2', r=.03) for s in (1,-1)]; return
        S.box((0,h,-.04), (w,h,.13), 'dark', r=.02); S.box((0,h,.04), (.03,h,.03), 'frame', r=.01); S.box((0,h,.04), (w,.03,.03), 'frame', r=.01); [S.box((0,v,.04), (w+.1,e,.14), 'stone2', r=.02) for v, e in ((-.02,.05),(2*h+.09,.08))]; [S.box((s*(w+.05),h,.02), (.06,h,.12), 'stone2', r=.02) for s in (1,-1)]
def cheminee(name, fam):
    S = Sculpt((-1.3,-.4,-1.3), (1.3,17.3,1.3), .036); m, d = paroi(fam)
    if fam == 'iron':
        S.box((0,.6,0), (1.05,.9,1.05), 'conc', r=.03); S.cyl((0,1.4,0), (0,16.8,0), .5, m, rd=.01, disp=d); [S.tor((0,y,0), .51, .045, 'iron') for y in np.arange(2.,17,2.3)]; S.cyl((0,15.6,0), (0,17.,0), .42, 'dark', sub=True); S.tor((0,12.4,0), .56, .06, 'iron'); [S.cap((x*.5,12.4,z*.5), (x*1.12,1.4,z*1.12), .036, 'steel') for x, z, _ in ronde(4, .785)]; echelle(S, 0, 1.6, 16.2, .58, .58)
    else:
        S.box((0,.9,0), (1.05,1.2,1.05), m, r=.03, disp=d); S.box((0,2.12,0), (1.13,.09,1.13), 'stone2', r=.03); S.cyl((0,2.1,0), (0,16.6,0), .86, m, r2=.56, rd=.02, disp=d); [S.cyl((0,y,0), (0,y+.22,0), r, 'conc2', rd=.03) for y, r in ((15.4,.7),(16.45,.72))]; [S.tor((0,y,0), .88-.0207*(y-2.1), .03, 'iron') for y in np.arange(4,15.,2.)]; S.cyl((0,15.5,0), (0,17,0), .42, 'dark', sub=True); [S.cap((.92-.0207*y,y,0), (.92-.0207*(y+.3),y,0), .02, 'iron') for y in np.arange(2.4,16,.4)]
    fin(S, name, (2600, 500))

# ---------------------------------------------------------------- châteaux d'eau : fût de 0 à 7,4 m, rayon 1,5 en haut ; tête posée dessus
def fut(name, fam):
    S = Sculpt((-2.4,-.3,-2.4), (2.4,7.7,2.4), .036); m, d = paroi(fam)
    if fam in ('iron','wood'):
        e, t = (.1,.05) if fam == 'iron' else (.15,.075); P = lambda a, h: A((np.sin(a)*(2-.65*h),7.4*h,np.cos(a)*(2-.65*h)))
        for _, _, a in ronde(4, .7854): b = a+1.5708; S.cap(P(a, 0), P(a, 1), e, m); S.box(tuple(P(a, 0)), (.3,.2,.3), 'conc', r=.03); [(S.cap(P(a, h), P(b, h+.33), t, m), S.cap(P(a, h+.33), P(b, h), t, m), S.cap(P(a, h+.33), P(b, h+.33), t, m)) for h in (0,.33,.66)]
        S.cyl((0,0,0), (0,7.5,0), .16, 'iron'); echelle(S, 0, 0, 7.4, 2.2, 2.0); S.cyl((0,7.3,0), (0,7.5,0), 1.6, m, rd=.02)
    elif fam == 'conc':
        [S.cap((x*1.72,-.1,z*1.72), (x*1.5,7.4,z*1.5), .19, m, disp=d) for x, z, _ in ronde(8, .39)]; [S.tor((0,y,0), 1.72-.03*y, .17, m) for y in (.1,2.5,4.95,7.3)]; S.cyl((0,-.1,0), (0,7.4,0), .55, m, rd=.02, disp=d); S.cyl((0,7.25,0), (0,7.5,0), 1.6, m, rd=.03); baie(S, 0, 0, .55, porte=True)
    else:
        S.cyl((0,-.3,0), (0,7.45,0), 1.95, m, r2=1.5, rd=.03, disp=d); S.cyl((0,-.3,0), (0,.45,0), 2.06, 'stone', rd=.05, disp=lambda x, y, z: .02*noise(x, y, z, .25)); [S.cyl((0,y,0), (0,y+.16,0), r, 'stone2', rd=.03) for y, r in ((3.5,1.8),(7.0,1.62))]; baie(S, 0, .1, 1.9, porte=True)
        for y, k in ((4.6,0.),(2.9,2.1),(5.7,3.6),(1.6,4.6)): baie(S, k, y, 1.93-.058*y, .24, .4)
    fin(S, name)
oct_ = lambda x, z, r: np.maximum(np.maximum(np.abs(x), np.abs(z)), (np.abs(x)+np.abs(z))*.7071)-r
def tete(name, style):
    """0 cuve de bois, 1 cuve d'acier à fond bombé, 2 Wasserturm, 3 coupole de béton, 4 tour crénelée, 5 gare russe."""
    S = Sculpt((-2.7,-.35,-2.7), (2.7,5.9,2.7), .036); m, d = paroi('plaster')
    if style == 0:
        S.cyl((0,0,0), (0,.2,0), 2.05, 'plank', rd=.02); S.cyl((0,.15,0), (0,3.0,0), 1.85, 'plank', rd=.04, disp=lambda x, y, z: .025*(np.abs((np.arctan2(x, z)*5.1) % 1-.5) > .44)); [S.tor((0,y,0), 1.87, .04, 'iron') for y in (.5,1.2,2.,2.8)]; S.cyl((0,2.95,0), (0,4.4,0), 2.1, 'zinc', r2=.1, disp=lambda x, y, z: .02*(np.abs((np.arctan2(x, z)*3.2) % 1-.5) > .46)); S.ell((0,4.45,0), (.14,)*3, 'zinc')
    elif style == 1:
        rivet = lambda x, y, z: .02*(np.abs((y/.8) % 1-.5) > .465)+.016*(np.abs((np.arctan2(x, z)*1.6) % 1-.5) > .475); S.cyl((0,-.1,0), (0,.18,0), 1.62, 'stone2', rd=.03); S.ell((0,1.1,0), (2.02,1.0,2.02), 'zinc'); S.cyl((0,1.1,0), (0,3.4,0), 2.04, 'zinc', rd=.02, disp=rivet); S.cyl((0,1.02,0), (0,1.12,0), 2.45, 'iron', rd=.02); S.tor((0,1.95,0), 2.4, .03, 'iron'); S.tor((0,1.55,0), 2.4, .02, 'iron'); [S.cap((x*2.4,1.1,z*2.4), (x*2.4,1.95,z*2.4), .028, 'iron') for x, z, _ in ronde(16)]; [S.cap((x*1.6,.2,z*1.6), (x*2.3,1.03,z*2.3), .05, 'iron') for x, z, _ in ronde(8)]
        S.cyl((0,3.38,0), (0,4.2,0), 2.16, 'zinc', r2=.4, disp=lambda x, y, z: .02*(np.abs((np.arctan2(x, z)*3.2) % 1-.5) > .46)); S.cyl((0,4.15,0), (0,4.55,0), .3, 'iron'); S.cyl((0,4.5,0), (0,4.8,0), .42, 'zinc', r2=.05)
    elif style == 2:
        S.cyl((0,-.1,0), (0,.75,0), 1.5, m, r2=2.12, rd=.03, disp=d); S.cyl((0,.7,0), (0,3.05,0), 2.1, m, rd=.03, disp=d); [S.cyl((0,y,0), (0,y+.17,0), r, 'stone2', rd=.03) for y, r in ((.66,2.24),(2.9,2.26))]
        for x, z, a in ronde(8): baie(S, a, 1.25, 2.08, .26, .5); S.box((np.sin(a+.393)*2.12,1.85,np.cos(a+.393)*2.12), (.13,1.1,.1), 'stone2', r=.02, rot=(0,a+.393,0))
        S.cyl((0,3.0,0), (0,4.7,0), 2.5, 'slate', r2=.42, disp=lambda x, y, z: groove(np.arctan2(x, z)*1.9, y, .24, .22, .03, .03)); S.cyl((0,4.6,0), (0,5.1,0), .38, 'frame', rd=.02); [S.box((x*.37,4.85,z*.37), (.09,.17,.05), 'dark', rot=(0,a,0)) for x, z, a in ronde(6)]; S.cyl((0,5.05,0), (0,5.6,0), .52, 'slate2', r2=.04); S.cap((0,5.5,0), (0,5.85,0), .02, 'iron')
    elif style == 3:
        S.cyl((0,-.1,0), (0,1.0,0), 1.55, m, r2=2.2, rd=.04, disp=d); S.cyl((0,.95,0), (0,3.3,0), 2.16, m, rd=.03, disp=d); [S.box((x*2.2,2.1,z*2.2), (.07,1.15,.09), m, r=.02, rot=(0,a,0)) for x, z, a in ronde(20)]; [S.cyl((0,y,0), (0,y+.18,0), r, m, rd=.03) for y, r in ((.9,2.34),(3.2,2.42))]; S.ell((0,3.35,0), (2.1,.75,2.1), m); S.cyl((0,4.0,0), (0,4.45,0), .45, m, rd=.02); [S.box((x*.45,4.25,z*.45), (.12,.12,.04), 'dark', rot=(0,a,0)) for x, z, a in ronde(6)]; S.ell((0,4.45,0), (.56,.2,.56), 'zinc')
    elif style == 4:
        S.cyl((0,-.1,0), (0,.4,0), 1.55, m, r2=1.75, rd=.03, disp=d); [S.box((x*1.86,.55,z*1.86), (.13,.38,.2), 'stone2', r=.04, rot=(0,a,0)) for x, z, a in ronde(16)]; S.cyl((0,.8,0), (0,3.3,0), 2.12, m, rd=.03, disp=d); S.cyl((0,3.1,0), (0,3.4,0), 1.8, None, sub=True); [S.cyl((0,y,0), (0,y+.15,0), 2.22, 'stone2', rd=.03) for y in (.75,2.85)]; S.cyl((0,2.6,0), (0,3.05,0), 1.85, 'conc2')
        for x, z, a in ronde(12): S.box((x*1.98,3.55,z*1.98), (.29,.36,.15), m, r=.02, rot=(0,a,0)); S.box((x*1.98,3.94,z*1.98), (.33,.05,.2), 'stone2', r=.02, rot=(0,a,0))
        [baie(S, a, 1.35, 2.1, .11, .5) for _, _, a in ronde(8, .39)]; S.cyl((0,3.,0), (0,5.7,0), .04, 'iron'); S.box((.7,2.95+.9,-.6), (.5,.85,.5), m, r=.03); S.cyl((.7,4.65,-.6), (.7,5.3,-.6), .8, 'slate', r2=.05)
    else:
        # Gare russe : cabine octogonale en rondins/planches, toit pyramidal en tôle verte (mask=0, sans trame de brique) et lanterneau.
        S = Sculpt((-2.95,-.35,-2.95), (2.95,6.45,2.95), .042)
        oct_r = lambda x, z, r: np.maximum(np.maximum(np.abs(x), np.abs(z)), (np.abs(x)+np.abs(z))*.7071)-r
        siding = lambda x, y, z: .015*(np.abs((y/.22) % 1-.5) > .42)+.006*noise(x, y*.4, z, .25)
        seam = lambda x, y, z: -.012*(np.abs((np.arctan2(x, z)*1.273) % 1-.5) > .45)
        # Base évasée en charpente + corniche
        S.put(lambda x, y, z: np.maximum(oct_r(x, z, 1.56+.58*np.clip((y+.05)/.6, 0, 1)), np.abs(y-.25)-.35), (-2.3,-.2,-2.3), (2.3,.7,2.3), 'beam')
        S.put(lambda x, y, z: np.maximum(oct_r(x, z, 2.24), np.abs(y-.56)-.08), (-2.4,.42,-2.4), (2.4,.72,2.4), 'trim_w')
        # Cabine octogonale en bois bardé horizontalement
        S.put(lambda x, y, z: np.maximum(oct_r(x, z, 2.12), np.abs(y-1.8)-1.2)+siding(x, y, z), (-2.35,.5,-2.35), (2.35,3.15,2.35), 'timber')
        # Avant-toit / corniche débordante
        S.put(lambda x, y, z: np.maximum(oct_r(x, z, 2.48), np.abs(y-2.96)-.1), (-2.65,2.8,-2.65), (2.65,3.15,2.65), 'beam')
        # Toit pyramidal octogonal en tôle peinte vert foncé (mask=0)
        S.put(lambda x, y, z: np.maximum(oct_r(x, z, np.maximum(2.58-(y-3.0)*.98, .08))*.72, np.maximum(3.0-y, y-5.22))+seam(x, y, z), (-2.8,2.92,-2.8), (2.8,5.35,2.8), 'roof_green')
        # Lanterneau octogonal + coiffe conique + épi
        S.put(lambda x, y, z: np.maximum(oct_r(x, z, .46), np.abs(y-5.38)-.28), (-.65,5.05,-.65), (.65,5.75,.65), 'trim_w')
        for x, z, a in ronde(8): S.box((x*.46,5.38,z*.46), (.09,.15,.05), 'dark', rot=(0,a,0))
        S.cyl((0,5.62,0), (0,6.08,0), .62, 'roof_green', r2=.04, disp=seam); S.cap((0,6.02,0), (0,6.32,0), .025, 'iron')
        for x, z, a in ronde(8):
            q = a+.3927; S.box((np.sin(q)*2.24,1.8,np.cos(q)*2.24), (.1,1.22,.1), 'trim_w', r=.02, rot=(0,q,0))
            S.cap((np.sin(q)*2.1,2.6,np.cos(q)*2.1), (np.sin(q)*2.42,2.92,np.cos(q)*2.42), .06, 'beam')
            with S.at((x*2.12,1.82,z*2.12), 0, a):
                S.box((0,0,0), (.28,.44,.06), 'dark', r=.01); S.box((0,0,.04), (.04,.44,.04), 'trim_w', r=.006); S.box((0,.04,.04), (.28,.04,.04), 'trim_w', r=.006)
                [S.box((s*.31,0,.03), (.06,.48,.07), 'trim_w', r=.01) for s in (1,-1)]; [S.box((0,s*.47,.03), (.4,.07,.09), 'trim_w', r=.01) for s in (1,-1)]
        S.bake(name, W, wash=(.05,.18), post=None, zen=.12, tris=(3200, 700), size=1024); return
    fin(S, name)

# ---------------------------------------------------------------- moulins à vent
def moulin(name, fam):
    S = Sculpt((-2.6,-.3,-2.6), (2.6,8.9,2.6), .037); m, d = paroi(fam); S.cyl((0,-.3,0), (0,8.6,0), 2.25, m, r2=1.55, rd=.03, disp=d); S.cyl((0,8.45,0), (0,8.75,0), 1.72, 'beam', rd=.03)
    if fam == 'wood': S.cyl((0,-.3,0), (0,.7,0), 2.38, 'brick', rd=.03, disp=lambda x, y, z: groove(np.arctan2(x, z)*2.3, y, .25, .12, .03, .02)); S.cyl((0,3.0,0), (0,3.12,0), 2.55, 'plank', rd=.01); S.tor((0,3.9,0), 2.5, .035, 'beam'); [S.cap((x*2.5,3.1,z*2.5), (x*2.5,3.9,z*2.5), .035, 'beam') for x, z, _ in ronde(14)]; [S.cap((x*2.1,2.1,z*2.1), (x*2.5,3.02,z*2.5), .05, 'beam') for x, z, _ in ronde(14)]
    baie(S, 0, 0, 2.2, porte=True)
    for a, y in ((1.5708,3.3 if fam == 'wood' else 3.),(3.1416,1.4),(4.7124,3.3 if fam == 'wood' else 3.),(0,5.4),(3.1416,5.8)): baie(S, a, y, 2.24-.0787*(y+.5))
    fin(S, name, (3400, 750))
def calotte(name, m):
    """Toiture tournante et arbre des ailes ; `m` : écailles teintées (tuile, ardoise) ou tôle."""
    S = Sculpt((-2.0,-.2,-2.0), (2.0,3.0,2.8), .03); S.cyl((0,0,0), (0,2.3,0), 1.8, m, r2=.2, disp=None if m == 'tole' else lambda x, y, z: groove(np.arctan2(x, z)*1.6, y, .22, .24, .03, .03)); S.ell((0,2.35,0), (.22,.25,.22), 'zinc'); S.box((0,.4,1.1), (.55,.55,.8), 'plank', r=.03); [S.box((s*.32,1.0,1.1), (.42,.035,.9), 'beam', r=.01, rot=(0,0,-s*.5)) for s in (1,-1)]; S.cyl((0,.4,1.6), (0,.45,2.45), .15, 'beam'); fin(S, name, (1500, 340), 512)
def sails(name):
    S = Sculpt((-4.6,-4.6,-.25), (4.6,4.6,.3), .034); S.cyl((0,0,-.2), (0,0,.25), .22, 'beam')
    for q in range(4):
        with S.at((0,0,0), 0, 0, q*np.pi/2): S.box((0,2.2,0), (.07,2.25,.06), 'beam', r=.02); [S.box((.42,y,.02), (.42,.025,.025), 'plank', r=.01) for y in np.arange(.9,4.4,.35)]; [S.box((x,2.6,.02), (.025,1.75,.025), 'plank', r=.01) for x in (.42,.83)]; S.box((.62,2.6,-.02), (.2,1.7,.014), 'sack', r=.008, disp=lambda x, y, z: .02*noise(x, y, z, .5))
    S.bake(name, W, tris=(1800, 420), size=512)

# ---------------------------------------------------------------- roues à eau : y = 0 au niveau de l'eau, axe selon z ; sim::map::o::WHEEL + style
ROUES = ((2.4, 1.45, .55, 16), (2.05, 1.3, .45, 24), (1.7, 1.0, .4, 12))  # rayon, hauteur de l'axe, demi-largeur, pales
def roue(name, k):
    """0 roue à aubes de bois, 1 roue de fonte à augets courbes, 2 petite roue de pressoir."""
    R, _, w, n = ROUES[k]; S = Sculpt((-R-.2,-R-.2,-w-.15), (R+.2,R+.2,w+.15), .022); bois, fer = ('fonte_', 'fonte_') if k == 1 else ('beam', 'iron')
    S.cyl((0,0,-w-.1), (0,0,w+.1), .17 if k != 1 else .12, bois); o = dict(disp=lambda x, y, z: .008*noise(x, y, z, .2)) if k != 1 else {}
    for z in (-w+.05, w-.05):
        for r, e in ((R-.2,.09),(R-.62,.06)): S.cyl((0,0,z-.045), (0,0,z+.045), r+e, bois, hole=r-e, rd=.01, **o)
        for _, _, a in ronde(8 if k != 2 else 6): S.cap((0,0,z), (np.sin(a)*(R-.2),np.cos(a)*(R-.2),z), .06 if k != 1 else .035, bois)
        S.cyl((0,0,z-.06), (0,0,z+.06), .3, fer, rd=.02)
    for _, _, a in ronde(n):
        with S.at((0,0,0), 0, 0, a):
            if k == 1: [S.box((s,R-q,0), (.018,.15,w), 'rouil', r=.006, rot=(0,0,t)) for s, q, t in ((0,.1,.5),(-.03,.36,-.2))]
            else: S.box((0,R-.28,0), (.028,.32,w+.04), 'plank', r=.008, **o)
    fin(S, name, (3400, 800, 200))
def bati(name, k):
    """Charpente et paliers de la roue ; le pressoir porte en plus sa plate-forme, sa cage et sa vis."""
    R, h, w, _ = ROUES[k]; far = 3.6 if k == 2 else w+.75; S = Sculpt((-2.0,-3.1,-w-.8), (2.0,3.9 if k == 2 else 2.4,far+.2), .03); o = dict(r=.02, disp=lambda x, y, z: .012*noise(x, y, z, .25))
    for z in (-w-.4, w+.4):
        if k == 1: S.box((0,(h-3.3)/2,z), (.48,(h+2.7)/2,.24), 'pier_', r=.04, disp=lambda x, y, z: groove(x+z, y, .5, .28, .03, .03)); S.box((0,h-.22,z), (.56,.09,.3), 'stone2', r=.03); S.box((0,h,z), (.2,.17,.14), 'fonte_', r=.03)
        else: [S.cap((s*1.15,-3.0,z), (s*.2,h-.15,z), .12, 'beam') for s in (1,-1)]; S.box((0,h-.18,z), (.42,.1,.13), 'beam', **o); S.box((0,-.25+.55,z), (.95,.09,.09), 'beam', **o); S.box((0,h+.02,z), (.2,.14,.12), 'beam', **o)
    S.cyl((0,h,-w-.6), (0,h,w+.7), .09, 'iron')
    if k < 2: [S.box((s*1.35,.32,w+.4), (.5,.04,.32), 'plank', r=.01) for s in (1,-1)]; [S.cap((s*1.7,-3.0,w+.4), (s*1.7,.3,w+.4), .09, 'beam') for s in (1,-1)]
    else:
        c = 2.45; [S.cap((x,-3.,z), (x,.35,z), .11, 'beam') for x in (-1.3,1.3) for z in (1.35,3.4)]; S.box((0,.42,c), (1.55,.06,1.15), 'plank', r=.01, disp=lambda x, y, z: .014*(np.abs((x/.22) % 1-.5) > .45)); S.box((0,.6,c), (.98,.13,.98), 'stone', r=.05); S.cyl((0,.7,c), (0,1.6,c), .68, 'plank', rd=.02, disp=lambda x, y, z: .05*(np.abs((np.arctan2(x, z-0)*5) % 1-.5) > .36)); [S.tor((0,y,c), .69, .03, 'iron') for y in (.85,1.45)]; S.cyl((0,1.55,c), (0,1.75,c), .56, 'beam')
        [S.box((s*1.05,1.75,c), (.12,1.3,.14), 'beam', **o) for s in (1,-1)]; S.box((0,2.95,c), (1.3,.17,.2), 'beam', **o); S.cyl((0,1.7,c), (0,3.6,c), .09, 'wood', disp=lambda x, y, z: .02*np.sin(y*50)); S.box((0,2.1,c), (.75,.05,.05), 'wood', r=.02); S.cyl((0,h,1.0), (0,h,1.1), .5, 'wood', rd=.02, disp=lambda x, y, z: .03*(np.sin(np.arctan2(x, y)*18) > 0))
    fin(S, name, (2600, 600), 1024 if k == 2 else 512, mud=0)
W.update({'fonte_':('#3d3f42',.5), 'rouil':('#7c4a2e',.8), 'pier_':('#8f8878',.9), 'roof_green':('#36523e',.55), 'timber':('#7b5537',.88), 'trim_w':('#dfd5be',.78)})
JOBS = {**{f'stack_{f}':(cheminee,f) for f in ('brick','stone','conc','iron')}, **{f'wt_{f}':(fut,f) for f in ('brick','stone','plaster','conc','iron','wood')}, **{f'wt_head{i}':(tete,i) for i in range(6)}, **{f'mill_{f}':(moulin,f) for f in ('stone','plaster','brick','wood')}, 'mill_cap':(calotte,'ecaille'), 'mill_cap_iron':(calotte,'tole'), 'sails':(sails,), **{f'wheel{k}':(roue,k) for k in range(3)}, **{f'wheel_bed{k}':(bati,k) for k in range(3)}}
