# Live low-stakes NLHE: what your books say, and how the trainer compares

Written 2026-12-22 for the poker trainer. Read-only review: nothing in the app was changed.

## How to read this

**Sources and short names**

| Short name | Book | File | Page note |
|---|---|---|---|
| Course | Ed Miller, *The Course* (2015). Primary source: written for live $1/$2 to $5/$10 | The_Course.txt | printed page = marker + 2 |
| NLTP | Sklansky & Miller, *No Limit Hold'em: Theory and Practice* | No_Limit_Holdem_Theory_and_Practice.txt | printed = marker − 11 |
| HCC | Owen Gaines, *Hole Card Confessions* (2010; mostly online, many live $1/$2 hands) | 28_en.txt | printed = marker − 11 |
| Excelling | Jonathan Little (ed.), *Excelling at No-Limit Hold'em*. Used: Ed Miller's "Seven Simple Steps to Moving Up" (live cash) and Zachary Elwood's tells chapter | excelling_nlhe.txt | |
| SSH | Miller, Sklansky & Malmuth, *Small Stakes Hold'em* (limit; only ideas that carry over) | small-stakes-holdem.txt | |
| Hilger | Matthew Hilger, *Internet Texas Hold'em* (limit) | 14_en.txt | |
| Yao | King Yao, *Hold'em Brain* (limit) | 12_en.txt | |
| ToP | David Sklansky, *The Theory of Poker* | 23_en.txt | printed ≈ marker + 12 |
| HPFAP | Sklansky & Malmuth, *Hold'em Poker for Advanced Players* (limit; used only for straddles) | 11_en.txt | |
| MPT | Acevedo, *Modern Poker Theory* (used only for 4-bet sizes by stack depth) | modern-poker-theory-acevedo-michael.txt | |

**Page numbers** are the `[[page N]]` markers in the text files, so you can search for them directly. ToP markers can be one page off from where a sentence starts; those are given as ranges.

**Two cautions about independence.** Ed Miller wrote or co-wrote Course, NLTP, SSH and the Excelling chapter, so "four books agree" is sometimes one author agreeing with himself; where that matters it says so. SSH, Hilger and Yao are limit books: their ideas are used only where they carry over, and each such row says how.

**Agreement** after each rule:
- **Firm (n books)**: stated plainly, and every book that covers it says the same.
- **Firm (1 book)**: stated plainly, and only one book covers it.
- **Hedged**: the author says "usually", "against most players", or gives it as a starting default.
- **Split**: the books disagree. Both sides are given.

Quotes are a few words long; everything else is paraphrased.

**The Course's levels.** Miller teaches in order: 1-2 skills (tight preflop, don't pay off big bets, value bet), then 2-5 skills (barreling, board texture, live reads), then 5-10 skills (exploiting aggression, playing deep). Rules from the later levels are tagged **(2-5 skill)** or **(5-10 skill)**: he expects you to add them once the 1-2 skills are automatic. His 1-2 examples use $200–$300 stacks (100–150bb), so his preflop lists are for 100bb+. Section 4 covers 50bb.

---

## 1. Rules by topic

### 1.1 Opening the pot (nobody has limped or raised)

| # | Rule | Source | Agreement |
|---|---|---|---|
| P1 | You'll play the hand and nobody has raised, so raise. Don't open-limp. | Course [[50]]–[[52]] ("Raise every hand you play pre-flop"), [[55]], [[154]] (raising sets up your turn bets); HCC [[84]] ("The normal recommendation is to raise"); Yao [[163]]–[[164]] (at six players or fewer, a playable hand is a raising hand) | **Split.** NLTP's full-ring chart limps most non-premium hands at 100bb [[96]], and says limping 88 at 70bb is "clearly better" than a 4bb raise when big pairs behind will re-raise [[99]]–[[100]]; limping the button is "frequently correct" (J9s at 60bb) [[202]]–[[203]]. HCC open-limps 33 under the gun at a loose-passive live $1/$2 [[85]]. |
| P2 | Open to about 3.5–5bb ($7–$10 at $1/$2). A raise over 3bb counts as "big" when you're in the blinds. | Course [[80]] ($7), [[132]] ($10 is "a common opening raise size"), [[67]] (the 3bb line); HCC [[49]] (live $7 opens) | **Hedged.** NLTP: vary it: smaller in early seats and against players who call too much after the flop, bigger in late seats and against players who fold too much; don't just copy the "table standard" [[87]], [[90]], [[93]]. HCC: size to what a weak player will call [[116]]. |
| P3 | A raise of 20% of your stack or more, so raise only strong hands (and raise all of them). At 2% of your stack you can raise weaker hands too. A 4bb open is 8% of a 50bb stack. | NLTP [[80]]–[[81]] | Firm (1 book) |
| P4 | Early position (UTG to two off the button) at 100bb+ plays about 14%: 22+, A2s+, KTs+, QTs+, JTs–76s, AKo, AQo. | Course [[57]]–[[60]] | Firm on 14%; hedged on the edge hands ("not written in stone", [[58]]). NLTP early position: AA–QQ, AK usually raised; JJ–22, AQ, suited broadway, JTs–54s, suited aces usually limped [[96]]. |
| P5 | Cutoff plays about 22%: 22+, A2s+, K7s+, Q9s+, JTs–43s, J9s–53s, ATo+, KJo+. Button about 33%: adds K2s+, Q5s+, J7s+, T7s–96s, A7o+, K9o+, QTo+, JTo. | Course [[61]]–[[63]] | Hedged (lists); firm on frequency |
| P6 | Frequency matters more than the edge hands: playing 30% where he says 14% is the real mistake. | Course [[71]]–[[72]] | Firm |
| P7 | The hand is offsuit and isn't AK/AQ (early) or two big cards (late), so fold it. A6o and K8o are "essentially junk". | Course [[46]]–[[47]], [[122]]–[[123]] (fold KJo from the small blind); SSH [[45]] (never cold-call raises with small offsuit broadway) | Firm (2 books) |
| P8 | Prefer hands that keep equity when a bet gets called (suited, connected): 87s beats A4o at cash-game stacks. | Course [[44]], [[48]], [[72]]–[[73]] | Firm (1 book) |
| P9 | You're in a blind and raising, so raise a little more than usual. | NLTP [[179]] (Concept 8) | Firm (1 book); matches the app's +1bb |
| P10 | A player to your left is visibly about to fold, so play your range as if you were one seat closer to the button. | Course [[205]] | Hedged |
| P11 | The big blind is very tight, or a calling station sits in the blinds, so open much wider (HCC raises Q8s under the gun 6-handed with a station in the big blind). | HCC [[76]], [[177]]–[[178]] | Hedged |

### 1.2 Limpers: isolating and playing over them

