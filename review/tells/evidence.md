# Live poker tells: what the evidence actually supports

Scope: tells a low-stakes live no-limit hold'em cash player can use ($1/$2 to $2/$5). Compiled 2026-12-22 from peer-reviewed papers, preprints, theses, and large exposed-card hand datasets. Opinions are included only where they make a testable claim, and each claim is checked against data.

---

## 1. Bottom line

1. **What a player does with chips beats how they look doing it.** The strongest, most replicated evidence is about actions: raises on the turn and river, river bets in general, limp-reraises, and lines. Physical and facial tells have weak or no support once you hold the betting action constant.
2. **Timing tells are real but small.** Two independent exposed-card video studies found that adding decision time to the betting action improves prediction by under 0.01 AUC on average (Choi 2026: +0.000 to +0.006; Poker Crushers 2026: +0.005 to +0.007 over 65,498 decisions). A few specific spots carry more signal (preflop tanks, snap calls on flop and turn, long river calls).
3. **Faces don't work.** Across the lie-detection literature, judging from video alone gives 50.5% accuracy (chance). In poker footage, face-only judgments of hand strength were slightly *worse* than chance (Slepian 2013, r = −0.07), and a preregistered machine test on exposed-card cash footage found face and pose features made predictions worse out of session (ΔAUC −0.075).
4. **Player-specific tells exist but are noisy and unstable.** Poker Crushers found 17 player-level timing tells where chance alone would produce 9.3, so about half of what you "find" is noise; none survived correction for multiple testing. Choi found within-session behavioral signal (AUC 0.587, borderline after calibration) that did not carry to the same player's next session.
5. **Base rates dominate.** At $1/$2–$1/$3, a river bet is air about 20% of the time and a river raise about 11.5% (n = 6,342 and 777). A tell needs a likelihood ratio of about 2.0 to turn a 20% bluff rate into the 33% a pot-sized call needs. Almost no measured tell reaches that on its own.

---

## 2. How to read the numbers

- **AUC**: chance a randomly picked "positive" (say, a value bet) scores higher on the cue than a randomly picked "negative" (a bluff). 0.50 = coin flip. 0.55 is a small effect, 0.60 modest, 0.70 useful.
- **d**: standardized mean difference. 0.2 small, 0.5 medium, 0.8 large.
- **What an AUC buys you at the table** (equal-variance normal model, acting only when the cue is in its most extreme 10% or 20%):

| Cue AUC | Likelihood ratio (top 10%) | 20% bluff prior becomes | 11.5% bluff prior becomes |
|---|---|---|---|
| 0.55 | 1.35 | 25% | 15% |
| 0.58 | 1.60 | 29% | 17% |
| 0.60 | 1.78 | 31% | 19% |
| 0.65 | 2.31 | 37% | 23% |
| 0.70 | 2.95 | 42% | 28% |

- **What a call needs**: half-pot river bet needs 25% equity, pot-sized needs 33%. From a 20% bluff prior you need LR ≥ 1.33 (half pot) or ≥ 2.0 (pot). From the 11.5% river-raise prior you need LR ≥ 2.6 or ≥ 3.8. Most measured live tells (AUC 0.53 to 0.58) only tip close spots.

Grades used below:
- **Strong**: large exposed-card samples or meta-analyses, consistent across at least two independent sources.
- **Moderate**: one large dataset, or several smaller consistent ones; effect small but real.
- **Weak**: small lab studies, unpublished/proprietary data, or expert observation with anecdotes.
- **Contradicted**: data shows no effect or the opposite.

---

## 3. Evidence-ranked tells

### 3a. Supported (strongest first)

