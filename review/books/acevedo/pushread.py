import numpy as np, json
from PIL import Image
R='AKQJT98765432'
def glyph(pg,h):
    b=np.array(Image.open(f'cells/{pg}/{h}.png').convert('L'))<128
    ys,xs=np.where(b)
    if len(ys)<15: return None
    g=b[ys.min():ys.max()+1, xs.min():xs.max()+1].astype(np.uint8)*255
    return np.array(Image.fromarray(g).resize((12,16),Image.BILINEAR)).astype(float).flatten()/255
known={'Q4s':9,'Q3s':7,'Q2s':5,'J6s':7,'J5s':5,'J4s':4,'J3s':3,'T6s':6,'T5s':3,'T4s':2,'93s':1,'Q8o':8,'J8o':6,'T8o':5,'98o':4,'K5o':9,'K4o':8,'K3o':7,'K2o':5,'Q7o':6,'J7o':4,'Q6o':5,'Q5o':4,'Q4o':3,'T5o':1,'J6o':2}
T=[(v,glyph('299',h)) for h,v in known.items()]
known305={'A6s':8,'A4s':9,'A3s':8,'A2s':8,'K8s':7,'K6s':6,'K4s':5,'K3s':4,'Q8s':6,'Q7s':5,'Q5s':4,'Q4s':3,'KJo':9,'QJo':7,'J8s':6,'J7s':4,'KTo':7,'QTo':6,'JTo':5,'T3s':2,'A9o':8,'K9o':5,'98s':9,'97s':6,'A8o':8,'A7o':6,'A6o':5,'A5o':6,'A4o':5,'A3o':4,'A2o':3,'22':9,'K8o':4,'Q8o':3,'94o':1,'87o':3}
T+=[(v,glyph('305',h)) for h,v in known305.items()]
def info(pg):
    d={}
    for l in open(f'cells/{pg}/info.txt'):
        h,bg,ink=l.split(); d[h]=(bg,int(ink))
    return d
pos={'298':'SB','299':'BN','300':'CO','301':'HJ','302':'LJ','303':'UTG+2','304':'UTG+1','305':'UTG'}
out={}
for pg,p in pos.items():
    inf=info(pg); res={}
    for h,(bg,ink) in inf.items():
        g=glyph(pg,h)
        if g is None:
            res[h]=10 if bg=='black' else 0   # black: push up to 10bb (chart max); red blank: never
            continue
        ds=sorted((np.abs(g-t).sum(),v) for v,t in T)
        res[h]=ds[0][1]; 
        if ds[0][0]>30 or (len(ds)>1 and ds[1][1]!=ds[0][1] and ds[1][0]-ds[0][0]<4): res[h]=('?',ds[0][1],round(ds[0][0],1))
    out[p]=res
    unsure=[(h,v) for h,v in res.items() if isinstance(v,tuple)]
    print(p,'unsure',unsure)
json.dump(out,open('push.json','w'))
# check against known
print({h:out['BN'][h] for h in known if out['BN'][h]!=known[h]})