| # | Rule | Source | Agreement |
|---|---|---|---|
| L1 | Someone limped and your hand is playable, so raise it; don't limp behind. This holds "regardless of the number of limpers". Limping along to hit a flop "will not be profitable". | Course [[52]], [[121]]–[[122]] (raise 98s over two limpers), [[125]]–[[126]] (fold K5s rather than limp) | **Split.** NLTP: isolating is riskier and less profitable in no-limit than limit [[81]]; behind a limper who plays badly after the flop, limp the button with most hands [[186]]–[[187]]; limping with a plan to fold to a raise is fine [[185]]–[[186]]. SSH: limp medium pairs, AJ/KQ against two or more limpers, raise them against one [[41]], [[44]]; Hilger: raise over exactly one limper, call against two or more [[54]]–[[55]]. HCC limps T9s when a calling station behind will come along [[157]]–[[158]]. Course's one exception is L5. |
| L2 | Limps are wide and weak, so ignore them when choosing hands: use your normal opening range. | Course [[53]], [[75]]; HCC [[126]] (limpers are usually the weak players) | Firm (2 books). HCC: an early limp from a sane player is stronger [[82]]–[[83]]. |
| L3 | Size over limpers: 4–5bb plus at least 1bb per limper. Course: $10–$12 over two at $1/$2, $15 over three or four. | NLTP [[97]] ("at least one big blind" per limper); Course [[121]], [[126]], [[129]], [[137]]; Excelling (Miller) [[60]]–[[61]] (6bb over two); HCC [[145]] (5bb from the small blind over one) | Firm (4 books) |
| L4 | Limpers fold to big raises but call small ones, so make it $15–$20 over three and expect one or two callers. | Course [[74]]–[[75]] | Hedged |
| L5 | Everyone calls raises (a "super-loose" game), so stacks are effectively short: prefer pairs and big cards; you may limp or fold small suited connectors; drop bluff 3-bets and add QQ, JJ, AK to value 3-bets. | Course [[75]]–[[77]] | Hedged (his one stated exception to "never limp") |
| L6 | Strong hand over limpers, so raise a small pot-building amount or a large hand-defining one, never in between. (KK over two limpers at 80bb: 3bb or 12bb; 8bb is worst.) | NLTP [[188]]–[[189]] (Concept 28) | Firm (1 book) |
| L7 | Two or more limpers, so raise the best of your folding hands about 20% of the time as semi-bluffs. | NLTP [[97]] | Hedged |
| L8 | A very bad, deep-stacked player limps, so isolate him often; a weak-tight limper, so raise very wide on the button. | NLTP [[82]], [[140]]; HCC [[83]]–[[84]] (K3s against a never-folding limper) | Firm (2 books) |
| L9 | Medium pairs (99–77): raise one loose limper from late position; limp against two or more; fold to a raise unless the pot will be five-handed. Small pairs and suited connectors want loose, passive, multiway pots for one bet. | SSH [[41]]–[[44]]; Hilger [[49]]–[[50]], [[54]]–[[55]] (small pairs need three or more callers, 87s/76s four) | Firm (2 limit books). Carries over: speculative hands want cheap multiway pots. |
| L10 | Small blind in a limped pot: fold offsuit junk with no card above a jack, complete most other hands, raise 99+, ATs+, KJs+, AQo+. | Course [[65]]–[[66]] | Hedged |
| L11 | 99 in the big blind against three limpers led by an early-position limper, so check: you're out of position and an overcard flops most of the time. | HCC [[82]]–[[83]] | Hedged |

### 1.3 Facing a raise, 3-bets and calling 3-bets

| # | Rule | Source | Agreement |
|---|---|---|---|
| R1 | A player who limps his weak hands raised, so his range is strong: avoid it ("attack weakness, avoid strength"). | Course [[52]]–[[53]], [[56]], [[64]]; SSH [[42]] (a tight-passive raise "almost always" means a monster) | Firm (2 books) |
| R2 | Against a tight raise at 100bb+: 3-bet AA, KK and A5s (one bluff); call QQ–22, ATs+, KTs+, QTs+, JTs–76s, AKo. Same from every seat, blinds included. | Course [[59]]–[[60]], [[63]]–[[64]], [[67]] | **Split on details.** NLTP early/middle: 3-bet AA, KK; call AK, AQs, QQ–99; late position adds all pairs and suited connectors to 54s; open over 4bb, tighten [[97]]. SSH: cold-calling raises with suited connectors is a costly mistake [[43]]–[[44]]. |
| R3 | Against a loose raiser: 3-bet AA–QQ, AKs, A5s–A2s, T9s, 87s, AKo; call JJ–22, AQo, AQs–A6s, KTs+, QTs+, JTs, 98s, 76s. Wider from the cutoff and button. | Course [[59]]–[[64]] | Hedged |
| R4 | 3-bet to about 3× the raise. | Course [[123]], [[124]], [[136]]; HCC [[102]] ($15 → $60) | Hedged (examples) |
| R5 | A tight 1-2 player 3-bets, so he has AA, KK, QQ or AK; fold what can't compete (AJo is a "no-brainer fold"). A raise and a re-raise in front of you: move in AA, KK, fold the rest. | Course [[53]], [[86]]–[[87]], [[124]]–[[125]]; NLTP [[97]]; HCC [[136]] | Firm (3 books) |
| R6 | Small pair calling a raise or 3-bet: need about 20× the call in the smaller stack to profit in position; under 10× it "can't salvage" the hand. Under about 8:1 implied odds no pocket pair can call. | NLTP [[89]], [[186]]–[[189]]; Course [[86]]–[[87]] (set-mining 3-bets needs 200bb+); ToP [[43]]–[[44]] (a small pair is playable at about 15-to-1 implied odds) | Firm (3 books); the multiple ranges 15–20× |
| R7 | Implied odds depend on who raised: good against a strong range that pays off (a tight under-the-gun raiser), poor against a wide stealer or a nit who stops when you hit. | HCC [[123]]–[[124]]; NLTP [[190]] (Concept 30) | Firm (2 books) |
| R8 | Your bad position decides it: call a moderate raise with 66 from the player on your left, fold it to the same raise from your right. | ToP [[101]]; NLTP [[75]] | Firm (2 books) |
| R9 | Big pairs against loose players, so get all-in preflop when worse hands will call (60bb: shove QQ over a loose-aggressive 3-bet; 80bb: shove AK over a raise with callers). | NLTP [[135]]–[[136]], [[184]]–[[185]] | Hedged |
| R10 | You wouldn't know what to do facing an all-in re-raise, so either move in yourself or raise an amount you can fold. Never raise more than about 25% of your stack preflop: move in instead. | NLTP [[181]]–[[182]] (Concept 13), [[162]] | Firm (1 book) |
| R11 | A passive player makes a small raise or a minimum 4-bet, so it's a very big hand (a min 4-bet is AA). | HCC [[61]], [[103]], [[133]] | Hedged |
| R12 | Recreational players call 3-bets nearly 100% of the time, so 3-bet them for value and isolation, not as bluffs. | Excelling (Miller) [[63]], [[65]] ($5-$10) | Hedged |
| R13 | A maniac raised, so call wider (KT against a 7.5bb open) for the implied odds; a calling station is also in, so call and keep him in. | HCC [[100]], [[138]], [[180]] | Hedged |

### 1.4 The blinds

