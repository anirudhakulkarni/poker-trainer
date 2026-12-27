import json, sys
sys.path.insert(0,'.')
from fmt import render, extra, per_hand, bucket_line
from rangefmt import compress
out=[]
W=out.append
def charts(lst):
    for n in lst:
        W(render(n)); W('')
# ---------- 1.1 cash 6-max
W('### 1.1 Acevedo, 6-max cash, 100bb (Chapter 5)')
W('Setting: online 6-max cash, $2/$5, 5% rake capped at $3 (0.6bb), no ante, 100bb effective, solver equilibrium (p.180). Sizes used by every chart (p.180-181): open 2.5bb from LJ/HJ/CO/BN, SB opens 3bb or limps; 3-bet 8.5bb in position, 10bb out of position (+2-3bb when squeezing); 4-bet 23bb; 5-bet all-in. Blind vs blind: SB limp, BB iso-raise to 3.5bb, SB limp-reraise to 13bb, BB 4-bet 28bb; or SB open 3bb, BB 3-bet 9bb, SB 4-bet 24bb. Positions: LJ, HJ, CO, BN, SB, BB (LJ = first to act).')
W('')
W('**HR27: "A typical online 6-max cash EP RFI range"** (p.162). Read visually (a simple two-colour chart). Book total 17.65%, which this transcription reproduces exactly (234 combos). Confidence: high.')
W('- Raise 2.5x: 44+, A2s+, K8s+, Q9s+, JTs, ATo+, KJo+, QJo')
W('')
W('#### Raise first in (RFI)')
charts([47,42,38,35,32])
W('#### Blind vs blind follow-ups')
charts([33,34,84,85,86,87])
W('#### Opener facing a 3-bet')
charts([48,49,50,51,52,43,44,45,46,39,40,41,36,37])
W('#### Facing an open (3-bet / call / fold)')
charts([56,58,60,62,64,66,68,70,72,74,76,78,80,82])
W('#### 3-bettor facing a 4-bet')
charts([57,59,61,63,65,67,69,71,73,75,77,79,81,83])
# HR53 nested
e=extra[53]['cells']
red=per_hand(e,'red'); pink=per_hand(e,'pink'); blk=per_hand(e,'black')
cum1=red; cum2={h:red[h]+pink[h] for h in red}; cum3={h:red[h]+pink[h]+blk[h] for h in red}
W('**HR53: BB cold 4-bet ranges (open + 3-bet in front)** (p.209). Nested chart: red = cold 4-bet vs LJ open + HJ 3-bet; pink = hands added vs CO + BN; black = hands added vs BN + SB. Book text: cold 4-bet your whole continuing range, about 3% of hands vs tight ranges and 6% vs wide ones (p.208-209). Confidence: medium (three-colour nesting read by pixel colour; no printed totals).')
for lab,fr in [('vs LJ + HJ',cum1),('vs CO + BN',cum2),('vs BN + SB',cum3)]:
    pct=sum(fr[h]*(6 if len(h)==2 else (4 if h[2]=="s" else 12)) for h in fr)/13.26
    W(f'- {lab} (~{pct:.1f}% of hands): {bucket_line(fr)}')
W('')
W('### 1.2 Acevedo, heads-up cash, 100bb (Chapter 4 rake example)')
W('Setting: online heads-up cash, $5/$10, $1,000 effective (100bb), no ante. BN (SB) opens 2.5bb or limps; BB 3-bets to 10bb. HR28/30 no rake; HR29/31 rake 4.3% capped at $2.20 (0.22bb) (p.167-171). Rake raises the raise share, cuts limps and calls, and folds more.')
W('')
charts([28,29,30,31])
open('part1a.md','w').write('\n'.join(out))
print(len('\n'.join(out)))
