"""Éléments portuaires (première moitié du XXe siècle) : quais, pontons, grue, bittes, cargaisons, péniche, bouée, phare."""
from world import *; from decor import W
W.update({'hull':('#2b2c30',.65), 'hull_r':('#6e2b24',.75), 'buoy_r':('#b63529',.55), 'buoy_w':('#e4dcc8',.6), 'quay_st':('#8a8478',.88), 'coping':('#aba392',.85), 'fender':('#493728',.92)})
def quay(name):
    """Quai en pierre de taille 4×4 m : y=0 au niveau de l'eau, tablier à y=+1.15 m."""
    S = Sculpt((-2.25,-2.35,-2.25), (2.25,1.45,2.25), .04)
    st = lambda x, y, z: groove(x+z, y, .55, .28, .025, .022)+.01*noise(x, y, z, .22)
    S.box((0,-.55,0), (2.02,1.68,2.02), 'quay_st', r=.03, disp=st)
    # Dalle de couronnement en granit + bordure
    S.box((0,1.12,0), (2.04,.07,2.04), 'coping', r=.02, disp=lambda x, y, z: groove(x, z, .66, .66, .018, .012))
    S.box((0,1.16,1.88), (2.04,.08,.17), 'stone2', r=.02)
    # Défenses en madriers sur la face avant (+z) + anneau d'amarrage
    for x in (-1.35, 0., 1.35): S.box((x,.1,2.06), (.11,1.08,.09), 'fender', r=.02)
    S.box((0,.85,2.06), (1.96,.09,.08), 'fender', r=.02)
    S.tor((-.65,.55,2.1), .14, .026, 'iron', (0,0,1)); S.tor((.65,.55,2.1), .14, .026, 'iron', (0,0,1))
    # Petite bitte sur le bord du quai
    S.cyl((1.5,1.18,1.55), (1.5,1.40,1.55), .12, 'iron', r2=.09, rd=.02); S.cyl((1.5,1.36,1.55), (1.5,1.42,1.55), .15, 'iron', rd=.02)
    S.bake(name, W, wash=(.06,.22), post=None, zen=.12, tris=(2200, 480), size=1024, mud=0)
def pier(name):
    """Ponton en bois sur pilotis 4×3 m : y=0 au niveau de l'eau, plancher à y=+0.95 m."""
    S = Sculpt((-2.25,-2.35,-1.75), (2.25,1.5,1.75), .036)
    for x in (-1.75, 0., 1.75):
        for z in (-1.2, 1.2):
            S.cyl((x,-2.2,z), (x,1.32 if abs(x) > 1. else .95,z), .13, 'fender', rd=.02, disp=lambda a, b, c: .01*noise(a, b*.3, c, .12))
        S.box((x,.76,0), (.12,.12,1.35), 'beam', r=.015)
    for z in (-1.2, 0., 1.2): S.box((0,.84,z), (2.02,.09,.1), 'beam', r=.012)
    # Platelage en planches jointives
    S.box((0,.95,0), (2.02,.055,1.48), 'plank', r=.01, disp=lambda x, y, z: .014*(np.abs((x/.22) % 1-.5) > .43)+.006*noise(x, y, z, .25))
    for z in (-1.42, 1.42): S.box((0,1.03,z), (2.02,.05,.07), 'beam', r=.01)
    S.bake(name, W, wash=(.05,.18), post=None, zen=.12, tris=(2000, 420), size=1024, mud=0)
