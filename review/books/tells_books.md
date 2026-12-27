# Tells from your own poker books, graded against TELLS.md

Built 2026-12-22 from the text in `review/books/text/`, checked against `review/tells/TELLS.md` (entries #1-#27, 20a-20g, Contested, Debunked).

How to read this file:
- **Pages** are the `[[page N]]` markers in the extracted text, which match the PDF page index. Caro's printed page numbers run one higher than these.
- **Status** says how the book tell stands against TELLS.md: *confirms #n* (same direction), *adds to #n* (same idea with a new detail or condition), *new* (not in TELLS.md), or *contradicts #n* (opposite direction, or a reliability claim the data rules out).
- **Reliability** is what the author says, word for word where short. Caro's three numbers are his estimates of how often the tell is right against weak / average / strong players. He calls them "a rough educated guess, based on several studies and much personal judgment" (p.9). None of the book figures come from hand data with cards shown.
- These are your own copies. Everything is paraphrased; quotes are one short sentence at most.

Books and page conventions:
| Short name | Book | Pages cited as |
|---|---|---|
| Caro | Mike Caro, *Caro's Book of Poker Tells* | PDF index (printed = +1) |
| Caro SS2 | Caro's chapter "Tips from Mike Caro University" in *Super System 2* | printed = PDF index |
| SS1 | Doyle Brunson, *Super System* (tells section and NLH chapter) | PDF index |
| SS2 | *Super System 2*, other authors (Brunson, Harman, Baldwin, Negreanu) | printed = PDF index |
| Hellmuth | Phil Hellmuth, *Play Poker Like the Pros* | PDF index (printed = PDF − 16). The extracted text had headings only; the body was decoded from the PDF's scrambled font layer and spot-checked against a page image. |
| Wallace | Frank R. Wallace, *Poker: A Guaranteed Income for Life* (web edition) | PDF index |
| Greenstein | Barry Greenstein, *Ace on the River* | printed |
| Gordon | *Phil Gordon's Little Green Book* | printed (PDF = +21) |
| Dummies | Harroch & Krieger, *Poker For Dummies*; ch.17 "Ten Ways to Read Your Opponent" is by Caro | printed (PDF ≈ +11) |
| Hilger | Matthew Hilger, *Internet Texas Hold'em* (limit, online) | PDF index |
| Gaines | Owen Gaines, *Hole Card Confessions* | printed "pr." (PDF = +11) |
| Miller | Ed Miller, *The Course* | printed "pr." (PDF = −2) |
| Elwood | Zachary Elwood, "An Overview of Poker Tells", in *Excelling at No-Limit Hold'em* | PDF index |
| Excelling | other chapters of *Excelling at No-Limit Hold'em* (Davies/Holloway, Moneymaker, Miller, Clements, Lee, Little) | PDF index |
| Pease | Allan Pease, *Body Language* (not a poker book) | PDF index |

**These are not independent sources.** Caro wrote the tells chapters in *Super System 2* and *Poker For Dummies*, and Gordon builds on Caro's Great Law. When Caro, Caro SS2 and Dummies agree, that is one voice, not three.

---

## 1. Every book tell, graded against TELLS.md

### 1A. Betting lines and bet size

| Tell | Meaning | Book(s) and pages | Author's stated reliability | Status vs TELLS.md |
|---|---|---|---|---|
| Turn or river raise; check-raise | Near the nuts | Hilger p.116, 170; SS1 p.73; Harman SS2 pp.132, 153; Baldwin SS2 p.213; Greenstein pp.161, 188; Miller pr.264; Dummies pp.19, 78; Excelling p.19-20 | Hilger: "probably"; Baldwin: a small-game Omaha/8 river raise "nearly always" means the nuts; Miller: at 1-2, bluff-raises "can be quite rare" | confirms #1 |
| Big turn or river bet, or overbet, from a small-stakes or passive player | Value; fold one pair | Miller pr.82-87, 262-263; Gaines pr.24, 28; Excelling p.49-51 (Moneymaker); Hellmuth PDF 271 | Miller: a rule that "works 90 percent of the time"; he puts their bluffs at 10-15%. Gaines: a nit who builds the pot "almost certainly" has it | confirms #2 (Miller's 10-15% matches the 11.5-20% air in the data). Per-player exceptions: SS1 p.49-50 (a known opponent's overbet steal), Gordon p.202-203 (players who overbet bluffs) |
| Any river bet; a bet after you check the turn | Value-heavy | SS1 p.73; Miller pr.133-134; Dummies p.131 | SS1: "usually there" | confirms #3. **Dummies p.132** says low-limit players "bluff much too often" (fixed-limit): contradicts #3 |
| A bet when the draw card lands | He made it | Hellmuth PDF 271 (pot-limit Omaha) | "Most of the time" | confirms #4 |
| A nit or passive player suddenly raises or re-raises; limp then big re-raise | Premium hand | Hellmuth PDF 49, 52, 136; Excelling p.87 (Clements: fold JJ); Greenstein p.276; Gaines pr.144-145 | Hellmuth: "he has the goods" | confirms #5 (per player) |
| A small-stakes preflop 3-bet | AA, KK or AK | Miller pr.88-89, 200 | "typically"; "vast majority of the time" for old-school players | **contradicts #6** (data: 27% QQ+ or AK). Miller splits it by player type |
| Turn bet sized down or equal to the flop bet; small turn bet after a check-call; small river bet "to stop a bluff" | Capped: weak pair, pair plus draw. A big turn bet is two pair or better | Miller pr.116-117, 190-200; Gaines pr.52-53 | Miller: "the most important live read" | confirms #7 |
| Preflop raise size tied to the hand | Per player; aces often get the *smaller* raise, vulnerable pairs the bigger one | SS1 p.7; Gordon p.122; Gaines pr.50, 91-92; Miller pr.111-112; Excelling p.49 (a 7bb open from a novice was AA); Greenstein p.215 (his own small AA raise) | Gaines: "Most of the time" | confirms #8's per-player rule; **contradicts #8's default** that a small raise is a small pair or connector |
| Small donk bet, small lead, small river bet | Weak made hand probing or setting a price | Miller pr.134-135, 241-242; Excelling p.69 (Miller); SS1 p.43 ("Post Oak bluff"); Gaines pr.53; Gordon p.202-203 (per player) | Miller: "Raise. All day long."; SS1: "a gutless bet" | **contradicts #26** (data: turn donks 37% and river donks 54% two pair or better). The same books also say the opposite for some players: Gordon p.206 (an aggressive player's small bet is "the scariest thing"), Gaines pr.89-90 (a maniac's small bet is a big hand), Greenstein p.253-260 (an odd small turn bet was AA) |
| A flop bet over half pot into three or more players | Good made hand or strong draw | Miller pr.89-90 | "Unless the player is atypical" | new |
| Flop bets and raises; flop overbet on a wet board | Flop size is only a tie-breaker; a wet-board flop overbet is exactly one pair, afraid of draws; an instant flop raise is unreadable | Miller pr.85, 196-197; Hilger pp.36, 182 | Miller: "typically" | new (fits the flop base rates: flop raises 26% strong, 13% air) |
| A weak or passive player checks, or check-calls | Checks: nothing, bet any two. Check-call: a small piece. He bets whenever he has something | SS1 p.53-54; Hellmuth PDF 39, 147 | SS1: "automatically" | new. Not for tight or tricky players: Baldwin SS2 p.214, Caro SS2 p.80-81 |
| River: one player bets and another calls or raises before you | Fold bluff-catchers; even if the raiser is bluffing, the first bettor usually isn't | Harman SS2 p.154; Hellmuth PDF 81-82 | none | new |
| Nobody raised where a strong hand would have (no shove over your bet; no check-raise on a draw-heavy flop) | His range is capped; you're probably best | Miller pr.115-116; Excelling p.205-207 (Little) | none | new |
| A player who bets every flop ("of course he bet there"); local rote lines | Weak range. Example: call flop, raise turn, check river = weak top pair | Miller pr.204-209, 258-261 | none | new (per player) |
| A tight player who is winning keeps his profit in a separate pile | He won't risk it; bluff for slightly more than the pile | Caro p.27; Gordon p.126 | none | new |
| Per-player betting habits (bets only good hands; bluffs the flop but never the turn; underbets weak hands; overbets bluffs) | Exploit once seen | Gordon p.202-203; Gaines pr.11 | Gordon wants 3-4 repeats: "a single hand does not define a betting pattern" | new (per player) |

### 1B. Timing

| Tell | Meaning | Book(s) and pages | Author's stated reliability | Status vs TELLS.md |
|---|---|---|---|---|
| Instant call on the flop or turn | Medium hand or draw, not a monster | Elwood p.141-142; Gordon p.132; Gaines pr.12, 58, 123; Greenstein p.264-266 | Elwood and Gordon: "usually" | confirms #9. Gordon says draw, Greenstein says made pair (a gutshot takes "a few seconds"); both agree it isn't a monster |
| Instant call of an all-in, or with no action left | Can be a monster | Hellmuth PDF 143, 151, 172; Greenstein p.277; Wallace p.89 | anecdotes | confirms #9's river exception |
| Long tank, then a call | Marginal hand, bluff-catcher | Gaines pr.12; Wallace p.58; Greenstein p.277; Caro p.54-55 (limit) | Caro: in limit it's "probably a genuine borderline situation" | confirms #10. Exceptions: Greenstein p.200-201 (a strong player's slow multiway river call was a full house keeping a third player in), p.277-279 (a long think was call vs raise with QQ) |
| Long study, then a big raise or all-in | Strong; the delay is an act | Caro p.78 (no-limit); Hilger p.181; Greenstein p.276; SS1 p.48 (Brunson's own act) | Caro 80/75/65 | confirms #11 preflop; **contradicts the river data** (Contested: tanked river raises 60% value vs 83% fast). Caro p.55 himself says that in limit a raise after a long hesitation is "almost fifty percent" bluff |
| Fast bet or raise on the turn or river | Not a bluff; near the nuts | Caro Law #10 p.56; Hilger pp.35-37, 181-182; Brunson SS2 p.57; Gordon p.195-197 | Hilger: an instant river raise "almost always" means the nuts | confirms #12 |
| Fast bet | Leans bluff | Elwood p.142; Gordon p.128; Hellmuth PDF 359 (online); Wallace pp.55, 229 | Elwood: "a general tendency and not a very strong one"; Gordon: quick bettors "tend to have weaker hands" | **contradicts #12** (and sides with Hanson in Contested) |
| Instant check after looking at a new card | Didn't improve; bet | Caro Law #9 p.56-57; Hilger p.182; Gaines pr.12 | Caro 94/87/60; Hilger "usually" (beware if he then check-raises) | new |
| Long delay, then a check | Weak, wants a free card; a check-raiser checks at normal speed | Hilger p.181 | "often" | adds to #20e |
| Folds instantly to your raise; instant river fold at a huge price | His bet was weak; he was bluffing | Gaines pr.12, 57 | "almost certain" | new (a read for later hands) |
| Slow to show at showdown; hesitates on the end | Weak | Hellmuth PDF 37, 111 | "Usually" | new |
| Waits to look at his card vs looks at once | Waiting: needs to improve. At once: already has a made hand | Caro p.58-59; Wallace p.89 | Caro 62/58/55 and 62/56/54 | new (weak) |

### 1C. What they say

| Tell | Meaning | Book(s) and pages | Author's stated reliability | Status vs TELLS.md |
|---|---|---|---|---|
| A bet with an excuse, a "speech" or a weak-hand statement ("I guess I gotta...", "Nope" to "do you have trips?") | Strong, often the nuts | Gordon p.120-122 (Cloutier's "beware of the speech"); Elwood p.143-145; Caro pp.108, 132; Caro SS2 p.96; Dummies p.249 | Gordon: nearly every time he ignored it, the nuts; Caro SS2: a sing-song reluctant "I bet" is "almost certainly" powerful | confirms #13. Exceptions: Elwood p.141 (a nearly committed player's "I can't get away from this" can be a genuine vulnerable overpair); SS1 p.7 (pros plant a phrase and later reverse it) |
| A cheerful, authoritative or threatening "I bet" | Weak | Caro pp.108, 132 | none | confirms #13 (mirror image) |
| Relaxed, natural talk after betting; an out-of-character gruff answer | Strong; bluffers go quiet or force the talk | Caro p.47; Gaines pr.12; Elwood p.138-139; Excelling p.192 (Hellmuth) | none | confirms #15 |
| An unusually friendly bettor | Bluff | Caro Law #7 p.48 | none | **partly contradicts #15** (see Section 4) |
| Defensive talk while waiting ("You can beat ace-king, huh?", "Don't bet, I'll fold") | Weak or medium; no raise | Elwood pp.136, 140-141 | "most" | confirms #17 |
| Last-second interference: trying to stop your call vs trying to stop your fold | Stopping a call ("You're really going to call?", starting to show) = bluff. Stopping a fold ("no shame in folding", shows one card) = strong | Elwood p.144; Caro Law #17 p.90 | Elwood: "limited use"; Caro 99/89/78 | new |
| "How much is it?" or a rules question, then a raise | Strong | Caro p.132 | "seldom call" | confirms #20g |
| He complains about bad luck, then bets | Rarely a bluff | Caro SS2 p.91 | "very unlikely" to be a bluff | new |
| An immediate "Wow" or chuckle at a board card | He doesn't have it | Elwood p.143 | "very unlikely" he has the card | confirms #27 (converse) |
| Sigh, shrug, sad tone, or "Pokerclack" (a sad tongue-click) with a bet | Strong | Caro pp.64, 132-133 (Laws #11, #24, #25); Caro SS2 p.95-96; Dummies p.249; Elwood p.140 | Caro shrug 93/90/80; Caro SS2: "usually fold all medium-strong hands" | confirms #14. Pease p.11 reads a shrug literally ("doesn't know"), which contradicts #14 when it comes with a bet |
| Real disappointment while not betting (sigh, "Damn", swearing at a missed draw) | Missed | Elwood p.140-141; Wallace pp.54, 57, 89 | none | confirms #20c. **Caro p.132** (a sigh on seeing the flop or the draw = strong) contradicts it |
| His answers to harmless questions ("How much?", "Did you call?") | Pinpoints his hand | Wallace pp.87, 90; SS1 p.6 (voice breaks under a question); Caro p.47 | Wallace: "quite reliable" | new technique (fits the audio evidence behind #13) |
| Table talk about strategy ("You play that from early position?!") | He doesn't play that hand there | Gaines pr.12 | "fairly certain" | new (style read) |
| Smiling or laughing while waiting to act | Weak; bluff him, especially multiway | Elwood p.140 | "most" | new |
| A genuine smile or a giggling fit from a bettor; a forced smile | Genuine = strong; forced = bluff | Caro Law #6 p.47-48; Elwood p.139-140 | Elwood: a fake smile means little without history | **contradicts Debunked** (face reading) |
| Someone calls a string raise and another player says "let his raise stand" | That player has a monster | Dummies p.20 | "be assured" | new |
| The table laughs a lot vs sits silent | Soft game vs serious game | Caro SS2 p.72 | "On average" | new (table selection) |

### 1D. Chips, cards and hands

| Tell | Meaning | Book(s) and pages | Author's stated reliability | Status vs TELLS.md |
|---|---|---|---|---|
| A glance at his own chips the instant a card lands | Hit; will bet | Caro p.49-51 (Law #8); Caro SS2 p.96-97; Dummies p.251; Gordon p.131; Wallace p.89 | Caro 98/96/90; Gordon "very reliable"; Dummies "usually" | confirms #21 |
| A glance at *your* stack | Brief: likes his hand. Long and deliberate: sizing up a bluff | Gordon p.131; Caro p.49 (Wiesenberg) | Gordon: "usually" | new |
| Reaching for or holding chips while you decide | Weak or medium; won't raise | Caro pp.88, 106 (Law #15); Caro SS2 p.99; Dummies p.252; Gordon p.133; Elwood p.135-136 | Caro 97/91/73; Elwood: "almost always" defensive (no-limit: usually a fold; limit: often a call); Gordon: "I will almost always fire a bet" | confirms #16. Per-player exceptions: Dummies (beginners sometimes reach when strong), Gordon p.134-135 (a pro reversed it on him), Baldwin SS2 p.209, Wallace p.57 |
| The bettor reacts as you reach to call: starts to spread his hand, looks back at his cards, or gathers the pot early | Bluff | Caro Laws #16-18 pp.89-92; Caro p.126 | Caro 85/81/54; 99/89/78; 90/80/61 | new |
| Forceful, flung or flicked bet vs a gentle slide | Caro, Dummies, Gordon: forceful = weak, gentle = strong. Elwood, Greenstein, Wallace's Scotty: forceful = strong | Caro Laws #19-20 pp.108-112; Dummies p.250; Gordon p.133; Elwood p.139-140; Greenstein p.253-260 (a lunge with AA); Wallace p.88; SS1 p.7 | Caro: flick 98/94/80 bluff, gentle 91/84/70 strong; Gordon: slide then lean back is "almost a sure sign of a great hand" | confirms #25 (smooth = strong); "forceful" stays contested |
| Chips spill off a bet | Tidies them = weak; leaves them = unworried | Caro SS2 p.96 | the spill itself "usually" means nothing | new |
| The same raise in a few big chips vs many small ones | Few big chips = wants a call; many small = trying to look big | Gordon p.124-125 | one player | new (per player) |
| Chip stacks and how he buys in | Neat or guarded = tight; messy or flamboyant = loose | Caro Laws #1-2 pp.26-30; Gordon p.125 | Caro 88/68/59, 79/62/53, 75/72/55, 80/65/60 | new |
| Guards his cards tightly, both hands over them | Interested, strong | Caro p.61; Elwood p.134; Wallace p.89 | Caro 90/80/70 | new (the mirror of #18) |
| Rechecks his hole cards when a suit appears | No made flush | Caro p.45; Gordon p.128; Elwood p.135 | Caro 90/85/75; Gordon has "almost never seen" a made flush do it | confirms #19. Excelling p.19-20 (Davies) and Wallace's Scotty (p.89) read a recheck as strength |
| Players to your left showing they'll fold (cards held loosely, shuffling them, cards left on the felt) | Honest fold; open wider | Dummies p.22; Miller pr.190, 207; Elwood p.134; Caro SS2 p.97-98; Baldwin SS2 p.209; Excelling p.117-122 (Lee); Hellmuth PDF 37-38; Wallace p.88 | Elwood: "usually" | confirms #18 |
| Acting as if to fold *while a bet is going in*, often looking away | Strong; will raise | Caro pp.68, 76, 104-105, 121-122; Greenstein p.203 | Caro 100/94/90 | **contradicts #18 in this spot, and #20a** (see Section 4) |
| An out-of-turn raise from an attentive player who never acts out of turn | Weak; a deliberate act | Gordon p.122-124 | "most likely very weak" | new |
| He starts the bet before the river card is seen and finishes in one motion | Strong if he completes it; if he abandons the motion and checks, he missed | Caro p.115-118 | 60/66/83 | new |
| A misdirected bet: aimed at a weak-looking player past the real threat | Bluff | Caro Law #23 p.130; Dummies p.250 | Caro 92/87/84; Dummies "usually" | new |

### 1E. Eyes, posture and body

| Tell | Meaning | Book(s) and pages | Author's stated reliability | Status vs TELLS.md |
|---|---|---|---|---|
| Looks away, or acts uninvolved, while being bet into; head turned away but eyes following the bet | Strong; stop betting medium hands | Caro pp.70-77, 99, 104-105, 121-122; Caro SS2 p.93-94; Dummies p.250-251 | Caro 98/92/80 up to 100/96/90; Caro SS2: "always more dangerous" | confirms #20 (bored while facing action) |
| Stares at the bettor, or at you while you decide | Weak or medium; won't raise | Caro Law #13 p.87; Dummies p.251; Elwood p.137-138 | Caro 70/65/58; Dummies: "will almost never raise" | adds to #17 |
| A long look at his hole cards or the flop vs a quick look away | Long = weak; away = strong | Caro pp.75, 84 (Laws #12, #14); Caro SS2 p.97; Dummies p.251; Elwood p.135; Wallace p.228 | Caro 96/94/77 and 72/65/55 | confirms #22. Wallace's Scotty (p.89) stared at the pot when strong (per player) |
| Sudden interest: sits up, leans in, puts the fork or phone down, humming or chatter stops, visibly excited when the card lands | Will play; hit | Caro pp.53, 132; Gordon p.129; Hellmuth PDF 123, 174, 272; Wallace pp.88, 228; Pease pp.54-55, 82 | Caro 77/65/55; Gordon "usually" | confirms #20f and #27 |
| His phone rings mid-hand | Ignores it = committed; answers it = usually weak | Gordon p.129 | "generally", "usually" | new |
| A busy player (stacking a pot, rebuying, eating, a visitor) | Folds more and plays worse; a big bet from him is a big hand | Gordon p.127; Caro p.33; Wallace p.135-136 | Caro 85/80/74; Gordon: "far more likely to fold" | confirms #20; adds "pressure him" |
| Between hands: leaning back, arms folded, mind elsewhere | Patient; plays only good hands | Caro p.31-32 | 90/85/78 and 88/78/68 | new |
| Leaning over the table vs leaning back after betting | Leaning in = weak (intimidation); back = strong | Gordon pp.129, 133 | "usually" | takes one side of Contested (leaning) |
| Trembling hands while betting | Strong | Caro Law #4 p.38; Caro SS2 p.94; Dummies p.248; Gordon p.130; Gaines pr.12 | Caro 99/95/92; Dummies "almost 100 percent"; Gordon "usually", with a named exception | confirms #24's direction; **contradicts its weight** |
| Freezes, holds his breath, rock still after betting; animated means strong | Freeze = bluff | Caro pp.37, 47; Caro SS2 p.95; Dummies p.248-249; Elwood p.138 | Caro SS2: "much higher-than-normal chance" of a bluff; Elwood: "very general" | confirms #23 |
| A habit stops when you reach for chips (drumming, gum chewing, knee bouncing) | Stops = bluff; continues = strong | Caro p.37; Caro SS2 p.95; Dummies p.249 | Dummies "usually"; Caro: a bouncing knee is "extremely unlikely" to be a bluff | new (a probe for #23) |
| Fast breathing | Strong | Dummies p.249 | "one of the strongest in poker" | new; conflicts with the arousal data |
| A visible neck pulse | Bluff | SS1 p.6 | "the most common Tell" | Contested (neck pulse); contradicts Debunked (nervousness) |
| Eye contact after a bet | Caro: a brief look, half-smile, look away = bluff. Elwood: relaxed contact and loose eye movement = strong, restrained eyes = bluff | Caro p.37; Elwood p.136-137 | Elwood: "more contact = strong" is the more common pattern | Contested (eye contact) |
| Hand over the mouth after betting | Bluff | Caro Law #5 p.42; Pease pp.15-16, 47-51 | Caro 71/62/57, "only marginal" | **contradicts Debunked** |
| Face, eyes, pupils, "doubt written on the face" | Various | Hellmuth PDF 174-175; SS1 p.77; Wallace pp.48, 88-89; Dummies p.154 (Amarillo Slim); Pease pp.17-18, 86-91 | none measured | **contradicts Debunked**. Gordon p.230 has never seen a reliable eye or pupil tell, which agrees with Debunked |

### 1F. Player type and state of mind

| Tell | Meaning | Book(s) and pages | Author's stated reliability | Status vs TELLS.md |
|---|---|---|---|---|
| Tilt signs: muttering, berating the dealer, red face after losses, giving lessons | Looser and more aggressive; give his raises less credit | Gordon p.213; Harman SS2 p.120; Gaines pr.13, 68; Wallace pp.21-22, 89; SS1 p.50-51 | none | new |
| He just sat down, or just got back to even | Plays tight for a while; bluff him | Caro SS2 p.90-91 | the resolve lasts "up to twenty minutes, but never any longer" | new |
| Racking up after a big win; last hand before a break | Will fold; steal | Gaines pr.68; Gordon p.169-170 | Gordon: steals work "about twice as often" (tournaments) | new |
| Appearance profiles | Young, dressed down, lots of cash = modern light 3-bettor; older or in a suit = premium-only 3-bets | Miller pr.200-204; Excelling p.80-81 (Clements) | Miller: "obviously not infallible" | new |
| Chewing gum and bouncing a leg; not in the mood to play | Eager, don't bluff him early; uninterested, bluffable | SS1 p.6 | none | new |
| Home games: the bettor shows his hand to an onlooker; a peeker's reaction; friends in the game | Showing an onlooker = not bluffing. A peeker snaps away from junk and looks again at something good. A friend who raises his friend has a solid hand; one betting while the other calls can hide a monster | Caro Law #3 p.33-34; Wallace p.93-95; Greenstein p.113 | Caro 68/65/55 | new |
| A player who prides himself on big laydowns | Best bluff target | Harman SS2 p.157-158 | none | new |
| A very short stack | Survival mode; not bluffing | Hilger p.185 | "doubtful that he is bluffing" | new |
| One player's habit file (Wallace's "Scotty": where he looks before calling or raising, how he touches his money and cards) | Per-player reads confirmed at showdown | Wallace p.88-89 | used "with consistent accuracy" on that one man | supports Tier 4 and "Building a read" |

### 1G. General body language (Pease, not a poker book)

| Cue | Pease's meaning | Pages | Pease's evidence | Status vs TELLS.md |
|---|---|---|---|---|
| Seated readiness (leans forward, hands on knees), rubbing palms, steepling | Ready to act; expects a good outcome; confident | pp.38, 40-42, 54-55, 82 | sales anecdotes and films | new and untested; might work as interest cues like #20f and #21. Steepling is easy to act |
| Hand to face, neck scratch, crossed arms, legs and feet, palms, pupils, gaze under a third of the time, blinking, microgestures | Lying, doubt, defensiveness | pp.15-18, 28-29, 47-51, 58-73, 86-91 | role-play and sales studies; an unsourced claim that expert card players won fewer games against opponents in dark glasses | **contradicts Debunked**. These are the interrogation cues that fail at the table: lie detection from video runs at 50.5%, eye contact d=0.01, and experts do no better than anyone else (d=-0.025) |

---

## 2. Caro's laws and tells, complete (Caro's Book of Poker Tells)

### 2a. How Caro frames his numbers (pp. 7-10, 63, 84, 154)
- **Caro's Great Law of Tells (p.7):** players are either acting or they aren't; if they are acting, decide what they want you to do and disappoint them.
- **When a player is acting (p.63):** only if (1) he believes you're watching or listening, and (2) your decision matters to him. If either is missing, take the behaviour at face value. Strong players give fewer tells and sometimes reverse them; keep a mental "tricky" list.
- **A tell does not need to be above 50% to pay (p.9):** with a $400 pot and a $100 call you need 20%; a tell that says 40% bluff makes it a call. This is the same likelihood-ratio logic as TELLS.md's math section.
- **Value per hour** ($1 / $10 / $100 limit) is his rough estimate of what a tell is worth if it exists among many opponents, you catch it every time and apply it correctly, against weak-to-average players. Values don't add up across tells.
- **Which reads pay more (p.84):** catching a player acting strong when weak (so you call and win a whole pot) is worth more than catching weak-means-strong (which only saves a bet).
- **Overall claim (p.7):** a winning player will "at least triple his profits" once he masters tells. Elwood's estimate in TELLS.md is +10-30%. See Section 4.
- **When you spot one (pp.104, 154):** don't act instantly; hesitate and look unsure so he keeps doing it. Never tell anyone what you saw.
- Caro's "Loose Wiring" chapter (pp.18-25) is the background: most decisions are borderline and made on a whim, so watch what players actually do rather than what they should do.
- He also lists appearance and demographic stereotypes (dress, amulets, sex, race, p.26; sex again p.107). Those are untested generalizations and are left out here.

### 2b. Caro's Laws of Tells, with the matching photo tells and his percentages

Percentages are weak / average / strong players. "None" means Caro gives the law without a scored photo.

| Law | What it says (paraphrased) | Page | Caro's % (W/A/S) | Status vs TELLS.md |
|---|---|---|---|---|
| Great Law | Acting or not; if acting, do the opposite of what he wants | 7 | none | confirms Principle 5 ("read it as the plain act") |
| #1 | Chip stacking matches style: neat = conservative, sloppy = loose | 28 | neat 88/68/59; sloppy 79/62/53 | new |
| #2 | Chip buying matches style: flamboyant = loose, guarded = tight | 30 | flamboyant 75/72/55; guarded 80/65/60 | new |
| #3 | An unsophisticated player who bets, then shows his hand to an onlooker while waiting, is rarely bluffing | 34 | 68/65/55 | new |
| #4 | A trembling bet is to be feared | 38 | 99/95/92 | confirms #24 in direction; contradicts its weight (data: arousal rises for bluffs too) |
| #5 | Call a bettor whose hand covers his mouth | 42 | 71/62/57 | contradicts Debunked (face/mouth touching) |
| #6 | Genuine smile = genuine hand; forced smile = bluff | 48 | none | contradicts Debunked (face reading) |
| #7 | The friendlier a bettor is, the more likely he's bluffing | 48 | none | partly contradicts #15 (see Section 4) |
| #8 | A secret glance at one's own chips means he's thinking of betting, almost always because he improved | 49 | 98/96/90 (pp.50-51) | confirms #21 |
| #9 | Looks, then checks instantly: probably didn't improve | 56 | 94/87/60 (p.57) | new (TELLS.md has fast bets, not fast checks) |
| #10 | Looks, then bets instantly: probably not bluffing | 56 | none directly | confirms #12 |
| #11 | Disappoint anyone who acts weak to get your call | 64 | shrug 93/90/80 | confirms #14 |
| #12 | Disappoint anyone who acts strong to make you fold | 84 | stare at flop 72/65/55 | confirms #22 |
| #13 | Players staring at you are less of a threat than players looking away | 87 | 70/65/58 | adds to #17 and #22 |
| #14 | Players staring at their cards are usually weak | 88 | 88/73/62 | confirms #22 |
| #15 | Players reaching for chips out of turn are usually weak | 88 | 88/73/62 (same photo) | confirms #16, #20e |
| #16 | A weak player who gathers the pot early (while you're folding) is usually bluffing | 89 | 85/81/54 | new |
| #17 | A player who starts to spread his hand before you've called is usually bluffing | 90 | 99/89/78 | new |
| #18 | A bettor who looks back at his hand as you reach for chips is probably bluffing | 92 | none (see p.126 elicitation, 90/80/61) | new |
| #19 | A forceful or exaggerated bet usually means weakness | 108 | 98/94/80 (stiff-arm flick, p.110); 87/71/54 (flung bet, p.112) | the "forceful = weak" side of #25; Elwood holds the opposite |
| #20 | A gentle bet usually means strength | 108 | 79/71/63 (slide, p.109); 91/84/70 (gentle placement, p.111) | confirms #25 (lab: smooth = strong, r=0.29) |
| #21 | When in doubt, sit behind (to the left of) the money | 119 | 62/60/58 (p.120) | new (seat selection, not a tell) |
| #22 | When tells conflict, he's acting; find what his most blatant act wants and do the opposite | 121 | 100/94/85; 100/96/90 | new |
| #23 | A misdirected bet (aimed past the real threat at a weak player) is almost always a bluff | 130 | 92/87/84 | new |
| #24 | Beware of sighs and sounds of sorrow | 133 | none (sigh = shrug, p.132) | confirms #14 |
| #25 | Don't call "Pokerclack" (a sad tongue-click, tsk) | 133 | none; "almost certain winner" | new (cousin of #14) |

### 2c. Every scored photo tell

$10 = Caro's value per hour in a $10 limit game, which he says is best used to rank tells against each other.

| # | Caro's title | Page | What you see | Meaning | W / A / S | $10/hr |
|---|---|---|---|---|---|---|
| 1 | When I was a boy, I liked to play with blocks | 26-27 | Chips stacked very neatly, markings lined up | Tight player; bluff him a bit more, don't pay him off; bluff by betting just over his profit stack | 88 / 68 / 59 | 1.14 |
| 2 | Building code violations | 28 | Chips piled messily | Loose; call him more, bluff him less | 79 / 62 / 53 | 0.90 |
| 3 | Help, hurry, I want to gamble! | 29 | Waves cash for chips | Loose and aggressive; call more, bluff less | 75 / 72 / 55 | 0.75 |
| 4 | Where is that $100 I hid here in 1976? | 30 | Hides wallet while buying in | Tight; call less, bluff more | 80 / 65 / 60 | 0.33 |
| 5 | I bet I can wait longer than you can | 31 | Between hands: leaning back, arms folded, mind elsewhere | Patient, plays only good hands; avoid his pots | 90 / 85 / 78 | 0.54 |
| 6 | I've got better things to do than play poker | 32 | Leaning back, uninterested | Not a threat this hand; steal more | 88 / 78 / 68 | 0.51 |
| 7 | When will I ever get a chance to stack these chips? | 33 | Enters a pot while still stacking a big win | At least medium strength; almost never a bluff from scratch | 85 / 80 / 74 | 0.27 |
| 8 | Let's win this one together, darlin' | 34 | Bets, then lets a friend or partner see his cards | Not bluffing (Law #3); against strong players watch the onlooker instead | 68 / 65 / 55 | 0.60 |
| 9 | Don't make me look until I have to | 35 | Shuffles or delays looking at his drawn card | Needs to improve; often drawing to a big hand | 79 / 75 / 70 | 1.50 |
| 10 | It's exciting to come out fighting! | 38 | Hand trembles while betting | Monster; release of tension, not fear | 99 / 95 / 92 | 5.20 |
| 11 | I can't believe I'm betting! Where can I hide? | 42 | Hand over mouth after betting | Bluff or weak; Caro calls its value "only marginal" | 71 / 62 / 57 | 0.54 |
| 12 | What was my other card? | 44 | Stud: quick recheck after catching a small card | Paired his big card earlier; no trips | 70 / 65 / 52 | 1.20 |
| 13 | One of my cards was red? | 45 | Rechecks hole cards when the flop is one suit | No made flush; also no set or two pair | 90 / 85 / 75 | 3.00 |
| 14 | Victory and the taste of tobacco | 48 | Big exhale of smoke after betting | Unafraid, strong (obsolete in smoke-free rooms) | 60 / 60 / 60 | 1.20 |
| 15 | Love card, lots of chips, look yonder | 50 | Glances at his chips right after a new card | Improved, will bet | 98 / 96 / 90 | 8.00 |
| 16 | Great flop, better make sure my chips are still here | 51 | Glances at chips the instant the flop lands | Hit the flop | 98 / 96 / 90 | 9.50 |
| 17 | This hand might be worth the bother | 53 | Sits up straighter, leans in after looking | Likes his hand; don't bluff | 77 / 65 / 55 | 0.33 |
| 18 | Let me think awhile | 55 | Limit: leans back and ponders a call | Genuine borderline call; a raise after a long limit tank is "almost fifty percent" bluff | 65 / 70 / 70 | 1.20 |
| 19 | No help, I'll wait | 57 | Looks at draw and checks at once | Didn't improve; bet two pair or better | 94 / 87 / 60 | 3.00 |
| 20 | I probably don't need any help | 58 | Looks at his drawn card immediately | Already has a made hand (low suspense) | 62 / 58 / 55 | 2.40 |
| 21 | You go first | 59 | Waits to look at his drawn card | Drawing hand that must improve | 62 / 56 / 54 | 2.85 |
| 22 | I better not let these get away | 61 | Guards cards tightly after looking | Strong; amount of guarding tracks strength | 90 / 80 / 70 | 4.40 |
| 23 | Ah, what's the difference? I bet. | 64 | Shrugs while betting | Strong; call only with hands that would raise | 93 / 90 / 80 | 3.20 |
| 24 | Maybe I'll throw this card away, or maybe I'll raise | 68 | Starts to fold out of turn as you bet | Will raise | 75 / 85 / 60 | 0.83 |
| 25 | Maybe I should stand pat on this full house after all | 69 | Draw: pretends to draw, then stands pat | Made hand | 77 / 59 / 54 | 0.85 |
| 26 | Don't worry about me... yet! | 70 | Looks away while being bet into | Will raise; abandon your bet | 98 / 92 / 80 | 10.30 |
| 27 | I try to look bored before I pounce! | 71 | Guards hand, then looks away before action | Strong | 92 / 90 / 78 | 5.50 |
| 28 | Don't worry about me... I'm only going to raise! | 75 | Looks at the flop, then quickly away from flop and pot | Likes the flop | 96 / 94 / 77 | 7.25 |
| 29 | Go ahead and bet your two pair, sucker! | 76 | Acts as if to discard before the action reaches him | Strong | 73 / 65 / 55 | 2.10 |
| 30 | Don't worry about me, I'm not even watching! | 77 | Skilled player looks slightly away as the bet goes in | Strong (subtler version) | 80 / 74 / 78 | 7.25 |
| 31 | How long should I wait before I raise? | 78 | No-limit: no move to stop the bet, long study, then big raise or all-in | Strong; fold good hands | 80 / 75 / 65 | 12.00* |
| 32 | If these cards change, I'll be a witness | 84 | Keeps staring at the flop | Weak; bluff him, call him wider | 72 / 65 / 55 | 2.90 |
| 33 | Watch me make a fist | 86 | Draw: gestures to stand pat early | Will draw | 88 / 68 / 56 | 1.10 |
| 34 | I'm watching, so you better know what you're doing | 87 | Watches the bet or the bettor | Not strong; bet medium hands into him (caveat: limit players also watch to check the amount) | 70 / 65 / 58 | 9.85 |
| 35 | I'll just keep staring until they get better | 88 | Stares at cards and reaches for chips out of turn | Weak; open as if he isn't there | 88 / 73 / 62 | 18.50 |
| 36 | I thought you already passed | 89 | Bettor gathers the pot while the opponent is folding | Bluff; call or raise | 85 / 81 / 54 | 8.10 |
| 37 | Are you sure you want to call these? | 90 | Bettor starts to spread his hand as you begin to call | Bluff; call, or raise if you can't win a showdown | 99 / 89 / 78 | 9.04 |
| 38 | Drawing for a straight! How can you bet? | 92 | Missed, stares at hole cards and reaches for chips as the other player bets | Weak; trying to stop the bet | 93 / 84 / 72 | 9.00 |
| 39 | Try figuring out what three cards I'm keeping | 94 | "Accidentally" shows a strong card | Weak | 92 / 83 / 71 | 1.50 |
| 40 | It's too much trouble betting with my left hand | 95 | Exposes a strong card while betting | Bluff; call | 84 / 75 / 61 | 3.00 |
| 41 | To open or not to open | 97 | Several players before the open: reaching or staring vs looking away or pretending to fold | The one looking away will open; the starers won't | 98 / 91 / 80 | 11.20 |
| 42 | I wonder if it's raining in Cincinnati | 99 | Active player acts as if he isn't in the hand | Strong, waiting to raise; the studious one has a tough decision | 96 / 91 / 69 | 14.60 |
| 43 | Can't you see I'm going to pass? | 104 | Looks away and starts to fold out of turn as you bet | Strong; don't bet, fold to his bet, don't fold instantly | 100 / 94 / 90 | 20.40 |
| 44 | Never worry about a girl like me | 105 | Long unmoving stare down at the table, slight folding gesture | Strong (subtle version of #43) | 88 / 80 / 72 | 11.00 |
| 45 | How much do you want to bet, sucker? | 106 | Stares at the bettor and grabs her chips | Marginal or weak; bet thinner for value | 97 / 91 / 73 | 7.30 |
| 46 | Don't let this bet scare you | 109 | Gently slides chips in | Strong | 79 / 71 / 63 | 6.05 |
| 47 | If you call this, you're crazy! | 110 | Arm fully extended, stiff finger, chips flicked in | Bluff | 98 / 94 / 80 | 22.65 |
| 48 | You've got nothing to worry about, fella | 111 | Places chips in gently, arm bent | Strong | 91 / 84 / 70 | 8.14 |
| 49 | Nobody ever called a bet like this and lived to tell about it! | 112 | Flings the bet, aimed at nobody | Weak; if aimed at one opponent it may be a challenge to lure a call | 87 / 71 / 54 | 11.00 |
| 50 | You better call quick before I take this pot | 114 | Reaches to corral the pot while you're still deciding | Ploy to get a call: strong | 64 / 58 / 52 | 0.51 |
| 51 | Look! I'm betting no matter what! | 115 | Starts the bet motion before seeing the card and finishes in one flow | Strong if completed; if he abandons the motion and checks, he missed | 60 / 66 / 83 | 1.10 |
| 52 | Where is the treasure buried? | 120 | Choosing a seat | Sit to the left of the big, messy stack | 62 / 60 / 58 | 9.50 |
| 53 | I don't see you. Honestly, I don't. | 121 | Head locked away, eyes secretly following the bet | Strong, will raise | 100 / 94 / 85 | 18.00 |
| 54 | I better not grab too soon | 122 | Head turned away, acting to fold, eyes on the bet | Strong | 100 / 96 / 90 | 24.50 |
| 55 | A tale with two endings | 124 | You fake a bet: he reaches threateningly / he looks away | Reaching = weak (bet); looking away = strong (check) | 94 / 83 / 64 (response) | 13.80 |
| 56 | Let me make sure | 126 | You reach as if to call: bettor rechecks his cards, then bets hard | Bluff; call | 90 / 80 / 61 (response) | 25.00 |
| 57 | You don't scare me | 128 | You reach as if to call: bettor finishes at once, softly | Strong; fold | 90 / 83 / 57 (response) | 3.50 |
| 58 | Why should aces scare me when I can beat this guy over here? | 130 | Bets across the table at the weak-looking player, past the real threat | Bluff | 92 / 87 / 84 | 4.04 |

\* No-limit, "medium" game. Tells 9, 12, 20, 21, 25, 33, 39, 40 come from draw or stud; the principle carries to hold'em but the exact spot doesn't. Tells 55-57 are things you do to provoke a reaction: in a modern card room a fake bet or a chip motion toward the pot can be ruled binding or an angle, so only reach toward your own stack, never forward.

### 2d. Tells Caro describes in the text without a score
- **Knee jitter after a bet** (p.37): "extremely unlikely" to be a bluff; a habitual knee-bouncer stops when he bluffs. Worth over $3/hr at $10 limit. *Confirms #23.*
- **Finger tapping after a bet** (p.37): he's sure he's winning; a habitual tapper who doesn't tap is "almost 100%" bluffing or vulnerable. *Adds to #23 (needs his baseline).*
- **Shallow breathing or holding the breath after betting** (p.37): bluff. *Confirms #23.*
- **Brief eye contact, a half-smile, then a quick look away** (p.37): the most common eye sign of a bluff; call. Bluffers who've read about eye contact may instead stare blatantly. *Adds to Contested (eye contact).*
- **Animated, moving freely after betting** (p.47): good hand; bluffers try to be invisible. *Confirms #23.*
- **Natural, relaxed talk after betting** (p.47): strong; bluffers go silent, force conversation or talk nonsense. *Confirms #15.*
- **Giggling fit** (p.47): almost never a bluff, except in a game too small to matter to him. *New.*
- **Out-of-character gruff reply** (e.g. "just play the game") when asked if he's bluffing (p.47): strong, pass. A bluffer asked the same tends to joke "let me check" with a forced smile, or say "yes" unconvincingly. *Confirms #15.*
- **"How much is it to me?" or a rules question, then a raise** (p.132): strong; he usually knows the answer. *Confirms #20g.*
- **Tone of voice** (pp.108, 132): sad, uncertain or "betting is misery" tone = strong; cheerful, threatening or authoritative "I bet" = weak. *Confirms #13.*
- **A sigh when he sees the flop or his draw** (p.132): strong. *Contradicts #20c* (see Section 4).
- **Humming, whistling or chatter stops suddenly** (pp.53, 132): he just looked at a hand he'll play. *Confirms #27.*
- **A kibitzer who arrives mid-hand** (p.33-34): acts opposite to what he sees: sighs if the hand is strong, gazes admiringly if it's weak. *New.*
- **Bet slightly more than a tight player's profit stack** (p.27): players hate calls that would put them back to losing. *New (sizing idea).*
- **Instant check after looking** (p.56): evaluation takes time, so improvement followed by a check is never instant. *New.*
- **Long limit hesitation, grumbling, "I wish you hadn't bet"** (p.54): a real tough decision in limit, where acting is rude and the pot rarely justifies it; in no-limit the same pondering is more often an act before a raise. *Adds to #10 and #14.*
- **Watch players, not the board** (pp.50, 67): when cards are dealt, when the flop lands, when a new card comes, look at opponents; the board won't change. *Confirms TELLS.md's habits.*

---

## 3. New tells not in TELLS.md, ranked by how usable they are at $1/$2

Ranked by how often the spot comes up against recreational players, how much the read changes a decision, and whether it fits the data. None of these has been measured with cards shown, so each enters at Tier 3 or Tier 4: confirm it on the player before you lean on it.

1. **A bet and a call (or raise) before you on the river: fold bluff-catchers.** (Harman SS2 p.154; Hellmuth PDF 81-82.) It's a betting-line read, so it's the sturdiest item here. A lone river bet is about 20% air; with a caller in between, one of the two has to be strong and the caller has already ruled out most bluffs. Comes up many times a session in multiway $1/$2 pots (78% of flops are multiway).
2. **How the bettor reacts when you start to call.** He starts to spread his hand, looks back at his cards, or reaches for the pot before you've finished: bluff. He finishes calmly or keeps still: value. (Caro Laws #16-18, pp.89-92, 85-99% against weak players; Elwood p.144.) Most useful when you're already leaning toward folding. Only reach to your own stack, never toward the pot; a motion forward can be ruled a call, and Greenstein (pp.84, 203) calls deliberate fakes angle-shooting.
3. **Instant check after a new card lands: he missed.** (Caro Law #9 p.56, 94/87/60; Hilger p.182; Gaines pr.12.) Bet thinner for value or take a stab, heads-up especially. A check-raise after a fast check means the speed was an act (Hilger).
4. **The busy or distracted player.** He's stacking a pot, rebuying, eating, on the phone, talking to a visitor: he folds more and plays worse, so pressure him. If he bets big anyway, or ignores a ringing phone to stay in the hand, he has it. (Gordon pp.127, 129; Caro p.33, 85/80/74; Wallace p.135-136 puts players distracted 35% of the time.) Phones make this an every-orbit read at $1/$2.
5. **State-of-mind reads.** Just sat down or just got back to even: tight for up to 20 minutes, so bluff him (Caro SS2 p.90-91). Racking up after a big win: he'll fold (Gaines pr.68). On tilt: looser and more aggressive, so give his raises less credit and don't bluff him (Gordon p.213; Harman SS2 p.120). Complains about bad luck, then bets: rarely a bluff (Caro SS2 p.91).
6. **Smiling or laughing while waiting to act: weak.** (Elwood p.140, "most" such smiling comes from weak hands.) Bet or bluff into him, especially multiway. It's the waiting-to-act cousin of #16 and #17, which have the best support in TELLS.md.
7. **Player type from chips and buy-in.** Neat stacks and a hidden wallet: tight, so bluff more and pay off less. Messy stacks and a flashy buy-in: loose, so value-bet more and bluff less. A tight winner with a separate profit pile: bluff for a bit more than the pile. (Caro Laws #1-2 pp.26-30, 75-88% against weak players; Gordon pp.125-126.) Useful in the first orbit with a new face.
8. **A raise that didn't come caps his range.** At $1/$2 turn and river raises are almost always strong, so when a strong hand would have raised (a shove over your bet on a scary board, a check-raise on a draw-heavy flop) and he only called, he usually isn't strong. (Miller pr.115-116; Little in Excelling p.205-207.) Remember Elwood's caution that a missing *physical* tell tells you nothing; this works because it's a missing *bet*.
9. **Passive players' checks and check-calls.** A passive player who checks has nothing; a check-call is a small piece; he bets whenever he has something (SS1 p.53-54). Also: a flop bet over half pot into three or more players is a good hand or a strong draw (Miller pr.89-90). Not for tricky or tight players, who check strong hands (Baldwin SS2 p.214).
10. **Home-game tells.** A bettor who shows his hand to a friend or partner while waiting: not bluffing (Caro Law #3 p.34). A kibitzer who arrives mid-hand acts opposite to what he sees: a sigh means the hand is strong (Caro p.33-34). A folded peeker snaps away from junk (Wallace p.93-95). Two friends: a raise between them is real, and one betting while the other just calls can hide a monster (Greenstein p.113).
11. **A habit that stops when you reach for chips** (gum, drumming, a bouncing knee): stops = bluff, keeps going = strong (Caro SS2 p.95; Dummies p.249; Caro p.37). Needs his baseline, and it's a probe, so the same caution as #2 applies.
12. **A glance at your stack.** A quick look right after the card lands: he likes his hand. A long, deliberate look: he may be sizing a bluff (Gordon p.131; Caro p.49).
13. **Guarding cards with both hands vs a loose one-hand grip.** Both hands and tight: interested; loose: waiting to fold (Caro p.61, 90/80/70; Elwood p.134). It mostly sharpens #18.
14. **Chips spill off his bet.** He tidies them: weak, call more. He leaves them: unworried (Caro SS2 p.96).
15. **A misdirected bet** into a weak-looking player past the real threat, multiway: bluff (Caro Law #23 p.130, 92/87/84; Dummies p.250). Reliable on paper but rare.
16. **A start-of-motion river bet.** He reaches to bet before the river card is shown and finishes smoothly: strong. He stops mid-motion and checks: he missed, so bet a medium hand into him (Caro p.115-118).
17. **Slow to show at showdown: weak** (Hellmuth PDF 37). The pot is over, but it's free information for the next hand.
18. **"Let his raise stand"** after a string-raise call: a monster (Dummies p.20). Rare and obvious once you know it.

Left out of the ranking on purpose: fast breathing = strong (Dummies p.249; it fights the arousal data), Caro's draw- and stud-only tells, and Wallace's per-player face and eye habits (fine to log on one player, useless as general rules).

---

## 4. Where the books contradict the data-backed research

Ordered by how much money the disagreement could cost at $1/$2. "Data" means the sources in `review/tells/evidence.md`.

1. **Small donk bets and block bets.** Miller (pr.134-135, 241-242; Excelling p.69), Brunson (SS1 p.43) and Gaines (pr.53) read a small lead as a weak made hand and tell you to raise it. The $1/$2 hand data says turn donks are 37% two pair or better (a normal turn bet is 24%) and river donks 54%. **Data wins for the population;** #26 stands. Miller's spot is narrow (check-call the flop, then a half-pot lead on a blank turn) and his "raise all day" assumes thinking opponents. Raise a small lead only with a hand that can stand a re-raise, until a player shows you otherwise.
2. **Shaking hands.** Caro (p.38, 99/95/92), Caro SS2 (p.94: "almost always fold") and Dummies (p.248: "almost 100 percent reliable") make it the strongest tell in poker. Gordon (p.130) agrees but names an exception, and says he shook with KK himself. The data: skin conductance rises as much for bluffs as for value bets (Lee 2013; Palomäki 2013), and Reddit has two showdown counter-examples. **The direction may hold for recreational players; the reliability numbers are untested.** Keep #24 as "strong if he's normally steady", and don't fold a big hand on it alone.
3. **Fast bets.** Elwood (p.142), Gordon (p.128), Hellmuth (PDF 359, online) and Wallace (pp.55, 229) say fast bets lean weak. The data: fast river bets were 24% air against 31% after a tank, and fast river raises 83% value against 60%. Caro (Law #10), Hilger and Brunson (SS2 p.57) side with the data. Elwood calls his own pattern "not a very strong one", and his reasons (a planned bluff from the previous aggressor) fit the flop better than the river. **Data wins on the river;** the flop is unmeasured.
4. **A long tank, then a big raise.** Caro (p.78, 80/75/65), Hilger (p.181) and Greenstein (p.276) read it as strong. River data: 60% value after a tank vs 83% when fast. Caro's own limit note (p.55: after a long hesitation a raise is "almost fifty percent" bluff) is closer to the data than his no-limit tell. **Still mostly value, so fold one pair, but it is weaker than a fast raise,** not stronger.
5. **Players to your left "getting ready to fold".** TELLS #18 (Navarro: over 95% fold; Reddit's top comment) and #20a (he readies his cards to muck as you reach for chips, so bet small) treat this as honest. Caro (pp.68, 76, 104, 121-122, up to 100/94/90) says acting as if to fold is one of the strongest signs of a raise, and Greenstein (p.203) and Gordon (p.122-124) warn that some players fake fold signals. **Both can be right; the difference is the spot.** Honest: before his turn, before any bet faces him, while he isn't watching you (usually preflop). Acted: while a bet is going into a pot he's in, he knows you're watching, and he's often looking away too. Caro's own test (p.63): a player acts only if he thinks you're watching *and* your decision matters to him. **#20a is the risky one:** a player who readies his muck exactly as you reach for chips is doing Caro's "Can't you see I'm going to pass?" Treat #20a as per player until it's been right at showdown.
6. **A sigh at the flop or the draw.** Caro (p.132) says it's strong. TELLS #20c (Elwood p.140-141; Wallace pp.54, 57, 89) says a sigh or curse at a missed draw is genuine. **Resolve it by who still has a decision:** a player who is out of it (missed, not betting, not facing your bet) reacts honestly; a player who may still bet or call is a candidate for acting.
7. **Friendliness.** Caro Law #7 (the friendlier the bettor, the more likely a bluff) vs #15 (comfortable talk is strong) and Caro's own p.47 (players with strong hands chat naturally). Sung & Pentland's data has bluffers talking less. **Relaxed, normal chat = strong; going out of his way to be nice to you = an act.** Hellmuth (PDF 190) even recommends a friendly image so players are *less* eager to call you.
8. **3-bet ranges.** Miller (pr.88-89, 200) and Hellmuth's "mouse" say small-stakes 3-bets are AA, KK or AK. The pool data: 27% QQ+ or AK. Miller himself splits by player (old-school vs modern). **Data wins for unknowns; don't fold QQ to a 3-bet** unless the player is a known nit.
9. **How much players bluff.** Dummies (p.132): low-limit players "bluff much too often". The data: about 20% air on the river at $1/$2 NL, and Miller (pr.82-87) puts it at 10-15%. Dummies is writing about fixed limit, where one bet into a big pot makes loose calls and bluffs cheap. **Data wins for no-limit.**
10. **Preflop raise size.** #8's default says a small raise over limpers is a small pair or connector and a big odd open is JJ+ or AK. Gaines (pr.50, 91-92), Miller (pr.111-112) and Greenstein (p.215, his own play) say aces often get the *smaller* raise, and vulnerable pairs the bigger one. **This one is per player,** as #8 already says; drop the default and wait for a showdown.
11. **Face, mouth, smiles, eyes, pupils, neck pulse.** Caro (Law #5 hand over mouth; Law #6 smiles), Elwood (genuine smiles), Hellmuth ("doubt written all over their faces"), Brunson (neck pulse "the most common Tell"; reading the emotion when he turned AA face up), Amarillo Slim in Dummies, and most of Pease. The data: faces alone judged poker hands slightly *worse* than chance (r = -0.07); adding face features to a betting model made predictions worse (Choi 2026); video-only lie detection is 50.5% over 206 studies; eye contact d = 0.01; arousal rises for bluffs and big value bets alike. Caro's one study (p.42-43: 61 hand-over-mouth bets in Gardena lowball, 44 called, the bettor won 12) has no comparison group, and Caro himself calls the tell's value "only marginal". **Data wins; Debunked stands.** Gordon (p.230) agrees with the data.
12. **Fast breathing = strong** (Dummies p.249: "one of the strongest in poker"). The arousal data says breathing and pulse mark a big decision, not which way it goes. Held breath = bluff fits the freeze data (#23); fast breathing = strong does not.
13. **Forceful chip motion.** Caro, Dummies and Gordon say forceful = weak; Elwood (p.139-140), Greenstein (a lunge with AA) and Wallace's Scotty say forceful = strong. The lab only supports smooth = strong (r = 0.29). **#25 stays per player.**
14. **How big the edge is.** Caro (p.7): tells will "at least triple" a winner's profits. Caro SS2 (p.99): "easily double". Dummies (p.247): psychology can be "the majority of profit". Against that: Elwood's chapter here (p.130) says 10-20% more win rate (bigger against recreational players), Gordon (p.119) says tells change "one in twenty decisions", and measured live tells score AUC 0.53-0.58. **Data wins:** TELLS principle 5 stands.
15. **Which reads pay.** Caro (p.84) says catching acted *strength* (a bluff, so you call and win the pot) pays more than catching acted weakness (which saves a bet). TELLS principle 2 says strength reads are the reliable ones and hero calls on bluff reads lose. The math backs TELLS: river raises are 11.5% air, so even a strong bluff tell rarely reaches the 25-33% a call needs; river bets at 20% air need a likelihood ratio of 1.33-2.0, which only the best tells reach.
16. **Hiding your tells.** Caro (p.55), Gaines (pr.16-17, 105-106) and Miller at 1-2 (pr.113) say most low-stakes players aren't watching, so be animated with strong hands, size openly, and don't bother with a poker face. TELLS.md's five habits say hide everything. Neither side has data. See Section 5.

**Notes for TELLS.md from these books** (small corrections, not contradictions):
- **#19 says "Elwood dissents".** His chapter in Excelling (p.135) says the opposite in general form: a player who studies the flop and then rechecks his hole cards probably didn't connect. If the dissent comes from another Elwood source, cite it.
- **#16 quotes Elwood at "above 75%".** This chapter gives no number; it says defensive chip handling is "almost always" a weak or medium hand (p.135).
- **Principle 5 quotes Elwood at 10-30%.** This chapter says 10-20% (p.130).
- **#21 cites Caro's 98/96/90** and **#16 cites 97/91/73**; both match the book (pp.50-51 and p.106). **#19's 90/85/75** matches p.45.

---

## 5. Each author's advice on hiding your own tells

TELLS.md's five habits for comparison: count ~3 seconds before every action; one betting routine and one sizing formula; look at your cards once and memorize suits; watch opponents, keep still and hands off your chips while waiting; say only your action.

- **Caro (book).** The outlier. Against typical opponents he says manipulation beats a poker face (p.55): when you want a call, be animated (shuffle your cards, chatter, smile, tap the table); when you bluff, stay still. Most opponents won't read you, so don't worry about giving his tells yourself. When you spot a tell, don't act on it instantly; hesitate as if unsure so he keeps doing it (pp.104, 154). Never tell anyone about a tell you've seen (p.154). Watch players, not the board (p.50).
- **Caro (SS2).** Same line: when a player starts to fold and you want a call, move around (shift, jitter, knock chips) to trigger his calling reflex (p.92-93). Don't reach for chips to stop a bet you'd call anyway (p.99). Image: lie about your hands but tell the truth now and then, don't criticize weak players or talk strategy, don't tell bad-beat stories, root for others to win pots (pp.72, 88-92).
- **Brunson (SS1).** Don't get drawn into conversation in a big pot (p.6). Be consistent with chips: Slim caught him counting chips off when strong and pushing them uncounted when bluffing (p.7). Attach a phrase to a bluff, then reuse it with a real hand (p.7). Act weak on purpose with the nuts: stall, shake your head, half-lift your cards as if to fold, then call (p.48).
- **SS2, other authors.** Harman: vary your preflop play; if you look like you're steaming, tighten up; never show a bluff, say "good laydown" (pp.107, 120, 158). Brunson online: if you're folding, just fold, no show (p.58). Negreanu: against novices, at least pretend to look before you check (p.313).
- **Hellmuth.** Act in turn and look as interested as usual when you plan to fold (PDF 37). Look at the last card calmly without saying or doing anything; practise in a mirror (PDF 271-272). Skip "B-rated" acting; good players see through it (PDF 272). Never show a successful bluff (PDF 273). Occasionally show a 3-bet with suited connectors, then tighten up (PDF 137-139). Reuse your bluffing mannerisms when you're strong (PDF 317). Keep a friendly image so players are less eager to call (PDF 190).
- **Wallace.** Be bland and systematic: the same procedure for watching, moving and speaking, "like a tree stump" (p.79-80). Never lose interest in your hand until you fold, or players read your folds and tighten up against your real hands (p.79). Look at your cards quickly, never squeeze them, and use the time to watch others (p.54). Act rarely and only to a plan (p.79-80). Faked tells pay only against strong, observant players, "generally not worthwhile" against poor or average ones (p.230). Breathe deeply to release tension (p.228). He also recommends odd bet sizes to confuse (pp.56-57, 131-132), which clashes with TELLS.md's one-formula habit, and several things that are angle-shooting or cheating in a card room (lying about cards drawn, faking a tic or drunkenness, signalling out of turn, touching the pot); ignore those.
- **Greenstein.** Rarely show your hand without a showdown, even a good bluff: "An opponent who shows all his bluffs is teaching me how to beat him." (p.43-44). Stay quiet during hands, keep a straight face, never show disappointment (p.69). Decide your action, and your answer to each possible response, before your turn (p.229). Balance your all-ins with big hands too (p.273). He deliberately sizes deceptively (a small raise with AA when short stacks are behind, p.215). Hesitating to get players to act out of turn, or pretending to bet, is unethical (pp.84, 203).
- **Gordon.** Don't look at your cards until it's your turn (p.26). Raise the same multiple every time by position, never by hand strength (p.31-32; his multiples are tournament-sized, so at $1/$2 use the local open size by position and number of limpers). Take about the same time on every decision (p.215). Audit your own patterns and break them (p.203). Don't show cards you don't have to (p.211). Sunglasses hide no real eye tell; they only hide whom you're watching (p.230). Say "raise" before reaching for chips; shield your cards (p.257-259).
- **Dummies.** You don't need a stone face: stoic or animated both work as long as you're consistent (p.232). Say "raise" first, then put the chips in in one motion; don't splash the pot (p.21). Amarillo Slim's hats and glasses (p.154).
- **Hilger (online).** Don't use the pre-action buttons except to fold (p.35). Bet at the same speed every time, or randomize it on purpose (p.183). Mix check-raising with betting out (p.171).
- **Gaines.** Hiding only matters against opponents who notice and can use the information (pr.16-17). Against players thinking only about their own cards, size your bets openly to exploit them: "Don't worry about leaking information. They're not listening." (pr.105-106). Don't show hole cards needlessly (pr.58).
- **Miller.** Never vary your bet size within a range by the cards you hold; one size per situation, adjusted only for pot, board, stacks and range (pr.193-195). But at 1-2 he also says not to worry about sizing tells "for now" and to bet big with good hands, just not too obviously (pr.113). Forked river sizes are fine against unobservant players (pr.245). Call rather than raise on the turn and river when you want to draw out tells: raising makes you the one giving them (pr.197-198). Reverse your live reads against pros only while you're unknown (pr.277-280).
- **Elwood (Excelling).** Don't use false tells unless you're very experienced, and then only against strangers who know the common patterns, never against novices (p.146). Become stoic and balanced from a fixed trigger point, such as any 3-bet pot or reaching the turn; stay sociable between hands (p.146-147).
- **Other Excelling authors.** Lee: when you shove any two cards, look at them as if they were aces (p.121). Clements: being personable relaxes opponents and makes them leak tells (p.84). Roe: treat the anxiety that causes physical tells away from the table (p.312).
- **Pease.** Liars improve by suppressing most gestures (p.17), which matches TELLS.md's fixed posture. The table already hides your legs; keep your upper body still. Dark glasses hide pupils (p.87), but TELLS.md says skip them at $1/$2. Mirroring an opponent's posture builds rapport (p.109-110): a way to keep recreational players comfortable and talking.

**Where they agree with TELLS.md:** consistent timing (Gordon, Hilger), one routine for chips and words (Brunson, Wallace, Dummies), say your action before reaching (Gordon, Dummies), never show bluffs or explain folds (Greenstein, Harman, Hellmuth, Wallace), look at cards once and quickly (Wallace, Gordon), watch players not the board (Caro).

**Where they split:** Caro, Gaines and Miller-at-1-2 say most low-stakes opponents aren't watching, so being animated with strong hands or sizing by strength costs little and can earn calls. Wallace and Elwood say false or manipulative tells only pay against observant players. A middle path for $1/$2: keep TELLS.md's routine for timing, sizing and card handling (that's where reads actually come from), and if you want to talk or be lively, be equally lively with every hand.