| # | Rule | Source | Agreement |
|---|---|---|---|
| B1 | The raise is over 3bb (almost every live raise is), so you don't owe the blind a defence: play only what you'd play from early position. | Course [[66]]–[[67]], [[71]]; NLTP [[98]] (play the blinds tighter than late position; don't "defend" the big blind) | Firm (2 books) |
| B2 | It's a steal (button or cutoff folded to, or an aggressive player over limpers), so defend about 36%: 3-bet about 16% (99+, 44–22, A2s+, KJs+, K7s–K5s, Q9s, 98s–54s, J9s–86s, AJo+, KQo), call the rest. | Course [[68]]–[[71]], [[123]]–[[124]] | Hedged (you may skip the loosest 3-bets at first) |
| B3 | Steal raises are rare at small stakes, because someone has usually limped or raised first. | Course [[69]]–[[71]] | Hedged |

### 1.5 Stack-to-pot ratio and commitment

| # | Rule | Source | Agreement |
|---|---|---|---|
| S1 | SPR = money left behind ÷ pot on the flop. Around 6 there's room for flop, turn and river bets; under 2 you are deciding on the flop whether to commit your stack. | Course [[75]]–[[76]] | Firm. NLTP has no SPR term, but calls stack size "the single most important variable" [[42]]. |
| S2 | Low SPR, so hands that make top pair (KTs, AJ, KQ) gain and small suited connectors lose; rely on showdown value, not steals. | Course [[76]]–[[78]]; HCC [[78]]; NLTP [[91]] ("You can't get away with playing for implied odds" when short) | Firm (3 books) |
| S3 | "Big pots and big bets are for big hands"; one pair is generally not a big-pot hand, so check it often against good players. | NLTP [[29]], [[191]] (Concept 33) | Hedged |
| S4 | Before you bet a good hand, decide whether you'll call a big bet or fold. | NLTP [[40]] | Firm (1 book) |
| S5 | Top pair top kicker with about 8 pots behind, so you'll usually end up all-in: bet close to pot. With 50 pots behind, don't commit. | NLTP [[41]]–[[42]] | Hedged |
| S6 | Low SPR, an overpair, and a flop check-raise in a 3-bet pot, so shove: risking $215 to win $392 needs about 35%. | Course [[136]]–[[137]] | Hedged |
| S7 | A turn bet that leaves less than one pot behind is pot-committing, so it's a real hand. Calling a raise that is most of your stack means you're all-in. | NLTP [[77]], [[149]]; HCC [[139]] (after calling a big turn bet with a third of the pot left, folding the river is "out of the question") | Firm (2 books) |
| S8 | Very low SPR, so even nits play marginal hands aggressively: their aggression means less. Don't put in chips with speculative hands when the flop SPR will be about 2 or less against a strong range. | HCC [[86]], [[93]], [[179]] | Firm (1 book) |
| S9 | With a big hand, size flop and turn bets so the river bet puts you all-in (e.g. $40, $60, $90 into $33 with $190 behind); at least half pot when you flop a monster. | Course [[108]], [[110]]; NLTP [[31]]–[[33]] (plan backwards from the river); HCC [[117]]–[[118]] ("Bet with purpose") | Firm (3 books) |
| S10 | Deeper than about 300bb: position is worth more, bluff a bit more early, be much tighter with hands you'll get all-in. Buying in shorter than the table is no disadvantage. | Course [[265]]–[[268]] (5-10 skill) | Firm |

### 1.6 C-betting heads-up vs multiway

| # | Rule | Source | Agreement |
|---|---|---|---|
| C1 | Heads-up against a player who folds too much, betting half pot whenever he checks wins on its own: it needs about 33% folds. | Course [[144]]–[[146]], [[153]] (2-5 skill); NLTP [[141]] (c-bet about ¾ pot against weak-tight players) | Firm (2 books) |
| C2 | A c-bet works because of what they hold, not what you represent: c-bet a low dry flop (8-4-2) more than a K-high one. | Course [[149]]–[[150]] (2-5 skill) | Firm (1 book) |
| C3 | Three or more opponents and you missed, so don't c-bet unless stacks are deep (SPR about 8+) and you have equity when called. | Course [[157]]–[[158]], [[182]]–[[183]]; HCC [[83]] (c-betting out of position into three callers is "normally a very bad idea"); Hilger [[25]] (bluffs rarely work against four or more); ToP [[106]]–[[107]] (bluff success falls geometrically with each opponent) | Firm (4 books) for wet or high boards. **Split** for dry boards: see C7. |
| C4 | Your raise was called by a player behind you, so check a lot of flops, even heads-up. | NLTP [[182]] (Concept 17) | Hedged |
| C5 | Dry board (K-7-2, 8-8-2): many fold the flop but the callers stick, so bet once and give up (or twice and give up the river). Gapped wet board (Q-9-6): plan two bets, check if the turn helps their range. Very wet board (T-9-7): bluff only with a piece of it. | Course [[174]]–[[176]], [[240]]–[[241]] (2-5 skill) | Hedged |
| C6 | Size by the board, not your hand: small on dry boards, larger on wet ones; turn bets a smaller fraction of the pot than flop bets. | NLTP [[193]]–[[195]] (Concepts 37, 40) | Firm (1 book) |
| C7 | Multiway, dry or paired flop checked to you (K-6-3, 7-2-2, J-2-2), so a small stab of about ⅓ pot often takes it; an ace-high flop against four or five loose players is a pass. | NLTP [[198]]–[[199]] (Concept 48); HCC [[98]]–[[99]]; Course [[183]]–[[185]], [[247]]–[[248]] | Firm (3 books) |
| C8 | Don't c-bet bluff a tight player who called preflop, especially on boards that hit his range. | HCC [[77]], [[163]]–[[164]] | Firm (1 book) |
| C9 | Three of a suit on the flop scares people more than it should: a player who plays half his hands flops the flush only about 7.5% of the time. | Course [[178]]–[[179]] | Firm (arithmetic) |
| C10 | In games where players overfold, c-bet four-way about 60% pot with almost any hand that has some equity, then bet a blank turn about ¾ pot; not where players shove junk. | Excelling (Miller) [[60]]–[[61]] | Hedged |

### 1.7 Value betting, thin and thick

| # | Rule | Source | Agreement |
|---|---|---|---|
| V1 | A good hand is only worth anything at showdown, so bet to get called by worse, never just to end the hand. | Course [[91]]–[[93]], [[106]] | Firm (1 book). **Split with the limit books:** SSH calls failing to protect strong hands in big multiway pots a near-worst error [[84]]; ToP: size so a call is a mistake for the draws [[52]]. |
| V2 | Count streets of value: a street counts if worse hands call on average. AK on an ace-high board: 2–2.5 streets against tight regulars, 3 against loose players; AT about 2; A6 one. | Course [[95]]–[[98]] | Firm (1 book) |
| V3 | River with one pair: bet for value only if you're the favourite when called. HCC makes it stricter: worse hands should call about 50% more often than better ones. | ToP [[131]]–[[132]]; Hilger [[160]]; HCC [[121]] | Firm (3 books) |
| V4 | Draws are out, so take value on the flop and turn; on a static board you can check one street. | Course [[101]]–[[103]] | Firm (1 book) |
| V5 | Marginal top pair on a wet board (QT on Q-9-7 two-tone) is worth little, so checking the flop is often right. | Course [[103]]–[[104]], [[117]]–[[118]] | Hedged |
| V6 | A hand with three streets of value (a set), so don't slowplay: bet the flop. Calling a bet in position with it is fine. | Course [[104]]–[[105]]; SSH [[98]] (never risk big pots by slowplaying) | Firm (2 books). NLTP: slowplay very good non-nut hands on dry boards [[192]]–[[193]]. |
| V7 | Loose multiway game, so bet top pair or better every street "until someone raises you", then fold. KT four-way: about pot on the flop, most of the pot on the turn, shove the river. | Course [[111]]–[[115]], [[126]]–[[127]] ("bet, bet, bet your top pairs") | Firm (1 book) |
| V8 | Loose callers, so value bet far more hands: top pair and overpairs "ferociously", hands you'd check against good players, any pair or even ace-high against a true station. | NLTP [[119]], [[129]]–[[130]], [[134]]–[[137]]; SSH [[104]]–[[106]], [[171]]; HCC [[114]], [[143]], [[145]]; Yao [[14]]–[[15]]; ToP [[97]], [[108]]–[[109]]; Excelling (Miller) [[71]] (checking down is "weaker, softer poker") | Firm (7 books) |
| V9 | Players call regardless of the size, so bet big: HCC bets 2–4× pot against them; Course says bet bigger than your opponents with strong hands. | HCC [[116]]–[[117]], [[146]]–[[147]], [[155]]; Course [[110]] | Firm (2 books). NLTP prefers the size that maximizes profit per call [[43]]–[[46]]. |
| V10 | Marginal top pair against unsophisticated callers, so small, slowly rising bets ($20, $30, $40 into $33) can get three streets. Rational opponent: check the turn, bet the river. | Course [[108]]–[[109]], [[130]]–[[132]] | Hedged |
| V11 | Vulnerable hand, so don't bet bigger; if anything, smaller. The more likely you're behind, the less you bet; on the river, possibly beaten, bet small. | Course [[109]]–[[110]]; NLTP [[49]], [[71]]–[[73]] | Firm (2 books) |
| V12 | Scary river with top pair, so check or bet about ⅕ pot. Several opponents and a scare card, so check. | HCC [[152]]–[[153]]; SSH [[106]] | Firm (2 books) |
| V13 | Against a maniac or habitual bluffer, don't bet when you hit: check and let him bluff. | HCC [[101]], [[118]]; SSH [[106]]; ToP [[158]] | Firm (3 books) |
| V14 | Your value bet was called instantly, so he usually has a medium hand: bet smaller next street, or check. | Excelling (Elwood) [[141]] | Hedged (tell) |

### 1.8 Bluffing at low stakes

| # | Rule | Source | Agreement |
|---|---|---|---|
| F1 | Your money comes from players who call or raise too much, not from stealing blinds. | Course [[33]]–[[34]] | Firm (1 book). HCC, NLTP and Yao do recommend stealing from nits [[76]]; [[175]]–[[176]]; [[6]]. |
| F2 | Loose callers, so bluff less: at 1-2 the edge is value betting plus folding to big bets. | Course [[119]]–[[121]]; NLTP [[134]] ("Bluff less often"); HCC [[76]]–[[79]]; ToP [[97]], [[156]]; Yao [[71]] (bluffing "often pointless" at low limits) | Firm (5 books) |
| F3 | Someone calls everything, so never bluff him. | NLTP [[129]] ("purge bluffing"); HCC [[37]]; ToP [[108]]–[[109]]; Yao [[5]], [[93]] | Firm (4 books) |
| F4 | More than one opponent, so a bluff's chance falls fast (about geometrically); rarely bluff three or more. | ToP [[106]]–[[107]]; Hilger [[25]]; Yao [[75]] | Firm (3 books) |
| F5 | Checked to you on the turn heads-up after he called the flop, and you can't win a showdown, so bet (about ¾ pot): players dump weak flop calls on the turn. | Course [[152]]–[[154]] (2-5 skill); Excelling (Miller) [[64]] ("hard to go wrong if you bet the turn") | Firm (2 books, both Miller) |
| F6 | The turn card improves most of the hands that called the flop, or he called a pot-size turn bet, so give up. | Course [[240]]–[[241]], [[245]] | Firm (1 book) |
| F7 | A nit checked every street, so bluff the river big ($100 into $34); a small bluff gets called by his middling hands. Weak-tight players: barrel, and bluff the river big. | HCC [[94]]–[[95]]; NLTP [[140]]–[[142]]; ToP [[157]] (bluff players who are tight on every street more) | Firm (3 books) |
| F8 | Size: about ⅔ pot folds pairs better than ¼ pot; a river bluff wants the smallest size that still gets most folds (usually ½ to 1½ pots); plan a bigger first bluff if you intend a second. | NLTP [[54]]–[[56]], [[59]]–[[60]] | Firm (1 book). Course: small bluffs ($15–$20 into $100) can work against hands below a player's calling line [[107]]–[[108]]. |
| F9 | You get raised on a bluff, so give up. Never try to bluff a strong range. | ToP [[105]]; HCC [[101]] | Firm (2 books) |
| F10 | Test the table: of 20 hands, more than half go multiway but four or fewer reach a contested showdown, so bluffing will pay. | Course [[162]] | Firm (1 book) |
| F11 | Static board and he called flop and turn, so a river bluff rarely works; dynamic board whose draws missed, so it can. | Course [[169]]–[[173]] (2-5 skill) | Hedged |
| F12 | Roughly balanced bluffing is fine: if theory says 22%, anything from 10% to 30% works. | NLTP [[205]] (Concept 58); ToP [[104]] (bluff at odds equal to the pot's) | Hedged |

### 1.9 Reading recreational bet sizes

| # | Rule | Source | Agreement |
|---|---|---|---|
| Z1 | A "large" bet is a size you'd see once or twice an hour; a "stack-committing" bet is one he can't fold after. | Course [[82]] | Firm (1 book) |
| Z2 | Big turn or river bet from a small-stakes player, so it is almost never a bluff; it outweighs earlier reads. | Course [[81]]–[[84]], [[128]]–[[129]]; NLTP [[180]] (Concept 11); HCC [[39]], [[54]], [[105]]; Excelling (Elwood) [[133]] | Firm (4 books). Exceptions: maniacs (Z9). |
| Z3 | Small and medium flop bets, and even flop raises, tell you little: flop sizes are only a tie-breaker. | Course [[82]]–[[83]], [[136]], [[194]]–[[195]]; Excelling (Elwood) [[133]] | Firm (2 books) |
| Z4 | Flop bet above half pot into three or more players, so a good made hand or strong draw, usually at least top pair. A caller in between "seals it". | Course [[87]]–[[88]]; NLTP [[199]] (Concept 49); HCC [[122]], [[141]]–[[142]] | Firm (3 books) |
| Z5 | Turn bet of about ⅔–¾ pot, so expect two pair or better; turn bet of ⅓–½ pot, so a marginal pair or pair plus draw that will give up. | Course [[193]]–[[194]], [[197]] (2-5 skill); NLTP [[139]] (weak-tight players bet small when worried) | **Split.** NLTP Concept 35: an unusually small bet means a big hand or a bluff, and one pair checks or bets bigger [[192]]. |
| Z6 | A raise from a player who clearly already had a calling hand is almost never a bluff; an overcall of a big bet means a very strong hand; a significant turn bet after a flop bet got two callers deserves respect. | NLTP [[181]], [[198]], [[199]]–[[200]] (Concepts 12, 47, 50); ToP [[137]]–[[138]] (a caller ahead of you means tighten up) | Firm (2 books) |
| Z7 | A passive player or calling station raises (especially a check-raise on the turn or river), so it's two pair or better, often the nuts. | Yao [[5]], [[147]] ("run for your life"); SSH [[62]], [[96]]; Hilger [[148]]–[[149]], [[170]]; HCC [[143]], [[155]]–[[156]] | Firm (5 books) |
| Z8 | He check-called the flop and leads small on the turn, so a worried top pair: raise him off it (2-5 skill). A small out-of-turn flop lead is a probe with weak top pair. | Course [[132]]–[[133]], [[238]]–[[239]]; NLTP [[106]] (blocking bets: raise them); Excelling (Miller) [[69]] | Hedged |
| Z9 | Maniacs size backwards: big bets weak, small bets strong. | HCC [[53]], [[100]], [[106]] | Firm (1 book) |
| Z10 | He checks where a strong hand would bet, so his range has lost strength: bet. | Course [[128]]–[[129]], [[261]]–[[262]] | Firm (1 book) |
| Z11 | Some players bet tiny on the river with weak hands to set their price; an instant large bet leans slightly toward a bluff. | HCC [[64]]; Excelling (Elwood) [[142]] | Hedged |

### 1.10 Facing raises and big bets on the turn and river

| # | Rule | Source | Agreement |
|---|---|---|---|
| T1 | A small-stakes player makes a big turn or river bet or raise, so fold every hand that can't beat what he's representing, two pair and sets included. | Course [[80]]–[[84]] ("They aren't bluffing", [[81]]), [[128]], [[247]]; NLTP [[198]] (fold flopped two pair to an all-in river check-raise), [[175]]–[[176]]; HCC [[39]] (fold JJ to a nit's pot-size river lead), [[105]]; Yao [[147]]; Hilger [[148]] | Firm (5 books). **Caveat:** SSH says habitual folding invites bluffs [[64]] (limit). |
| T2 | A pot-size river bet needs him to bluff ⅓ of the time for your call to break even; small-stakes players bluff those spots 10–15% at most, so fold. | Course [[81]], [[84]] | Firm (1 book) |
| T3 | Turn bet and you have real outs against what he represents (a set against a straight), so call; if the river misses and he shoves, fold. | Course [[84]]–[[85]] | Firm (1 book) |
| T4 | You can name several hands he'd play this way that you beat, so call; only one or two, so fold. | Course [[86]], [[134]]–[[135]] | Firm (1 book) |
| T5 | You called the turn, so you are not committed on the river: a river bet of ⅓ pot or more is a new decision. | Course [[85]]; NLTP [[177]]–[[178]] (Concept 6) | Firm (2 books) |
| T6 | Someone bets into several players and your hand is probably best but unlikely to improve, so you often have to fold. Turn top pair without an ace kicker, multiway, facing more than half pot: often fold. | NLTP [[205]]–[[206]] (Concept 60, "the single most valuable" in the book), [[183]] (Concept 18), [[199]]–[[200]]; Course [[88]]–[[89]]; Hilger [[159]] | Firm (3 books) |
| T7 | Reverse implied odds: a made hand that can't improve, out of position, risks a lot to win a little, so often fold now. | NLTP [[51]]–[[52]]; ToP [[46]] | Firm (2 books) |
| T8 | A loose-aggressive player who barrels flop and turn makes a rare huge river bet, so it's value: fold. | Course [[260]]; NLTP [[125]]–[[127]] (exception: an unusually large river bet from a first-level thinker after you checked the turn can be a bluff) | Hedged |
| T9 | A maniac's or bluff-heavy LAG's range, so call down with one pair: against a pot-size bet you need his bluffs to be at least half as many as his value hands. | HCC [[101]], [[107]]–[[111]], [[140]]; Excelling (Miller) [[68]]–[[69]]; ToP [[158]] | Firm for those types (3 books) |

### 1.11 Draws, pot odds and implied odds

| # | Rule | Source | Agreement |
|---|---|---|---|
| D1 | Price = call ÷ (pot + your call): $100 to win $200 needs ⅓; $30 into $173 needs 15%. | Course [[81]], [[138]]; HCC [[107]]–[[108]] | Firm (all) |
| D2 | You'll be all-in if you continue, so compare your whole remaining stack with the final pot ($215 to win $392 needs 35%). | Course [[137]]; NLTP [[149]] | Firm (2 books) |
| D3 | Facing a bet with a draw and more betting to come, price one card at a time against the immediate odds; use two-card odds only when you're all-in or he will likely check the next card. Count every future call when you plan to see both cards ("effective odds"). | ToP [[40]]–[[42]] | Firm (1 book) |
| D4 | A flush or straight draw is about 2% per card per street (9/44 = 20% on the turn; 4/45 for a gutshot on the flop is 10.25-to-1). | NLTP [[37]]–[[38]], [[43]]; ToP [[40]]–[[42]] | Firm (arithmetic) |
| D5 | Implied odds: you can call a little short of the price when you'll be paid when you hit, but only if your hand will hold up, and never more than the effective stack. Bet so likely draws get less than about 10:1 implied. | ToP [[43]]–[[45]], [[152]] (in no-limit implied odds "often become the primary consideration"); NLTP [[37]]–[[38]], [[41]] | Firm (2 books) |
| D6 | A card that completes your draw but also helps someone else counts partly, not zero: about half against one opponent, about a sixth against two, nothing against three or more. Backdoor draws count about one card. | Hilger [[15]]–[[16]]; SSH [[58]]–[[59]] (discounting partial outs entirely makes you fold too much); Yao [[32]]; ToP [[38]]–[[39]] | Firm (4 limit/theory books) |
| D7 | The more your draw is worth (more cards, deep stacks, a caller, a nut draw), the less you should bet it as a semi-bluff. | NLTP [[115]]–[[116]] | Hedged |
| D8 | Calling stations call draws at nearly any price, so overbet when ahead and get the money in before the river. | HCC [[134]], [[155]] | Firm (1 book) |
| D9 | Small pairs need a cheap flop: they flop a set about 1 time in 8 to 9. | Course [[49]]; NLTP [[35]]–[[37]]; SSH [[41]] | Firm (3 books) |

### 1.12 Straddles

None of the listed books covers straddles. HPFAP (limit, Sklansky & Malmuth) does, at [[233]]–[[234]]: with a live straddle, steals stop working because the straddler calls almost anything, so raise only real raising hands; implied odds shrink because it costs more to see a flop, so call with fewer hands; overall play tighter even though there's more money in the pot. NLTP adds that bigger blinds relative to the stacks make a game play "bigger" and shallower [[85]]–[[86]], and that extra dead money should be added to your raise size [[187]] (Concept 26, written for antes). Section 4 turns this into rules.

### 1.13 Short-handed play

| # | Rule | Source | Agreement |
|---|---|---|---|
| H1 | "Early position" means every seat from UTG to two off the button, so a 6-handed table has two early seats and a 9-handed table five. Use the same ranges counted from the button. | Course [[57]]; SSH [[47]] (treat a short game as a full one where the first few players folded) | **Split.** Yao: short-handed is not the same as a full table folded round, because everyone plays more aggressively [[168]]–[[169]]. |
| H2 | Six players or fewer, so limping first in is usually wrong; a playable hand is a raising hand. Under the gun stays fairly tight; later seats get much more aggressive. | Yao [[163]]–[[164]] | Firm (1 book) |
| H3 | Short-handed, so suited connectors lose value and high cards (aces, big pairs) gain it; free cards are less dangerous; swings are bigger. | Hilger [[180]]; Yao [[168]]–[[172]] | Firm (2 books) |
| H4 | Short-handed, so bluff and semi-bluff more (fewer players to get through). | Hilger [[180]]; ToP [[106]]–[[107]] (arithmetic of fewer opponents) | Firm (2 books) |
| H5 | A beginner, so start at full ring: ranges are narrower and play is simpler. Player-type numbers loosen 6-handed (a nit plays about 15% instead of 10%). | HCC [[41]]–[[43]], [[48]] | Hedged |
| H6 | Three-handed, so you want the bad player on your right and the good one on your left. | Yao [[165]]–[[167]] | Firm (1 book) |

### 1.14 Table and seat selection

| # | Rule | Source | Agreement |
|---|---|---|---|
| G1 | Game selection "is winning poker": at a tough table where little information is given away, find another one. | HCC [[27]], [[38]]; Hilger [[178]] ("Find the fish") | Firm (2 books) |
| G2 | Best games: loose-passive first, weak-tight second. Signs: 35%+ of players seeing each flop, big average pots, frequent cold-callers. | NLTP [[138]]–[[140]]; Hilger [[178]]–[[179]]; SSH [[50]]; Yao [[15]] | Firm (4 books) |
| G3 | A really loose, bad player is at the table, so move to his left (unless he raises preflop a lot), cover his stack and play pots with him. Aggressive and unpredictable players on your right, tight players on your left. | NLTP [[137]]; ToP [[101]]; Hilger [[169]]–[[170]]; Yao [[16]]; HCC [[135]], [[141]], [[148]]; Excelling (Jarvis) [[28]] | Firm (6 books) |
| G4 | Know which loose game you're in: limpers who fold to big raises (raise bigger) or limpers who call everything (play big-card hands, value bet relentlessly). | Course [[74]]–[[77]] | Firm (1 book) |
| G5 | Decide when you sit down whether your profit will come from big pots (loose players: buy in enough to cover them) or small pots (weak-tight players). | NLTP [[177]] (Concept 5) | Hedged |
| G6 | Moving up or new to a game, so buy in short. | NLTP [[146]]; Excelling (Miller) [[62]], [[71]]; Course [[265]]–[[267]] | Firm (3 books, two by Miller) |
| G7 | Signs of a weak player: buys in for less than the maximum, posts a blind out of turn, open-limps. | HCC [[126]]–[[127]] | Hedged |
| G8 | Don't look intimidating, post promptly, never criticize opponents: keep the bad players happy. | SSH [[132]]–[[134]] | Firm (1 book) |

### 1.15 Exploiting common live player types

| # | Rule | Source | Agreement |
|---|---|---|---|
| X1 | Limpers: a limp is a weak, wide range, so attack it with a raise (but see L1 for the split on limping behind). | Course [[53]], [[72]], [[75]]; SSH [[33]]; HCC [[126]] | Firm (3 books) |
| X2 | Tight raisers and tight 3-bettors: get out of the way; their implied odds for you are good only if they pay off when you hit. | Course [[53]], [[64]], [[86]]; HCC [[123]]–[[124]] | Firm (2 books) |
| X3 | Calling stations: value bet more hands, bigger and on every street; never bluff; their raises are the nuts; open wider to play pots with them. | Course [[54]], [[111]]–[[115]], [[161]]; NLTP [[129]]–[[130]]; HCC [[113]]–[[117]], [[143]], [[177]]–[[178]]; SSH [[171]]; Yao [[5]], [[14]]–[[15]], [[93]]; ToP [[108]]–[[109]] | Firm (6 books) |
| X4 | Nits and weak-tight players: steal their blinds and small pots; don't c-bet bluff after they call; bluff big when they check down; believe their bets and raises; expect poor implied odds against them. | HCC [[39]], [[76]]–[[77]], [[92]], [[95]], [[105]], [[124]]; NLTP [[138]]–[[142]], [[175]]–[[176]]; Yao [[6]]; ToP [[157]] | Firm (4 books). Course: bully their flop and turn, believe their river [[37]]–[[38]], [[54]]. |
| X5 | Maniacs and loose-aggressive players: sit on their left; call down lighter; check strong hands to let them bet; read their sizes backwards. Wait for at least one big mistake for real money before labelling someone a maniac. | HCC [[38]], [[100]]–[[101]], [[106]], [[118]]; NLTP [[133]]–[[136]]; Hilger [[169]]–[[170]]; ToP [[158]]; Course [[254]]–[[261]] (5-10 skill: call when their range is weak, fold to their rare huge river bet) | Firm (5 books) |
| X6 | A player is stuck, so he loosens up (value bet him, call him down); near break-even or about to leave, so he tightens. | Yao [[13]]–[[14]]; HCC [[79]] (a player racking up to leave folds more) | Hedged |

---

## 2. The app's rules against the books

App quotes are from the "short version" table in web/app.js (V.rules), the A–C rulebook sections, the player-type tips in src/policy.rs and the explanations in src/explain.rs. Stakes shown at $1/$2.

| App rule (quote) | What the books say | Verdict | Suggested exact rewording or new rule |
|---|---|---|---|
| "Raise to $8 with a hand on the A1 chart, or fold. Don't limp" | Course: raise every hand you play, never limp; $7–$10 opens (P1, P2). NLTP and HCC sometimes open-limp small pairs and suited hands (P1). NLTP: vary size with seat and opponent (P2). | Agrees with the primary source. Books split on open-limping. | Keep. Add one line: "Against a table that calls everything, $7 is enough; against a table that folds too much after the flop, $10 (NLTP [[90]], [[93]])." |
| A1 chart from early seats (UTG plays about 10%: 99+, ATs+, KTs+, QJs, JTs, AQo+, with 88, A9s–A4s, QTs, AJo and KQo optional; no 22–77, no suited connectors below JTs) | Course early position at 100bb+: 22+, A2s+, KTs+, QTs+, JTs–76s, AKo, AQo, about 14% (P4). Course's own low-SPR logic (S2) and NLTP's "can't play for implied odds without money behind" [[91]] favour fewer small pairs and connectors when short. | Books disagree with the app at 100bb+; the app fits 50bb. | Make the chart stack-aware: "At 100bb or more, also open 22–77 and suited connectors down to 76s from early seats (Course [[57]]–[[60]]). At 50bb keep this chart." Test the 100bb version in the simulator first. |
| "Raise the best hands to $8 plus $2 for each limper, and $2 more if you'll act first after the flop" | NLTP: at least 1bb per limper, a bit more from the blinds (L3, P9). Course: $10–$12 over two, $15 over three or four. Excelling (Miller): 6bb over two. | **Agrees** (4 books). | Keep. Add: "If limpers fold to big raises but call small ones, make it $15–$20 over three (Course [[74]]–[[75]])." |
| "Limp behind with the hands it lists"; explanation: "Limp behind with hands that can make something big, like pairs and suited hands" and "Limp behind with big cards that are good enough to see a cheap flop but not to raise" | Course: never; raise or fold. Limping to "hit the flop" is the losing mindset (L1, [[41]]–[[42]], [[121]]–[[122]]); offsuit hands are mostly unplayable (P7). NLTP, SSH, Hilger, HCC: limping behind is fine for small pairs and suited connectors in loose multiway pots with passive players (L1, L9). None of the books limps offsuit big cards behind. | **Books disagree** on small pairs and suited connectors. **App is wrong** on offsuit big cards (KJo, ATo, QJo in the LIMP2 charts). | "Someone limped. If your hand is on this seat's opening chart, raise. Otherwise fold, with one exception: small pairs and suited connectors may limp behind when two or more have limped, stacks are 100bb or more, and nobody behind raises often (NLTP [[186]]–[[187]], SSH [[41]]–[[44]]). Never limp behind with offsuit cards." |
| "Someone raised before you: Fold most hands. Re-raise only the best, call with a few (A3)"; A3 tight-raiser chart: re-raise KK+, AKs; call JJ–77, AQs, AKo | Course vs a tight raise: 3-bet AA, KK (+A5s), call QQ–22, suited broadways and connectors at 100bb+ (R2). NLTP: 3-bet AA, KK; call AK, AQs, QQ–99 (R2). | **Agrees** in shape. Details split (AKs 3-bet vs flat; A5s bluff). | Keep. |
| "Call with small pairs (99 and lower) and suited connectors (such as JTs) only if you can win at least 15 times the call" | NLTP: 20× is "definitely profitable" in position, under 10× can't be saved, under 8:1 no pair calls (R6). ToP: about 15-to-1 (R6). HCC/NLTP: depends on who raised and on position (R7, R8). | **Agrees**; missing nuance. | "Call only if the smaller stack is at least 15 times the call, you'll be in position, and the raiser is someone who pays off when you hit. Out of position or against a nit, you need 20 times (NLTP [[89]], ToP [[101]], HCC [[123]]–[[124]]). At a 50bb table that rules out calling any normal raise with these hands." |
| A4: "You raised and a quiet player re-raised: raise again with KK+, call with QQ and AKs, fold the rest. AKo can call or fold." | Course: a tight 1-2 player's 3-bet is AA, KK, QQ, AK; fold what can't compete (R5). NLTP: facing a raise and re-raise, only AA and KK continue (R5). MPT: under about 40bb all 4-bets are all-in; non-all-in 4-bets start around 50–100bb [[297]]. | Agrees at 100bb; **missing nuance at 50bb.** | Add: "At 50bb a 4-bet is all-in, and calling leaves an SPR near 1.3, so calling commits you. Against a re-raiser who only has AA, KK and AK, QQ wins about 40% and needs about 45% to get all-in profitably: fold QQ unless he also re-raises JJ or AQ (Course [[86]]–[[87]], NLTP [[97]])." (The 40% and 45% are standard equity arithmetic, not a book quote.) |
| "Count their signs of strength: bet into several players on the flop 1, turn 1, river 2, bet before 1, raised 2 ... Can your hand beat that often enough for the price?" | Direction agrees with every book: later streets, multiway bets and raises mean strength (Z2, Z4, Z6, Z7). Books add **size**: big turn/river bets you'd see once or twice an hour are the nuts or close (Z1, Z2); ⅓–½ pot turn bets are often marginal (Z5, split with NLTP); callers in between and overcalls mean strength (Z4, Z6); maniacs size backwards (Z9). | Agrees; **missing nuance** (size, callers). | Add three lines to the count: "+1 if the turn or river bet is ⅔ pot or more, or a size this player rarely uses (Course [[82]], [[193]]). +1 if someone has already called the bet in front of you (Course [[88]], NLTP [[181]], ToP [[137]]). Against a maniac, count a small bet +1 and a big one 0 (HCC [[100]], [[106]])." |
| "The price: Call ÷ (pot + your call) ... Add 5%" | Same arithmetic everywhere (D1). When calling will commit you, price the whole stack (D2, S7). NLTP: before the river, future bets and reverse implied odds make out-of-position one-pair calls worse than the price says (T6, T7). SSH: in big pots a wrong fold costs more than a wrong call (limit) [[109]], [[172]]. | Agrees; missing nuance on the turn. | Add: "If calling leaves less than one pot behind, you are committed: compare your whole stack with the final pot instead (Course [[137]], NLTP [[77]], [[149]])." |
| "Each card that completes it: 2% for the next card. On the flop count 3% (you often see the river free, and you win more when you hit); 4% if you are all-in on the flop" | 2% and 4% match the exact counts (D4). The 3% figure appears in no book: ToP prices one card at a time unless you're all-in or a free card is likely, and handles implied odds separately (D3, D5). | **Missing nuance**; the 3% has no source. | "Draw on the flop facing a bet: 2% per card. Use 4% only if you're all-in or he will usually check the turn. If you're short of the price, call only when the stacks behind are at least 10 times the call and he's a player who pays off when you hit (ToP [[40]]–[[45]], NLTP [[41]])." |
| Cards that win: "Cards that put three of one suit on the board. If three are already out, don't count any"; rules.rs drops any out that "could also complete an opponent's flush" | Hilger, SSH, Yao, ToP count such cards partly: about half against one opponent, almost nothing against three or more (D6). Dropping them entirely makes you fold too much (SSH [[58]]–[[59]]). | **App is wrong** heads-up (too strict); right multiway. | "A card that also makes a flush possible counts as half a card against one opponent and zero against two or more (Hilger [[15]]–[[16]], SSH [[58]]–[[59]])." |
| "Nobody has bet, and you have top pair or better: Bet two thirds of the pot" | Against loose callers every book agrees: bet top pair, often bigger and on every street (V7, V8, V9). Against tight or rational players top pair with a weak kicker has one or two streets, not three (V2, V10). Size by board (C6). | Agrees for loose callers; **missing nuance** against tight players. | Add: "Against a nit or fit-or-fold player, top pair with a kicker below a jack gets two bets, not three: bet the flop, check the turn, and bet the river small if he checks (Course [[97]]–[[98]], [[130]]–[[132]])." |
| C1 table: "Top pair with a weak kicker, against three or more players: A third of the pot, or check. Both are fine" | Course: in loose multiway games bet top pair, even KT, about pot on the flop and keep betting until raised (V7). SSH and ToP: protect your hand in big multiway pots; a ⅓-pot bet gives draws the right price (V1). NLTP Concept 49: a big flop bet into several players is what top pair looks like (Z4). | **App is wrong** for loose games. | "Top pair, any kicker, against three or more players who call too much: bet ⅔ pot to the full pot, and keep betting until someone raises; then fold (Course [[112]]–[[115]], SSH [[84]], ToP [[52]])." |
| C1: "With three of one suit out on the turn or river, you need a good kicker too..." | Course: flush fear is overblown; shove KQ top pair when the third flush card comes on the turn in a loose game and they check (C9, [[126]]–[[127]]). SSH: against one loose caller still bet scare cards; against several, check (V12). | Missing nuance. | "Three of a suit on the board and one opponent who calls too much: still bet top pair with any kicker. Against two or more, check (SSH [[106]], Course [[126]]–[[127]])." |
| "Nobody has bet, and you have less: Check. Bluff only one opponent who hasn't shown interest, a third of the pot, flop or turn" and "don't bluff someone who has called or bet since the flop ... Don't bluff the river while you're learning" | As a beginner rule this matches the books: bluff less against loose players, never stations, rarely multiway (F2–F4). But Course and Excelling (Miller) bet the turn after a flop call (F5); HCC, NLTP and ToP bluff nits big on the river (F7); NLTP, HCC and Course stab small on dry multiway flops (C7); NLTP: ⅔ pot folds pairs better than ¼ (F8). | Agrees as a stage-1 rule; **missing nuance**. | Keep for beginners. Add a stage-2 block: "(a) Heads-up, he called your flop bet, the turn doesn't help the hands he called with, and he isn't a calling station: bet about ¾ pot (Course [[152]]–[[154]]). (b) A nit or fit-or-fold player checked every street: bluff the river ¾ pot to pot, never ⅓ (HCC [[94]]–[[95]], NLTP [[140]]–[[142]]). (c) Multiway, dry or paired flop checked to you: bet ⅓ pot (NLTP [[198]]–[[199]], HCC [[98]]–[[99]])." |
| FOLDS table: "Take off 20% for anyone who has already called or bet since the flop" | Course and Excelling (Miller): live players who call the flop with weak hands fold them on the turn (F5); NLTP: weak-tight players fold to barrels (F7). True for stations and loose callers (F3). | **Books disagree** for folders (the cut is too big for nits, fit-or-fold and solid players). | "Take off 20% for calling stations and casual players who have called; take off 5% for nits, fit-or-fold and solid players on a blank turn." Re-fit in the simulator before shipping. |
| "A quiet player raises you, or bets big on the river: Fold one pair" | Every book agrees, and goes further: any small-stakes player's big turn or river bet or raise means fold every hand that can't beat what he represents, two pair and sets included (T1, T2, Z7). Exceptions: turn outs (T3), several worse hands he'd play this way (T4), maniacs and bluff-heavy LAGs (T9). Flop raises are less reliable (Z3). | Agrees; **scope too narrow**. | "Anyone who isn't a known maniac makes a big turn or river bet or raise (a size you see once or twice an hour): fold every hand that can't beat what he's representing, two pair and sets included. Call only if you have real outs on the turn, or you can name several worse hands he'd play this way (Course [[81]]–[[86]], NLTP [[198]], HCC [[39]], [[105]])." |
| B1 step 4: "Each opponent after the first −5%" | NLTP Concepts 18, 50, 60 and Course: a bet into several players, especially after a call, means you often fold a probably-best one-pair hand (T6, Z4). | **Missing nuance** (−5% is too small when the others have called). | "Each opponent who has already called the bet counts as a sign of strength (+1), not −5%. Players still to act behind you: −5% each (NLTP [[205]]–[[206]], Course [[88]])." |
| B2: "Raise with two pair or better on the flop and turn ... Raise to about 2.5 times their bet." | Course: don't slowplay, though calling a flop bet in position with a three-street hand is fine and can draw a turn size tell (V6, Z8). Against maniacs call and let them keep betting (V13, X5). NLTP's raise examples run 2.4–4×. | Agrees; missing the maniac case. | Add: "Against a maniac or loose-aggressive bettor, call the flop with two pair or a set and raise the turn (HCC [[101]], ToP [[158]])." |
| C1 size: "Two pair or better, on the flop or turn, with a calm board, and two or more opponents or one who calls too much: The full pot" | Course, NLTP, HCC: plan sizes so the stack goes in by the river (S9); HCC overbets stations (V9). NLTP: dry boards call for smaller bets with any hand (C6). | Books split; app fits its stated conditions. | Keep. Add: "At 50bb, a pot-size flop bet and a pot-size turn bet put you all-in; plan for it." |
| C1: "On the river with one pair, bet for value only when you expect to have the best hand more than half the time someone calls" | ToP, Hilger, Course agree; HCC asks for worse hands to call about 50% more often than better ones (V3). | **Agrees.** | Keep; optionally "closer to 60% if he might raise". |
| "If you don't know someone, treat them as recreational." | Course: assume 1-2 players play too many hands, rarely bluff big, 3-bet only premiums ([[50]], [[81]], [[124]]–[[125]]). NLTP: label someone loose-aggressive only after one big mistake for real money (X5). | **Agrees.** | Add NLTP's rule: "Treat someone as a maniac only after you've seen him put real money in badly at least once; while learning, twice (NLTP [[133]]–[[134]])." |
| Nit tip: "Steal their blinds and fold when they fight back. Never pay off their raises with one pair." | HCC, NLTP, Yao, ToP agree on stealing from nits and believing them (X4). Course: blind steals aren't where live money comes from (F1). Missing: big river bluffs when they check down (F7); don't c-bet bluff after they call (C8). | Agrees; missing nuance. | Add: "When a nit checks every street, bluff the river big. When he calls your flop bet, stop bluffing (HCC [[77]], [[94]]–[[95]], ToP [[157]])." |
| Station tip: "Never bluff. Bet every good pair for value on all three streets, and bet big." | Every book agrees (X3). HCC overbets 2–4× pot against them (V9). | **Agrees.** | Keep. The app caps value bets at pot; allow up to 2× pot against stations (HCC [[116]]–[[117]]). |
| Maniac tip: "Wait for a decent hand, then call them down. Don't try to bluff them." | HCC, NLTP, Hilger, ToP agree (X5). Course: their rare huge river bet after barrelling is value (T8). HCC: their sizes run backwards (Z9). | Agrees; missing nuance. | Add: "A maniac's small bet is his strongest; his rare huge river bet after betting every street usually is too (HCC [[100]], Course [[260]])." |
| Big blind over limpers (LIMP1:BB raises TT+, ATs+, KJs+, ATo+, KJo+) | Course raises 99+, ATs+, KJs+, AQo+ from the blinds against limpers who call raises (L10). HCC checks 99 out of position against three limpers led by an early limper (L11). | Books disagree (small money). | Re-test in the simulator with limpers who call raises; the books would raise 99 and check ATo–AJo and KJo–KQo out of position. |
| No rule on stack-to-pot ratio (the glossary only says "Below 3, one good pair is enough to play for everything. Above 10, you want much better.") | Course, NLTP, HCC give commitment rules (S1–S9). | **Gap** (section 3). | See gap 2. |
| No straddle, short-handed, table or seat selection rules | Section 1.12–1.14. | **Gap.** | See sections 3 and 4. |

---

## 3. Gaps: rules the app doesn't teach, ranked by money at stake at $1/$2

Ranked by how many big blinds a typical $1/$2 player loses per session when he gets it wrong. The first two are about whole stacks; the rest are about medium pots that come up every orbit.

1. **Folding two pair and sets to big turn and river action.** The app only tells you to fold one pair to a quiet player. Miller calls not paying people off the 1-2 skill that keeps you a winner, and it is where whole $100 stacks go. Rule: "A big turn or river bet or raise from anyone but a known maniac: fold every hand that can't beat what he's representing, two pair and sets included, unless you have real outs on the turn or can name several worse hands he'd play the same way." (Course [[80]]–[[86]], [[128]]; NLTP [[198]]; HCC [[39]], [[105]]; Yao [[147]]; Hilger [[148]].)
2. **A commitment plan from the stack-to-pot ratio.** At a 50bb table most raised pots start the flop with an SPR between 1.3 and 5 (section 4), so the flop decision is often the stack decision. Rules: "SPR under 2 on the flop with top pair good kicker or better: get it in, and call a flop raise (Course [[76]], [[136]]–[[137]]). SPR 2 to 5: bet top pair good kicker and overpairs for value, but fold them to a passive player's big turn or river action (gap 1). SPR over 6: one pair is a one- or two-street hand; play for stacks only with two pair or better (NLTP [[29]], [[41]]–[[42]], [[191]]). Before betting, decide whether you'll call a raise (NLTP [[40]])." The middle band is a synthesis of these sources, not a quote.
3. **Table and seat selection.** Six books treat this as a major source of profit, and the app has nothing. Rules: "Pick the table where 35% or more see the flop and players limp and cold-call a lot (Hilger [[178]]–[[179]], SSH [[50]], NLTP [[138]]). Sit on the left of the loosest player and cover his stack (NLTP [[137]], ToP [[101]], Hilger [[169]]–[[170]]). Leave a table where nobody gives anything away (HCC [[27]], [[38]])." The 20-hand barreling test (F10) tells you whether bluffs work at this table.
4. **Value betting more hands, more often and bigger against callers.** The app bets ⅓ pot or checks weak top pair multiway, never bets second pair multiway, and caps sizes at pot. Seven books say callers are where the money is (V7–V9). Rules: weak top pair multiway in a loose game bet ⅔ to pot until raised (Course [[112]]–[[115]]); against a station bet any pair, and up to 2× pot (SSH [[171]], HCC [[116]]–[[117]]).
5. **Reading bet sizes.** Signs of strength ignore size except "a quiet player bets about the full pot". Rules: a size you see once or twice an hour on the turn or river is the nuts or close (Course [[82]]); a turn bet ⅔ pot or more is two pair or better, a ⅓–½ pot turn bet is often a marginal pair (Course [[193]]–[[197]]); a passive player's raise is two pair or better (Yao [[5]], [[147]]); flop sizes are only a tie-breaker (Course [[194]]–[[195]]).
6. **Multiway bets you should fold to.** NLTP calls this its single most valuable idea: someone bets into several players and your hand is probably best but unlikely to improve, so fold (NLTP [[205]]–[[206]], [[183]], [[199]]–[[200]]). The app's −5% per extra player doesn't capture it.
7. **Opponent-dependent streets of value.** Against tight or rational players top pair weak kicker is a two-street hand: bet flop, check turn, bet river small (Course [[95]]–[[98]], [[130]]–[[132]]).
8. **Stage-2 bluffs.** Turn bet after a flop call against players who fold (Course [[152]]–[[154]]); big river bluffs against nits who check down (HCC [[94]]–[[95]], NLTP [[140]]–[[142]]); small stabs on dry multiway flops (NLTP [[198]]–[[199]]); give up when raised (ToP [[105]]).
9. **Partial outs.** Cards that also help an opponent count about half heads-up (Hilger [[15]]–[[16]], SSH [[58]]–[[59]]); the app counts them as zero, which folds too many draws heads-up.
10. **Straddled games** (section 4): the app has no notion of a straddle, so every stack-depth rule above is off by a factor of two in those games.
11. **Short-handed seat mapping** (section 4): the app always deals nine seats, so its UTG chart is wrong for a 6-handed home game.
12. **Buy-in choice.** Buy in short when moving up or joining a game you don't know; buy in enough to cover the loose players when you want big pots (NLTP [[146]], [[177]]; Course [[265]]–[[267]]). Less relevant at a capped $100 buy-in, but it matters in deeper home games.

---

## 4. 50bb stacks, straddles and short-handed games

### 4.1 What a $100 buy-in at $1/$2 does to the numbers

SPR at the flop, opening to $8 (4bb), computed for this review:

| Pot | $100 stacks (50bb) | $200 stacks (100bb) |
|---|---|---|
| Open, big blind calls | 5.4 | 11.3 |
| Open, one caller in position | 4.8 | 10.1 |
| Open, two callers | 3.4 | 7.1 |
| Open, three callers | 2.6 | 5.5 |
| $12 over two limpers, both call | 2.3 | 4.8 |
| $16 over four limpers, two call | 1.5 | 3.3 |
| 3-bet to $26, called | 1.3 | 3.2 |
| Five-way limped pot | 9.8 | 19.8 |

What the books say this changes:
- **Preflop: raise or fold works; speculative calls don't.** Calling an $8 raise with a small pair needs 15–20× = $120–$160 behind, more than the $92 you have (R6: NLTP [[89]], ToP [[43]]–[[44]]). So at 50bb, fold small pairs and suited connectors to raises. The app's "shallow" chart already does this.
- **Early-position opens: fewer small pairs and small suited connectors.** Course's 14% list (P4) is for 100bb+; his own low-SPR advice (S2, L5) and NLTP's "can't play for implied odds without money behind" [[91]] point the other way when short. The app's tighter early chart is right at 50bb.
- **Limping behind gets better, not worse, at 50bb for small pairs in limped pots**: a $2 limp against $98 stacks is 49:1, well past every book's implied-odds line. This is the one place the "never limp" rule (Course) and the limit books (SSH, Hilger) pull hardest in opposite directions. If you keep a limp-behind rule, keep it for small pairs in multiway limped pots only.
- **3-bets and 4-bets.** A 3× re-raise is about a quarter of a 50bb stack, the size NLTP says should become all-in instead [[162]]; MPT: below about 40bb every 4-bet is all-in, from 50bb non-all-in 4-bets start [[297]]. So at 50bb: your 4-bet is all-in, and calling a 3-bet commits you (SPR 1.3).
- **Postflop: top pair good kicker is usually a stack-off hand in raised pots** (SPR 1.3–3.4), so decide on the flop (S1, S6). Bluffs are worse: short stacks call more (HCC [[78]], [[93]]).
- **Big hands: plan two bets, not three.** Pot on the flop and pot on the turn gets $92 in from a $17–$27 pot (S9).
- **Being the short stack is not a disadvantage** (Course [[265]]–[[267]]): deeper opponents misplay against you because they're calibrated for deep stacks.

### 4.2 Straddled games

No book in your list covers live no-limit straddles. HPFAP's limit section ([[233]]–[[234]]) and NLTP's stack-depth rules ([[85]]–[[86]], [[89]], [[187]]) give the reasons; the numbers below apply them and are marked as derived.

- **Treat the straddle as the big blind.** A $4 straddle at $1/$2 with $100 stacks is a 25-straddle game: every 50bb rule above now applies at 25bb, and more so. (Derived from NLTP [[85]]–[[86]].)
- **Open to 4 straddles plus 1 per limper: $16, $20 over one limper.** (App's formula, scaled; NLTP Concept 26 [[187]] adds the dead money.) After a $16 open and one call the SPR is 2.2; with two callers, 1.5. So **every raised straddled pot is a commitment pot at $100 stacks.**
- **No steals.** The straddler calls almost anything for the extra amount, so raise only real raising hands (HPFAP [[233]]).
- **Speculative hands fold.** A $16 raise needs $240–$320 behind for a small pair (R6); with $100 stacks, fold small pairs and suited connectors to any raise, and don't open them from early seats. Play big pairs and big cards that make top pair (HPFAP [[233]]–[[234]], S2).
- **Top pair good kicker or better in a raised straddled pot: play for your stack on the flop.** (S1 at SPR about 2.)
- **With $300+ stacks** a straddled game plays like the normal $1/$2 game at 75bb: use the 50bb rules, loosening slightly.

### 4.3 Short-handed home games (3 to 6 players)

- **Use the 9-max charts by distance from the button.** Course's early position is "UTG to two off the button" (H1), so at 6-handed the first seat plays the LJ/HJ chart, then HJ, CO, BTN, SB, BB; at 4-handed, CO, BTN, SB, BB; at 3-handed, BTN, SB, BB. Yao warns that short tables are more aggressive than a full table folded round (H1), so treat this as the minimum width, not a cap. The app always deals nine seats, so its UTG chart is wrong for a 6-handed game.
- **Raise or fold first in; don't limp** (Yao [[163]]–[[164]]), which here all books agree with.
- **Big cards and aces gain; suited connectors and small pairs lose** (Hilger [[180]], Yao [[168]]–[[172]]). Same direction as short stacks.
- **Bluff more**: with two players to get through instead of four, the app's own multiplied fold rates already say so (F4).
- **Seats**: three-handed, the bad player on your right (Yao [[165]]–[[167]]); otherwise sit on the left of the loosest player (G3).
- **Expect bigger swings** (Yao [[168]]–[[172]]): HCC recommends learning at full ring first [[48]].
- **Straddles in home games**: see 4.2. Home games often combine a straddle, short-handed play and deep stacks; work out the stack in straddles first, then use the matching section.
