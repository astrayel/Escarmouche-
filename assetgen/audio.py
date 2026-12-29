"""Bruitages et musique entièrement synthétisés. `audio.py [filtres]`. Un fichier du même nom dans user://sons/ le remplace en jeu."""
import numpy as np, os, subprocess, sys
from multiprocessing import Pool
from scipy.signal import butter, sosfilt, fftconvolve
OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), '../game/assets/audio'); os.makedirs(OUT, exist_ok=True); R = 44100
T = lambda d: np.arange(int(d*R))/R; rng = lambda s: np.random.default_rng(s); noise = lambda g, d: g.standard_normal(int(d*R))
def filt(x, lo=None, hi=None, o=2):
    if lo: x = sosfilt(butter(o, lo, 'hp', fs=R, output='sos'), x, axis=0)
    return sosfilt(butter(o, hi, 'lp', fs=R, output='sos'), x, axis=0) if hi else x
def env(d, a, k): t = T(d); return np.minimum(t/a, 1)*np.exp(-np.maximum(t-a, 0)*k)
def mix(*xs):
    """[(signal, instant, gain)]"""
    n = max(int(t*R)+len(x) for x, t, _ in xs); o = np.zeros(n)
    for x, t, g in xs: i = int(t*R); o[i:i+len(x)] += x*g
    return o
def norm(x, p=.89): return x/np.abs(x).max()*p
drive = lambda x, k: np.tanh(x*k)/np.tanh(k)
def tail(x, g, d=1.6, k=3.2, hi=1800, w=.35): ir = filt(noise(g, d), 120, hi)*np.exp(-T(d)*k); ir /= np.sqrt((ir**2).sum()); return mix((x, 0, 1), (fftconvolve(x, ir), .012, w))
def thump(f0, f1, d, k): t = T(d); return np.sin(2*np.pi*np.cumsum(f1+(f0-f1)*np.exp(-t*18))/R)*np.exp(-t*k)
def shot(s, body, bright, d=.5, low=.9, w=.5):
    g = rng(s); f = g.uniform(.93, 1.07); crack = filt(noise(g, .03), 1800)*env(.03, .0004, 160); blast = filt(noise(g, d), 90, bright*f)*env(d, .0008, body*f); return norm(tail(drive(mix((crack, 0, 1.1), (blast, 0, 1), (thump(170*f, 55, .22, 22), 0, low)), 2.2), g, 1.5, 3.4, 2400, w))
def boom(s, d, f, bright, k, debris=.3):
    g = rng(s); a = filt(noise(g, d), None, bright)*env(d, .003, k); a2 = filt(noise(g, d), None, 260)*env(d, .02, k*.45); cr = filt(noise(g, .05), 900)*env(.05, .0005, 70); gr = np.zeros(int(d*R))
    for _ in range(int(60*debris*d)): i = int(g.beta(1.6, 3)*d*R*.9); q = filt(noise(g, .03), g.uniform(600, 1800), g.uniform(2500, 6000))*env(.03, .001, 150); gr[i:i+len(q)] += q[:len(gr)-i]*g.uniform(.05, .3)
    return norm(tail(drive(mix((a, 0, 1), (a2, 0, 2.2), (thump(f, f*.32, d*.6, 5), 0, 1.5), (cr, 0, 1), (gr, 0, debris*2)), 1.9), g, 2.6, 1.9, 900, .7))
def loop(x, f=.25): n = int(f*R); w = np.linspace(0, 1, n); y = x[:-n].copy(); y[:n] = y[:n]*np.sqrt(w)+x[-n:]*np.sqrt(1-w); return y
def engine(s, hz, d, rough, metal):
    g = rng(s); t = T(d+.25); hz = round(hz*d)/d; ph = 2*np.pi*hz*t+.05*np.sin(2*np.pi*3/d*t); x = sum(np.sin(ph*k*.5+g.uniform(0, 6))*(1/k**.8)*g.uniform(.5, 1) for k in range(1, 15)); p = (np.maximum(np.sin(ph), 0)**6); x = drive(x*.5+p*filt(noise(g, d+.25), 80, 900)*2.5*rough, 1.6)+filt(noise(g, d+.25), 200, 700)*.12
    if metal:
        for i in np.arange(0, d, 1/9.): q = filt(noise(g, .05), 1300, 5200)*env(.05, .001, 75); j = int(i*R); x[j:j+len(q)] += q[:len(x)-j]*metal*g.uniform(.5, 1)
    return norm(loop(filt(x, 35, 3200)), .7)
