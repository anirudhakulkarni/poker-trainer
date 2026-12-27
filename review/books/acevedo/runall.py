import json, re, itertools, sys
sys.path.insert(0,'.')
from extract import analyze, combos
from rangefmt import compress
caps={int(k):v for k,v in json.load(open('captions.json')).items()}
BLACK_RAISE={47}
SKIP={27,53,54,55,88,89,90,91,92,93,94,95,337,338,339,340}
def parse(cap):
    parts=[p.strip(' /') for p in cap.split('•')]
    title=parts[0]; acts=[]
    for p in parts[1:]:
        m=re.match(r'^(.*?)[:\s]+(\d+(?:\.\d+)?)%',p)
        if m: acts.append((m.group(1).strip(),float(m.group(2))))
    return title,acts
res={}
for n in sorted(caps):
    if n<28 or n in SKIP or n>348: continue
    pg=caps[n]['page']
    try:
        b,cells=analyze(f'r2/p{pg}.png')
    except Exception as e:
        print('ERR',n,pg,e); continue
    title,acts=parse(caps[n]['caption'])
    tot={c:0.0 for c in ['red','pink','black','gray','white']}
    for l,c in cells.items():
        for k in tot: tot[k]+=c[k]*combos(l)
    inr=sum(v for k,v in tot.items() if k!='white')
    pct={k:(tot[k]/inr*100 if inr else 0) for k in tot if k!='white'}
    white=tot['white']/1326*100
    # rule-based assignment
    mapping={'gray':'Fold'}
    names_=[a[0] for a in acts]
    def isfold(a): return a.lower().startswith('fold')
    def ispassive(a):
        al=a.lower(); return al.startswith('call') or al.startswith('limp') or al.startswith('check')
    aggr=[a for a in names_ if not isfold(a) and not ispassive(a)]
    pas=[a for a in names_ if ispassive(a)]
    if n in BLACK_RAISE:
        for a in aggr: mapping['black']=a
    else:
        for a in pas: mapping['black']=a
        if len(aggr)>=2:
            for a in aggr:
                if 'all-in' in a.lower(): mapping['pink']=a
                else: mapping['red']=a
        elif len(aggr)==1:
            mapping['pink' if pct['pink']>pct['red'] else 'red']=aggr[0]
    if len(pas)==1 and len(aggr)==0 and pct['black']<0.5:
        # passive-only chart drawn in another colour
        c=max(['red','pink'],key=lambda k:pct[k]); mapping.pop('black',None); mapping[c]=pas[0]
    measured={mapping[c]:round(pct[c],1) for c in mapping}
    unmapped={c:round(pct[c],1) for c in ['red','pink','black'] if c not in mapping and pct[c]>0.5}
    stated={a[0]:a[1] for a in acts}
    maxdiff=max([abs(measured.get(k,0)-v) for k,v in stated.items()]+[0])
    res[n]={'page':pg,'title':title,'acts':acts,'mapping':mapping,'measured':measured,'white':round(white,1),'maxdiff':round(maxdiff,1),'unmapped':unmapped,'cells':cells}
    print(n,pg,title[:45].ljust(45),'stated',stated,'meas',measured,'white',round(white,1),'DIFF' if maxdiff>2 else '', round(maxdiff,1))
json.dump(res,open('results.json','w'))
