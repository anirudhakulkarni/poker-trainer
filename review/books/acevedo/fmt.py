import json, sys
sys.path.insert(0,'.')
from rangefmt import compress
from extract import analyze, combos
res={int(k):v for k,v in json.load(open('results2.json')).items()}
caps={int(k):v for k,v in json.load(open('captions.json')).items()}
DARK={341,343,345,347}
# add extra charts 26, 341-348
extra={}
for n in [26,341,342,343,344,345,346,347,348,53]:
    pg=caps[n]['page']; b,cells=analyze(f'r2/p{pg}.png'); extra[n]={'page':pg,'cells':cells}
EXTRA_MAP={26:{'red':'3-bet all-in','black':'Call','gray':'Fold'},345:{'red':'Open 2x','gray':'Fold'},347:{'red':'Open 2x','gray':'Fold'},346:{'pink':'All-in','black':'Call','gray':'Fold'},348:{'pink':'All-in','red':'3-bet','black':'Call','gray':'Fold'}}
def per_hand(cells,color,dark=False):
    out={}
    for h,c in cells.items():
        live=1-c['white']
        if live<0.5: continue
        v=c[color]+(c['black'] if dark and color=='red' else 0)
        out[h]=v/live
    return out
def bucket_line(freqs):
    pure=[h for h,f in freqs.items() if f>=0.88]
    b75=[h for h,f in freqs.items() if 0.63<=f<0.88]
    b50=[h for h,f in freqs.items() if 0.38<=f<0.63]
    b25=[h for h,f in freqs.items() if 0.12<=f<0.38]
    parts=[]
    if pure: parts.append(compress(pure))
    if b75: parts.append('~75%: '+compress(b75))
    if b50: parts.append('~50%: '+compress(b50))
    if b25: parts.append('~25%: '+compress(b25))
    return '; '.join(parts) if parts else '(none)'
def fmt_chart(n,title=None,setting=None):
    r=res.get(n)
    if r is None:
        e=extra[n]; cells=e['cells']; pg=e['page']
        cap=caps[n]['caption']
        return cells,pg,cap
    return r['cells'],r['page'],caps[n]['caption']
def conf(md):
    if md is None: return 'n/a'
    return 'high' if md<=2.5 else ('high (totals within 4 pts; residual is reach-weighting)' if md<=4 else ('medium' if md<=9 else 'medium-low'))
NOTES={26:('high','The printed totals sum to 90.1%; the call figure 54.3 looks like a misprint for ~64; the measured split sums to 100.'),
213:('medium','Printed totals are identical to HR212 (BN vs LJ), so they look copied; measured values stand.'),
196:('medium','Printed totals are identical to HR194, so they look copied; measured values stand.'),
264:('medium','Printed totals are identical to HR262, so they look copied; measured values stand.'),
235:('medium','Printed totals are identical to HR262/264; measured values stand.')}
def render(n,label=None,note=''):
    r=res.get(n)
    if r is not None:
        cells=r['cells']; pg=r['page']; mapping=r['mapping']; stated={a:v for a,v in r['acts']}
        meas=r['wmeasured']; md=r['wmaxdiff']
    else:
        e=extra[n]; cells=e['cells']; pg=e['page']
        mapping=EXTRA_MAP.get(n)
        stated={}
        import re
        for p in caps[n]['caption'].split('•')[1:]:
            m=re.match(r'^\s*(.*?)[:\s]+(\d+(?:\.\d+)?)%',p)
            if m: stated[m.group(1).strip()]=float(m.group(2))
        tot={c:0.0 for c in ['red','pink','black','gray']}
        for h,c in cells.items():
            live=1-c['white']
            if live<0.5: continue
            for k in tot: tot[k]+=combos(h)*c[k]/live
        if n in DARK: tot['red']+=tot['black']; tot['black']=0
        S=sum(tot.values())
        meas={a:round(tot[c]/S*100,1) for c,a in (mapping or {}).items()}
        md=max([abs(meas.get(a,0)-v) for a,v in stated.items()]+[0]) if mapping else None
    lines=[]
    head=label or caps[n]['caption'].split('•')[0].strip()
    lines.append(f"**HR{n}: {head}** (p.{pg})")
    if mapping:
        st=' / '.join(f"{a} {v}" for a,v in stated.items())
        ms=' / '.join(f"{a} {v}" for a,v in meas.items())
        cf=conf(md)
        if n in NOTES: cf,note=NOTES[n]
        lines.append(f"Book: {st}. Measured: {ms}. Confidence: {cf}.{(' '+note) if note else ''}")
        anywhite=any(c['white']>0.5 for c in cells.values())
        for col in ['pink','red','black']:
            if col in mapping and not (n in DARK and col=='black'):
                fr=per_hand(cells,col,dark=(n in DARK))
                lines.append(f"- {mapping[col]}: {bucket_line(fr)}")
        if anywhite:
            fr=per_hand(cells,'gray')
            lines.append(f"- Fold (of hands that reach this spot): {bucket_line(fr)}")
    return '\n'.join(lines)
if __name__=='__main__':
    for n in [int(x) for x in sys.argv[1:]]:
        print(render(n)); print()