def hooves(s):
    g = rng(s); o = np.zeros(int(1.65*R))
    for b in range(3):
        for q, a in ((0,.8),(.11,.9),(.2,1),(.33,.6)): i = max(0, int((b*.5+q+g.normal(0, .006))*R)); h = mix((thump(150, 62, .09, 48), 0, 1), (filt(noise(g, .07), 250, 1700)*env(.07, .002, 70), 0, .7)); o[i:i+len(h)] += h*a*g.uniform(.8, 1)
    return norm(o[:int(1.5*R)], .7)
def voice(s, f0, d, v=(650,1080,2500), slide=-.35, nz=.25):
    g = rng(s); t = T(d); f = f0*(1+slide*(t/d)+.02*np.sin(t*38)); x = np.sign(np.sin(2*np.pi*np.cumsum(f)/R))*.5+((np.cumsum(f)/R) % 1-.5)+noise(g, d)*nz; o = sum(sosfilt(butter(2, (c*.88, c*1.12), 'bp', fs=R, output='sos'), x)*a for c, a in zip(v, (1, .7, .3))); return norm(o*np.minimum(t/.02, 1)*(1-t/d)**1.2, .7)
def neigh(s): g = rng(s); t = T(1.3); f = 520+650*np.exp(-((t-.2)/.2)**2)-190*t+70*np.sin(2*np.pi*13*t)*np.clip(t*2, 0, 1); p = 2*np.pi*np.cumsum(f)/R; x = np.sin(p)+.6*np.sin(2*p)+.45*np.sin(3*p)+.3*np.sin(4*p)+filt(noise(g, 1.3), 900, 4500)*.5; return norm(tail(x*np.minimum(t/.05, 1)*np.exp(-t*1.9), g, 1, 5, 3000, .2), .6)
def clash(s): g = rng(s); t = T(.7); x = sum(np.sin(2*np.pi*f*t+g.uniform(0, 6))*np.exp(-t*g.uniform(7, 22))*g.uniform(.3, 1) for f in g.uniform(1700, 8200, 11)); return norm(mix((x, .06, .3), (filt(noise(g, .16), 900, 6500)*np.sin(np.pi*T(.16)/.16)**2, 0, .35), (filt(noise(g, .02), 2500)*env(.02, .0005, 200), .06, .8)), .6)
def ricochet(s): g = rng(s); t = T(.5); f = g.uniform(2600, 3600)*np.exp(-t*g.uniform(1.4, 3)); return norm(mix((np.sin(2*np.pi*np.cumsum(f)/R)*np.exp(-t*7)+.3*filt(noise(g, .5), 2500)*np.exp(-t*16), .01, .5), (filt(noise(g, .03), 700, 5000)*env(.03, .0005, 120), 0, 1)), .5)
def collapse(s, d=3.2):
    g = rng(s); o = filt(noise(g, d), 40, 420)*np.clip(T(d)*5, 0, 1)*np.exp(-T(d)*1.25)*2
    for _ in range(170): i = int(g.beta(1.4, 3.2)*(d-.2)*R); f = g.uniform(160, 1300); q = filt(noise(g, .11), f*.6, f*2.6)*env(.11, .001, g.uniform(28, 70))+thump(f*.5, f*.2, .11, 40)*.6; o[i:i+len(q)] += q*g.uniform(.2, 1.1)
    return norm(tail(drive(o, .9), g, 1.8, 2.6, 1300, .4))