| # | Tell | What it indicates | Grade | Key numbers | Sources |
|---|---|---|---|---|---|
| 1 | Turn or river **raise** from a low-stakes player | Value; bluffs are rare | **Strong** | $1/$2–$1/$3: river raise 70.4% two pair+, 11.5% air (n = 777); turn raise 50.0% two pair+, 10.0% air (n = 1,555). Online NL100–200: river raise best hand 79.1% (n = 177). Live MTT: raises vs c-bets 46% top pair+ vs 30% of c-bets. | Lacaku 2026 (2+2); anongto 2026; Street Poker 2026; Poker Crushers 2026 |
| 2 | **River bet** (any size) in a $1/$2–$1/$3 pool | Value-heavy; air ~1 in 5 | **Strong** | River bet: 44.4% two pair+, 20.2% air (n = 6,342). Stream regulars: median 24–25% of river bets with no made hand. | Lacaku 2026; BluffRead 2026 |
| 3 | River bet on a **flush-completing** vs **paired** river | Flush-card bets bluff less | **Strong** (one large set, large n) | Air 13.7% on flush-possible rivers (n = 1,328) vs 25.2% on paired rivers (n = 3,133). Raises equalize: ~70.5–70.9% two pair+. | Lacaku 2026 |
| 4 | **Limp-reraise** preflop | Stronger than a normal 3-bet, but not "always aces" | **Strong** (two independent live sets agree) | $1/$2–$1/$3: 33.4% QQ+/AK, 16.0% AA/KK (n = 419) vs 26.7% QQ+/AK for 3-bets (n = 6,252). Live cash 3.4M decisions: ~31% AA/KK/QQ/AK (1,885/6,036) vs 22.3% for 3-bets; aces 7.4%. | Lacaku 2026; Street Poker 2026 |
| 5 | Low-stakes **3-bet** and **cold-call of a 3-bet** | 3-bets are wide; cold-calls rarely premium | **Strong** | 3-bets: 26.7% QQ+/AK, 73.3% outside it. Cold-calls of a 3-bet: 95.8% outside QQ+/AK, top combos KJo, AQo, KQo, ATo, AJo, JTo (n = 1,795). | Lacaku 2026; Street Poker 2026 |
| 6 | **Slow (tanked) preflop 3-bet or flat** | Stronger than a fast one | **Moderate** | Tanked 3-bet 31% QQ+/AK vs 17% snapped (p = 0.0002). Slow flat of an open 26% premium/strong (99+, AJ+, KQs) vs 5% snapped (p < 10⁻¹⁴); vs a 3-bet 24% vs 10%. Preflop raise premium vs medium AUC 0.55 (p = 0.001). | Poker Crushers 2026 (live $10/$20–$100/$200 streams) |
| 7 | **Snap call on flop or turn** | Capped: medium hands and draws, few monsters | **Moderate** (not on river) | Flop: snap-call value 16% vs tank-call 35%. Turn: snap calls 23% air + gutshot vs 15% for tank calls. River reverses: snap calls 48% value vs 36% for tank calls. | Poker Crushers 2026; Elwood's claim |
| 8 | **Long tank, then call, on the river** | Bluff-catcher / medium hand, rarely the nuts | **Moderate** | Medium hands took 1.8× as long as value to call (9.8 s vs 5.5 s); strong vs bluff-catcher AUC 0.44 (p = 0.048). Consistent with lab findings that close decisions are slower. | Poker Crushers 2026; Konovalov & Krajbich 2023; Schlicht et al. 2010 |
| 9 | **Fast river bet or fast raise** | Not a bluff; if anything, value | **Moderate** | River bets: air 24% when snapped vs 31% when tanked (value vs bluff AUC 0.46, p = 0.056). River raises: 83% value snapped (n = 41) vs 60% tanked (n = 65). Postflop raise value vs bluff AUC 0.46 (p = 0.017). | Poker Crushers 2026 |
| 10 | Previous **caller bets when the draw card lands** | Draw got there | **Moderate** | Bet or raise 76% of the time when the draw completed on the river vs 42% when it missed (n = 138 / 330); turn 56% vs 38%. | Poker Crushers 2026 |
| 11 | **Big bets from passive recreational players**; **min-bets / small bets** from recreational players | Big = strong; min-bet = weak | **Moderate** for passive fish; **weak** as a general rule | Online passive fish (VPIP > 50, PFR < 5): river bets ≥ 80% pot won at showdown 74% vs 43–54% for smaller. Recreational (VPIP ≥ 40) 1 bb flop bets: 53% weak, 18% top pair+. But among online NL100–200 regs, river size barely matters: 69.4% vs 66.9% best hand (CIs overlap). | Hand2Note blog 2024; anongto 2026 |
| 12 | A **specific player deviating from their own baseline** (tempo, betting motion) | Can be informative for that player | **Moderate** that such tells exist; **weak** that you can confirm one in a session | 17 player-level timing tells vs 9.3 expected by chance; none survive multiple-testing correction at 20–60 spots per player. Within-session behavior AUC 0.587 [0.515, 0.655] but did not transfer to the next session (0.430). | Poker Crushers 2026; Choi 2026 |
| 13 | **Smooth, confident betting motion** | Slightly stronger hand | **Weak** | Naive raters' accuracy r = 0.07 (arms only, Study 1), 0.15 (Study 2), 0.29 (smoothness, Study 3), 20–22 clips from one WSOP. Objective wrist kinematics (speed, jerk, spectral arc length) added nothing out of session in Choi. | Slepian et al. 2013; Choi 2026; Elwood critique |
| 14 | **Verbal**: weak-hand statements while betting ("I guess I'll bet") → strong; bluffers talk less | Strong when they talk it down; quiet bettor more likely bluffing | **Weak** (but the most promising channel) | No published statistics on poker speech. Indirect: lie detection from audio d = 0.42 vs video d = 0.08; in a lab poker study, fraction of speaking time fell during large bluffs; human bluff detection improved with audio (65.6–68.3% vs 58.6–59.9% without). | Elwood (Verbal Poker Tells); Bond & DePaulo 2006; Sung & Pentland 2009; Takabatake & Shimada |
| 15 | **Long card check / staring at hole cards or board** | Marginal hand; quick looks at both premiums and trash | **Weak** | Beyond Tells reports longer card checks with marginal hands across 25,000+ coded card checks (79 players). Proprietary, unpublished. | Beyond Tells (Eastman); Elwood |
| 16 | **Long time to check** | Vulnerable hand | **Weak** | Turn: tanked checks 39% air vs 30% snapped (n = 38 tanked); river 56% vs 46% (n = 54). Check trap vs air AUC 0.51 (n.s.). | Poker Crushers 2026; Elwood |
| 17 | **Bluffers freeze** (move less) | Bluff | **Weak** | Lab poker: motion energy fell during large bluffs; Dutch thesis: head and body moved less when deceiving. Lie meta-analysis: hand movements d = 0.00. A freeze detector added nothing in Choi (+0.012, n.s.). | Sung & Pentland 2009; Mandjes 2019; DePaulo et al. 2003; Choi 2026 |
| 18 | **Turn tank, then bet** | Stronger (on turn only) | **Weak** | Turn bets: 45% value tanked vs 34% snapped (n = 212 / 651). Reverses on river (row 9). | Poker Crushers 2026 |

### 3b. Not supported or contradicted

