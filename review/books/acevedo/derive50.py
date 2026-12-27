import json, re, sys
sys.path.insert(0,'.')
from rangefmt import compress
res={int(k):v for k,v in json.load(open('results2.json')).items()}
R='AKQJT98765432'
ALL=[]
for i in range(13):
    for j in range(13):
        ALL.append(R[i]*2 if i==j else ((R[i]+R[j]+'s') if j>i else (R[j]+R[i]+'o')))
def cmb(h): return 6 if len(h)==2 else (4 if h[2]=='s' else 12)
def expand(tok):
    tok=tok.strip(); out=[]
    if not tok: return out
    if '-' in tok:
        a,b=tok.split('-')
        if len(a)==2: # pairs
            for k in range(R.index(a[0]),R.index(b[0])+1): out.append(R[k]*2)
        else:
            for k in range(R.index(a[1]),R.index(b[1])+1): out.append(a[0]+R[k]+a[2])
    elif tok.endswith('+'):
        t=tok[:-1]
        if len(t)==2:
            for k in range(0,R.index(t[0])+1): out.append(R[k]*2)
        else:
            for k in range(R.index(t[0])+1,R.index(t[1])+1): out.append(t[0]+R[k]+t[2])
    else: out.append(tok)
    return out
def parse(s):
    out=[]
    for part in re.split(r'[;,]',s): out+=expand(part)
    return out
app={}
cur=None
for l in open(__import__('os').path.join(__import__('os').path.dirname(__import__('os').path.abspath(__file__)),'../../..','assets/charts_9max.txt')):
    l=l.strip()
    if l.endswith(' opening range'): cur=l.split()[0]; app[cur]={h:0.0 for h in ALL}; continue
    if cur and l.startswith('Always raise'): 
        for h in parse(l.split(': ',1)[1]): app[cur][h]=1.0
    elif cur and l.startswith('Half fold, half raise'):
        for h in parse(l.split(': ',1)[1]): app[cur][h]=0.5
    elif l.startswith('Every other'): cur=None
mtt={'UTG':(138,139),'UTG1':(134,135),'MP':(130,131),'LJ':(126,127),'HJ':(122,123),'CO':(118,119),'BTN':(114,115)}
def f(n,h): c=res[n]['cells'][h]; return c['red']/(1-c['white']) if c['white']<0.5 else 0
fac={'UTG':(15.8,15.2,14.1),'UTG1':(17.6,16.5,16.6),'MP':(20.6,19.0,18.8),'LJ':(23.6,23.0,22.5),'HJ':(28.6,28.2,28.0),'CO':(36.4,36.9,37.1),'BTN':(50.9,54.4,55.6)}
out={}
for p,(a,b) in mtt.items():
    app_pct=sum(app[p][h]*cmb(h) for h in ALL)/13.26
    f40,f60,f80=fac[p]; factor=((f40+f60)/2)/f80
    target=app_pct*factor
    score={h:0.5*(f(a,h)+f(b,h))+0.25*app[p][h]+0.001*(1 if h.endswith('s') or len(h)==2 else 0) for h in ALL}
    order=sorted(ALL,key=lambda h:-score[h])
    need=target*13.26; acc=0; chosen={}
    for h in order:
        if acc>=need-0.01: break
        take=min(1.0,(need-acc)/cmb(h))
        chosen[h]=take; acc+=take*cmb(h)
    full=[h for h,v in chosen.items() if v>=0.75]; half=[h for h,v in chosen.items() if 0.25<=v<0.75]
    added=[h for h in full+half if app[p][h]==0]; dropped=[h for h in ALL if app[p][h]>0 and chosen.get(h,0)<0.25]
    out[p]={'app100':round(app_pct,1),'factor':round(factor,3),'target':round(target,1),'full':compress(full),'half':compress(half),'added':compress(added),'dropped':compress(dropped),
            'mtt50':round((f40+f60)/2,1)}
    print(p,out[p])
json.dump(out,open('derived50.json','w'))
