import pickle,sys,collections
D=pickle.load(open(sys.argv[1],'rb')); C=collections.Counter(); ex=collections.defaultdict(list)
def bad(k,g):
    C[k]+=1
    if len(ex[k])<3: ex[k].append((g['hand'],g['headline'],g['reason'][:200],[(c['lv'],c['op'],c['rv'],c['then']) for c in g['cmps'] if c['key']],[(o['label'],o['test']['mark'],o['chosen'],round(o['ev'],1)) for o in g['opts'] if o['test']],round(g['loss'],2)))
n=0
for d in D:
    g=d['g']
    if 'opts' not in g or not g.get('rule_id') or g['rule_id'][0] not in 'BC': continue
    n+=1; b=[o for o in g['opts'] if o['best']][0]; ch=[o for o in g['opts'] if o['chosen']]; k=[c for c in g['cmps'] if c['key']][-1]; w=k['then'].split()[0].lower(); w={'bet':'raise'}.get(w,w)
    if w!=b['kind']: bad('comparison and answer differ',g)
    if b['test'] and b['test']['mark']!='yes': bad('answer not marked as the rule',g)
    if ch:
        c=ch[0]; m=c['test']['mark']; v=g['verdict']
        if v=='best' and m!='yes': bad('tick but the option is not the rule',g)
        if m=='yes' and v!='best': bad('followed the rule but marked down',g)
        if m=='no' and v in('best','good') : bad('ok verdict on a cross',g)
        if g['loss']>0 and not g['cost'] and m=='yes': bad('cost without mistake',g)
    if g['exception']: C['simulation disagrees']+=1
print(n,dict(C))
for k in ex:
    print('##',k); [print('  ',e) for e in ex[k]]
