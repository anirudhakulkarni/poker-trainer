import sys, numpy as np
from PIL import Image
out=sys.argv[1]; scale=float(sys.argv[2]); ims=[]
for f in sys.argv[3:]:
    im=Image.open(f).convert('RGB'); a=np.array(im).astype(int)
    sat=(a.max(axis=2)-a.min(axis=2))>60
    rows=np.where(sat[:,100:-100].mean(axis=1)>0.03)[0]
    rows=[r for r in rows if 80<r<a.shape[0]-80]
    blocks=[]
    for r in rows:
        if blocks and r-blocks[-1][1]<40: blocks[-1][1]=r
        else: blocks.append([r,r])
    for b in blocks:
        if b[1]-b[0]<40: continue
        c=im.crop((50,max(0,b[0]-6),a.shape[1]-50,min(a.shape[0],b[1]+48)))
        c=c.resize((int(c.width*scale),int(c.height*scale)),Image.LANCZOS); ims.append(c)
W=max(i.width for i in ims); H=sum(i.height for i in ims)
o=Image.new('RGB',(W,H),'white'); y=0
for i in ims: o.paste(i,(0,y)); y+=i.height
o.save(out); print(o.size)
