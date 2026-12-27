import sys, numpy as np
from PIL import Image
def grid_bounds(a):
    h,w,_=a.shape
    nonwhite = (a.astype(int).sum(axis=2) < 690)
    rowfrac = nonwhite.mean(axis=1)
    good = rowfrac > 0.45
    # longest run
    best=(0,0); s=None
    for y in range(h+1):
        g = good[y] if y<h else False
        if g and s is None: s=y
        if not g and s is not None:
            if y-s > best[1]-best[0]: best=(s,y)
            s=None
    y0,y1=best
    colfrac = nonwhite[y0:y1].mean(axis=0)
    xs=np.where(colfrac>0.5)[0]
    return xs.min(), xs.max()+1, y0, y1
for f in sys.argv[1:]:
    a=np.array(Image.open(f).convert('RGB'))
    x0,x1,y0,y1=grid_bounds(a)
    g=a[y0:y1,x0:x1].reshape(-1,3)//32*32+16
    vals,counts=np.unique(g,axis=0,return_counts=True)
    idx=np.argsort(-counts)[:14]
    print(f,(x0,x1,y0,y1),(x1-x0)/13,(y1-y0)/13)
    for i in idx: print('   ',tuple(vals[i]),round(counts[i]/len(g)*100,1))
