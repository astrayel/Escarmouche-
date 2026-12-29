"""Unités fluviales (vedette d'assaut, canonnière, monitor) et unités aériennes (biplan reco, chasseur, bombardier)."""
import numpy as np
from units import *
NAV = {**PAL, 'hull':('#4a545b',.55,'paint',.22), 'deck':('#8a6846',.85), 'red_h':('#6b2d26',.7), 'air':('#6b7248',.55,'paint',.22), 'air2':('#b9ac84',.65)}
NAVR = {**RED, 'hull':('#5c524a',.55,'paint',.22), 'deck':('#856343',.85), 'red_h':('#6b2d26',.7), 'air':('#7a5b44',.55,'paint',.22), 'air2':('#c4b48c',.65)}

# ---------------------------------------------------------------- unités fluviales : y=0 au niveau de l'eau, avant vers +z, os 1 = tourelle
def assault_boat(name, fac):
    """Vedette d'assaut rapide (~4.8×1.75 m), mitrailleuse sur bouclier avant (os 1)."""
    P = NAV if fac == 'b' else NAVR; S = Sculpt((-1.15,-.6,-2.75), (1.15,1.9,2.85), .024); H = 'hull'
    # Coque fine profilée avec étrave pointue (+z)
    S.put(lambda x, y, z: np.maximum(np.maximum(np.abs(x)-(.84*np.clip(1-np.maximum(z-.6,0)/2.1, .06, 1.)*(.82+.18*np.clip((y+.35)/.85,0,1))), np.abs(y-.12)-.48), np.abs(z+.05)-2.45), (-1.,-.45,-2.55), (1.,.7,2.55), H)
    S.box((0,-.3,0), (.92,.24,2.45), 'red_h', paint=True)
    # Cockpit ouvert creusé + bancs de troupe en bois
    S.box((0,.48,-.35), (.62,.32,1.35), None, sub=True, r=.04); S.box((0,.22,-.35), (.62,.05,1.35), 'deck')
    for sx in (-1, 1): S.box((sx*.52,.42,-.35), (.13,.04,1.2), 'plank', r=.01)
    # Pare-brise blindé + capot moteur arrière + gouvernail
    S.box((0,.78,.95), (.66,.2,.06), H, r=.02, rot=(-.35,0,0)); S.box((0,.82,.97), (.52,.12,.04), 'glass', rot=(-.35,0,0))
    S.box((0,.58,-1.85), (.44,.22,.42), 'steel', r=.04); S.cyl((.2,.72,-2.1), (.2,.95,-2.25), .05, 'rust')
    S.box((0,-.1,-2.48), (.04,.3,.2), 'steel')
    # Cocarde/marque d'équipe sur les flancs
    for sx in (-1, 1): S.box((sx*.84,.36,.55), (.06,.16,.48), 'mark', paint=True)
    # Tourelle/affût LMG avant (os 1, pivot (0, .82, 1.35))
    S.bone = 1
    with S.at((0,.82,1.35)):
        S.cyl((0,-.22,0), (0,.18,0), .08, 'steel'); S.box((0,.16,.12), (.26,.22,.04), H, r=.02)
        S.cyl((0,.2,.02), (0,.22,.82), .036, 'steel'); S.cyl((0,.27,.1), (0,.31,.1), .11, 'steel')
    S.bone = 0
    S.bake(name, P, wash=(.04,.12), post=None, tris=(4800, 1100, 260), size=1024, mud=0)

