"""Relevé d'une ville sur une photo aérienne ancienne, déjà géoréférencée et servie en tuiles Web Mercator.
Photo redressée selon la trame des rues ; rues et grands bâtiments saisis à la main ; petites maisons détectées : un rectangle homogène, bordé d'ombre des deux côtés opposés au soleil et aligné sur la trame locale.
Dépendances : numpy, opencv-python-headless."""
import math,struct,time,urllib.request
from concurrent.futures import ThreadPoolExecutor
from multiprocessing import get_context
from pathlib import Path
import cv2,numpy as np
cv2.setNumThreads(0) # OpenCV se bloque sinon après un fork
CACHE=Path('/tmp/photo1942');M=.75;AGENT={'User-Agent':'Mozilla/5.0'}
pts=lambda s:[tuple(map(float,q.split())) for q in s.split(',')]
items=lambda s:[q for q in s.replace('\n',';').split(';') if q]
I=lambda l:np.array(l).round().astype(int)
def world(lat,lon,z): n=256*2**z;return (lon+180)/360*n,(1-math.asinh(math.tan(math.radians(lat)))/math.pi)/2*n
def fetch(url,name):
    f=CACHE/name;CACHE.mkdir(exist_ok=True)
    if not f.exists(): f.write_bytes(urllib.request.urlopen(urllib.request.Request(url,headers=AGENT),timeout=30).read());time.sleep(.2)
    return cv2.imdecode(np.frombuffer(f.read_bytes(),np.uint8),1)
def mosaic(url,z,x0,y0,x1,y1,tag):
    q=[(x,y) for y in range(y0,y1+1) for x in range(x0,x1+1)]
    with ThreadPoolExecutor(3) as p: t=list(p.map(lambda c:fetch(url.format(z=z,x=c[0],y=c[1]),f'{tag}_{z}_{c[0]}_{c[1]}'),q))
    n=x1-x0+1;return np.vstack([np.hstack(t[i:i+n]) for i in range(0,len(t),n)])