| Tell | Claim | Grade | What the data says | Sources |
|---|---|---|---|---|
| Reading faces / "poker face" | Facial expression reveals hand strength | **Contradicted** | Video-only lie detection 50.5% (d = 0.08). Face-only poker judgments r = −0.07 (marginally *below* chance). Face + pose features cut out-of-session AUC by 0.075 [−0.134, −0.020]; a learned-vision probe added +0.011 (n.s.). | Bond & DePaulo 2006; Slepian 2013; Choi 2026 |
| Eye contact, staring, looking away | Bluffers avoid or force eye contact; looking away = strong | **Contradicted** | Eye contact d = 0.01 (k = 32), gaze aversion d = 0.03 across lie studies; >80% of deception researchers say gaze aversion is not diagnostic. Poker-specific gaze data: none showing a reliable effect. | DePaulo et al. 2003; Luke et al. 2023 |
| Nervousness, fidgeting, shaking, pulse | Nervous = bluffing, or shaking = monster | **Contradicted** as a bluff-vs-value discriminator | Arousal rises for *both* bluffs and value bets compared with folds; strong bets vs bluffs not different. EDA follows the action (fold < call < bet), not hand strength; U-shaped (weak and strong both higher than medium). Fidgeting d from −0.12 to +0.16 across types. | Lee 2013; Palomäki 2013; DePaulo 2003 |
| Instabet / snap bet = bluff | Amateurs snap-bluff | **Contradicted** | Snapped river bets 24% air vs 31% when tanked. | Poker Crushers 2026 |
| Long tank, then big river raise = Hollywood monster | Tank-raise is the nuts | **Contradicted on the river** | Tanked river raises 60% value vs 83% snapped. | Poker Crushers 2026 |
| "Timing is the most reliable live tell" | Speed of action is a strong read | **Contradicted on average** | Timing adds +0.000 to +0.007 AUC over action and sizing; turn/river bets only +0.018. | Choi 2026; Poker Crushers 2026 |
| "Limp-reraise = aces", "3-bet at 1/2 = QQ+/AK" | Premium-only ranges | **Contradicted** | Limp-reraise AA/KK 16%; 3-bets 26.7% QQ+/AK. | Lacaku 2026; Street Poker 2026 |
| Experience makes you a good reader | Experienced players / pros read people better | **Contradicted** (general evidence) | Experts vs non-experts d = −0.025; professionals 55.5% vs students 54.2%; true spread in lie-detection skill SD < 1%. Poker players were not better at emotion recognition overall. | Bond & DePaulo 2006, 2008; Aamodt & Custer 2006; Browning et al. 2013 |
| "AI bluff detector" on broadcasts | Video models read hand strength | **Contradicted** | Preregistered test failed; an apparent +0.094 AUC came from a lookalike neighbor's face being credited to the player. | Choi 2026 |
| Pupil dilation | Pupils widen with strong hands | **Real but unusable** | Lies d = 0.39 (k = 4); pupils scale with expected reward in a controlled card game. Not visible at a live table. | DePaulo 2003; Nakayama & Shoda 2020 |

---

## 4. Evidence, source by source

### A. Exposed-card hand data: actions and bet sizing

**A1. Lacaku, "I parsed 29,050 exposed-card live $1/$2–$1/$3 NLH hands" (Two Plus Two and r/poker, 14 Dec 2026)**
- Claim tested: how live low-stakes betting actions map to hand strength.
- Sample/method: OCR plus chip-reconciliation of Texas card-club livestreams with RFID hole cards (folded hands included). 29,050 verified hands (16,026 at $1/$2, 13,009 at $1/$3), 199,409 player-hands, 24,995 flops. Filters: 52-card uniqueness, chip conservation.
- Results:
  - 78.0% of flops multiway; average 3.69 players see the flop; average open 7.7 bb.
  - Flop bet (n = 15,623): 9.1% two pair+, 33.4% top pair/overpair, 23.7% weak pair, 8.5% draw, 25.4% air. Flop raise (n = 2,725): 26.4 / 35.3 / 14.2 / 10.7 / 13.4.
  - Turn bet (n = 10,463): 24.3 / 24.2 / 25.4 / 9.6 / 16.5. Turn raise (n = 1,555): 50.0 / 17.9 / 13.9 / 8.3 / 10.0.
  - River bet (n = 6,342): 44.4% two pair+, 15.1% TP/OP, 20.3% weak pair, 20.2% air. River raise (n = 777): 70.4 / 6.7 / 11.5 / 11.5 air.
  - River bets by board: paired 25.2% air (n = 3,133); unpaired non-flush 16.6% (n = 1,881); flush-possible 13.7% (n = 1,328). Raises: ~70.5–70.9% two pair+ on both.
  - 3-bets (n = 6,252): 11.1% AA/KK, 26.7% QQ+/AK. Cold-calls of 3-bets (n = 1,795): 95.8% outside QQ+/AK. Limp-reraises (n = 419): 16.0% AA/KK, 33.4% QQ+/AK.
- Limitations: Texas time-rake rooms, no pot rake, deep (320 bb average), very loose (VPIP/PFR 50.3/15.5), some 7-2 game streams, players know they are filmed. Hand classes are per street (a "weak pair" bet may be thin value or a bluff). Not peer-reviewed; anonymous author; the 22+ replies (where the author offered to run sizing buckets) could not be retrieved because the forum blocks automated access. No bet-size breakdown and no timing or behavior.
- Implication: the single most relevant dataset for a $1/$2 player. Respect turn and river raises; river bets are value-heavy; flush-completing rivers are bluffed less than paired rivers.

