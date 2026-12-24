"""Écrit les préréglages d'import Godot (compression VRAM, mipmaps) à côté de chaque PNG et OGG."""
import glob, os
G = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'game', 'assets')
TEX = '[remap]\n\nimporter="texture"\ntype="CompressedTexture2D"\n\n[params]\n\ncompress/mode={m}\ncompress/high_quality={hq}\ncompress/normal_map=2\nmipmaps/generate=true\nroughness/mode=1\nprocess/fix_alpha_border=false\ndetect_3d/compress_to=0\n'
OGG = '[remap]\n\nimporter="oggvorbisstr"\ntype="AudioStreamOggVorbis"\n\n[params]\n\nloop={l}\n'
LOOP = ('engine', 'hooves', 'rumble', 'fire', 'birds', 'musique_a', 'musique_b', 'musique_c', 'musique_d', 'musique_e', 'musique_menu')
def put(f, t):
    """Conserve le fichier complété par Godot s'il existe déjà."""
    if not os.path.exists(f): open(f, 'w').write(t)
def main():
    for f in glob.glob(G+'/*/*.png')+glob.glob(G+'/ground/*.webp'):
        b = os.path.basename(f); raw = b in ('noise.png', 'water_n.png')
        put(f+'.import', TEX.format(m=0 if raw else 2, hq='false' if raw else 'true'))
    for f in glob.glob(G+'/audio/*.ogg'): put(f+'.import', OGG.format(l=str(os.path.basename(f).startswith(LOOP)).lower()))
if __name__ == '__main__': main()