def gunboat(name, fac):
    """Canonnière fluviale blindée (~7.6×2.4 m), tourelle canon avant (os 1), timonerie blindée, cheminée."""
    P = NAV if fac == 'b' else NAVR; S = Sculpt((-1.5,-.7,-4.1), (1.5,3.2,4.2), .032); H = 'hull'
    S.put(lambda x, y, z: np.maximum(np.maximum(np.abs(x)-(1.18*np.clip(1-np.maximum(z-1.5,0)/2.5, .06, 1.)*(.84+.16*np.clip((y+.45)/1.0,0,1))), np.abs(y-.18)-.62), np.abs(z)-3.8), (-1.35,-.55,-3.9), (1.35,.9,3.95), H)
    S.box((0,-.35,0), (1.28,.3,3.7), 'red_h', paint=True); S.box((0,.82,0), (1.06,.05,3.45), 'deck', r=.02)
    # Timonerie blindée + passerelle + cheminée + mât
    S.box((0,1.32,-.35), (.86,.52,.98), H, r=.04); S.box((0,1.52,.64), (.62,.09,.06), 'dark')
    for sx in (-1, 1): S.box((sx*.87,1.52,-.25), (.06,.09,.55), 'dark'); S.box((sx*1.16,.48,-.35), (.08,.22,.78), 'mark', paint=True)
    S.cyl((0,1.82,-1.15), (0,2.75,-1.15), .24, 'dark', r2=.21, rd=.03); S.tor((0,2.55,-1.15), .24, .03, 'mark')
    S.cyl((0,1.82,-.1), (0,2.95,-.1), .045, 'steel'); S.cap((-.45,2.55,-.1), (.45,2.55,-.1), .024, 'steel')
    # Affût HMG arrière
    S.cyl((0,.85,-2.55), (0,1.32,-2.55), .18, H); S.cyl((0,1.38,-2.55), (0,1.42,-3.35), .04, 'steel')
    # Tourelle canon avant (os 1, pivot (0, 1.0, 1.65))
    S.bone = 1
    with S.at((0,1.0,1.65)):
        S.cyl((0,-.15,0), (0,.35,0), .66, H, r2=.58, rd=.04); S.ell((0,.35,0), (.56,.15,.56), H)
        S.cyl((0,.22,.52), (0,.26,1.85), .068, 'steel', r2=.052); S.cyl((0,.36,0), (0,.48,0), .24, 'mark', paint=True)
    S.bone = 0
    S.bake(name, P, wash=(.04,.14), post=None, tris=(6800, 1500, 340), size=1024, mud=0)

def monitor(name, fac):
    """Monitor fluvial cuirassé (~9.2×3.2 m), grosse tourelle navale centrale (os 1)."""
    P = NAV if fac == 'b' else NAVR; S = Sculpt((-1.95,-.8,-4.95), (1.95,3.8,5.1), .038); H = 'hull'
    # Coque très large à franc-bord bas et blindage incliné
    S.put(lambda x, y, z: np.maximum(np.maximum(np.abs(x)-(1.62*np.clip(1-np.maximum(np.abs(z)-2.5,0)/2.3, .18, 1.)*(.88+.12*np.clip((y+.5)/1.0,0,1))), np.abs(y-.12)-.64), np.abs(z)-4.55), (-1.8,-.6,-4.7), (1.8,.9,4.7), H)
    S.box((0,-.38,0), (1.72,.28,4.45), 'red_h', paint=True); S.box((0,.78,0), (1.46,.06,4.15), 'deck', r=.03)
    # Superstructure blindée arrière, blockhaus de commandement, double cheminée, mât tripode
    S.box((0,1.25,-1.55), (1.15,.48,1.35), H, r=.05); S.cyl((0,1.72,-1.05), (0,2.35,-1.05), .56, H, r2=.5, rd=.04); S.tor((0,2.08,-1.05), .55, .04, 'dark')
    S.cyl((0,1.7,-2.25), (0,3.25,-2.25), .32, 'dark', r2=.28, rd=.04); S.tor((0,2.95,-2.25), .32, .04, 'mark')
    S.cyl((0,2.3,-1.05), (0,3.55,-1.05), .055, 'steel'); S.cap((-.65,3.15,-1.05), (.65,3.15,-1.05), .03, 'steel')
    for sx in (-1, 1): S.box((sx*1.6,.42,-.2), (.09,.24,1.15), 'mark', paint=True)
    # Tourelle lourde navale (os 1, pivot (0, 1.0, 1.1))
    S.bone = 1
    with S.at((0,1.0,1.1)):
        S.cyl((0,-.22,0), (0,.18,0), 1.08, H, rd=.04)  # barbette
        S.ext([(-1.02,.12),(1.02,.12),(.92,.82),(-.65,.88),(-1.05,.72)], -.88, .88, H, r=.06)
        S.cyl((0,.85,-.25), (0,1.02,-.25), .34, H, rd=.03); S.cyl((0,.98,-.25), (0,1.08,-.25), .28, 'mark', paint=True)
        for sx in (-.24, .24): S.cyl((sx,.52,.82), (sx,.58,2.85), .095, 'steel', r2=.072)  # tourelle bitube !
    S.bone = 0
    S.bake(name, P, wash=(.05,.15), post=None, tris=(8200, 1800, 400), size=2048, mud=0)

