import sys, re, json, numpy as np
from PIL import Image
R='AKQJT98765432'
PAL={'red':(232,32,40),'pink':(240,155,160),'black':(28,28,28),'gray':(150,150,150),'white':(252,252,252),'lgray':(192,192,192)}
names=list(PAL); P=np.array([PAL[k] for k in names],dtype=float)
OVERRIDE={'p489':(160,1064,471,1373),'p565':(165,1066,144,1045),'p566':(199,1078,144,1024)}
def bounds(a,key=None):
    if key in OVERRIDE: return OVERRIDE[key]
    h,w,_=a.shape
    nw=(a.astype(int).sum(axis=2)<735)
    band=nw[:,170:980].mean(axis=1)
    y0=None
    for y in range(100,h-300):
        if band[y]>0.85:
            y0=y;break
    ys=[y for y in range(y0,min(h,y0+960)) if band[y]>0.85]
    y1=ys[-1]+1
    colf=nw[y0:y1].mean(axis=0)
    xs=np.where(colf>0.7)[0]
    xs=xs[(xs>100)&(xs<1130)]
    x0,x1=xs.min(),xs.max()+1
    return x0,x1,y0,y1
def label(i,j):
    if i==j: return R[i]+R[j]
    if j>i: return R[i]+R[j]+'s'
    return R[j]+R[i]+'o'
def combos(l): return 6 if len(l)==2 else (4 if l[2]=='s' else 12)
def analyze(f, ymargins=((0.07,0.21),(0.79,0.93)), xm=0.05):
    a=np.array(Image.open(f).convert('RGB')).astype(float)
    x0,x1,y0,y1=bounds(a,f.split('/')[-1].split('.')[0])
    cw=(x1-x0)/13; ch=(y1-y0)/13
    cells={}
    for i in range(13):
        for j in range(13):
            cx0=x0+j*cw; cy0=y0+i*ch
            rows=[]
            for (u,v) in ymargins:
                rows+=list(range(int(cy0+u*ch),int(cy0+v*ch)))
            xa=int(cx0+xm*cw); xb=int(cx0+(1-xm)*cw)
            px=a[rows][:,xa:xb].reshape(-1,3)
            d=((px[:,None,:]-P[None,:,:])**2).sum(axis=2)
            k=d.argmin(axis=1)
            fr=np.bincount(k,minlength=len(names))/len(k)
            dd={n:float(fr[t]) for t,n in enumerate(names)}
            dd['gray']+=dd.pop('lgray')
            cells[label(i,j)]={n:round(v,3) for n,v in dd.items()}
    return (x0,x1,y0,y1),cells
if __name__=='__main__':
    f=sys.argv[1]
    b,cells=analyze(f)
    tot={n:0 for n in ['red','pink','black','gray','white']}; inr=0
    for l,c in cells.items():
        for n in tot: tot[n]+=c[n]*combos(l)
    print(f,b)
    s=sum(tot[n] for n in names if n!='white')
    print({n:round(tot[n]/1326*100,1) for n in names}, 'in-range-norm', {n:round(tot[n]/s*100,1) for n in names if n!='white'})