def crack(s): g = rng(s); o = np.zeros(int(1.5*R)); [o.__setitem__(slice(i, i+len(q)), o[i:i+len(q)]+q*a) for i, q, a in ((int(t*R), filt(noise(g, .05), 500, 4200)*env(.05, .0007, 85), g.uniform(.3, 1)) for t in np.sort(g.uniform(0, .7, 16)))]; return norm(mix((o, 0, 1), (filt(noise(g, .6), 700, 5000)*np.sin(np.pi*T(.6)/.6)*.3, .55, 1), (thump(95, 38, .4, 9), .95, 1.5)), .75)
def plane(): g = rng(5); d = 7.; t = T(d); u = (t-3.2)/1.0; dop = 1+.13*np.tanh(-u); p = 2*np.pi*np.cumsum(78*dop)/R; x = sum(np.sin(p*k*.5+g.uniform(0, 6))/k**.7 for k in range(1, 22)); return norm(filt(drive(x*.4, 1.5)*(1+.3*np.sin(p*.25))+filt(noise(g, d), 300, 1600)*.3, 60, 2800)*(1/(1+u*u*.35))*np.minimum(1, (d-t)*1.5)*np.minimum(1, t), .8)
def whistle(): t = T(1.5); f = 1900-950*(t/1.5)**1.6; return norm((np.sin(2*np.pi*np.cumsum(f)/R)+.15*filt(noise(rng(3), 1.5), 900, 3000))*np.minimum(t*3, 1)*np.minimum((1.5-t)*12, 1), .35)
def step(g, a=1.): return mix((thump(120, 58, .1, 42), 0, a), (filt(noise(g, .09), 300, 1500)*env(.09, .004, 55), .008, .35*a))
def order(s): g = rng(s); return norm(filt(mix((step(g), 0, .8), (step(g, g.uniform(.8, 1)), g.uniform(.12, .15), .7), (filt(noise(g, .12), 1200, 3800)*np.sin(np.pi*T(.12)/.12)**2, .03, .10)), None, 2600), .34)
def attack(s): g = rng(s); r = [(filt(noise(g, .06), 500, 3200)*env(.06, .001, 60)+thump(210, 170, .06, 45)*.5, i*.055, .35+.13*i) for i in range(5)]; return norm(tail(mix(*r, (thump(110, 52, .2, 20), .275, 1.5)), g, .6, 7, 1800, .2), .36)
def launch(s): g = rng(s); return norm(tail(drive(mix((thump(240, 70, .3, 14), 0, 1.4), (filt(noise(g, .25), 120, 1100)*env(.25, .002, 18), 0, .9), (np.sin(2*np.pi*430*T(.35))*np.exp(-T(.35)*16), .004, .18)), 1.6), g, 1.2, 4, 1200, .4), .8)
def flame(s): g = rng(s); d = .55; return norm(filt(noise(g, d), 90, 1500+400*(s % 3))*np.sin(np.pi*np.minimum(T(d)/d, 1))**.7*(1+.5*np.sin(2*np.pi*g.uniform(22, 34)*T(d))), .55)
def click(f, d=.05): return norm(np.sin(2*np.pi*f*T(d))*np.exp(-T(d)*85)+.4*filt(noise(rng(2), d), 2000)*np.exp(-T(d)*220), .35)
def hammer(): g = rng(6); return norm(mix(*[(mix((filt(noise(g, .06), 500, 3500)*env(.06, .0006, 90), 0, 1), (np.sin(2*np.pi*930*T(.1))*np.exp(-T(.1)*55), 0, .4)), t, a) for t, a in ((0,1),(.34,.8),(.62,1),(1.0,.7))]), .5)
def birds():
    g = rng(8); d = 24.; o = filt(noise(g, d), 90, 420)*(.05+.03*np.sin(2*np.pi*T(d)/12))
    for _ in range(34):
        t0, f, n = g.uniform(0, d-1.6), g.uniform(2400, 5200), g.integers(2, 7)
        for j in range(n): L = g.uniform(.05, .13); t = T(L); q = np.sin(2*np.pi*np.cumsum(f*(1+g.uniform(-.16, .16)*t/L+.05*np.sin(t*160)))/R)*np.sin(np.pi*t/L)**2*g.uniform(.015, .06); i = int((t0+j*g.uniform(.12, .17))*R); o[i:i+len(q)] += q
    return norm(loop(o, 1.), .3)