# ---------------------------------------------------------------- unités aériennes : avant vers +z, y=0 au fuselage, os 2 (et 3) = hélice(s)
def prop_blades(S, x, y, z, r, bone=2):
    S.bone = bone
    S.cyl((x,y,z-.06), (x,y,z+.14), .11, 'steel', r2=.04)
    S.box((x,y,z+.06), (r,.085,.026), 'wood', r=.02); S.box((x,y,z+.06), (.085,r,.026), 'wood', r=.02)
    S.bone = 0

def recon_plane(name, fac):
    """Biplan de reconnaissance léger (envergure ~7.6 m), biplace ouvert, hélice (os 2)."""
    P = NAV if fac == 'b' else NAVR; S = Sculpt((-4.2,-1.35,-3.3), (4.2,1.55,2.4), .034); F = 'air2'
    S.cyl((0,0,-2.85), (0,0,1.15), .14, F, r2=.42, rd=.05); S.cyl((0,0,1.08), (0,0,1.62), .44, 'tin', rd=.08)
    prop_blades(S, 0, 0, 1.66, 1.05, bone=2)
    for y, L in ((-.32,3.45), (.88,3.85)):
        S.box((0,y,.35), (L,.055,.62), F, r=.04)
        for sx in (1, -1):
            for r, q in ((.52,'white'),(.38,'mark')): S.cyl((sx*2.75,y-.15,.35), (sx*2.75,y+.15,.35), r, q, paint=True)
    for sx in (1, -1):
        [S.cap((sx*x,-.3,z), (sx*x,.88,z), .038, 'wood') for x in (1.35,2.85) for z in (0.,.7)]
        S.cap((sx*.28,-.35,.7), (sx*.62,-.98,.82), .038, 'wood'); S.cyl((sx*.64,-.98,.82), (sx*.74,-.98,.82), .28, 'rub', rd=.04)
    S.cap((-.68,-.98,.82), (.68,-.98,.82), .028, 'steel')
    S.box((0,.08,-2.6), (1.22,.035,.36), F, r=.02); S.ext([(-3.05,.08),(-2.25,.08),(-2.55,.88),(-3.0,.88)], -.03, .03, F)
    S.box((0,.45,-2.85), (.05,.44,.22), 'mark', paint=True)
    # Biplace : pilote + observateur
    for zc in (.05, -.68):
        S.ell((0,.38,zc), (.22,.16,.28), 'dark', sub=True); S.ell((0,.56,zc), (.12,.13,.12), 'leath')
    S.bake(name, P, wash=(.04,.12), post=None, tris=(6400, 1400, 320), size=1024, mud=0)

def fighter(name, fac):
    """Chasseur monoplan d'époque années 30-40 (envergure ~8.0 m), aile basse, moteur en étoile, hélice (os 2)."""
    P = NAV if fac == 'b' else NAVR; S = Sculpt((-4.4,-1.0,-3.6), (4.4,1.5,2.55), .034); F = 'air'
    # Fuselage aérodynamique + capot moteur radial
    S.cyl((0,0,-3.15), (0,.05,1.25), .18, F, r2=.48, rd=.06); S.cyl((0,.05,1.2), (0,.05,1.88), .52, 'steel', r2=.46, rd=.1)
    S.cyl((0,.05,1.72), (0,.05,1.94), .36, 'dark', sub=True)
    prop_blades(S, 0, .05, 1.96, 1.15, bone=2)
    # Ailes basses effilées avec léger dièdre
    for sx in (1, -1):
        S.put(lambda x, y, z, s=sx: np.maximum(np.maximum(np.abs(y-(-.18+abs(x)*.045))-.065*np.clip(1-abs(x)/4.3,.35,1.), np.abs(z-(.32-abs(x)*.06))-(.95-abs(x)*.13)), np.maximum(-x*s, x*s-4.0)), (-4.1,-.4,-.8), (4.1,.35,1.45), F)
        for r, q in ((.58,'white'),(.42,'mark')): S.cyl((sx*2.65,-.2,.18), (sx*2.65,.3,.18), r, q, paint=True)
        S.cyl((sx*1.35,-.12,.95), (sx*1.35,-.12,1.55), .035, 'steel')  # mitrailleuses d'aile
    # Verrière goutte d'eau + gouvernes
    S.ell((0,.48,-.28), (.29,.34,.82), 'glass'); S.tor((0,.44,-.12), .29, .025, F, (0,0,1)); S.tor((0,.44,-.55), .27, .025, F, (0,0,1))
    S.box((0,.1,-2.88), (1.35,.04,.38), F, r=.025); S.ext([(-3.35,.08),(-2.45,.08),(-2.85,1.12),(-3.28,1.12)], -.04, .04, F)
    S.box((0,.58,-3.1), (.06,.52,.26), 'mark', paint=True)
    S.bake(name, P, wash=(.04,.12), post=None, tris=(6600, 1450, 320), size=1024, mud=0)