def tiles(lat,lon,size,out):
    """Relief Terrarium pour le binaire `lieu` : tuile d'origine, largeur en pixels, puis RVB."""
    r=size*.7072+10;dy,dx=r/111132,r/(111320*math.cos(math.radians(lat)));a,b=world(lat+dy,lon-dx,14),world(lat-dy,lon+dx,14);c=[int((a[0]-1)//256),int((a[1]-1)//256),int((b[0]+1)//256),int((b[1]+1)//256)]
    m=mosaic('https://s3.amazonaws.com/elevation-tiles-prod/terrarium/{z}/{x}/{y}.png',14,*c,'relief');Path(out).write_bytes(struct.pack('<3q',c[0],c[1],m.shape[1])+m[:,:,::-1].tobytes())
class Photo:
    """Cadre carré de `side` pixels de 0,75 m, centré sur (lat, lon), axe des x au cap `cap` (degrés, sens horaire depuis l'est)."""
    def __init__(s,lat,lon,cap,side,url,z=17):
        s.lat,s.lon,s.cap,s.side,s.url,s.z=lat,lon,cap,side,url,z;c=world(lat,lon,z);k=M/(156543.03392*math.cos(math.radians(lat))/2**z);a=math.radians(cap);R=k*np.array([[math.cos(a),-math.sin(a)],[math.sin(a),math.cos(a)]]);s.T=np.c_[R,np.array(c)-R@[side/2,side/2]]
    def frame(s):
        """Photo redressée, en gris."""
        q=(s.T@np.array([[0,0,1],[s.side,0,1],[0,s.side,1],[s.side,s.side,1]]).T);a,b=(q.min(1)//256).astype(int),(q.max(1)//256).astype(int);m=cv2.cvtColor(mosaic(s.url,s.z,a[0],a[1],b[0],b[1],'photo'),cv2.COLOR_BGR2GRAY);T=s.T.copy();T[:,2]-=a*256
        return cv2.warpAffine(m,T,(s.side,s.side),flags=cv2.INTER_CUBIC|cv2.WARP_INVERSE_MAP)
    def ll(s,l):
        """Cadre vers latitude et longitude, au format d'Overpass."""
        q=s.T@np.c_[np.array(l,float),np.ones(len(l))].T;n=256*2**s.z;return [dict(lat=round(math.degrees(math.atan(math.sinh(math.pi*(1-2*y/n)))),6),lon=round(x/n*360-180,6)) for x,y in q.T]
    @staticmethod
    def inside(p,l): return cv2.pointPolygonTest(np.array(l,np.float32),(float(p[0]),float(p[1])),False)>0
    @staticmethod
    def trees(img,zones,gap=9):
        """Houppiers : creux sombres des parcs, espacés de `gap` pixels."""
        g=cv2.GaussianBlur(img,(0,0),2.5);k=np.zeros_like(img)
        for z in zones: cv2.fillPoly(k,[I(z)],1)
        y,x=np.nonzero((k>0)&(g<75)&(g==cv2.erode(g,np.ones((gap,gap)))));return list(zip(x.tolist(),y.tolist()))
    @staticmethod
    def check(img,small,large,streets,out):
        c=cv2.cvtColor(img,cv2.COLOR_GRAY2BGR);cv2.polylines(c,[I(b) for b in small],True,(60,200,255),1);cv2.polylines(c,[I(r) for q in large for r in q],True,(60,60,255),2)
        for _,l in streets: cv2.polylines(c,[I(l)],False,(255,160,0),2)
        cv2.imwrite(out,c)
SIZES=[(w,h) for w in (9,12,16,21,28) for h in (9,12,16,21,28) if max(w,h)/min(w,h)<=3.2 and w*h>=140]
def scan(q):
    """Rectangles candidats d'une orientation : (note, x, y, largeur, hauteur, angle)."""
    a,n,ban,th,sun=q;zone=(np.abs((th-a+45)%90-45)<=2.6)&(ban==0);S=len(n);D=int(S*1.42);out=[]
    if zone.sum()<300: return out
    c,s=np.cos(np.radians(a)),np.sin(np.radians(a));R=np.array([[c,s,D/2-(c+s)*S/2],[-s,c,D/2-(c-s)*S/2]]);W=cv2.warpAffine(n,R,(D,D));s1,s2=(cv2.integral(v,sdepth=cv2.CV_64F).ravel() for v in (W,W*W));sx=cv2.integral(cv2.warpAffine(ban,R,(D,D),borderValue=1,flags=0)).ravel()
    y,x=np.nonzero(zone[::2,::2]);at=(R@np.stack([x*2,y*2,np.ones(len(x))])).round().astype(np.int64);u,v=R[:,:2]@np.array(sun);wu,wv,T=abs(u)+.25,abs(v)+.25,D+1
    for w,h in SIZES:
        o=(at[1]-h//2)*T+at[0]-w//2
        def box(t,x,y,w,h): i=o+y*T+x;return (t[i+h*T+w]-t[i+h*T]-t[i+w]+t[i])/(w*h)
        ok=box(sx,0,0,w,h)<=.04;o=o[ok];p=at[:,ok];m=box(s1,0,0,w,h);dev=np.sqrt(np.maximum(box(s2,0,0,w,h)-m*m,0))
        dark=lambda k,far,near:m-(near if k>0 else far) # soleil du côté positif : ombre du côté négatif
        A=dark(u,box(s1,w-1,0,5,h),box(s1,-4,0,5,h));B=dark(v,box(s1,0,h-1,w,5),box(s1,0,-4,w,5));lit=np.abs((box(s1,w,0,3,h) if u>0 else box(s1,-3,0,3,h))-m)+np.abs((box(s1,0,h,w,3) if v>0 else box(s1,0,-3,w,3))-m)
        k=(np.minimum(A,1.8)*wu+np.minimum(B,1.8)*wv)/(wu+wv)-.75*dev+.18*lit+.1*np.log(w*h/100);g=(k>.42)&(m>-1.1)&(m<1.05);px,py=p[0,g]-w//2+w/2-R[0,2],p[1,g]-h//2+h/2-R[1,2];out+=zip(k[g],c*px-s*py,s*px+c*py,[w]*g.sum(),[h]*g.sum(),[a]*g.sum())
    return out
def houses(img,streets,void,sun,gap=3):
    """Petites maisons, les mieux notées d'abord, à `gap` pixels au moins les unes des autres. `sun` : direction du soleil dans le cadre."""
    f=img.astype(np.float32);m=cv2.blur(f,(121,121));n=np.clip((f-m)/np.sqrt(np.maximum(cv2.blur(f*f,(121,121))-m*m,60)),-2.2,2.2);ban=np.zeros(img.shape,np.uint8) # contraste local
    for p in void: cv2.fillPoly(ban,[I(p)],1)
    for w,l in streets: cv2.polylines(ban,[I(l)],False,1,int(w/M)+7)
    g=cv2.GaussianBlur(f,(0,0),1.2);x,y=cv2.Sobel(g,5,1,0),cv2.Sobel(g,5,0,1);k,t=np.minimum(np.hypot(x,y),60),4*np.arctan2(y,x);low=lambda a:cv2.GaussianBlur(cv2.resize(a,None,fx=.25,fy=.25,interpolation=cv2.INTER_AREA),(0,0),11)
    th=cv2.resize(np.degrees(np.arctan2(low(k*np.sin(t)),low(k*np.cos(t))))/4,img.shape[::-1],interpolation=cv2.INTER_NEAREST) # trame locale
    with get_context('fork').Pool() as p: c=sorted(sum(p.map(scan,[(a,n,ban,th,sun) for a in range(-45,45,5)],chunksize=1),[]),reverse=True)
    occ=np.zeros(img.shape,np.uint8);out=[]
    for _,x,y,w,h,a in c:
        b,e=(cv2.boxPoints(((x,y),(w+d,h+d),a)) for d in (0,gap*2));o=np.maximum(e.min(0).astype(int)-1,0);z=occ[o[1]:int(e[:,1].max())+2,o[0]:int(e[:,0].max())+2];k=np.zeros_like(z);cv2.fillPoly(k,[I(e-o)],1)
        if (z&k).any(): continue
        cv2.fillPoly(z,[I(b-o)],1);out.append(b)
    return out
