# The biggest live poker tells: everything combined

For live $1/$2 and $1/$3 cash and home games. Combined on 2026-12-22 from five research streams in this folder:
- `evidence.md`: academic studies, and hand data from exposed-card games (29,050 live $1/$2-$1/$3 hands, 65,498 filmed high-stakes decisions, lie-detection meta-analyses).
- `forums.md`: 100 threads on Two Plus Two, CardsChat, Poker Stack Exchange, Poker Chip Forum and Quora.
- `experts.md`: Elwood, Caro, Navarro, Ed Miller, Hanson, Negreanu, Little, Polk, Torelli, Hull, Owen and others (about 160 sources).
- `lowstakes.md`: timing, verbal, chip and sizing patterns at $1/$2, and hiding your own tells.
- Reddit layer: `reddit_gemini.md` (Gemini Deep Research: 63 threads on r/poker and r/Poker_Theory), `reddit_pasted.md` (one full thread you pasted), `reddit.md` (secondhand quotes). The Wayback Machine pass (`reddit_wayback.md`) is still running.

Trust levels used below:
- **Proven:** hand data with cards exposed, from large samples.
- **Measured:** real data, but a smaller or high-stakes sample.
- **Consensus:** most experts and forums agree and the reason makes sense, but nobody has measured it.
- **Per player:** real for some people. Confirm it on that person before you use it.
- **Contested:** credible sources point opposite ways.
- **Debunked:** tested and failed.

---

## The five things that matter most

1. **How a player bets tells you far more than how he looks.** Raises, sizes and lines have the strongest data. Face and body cues fail controlled tests once you know the betting action.
2. **At $1/$2, strength reads are reliable; bluff reads are not.** The money is in folding to strength tells and in bluffing or value-betting into weakness tells shown while someone waits to act. Hero calls on "he looks nervous" lose.
3. **Use a tell to update the odds, never as a verdict.** A river bet is a bluff about 20% of the time at these stakes. To call a pot-sized bet you need 33%. A typical measured tell moves 20% to about 25-30%, enough to flip a close spot and nothing more (see "Turning a tell into a decision").
4. **Almost every real tell comes from recreational players.** Most of it is simple acting: strong pretends to be weak, weak pretends to be strong. Discount everything against regulars.
5. **Expect a modest edge.** Elwood: tells add 10-30% to an already winning player's win rate and change about 2-4 decisions in an 8-hour session. Strategy comes first; tells break ties.

---

## Base rates at live $1/$2-$1/$3 (from 29,050 hands with cards shown)

| Action | Strong (two pair or better) | Air (nothing) | Sample |
|---|---|---|---|
| River raise | 70% | 11.5% | 777 |
| Turn raise | 50% | 10% | 1,555 |
| River bet, any size | 44% | 20% | 6,342 |
| River bet when a flush came in | | 13.7% | 1,328 |
| River bet on a paired river | | 25% | 3,133 |
| River bet, unpaired board, no flush | | 16.6% | 1,881 |
| Flop bet | 9% | 25% | 15,623 |
| Flop raise | 26% | 13% | 2,725 |
| Turn bet | 24% | 16.5% | 10,463 |
| Turn donk bet | 37% | 11.5% | 878 |
| River donk bet | 54% | 15% | 686 |
| River check-raise | 65% | 12% | 128 |
| Limp then re-raise | 33% QQ+ or AK (16% AA or KK) | | 419 |
| 3-bet | 27% QQ+ or AK | | 6,252 |
| Cold call of a 3-bet | only 4% QQ+ or AK | | 1,795 |

Other numbers from the same pool: players enter 50% of pots and raise only 15.5%; 78% of flops are multiway; the average open is 7.7 big blinds. This is one large dataset, not peer reviewed: the 2+2 and r/poker post by "Lacaku", Dec 2026 (132-139 upvotes on Reddit), from Texas livestreams. A second live set agrees on the preflop figures. **Note:** donk bets at $1/$2 are strong, not weak. River donks are 54% two pair or better, so the old "small donk = weak" read is dead (Hull agrees).

---

## The ranked list

### Tier 1. Betting lines: act on these every time against recreational players (Proven or Measured)