def rumble():
    g = rng(9); d = 26.; o = filt(noise(g, d), 40, 160)*.05
    for _ in range(16): q = filt(noise(g, 2.4), 30, 170)*env(2.4, .03, 2.1); i = int(g.uniform(0, d-2.5)*R); o[i:i+len(q)] += q*g.uniform(.2, .8)
    return norm(loop(o, 1.), .45)
def fire(): g = rng(10); d = 5.; o = filt(noise(g, d), 90, 700)*.12*(1+.4*np.sin(2*np.pi*T(d)*.8)); [o.__setitem__(slice(i, i+len(q)), o[i:i+len(q)]+q) for i, q in ((int(g.uniform(0, d-.1)*R), filt(noise(g, .02), 1500)*env(.02, .0005, 260)*g.uniform(.1, .7)) for _ in range(110))]; return norm(loop(o), .4)
SFX = {**{f'rifle{i}':(shot,i,15,3800) for i in range(3)}, **{f'smg{i}':(shot,10+i,30,3400,.28,.7,.25) for i in range(3)}, **{f'lmg{i}':(shot,20+i,24,3000,.32,1.1,.35) for i in range(3)}, 'sniper0':(shot,31,9,4600,.7,1.,.8), 'cannon0':(boom,40,1.6,105,1500,5.5,.1), 'cannon1':(boom,41,1.6,96,1400,5.,.1), 'boom_s0':(boom,50,1.7,120,1500,4.6,.6), 'boom_s1':(boom,51,1.7,105,1300,4.2,.6), 'boom_l0':(boom,60,3.4,82,900,2.1,.9), 'boom_l1':(boom,61,3.4,74,820,1.9,.9), **{f'hmg{i}':(shot,160+i,17,2300,.42,1.5,.45) for i in range(3)}, **{f'mortar{i}':(launch,170+i) for i in range(2)}, **{f'flame{i}':(flame,180+i) for i in range(3)}, 'throw0':(lambda: norm(filt(noise(rng(1), .22), 500, 2600)*np.sin(np.pi*T(.22)/.22)**2, .25),),
 **{f'sabre{i}':(clash,70+i) for i in range(3)}, 'ricochet0':(ricochet,80), 'ricochet1':(ricochet,81), 'collapse0':(collapse,90), 'collapse1':(collapse,91), 'tree0':(crack,95), 'hooves':(hooves,97), 'neigh0':(neigh,98), 'cry0':(voice,100,175,.34), 'cry1':(voice,101,140,.42,(560,980,2400)), 'cry2':(voice,102,205,.28,(720,1180,2600)), 'engine_track':(engine,110,31,3.,1.,.55), 'engine_wheel':(engine,111,46,3.,.5,0), 'plane':(plane,), 'whistle':(whistle,), **{f'order{i}':(order,120+i) for i in range(3)}, **{f'attack{i}':(attack,130+i) for i in range(3)}, 'horn0':(lambda: m_call(),), 'click':(click,880), 'error':(lambda: norm(np.sign(np.sin(2*np.pi*155*T(.16)))*np.exp(-T(.16)*14), .2),), 'build':(hammer,), 'birds':(birds,), 'rumble':(rumble,), 'fire':(fire,)}
# ---------------------------------------------------------------- musique
hz = lambda n: 440*2**((n-69)/12)
def hall(x, seed=1, d=2.8, w=.33): g = rng(seed); ir = np.stack([filt(noise(g, d), 180, 5200)*np.exp(-T(d)*2.5)*np.minimum(T(d)/.02, 1) for _ in (0, 1)], 1); ir /= np.sqrt((ir**2).sum(0)); return x+w*np.stack([fftconvolve(x[:,c], ir[:,c])[:len(x)] for c in (0, 1)], 1)
def adsr(n, a, r): e = np.minimum(np.arange(n)/(a*R), 1); k = min(int(r*R), n); e[n-k:] *= np.linspace(1, 0, k)**1.5; return e
def strings(f, d, v, g, bright=2400, a=.12):
    n = int((d+.25)*R); t = np.arange(n)/R; o = np.zeros((n, 2))
    for i in range(5): df = f*(1+(i-2)*.0021+.0006*g.normal()); p = df*t+g.random()+.0032*f/200*np.sin(2*np.pi*(5+.3*i)*t); s = 2*(p % 1)-1; pan = .5+(i-2)*.16; o[:,0] += s*(1-pan); o[:,1] += s*pan
    return filt(o, 60, min(bright*(.6+.6*v), 9000))*adsr(n, a, .25)[:,None]*v*.22
