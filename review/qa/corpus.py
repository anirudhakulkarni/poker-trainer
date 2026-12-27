import json,urllib.request,random,pickle,sys
port=sys.argv[1]; seed=int(sys.argv[2]); out=sys.argv[3]; hands=int(sys.argv[4]); random.seed(seed)
def api(op,b={}): return json.load(urllib.request.urlopen(urllib.request.Request(f'http://127.0.0.1:{port}/api/'+op,data=json.dumps(b).encode()),timeout=120))
api('settings',{'fast':False,'stakes':'1/2','stack':100})
D=[]; tables=['soft','mixed','tough']; h=0
while h<hands:
    t=tables[h%3]; s=api('play_start',{'mode':'cash','table':t}); k=0
    while k<30 and h<hands:
        while s['view'].get('heroTurn'):
            v=s['view']; o=random.choice(v['opts']) if v.get('opts') else None
            if o is None: a={'kind':'call'}
            else:
                kind=o.get('kind') or o.get('k') or 'call'; a={'kind':{'check':'call','bet':'raise'}.get(kind,kind)}
                if a['kind']=='raise': a['to']=o.get('to') or v.get('min')
            r=api('play_act',{**a,'seq':s.get('seq')})
            if r.get('grade'): D.append({'mode':'cash','table':t,'view':v,'story':s.get('story'),'act':a,'g':r['grade']})
            s=r
        s=api('play_next'); h+=1; k+=1
pickle.dump(D,open(out,'wb')); print('decisions',len(D),'post-flop',sum(1 for d in D if d['g'].get('rule_id','')[:1] in 'BC'))
