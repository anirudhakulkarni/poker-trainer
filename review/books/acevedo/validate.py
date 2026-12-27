import json,sys
sys.path.insert(0,'.')
from extract import combos
res={int(k):v for k,v in json.load(open('results.json')).items()}
P={}
def add(children,parent,color):
    for c in children: P[c]=(parent,color)
add([36,37],35,'red'); add([39,40,41],38,'red'); add([43,44,45,46],42,'red'); add([48,49,50,51,52],47,'black')
add([34],32,'red'); add([33],32,'black')
for a in [56,58,60,62,64,66,68,70,72,74,76,78,80,82,84]: add([a+1],a,'red')
add([87],86,'red')
add([97,98],96,'black'); add([100,101],99,'black'); add([102],99,'red'); add([104],103,'black'); add([105],103,'red')
add([107],106,'black'); add([108],106,'red'); 
add([144],143,'red'); add([146],145,'red'); add([148],147,'red')
add([150],149,'red'); add([152],151,'red'); add([154],153,'red')
for a in list(range(159,182,2))+list(range(187,210,2))+list(range(214,231,2))+list(range(234,245,2))+list(range(248,259,2))+[261,263,265]:
    add([a+1],a,'red')
add([267,268],112,'red'); add([269,270],113,'red'); add([271,272,273],116,'red'); add([274,275,276],117,'red')
add([277,278,279,280],124,'red'); add([281,282,283,284],125,'red'); add([285,286,287,288,289],136,'red'); add([290,291,292,293,294],137,'red')
add([295,296],113,'red'); add([297,298],114,'red'); add([299,300,301],117,'red'); add([302,303,304],118,'red')
add([305,306,307,308],125,'red'); add([309,310,311,312],126,'red'); add([313,314,315,316,317],137,'red'); add([318,319,320,321,322],138,'red')
add([323,324],115,'red'); add([325,326,327],119,'red'); add([328,329,330,331],127,'red'); add([332,333,334,335,336],139,'red')
out={}
for n,r in sorted(res.items()):
    stated={a:v for a,v in r['acts']}
    inv={v:k for k,v in r['mapping'].items()}
    if n in P and P[n][0] in res:
        pn,pc=P[n]; pcell=res[pn]['cells']
        W={h:pcell[h][pc]*combos(h) for h in r['cells']}
    else:
        W={h:combos(h) for h in r['cells']}
    tot={c:0 for c in ['red','pink','black','gray']}
    for h,c in r['cells'].items():
        live=1-c['white']
        if live<0.5: continue
        for k in tot: tot[k]+=W[h]*c[k]/live
    s=sum(tot.values())
    meas={a:round(tot[inv[a]]/s*100,1) if a in inv and s>0 else 0 for a in stated}
    md=max([abs(meas[a]-stated[a]) for a in stated]+[0])
    r['wmeasured']=meas; r['wmaxdiff']=round(md,1); r['parent']=P.get(n)
    out[n]=r
    flag='CHECK' if md>3 else ''
    print(n,r['title'][:42].ljust(42),'stated',stated,'w-meas',meas,round(md,1),flag)
json.dump({str(k):v for k,v in out.items()},open('results2.json','w'))
