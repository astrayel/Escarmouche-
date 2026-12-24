"""Icône du jeu : `icon.py` tire icon.svg en PNG (fenêtre, menu) et ICO (exécutable Windows). Nécessite rsvg-convert ou Chromium via Playwright."""
import base64, io, os, shutil, subprocess
from PIL import Image
D = os.path.dirname(os.path.abspath(__file__)); G = os.path.join(D, '..', 'game')
def render(n=1024):
    svg = os.path.join(D, 'icon.svg')
    if shutil.which('rsvg-convert'): return subprocess.run(['rsvg-convert', '-w', str(n), svg], capture_output=True, check=True).stdout
    js = "const {chromium}=require('playwright');(async()=>{const b=await chromium.launch(),p=await b.newPage({viewport:{width:%d,height:%d}});await p.setContent('<style>*{margin:0}svg{display:block;width:100vw}</style>'+require('fs').readFileSync(process.argv[1],'utf8'));process.stdout.write((await p.screenshot({omitBackground:true})).toString('base64'));await b.close()})()" % (n, n)
    return base64.b64decode(subprocess.run(['node', '-e', js, svg], capture_output=True, check=True).stdout)
if __name__ == '__main__':
    im = Image.open(io.BytesIO(render())).convert('RGBA'); im.resize((512, 512), Image.LANCZOS).save(f'{G}/icon.png'); im.save(f'{G}/icon.ico', sizes=[(s, s) for s in (16, 24, 32, 48, 64, 128, 256)])