**A2. Street Poker (streetpoker.pro, Sept 2026)**
- Sample: live cash, 3,412,421 preflop decisions by 6,047 players with all hole cards shown; live tournaments, 365,919 hands (cards recorded for ~90% of seats).
- Results relevant to tells:
  - Aces under the gun were limped 23.3% of the time (n = 1,677). A UTG limp is aces 1 in 203; a UTG raise 1 in 52.
  - Limp-reraises (6,036): 449 aces, 1,885 AA/KK/QQ/AK (~31%) vs 22.3% for 3-bets by non-limpers. Limpers holding aces who faced a raise re-raised 80.5%.
  - Live MTT c-bets: 43% had no pair and no draw; raisers bet 80% with top pair+ vs 62% with nothing, so a c-bet says little. Raises against c-bets were 46% top pair+ vs 30% of the c-bets.
  - Live MTT opens: 34.5% are min-raises, 81.3% are ≤ 2.5 bb; "a small open tells you little."
  - Same 465 players were looser in cash (median VPIP 35.9%) than tournaments (28.8%): reads do not carry across formats.
- Limitations: commercial site; methods notes are given but data are not public; tournaments ≠ cash.
- Implication: confirms the limp-reraise and raise findings independently of A1.

**A3. BluffRead (bluffread.com, Dec 2026)**
- Sample: stream hand reads since Aug 2024, e.g. Poker At The Lodge 22,857 hands, 535 regulars; Hustler Casino Live 60,027 hands.
- Results: among regulars, median 24–25% of river bets had no made hand; 35–36% of all bets had no made hand; snap-calls 21% of calls; pool "big-bet value" ~68%.
- Limitations: medians of per-player stats; commercial; definitions not fully public.
- Implication: corroborates A1's ~20–25% river air rate across other streams and stakes.

**A4. Hand2Note**
- Live Poker Database: 1,037,974 hands from 19 stream channels, two-person checked. Its tells article (Sabanin, July 2025) is anecdotal: e.g., Bill Perkins 10 river overbets, 3 "impulsive" ones all value; Nik Airball 10 river all-in raises, a pose in 4/5 bluffs vs 1/5 value; Texas Mike more talkative with premiums. These are single-player samples of 5–10 and are illustrations, not evidence.
- Online database posts (Sabanin 2024): passive fish (VPIP > 50, PFR < 5, ≥ 100 hands) won at showdown 74% after river bets ≥ 80% pot vs 43–54% after smaller bets; aggressive fish won most often after 80–100% pot river bets; recreational players' 1 bb flop bets were 53% weak, 18% top pair+.
- Limitations: online, author's own database, won-at-showdown is conditional on reaching showdown.
- Implication: supports "big bet from a passive player = strong" and "min-bet = weak" for recreational players.

**A5. anongto, "How often does the Ignition pool bluff?" (Oct 2026)**
- Sample: Ignition (anonymous online) NL100–200, 16,506 ring hands with every dealt seat's cards visible; plus 5,649 classified decisions.
- Results: river bets ≥ 67% pot were the best hand 69.4% [66.1, 72.5] (n = 810) vs 66.9% [63.8, 69.8] for smaller (n = 939). River raises 79.1% (n = 177). Turn big bets 37% strong / 32% air vs medium 28% / 43% air.
- Limitations: online, mid-stakes, anonymous tables.
- Implication: river bet size is a weak tell in a semi-competent pool; raises are the reliable strength signal. Contrasts with A4's passive-fish data: sizing tells are a property of the player type, not a universal law.

### B. Timing

**B1. Poker Crushers, "Timing tells au poker live" (Nov 2026)**
- Claim tested: whether decision time predicts hand strength once action, sizing and pot are known.
- Sample/method: 82 complete, uncut live NLHE cash streams ($10/$20 to $100/$200), 461 hours, 65,498 decisions, 177 players. Video read at 2 fps; cards verified 96/96 in checks. Per-player z-scored times by street and situation. Leave-one-session-out logistic model. Bootstrap CIs, permutation p-values, Benjamini-Hochberg correction for per-player tests. Folds excluded.
- Main results:
  - Model AUC for "value hand" from action, sizing, pot: 0.702; + raw time 0.707; + player-relative tempo 0.709. Turn and river bets only: 0.593 → 0.611.
  - Preflop: tanked 3-bet 31% QQ+/AK vs 17% snapped (p = 0.0002). Slow flat 26% premium/strong vs 5% (p < 10⁻¹⁴). Raises > 20 s: 52% premium/strong vs 33% for < 3 s.
  - Flop call: value 16% snapped vs 35% tanked. Turn call: air + gutshot 23% snapped vs 15% tanked. River call: value 48% snapped vs 36% tanked; medium hands take 1.8× as long as value.
  - River bet: air 24% snapped vs 31% tanked; bluffs ~1.2× slower than value. River raise: 83% value snapped vs 60% tanked.
  - Turn bet: value 34% snapped vs 45% tanked.
  - Draw completes: aggression 76% on river vs 42% when it misses.
  - Player-level tells: 17 detected vs 9.3 expected by chance; none survive multiple-testing correction at 20–60 spots per player.
- Limitations: high-stakes filmed games with pros; display lag adds noise; absolute hand classes; folds excluded; blog, not peer-reviewed.
- Implication: timing helps mostly preflop and on calls. "Snap bet = bluff" and "tank-raise = monster" are wrong on the river. Read tempo relative to the player and the street (median bet times 4.5 s flop, 7 s turn, 9 s river).

**B2. Choi (2026), timing component** (full study in C2)
- 4,815 labeled decisions from Hustler Casino Live. Adding time-to-act to the betting baseline: +0.003 AUC [−0.001, +0.006] for weak hands, +0.000 [−0.003, +0.003] for bluffs (n = 1,289 aggressive decisions). Continuous equity: Δρ = +0.005 [+0.002, +0.008].
- Implication: independent confirmation that tank length adds almost nothing once you know the action.

