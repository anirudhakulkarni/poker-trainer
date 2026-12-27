import sys, numpy as np
sys.path.insert(0,'/private/tmp/claude-501/s/330229368997/scratchpad/books')
from PIL import Image
from extract import bounds
scale=float(sys.argv[1]); out=sys.argv[2]
ims=[]
for f in sys.argv[3:]:
    im=Image.open(f).convert('RGB'); a=np.array(im)
    x0,x1,y0,y1=bounds(a,f.split('/')[-1].split('.')[0])
    c=im.crop((max(0,x0-20),y0-5,min(a.shape[1],x1+20),min(a.shape[0],y1+90)))
    c=c.resize((int(c.width*scale),int(c.height*scale)),Image.LANCZOS)
    ims.append(c)
W=sum(i.width for i in ims); H=max(i.height for i in ims)
o=Image.new('RGB',(W,H),'white'); x=0
for i in ims: o.paste(i,(x,0)); x+=i.width
o.save(out)