def pizz(f, d, v, g): t = T(.6); x = sum(np.sin(2*np.pi*f*k*t)*np.exp(-t*(7+k*3.2))/k for k in range(1, 8)); return np.stack([x, x*.85], 1)*v*.42
def brass(f, d, v, g):
    n = int((d+.12)*R); t = np.arange(n)/R; e = adsr(n, .045, .12); vib = .004*np.sin(2*np.pi*5.2*t)*np.clip((t-.25)*4, 0, 1); p = 2*np.pi*np.cumsum(f*(1+vib-.012*np.exp(-t*40)))/R; m = (1.1+2.4*v)*e*(.75+.25*np.exp(-t*3)); x = np.sin(p+m*np.sin(p))+.35*np.sin(p*1.003+m*.8*np.sin(p*1.003+.4)); return np.stack([x*.75, x], 1)*e[:,None]*v*.34
def horn(f, d, v, g): return filt(brass(f, d, v*.8, g), 60, 1300)*1.35
def flute(f, d, v, g): n = int((d+.1)*R); t = np.arange(n)/R; p = 2*np.pi*f*t+.12*np.sin(2*np.pi*5.4*t); x = np.sin(p)+.22*np.sin(2*p)+.07*np.sin(3*p)+filt(g.standard_normal(n), f*.9, f*2.2)*.05; return np.stack([x, x*.7], 1)*adsr(n, .06, .1)[:,None]*v*.3
def timp(f, d, v, g): t = T(1.5); x = sum(np.sin(2*np.pi*f*k*t*(1+.03*np.exp(-t*30)))*np.exp(-t*(2.6+k))*a for k, a in ((1,1),(1.5,.55),(1.99,.35),(2.44,.2)))+filt(g.standard_normal(len(t)), 60, 500)*np.exp(-t*38)*.5; return np.stack([x, x], 1)*v*.62
def snare(f, d, v, g): t = T(.24); x = filt(g.standard_normal(len(t)), 900, 7500)*np.exp(-t*24)*.7+np.sin(2*np.pi*190*t)*np.exp(-t*42)*.5; return np.stack([x*.9, x], 1)*v*.42
def cymb(f, d, v, g): t = T(3.); x = filt(g.standard_normal(len(t)), 3200)*np.exp(-t*1.7)*np.minimum(t/.004, 1); return np.stack([x, x[::1]*.9], 1)*v*.28
def gran(f, d, v, g): t = T(1.1); x = filt(g.standard_normal(len(t)), 30, 140)*np.exp(-t*5)*2.5+np.sin(2*np.pi*np.cumsum(48+45*np.exp(-t*25))/R)*np.exp(-t*4.5); return np.stack([x, x], 1)*v*.6
class Score:
    def __init__(s, bpm, beats, seed): s.b = 60/bpm; s.n = int(beats*s.b*R); s.x = np.zeros((s.n+4*R, 2)); s.g = rng(seed); s.c = {}
    def play(s, ins, n, t, d, v=.6):
        k = (ins.__name__, n, round(d, 3), round(v, 2)); c = s.c.setdefault(k, []); (c.append(ins(hz(n), d*s.b, v, s.g)) if len(c) < 2 else None); y = c[s.g.integers(len(c))]; i = max(0, int((t*s.b+s.g.normal(0, .004))*R)); y = y[:len(s.x)-i]; s.x[i:i+len(y)] += y
    def out(s, lp=True, w=.33):
        x = hall(s.x, w=w)
        if lp: x[:4*R] += x[s.n:s.n+4*R]; x = x[:s.n]
        return drive(x/np.abs(x).max()*.95, 1.1)*.9