| # | What you see | What it means | Trust | Key numbers and sources |
|---|---|---|---|---|
| 1 | **A turn or river raise, check-raise or min-raise** | Near the nuts | Proven | River raises 11.5% air, 70% two pair+. Hanson: "almost never bluffs". Every forum and expert agrees. One documented exception (73o check-raise) in 100 threads. **Fold one pair; bet thinner for value and fold to the raise.** |
| 2 | **A big turn or river bet, or an overbet, from a passive player** | Value | Measured | Online passive players won 74% at showdown after river bets of 80% pot or more, against 43-54% for smaller bets. Ed Miller puts their bluffs under 10%, when a pot-sized call needs 33%. At $1/$2 an overbet is the nuts. **Fold one pair.** |
| 3 | **Any river bet** | Value-heavy | Proven | About 20% air. Fewer bluffs when the flush comes in (13.7%), more when the board pairs (25%). |
| 4 | **The caller bets when the draw card lands** | The draw got there | Measured | Players bet or raised 76% of the time when the draw completed on the river, against 42% when it missed. |
| 5 | **Limp then re-raise** | Stronger than a 3-bet, but not always aces | Proven | One-third QQ+ or AK, only 16% AA or KK across the pool. Experts say it's AA or KK from nits and older passive players; that is plausible but unmeasured. |
| 6 | **A $1/$2 3-bet; a cold call of a 3-bet** | Wider than you think | Proven | 3-bets 27% QQ+ or AK. Cold calls of a 3-bet: KJo, AQo, KQo, ATo, AJo, JTo. Don't fold QQ to them. |
| 7 | **A turn bet the same size as, or smaller than, the flop bet after the player was aggressive** | Capped; usually weak top pair or a draw | Consensus | Ed Miller calls bet size "the most important live read". Hanson, Hull, Kat Martin and the forums agree. **Raise it, or float and bet when checked to.** |
| 8 | **A preflop open size that changes with the hand** (a limper's or passive player's big odd open; a small raise over limpers) | Big odd size: JJ+ or AK. Small raise over limpers: a small pair or a suited connector | Consensus, then Per player | At least three players per table do it (lowstakes.md). Note each player's sizes; after one showdown they become reliable for him. |

### Tier 2. Timing: real in the data, but smaller than people think (Measured)

Data is from filmed $10/$20 and higher games. Timing adds under 0.01 AUC on average once you know the betting action, but a few spots carry real signal. Recreational players probably show it more strongly.

| # | What you see | What it means | Numbers |
|---|---|---|---|
| 9 | **A snap call on the flop or turn** | A medium hand or a draw, rarely a monster | Snap calls on the flop were value 16% of the time, against 35% for calls after a tank. A snap call of a 3-bet is often JJ or QQ. **Not on the river:** snap river calls were value 48% of the time, against 36%. |
| 10 | **A long tank, then a call, on the river** | A bluff-catcher, rarely the nuts | Medium hands took 1.8 times as long as value hands. |
| 11 | **A slow preflop 3-bet or flat** | Stronger than a fast one | Tanked 3-bets were 31% QQ+ or AK, against 17% when fast. Slow flats were 26% premium, against 5%. |
| 12 | **A fast river bet or raise** | Not a bluff | Fast river bets were 24% air, against 31% after a tank. Fast river raises were 83% value, against 60%. **Kills the myth that "an instant bet means a bluff".** |

### Tier 3. Behaviour with strong agreement: use against recreational players (Consensus)