def bomber(name, fac):
    """Bombardier tactique bimoteur (envergure ~10.6 m), double dérive, deux hélices (os 2 et 3)."""
    P = NAV if fac == 'b' else NAVR; S = Sculpt((-5.7,-1.2,-4.7), (5.7,1.8,3.6), .044); F = 'air'
    # Fuselage allongé + nez vitré
    S.cyl((0,.08,-4.15), (0,.14,2.15), .26, F, r2=.68, rd=.08); S.ell((0,.14,2.42), (.58,.52,.82), 'glass')
    S.ell((0,.68,1.15), (.46,.32,.72), 'glass'); S.ell((0,.68,-.85), (.34,.28,.36), 'glass'); S.cyl((0,.78,-1.05), (0,.88,-1.75), .035, 'steel')
    # Ailes moyennes larges + deux nacelles moteur + hélices (os 2 et 3)
    for sx in (1, -1):
        S.put(lambda x, y, z, s=sx: np.maximum(np.maximum(np.abs(y-(.12+abs(x)*.03))-.095*np.clip(1-abs(x)/5.6,.35,1.), np.abs(z-(.45-abs(x)*.05))-(1.25-abs(x)*.13)), np.maximum(-x*s, x*s-5.35)), (-5.5,-.2,-.95), (5.5,.6,1.85), F)
        S.cyl((sx*1.85,.02,-.2), (sx*1.85,.04,1.98), .38, F, r2=.42, rd=.08); S.cyl((sx*1.85,.04,1.82), (sx*1.85,.04,2.06), .3, 'dark', sub=True)
        for r, q in ((.68,'white'),(.5,'mark')): S.cyl((sx*3.85,-.1,.25), (sx*3.85,.5,.25), r, q, paint=True)
        # Bombes sous le ventre
        S.ell((sx*.45,-.55,.4), (.14,.14,.55), 'dark')
    prop_blades(S, 1.85, .04, 2.08, 1.05, bone=2); prop_blades(S, -1.85, .04, 2.08, 1.05, bone=3)
    # Double dérive caractéristique
    S.box((0,.22,-3.85), (1.95,.055,.48), F, r=.03)
    for sx in (1, -1):
        S.ext([(-4.35,-.28),(-3.45,-.28),(-3.75,1.08),(-4.28,1.08)], sx*1.85-.05, sx*1.85+.05, F)
        S.box((sx*1.85,.42,-4.08), (.07,.45,.26), 'mark', paint=True)
    S.bake(name, P, wash=(.04,.13), post=None, tris=(8400, 1900, 420), size=2048, mud=0)

JOBS = {}
for f in 'br':
    JOBS[f'assault_boat_{f}'] = (assault_boat, f)
    JOBS[f'gunboat_{f}'] = (gunboat, f)
    JOBS[f'monitor_{f}'] = (monitor, f)
    JOBS[f'recon_plane_{f}'] = (recon_plane, f)
    JOBS[f'fighter_{f}'] = (fighter, f)
    JOBS[f'bomber_{f}'] = (bomber, f)