def crane(name):
    """Grue portuaire sur portique métallique riveté (hauteur ~9 m)."""
    S = Sculpt((-2.4,-.2,-2.4), (2.4,9.6,5.8), .045); M = 'iron'
    # Portique à 4 pieds sur rails
    for sx in (-1, 1):
        for sz in (-1, 1):
            S.cap((sx*1.65,0,sz*1.65), (sx*1.05,3.2,sz*1.05), .15, M); S.box((sx*1.65,.12,sz*1.65), (.26,.16,.26), 'steel', r=.02)
        S.box((sx*1.65,.04,0), (.09,.06,2.1), 'steel', r=.01); S.cap((sx*1.5,.6,-1.5), (sx*1.15,2.8,1.15), .07, M); S.cap((sx*1.5,.6,1.5), (sx*1.15,2.8,-1.15), .07, M)
    S.box((0,3.25,0), (1.35,.22,1.35), M, r=.03); S.cyl((0,3.4,0), (0,3.75,0), 1.05, 'steel', rd=.03)
    # Cabine orientée vers +z
    S.box((0,4.75,-.25), (1.05,1.0,1.35), M, r=.04); S.box((0,5.8,-.25), (1.12,.09,1.42), 'zinc', r=.02)
    S.box((0,4.95,1.1), (.72,.42,.08), 'glass', r=.01); [S.box((sx*1.06,4.95,.25), (.08,.42,.52), 'glass', r=.01) for sx in (-1,1)]
    S.box((0,4.45,-1.65), (.92,.58,.38), 'conc2', r=.04)  # contrepoids
    # Flèche treillis inclinée vers +z
    A0, A1 = A((0,4.1,.85)), A((0,8.95,4.95))
    for sx in (-1, 1):
        S.cap(A0+A((sx*.42,0,0)), A1+A((sx*.16,0,0)), .085, M); S.cap(A0+A((sx*.42,.55,0)), A1+A((sx*.16,.28,0)), .075, M)
    for t in np.linspace(.1, .92, 6):
        p = A0+(A1-A0)*t; w = .42-.26*t; h = .55-.27*t
        S.cap(p+A((-w,0,0)), p+A((w,0,0)), .055, M); S.cap(p+A((-w,h,0)), p+A((w,h,0)), .05, M)
        for sx in (-1, 1): S.cap(p+A((sx*w,0,0)), p+A((sx*w,h,0)), .05, M)
    # Haubans, poulie, câble et crochet
    for sx in (-1, 1): S.cap((sx*.75,5.7,-.9), A1+A((sx*.16,.28,0)), .045, 'steel')
    S.cyl((-.2,9.0,4.95), (.2,9.0,4.95), .24, 'steel'); S.cap((0,8.95,4.95), (0,5.2,4.95), .035, 'steel')
    S.box((0,5.15,4.95), (.16,.22,.14), 'steel', r=.02); S.tor((0,4.82,4.95), .16, .045, 'iron', (1,0,0))
    S.bake(name, W, wash=(.06,.2), post=None, zen=.12, tris=(3600, 820), size=1024, mud=.25)
def bollard(name):
    """Bitte d'amarrage en fonte sur socle de granit avec aussière enroulée."""
    S = Sculpt((-.75,-.15,-.75), (.75,1.25,.75), .016)
    S.box((0,.12,0), (.46,.16,.46), 'stone2', r=.03); S.cyl((0,.24,0), (0,.82,0), .2, 'iron', r2=.16, rd=.02)
    S.cyl((0,.78,0), (0,.94,0), .25, 'iron', rd=.03); S.cyl((-.28,.55,0), (.28,.55,0), .055, 'iron', rd=.015)
    for y in (.32, .41, .50): S.tor((0,y,0), .23, .042, 'rope')
    S.bake(name, W, wash=(.05,.15), tris=(900, 200), size=512, mud=.15)
def cargo(name):
    """Cargaison portuaire : palettes, caisses, fûts cerclés et balles bâchées."""
    S = Sculpt((-1.55,-.1,-1.35), (1.55,1.85,1.35), .022)
    S.box((0,.08,0), (1.38,.08,1.18), 'beam', r=.01)
    # Grandes caisses bois cerclées
    S.box((-.52,.62,-.25), (.56,.46,.52), 'plank', r=.02, disp=lambda x, y, z: .01*(np.abs((y/.18) % 1-.5) > .43))
    S.box((-.52,1.32,-.28), (.36,.26,.34), 'wood', r=.015, rot=(0,.22,0))
    S.box((.55,.58,-.42), (.48,.42,.44), 'wood', r=.02, rot=(0,-.1,0))
    # Balles sous bâche cordée
    S.box((.42,.55,.52), (.54,.38,.44), 'tarp', r=.08, disp=fold(.014, .8, .25))
    for x in (.15, .68): S.tor((x,.55,.52), .43, .016, 'rope', (1,0,0))
    # Deux tonneaux debout
    for x, z in ((-.55,.68), (-.02,.76)):
        S.cyl((x,.15,z), (x,1.02,z), .28, 'plank', rd=.04); [S.tor((x,y,z), .285, .016, 'iron') for y in (.26,.58,.9)]
    S.bake(name, W, wash=(.05,.18), tris=(1800, 380), size=512, mud=.2)