**B3. Saulo Costa, "Timing Tells Blueprint" (commercial course data)**
- Sample: ~1M hands his students played against bots in his own trainer (online regulars). Numbers seen only via the sales page and a student's flashcards.
- Results: fold to 3-bet 58% after a snap open (≤ 1.5 s) vs 70% after a tank open (≥ 9 s), baseline 65%; flop tank-calls 60% weak vs 42% for snap calls; turn snap bets in position 37% weak vs 50% for tank bets.
- Limitations: humans vs bots, online regs, secondary sources, not peer-reviewed.
- Implication: in online regs, fast often means "easy decision" (premium or clear). Note the preflop direction is opposite to B1's live data, which suggests timing tells differ by population.

**B4. Lab evidence on decision time**
- Schlicht et al. 2010 (PLoS ONE, n = 14, 300 trials each): people took ~167 ms longer with hands in the fold region and ~134 ms less in the call region; slowest near the decision boundary.
- Konovalov & Krajbich 2023 (Economic Journal): people respond quickly when the choice is clear and slowly near indifference; under some conditions subjects strategically manipulate their response times.
- Suchotzki et al. 2017 (Psych Bull, 114 studies, n = 3,307): lying is slower by ~115 ms, d = 1.05 after bias correction, but only in computerized instructed-lie tasks; with countermeasures d = 0.13 (n.s.); authors say it may not generalize to face-to-face settings.
- Implication: the mechanism is "slow = close decision", not "slow = lying". That predicts the B1 pattern: long river calls are bluff-catchers, snap actions are clear decisions in either direction.

**B5. Beyond Tells (Blake Eastman), card-check timing**
- Sample: players filmed over several studies (79 players in one study per a 2021 interview), 600,000+ manually coded blinks, 25,000+ card checks, RFID tables.
- Claim: card-check duration is short for the top and bottom of a range and longer for marginal hands; "the hands are the most valuable part of the body"; early aggregate analysis "found nothing" until behavior was analyzed per player.
- Limitations: unpublished, proprietary, no effect sizes released.
- Implication: weak support for "long look = marginal" and strong endorsement of player baselines.

### C. Body, face, physiology

**C1. Slepian, Young, Rutchick & Ambady (2013), Psychological Science 24(11): "Quality of professional players' poker hands is perceived accurately from arm motions"**
- Claim tested: naive observers can judge hand strength from arm motions but not faces.
- Sample/method: 1.5 s silent clips of bets from the 2009 WSOP Main Event. Study 1: 78 undergraduates, 20 clips, three views (face only, arms only, upper body). Study 2: 30 undergraduates, 22 new clips (arms). Study 3: 40 undergraduates rated confidence or smoothness. Accuracy = correlation of ratings with on-screen win probability.
- Results: arms only r = 0.07 [0.01, 0.14]; face only r = −0.07 [−0.15, 0.01]; upper body r = 0.02 [−0.06, 0.09]. Study 2 arms r = 0.15 [0.11, 0.19]. Study 3 confidence r = 0.15, smoothness r = 0.29 [0.22, 0.36]. Arms-only accuracy correlated with nonverbal sensitivity (r = 0.40) and poker experience (r = 0.39).
- Limitations (Elwood 2015 critique and others): most Main Event entrants are not pros; "hand strength" was all-in equity against the opponent's actual cards, not what the bettor believed; no control for street or situation; "smoothness" was subjective; only 20–22 clips; no independent replication found.
- Implication: small, unreplicated support that betting motion carries some signal and faces carry none (or misleading signal).

**C2. Choi (2026), "Poker Tells Do Not Transfer Across Sessions: A Preregistered Test of MediaPipe and DINOv2 Features on Broadcast Video" (Zenodo preprint, Univ. of Virginia; earlier version July 2026)**
- Claim tested: do face and body features predict hand strength beyond betting action?
- Sample/method: 8 full Hustler Casino Live cash sessions, 46.8 h, 12,417 decisions, 9,801 equity-labeled; only 494 camera-covered decisions, 98% from one player. Face blendshapes (blink, smile, gaze, brow) and pose/wrist kinematics (speed, spectral arc length, jerk), z-scored per player. Betting baseline: position, sizing, pot odds, street, prior raises, SPR. Preregistered, leave-one-session-out, permutation-calibrated chance.
- Results:
  - Betting features alone: AUC 0.604 within session, 0.581 across sessions (they transfer).
  - Face + pose over betting, out of session: ΔAUC −0.075 [−0.134, −0.020] (n = 292); on 8 sessions −0.034 [−0.080, +0.012].
  - Behavior-only within session: AUC 0.587 [0.515, 0.655], but against calibrated chance p = 0.040 on the registered split, 0.052 averaged, 0.177 same-session only. Across sessions 0.430.
  - DINOv2 probe: +0.011 [−0.083, +0.105].
  - An apparent +0.094 effect was an artifact: a lookalike neighbor's face credited to the player.
- Limitations: essentially one player (often in sunglasses), low camera coverage, equity vs a random hand, high stakes, preprint.
- Implication: the best-controlled test to date finds no generalizable physical tell, and that betting action is the signal that carries across sessions.

**C3. Other computer-vision studies**
- Vinkemeier, Valstar & Gratch (2018, IEEE FG): 64 lab players, simplified poker over a video link, 481 decisions. Predicting folds from facial action units: balanced accuracy 0.59 at best (0.55–0.57 in the 2–3 s before acting). Folders showed more AU12 (smile) and AU5. Weak signal, lab setting.
- Feinland et al. (2022, ICIAP; Binghamton): 48 min of televised tournament footage, 25 players, ~31,000 frames, manually labeled. Reported high CNN accuracy (85.8% five-class; 96.2% binary after dropping three of five classes, which the authors call "not practical"). No betting baseline and no held-out sessions; frame-level splits make these figures unreliable as tells.
- Şahin (2026, Bilkent MS thesis, "PokerFace"): >1,000 clips from livestreams, leave-one-subject-out "promising results"; thesis embargoed until 2027-03, no numbers available.
- Takabatake & Shimada (IPSJ Kyushu, masked players, 227 decisions, 51 bluffs): human judges 58.6–68.3% accuracy against a 77.5% always-"no bluff" baseline; bluff precision 22–34% vs 22.5% base rate. Judges with audio did better (65.6–68.3%) than without (58.6–59.9%). Gaze-based model 41–43%; motion-based 59–65%.
- Implication: lab and small video studies give faint, non-generalizing signals.

