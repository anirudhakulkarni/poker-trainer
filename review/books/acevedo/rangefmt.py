R='AKQJT98765432'
def ri(c): return R.index(c)
def compress(hands):
    """hands: set of labels like 'AA','AKs','AKo' -> compact notation"""
    hs=set(hands); out=[]
    # pairs
    pairs=sorted([ri(h[0]) for h in hs if len(h)==2])
    runs=[]
    for p in pairs:
        if runs and p==runs[-1][-1]+1: runs[-1].append(p)
        else: runs.append([p])
    for r in runs:
        hi,lo=R[r[0]]*2,R[r[-1]]*2
        if r[0]==0 and len(r)>1: out.append(lo+'+')
        elif len(r)==1: out.append(hi if r[0]!=0 else 'AA')
        else: out.append(hi+'-'+lo)
    for suf in ('s','o'):
        for h in range(13):
            ks=sorted([ri(x[1]) for x in hs if len(x)==3 and x[2]==suf and ri(x[0])==h])
            runs=[]
            for k in ks:
                if runs and k==runs[-1][-1]+1: runs[-1].append(k)
                else: runs.append([k])
            for r in runs:
                a=R[h]+R[r[0]]+suf; b=R[h]+R[r[-1]]+suf
                if r[0]==h+1 and len(r)>1: out.append(b+'+')
                elif len(r)==1: out.append(a)
                else: out.append(a+'-'+b)
    return ', '.join(out)
if __name__=='__main__':
    print(compress({'AA','KK','QQ','99','88','AKs','AQs','AJs','A5s','A4s','KQo','K9o','K8o','AKo'}))
