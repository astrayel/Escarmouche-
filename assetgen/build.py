"""Point d'entrée : `python3 build.py [filtres]` régénère les assets (4 processus)."""
import os, sys, traceback
from multiprocessing import Pool
def jobs():
    import units, armes, world, decor, ouvrages, ville, basilique, immeuble, eglise, port, forces; return {**units.JOBS, **armes.JOBS, **world.JOBS, **decor.JOBS, **ouvrages.JOBS, **ville.JOBS, **basilique.JOBS, **immeuble.JOBS, **eglise.JOBS, **port.JOBS, **forces.JOBS}
def replaced():
    p = os.path.join(os.path.dirname(os.path.abspath(__file__)), '../game/assets/models/remplaces.txt')
    return {l.strip() for l in open(p) if l.strip()} if os.path.isfile(p) else set()
def go(n):
    j = jobs()[n]
    try: j[0](n, *j[1:]); return None
    except Exception: return n+'\n'+traceback.format_exc()
if __name__ == '__main__':
    args = sys.argv[1:]; force = '--force' in args; f = [a for a in args if a != '--force']
    skip = set() if force else replaced()
    names = [n for n in jobs() if (not f or any(a in n for a in f)) and n not in skip]
    with Pool(4) as p: bad = [r for r in p.imap_unordered(go, names, 1) if r]
    if not f:
        import anim, textures, audio, imports
        for m in (anim, textures, audio, imports): m.main()
    print(*bad, sep='\n'); sys.exit(bool(bad))