**C4. Physiology**
- Lee (2013, Univ. of Waterloo MA thesis): 71 players, 20 hands of pot-limit hold'em, skin conductance; bluffs and strong bets both raised arousal over folds (p = 0.010, 0.020); strong bets vs bluffs not different (t = 0.32); traps also elevated. Replicated a pilot.
- Palomäki et al. (2013, J. Neuroscience, Psychology & Economics; N = 29): pre-decision EDA increased fold < call < bet/raise; no linear trend with hand strength; weak and strong hands both higher than medium.
- Sung & Pentland (2009, MIT, 31 heads-up tournaments, 401 hands): large bluffs correlated with higher LF/HF heart-rate ratio, *less* speaking time, *less* motion energy; leave-one-out bluff classifier 64–71% (skin conductance + voice), using wearable sensors and self-reported bluffs.
- Nagasawa & Sumi (n = 12, card game): frequent smiles (AU6/AU12) while bluffing; heart rate slightly higher but not significant; HR "insufficient to reliably distinguish bluffing".
- Nakayama & Shoda (2020, ETRA): pupil size rose with expected reward in a controlled poker game.
- Implication: arousal marks "big decision" or "extreme of range", not bluff vs value. Shaking hands, pulse in the neck, and similar arousal signs cannot tell a bluff from a monster on their own.

**C5. Rigidity**
- Mandjes (2019, Univ. of Twente BSc thesis): players moved head and body less when deceiving; better players showed less truthful/deceptive contrast.
- Implication: weak support for "bluffers freeze", with the caveat that good players hide it.

**C6. Reader-side bias**
- Schlicht et al. (2010, PLoS ONE, n = 14): against trustworthy-looking faces, players folded more (−4.5% calls) and made more mistakes; untrustworthy faces had no effect. Implication: your own impression of an opponent's face can push you toward folding without any real information.

### D. Lie-detection meta-analyses (general, but they set the ceiling)

- **Bond & DePaulo (2006), PSPR, 206 documents, 24,483 judges**: 54% accuracy (weighted 53.46%); 47% of lies and 61% of truths correctly classified. Video only: 50.52%, d = 0.077 (chance). Audio d = 0.42, audiovisual d = 0.44. Experts vs non-experts d = −0.025.
- **Bond & DePaulo (2008), Psych Bull, 247 samples**: true spread in judge ability is SD 0.80% (< 1%). People differ in credulity (SD 5.13%) and in how detectable they are as liars, much more than in skill.
- **Aamodt & Custer (2006), 108 studies, 16,537 people**: professionals 55.51% vs students 54.22%; confidence r = 0.05, experience r = −0.08.
- **DePaulo et al. (2003), Psych Bull, 158 cues**: eye contact d = 0.01, gaze aversion 0.03, response latency 0.02, hand movements 0.00, foot/leg movements −0.09; nervous/tense 0.27, vocal tension 0.26, pitch 0.21, pupil dilation 0.39 (k = 4); fidgeting −0.12 to 0.16 depending on type.
- **Hartwig & Bond (2011), Psych Bull, lens model**: people use roughly the right cues; detection fails because the cues are weak.
- **Luke (2019), Perspectives on Psych Science**: median cue |d| ≈ 0.10; average study had 0.06 power to detect it; the cue literature is consistent with no real cues; large cues would have been found by now.
- **Luke et al. (2023) expert survey**: > 80% agreed gaze aversion is not diagnostic.
- Implication for poker: expect visual cues to be weak and voice/speech content to be somewhat better. Poker adds a further problem: bluffing is permitted and practiced, removing the guilt that drives many lie cues.

### E. Expert claims checked against data

**Zachary Elwood** (Reading Poker Tells; Verbal Poker Tells; blog). Elwood states his verbal research logged hundreds of hands but "wasn't at a scientific level", and that at $1/$2 most players gain more from basic strategy than from tells.

| Claim | Data verdict |
|---|---|
| Immediate calls = weak or medium hands, rarely strong | Supported on flop and turn (B1: snap flop calls 16% value vs 35% tanked; snap turn calls more air). Reversed on river (snap calls 48% value vs 36%). |
| Weak-hand statements when betting = strong hand | Untested statistically. Indirect support from audio > video in lie detection and from bluffers talking less (C4). |
| Long time to check = vulnerable hand | Weak support, small n (B1). |
| Staring at hole cards/board = weak; quick look away = strong | Weak support from Beyond Tells (proprietary). |
| Defensive chip handling when weak | No data found. |
| Slepian's correlation is real but weak and only useful with a baseline | Consistent with C1 and C2. |
| Hesitation before a bet = strength | Supported on the turn (45% vs 34% value), contradicted on the river (tanked bets 31% air vs 24%). |

**Bart Hanson** (Crush Live Poker)

