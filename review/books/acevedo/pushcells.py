import sys, numpy as np, os
from PIL import Image
R='AKQJT98765432'
def lab(i,j):
    if i==j: return R[i]*2
    return (R[i]+R[j]+'s') if j>i else (R[j]+R[i]+'o')
for pg in sys.argv[1:]:
    im=Image.open(f'r2/p{pg}.png').convert('RGB'); a=np.array(im).astype(int)
    # frame bounds: dark gray frame region
    dark=(a.sum(axis=2)<450)
    rows=np.where(dark[:,100:-100].mean(axis=1)>0.5)[0]; rows=rows[rows>100]
    y0=rows.min(); y1=rows.max()+1
    cols=np.where(dark[y0:y1].mean(axis=0)>0.5)[0]; x0=cols.min(); x1=cols.max()+1
    W=x1-x0; H=W*720/682
    lab_w=W*32/682; cell=W*50/682; hdr=H*32/720
    os.makedirs(f'cells/{pg}',exist_ok=True)
    info=[]
    for i in range(13):
        for j in range(13):
            cx0=x0+lab_w+j*cell; cy0=y0+hdr+i*cell
            c=a[int(cy0+cell*0.12):int(cy0+cell*0.88), int(cx0+cell*0.12):int(cx0+cell*0.88)]
            med=np.median(c.reshape(-1,3),axis=0)
            # classify background
            bg='red' if med[0]>150 and med[1]<90 else ('black' if med.sum()<200 else 'other')
            ink=(c.min(axis=2)>150)  # white digits
            b=np.where(ink,0,255).astype(np.uint8)
            img=Image.fromarray(b).resize((b.shape[1]*4,b.shape[0]*4),Image.NEAREST)
            pad=Image.new('L',(img.width+80,img.height+80),255); pad.paste(img,(40,40))
            pad.save(f'cells/{pg}/{lab(i,j)}.png')
            info.append((lab(i,j),bg,int(ink.sum())))
    with open(f'cells/{pg}/info.txt','w') as fh:
        for t in info: fh.write('\t'.join(map(str,t))+'\n')
    print(pg,(x0,x1,y0,y1),sum(1 for t in info if t[1]=='black'),sum(1 for t in info if t[1]=='red'),sum(1 for t in info if t[1]=='other'))