def barge(name):
    """Péniche fluviale amarrée (~8.6×2.7 m), y=0 au niveau de l'eau."""
    S = Sculpt((-1.6,-1.1,-4.6), (1.6,2.8,4.6), .042)
    # Coque en acier goudronné + œuvre vive rouge
    S.ext([(-3.9,-.65),(3.8,-.65),(4.35,.55),(4.25,.88),(-4.25,.88),(-4.35,.45)], -1.32, 1.32, 'hull', r=.14)
    S.box((0,-.45,0), (1.35,.42,4.15), 'hull_r', r=.08, paint=True)
    S.box((0,.92,0), (1.36,.07,4.2), 'beam', r=.02)  # liston
    # Cale bâchée au centre
    S.box((0,1.15,.55), (1.02,.32,2.45), 'plank', r=.03)
    S.box((0,1.52,.55), (.98,.26,2.35), 'tarp', r=.16, disp=fold(.018, .7, .35))
    for z in np.linspace(-1.5, 2.5, 6): S.tor((0,1.45,z), 1.0, .016, 'rope', (0,0,1))
    # Timonerie / cabine arrière (-z) + cheminée
    S.box((0,1.52,-2.65), (.98,.68,.88), 'wood', r=.04); S.box((0,2.24,-2.65), (1.04,.07,.95), 'zinc', r=.02)
    S.box((0,1.8,-1.76), (.66,.26,.06), 'glass', r=.01); [S.box((sx*.99,1.8,-2.65), (.06,.24,.45), 'glass', r=.01) for sx in (-1,1)]
    S.cyl((.45,2.2,-3.25), (.45,2.65,-3.25), .1, 'iron'); S.cyl((0,1.0,3.65), (0,1.45,3.65), .11, 'iron')
    S.bake(name, W, wash=(.05,.18), post=None, zen=.12, tris=(2600, 620), size=1024, mud=0)
def buoy(name):
    """Bouée de chenal métallique rouge et blanche, y=0 au niveau de l'eau."""
    S = Sculpt((-.95,-.75,-.95), (.95,2.45,.95), .024)
    S.cyl((0,-.55,0), (0,.18,0), .76, 'hull_r', rd=.06); S.cyl((0,.16,0), (0,1.15,0), .74, 'buoy_r', r2=.24, rd=.04)
    S.cyl((0,.48,0), (0,.82,0), .68, 'buoy_w', r2=.45, paint=True)
    for a in np.arange(4)*1.5708: S.cap((np.sin(a)*.22,1.1,np.cos(a)*.22), (np.sin(a)*.12,2.05,np.cos(a)*.12), .026, 'iron')
    S.tor((0,1.65,0), .18, .022, 'iron'); S.tor((0,2.05,0), .14, .024, 'buoy_r'); S.ell((0,2.16,0), (.15,.15,.15), 'lamp')
    S.bake(name, W, wash=(.04,.14), post=None, tris=(1100, 240), size=512, mud=0)
def lighthouse(name):
    """Phare de port en maçonnerie blanche et rouge (hauteur ~8.8 m)."""
    S = Sculpt((-2.1,-.4,-2.1), (2.1,9.2,2.1), .04)
    S.cyl((0,-.3,0), (0,1.2,0), 1.72, 'stone', r2=1.52, rd=.05, disp=lambda x, y, z: groove(np.arctan2(x, z)*1.6, y, .45, .26, .025, .02))
    S.cyl((0,1.15,0), (0,6.4,0), 1.48, 'buoy_w', r2=1.08, rd=.03)
    # Bandes rouges de signalisation maritime
    S.cyl((0,2.5,0), (0,3.8,0), 1.42, 'buoy_r', r2=1.30, paint=True); S.cyl((0,5.0,0), (0,6.0,0), 1.22, 'buoy_r', r2=1.12, paint=True)
    # Porte + petites fenêtres
    S.box((0,.75,1.52), (.36,.68,.16), 'plank', r=.02); S.box((0,3.2,1.33), (.18,.26,.12), 'dark', r=.01); S.box((0,5.4,1.14), (.18,.26,.12), 'dark', r=.01)
    # Galerie + rambarde + lanterne vitrée + coupole rouge
    S.cyl((0,6.3,0), (0,6.55,0), 1.48, 'stone2', rd=.03); S.tor((0,7.2,0), 1.42, .035, 'iron')
    for a in np.arange(12)*.5236: S.cap((np.sin(a)*1.42,6.5,np.cos(a)*1.42), (np.sin(a)*1.42,7.2,np.cos(a)*1.42), .028, 'iron')
    S.cyl((0,6.5,0), (0,7.7,0), .82, 'glass', rd=.02); S.cyl((0,6.7,0), (0,7.5,0), .42, 'lamp')
    for a in np.arange(8)*.7854: S.cap((np.sin(a)*.84,6.5,np.cos(a)*.84), (np.sin(a)*.84,7.72,np.cos(a)*.84), .035, 'iron')
    S.ell((0,7.78,0), (.92,.58,.92), 'buoy_r'); S.cap((0,8.3,0), (0,8.95,0), .035, 'iron'); S.ell((0,8.42,0), (.14,.14,.14), 'brass')
    S.bake(name, W, wash=(.05,.18), post=None, zen=.12, tris=(3200, 720), size=1024, mud=.15)
JOBS = {'quay':(quay,), 'pier':(pier,), 'crane':(crane,), 'bollard':(bollard,), 'cargo':(cargo,), 'barge':(barge,), 'buoy':(buoy,), 'lighthouse':(lighthouse,)}
