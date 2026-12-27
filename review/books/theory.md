# Theory books: preflop ranges and rules for the trainer

Compiled 2026-12-22 from his own copies of five books (text in `review/books/text/`, PDFs in `~/Downloads/personal/software/poker-trainer/data/books/`). Personal use inside the app: range tables are transcribed, explanations are paraphrased.

**Bottom line**
- **Range tables found** (Section 1): Acevedo, *Modern Poker Theory*, has 305 solver charts. They cover 6-max cash at 100bb (every spot); heads-up cash at 100bb, with and without rake; and 9-max tournament play with a 12.5% ante at 15, 25, 40 and 60bb (every spot), plus 20bb and 30bb examples, tables of opening frequency by depth from 10bb to 80bb, and open-shove charts up to 10bb. *GTO Poker Simplified* adds a few 100bb charts. *Mathematics of Poker* has heads-up jam-or-fold tables without antes. Sklansky & Miller have Sklansky-Chubukov numbers and an old limp-heavy hand chart.
- **50bb 9-max cash** has no chart in any of the books. It can be built (Section 2.1) from Acevedo's 9-max 40bb and 60bb charts plus the app's own 9-max 100bb cash chart. Section 2.1 gives derived opening ranges and the rules for the rest of the tree. Confidence: medium.
- **200bb and 3-handed**: none of the books has these charts. For 3-handed, Acevedo's 6-max button and blind charts are a good stand-in, with a small widening for bunching. For 200bb, use the rules in Section 2.2 to edit the 100bb charts.

**How the charts were transcribed.** Every Acevedo chart is an image. Each page was rendered at 2x and the coloured bar in every cell was measured. Colours: red = raise / 3-bet / 4-bet, pink = all-in when the chart also has a non-all-in raise, black = call / limp / check, grey = fold, white = hand not in the range at that point. The measured totals were then compared with the totals printed under each chart. For charts that follow an earlier action, the comparison weights each hand by how often it reaches the spot (for example, the opener's raise frequency). Results: 252 of 305 charts match the printed totals within 1 point, 287 within 2.5 points, and the median gap is 0.3 points. The few larger gaps are flagged in the charts, and five of them are book misprints.

**Notation.** Hands listed plainly are played that way at least 88% of the time. "~75%" covers 63-88%, "~50%" covers 38-63%, "~25%" covers 12-38%, and mixes under 12% are left out. A hand that mixes two actions appears under both. Hands not listed fold. Charts for spots after an earlier action also list "Fold (of hands that reach this spot)". "Book" = the printed totals, "Measured" = the transcription's totals. Page numbers are PDF pages, which are the same as the `[[page N]]` markers in the text files. Acevedo's seats are UTG, UTG+1, UTG+2, LJ, HJ, CO, BN, SB, BB; the app calls them UTG, UTG1, MP, LJ, HJ, CO, BTN.

## Contents
1. Range tables found
   - 1.1 Acevedo 6-max cash 100bb
   - 1.2 Acevedo heads-up cash 100bb
   - 1.3 Acevedo 9-max tournament with ante, by stack depth: depth tables, 60bb, 40bb, 30/20bb, 25bb, 15bb, push charts
   - 1.4 GTO Poker Simplified
   - 1.5 Mathematics of Poker jam-or-fold
   - 1.6 Sklansky & Miller
2. Which gaps each can fill and how: corrections; 50bb 9-max; 200bb; 3-handed; straddles
3. Key theoretical rules: ratios and MDF; sizing; position; SPR and depth; preflop construction; post-flop; exploits; short stacks
4. What's still missing

## 1. Range tables found

### 1.1 Acevedo, 6-max cash, 100bb (Chapter 5)
Setting: online 6-max cash, $2/$5, 5% rake capped at $3 (0.6bb), no ante, 100bb effective, solver equilibrium (p.180). Sizes used by every chart (p.180-181): open 2.5bb from LJ/HJ/CO/BN, SB opens 3bb or limps; 3-bet 8.5bb in position, 10bb out of position (+2-3bb when squeezing); 4-bet 23bb; 5-bet all-in. Blind vs blind: SB limp, BB iso-raise to 3.5bb, SB limp-reraise to 13bb, BB 4-bet 28bb; or SB open 3bb, BB 3-bet 9bb, SB 4-bet 24bb. Positions: LJ, HJ, CO, BN, SB, BB (LJ = first to act).

**HR27: "A typical online 6-max cash EP RFI range"** (p.162). Read visually (a simple two-colour chart). Book total 17.65%, which this transcription reproduces exactly (234 combos). Confidence: high.
- Raise 2.5x: 44+, A2s+, K8s+, Q9s+, JTs, ATo+, KJo+, QJo

#### Raise first in (RFI)
**HR47: LJ RFI** (p.200)
Book: Raise 2.5x 17.1 / Fold 82.9. Measured: Raise 2.5x 17.0 / Fold 83.0. Confidence: high.
- Raise 2.5x: 77+, A3s+, K9s+, Q9s+, JTs, T9s, ATo+, KJo+; ~75%: K8s; ~50%: 66, QJo; ~25%: 55, K7s-K5s, J9s, 87s, 76s, 65s, 54s, KTo

**HR42: HJ RFI** (p.194)
Book: Raise 2.5x 21.4 / Fold 78.6. Measured: Raise 2.5x 21.3 / Fold 78.7. Confidence: high.
- Raise 2.5x: 66+, A2s+, K7s+, Q9s+, J9s+, T9s, ATo+, KTo+, QJo; ~75%: 55, K6s; ~50%: K5s, Q8s, T8s, 98s, QTo; ~25%: 44-22, 87s, 76s, 65s, 54s, A9o, JTo

**HR38: CO RFI** (p.189)
Book: Raise 2.5x 27.8 / Fold 72.2. Measured: Raise 2.5x 27.7 / Fold 72.2. Confidence: high.
- Raise 2.5x: 44+, A2s+, K4s+, Q6s+, J8s+, T8s+, 97s+, 87s, A9o+, KTo+, QTo+, JTo; ~75%: A8o; ~50%: 33-22, K3s, T7s, 76s; ~25%: J7s, 65s, 54s, A5o, K9o, T9o

**HR35: BN RFI** (p.185)
Book: Raise 2.5x 43.4 / Fold 56.6. Measured: Raise 2.5x 43.3 / Fold 56.6. Confidence: high.
- Raise 2.5x: 22+, A2s+, K2s+, Q3s+, J4s+, T6s+, 96s+, 85s+, 75s+, 64s+, 53s+, A5o+, K8o+, Q9o+, J9o+, T9o, 98o; ~75%: T8o; ~50%: A4o; ~25%: Q2s, 74s, J8o, 87o

**HR32: SB RFI** (p.182)
Book: 3x 24.4 / Limp 37.7 / Fold 37.9. Measured: 3x 24.5 / Limp 37.7 / Fold 37.8. Confidence: high.
- 3x: AKs, ATs-A9s, QTs+; ~75%: QQ-99, AJs, A8s-A7s, A5s, K9s+, Q2s, JTs, J5s-J4s, T9s, T6s, 74s, AQo, A7o; ~50%: KK+, 88-22, AQs, A4s, K8s, K6s-K5s, Q9s, Q6s-Q3s, J9s, J7s-J6s, T8s, 98s, 96s, 86s-85s, 75s, 64s+, 53s+, AKo, AJo-A8o, A6o-A5o, KJo+, K9o-K7o, Q9o, J9o, T8o+, 98o, 87o; ~25%: A6s, A3s, K7s, K4s, K2s, Q8s-Q7s, J8s, J3s, T7s, T5s-T4s, 97s, 95s, 87s, 76s, 63s, 43s, A4o, KTo, K6o, QTo+, Q8o, JTo, J8o, 97o, 76o
- Limp: A2s, K3s, J2s, T3s, 94s, 84s, A3o-A2o, K5o, Q7o, J7o, T7o; ~75%: A6s, A3s, K7s, K4s, K2s, Q8s-Q7s, J8s, J3s, T7s, T5s-T4s, T2s, 97s, 95s, 87s, 76s, 63s, 43s, A4o, KTo, K6o, K4o, QTo+, Q8o, Q6o, JTo, J8o, 97o, 76o; ~50%: KK+, 88-22, AQs, A4s, K8s, K6s-K5s, Q6s-Q3s, J7s-J6s, T8s, 98s, 96s, 93s, 86s-85s, 75s, 64s+, 53s+, AKo, AJo-A8o, A6o-A5o, KJo+, K9o-K7o, Q9o, Q5o, J9o, T8o+, 98o, 86o+, 65o; ~25%: QQ-99, AJs, A8s-A7s, A5s, K9s+, Q9s, Q2s, J9s+, J5s-J4s, T9s, T6s, 74s, AQo, A7o, 96o

#### Blind vs blind follow-ups
**HR33: SB Limp vs BB 3.5x Iso Raise** (p.183)
Book: L/R 13.4 / Call 39.8 / Fold 46.8. Measured: L/R 12.1 / Call 40.4 / Fold 47.5. Confidence: high.
- L/R: 99+, A8s+, A5s, K9s+, QTs+, J9s+, T9s, AQo+; ~75%: Q9s, AJo; ~50%: T8s, 98s, 76s, 65s, 54s, KQo; ~25%: 88, A4s, K6s, J8s, T7s, 97s, 87s, 64s, ATo-A9o, KJo-KTo, QJo, JTo
- Call: 77-22, A7s-A6s, A3s-A2s, K8s-K7s, K5s-K2s, Q8s-Q2s, J7s-J5s, T6s, 96s, 86s-85s, 75s, 53s, A8o-A7o, A5o, K9o, QTo-Q9o, J9o, T9o; ~75%: 88, A4s, K6s, J8s, J4s, T7s, 97s, 87s, 74s, 64s, ATo-A9o, KJo-KTo, QJo, JTo; ~50%: T8s, 98s, 76s, 65s, 54s, KQo, 98o; ~25%: Q9s, 43s, AJo, A6o, A4o, T8o
- Fold (of hands that reach this spot): J3s-J2s, T5s-T2s, 95s-93s, 84s, 63s, 52s, A3o-A2o, K8o-K4o, Q8o-Q5o, J8o-J7o, T7o, 97o-96o, 86o+, 76o, 65o; ~75%: 43s, A6o, A4o, T8o; ~50%: 98o; ~25%: J4s, 74s

**HR34: SB 3x Raise vs BB 3-bet** (p.184)
Book: 4-bet 17.2 / Call 37.4 / Fold 45.4. Measured: 4-bet 17.5 / Call 37.5 / Fold 45.1. Confidence: high.
- 4-bet: JJ+, AKs, AKo; ~75%: AQo-ATo; ~50%: TT, K5s, KJo+; ~25%: AQs, KTs, JTs, J8s, T8s+, 98s, 65s, KTo, QJo
- Call: 99-22, AJs-A2s, KJs+, K9s-K6s, K4s, Q8s+, J9s, T7s, 97s, 86s+, 76s, 54s; ~75%: AQs, KTs, JTs, J8s, T8s+, 98s, 65s, KTo, QJo, JTo; ~50%: TT, K5s, Q7s, 75s, KJo+; ~25%: 64s, AQo-ATo
- Fold (of hands that reach this spot): K3s-K2s, Q6s-Q2s, J7s-J2s, T6s-T4s, 96s-95s, 85s-84s, 74s, 63s, 53s, 43s, A9o-A3o, K9o-K6o, QTo-Q8o, J9o-J8o, T7o+, 97o+, 87o, 76o; ~75%: 64s; ~50%: Q7s, 75s

**HR84: BB vs SB Open** (p.247)
Book: 3-bet 16.3 / Call 48.3 / Fold 35.4. Measured: 3-bet 15.9 / Call 48.7 / Fold 35.4. Confidence: high.
- 3-bet: TT+, ATs+, KJs+, AKo; ~75%: A5s, KTs, 98s, 76s, 54s, AQo; ~50%: 99, QJs, JTs, T9s, 87s, 65s, A6o, J8o-J7o, T7o; ~25%: 88-55, A4s-A3s, K9s, K6s, QTs, J9s, J6s-J3s, T6s-T2s, 97s, 95s-93s, AJo, A7o, A4o-A2o, KQo, K9o-K4o, Q9o-Q8o, Q6o, J9o, T8o, 97o
- Call: 44-22, A9s-A6s, A2s, K8s-K7s, K5s-K2s, Q9s-Q2s, J8s-J7s, J2s, T8s-T7s, 96s, 92s, 86s-84s, 75s-73s, 64s-62s, 53s-52s, 42s+, 32s, ATo-A8o, A5o, KJo-KTo, QTo+, JTo, T9o, 98o, 87o, 76o, 65o, 54o; ~75%: 88-55, A4s-A3s, K9s, K6s, QTs, J9s, J6s-J3s, T6s-T2s, 97s, 95s-93s, AJo, A7o, A4o-A2o, KQo, K9o-K5o, Q9o-Q8o, J9o, T8o, 97o, 86o; ~50%: 99, QJs, JTs, T9s, 87s, 83s, 65s, A6o, K4o, Q6o, J8o-J7o, T7o; ~25%: A5s, KTs, 98s, 76s, 54s, AQo, Q7o, 75o, 53o

**HR85: BB vs SB 4-bet** (p.248)
Book: 5-bet All-in 12.6 / Call 46.2 / Fold 41.2. Measured: 5-bet All-in 12.9 / Call 46.9 / Fold 40.2. Confidence: high.
- 5-bet All-in: AKo; ~75%: QQ-JJ, A5s; ~25%: KK, TT, QJs
- Call: AA, 99-33, ATs+, A4s-A2s, K4s+, QTs-Q9s, J9s+, T8s+, 97s+, 86s+, 76s, 64s+, 53s+, AQo-AJo, KJo+; ~75%: KK, TT, QJs; ~25%: QQ-JJ, A5s
- Fold (of hands that reach this spot): J6s-J2s, T6s-T2s, 96s-92s, 84s, 73s, 62s, A9o-A2o, KTo-K4o, QTo-Q5o, J9o-J7o, T7o+, 97o+, 86o+

**HR86: BB vs SB Limp** (p.249)
Book: 3.5x 40.6 / Check 59.4. Measured: 3.5x 40.1 / Check 59.9. Confidence: high.
- 3.5x: 55+, A8s+, A5s-A3s, K9s+, Q9s+, J9s+, T8s+, 97s+, 87s, 76s, 65s, 54s, AJo+, KQo; ~75%: 44-33, K6s, J8s, 86s, 84s, 74s, 63s, A9o, Q6o-Q5o; ~50%: 22, A7s, K8s, K2s, Q2s, T4s-T2s, 94s-93s, 85s, 75s, 73s, 64s, 52s, 32s, ATo, A2o, KJo, K5o-K3o, Q8o, Q4o, J8o-J5o, T8o-T6o, 97o-96o, 86o+, 75o; ~25%: A6s, A2s, K7s, K5s-K4s, Q4s-Q3s, J4s-J2s, T7s, 96s-95s, 92s, 83s-82s, 62s, 42s+, A5o, A3o, KTo-K9o, K6o, K2o, Q9o+, Q7o, Q3o, J9o+, J4o-J2o, T9o, T5o-T2o, 98o, 95o, 85o, 76o, 74o, 64o+, 53o+, 43o
- Check: K3s, Q8s-Q5s, J7s-J5s, T6s-T5s, 72s, 53s, A8o-A6o, A4o, K8o-K7o, Q2o, 94o-92o, 84o-82o, 73o-72o, 63o-62o, 52o, 42o, 32o; ~75%: A6s, A2s, K7s, K4s, Q4s-Q3s, J4s-J2s, T7s, 96s-95s, 92s, 83s-82s, 62s, 42s+, A5o, A3o, KTo-K9o, K6o, K2o, Q9o+, Q7o, Q3o, J9o+, J4o-J2o, T9o, T5o-T2o, 98o, 95o, 85o, 76o, 74o, 64o+, 54o, 43o; ~50%: 22, A7s, K8s, K5s, K2s, Q2s, T4s-T2s, 94s-93s, 85s, 75s, 73s, 64s, 52s, 32s, ATo, A2o, KJo, K5o-K3o, Q8o, Q4o, J8o-J5o, T8o-T6o, 97o-96o, 86o+, 75o, 53o; ~25%: 44-33, K6s, J8s, 86s, 84s, 74s, 63s, A9o, Q6o-Q5o

**HR87: BB vs SB L/R** (p.250)
Book: 4-bet 7.3 / Call 41.3 / Fold 51.4. Measured: 4-bet 7.4 / Call 42.0 / Fold 50.6. Confidence: high.
- 4-bet: ~75%: KK, AKs, KTo; ~50%: AA, QQ-JJ, AKo, ATo; ~25%: TT, A8s, K9s, Q8s, AQo-AJo, KJo, QJo
- Call: 99-22, AQs-A9s, A7s-A2s, KTs+, K8s-K4s, Q9s+, J8s+, T7s+, 97s+, 86s+, 76s, 65s, 54s, KQo; ~75%: TT, A8s, K9s, Q8s, AQo-AJo, KJo, QJo; ~50%: AA, QQ-JJ, AKo, ATo; ~25%: KK, AKs, 75s, 64s, 53s, KTo, JTo
- Fold (of hands that reach this spot): K3s-K2s, Q7s-Q2s, J7s-J2s, T6s-T2s, 96s-92s, 85s-82s, 74s-72s, 63s-62s, 52s, 42s+, 32s, A9o-A2o, K9o-K2o, QTo-Q2o, J9o-J2o, T2o+, 92o+, 84o+, 74o+, 63o+, 52o+, 42o+, 32o; ~75%: 64s, JTo; ~50%: 75s, 53s

#### Opener facing a 3-bet
**HR48: LJ vs HJ 3-bet** (p.202)
Book: 4-bet 21.8 / Call 15.1 / Fold 63.1. Measured: 4-bet 22.2 / Call 13.9 / Fold 64.0. Confidence: high.
- 4-bet: KK+, AKs; ~75%: QQ, KQs, AKo; ~50%: JJ, AJs, KJs; ~25%: TT-99, AQs, ATs, A5s, AQo
- Call: 44-22, 98s, 87s, 76s, 65s, 54s; ~75%: 55, AQs; ~50%: JJ-TT, AJs; ~25%: QQ, 99-66, ATs, A5s, KJs+, JTs, T9s, AKo
- Fold (of hands that reach this spot): A9s-A6s, A4s-A2s, K9s-K5s, Q9s+, J9s, AJo-ATo, KTo+, QTo+; ~75%: 88-66, A5s, KTs, JTs, T9s, AQo; ~50%: 99, ATs; ~25%: TT, 55

**HR49: LJ vs CO 3-bet** (p.203)
Book: 4-bet 23.8 / Call 13.8 / Fold 62.4. Measured: 4-bet 24.3 / Call 12.5 / Fold 63.2. Confidence: high.
- 4-bet: QQ+, AKs; ~75%: JJ, AJs, KQs, AKo; ~50%: TT, KJs, AQo; ~25%: 99, AQs, ATs
- Call: 44-22, 98s, 87s, 76s, 65s, 54s; ~75%: 55, AQs; ~50%: TT, KJs; ~25%: JJ, 99-66, AJs-ATs, A5s, KQs, JTs, T9s, AKo
- Fold (of hands that reach this spot): A9s-A6s, A4s-A2s, K9s-K5s, Q9s+, J9s, AJo-ATo, KTo+, QTo+; ~75%: 88-66, A5s, KTs, JTs, T9s; ~50%: 99, ATs, AQo; ~25%: TT, 55

**HR50: LJ vs BN 3-bet** (p.204)
Book: 4-bet 21.9 / Call 23.3 / Fold 54.9. Measured: 4-bet 22.4 / Call 22.3 / Fold 55.3. Confidence: high.
- 4-bet: KK+, AKs; ~75%: KJs, AKo; ~50%: QQ-TT, AJs-ATs, KQs, KTs, AQo; ~25%: A5s
- Call: 55-22, AQs, 98s, 87s, 76s, 65s, 54s; ~75%: 99; ~50%: QQ-TT, 88-66, AJs-ATs, A5s, KQs; ~25%: A9s, A4s, KJs-KTs, QTs+, JTs, T9s, AKo
- Fold (of hands that reach this spot): A8s-A6s, A3s-A2s, K9s-K5s, Q9s, J9s, AJo-ATo, KTo+, QTo+; ~75%: A9s, A4s, QTs+, JTs, T9s; ~50%: 88-77, AQo; ~25%: 99, 66, A5s, KTs

**HR51: LJ vs SB 3-bet** (p.205)
Book: 4-bet 11.5 / Call 36.6 / Fold 51.9. Measured: 4-bet 10.9 / Call 37.0 / Fold 52.1. Confidence: high.
- 4-bet: AA; ~75%: AKs; ~50%: KK; ~25%: JJ, AJs, A5s, KTs+, AQo+
- Call: QQ, TT, 55-22, AQs, QJs, 98s, 87s, 76s, 65s, 54s; ~75%: JJ, 99, 66, AJs-ATs, A5s, KJs+, JTs, AKo; ~50%: KK, 88-77, A4s, KTs, T9s; ~25%: AKs, A3s, QTs, AQo
- Fold (of hands that reach this spot): A9s-A6s, A2s, K9s-K5s, Q9s, J9s, AJo-ATo, KTo+, QTo+; ~75%: A3s, QTs; ~50%: 88-77, A4s, T9s, AQo; ~25%: 99, 66, ATs, KTs, JTs

**HR52: LJ vs BB 3-bet** (p.206)
Book: 4-bet 9.5 / Call 38.8 / Fold 51.7. Measured: 4-bet 8.9 / Call 39.0 / Fold 52.0. Confidence: high.
- 4-bet: AA; ~75%: AKs; ~50%: KK; ~25%: ATs, A5s-A4s, KJs, AKo
- Call: QQ-TT, 55-22, AQs-AJs, KQs, 98s, 87s, 76s, 65s, 54s; ~75%: 99, 66, ATs, A5s-A4s, KJs, QJs, AKo; ~50%: KK, 88-77, KTs, QTs, JTs, T9s; ~25%: AKs, A9s-A8s, A3s
- Fold (of hands that reach this spot): A7s-A6s, A2s, K9s-K5s, Q9s, J9s, AQo-ATo, KTo+, QTo+; ~75%: A9s-A8s, A3s; ~50%: 88-77, KTs, QTs, JTs, T9s; ~25%: 99, 66, QJs

**HR43: HJ vs CO 3-bet** (p.196)
Book: 4-bet 22.2 / Call 14.5 / Fold 63.3. Measured: 4-bet 22.9 / Call 13.4 / Fold 63.6. Confidence: high.
- 4-bet: QQ+, AKs; ~75%: JJ, KJs+, AQo+; ~50%: TT, AJs-ATs, KTs; ~25%: 99
- Call: 44-22, AQs, 76s, 65s, 54s; ~75%: 87s; ~50%: TT-88, AJs; ~25%: JJ, 77-55, ATs, A5s, KTs+, QJs, JTs, T9s, 98s, AKo
- Fold (of hands that reach this spot): A9s-A6s, A4s-A2s, K9s-K4s, QTs-Q8s, J9s-J8s, T8s, AJo-A9o, KTo+, QTo+, JTo; ~75%: 77-55, A5s, QJs, JTs, T9s, 98s; ~50%: 88; ~25%: 99, ATs, 87s

**HR44: HJ vs BN 3-bet** (p.197)
Book: 4-bet 21.6 / Call 20.8 / Fold 57.6. Measured: 4-bet 22.3 / Call 19.6 / Fold 58.1. Confidence: high.
- 4-bet: QQ+, AKs, AQo; ~75%: ATs, KJs-KTs, AKo; ~50%: JJ-TT, KQs; ~25%: 99-88, AJs, A5s
- Call: 44-22, AQs, 87s, 76s, 65s, 54s; ~75%: 99-88, AJs; ~50%: JJ-TT, 77-55, A5s, KQs, QTs+, JTs; ~25%: ATs-A9s, A4s, KJs-KTs, T9s, 98s, AKo
- Fold (of hands that reach this spot): A8s-A6s, A3s-A2s, K9s-K4s, Q9s-Q8s, J9s-J8s, T8s, AJo-A9o, KTo+, QTo+, JTo; ~75%: A9s, A4s, T9s, 98s; ~50%: 77-55, A5s, QTs+, JTs; ~25%: 88

**HR45: HJ vs SB 3-bet** (p.198)
Book: 4-bet 11.1 / Call 36.3 / Fold 52.6. Measured: 4-bet 10.8 / Call 36.5 / Fold 52.8. Confidence: high.
- 4-bet: AA; ~75%: AKs; ~50%: KK, AQo; ~25%: JJ, AJs-ATs, A5s, K9s+, AKo
- Call: QQ, TT-99, 44-22, AQs, QJs, JTs, 87s, 76s, 65s, 54s; ~75%: JJ, 88-77, AJs-ATs, A5s, KTs+, QTs, AKo; ~50%: KK, 66-55, A4s, T9s, 98s, AQo; ~25%: AKs, A3s, K6s, J9s
- Fold (of hands that reach this spot): A9s-A6s, A2s, K8s-K7s, K5s-K4s, Q9s-Q8s, J8s, T8s, AJo-A9o, KTo+, QTo+, JTo; ~75%: A3s, K9s, K6s, J9s; ~50%: 66-55, A4s, T9s, 98s; ~25%: 88-77, QTs

**HR46: HJ vs BB 3-bet** (p.199)
Book: 4-bet 9.6 / Call 39.1 / Fold 51.4. Measured: 4-bet 8.6 / Call 39.8 / Fold 51.6. Confidence: high.
- 4-bet: AA; ~75%: AKs; ~50%: KK; ~25%: JJ, A9s, A4s-A3s, KJs-KTs, AQo+
- Call: QQ, TT-99, 44-22, AQs-ATs, A5s, KQs, QTs+, JTs, 87s, 76s, 65s, 54s; ~75%: JJ, 88-77, A4s, KJs-KTs, AKo; ~50%: KK, 66-55, A9s, A3s, T9s, 98s; ~25%: AKs, A8s-A7s, AQo
- Fold (of hands that reach this spot): A6s, A2s, K9s-K4s, Q9s-Q8s, J9s-J8s, T8s, AJo-A9o, KTo+, QTo+, JTo; ~75%: A8s-A7s; ~50%: 66-55, T9s, 98s, AQo; ~25%: 77, A9s, A3s

**HR39: CO vs BN 3-bet** (p.191)
Book: 4-bet 20.6 / Call 20.4 / Fold 59.0. Measured: 4-bet 21.1 / Call 19.6 / Fold 59.3. Confidence: high.
- 4-bet: QQ+, AKs, AQo+; ~75%: JJ-TT, KJs-KTs; ~50%: ATs; ~25%: 99-77, A9s, A5s, QJs, JTs, AJo, KQo
- Call: 33-22, AQs-AJs, KQs, 86s, 65s, 54s; ~75%: 99-77, QTs, JTs, 76s; ~50%: 66-44, ATs-A9s, A5s, K9s, QJs, T9s; ~25%: JJ-TT, A8s, A4s, KJs-KTs, 98s, 87s
- Fold (of hands that reach this spot): A7s-A6s, A3s-A2s, K8s-K3s, Q9s-Q5s, J9s-J7s, T8s-T7s, 97s, ATo-A7o, A5o, KJo-K9o, Q9o+, JTo, T9o; ~75%: A8s, A4s, 98s, 87s, AJo, KQo; ~50%: 66-44, K9s, T9s; ~25%: A9s, A5s, QTs, 76s

**HR40: CO vs SB 3-bet** (p.192)
Book: 4-bet 11.1 / Call 35.8 / Fold 53.1. Measured: 4-bet 11.1 / Call 36.0 / Fold 53.0. Confidence: high.
- 4-bet: AA, AKs; ~75%: KK; ~50%: AQo; ~25%: QQ-TT, ATs-A9s, A5s, AKo, AJo, KQo
- Call: 99-77, 33-22, AQs-AJs, KTs+, QTs+, JTs, T9s, 86s, 76s, 65s, 54s; ~75%: QQ-TT, 66, ATs-A9s, A5s-A4s, J9s, AKo; ~50%: 55-44, A3s, K9s, T8s, 98s, 87s, AQo; ~25%: KK, K6s, AJo, KQo
- Fold (of hands that reach this spot): A8s-A6s, A2s, K8s-K7s, K5s-K3s, Q9s-Q5s, J8s-J7s, T7s, 97s, ATo-A7o, A5o, KJo-K9o, Q9o+, JTo, T9o; ~75%: K6s; ~50%: 55-44, A3s, K9s, T8s, 98s, 87s, AJo, KQo; ~25%: 66, A4s

**HR41: CO vs BB 3-bet** (p.193)
Book: 4-bet 10.3 / Call 37.6 / Fold 52.1. Measured: 4-bet 9.4 / Call 38.3 / Fold 52.3. Confidence: high.
- 4-bet: AA, AKs; ~75%: KK; ~50%: AQo; ~25%: QQ-JJ, ATs-A8s, K9s, AKo, AJo, KQo
- Call: TT-77, 33-22, AQs-AJs, A5s-A4s, KTs+, QTs+, JTs, T9s, 76s, 65s, 54s; ~75%: QQ-JJ, 66, ATs-A8s, A3s, J9s, AKo; ~50%: 55-44, K9s, 87s, AQo, KQo; ~25%: KK, A7s, K6s, 98s
- Fold (of hands that reach this spot): A6s, A2s, K8s-K7s, K5s-K3s, Q9s-Q5s, J8s-J7s, T8s-T7s, 97s, 86s, ATo-A7o, A5o, KJo-K9o, Q9o+, JTo, T9o; ~75%: A7s, K6s, 98s, AJo; ~50%: 55-44, 87s, KQo; ~25%: 66, A8s, A3s, K9s, J9s

**HR36: BN vs SB 3-bet** (p.187)
Book: 4-bet 8.1 / Call 48.9 / Fold 43.1. Measured: 4-bet 7.3 / Call 50.0 / Fold 42.7. Confidence: high.
- 4-bet: KK+, AKs; ~50%: ATo; ~25%: QQ-TT, A7s-A6s, K5s, Q8s, AKo, AJo, KJo
- Call: 99-22, AQs-A8s, A5s-A2s, K6s+, Q9s+, J8s+, T7s+, 96s+, 86s+, 75s+, 64s+, 53s+, AQo, KQo; ~75%: QQ-TT, A7s-A6s, K5s, Q8s, AKo, AJo, KJo; ~50%: ATo, JTo; ~25%: K4s, QTo+
- Fold (of hands that reach this spot): K3s-K2s, Q7s-Q2s, J7s-J4s, T6s-T5s, 85s, 74s, A9o-A4o, KTo-K8o, Q9o, J9o-J8o, T8o+, 98o, 87o; ~75%: K4s, QTo; ~50%: QJo, JTo

**HR37: BN vs BB 3-bet** (p.188)
Book: 4-bet 8.6 / Call 47.3 / Fold 44.5. Measured: 4-bet 7.2 / Call 49.9 / Fold 42.8. Confidence: high (totals within 4 pts; residual is reach-weighting).
- 4-bet: KK+, AKs; ~50%: ATo; ~25%: QQ-TT, A7s-A6s, K5s, Q8s, AKo, AJo, KJo
- Call: 99-22, AQs-A8s, A5s-A2s, K6s+, Q9s+, J8s+, T7s+, 96s+, 86s+, 75s+, 64s+, 53s+, AQo, KQo; ~75%: QQ-TT, A7s-A6s, K5s, Q8s, AKo, AJo, KJo; ~50%: ATo, JTo; ~25%: K4s, QTo+
- Fold (of hands that reach this spot): K3s-K2s, Q7s-Q2s, J7s-J4s, T6s-T5s, 85s, 74s, A9o-A4o, KTo-K8o, Q9o, J9o-J8o, T8o+, 98o, 87o; ~75%: K4s, QTo; ~50%: QJo, JTo

#### Facing an open (3-bet / call / fold)
**HR56: HJ vs LJ Open** (p.217)
Book: 3-bet 8.1 / Fold 91.8. Measured: 3-bet 8.1 / Fold 91.9. Confidence: high.
- 3-bet: JJ+, ATs+, A5s, KTs+, QJs, AQo+; ~75%: TT; ~50%: 99, A4s, KQo; ~25%: 88-66

**HR58: CO vs LJ Open** (p.219)
Book: 3-bet 8.6 / Fold 91.4. Measured: 3-bet 8.5 / Fold 91.5. Confidence: high.
- 3-bet: TT+, ATs+, A5s, KTs+, QJs, AQo+; ~75%: KQo; ~50%: 99, A4s; ~25%: 88-66, AJo

**HR60: CO vs HJ Open** (p.221)
Book: 3-bet 9.9 / Fold 90.1. Measured: 3-bet 9.8 / Fold 90.2. Confidence: high.
- 3-bet: TT+, ATs+, A5s, KTs+, QJs, AQo+, KQo; ~75%: 99, A4s, AJo; ~50%: A9s; ~25%: 88-55, A3s, QTs, JTs

**HR62: BN vs LJ Open** (p.224)
Book: 3-bet 7.3 / Call 6.9 / Fold 85.8. Measured: 3-bet 7.2 / Call 6.9 / Fold 85.9. Confidence: high.
- 3-bet: KK+, AKs; ~75%: QQ, AQs, AKo, KQo; ~50%: JJ-TT, A9s-A8s, A5s-A3s, KTs-K9s, QTs+, T9s, AQo; ~25%: 99-66, AJs-ATs, A7s, KJs+, K6s, JTs, 65s, 54s, AJo
- Call: ~75%: 99-77, ATs, KJs+, JTs; ~50%: JJ-TT, 66-55, 22, AJs, A9s, A5s-A3s, KTs, QTs+, T9s, 76s, 54s, AQo; ~25%: QQ, 44-33, AQs, A8s-A7s, K9s, J9s, 98s, 87s, 65s, AKo, AJo, KQo

**HR64: BN vs HJ Open** (p.226)
Book: 3-bet 8.8 / Call 6.5 / Fold 84.6. Measured: 3-bet 8.9 / Call 6.3 / Fold 84.8. Confidence: high.
- 3-bet: QQ+, AKs, AKo; ~75%: AQs, A8s-A7s, K9s, Q9s, AJo, KQo; ~50%: JJ-99, A9s, A5s-A3s, KJs-KTs, QTs+, T9s, AQo; ~25%: 88-55, AJs-ATs, KQs, K8s, JTs, QJo
- Call: ~75%: 88-77, AJs-ATs, KQs, JTs; ~50%: JJ-99, 66-55, A9s, A5s-A3s, KJs-KTs, QTs+, T9s, AQo; ~25%: 44-22, AQs, A8s-A7s, K9s, J9s, 98s, 87s, 76s, 65s, 54s, AJo, KJo+

**HR66: BN vs CO Open** (p.228)
Book: 3-bet 11.7 / Call 5.4 / Fold 82.3. Measured: 3-bet 12.0 / Call 5.2 / Fold 82.9. Confidence: high.
- 3-bet: QQ+, AQs+, Q9s, AKo; ~75%: JJ-TT, A8s-A7s, A3s, KJs+, K9s, AQo-ATo, KQo; ~50%: 99-55, AJs-A9s, A6s-A4s, KTs, QTs+, J9s+, T9s, KJo, QJo; ~25%: 44-33, K8s, KTo
- Call: ~50%: 99-55, AJs-ATs, A5s-A4s, QTs+, JTs, T9s; ~25%: JJ-TT, 44-22, A9s-A6s, A3s, K9s+, J9s, 98s, 87s, 76s, AQo-AJo, KJo+

**HR68: SB vs LJ Open** (p.230)
Book: 3-bet 7.3 / Fold 92.7. Measured: 3-bet 7.5 / Fold 91.8. Confidence: high.
- 3-bet: TT+, ATs+, KTs+, QJs, AKo; ~75%: 99, A5s; ~50%: 88, QTs, JTs, AQo; ~25%: 77-66, A4s, 65s, 54s

**HR70: SB vs HJ Open** (p.232)
Book: 3-bet 8.7 / Fold 91.3. Measured: 3-bet 8.6 / Fold 91.4. Confidence: high.
- 3-bet: 99+, ATs+, KTs+, QTs+, JTs, AQo+; ~75%: A5s; ~50%: 88; ~25%: 77-66, A9s, A4s

**HR72: SB vs CO Open** (p.234)
Book: 3-bet 10.9 / Fold 89.1. Measured: 3-bet 10.9 / Fold 89.1. Confidence: high.
- 3-bet: 88+, A9s+, A5s, KTs+, QTs+, JTs, AQo+; ~75%: 77, KQo; ~50%: 66, K9s, J9s, T9s, AJo; ~25%: A8s, A4s

**HR74: SB vs BN Open** (p.236)
Book: 3-bet 15.0 / Fold 85.0. Measured: 3-bet 15.0 / Fold 85.0. Confidence: high.
- 3-bet: 66+, A7s+, A5s, K9s+, Q9s+, J9s+, T9s, AJo+, KQo; ~75%: A4s, T8s, KJo; ~50%: 55, ATo; ~25%: 98s

**HR76: BB vs LJ Open** (p.239)
Book: 3-bet 5.8 / Call 22.8 / Fold 71.2. Measured: 3-bet 5.4 / Call 23.3 / Fold 71.2. Confidence: high.
- 3-bet: QQ+, AKs, KQs; ~75%: AQs, KJs, QJs, AKo; ~50%: JJ, AJs-ATs, A4s, KTs, QTs, JTs; ~25%: TT, A8s-A7s, A5s, A3s, K6s-K5s, Q9s, T9s, 87s, 76s, 65s, 54s
- Call: 99-22, A9s, A6s, A2s, K9s-K7s, K4s-K3s, Q8s, J9s-J8s, T8s-T7s, 96s+, 86s-85s, 75s-74s, 64s, 53s, 43s, AQo-ATo, KJo+; ~75%: TT, A8s-A7s, A5s, A3s, K6s-K5s, K2s, Q9s, Q6s-Q5s, T9s, 87s, 76s, 65s, 54s, QJo; ~50%: JJ, AJs-ATs, A4s, KTs, QTs, Q7s, JTs, J7s, 63s, 52s, 42s, QTo, JTo; ~25%: AQs, KJs, QJs, Q4s, T6s, 95s, 32s, AKo, KTo, T9o

**HR78: BB vs HJ Open** (p.241)
Book: 3-bet 7.6 / Call 23.9 / Fold 68.5. Measured: 3-bet 7.3 / Call 24.3 / Fold 68.4. Confidence: high.
- 3-bet: QQ+, AQs+, KQs, QJs, AKo; ~75%: JJ, AJs, KJs-KTs, QTs, JTs; ~50%: TT, ATs-A9s, A5s; ~25%: 99, A4s-A3s, K6s-K5s, Q9s-Q8s, J9s, T8s+, 98s, 87s, 75s+, 65s, 54s
- Call: 88-22, A8s-A6s, A2s, K9s-K7s, K4s-K2s, Q7s-Q5s, J8s-J7s, T7s, 97s-96s, 86s-85s, 74s, 64s, 53s, 43s, AQo-ATo, KTo+, QJo; ~75%: 99, A4s-A3s, K6s-K5s, Q9s-Q8s, J9s, T8s+, 98s, 87s, 75s+, 65s, 63s, 54s, A9o, QTo, JTo; ~50%: TT, ATs-A9s, A5s, 52s, 42s; ~25%: JJ, AJs, KJs-KTs, QTs, Q4s, JTs, T6s, 95s, 32s, A5o, T9o

**HR80: BB vs CO Open** (p.243)
Book: 3-bet 9.7 / Call 25.7 / Fold 64.6. Measured: 3-bet 9.4 / Call 25.9 / Fold 64.7. Confidence: high.
- 3-bet: JJ+, AJs+, KTs, QTs+, JTs, AKo; ~75%: TT, A5s, KJs+, J9s, T9s; ~50%: 99, A9s, 65s, AQo; ~25%: 88-77, ATs, A8s-A6s, A4s, K9s, K6s-K5s, Q9s-Q8s, Q6s, J8s, 98s, 87s, 76s, 54s, ATo, KJo+, QJo
- Call: 66-22, A3s-A2s, K8s-K7s, K4s-K2s, Q7s, Q5s-Q4s, J7s-J6s, T8s-T7s, 97s-96s, 86s-85s, 75s-74s, 64s, 53s, 43s, AJo, A9o, KTo, QTo, JTo; ~75%: 88-77, ATs, A8s-A6s, A4s, K9s, K6s-K5s, Q9s-Q8s, Q6s, Q3s, J8s, 98s, 87s, 76s, 63s, 54s, ATo, A8o, KJo+, QJo; ~50%: 99, A9s, Q2s, T6s, 65s, 52s, 42s, AQo, A5o, T9o; ~25%: TT, A5s, KJs+, J9s, J5s, T9s, 95s, K9o, J9o, 98o

**HR82: BB vs BN Open** (p.245)
Book: 3-bet 13.4 / Call 43.4 / Fold 43.2. Measured: 3-bet 13.3 / Call 43.5 / Fold 43.2. Confidence: high.
- 3-bet: TT+, AJs+, A5s, KJs+, QTs+, J8s+, T8s+, 98s, 87s, 76s, 65s, 54s, AKo; ~75%: 99, ATs, A4s, KTs, AQo; ~50%: 88-77, A7s, K9s, K7s, Q9s, 97s, KQo; ~25%: 66, A8s, A6s, A3s, K8s, K6s, Q8s, J7s, T7s-T6s, 96s, AJo, KJo
- Call: 55-22, A9s, A2s, K5s-K2s, Q7s-Q2s, J6s-J2s, T5s-T2s, 96s-94s, 86s-84s, 75s-73s, 64s-63s, 53s-52s, 42s+, 32s, ATo-A3o, KTo-K7o, Q8o+, J8o+, T8o+, 98o, 87o, 76o; ~75%: 66, A8s, A6s, A3s, K8s, K6s, Q8s, J7s, T7s-T6s, AJo, KJo, K6o, 65o; ~50%: 88-77, A7s, K9s, K7s, Q9s, 97s, 93s, 62s, KQo, 97o, 54o; ~25%: 99, ATs, A4s, KTs, AQo, A2o

#### 3-bettor facing a 4-bet
**HR57: HJ vs LJ 4-bet** (p.218)
Book: 5-bet All-in 18.4 / Call 43.3 / Fold 38.3. Measured: 5-bet All-in 19.2 / Call 41.7 / Fold 39.1. Confidence: high.
- 5-bet All-in: KK, AKs; ~50%: AA, AKo
- Call: QQ-JJ, 99-22, AQs-AJs, 76s, 65s, 54s; ~75%: TT, KQs; ~50%: AA, AKo; ~25%: A5s-A4s
- Fold (of hands that reach this spot): ATs-A9s, A3s, KJs-K9s, QJs, AQo, KQo; ~75%: A5s-A4s; ~25%: TT, KQs

**HR59: CO vs LJ 4-bet** (p.220)
Book: 5-bet All-in 17.5 / Call 45.1 / Fold 37.4. Measured: 5-bet All-in 18.2 / Call 43.6 / Fold 38.2. Confidence: high.
- 5-bet All-in: KK, AKs; ~50%: AA, AKo
- Call: QQ-JJ, 99-22, AQs-AJs, KQs, 65s, 54s; ~75%: TT; ~50%: AA, AKo; ~25%: A5s-A4s
- Fold (of hands that reach this spot): ATs-A9s, A3s, KJs-KTs, QJs, AQo-AJo, KQo; ~75%: A5s-A4s; ~25%: TT

**HR61: CO vs HJ 4-bet** (p.222)
Book: 5-bet All-in 16.1 / Call 48.2 / Fold 35.8. Measured: 5-bet All-in 16.5 / Call 46.8 / Fold 36.7. Confidence: high.
- 5-bet All-in: KK, AKs; ~50%: AA, AKo; ~25%: QQ
- Call: JJ-22, AQs-AJs, KJs+, 54s; ~75%: QQ; ~50%: AA, A5s; ~25%: ATs, A4s, KTs, AQo+
- Fold (of hands that reach this spot): A9s-A8s, A3s, QTs+, JTs, AJo, KJo+; ~75%: ATs, A4s, KTs, AQo; ~50%: A5s

**HR63: BN vs LJ 4-bet** (p.225)
Book: 5-bet All-in 19.4 / Call 40.0 / Fold 40.6. Measured: 5-bet All-in 20.9 / Call 38.2 / Fold 40.9. Confidence: high.
- 5-bet All-in: KK, AKs; ~75%: AKo; ~50%: AA
- Call: QQ-22, AQs-ATs, KJs+, 76s; ~75%: A5s; ~50%: AA, 54s; ~25%: A4s, JTs, 65s, AQo+
- Fold (of hands that reach this spot): A9s-A6s, A3s, KTs-K8s, K6s-K5s, Q9s+, T9s, AJo, KJo+; ~75%: A4s, JTs, 65s, AQo; ~50%: 54s; ~25%: A5s

**HR65: BN vs HJ 4-bet** (p.227)
Book: 5-bet All-in 18.4 / Call 41.6 / Fold 40.0. Measured: 5-bet All-in 19.8 / Call 40.3 / Fold 39.9. Confidence: high.
- 5-bet All-in: KK, AKs; ~75%: AKo; ~50%: QQ; ~25%: AA
- Call: JJ-22, AQs-ATs, A5s, KTs+, JTs, 54s; ~75%: AA, AQo; ~50%: QQ, A4s, QJs; ~25%: AKo
- Fold (of hands that reach this spot): A9s-A6s, A3s, K9s-K5s, QTs-Q9s, T9s, AJo-ATo, KJo+, QJo; ~50%: A4s, QJs; ~25%: AQo

**HR67: BN vs CO 4-bet** (p.229)
Book: 5-bet All-in 17.1 / Call 45.2 / Fold 37.3. Measured: 5-bet All-in 17.5 / Call 44.2 / Fold 38.2. Confidence: high.
- 5-bet All-in: KK, AKs, AKo; ~75%: QQ; ~50%: JJ
- Call: AA, TT-22, AQs-ATs, A5s, KTs+, K6s, QJs, JTs, AQo; ~75%: A4s, K9s; ~50%: JJ, A3s, T9s; ~25%: QQ, QTs
- Fold (of hands that reach this spot): A9s-A6s, K8s, Q9s, J9s, AJo-ATo, KTo+, QJo; ~75%: QTs; ~50%: A3s, T9s; ~25%: A4s, K9s

**HR69: SB vs LJ 4-bet** (p.231)
Book: 5-bet All-in 20.6 / Call 45.7 / Fold 33.8. Measured: 5-bet All-in 21.0 / Call 45.4 / Fold 33.6. Confidence: high.
- 5-bet All-in: AKs; ~75%: KK+; ~50%: AKo
- Call: QQ-JJ, 99-55, AQs-AJs, 76s, 65s, 54s; ~75%: TT; ~50%: A5s, AKo; ~25%: KK+, ATs, JTs
- Fold (of hands that reach this spot): A4s, KTs+, QTs+, AQo; ~75%: ATs, JTs; ~50%: A5s; ~25%: TT

**HR71: SB vs HJ 4-bet** (p.233)
Book: 5-bet All-in 20.0 / Call 46.8 / Fold 32.8. Measured: 5-bet All-in 21.7 / Call 45.8 / Fold 32.5. Confidence: high.
- 5-bet All-in: KK, AKs; ~75%: AA, AKo; ~25%: JJ
- Call: QQ, TT-55, AQs-AJs, T9s, 76s, 65s, 54s; ~75%: JJ, A5s; ~50%: KJs+; ~25%: AA, ATs, KTs, AKo
- Fold (of hands that reach this spot): A9s, A4s, K9s, QTs+, J9s+, AQo, KQo; ~75%: ATs, KTs; ~50%: KJs+; ~25%: A5s

**HR73: SB vs CO 4-bet** (p.235)
Book: 5-bet All-in 18.6 / Call 52.2 / Fold 29.2. Measured: 5-bet All-in 18.7 / Call 52.2 / Fold 29.1. Confidence: high.
- 5-bet All-in: KK, AKs; ~75%: AKo; ~50%: AA; ~25%: QQ-JJ
- Call: TT-55, AQs-AJs, A5s-A4s, KQs, 76s, 65s, 54s; ~75%: QQ-JJ, ATs, KJs-KTs, T9s; ~50%: AA, JTs, AQo; ~25%: AKo
- Fold (of hands that reach this spot): A9s-A8s, K9s, QTs+, J9s, AJo, KJo+; ~50%: JTs, AQo; ~25%: ATs, KJs-KTs, T9s

**HR75: SB vs BN 4-bet** (p.237)
Book: 5-bet All-in 17.3 / Call 56.0 / Fold 26.5. Measured: 5-bet All-in 17.3 / Call 56.3 / Fold 26.4. Confidence: high.
- 5-bet All-in: KK-QQ, AKs, AKo; ~75%: A5s; ~25%: JJ-TT
- Call: AA, 99-55, AQs-ATs, A4s-A3s, KTs+, K6s, QJs, JTs, T9s, 98s, 87s, 76s, AQo; ~75%: JJ-TT, A9s, K9s, QTs; ~50%: A8s, AJo; ~25%: A7s, A5s
- Fold (of hands that reach this spot): K8s, Q9s, J9s, T8s, ATo, KTo+, QJo, JTo; ~75%: A7s; ~50%: A8s, AJo; ~25%: A9s, K9s, QTs

**HR77: BB vs LJ 4-bet** (p.240)
Book: 5-bet All-in 21.4 / Call 42.2 / Fold 36.4. Measured: 5-bet All-in 24.1 / Call 42.3 / Fold 33.6. Confidence: high (totals within 4 pts; residual is reach-weighting).
- 5-bet All-in: AKs; ~75%: AA; ~50%: KK, AKo; ~25%: QQ, A5s
- Call: JJ-55, AQs-ATs, T9s, 98s, 87s, 76s, 65s; ~75%: QQ, JTs, 54s; ~50%: KK, A5s, AKo; ~25%: AA
- Fold (of hands that reach this spot): A9s-A6s, A4s-A2s, K4s+, Q8s+, J9s-J8s, T8s, 97s, 86s, 75s, 64s, 53s, AQo, ATo, KJo+; ~25%: A5s, JTs, 54s

**HR79: BB vs HJ 4-bet** (p.242)
Book: 5-bet All-in 21.0 / Call 42.5 / Fold 36.5. Measured: 5-bet All-in 22.8 / Call 42.2 / Fold 35.0. Confidence: high.
- 5-bet All-in: AKs; ~75%: KK+; ~50%: AKo; ~25%: JJ
- Call: QQ, TT-44, AQs-ATs, T9s, 98s, 87s, 76s, 65s; ~75%: JJ; ~50%: A5s, KJs, JTs, 54s; ~25%: KK+, KTs, AKo
- Fold (of hands that reach this spot): A9s-A6s, A4s-A2s, KQs, K9s, K7s-K4s, Q8s+, Q6s, J9s-J8s, T8s-T7s, 97s, 86s, 75s, 64s, 53s, AQo-ATo, KJo+, QJo; ~75%: KTs; ~50%: A5s, KJs, JTs, 54s

**HR81: BB vs CO 4-bet** (p.244)
Book: 5-bet 18.8 / Call 49.6 / Fold 31.5. Measured: 5-bet 20.1 / Call 50.8 / Fold 29.1. Confidence: high.
- 5-bet: KK, AKs; ~75%: AKo; ~50%: AA, JJ
- Call: QQ, TT-55, AQs-ATs, A5s, KTs+, T9s, 98s, 86s+, 76s, 65s, 54s; ~75%: A4s, JTs, AQo; ~50%: AA, JJ, 97s; ~25%: A9s, AKo
- Fold (of hands that reach this spot): A8s-A6s, A3s-A2s, K9s, K7s-K4s, Q4s+, J9s-J7s, T8s-T7s, 75s, 64s, 53s, AJo-A9o, KTo+, QTo+, JTo; ~75%: A9s; ~50%: 97s; ~25%: A4s, JTs, AQo

**HR83: BB vs BN 4-bet** (p.246)
Book: 5-bet All-in 19.4 / Call 54.1 / Fold 26.5. Measured: 5-bet All-in 18.4 / Call 62.9 / Fold 18.7. Confidence: medium.
- 5-bet All-in: KK, AKo; ~75%: QQ, AKs; ~50%: TT, A5s; ~25%: JJ
- Call: AA, 99-55, AQs-A7s, A4s-A3s, K9s+, K6s, QTs+, JTs, T9s, 97s+, 87s, 75s+, 64s+, 54s, AQo; ~75%: JJ, K5s; ~50%: TT, A5s; ~25%: QQ, AKs, A6s, T8s
- Fold (of hands that reach this spot): K8s-K7s, K4s, Q9s-Q8s, Q4s, J9s-J5s, T7s-T6s, 96s, AJo-A4o, K9o+, QTo+, J9o+, T9o; ~75%: A6s, T8s; ~25%: K5s

**HR53: BB cold 4-bet ranges (open + 3-bet in front)** (p.209). Nested chart: red = cold 4-bet vs LJ open + HJ 3-bet; pink = hands added vs CO + BN; black = hands added vs BN + SB. Book text: cold 4-bet your whole continuing range, about 3% of hands vs tight ranges and 6% vs wide ones (p.208-209). Confidence: medium (three-colour nesting read by pixel colour; no printed totals).
- vs LJ + HJ (~3.1% of hands): QQ+, AKs, AKo; ~75%: AQs; ~25%: JJ, KQs
- vs CO + BN (~5.3% of hands): TT+, AJs+, KQs, AKo; ~75%: KJs; ~50%: AQo; ~25%: 99, KTs
- vs BN + SB (~6.4% of hands): 99+, AJs+, KJs+, AQo+; ~75%: ATs; ~50%: KTs; ~25%: QJs

### 1.2 Acevedo, heads-up cash, 100bb (Chapter 4 rake example)
Setting: online heads-up cash, $5/$10, $1,000 effective (100bb), no ante. BN (SB) opens 2.5bb or limps; BB 3-bets to 10bb. HR28/30 no rake; HR29/31 rake 4.3% capped at $2.20 (0.22bb) (p.167-171). Rake raises the raise share, cuts limps and calls, and folds more.

**HR28: Heads-up BN GTO strategy (No Rake)** (p.168)
Book: Raise 2.5bb 70.1 / Limp 18.3 / Fold 11.6. Measured: Raise 2.5bb 72.6 / Limp 15.8 / Fold 11.7. Confidence: high.
- Raise 2.5bb: 66+, A2s+, K9s+, K7s, Q8s+, J8s+, T8s+, T5s-T2s, 98s, 94s-92s, 86s+, 83s-82s, 75s+, 73s-72s, 64s+, 62s, 53s+, 32s, AJo+, A6o-A5o, A3o-A2o, KQo, K8o-K3o, Q9o-Q5o, J8o-J7o, T7o-T6o, 97o-96o, 86o-85o; ~75%: 55-22, K8s, K6s-K5s, K3s-K2s, Q7s-Q6s, Q4s, J7s, J5s-J2s, T7s, 97s-95s, 85s-84s, 74s, 63s, 52s, 42s+, ATo-A7o, A4o, KJo-K9o, QTo+, Q4o-Q3o, J9o+, J6o-J4o, T8o+, 98o, 95o, 87o, 75o+, 64o+, 54o; ~50%: K4s, Q5s, Q3s-Q2s, J6s, T6s, K2o, J3o, T5o-T4o, 74o, 53o; ~25%: Q2o, J2o, T3o, 43o
- Limp: ~75%: Q2o, J2o, T3o; ~50%: K4s, Q5s, Q3s-Q2s, J6s, T6s, K2o, J3o, T5o-T4o, 84o, 74o, 53o; ~25%: 55-22, K8s, K6s-K5s, K3s-K2s, Q7s-Q6s, Q4s, J7s, J5s-J2s, T7s, 97s-95s, 85s-84s, 74s, 63s, 52s, 42s+, ATo-A7o, A5o-A4o, KJo-K9o, QTo+, Q4o-Q3o, J9o+, J6o-J4o, T8o+, T2o, 98o, 95o-93o, 87o, 75o+, 63o+, 54o, 43o

**HR29: Heads-up BN GTO strategy (Rake Adjusted)** (p.169)
Book: Raise 2.5bb 76.4 / Limp 6.9 / Fold 16.7. Measured: Raise 2.5bb 78.8 / Limp 4.4 / Fold 16.8. Confidence: high.
- Raise 2.5bb: 22+, A2s+, K5s+, Q7s+, J8s+, J5s-J4s, J2s, T7s+, T5s-T2s, 97s+, 95s-92s, 82s+, 73s+, 64s+, 62s, 53s+, 42s+, 32s, A2o+, K3o+, Q4o+, J4o+, T6o+, 96o+, 85o+, 75o+, 65o, 53o+; ~75%: K4s-K2s, Q6s-Q2s, J7s-J6s, J3s, T6s, 96s, 72s, 63s, 52s, K2o, Q3o-Q2o, J3o, T5o, 95o; ~25%: T4o, 74o
- Limp: ~25%: K4s-K2s, Q6s-Q2s, J7s-J6s, J3s, T6s, 96s, 72s, 63s, 52s, K2o, Q3o-Q2o, J3o-J2o, T5o-T3o, 95o, 74o

**HR30: Heads-up BB vs BN 2.5x Open GTO strategy (No Rake)** (p.170)
Book: 3Bet 10bb 19.9 / Call 55.0 / Fold 25.0. Measured: 3Bet 10bb 19.0 / Call 55.9 / Fold 25.0. Confidence: high.
- 3Bet 10bb: 88+, A9s+, KTs+, QJs, 87s, 75s+, 65s, 54s, AQo+; ~75%: A5s-A4s, K9s, K3s, JTs, 97s+, 86s-85s, AJo, KQo; ~50%: 77-66, A8s, K2s, QTs, J8s-J7s, T8s, 96s; ~25%: 55-44, A7s, A3s-A2s, K7s, K5s-K4s, Q8s, Q6s-Q3s, J9s, J3s, T9s, T7s-T6s, 83s, 64s-63s, 42s, 32s, ATo-A9o, KJo-KTo, K7o, K5o-K4o, Q9o, J8o+, T7o+, 97o+, 76o, 65o
- Call: 33-22, A6s, K8s, K6s, Q9s, Q7s, Q2s, J6s-J4s, J2s, T5s-T2s, 95s-92s, 84s, 82s, 74s-72s, 62s, 53s-52s, 43s, A8o-A2o, K9o-K8o, K6o, K3o-K2o, QTo+, Q8o-Q5o, Q3o, J7o, T6o, 86o+, 75o, 54o; ~75%: 55-44, A7s, A3s-A2s, K7s, K5s-K4s, Q8s, Q6s-Q3s, J9s, J3s, T9s, T6s, 83s, 64s-63s, 42s, 32s, ATo-A9o, KJo-KTo, K7o, K5o-K4o, Q9o, J8o+, J6o, T7o+, 97o+, 85o, 76o, 65o; ~50%: 77-66, A8s, K2s, QTs, J8s-J7s, T8s-T7s, 96s, Q4o, 96o; ~25%: A5s-A4s, K9s, K3s, JTs, 97s+, 86s-85s, AJo, KQo, J5o, 64o

**HR31: Heads-up BB vs BN 2.5x Open GTO strategy (Rake Adjusted)** (p.171)
Book: 3Bet 10bb 22.7 / Call 45.0 / Fold 32.3. Measured: 3Bet 10bb 22.2 / Call 45.5 / Fold 32.3. Confidence: high.
- 3Bet 10bb: 77+, A9s+, A5s, K9s+, QTs+, JTs, 97s+, 86s, 76s, 65s, 54s, AJo+; ~75%: 66, A8s, A4s, K3s, T9s, T7s, 87s, 75s, ATo, KQo; ~50%: 55, A3s, K4s, Q8s, J9s-J7s, T8s, 96s, 85s, 74s, A9o; ~25%: 44, A7s-A6s, A2s, K8s-K5s, K2s, Q9s, Q7s-Q6s, Q3s, J3s, T6s, 84s, 64s-63s, A7o, KJo-K9o, Q9o+, J9o+, T8o+, 97o+, 86o+, 76o
- Call: 33-22, Q5s-Q4s, Q2s, J6s-J4s, J2s, T5s-T2s, 95s-92s, 83s, 73s, 62s, 53s-52s, 42s+, 32s, A8o, A6o-A2o, K8o-K3o, Q8o-Q6o, J8o-J7o, T7o, 65o; ~75%: 44, A7s-A6s, A2s, K8s-K5s, K2s, Q9s, Q7s-Q6s, Q3s, J3s, T6s, 84s, 64s-63s, A7o, KJo-K9o, Q9o+, J9o+, T8o+, 97o+, 86o+, 75o+; ~50%: 55, A3s, K4s, Q8s, J9s-J7s, T8s, 96s, 85s, 74s, A9o, 96o; ~25%: 66, A8s, A4s, K3s, T9s, T7s, 87s, 75s, ATo, KQo, Q5o-Q4o, 54o
### 1.3 Acevedo, 9-max MTT ranges by stack depth (Chapters 7-9)
Setting for every chart in 1.3: 9-handed (UTG, UTG+1, UTG+2, LJ, HJ, CO, BN, SB, BB), ante 12.5% of the BB (pot before action 2.625bb), chip-EV (no ICM), no rake, solver equilibrium (p.293-294). No limping outside the blinds except the BN-limp charts HR109-111. Open sizes: 2x at 25bb and below; 2.3x at 40-60bb (the UTG and UTG+1 captions say 2x at 40-60bb); SB opens 3.3x at 25bb, 3.5x at 40-60bb. 3-bet sizes (Table 43, p.296): 36-45bb: IP 7bb, SB 8bb, BB 8bb; 46-65bb: IP 7.5bb, SB 9bb, BB 9bb; 66-99bb: 8 / 9.5 / 9.5; 100bb+: 8.5 / 10 / 10 vs a 2.5x open. Below 40bb every 4-bet is all-in; from 50bb non-all-in 4-bets to 2.25-2.5x (IP) or 2.5-3x (OOP) appear (p.297).

#### Action frequencies by stack depth (Tables 45-53, p.306-356; read from the table images; high confidence)
Raise-first-in VPIP % when folded to each seat (all-in + non-all-in raise; SB also limps). 10-20bb columns include open-shoves.

| Seat | 10bb | 12bb | 15bb | 17bb | 20bb | 25bb | 30bb | 40bb | 60bb | 80bb |
|---|---|---|---|---|---|---|---|---|---|---|
| UTG | 15.4 | 13.8 | 14.1 | 14.8 | 16.0 | 16.8 | 16.3 | 15.8 | 15.2 | 14.1 |
| UTG+1 | 17.0 | 15.7 | 15.6 | 15.8 | 17.4 | 18.6 | 16.3 | 17.6 | 16.5 | 16.6 |
| UTG+2 | 22.5* | 17.8 | 17.4 | 18.0 | 19.3 | 21.3 | 21.1 | 20.6 | 19.0 | 18.8 |
| LJ | 22.6 | 21.5 | 20.2 | 21.0 | 22.0 | 24.1 | 24.8 | 23.6 | 23.0 | 22.5 |
| HJ | 27.7 | 24.8 | 23.8 | 24.5 | 26.0 | 27.8 | 29.3 | 28.6 | 28.2 | 28.0 |
| CO | 31.4 | 31.1 | 30.2 | 30.5 | 31.7 | 34.3 | 36.4 | 36.4 | 36.9 | 37.1 |
| BN (no limp) | 38.9 | 37.8 | 39.3 | 40.2 | 41.9 | 46.3 | 48.6 | 50.9 | 54.4 | 55.6 |
| SB (raise+limp) | 79.6 | 82.3 | 85.2 | 84.4 | 85.1 | 82.1 | 80.1 | 80.8 | 85.0 | 86.8 |

Notes: *UTG+2 10bb row reads all-in 16.6 + raise 5.9 = 22.5 while the table prints VPIP 19.5; the 60bb and 80bb rows of some tables also print VPIP a few tenths off the raise column (e.g. CO 60bb raise 36.9, VPIP 37.4). Where they differ the raise column is shown. Open-shove share: SB 51.0/42.2/23.7/18.0/13.0/1.8% at 10/12/15/17/20/25bb; BN 33.5/27.2/20.8/14.6/3.5/0%; CO 31.4/23.2/13.6/6.7/0%; HJ 27.7/17.0/7.7/2.4/0%; LJ 20.3/13.7/4.9/0%; UTG+2 16.6/9.7/2.2/0%; UTG+1 12.8/7.9/0.5/0%; UTG 11.0/6.2/0%. SB split: raise 26.4% + limp 54.4% at 40bb; raise 15.1% + limp 69.9% at 60bb; raise 12.0% + limp 74.8% at 80bb. BN with limping allowed (Table 46): limp 8.5-14.8% at 10-20bb, 8.2% at 30bb, no limps from 40bb.
Main pattern (p.335-356): late-position ranges keep widening as stacks deepen (BN 46% at 25bb to 56% at 80bb; CO 34% to 37%), while EP/MP peak at 25-30bb and then flatten or shrink slightly (UTG 16.8% at 25bb, 14.1% at 80bb) because being out of position costs more when deep. Composition shifts with depth: shallow ranges favour high cards and blockers (K7o-type hands, Axo); deep ranges add small pairs, suited connectors and suited gappers (implied odds) and drop weak offsuit broadways.

Average response to an open (Table 54-55, p.361-362; all depths 15-60bb pooled): BB defends 70.9% (all-in 4.7, 3-bet 5.9, call 60.3); SB 23.2% (12.2% 3-bet+jam, 10.6% call); BN 20.7%; CO 16.0%; HJ 13.1%; LJ 11.1%; UTG+2 9.3%; UTG+1 8.4%. Versus each opener (all seats behind combined): vs BN open 54.5% continue (19.1% 3-bet/jam); vs CO 41.8%; HJ 33.6%; LJ 28.7%; UTG+2 26.6%; UTG+1 22.0%; UTG 20.3%.
Opener vs 3-bet (Tables 83-87, p.545-575): at 25-40bb vs an all-in-capable 3-bet the opener continues ~61% IP vs the blinds (13% jam, 48% call) and ~58% OOP (23% jam, 35% call). At 60bb vs non-all-in 3-bets: vs the blinds (IP) 4-bet 7.1% + call 55.4% + fold 37.5%; vs later seats (OOP) 4-bet 20.4% + call 37.1% + fold 42.5%. Opener vs an all-in rejam (Table 82): calls 57.7% at 10bb, 52.0% at 12bb, 47.8% at 15bb, 43.9% at 17bb, 37.8% at 20bb, 30.6% at 25bb.

#### 60bb
Raise first in:

**HR139: UTG 60bb** (p.360)
Book: Raise 2x 15.2 / Fold 84.2. Measured: Raise 2x 15.2 / Fold 84.8. Confidence: high.
- Raise 2x: 66+, A4s+, K9s+, Q9s+, JTs, T9s, AJo+, KQo; ~75%: A3s, J9s, ATo; ~50%: 55, K8s, 76s; ~25%: 44, 87s, 65s

**HR135: UTG+1 60bb** (p.355)
Book: Raise 2x 16.5 / Fold 83.0. Measured: Raise 2x 16.4 / Fold 83.6. Confidence: high.
- Raise 2x: 55+, A3s+, K8s+, Q9s+, J9s+, T8s+, ATo+, KQo; ~25%: 44-33, 76s, KJo

**HR131: UTG+2 60bb** (p.350)
Book: Raise 2.3x 19.0 / Fold 80.9. Measured: Raise 2.3x 19.0 / Fold 81.0. Confidence: high.
- Raise 2.3x: 55+, A2s+, K8s+, Q9s+, J9s+, T8s+, 98s, ATo+, KQo; ~75%: 44, 76s, KTo; ~50%: KJo, JTo; ~25%: 33, K6s

**HR127: LJ 60bb** (p.345)
Book: Raise 2.3x 23.0 / Fold 77.2. Measured: Raise 2.3x 23.0 / Fold 77.0. Confidence: high.
- Raise 2.3x: 33+, A2s+, K6s+, Q9s+, J9s+, T8s+, 98s, A9o+, KTo+; ~75%: J8s, QTo; ~50%: 87s, 76s, 65s, JTo; ~25%: QJo

**HR123: HJ 60bb** (p.340)
Book: Raise 2.3x 28.0 / Fold 71.7. Measured: Raise 2.3x 28.2 / Fold 71.8. Confidence: high.
- Raise 2.3x: 33+, A2s+, K5s+, Q8s+, J8s+, T7s+, 97s+, 87s, 76s, 65s, 54s, A8o+, KTo+, QTo+, JTo; ~50%: 22, K4s, 86s, T9o

**HR119: CO 60bb** (p.335)
Book: Raise 2.3x 37.1 / Fold 62.3. Measured: Raise 2.3x 37.0 / Fold 63.0. Confidence: high.
- Raise 2.3x: 22+, A2s+, K2s+, Q5s+, J7s+, T6s+, 96s+, 86s+, 75s+, 65s, 54s, A5o+, K9o+, QTo+, J9o+, T9o; ~50%: J6s, Q9o

**HR115: BN 60bb** (p.330)
Book: Raise 2.3x 54.4 / Fold 45.5. Measured: Raise 2.3x 54.4 / Fold 45.6. Confidence: high.
- Raise 2.3x: 22+, A2s+, K2s+, Q2s+, J3s+, T3s+, 95s+, 85s+, 74s+, 64s+, 53s+, 43s, A2o+, K5o+, Q8o+, J8o+, T7o+, 98o, 87o; ~50%: 97o

**HR106: SB vs BB (60bb)** (p.317)
Book: Raise 3.5x 15.1 / Limp 69.9 / Fold 15.0. Measured: Raise 3.5x 14.3 / Limp 70.6 / Fold 15.1. Confidence: high.
- Raise 3.5x: ~75%: ATs, KQs; ~50%: QQ+, AJs+, A9s-A7s, A5s, KJs-K9s, QTs+, J9s+, T9s, 84s, 63s, 52s, AQo+; ~25%: JJ-77, A6s, A4s-A2s, K8s-K6s, Q9s-Q8s, J8s, J5s-J2s, T8s, T6s-T2s, 98s, 96s-93s, 85s+, 76s, 74s, 64s+, 53s+, 43s, AJo-A6o, K4o+, QJo, Q9o-Q5o, J9o-J7o, T8o-T7o, 97o+, 87o, 76o
- Limp: 66-22, K5s-K2s, Q7s-Q2s, J7s-J6s, T7s, 97s, 92s, 83s-82s, 75s, 73s-72s, 62s, 42s, 32s, A5o-A2o, K3o-K2o, QTo, Q4o-Q2o, JTo, J6o-J2o, T9o, T6o-T3o, 96o-95o, 86o-85o, 75o, 64o+, 54o; ~75%: JJ-77, A6s, A4s-A2s, K8s-K6s, Q9s-Q8s, J8s, J5s-J2s, T8s, T6s-T2s, 98s, 96s-93s, 85s+, 76s, 74s, 64s+, 53s+, 43s, AJo-A6o, K4o+, QJo, Q9o-Q5o, J9o-J7o, T8o-T7o, 97o+, 87o, 76o; ~50%: QQ+, AJs+, A9s-A7s, A5s, KJs-K9s, QTs+, J9s+, T9s, 84s, 63s, 52s, AQo+; ~25%: ATs, KQs, 53o

SB vs BB follow-ups and BB vs SB:

**HR107: SB vs BB 60bb (Limp vs 3.5x)** (p.318)
Book: Raise 3.4x 11.7 / Call 47.0 / Fold 41.3. Measured: Raise 3.4x 11.2 / Call 47.8 / Fold 41.0. Confidence: high.
- Raise 3.4x: TT+, AJs+, AQo+; ~75%: AJo; ~50%: 99, ATo, KQo; ~25%: 88, 55, K9s-K7s, K5s-K4s, Q8s, Q6s-Q5s, J8s, A9o-A2o, KJo-K5o, Q9o, J9o, T9o
- Call: 77-66, 44-22, ATs-A2s, KTs+, K6s, K3s-K2s, Q9s+, Q7s, Q4s-Q2s, J9s+, J7s-J2s, T2s+, 95s+, 84s+, 74s+, 63s+, 52s+, 43s, QTo+, Q8o, JTo, J8o, T8o, 98o; ~75%: 88, 55, K9s-K7s, K5s-K4s, Q8s, Q6s-Q5s, J8s, A9o-A2o, KJo-K5o, Q9o, J9o, T9o; ~50%: 99, 94s, ATo, KQo, Q7o, 87o; ~25%: 93s, AJo
- Fold (of hands that reach this spot): 92s, 83s-82s, 73s-72s, 62s, 42s, 32s, K4o-K2o, Q6o-Q2o, J7o-J2o, T7o-T3o, 97o-95o, 86o-85o, 74o+, 64o+, 53o+; ~75%: 93s; ~50%: 94s, Q7o, 87o

**HR108: SB vs BB 60bb (3.5x Open vs 2.75x 3-bet)** (p.319)
Book: All-in 2.0 / Raise 2.6x 8.4 / Call 44.5 / Fold 45.1. Measured: All-in 2.2 / Raise 2.6x 8.7 / Call 45.3 / Fold 43.9. Confidence: high.
- All-in: ~50%: A5s, AKo
- Raise 2.6x: KK, 44, AKs, AQo, A3o; ~75%: QQ; ~25%: AKo, A9o-A8o, A6o-A4o, KQo
- Call: AA, JJ-66, AQs-A6s, A4s-A2s, K5s+, K3s, Q8s+, Q4s, J7s+, T7s+, 97s+, 86s+, 75s+, 65s, 54s, AJo-ATo, KJo-KTo, QTo+, JTo; ~75%: 96s, A9o, A5o, KQo; ~50%: A5s, A8o; ~25%: QQ
- Fold (of hands that reach this spot): J6s-J2s, T6s-T2s, 95s-93s, 85s-84s, 74s-73s, 64s-63s, 53s-52s, 42s+, 32s, A7o, A2o, K9o-K4o, Q9o-Q5o, J9o-J7o, T7o+, 97o+, 87o, 76o, 65o; ~75%: A6o, A4o; ~25%: 96s

**HR145: BB vs SB 3.5x Raise (60bb)** (p.371)
Book: 3-bet 12.1 / Call 54.3 / Fold 33.6. Measured: 3-bet 11.2 / Call 55.2 / Fold 33.6. Confidence: high.
- 3-bet: JJ+, AQs+, AKo; ~50%: TT, AQo, A2o, K4o, Q6o, J8o; ~25%: 99, 66, AJs, J5s, J2s, T3s, 98s, 93s, 87s, 83s, 76s, AJo-A9o, A6o-A3o, KTo, K6o-K5o, K3o-K2o, QJo, Q9o-Q8o, Q5o, J9o, J7o, T8o-T7o, 98o
- Call: 88-77, 55-22, ATs-A2s, K2s+, Q2s+, J6s+, J4s-J3s, T4s+, T2s, 97s-94s, 92s, 86s-84s, 82s, 75s-73s, 62s+, 52s+, 42s+, 32s, A8o-A7o, KJo+, K9o-K7o, QTo, JTo, T9o, 97o, 87o, 76o, 54o; ~75%: 99, 66, AJs, J5s, J2s, T3s, 98s, 93s, 87s, 83s, 76s, AJo-A9o, A6o-A3o, KTo, K6o-K5o, QJo, Q9o-Q7o, J9o, T8o-T7o, 98o; ~50%: TT, AQo, A2o, K4o-K3o, Q6o, J8o-J7o, 65o; ~25%: K2o, Q5o, 86o

**HR146: BB vs SB 4-bet (60bb)** (p.372)
Book: All-in 27.4 / Call 14.2 / Fold 58.5. Measured: All-in 29.9 / Call 13.8 / Fold 56.3. Confidence: high.
- All-in: KK-QQ, AQs+, AQo+; ~75%: JJ; ~25%: AA, 66
- Call: TT-99, 77, 55, AJs, T9s, 97s+, 87s, 76s, AJo, KTo; ~75%: AA, 66; ~25%: JJ, ATo
- Fold (of hands that reach this spot): Q4s-Q2s, J5s-J2s, T6s-T2s, 94s-92s, 84s-82s, 73s, 62s, A9o, A7o-A2o, KJo+, K8o-K2o, Q4o+, J9o-J7o, T7o+, 97o+, 87o, 54o; ~75%: ATo

**HR153: BB vs SB Limp (60bb)** (p.380)
Book: Raise 3.5x 43.8 / Check 56.2. Measured: Raise 3.5x 43.4 / Check 56.6. Confidence: high.
- Raise 3.5x: 88+, A7s+, A5s-A4s, K8s+, QTs+, JTs, T9s, 76s, 54s, AJo+, KQo; ~75%: 77-66, A6s, A3s, K7s-K6s, Q9s, J9s, T8s, 98s, 87s, 65s, ATo, T4o; ~50%: 55, A2s, K5s-K4s, Q8s, J8s, 97s, 86s, 63s-62s, 53s, A9o-A8o, KJo-KTo, K2o, Q5o-Q2o, J7o-J2o, T7o-T5o, T3o-T2o, 97o-92o, 85o-83o, 75o-73o, 63o, 32o; ~25%: 44-33, K3s-K2s, Q6s, Q4s, T7s, T3s-T2s, 95s, 93s, 83s-82s, 75s-72s, 64s, 52s, 42s+, 32s, A7o, A5o, K9o-K3o, QJo, Q9o-Q6o, J8o, T8o+, 98o, 86o+, 82o, 76o, 72o, 64o+, 62o, 52o+, 42o+
- Check: 22, Q7s, Q5s, Q3s-Q2s, J7s-J2s, T6s-T4s, 96s, 94s, 92s, 85s-84s, A6o, A4o-A2o, QTo, J9o+; ~75%: 44-33, K3s-K2s, Q6s, Q4s, T7s, T3s-T2s, 95s, 93s, 83s-82s, 75s-72s, 52s, 42s+, 32s, A7o, A5o, K9o, K7o-K3o, QJo, Q9o, Q7o-Q6o, J8o, T8o+, 98o, 86o+, 82o, 76o, 72o, 64o+, 62o, 52o+, 42o+; ~50%: 55, K5s-K4s, Q8s, J8s, 97s, 64s-62s, 53s, A9o-A8o, KJo-KTo, K8o, K2o, Q8o, Q5o-Q2o, J7o-J2o, T7o-T5o, T3o-T2o, 97o-92o, 85o-83o, 75o-73o, 63o, 32o; ~25%: 77-66, A6s, A3s-A2s, K7s-K6s, Q9s, J9s, T8s, 98s, 86s+, 65s, ATo, T4o

**HR154: BB vs SB Limp-Raise (60bb)** (p.381)
Book: All-in 4.1 / 4-bet 2.2x 1.4 / Call 41.5 / Fold 53.0. Measured: All-in 4.0 / 4-bet 2.2x 1.3 / Call 42.2 / Fold 52.5. Confidence: high.
- All-in: AKo; ~75%: 33, A3s; ~50%: QJs; ~25%: TT, A4s, A2s, AQo
- 4-bet 2.2x: Q4s; ~75%: AKs, QTo; ~25%: QQ, 33
- Call: KK+, JJ, 99-44, AQs-A5s, K2s+, QTs-Q5s, J8s+, T7s+, 97s+, 86s+, 75s+, 64s+, 53s+, 43s, AJo-A9o, KTo+, QJo, JTo; ~75%: TT, A2s, AQo; ~50%: QQ, A4s, QJs; ~25%: AKs, A3s, QTo
- Fold (of hands that reach this spot): J3s-J2s, T6s, T4s-T2s, 95s-92s, 85s-82s, 74s-72s, 63s-62s, 52s, 42s, 32s, A8o-A5o, A3o-A2o, K9o-K2o, Q9o-Q2o, J9o-J2o, T2o+, 92o+, 82o+, 72o+, 62o+, 52o+, 42o+, 32o

Defending vs an open (60bb):

**HR175: BB vs BN (60bb)** (p.406)
Book: 3-bet 16.8 / Call 65.1 / Fold 18.1. Measured: 3-bet 16.9 / Call 65.0 / Fold 18.1. Confidence: high.
- 3-bet: 88+, ATs+, A5s, KQs, KTs, K6s, J8s, T9s, 96s+, 86s+, 76s, AJo+, KQo; ~75%: T8s-T7s, ATo; ~50%: A4s, KJs, K5s, Q7s, T6s, 65s, A9o, Q9o, J9o-J8o; ~25%: 77, K7s, Q6s, A5o, KJo-KTo, QTo
- Call: 66-22, A9s-A6s, A3s-A2s, K9s-K8s, K4s-K2s, Q8s+, Q5s-Q2s, J9s+, J7s-J2s, T5s-T2s, 95s-92s, 85s-82s, 75s-72s, 64s-62s, 52s+, 42s+, 32s, A8o-A6o, A4o-A2o, K9o-K2o, QJo, Q8o-Q2o, JTo, J7o-J4o, T5o+, 96o+, 85o+, 75o+, 64o+, 53o+, 43o; ~75%: 77, K7s, Q6s, A5o, KJo-KTo, QTo; ~50%: A4s, KJs, K5s, Q7s, T6s, 65s, A9o, Q9o, J9o-J8o; ~25%: T8s-T7s, ATo

**HR177: BB vs CO (60bb)** (p.408)
Book: 3-bet 11.7 / Call 63.1 / Fold 25.2. Measured: 3-bet 11.9 / Call 63.0 / Fold 25.2. Confidence: high.
- 3-bet: 99+, AJs+, A5s-A4s, KQs, K8s, T7s+, 98s, 87s, AQo+, KQo; ~75%: 65s; ~50%: KJs, K7s, J9s-J8s, A8o, KJo-KTo; ~25%: 88, AJo, A5o
- Call: 77-22, ATs-A6s, A3s-A2s, KTs-K9s, K6s-K2s, Q2s+, JTs, J7s-J2s, T6s-T2s, 97s-92s, 86s-82s, 72s+, 64s-62s, 52s+, 42s+, 32s, ATo-A9o, A7o-A6o, A4o-A2o, K9o-K2o, Q5o+, J7o+, T6o+, 96o+, 86o+, 75o+, 64o+, 53o+; ~75%: 88, AJo, A5o, Q4o; ~50%: KJs, K7s, J9s-J8s, A8o, KJo-KTo, 43o; ~25%: 65s

**HR179: BB vs LJ (60bb)** (p.410)
Book: 3-bet 7.4 / Call 56.5 / Fold 36.0. Measured: 3-bet 7.4 / Call 56.6 / Fold 36.0. Confidence: high.
- 3-bet: JJ+, AKs, A8s, KTs-K9s, QTs, J9s+, T9s, AQo+; ~75%: A5s, KJs; ~50%: TT, AQs, A9s, A6s; ~25%: T8s, ATo
- Call: 99-22, AJs-ATs, A7s, A4s-A2s, KQs, K8s-K2s, QJs, Q9s-Q2s, J8s-J2s, T7s-T2s, 92s+, 82s+, 72s+, 62s+, 52s+, 42s+, 32s, AJo, A9o-A2o, K8o+, K6o, Q8o+, J8o+, T8o+, 97o+, 86o+, 75o+, 64o+, 53o+; ~75%: T8s, ATo, K7o; ~50%: TT, AQs, A9s, A6s; ~25%: A5s, KJs, Q6o

**HR181: BB vs UTG (60bb)** (p.412)
Book: 3-bet 5.3 / Call 50.6 / Fold 44.1. Measured: 3-bet 5.3 / Call 50.6 / Fold 44.0. Confidence: high.
- 3-bet: QQ+, AKs, ATs, A5s, KJs; ~75%: KQs, QTs, AKo; ~50%: JJ, A4s, KTs, J9s, T9s; ~25%: A9s-A8s, 65s, AQo-AJo
- Call: TT-22, AQs-AJs, A7s-A6s, A3s-A2s, K9s-K2s, QJs, Q9s-Q2s, JTs, J8s-J2s, T8s-T2s, 92s+, 82s+, 72s+, 64s-62s, 52s+, 42s+, 32s, ATo-A8o, A5o, K9o+, K6o, Q9o+, J9o+, T8o+, 98o, 86o+, 76o, 64o+, 53o+; ~75%: A9s-A8s, 65s, AQo-AJo, K8o; ~50%: JJ, A4s, KTs, J9s, T9s, A6o, 97o, 75o; ~25%: KQs, QTs, AKo

**HR203: SB vs BN (60bb)** (p.438)
Book: 3-bet 16.2 / Call 17.2 / Fold 66.6. Measured: 3-bet 16.4 / Call 17.2 / Fold 66.5. Confidence: high.
- 3-bet: 99+, AJs+, A6s-A4s, K7s-K6s, JTs, J8s, T8s+, 98s, AKo, ATo-A9o, KJo; ~75%: A7s, KTs-K9s, 76s, AQo; ~50%: 88-77, ATs, A8s, A3s, KJs, J9s, T7s, 87s, AJo, KQo, QTo+; ~25%: A9s, QJs, Q8s, 97s, 86s, A5o
- Call: 66-22, A2s, KQs, K8s, K5s-K3s, QTs-Q9s, Q7s-Q5s, J7s, 65s, 54s, A8o-A6o, KTo-K9o, JTo; ~75%: A9s, QJs, Q8s, 97s, 86s; ~50%: 88-77, ATs, A8s, A3s, KJs, J9s, T7s, 87s, AJo, A5o, QTo+, T9o; ~25%: A7s, KTs-K9s, 76s, AQo, KQo

**HR205: SB vs CO (60bb)** (p.440)
Book: 3-bet 12.3 / Call 15.6 / Fold 72.2. Measured: 3-bet 12.4 / Call 15.5 / Fold 72.2. Confidence: high.
- 3-bet: TT+, 88, AQs+, ATs, A8s, A5s, KTs-K9s, Q9s, JTs, T9s, 98s, AKo, AJo, KQo; ~75%: A7s-A6s, A4s, KJs, QJs, T8s, ATo; ~50%: K8s, QTs, J9s, AQo; ~25%: 99, KQs, KJo-KTo, QTo
- Call: 77-22, AJs, A9s, A3s-A2s, K7s-K3s, Q8s, J8s, T7s, 97s, 86s+, 76s, 65s, 54s, A9o, QJo, JTo; ~75%: 99, KQs, KJo, QTo; ~50%: K8s, QTs, J9s, AQo, KTo; ~25%: A7s-A6s, A4s, KJs, QJs, T8s, ATo, A8o

**HR207: SB vs LJ (60bb)** (p.442)
Book: 3-bet 8.1 / Call 13.9 / Fold 78.1. Measured: 3-bet 8.1 / Call 13.8 / Fold 78.1. Confidence: high.
- 3-bet: QQ+, TT, ATs+, A8s, A5s, KTs+, QTs, JTs, AKo; ~75%: QJs, T9s, AQo; ~50%: 99-88, K9s; ~25%: A9s, A6s, 87s
- Call: JJ, 77-22, A7s, A4s-A2s, K8s, K6s, Q9s-Q8s, J9s, T8s, 97s+, 86s, 76s, 65s, 54s, AJo-ATo, KJo+; ~75%: A6s, 87s; ~50%: 99-88, A9s, K9s, K7s, QJo; ~25%: QJs, T9s, AQo

**HR209: SB vs UTG (60bb)** (p.444)
Book: 3-bet 5.6 / Call 13.8 / Fold 80.6. Measured: 3-bet 5.7 / Call 13.8 / Fold 80.5. Confidence: high.
- 3-bet: QQ+, AQs+, ATs, A5s, KQs; ~75%: JJ, AJs, KJs, AKo; ~50%: TT, KTs; ~25%: A9s-A8s, QTs+, T9s, 87s, 76s, 65s, AQo
- Call: 99-22, A7s-A6s, A4s-A3s, K9s-K8s, K6s, Q9s, J9s+, T8s, 98s, 54s, AJo, KQo; ~75%: A9s-A8s, A2s, QTs+, 86s+, 65s, AQo; ~50%: TT, KTs, K7s, T9s, 76s, 53s, ATo; ~25%: JJ, AJs, KJs, K5s, AKo

**HR226: BN vs CO (60bb)** (p.465)
Book: 3-bet 11.5 / Call 16.9 / Fold 71.6. Measured: 3-bet 11.5 / Call 16.9 / Fold 71.6. Confidence: high.
- 3-bet: JJ+, AQs+, AKo, A8o; ~75%: TT, A5s, A2s, K4s, Q9s, AJo, A9o; ~50%: 88, A4s, K6s-K5s, Q8s, J8s, T7s, 97s+, KTo, QJo, JTo; ~25%: 99, 77, AJs, A7s-A6s, A3s, KTs, K8s-K7s, JTs, AQo, ATo, A5o, KQo, QTo
- Call: 66-22, ATs-A8s, KJs+, K9s, QTs+, J9s, T8s+, 87s, 76s, 65s, 54s, KJo; ~75%: 99, 77, AJs, A7s-A6s, A3s, KTs, K8s, JTs, AQo, ATo, KQo, QTo; ~50%: 88, A4s, K7s-K5s, Q8s, J8s, T7s, 97s+, 86s, KTo, QJo, JTo; ~25%: TT, A5s, A2s, K4s, Q9s, AJo, A9o

**HR228: BN vs LJ (60bb)** (p.467)
Book: 3-bet 8.6 / Call 15.6 / Fold 75.8. Measured: 3-bet 8.6 / Call 15.7 / Fold 75.7. Confidence: high.
- 3-bet: QQ+, AKs, AKo; ~75%: JJ, K6s, J9s, A9o, QJo; ~50%: TT, AQs, A8s-A5s, K9s, K7s, J8s, AQo, KTo+; ~25%: A4s, K5s, Q9s, T8s+, AJo-ATo
- Call: 99-22, AJs-A9s, A3s-A2s, KTs+, K8s, QTs+, JTs, 97s+, 86s+, 76s, 65s, 54s; ~75%: A4s, Q9s-Q8s, T8s+, AJo-ATo; ~50%: TT, AQs, A8s-A5s, K9s, K7s, K5s, J8s, AQo, KTo+; ~25%: JJ, K6s, J9s

**HR230: BN vs UTG (60bb)** (p.469)
Book: 3-bet 5.5 / Call 16.3 / Fold 78.3. Measured: 3-bet 5.4 / Call 16.3 / Fold 78.3. Confidence: high.
- 3-bet: KK+, AKs; ~75%: QQ, AKo; ~50%: A8s, A6s, A3s, K9s-K8s, Q9s, ATo, KQo; ~25%: JJ-TT, A7s, A5s-A4s, A2s, KJs, K7s-K6s, T8s, 53s+, AJo, KJo
- Call: 99-22, AQs-A9s, KQs, KTs, K5s, QTs+, J9s+, T9s, 98s, 86s+, 76s, 65s, AQo; ~75%: JJ-TT, A7s, A5s-A4s, A2s, KJs, K7s-K6s, T8s, 97s, 53s+, AJo; ~50%: A8s, A6s, A3s, K9s-K8s, Q9s, J8s, 64s, ATo, KQo; ~25%: QQ, AKo, KTo

**HR242: CO vs LJ (60bb)** (p.485)
Book: 3-bet 7.5 / Call 11.7 / Fold 80.8. Measured: 3-bet 7.6 / Call 11.6 / Fold 80.8. Confidence: high.
- 3-bet: QQ+, AKs, K9s, AKo, ATo; ~75%: A2s, K8s, Q9s, KJo; ~50%: JJ, AQs, A7s-A5s; ~25%: TT-88, A9s-A8s, K7s, QTs, J9s, T8s, AQo-AJo, KQo
- Call: 77-22, AJs-ATs, A4s-A3s, KTs+, QJs, JTs, T9s, 98s; ~75%: TT-88, A9s-A8s, QTs, J9s, T8s, AQo-AJo, KQo; ~50%: JJ, AQs, A6s-A5s, 76s, 65s; ~25%: A7s, A2s, Q9s, 87s, KJo

**HR244: CO vs UTG (60bb)** (p.487)
Book: 3-bet 5.2 / Call 13.0 / Fold 81.8. Measured: 3-bet 5.1 / Call 13.1 / Fold 81.8. Confidence: high.
- 3-bet: KK+, AKs; ~75%: K9s; ~50%: QQ, A3s, K8s, AKo, ATo, KQo; ~25%: JJ-TT, A8s-A4s, KTs, K6s, T8s+, AQo-AJo
- Call: 99-22, AQs-A9s, KJs+, QTs+, J9s+, 98s, 76s, 65s, 54s; ~75%: JJ-TT, A8s-A4s, KTs, T9s, AJo; ~50%: A3s, K8s, K6s, T8s, 87s, AQo+, KQo; ~25%: QQ, K9s

**HR256: HJ vs LJ (60bb)** (p.502)
Book: 3-bet 7.4 / Call 8.8 / Fold 83.8. Measured: 3-bet 7.5 / Call 8.7 / Fold 83.8. Confidence: high.
- 3-bet: QQ+, AKs, A7s, K9s, ATo; ~75%: AKo, KQo; ~50%: JJ, 99, AQs, A9s-A8s, A6s-A5s, J9s, AQo; ~25%: TT, 88, KTs, K8s, T9s, AJo, KJo
- Call: 77-44, AJs-ATs, A4s, KJs+, QTs+, JTs; ~75%: TT, 88, 22, KTs, T9s, AJo; ~50%: JJ, 99, 33, AQs, A9s-A8s, A6s-A5s, 98s, AQo; ~25%: AKo, KQo

**HR258: HJ vs UTG (60bb)** (p.504)
Book: 3-bet 5.2 / Call 9.3 / Fold 85.5. Measured: 3-bet 5.1 / Call 9.3 / Fold 85.5. Confidence: high.
- 3-bet: KK+, AKs, K9s; ~75%: AKo; ~50%: QQ, A8s, A5s-A3s, KTs, AQo, ATo, KQo; ~25%: JJ-TT, AQs, A9s, K8s, K6s, QTs, T9s, AJo
- Call: 99-66, 22, AJs-ATs, KJs+, QJs, JTs; ~75%: JJ-TT, 55-33, AQs, A9s, QTs, T9s; ~50%: QQ, A8s, A5s-A4s, KTs, 65s, 54s, AQo; ~25%: A7s-A6s, A3s, J9s, 98s, 76s, AKo, KQo

**HR265: UTG+1 vs UTG (60bb)** (p.512)
Book: 3-bet 5.7 / Call 2.9 / Fold 91.4. Measured: 3-bet 5.7 / Call 2.7 / Fold 91.6. Confidence: high.
- 3-bet: KK+, AKs, AQo; ~75%: QQ, A5s, K9s+, AKo; ~50%: JJ, AJs-ATs, KQo; ~25%: 99, A8s
- Call: TT, AQs; ~75%: 99; ~50%: JJ, 88, AJs-ATs; ~25%: QQ, 77-66, A5s-A4s, KTs+, QTs, JTs, 54s, AKo

3-bettor facing a 4-bet (60bb):

**HR176: BB vs BN 4-bet (60bb)** (p.407)
Book: All-in 24.2 / Call 40.5 / Fold 35.2. Measured: All-in 24.3 / Call 40.7 / Fold 34.9. Confidence: high.
- All-in: KK-JJ, 77, AQs+, KQs, AQo+
- Call: AA, TT-88, AJs-ATs, A5s-A4s, KJs-KTs, K7s-K5s, T9s, 76s, AJo-ATo; ~50%: 98s, KQo
- Fold (of hands that reach this spot): Q7s-Q6s, J8s, T8s-T6s, 97s-96s, 86s+, 65s, A9o, A5o, KJo-KTo, Q9o+, J9o-J8o; ~50%: 98s, KQo

**HR178: BB vs CO 4-bet (60bb)** (p.409)
Book: All-in 27.9 / Call 36.5 / Fold 35.6. Measured: All-in 22.1 / Call 36.6 / Fold 41.3. Confidence: medium.
- All-in: KK-QQ, 88, AKs, AKo; ~25%: AA, JJ, A5s
- Call: TT-99, AQs-AJs, A7s-A6s, A4s, KTs+, JTs, 87s, 76s, 65s; ~75%: AA, JJ, A5s, AJo; ~50%: T9s, 98s; ~25%: AQo
- Fold (of hands that reach this spot): K8s-K7s, Q9s, J9s-J8s, T8s-T6s, ATo, A8o, A5o, K9o+, QTo, JTo, T9o; ~75%: AQo; ~50%: T9s, 98s; ~25%: AJo

**HR180: BB vs LJ 4-bet (60bb)** (p.411)
Book: All-in 36.6 / Call 13.1 / Fold 50.4. Measured: All-in 36.7 / Call 13.1 / Fold 50.2. Confidence: high.
- All-in: KK+, TT, AKs, AKo; ~50%: JJ; ~25%: A5s
- Call: QQ, AQs; ~50%: A5s, T9s; ~25%: JJ
- Fold (of hands that reach this spot): A9s-A8s, A6s, KJs-K9s, K6s, QTs, J9s+, T8s, AQo, ATo; ~50%: T9s; ~25%: A5s

**HR182: BB vs UTG 4-bet (60bb)** (p.413)
Book: All-in 40.3 / Call 6.1 / Fold 53.7. Measured: All-in 42.4 / Call 8.2 / Fold 49.4. Confidence: medium.
- All-in: AA, JJ-TT, AKs; ~75%: KK-QQ, AKo
- Call: ~25%: QQ, AKo
- Fold (of hands that reach this spot): ATs-A4s, KTs+, QTs, J9s+, T9s, 87s, 76s, AQo-ATo

**HR204: SB vs BN 4-bet (60bb)** (p.439)
Book: All-in 19.3 / Call 53.8 / Fold 26.9. Measured: All-in 18.9 / Call 54.5 / Fold 26.6. Confidence: high.
- All-in: KK-JJ, AQs+, KQs, AKo; ~50%: A4s
- Call: AA, TT-77, AJs-A5s, A3s, KJs-K9s, K7s-K6s, QTs+, JTs, T9s, 98s, 76s, AQo-ATo, KQo; ~50%: A4s, J9s, KTo
- Fold (of hands that reach this spot): Q8s, J8s, T8s-T7s, 97s, 86s+, A9o, A5o, KJo, QTo+, JTo; ~50%: J9s, KTo

**HR206: SB vs CO 4-bet (60bb)** (p.441)
Book: All-in 20.6 / Call 41.8 / Fold 37.6. Measured: All-in 20.4 / Call 41.7 / Fold 37.9. Confidence: high.
- All-in: KK-QQ, AKs, A5s, AKo; ~25%: JJ
- Call: AA, TT-88, AQs-ATs, A8s-A7s, A4s, KTs+, QTs+, T9s, 87s, AQo; ~75%: JJ, JTs; ~25%: AJo
- Fold (of hands that reach this spot): A6s, K9s-K8s, Q9s, J9s-J8s, T8s, 98s, ATo, KTo+, QTo, JTo; ~75%: AJo; ~25%: JTs

**HR208: SB vs LJ 4-bet (60bb)** (p.443)
Book: All-in 36.5 / Call 22.1 / Fold 41.4. Measured: All-in 36.5 / Call 21.5 / Fold 42.0. Confidence: high.
- All-in: QQ+, AKs, AKo; ~75%: TT
- Call: JJ, 99-88, AQs-ATs, A5s-A4s
- Fold (of hands that reach this spot): A9s-A8s, A6s, K9s+, QTs+, JTs, T9s, 87s, AQo

**HR210: SB vs UTG 4-bet (60bb)** (p.445)
Book: All-in 38.5 / Call 13.9 / Fold 47.6. Measured: All-in 39.4 / Call 13.8 / Fold 46.8. Confidence: high.
- All-in: AA, AKs, AKo; ~75%: KK; ~50%: TT; ~25%: QQ-JJ
- Call: ~50%: JJ-TT, AQs; ~25%: KK-QQ, ATs, 65s
- Fold (of hands that reach this spot): AJs, A9s-A8s, A5s, KTs+, QTs+, JTs, T9s, 87s, 76s, AQo; ~75%: ATs, 65s; ~50%: QQ, AQs; ~25%: JJ

**HR227: BN vs CO 4-bet (60bb)** (p.466)
Book: All-in 31.1 / Call 18.7 / Fold 50.3. Measured: All-in 31.0 / Call 18.3 / Fold 50.7. Confidence: high.
- All-in: KK-TT, 88, AQs+, AQo+
- Call: AA, 99, 77, AJs, A7s, A5s-A3s, KTs, QTs, JTs, T8s+; ~75%: AJo; ~50%: K8s, K6s, KQo
- Fold (of hands that reach this spot): A6s, A2s, K7s, K5s-K4s, Q9s-Q8s, J8s, T7s, 97s+, ATo-A8o, A5o, KTo, QTo+, JTo; ~50%: K8s, K6s, KQo; ~25%: AJo

**HR229: BN vs LJ 4-bet (60bb)** (p.468)
Book: All-in 33.5 / Call 16.5 / Fold 50.1. Measured: All-in 33.5 / Call 15.6 / Fold 50.9. Confidence: high.
- All-in: KK-JJ, AKs, AKo; ~75%: TT; ~50%: AA
- Call: 99-88, AQs, A5s-A4s, JTs, T9s, 76s, AQo; ~75%: A8s; ~50%: AA; ~25%: TT, A7s
- Fold (of hands that reach this spot): A6s, A2s, K9s, K7s-K5s, Q9s-Q8s, J9s-J8s, T8s, AJo-A9o, KTo+, QTo+; ~75%: A7s; ~25%: A8s

**HR231: BN vs UTG 4-bet (60bb)** (p.470)
Book: All-in 35.8 / Call 11.7 / Fold 52.4. Measured: All-in 37.6 / Call 9.9 / Fold 52.5. Confidence: high.
- All-in: KK, JJ, AKs, AKo; ~75%: QQ, TT; ~50%: AA
- Call: 99, AQs, A5s, KJs, 76s, 65s; ~75%: 87s; ~50%: AA, A4s; ~25%: QQ, TT
- Fold (of hands that reach this spot): A8s-A6s, A3s-A2s, K9s-K6s, Q9s, T8s, 53s+, AQo-ATo, KJo+; ~50%: A4s; ~25%: 87s

**HR243: CO vs LJ 4-bet (60bb)** (p.486)
Book: All-in 29.3 / Call 22.2 / Fold 48.5. Measured: All-in 29.7 / Call 21.1 / Fold 49.3. Confidence: high.
- All-in: KK-JJ, AKs, AKo
- Call: AA, TT-88, AQs, A9s, A5s-A4s, QTs+, JTs, 76s, AQo; ~75%: A8s; ~25%: A3s
- Fold (of hands that reach this spot): A7s-A6s, A2s, K9s-K7s, Q9s, J9s, T8s+, 98s, AJo-ATo, KJo+; ~75%: A3s; ~25%: A8s

**HR245: CO vs UTG 4-bet (60bb)** (p.488)
Book: All-in 39.1 / Call 7.7 / Fold 53.2. Measured: All-in 40.8 / Call 5.7 / Fold 53.5. Confidence: high.
- All-in: KK-TT, AKs, AKo; ~75%: AA
- Call: AQs, A9s, KJs; ~75%: 76s; ~50%: A8s, A5s-A4s; ~25%: 99, 87s, 65s
- Fold (of hands that reach this spot): A7s-A6s, A3s, KTs-K6s, QJs, Q9s, T8s+, 98s, AQo-ATo, KQo; ~75%: 99, 87s, 65s; ~50%: A8s, A5s-A4s; ~25%: 76s

**HR257: HJ vs LJ 4-bet (60bb)** (p.503)
Book: All-in 28.2 / Call 24.5 / Fold 47.3. Measured: All-in 28.6 / Call 24.5 / Fold 46.9. Confidence: high.
- All-in: KK-JJ, AKs, AKo
- Call: AA, TT-99, 66, AQs, A9s, A5s-A4s, KTs, AQo; ~75%: 77; ~50%: 88
- Fold (of hands that reach this spot): A8s-A6s, K9s-K8s, QJs, J9s, T9s, AJo-ATo, KJo+; ~50%: 88; ~25%: 77

**HR259: HJ vs UTG 4-bet (60bb)** (p.505)
Book: All-in 39.2 / Call 6.9 / Fold 53.9. Measured: All-in 40.5 / Call 5.0 / Fold 54.5. Confidence: high.
- All-in: KK-JJ, AKs, AKo; ~75%: AA; ~25%: 88
- Call: AQs, ATs, KJs, 76s; ~75%: 77; ~50%: TT-99, A4s; ~25%: 88, A5s
- Fold (of hands that reach this spot): A9s-A6s, A3s, KTs-K8s, K6s, QTs+, T9s, AQo-ATo, KQo; ~75%: A5s; ~50%: TT-88, A4s; ~25%: 77

**HR266: UTG+1 vs UTG 4-bet (60bb)** (p.513)
Book: All-in 40.5 / Call 4.4 / Fold 55.1. Measured: All-in 41.8 / Call 3.3 / Fold 54.9. Confidence: high.
- All-in: KK-QQ, AKs, AKo; ~75%: AA; ~50%: JJ
- Call: 88, AQs; ~50%: TT; ~25%: AA, JJ, AJs
- Fold (of hands that reach this spot): 99, ATs, A8s-A7s, A5s-A4s, K9s+, K7s-K6s, AQo, KQo; ~75%: AJs; ~50%: TT; ~25%: JJ

Opener facing a 3-bet (60bb):

**HR323: BN 60bb (2.3x vs BB 3-bet)** (p.576)
Book: All-in 3.5 / 4-bet 3.9 / Call 52.4 / Fold 40.2. Measured: All-in 4.0 / 4-bet 2.3 / Call 52.3 / Fold 41.4. Confidence: high.
- All-in: TT, AKo; ~50%: 99; ~25%: 22, AQo, KJo
- 4-bet: AKs; ~75%: KK, 44; ~25%: 33, Q4s
- Call: AA, QQ-JJ, 88-55, AQs-A2s, K2s+, Q5s+, J7s+, T7s+, 96s+, 86s+, 75s+, 64s+, 53s+, AJo-A9o, KQo, KTo, QTo+, JTo; ~75%: 33-22, Q4s, KJo; ~50%: 99, AQo, K9o; ~25%: KK, 44, 43s, A8o, A5o, T9o
- Fold (of hands that reach this spot): Q3s-Q2s, J6s-J3s, T6s-T3s, 95s, 85s, 74s, A7o-A6o, A4o-A2o, K8o-K5o, Q9o-Q8o, J9o-J8o, T8o-T7o, 97o+, 87o; ~75%: 43s, A8o, A5o, T9o; ~50%: K9o

**HR324: BN 60bb (2.3x vs SB 3-bet)** (p.577)
Book: All-in 2.4 / 4-bet 6.0 / Call 55.8 / Fold 35.8. Measured: All-in 2.4 / 4-bet 6.1 / Call 55.7 / Fold 35.8. Confidence: high.
- All-in: TT; ~75%: QJs; ~50%: 22, AKo
- 4-bet: KK, AKs; ~75%: Q2s; ~50%: QQ, AQs, AKo, A8o, K9o; ~25%: JJ, A7o, A5o, JTo
- Call: AA, 99-33, AJs-A2s, K2s+, QTs-Q3s, J7s+, T6s+, 96s+, 85s+, 75s+, 64s+, 53s+, 43s, AQo-A9o, KTo+, QTo+; ~75%: JJ, A5o, JTo; ~50%: QQ, 22, AQs, A8o, T9o; ~25%: QJs
- Fold (of hands that reach this spot): J6s-J3s, T5s-T3s, 95s, 74s, A6o, A4o-A2o, K8o-K5o, Q9o-Q8o, J9o-J8o, T8o-T7o, 97o+, 87o; ~75%: A7o; ~50%: K9o, T9o; ~25%: Q2s

**HR325: CO 60bb (2.3x vs BB 3-bet)** (p.578)
Book: All-in 1.6 / 4-bet 7.1 / Call 52.2 / Fold 39.1. Measured: All-in 1.6 / 4-bet 7.2 / Call 52.2 / Fold 39.1. Confidence: high.
- All-in: ~50%: JJ; ~25%: A4s, AKo
- 4-bet: KK, AKs; ~75%: AKo, ATo; ~50%: K5s; ~25%: QQ, TT, Q8s
- Call: AA, 99-33, AQs-A5s, A3s-A2s, K6s+, Q9s+, J8s+, T8s+, 97s+, 87s, 76s, 65s, 54s, AQo-AJo, KJo+; ~75%: QQ, TT, A4s, Q8s, JTo; ~50%: JJ, KTo; ~25%: ATo
- Fold (of hands that reach this spot): 22, K4s-K2s, Q7s-Q5s, J7s-J6s, T7s-T6s, 96s, 86s, 75s, A9o-A5o, K9o, Q9o+, J9o, T9o; ~50%: K5s, KTo; ~25%: JTo

**HR326: CO 60bb (2.3x vs SB 3-bet)** (p.579)
Book: All-in 1.4 / 4-bet 8.7 / Call 58.6 / Fold 31.3. Measured: All-in 1.5 / 4-bet 8.8 / Call 58.5 / Fold 31.2. Confidence: high.
- All-in: ~50%: AKo
- 4-bet: KK-QQ, AKs; ~50%: AA, AKo, ATo-A9o, QJo; ~25%: 99-88
- Call: JJ-TT, 77-22, AQs-A2s, K3s+, Q8s+, J8s+, T8s+, 96s+, 86s+, 75s+, 65s, 54s, AQo-AJo, KJo+; ~75%: 99-88; ~50%: AA, ATo, QJo; ~25%: KTo, QTo, JTo
- Fold (of hands that reach this spot): K2s, Q7s-Q5s, J7s-J6s, T7s-T6s, A8o-A5o, K9o, Q9o, J9o, T9o; ~75%: KTo, QTo, JTo; ~50%: A9o

**HR327: CO 60bb (2.3x vs BN 3-bet)** (p.580)
Book: All-in 2.8 / 4-bet 15.5 / Call 39.0 / Fold 42.8. Measured: All-in 2.7 / 4-bet 15.6 / Call 38.8 / Fold 42.9. Confidence: high.
- All-in: ~75%: TT; ~50%: 99, 55; ~25%: A4s, AKo
- 4-bet: JJ+, AKs, A2s, K4s, KJo; ~75%: AQo+; ~25%: TT, 77, A7s, A3s, A9o
- Call: 88, 66, 44-33, AQs-A8s, A6s-A5s, K9s+, K7s-K6s, Q9s+, J9s+, T8s+, 98s, 87s, 76s, 65s, 54s, AJo-ATo, KQo; ~75%: 77, 22, A7s, A4s-A3s; ~50%: 99, 55, K8s, K5s; ~25%: 97s, AQo
- Fold (of hands that reach this spot): K3s-K2s, Q8s-Q5s, J8s-J6s, T7s-T6s, 96s, 86s, 75s, A8o-A5o, KTo-K9o, Q9o+, J9o+, T9o; ~75%: 97s, A9o; ~50%: K8s, K5s; ~25%: 22

**HR328: LJ 60bb (2.3x vs BB 3-bet)** (p.581)
Book: All-in 0.0 / 4-bet 6.8 / Call 56.1 / Fold 37.1. Measured: All-in 0.0 / 4-bet 6.9 / Call 56.2 / Fold 36.9. Confidence: high.
- All-in: (none)
- 4-bet: KK; ~50%: AA, KQo; ~25%: JJ, A2s, K7s, AKo
- Call: QQ, TT-88, 66, 44-33, A3s+, K9s+, QTs+, J9s+, T9s, 87s, 76s, 65s, AQo; ~75%: JJ, AKo; ~50%: AA, 77, AJo; ~25%: 55, KQo
- Fold (of hands that reach this spot): K8s, K6s, Q9s, J8s, T8s, 98s, ATo-A9o, KJo-KTo, QTo+, JTo; ~75%: 55, A2s, K7s; ~50%: 77, AJo; ~25%: KQo

**HR329: LJ 60bb (2.3x vs SB 3-bet)** (p.582)
Book: All-in 0.0 / 4-bet 8.0 / Call 64.1 / Fold 27.9. Measured: All-in 0.0 / 4-bet 8.2 / Call 64.0 / Fold 27.7. Confidence: high.
- All-in: (none)
- 4-bet: KK; ~75%: JJ, AKo; ~50%: AA; ~25%: A6s, A2s
- Call: QQ, TT-33, A7s+, A5s-A3s, K9s+, QTs+, J9s+, T8s+, 98s, 87s, 76s, 65s, AQo-AJo, KQo; ~75%: A6s, A2s; ~50%: AA, K6s; ~25%: JJ, AKo
- Fold (of hands that reach this spot): K8s-K7s, Q9s, J8s, ATo-A9o, KJo-KTo, QTo+, JTo; ~50%: K6s

**HR330: LJ 60bb (2.3x vs BN 3-bet)** (p.583)
Book: All-in 0.0 / 4-bet 19.2 / Call 42.3 / Fold 38.5. Measured: All-in 0.0 / 4-bet 19.2 / Call 42.7 / Fold 38.2. Confidence: high.
- All-in: (none)
- 4-bet: JJ+, AKs, A3s, AKo; ~50%: TT, AJo; ~25%: A4s, KQo
- Call: 99-88, 66-55, 33, AQs-A8s, A5s, KTs+, QTs+, JTs, T9s, 87s, 76s, 65s, AQo; ~75%: 77, 44, A4s, 98s; ~50%: TT, AJo, KQo; ~25%: A6s
- Fold (of hands that reach this spot): A7s, A2s, K9s-K6s, Q9s, J9s-J8s, T8s, ATo-A9o, KJo-KTo, QTo+, JTo; ~75%: A6s; ~25%: 77, 44, 98s, KQo

**HR331: LJ 60bb (2.3x vs HJ 3-bet)** (p.584)
Book: All-in 4.5 / 4-bet 16.9 / Call 34.3 / Fold 44.3. Measured: All-in 4.7 / 4-bet 16.9 / Call 34.3 / Fold 44.0. Confidence: high.
- All-in: AKo; ~25%: JJ, A5s
- 4-bet: QQ+, AKs; ~75%: K9s; ~50%: JJ-TT, 77, A8s, A4s, AJo; ~25%: 55, QJs, AQo, KQo
- Call: 99-88, 66, 44-33, AQs-A9s, KTs+, QTs, JTs, T9s, 87s, 76s, 65s; ~75%: A5s, QJs, AQo; ~50%: TT, 77, 55, 98s; ~25%: JJ
- Fold (of hands that reach this spot): A7s-A6s, A3s-A2s, K8s-K6s, Q9s, J9s-J8s, T8s, ATo-A9o, KJo-KTo, QTo+, JTo; ~75%: KQo; ~50%: A8s, A4s, 98s, AJo; ~25%: 55, K9s

**HR332: UTG 60bb (2.3x vs BB 3-bet)** (p.585)
Book: All-in 2.7 / 4-bet 1.6 / Call 59.5 / Fold 36.2. Measured: All-in 2.6 / 4-bet 1.4 / Call 59.4 / Fold 36.6. Confidence: high.
- All-in: ~25%: KK, AKo
- 4-bet: K6s; ~25%: AA, KJs
- Call: QQ-TT, 44, A8s+, A5s-A3s, KQs, QJs, T9s, 87s, 76s, 65s; ~75%: KK+, 66, KJs, QTs, AQo+; ~50%: 99-77, A7s, KTs; ~25%: 55, A6s, JTs
- Fold (of hands that reach this spot): K9s-K8s, Q9s, J9s, AJo-ATo, KQo; ~75%: 55, A6s, JTs; ~50%: 88-77, A7s, KTs; ~25%: 99, 66, QTs, AQo

**HR333: UTG 60bb (2.3x vs SB 3-bet)** (p.586)
Book: All-in 2.5 / 4-bet 6.3 / Call 64.8 / Fold 26.3. Measured: All-in 2.7 / 4-bet 6.3 / Call 64.6 / Fold 26.4. Confidence: high.
- All-in: ~25%: KK, AKo
- 4-bet: K6s; ~75%: AA; ~25%: KK, A8s-A6s, K9s-K8s, AKo
- Call: QQ-TT, 66-44, A9s+, A5s-A3s, KTs+, QTs+, JTs, T9s, 87s, 76s, 65s, AQo; ~75%: 99-88, A6s; ~50%: KK, 77, A8s, AKo; ~25%: AA, A7s
- Fold (of hands that reach this spot): Q9s, J9s, AJo-ATo, KQo; ~75%: K9s-K8s; ~50%: 77, A7s; ~25%: 99-88, A8s, A6s

**HR334: UTG 60bb (2.3x vs BN 3-bet)** (p.587)
Book: All-in 4.8 / 4-bet 16.0 / Call 43.6 / Fold 35.5. Measured: All-in 5.0 / 4-bet 15.9 / Call 43.1 / Fold 36.1. Confidence: high.
- All-in: KK; ~25%: AKo
- 4-bet: AA, QQ, AKs; ~50%: A4s, K9s, AQo; ~25%: KJs, AKo
- Call: JJ-88, 66-44, AQs-ATs, A5s, KQs, QJs, 87s, 76s, 65s; ~75%: KJs, T9s; ~50%: A9s, A4s, AQo; ~25%: 77, A8s, QTs, JTs, AKo
- Fold (of hands that reach this spot): A7s-A6s, A3s, KTs, K8s, K6s, Q9s, J9s, AJo-ATo, KQo; ~75%: A8s, QTs, JTs; ~50%: 77, A9s, K9s; ~25%: T9s

**HR335: UTG 60bb (2.3x vs HJ 3-bet)** (p.588)
Book: All-in 2.1 / 4-bet 19.0 / Call 38.5 / Fold 40.4. Measured: All-in 2.2 / 4-bet 19.4 / Call 38.1 / Fold 40.3. Confidence: high.
- All-in: ~25%: QQ, AKo
- 4-bet: KK+, AKs, K6s; ~50%: QQ, KJs-KTs, AQo+; ~25%: JJ, A7s, K9s
- Call: TT, 66-44, AQs-ATs, A5s, KQs, JTs, T9s, 87s, 76s, 65s; ~75%: JJ, 99-88; ~50%: 77, A9s, KJs, QJs; ~25%: QQ, A4s, KTs, AQo+
- Fold (of hands that reach this spot): A8s, A6s, A3s, K8s, QTs-Q9s, J9s, AJo-ATo, KQo; ~75%: A7s, A4s, K9s; ~50%: 77, A9s, QJs; ~25%: 99-88, KTs, AQo

**HR336: UTG 60bb (2.3x vs UTG+1 3-bet)** (p.589)
Book: All-in 5.0 / 4-bet 15.8 / Call 28.2 / Fold 51.0. Measured: All-in 5.3 / 4-bet 15.8 / Call 27.7 / Fold 51.2. Confidence: high.
- All-in: ~50%: QQ, AKo; ~25%: KK
- 4-bet: AA, AKs, K6s; ~75%: KK; ~50%: JJ, KJs; ~25%: QQ, A5s-A4s, K9s-K8s, AQo+
- Call: TT, 55-44, AQs-AJs, KQs, 87s, 76s, 65s; ~75%: 66, ATs, A5s, JTs; ~50%: JJ, 77, KJs, T9s; ~25%: QQ, 99-88, AKo
- Fold (of hands that reach this spot): A9s-A6s, A3s, KTs, Q9s+, J9s, AJo-ATo, KQo; ~75%: 99-88, A4s, K9s-K8s, AQo; ~50%: 77, T9s; ~25%: 66, ATs, JTs

#### 40bb
Raise first in:

**HR138: UTG 40bb** (p.359)
Book: Raise 2x 15.8 / Fold 84.2. Measured: Raise 2x 15.8 / Fold 84.2. Confidence: high.
- Raise 2x: 66+, A3s+, K9s+, QTs+, J9s+, T9s, ATo+, KQo; ~75%: K8s, Q9s; ~50%: T8s, KJo; ~25%: K6s, 65s

**HR134: UTG+1 40bb** (p.354)
Book: Raise 2x 17.6 / Fold 82.4. Measured: Raise 2x 17.6 / Fold 82.3. Confidence: high.
- Raise 2x: 66+, A2s+, K8s+, Q9s+, J9s+, T8s+, ATo+, KQo; ~75%: KJo; ~50%: 55, KTo; ~25%: K7s, 98s, 87s, 76s, 65s

**HR130: UTG+2 40bb** (p.349)
Book: Raise 2.3x 20.6 / Fold 79.4. Measured: Raise 2.3x 20.5 / Fold 79.5. Confidence: high.
- Raise 2.3x: 55+, A2s+, K6s+, Q9s+, J8s+, T8s+, 98s, ATo+, KTo+; ~50%: 87s, 76s; ~25%: Q8s, 65s, A9o, QJo, JTo

**HR126: LJ 40bb** (p.344)
Book: Raise 2.3x 23.6 / Fold 76.4. Measured: Raise 2.3x 23.6 / Fold 76.4. Confidence: high.
- Raise 2.3x: 55+, A2s+, K5s+, Q8s+, J8s+, T8s+, 98s, A9o+, KTo+, QJo; ~75%: 97s, 87s, JTo; ~50%: T7s, 76s, QTo; ~25%: 44, 65s

**HR122: HJ 40bb** (p.339)
Book: Raise 2.3x 28.6 / Fold 71.4. Measured: Raise 2.3x 28.5 / Fold 71.4. Confidence: high.
- Raise 2.3x: 44+, A2s+, K4s+, Q8s+, J8s+, T7s+, 97s+, 87s, 76s, A8o+, KTo+, QTo+, JTo; ~75%: Q7s-Q6s, 86s, 65s; ~50%: 33, K3s, J7s, 54s; ~25%: 96s, A7o

**HR118: CO 40bb** (p.334)
Book: Raise 2.3x 36.4 / Fold 63.6. Measured: Raise 2.3x 36.4 / Fold 63.6. Confidence: high.
- Raise 2.3x: 33+, A2s+, K2s+, Q4s+, J7s+, T7s+, 96s+, 86s+, 76s, 65s, A5o+, K9o+, QTo+, JTo, T9o; ~75%: J6s, Q9o; ~50%: T6s, 54s, J9o; ~25%: K8o

**HR114: BN 40bb** (p.329)
Book: Raise 2.3x 50.9 / Fold 49.1. Measured: Raise 2.3x 50.8 / Fold 49.2. Confidence: high.
- Raise 2.3x: 22+, A2s+, K2s+, Q2s+, J3s+, T4s+, 95s+, 85s+, 75s+, 64s+, 54s, A2o+, K6o+, Q8o+, J8o+, T8o+, 98o; ~50%: 53s, Q7o; ~25%: J2s, 74s, K5o

**HR103: SB vs BB (40bb)** (p.314)
Book: Raise 3.5x 26.4 / Limp 54.4 / Fold 19.2. Measured: Raise 3.5x 26.3 / Limp 54.6 / Fold 19.1. Confidence: high.
- Raise 3.5x: AA; ~75%: KK-JJ, AKs, ATs-A8s, KTs+, QJs, T4s, KQo; ~50%: TT-99, 55-44, AQs-AJs, A7s-A4s, K9s-K7s, QTs-Q9s, J9s+, J6s-J2s, T9s, T6s-T5s, T3s-T2s, 98s, 95s, 86s-85s, 74s, 63s+, 53s+, 43s, AKo, ATo-A6o, KJo-K5o, QJo, Q9o-Q7o, J8o-J7o, T8o-T7o, 98o; ~25%: 88-66, 33-22, A3s-A2s, K6s-K4s, Q8s, Q5s, Q3s-Q2s, J8s, T8s-T7s, 97s-96s, 94s-93s, 87s, 84s, 75s+, 52s, AQo-AJo, A5o-A2o, QTo, Q6o-Q5o, J9o+, T9o, 97o, 87o
- Limp: K3s-K2s, Q7s-Q6s, Q4s, J7s, 92s, 83s-82s, 73s-72s, 62s, 42s, 32s, K4o-K2o, Q4o-Q2o, J6o-J3o, T6o-T5o, 96o, 86o, 75o+, 65o; ~75%: 88-66, 33-22, A3s-A2s, K6s-K4s, Q8s, Q5s, Q3s-Q2s, J8s, T8s-T7s, 97s-96s, 94s-93s, 87s, 84s, 75s+, 52s, AQo-AJo, A5o-A2o, QTo, Q6o-Q5o, J9o+, T9o, 97o, 87o, 85o, 54o; ~50%: TT-99, 55-44, AQs-AJs, A7s-A4s, K8s-K7s, QTs-Q9s, J9s, J6s-J2s, T9s, T6s-T5s, T3s-T2s, 98s, 95s, 86s-85s, 74s, 63s+, 53s+, 43s, AKo, A9o-A6o, KJo-K5o, QJo, Q9o-Q7o, J8o-J7o, T8o-T7o, T4o, 98o, 95o; ~25%: KK-JJ, AKs, ATs-A8s, K9s+, QJs, JTs, T4s, ATo, KQo, J2o

HR341 and HR343 (p.701, 703; CO and UTG RFI 40bb from the post-flop chapter) repeat HR118 and HR138; HR342 and HR344 (BN vs CO / BN vs UTG 40bb) repeat HR220 and HR224, so they are not listed again.

SB vs BB follow-ups and BB vs SB:

**HR104: SB vs BB 40bb (Limp vs 3.5x)** (p.315)
Book: All-in 5.9 / Raise 2.75x 6.4 / Call 42.0 / Fold 45.6. Measured: All-in 6.0 / Raise 2.75x 5.8 / Call 42.3 / Fold 45.8. Confidence: high.
- All-in: 88, 22, AQo-AJo; ~75%: 99, 77, 33; ~50%: A5o; ~25%: 66, ATo, A4o
- Raise 2.75x: KK-TT, ATs+, AKo; ~50%: KQs, ATo-A9o; ~25%: 99, A8o, A6o, A3o-A2o, KJo, K7o-K5o, QJo, Q9o-Q8o, J8o
- Call: 55-44, A9s-A2s, KJs-K2s, Q2s+, J2s+, T3s+, 95s+, 85s+, 74s+, 64s+, 53s+, 43s, A7o, KQo, KTo-K8o, QTo, J9o+, T8o+, 98o; ~75%: A8o, A6o, A4o-A2o, KJo, K7o-K6o, QJo, Q9o-Q8o, J8o; ~50%: 66, KQs, T2s, ATo-A9o, A5o, K5o; ~25%: 33, 87o
- Fold (of hands that reach this spot): 94s-92s, 84s-82s, 73s-72s, 63s-62s, 52s, 42s, 32s, K4o-K2o, Q7o-Q2o, J7o-J2o, T7o-T4o, 97o-95o, 86o-85o, 75o+, 65o, 54o; ~75%: 87o; ~50%: T2s

**HR105: SB vs BB 40bb (3.5x Open vs 2.75x 3-bet)** (p.316)
Book: All-in 13.1 / Call 40.4 / Fold 46.5. Measured: All-in 13.2 / Call 40.7 / Fold 46.2. Confidence: high.
- All-in: QQ-JJ, 66-22, AJs+, AJo+; ~25%: TT, A5s, KQs, ATo, KQo
- Call: KK+, 99-77, ATs-A6s, A4s-A2s, KJs-K2s, Q5s+, J7s+, T7s+, 97s+, 86s+, 76s, 65s, 54s, A9o-A7o, A5o, KJo-KTo, QTo+, JTo; ~75%: TT, KQs, KQo; ~50%: A5s, ATo, K9o
- Fold (of hands that reach this spot): Q4s-Q2s, J6s-J2s, T6s-T2s, 96s-93s, 85s-84s, 75s-73s, 64s-63s, 53s-52s, 42s+, A6o, A4o-A2o, K8o-K4o, Q9o-Q4o, J9o-J7o, T7o+, 97o+, 87o, 76o; ~50%: K9o

**HR143: BB vs SB 3.5x Raise (40bb)** (p.369)
Book: 3-bet 12.3 / Call 52.0 / Fold 35.7. Measured: 3-bet 12.0 / Call 52.4 / Fold 35.6. Confidence: high.
- 3-bet: JJ+, AQs+, AQo+; ~75%: AJo; ~50%: TT, A2o, K4o-K3o, Q6o-Q5o, J7o, T7o; ~25%: 77-66, AJs, J2s, T3s-T2s, 94s-92s, ATo, A6o, A4o-A3o, K6o-K5o, K2o, J9o-J8o, T8o, 97o+
- Call: 99-88, 55-22, ATs-A2s, K2s+, Q2s+, J3s+, T4s+, 95s+, 84s+, 73s+, 62s+, 52s+, 42s+, 32s, A9o-A7o, A5o, K7o+, Q7o+, JTo, T9o, 87o; ~75%: 77-66, AJs, J2s, T3s-T2s, 94s-92s, 83s, ATo, A6o, A4o-A3o, K6o-K5o, J9o-J8o, T8o, 98o; ~50%: TT, A2o, K4o, Q6o, J7o, T7o, 97o, 76o; ~25%: 82s, AJo, K3o, Q5o, 54o

**HR144: BB vs SB 4Bet (40bb)** (p.370)
Book: Call 46.0 / Fold 54.0. Measured: Call 46.8 / Fold 53.2. Confidence: high.
- Call: 66+, AJs+, ATo+
- Fold (of hands that reach this spot): J2s, T4s-T2s, 94s-92s, A6o-A2o, K6o-K2o, Q8o-Q5o, J9o-J7o, T7o+, 97o+

**HR151: BB vs SB Limp (40bb)** (p.378)
Book: Raise 3.5x 44.0 / Check 56.0. Measured: Raise 3.5x 43.8 / Check 56.2. Confidence: high.
- Raise 3.5x: 66+, A8s+, KTs+, QJs, ATo+, KQo; ~75%: A7s, J9s, 76s, 65s, A9o-A8o, KJo, T5o-T3o, 94o-93o, 82o; ~50%: 55, A6s-A5s, A3s, K9s-K6s, QTs-Q8s, Q3s, JTs, J8s, T9s, 86s+, 75s, 64s, 54s, K9o-K8o, K2o, QJo, Q4o-Q2o, J5o-J2o, T7o-T6o, T2o, 97o-95o, 92o, 86o-83o, 74o-72o, 63o-62o, 52o, 32o; ~25%: A4s, A2s, K5s-K3s, Q7s-Q4s, Q2s, J7s, J5s, J3s, T8s-T6s, 97s+, 94s-92s, 85s, 82s, 73s-72s, 63s-62s, 53s-52s, 43s, 32s, A7o-A5o, A2o, KTo, K7o, K4o-K3o, QTo-Q5o, J6o+, T8o, 98o, 87o, 75o+, 64o+, 53o+, 42o+
- Check: 44-22, K2s, J6s, J4s, J2s, T5s-T2s, 96s-95s, 84s-83s, 74s, 42s, A4o-A3o, K6o-K5o, T9o; ~75%: A4s, A2s, K5s-K3s, Q7s-Q4s, Q2s, J7s, J5s, J3s, T8s-T6s, 97s+, 94s-92s, 85s, 82s, 73s-72s, 63s-62s, 53s-52s, 43s, 32s, A7o-A5o, A2o, KTo, K7o, K4o-K3o, QTo-Q5o, J6o+, T8o, 98o, 87o, 76o, 64o+, 53o+, 42o+; ~50%: 55, A6s-A5s, A3s, K9s-K6s, QTs-Q8s, Q3s, JTs, J8s, T9s, 86s+, 75s, 64s, 54s, K9o-K8o, K2o, QJo, Q4o-Q2o, J5o, J3o-J2o, T7o-T6o, T2o, 97o-95o, 92o, 86o-83o, 75o-72o, 63o-62o, 52o, 32o; ~25%: A7s, J9s, 76s, 65s, A9o-A8o, KJo, J4o, T5o-T3o, 94o-93o, 82o

**HR152: BB vs SB Limp-Raise (40bb)** (p.379)
Book: All-in 11.1 / Call 39.3 / Fold 49.6. Measured: All-in 11.0 / Call 39.3 / Fold 49.7. Confidence: high.
- All-in: JJ, 55-44, 22, AQo+; ~75%: A3s, AJo; ~50%: QQ, AKs, A4s, A2s, JTs, KQo, QJo; ~25%: 77-66
- Call: KK+, TT-88, AQs-A5s, K2s+, Q2s+, J9s-J7s, J5s-J2s, T6s+, 96s+, 85s+, 74s+, 64s+, 53s+, 43s, ATo-A7o, A5o, KJo-K9o, K7o, QTo-Q9o, J9o+; ~75%: 77-66, K8o; ~50%: QQ, AKs, A4s, A2s, JTs, KQo, QJo; ~25%: A3s, AJo
- Fold (of hands that reach this spot): T2s, 95s-92s, 84s-82s, 73s-72s, 63s-62s, 52s, 42s, 32s, A6o, A3o-A2o, K5o-K2o, Q8o-Q2o, J8o-J2o, T8o-T2o, 92o+, 82o+, 72o+, 62o+, 52o+, 42o+, 32o; ~25%: K8o

Defending vs an open (40bb):

**HR167: BB vs BN (40bb)** (p.397)
Book: All-in 3.0 / 3-bet 14.1 / Call 58.6 / Fold 24.2. Measured: All-in 3.1 / 3-bet 14.2 / Call 58.7 / Fold 24.0. Confidence: high.
- All-in: 77-66; ~75%: 33; ~50%: 88, 55, AQo-AJo, A2o; ~25%: 22, K7s
- 3-bet: 99+, ATs+, AKo; ~75%: KQs; ~50%: 55, AQo-ATo, A5o, KJo+, K5o; ~25%: 88, 44, KJs, Q6s, J7s, T7s-T6s, 97s+, A9o-A6o, A4o-A2o, KTo, K7o-K6o, K4o-K3o, QJo, Q6o-Q4o, JTo, J8o-J7o, T8o+, 97o+
- Call: A9s-A2s, KTs-K8s, K6s-K2s, Q7s+, Q5s-Q2s, J8s+, J6s-J2s, T8s+, T5s-T2s, 96s-92s, 82s+, 72s+, 62s+, 52s+, 42s+, 32s, K9o-K8o, K2o, QTo-Q7o, Q3o, J9o, J6o, T7o, 86o+, 75o+, 65o, 53o+; ~75%: 44, KJs, K7s, Q6s, J7s, T7s-T6s, 97s+, A9o-A6o, A4o-A3o, KTo, K7o-K6o, K4o-K3o, QJo, Q6o-Q4o, JTo, J8o-J7o, J5o, T8o+, T6o, 96o+; ~50%: 22, ATo, A5o, KJo+, K5o; ~25%: 33, KQs, A2o, 64o

**HR169: BB vs CO (40bb)** (p.399)
Book: All-in 1.3 / 3-bet 11.5 / Call 56.2 / Fold 31.0. Measured: All-in 1.2 / 3-bet 11.4 / Call 56.4 / Fold 31.0. Confidence: high.
- All-in: ~75%: 88; ~50%: 99; ~25%: 44-33, AQo, A2o
- 3-bet: TT+, AJs+, AKo; ~75%: AQo; ~50%: 99, J8s-J7s, 98s, AJo, A8o, KQo, Q9o, JTo; ~25%: 88-66, Q9s-Q6s, T7s, ATo, A7o, A5o, A2o, KJo-K8o, K6o, K4o, QTo, Q8o, T9o
- Call: 55, 22, ATs-A2s, K2s+, QTs+, Q5s-Q2s, J9s+, J6s-J2s, T8s+, T6s-T2s, 97s-92s, 82s+, 72s+, 62s+, 52s+, 42s+, 32s, A9o, A6o, A4o-A3o, K7o, K5o, K3o, QJo, Q7o-Q6o, J9o-J7o, T8o-T7o, 97o+, 86o+, 76o, 65o, 54o; ~75%: 66, 44-33, Q9s-Q6s, T7s, ATo, A7o, A5o, KJo-K8o, K6o, K4o, K2o, QTo, Q8o, T9o; ~50%: 77, J8s-J7s, 98s, AJo, A8o, A2o, KQo, Q9o, Q5o-Q4o, JTo

**HR171: BB vs LJ (40bb)** (p.401)
Book: All-in 0.2 / 3-bet 7.8 / Call 54.2 / Fold 37.8. Measured: All-in 0.2 / 3-bet 7.7 / Call 54.2 / Fold 37.8. Confidence: high.
- All-in: ~25%: TT
- 3-bet: JJ+, AKs, AKo; ~75%: TT, K9s; ~50%: 99, AQs, K6s, QTs, J9s+, T9s, 76s, AQo; ~25%: 88, A8s, A6s, KTs, K5s, Q9s, J8s, T8s, 98s, 87s, AJo, A9o-A7o, A4o-A3o, KTo
- Call: 77-22, AJs-A9s, A7s, A5s-A2s, KJs+, K8s-K7s, K4s-K2s, QJs, Q8s-Q2s, J7s-J2s, T7s-T2s, 97s-92s, 86s-82s, 75s-72s, 62s+, 52s+, 42s+, 32s, ATo, A6o-A5o, A2o, KJo+, K9o-K5o, Q8o+, J9o+, T8o+, 97o+, 86o+, 76o, 65o, 54o; ~75%: 88, A8s, A6s, KTs, K5s, Q9s, J8s, T8s, 98s, 87s, AJo, A9o-A7o, A4o-A3o, KTo, J8o; ~50%: 99, AQs, K6s, QTs, J9s+, T9s, 76s, AQo; ~25%: K9s, 75o, 53o

**HR173: BB vs UTG (40bb)** (p.403)
Book: 3-bet 5.8 / Call 49.1 / Fold 45.0. Measured: 3-bet 5.8 / Call 49.3 / Fold 44.9. Confidence: high.
- 3-bet: QQ+, AKs, KTs, AKo; ~75%: JJ, KJs; ~50%: ATo; ~25%: TT, A8s, A5s, A2s, K9s, K6s, QTs, T9s, 65s, AQo, A9o, A5o, KJo, QJo
- Call: 99-22, AQs-A9s, A7s-A6s, A4s-A3s, KQs, K8s-K7s, K5s-K2s, QJs, Q9s-Q2s, J2s+, T8s-T2s, 92s+, 82s+, 72s+, 64s-62s, 52s+, 42s+, 32s, AJo, A8o, KQo, KTo-K9o, K6o, QTo-Q9o, J9o+, T9o, 98o, 86o+, 76o, 65o, 54o; ~75%: TT, A8s, A5s, A2s, K9s, K6s, QTs, T9s, 65s, AQo, A9o, A7o, A5o-A4o, KJo, QJo; ~50%: ATo, A6o, K8o, T8o, 64o, 53o; ~25%: JJ, KJs, 75o

**HR195: SB vs BN (40bb)** (p.429)
Book: All-in 2.3 / 3-bet 14.1 / Call 11.7 / Fold 71.8. Measured: All-in 2.3 / 3-bet 14.5 / Call 11.3 / Fold 71.9. Confidence: high.
- All-in: ~75%: 77, AQo; ~50%: A3s, KTs, QTs; ~25%: 88, 66, 44, KJs, JTs, AJo
- 3-bet: TT+, ATs+, AKo; ~75%: 99, K6s, A9o, A7o, KJo+, QTo+; ~50%: 88, 55, A7s-A6s, A2s, KQs, K7s, K5s, QJs, Q6s, T8s+, 98s, AJo-ATo, A8o, KTo, JTo; ~25%: 77-66, A5s-A4s, KJs, Q9s, J8s+, AQo, A5o
- Call: 33-22, A9s-A8s, K9s-K8s, Q8s; ~75%: 44, A5s, Q9s, J9s-J8s; ~50%: 66-55, A7s-A6s, A4s-A2s, KTs+, K7s, K5s-K4s, QTs+, Q7s-Q6s, JTs, T8s+, 98s, 87s, 76s, ATo, A8o, KTo, JTo; ~25%: 99-88, K6s, Q5s, T7s, 97s, AJo, A9o, A7o, KJo+, QTo+

**HR197: SB vs CO (40bb)** (p.431)
Book: All-in 1.0 / 3-bet 12.1 / Call 12.7 / Fold 74.2. Measured: All-in 1.0 / 3-bet 12.2 / Call 12.6 / Fold 74.2. Confidence: high.
- All-in: ~50%: 88, KJs, AQo; ~25%: KTs, JTs
- 3-bet: 99+, AJs+, AKo, ATo, A8o, KQo; ~50%: 77, A3s, K8s-K7s, Q9s-Q8s, J8s, T8s, AQo-AJo, A9o, KJo; ~25%: 88, 66, A7s-A5s, A2s, K9s, J9s, T9s, 98s, KTo, QTo+, JTo
- Call: 55-22, ATs-A8s, A4s, KQs, K6s-K5s, QTs+, 87s; ~75%: 66, A6s-A5s, A2s, KTs-K9s, JTs, T9s, 98s, KTo, QJo; ~50%: 77, A7s, A3s, KJs, K8s-K7s, Q9s-Q8s, J9s-J8s, T8s, AJo, A9o, KJo, QTo; ~25%: 88, K4s, 97s, 76s, JTo

**HR199: SB vs LJ (40bb)** (p.433)
Book: All-in 1.0 / 3-bet 8.0 / Call 12.2 / Fold 78.8. Measured: All-in 1.0 / 3-bet 8.0 / Call 12.2 / Fold 78.8. Confidence: high.
- All-in: ~75%: KJs; ~25%: TT, QJs, AQo+
- 3-bet: JJ+, AQs+, KTs; ~75%: K9s, AKo, AJo; ~50%: TT-88, A9s-A7s, A5s, JTs, T9s, ATo, KQo; ~25%: 77, ATs, A6s, A4s, KQs, K8s, QTs+, T8s, 98s, 76s, AQo, KJo
- Call: 66-22, AJs, A3s-A2s, K7s, Q9s, J9s; ~75%: 77, A6s, A4s, KQs, K8s, K6s, QTs, T8s, 98s, 76s, 54s, KJo; ~50%: 99-88, ATs-A7s, A5s, K5s, QJs, Q8s, JTs, T9s, 97s, 87s, 65s, ATo, KQo; ~25%: KJs, K9s, J8s, 86s, AQo-AJo, KTo, QJo

**HR201: SB vs UTG (40bb)** (p.435)
Book: 3-bet 6.6 / Call 12.7 / Fold 80.7. Measured: 3-bet 6.6 / Call 12.7 / Fold 80.7. Confidence: high.
- 3-bet: JJ+, AKs, KJs, AKo; ~75%: A5s, KTs, AQo; ~50%: TT, A8s, QJs, AJo-ATo; ~25%: 99, A9s, A7s, KQs, QTs, J9s+, T9s, 98s
- Call: 88-22, AQs-ATs, A6s, A4s-A3s, K9s, K6s, Q9s, T8s, 87s, 76s, 65s, 54s, KQo; ~75%: 99, A9s, A7s, KQs, K8s, QTs, J9s+, T9s, 98s; ~50%: TT, A8s, A2s, QJs, 86s, AJo; ~25%: A5s, KTs, K7s, K5s, J8s, AQo, ATo

**HR220: BN vs CO (40bb)** (p.458)
Book: 3-bet 7.5 / Call 19.6 / Fold 72.9. Measured: 3-bet 7.5 / Call 19.6 / Fold 72.9. Confidence: high.
- 3-bet: KK, AKs, AKo; ~75%: AA, QQ-TT; ~50%: A2s, K4s, Q7s, AQo, A9o-A8o, QTo+; ~25%: 88, A3s, K7s-K5s, Q9s-Q8s, J8s, AJo-ATo, KTo, JTo
- Call: 99, 77-22, AQs-A4s, K8s+, QTs+, J9s+, T8s+, 98s, 87s, 76s, KJo+; ~75%: 88, A3s, K7s-K5s, Q9s-Q8s, J8s, 97s, AJo-ATo, KTo; ~50%: A2s, K4s, 86s, AQo, A9o, QTo+, JTo; ~25%: AA, QQ-TT, 65s, 54s

**HR222: BN vs LJ (40bb)** (p.460)
Book: 3-bet 6.9 / Call 16.9 / Fold 76.3. Measured: 3-bet 6.8 / Call 17.0 / Fold 76.2. Confidence: high.
- 3-bet: KK+, JJ, AKs, AKo; ~75%: QQ; ~50%: TT, A6s, A2s, K7s-K5s, Q8s, ATo-A9o, QJo; ~25%: 99-88, A3s, J8s, 97s, AQo-AJo, KJo-KTo, QTo
- Call: 77-22, AQs-A7s, A5s-A4s, K8s+, Q9s+, J9s+, T8s+, 98s, 87s, 76s, 65s, 54s, KQo; ~75%: 99-88, A3s, 97s, AQo-AJo, KJo; ~50%: TT, A6s, A2s, K7s-K5s, Q8s, J8s, ATo, KTo; ~25%: QQ, 86s, QJo

**HR224: BN vs UTG (40bb)** (p.462)
Book: 3-bet 5.2 / Call 15.9 / Fold 78.9. Measured: 3-bet 5.3 / Call 15.9 / Fold 78.9. Confidence: high.
- 3-bet: QQ+, AKo; ~75%: AKs, A2s; ~50%: JJ, A6s, A3s, K5s-K4s, ATo; ~25%: TT, A8s-A7s, K9s-K8s, K6s, Q9s, 97s, AJo, KJo+
- Call: 99-22, AQs-A9s, A5s-A4s, KTs+, QTs+, J9s+, T8s+, 98s, 87s, 76s, 65s, 54s, AQo; ~75%: TT, A8s-A7s, K9s-K8s, K6s, Q9s, AJo, KQo; ~50%: JJ, A6s, A3s, K7s, K5s, 53s, ATo; ~25%: AKs, A2s, J8s, 97s, 86s, KJo

**HR238: CO vs LJ (40bb)** (p.480)
Book: 3-bet 6.2 / Call 12.3 / Fold 81.5. Measured: 3-bet 6.2 / Call 12.2 / Fold 81.6. Confidence: high.
- 3-bet: KK, A2s, AKo, ATo; ~75%: AA, QQ-JJ; ~50%: TT, AKs, A6s, A3s, K5s, Q9s, KJo; ~25%: 99-88, A8s-A7s, K8s, J9s, AQo-AJo, KQo
- Call: 77-55, AQs-A9s, A5s-A4s, K9s+, QTs+, JTs, T9s; ~75%: 99-88, A8s, J9s, T8s, 98s, AQo-AJo, KQo; ~50%: TT, 44-33, AKs, A7s-A6s, A3s, K8s, Q9s, 87s, 76s, KJo; ~25%: AA, QQ-JJ, 22, 65s, 54s

**HR240: CO vs UTG (40bb)** (p.482)
Book: 3-bet 4.9 / Call 12.8 / Fold 82.3. Measured: 3-bet 5.0 / Call 12.7 / Fold 82.3. Confidence: high.
- 3-bet: KK+, K5s; ~75%: QQ, AKs, A3s, AKo; ~50%: JJ, A7s-A6s, K9s-K8s, K4s, AJo-ATo; ~25%: TT, A8s, KQo
- Call: 99-55, 22, AQs-A9s, A5s-A4s, KTs+, QTs+, J9s+, T9s, AQo; ~75%: TT, 44-33, A8s, T8s, 98s, 76s, 54s, KQo; ~50%: JJ, A7s-A6s, K9s, Q9s, 87s, 65s, AJo; ~25%: QQ, AKs, A3s, K6s, AKo

**HR252: HJ vs LJ (40bb)** (p.497)
Book: 3-bet 6.1 / Call 9.2 / Fold 84.7. Measured: 3-bet 6.2 / Call 9.0 / Fold 84.8. Confidence: high.
- 3-bet: QQ+, AKo; ~75%: JJ, A7s-A6s, ATo; ~50%: TT, A8s, K9s, K5s, AJo, KJo+; ~25%: 99, AKs, A5s-A4s, Q9s, AQo
- Call: 88-66, AQs-A9s, KTs+, QTs+, JTs, T9s; ~75%: 99, AKs, A5s-A4s, AQo; ~50%: TT, 55, A8s, K9s, AJo, KQo; ~25%: JJ, 44, A7s-A6s, J9s, 98s, 76s, ATo

**HR254: HJ vs UTG (40bb)** (p.499)
Book: 3-bet 4.9 / Call 8.9 / Fold 86.3. Measured: 3-bet 5.0 / Call 8.7 / Fold 86.3. Confidence: high.
- 3-bet: KK+; ~75%: QQ, AKs, A7s, AKo; ~50%: JJ, A8s, A4s-A3s, K9s, K5s, AJo, KQo; ~25%: TT, A6s, K6s, AQo, ATo
- Call: 99-66, AQs-A9s, A5s, KTs+, QTs+, JTs, T9s; ~75%: TT, AQo; ~50%: JJ, 55, A8s, A4s, K9s, AJo; ~25%: QQ, 44-22, AKs, AKo, KQo

**HR263: UTG+1 vs UTG (40bb)** (p.510)
Book: 3-bet 4.8 / Call 4.0 / Fold 91.2. Measured: 3-bet 4.9 / Call 3.7 / Fold 91.3. Confidence: high.
- 3-bet: KK+, AKs; ~75%: QQ, KTs, K5s, AQo+; ~50%: JJ, KJs, KQo; ~25%: TT, A9s, A7s-A5s, AJo
- Call: 99, AQs-ATs, KQs; ~75%: TT; ~50%: A5s, KJs; ~25%: QQ-JJ, 88-66, KTs, QTs+, JTs, AQo+

3-bettor facing a 4-bet (40bb, all 4-bets are all-in):

**HR168: BB vs BN 4-bet (40bb)** (p.398)
Book: Call 47.5 / Fold 52.5. Measured: Call 46.8 / Fold 53.2. Confidence: high.
- Call: 44+, ATs+, KJs+, AJo+
- Fold (of hands that reach this spot): Q6s, J7s, T7s-T6s, 97s+, ATo-A2o, KTo+, K7o-K3o, Q4o+, J7o+, T7o+, 97o+

**HR170: BB vs CO 4-bet (40bb)** (p.400)
Book: Call 46.6 / Fold 53.4. Measured: Call 46.8 / Fold 53.2. Confidence: high.
- Call: 66+, AJs+, AQo+
- Fold (of hands that reach this spot): K8s-K7s, Q9s-Q6s, J8s-J7s, T7s+, 97s+, AJo-ATo, A8o-A4o, A2o, K6o+, K4o, QTo-Q8o, JTo, T9o

**HR172: BB vs LJ 4-bet (40bb)** (p.402)
Book: Call 48.8 / Fold 51.2. Measured: Call 49.3 / Fold 50.7. Confidence: high.
- Call: 77+, AQs+, AKo
- Fold (of hands that reach this spot): A8s, A6s-A5s, A2s, KTs-K9s, K6s-K5s, QTs-Q8s, J8s+, T8s+, 98s, 87s, 76s, AQo-A7o, A5o-A3o, KTo, QJo

**HR174: BB vs UTG 4-bet (40bb)** (p.404)
Book: Call 50.1 / Fold 49.9. Measured: Call 51.6 / Fold 48.4. Confidence: high.
- Call: TT+, AKs, AKo
- Fold (of hands that reach this spot): A8s-A7s, A5s-A4s, A2s, KJs-K9s, K6s, QTs, J9s+, T9s, 98s, 87s, 65s, AQo-A8o, A5o-A4o, KJo+, QJo

**HR196: SB vs BN 4-bet (40bb)** (p.430)
Book: Call 52.8 / Fold 47.2. Measured: Call 46.5 / Fold 53.5. Confidence: medium. Printed totals are identical to HR194, so they look copied; measured values stand.
- Call: 55+, ATs+, KJs+, QJs, JTs, AJo+; ~25%: ATo
- Fold (of hands that reach this spot): A8s-A4s, A2s, K7s-K5s, Q9s-Q8s, Q6s, J9s-J8s, T8s+, 98s, A9o-A7o, A5o, KTo+, QTo+, JTo; ~75%: ATo

**HR198: SB vs CO 4-bet (40bb)** (p.432)
Book: Call 49.1 / Fold 50.9. Measured: Call 48.7 / Fold 51.3. Confidence: high.
- Call: 66+, AJs+, JTs, AJo+
- Fold (of hands that reach this spot): A7s-A2s, K9s-K6s, Q9s-Q8s, J9s-J8s, T8s+, 98s, ATo-A8o, KTo+, QTo+, JTo

**HR200: SB vs LJ 4-bet (40bb)** (p.434)
Book: Call 50.8 / Fold 49.2. Measured: Call 51.1 / Fold 48.9. Confidence: high.
- Call: 77+, AQs+, AKo; ~50%: AQo
- Fold (of hands that reach this spot): ATs-A4s, KQs, KTs-K6s, QTs+, J9s+, T8s+, 98s, 76s, AJo-ATo, KJo+; ~50%: AQo

**HR202: SB vs UTG 4-bet (40bb)** (p.436)
Book: Call 49.2 / Fold 50.8. Measured: Call 49.2 / Fold 50.8. Confidence: high.
- Call: TT+, AKs, AKo
- Fold (of hands that reach this spot): 99, A9s-A4s, K9s+, QTs+, J9s+, T9s, 98s, 65s, AQo-ATo, KQo

**HR221: BN vs CO 4-bet (40bb)** (p.459)
Book: Call 50.1 / Fold 49.9. Measured: Call 51.1 / Fold 48.9. Confidence: high.
- Call: 77+, AKs, AJo+
- Fold (of hands that reach this spot): A3s-A2s, K7s-K4s, Q9s-Q6s, J8s, 97s+, ATo-A7o, A5o, KTo+, QTo+, JTo

**HR223: BN vs LJ 4-bet (40bb)** (p.461)
Book: Call 50.3 / Fold 49.7. Measured: Call 51.2 / Fold 48.8. Confidence: high.
- Call: 88+, AKs, AQo+
- Fold (of hands that reach this spot): A7s-A6s, A3s-A2s, K7s-K5s, Q8s, J8s, T8s, 97s, 87s, 76s, 65s, AJo-A8o, KJo-KTo, QTo+

**HR225: BN vs UTG 4-bet (40bb)** (p.463)
Book: Call 49.6 / Fold 50.4. Measured: Call 51.1 / Fold 48.9. Confidence: high.
- Call: TT+, AKs, AKo
- Fold (of hands that reach this spot): A8s-A6s, A3s-A2s, K9s-K4s, Q9s, 97s+, 53s, AJo-ATo, KJo+

**HR239: CO vs LJ 4-bet (40bb)** (p.481)
Book: Call 50.9 / Fold 49.1. Measured: Call 51.5 / Fold 48.5. Confidence: high.
- Call: 88+, AKs, AQo+
- Fold (of hands that reach this spot): A8s-A5s, A3s-A2s, K9s-K5s, Q9s, J9s, T8s, AJo-ATo, KJo+, QJo

**HR241: CO vs UTG 4-bet (40bb)** (p.483)
Book: Call 49.9 / Fold 50.8. Measured: Call 50.3 / Fold 49.7. Confidence: high.
- Call: TT+, AKs, AKo
- Fold (of hands that reach this spot): A8s-A6s, A3s-A2s, K9s-K4s, 54s, AQo-ATo, KQo

**HR253: HJ vs LJ 4-bet (40bb)** (p.498)
Book: Call 51.0 / Fold 49.0. Measured: Call 50.9 / Fold 49.1. Confidence: high.
- Call: 88+, AKs, AQo+
- Fold (of hands that reach this spot): A8s-A4s, K9s-K8s, K5s, Q9s, T9s, AJo-ATo, KJo+

**HR255: HJ vs UTG 4-bet (40bb)** (p.500)
Book: Call 49.2 / Fold 50.8. Measured: Call 50.1 / Fold 49.9. Confidence: high.
- Call: 99+, AKs, AKo
- Fold (of hands that reach this spot): A8s-A6s, A4s-A3s, K9s, K6s-K5s, AQo-ATo, KQo

**HR264: UTG+1 vs UTG 4-bet (40bb)** (p.511)
Book: Call 59.7 / Fold 40.3. Measured: Call 50.7 / Fold 49.3. Confidence: medium. Printed totals are identical to HR262, so they look copied; measured values stand.
- Call: TT+, AKs, AKo
- Fold (of hands that reach this spot): A9s-A5s, KJs-KTs, K5s, AQo-ATo, KQo

Opener facing a 3-bet (40bb; the only 4-bet is all-in):

**HR297: BN 40bb (2.3x vs BB 3.5x 3-bet)** (p.549)
Book: All-in 8.8 / Call 45.4 / Fold 45.7. Measured: All-in 8.7 / Call 45.8 / Fold 45.5. Confidence: high.
- All-in: 33, A2s, AQo+; ~75%: A5s; ~50%: JJ-TT, 66, AKs, KTs, AJo; ~25%: A3s, QTs
- Call: QQ+, 99-77, 55-44, AQs-A6s, A4s, KJs+, K9s-K4s, QJs, Q9s-Q8s, J8s+, T8s+, 98s, 87s, 76s, 65s, 54s, ATo-A9o, KTo+, QJo; ~75%: A3s, K3s, QTs, Q7s, 97s, A8o, QTo; ~50%: JJ-TT, 66, AKs, KTs, Q6s, AJo, A5o, JTo; ~25%: A5s, 86s, A7o
- Fold (of hands that reach this spot): 22, K2s, Q5s-Q2s, J7s-J2s, T7s-T4s, 96s-95s, 85s, 75s-74s, 64s, 53s, A6o, A4o-A2o, K9o-K5o, Q9o-Q7o, J9o-J8o, T8o+, 98o; ~75%: 86s, A7o; ~50%: Q6s, A5o, JTo; ~25%: K3s, Q7s, 97s, A8o, QTo

**HR298: BN 40bb (2.3x vs SB 3.3x 3-bet)** (p.550)
Book: All-in 10.4 / Call 52.1 / Fold 37.5. Measured: All-in 10.3 / Call 52.3 / Fold 37.4. Confidence: high.
- All-in: JJ-TT, A5s-A4s, AQo+; ~75%: QQ, 22, AKs; ~50%: 66, 33, A6s; ~25%: A3s, AJo
- Call: KK+, 99-77, 55-44, AQs-A7s, A2s, K2s+, Q4s+, J8s+, T7s+, 96s+, 86s+, 75s+, 64s+, 53s+, ATo-A8o, KTo+, QTo+; ~75%: A3s, AJo, A5o, JTo; ~50%: 66, 33; ~25%: QQ, 22, AKs, A6s, A7o, A4o
- Fold (of hands that reach this spot): Q3s-Q2s, J7s-J2s, T6s-T4s, 95s, 85s, 74s, A6o, A3o-A2o, K9o-K5o, Q9o-Q7o, J9o-J8o, T8o+, 98o; ~75%: A7o, A4o; ~25%: A5o, JTo

**HR302: CO 40bb vs BB 3.5x 3-bet** (p.554)
Book: All-in 9.6 / Call 46.8 / Fold 43.6. Measured: All-in 9.4 / Call 46.7 / Fold 43.9. Confidence: high.
- All-in: JJ, AKs, AKo; ~75%: AQo; ~50%: TT, A4s-A2s, KJs; ~25%: QQ, QJs, AJo
- Call: KK+, 99-55, AQs-A5s, KQs, KTs-K6s, QTs-Q8s, J9s+, T8s+, 98s, 76s, ATo, KJo+; ~75%: QQ, QJs, 87s, 54s, AJo; ~50%: TT, 44, A4s-A2s, K5s, KTo, QJo; ~25%: KJs, 65s, AQo
- Fold (of hands that reach this spot): 33-22, K4s-K2s, Q7s-Q4s, J8s-J5s, T7s-T6s, 97s-96s, 86s, A9o-A4o, K9o-K8o, QTo-Q9o, J9o+, T9o; ~75%: 65s; ~50%: K5s, KTo, QJo; ~25%: 44, 87s, 54s

**HR303: CO 40bb vs SB 3.3x 3-bet** (p.555)
Book: All-in 12.7 / Call 45.2 / Fold 42.1. Measured: All-in 12.6 / Call 45.1 / Fold 42.3. Confidence: high.
- All-in: JJ, AKs, AQo+; ~75%: QQ, TT, 33, A7s; ~50%: 99, 77, A5s; ~25%: A4s, KJs
- Call: KK+, 88, 66-44, AQs-A8s, A6s, A3s-A2s, KQs, KTs-K9s, K7s-K5s, Q9s+, J9s+, T8s+, 98s, 87s, 76s, 65s, 54s, AJo-ATo, KJo+; ~75%: A4s, KJs, K8s, 97s; ~50%: 99, 77, A5s, Q8s, QJo; ~25%: QQ, TT, 33, A7s, K4s
- Fold (of hands that reach this spot): 22, K3s-K2s, Q7s-Q4s, J8s-J5s, T7s-T6s, 96s, 86s, A9o-A4o, KTo-K8o, QTo-Q9o, J9o+, T9o; ~75%: K4s; ~50%: Q8s, QJo; ~25%: K8s, 97s

**HR304: CO 40bb vs BN 3.25x 3-bet** (p.556)
Book: All-in 18.0 / Call 30.9 / Fold 51.0. Measured: All-in 17.8 / Call 31.0 / Fold 51.2. Confidence: high.
- All-in: KK-TT, AKs, AQo+; ~75%: 99-88, 44, AQs, A5s, A2s; ~50%: 33, A4s-A3s; ~25%: 77-55, A7s
- Call: AA, AJs-A8s, K9s+, K6s, QTs+, J9s+, T9s, 87s, 76s, 65s, 54s, AJo, KQo; ~75%: 77-66, A7s-A6s, Q9s; ~50%: 55, A4s-A3s, K7s, ATo; ~25%: 99-88, 44, AQs, A5s, A2s, K5s, 98s, QJo
- Fold (of hands that reach this spot): 22, K8s, K4s-K2s, Q8s-Q4s, J8s-J5s, T8s-T6s, 97s-96s, 86s, A9o-A4o, KJo-K8o, QTo-Q9o, J9o+, T9o; ~75%: K5s, 98s, QJo; ~50%: 33, K7s, ATo; ~25%: A6s, Q9s

**HR309: LJ 40bb vs BB 3.5x 3-bet** (p.561)
Book: All-in 7.8 / Call 56.2 / Fold 36.0. Measured: All-in 7.4 / Call 56.2 / Fold 36.4. Confidence: high.
- All-in: AKo; ~50%: QQ; ~25%: A4s-A3s, KQs, KQo
- Call: KK+, TT-66, A7s+, A5s, KJs-K9s, QTs+, JTs, T9s, 76s, 65s, 54s, AQo-AJo; ~75%: JJ, A4s, KQs, K8s, K6s, KQo; ~50%: A3s, J9s, 87s, KJo; ~25%: QQ, 55, A6s, ATo
- Fold (of hands that reach this spot): 44, A2s, K7s, K5s, Q9s-Q8s, J8s, T8s-T7s, 97s+, A9o-A8o, KTo, QTo+, JTo; ~75%: 55, A6s, ATo; ~50%: J9s, 87s, KJo; ~25%: A3s, K8s, K6s

**HR310: LJ 40bb vs SB 3.3x 3-bet** (p.562)
Book: All-in 9.2 / Call 58.7 / Fold 32.1. Measured: All-in 9.1 / Call 58.5 / Fold 32.4. Confidence: high.
- All-in: AKo; ~75%: QQ, A5s; ~50%: JJ-TT; ~25%: AKs, A8s, A4s
- Call: KK+, 99-44, AQs-A9s, A7s, A3s, K9s+, QTs+, J9s+, T9s, 87s, 76s, 65s, 54s, AQo-AJo, KQo; ~75%: AKs, A8s, A4s, A2s, Q9s, T8s, 98s; ~50%: JJ-TT, A6s, K8s, K6s-K5s; ~25%: QQ, A5s, K7s
- Fold (of hands that reach this spot): Q8s, J8s, T7s, 97s, ATo-A8o, KJo-KTo, QTo+, JTo; ~75%: K7s; ~50%: A6s, K8s, K6s-K5s; ~25%: A2s, Q9s, T8s, 98s

**HR311: LJ 40bb vs BN 3.25x 3-bet** (p.563)
Book: All-in 21.8 / Call 27.2 / Fold 51.0. Measured: All-in 21.5 / Call 27.0 / Fold 51.5. Confidence: high.
- All-in: KK-TT, AKs, A4s, AKo; ~75%: A5s, A3s, AQo; ~50%: 99; ~25%: AA, 88, 66-55, AQs
- Call: 77, AJs-A9s, KTs+, QTs+, JTs, 65s, 54s; ~75%: AA, 88, 66, AQs; ~50%: 99, A8s, 87s, 76s; ~25%: 55, A7s-A5s, K8s, T9s, AQo-AJo, KQo
- Fold (of hands that reach this spot): 44, A2s, K9s, K7s-K5s, Q9s-Q8s, J9s-J8s, T8s-T7s, 97s+, ATo-A8o, KJo-KTo, QTo+, JTo; ~75%: A7s-A6s, K8s, T9s, AJo, KQo; ~50%: 55, A8s, 87s, 76s

**HR312: LJ 40bb vs HJ 3.25x 3-bet** (p.564)
Book: All-in 19.3 / Call 24.7 / Fold 56.0. Measured: All-in 19.0 / Call 24.6 / Fold 56.4. Confidence: high.
- All-in: KK-TT, AKs, AKo; ~50%: 99, 55, A5s; ~25%: AA, 88, 66, A4s, QJs, AQo
- Call: AQs-ATs, KTs+, QTs, 76s, 65s, 54s; ~75%: 77-66, QJs, JTs, 87s, AQo; ~50%: AA, 99-88, 55, A5s, T9s; ~25%: A9s, A4s, 98s
- Fold (of hands that reach this spot): 44, A8s-A6s, A3s-A2s, K9s-K5s, Q9s-Q8s, J9s-J8s, T8s-T7s, 97s, AJo-A8o, KTo+, QTo+, JTo; ~75%: A9s, 98s; ~50%: A4s, T9s; ~25%: JTs, 87s

**HR318: UTG 40bb vs BB 3.5x 3-bet** (p.570)
Book: All-in 10.0 / Call 49.5 / Fold 40.5. Measured: All-in 10.0 / Call 49.3 / Fold 40.8. Confidence: high.
- All-in: KK, AKo; ~25%: QQ, AKs
- Call: AA, JJ-99, 55, AQs-A9s, A5s, KTs+, QJs, 76s, 65s, AQo; ~75%: 88, 66, AKs, A8s, A4s, QTs; ~50%: QQ; ~25%: 77, A7s, JTs
- Fold (of hands that reach this spot): A6s, A3s, K9s-K8s, K6s, Q9s, J9s, T8s+, AJo-ATo, KTo+; ~75%: 77, A7s, JTs; ~25%: 88, 66, A8s, A4s, QTs

**HR319: UTG 40bb vs SB 3.3x 3-bet** (p.571)
Book: All-in 12.5 / Call 50.8 / Fold 36.7. Measured: All-in 12.6 / Call 50.3 / Fold 37.1. Confidence: high.
- All-in: AKo; ~75%: KK-QQ; ~50%: JJ, A5s
- Call: AA, TT-88, 66-55, ATs+, A4s, KTs+, K6s, QTs+, JTs, 76s, 65s, AQo; ~75%: A9s; ~50%: 77, A5s, K9s; ~25%: KK-JJ, A8s, T9s
- Fold (of hands that reach this spot): A7s-A6s, A3s, K8s, Q9s, J9s, T8s, AJo-ATo, KTo+; ~75%: A8s, T9s; ~50%: 77, K9s; ~25%: A9s

**HR320: UTG 40bb vs BN 3.25x 3-bet** (p.572)
Book: All-in 24.3 / Call 26.3 / Fold 49.4. Measured: All-in 24.0 / Call 26.1 / Fold 49.9. Confidence: high.
- All-in: KK-JJ, AKs, AKo; ~75%: A5s-A4s; ~50%: AA, A3s; ~25%: TT-99, 77-66
- Call: 55, AQs-ATs, KQs, 76s, 65s; ~75%: TT; ~50%: AA, 99-88, 66, KJs, QTs, AQo; ~25%: 77, A9s, A7s, A5s-A4s, QJs, T9s
- Fold (of hands that reach this spot): A8s, A6s, KTs-K8s, K6s, Q9s, J9s+, T8s, AJo-ATo, KTo+; ~75%: A9s, A7s, QJs, T9s; ~50%: 88-77, A3s, KJs, QTs, AQo; ~25%: 66

**HR321: UTG 40bb vs HJ 3.25x 3-bet** (p.573)
Book: All-in 25.4 / Call 18.9 / Fold 55.7. Measured: All-in 25.3 / Call 18.8 / Fold 55.9. Confidence: high.
- All-in: KK-JJ, AKs, AKo; ~75%: TT, A5s-A4s; ~50%: AA; ~25%: 88-66
- Call: 55, AQs-ATs, KQs, 76s, 65s; ~75%: 99; ~50%: AA, 88-77, KTs, AQo; ~25%: TT, 66, A5s, QTs
- Fold (of hands that reach this spot): A9s-A6s, A3s, KJs, K9s-K8s, K6s, QJs, Q9s, J9s+, T8s+, AJo-ATo, KTo+; ~75%: QTs; ~50%: 77, KTs, AQo; ~25%: 99-88, 66, A4s

**HR322: UTG 40bb vs UTG+1 3.25x 3-bet** (p.574)
Book: All-in 26.1 / Call 9.7 / Fold 64.2. Measured: All-in 25.9 / Call 9.2 / Fold 64.9. Confidence: high.
- All-in: KK-TT, AKs, AKo; ~75%: AA, A5s; ~50%: AJs, A4s; ~25%: 99-77
- Call: 55, AQs, 76s, 65s; ~50%: AJs; ~25%: AA, 99-66, ATs, A5s, KQs, KTs, T9s
- Fold (of hands that reach this spot): A9s-A6s, A3s, KJs, K9s-K8s, K6s, Q9s+, J9s+, T8s, AQo-ATo, KTo+; ~75%: 99-88, ATs, KQs, KTs, T9s; ~50%: 77-66, A4s

#### 30bb and 20bb (BN limp-allowed charts and the post-flop chapter examples)

**HR111: BN 30bb (Limp)** (p.323)
Book: All-in 0.0 / Raise 2x 43.0 / Limp 8.2 / Fold 48.8. Measured: All-in 0.0 / Raise 2x 44.8 / Limp 6.4 / Fold 48.8. Confidence: high.
- All-in: (none)
- Raise 2x: TT+, 77-44, AQs+, A8s-A2s, KJs+, K9s, Q9s+, Q6s, JTs, J6s-J5s, T6s-T4s, 96s-95s, 85s, AJo+, A9o-A8o, A6o-A5o, KQo, KTo, K8o-K6o, Q9o-Q8o, J8o+, T8o+, 98o; ~75%: 99-88, AJs-A9s, KTs, K8s-K3s, Q8s-Q7s, Q5s-Q2s, J9s-J7s, J4s-J3s, T7s+, 97s+, 86s+, 74s+, 64s+, 53s+, ATo, A7o, A4o-A2o, KJo, K9o, QTo+; ~50%: 33, K2s, 87o
- Limp: 22; ~50%: 33, K2s; ~25%: 99-88, AJs-A9s, KTs, K8s-K3s, Q8s-Q7s, Q5s-Q2s, J9s-J7s, J4s-J3s, T7s+, 97s+, 86s+, 74s+, 64s+, 53s+, ATo, A7o, A4o-A2o, KJo, K9o, QTo+

**HR110: BN 20bb (Limp)** (p.322)
Book: All-in 8.0 / Raise 2x 25.4 / Limp 12.9 / Fold 53.7. Measured: All-in 8.1 / Raise 2x 26.2 / Limp 12.0 / Fold 53.6. Confidence: high.
- All-in: 44-22, A4s-A2s, QTs, JTs, A9o-A7o, A5o; ~75%: A6o; ~50%: 55, T9s; ~25%: KJo+, QJo
- Raise 2x: AA, 77, A9s, KJs, QJs, AKo, ATo; ~75%: KK-88, 66, AQs+, A8s, A5s, KQs, K5s, Q8s-Q5s, J7s-J5s, T8s-T6s, 98s, 96s, 87s, 85s, 75s+, AQo-AJo, A4o, KJo-K7o, QTo-Q9o, J9o+, T9o; ~50%: 55, AJs, A7s-A6s, KTs, K8s-K6s, K4s, Q9s, Q4s-Q3s, J9s-J8s, J4s, 97s, 86s, 64s+, 54s, A3o, KQo, QJo, Q8o, T8o, 98o; ~25%: ATs, K9s, K3s, T9s, T5s, A6o, A2o, J8o
- Limp: K2s; ~75%: ATs, K9s, K3s, A2o; ~50%: AJs, A7s-A6s, KTs, K8s-K6s, Q9s, Q4s-Q3s, J9s-J8s, J4s, 86s, 64s+, 54s, A3o; ~25%: KK-88, 66, AQs+, A8s, A5s, KQs, K5s-K4s, Q8s-Q5s, J7s-J5s, T6s+, 96s+, 87s, 85s, 75s+, AQo-AJo, A4o, KQo, KTo-K7o, Q8o+, J8o+, T8o+, 98o

**HR345: CO RFI 20bb** (p.705)
Book: Open 2x 31.8 / Fold 68.2. Measured: Open 2x 31.9 / Fold 68.1. Confidence: high.
- Open 2x: 44+, A2s+, K4s+, Q6s+, J7s+, T7s+, 97s+, 87s, 76s, A7o+, A5o, K9o+, QTo+, JTo; ~75%: Q5s, 86s, A6o; ~50%: T9o; ~25%: Q9o, J9o

**HR347: UTG RFI 20bb** (p.707)
Book: Open 2x 15.9 / Fold 84.1. Measured: Open 2x 15.9 / Fold 84.1. Confidence: high.
- Open 2x: 77+, A4s+, K8s+, Q9s+, J9s+, T9s, ATo+, KQo; ~75%: 66, KJo; ~50%: T8s, 98s; ~25%: K7s

**HR346: BN vs CO 20bb** (p.706)
Book: All-in 12.3 / Call 8.4 / Fold 79.2. Measured: All-in 12.3 / Call 8.5 / Fold 79.2. Confidence: high.
- All-in: JJ-66, 33, AJs+, A5s, KTs+, QTs+, JTs, AJo+, KQo; ~75%: 55-44, A9s, A7s, A4s, ATo; ~50%: QQ, A8s; ~25%: A3s-A2s
- Call: KK+, ATs, A6s, K9s-K8s, Q9s, J9s, T9s, KJo; ~75%: A3s-A2s, T8s, A9o, QJo; ~50%: A8s, Q8s, 87s, 76s, 65s, KTo; ~25%: QQ, 55-44, A9s, A7s, A4s, K7s, 98s, 54s, ATo, QTo

**HR348: BN vs UTG 20bb** (p.708)
Book: All-in 4.6 / 3-bet 0.3 / Call 12.2 / Fold 82.9. Measured: All-in 4.6 / 3-bet 0.2 / Call 12.4 / Fold 82.8. Confidence: high.
- All-in: JJ-99, AKs, KJs, AQo+; ~50%: QQ, A5s-A4s, QJs; ~25%: 55
- 3-bet: ~25%: KK-QQ
- Call: AA, 88-66, AQs-A7s, A3s, KQs, KTs-K9s, QTs-Q9s, J9s+, T8s+, AJo, KQo; ~75%: KK, 55, A6s, K8s, 98s, 65s; ~50%: 44, A5s-A4s, QJs, 87s, 76s, ATo, KJo; ~25%: QQ, 33, 54s

**HR26: BB vs SB (2.5x Raise) 20bb GTO Defense** (p.118)
Book: 3-bet all-in 17.9 / Call 54.3 / Fold 17.9. Measured: 3-bet all-in 18.2 / Call 64.2 / Fold 17.6. Confidence: high. The printed totals sum to 90.1%; the call figure 54.3 looks like a misprint for ~64; the measured split sums to 100.
- 3-bet all-in: 44-22, A2s, A2o+, K2o; ~75%: A9s-A8s, KJo, K3o; ~50%: AJs-ATs, K8o, Q3o; ~25%: AQs+, A7s, A3s, KQo, K6o, K4o, Q6o, Q2o
- Call: 55+, A6s-A4s, K2s+, Q2s+, J2s+, T2s+, 92s+, 82s+, 72s+, 62s+, 52s+, 42s+, 32s, KTo-K9o, K7o, K5o, Q7o+, Q5o-Q4o, J6o+, J4o, T6o+, 96o+, 86o+, 75o+, 64o+, 53o+; ~75%: AQs+, A7s, A3s, KQo, K6o, K4o, Q6o, Q2o, J5o, J2o, 85o, 52o, 43o; ~50%: AJs-ATs, K8o, Q3o; ~25%: A9s-A8s, KJo, K3o, J3o, T4o

#### 25bb
Raise first in:

**HR137: UTG 25bb** (p.358)
Book: Raise 2x 16.8 / Fold 83.2. Measured: Raise 2x 16.8 / Fold 83.2. Confidence: high.
- Raise 2x: 66+, A4s+, K8s+, Q9s+, J9s+, T8s+, 98s, ATo+, KJo+; ~25%: K7s, 87s, 76s, KTo

**HR133: UTG+1 25bb** (p.353)
Book: Raise 2x 18.6 / Fold 81.4. Measured: Raise 2x 18.6 / Fold 81.4. Confidence: high.
- Raise 2x: 66+, A3s+, K8s+, Q9s+, J9s+, T8s+, 98s, ATo+, KJo+; ~75%: K7s, QJo; ~50%: 55, Q8s, 87s, KTo; ~25%: K6s

**HR129: UTG+2 25bb** (p.348)
Book: Raise 2x 21.3 / Fold 78.7. Measured: Raise 2x 21.4 / Fold 78.6. Confidence: high.
- Raise 2x: 66+, A3s+, K6s+, Q8s+, J9s+, T8s+, 98s, 87s, ATo+, KTo+, QJo; ~75%: 55, A2s, J8s, A9o; ~25%: 76s, QTo

**HR125: LJ 25bb** (p.343)
Book: Raise 2x 24.1 / Fold 75.9. Measured: Raise 2x 24.2 / Fold 75.8. Confidence: high.
- Raise 2x: 55+, A2s+, K6s+, Q8s+, J8s+, T8s+, 98s, 87s, 76s, A9o+, KTo+, QJo; ~75%: 97s, A8o, QTo; ~50%: K5s, JTo

**HR121: HJ 25bb** (p.338)
Book: Raise 2x 27.8 / Fold 72.2. Measured: Raise 2x 27.9 / Fold 72.1. Confidence: high.
- Raise 2x: 55+, A2s+, K5s+, Q6s+, J8s+, T8s+, 97s+, 87s, 76s, A8o+, KTo+, QTo+, JTo; ~75%: K4s, T7s, A7o; ~50%: 44, J7s, 86s, 65s

**HR117: CO 25bb** (p.333)
Book: Raise 2x 34.3 / Fold 65.7. Measured: Raise 2x 34.3 / Fold 65.6. Confidence: high.
- Raise 2x: 44+, A2s+, K3s+, Q5s+, J7s+, T7s+, 97s+, 86s+, 76s, 65s, A5o+, K9o+, QTo+, JTo; ~75%: J6s, Q9o; ~50%: Q4s, J9o, T9o; ~25%: T6s

**HR113: BN 25bb** (p.327)
Book: Raise 2x 46.3 / Fold 53.7. Measured: Raise 2x 46.3 / Fold 53.7. Confidence: high.
- Raise 2x: 44+, A2s+, K2s+, Q3s+, J4s+, T5s+, 96s+, 85s+, 75s+, 65s, 54s, A2o+, K7o+, Q8o+, J9o+, T8o+; ~75%: J8o; ~50%: 33, 98o; ~25%: Q2s

**HR99: SB vs BB (25bb)** (p.310)
Book: All-in 1.8 / Raise 3.3x 30.0 / Limp 50.3 / Fold 17.9. Measured: All-in 1.8 / Raise 3.3x 30.8 / Limp 49.6 / Fold 17.9. Confidence: high.
- All-in: 33-22; ~75%: 44; ~50%: A8o; ~25%: A9o
- Raise 3.3x: TT+, ATs+; ~75%: 99-88, A9s-A7s, KJs+, J4s-J2s, T4s-T3s, 95s-94s, AKo, A7o-A6o, KQo, K9o-K5o, Q9o-Q8o, J9o-J8o; ~50%: 77, A6s-A5s, KTs, Q3s-Q2s, J6s-J5s, T6s-T5s, T2s, 96s, 93s, 85s-84s, 75s-74s, 63s+, 52s+, 42s+, 32s, ATo, A8o, A5o-A2o, KJo-KTo, K4o, QTo+, Q7o-Q5o, JTo, J7o, T8o+, 98o; ~25%: 66, K2s, Q5s-Q4s, J7s, T7s, 92s, 86s, 76s, 73s, 62s, AQo-AJo, A9o, K3o-K2o, Q4o, J5o, T7o, 97o, 87o, 76o
- Limp: 55, A4s-A2s, K9s-K3s, Q6s+, J8s+, T8s+, 97s+, 87s, 83s-82s, 72s, Q3o-Q2o, J6o, J4o-J2o, T6o-T5o, 96o, 86o-85o, 75o, 65o, 54o; ~75%: 66, K2s, Q5s-Q4s, J7s, T7s, 92s, 86s, 76s, 73s, 62s, AQo-AJo, K3o-K2o, Q4o, J5o, T4o, 97o, 95o, 87o, 76o; ~50%: 77, A6s-A5s, KTs, Q3s-Q2s, J6s-J5s, T6s-T5s, T2s, 96s, 93s, 85s-84s, 75s-74s, 63s+, 52s+, 42s+, 32s, ATo-A9o, A5o-A2o, KJo-KTo, K4o, QTo+, Q7o-Q5o, JTo, J7o, T7o+, 98o; ~25%: 99-88, 44, A9s-A7s, KJs+, J4s-J2s, T4s-T3s, 95s-94s, AKo, A8o-A6o, KQo, K9o-K5o, Q9o-Q8o, J9o-J8o, 64o

SB vs BB and BB vs SB:

**HR100: SB vs BB 25bb (Limp vs All-in)** (p.311)
Book: Call All-in 15.2 / Fold 84.8. Measured: Call All-in 14.5 / Fold 85.5. Confidence: high.
- Call All-in: JJ, 99-44, AQs-AJs, A9s-A5s, KTs+, QTs+, JTs, A7o+, KJo+, JTo
- Fold (of hands that reach this spot): A4s-A2s, K9s-K2s, Q9s-Q2s, J9s-J2s, T2s+, 92s+, 82s+, 72s+, 62s+, 52s+, 42s+, 32s, A6o-A2o, KTo-K2o, Q2o+, J9o-J2o, T4o+, 95o+, 85o+, 75o+, 64o+, 53o+

**HR101: SB vs BB 25bb (Limp vs 3.3x Raise)** (p.312)
Book: All-in 11.0 / Call 43.7 / Fold 45.4. Measured: All-in 10.8 / Call 42.9 / Fold 46.4. Confidence: high.
- All-in: 88-44, AQs-AJs, A9o+, A2o; ~50%: K5s, A5o-A3o; ~25%: A3s-A2s, K6s, K4s
- Call: JJ, 99, A9s-A4s, K7s+, K3s-K2s, Q2s+, J2s+, T2s+, 95s+, 85s+, 74s+, 64s+, 53s+, 43s, A8o-A6o, K5o+, Q8o+, J8o+, T8o+, 98o; ~75%: A3s-A2s, K6s, K4s, 52s; ~50%: K5s, 84s, 63s, A5o-A3o, K4o, Q7o; ~25%: 42s, Q6o, J7o, 87o
- Fold (of hands that reach this spot): 94s-92s, 83s-82s, 73s-72s, 62s, 32s, K3o-K2o, Q5o-Q2o, J6o-J2o, T7o-T4o, 97o-95o, 86o-85o, 75o+, 64o+, 53o+; ~75%: 42s, Q6o, J7o, 87o; ~50%: 84s, 63s, K4o, Q7o; ~25%: 52s

**HR102: SB vs BB 25bb (3.3x Open vs All-in)** (p.313)
Book: Call All-in 30.1 / Fold 69.9. Measured: Call All-in 30.6 / Fold 69.4. Confidence: high.
- Call All-in: 66+, A5s+, KTs+, JTs, A8o+, KJo+
- Fold (of hands that reach this spot): K9s, K3s-K2s, Q8s-Q2s, J9s-J2s, T8s-T2s, 97s-92s, 83s+, 73s+, 62s+, 52s+, 42s+, 32s, A7o-A2o, KTo-K2o, Q4o+, J5o+, T7o+, 96o+, 86o+, 76o

**HR141: BB vs SB Push (25bb)** (p.366)
Book: Call 17.8 / Fold 82.2. Measured: Call 17.8 / Fold 82.2. Confidence: high.
- Call: 33+, A6s+, KTs+, QTs+, JTs, A7o+, KQo, QJo

**HR142: BB vs SB 3.3x Raise (25bb)** (p.368)
Book: All-in 10.6 / Call 53.8 / Fold 35.6. Measured: All-in 10.6 / Call 53.7 / Fold 35.7. Confidence: high.
- All-in: 77-22, AQs+, AJo+, A3o-A2o; ~75%: A9o, A4o; ~50%: ATo; ~25%: K5o-K3o
- Call: 88+, AJs-A2s, K2s+, Q2s+, J2s+, T2s+, 92s+, 84s+, 73s+, 62s+, 52s+, 42s+, 32s, A8o-A5o, K6o+, Q6o+, J8o+, T8o+, 98o, 87o; ~75%: 83s, K5o, K3o, J7o, T7o, 54o; ~50%: 82s, K4o, Q5o, 97o, 76o; ~25%: ATo-A9o, A4o, K2o, 65o

**HR149: BB vs SB Limp (25bb)** (p.376)
Book: All-in 4.4 / Raise 3.3x 37.8 / Check 57.8. Measured: All-in 4.5 / Raise 3.3x 37.5 / Check 57.9. Confidence: high.
- All-in: 66-22; ~75%: A8o, A2o; ~50%: A9o; ~25%: A7o
- Raise 3.3x: 77+, A7s+, KJs+, ATo+; ~75%: KTs, K9o-K8o, T4o, T2o; ~50%: A9o, KJo+, K7o, K3o, Q9o-Q8o, Q4o-Q2o, J5o-J2o, T6o-T5o, T3o, 96o-92o, 85o-82o, 74o-72o, 62o, 32o; ~25%: QJs, JTs, J4s-J2s, T5s-T2s, 95s-92s, 85s-82s, 74s-72s, 62s+, 32s, A8o, A6o-A3o, KTo, K6o-K4o, K2o, QTo+, Q7o-Q5o, J6o+, T7o+, 97o+, 86o, 75o+, 63o+, 52o+, 42o+
- Check: A6s-A2s, K9s-K2s, QTs-Q2s, J9s-J5s, T6s+, 96s+, 86s+, 75s+, 52s+, 42s+, 87o; ~75%: QJs, JTs, J4s-J2s, T5s-T2s, 95s-92s, 85s-82s, 74s-72s, 62s+, 32s, A6o-A3o, K6o-K4o, K2o, QTo+, Q7o-Q5o, J6o+, T7o+, 97o+, 86o, 75o+, 64o+, 52o+, 42o+; ~50%: A7o, KTo+, K7o, K3o, Q9o-Q8o, Q4o-Q2o, J5o-J3o, T6o-T5o, T3o, 96o-92o, 85o-82o, 74o-72o, 63o-62o, 32o; ~25%: KTs, A2o, K9o-K8o, J2o, T4o, T2o

**HR150: BB vs SB Limp-Push (25bb)** (p.377)
Book: Call 29.8 / Fold 70.2. Measured: Call 30.0 / Fold 70.0. Confidence: high.
- Call: 77+, A7s+, KTs+, QJs, JTs, A8o+, KQo
- Fold (of hands that reach this spot): K9s, J5s-J2s, T7s-T2s, 96s-92s, 86s-82s, 72s+, 62s+, 53s+, 42s+, 32s, A6o-A3o, KJo-K2o, Q2o+, J2o+, T2o+, 92o+, 82o+, 72o+, 62o+, 52o+, 42o+, 32o

Defending vs an open (25bb):

**HR159: BB vs BN (25bb)** (p.388)
Book: All-in 11.4 / 3-bet 8.2 / Call 65.9 / Fold 14.6. Measured: All-in 11.4 / 3-bet 7.9 / Call 65.9 / Fold 14.7. Confidence: high.
- All-in: TT-22, K7s, AQo-A9o; ~75%: A2o, KQo; ~50%: K6s, A5o-A3o; ~25%: JJ, K5s, KJo, JTo
- 3-bet: QQ+, ATs+, AKo; ~75%: JJ, JTs, T9s; ~50%: 98s; ~25%: T8s, 87s, A8o-A5o, A3o, K5o-K3o, Q6o-Q3o, J8o, J5o, J3o, T6o
- Call: A9s-A2s, K8s+, K4s-K2s, Q2s+, J9s-J2s, T7s-T2s, 97s-92s, 86s-82s, 72s+, 62s+, 52s+, 42s+, 32s, KTo-K6o, K2o, Q7o+, Q2o, J9o, J7o-J6o, J4o, T7o+, T5o, 96o+, 85o+, 74o+, 64o+, 53o+, 43o; ~75%: K5s, T8s, 87s, A8o-A6o, KJo, K5o-K3o, Q6o-Q3o, JTo, J8o, J5o, J3o, T6o; ~50%: K6s, 98s, A3o, J2o, T4o, 95o; ~25%: JTs, T9s, A5o-A4o, KQo, 63o, 52o

**HR161: BB vs CO (25bb)** (p.390)
Book: All-in 8.8 / 3-bet 5.5 / Call 67.1 / Fold 18.6. Measured: All-in 9.0 / 3-bet 5.3 / Call 67.1 / Fold 18.6. Confidence: high.
- All-in: JJ-66, 33-22, Q8s, AJo+; ~75%: 55-44; ~50%: A3o-A2o; ~25%: A5o-A4o, KTo
- 3-bet: QQ+, AJs+; ~75%: JTs; ~50%: T9s; ~25%: 55-44, ATo, A8o-A5o, A2o, K9o, K7o-K5o, J7o
- Call: ATs-A2s, K2s+, Q9s+, Q7s-Q2s, J9s-J2s, T8s-T2s, 92s+, 82s+, 72s+, 62s+, 52s+, 42s+, 32s, A9o, KJo+, K8o, K4o-K2o, Q2o+, J8o+, J6o-J4o, T6o+, 96o+, 85o+, 75o+, 64o+, 53o+, 43o; ~75%: ATo, A8o-A6o, A4o, K9o, K7o-K5o, J7o; ~50%: T9s, A5o, A3o, KTo, J3o; ~25%: JTs, A2o

**HR163: BB vs LJ (25bb)** (p.392)
Book: All-in 5.1 / 3-bet 5.0 / Call 66.8 / Fold 23.2. Measured: All-in 5.1 / 3-bet 4.7 / Call 67.0 / Fold 23.2. Confidence: high.
- All-in: TT-88, 44, AKo; ~75%: JJ, 77, AQo, A4o; ~25%: 33, A4s, K9s, QTs, JTs
- 3-bet: QQ+, AQs+; ~50%: 66, JTs; ~25%: JJ, 77, 55, AQo, A8o-A7o, A3o, K9o, K4o, Q9o
- Call: 22, AJs-A5s, A3s-A2s, KTs+, K8s-K2s, QJs, Q9s-Q2s, J9s-J2s, T2s+, 92s+, 82s+, 72s+, 62s+, 52s+, 42s+, 32s, AJo-A9o, A6o-A5o, A2o, KTo+, K8o-K5o, K3o-K2o, QTo+, Q8o-Q4o, J7o+, T7o+, 96o+, 85o+, 75o+, 64o+, 53o+, 43o; ~75%: 55, 33, A4s, K9s, QTs, A8o-A7o, A3o, K9o, Q9o, Q3o; ~50%: 66, K4o; ~25%: JTs, A4o, J6o, 74o

**HR165: BB vs UTG (25bb)** (p.394)
Book: All-in 2.1 / 3-bet 4.7 / Call 66.0 / Fold 27.2. Measured: All-in 2.1 / 3-bet 4.6 / Call 66.1 / Fold 27.2. Confidence: high.
- All-in: TT, A5s, QJs; ~75%: JJ, AKo; ~25%: 55
- 3-bet: QQ+, AKs; ~75%: 99; ~50%: 55; ~25%: JJ, AQo+, ATo-A9o, A4o, KTo-K9o, K5o, QJo
- Call: 88-66, 44-22, AQs-A6s, A4s-A2s, K2s+, QTs-Q2s, J2s+, T2s+, 92s+, 82s+, 72s+, 62s+, 52s+, 42s+, 32s, AJo, A8o-A5o, A3o-A2o, KJo+, K8o-K6o, K4o-K3o, QTo-Q5o, J8o+, T7o+, 96o+, 86o+, 75o+, 64o+, 53o+, 43o; ~75%: AQo, ATo-A9o, A4o, KTo-K9o, K5o, QJo; ~50%: K2o, Q4o; ~25%: 99, 55, J7o

**HR187: SB vs BN (25bb)** (p.420)
Book: All-in 14.2 / 3-bet 6.5 / Call 6.0 / Fold 73.2. Measured: All-in 14.4 / 3-bet 6.7 / Call 5.6 / Fold 73.3. Confidence: high.
- All-in: 99-66, 33-22, A6s-A4s, QTs+, JTs, A9o+, KQo; ~75%: TT, 55-44, A3s-A2s, KQs, KTs, T9s, A8o; ~50%: A7s, KJs, J9s, A7o; ~25%: AQs, ATs-A9s, A5o, QJo
- 3-bet: QQ-JJ, AKs, AJs; ~75%: KK+, AQs, ATs, A6o; ~50%: A9s-A8s, A5o, KJo-KTo; ~25%: TT, 55-44, KJs+, K8s, Q9s, A7o, A4o, QTo+
- Call: K9s; ~75%: K8s, Q9s; ~50%: A8s, K7s, Q8s, J9s, KJo-KTo, QTo+; ~25%: KK+, A9s, A7s, A3s-A2s, KJs-KTs, K6s, J8s, T8s+, 98s, 87s, A8o, A6o-A4o, JTo

**HR189: SB vs CO (25bb)** (p.422)
Book: All-in 11.2 / 3-bet 5.5 / Call 9.9 / Fold 73.3. Measured: All-in 11.3 / 3-bet 5.6 / Call 9.7 / Fold 73.4. Confidence: high.
- All-in: TT-77, 33, A8s, KJs-KTs, QTs+, JTs, ATo+, KQo; ~75%: 66-55, 22, A5s; ~50%: JJ, 44, A7s, A4s, A2s, KQs, T9s; ~25%: AQs, A3s, J9s
- 3-bet: QQ+, AKs, AJs; ~75%: ATs; ~50%: JJ, AQs, A9o-A7o; ~25%: 66-44, K6s, A5o, KJo, QTo+
- Call: A9s, A6s, K9s-K7s, Q9s-Q8s, T8s, KTo; ~75%: A3s, K6s, J9s-J8s, 98s, 87s, KJo, QTo+; ~50%: A4s, A2s, KQs, K5s, T9s, 76s, A9o-A8o, JTo; ~25%: 44, 22, ATs, A7s, A5s, 65s, 54s

**HR191: SB vs LJ (25bb)** (p.424)
Book: All-in 6.4 / 3-bet 5.3 / Call 12.6 / Fold 75.7. Measured: All-in 6.4 / 3-bet 5.2 / Call 12.8 / Fold 75.7. Confidence: high.
- All-in: 77, KTs, QTs, AJo+; ~75%: TT-88, 44; ~50%: JJ, KJs+, QJs; ~25%: 55, 33, AQs, A4s, JTs
- 3-bet: QQ+, AKs; ~75%: AQs-AJs; ~50%: JJ, A7s, K7s, A9o, QJo; ~25%: TT-88, 66-55, A3s-A2s, K6s, Q8s, ATo, KQo
- Call: 22, ATs-A8s, A6s-A5s, K9s-K8s, Q9s, J9s, T8s+, 98s, 87s, 76s, 65s, 54s, KJo; ~75%: 66, 33, A3s-A2s, K6s, Q8s, J8s, 97s, KQo; ~50%: 55, A7s, A4s, KJs+, K7s, K5s, JTs, ATo-A9o, KTo, QJo; ~25%: 44, AJs, QJs, 86s, QTo

**HR193: SB vs UTG (25bb)** (p.426)
Book: All-in 3.5 / 3-bet 4.8 / Call 14.2 / Fold 77.5. Measured: All-in 3.5 / 3-bet 4.7 / Call 14.2 / Fold 77.5. Confidence: high.
- All-in: 99, KJs, QJs, AQo+; ~75%: TT, KTs; ~50%: JJ
- 3-bet: QQ+, AQs+; ~75%: ATo; ~50%: JJ, K9s, AJo; ~25%: TT, A7s, A5s-A2s, K8s, KQo
- Call: 88-22, AJs-A8s, A6s, KQs, K7s-K6s, QTs-Q8s, J8s+, T8s+, 97s+, 87s, 76s, 65s, 54s, KJo; ~75%: A7s, A5s, A3s-A2s, K8s, KQo; ~50%: A4s, K9s, K5s, 86s, AJo, QJo; ~25%: KTs, Q6s, ATo

**HR214: BN vs CO (25bb)** (p.451)
Book: All-in 5.9 / 3-bet 3.0 / Call 13.5 / Fold 77.5. Measured: All-in 5.9 / 3-bet 2.8 / Call 13.6 / Fold 77.6. Confidence: high.
- All-in: 99-88, KJs+, QJs, AQo+; ~75%: TT, KTs, JTs, AJo; ~50%: 55, A3s-A2s, QTs; ~25%: 77, 44, A5s
- 3-bet: AKs; ~75%: AQs; ~50%: KK-JJ; ~25%: AA, TT, 77, AJs, A9s, K7s, Q8s, A9o-A8o, KJo, QJo
- Call: 66, ATs, A8s-A6s, A4s, K9s-K8s, Q9s, J9s, T8s+, ATo, KQo; ~75%: AA, 44, AJs, A9s, A5s, K7s-K6s, Q8s, 98s, 87s, A9o, KJo, QJo; ~50%: KK-JJ, 77, 55, 33, A3s-A2s, QTs, J8s, 76s, KTo; ~25%: AQs, KTs, JTs, 65s, AJo, QTo, JTo

**HR216: BN vs LJ (25bb)** (p.453)
Book: All-in 3.5 / 3-bet 3.5 / Call 13.8 / Fold 79.3. Measured: All-in 3.6 / 3-bet 3.3 / Call 13.8 / Fold 79.3. Confidence: high.
- All-in: TT, KJs, AQo+; ~75%: 99, QJs; ~50%: 88, A4s; ~25%: A3s, JTs
- 3-bet: KK, AKs; ~50%: AA, QQ-JJ, AQs, K7s, A9o; ~25%: 99-88, A7s, A2s, Q8s, ATo, KQo, QJo
- Call: 77-44, AJs-A8s, A6s-A5s, KQs, KTs-K8s, QTs-Q9s, J9s, T8s+, 98s, 76s, AJo, KJo; ~75%: A7s, A3s-A2s, JTs, 87s, ATo, KQo; ~50%: AA, QQ-JJ, 33, AQs, A4s, K7s, 65s, QJo; ~25%: 88, K6s, QJs, Q8s, J8s, 97s, 54s

**HR218: BN vs UTG (25bb)** (p.455)
Book: All-in 1.2 / 3-bet 3.7 / Call 14.6 / Fold 80.5. Measured: All-in 1.2 / 3-bet 3.6 / Call 14.6 / Fold 80.6. Confidence: high.
- All-in: ~75%: QJs; ~50%: TT, A5s, AKo; ~25%: AQo
- 3-bet: KK, AKs; ~75%: QQ, ATo; ~50%: AA, JJ, AKo; ~25%: TT, A9s, A7s, A2s, K9s-K8s, Q9s, AQo, KJo
- Call: 99-44, AQs-ATs, A8s, A6s, A4s-A3s, KTs+, QTs, J9s+, T8s+, 98s, 87s, 76s, AJo, KQo; ~75%: 33, A9s, A7s, K9s-K8s, Q9s, AQo, KJo; ~50%: AA, JJ, 22, A5s, 65s, 54s; ~25%: QQ, TT, Q8s, ATo

**HR234: CO vs LJ (25bb)** (p.475)
Book: All-in 2.8 / 3-bet 3.8 / Call 10.0 / Fold 83.4. Measured: All-in 2.9 / 3-bet 3.8 / Call 9.9 / Fold 83.4. Confidence: high.
- All-in: TT, KJs; ~75%: QJs, AQo+; ~50%: A4s; ~25%: 99, JTs
- 3-bet: AKs; ~75%: KK-QQ, AQs; ~50%: AA, JJ, Q9s, ATo; ~25%: 99-77, A7s-A6s, K9s, AKo, AJo, KJo+
- Call: 66, AJs-A8s, A5s, KQs, KTs, QTs, T9s; ~75%: 88-77, 55, A7s-A6s, A3s, K9s, J9s+, KJo+; ~50%: AA, JJ, K8s, Q9s, 98s, AJo-ATo; ~25%: KK-QQ, 99, 44, AQs, A4s, QJs, T8s, 87s, 76s, AQo

**HR236: CO vs UTG (25bb)** (p.477)
Book: All-in 1.2 / 3-bet 4.2 / Call 9.7 / Fold 85.0. Measured: All-in 1.2 / 3-bet 4.2 / Call 9.5 / Fold 85.0. Confidence: high.
- All-in: ~75%: QJs; ~50%: TT, AKo; ~25%: JJ, KQs
- 3-bet: KK, AKs; ~75%: QQ; ~50%: AA, JJ, Q9s, AKo, ATo; ~25%: TT, 88-77, A9s-A7s, K9s, J9s, AQo-AJo, KJo+
- Call: 99, 66, AQs-ATs, A5s-A4s, KJs-KTs, QTs, JTs, T9s; ~75%: 88-77, A9s-A8s, KQs, K9s, J9s, AQo-AJo, KQo; ~50%: AA, 55, A7s, Q9s, 98s; ~25%: QQ-TT, 44, T8s, 87s, 76s

**HR248: HJ vs LJ (25bb)** (p.492)
Book: All-in 1.8 / 3-bet 4.5 / Call 7.3 / Fold 86.4. Measured: All-in 1.8 / 3-bet 4.6 / Call 7.1 / Fold 86.5. Confidence: high.
- All-in: ~75%: TT, QJs; ~50%: AKo; ~25%: 99-88, KJs+, AQo
- 3-bet: AKs; ~75%: KK-JJ, AQs; ~50%: AA, A9s, A7s, K9s, AKo, AJo-ATo; ~25%: TT-88, ATs, A8s, QTs-Q9s, AQo, KQo
- Call: 77, AJs, A5s, KTs, JTs; ~75%: 88, 66, ATs, A8s, KJs+, QTs, T9s, KQo; ~50%: AA, 99, A9s, A7s, K9s, AQo-AJo; ~25%: KK-JJ, 55, AQs, A4s, QJs, Q9s, J9s, 98s, KJo

**HR250: HJ vs UTG (25bb)** (p.494)
Book: All-in 1.1 / 3-bet 3.9 / Call 8.0 / Fold 87.0. Measured: All-in 1.1 / 3-bet 4.0 / Call 7.9 / Fold 87.0. Confidence: high.
- All-in: ~50%: KQs, QJs, AKo; ~25%: JJ-TT
- 3-bet: KK, AKs; ~75%: AA, QQ-JJ; ~50%: TT, A9s, K9s, T9s, ATo; ~25%: 99, A8s, KTs, AJo+, KQo
- Call: 88-77, AQs-ATs, A5s, KJs, QTs, JTs; ~75%: 99, 66, A8s, KTs, AQo-AJo, KQo; ~50%: A9s, KQs, K9s, QJs, T9s; ~25%: AA, QQ, TT, 55, A4s, 98s, 76s

**HR261: UTG+1 vs UTG (25bb)** (p.508)
Book: 3-bet 5.1 / Call 3.6 / Fold 91.2. Measured: 3-bet 5.3 / Call 3.4 / Fold 91.3. Confidence: high.
- 3-bet: KK-QQ, AKs, AQo; ~75%: AA, JJ, KJs-KTs, AKo; ~50%: TT-99, A9s, QJs; ~25%: 88, ATs, AJo, KQo
- Call: AQs-AJs, KQs; ~75%: ATs, JTs; ~50%: TT-88, A9s, QTs+; ~25%: AA, JJ, 77, A5s, KJs-KTs, AKo

3-bettor facing a 4-bet (25bb, all-in):

**HR160: BB vs BN 4-bet (25bb)** (p.389)
Book: Call 56.1 / Fold 43.9. Measured: Call 57.9 / Fold 42.1. Confidence: high.
- Call: JJ+, A9s+, KQs, QTs+, JTs, T8s+, 98s, 87s, 76s, AKo
- Fold (of hands that reach this spot): A8o-A2o, K6o-K2o, Q9o-Q2o, J9o-J7o, J5o-J3o, T8o-T5o

**HR162: BB vs CO 4-bet (25bb)** (p.391)
Book: Call 55.9 / Fold 44.1. Measured: Call 57.0 / Fold 43.0. Confidence: high.
- Call: QQ+, TT-99, 55-44, AJs+, JTs, T9s, AKo, ATo
- Fold (of hands that reach this spot): A9o-A2o, KQo, K9o-K5o, Q8o, Q6o-Q3o, J8o-J7o, J5o, T7o

**HR164: BB vs LJ 4-bet (25bb)** (p.393)
Book: Call 60.5 / Fold 39.5. Measured: Call 61.7 / Fold 38.3. Confidence: high.
- Call: JJ+, 77-55, AQs+, JTs, AQo+; ~50%: AJo
- Fold (of hands that reach this spot): A9o-A2o, KTo-K9o, K4o, Q9o+, Q7o-Q5o; ~50%: AJo

**HR166: BB vs UTG 4-bet (25bb)** (p.395)
Book: Call 57.8 / Fold 42.2. Measured: Call 58.7 / Fold 41.3. Confidence: high.
- Call: JJ+, 99, 55, AKs, AKo; ~25%: AQo
- Fold (of hands that reach this spot): ATo-A9o, A5o-A4o, KQo, KTo-K9o, K6o-K4o, QJo; ~75%: AQo

**HR188: SB vs BN 4-bet (25bb)** (p.421)
Book: Call 58.2 / Fold 41.8. Measured: Call 56.9 / Fold 43.1. Confidence: high.
- Call: TT+, 66-44, A8s+, KJs+, K9s, T9s, AKo, A8o, JTo; ~50%: A7o
- Fold (of hands that reach this spot): K8s, Q9s, A6o-A3o, KJo-KTo, QTo+; ~50%: A7o

**HR190: SB vs CO 4-bet (25bb)** (p.423)
Book: Call 57.9 / Fold 42.1. Measured: Call 58.2 / Fold 41.8. Confidence: high.
- Call: 99+, 77-44, A9s+, T9s; ~75%: A9o
- Fold (of hands that reach this spot): K7s-K6s, A8o-A5o, KJo-KTo, QTo+, JTo; ~25%: A9o

**HR192: SB vs LJ 4-bet (25bb)** (p.425)
Book: Call 59.1 / Fold 40.9. Measured: Call 59.8 / Fold 40.2. Confidence: high.
- Call: 88+, 66-55, AJs+, A9s, JTs; ~50%: ATo
- Fold (of hands that reach this spot): A7s-A6s, A4s-A2s, K7s-K6s, Q8s, A9o-A8o, KTo+, QJo; ~50%: ATo

**HR194: SB vs UTG 4-bet (25bb)** (p.427)
Book: Call 52.8 / Fold 47.2. Measured: Call 52.0 / Fold 48.0. Confidence: high.
- Call: TT+, 55, AQs+, AQo
- Fold (of hands that reach this spot): A7s, A5s-A2s, K9s-K8s, 98s, AJo-ATo, KJo+

**HR215: BN vs CO 4-bet (25bb)** (p.452)
Book: Call 58.9 / Fold 41.1. Measured: Call 60.6 / Fold 39.4. Confidence: high.
- Call: TT+, 88-66, AJs+, A9s, AKo, ATo
- Fold (of hands that reach this spot): K8s-K6s, Q8s, A9o-A7o, KTo+, QTo+

**HR217: BN vs LJ 4-bet (25bb)** (p.454)
Book: Call 56.3 / Fold 43.7. Measured: Call 57.6 / Fold 42.4. Confidence: high.
- Call: JJ+, 99-66, AQs+, ATs, AKo, AJo
- Fold (of hands that reach this spot): A7s-A6s, A2s, K8s-K7s, Q9s-Q8s, T8s, ATo-A8o, KTo+, QJo

**HR219: BN vs UTG 4-bet (25bb)** (p.456)
Book: Call 59.3 / Fold 40.7. Measured: Call 60.2 / Fold 39.8. Confidence: high.
- Call: 88+, AKs, AQo+
- Fold (of hands that reach this spot): A9s, A7s, A3s-A2s, K9s-K8s, Q9s, 54s, AJo-ATo, KJo, QJo

**HR235: CO vs LJ 4-bet (25bb)** (p.476)
Book: Call 59.7 / Fold 40.3. Measured: Call 81.4 / Fold 18.6. Confidence: medium. Printed totals are identical to HR262/264; measured values stand.
- Call: TT+, 88-66, AJs+, A9s, AKo, ATo
- Fold (of hands that reach this spot): K8s-K6s, Q8s, A9o-A7o, KTo+, QTo+

**HR237: CO vs UTG 4-bet (25bb)** (p.478)
Book: Call 57.2 / Fold 42.8. Measured: Call 57.4 / Fold 42.6. Confidence: high.
- Call: 88+, AKs, AQo+
- Fold (of hands that reach this spot): 77, A9s-A7s, K9s, Q9s, J9s, AJo-ATo, KJo+

**HR249: HJ vs LJ 4-bet (25bb)** (p.493)
Book: Call 59.4 / Fold 40.6. Measured: Call 59.8 / Fold 40.2. Confidence: high.
- Call: 88+, AQs+, ATs, AQo+; ~75%: 77
- Fold (of hands that reach this spot): A9s-A7s, K9s, QTs-Q9s, JTs, AJo-ATo, KQo; ~25%: 77

**HR251: HJ vs UTG 4-bet (25bb)** (p.495)
Book: Call 62.9 / Fold 37.1. Measured: Call 63.5 / Fold 36.5. Confidence: high.
- Call: 88+, AKs, AQo+
- Fold (of hands that reach this spot): A9s-A8s, KTs-K9s, T9s, AJo-ATo, KQo

**HR262: UTG+1 vs UTG 4-bet (25bb)** (p.509)
Book: Call 59.7 / Fold 40.3. Measured: Call 60.5 / Fold 39.5. Confidence: high.
- Call: 99+, AKs, AKo; ~50%: 88; ~25%: AQo
- Fold (of hands that reach this spot): ATs-A9s, KJs-KTs, QJs, JTs, AJo-ATo, KQo; ~75%: AQo; ~50%: 88

Opener facing an all-in rejam (25bb):

**HR269: BN 25bb (2x vs BB All-in)** (p.519)
Book: Call All-in 29.5 / Fold 70.5. Measured: Call All-in 29.5 / Fold 70.5. Confidence: high.
- Call All-in: 44+, A6s+, KTs+, QJs, A9o+; ~25%: A8o, KQo
- Fold (of hands that reach this spot): 33, A5s-A2s, K9s-K2s, QTs-Q2s, J4s+, T5s+, 95s+, 85s+, 75s+, 65s, 54s, A7o-A2o, KJo-K6o, Q8o+, J8o+, T8o+, 98o; ~75%: A8o, KQo

**HR270: BN 25bb (2x vs SB All-in)** (p.520)
Book: Call All-in 31.6 / Fold 68.4. Measured: Call All-in 31.6 / Fold 68.4. Confidence: high.
- Call All-in: 44+, A5s+, KJs+, A8o+, KQo
- Fold (of hands that reach this spot): 33, A4s-A2s, KTs-K2s, Q2s+, J4s+, T5s+, 95s+, 85s+, 75s+, 65s, 54s, A7o-A2o, KJo-K6o, Q8o+, J8o+, T8o+, 98o

**HR274: CO 25bb (2x vs BB All-in)** (p.524)
Book: Call All-in 31.0 / Fold 69.0. Measured: Call All-in 31.0 / Fold 69.0. Confidence: high.
- Call All-in: 55+, A9s+, KQs, KTs, JTs, ATo+; ~25%: KJs
- Fold (of hands that reach this spot): 44, A8s-A2s, K9s-K3s, Q4s+, J9s-J6s, T6s+, 96s+, 86s+, 76s, 65s, 54s, A9o-A5o, K9o+, Q9o+, J9o+, T9o; ~75%: KJs

**HR275: CO 25bb (2x vs SB All-in)** (p.525)
Book: Call All-in 31.3 / Fold 68.7. Measured: Call All-in 31.2 / Fold 68.8. Confidence: high.
- Call All-in: 55+, A8s+, KJs+, ATo+; ~25%: KQo
- Fold (of hands that reach this spot): 44, A7s-A2s, KTs-K3s, Q4s+, J6s+, T6s+, 96s+, 86s+, 76s, 65s, 54s, A9o-A5o, KJo-K9o, Q9o+, J9o+, T9o; ~75%: KQo

**HR276: CO 25bb (2x vs BN All-in)** (p.526)
Book: Call All-in 31.6 / Fold 68.4. Measured: Call All-in 27.9 / Fold 72.1. Confidence: high (totals within 4 pts; residual is reach-weighting).
- Call All-in: 66+, ATs+, KJs+, AJo+; ~75%: 55, ATo
- Fold (of hands that reach this spot): 44, A9s-A2s, KTs-K3s, Q4s+, J6s+, T6s+, 96s+, 86s+, 76s, 65s, 54s, A9o-A5o, K9o+, Q9o+, J9o+, T9o; ~25%: 55, ATo

**HR281: LJ 25bb (2x vs BB All-in)** (p.531)
Book: Call All-in 32.5 / Fold 67.5. Measured: Call All-in 32.6 / Fold 67.4. Confidence: high.
- Call All-in: 77+, ATs+, KJs, AQo+; ~75%: JTs, AJo; ~25%: 66, QJs
- Fold (of hands that reach this spot): 55-44, A9s-A2s, KQs, KTs-K5s, QTs-Q7s, J9s-J8s, T8s+, 97s+, 87s, 76s, 65s, ATo-A8o, KTo+, QTo+, JTo; ~75%: 66, QJs; ~25%: JTs, AJo

**HR282: LJ 25bb (2x vs SB All-in)** (p.532)
Book: Call All-in 33.9 / Fold 66.1. Measured: Call All-in 33.7 / Fold 66.3. Confidence: high.
- Call All-in: 77+, ATs+, KQs, AJo+; ~50%: 66, KJs
- Fold (of hands that reach this spot): 55-44, A9s-A2s, KTs-K5s, Q7s+, J8s+, T8s+, 97s+, 87s, 76s, 65s, ATo-A8o, KTo+, QTo+, JTo; ~50%: 66, KJs

**HR283: LJ 25bb (2x vs BN All-in)** (p.533)
Book: Call All-in 29.4 / Fold 70.6. Measured: Call All-in 29.2 / Fold 70.8. Confidence: high.
- Call All-in: 77+, ATs+, KJs, AQo+; ~25%: 66
- Fold (of hands that reach this spot): 55-44, A9s-A2s, KQs, KTs-K5s, Q7s+, J8s+, T8s+, 97s+, 87s, 76s, 65s, AJo-A8o, KTo+, QTo+, JTo; ~75%: 66

**HR284: LJ 25bb (2x vs HJ All-in)** (p.534)
Book: Call All-in 27.2 / Fold 72.8. Measured: Call All-in 27.1 / Fold 72.9. Confidence: high.
- Call All-in: 77+, AJs+, AQo+; ~50%: KQs
- Fold (of hands that reach this spot): 66-44, ATs-A2s, KJs-K5s, Q7s+, J8s+, T8s+, 97s+, 87s, 76s, 65s, AJo-A8o, KTo+, QTo+, JTo; ~25%: KQs

**HR290: UTG 25bb (2x vs BB All-in)** (p.540)
Book: Call All-in 30.5 / Fold 69.5. Measured: Call All-in 30.7 / Fold 69.3. Confidence: high.
- Call All-in: 99+, AJs+, AKo; ~50%: 88, AQo
- Fold (of hands that reach this spot): 77-66, ATs-A4s, K7s+, Q9s+, J9s+, T8s+, 98s, 87s, 76s, AJo-ATo, KTo+; ~50%: 88, AQo

**HR291: UTG 25bb (2x vs SB All-in)** (p.541)
Book: Call All-in 34.5 / Fold 65.5. Measured: Call All-in 34.4 / Fold 65.6. Confidence: high.
- Call All-in: 88+, AQs+, AQo+; ~50%: AJs; ~25%: KQs
- Fold (of hands that reach this spot): 77-66, ATs-A4s, KJs-K7s, Q9s+, J9s+, T8s+, 98s, 87s, 76s, AJo-ATo, KTo+; ~75%: KQs; ~50%: AJs

**HR292: UTG 25bb (2x vs BN All-in)** (p.542)
Book: Call All-in 33.9 / Fold 66.1. Measured: Call All-in 33.8 / Fold 66.2. Confidence: high.
- Call All-in: 88+, AJs+, AKo; ~75%: KQs; ~50%: 77; ~25%: AQo
- Fold (of hands that reach this spot): 66, ATs-A4s, KJs-K7s, Q9s+, J9s+, T8s+, 98s, 87s, 76s, AJo-ATo, KTo+; ~75%: AQo; ~50%: 77; ~25%: KQs

**HR293: UTG 25bb (2x vs HJ All-in)** (p.543)
Book: Call All-in 30.6 / Fold 69.4. Measured: Call All-in 30.7 / Fold 69.3. Confidence: high.
- Call All-in: 88+, AJs+, AKo; ~50%: 77
- Fold (of hands that reach this spot): 66, ATs-A4s, K7s+, Q9s+, J9s+, T8s+, 98s, 87s, 76s, AQo-ATo, KTo+; ~50%: 77

**HR294: UTG 25bb (2x vs UTG+1 All-in)** (p.544)
Book: Call All-in 27.9 / Fold 72.1. Measured: Call All-in 27.9 / Fold 72.1. Confidence: high.
- Call All-in: 88+, AQs+, AKo
- Fold (of hands that reach this spot): 77-66, AJs-A4s, K7s+, Q9s+, J9s+, T8s+, 98s, 87s, 76s, AQo-ATo, KTo+

Opener facing a non-all-in 3-bet (25bb; the 4-bet is all-in):

**HR295: BN 25bb (2x vs BB 3-bet)** (p.547)
Book: All-in 12.4 / Call 45.4 / Fold 42.2. Measured: All-in 12.2 / Call 45.6 / Fold 42.2. Confidence: high.
- All-in: 33, AKs, A5s-A4s, A2s, AJo+; ~75%: ATo; ~50%: 44, A3s; ~25%: AQs, KQs, A9o, A5o
- Call: 55+, AJs-A6s, KJs-K4s, Q8s+, J9s+, T8s+, 98s, 87s, 76s, A8o, KJo+, QJo; ~75%: AQs, KQs, A9o, A7o, A5o-A4o, KTo, QTo; ~50%: 44, A3s, J8s, 65s; ~25%: ATo
- Fold (of hands that reach this spot): K3s-K2s, Q7s-Q2s, J7s-J4s, T7s-T5s, 97s-95s, 86s-85s, 75s, 54s, A6o, A3o-A2o, K9o-K6o, Q9o-Q8o, J8o+, T8o+, 98o; ~50%: J8s, 65s; ~25%: A7o, A4o, KTo, QTo

**HR296: BN 25bb (2x vs SB 3-bet)** (p.548)
Book: All-in 21.1 / Call 33.1 / Fold 45.8. Measured: All-in 21.0 / Call 32.8 / Fold 46.2. Confidence: high.
- All-in: QQ, AQs+, A4s-A3s, AJo+, A9o; ~75%: 88, 55, 33, A5s, A2s, ATo, A8o, A5o; ~50%: KK, KQs; ~25%: 99, 77, 44, A9s, A7o, KQo
- Call: AA, TT, 66, AJs-ATs, A8s-A6s, KJs-K6s, Q8s+, J9s+, T8s+, 98s, 87s, KJo, QJo; ~75%: JJ, 99, 77, 44, A9s, K3s, 76s, A7o, KQo; ~50%: KK, KQs, 97s; ~25%: 88, 55, 33, A2s, K4s, K2s, 65s, 54s, ATo, A8o, A6o-A5o, KTo
- Fold (of hands that reach this spot): K5s, Q7s-Q2s, J8s-J4s, T7s-T5s, 96s-95s, 86s-85s, 75s, A4o-A2o, K9o-K6o, QTo-Q8o, J8o+, T8o+, 98o; ~75%: K4s, K2s, 65s, 54s, A6o, KTo; ~50%: 97s; ~25%: K3s, 76s

**HR299: CO 25bb (2x vs BB 3.25x 3-bet)** (p.551)
Book: All-in 12.2 / Call 49.6 / Fold 38.2. Measured: All-in 12.0 / Call 49.6 / Fold 38.5. Confidence: high.
- All-in: AKs, A4s, AJo+; ~75%: A5s, A2s; ~25%: 66, A6s, A3s, ATo
- Call: 77+, 55, AQs-A7s, K6s+, Q9s+, J9s+, T8s+, 98s, 87s, 76s, A9o, KJo+; ~75%: 66, A6s, K5s, ATo; ~50%: 44, A3s, 54s, A8o; ~25%: A5s, 65s, A5o, KTo, QJo
- Fold (of hands that reach this spot): K4s-K3s, Q8s-Q4s, J8s-J6s, T7s-T6s, 97s-96s, 86s, A7o-A6o, K9o, QTo-Q9o, J9o+, T9o; ~75%: 65s, A5o, KTo, QJo; ~50%: 44, 54s, A8o; ~25%: K5s

**HR300: CO 25bb (2x vs SB 3x 3-bet)** (p.552)
Book: All-in 19.7 / Call 39.5 / Fold 40.8. Measured: All-in 19.4 / Call 39.4 / Fold 41.2. Confidence: high.
- All-in: QQ, AQs+, A4s, AJo+; ~75%: 77-55, A6s; ~50%: 99, A3s-A2s, KQs, ATo; ~25%: A5s, A9o
- Call: KK+, JJ-TT, 88, 44, AJs-A7s, KJs-K9s, K7s-K6s, Q9s+, J9s+, T9s, 76s, 54s, KJo+; ~75%: A5s, 98s, 87s, 65s, A9o; ~50%: 99, A3s-A2s, KQs, K4s, ATo; ~25%: 77-55, A6s, K8s, K5s, T8s, QJo
- Fold (of hands that reach this spot): K3s, Q8s-Q4s, J8s-J6s, T7s-T6s, 97s-96s, 86s, A8o-A5o, KTo-K9o, QTo-Q9o, J9o+, T9o; ~75%: K8s, K5s, T8s, QJo; ~50%: K4s; ~25%: 98s, 87s, 65s

**HR301: CO 25bb (2x vs BN 2.75x 3-bet)** (p.553)
Book: All-in 22.9 / Call 38.3 / Fold 38.8. Measured: All-in 22.9 / Call 38.0 / Fold 39.1. Confidence: high.
- All-in: KK-TT, 88-77, AQs+, A5s, AJo+; ~75%: A6s, A4s; ~50%: 66-44, A7s, KQs; ~25%: AJs, KJs
- Call: AA, 99, ATs-A8s, A3s-A2s, KTs-K9s, K7s-K4s, Q9s+, J9s+, T9s, 86s+, 76s, 65s, 54s, ATo, KJo+; ~75%: AJs, KJs, Q6s, T8s, 98s; ~50%: 66-44, A7s, KQs, 97s; ~25%: A6s, A4s, K8s, Q8s, Q5s, A9o, QJo
- Fold (of hands that reach this spot): K3s, Q7s, Q4s, J8s-J6s, T7s-T6s, 96s, A8o-A5o, KTo-K9o, QTo-Q9o, J9o+, T9o; ~75%: K8s, Q8s, Q5s, A9o, QJo; ~50%: 97s; ~25%: Q6s, T8s, 98s

**HR305: LJ 25bb (2x vs BB 3.25x 3-bet)** (p.557)
Book: All-in 13.2 / Call 49.0 / Fold 37.8. Measured: All-in 12.9 / Call 48.9 / Fold 38.3. Confidence: high.
- All-in: AKs, AKo; ~75%: QQ, AQo; ~50%: 88, A6s; ~25%: KK, A7s, A5s
- Call: AA, JJ-99, 77-66, AQs-A8s, A4s-A3s, K8s+, QTs+, JTs, AJo, KQo; ~75%: KK, A5s, T9s, 98s, ATo; ~50%: 88, A7s-A6s, A2s, K6s; ~25%: 76s, AQo
- Fold (of hands that reach this spot): 55-44, K7s, K5s, Q9s-Q7s, J9s-J8s, T8s, 97s, 87s, 65s, A9o-A8o, KJo-KTo, QTo+, JTo; ~75%: 76s; ~50%: A2s, K6s; ~25%: T9s, 98s

**HR306: LJ 25bb (2x vs SB 3x 3-bet)** (p.558)
Book: All-in 18.6 / Call 44.6 / Fold 36.8. Measured: All-in 18.4 / Call 44.2 / Fold 37.4. Confidence: high.
- All-in: QQ, 88, AKs, A7s, AQo+; ~75%: A6s; ~50%: AQs, A5s; ~25%: KK, JJ-TT, AJo
- Call: AA, 99, 77-66, AJs-A8s, A4s-A3s, K9s+, QTs+, JTs, 65s, ATo, KQo; ~75%: KK, JJ-TT, A2s, K7s, 98s, AJo; ~50%: AQs, A5s, 76s; ~25%: 55, A6s, K8s, K6s, T9s, 87s
- Fold (of hands that reach this spot): 44, K5s, Q9s-Q7s, J9s-J8s, T8s, 97s, A9o-A8o, KJo-KTo, QTo+, JTo; ~75%: 55, K8s, K6s, T9s, 87s; ~50%: 76s; ~25%: A2s, K7s, 98s

**HR307: LJ 25bb (2x vs BN 2.75x 3-bet)** (p.559)
Book: All-in 23.7 / Call 44.7 / Fold 31.7. Measured: All-in 23.3 / Call 44.7 / Fold 32.0. Confidence: high.
- All-in: KK-JJ, 88, AQs+, AQo+; ~75%: A4s; ~50%: TT-99, 77, A5s, A2s; ~25%: A7s, A3s
- Call: AA, 66-44, AJs-A8s, A6s, KTs+, K6s-K5s, QTs+, JTs, T9s, 87s, 76s, 65s, AJo, KQo; ~75%: A7s, A3s, K9s-K7s, Q9s; ~50%: TT-99, 77, A5s, 98s; ~25%: A4s, A2s, J9s, ATo
- Fold (of hands that reach this spot): Q8s-Q7s, J8s, T8s, 97s, A9o-A8o, KJo-KTo, QTo+, JTo; ~75%: J9s, ATo; ~50%: 98s; ~25%: K9s-K7s, Q9s

**HR308: LJ 25bb (2x vs HJ 2.75x 3-bet)** (p.560)
Book: All-in 21.8 / Call 42.7 / Fold 35.5. Measured: All-in 21.7 / Call 42.4 / Fold 35.8. Confidence: high.
- All-in: KK-TT, AKs, KJs, AKo; ~75%: 88, AQo; ~50%: 99, AQs, KQs; ~25%: A5s-A4s, AJo
- Call: AA, 77-44, AJs-A8s, A3s, KTs-K9s, K7s-K5s, Q9s+, JTs, T9s, 98s, 87s, 76s, 65s, KQo; ~75%: A5s-A4s, J9s, AJo; ~50%: 99, AQs, KQs; ~25%: 88, A7s, K8s, T8s, 97s, AQo
- Fold (of hands that reach this spot): A6s, A2s, Q8s-Q7s, J8s, ATo-A8o, KJo-KTo, QTo+, JTo; ~75%: A7s, K8s, T8s; ~50%: 97s; ~25%: J9s

**HR313: UTG 25bb (2x vs BB 3.25x 3-bet)** (p.565)
Book: All-in 17.2 / Call 44.5 / Fold 38.3. Measured: All-in 17.4 / Call 44.2 / Fold 38.4. Confidence: high.
- All-in: QQ, AKo; ~75%: KK, TT; ~50%: AKs, A9s, A4s, AQo; ~25%: A5s
- Call: AA, JJ, 99-88, AQs-ATs, A8s, K9s+, QJs, 76s; ~75%: 66; ~50%: AKs, A9s, A7s, A5s-A4s, QTs, AQo-AJo; ~25%: KK, TT, A6s, KQo
- Fold (of hands that reach this spot): 77, K8s-K7s, Q9s, J9s+, T8s+, 98s, 87s, ATo, KJo-KTo; ~75%: A6s, KQo; ~50%: QTs, AJo; ~25%: 66, A7s

**HR314: UTG 25bb (2x vs SB 3x 3-bet)** (p.566)
Book: All-in 21.5 / Call 42.2 / Fold 36.3. Measured: All-in 22.1 / Call 41.6 / Fold 36.3. Confidence: high.
- All-in: KK-QQ, TT, AKs, A8s, AKo; ~75%: A9s; ~50%: 99, A5s; ~25%: AQo
- Call: AA, JJ, 88, AQs-ATs, A4s, K9s+, QJs, 87s, 76s; ~75%: AQo-AJo; ~50%: 99, 77, A5s, 98s; ~25%: 66, A9s, A7s, K8s, QTs, KQo
- Fold (of hands that reach this spot): A6s, K7s, Q9s, J9s+, T8s+, ATo, KJo-KTo; ~75%: 66, A7s, K8s, QTs; ~50%: 77, 98s, KQo; ~25%: AJo

**HR315: UTG 25bb (2x vs BN 2.75x 3-bet)** (p.567)
Book: All-in 22.4 / Call 47.4 / Fold 30.3. Measured: All-in 22.2 / Call 47.6 / Fold 30.2. Confidence: high.
- All-in: KK-TT, AKs, AKo; ~50%: 99, A7s, A5s-A4s
- Call: AA, 88-66, AQs-ATs, K9s+, QTs+, 98s, 87s, 76s, AQo; ~75%: A9s-A8s, Q9s; ~50%: A7s-A4s, K7s, JTs, AJo; ~25%: 99, T9s
- Fold (of hands that reach this spot): K8s, J9s, T8s, ATo, KTo+; ~75%: T9s; ~50%: A6s, K7s, JTs, AJo; ~25%: A9s-A8s, Q9s

**HR316: UTG 25bb (2x vs HJ 2.75x 3-bet)** (p.568)
Book: All-in 24.4 / Call 40.5 / Fold 35.1. Measured: All-in 24.2 / Call 40.6 / Fold 35.2. Confidence: high.
- All-in: KK-TT, AKs, A5s, AKo; ~75%: A4s; ~50%: 99; ~25%: 66, AQo
- Call: AA, 88-77, AQs-ATs, K9s+, K7s, QTs+, JTs, T9s, 98s, 87s, 76s; ~75%: 66, AQo; ~50%: 99, A9s, A7s-A6s; ~25%: A4s
- Fold (of hands that reach this spot): A8s, K8s, Q9s, J9s, T8s, AJo-ATo, KTo+; ~50%: A9s, A7s-A6s

**HR317: UTG 25bb (2x vs UTG+1 2.75x 3-bet)** (p.569)
Book: All-in 22.5 / Call 37.8 / Fold 39.7. Measured: All-in 22.0 / Call 38.1 / Fold 39.9. Confidence: high.
- All-in: KK-TT, AKs, AKo; ~50%: ATs, A5s-A4s; ~25%: AA, KQs
- Call: 99-66, AQs-AJs, KJs-KTs, K7s, QTs+, JTs, 87s, 76s, AQo; ~75%: AA, KQs, T9s, 98s; ~50%: ATs, A5s-A4s; ~25%: K9s
- Fold (of hands that reach this spot): A9s-A6s, K8s, Q9s, J9s, T8s, AJo-ATo, KTo+; ~75%: K9s; ~25%: T9s, 98s

#### 15bb
Raise first in:

**HR136: UTG 15bb** (p.357)
Book: Raise 2x 14.1 / Fold 85.9. Measured: Raise 2x 14.1 / Fold 85.9. Confidence: high.
- Raise 2x: 77+, A7s+, K9s+, Q9s+, JTs, ATo+, KQo; ~75%: A6s-A5s; ~50%: K8s, T9s, KJo; ~25%: J9s

**HR132: UTG+1 15bb** (p.352)
Book: All-in 0.5 / Raise 2x 15.1 / Fold 84.3. Measured: All-in 0.5 / Raise 2x 15.2 / Fold 84.3. Confidence: high.
- All-in: ~25%: 77, KJs-KTs, AQo
- Raise 2x: 88+, A5s+, KQs, K9s, Q9s+, JTs, AKo, AJo-ATo, KJo+; ~75%: 77-66, KJs-KTs, K8s, AQo; ~50%: T9s, QJo; ~25%: J9s, A9o

**HR128: UTG+2 15bb** (p.347)
Book: All-in 2.2 / Raise 2x 15.3 / Fold 82.6. Measured: All-in 2.2 / Raise 2x 15.3 / Fold 82.5. Confidence: high.
- All-in: KTs; ~50%: KJs, QJs, JTs, AQo-AJo; ~25%: 77-66, AKo
- Raise 2x: 88+, A5s+, KQs, K9s, QTs-Q9s, T9s, ATo-A9o, KJo+, QJo; ~75%: 66, K8s, AKo; ~50%: 77, KJs, QJs, J9s+, AQo-AJo, KTo; ~25%: 55, A4s

**HR124: LJ 15bb** (p.342)
Book: All-in 4.9 / Raise 2x 15.3 / Fold 79.8. Measured: All-in 5.0 / Raise 2x 15.3 / Fold 79.7. Confidence: high.
- All-in: KJs-KTs, QJs, JTs, AQo; ~75%: 66-55, QTs, AJo, KQo; ~50%: A9s-A8s; ~25%: 77, ATo
- Raise 2x: 88+, ATs+, A7s-A4s, KQs, K9s-K8s, Q9s, J9s, T9s, AKo, A9o, KJo-KTo, QJo; ~75%: 77, ATo, QTo; ~50%: A9s-A8s, Q8s; ~25%: 66-55, A3s, K7s, QTs, AJo, A8o, KQo

**HR120: HJ 15bb** (p.337)
Book: All-in 7.7 / Raise 2x 16.1 / Fold 76.2. Measured: All-in 7.9 / Raise 2x 15.9 / Fold 76.2. Confidence: high.
- All-in: 55-44, A5s, KJs-KTs, QTs+, JTs, AQo-AJo; ~75%: 66, 33, A4s, T9s, ATo-A9o, KQo; ~50%: A7s; ~25%: A3s
- Raise 2x: 77+, A8s+, A6s, KQs, K9s-K8s, Q9s-Q8s, J9s, AKo, A8o, KJo-KTo, QTo+; ~75%: A3s-A2s, A7o, JTo; ~50%: A7s; ~25%: 66, A4s, K7s, T9s, ATo-A9o, KQo

**HR116: CO 15bb** (p.332)
Book: All-in 13.6 / Raise 2x 16.5 / Fold 69.8. Measured: All-in 13.9 / Raise 2x 16.3 / Fold 69.8. Confidence: high.
- All-in: 66-22, A6s-A2s, KTs-K9s, QTs+, J9s+, T9s, AJo-A7o, KQo; ~75%: AQo, KJo; ~50%: 77, A5o, QJo; ~25%: Q9s
- Raise 2x: 88+, A7s+, KJs+, K8s-K7s, Q8s-Q7s, J8s, T8s, 98s, AKo, A6o, KTo-K9o, QTo, JTo; ~75%: Q9s; ~50%: 77, A5o-A4o, QJo; ~25%: AQo, KJo, Q9o, J9o

**HR112: BN 15bb** (p.326)
Book: All-in 20.8 / Raise 2x 18.5 / Fold 60.7. Measured: All-in 21.0 / Raise 2x 18.3 / Fold 60.7. Confidence: high.
- All-in: 66-22, A4s-A2s, K9s, Q9s, J9s+, T8s+, 98s, AJo-A3o, KTo+, QJo, JTo; ~75%: A6s-A5s, A2o, QTo; ~50%: A9s-A7s, AQo; ~25%: 77, QTs
- Raise 2x: 88+, ATs+, KTs+, K8s-K3s, QJs, Q8s-Q5s, J8s-J6s, T7s, 97s, 87s, AKo, K9o, Q9o, J9o, T9o; ~75%: 77, QTs, Q4s, K8o; ~50%: A9s-A7s, J5s, AQo; ~25%: A6s-A5s, 86s, A2o, QTo, Q8o, J8o

**HR109: BN 12bb (Limp)** (p.321)
Book: All-in 27.3 / Limp 14.8 / Fold 57.9. Measured: All-in 27.5 / Limp 14.3 / Fold 58.2. Confidence: high.
- All-in: 77-22, A9s-A7s, A2s, K8s-K6s, Q9s-Q8s, J8s+, T8s+, 98s, 87s, A2o+, KTo+, QTo+, JTo; ~75%: AJs, A6s-A3s, KJs+, K9s, K5s, QJs, 97s; ~50%: ATs, QTs, K9o; ~25%: 88, AQs, K4s
- Limp: 99+, AKs, KTs, K3s-K2s, Q7s-Q5s, J7s, K8o, Q9o, J9o, T9o; ~75%: 88, AQs, K4s, Q4s, J6s-J5s, T7s; ~50%: ATs, QTs, Q3s, J4s, 86s, 76s, 54s, K7o, J8o; ~25%: AJs, A6s-A4s, KJs+, K9s, QJs, Q2s, J3s, T6s-T5s, 97s, 75s, 65s, K9o, Q8o, T8o

**HR96: SB vs BB (15bb)** (p.307)
Book: All-in 23.7 / Limp 61.5 / Fold 14.8. Measured: All-in 23.9 / Limp 61.3 / Fold 14.8. Confidence: high.
- All-in: 66-22, 87s, 76s, A2o+; ~75%: T7s, 97s+, 86s, 75s, 65s, KJo, K7o-K6o; ~50%: 77, A9s-A7s, Q6s-Q5s, J8s-J7s, J5s, T8s, 96s, 85s, KTo-K8o, K5o-K4o, QJo, Q6o, 87o; ~25%: A2s, J6s, T6s, 95s, 54s, QTo, T8o, 76o
- Limp: 88+, ATs+, A6s-A3s, K2s+, Q7s+, Q4s-Q2s, J9s+, J4s-J2s, T9s, T5s-T2s, 94s-92s, 84s-82s, 74s-72s, 64s-62s, 53s-52s, 42s+, 32s, KQo, K3o-K2o, Q9o-Q7o, Q5o-Q2o, J2o+, T9o, T7o-T3o, 95o+, 86o-85o, 75o, 65o, 54o; ~75%: A2s, J6s, T6s, 95s, 54s, QTo, T8o, 76o; ~50%: 77, A9s-A7s, Q6s-Q5s, J8s-J7s, J5s, T8s, 96s, 85s, KTo-K8o, K4o, QJo, Q6o, 87o, 74o, 64o; ~25%: T7s, 97s+, 86s, 75s, 65s, KJo, K7o-K5o, T2o, 53o

SB vs BB and BB vs SB:

**HR97: SB vs BB 15bb (Limp vs All-in)** (p.308)
Book: Call 21.3 / Fold 78.7. Measured: Call 21.2 / Fold 78.8. Confidence: high.
- Call: 77+, A2s+, K8s+, Q9s+, J9s+, T9s, AKo, KTo+, QJo, JTo; ~50%: QTo
- Fold (of hands that reach this spot): K7s-K2s, Q8s-Q2s, J8s-J2s, T8s-T2s, 92s+, 86s-82s, 75s-72s, 62s+, 52s+, 42s+, 32s, K9o-K2o, Q9o-Q2o, J9o-J2o, T2o+, 95o+, 84o+, 74o+, 64o+, 53o+; ~50%: QTo

**HR98: SB vs BB 15bb (Limp vs 3x Raise)** (p.309)
Book: All-in 12.9 / Call 49.1 / Fold 38.0. Measured: All-in 12.7 / Call 49.3 / Fold 38.0. Confidence: high.
- All-in: TT-77, A9s+, A2s, KQs, AKo, KJo+; ~75%: A8s-A5s, A3s, K2s; ~50%: A4s, KJs, K5s, K3s, Q4s-Q2s, J3s, K3o; ~25%: K4s, J4s, J2s, T4s, K5o
- Call: JJ+, KTs-K6s, Q5s+, J5s+, T5s+, T3s-T2s, 95s+, 86s-85s, 75s-74s, 63s+, 52s+, 43s, KTo-K6o, K4o, Q6o+, J7o+, T8o+, 98o, 87o; ~75%: K4s, J4s, J2s, T4s, 84s, K5o, 97o, 76o; ~50%: A4s, K5s, K3s, Q4s-Q2s, J3s, 94s, 42s, K3o-K2o, Q5o; ~25%: A8s-A5s, A3s, KJs, K2s, T7o
- Fold (of hands that reach this spot): 93s-92s, 83s-82s, 73s-72s, 62s, 32s, Q4o-Q2o, J6o-J2o, T6o-T2o, 96o-95o, 86o-84o, 75o-74o, 64o+, 53o+; ~75%: T7o; ~50%: 94s, 42s, K2o, Q5o; ~25%: 84s, 97o, 76o

**HR140: BB vs SB Push (15bb)** (p.365)
Book: Call 28.9 / Fold 71.1. Measured: Call 29.0 / Fold 71.0. Confidence: high.
- Call: 22+, A2s+, K7s+, Q9s+, J9s+, T9s, A2o+, KTo+, QJo; ~75%: JTo; ~50%: QTo; ~25%: K9o

**HR147: BB vs SB Limp (15bb)** (p.374)
Book: All-in 8.2 / Raise 3x 33.7 / Check 58.1. Measured: All-in 8.5 / Raise 3x 34.1 / Check 57.4. Confidence: high.
- All-in: 55-22, A7o-A6o, A3o-A2o, K2o; ~75%: A4o; ~50%: A8o; ~25%: A9o, A5o, K3o, Q2o
- Raise 3x: 88+, A8s+, KJs+, ATo+, KQo; ~75%: 77, A7s, KTs-K9s, A9o, KJo; ~50%: 66, A8o, KTo-K7o, K3o, Q8o-Q7o, Q4o-Q2o, J7o, J4o-J2o, T6o-T2o, 96o-92o, 85o-82o, 74o-72o, 63o-62o; ~25%: A6s-A5s, K8s, QTs+, JTs, K6o-K4o, Q9o, Q6o-Q5o, J9o-J8o, J6o-J5o, T8o-T7o, 97o+, 86o+, 75o+, 64o+, 52o, 42o, 32o
- Check: A4s-A2s, K7s-K2s, Q9s-Q2s, J9s-J2s, T2s+, 92s+, 82s+, 72s+, 62s+, 52s+, 42s+, 32s, QTo+, JTo, T9o, 53o+, 43o; ~75%: A6s-A5s, K8s, QTs+, JTs, K6o-K4o, Q9o, Q6o-Q5o, J9o-J8o, J6o-J5o, T8o-T7o, 97o+, 86o+, 75o+, 64o+, 52o, 42o, 32o; ~50%: A5o, KTo-K7o, Q8o-Q7o, Q4o-Q3o, J7o, J4o-J2o, T6o-T2o, 96o-95o, 93o-92o, 85o-82o, 74o-72o, 63o-62o; ~25%: 77-66, A7s, KTs-K9s, A4o, KJo, K3o, Q2o, 94o

**HR148: BB vs SB Limp/Push (15bb)** (p.375)
Book: Call 43.4 / Fold 56.6. Measured: Call 43.3 / Fold 56.7. Confidence: high.
- Call: 66+, A4s+, K8s+, QTs+, JTs, A8o+, K9o+, QJo
- Fold (of hands that reach this spot): K8o-K3o, Q9o-Q2o, J9o-J2o, T2o+, 92o+, 82o+, 72o+, 62o+, 53o-52o, 42o+, 32o

Defending vs an open (15bb):

**HR155: BB vs BN (15bb)** (p.383)
Book: All-in 18.0 / Call 58.2 / Fold 23.8. Measured: All-in 18.1 / Call 57.9 / Fold 23.9. Confidence: high.
- All-in: QQ-22, ATs+, A8s, K4s-K3s, ATo+, A8o, A4o-A2o, KQo; ~75%: K5s, A9o; ~50%: A2s, A7o, A5o, QJo; ~25%: KJo
- Call: KK+, A9s, A7s-A3s, K6s+, K2s, Q2s+, J2s+, T2s+, 92s+, 82s+, 72s+, 62s+, 52s+, 42s+, 32s, A6o, KTo-K2o, QTo-Q2o, J5o+, T7o+, 97o+, 86o+, 76o, 65o, 53o+, 43o; ~75%: KJo; ~50%: A2s, A7o, A5o, J4o; ~25%: K5s, A9o, QJo

**HR156: BB vs CO (15bb)** (p.384)
Book: All-in 16.4 / Call 60.4 / Fold 23.2. Measured: All-in 16.4 / Call 60.4 / Fold 23.2. Confidence: high.
- All-in: KK-22, AJs+, A3s, Q9s, JTs, A9o+, A4o-A3o, KQo; ~75%: A9s, A2s, A2o; ~50%: K5s, A5o; ~25%: J9s, A8o, JTo
- Call: AA, ATs, A8s-A4s, K6s+, K4s-K2s, QTs+, Q8s-Q2s, J8s-J2s, T2s+, 92s+, 82s+, 72s+, 62s+, 52s+, 42s+, 32s, A7o-A6o, KJo-K2o, Q2o+, J9o-J7o, J5o, T7o+, 97o+, 86o+, 75o+, 64o+, 53o+, 43o; ~75%: J9s, A8o, JTo; ~50%: K5s, A5o, J6o; ~25%: A9s, A2s, A2o, J3o

**HR157: BB vs LJ (15bb)** (p.385)
Book: All-in 11.0 / Call 66.7 / Fold 23.3. Measured: All-in 11.0 / Call 66.8 / Fold 22.3. Confidence: high.
- All-in: KK-22, AJs+, A7s, A5s-A3s, QTs, AJo+; ~75%: JTs; ~50%: QJs
- Call: AA, ATs-A8s, A6s, A2s, K2s+, Q9s-Q2s, J9s-J2s, T2s+, 92s+, 82s+, 72s+, 62s+, 52s+, 42s+, 32s, ATo-A2o, K2o+, Q2o+, J6o+, T7o+, 97o+, 86o+, 75o+, 64o+, 53o+, 43o; ~75%: 96o; ~50%: QJs, J5o; ~25%: JTs

**HR158: BB vs UTG (15bb)** (p.386)
Book: All-in 7.4 / Call 70.6 / Fold 22.0. Measured: All-in 7.3 / Call 70.7 / Fold 22.0. Confidence: high.
- All-in: KK-77, 55, AQs+, A8s, AQo+; ~75%: A5s, KJs; ~50%: 44, 22; ~25%: 33
- Call: AA, 66, AJs-A9s, A7s-A6s, A4s-A2s, KQs, KTs-K2s, Q2s+, J2s+, T2s+, 92s+, 82s+, 72s+, 62s+, 52s+, 42s+, 32s, AJo-A2o, K2o+, Q4o+, J7o+, T7o+, 96o+, 85o+, 74o+, 63o+, 53o+, 43o; ~75%: 33, Q3o; ~50%: 44, 22; ~25%: A5s, KJs

**HR183: SB vs BN (15bb)** (p.415)
Book: All-in 28.2 / Call 0.0 / Fold 71.8. Measured: All-in 28.2 / Call 0.0 / Fold 71.8. Confidence: high.
- All-in: 22+, A2s+, K8s+, Q9s+, J9s+, T9s, A2o+, KTo+, QJo; ~75%: JTo; ~25%: QTo
- Call: (none)

**HR184: SB vs CO (15bb)** (p.416)
Book: All-in 22.5 / Call 0.1 / Fold 77.4. Measured: All-in 22.6 / Call 0.0 / Fold 77.4. Confidence: high.
- All-in: 22+, A2s+, K9s+, Q9s+, J9s+, T9s, A7o+, A5o, KJo+, QJo; ~25%: A4o
- Call: (none)

**HR185: SB vs LJ (15bb)** (p.417)
Book: All-in 14.7 / Call 5.4 / Fold 79.9. Measured: All-in 14.7 / Call 5.4 / Fold 79.9. Confidence: high.
- All-in: KK-66, 44-22, A8s+, KJs+, QJs, JTs, ATo+, KQo; ~75%: AA, 55, A7s, A5s-A4s, QTs; ~50%: A3s, A9o; ~25%: A2s, KTs
- Call: A6s, K9s, Q9s, T9s; ~75%: A2s, KTs, 87s, KJo, QJo; ~50%: A3s, J9s, T8s, A9o; ~25%: AA, 55, A7s, A5s-A4s, K8s, QTs, Q8s, 98s, 76s, 65s, 54s

**HR186: SB vs UTG (15bb)** (p.418)
Book: All-in 9.4 / Call 11.6 / Fold 79.0. Measured: All-in 9.4 / Call 11.6 / Fold 79.1. Confidence: high.
- All-in: KK-77, 44, AJs+, KJs-KTs, AJo+; ~75%: AA, 33; ~50%: 55, KQs; ~25%: ATs, QTs+, JTs
- Call: 66, 22, A9s-A2s, K9s-K8s, Q9s, J9s, T8s+, 98s, 87s, 76s, 65s, 54s, ATo, KJo+; ~75%: ATs, QTs+, JTs; ~50%: 55, K7s, Q8s, J8s, 97s; ~25%: AA, 33, KQs, K6s, 86s, QJo

**HR211: BN vs CO (15bb)** (p.447)
Book: All-in 14.3 / Call 4.1 / Fold 81.6. Measured: All-in 14.4 / Call 3.9 / Fold 81.7. Confidence: high.
- All-in: KK-88, A9s+, A5s-A3s, KJs+, QJs, JTs, AJo+, A9o, KQo; ~75%: 77, 55-44, A8s, A2s, QTs, ATo; ~50%: 66, 33, A7s, KJo; ~25%: KTs
- Call: AA, A6s; ~75%: KTs-K9s, Q9s; ~50%: 66, A7s, T9s, KJo, QJo; ~25%: 77, 55-44, A8s, A2s, QTs, J9s, ATo, A8o

**HR212: BN vs LJ (15bb)** (p.448)
Book: All-in 10.6 / Call 4.0 / Fold 85.4. Measured: All-in 10.6 / Call 3.8 / Fold 85.6. Confidence: high.
- All-in: KK-88, ATs+, A5s, KQs, QJs, AJo+; ~75%: 77, 55, A4s, ATo, KQo; ~50%: 66, A7s, KJs-KTs, JTs; ~25%: A8s, QTs
- Call: AA, A9s; ~75%: A8s, QTs; ~50%: 66, A7s-A6s, KJs-KTs, JTs; ~25%: 77, 55, A4s-A3s, Q9s, J9s, T9s, 87s, ATo, KJo+

**HR213: BN vs UTG (15bb)** (p.449)
Book: All-in 10.6 / Call 4.0 / Fold 85.4. Measured: All-in 7.5 / Call 4.9 / Fold 87.6. Confidence: medium. Printed totals are identical to HR212 (BN vs LJ), so they look copied; measured values stand.
- All-in: KK-88, AQs+, KQs, AQo+; ~75%: AJs, KJs; ~50%: 77, 55, ATs, KTs, QJs, AJo; ~25%: 66, QTs, JTs
- Call: AA, A9s, KQo; ~75%: 66, A8s, QTs, JTs; ~50%: 77, 55, ATs, A5s, KTs, QJs, T9s, AJo; ~25%: 44, AJs, A7s, KJs, K9s, J9s, 98s, 87s, 76s

**HR232: CO vs LJ (15bb)** (p.472)
Book: All-in 11.7 / Fold 88.3. Measured: All-in 11.7 / Fold 88.3. Confidence: high.
- All-in: 66+, A9s+, KTs+, QTs+, ATo+, KQo; ~50%: A5s

**HR233: CO vs UTG (15bb)** (p.473)
Book: All-in 8.3 / Fold 88.7. Measured: All-in 8.3 / Fold 91.7. Confidence: high (totals within 4 pts; residual is reach-weighting).
- All-in: 77+, ATs+, KTs+, QJs, AQo+; ~50%: AJo; ~25%: 66

**HR246: HJ vs LJ (15bb)** (p.489)
Book: All-in 10.4 / Fold 89.6. Measured: All-in 10.4 / Fold 89.6. Confidence: high.
- All-in: 77+, ATs+, KTs+, QJs, AJo+, KQo; ~75%: 66, A9s; ~50%: JTs

**HR247: HJ vs UTG (15bb)** (p.490)
Book: All-in 8.5 / Fold 91.5. Measured: All-in 8.5 / Fold 91.5. Confidence: high.
- All-in: 77+, ATs+, KTs+, QJs, AQo+; ~75%: 66; ~25%: AJo

**HR260: UTG+1 vs UTG (15bb)** (p.507)
Book: All-in 7.1 / Fold 92.8. Measured: All-in 7.2 / Fold 92.8. Confidence: high.
- All-in: 88+, ATs+, KJs+, QJs, AQo+; ~25%: 66

Opener facing an all-in rejam (15bb):

**HR267: BN 15bb (2x vs BB All-in)** (p.517)
Book: Call All-in 42.6 / Fold 57.4. Measured: Call All-in 43.1 / Fold 56.9. Confidence: high.
- Call All-in: 77+, A5s+, KTs+, QTs+, AQo+
- Fold (of hands that reach this spot): K8s-K3s, Q8s-Q4s, J8s-J5s, T7s, 97s, 86s+, 76s, A3o-A2o, KTo-K8o, QTo-Q8o, J8o+, T9o

**HR268: BN 15bb (2x vs SB All-in)** (p.518)
Book: Call All-in 44.9 / Fold 55.1. Measured: Call All-in 44.7 / Fold 55.3. Confidence: high.
- Call All-in: 77+, A5s+, KTs+, QTs+, AQo+, A3o-A2o, KTo
- Fold (of hands that reach this spot): K8s-K3s, Q8s-Q4s, J8s-J5s, T7s, 97s, 86s+, 76s, K9o-K8o, QTo-Q8o, J8o+, T9o

**HR271: CO 15bb (2x vs BB All-in)** (p.521)
Book: Call All-in 45.1 / Fold 54.9. Measured: Call All-in 44.9 / Fold 55.1. Confidence: high.
- Call All-in: 77+, A7s+, KJs+, AJo+; ~25%: A7o, QJo
- Fold (of hands that reach this spot): K8s-K7s, K5s, Q9s-Q7s, J8s, T8s, 98s, A6o-A4o, KJo-K9o, QTo-Q9o, J9o+; ~75%: A7o, QJo

**HR272: CO 15bb (2x vs SB All-in)** (p.522)
Book: Call All-in 50.2 / Fold 49.8. Measured: Call All-in 49.8 / Fold 50.2. Confidence: high.
- Call All-in: 77+, A7s+, KJs+, AJo+, A7o, KJo; ~50%: KTo; ~25%: A6o
- Fold (of hands that reach this spot): K8s-K7s, K5s, Q9s-Q7s, J8s, T8s, 98s, A5o-A4o, K9o, Q9o+, J9o+; ~75%: A6o; ~50%: KTo

**HR273: CO 15bb (2x vs BN All-in)** (p.523)
Book: Call All-in 43.8 / Fold 56.2. Measured: Call All-in 43.7 / Fold 56.3. Confidence: high.
- Call All-in: 77+, A7s+, KJs+, AJo+
- Fold (of hands that reach this spot): K8s-K7s, K5s, Q9s-Q7s, J8s, T8s, 98s, A7o-A4o, KJo-K9o, Q9o+, J9o+

**HR277: LJ 15bb (2x vs BB All-in)** (p.527)
Book: Call All-in 47.9 / Fold 52.1. Measured: Call All-in 47.7 / Fold 52.3. Confidence: high.
- Call All-in: 55+, A9s+, KQs, QTs, ATo+; ~50%: KQo
- Fold (of hands that reach this spot): A8s-A3s, K9s-K7s, Q9s-Q8s, J9s, T9s, A9o-A8o, KJo-KTo, QTo+, JTo; ~50%: KQo

**HR278: LJ 15bb (2x vs SB All-in)** (p.528)
Book: Call All-in 51.3 / Fold 48.7. Measured: Call All-in 50.8 / Fold 49.2. Confidence: high.
- Call All-in: 55+, A8s+, KQs, ATo+, KQo; ~50%: A7s
- Fold (of hands that reach this spot): A6s-A3s, K9s-K7s, QTs-Q8s, J9s, T9s, A9o-A8o, KJo-KTo, QTo+, JTo; ~50%: A7s

**HR279: LJ 15bb (2x vs BN All-in)** (p.529)
Book: Call All-in 51.0 / Fold 49.0. Measured: Call All-in 48.5 / Fold 51.5. Confidence: high.
- Call All-in: 55+, A9s+, KQs, ATo+, KQo
- Fold (of hands that reach this spot): A8s-A3s, K9s-K7s, QTs-Q8s, J9s, T9s, A9o-A8o, KJo-KTo, QTo+, JTo

**HR280: LJ 15bb (2x vs HJ All-in)** (p.530)
Book: Call All-in 46.2 / Fold 53.8. Measured: Call All-in 45.9 / Fold 54.1. Confidence: high.
- Call All-in: 66+, A9s+, KQs, AJo+, KQo; ~50%: ATo
- Fold (of hands that reach this spot): 55, A8s-A3s, K9s-K7s, QTs-Q8s, J9s, T9s, A9o-A8o, KJo-KTo, QTo+, JTo; ~50%: ATo

**HR285: UTG 15bb (2x vs BB All-in)** (p.535)
Book: Call All-in 50.3 / Fold 49.7. Measured: Call All-in 50.4 / Fold 49.6. Confidence: high.
- Call All-in: 77+, AJs+, KJs+, AQo+; ~75%: ATs
- Fold (of hands that reach this spot): 66, A9s-A5s, KTs-K8s, Q9s+, J9s+, T9s, AJo-ATo, KJo+, QJo; ~25%: ATs

**HR286: UTG 15bb (2x vs SB All-in)** (p.536)
Book: Call All-in 52.9 / Fold 47.1. Measured: Call All-in 52.8 / Fold 47.2. Confidence: high.
- Call All-in: 66+, AJs+, KQs, AQo+; ~75%: ATs; ~50%: AJo; ~25%: KJs
- Fold (of hands that reach this spot): A9s-A5s, KTs-K8s, Q9s+, J9s+, T9s, ATo, KJo+, QJo; ~75%: KJs; ~50%: AJo; ~25%: ATs

**HR287: UTG 15bb (2x vs BN All-in)** (p.537)
Book: Call All-in 51.1 / Fold 48.9. Measured: Call All-in 51.0 / Fold 49.0. Confidence: high.
- Call All-in: 66+, ATs+, KQs, AQo+; ~50%: KJs
- Fold (of hands that reach this spot): A9s-A5s, KTs-K8s, Q9s+, J9s+, T9s, AJo-ATo, KJo+, QJo; ~50%: KJs

**HR288: UTG 15bb (2x vs HJ All-in)** (p.538)
Book: Call All-in 45.7 / Fold 54.3. Measured: Call All-in 45.7 / Fold 54.3. Confidence: high.
- Call All-in: 88+, AJs+, KQs, AQo+; ~50%: 77; ~25%: ATs
- Fold (of hands that reach this spot): 66, A9s-A5s, KJs-K8s, Q9s+, J9s+, T9s, AJo-ATo, KJo+, QJo; ~75%: ATs; ~50%: 77

**HR289: UTG 15bb (2x vs UTG+1 All-in)** (p.539)
Book: Call All-in 41.0 / Fold 59.0. Measured: Call All-in 41.0 / Fold 59.0. Confidence: high.
- Call All-in: 99+, AJs+, AQo+; ~75%: 88
- Fold (of hands that reach this spot): 77-66, ATs-A5s, K8s+, Q9s+, J9s+, T9s, AJo-ATo, KJo+, QJo; ~25%: 88

#### 10bb and shorter: open-shove charts (HR88-95, p.298-305)
Setting: HRC with FGS, 9-max, 12.5% ante. Each cell gives the largest stack (bb) at which that hand is an open shove from that seat; black cells shove at 10bb or less (the chart stops at 10bb). Read by template-matching the digits and checked by eye against four of the eight charts (SB, UTG+2, HJ, UTG; BN after one correction); confidence high. Caveat: the book's own text gives different 10bb totals in places (e.g. SB 74.7% and UTG 14.4% at 10bb on p.175 vs 65.6% and 15.4% here; Table 24's HRC column says SB 58.3%, BN 33.0% at 10bb), so these charts come from a different model run than those figures.

- **UTG push**: 10bb (15.4%): 33+, A7s+, A5s, K9s+, Q9s+, J9s+, T9s, ATo+, KQo; adds at 9bb: 22, A4s, 98s, KJo; adds at 8bb: A6s, A3s-A2s, A9o-A8o; adds at 7bb: K8s-K7s, T8s, 87s, KTo, QJo; adds at 6bb: K6s-K5s, Q8s, J8s, 97s, 76s, A7o, A5o, QTo; adds at 5bb: K4s, Q7s-Q6s, T7s, 86s, 65s, A6o, A4o, K9o, JTo; adds at 4bb: K3s-K2s, Q5s, J7s, 75s, 54s, A3o, K8o, Q9o, J9o, T9o; adds at 3bb: Q4s-Q2s, J6s-J2s, T6s-T4s, 96s-95s, 85s, 74s, 64s-63s, 53s, 43s, A2o, K7o-K4o, Q8o-Q6o, J8o-J7o, T8o-T7o, 97o+, 87o, 76o; adds at 2bb: T3s-T2s, 94s-92s, 84s-82s, 73s-72s, 62s, 52s, 42s, 32s, K3o-K2o, Q5o-Q2o, J6o-J2o, T6o-T3o, 96o-95o, 86o-85o, 75o-74o, 64o+, 54o; adds at 1bb: T2o, 94o-92o, 84o-82o, 73o, 63o, 53o, 43o; never (even at 1bb): 72o, 62o, 52o, 42o, 32o
- **UTG+1 push**: 10bb (17.6%): 22+, A4s+, K9s+, Q9s+, J9s+, T9s, 98s, ATo+, KJo+; adds at 9bb: A3s-A2s, T8s, A9o-A8o; adds at 8bb: K8s, 87s, QJo; adds at 7bb: K7s, A7o, KTo; adds at 6bb: K6s, Q8s, J8s, A6o-A5o, QTo; adds at 5bb: K5s, JTo; adds at 4bb: K4s-K3s, Q7s-Q6s, 97s, 76s, A4o, K9o, Q9o; adds at 3bb: K2s, Q5s-Q2s, J7s-J3s, T7s-T6s, 96s-95s, 86s-85s, 75s-74s, 64s+, 53s+, A3o-A2o, K8o-K5o, Q8o, J9o-J8o, T8o+, 98o; adds at 2bb: J2s, T5s-T2s, 94s-92s, 84s-82s, 73s-72s, 63s-62s, 52s, 42s+, 32s, K4o-K2o, Q7o-Q2o, J7o-J2o, T7o-T3o, 97o-95o, 85o+, 74o+, 64o+, 54o; adds at 1bb: T2o, 94o-92o, 84o-82o, 73o, 63o, 53o, 43o; never (even at 1bb): 72o, 62o, 52o, 42o, 32o
- **UTG+2 push**: 10bb (20.4%): 22+, A2s+, K9s+, Q9s+, J9s+, T8s+, 98s, A8o+, KJo+; adds at 8bb: K8s, A7o, A5o, KTo, QJo; adds at 7bb: K7s; adds at 6bb: K6s, Q8s, A6o, A4o, QTo; adds at 5bb: K5s, J8s, K9o, JTo; adds at 4bb: K4s-K3s, Q7s-Q6s, 97s, 87s, A3o, Q9o; adds at 3bb: K2s, Q5s-Q2s, J7s-J3s, T7s-T6s, 96s, 86s-85s, 75s+, 64s+, 54s, A2o, K8o-K5o, Q8o, J9o-J8o, T8o+, 98o; adds at 2bb: J2s, T5s-T2s, 95s-92s, 84s-82s, 74s-72s, 63s-62s, 53s-52s, 42s+, 32s, K4o-K2o, Q7o-Q2o, J7o-J2o, T7o-T3o, 97o-95o, 85o+, 74o+, 64o+, 54o; adds at 1bb: T2o, 94o-92o, 84o-82o, 73o, 63o, 53o, 43o; never (even at 1bb): 72o, 62o, 52o, 42o, 32o
- **LJ push**: 10bb (20.4%): 22+, A2s+, K9s+, Q9s+, J9s+, T8s+, 98s, A8o+, KJo+; adds at 9bb: A7o, A5o, QJo; adds at 8bb: K8s-K7s, A6o, KTo; adds at 7bb: K6s, A4o, QTo; adds at 6bb: K5s, Q8s, J8s, A3o, K9o, JTo; adds at 5bb: K4s, Q7s; adds at 4bb: K3s-K2s, Q6s-Q5s, J7s, T7s, 97s, 86s+, 76s, A2o, K8o, Q9o, J9o, T9o; adds at 3bb: Q4s-Q2s, J6s-J4s, T6s, 96s, 75s, 64s+, 54s, K7o-K4o, Q8o-Q7o, J8o, T8o, 98o; adds at 2bb: J3s-J2s, T5s-T2s, 95s-92s, 85s-82s, 74s-72s, 63s-62s, 53s-52s, 42s+, 32s, K3o-K2o, Q6o-Q2o, J7o-J2o, T7o-T3o, 97o-95o, 85o+, 75o+, 64o+, 54o; adds at 1bb: T2o, 94o-92o, 84o-82o, 74o-73o, 63o, 53o, 43o; never (even at 1bb): 72o, 62o, 52o, 42o, 32o
- **HJ push**: 10bb (25.8%): 22+, A2s+, K9s+, Q9s+, J9s+, T8s+, 98s, A4o+, KTo+, QJo; adds at 9bb: K8s-K6s, J8s, 87s, A3o, QTo, JTo; adds at 8bb: Q8s, A2o; adds at 7bb: K5s, K9o; adds at 6bb: K4s, Q7s; adds at 5bb: K3s-K2s, Q6s, J7s, K8o-K7o, Q9o; adds at 4bb: Q5s-Q4s, T7s, 97s, 86s, 76s, K6o, Q8o, J9o, T9o; adds at 3bb: Q3s-Q2s, J6s-J4s, T6s, 96s, 75s, 65s, 54s, K5o-K4o, Q7o, J8o, T8o, 98o; adds at 2bb: J3s-J2s, T5s-T2s, 95s-92s, 85s-82s, 74s-72s, 64s-62s, 53s-52s, 42s+, 32s, K3o-K2o, Q6o-Q2o, J7o-J2o, T7o-T3o, 97o-95o, 85o+, 75o+, 64o+, 54o; adds at 1bb: T2o, 94o-92o, 84o-82o, 74o-73o, 63o, 53o, 43o; never (even at 1bb): 72o, 62o, 52o, 42o, 32o
- **CO push**: 10bb (32.1%): 22+, A2s+, K5s+, Q8s+, J8s+, T8s+, 97s+, 87s, 76s, A2o+, KTo+, QTo+, JTo; adds at 9bb: K4s, K9o; adds at 8bb: K3s, Q7s, T7s; adds at 7bb: K2s, Q6s, K8o-K7o, Q9o; adds at 6bb: Q5s, J7s, K6o, J9o; adds at 5bb: Q4s, Q8o, T9o; adds at 4bb: Q3s, J6s, T6s, K5o, J8o; adds at 3bb: J5s-J3s, 96s, 86s, 65s, K4o-K3o, Q7o-Q6o, J7o, T8o, 98o; adds at 2bb: J2s, T5s-T2s, 95s-92s, 85s-82s, 75s-73s, 64s-63s, 52s+, 43s, K2o, Q5o-Q2o, J6o-J2o, T7o-T4o, 97o-95o, 85o+, 75o+, 65o; adds at 1bb: 72s, 62s, 42s, 32s, T3o-T2o, 94o-92o, 84o-82o, 74o-73o, 64o-63o, 53o+, 43o; never (even at 1bb): Q2s, 72o, 62o, 52o, 42o, 32o
- **BN push**: 10bb (42.4%): 22+, A2s+, K2s+, Q5s+, J7s+, T7s+, 96s+, 86s+, 75s+, 65s, 54s, A2o+, K6o+, Q9o+, J9o+, T9o; adds at 9bb: Q4s, K5o; adds at 8bb: K4o, Q8o; adds at 7bb: Q3s, J6s, K3o; adds at 6bb: T6s, Q7o, J8o; adds at 5bb: Q2s, J5s, K2o, Q6o, T8o; adds at 4bb: J4s, Q5o, J7o, 98o; adds at 3bb: J3s-J2s, T5s, Q4o, T7o, 97o; adds at 2bb: T4s-T2s, 95s-94s, 85s-84s, 74s, 64s, 53s, Q3o-Q2o, J6o-J3o, T6o, 96o, 86o+, 76o; adds at 1bb: 93s-92s, 83s-82s, 73s-72s, 63s-62s, 52s, 42s+, 32s, J2o, T5o-T2o, 95o-92o, 85o-82o, 75o-73o, 63o+, 53o+, 43o; never (even at 1bb): 72o, 62o, 52o, 42o, 32o
- **SB push**: 10bb (65.6%): 22+, A2s+, K2s+, Q2s+, J2s+, T3s+, 95s+, 84s+, 74s+, 64s+, 54s, A2o+, K2o+, Q2o+, J6o+, T7o+, 97o+, 87o, 76o; adds at 9bb: T2s, J5o; adds at 8bb: 94s, J4o-J3o, T6o, 96o, 86o; adds at 7bb: J2o; adds at 6bb: 93s, T5o-T4o; adds at 5bb: 92s, T3o-T2o, 95o, 85o; adds at 4bb: 83s-82s, 73s, 63s, 53s, 94o-92o, 84o, 75o, 65o, 54o; adds at 3bb: 72s, 62s, 52s, 42s+, 32s, 83o-82o, 74o-73o, 64o-63o, 53o; adds at 2bb: 72o, 62o, 52o, 42o+, 32o
### 1.4 GTO Poker Simplified (O'Kearney & Carter, 2022)

Mostly a post-flop book; its grids are images. The charts below were measured by pixel colour from the rendered pages (the method reproduced the printed totals: 15.1% vs 14.54%, 53.7% vs 53.67%, 8.66% vs 8.64%). Mixed frequencies are good to about ±10 points. Page numbers are PDF pages.

**Cash, 100bb (GTO Wizard solutions; the book does not give the table size, and GTO Wizard's standard cash trees are 6-max, so treat "UTG" as 6-max UTG = Acevedo's LJ).**
- **UTG open, 2bb, 17.6% (233 combos)** (p.71, repeated p.294). Confidence: high on which hands, medium on mixes.
  - Raise: 66+, A3s+, K8s+, Q9s+, JTs, T9s, ATo+, KQo; ~85%: KJo; ~70%: K7s, J9s; ~50%: 55, K6s-K5s; ~40%: A2s, QJo; ~15%: 44-22, 98s; ~10%: 87s, 76s, 65s; ~5%: Q8s; ~3%: 54s.
- **BB vs that UTG 2bb open: 3-bet 5.2% (to 12bb), call 32.6%, fold 62.2%** (p.72). Confidence: medium-low (grey levels close; bottom row distorted).
  - 3-bet: AA, KK, AKs; ~65%: AKo; ~60%: QJs; ~45%: QQ; ~35%: A2s; ~30%: AQs; 15-30%: K5s-K3s, KQo, 87s, 76s, 65s; 15-20%: QTs, JTs, T9s, 54s; ~20%: A5o.
  - Call: JJ-22, AQs-A3s, K2s+, Q2s+, J5s+, T6s+, 95s+, 85s+, 74s+, 63s+, 52s+, 42s+, 32s, AQo-A9o, KQo-KTo, QJo-QTo, JTo; ~55%: T9o; 30-40%: A8o, 98o, 87o; 25-30%: 76o, 65o (calls take the share of each hand not 3-bet).

**MTT 100bb with antes (Range Trainer Pro), for shape only.**
- **UTG open 14.54%** (p.293). High. Raise: 55+, A4s+, K9s+, QTs+, J9s+, T9s, AQo+; ~65%: KQo; ~55%: AJo; ~45%: 44, Q9s, T8s; ~40%: A3s; ~35%: 33; ~30%: 22, 87s; ~25%: K8s, 98s, 76s; ~15%: 65s; ~10%: 54s; ~5%: ATo.
- **BTN open 53.67%** (p.307; 60bb version 54.33%, almost identical, p.306). High. Raise: 22+, A2s+, K2s+, Q2s+, J3s+, T3s+, 95s+, 85s+, 74s+, 64s+, 53s+, A2o+, K5o+, Q8o+, J8o+, T8o+, 98o, 87o; ~60%: 97o; ~55%: J2s; ~35%: T7o. (Matches Acevedo's 9-max ante BN 60bb, HR115, almost hand for hand.)
- **BB vs an early open, SB folded: defend 39.73% (call 34.83, 3-bet 4.89)** (p.300). Medium. 3-bet: AA, KK, AKs; ~95%: KQs; ~90%: ATs; ~80%: AKo, QQ; ~50%: KJs, T9s, QJs, 65s; ~40%: AJs, A8s, A5s, A4s, QTs, 87s, 76s; ~30%: JJ, A7s, JTs; ~20%: TT, 54s; ~10%: AQs, A3s, AQo. Call: the rest of those hands plus 99-22, K2s+, Q2s+, J5s+, T4s+, 95s+, 85s+, 74s+, 63s+, 52s+, 42s+, 32s, AQo-A8o, KQo-KTo, QJo-QTo, JTo, T9o; ~80%: 76o; ~55%: 65o; ~40%: 54o; ~30%: 87o; ~20%: 98o. Fold A7o-A2o.
- **SB vs an early open: 16.44% (call 10.72, 3-bet 5.72)** (p.300). Totals only.
- **UTG facing an SB 3-bet: continue 10.05% of all hands (call 8.64, 4-bet 1.42)** (p.303). Medium. 4-bet: AA (almost always); ~55%: A3s; ~35%: A4s; ~30%: KK, AKs; ~25%: KJs, KTs; ~17%: AKo. Call: QQ-TT, 44-22, AQs-ATs, A5s, KQs, 76s, 65s, 54s; 45-70%: 99-55; ~50%: QJs, QTs, T9s; 30-40%: JTs, 87s. Fold: AQo, AJo, KQo, A9s-A6s, A2s.
- Text-only (MTT antes): UTG opens ~17.19% at 20bb, ~17.44% at 60bb (fewer A9o/ATo/KTo/KJo, more 87s/76s/65s/33/22 than at 20bb), 14.54% at 100bb (p.291-294); BTN 41% at 10bb (shove or limp), 44.54% at 20bb (p.304-305); BB vs an early open at 20bb plays 75.33%, flatting 67.73% (p.297-298).
- **Cash vs MTT button, 40bb, PokerSnowie** (p.318-324): no ante, no rake: BTN opens 41.28% (min-raise), BB continues 81%; 10% ante: 47.58% (half-pot open), BB continues 71.08%; no ante, 5% rake: 35.54% (pot-sized open), BB folds 74.42%. So ante +6 points, rake -6 points on the button at 40bb.

### 1.5 Mathematics of Poker (Chen & Ankenman): heads-up jam-or-fold, no ante

Setting: heads-up, SB (attacker) jams or folds, BB (defender) calls or folds, blinds 0.5/1, no ante, chip EV. Each cell is the stack in big blinds (counted before posting) **below which** the hand jams (attacker) or calls (defender); JAM / CALL = at every stack up to 50bb. Upper-right triangle = suited, lower-left = offsuit, diagonal = pairs. (p.134.) Transcribed from the page image; it reproduces the book's printed counts at 10bb exactly (attacker 774/1326 = 58.3%, defender 494 = 37.3%) and the defender count at 8bb (602), but gives 63.2% for the attacker at 8bb vs the book's 61.7%, so a few cells are off by a little. "?" = digit ambiguous. Confidence: high at 8bb and above, medium for single cells.

Attacker (SB jam), row = first card, column = second card:
```
     A     K     Q     J     T     9     8     7     6     5     4     3     2
A   JAM   JAM   JAM   JAM   JAM   JAM   JAM   JAM   JAM   JAM   JAM   JAM   47.5
K   JAM   JAM   JAM   JAM   JAM   JAM   JAM   49.2  36.2  32.2  26.4  19.9? 19.3
Q   JAM   JAM   JAM   JAM   JAM   JAM   JAM   30.2  29.4  24.4  16.3  13.5  12.7
J   JAM   JAM   JAM   JAM   JAM   JAM   49.8? 32.3  18.6  16.2  13.5  10.6  8.8
T   JAM   JAM   44.7  46    JAM   JAM   JAM   35.6  24.7  11.9  10.5  7.7   6.5
9   44.9  24.2  24.3? 29.2  31.9  JAM   JAM   36.1  26.8  14.4  6.9   4.9   3.7
8   42.6? 18.6  13    14.1  18.4  20.5? JAM   43.2  30.9  18.8  10.1  2.7   2.5
7   40.8  16.1  10.3  8.5   9.9   10.8  15.6  JAM   35.7  23.8  13.9  2.5   2.1
6   34.6? 15.3  9.8   6.5   5.7   5.2   7.1   11.2  JAM   29.3  16.3  *     2
5   36.9  14.4  8.9   6     4.1   3.5   3     2.6   2.4   JAM   23.5  **    2
4   34.5  13.1  8.3   5.4   3.8   2.7   2.3   2.1   2     2.1   JAM   ***   1.8
3   31.9  12.5  7.5   5     3.4   2.5   1.9   1.8   1.7   1.8   1.8?  JAM   1.7
2   29.2  11.6  7     4.6   3     2.2   1.8   1.6   1.5   1.5   1.4   1.4   JAM
```
\* 63s jams at ≤2.3 and at 5.1-7.1bb; \*\* 53s at ≤2.4 and 4.1-12.9bb; \*\*\* 43s at ≤2.2 and 4.8-10.0bb. Alternative readings: K3s 19.8, J8s 49.6, Q9o 24.8, A8o 42.5, 98o 20.6, A6o 34.8, 43o 1.6.

Defender (BB call):
```
     A     K     Q     J     T     9     8     7     6     5     4     3     2
A   CALL  CALL  CALL  CALL  CALL  47.3  40.7  35.6  30.9  30.1  25.6  24.7  23.2
K   CALL  CALL  CALL  44.9  31.9  24.2  17.8  15.3  14.4  13.3  12.2  11.4  10.8
Q   CALL  46    CALL  29.1  24.3  16.2  13    10.6  10    8.9   8.5   7.8   7.2
J   CALL  27.4  19.9  CALL  18.4  13.5  10.7  8.8   7.1   6.9   6.2   5.8   5.6
T   CALL  24.1  15.6  13.2  CALL  11.6  9.3   7.4   6.3   5.2   5.2   4.8   4.5
9   39.7  17.6? 11.8  9.9   8.5?  CALL  8.3   7     5.8   5     4.3   4.1   3.9
8   34.5  14.1  9.8   7.7   6.7   6.1   CALL  6.5   5.6   4.8   4.1   3.6   3.5
7   29.2  12.5  8     6.4   5.5   5     4.7   CALL  5.4   4.8   4.1   3.6   3.3
6   21.9  11.1  7.4   5.4   4.7   4.2   4.1   4     CALL  4.9   4.3   3.8   3.3
5   20.9? 10.3  6.8   5.1   4     3.7   3.6   3.6   3.7   42.6  4.6   4     3.6
4   18.6? 9.2   6.3   4.8   3.8   3.3   3.2   3.2   3.3   3.5   31.9  3.8   3.4
3   16.8  8.8   5.9   4.5   3.6   3.1   2.9   2.9   3     3.1   3     22.4  3.3
2   16?   8.3   5.6   4.2?  3.5   3     2.8   2.6?  2.7   2.8   2.7   2.6?  15.1
```
Alternative readings: K9o 17.5, T9o 8.6, A5o 20.8, A4o 19.6, A2o 15, J2o 4.3, 72o and 32o 2.5.

Share of hands played at each stack (derived from the tables): jam 77% at 3bb, 71% at 5bb, 63% at 8bb, 58% at 10bb, 53% at 12bb, 47% at 15bb, 40% at 20bb, 36% at 25bb, 33% at 30bb, 26% at 40bb, 21% at 50bb; call 90/61/45/37/33/29/22/17/15/12/9% at the same stacks. The book: jam-or-fold is near-optimal only up to about 10bb (12-13bb when the jammer would be out of position post-flop) and only the shorter stack matters (p.136-137). With antes or odd blinds, rescale so that 2/3 of the pre-deal pot = 1 unit.

### 1.6 No Limit Hold'em: Theory and Practice (Sklansky & Miller)

Citations are the text file's [[page N]] markers (printed page + 11).
- **Starting-hand chart, 9-10 handed, 100bb+** (p.95-98). Pre-solver heuristic with "usually raise / usually limp / usually fold" (~80/20). Early position: usually raise AA-QQ, AK; usually limp JJ-22, AQ, two suited cards J or higher, suited connectors JT-54, suited aces; usually fold suited one-gappers QT-53. Middle: also usually raise JJ, AQ and suited J+ cards; suited one-gappers become limps. Late: no fixed chart. Facing an open: 3-bet AA/KK; call AK, AQs, QQ-99; late position also calls all pairs and suited connectors down to 54s; tighten if the open is over 4bb. Facing a raise and a re-raise: move in with AA/KK only. Confidence: transcription high; **not a usable range source for the app** (it limps far too much by modern standards); kept for the stack-depth reasoning behind it.
- **Sklansky-Chubukov numbers** (p.155-158): stack, in small blinds at $1/$2-type blinds, below which moving in from the SB heads-up beats folding even if you had to show your hand: KK 954, AKo 332, 88 159, A9s 104, A8o 71, A3o 48, 22 48, K8s 40, JTs 36, K8o 30, Q5s 20, T8o 12, 87s 11. From the button, or three-handed, roughly halve them; with an ante divide by about 3 (p.158-161). Real opponents fold too much, so the practical threshold for weak hands is about 2x the number (p.162). Only these selected values are printed in the text.

## 2. Which gaps each table can fill, and how

Seat names: Acevedo's 9-max seats UTG, UTG+1, UTG+2, LJ, HJ, CO, BN map one-to-one onto the app's UTG, UTG1, MP, LJ, HJ, CO, BTN. His 6-max seats LJ, HJ, CO, BN are the last four 9-max seats (same number of players left to act).

### 2.0 The three corrections every borrowed chart needs

1. **Antes.** Acevedo's 9-max charts have a 12.5% ante, so the pot before any action is 2.625bb instead of 1.5bb (p.164). More dead money widens every range. Three independent measurements of the size of that effect:
   - App's 9-max 100bb cash opens (RangeConverter, 3bb, no ante) divided by Acevedo's 9-max 60bb ante opens, seat by seat: UTG 10.1/15.2 = 0.66, UTG1 11.4/16.5 = 0.69, MP 13.3/19.0 = 0.70, LJ 15.8/23.0 = 0.69, HJ 19.8/28.2 = 0.70, CO 25.6/36.9 = 0.69, BTN 40.5/54.4 = 0.74.
   - Acevedo's own 6-max cash 100bb opens vs his 9-max ante 60bb opens for the seat with the same number of players behind: LJ 17.1/23.0 = 0.74, HJ 21.4/28.2 = 0.76, CO 27.8/36.9 = 0.75, BN 43.4/54.4 = 0.80.
   - His BN 10bb open-shove example: 46% of hands with antes vs 33% without (p.164), ratio 0.72.
   So removing the ante shrinks open-raising ranges to about **0.70-0.75 of their combos** (0.80 on the button). Defence ranges shrink much more, because the ante charts also use 2x-2.3x opens: the BB defends 55% vs a 2x UTG open at 40bb (HR173) but 17% vs a 3bb UTG open in the 100bb cash chart already in the app. Never use the ante charts' defence *frequencies* for cash; use only which hands they put in each action (their shape).
2. **Rake.** Acevedo's cash charts assume online rake (5% capped at 0.6bb; HU 4.3% capped at 0.22bb). A live $1/$2 drop (typically 10% to a $5-$6 cap plus a promo drop) costs far more in small pots. The book's measured direction (HR28 vs HR29, HR30 vs HR31, p.167-171): rake raises the share of raises, cuts limps and flat calls, and folds more (BN limps 18.3% to 6.9%; BB calls 55% to 45%, folds 25% to 32%). Apply the same direction, more strongly, to live charts: fewer flats and limps, especially from the blinds; 3-bet pots are hit less because the cap is reached.
3. **Open size.** All Acevedo MTT charts use 2x-2.3x opens; his cash charts use 2.5x (SB 3x). Live $1/$2 opens are 3-8bb (pool average 7.7bb in SOURCES.md). Bigger opens let the defender fold more (MDF falls) and remove most set-mining and suited-connector calls (Section 3.4). A useful bridge for short stacks: measure the stack in *opens*, not big blinds. Facing a 2x open at D bb is like facing an open of size X with 50bb when D ≈ 2 × 50 / X: a 3bb open with 50bb plays like the 30-40bb charts, a 5bb open like the 20bb charts, a 7-8bb open like the 15bb charts (jam / call / fold, no small 3-bets). This ignores the ante difference, so tighten the jam and call ranges accordingly.

### 2.1 50bb 9-max cash (his $1/$2, $100 buy-in): can now be built, medium confidence

No book contains a 50bb cash chart or any 9-max cash chart. What exists: Acevedo's 9-max 40bb and 60bb charts (same seats, a full tree: open, defend vs every opener, opener vs 3-bet, 3-bettor vs 4-bet) that bracket 50bb, plus his depth tables (Tables 45-53). Together with the 9-max 100bb cash chart already in the app they are enough to build the 50bb chart, as follows.

**Opening ranges barely change between 50bb and 100bb; their contents do.** Acevedo's depth tables put UTG at 15.8% (40bb), 15.2% (60bb), 14.1% (80bb); LJ 23.6/23.0/22.5; CO 36.4/36.9/37.1; BN 50.9/54.4/55.6. Early seats are a point or so *wider* when shallower; the button is a few points tighter. The 6-max 40bb RangeConverter chart already in the review folder agrees (UTG 18.8% at 40bb vs Acevedo's 6-max LJ 17.1% at 100bb; BTN 42.1% vs 43.4%). What changes with depth is the make-up: at 40bb the solver opens fewer small pairs and suited gappers and more high-card hands (UTG at 40bb plays J9s and ATo every time and KJo half the time, while at 60bb it mixes in 55, 44, 76s and 87s instead; LJ opens 33+ at 60bb but 55+ at 40bb; CO 22+ at 60bb but 33+ at 40bb; compare HR138/139, HR126/127, HR118/119).

**Derived 50bb 9-max cash opening ranges** (not printed in any book; built here). Method: size = the app's 100bb cash chart (raw RangeConverter, before the app's live edits) times Acevedo's depth factor (average of his 40bb and 60bb frequency divided by his 80bb frequency); hand order = Acevedo's average 40/60bb raise frequency for that seat, ties broken by the 100bb cash chart. Use the app's live open size (3bb or more) and keep its existing live edits on top.

| Seat | 100bb cash % | Acevedo 40/60bb ante % | Depth factor | 50bb target % | 50bb opening range | Drops vs 100bb | Adds vs 100bb |
|---|---|---|---|---|---|---|---|
| UTG | 9.9 | 15.5 | x1.10 | 10.9 | 88+, A4s+, K9s+, QTs+, JTs, AQo+, KQo | K5s | - |
| UTG1 | 10.9 | 17.1 | x1.03 | 11.2 | 77+, A4s+, K9s+, QTs+, JTs, AQo+; ~50%: KQo | K5s, AJo | - |
| MP | 13.6 | 19.8 | x1.05 | 14.3 | 66+, A2s+, K8s+, Q9s+, JTs, T9s, AJo+, KQo | K5s, 76s, KJo | A2s, K8s, Q9s |
| LJ | 15.2 | 23.3 | x1.04 | 15.7 | 66+, A3s+, K7s+, Q9s+, J9s+, T9s, AJo+, KJo+ | K5s, 76s, ATo | (K7s for K6s) |
| HJ | 19.7 | 28.4 | x1.01 | 20.0 | 55+, A2s+, K5s+, Q9s+, J9s+, T8s+, 76s, ATo+, KJo+, QJo; ~50%: KTo | 54s, QTo | - |
| CO | 25.2 | 36.6 | x0.99 | 24.9 | 55+, A2s+, K4s+, Q6s+, J8s+, T8s+, 97s+, A9o+, KTo+, QTo+, JTo; ~50%: 87s | 44-33, 76s, 54s | - |
| BTN | 40.1 | 52.6 | x0.95 | 38.0 | 22+, A2s+, K2s+, Q3s+, J5s+, T6s+, 96s+, 86s+, 76s, 65s, 54s, A5o+, K9o+, Q9o+, J9o+, T9o | 75s, A4o, K8o, T8o | - |
| SB | 46.4 (raise only) | 80.8 / 85.0 VPIP with limps | - | ~46-48 raise-or-fold | keep the 100bb SB chart; with live rake, raise-or-fold beats Acevedo's limp-heavy ante solution | - | - |

(The "100bb cash %" column is my combo count of the raw chart file; it differs by 0.1-0.6 from the chart's printed totals because the app reads half-weight hands differently.)

**The rest of the 50bb tree (rules, not finished charts):**
- **Facing a 3-bet.** At 40bb every 4-bet is an all-in (p.297). Acevedo's 40bb opener-vs-3-bet charts (HR297-322) show the shape: the opener jams a value range plus a few blockers, flats in position with pairs, suited broadways and suited aces, and folds offsuit hands. Totals: about 9-10% jam and 45-50% call vs a blind 3-bet in position, about 18-26% jam and 19-31% call vs a later seat when out of position. At 60bb small 4-bets appear (HR323-336: 2-8% 4-bet IP, 16-19% OOP). For 50bb, use the 40bb charts' structure (4-bet = jam) with the cash opening ranges above as the starting range.
- **3-bettor facing a 4-bet (all-in at 40-50bb).** HR168-174, 196-202, 221-225, 239-241, 253-255, 264 give 40bb calling ranges: roughly half of the 3-betting range calls. At 60bb the 3-bettor jams 24-40% of its 3-bet range over a non-all-in 4-bet (HR176-182). Use the 40bb charts.
- **Facing an open.** Start from the app's 100bb "facing a raise" charts and move hands as stacks shorten: implied-odds calls (small pairs, suited connectors, suited one-gappers) fold or become 3-bets once the effective stack is under ~15-20 times the call (Sklansky/Miller, Section 3.4); at 50bb that means against any open of 3bb or more these calls lose most of their value, and against 5-8bb live opens they should fold. 3-bets become linear and jam-capable: Acevedo's 40bb BB charts use a non-all-in 3-bet that is mostly value (e.g. BB vs UTG 40bb: 3-bet 5.8%, HR173) and his 25bb charts add an all-in 3-bet with hands that hate folding to a jam (small pairs, A5o-A2o, KQo; HR159-165). With a 50bb stack facing a 7-8bb open, use the 15bb defence charts' structure (jam / call / fold; HR155-158 BB, HR183-186 SB, HR211-213 BN) per the open-multiple rule in 2.0, tightened for no ante.
- **Confidence.** Opening ranges: medium (the size comes from a cash solver; the 40-60bb shift is small and consistent across two sources). Defence and 3-bet trees: low-medium until checked in the app's simulator, because open size and the ante change the defence totals a lot.

### 2.2 200bb (and 100-200bb): cannot be built from the books directly; adjust the 100bb charts

No book chart is deeper than 100bb, and Acevedo's depth tables stop at 80bb. Note that the 8-max straddle chart in the review folder is 100 *straddles* deep: it plays like a 100bb game with a bigger blind, not like 200bb. What the books do give is the direction and size of the changes:
- **Opens.** Late seats widen as stacks deepen and early seats do not (BN 50.9% at 40bb, 54.4% at 60bb, 55.6% at 80bb; UTG 15.8/15.2/14.1). Extrapolated to 200bb: BTN and CO a few points wider than at 100bb, UTG to LJ unchanged or 1 point tighter. Swap composition toward implied-odds hands: add small pairs, suited connectors and one-gappers and suited Kx/Qx; drop the weakest offsuit broadways and offsuit aces from early seats (Acevedo p.335-356; Sklansky/Miller: deep hands are valued by how they win big pots, T9s over many offsuit big cards).
- **Sizes.** 3-bets grow with depth (Table 43: 7bb IP / 8bb OOP at 36-45bb, 8.5 / 10 at 100bb+ vs 2.5x); keep growing to roughly 4x the open IP and 5x OOP at 200bb. 4-bets are non-all-in and smaller relative to stacks; Sklansky/Miller's 88 example: a small open is best at 200bb because a 3-bet to 12bb still leaves ~190bb to play.
- **Facing opens.** Set-mining and suited connectors become profitable calls (stack-to-call of 20 or more; at 200bb vs a 3bb open it is ~65x). More flatting in position, especially the button; 3-bets become more polarized (Acevedo p.211-212: with a flatting range, 3-bet polar). The blinds still 3-bet or fold more than they flat out of position, and live rake makes that stronger.
- **Facing 3-bets and 4-bets.** More in-position calls and fewer 4-bet bluffs; the 5-bet all-in range narrows (at 100bb the getting-in range is about TT+ and AK, p.207; at 200bb plan on QQ+/AK at most, with AK and QQ often just calling a 4-bet). Sklansky/Miller: with QQ facing a tough player's 4-bet 300bb deep, don't shove.
- **Confidence.** Direction: high. Exact ranges: none in the books; build them by editing the 100bb charts and test them in the simulator.

### 2.3 3-handed (and 4-6 handed): usable stand-ins exist

- **100bb, 3-handed.** In a 6-max hand folded to the button, the three players left (BN, SB, BB) are in the 3-handed spot except for card removal from the folded hands. So Acevedo's 6-max button and blind charts are the 3-handed tree: BN open HR35 (43.4%), BN vs blind 3-bets HR36-37, SB open/limp HR32, SB follow-ups HR33-34, SB vs BN open HR74-75, BB vs BN HR82-83, BB vs SB HR84-87. Bunching adjustment from Table 24 (open-shove ranges at 10-15bb, 3-max vs 6-max): button +1.0 to +1.5 points, small blind +2.4 to +2.8 points. So widen the button to about 44-45% and the SB by 2-3 points at 3-handed. The app's PokerCoaching 4-max chart (BTN, SB, BB after one fold) is a second, closer stand-in for the same spots; where they disagree, prefer the 4-max chart's sizes (they match: 2.5bb opens, 3bb SB, 8.5/10bb 3-bets).
- **Heads-up 100bb.** HR28-31 (BN open/limp and BB defence vs 2.5x, with and without rake).
- **50bb, 3-handed.** Use Acevedo's 40/60bb BN, SB and BB charts (BN open HR114/115; SB HR103-108; BB vs SB HR143-146, 151-154; BB vs BN HR167/175; SB vs BN HR195/203; BN vs blind 3-bets HR297-298, 323-324) with the ante correction (open ranges about x0.75-0.80, defences tighter) and the same bunching widening.
- **4-6 handed.** Acevedo's 6-max cash charts (Section 1.1) are a second source for the app's 6-max 100bb RangeConverter charts; for 6-max 40-60bb use the last six seats of his 9-max ante charts with the ante correction, cross-checked against the RangeConverter 6-max 40bb totals.
- **Rake.** All of these assume online rake; tighten SB completes/limps and blind flats for live rake.

### 2.4 Straddled games at 25-50 straddles deep

With a UTG straddle the dead money is SB 0.25 + BB 0.5 + straddle 1 = 1.75 straddles, between a no-ante game (1.5) and the 12.5%-ante MTT (2.625), about 22% of the way toward the ante game. Use Acevedo's 25bb and 40bb charts for structure (counting depth in straddles), shrink their open ranges about 0.75-0.8x, and treat the straddler like the BB (last to act preflop). Confidence: low-medium; no book covers straddles (Sklansky/Miller's nearest advice is to add dead money to your raise size).

### 2.5 How the other books fit

- **Sklansky & Miller, NLHE Theory and Practice**: no solver charts. Its 9-10 handed 100bb+ "usually raise / usually limp / usually fold" chart (p.95-98 of the text file, printed p.84-87) is a limp-heavy pre-solver live heuristic; do not use it as a range source. Its value is the stack-depth rules in Section 3.
- **GTO Poker Simplified**: a second 100bb cash source (GTO Wizard UTG open and BB defence, probably 6-max; Section 1.4) and MTT-with-ante shape charts at 100bb. Its PokerSnowie comparison (p.318-324) gives a direct measure of the ante and rake corrections at 40bb on the button: +6 points for a 10% ante, -6 points for 5% rake, which agrees with the x0.75-0.80 button factor in 2.0.
- **Mathematics of Poker**: no full-table preflop charts; its heads-up jam-or-fold tables (Section 1.5) are the no-ante short-stack reference, usable for heads-up and, with Sklansky/Miller's "halve it" rule, roughly for blind-vs-blind at 3-handed.

## 3. Key theoretical rules, with citations

Book keys: **MPT** = Acevedo, Modern Poker Theory (PDF page = [[page N]]); **MoP** = Chen & Ankenman, Mathematics of Poker ([[page N]] = printed page); **NLTP** = Sklansky & Miller, NLHE Theory and Practice ([[page N]] = printed page + 11); **GPS** = GTO Poker Simplified (PDF page). Most of MPT's and GPS's post-flop solver data comes from MTT spots (12.5% ante, 20-40bb, single-raised-pot SPR about 3-6). A 100bb cash single-raised pot has SPR about 15-18 (2.5bb open, BB calls: 5.5bb pot, 97.5bb behind), and a live $1/$2 pot with a $10 open and one caller is about SPR 9 at 100bb, 4.5 at 50bb. The pure math (alpha, MDF, toy games, geometric sizing, river models) carries over to cash unchanged; the flop and turn frequencies are directional only.

### 3.1 Bluff-to-value ratios and defence frequencies

With bet b into pot p (s = b/p):
- **Alpha** (how often a zero-equity bluff must work; also the caller's folding share at equilibrium) = s/(1+s) (MoP p.112; MPT p.110).
- **MDF** (share of the range that must continue, counting hands that beat a bluff) = 1/(1+s) = p/(p+b) (MoP p.112, 119; MPT p.111).
- **Bluffs as a share of a polarized betting range** = s/(1+2s) = the caller's pot odds (MPT p.103-104; GPS p.53). Equivalently the bluff:value *ratio* is alpha.

| Bet (x pot) | Caller's pot odds = bluff share of bets | Value share | Bluff:value ratio (alpha) | MDF |
|---|---|---|---|---|
| 1/4 | 17% | 83% | 0.20 | 80% |
| 1/3 | 20% | 80% | 0.25 | 75% |
| 1/2 | 25% | 75% | 0.33 | 67% |
| 2/3 | 28.6% | 71.4% | 0.40 | 60% |
| 3/4 | 30% | 70% | 0.43 | 57% |
| 1 (pot) | 33% | 67% | 0.50 | 50% |
| 1.5 | 37.5% | 62.5% | 0.60 | 40% |
| 2 | 40% | 60% | 0.67 | 33% |
| 3 | 43% | 57% | 0.75 | 25% |

(MPT Table 14 p.137, GPS p.53 and MoP's formulas give identical numbers; MPT's table runs from 0.1x to 100x.)

Rules for the app:
- **MDF is a river tool.** On the flop and turn a bluff keeps equity and checking back is not worth zero, so the defender need not defend anywhere near MDF (MPT p.603-604). Example: BB vs a 1/3-pot c-bet on A♥Q♦3♠ (UTG opener) defends 42%, not 75%, because 70% of its range is trash (MPT p.726-737). Rule: if calling and raising are both -EV, fold, whatever MDF says.
- **Bluff with your worst hands** (MoP p.120; Oliehoek's toy-game equilibria also bluff only the bottom cards, p.41), and choose bluffs that block the opponent's calling hands (MoP p.271; GPS p.127-131: bluff missed straight draws rather than missed flush draws, which block his give-ups).
- **Value-bet half the hands that will call you** when you cannot be raised (MoP p.119); when checked to, value-bet everything the opponent would have bet plus half his check-calls (MoP p.199). A value bet must beat more than half the hands that call (GPS p.54).
- **Raise thresholds on the river**: raise about 41% of the hands the opponent bets if he cannot fold, about 35% if he can (MoP p.223-224).
- **Overcalling.** When someone has already called, a second caller needs roughly twice the bluff frequency to overcall a bluff-catcher; essentially never overcall with a pure bluff-catcher (MoP p.357-358). Into a dry side pot (third player all-in) bluffs should almost vanish (MoP p.354-357).
- **Multiway steals.** Each of n players behind must fold alpha^(1/n) for an any-two-cards steal to break even; e.g. a 2.5bb BN open into 1.5bb (alpha 62.5%) needs each blind to fold 79%; real folds of 69% and 87% give 60% combined, so ATC is not profitable (MPT p.118-121). Expect to face a 3-bet about 7% per player behind: ~44% from UTG at a full table, which makes a weak UTG open like Q7s lose about 26bb/100 (MPT p.166-167).
- **Exploits** (MPT p.122-134): the maximally exploitative play earns more but can be counter-exploited for far more (e.g. +24.6 vs -62.4bb/100). Prefer small, minimally exploitative shifts (bluff 45% instead of 50% when he calls slightly too much) unless the read is strong. Blend toward exploitation in proportion to confidence in the read (Oliehoek p.84 uses 85/15).

### 3.2 Bet sizing

- **Clairvoyant / perfectly polar bettor: bet as big as possible.** His share of the pot rises with the bet size: 54.6% at 0.1x, 66.7% at 0.5x, 75% at pot, 83.5% at 2x, 95.4% at 10x (MPT Table 10 p.113; MoP p.147). Strong-range exception: if value hands are at least (1+s)/(1+2s) of the betting range (2/3 for a pot bet), bet everything and the caller should fold everything (MoP p.148).
- **Range shape decides size** (MPT p.616-619 Tables 92-93; GPS p.49, 74-91): linear/merged range or range advantage = bet small and often; polar range with a nut advantage = bet big or overbet and check the middle; condensed (middling) range = check and bluff-catch; capped range = play passively and small. With two streets left even a slight polarization disadvantage means checking.
- **Two sizes are enough.** Dropping the less-used size costs about 0.2% of the pot (MPT Table 91 p.611); four flop sizes vs 1/3 only cost 0.145% of the pot (Table 95 p.620). Optimal single-street size by SPR (MPT Table 90 p.611): SPR ≤ 1 jam; 1-2 split pot and all-in; 3: 75% and 125%; 5-10: 75% and 150%. MoP's AKQ results: in position about 0.54 pot when checked to; out of position a small 0.25-pot "preemptive" lead (MoP p.150-168).
- **Geometric sizing** gets stacks in evenly: per-street bet = ((1+2·SPR)^(1/streets) - 1)/2 pots (MoP p.235-237; MPT p.613-616). Values: 3 streets: SPR 2 = 0.36 pot, 4 = 0.54, 6 = 0.68, 8 = 0.79, 10 = 0.88, 13 = 1.0, 20 = 1.22; 2 streets: SPR 1 = 0.37, 2 = 0.62, 4 = 1.0, 6 = 1.30. Deep stacks and trap risk cap real sizes below geometric (MPT p.615).
- **Flop size by texture**: static boards: the 3-street geometric size within 1/3 to pot, never overbet static boards; drawy boards about 1.5x that; very wet/monotone: 2-street size with a narrower range (MoP p.268-269). NLTP: bet smaller on dry paired boards (A-K-K), bigger on wet ones (J-9-7 two-tone) (p.194-195); turn bets a smaller fraction of the pot than flop bets (p.194). Value target vs bluff target: bet the largest size your weakest value target calls; bluff the smallest size that folds the best hand you need to fold (GPS p.75).
- **Bluff size**: smallest that works (NLTP p.53-54), and for turn bluffs leave a credible river bet of at least ~2/3 pot; fold rates follow an S-curve between 0.5x and 1.5x pot (NLTP p.59-62).
- **River bet sizes with traps** (MPT Table 160 p.795): the optimal polar bet falls as the opponent's share of trapping hands rises; e.g. at SPR 4: 117% with 10% traps, 32% with 20%, check with 40%. 10-20% traps are enough to stop thin value and heavy bluffing; a river check-raise is mainly a deterrent (MPT p.792-796). Minimum bet that folds all bluff-catchers when you have more nuts than air: B = EQ/(1-2EQ) of pot (Table 157 p.789: 12.5% if his equity is 10%, 50% at 25%, 200% at 40%).
- **Preflop sizes**: open about 2x from early seats rising to about 3x on the button, one size per seat regardless of hand (MoP p.262); earlier position = smaller open, wider range = bigger open, out of position = bigger (MPT p.176-177). Min-raise when players behind can rejam (under ~25bb); 2.3-2.5x at 30bb+; at 100bb+ 2.3-2.5x (MPT p.295-296). Never raise more than ~25% of your stack preflop: move in instead (NLTP p.162); never invest over 1/3 of the stack with trash in a 3-bet (MPT p.297). Over limpers add at least 1bb per limper (NLTP p.97); with antes, add the dead money (NLTP p.187; MoP p.262). Middle-sized raises with big hands (e.g. 8bb with KK at 80bb over two limpers) give sets the right price while revealing strength: avoid (NLTP p.188-189).

### 3.3 Position and equity realization

- **Value of position is about 5-10% of the pot** in solver tests (MPT Tables 105-108 p.651-655: the same range realizes 110% of its equity in position vs 90% out of position; the BN's A76r range drops from EV 75 to 68, its 654r range from 48 to 38, when moved out of position). MoP's one-street toy games give ~4-6% of the pot (p.213-220); OOP realizing ~45% of the pot with an equal range (MoP p.86); Oliehoek's toy game ~3% (p.41-42).
- **Equity realization** EqR = EV/(equity × pot); call only if EqR × equity × pot > cost, i.e. minimum EqR = pot odds / equity (MPT p.65-75). Suited hands realize about 16% more than offsuit; medium-strength and unconnected offsuit hands realize worst; position and range advantage raise EqR. Example: 95o in the BB vs a UTG 2bb open has 29.5% equity, needs 61% EqR, realizes 58%: fold.
- **Hand type vs position** (NLTP p.75): small pairs lose least out of position (they know at once); moderate offsuit hands (KJo, ATo) suffer most; calling an early raise directly to its left with them is "terrible".
- **Preflop**: tight from the front, widening toward the button, because of the players behind (MoP p.260-261; MPT p.164-167). The preflop aggressor's stronger range can c-bet very often; with a range advantage, bet the whole range (MoP p.266; GPS p.113).

### 3.4 SPR, commitment and stack depth

- **SPR bands**: under 5 low (top pair and overpairs are good enough, little fold equity or implied odds), 6-11 medium (top pair demoted, speculative hands gain), 11+ high (value comes from nutted hands; one pair struggles in big pots) (MPT p.77; GPS p.205 uses 10+ / 5-10 / under 5; SPR 1 = money goes in on the flop). What counts as a "nutted" hand depends on SPR: shallow, two pair; at 200bb maybe only straights and better (GPS p.105).
- **Typical SPRs** (MPT Table 8 p.76, MTT 12.5% ante): 100bb: single-raised pot 14.7, 3-bet pot 4.9, 4-bet pot 1.9; 200bb: 29.8 / 10.3 / 3.5; 65bb: 9.4 / 3.1 / 1.2; 45bb: 6.4 / 2.2; 30bb: 4.5 / 1.4; 20bb: 3.2 / 1.2. Cash pots without antes are a little smaller, so SPRs are a little higher.
- **Plan the hand backwards** (NLTP p.31-34, 88-89): size preflop and flop bets so the last big bet comes when the pot is about twice the remaining stack; a bigger preflop raise sets up stacking AK with a set. Calling most of your stack = calling all of it (NLTP p.149). Don't make a raise that leaves you unsure facing an all-in: move in or raise small enough to fold (NLTP p.92-93). MoP: jam instead of a small raise when the stack is under about 6x the pre-raise pot (early) or 7x (near the button) (p.263-265).
- **Implied odds** (NLTP p.35-38, 89): a set comes about 1 time in 9; set-mining needs roughly the effective stack ≥ 20x the call to be clearly profitable and is hopeless under 10x, less when the opponent's range or payoff is uncertain. App rule: stack ÷ call < 10 fold small pairs; ≥ 20 call; in between depends on the opponent paying off. Don't assume the whole stack gets paid; subtract what you lose when your made hand is second best (MoP p.54). Implied odds are larger against loose, wild players and smaller against weak-tight and tough ones (NLTP p.190). Reverse implied odds: modest made hands that rarely improve facing bets into several players: usually fold (NLTP p.205-206).
- **How ranges change with depth, preflop** (MPT Tables 45-53, Section 1.3; GPS p.286-294; NLTP p.95-101, 144-146):
  - Late seats widen as stacks deepen; early seats peak at 25-30bb and then flatten or tighten (UTG 16.8% at 25bb, 15.2% at 60bb, 14.1% at 80bb; GPS: UTG 17.44% at 60bb vs 14.54% at 100bb). Medium stacks of 30-60bb have the widest ranges (GPS p.288).
  - Shallow: high cards and blockers; deep: small pairs, suited connectors, suited gappers, hands that make the nuts; muck ATo/KJo early at 100bb (GPS p.286-287). Shallow ranges 4-bet-jam; deep ranges flat 3-bets in position and 4-bet small (MPT p.297, 330).
  - Short stacks (10-50bb) play tight, high-card, high-percentage hands and raise rather than limp: "AA-77, AK, AQ only, at about 20bb, will beat almost any game" (NLTP p.91, 144-146). If a raise is 20%+ of your stack, raise all your strong hands and rarely anything else (NLTP p.80-81).
  - 88 three off the button: limp at ~70bb, small raise at ~200bb, raise or jam at ~10bb (NLTP p.99-101). J9s at 60bb on the button: limp rather than raise to 3bb (raise cuts implied odds about 3x) (NLTP p.203).
  - Deep: position matters more, nutted hands narrow, overbets become necessary to get stacks in, very little 4-betting (GPS p.105, 222, 256, 287, 299, 303). Deeper stacks need stronger hands to check-raise the flop; good draws gain (MPT p.736). Deeper stacks favour the in-position player (MPT p.655).
- **3-bet sizes by depth** (MPT Table 43 p.296, vs 2-2.5x opens): <28bb all-in; 28-35bb IP 6bb, blinds all-in or 7bb; 36-45bb 7 / 8 / 8; 46-65bb 7.5 / 9 / 9; 66-99bb 8 / 9.5 / 9.5; 100bb+ 8.5 / 10 / 10 (IP / SB / BB). Squeezes (Table 44): 100bb+ 10 / 13.5 / 13.5. Cash 6-max 100bb (MPT p.180-181): 3-bet 8.5bb IP, 10bb OOP, 4-bet 23bb, 5-bet all-in. At 200bb extrapolate upward (about 4x the open IP, 5x OOP).
- **Getting in preflop** (MPT p.207): vs a 5-bet at 100bb the calling range is about TT+ and AK. Cold 4-bet about 3% of hands vs tight ranges and 6% vs wide ones, never cold-call (MPT p.208-209).

### 3.5 Preflop construction rules

- Open ranges are linear; 3-bet ranges are polar when you have a flatting range (mostly the BN and in position) and linear when you play 3-bet-or-fold (HJ, CO, SB) (MPT p.211-212; GPS p.82-87). With a jam option, the jam range is "condensed" (hands too good to raise-fold, not good enough to raise-call: Axs, Q9s, 87s, small pairs) and the non-all-in raise is polar (blockers to fold + premiums) (MPT p.175-176).
- Threshold hands are the ones played at mixed frequencies; widen exploitatively by first playing those 100%, then the next-closest hands (e.g. A9o 25% → 100%, then A8o, A7o), not random hands (MPT p.177-179). If you open off-range exploitatively, over-fold to 3-bets (p.178).
- The players who matter most for marginal opens are the BN, SB and BB (MPT p.178).
- Facing 3-bets: suited broadways, suited connectors and pairs call; offsuit broadways and weak Ax fold (MPT p.208). Against smaller 3-bets defend more. 4-bet polarized vs players who fold to 4-bets (bluff with A5s-type blockers), linear vs players who call 4-bets wide (MPT p.208).
- Rake: higher rake = tighter, more raise-or-fold, fewer limps and flats; preflop folds and 3-bet pots are less affected (MPT p.167-171; GPS p.318-324: no-flop-no-drop rewards bigger opens and more 3-betting).
- Limping: solvers use it mainly in blind vs blind without rake; live, a non-SB open-limper is usually weak. Isolate weak-passive limpers wide; sticky ones with hands that make good top pairs; aggressive ones only with strong hands; over-limp trappy ones with suited/connected hands (MPT p.173-175). NLTP: against a loose limper with 100bb+, play wide from the button/CO; at $1-2 with $300 stacks raise JTo to $8-10 over a limper at times (p.133-137); isolation raises are weak except to isolate a bad player with a deep stack (p.81-82).

### 3.6 Post-flop rules worth encoding

- **C-bet frequency and size by board** (MPT p.656-682, BB vs UTG/BN single-raised pots at 20-40bb; GPS ch.4, 8): IP c-bets ~85% overall; more and smaller on paired, trips, ace-high and king-high boards (paired rainbow: min-bet ~69%, 1/3 ~15%); bigger and less often on low connected boards (6xx/7xx/8xx checked 31-38%); monotone: c-bet often but small. On boards where the defender has the nut advantage (e.g. 6-5-4), check more or bet smaller even with equity parity. When unsure, 1/3 pot. Ask "what if I'm raised?": hands that hate a raise on raise-prone boards should check. Never bet-fold high-equity hands.
- **Check-raises**: flop check-raise ranges are polar; value with hands that unblock villain's continues, bluffs with hands that block them; use backdoor-heavy hands as bluffs, not zero-equity air or medium made hands (MPT p.730-737; GPS p.226-229). Big check-raise vs small c-bets, small vs big ones.
- **Donk bets**: the BB leads only on low connected boards where the opener's range is weak (6xx/7xx with straights: 654r, 765r ~60% at 1/4 pot); on most flops check 100% (MPT p.632-651).
- **Turn**: after a called flop bet the defender has dropped junk, so turn bets become polar and bigger (GPS p.236-237). After a flop check-back, the out-of-position player takes the lead (probes 58% on 9-8-4 after x/x) (MPT p.750-755; GPS p.250-255). Overbets need a polar range and a nut advantage; not at SPR 2-3 (just bet-bet-shove); more on the river than the turn (GPS p.259-274).
- **River**: polar vs bluff-catcher: jam nuts plus alpha bluffs; caller defends 1-alpha; position irrelevant (MPT p.783-785). Linear ranges: value at the top, checks in the middle, bluffs at the bottom (MPT p.796-799). Blockers: call more when you block his value, less when you block his bluffs (MPT p.807-810). Small blocking bets of 1/10-1/6 pot with medium hands when the obvious draw arrives (MoP p.271). A marked made hand facing a draw that hits needs to call only about 1/7, not 6/7, because the draw paid for the turn (MoP p.244-245).
- **Multiway**: no stable equilibrium; bluff far less, lead monsters, fold more (even top pair), bet smaller, value blockers over raw strength (GPS p.332-346; MPT p.134-136, 681-682). Loose-passive tables are "implicit collusion" where loose limps are only mild mistakes (MoP p.350).
- **NLTP rules of thumb**: big pots for big hands; bet more than a draw can call, but don't blow worse hands out; with a mediocre made hand, bet enough that a raise almost certainly means you're beaten; turn bets after the preflop raiser is called often become checks in no-limit; value-bet top pair/overpairs three streets vs loose players (pot, 2/3, 1/2) and bluff them less (p.29-30, 49-50, 134-136, 191-196, 201-202).

### 3.7 Exploits for live low-stakes pools (with the books' numbers)

- Calling stations: value-bet more hands and bigger; split close decisions toward big value bets and give up bluffs. Nits: bet small for value, big as bluffs (GPS p.13, 46-47).
- Over-bluffers: always call bluff-catchers; under-bluffers: always fold them (GPS p.66). Recreational players check the river too much and don't bet thin: their river bets are strong; their river checks are not weak enough to bluff often (GPS p.190-191; MPT p.807-810).
- Players who raise every strong hand on the flop are capped after flat-calling: overbet them on brick turns and rivers; "betting stations": don't lead into them, raise value only on the river (GPS p.91, 284-285).
- Mindless c-bettors (2/3 pot 100%): check-raise much more (BB x/r 47% vs <5% in GTO) (GPS p.354-355). Auto-stabbers: check more out of position (MPT p.699-717).
- Population over-folds to small bets: a single 1/3 c-bet size works well (MPT p.620-622); but pool exploits don't transfer between stakes (GPS p.30-31).
- Short stacks have two structural edges: deep players play loosely against each other, and they bet each other off hands in side pots (NLTP p.144-145). Big stacks don't pay off more just because they have more chips (NLTP p.204).
- Before treating someone as a "live one", see at least one big mistake for a large bet (NLTP p.137).

### 3.8 Short stacks

- Heads-up jam-or-fold without antes: MoP tables (Section 1.5). At 10bb jam 58.3% and call 37.3%. Near-optimal up to ~10bb (12-13bb when the jammer would be out of position) (MoP p.134-137). Ace blockers (ATs, A5s) are the first extra jams when the caller only calls with AA (MoP p.129-131).
- Sklansky-Chubukov numbers and the "about 2x S-C in practice" rule (Section 1.6; NLTP p.155-162). Best shoving hands have one high card and play badly post-flop (A4o, Q7o, K4o); playable hands in position limp or raise small instead (NLTP p.161-163).
- Calling all-ins (NLTP p.149-151): at 2-to-1 call wider than the raiser's range; at 3-to-2 call with at least his worst hand plus one notch; at 6-to-5 call only with hands better than his worst.
- Fold-equity jam EV = fold% × pot + call% × (equity × final pot - stake); risking 4 pots to win 1 needs to be called less than 1/5 of the time; any two cards have about 22-25% vs JJ+/AK (MoP p.86-88).
- 9-max ante push charts by seat (Section 1.3, HR88-95) and Table 25 maximum open-shove depth (SB 25bb, BN 20bb, CO/HJ/LJ 15bb, UTG+2/UTG+1/UTG 12bb, with antes; MPT p.175). Bunching (Table 24): the earlier players folded, the tighter the late seats must push (SB 4.9 points, BN 2.2, CO 1.7, HJ 0.9, LJ 0.3 tighter at 9-max than a calculator that ignores it); a 3-handed table pushes wider than the same seats after six folds.

## 4. What's still missing

**Charts no book contains** (all must be derived, as in Section 2, and then checked in the app's simulator):
- 9-max cash at 50bb, 150-200bb, or any depth other than 100bb (the books' 9-max charts all have antes; the only cash charts are 6-max and heads-up at 100bb).
- 3-handed charts of any kind (only stand-ins: Acevedo's 6-max button/blind charts, the 4-max chart in the app, heads-up HR28-31, MoP's heads-up jam-or-fold).
- Straddled games at any depth.
- Live-rake solutions (10% to a $5-6 cap plus promo drop) and live open sizes (4-8bb); every solver chart here uses 2-2.5x opens and online rake or none.
- Facing limpers: iso-raise and over-limp ranges (Acevedo deliberately left out limping from the CO and earlier, p.331; Sklansky/Miller give only heuristics). The app's LIMP1/LIMP2 charts remain its own.
- Multiway preflop (squeeze and overcall ranges beyond Acevedo's HR53 cold 4-bet sketch and Table 44 sizes).
- No-ante short-stack push/fold for full tables (Acevedo's HR88-95 have antes; MoP's tables are heads-up only).

**Parts of the books not transcribed or only summarized:**
- Acevedo's bar diagrams (Diagrams 7-15: average responses to 3-bets and opens) and Table 26 (HJ equities vs 3-bet ranges); per-spot summary Tables 56-79 (each defender's frequencies vs each opener) were not transcribed one by one, because the charts themselves are in Section 1.3 with their printed totals.
- Acevedo's illustrative ranges in Part 1 (Hand Ranges 1-25: "typical 7% range", "reasonable hijack range", examples of capped/uncapped ranges) and the two exploit examples HR54-55 (a fishy SB range) are teaching examples, not strategy charts, and were skipped.
- GTO Poker Simplified's 10/20/60bb opening and defending charts and most post-flop grids were described from the text only.
- Mixed frequencies throughout are pixel-measured: each hand's percentage is good to about ±5-10 points, and a mix under ~12% is dropped (that rounding moves an action's total by 0.2 points at the median, 1.7 at worst). Where two charts look alike, the printed totals (Book vs Measured lines) are the tie-breaker.

**Book errors found while checking totals** (measured values are used): HR26 call figure (54.3 should be ~64), HR196, HR213, HR235 and HR264 print totals copied from a neighbouring chart; Table 51's 10bb VPIP and some 60-80bb VPIP cells don't match their own raise columns; Acevedo's 10bb open-shove figures in the text (p.175) don't match his HRC push charts or Table 24.

**Suggested next steps for the app:**
1. Build the 50bb 9-max opening charts from the table in 2.1 and run them through the simulator against the existing 100bb charts; then derive the 50bb facing-open and facing-3-bet charts with the open-multiple rule (2.0, point 3) and the 40bb charts' shapes.
2. For 3-handed play, load Acevedo's 6-max BN/SB/BB charts (HR32-37, 74-75, 82-87) as a second source next to the 4-max chart, widened slightly for bunching.
3. For 200bb, edit the 100bb charts with the rules in 2.2 rather than inventing a chart, and flag them as derived in the UI.