| Claim | Data verdict |
|---|---|
| Turn and river raises at low/mid stakes are almost never bluffs | Strongly supported, though "almost never" overstates it: 10–11.5% air, ~23% weak pair or air on river raises (A1); 79% best hand online (A5). |
| Raises to your overbet are rarely bluffs | Consistent with raise data; no specific overbet-raise sample found. |
| Same-size or smaller turn bet after the flop bet = weak | No data found. |
| Small donk bets = weak top pair or draws; large donk bets = value-heavy | Partial support: recreational 1 bb flop bets 53% weak (A4, online). No live donk-by-size data published. |

**Other common claims**
- "Strong means weak, weak means strong" (Caro): face-only judgments ran slightly below chance (C1), consistent with deliberate acting, but the effect is marginal (p = 0.07). Weak.
- "Amateurs instabet bluffs" (Matros): contradicted (B1).
- "Shaky hands = monster": arousal is equal for bluffs and value bets (C4). Weak as a direction cue.
- "Tank then raise on river = Hollywood strength": contradicted on river (B1).

### F. Sources excluded or down-weighted

- thebettingstrategy.com posts ("What 4,800 hands taught me", "I lost $2,300 before…"): personal spreadsheets with no method or data; numbers unverifiable and implausibly neat. Excluded.
- Hand2Note "common tells" list (shaky hands, looking away, board staring): stated without data; the database examples are n = 5–10 per player.
- Ein-Dor & Perry (2013): anxiously attached players won more chips in a tournament (n = 35); no tell or detection was measured.
- Sheils & James (2021, OSF): registered study of bluff prediction from livestream behavior; no results located.
- Henson (2004, Ball State thesis): coded 20 behaviors in one videotaped game; results not accessible.

---

## 5. What has not been measured (gaps that matter for a $1/$2 player)