| # | What you see | What it means | Support |
|---|---|---|---|
| 13 | **A bet or raise with an excuse or a weak-hand statement**: "time to go home", "I guess I gotta", "I'm just on a draw", "I don't think you have anything" | Strong, often the nuts | The most repeated tell in every source, with many confirmed hands (forums grade A). Elwood: "almost always" strong. Verbal tells have the best indirect evidence: lies are spotted from audio at d=0.42, against d=0.08 from video. **Fold.** |
| 14 | **A sigh, shrug or theatrical tank, then a bet or raise** | Strong | Caro's "weak means strong". Nobody who is really torn between calling and folding suddenly raises. Forums grade A. |
| 15 | **A bettor who talks comfortably, needles you, gets irritated, or snaps "no" when asked to show** | Strong; bluffers go quiet | Elwood, Negreanu, Polk ("small-stakes talkers have it"), Little, Hull. |
| 16 | **Reaching for or holding chips while you decide** | Weak or medium; he won't raise | Caro estimates 97/91/73% for weak/average/strong players; Elwood puts it above 75%. Several confirmed folds. **Bet thinner for value, or bluff.** |
| 17 | **Defensive talk while he waits** ("be careful", "you got it?") | Weak or medium | Elwood (above 75%). Same use as #16. |
| 18 | **Players to your left showing their decision before it's their turn**: cards held ready to muck, protector off, chips grabbed | Their action is already decided, and honest | Navarro: more than 95% fold. Elwood, Hanson, Ed Miller. It's also the top Reddit comment (110 upvotes, "Nobody even tries to hide it"), and 49 upvotes call it "one of the only reliable live tells". **Steal and open wider when they're folding.** It's worth most in short-stack tournament spots. In cash it changes only borderline hands, which are close to 0 EV either way (r/poker counterpoint). |
| 19 | **He checks his hole cards again when the third card of a suit lands** | No flush made (recreational players remember color, not suit) | Caro estimates 90/85/75%. Ryan Fee says it's the one tell he uses. Elwood dissents. Reddit (6 comments) warns that it's well known enough that some players fake it when they do have the flush. Use it against recreational players only. Fear the player who doesn't recheck. |
| 20 | **A busy player (eating, phone) stops to raise** | Strong | Forums. When he looks bored while still facing action, that's also strong (Caro). |
| 20a | **He gets his cards ready to muck when you reach for chips** | Weak; a small bet takes it | r/poker (39 upvotes): "Worked every time", against one solid player. A cousin of #16. |
| 20b | **He asks about your hand ("You have the flush? The nut flush?"), then raises** | The nuts | r/poker, from the thread's author. It fits #13: a player who sounds unsure while raising is strong. |
| 20c | **A sigh or grunt when his draw misses the river, while he's not betting** | Missed; bet the river | r/poker. Elwood agrees: a reaction to a card when a player isn't putting chips in is usually genuine. |
| 20d | **He looks at the casino's high-hand board right after he bets or raises** | He has a qualifying hand: a full house or better | **Two separate showdowns on Reddit:** a turned full house, and quads (Hero folded a full house). Only made monsters qualify for the high-hand jackpot, so the reason is solid. |
| 20e | **He handles chips as if to bet out of position, then checks** | Weak; he wants a free card and "almost always folds when you bet" | Reddit (5 comments) and the 2+2 "older man counts chips, then checks" read agree. Medium hands sometimes still call. |
| 20f | **He puts down the phone, food or magazine and sits up after seeing his cards or the flop** | Strong; he's engaged | Reddit (8 comments), with one reveal: jumpy and fumbling preflop, then a 10bb open with AA. |
| 20g | **He asks "how much is it?" quickly, especially before it's his turn in a multiway pot** | Strength ("extreme strength" out of turn) | Reddit (3 comments); Elwood rates it "good but not great". |

### Added from your own books (full detail in `../books/tells_books.md`)

| # | What you see | What it means | Support and caution |
|---|---|---|---|
| B1 | **A river bet, and someone calls or raises before it reaches you** | Fold your bluff-catchers | A betting-line read (Harman in *Super System 2*, Hellmuth). It fits #1 and the multiway data. |
| B2 | **As you start to call, the bettor starts to show his hand, looks back at his cards, or reaches for the pot early** | He's bluffing and trying to stop the call | Caro's laws 16-18 (his estimate: 85-99% against weak players); Elwood agrees. To test it, reach toward your own chips and watch him. Unmeasured. |
| B3 | **An instant check right after a new card** | He missed | Caro (94/87/60), Hilger, Gaines. The timing data is weaker on checks, so treat it as a tie-breaker. |
| B4 | **He looks away while a bet goes in, especially head turned but eyes following the chips** | Strong | Caro's highest-rated family (98-100% against weak players, by his own estimate). It adds to #22. |
| B5 | **A busy player (eating, rebuying, on the phone)** | He folds more, so pressure him; if he bets big anyway he has it | Gordon, Caro (85/80/74). It adds to #20. |
| B6 | **State of mind** | Just sat down or just got even: plays tight for about 20 minutes. Racking up after a big win: will fold. Complains about luck, then bets: rarely a bluff. | Caro in *Super System 2*. Unmeasured, but cheap to use. |