CH = {'Dm':(50,53,57), 'Bb':(46,50,53), 'Gm':(43,46,50), 'A':(45,49,52), 'F':(41,45,48), 'C':(48,52,55), 'Am':(45,48,52), 'Eb':(51,55,58), 'D':(50,54,57), 'G':(43,47,50), 'Em':(52,55,59), 'Cm':(48,51,55), 'Ab':(44,48,51), 'Fm':(41,44,48), 'Bm':(47,50,54)}
MEL = {'thème':[(62,0,1.5),(65,1.5,.5),(69,2,2),(67,4,1),(65,5,1),(64,6,2),(62,8,1.5),(65,9.5,.5),(70,10,2),(69,12,3),(67,15,1)], 'réponse':[(74,0,1.5),(72,1.5,.5),(70,2,1),(69,3,1),(67,4,2),(65,6,1),(67,7,1),(69,8,2),(64,10,2),(62,12,4)], 'marche':[(62,0,.75),(62,.75,.25),(65,1,.5),(69,1.5,.5),(74,2,1.5),(72,3.5,.5),(70,4,.75),(69,4.75,.25),(67,5,1),(69,6,2),(65,8,.75),(65,8.75,.25),(67,9,.5),(69,9.5,.5),(70,10,1),(67,11,1),(69,12,3)],
 'pastorale':[(69,0,1),(72,1,.5),(74,1.5,.5),(72,2,1),(69,3,1),(67,4,1.5),(65,5.5,.5),(67,6,2),(65,8,1),(69,9,.5),(70,9.5,.5),(69,10,1),(67,11,1),(64,12,1.5),(65,13.5,.5),(62,14,2)],
 'fanfare':[(67,0,.5),(67,.5,.25),(67,.75,.25),(70,1,1),(74,2,1.5),(72,3.5,.5),(70,4,.5),(72,4.5,.5),(74,5,1),(67,6,2),(70,8,.5),(70,8.5,.5),(72,9,1),(74,10,.75),(75,10.75,.25),(74,11,1),(72,12,1),(69,13,1),(67,14,2)],
 'nocturne':[(64,0,3),(62,3,1),(60,4,2),(57,6,2),(59,8,1),(60,9,1),(62,10,2),(59,12,1),(57,13,3)],
 'bravoure':[(60,0,.75),(63,.75,.25),(67,1,1),(72,2,1.5),(70,3.5,.5),(68,4,1),(67,5,1),(65,6,2),(63,8,.75),(65,.75+8,.25),(67,9,1),(70,10,1.5),(68,11.5,.5),(67,12,2),(62,14,2)],
 'fleuve':[(64,0,1.5),(67,1.5,.5),(71,2,1),(69,3,1),(67,4,2),(64,6,2),(62,8,1.5),(64,9.5,.5),(67,10,1),(66,11,1),(64,12,4)],
 'assaut':[(62,0,.5),(62,.5,.5),(69,1,.75),(67,1.75,.25),(65,2,1),(64,3,1),(65,4,.5),(67,4.5,.5),(69,5,1),(70,6,2),(74,8,.5),(72,8.5,.5),(70,9,1),(69,10,1),(67,11,1),(69,12,4)],
 'veille':[(69,0,2),(67,2,2),(64,4,1.5),(65,5.5,.5),(64,6,2),(60,8,2),(62,10,2),(64,12,1),(62,13,1),(60,14,2)]}
