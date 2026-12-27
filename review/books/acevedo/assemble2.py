import json, sys
sys.path.insert(0,'.')
from fmt import render, extra
from rangefmt import compress
out=[]; W=out.append
def charts(lst):
    for n in lst:
        W(render(n)); W('')
W('### 1.3 Acevedo, 9-max MTT ranges by stack depth (Chapters 7-9)')
W('Setting for every chart in 1.3: 9-handed (UTG, UTG+1, UTG+2, LJ, HJ, CO, BN, SB, BB), ante 12.5% of the BB (pot before action 2.625bb), chip-EV (no ICM), no rake, solver equilibrium (p.293-294). No limping outside the blinds except the BN-limp charts HR109-111. Open sizes: 2x at 25bb and below; 2.3x at 40-60bb (the UTG and UTG+1 captions say 2x at 40-60bb); SB opens 3.3x at 25bb, 3.5x at 40-60bb. 3-bet sizes (Table 43, p.296): 36-45bb: IP 7bb, SB 8bb, BB 8bb; 46-65bb: IP 7.5bb, SB 9bb, BB 9bb; 66-99bb: 8 / 9.5 / 9.5; 100bb+: 8.5 / 10 / 10 vs a 2.5x open. Below 40bb every 4-bet is all-in; from 50bb non-all-in 4-bets to 2.25-2.5x (IP) or 2.5-3x (OOP) appear (p.297).')
W('')
W('#### Action frequencies by stack depth (Tables 45-53, p.306-356; read from the table images; high confidence)')
W('Raise-first-in VPIP % when folded to each seat (all-in + non-all-in raise; SB also limps). 10-20bb columns include open-shoves.')
W('')
W('| Seat | 10bb | 12bb | 15bb | 17bb | 20bb | 25bb | 30bb | 40bb | 60bb | 80bb |')
W('|---|---|---|---|---|---|---|---|---|---|---|')
rows=[('UTG','15.4','13.8','14.1','14.8','16.0','16.8','16.3','15.8','15.2','14.1'),
('UTG+1','17.0','15.7','15.6','15.8','17.4','18.6','16.3','17.6','16.5','16.6'),
('UTG+2','22.5*','17.8','17.4','18.0','19.3','21.3','21.1','20.6','19.0','18.8'),
('LJ','22.6','21.5','20.2','21.0','22.0','24.1','24.8','23.6','23.0','22.5'),
('HJ','27.7','24.8','23.8','24.5','26.0','27.8','29.3','28.6','28.2','28.0'),
('CO','31.4','31.1','30.2','30.5','31.7','34.3','36.4','36.4','36.9','37.1'),
('BN (no limp)','38.9','37.8','39.3','40.2','41.9','46.3','48.6','50.9','54.4','55.6'),
('SB (raise+limp)','79.6','82.3','85.2','84.4','85.1','82.1','80.1','80.8','85.0','86.8')]
for r in rows: W('| '+' | '.join(r)+' |')
W('')
W('Notes: *UTG+2 10bb row reads all-in 16.6 + raise 5.9 = 22.5 while the table prints VPIP 19.5; the 60bb and 80bb rows of some tables also print VPIP a few tenths off the raise column (e.g. CO 60bb raise 36.9, VPIP 37.4). Where they differ the raise column is shown. Open-shove share: SB 51.0/42.2/23.7/18.0/13.0/1.8% at 10/12/15/17/20/25bb; BN 33.5/27.2/20.8/14.6/3.5/0%; CO 31.4/23.2/13.6/6.7/0%; HJ 27.7/17.0/7.7/2.4/0%; LJ 20.3/13.7/4.9/0%; UTG+2 16.6/9.7/2.2/0%; UTG+1 12.8/7.9/0.5/0%; UTG 11.0/6.2/0%. SB split: raise 26.4% + limp 54.4% at 40bb; raise 15.1% + limp 69.9% at 60bb; raise 12.0% + limp 74.8% at 80bb. BN with limping allowed (Table 46): limp 8.5-14.8% at 10-20bb, 8.2% at 30bb, no limps from 40bb.')
W('Main pattern (p.335-356): late-position ranges keep widening as stacks deepen (BN 46% at 25bb to 56% at 80bb; CO 34% to 37%), while EP/MP peak at 25-30bb and then flatten or shrink slightly (UTG 16.8% at 25bb, 14.1% at 80bb) because being out of position costs more when deep. Composition shifts with depth: shallow ranges favour high cards and blockers (K7o-type hands, Axo); deep ranges add small pairs, suited connectors and suited gappers (implied odds) and drop weak offsuit broadways.')
W('')
W('Average response to an open (Table 54-55, p.361-362; all depths 15-60bb pooled): BB defends 70.9% (all-in 4.7, 3-bet 5.9, call 60.3); SB 23.2% (12.2% 3-bet+jam, 10.6% call); BN 20.7%; CO 16.0%; HJ 13.1%; LJ 11.1%; UTG+2 9.3%; UTG+1 8.4%. Versus each opener (all seats behind combined): vs BN open 54.5% continue (19.1% 3-bet/jam); vs CO 41.8%; HJ 33.6%; LJ 28.7%; UTG+2 26.6%; UTG+1 22.0%; UTG 20.3%.')
W('Opener vs 3-bet (Tables 83-87, p.545-575): at 25-40bb vs an all-in-capable 3-bet the opener continues ~61% IP vs the blinds (13% jam, 48% call) and ~58% OOP (23% jam, 35% call). At 60bb vs non-all-in 3-bets: vs the blinds (IP) 4-bet 7.1% + call 55.4% + fold 37.5%; vs later seats (OOP) 4-bet 20.4% + call 37.1% + fold 42.5%. Opener vs an all-in rejam (Table 82): calls 57.7% at 10bb, 52.0% at 12bb, 47.8% at 15bb, 43.9% at 17bb, 37.8% at 20bb, 30.6% at 25bb.')
W('')
W('#### 60bb')
W('Raise first in:'); W('')
charts([139,135,131,127,123,119,115,106])
W('SB vs BB follow-ups and BB vs SB:'); W('')
charts([107,108,145,146,153,154])
W('Defending vs an open (60bb):'); W('')
charts([175,177,179,181,203,205,207,209,226,228,230,242,244,256,258,265])
W('3-bettor facing a 4-bet (60bb):'); W('')
charts([176,178,180,182,204,206,208,210,227,229,231,243,245,257,259,266])
W('Opener facing a 3-bet (60bb):'); W('')
charts([323,324,325,326,327,328,329,330,331,332,333,334,335,336])
W('#### 40bb')
W('Raise first in:'); W('')
charts([138,134,130,126,122,118,114,103])
W('HR341 and HR343 (p.701, 703; CO and UTG RFI 40bb from the post-flop chapter) repeat HR118 and HR138; HR342 and HR344 (BN vs CO / BN vs UTG 40bb) repeat HR220 and HR224, so they are not listed again.')
W('')
W('SB vs BB follow-ups and BB vs SB:'); W('')
charts([104,105,143,144,151,152])
W('Defending vs an open (40bb):'); W('')
charts([167,169,171,173,195,197,199,201,220,222,224,238,240,252,254,263])
W('3-bettor facing a 4-bet (40bb, all 4-bets are all-in):'); W('')
charts([168,170,172,174,196,198,200,202,221,223,225,239,241,253,255,264])
W('Opener facing a 3-bet (40bb; the only 4-bet is all-in):'); W('')
charts([297,298,302,303,304,309,310,311,312,318,319,320,321,322])
W('#### 30bb and 20bb (BN limp-allowed charts and the post-flop chapter examples)')
W('')
charts([111,110,345,347,346,348,26])
W('#### 25bb')
W('Raise first in:'); W('')
charts([137,133,129,125,121,117,113,99])
W('SB vs BB and BB vs SB:'); W('')
charts([100,101,102,141,142,149,150])
W('Defending vs an open (25bb):'); W('')
charts([159,161,163,165,187,189,191,193,214,216,218,234,236,248,250,261])
W('3-bettor facing a 4-bet (25bb, all-in):'); W('')
charts([160,162,164,166,188,190,192,194,215,217,219,235,237,249,251,262])
W('Opener facing an all-in rejam (25bb):'); W('')
charts([269,270,274,275,276,281,282,283,284,290,291,292,293,294])
W('Opener facing a non-all-in 3-bet (25bb; the 4-bet is all-in):'); W('')
charts([295,296,299,300,301,305,306,307,308,313,314,315,316,317])
W('#### 15bb')
W('Raise first in:'); W('')
charts([136,132,128,124,120,116,112,109,96])
W('SB vs BB and BB vs SB:'); W('')
charts([97,98,140,147,148])
W('Defending vs an open (15bb):'); W('')
charts([155,156,157,158,183,184,185,186,211,212,213,232,233,246,247,260])
W('Opener facing an all-in rejam (15bb):'); W('')
charts([267,268,271,272,273,277,278,279,280,285,286,287,288,289])
# push charts
d=json.load(open('push_clean.json'))
W('#### 10bb and shorter: open-shove charts (HR88-95, p.298-305)')
W('Setting: HRC with FGS, 9-max, 12.5% ante. Each cell gives the largest stack (bb) at which that hand is an open shove from that seat; black cells shove at 10bb or less (the chart stops at 10bb). Read by template-matching the digits and checked by eye against four of the eight charts (SB, UTG+2, HJ, UTG; BN after one correction); confidence high. Caveat: the book\'s own text gives different 10bb totals in places (e.g. SB 74.7% and UTG 14.4% at 10bb on p.175 vs 65.6% and 15.4% here; Table 24\'s HRC column says SB 58.3%, BN 33.0% at 10bb), so these charts come from a different model run than those figures.')
W('')
def cmb(h): return 6 if len(h)==2 else (4 if h[2]=='s' else 12)
for p in ['UTG','UTG+1','UTG+2','LJ','HJ','CO','BN','SB']:
    m=d[p]; parts=[]
    base=[h for h,v in m.items() if v>=10]
    parts.append(f"10bb ({sum(cmb(h) for h in base)/13.26:.1f}%): {compress(base)}")
    for s in range(9,0,-1):
        add=[h for h,v in m.items() if v==s]
        if add: parts.append(f"adds at {s}bb: {compress(add)}")
    never=[h for h,v in m.items() if v==0]
    if never: parts.append(f"never (even at 1bb): {compress(never)}")
    W(f"- **{p} push**: "+'; '.join(parts))
W('')
open('part1b.md','w').write('\n'.join(out))
print(len('\n'.join(out)))