**Where your books disagree with the data (trust the data):**
- **Shaking hands.** Caro rates it 99/95/92, but arousal rises for bluffs too. Keep it low-weight (#24).
- **Small donk bets.** Miller, Brunson and Gaines call them weak, but river donks are 54% two pair or better.
- **Fast bets.** Gordon, Hellmuth and Wallace say they lean weak, but fast river bets are bluffs less often.
- **3-bets.** Miller says a $1/$2 3-bet is AA, KK or AK, but the pool data says only 27% are QQ+ or AK. Against a known tight player Miller's read still holds.
- **Face, mouth, smile and pulse reads.** Caro's laws 5 and 6, Brunson, Hellmuth and Pease use them, but they fail controlled tests.
- **The size of the edge.** Caro says tells "triple" a winner's profits; Elwood says 10-30% and Gordon says one decision in twenty. Plan on the small number.
- **Acting as if to fold while a bet goes in.** Caro calls it an act, meaning strong. That is different from a player quietly getting ready to muck before his turn (#18), which is honest. The difference is whether he knows you're watching, so #20a is risky.
- **Counting sources.** Caro also wrote the tells chapters in *Super System 2* and *Poker For Dummies*, so those three count as one voice.

### Tier 4. Per player: watch for these, and use one only after you've seen it once at showdown

| # | What you see | Usual meaning | Why it's per player |
|---|---|---|---|
| 21 | **A quick glance at his chips the moment the flop lands** (or at his stack, then yours), or reaching for chips right after seeing his cards | He hit it and wants to bet | It has more support than anything else in this tier: it's Reddit's #2 tell (9 separate comments, "I trust it more than my mom", one reveal of AA). Caro estimates 98/96/90%; Negreanu calls it "the most reliable tell you will ever spot". It has never been measured, some experienced posters dispute it, and it can be faked to get a free card. **Use it against recreational players; confirm it on regulars.** |
| 22 | **A long stare at the flop or his cards; a quick look away** | Staring: weak. Looking away: strong | Elwood, Caro, Little. One small proprietary dataset supports long card checks meaning a marginal hand. |
| 23 | **Freezing after a bet** (body still, breath held) against moving loosely | Freezing leans bluff; loose means strong | Small lab effects. A freeze detector added nothing on filmed data. Needs his baseline. |
| 24 | **Shaking hands while betting** | Strong, if he's normally steady | Arousal rises for bluffs and value alike in the data. Age, caffeine and fakes all cause it. Give it little weight. |
| 25 | **How the chips go in**: smooth against forceful | Smooth leans strong (lab r=0.29) | Caro says forceful means weak; Elwood says forceful means strong. Calibrate on each player. |
| 26 | **A small donk bet or river block bet** | Not weak at $1/$2 | Doug Hull retired the tiny-donk read in 2018. The hand data shows turn donks are 37% two pair or better and river donks 54%. Treat donks as strong unless this player has shown otherwise. |
| 27 | **A talker suddenly goes quiet when a card lands** | Usually he hit | Direction differs by person. |

### Contested: credible sources point opposite ways (don't act on these alone)

- **Eye contact after a big bet.** Elwood says relaxed eye contact is strong; Little, Torelli, Owen and Hanson say a stare is a bluff. In lie studies eye contact doesn't predict at all (d=0.01). Use only a player's change from his own baseline.
- **An instant big bet on a scare card.** Hanson says it's polarized and leans bluff, and calls it his most reliable tell. Data says fast river bets are bluffs less often. Don't treat speed as a bluff signal.
- **A long tank, then a big river raise.** Forums say it's the nuts; data says it's 60% value, less than fast raises. Still mostly value, so fold one pair anyway.
- **"Limp-reraise means aces."** True only of some nits; the population number is 16% AA or KK.
- **Shaking hands, splashing chips, leaning forward or back.** Each has evidence pointing both ways. Reddit has two showdown counter-examples for shaking: 72o, and AJ on a turn raise.
- **Neck pulse.** Reddit splits: "still racing after a minute means bluff, calming down means the nuts" vs "always a monster" vs "never spotted it". Arousal data says it marks a big decision, not which way it goes.
- **Snap jam after two barrels when a scary card lands** (Reddit's #4: "low stakes live players decide they are going to bluff no matter what"). Hanson agrees it's polarized. On average, the data says fast river bets are bluffs less often. Treat it as polarized; it's worth a call only if he's a known barreller.
- **Staring after a bet.** Reddit leans bluff (3 comments: "calling 100% of the time" against a staring fish). Elwood says relaxed eye contact is strong. Use only per player.

### Debunked: ignore these

- **Reading faces, or a "poker face".** Judging from video alone gives 50.5% accuracy across 206 studies. Faces alone judged poker hands slightly worse than chance (r = -0.07). In a preregistered test, adding face features made predictions worse.
- **Eye direction** (looking up-left means remembering, up-right means inventing). This is folklore.
- **Pupil size, touching the face or neck, crossed arms, feet position.** These are interrogation cues; Elwood says they don't carry over to poker.
- **Nervousness or fidgeting as a bluff sign.** Arousal goes up for big value bets too.
- **"Experienced players read people better."** Experts are no better at spotting lies than anyone else (d = -0.025).
- **"Timing is the most reliable tell."** It adds under 0.01 AUC once you know the betting action.

---

## Turning a tell into a decision (the math)

A tell is a likelihood ratio (LR): how much more often you'd see it if he's bluffing than if he's strong. Multiply the odds:

- **The river-bet prior is 20% bluffs**, which is 1:4 odds.
  - A half-pot call needs 25%, so an LR of 1.33 flips it.
  - A pot-sized call needs 33%, so you need an LR of 2.0.
- **The river-raise prior is 11.5% bluffs.** A half-pot call needs an LR of 2.6; a pot-sized call needs 3.8. No single tell reaches that, so fold.

What measured tells are worth:

| How well it separates bluffs from value (AUC) | LR when the cue is extreme | 20% prior becomes |
|---|---|---|
| 0.55 | 1.35 | 25% |
| 0.60 | 1.78 | 31% |
| 0.65 | 2.31 | 37% |
| 0.70 | 2.95 | 42% |

Most measured live tells score 0.53 to 0.58. So:
1. **Let the betting line set the prior** (Tier 1 and 2).
2. **Let behaviour tip close spots** (Tier 3, and Tier 4 once confirmed).
3. **Never let a tell override a clear pot-odds decision.**
4. **Use tells mostly to fold to strength**, and to bet or bluff into weakness shown while a player waits to act.

---

## Building a read on a player fast

1. **Watch hands you're not in.** At showdown, match what you saw to the cards he shows.
2. **Pick one or two recreational players per session.** Don't try to read the whole table.
3. **Note each tell with its hand,** like a stat: a hit or a miss.
4. **Act on a player's tell only after it's been right once or twice.** About half of what looks like a personal tell after 20-60 spots is noise.
5. **Read it as the plain act.** Fake tells are rare at $1/$2: Reddit estimates 90%+ of recreational players think only about their own cards, and players tend to be consistently genuine or consistently fake on a given action. If he looks weak while betting big, believe the opposite. If he does something he doesn't know you're watching, take it at face value.

## Hiding your own tells (five habits)

1. **Timing.** Count about 3 seconds before every action except a fold. Never snap-call or snap-bet. Take the same time on big bluffs and big value bets.
2. **One betting routine.** Say the amount, then push one pre-counted stack with the same hand and motion. Size every open with one formula based on position and limpers, never on your cards.
3. **Cards.** Look once, at the same moment each hand, and memorize rank and suit so you never need to recheck. Protect your cards the same way every time.
4. **Eyes and body.** When a card lands, watch your opponents, not your chips. After you bet, hold one fixed posture: hands still, eyes on the pot, breathing steady. While waiting, keep your hands off your chips.
5. **Silence.** Say only your action. No explanations, no comments on the board, one stock reply to every question, and stay neutral at showdown.
6. **From Reddit:**
   - Don't look at your cards until the action is near you, and watch the players before you look.
   - Memorize your suits with a mnemonic so you never recheck.
   - Say "call" or "raise" out loud before touching chips.
   - Watch opponents out of the corner of your eye rather than staring.
   - Skip the sunglasses-and-hoodie look at $1/$2: it puts recreational players off and costs you action.
   - Never tell anyone they have tells.

---

## Gaps and what's still coming

- **Reddit:** merged. That covers Gemini's 63 threads (ranked by separate comments, since it couldn't capture most upvote counts) and one full thread you pasted (98 upvotes, 87 comments). The Wayback pass will add upvote scores where the archive has them. It supports the chip glance (Negreanu's AMA) and shaking hands, and debunks eye direction. The full archive pass through the Wayback Machine (`reddit_wayback.md`) will be added here when it finishes.
- **A bigger dataset to merge next:** the r/poker post "Across ~60k exposed live $1/$2-$2/$3, here is what live players VPIP, open-limp, 3-bet, cold-call 3-bets, and limp-reraise with" (108 upvotes) is twice the size of the 29,050-hand set behind the base rates.
- **Not yet measured:** physical tells at live low stakes with cards shown; bet-size breakdowns for live $1/$2; verbal tells.
- **Weaker sources:** Caro's percentages are his own estimates. The $1/$2 hand data and the timing studies are not peer reviewed (one is a preprint).