1. **No peer-reviewed study of physical tells at live low stakes with exposed cards.** All behavior studies use high-stakes streams (where players know they are filmed), WSOP footage, or lab games.
2. **No published bet-size buckets for live $1/$2–$1/$3.** A1 has the data and offered to run it; the online evidence (A4 vs A5) suggests size tells depend on player type.
3. **No systematic measurement of verbal tells.** The channel with the best indirect support is the least studied.
4. **Timing data at low stakes is missing.** B1 and B2 are $10/$20 and up; recreational low-stakes players may show larger effects (B1's authors expect so), but this is untested.
5. **Player-specific tells need far more spots than a session gives.** At 20–60 spots per player, about half of apparent tells are noise (B1).

## 6. Practical ranking for the trainer

1. Lines and base rates first: river raise ≈ 11.5% air, river bet ≈ 20% air, flush-card river bets bluff less, limp-reraise ≈ one-third premium.
2. Then the timing spots with measured effects: tanked preflop 3-bets and flats are stronger; flop/turn snap calls are capped; long river calls are bluff-catchers; fast river bets and raises are not bluffs.
3. Then player-relative changes, treated as tie-breakers in close spots, never as a reason to call a pot-sized bet with a 20% prior.
4. Ignore faces, eye contact, and nervousness as bluff-vs-value signals.

---

## 7. Sources

Academic and preprints
- Slepian, M. L., Young, S. G., Rutchick, A. M., & Ambady, N. (2013). Quality of professional players' poker hands is perceived accurately from arm motions. Psychological Science, 24(11), 2335–2338. https://doi.org/10.1177/0956797613487384 (PDF: https://www.columbia.edu/~ms4992/Pubs/2013_Slepian-Young-Rutchick-Ambady_Poker_PychSci.pdf)
- Elwood, Z. (2015/2021). Criticisms of Michael Slepian's Stanford study on poker tells. https://www.readingpokertells.com/2021/02/criticisms-of-michael-slepians-stanford-study-on-poker-tells-and-hand-movements-published-2015/
- Choi, M. (2026). Poker Tells Do Not Transfer Across Sessions: A Preregistered Test of MediaPipe and DINOv2 Features on Broadcast Video. Zenodo. https://doi.org/10.5281/zenodo.24844896 ; earlier version https://doi.org/10.5281/zenodo.21687439
- Bond, C. F., & DePaulo, B. M. (2006). Accuracy of deception judgments. PSPR, 10(3), 214–234. https://doi.org/10.1207/s15327957pspr1003_2
- Bond, C. F., & DePaulo, B. M. (2008). Individual differences in judging deception. Psychological Bulletin, 134(4), 477–492. https://doi.org/10.1037/0033-2909.134.4.477
- Aamodt, M. G., & Custer, H. (2006). Who can best catch a liar? A meta-analysis of individual differences in detecting deception. The Forensic Examiner. https://maamodt.asp.radford.edu/Research%20-%20Forensic/Forensic%20Examiner%20(2006)%20-%20Deception.pdf
- DePaulo, B. M., et al. (2003). Cues to deception. Psychological Bulletin, 129(1), 74–118. https://doi.org/10.1037/0033-2909.129.1.74
- Hartwig, M., & Bond, C. F. (2011). Why do lie-catchers fail? A lens model meta-analysis. Psychological Bulletin, 137(4), 643–659. https://doi.org/10.1037/a0023589
- Luke, T. J. (2019). Lessons from Pinocchio: Cues to deception may be highly exaggerated. Perspectives on Psychological Science. https://doi.org/10.1177/1745691619838258
- Luke, T. J., et al. (2023). What have we learned about cues to deception? A survey of expert opinions. Psychology, Crime & Law. https://doi.org/10.1080/1068316X.2023.2292504
- Suchotzki, K., et al. (2017). Lying takes time: A meta-analysis on reaction time measures of deception. Psychological Bulletin. https://doi.org/10.1037/bul0000087
- Konovalov, A., & Krajbich, I. (2023). Decision times reveal private information in strategic settings. The Economic Journal. https://doi.org/10.1093/ej/uead055
- Schlicht, E. J., Shimojo, S., Camerer, C. F., Battaglia, P., & Nakayama, K. (2010). Human wagering behavior depends on opponents' faces. PLoS ONE 5(7): e11663. https://doi.org/10.1371/journal.pone.0011663
- Vinkemeier, D., Valstar, M., & Gratch, J. (2018). Predicting folds in poker using action unit detectors and decision trees. IEEE FG. https://doi.org/10.1109/fg.2018.00081 (PDF: https://nottingham-repository.worktribe.com/OutputFile/933043)
- Vinkemeier, D. (2020). Exploring deception using automatically detected facial action units. PhD thesis, Nottingham. https://eprints.nottingham.ac.uk/63751/
- Feinland, J., et al. (2022). Poker Bluff Detection Dataset Based on Facial Analysis. ICIAP 2022. https://doi.org/10.1007/978-3-031-06433-3_34 (poster: https://orb.binghamton.edu/cgi/viewcontent.cgi?article=1028&context=research_days_posters_2021)
- Şahin, M. (2026). Joint modeling of local and global facial dynamics for hand strength estimation in competitive poker. MS thesis, Bilkent. https://repository.bilkent.edu.tr/items/d0272133-69c3-46c4-b81c-75efe4ba4d4d
- Takabatake, S., & Shimada, K. The eyes are the windows to the soul? Analysis of deception in poker games. IPSJ Kyushu. https://www.ipsj-kyushu.jp/page/ronbun/hinokuni/1010/Papers/A1-4.pdf
- Lee, J. (2013). Deception and arousal in Texas Hold 'em poker. MA thesis, Univ. of Waterloo. https://hdl.handle.net/10012/7500
- Palomäki, J., et al. (2013). Anticipatory electrodermal activity and decision making in a computer poker-game. J. Neuroscience, Psychology, and Economics, 6(1), 55–70. https://doi.org/10.1037/npe0000002 ; dissertation https://hdl.handle.net/10138/41569
- Sung, M., & Pentland, A. (2009). Stress and lie detection through non-invasive physiological sensing. Biomedical Soft Computing and Human Sciences 14(2). https://www.jstage.jst.go.jp/article/ijbschs/14/2/14_KJ00006627630/_article/-char/en
- Nagasawa, H., & Sumi, K. Facial expression and physiological analysis of bluffing in card game psychological warfare. https://doi.org/10.2991/978-94-6239-638-8_18
- Nakayama, M., & Shoda, K. (2020). Impact of evoked reward expectation on ocular information during a controlled card game. ETRA. https://doi.org/10.1145/3379156.3391350
- Mandjes, Q. C. T. (2019). (In)Capable deceivers: What a game of poker tells about possible individual deceiving differences. BSc thesis, Univ. of Twente. https://essay.utwente.nl/78093/
- Browning, E., Huynh, C., & Peissig, J. (2013). Show me your poker face: Are poker players better at recognizing emotional expressions? Journal of Vision (VSS abstract). https://jov.arvojournals.org/article.aspx?articleid=2142706

Exposed-card data and industry sources
- Lacaku (2026-12-14). I parsed 29,050 exposed-card live $1/$2–$1/$3 NLH hands. Two Plus Two. https://twoplustwo.com/Live-No-Limit-Holdem-Cash/1400f/I-parsed-29050-exposed-card-live-1213-NLH-hands--here-are-the-5-biggest-empirical-deviations-from-GTO
- Poker Crushers (2026-11-23, updated 11-24). Timing tells au poker live : ce que le chrono révèle vraiment. https://poker-crushers.com/blog/timing-tells-au-poker-live
- Street Poker (2026-09). Live players limp aces 23% of the time under the gun; c-bet frequency in live tournaments; open-raise sizes; cash vs tournament. https://streetpoker.pro/blog/
- BluffRead (2026). Show pages, e.g. https://bluffread.com/shows/poker-at-the-lodge
- Hand2Note: Live Poker Database https://www.hand2note.com/LivePokerDatabase ; Master reading tells with the Live Poker Database https://hand2note.com/Blog/Databases/master-reading-tells-with-the-live-poker-database ; 5 guidelines for bluff-catching on the river https://hand2note.com/Blog/Features/5-guidelines-for-bluff-catching-on-the-river ; Weak lines in poker https://hand2note.com/Blog/Features/weak-lines-in-poker-profitable-bluffing-opportunities
- anongto (2026-10-25). How often does the Ignition pool bluff? https://anongto.com/blog/what-ignition-bets-actually-hold/
- Saulo Costa, Timing Tells Blueprint: https://www.saulocosta.poker/courses/timing-tells-blueprint ; data quoted at https://elitepokerguide.io/product/saulo-costa-timing-tells-blueprint/ and student flashcards https://www.brainscape.com/flashcards/module-6-exploiting-turn-18766104/packs/22783079
- Beyond Tells (Eastman): https://www.beyondtells.com/pokerresearch/how-we-do-a-full-behavioral-breakdown-of-a-poker-player ; https://www.poker.org/latest-news/what-not-to-look-for-blake-eastman-on-what-we-get-wrong-about-poker-tells-atGon9h15Kuq/
- Elwood, Z.: Poker tells at live $1-2 no-limit https://www.readingpokertells.com/2012/11/poker-tells-at-live-1-2-no-limit/ ; WSOP Kassouf speech play https://www.readingpokertells.com/2017/06/wsop-prep-some-poker-tells-from-the-world-series-of-poker/
- Hanson, B.: Raises to overbets https://crushlivepoker.com/articles/raises-to-overbets ; Bet sizing patterns https://crushlivepoker.com/articles/bet-sizing-patterns ; Responding to donks https://crushlivepoker.com/articles/responding-to-donks