def bed(s, ch, t0, bars, ins=strings, v=.35, up=12, **k): [s.play(ins, n+u, t0+i*4, 4, v) for i, c in enumerate(ch[:bars]) for n in CH[c] for u in ((up,) if up else (0,))]
def bass(s, ch, t0, v, pat): [s.play(pizz if pat else strings, CH[c][0]-12, t0+i*4+b, .5 if pat else 4, v) for i, c in enumerate(ch) for b in (pat or (0,))]
def fit(n, c): return min((n+k for k in (0, -1, 1, -2, 2, -3) if any((n+k-x) % 12 == 0 for x in CH[c])), key=lambda q: abs(q-n))
def tune(s, m, ins, t0, v, tr=0, ch=None):
    """`ch` : grille ; les notes tenues sont ramenées à la note d'accord la plus proche."""
    [s.play(ins, fit(n+tr, ch[int((t0+t)//4) % len(ch)]) if ch and d >= 1 else n+tr, t0+t, d*.96, v) for n, t, d in MEL[m]]
def drums(s, t0, bars, v, full):
    for b in range(bars*4):
        t = t0+b; s.play(snare, 60, t, .2, v*(1 if b%2 else .7)); [s.play(snare, 60, t+q, .1, v*.42) for q in ((.5,.75) if b%4 == 3 else (.5,) if b%2 else (.25,.5,.75))]
        if full: b%4 in (0, 2) and s.play(timp, 38 if b%8 < 4 else 33, t, 1, v*1.1); b%8 == 0 and s.play(gran, 30, t, 1, v)
P1, P2, P3 = ['Dm','Dm','Bb','A'], ['Gm','Dm','A','Dm'], ['Dm','C','Bb','A']
def ost(s, ch, t0, v): [s.play(strings, CH[c][j]+o, t0+i*4+k*.5, .32, v*(1.25 if k%4 == 0 else .85)) for i, c in enumerate(ch) for k, (j, o) in enumerate(((0,0),(0,12),(2,0),(0,12),(1,12),(0,12),(2,0),(1,0)))]
def m_menu():
    s = Score(76, 96, 1); ch = P1+P2+P1+P3+P2+P1
    bed(s, ch, 0, 24, v=.26); bass(s, ch, 0, .32, None); tune(s, 'thème', horn, 16, .55); tune(s, 'réponse', horn, 32-16+16, .5, -12); tune(s, 'thème', brass, 48, .5); tune(s, 'thème', strings, 48, .4, 12); tune(s, 'réponse', brass, 64, .55); tune(s, 'réponse', strings, 64, .4, 0); tune(s, 'thème', flute, 80, .4, 12); [s.play(timp, 38, t, 1, .4) for t in range(32, 80, 4)]; [s.play(cymb, 60, t, 3, .5) for t in (48, 64)]; drums(s, 48, 8, .28, True); return s.out()
def stems(seed, bpm, prog, lead, m1, m2, pat=(0, 2), tr=0, full=True):
    """Même grille harmonique : une version calme et une version de combat, fondues en jeu selon l'intensité."""
    a = Score(bpm, 96, seed); bed(a, prog, 0, 24, v=.24); bass(a, prog, 0, .34, pat); up = 12 if lead is flute else 0; tune(a, m1, lead, 16, .38, up, prog); tune(a, m2, horn, 40, .36, tr-12, prog); tune(a, m1, lead, 64, .36, up, prog); [a.play(timp, 38, t, 1, .22) for t in range(0, 96, 8)]
    b = Score(bpm, 96, seed+50); ost(b, prog, 0, .42); bass(b, prog, 0, .5, (0, 1, 2, 3)); drums(b, 0, 24, .5 if full else .32, full); bed(b, prog, 0, 24, horn, .26, 0); [tune(b, m, brass, t, .62, q, prog) for m, t, q in ((m1, 16, 0), (m2, 32, tr), (m1, 64, 0), (m2, 80, tr))]; [b.play(brass, CH[prog[t//4]][0]+u, t, .7, .6) for t in range(0, 96, 16) for u in (0, 7, 12)]; [b.play(cymb, 60, t, 3, .6) for t in range(0, 96, 16)]
    return a.out(), b.out(w=.22)
def m_a(): return stems(3, 92, P1+P2+P3+P2+P1+P2, flute, 'thème', 'réponse')
def m_b(): return stems(4, 104, P3+P1+P2+P1+P3+P2, horn, 'marche', 'thème')
def m_c():  # 6/8 pastoral en ré mineur puis chevauchée : cordes pincées, flûte, cor
    return stems(5, 84, ['Dm','F','C','Gm','Bb','F','Gm','A']*2+P2+P3, flute, 'pastorale', 'réponse', pat=(0, 1.5, 3))
def m_d(): return stems(8, 116, ['Gm','Eb','Bb','F','Gm','Eb','C','D']*2+['Gm','F','Eb','D','Gm','Eb','D','Gm'], horn, 'fanfare', 'nocturne', pat=(0, 1, 2, 3), tr=-2)
def m_e(): return stems(9, 72, ['Am','F','Dm','Em','Am','C','G','Em']*2+['F','G','Am','Em','F','Dm','Em','Am'], strings, 'nocturne', 'pastorale', tr=-5, full=False)
def m_f(): return stems(12, 108, ['Cm','Ab','Fm','G','Cm','Eb','Ab','G']*2+['Fm','Cm','Ab','G','Cm','Fm','G','Cm'], horn, 'bravoure', 'marche', pat=(0, 1, 2, 3), tr=-2)
def m_g(): return stems(13, 80, ['Em','C','G','D','Em','C','Bm','Em']*2+['C','D','Em','Bm','C','G','D','Em'], flute, 'fleuve', 'pastorale', pat=(0, 1.5, 3), tr=2, full=False)
def m_h(): return stems(14, 122, ['Dm','Bb','Gm','A','Dm','C','Bb','A']*2+['Gm','A','Dm','Bb','Gm','Dm','A','Dm'], brass, 'assaut', 'fanfare', pat=(0, 1, 2, 3))
def m_i(): return stems(15, 70, ['Am','Em','F','C','Dm','Am','Em','Am']*2+['F','C','Dm','Em','Am','F','Em','Am'], strings, 'veille', 'nocturne', pat=(0, 2), tr=0, full=False)
def m_call(): s = Score(100, 5, 11); [s.play(horn, n+u, t, d, .7) for n, t, d in ((62,0,.4),(62,.5,.4),(69,1,1.4),(74,2.5,2.2)) for u in (0, -12)]; return s.out(False)
def m_win(): s = Score(96, 20, 6); bed(s, ['D','G','A','D'], 0, 4, brass, .32, 0); bed(s, ['D','G','A','D'], 0, 4, v=.3); [s.play(brass, n, t, d, .6) for n, t, d in ((62,0,.75),(66,.75,.25),(69,1,1),(74,2,2),(71,4,1),(74,5,1),(79,6,2),(76,8,1),(73,9,1),(76,10,2),(78,12,4))]; drums(s, 0, 4, .4, True); s.play(cymb, 60, 12, 3, .8); return s.out(False)
def m_lose(): s = Score(58, 16, 7); bed(s, ['Dm','Gm','A','Dm'], 0, 4, v=.34); bass(s, ['Dm','Gm','A','Dm'], 0, .4, None); [s.play(horn, n, t, d, .45) for n, t, d in ((62,0,2),(65,2,2),(62,4,1),(58,5,3),(57,8,2),(61,10,2),(62,12,4))]; [s.play(timp, 38, t, 1, .35) for t in (0,4,8,12)]; return s.out(False)
MUS = {'menu':m_menu, 'a':m_a, 'b':m_b, 'c':m_c, 'd':m_d, 'e':m_e, 'f':m_f, 'g':m_g, 'h':m_h, 'i':m_i, 'victoire':m_win, 'defaite':m_lose}
def ogg(name, x, q): p = subprocess.run(['ffmpeg','-y','-loglevel','error','-f','f32le','-ar',str(R),'-ac',str(1 if x.ndim == 1 else 2),'-i','-','-c:a','libvorbis','-q:a',str(q),f'{OUT}/{name}.ogg'], input=x.astype('<f4').tobytes(), check=True); print(name, round(len(x)/R, 1), 's', flush=True)
def go(n):
    if n in SFX: f, *a = SFX[n]; ogg(n, f(*a), 4)
    else: r = MUS[n](); [ogg(f'musique_{n}{s}', x, 4) for s, x in (zip(('_calme','_combat'), r) if isinstance(r, tuple) else (('', r),))]
def main(f=()):
    n = [k for k in [*MUS, *SFX] if not f or any(a in k for a in f)]
    with Pool(4) as p: p.map(go, n, 1)
if __name__ == '__main__': main(sys.argv[1:])
