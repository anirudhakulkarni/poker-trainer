# Live low-stakes NLHE tells ($1/$2, $1/$3, home games)

Research compiled 2026-12-22. Scope: the exploitable patterns of recreational players in small live no-limit hold'em games. The file covers timing, verbal, physical and bet-sizing tells, then how to hide your own tells and how to spot false tells. Every pattern lists the cue, its meaning, why it happens, who shows it, how reliable it is, when it applies, and sources with short exact quotes.

---

## 0. How to read this file

### Reliability grades used below

| Grade | Meaning | How to use it |
|---|---|---|
| **A** | Population-wide at low stakes. Several independent sources agree, and the logic follows from incentives, not psychology. | Act on it cold against an unknown recreational player. |
| **B** | Common and well explained, but many players don't show it, or it has known exceptions. | Act on it in borderline spots, or after you see it once from that player. |
| **C** | Real for some players, but often reversed or noisy. | Use it only after you have matched it to that player's shown hands. |
| **D** | Myth, or too rare to be worth looking for. | Ignore it. |

### Where the numbers come from (and how much to trust them)

- **Mike Caro's percentages** (Caro's Book of Poker Tells) are the only per-tell reliability numbers in print. Caro calls them "a rough educated guess, based on several studies and much personal judgment". Each tell gets three numbers: against weak, average and strong players. Treat them as an expert's prior, not as measured data. Source: Caro's Book of Poker Tells (PDF mirror) https://bjolfur.is/wp-content/uploads/2011/04/Mike-Caro-Book-of-Poker-Tells.pdf
- **The only controlled study I found**: Slepian et al., *Psychological Science* 2013, used 2009 WSOP clips. Untrained viewers judged hand quality better than chance from **arm movements only** (accuracy r = .07 in Study 1, .15 in Study 2). They did no better than chance from the upper body (r = .02) and slightly worse than chance from **faces only** (r = -.07). Ratings of how **smoothly** chips were pushed in were the best cue (r = .29). Their reading: "players' facial cues were deceptive". https://www.columbia.edu/~ms4992/Pubs/2013_Slepian-Young-Rutchick-Ambady_Poker_PychSci.pdf
- **Population bluff-frequency data** comes from **online** databases (Upswing, an Ignition sample). Live recreational players bluff less than online regulars, according to every live coach quoted below, so treat the online numbers as an upper bound on live bluffing.
- **Forum claims** (2+2, poker.org) are field reports from experienced live players. They are useful for direction, but their sizes are anecdotes.

### The probability lens (for a math-strong player)

A tell is a likelihood ratio, not a verdict. Caro makes the same point: "a tell does not need to be even 50% accurate to be of value!" His example: calling $100 into a $400 pot needs only 20% to be right, so "if a tell led you to believe there was a 40% chance your opponent were bluffing, it would certainly be worth a call."

Worked example: a passive recreational player's big river bet might be a bluff 15% of the time (odds 0.18). A tell with likelihood ratio 3 moves that to odds 0.53, which is 35%. That clears the 33% you need to call a pot-sized bet, but only just. This is why both Elwood and Little say to use tells to **break near-ties, not to override strong base rates**.

The base rates themselves come mostly from **bet-sizing and line patterns** (section 4), which are the most reliable information at these stakes. Elwood: "it's rare to find yourself thinking, 'I'm confident this player is bluffing based on their behavior, therefore I call' (whereas you will fairly often find yourself thinking, 'I'm confident this player is value-betting based on their behavior, therefore I fold')." https://www.readingpokertells.com/faqs/tells-a-player-is-bluffing/

### Three framing rules that explain most tells

1. **Waiting to act vs. after betting.** A player waiting for you to act who acts strong (stares at you, reaches for chips, talks) is usually weak; he is trying to stop your bet. A player who has just bet big and seems relaxed (moves loosely, talks, makes eye contact) is usually strong. Bluffers freeze and go quiet. (Elwood, Caro; details below.)
2. **Small pot early vs. big pot late.** Elwood: "Early in a hand, when the pot is small, behavior that can be described as ostentatious (i.e., attention-grabbing, or conspicuous) will tend to be seen from players with weaker hands." Late in a big pot, loose and showy behavior from a bettor points to strength. https://www.pokernews.com/strategy/poker-tells-general-theory-attention-grabbing-behaviors-2-21154.htm
3. **Immediate actions can't be faked, delays can.** Elwood: "someone who acts immediately is never faking: they really did make that decision immediately! That can't be faked. Whereas someone who takes a long time to act could be faking". https://www.readingpokertells.com/faqs/timing-tells/

### Caveats specific to $1/$2

Elwood played $1/$2 specifically to test which tells matter there, and came away with three warnings (https://www.readingpokertells.com/2012/11/poker-tells-at-live-1-2-no-limit/):
- Fundamentals matter more than tells for most $1/$2 players.
- Reads of weakness don't help against players who "passively call off a lot of chips with a pair and a draw". A read only pays against players who can fold.
- "For many passive players, you can forget about studying them for post-bet tells, just because the likelihood of them ever making a significant bluff is highly unlikely."

His list of the most important tells at $1/$2: "Immediate calls • Taking a long time to check when weak • Defensive chip handling when weak • After cards arrive, staring at board when weak."

---

## Summary: the 15 most exploitable patterns (ranked)

| # | Pattern | Meaning | Grade |
|---|---|---|---|
| 1 | Big turn or river bet (or raise) from a passive recreational player | Value, very rarely a bluff. Fold one pair. | A |
| 2 | River raise (including a min-raise) or turn/river check-raise | Near-nuts. Bet thin for value and fold to the raise. | A |
| 3 | Overbet at $1/$2 | The nuts, with rare exceptions (young aggressive players, vlog watchers) | A- |
| 4 | Open size that varies with the player's hand | Big or odd-sized open from a limper/passive player = JJ+ or AK. Small "sweetener" raise over limpers = small pair or suited connector, so 3-bet it. | A- (needs calibration) |
| 5 | Limp-reraise by a nit or older recreational player; cold 4-bet; quick call of a 3-bet | AA/KK (about 90%); AA/KK; JJ/QQ | A- |
| 6 | "Same bet" on the turn, or a turn bet no bigger than the flop bet | Weak or medium hand trying to see a cheap showdown. Raise it, or float and bet when checked to. | A- |
| 7 | Snap call | Medium hand or draw; he has ruled out raising. Low wet board = draw; high dry board = top pair. | A- |
| 8 | Long tank, then a big river bet or shove from a recreational player | Value | A- |
| 9 | From a big bettor: a weak-hand statement, goading, irritation, or explaining why he bet | Strong | A- |
| 10 | Defensive talk or chip handling from the player waiting to act | Weak to medium; a raise is unlikely | B+ |
| 11 | Glancing at his own chips (or at your stack) the instant the flop or turn lands | The card helped him | B+ |
| 12 | Staring at the flop, or a long look at hole cards | Weak. Looking away quickly = strong. | B+ |
| 13 | Rechecking hole cards when the board shows two or three of a suit | No made flush; he is checking for a draw | B+ |
| 14 | Small donk bet or river block bet | Weak made hand naming its own price (this tell is fading; verify per player) | B |
| 15 | Shaking hands from a normally steady player | Strong | B |
|  | Post-bet freeze, held breath, looking down | Bluff | B |

---

## 1. Timing tells (ranked by reliability)

General notes:
- "Quick" is relative. Elwood: "In most games, a 'quick' call will be around three seconds or less, but of course this is relative" (https://www.readingpokertells.com/faqs/immediate-snap-calls/). Immediate checks are "a second or less."
- **Recreational players vs regulars.** Recreational players leak timing; skilled players use routines. Elwood, after a $2/$5 hand: "These are the kinds of tells that are rampant in cash games but which you hardly ever see in tournaments, just because tournament players, even bad ones, think much more about every decision." (https://www.readingpokertells.com/2013/07/immediate-bets-calls-in-a-2-5-hand/). A 2+2 regular describes his routine: "I consciously always pause before I take any action other than folding." (https://twoplustwo.com/Live-No-Limit-Holdem-Cash/13cye/list-your-Low-limit-tells)
- **Facing a bet vs. starting the action.** A response means more the less time the player had to think. Elwood: "The less time there's been to consider how a new card changes things, the more meaningful a snap-call can be." The most telling case: you bet the turn the instant it lands and get snap-called. (https://www.readingpokertells.com/2013/01/elwoods-snap-call-theorem/)

### T1. Snap call of a meaningful bet → medium hand or draw, not a monster (Grade A-)
- **Cue:** He calls within about 1-3 seconds, especially right after the new card.
- **Meaning:** He has ruled out both folding and raising. That leaves draws, top pair with a weak kicker, second pair, or top pair with a good kicker he "knows" is a call. Sets and better usually pause to think about raising.
- **Why:** "players with strong hands will almost always want to at least consider a raise" and "players with medium-strength hands can have an incentive to want to call confidently in order to 'act tough' and discourage further bets." (https://www.readingpokertells.com/faqs/timing-tells/)
- **Texture rule (Elwood's snap-call theorem):** "1) On wet, low boards, a snap-call of a significant turn bet is more likely to be a strong draw." and "2) On high boards, a snap-call of a significant turn bet is more likely to be top-pair-good-kicker-type hands." (https://www.readingpokertells.com/2013/01/elwoods-snap-call-theorem/)
- **Who shows it:** Almost every recreational player. Elwood at $1/$2: "This tell is rampant in low-stakes games." Aggressive players: "when an aggressive player quickly calls a bet on a flop of J♥ 7♥ 2♠, it's become unlikely that that player has a flush draw" (they would have thought about raising). (https://upswingpoker.com/poker-tells-live-common-list/)
- **How to exploit it:** Keep barreling against players who can fold, especially on overcard turns (Little: "When I see an instant call, I immediately start planning to attack high card boards on the turn." https://pokercoaching.com/blog/live-poker-tells/). Don't bluff a calling station even when your read of weakness is right. Torelli agrees: "Calling quickly on a coordinated board is a classic example of a bet sizing tell. Typically this means that your opponent is weak." (https://www.consciouspoker.com/blog/poker-bet-sizing-strategy/)
- **Variant:** A 2+2 poster lists as weakness: "Snap calling, but instead of counting just matching the stack side by side of the amount bet." Another: "Quick calls are usually good indicators of draws".
- **Exceptions:** A set on a very dry board, or a flopped full house, is sometimes snap-called ("fairly rare"). Experienced players can snap-call monsters.

### T2. Long tank, then a big bet or shove (especially on the river) → strong (Grade A-)
- **Cue:** An unusually long pause, then a large bet or all-in.
- **Meaning:** Value.
- **Why (Elwood):** "a) bluffers have an incentive to want to act in a normal range of time, so as to not draw attention to themselves, b) ... bluffers can also have an incentive to act on the more quicker end of the normal time range, so as to communicate some confidence ... c) value-bettors have an incentive to think about the most optimal bet-sizing ... d) value-bettors have an incentive to seem uncertain". He says it "will lean pretty heavily toward them having a strong hand." (https://www.readingpokertells.com/faqs/timing-tells/)
- **Low-stakes confirmation:** Fitzgerald: "most low-stakes players have a really hard time pulling off the extended Hollywood routine on the river when they're bluffing. When they take forever and then move all in, I'm heavily inclined to put them on a value hand." (https://www.poker.org/poker-strategy/6-poker-reads-you-can-make-without-seeing-your-opponents-cards-afZQC4Q0kikT/) A 2+2 list of strength tells starts with "waiting a few seconds and then betting big". A 2+2 strength tell from the same thread: "Counting out the call first, then adding the raise amount after."
- **Related, and more reliable than raw time: hesitation while making the bet.** Elwood: "Hesitations and pauses, when associated with a significant bet or raise, will be highly associated with relaxation and strong hands." Examples: stacking chips for a while, cutting out a call and then raising, or announcing "bet" or "raise" and pausing before naming the amount. (https://www.pokernews.com/strategy/reading-poker-tells-video-hesitations-when-betting-or-raisin-24285.htm) Caveat: "some players are fully capable of doing this with bluffs".

### T3. Preflop raiser checks the flop instantly → not air (Grade B+)
- **Cue:** The preflop aggressor checks immediately on the flop.
- **Meaning:** "Immediate flop checks from pre-flop raisers will mostly be useful for knowing they are unlikely to have air." With air the raiser would at least think about a c-bet. "For your average amateur player, though, this pattern skews more towards very strong hands" (a trap). The example is from $1-2: A♠K♦5♣ flop, the raiser's instant check = AK, AA or KK more than KQ or QQ. (https://www.readingpokertells.com/faqs/quick-flop-check-pre-flop-raiser/)
- **How to use it:** Don't stab at the pot with air. Bet thin value with care.

### T4. Immediate large bet, instant raise, or instant 3-bet → skews to bluffs or weaker hands for amateurs (Grade B)
- **Elwood:** "an immediate large bet is polarizing ... but this will tend to skew towards bluffs, especially for a more amateur player". One reason is that amateurs "can feel 'painted into a corner'" when a draw misses, so they fire impulsively. Preflop: "These factors lead to more immediate 3- and 4-bets skewing weaker." (https://www.readingpokertells.com/faqs/timing-tells/)
- **2+2 field report:** weakness tells: "instaraise or instabet when checked to". Note the counter-report in the same thread: "when they're out of position, insta donking is a sign of strength. Almost as if they know the weakness tell and are trying to use it to rep a bluff." (https://twoplustwo.com/Live-No-Limit-Holdem-Cash/13cye/list-your-Low-limit-tells)
- **Exception:** An *experienced* player's instant bet can mean strength. Elwood describes one river bet made "in a fraction of a second" that he read as strong because a skilled bluffer would have used normal timing.
- **Bottom line:** An instant bet in position after a check leans weak. An instant OOP donk is mixed. Calibrate per player.

### T5. Quick call of a preflop 3-bet or 4-bet → JJ or QQ (Grade B+)
- **Elwood:** "Pre-flop, for many players, an unusually quick call of a 3-bet or a 4-bet will make it likely that the player has QQ or JJ. These are hands that many players consider too strong to fold, but also too weak to reraise with. With all other hands, including AK, most players will at least consider folding or reraising." (https://upswingpoker.com/poker-tells-live-common-list/)
- **Field report (2+2):** "Cold calling a 3 bet is very very often JJ or QQ from the middle age crowd and up".

### T6. Long pause, then a check → vulnerable or weak hand (Grade B against nits, C in general)
- **Elwood ($1/$2):** A player who checks and calls the flop, then "takes like ten seconds to check" on a blank turn, usually holds a medium pair. With top pair or better he would check in about two seconds. Use it "mainly ... against the most nitty players", the ones you can bet off a hand. He warns, "Don't use this tell generally". (https://www.readingpokertells.com/2012/11/poker-tells-at-live-1-2-no-limit/)
- **Why:** "a player with a vulnerable hand can have an incentive to want to seem like they considered betting or raising, so as to try to discourage an opponent betting." Slowplayers keep "normal and 'in flow' timing". (https://www.readingpokertells.com/faqs/timing-tells/)

### T7. Instant check from the first player to act right after the card → maybe a trap; last to act → relief (Grade C, baseline-dependent)
- **Elwood:** "An immediate (and by immediate I do mean immediate, as in a second or less) check from a player first to act would probably arouse my suspicion." This only applies to someone who "usually takes longer to check when he is weak". Also: "An immediate check from a player who is last to act is not as worrisome. Oftentimes the player last to act is just grateful to have gotten a free card". (https://www.readingpokertells.com/2011/01/checking-quickly-vs-taking-a-long-time-to-check/)
- **Conflicting read:** Torelli read his opponent's turn "snap-check" as "he didn't like the turn" (that player then check-called). (https://www.pokernews.com/strategy/alec-torelli-2023-wsop-main-event-run-part-3-45057.htm)
- **Bottom line:** An out-of-position caller who checks to the raiser is usually just checking procedurally, so a quick check tells you little. It means something only when it differs from his usual pace. A "check in the dark" was listed as weakness on 2+2.

### T8. Tank, then call → slightly vulnerable, but the weakest timing tell (Grade C)
- **Elwood:** "Delayed time to call: This is probably the weakest timing pattern overall. It does skew toward vulnerable hands ... But it's also true that sometimes slowplayers of strong hands will put on an act of uncertainty". (https://www.readingpokertells.com/faqs/timing-tells/)
- **Fitzgerald on the button:** "Recreational players might take their time on the button, but they usually end up calling. Sometimes, the only thing they're deciding is how long they should take before calling."

### T9. Timing tells that identify *player type* (use these to sort players, not to read single hands)
From Fitzgerald (poker.org link above):
- Struggling with routine preflop decisions (more than 3-5 seconds) usually means "a pretty casual poker player".
- Waffling on most turns and rivers suggests a loose preflop range and calling-station tendencies: "you need to start targeting that player".
- Tanking and then folding on the button against an open is "rarely" a recreational habit. It marks a thinking player who considers 3-bet bluffs.
- Folding instantly after his own aggressive action (a 3-bet, then an instant fold to a 4-bet) shows he can bluff.

---

## 2. Verbal tells (ranked by reliability)

### Elwood's framework (from *Verbal Poker Tells*, 2014)

The book's chapters are the categories (table of contents at https://www.readingpokertells.com/products/verbal-poker-tells/):
- **Deception and truth-telling:** weak-hand statements, strong-hand statements, "Truthful strong-hand statements from bettors", "Bluffers who use strong-hand statements", false tells.
- **Misdirections:** excuses that explain an action away.
- **Defensive statements:** talk meant to slow the action down.
- **Significant-bet verbal patterns:** talkativeness vs silence, loose and emphatic speech, laughing, irritation, uncertainty, goading, breathing and coughs, how fast he answers, "I'll show you", last-second statements meant to encourage or discourage a call, and more.
- **General verbal patterns:** statements while checking or calling, comments about board cards, sudden silence when new cards arrive, immediately asking "How much is it?", calling for cards, and probes made with action still to come.
- **Information-gathering:** "Will you show if I fold?", direct questions about hand strength, "What do you think I have?", asking about chip stacks.

His three-line general theory (https://www.pokernews.com/strategy/poker-tells-general-theory-attention-grabbing-behaviors-1-21128.htm):
- "Early-hand talking, when the pot is small, will mostly come from players with weaker hands"
- "Later-hand talking from non-aggressing players (i.e., callers and checkers), will also tend to indicate weaker hands"
- "Later-hand talking from players making significant bets, when the pot is larger, will tend to indicate stronger hands"

It applies mainly to talk nobody asked for: "if a player is prompted to talk (e.g., asked a question or otherwise engaged), that player is more likely to talk, making it less meaningful".

### V1. A big bettor says something that weakens his own range → strong (Grade A-)
- **Cue:** After a significant bet he says "I'm just on a draw", "I might be bluffing", "I don't have the flush", "I don't think you have anything", or (when you don't snap-call) "Whew, I was afraid you'd snap-call!"
- **Why:** Bluffers won't take strong hands out of their own range. Elwood: "A weak-hand statement, when said by a player making a significant bet, strengthens that player's range." "I don't think you have anything" is an *indirect* weak-hand statement: "he is indirectly stating that he himself does not need a strong hand to bet." (https://upswingpoker.com/poker-tells-live-common-list/) A reader email he published: "players betting strong hands are fine eliminating strong hands from their range (e.g., 'I don't have quads') whereas that's something bluffers hardly ever will do." (https://www.readingpokertells.com/2018/12/email-from-reader-favorite-most-useful-poker-tell/)
- **Strength of the pattern:** "you should know to pay attention when someone makes a statement that weakens their range, because it'll almost always turn out to be a strong hand. This is true even with joking statements" (https://www.readingpokertells.com/2016/01/bet-sizing-and-speech-including-weak-hand-statement/). In the Kassouf study: "the more weak-hand statements there were, the more likely it became that he really did have a strong hand." (https://www.readingpokertells.com/2017/06/wsop-prep-some-poker-tells-from-the-world-series-of-poker/)
- **Field report (2+2):** "Anything which sounds like it would weaken our opponent's hand and / or sounds like a challenge for us to call is ALWAYS a strong hand." The poster's example: after a club river, the bettor said "I just don't think you have anything" and showed a rivered full house.

### V2. Goading, irritation, or a rude "no" from a big bettor → strong (Grade A-)
- **Examples of goading:** "I dare you to call me." "I know you're folding." Elwood: "Goading from a bettor is a very reliable tell of strength". "Bluffers will usually be quite conciliatory in their mannerisms." (https://www.pokernews.com/strategy/wsop-tells-looking-for-patterns-william-kassouf-speech-play-26077.htm)
- **Irritation:** a bettor who shoves and says "What's taking you so long?". Elwood: "Bluffers generally don't want to express irritation or anger because they don't want to risk agitating an opponent". (Upswing link above)
- **"Will you show if I fold?"** "Negative responses to this question are more meaningful than affirmative responses. Negative responses are more likely to be indicators that a player has a strong hand." A "yes" means little. (https://www.pokerstrategy.com/news/content/Excerpt-from-Verbal-Poker-Tells_88642/)
- **The reversal:** irritation from someone who *isn't* betting big ("Come on, what's taking so long?" while waiting) "will be tied to weak hands and defensiveness."
- **Caro, on tone:** "Hostile or goading speech generally means a strong hand." (https://www.poker1.com/archives/1333/tuesday-sessions-32-talking-tells-destroy-opponents)

### V3. Defensive talk from a checker or caller → weak or medium (Grade A-)
- **Cue:** While checking, or waiting for you to act: "Be careful", "Don't bet, I'm calling", "How big is your ace?", "I'm calling anything".
- **Elwood:** "Non-aggressors who are talking are unlikely to have strong hands. This is especially true for statements that seem intended to put up an obstacle to an opponent's action." A slowplayer "has an instinct to be quiet". (https://www.readingpokertells.com/2014/02/excerpt-from-verbal-poker-tells-general-verbal-behavioral-tendencies/) Also: "We've all seen players check on the river and say something like 'Be careful' or 'Don't bet, I'm not calling' or the like. Almost all cases of this type of talking will be defensive."
- **How to exploit it:** Bet thin for value. Bluff the ones who can fold.

### V4. Explaining a bet ("misdirection") → strong (Grade B+)
- **Cue:** A reason offered for the action other than hand strength. "Everybody checked? I'll bet." "Oh, is Johnny raising again? He's always raising. Let's raise it up." "There are four of us? I bet."
- **Elwood:** "When a bettor offers an excuse for an aggressive action, they're often holding a strong hand." And in reverse: "A player who gives a reason for checking other than a weak hand may, in fact, be weak." (https://www.readingpokertells.com/faqs/explaining-bet-or-other-action/)
- **Red Chip (Doug Hull), from a $1/$2 game:** "if a guy says something to justify his action, he is doing it to distract from the real reason for the action: his hand strength." He also notes: "People are amazingly truthful at the poker table." (https://redchippoker.com/hidden-poker-table-dynamics/)

### V5. A "speech" or loose talk with a big late bet → strong; bluffers go quiet (Grade B+)
- **Elwood:** "The large majority of talking heard from players making big river bets is heard from players with strong hands." "It will generally only be experienced players, or verbally tricky players, who are willing and able to talk when making a big bluff." Classic speech: "How much did you make it? Only $50? Okay, I'll go $200." (excerpt link above)
- **Field report (2+2):** "unless the guy never shuts up, literally all talking is strength". Also: "Speech particularly stuff like 'I gotta do what I gotta do' is strength". "The old I guess it's time to go home often means a ton of strength".
- **Caveat:** For a non-stop talker, talk is his baseline and means nothing. The signal is a *change*.

### V6. Chatter or joking early in a small pot → discount AA/KK and sets (Grade B)
- **Elwood:** "Players who have been dealt A x A x and K x K x, or players who flop especially well, are almost always silent, even when these players have shown themselves fully capable of talking with weaker hands in the same types of situations." Preflop, talking "will serve to make A x A x, K x K x, Q x Q x, and A x K x-suited less likely." (https://www.pokernews.com/strategy/poker-tells-general-theory-attention-grabbing-behaviors-1-21128.htm)
- **How to use it:** 3-bet a chatty raiser a little lighter. Barrel a chatty caller more.

### V7. Sudden silence from a talker when the cards land → he hit (Grade B)
- **Cue:** A player who has been chatting goes quiet and focused when the flop or a new card comes.
- **Sources:** Listed in Elwood's chapter list ("Sudden silence when new cards arrive"). Summarized by Caro: players who hum, whistle or chatter constantly give no tells "until they suddenly stop. A sudden silence or break in a familiar habit usually means the player just saw something good and is now concentrating." (https://smartpokerstrategy.com/chapter-5-of-caros-book-of-poker-tales-by-mike-caro-the-sounds-of-tells/) Jonathan Little: "The player who talks constantly about everything suddenly goes very quiet on the river when they have the nuts." (https://pokercoaching.com/blog/live-poker-tells/)
- **Counter-case (Elwood):** a talkative raiser who went "completely quiet and seemed uncomfortable" during a floor ruling, then folded AT. Silence that comes with *discomfort* is a different signal from silence that comes with *focus*. (https://www.readingpokertells.com/2012/03/silence-in-previously-talkative-guy-equals-discomfort/)

### V8. Exclamations about the board ("Diamonds again!", "Wow, look at that") → not strong (Grade B-)
- A player who just made the flush stays quiet; spontaneous comments come from people with nothing to hide. Source: a summary of Elwood's points (https://www.befreed.ai/podcast/verbal-poker-tells-table-talk), consistent with his rule that "Ostentatious behavior" weakens a range.

### V9. "How much is it?" asked immediately, then a call → good but not great (Grade B)
- **Elwood:** "An immediate 'How much is it?'-type question makes the strongest hands less likely." Preflop this points to "JJ and TT, or even QQ" rather than AA or KK. "if they end up raising, that's a different story and will tend to indicate a deceptive act with a strong hand." (https://www.readingpokertells.com/faqs/immediately-asking-about-bet-amount/)
- **Caro:** "Players who ask for any clarification of the rules before they raise are legitimately strong." (Caro's Book of Tells, "The Sounds of Tells", https://pokerbooks.lt/books/en/Caros_Book_of_Poker_Tells.pdf)

### V10. A sigh, shrug, or sad tone with a bet → strong (Grade B-)
- **Caro:** "Players sigh only if they hold strong hands. Any player who accompanies his bet with a sigh is performing the equivalent of shrugging his shoulders." "If he chirps the words 'I bet,' as if his hand obviously merits a bet, call." (Sounds of Tells, link above) Caro's shrug-with-bet tell is rated 93/90/80.
- **PokerNews (Ashley Adams):** "An audible sigh, before betting, often indicates true strength." This is "one of the tells that many good players know", so expect it to be reversed by better players. (https://www.pokernews.com/strategy/seven-considerations-when-bluffing-or-when-facing-a-bluff-29616.htm)

### V11. Questions (mixed value, grade by type)
- **"Will you show if I fold?" asked by your opponent → he is probably folding (B).** "a person who asks this question is usually planning on folding." (pokerstrategy excerpt above)
- **"How much do you have behind?" or "Can I see your chips?" → disputed (C).** One 2+2 poster: "They are beyond nutted." Others replied: "Good players ask this question whenever they dont know", and set-miners or chasers ask to price implied odds. One added that it is only reliable "if they are the aggressor preflop and carry the lead post flop".
- **Asking the bettor "You got X?" to fish for a weak-hand statement (an active technique).** Elwood: ask about "a decent-but-not-very-strong value hand", because "Asking about a decent-but-not-very-strong value hand more easily passes below the radar" and "you should try to pick a medium-strength value hand that's close to what you have." Use it rarely, in big pots, and only on talkers. (https://zacharyelwood.substack.com/p/thoughts-on-inducing-weak-hand-statements)
- **Other probes Elwood uses:** "What do you think I have?" Strong players tend to name a weak hand for you; bluffers sometimes name a strong one. "You're pretty quiet; makes me think you're bluffing." (https://www.pokerstrategy.com/news/world-of-poker/Poker-tells-expert-Zach-Elwood-answers-your-questions_85058/)

### V12. Strong-hand statements ("I have the nuts", "I'm not bluffing") → ignore (Grade D as a signal)
- **Elwood:** "Strong-hand statements are hard to interpret. Both players with strong hands and weak hands are capable of making strong-hand statements." For constant talkers, "His strong-hand statements are rampant and therefore near-meaningless." (Kassouf article above)
- **Exception (Red Chip, $1/$2):** a player who had already shown classic verbal tells answered "Did you get there?" with "Yes I did, I got there, sorry buddy" and showed the nut flush. Long, confident, immediate answers from a player with a record of truthful talk can be trusted.

---

## 3. Chip handling and physical tells (ranked by reliability)

A general warning first. Slepian 2013 found faces misleading and arm motions mildly informative (see section 0). Elwood calls the movie-style tells (bluffers stare you down, trembling hands) misconceptions or "very impractical" (https://www.readingpokertells.com/2010/05/three-major-misconceptions-about-poker-tells/). The physical tells that pay most at low stakes happen **while players think nobody is watching**: the moment a card lands, and while they wait to act. Caro: "Players seldom act at the moment the cards arrive, because they don't think they're being observed; they think you're also watching the cards." (https://www.poker1.com/archives/8310/some-of-my-favorite-poker-tells-part-1)

**Practical consequence: when the flop, turn or river is dealt, watch the players, not the board.** The board will still be there.

### P1. A glance at his own chips (or at your stack) the instant the card lands → it helped him (Grade B+; Caro's estimate is A)
- **Cue:** A quick look (under a second) at his chips, a touch of his chips, or a look at your stack, then back to the board.
- **Why:** Caro: "The glance shows psychological preparation to bet." It is "an automatic and instinctive reaction, not an act." (poker1 link above)
- **Reliability:** Caro's Tell #16 ("Great flop, better make sure my chips are still here") is rated **98% / 96% / 90%** (weak/average/strong players); Tell #15 (the same tell in stud) also 98/96/90. Dara O'Kearney: "if they look to their chip stack it's pretty much guaranteed strength" (http://www.pokerplayer365.com/poker-strategy/dara-okearney-telling-the-story/). A 2+2 poster, overstating it: "When the flop comes out, if they hit it, they subconsciously either look at their chips or touch them. Its never faked and never wrong. Vs certain villians you can basically cbet bluff with 100% success rate." Jonathan Little on looking at *your* stack: "Stack-glancing is the tell that gives away recreational players most clearly in my experience". A recreational player with a weak hand "simply does not care how many chips you have."
- **Exploit:** Don't c-bet bluff into a player who glanced at his chips. Do c-bet into a multiway pot where nobody did.
- **Caveat:** O'Kearney: "With the classic tells so widely known now, it's pretty easy to, say, look at your chips quickly when you want to bluff". Tell-aware players can fake it; recreational players rarely do.

### P2. Defensive chip handling while waiting for you to act → weak or medium; a raise is unlikely (Grade B+)
- **Cue:** While you decide, he reaches for chips, holds them, riffles them, cuts out a call, or rests a hand on or near his stack. Sometimes he starts pushing chips forward before you bet ("beating you into the pot").
- **Meaning:** He wants to discourage your bet. Elwood: "When a player holds a strong hand, they want to give no impediment to your bet, no matter how small." At $1/$2: "even if this tell is only 75% reliable, that's still a great reason to carry through on a bluff that's already got a lot of logic behind it; in my experience, though, this tell is more reliable than that for most players." (https://www.readingpokertells.com/2012/11/poker-tells-at-live-1-2-no-limit/)
- **Caro, Tell #45** (looking at the bettor while grabbing chips): **97% / 91% / 73%**. Tell #38 (reaching for chips while staring at a missed draw): 93% / 84%.
- **What it predicts:** "In no-limit games, however, defensive chip handling will more often be followed by a fold." (https://www.cardschat.com/poker/strategy/poker-tells/) The surest use: "This behavior makes raises much less likely. The key practical value is being more comfortable making thin value bets and being less worried about a raise." (https://www.readingpokertells.com/faqs/defensive-chip-behavior/)
- **Subtle versions** (Upswing, link above): riffling chips before checking; a hand drifting onto the rail near the chips after a check; staring hard after a check.
- **Dissent (2+2):** "A bunch of people have heard of this and will do the 'count out some chips and then decide to check' move intentionally." Some players also fiddle with chips constantly. This is a baseline problem, so check what each player normally does with his hands.

### P3. Eyes when the board comes: looking away = strong, staring = weak (Grade B+)
- **Look away:** Caro Tell #28 (looks at the flop, then immediately away): **96% / 94% / 77%**. "This is a tremendous hold 'em tell." Tell #26 (looking away while you bet): **98% / 92% / 80%**. "players who look away from the action are more dangerous than those who watch or look at the bettor."
- **Stare:** Caro Tell #32 (eyes stay on a flop he doesn't like): **72% / 65% / 55%**. Elwood at $1/$2: "players who connect well (like top pair or better) tend to look away from the board when the cards come out." The reason: "There's an instinct to 'hide their treasure'". He uses this to decide on c-bets in multiway pots: "the amount of staring going on by my opponents made me feel safer." O'Kearney: "opponents tend to stare at flops they missed ... and to look away quickly from flops they hit". He adds two details: "Some inexperienced players will dwell briefly on the card that improves them before looking away." "On connected boards, when the eyes scan left to right more than once, it's usually an indicator that the villain has some sort of straight draw or occasionally even a made straight."
- **Caveat:** "Good players are capable of staring consistently at the flop whether they hit or not." Use this "for determining fairly borderline situations".

### P4. Looking at hole cards (preflop): a long look = weak; a quick glance and away = strong (Grade B+)
- **Elwood:** "Players who look at strong hands tend to look away quickly ... This accounts for the common tendency of players to look at pocket aces and immediately put them down." Use it preflop: if limpers stare at their cards, "raise pre-flop lighter than you normally would". If a late-position player stares and then raises, "call him or 3-bet him lighter". (https://www.readingpokertells.com/2012/11/poker-tells-at-live-1-2-no-limit/)
- **Jonathan Little:** "Players holding strong hands genuinely look at their cards less ... there are some players who do this literally every single time".
- **Bonus:** Watch the players to your left look at their cards before you act. 2+2: "Another thing i look for before i act is looking to my left because players often telegraph if they are folding and often will be counting out chips to call or raise."

### P5. Rechecking hole cards (Grade B+ for "no made flush"; context decides the rest)
- **The flush-board rule:** A recheck when the board shows a suit almost always means **no made flush**; he is checking whether he has a card of that suit. Caro Tell #13 (monotone flop, player rechecks): **90% / 85% / 75%**. "this tell lets us know almost for sure that our opponent doesn't have a flush." It also argues against two pair or trips, though "This latter conclusion is a bit dangerous". (Caro PDF; https://www.poker1.com/archives/32722/flop-diamonds)
- **When it means a flush draw** (Robert Woolley, a $1/$2 grinder, PokerNews): "Most recreational players don't memorize the suits of their cards." Players remember color. "If a player's hole cards are the same color (red or black), he'll tend to recheck them when the board has two cards of the same suit in that color. If his cards are of different colors, however, he'll usually check them only when the board has three of a suit in that color on the flop or turn." He adds: "the 'suit check' is intended to determine whether they have a flush draw, not whether they have a made flush."
  - **Rechecks on a two-tone flop:** may hold two cards of that color, so he could have a flush draw.
  - **First recheck when the third suited card lands:** usually one card of that color, or none. He has no made flush; at most a one-card draw.
  - **No recheck when the flush card lands, after earlier rechecks:** he already knew. He may have it.
  (https://www.pokernews.com/strategy/strategy-vault-does-your-opponent-have-flush-how-to-tell-32041.htm)
- **Exceptions:** Some players memorize suits. Some recheck a made flush "to reassure themselves". A tell-aware minority fakes the recheck ("this species of player is relatively rare in low-stakes games"). A reader in Elwood's comments: "I routinely check my cards when the third of my suit makes my flush as a false tell".
- **The reverse inference (Elwood):** An inexperienced player who never once rechecked on a four-diamond river, then bet, was more likely bluffing with a suited non-diamond hand. "Most players, even good ones, don't easily remember their suits, if their cards aren't suited." (https://www.readingpokertells.com/2013/07/no-rechecking-of-hole-cards-on-flushy-board-helps-define-opponents-range/)
- **Rechecking around a bet (Elwood):** "For players who are waiting-to-act or who end up checking, double-checking hole cards will generally indicate weak hands." "For players who have just made a significant bet, double-checking hole cards will generally indicate relaxation and a strong hand." A recheck right before the bet, done openly, is the strongest version. A quick peek as the card lands is "much less meaningful". (https://www.readingpokertells.com/faqs/double-checking-hole-cards-before-bet/)

### P6. Shaking hands from a normally steady player as he bets → strong (Grade B: reliable when you see it, but rare)
- **Caro:** "That shaking is never a sign of nervousness over a bluff ... That shaking is almost always an uncontrollable release of tension." "Suddenly shaking hands are almost always involuntary, not acted. Some players shake all the time." (https://www.poker1.com/archives/8965/mike-caro-poker-word-is-shake) Tell #10 is rated **99% / 95% / 92%**. Bluffers, by contrast, "become rigid."
- **Torelli:** shaking "is indicative of a strong hand. That's a release of tension. They usually have a very good hand." (https://awesomeatyourjob.com/514-how-to-make-more-winning-decisions-with-alec-torelli/) O'Kearney: "In unsophisticated opponents this is always monstrous strength."
- **Elwood's dissent:** "Mostly true, but just very impractical." Only beginners shake. "Old people's hands shake for a myriad of reasons." He also suggests faking the shake to bluff tell-aware beginners. A 2+2 player reports his hands shake in big pots "regardless of whether or not i have the nuts or am bluffing".
- **Rule:** This counts only if the player was **steady earlier in the session** and shakes **while betting**, not while calling. Adrenaline shakes in someone who always shakes mean nothing.

### P7. Freezing after a bet (still body, tight grip, held or shallow breath, looking down) → bluff; loose movement → strong (Grade B)
- **Elwood:** "When animals are in danger, they freeze up." The stillness shows in "the hands, the eyes, or the chest". "A player's breathing may be more shallow, less frequent, or may even stop altogether for a while." "Stillness of a player's legs and feet can be very meaningful". (https://www.pokerstrategy.com/news/content/Excerpt-from-Reading-Poker-Tells-by-Zach-Elwood_79359/)
- **Repetitive habits that stop:** "if you see someone who has repetitive behavior (leg shaking, chip shuffling, etc.) and it stops suddenly, this means that person is anxious." You can provoke it: "if they're constantly shuffling their chips, and I start to subtly stack some chips up as if considering a call, they might stop". (https://www.readingpokertells.com/2012/03/repetitive-body-movements-and-stillness/)
- **A tight grip on the cards:** one aggressive player bluffed holding his cards in "a very still, very tight grip" (a "tense claw"), and riffled chips loosely when value-betting. (https://www.readingpokertells.com/2011/07/bluffing-and-hand-tension/)
- **Looking down while betting:** "When someone bets with a weak hand, there is often a tendency for the bettor to look down for a moment as they're betting, or right after they complete the bet." (https://www.readingpokertells.com/2010/08/most-useful-tells-in-limit-poker/)
- **Caro on breathing:** "One nervous clue to bluffing is very shallow breathing or even the holding of breath." Also: "there's an overwhelming tendency for players to appear calm when they're bluffing."
- **Caveat:** "Most decent players will have it as their general strategy to stay very still and unreadable after betting, no matter the strength of their hands." Stillness means something only against a baseline of loose movement in that player's value bets.

### P8. Eye contact (Grade B while he waits to act; C after he bets, because players split)
- **Waiting to act:** a player who looks at or stares at the bettor is weaker. Caro Tell #34 (watching the bettor): **70% / 65% / 58%**. Tell #53 (head turned away while the eyes secretly track the bet): **100% / 94% / 85%**, meaning he is "hungry for this bet". Tell #54 (head turned away, hand moving as if to fold, eyes on the bet): **100% / 96% / 90%**, a very strong hand. Elwood: "For players who are waiting to act, eye contact is more associated with vulnerability and weaker hands." (https://www.readingpokertells.com/faqs/eye-contact-other-eye-tells-in-poker/)
- **After a big bet, the sources disagree:**
  - **Elwood (the majority pattern for recreational players):** "Players betting strong hands will tend to look more at opponents, due to being relaxed. These same players, if they're betting weak hands or bluffs, will tend to avoid eye contact". "Most bluffers will avoid eye contact, and avoid anything that could potentially attract a call." He calls the idea that bluffers stare you down a misreading of Caro, which "is probably responsible for a lot of lost money."
  - **Jonathan Little (the opposite):** "A player staring at you after making a big bet can often mean they are bluffing".
  - **Elwood's resolution:** both patterns exist. Pius Heinz stared while bluffing and looked down while value-betting; Elwood found that "useful about 80% of the times I noticed it" (https://www.readingpokertells.com/2011/11/poker-tells-at-2011-wsop-final-table-pius-heinz-eye-contact-tell/). Quality matters as much as direction: "More loose, dynamic, and unrestrained-seeming eye movements will be associated with stronger hands, while more static, still, and tense eye movements will be more associated with weaker hands."
  - **Field report (2+2):** a passive caller bet the river "leaning in and looking at me" with KTo as a bluff.
- **Rule:** Default to Elwood's pattern for an unknown recreational player, then confirm per player at showdown.

### P9. How the chips go in (Grade C until you calibrate it on that player, then B+)
- **Caro (strong-means-weak):** Tell #47, chips flung forward with a stiff arm and extra fingertip force: **98% / 94% / 80%**, a bluff. Tell #49, flinging the bet: 87 / 71 / 54. Tell #46, gently sliding chips in: **79% / 71% / 63%**, strong. "Mostly, players who bet softly have the goods." He adds: "Some players always use the same betting move no matter what."
- **Jonathan Little agrees:** "a player who is bluffing will tend to throw their chips with some strength". "a player making a value bet will often do so in the most humble of ways".
- **Elwood disagrees on the population default:** two opposite tendencies exist. "I think that most players exhibit the second tendency much more often than the first" (the second being forceful and quick when value-betting, gentle when bluffing). "most players will fall into one of the above two categories" (https://www.readingpokertells.com/2011/04/betting-movement-tells-betting-forcefully-vs-betting-gently/). His examples include a player who riffled and played with chips before value bets but bluffed by "'confidently' pick[ing] up a stack of chips"; for that player "this tell was 100% reliable as far as I could tell" (https://www.readingpokertells.com/2011/06/some-tells-in-a-5-10-no-limit-game/). Another bluffed with "a little quick upward flourish" with his arm off the table, and value-bet "slowly and thoughtfully, with his arm kept low".
- **O'Kearney lists four motions:** "The classic move forward and place/drop"; "The aggressive throw/spray"; "The slide"; "The stalled release ... (generally a sign of weakness)". He concludes: "if you look long enough you'll see almost every possible combination".
- **Research:** In the Slepian study, smoothness of the push predicted hand quality best (r = .29).
- **Denomination tells (2+2, docvail):** "WEAK - making big bets with smaller denomination chips, rather than larger denominations." "WEAK - mix-and-match denomination bets." "WEAK - slamming a multi-chip bet down on the table". "STRONG - a weaker player using two hands to push out a big bet." Another poster: "Players just grabbing a random large stack of chips and throwing them in are usually strong."
- **Rule:** Record each player's motion on the hands he shows down. Once you have one bluff motion and one value motion that differ, the tell is worth a lot. Until then, ignore it.

### P10. Posture changes: sitting up or leaning in after being disengaged → interested (Grade B-)
- **Caro:** Tell #17 (a disengaged player suddenly leans forward and looks at his cards): **77% / 65% / 55%**, "unconsciously preparing to get involved". Tells #5 and #6 (leaning back, arms folded, looking uninterested) are rated 90/85/78 and 88/78/68 for "this pot isn't very important to him".
- **Jonathan Little:** "I have picked up on opponents sitting up straighter or leaning forward on the flop before a single bet has been made, and used that information to check a hand I would otherwise have bet for value." "What you can get from this read in almost every case is that a bluff won't really work".
- **Field report (2+2):** "People busy eating tend to play strong hands and are rarely bluffing".

### P11. Card protection (Grade C)
- **Caro, Tell #22:** a closely guarded hand is strong, **90% / 80% / 70%**. "The governing truth is that closely protected hands are usually strong." He warns: "some players guard all hands."
- **Elwood:** "slamming a chip down on the hole cards" early in a small pot is an attention-grabbing behavior, which points weak (https://www.pokernews.com/strategy/poker-tells-general-theory-attention-grabbing-behaviors-2-21154.htm).
- **PokerListings:** "Some players fall for the trap of protecting only if they're strong."
- **Rule:** It is worth something only if he sometimes protects and sometimes doesn't.

### P12. Hand over the mouth while betting → leans bluff (Grade C)
- **Caro, Tell #11:** **71% / 62% / 57%**. This is his one tell with field data: in a 1980 lowball study of "61 clear hand-near mouth instances", "In 44 cases, the bettor was called, but won the pot only 12 times." He calls the evidence "only moderate".

### P13. Neck pulse (Grade C)
- **Elwood/Goffi:** "A visibly elevated neck pulse can point toward bluffing", but "Recreational players may get excited with both strong hands and bluffs". The read works better against experienced players. (https://www.readingpokertells.com/faqs/neck-pulse-tells/)

### P14. Reaching to rake the pot before the opponent decides → strong (an act to provoke a call) (Grade C)
- **Caro, Tell #50:** **64% / 58% / 52%**. "He's trying to lure a call by using such strange behavior that his opponent will become suspicious."

---

## 4. Bet sizing and betting patterns (ranked by reliability; the strongest information at these stakes)

Context: Upswing's Jake Godshall writes, "Adjusting to sizing tells, both preflop and postflop, is perhaps the single most important exploitative adjustment you can make at low limit live poker." (https://upswingpoker.com/preflop-sizing-tells/) The root cause, per Bart Hanson: "Many recreational player that have hands that are strong but can get drawn out on tend to size their bets a lot larger because they do not want the pain of a bad beat." (https://crushlivepoker.com/articles/weak-bet-sizing-tells)

### S1. Big turn or river bet from a passive recreational player → value; don't pay it off (Grade A)
- **Red Chip (Ed Miller's "Don't Pay People Off"):** "Do not pay off large turn or river bets unless you have a very strong hand." "But against the typical, passive low-stakes player, their big turn or river bet will invariably mean they are holding a monster." (https://redchippoker.com/poker-tips-for-new-players/)
- **Ed Miller, "unforced bets":** a river bet by a player who could have checked to showdown is not procedural, and "unforced bets tend to skew toward very strong ranges of hands. These are the bets you should refuse to pay off." "Be more worried about big bets in small-stakes games than small bets." (https://www.cardplayer.com/poker-news/20651-poker-strategy-with-ed-miller-beware-of-unforced-bets)
- **Bart Hanson:** "Most opponents, especially at the lower levels, are incapable of three barrel bluffing or value betting thin when the pot is large." The same players check back medium hands: "this type of opponent will only bet his monster hands and check back all of the holdings that we beat." (https://crushlivepoker.com/articles/river-play)
- **Kat Martin (Red Chip):** some Vegas $1/$2 regulars, asked when they were last caught bluffing, "would have to name a year." (https://redchippoker.com/avoid-and-exploit-common-1-2-mistakes/)
- **Elwood:** "there are a lot of very passive players at lower stakes who only make big bets when they have strong hands."
- **Data floor (online, so live recreational players likely bluff even less):** in Upswing's database, multiway-to-river bets of about 50% pot were bluffs only **9%** of the time against a GTO figure of about 25%. Block bets were **7%** against about 18%. Heads-up rivers were underbluffed by 6-12 points at every size. Their summary: "People just don't bluff enough." (https://upswingpoker.com/3-cash-game-exploits-regs-backed-by-data/)
- **Exception:** "Even in an entry-level game such as live $1/$2, you will come across players who really like betting, and betting large." Against those players, call down wider.

### S2. River raise, min-raise, or late check-raise → near-nuts (Grade A)
- **Bart Hanson:** "these aggressive actions are almost never bluffs at the mid to low stakes of live No Limit holdem." "in the 10 years of playing and broadcasting professional poker I could not think of a single time where someone had bluff raised the river versus an overbet". (https://crushlivepoker.com/articles/raises-to-overbets) Also: "when someone does raise on the river at the lower or mid stakes the frequency of bluffing is so small" that thin river value bets are "almost like freerolls" (https://crushlivepoker.com/articles/dont-be-scared-to-value-bet-the-river). And: "the frequency of check-raise river bluffing is almost nonexistent." (https://crushlivepoker.com/articles/small-flop-rasies)
- **Kat Martin:** "the number of Vegas $1/2 players who check-raise bluff the river could fit in a phone booth."
- **2+2 on min-raises:** "Min raises on the river is very often the nuts. In fact when was the last time you were raised on the river at low stakes and you were good. Almost never". "At 1/2, a river raise is the nuts the vast majority of the time." (https://twoplustwo.com/Live-No-Limit-Holdem-Cash/13c3n/Top-pair-top-kicker-gets-min-raised-on-the-river; in that hand the min-raiser held AA against TPTK.) "The minraise is rarely a bluff, and it's often the nuts saying 'Please pay me!'" (https://forumserver.twoplustwo.com/32/beginners-general-questions/min-raise-flop-turn-1479036/)
- **Fitzgerald:** "when a low- or mid-stakes opponent raises the turn or river while still leaving chips behind, they usually have a very strong hand. These lines are dramatically underbluffed". (https://www.poker.org/poker-strategy/5-population-reads-that-can-make-you-more-money-at-low-and-mid-stakes-poker-agdPS8C0UUcH/)
- **BlackRain79:** "The Big River Raise Out of Nowhere": after check-calling, "with weak passive bad players at the micros, it is almost always the former [the nuts]". (https://www.blackrain79.com/2018/02/how-to-put-them-on-hand.html)
- **Data (online Ignition sample):** the pool check-raised the river only 3.7% of the time it faced a bet. "River check-raises from this pool are almost never bluffs by weight of numbers alone." (https://anongto.com/blog/ignition-pool-cbet-and-fold-frequencies/)
- **Exploit:** Value-bet thinner, and bet-fold. Against a min-raise the price often forces a call, so make your own river bets sized so that a raise means something.

### S3. Overbets at $1/$2 → the nuts (Grade A-)
- **Kat Martin (Red Chip), on overbets reaching $1/$2 via YouTube vloggers:** "this manifests itself in such bets always being the nuts. Thus a potentially powerful and annoying weapon in the hands of your opponents has been magically transformed into a friendly device that saves you money." (https://redchippoker.com/betting-fashions-in-live-1-2/)
- **2+2:** "At low stakes river overbets are basically always the nuts." The other side: "Most overbets at low stakes live games are from non-sane players, and the hands they show up with are all over the map." (https://twoplustwo.com/Live-No-Limit-Holdem-Cash/13geh/In-terms-of-river-over-bet-bluffing-frequency)
- **Exception:** Young aggressive players and vlog-influenced players who have *shown* an overbet bluff. Kat Martin, joking: "if you've played $1/2 in Vegas recently and observed an overbet that was a bluff, that's nice. Odds are the player in question is a friend of mine."

### S4. Preflop raise size that tracks hand strength (Grade A- once calibrated; at least three players per table do it)
- **Prevalence:** "At a typical $1/$3 live game, there are usually at least 3 players using a highly variable preflop opening strategy based on hand strength." (Upswing, Godshall)
- **The common scheme** (Upswing):
  - **Limp:** weak Ax, weak suited Kx, suited gappers, suited connectors and low pairs, early-position offsuit broadways.
  - **Small raise (2-3x):** offsuit broadways, low-to-middle pairs, middle suited connectors, ATo/AJo.
  - **Big raise (4-5x):** suited broadways, TT-88, ATs-AJs.
  - **Huge raise (5x+):** JJ-AA, AKs/AKo.
  - The pattern in one line: "he raises big when he has great hands, sizes down when he has decent hands, and limps when he has speculative hands."
- **"I hate this hand" sizing (Lappin, live):** "4x means specifically pocket jacks because the player hates that hands". One older player's 2.5x opens were all "marginal (broadway convos and suited connectors)" and his 3.5x opens were all "premium (AQ+ and Tens+)". (https://www.legaluspokersites.com/blogs/reading-bet-sizing-tells/) 2+2: "If a MAWG has been raising normal and all of a sudden open like $25 in a 1/3 games it's very reliable that it is JJ because they hate JJ". "If an old guy raises large preflop and pots it it is guaranteed AA or KK."
- **Oversized open from a limper or passive player → premium pair.** Bart Hanson: "In a $5-$5 game maybe they raise to $20 with a hand like AQ and $40 or more with a pair or very premium holding." (https://crushlivepoker.com/articles/opponents-preflop-raise-sizing) Poker Punx: "a player who hasn't raised a hand in forever all of a sudden opens to an extremely large size, say $50 in a typical $1/$2 game. This player obviously has AA or maybe KK at worst." (https://pokerpunx.com/how-to-properly-structure-raises-and-3-bets-pre-flop-in-small-stakes-games/) On the "$15 open = a pair" idea: the sources support "an odd, larger-than-usual open from a player who varies sizes = big pair (JJ-AA) or AK". Which size marks which pair varies by player and room.
- **Small "sweetener" raise over limpers → small pair or suited connector.** Hanson: "three people limp in and the highjack raises to $40. It is almost guaranteed that this is a pot sweetener raise with a pocket pair or some sort of suited connector. Nine times out of ten when you reraise you will take down the pot."
- **Exploits (Upswing):** "3-bet bluff more often against the small size"; "Widen your 3-bet value range against small and medium sizes"; "Tighten your 3-bet range when faced with a big size"; raise over limps according to how weak or strong that player's limping range is. Set-mine against the big-pair opener; he "will always pay off" (2+2).
- **Caution:** Hanson notes that good players change size for table reasons, not hand reasons: "Adapting to table dynamics is the reason to change preflop raise sizes not hand strength." Before you read hand strength into a size change, check whether the table changed.

### S5. Limp-reraise, cold 4-bet, preflop 3-bets → the top of the range (Grade A- against nits and older recreational players)
- **Limp-reraise by a tight or passive player → AA/KK.** 2+2: "A limp/reraise from a ABC, OMC, nit, weak tight, passive, or scared money player is almost always exclusively KK/AA like 90% of the time, the remaining 10% you can split between AKs and QQ." "Fold. It's just always QQ+, hardly ever even AK unless they can get at least half their stack in pre. Mostly just KK+". (https://forumserver.twoplustwo.com/170/live-no-limit-holdem-cash/dealing-limp-reraisers-1-2-a-1506569/) Another list: "Limp reraise in EP from anything more than a short stack especially if they are older is almost always AA or KK. Sometimes but rarely AK. It's almost never wrong".
- **Two different spots (venice10, 2+2):** An early-position first-in limp-reraise is where "you'll mostly see AA, KK and rarely AK." A mid or late overlimper who re-raises an isolation raise is "often a mid pair, like 77-JJ. The more limpers in front of them, the less likely it is a premium pair."
- **Regional drift (AbqDave, Florida):** "I would say I'm seeing the vast majority of limp/rr with mid-pp, and very few aces or bluffs", and "it's a bluff about 5 or 10% of the time." "Used to be just aces". PokerNews: "There was a time in the not-too-distant past that a player trying the limp-reraise almost always had exactly one hand — pocket aces." (https://www.pokernews.com/strategy/10-more-hold-em-tips-should-you-ever-limp-reraise-25574.htm)
- **Cold 4-bet:** "A cold 4 bet at low stakes is always AA or KK" (2+2).
- **3-bets in general:** Red Chip's Hull and SplitSuit: "most players at $1/$2 and $2/$5 are almost always 3-betting the strongest part of their range." (https://redchippoker.com/3-betting-ruined-poker-podcast/) Hull, about a weak player who showed 95o: "If he three-bets pre-flop he has a very strong hand. It is going to be as narrow as QQ+, and I am not sure there is even AK in there."

### S6. "Same bet" on the turn, or a turn bet no bigger than the flop bet → weak; attack it (Grade A-)
- **Kat Martin:** "the crème de la crème of bet-sizing tells seems almost universal ... It invariably occurs on the turn and is usually heralded by the bettor uttering two simple words: 'Same bet.' Even if the player saying this has only just sat, if I am next to act I am immediately reaching for raising chips." Her explanation: "They bet-fold instead of check-fold". (https://redchippoker.com/avoid-and-exploit-common-1-2-mistakes/)
- **Bart Hanson:** "one tell tale betting pattern that is tried and true is when a player bets the same amount or less on the turn compared to the flop. This is consistent with weakness." The player is trying "to make a bet in position on the turn so that it does not have to face a large river bet." (https://crushlivepoker.com/articles/bet-sizing-patterns) "Anytime you see a player follow up with a bet that is equal to or less than his previous street's raise than his hand is usually not that strong." (https://crushlivepoker.com/articles/evaluating-the-turn)
- **2+2 list of weakness tells:** "betting the same amount or less than double the previous bet on the turn or river". Strength: "exponentially increasing bet size".
- **Caveat (Hanson):** "this does not mean that he will necessarily fold and I would be hesitate to try to bluff him." The best uses are raising for value with a medium-strong hand, raising draws, or his "upfront bet" (lead a blank river). Hull saw one player lead a set and bet the "same bet" on the turn, so the pattern is not universal.

### S7. Donk bets: small = weak made hand or draw; large = value (Grade B; verify per player because the trend is fading)
- **Bart Hanson:** "Small donk bets are typically ½ pot or less, and will typically signify that your opponent has a weaker top pair type of hand, or some sort of a draw." "Large donk sizings ... Your opponent is much more likely to have a strong hand ... It's especially strong when you see a large donk bet into a multiway pot". Caveat: "if it's only a $30 donk bet into a pot of $40 at a $2/$5 game, it can still be a weak donk bet that just used a normal sizing for the game." (https://crushlivepoker.com/articles/responding-to-donks)
- **Kat Martin:** "The medium-strength one-pair type hands are bet small; typically less than half pot ... The big hands invariably fire out a large bet in the neighborhood of at least two-thirds pot." Watch out for a large donk followed by a turn check: "If the board pairs on the turn and the big blind checks, you will frequently be facing a turned boat." (https://redchippoker.com/betting-fashions-in-live-1-2/)
- **Doug Hull (Red Chip, 2018) on the tell eroding:** "A tiny 1/3 pot donk bet on a J53r board? It was like J9 every time." By 2018 he was seeing sets, top two pair and flush draws donk small too: "now this kind of betting pattern will have to be verified on an individual basis." (https://redchippoker.com/betting-trends-the-changing-face-of-donk-bets/) The weak player's thinking, per Hull: "I am probably ahead, but I am not sure. I will bet to find out where I am at". (https://redchippoker.com/hidden-poker-table-dynamics/)
- **2+2:** a big-blind donk of about half his short stack into five players on QJ5 "might as well have passed a note to everyone that said 'fold all one pair hands'".

### S8. River block bets (small leads from out of position) → a medium hand buying a cheap showdown (Grade B)
- **Bart Hanson:** "A lot of bad players put out block bets on the river from out of position to name their price to make sure that they can showdown their hand." "If you are good at hand reading you can really exploit block bets through bluff raising." The catch: "Sometimes players will convince themselves to call anyway so be careful." (https://crushlivepoker.com/articles/facing-river-block-bets)
- **Min-bets after the flop (2+2):** "min-min-pot is usually top pair on a non-flushy riv. (Fish keep the pot small until they are confident they have the best hand)." Postflop min-bets also mark the player as a fish in general.

### S9. Raise size on the flop: a small raise on a wet board = top pair; a big raise = two pair or better "protecting" (Grade B)
- **Bart Hanson:** "Small raises on the flop, especially on wet boards, are almost always indicative of top pairish types of hands." "If they flop big, like two pair plus, especially on wet boards, and choose not to slowplay they will raise big." (https://crushlivepoker.com/articles/small-flop-rasies)
- **Doug Hull (Red Chip), the opposite for one player:** "the Villain likes to make a smallish check-raise with hands he considers strong". His working rule: "a tiny flop check-raise is a big hand." (https://redchippoker.com/betting-patterns-adjustments-poker/)
- **Rule:** These conflict across players, so pin it to the individual. The constant across all sources is that **check-raises at low stakes are value-heavy** (S2). Kat Martin notes that $1/$2 convention is to check-raise strong hands on the flop, and that a turn check-raise after a flush card "will invariably be large enough that we can safely fold".

### S10. A player with two sizes (e.g. half pot vs 2x pot) → the sizes are two hand classes (Grade B once seen)
- **Kat Martin:** one player "had two bet sizes on the flop of roughly 0.5x pot and 2x pot"; "I had seen the hands where he 2x potted the flop and they were all two-pair-plus." She floated or raised his small leads and took them away. (https://redchippoker.com/avoid-and-exploit-common-1-2-mistakes/)

### S11. Passive players' river checks → medium hands checked back; a passive player who bets the river has it (Grade A-)
- **Bart Hanson:** "Lower level players get scared when the pot gets big and are frightened that they may get raised off of their hand when they bet the river. For this reason they often go to showdown with hands that are worth value-betting." So when the passive player does bet the river, see S1. When he checks, a thin value bet into him is cheap, because he rarely raises as a bluff.

### Patterns are fashions: re-check them
Doug Hull: "Betting patterns come in and out of fashion and you must be aware of these changes." Kat Martin: concepts arrive at $1/$2 "via a process of Chinese whispers" from YouTube vloggers, and "many people who are not very good at poker enjoy watching vloggers such as Doug Polk and Andrew Neeme". Brad Owen on vlog meet-up games: "A lot of people show up just to make the vlog and will tend to call lighter and/or try to bluff me more." (https://cardplayerlifestyle.com/poker-lifestyle/andrew-neeme-and-brad-owen-on-the-anatomy-of-a-poker-meet-up-game/) The population patterns above hold best against older and casual players. Younger, online-trained players at the same stakes need individual verification.

---

## 5. Defence: hiding your own tells, and handling false tells

### 5.1 Concrete routines to adopt (ranked by how much information each one plugs)

**R1. Timing discipline (plugs the most reliable leak).**
- **Rule:** before every non-fold action, take the same fixed pause, for example a silent count of three, whether you are snap-calling a draw or betting the nuts. Torelli: "A prudent rule of thumb to not give away any bet sizing tells is to count to five before making any decision." (https://www.consciouspoker.com/blog/poker-bet-sizing-strategy/) A 2+2 regular: "I consciously always pause before I take any action other than folding."
- **Never snap-call.** A snap call caps your range in every observant player's eyes (T1).
- **Big decisions:** take a similar long time whether bluffing or value-betting. Jonathan Little: "If you always think for 15 seconds before a big river bluff but snap-call every time you have a strong hand, you are effectively showing your cards." (https://pokercoaching.com/blog/live-poker-tells/)
- **Folds after your own aggression:** don't fold instantly to a 4-bet or a raise if you want to hide that you can bluff. Fitzgerald: "they could simply take five to 10 seconds before folding."

**R2. One mechanical betting routine.**
- **Announce your action and amount out loud first** ("raise, twenty-five"). It is binding, and it separates the decision from the hand motion.
- **Then push one pre-cut stack with the same hand, the same motion and the same speed every time.** Use the highest denominations that make the amount, every time. That removes the "many small chips" and "mix-and-match" tells (P9).
- Jonathan Little: "commit to one smooth, consistent motion every single time you put chips in the pot". "The routine I recommend to students is simple: before every action, pick up your chips the same way, pause the same brief moment, and then act." (https://pokercoaching.com/blog/poker-face/)
- **Sizing:** use one preflop open formula that depends on position and the number of limpers, never on your cards. Avoid leaks like a "same bet" turn or a block bet with only your medium hands. If your small sizes are always weak, observant regulars will raise them.

**R3. Card discipline.**
- **Look at your cards once, at the same moment every hand.** Phil Gordon's rule is not to look until it's your turn. Then "The less we know, the less we can give away." (https://poker.stackexchange.com/questions/22/how-do-you-hide-your-tells)
- **Memorize both ranks and both suits on that one look, so you never need to recheck** on a flush board. Woolley: "Some players always memorize the suits of their down cards, and never need to recheck them later in the hand. (I recommend this practice to you.)"
- **Protect your cards with the same capper in the same place every hand you play.** That removes any card-protection difference between hands.
- Nicky Numbers (howcast): "You should literally be able to write down your routines at the table." (https://howcast.com/videos/514998-how-to-make-keep-a-poker-face-poker-tutorials/)

**R4. Eyes and body when cards come, and after you bet.**
- **When a card lands, never look at your chips or anyone's stack.** Jonathan Little: "pick a neutral focal point and return to it after every new card, regardless of what the card does for your hand." Better still for you as a reader: spend that moment watching the opponents (section 3). You can study the board afterwards.
- **After any bet, use one fixed post-bet posture.** Hands in the same place (for example clasped in front of your stack or resting on the rail), eyes on the pot or one spot on the felt, no talking, slow and steady breathing. Elwood: decent players' standard is "staring at the pot and keeping still (which is a highly recommended thing to do in my opinion.)" Some players cover the neck (scarf, hoodie, hand) because the pulse is hard to control (P13).
- **While waiting for an opponent to act, keep your hands off your chips and don't stare at him.** Those are the defensive tells you are exploiting in others (P2, P8).
- **Look at your hole cards for the same length of time every hand.** Long looks are weak (P4).

**R5. Verbal silence and a stock reply.**
- **Say only action words during a hand.** No explanations ("everyone checked, so..."), no comments about the board, no "be careful".
- **Have one stock answer to every question** ("Will you show?", "Do you have it?"), such as a neutral "Not sure" or silence. Use it whatever you hold.
- Jonathan Little: "My position on speech play is that the risk almost never matches the reward for most players."
- **Showdown:** table your hand without commentary, and react the same way to wins and losses. "How you react when you flip over a strong hand tells your opponents exactly how you behave when you are not bluffing."

**R6. Stress control, so the routines survive big pots.**
- Play within your bankroll. Brad Owen: "I think the most important thing is to make sure you're properly rolled for the game you're playing." (https://upswingpoker.com/brad-owen-poker-vlog-interview/)
- Tournament Poker Edge on the two styles, "robot" (identical routine) and "overload" (constant varied noise): "The more anxious or nervous you are, the more likely you are to give away a tell". The robot style fails when you "absent-mindedly do Y in a big pot", so drill the routine in small pots until it is automatic. (https://www.tournamentpokeredge.com/concealing-tells-in-live-poker/)

### 5.2 False tells and reverse tells: how to tell real from acted

1. **Reverse tells are rare. Read at level 1 by default.** Elwood: "False tells are relatively uncommon." "When in doubt, without some other reasons/history to refer to, it's good to just apply Level 1 interpretations to tells." (https://zacharyelwood.substack.com/p/leveling-wars-in-poker-can-we-recognize) Caro: "Players don't reverse tells often".
2. **Tricky behavior from a big bettor usually means strength.** Elwood: "When someone making a significant bet does attempt to get behaviorally tricky, they'll usually have a strong hand." The reason: bluffers are too anxious to try unpredictable acts, and "bluffers don't want to look stupid". (https://www.readingpokertells.com/faqs/how-common-false-reverse-poker-tells/)
3. **Acted vs involuntary.** Caro: "If an opponent seems conscious of you at the moment, then he's on stage and his actions are often an act. When you decide that an opponent is acting, just determine what he is trying to get you to do and disappoint him." (https://www.poker1.com/archives/8786/the-truth-about-tells-in-poker)
   - **Involuntary**, so trust it more: things that happen the instant a card lands, timing, sudden shaking in a steady player, stillness and breathing.
   - **Acted**, so read the opposite: staring at you, sighing, shrugging, theatrical "I'm folding" motions.
4. **A consistently reversed tell is still a tell.** Caro: "A consistently reversed tell is just as readable as a straightforward one." Don't react visibly when you spot it: "you take advantage of it without seeming to do so."
5. **Who fakes?** Look for players who show they know tells: they talk about them, or watch the vlogs where they are discussed. Elwood says false tells work best against an opponent who "knows about the common tells" and is assumed to be recreational. That means you are a target for fakes once you look like a tell-reader. Some known fakes:
   - checking cards when the third suited card makes the flush (Elwood reader);
   - faking a chip glance or faking the shakes before a bluff (O'Kearney, Elwood);
   - deliberately counting out chips and then checking (2+2).
6. **Fakes leak too.** Elwood: "someone's false tells, if they're not careful, can become their actual tells." A player who acts weak only with strong hands has a pattern you can read.
7. **Congruence check.** Use a tell only when it fits the betting line. Hanson's sizing reads, Ed Miller's unforced bets and Torelli's "hand range funnel" all start from the line. A tell that contradicts a strong line (for example, a "bluff" tell on a min-raise on the river) loses to the line at these stakes.
8. **The absence of a tell is not a tell,** except for frequent tells. Elwood: "The more frequent a tell is, the more meaning its absence contains." (https://www.pokernews.com/strategy/charlie-carrel-live-read-tells-wsope-high-roller-one-drop-30311.htm)

### 5.3 Building a baseline on each player fast

1. **First orbit: sort players by type using cues you can see.**
   - **Chip stacks:** Caro's Tell #1, neat and squared stacks = conservative, 88/68/59. Tell #2, messy unstacked chips = "feels like gambling", 79/62/53. Tell #7, a recent big win not yet stacked.
   - **Preflop timing:** waffling = casual (T9).
   - **Open sizes** (S4).
   - **How long he looks at his cards** (P4).
   - **Talkativeness:** his talking baseline.
   - Age and demeanor stereotypes are used by every source here (older players, "MAWG", "OMC"), but treat them only as priors.
2. **Watch the hands you're not in, and every showdown.** Jonathan Little: "The easiest time to study an opponent is when you are not emotionally invested in the outcome." "Whenever a player goes to showdown, you have a rare opportunity to connect a physical behavior to a known hand strength." Work backwards: match the sizing, timing, motion and talk you saw earlier in the hand to the cards shown. Fitzgerald does this even for hands that never reach showdown.
3. **Focus on one or two players.** Little: "Trying to read eight players simultaneously produces no usable information." Elwood prefers aggressive players ("aggressive players are best to study for tells because you'll see them in a lot of pots") and the players to your left.
4. **Look for variety first.** Elwood: "The first thing that can clue you into finding a pattern is finding variety in someone's behavior." A behavior that never changes (always stares, always slides chips) carries no information about the hand.
5. **Use a two-sightings rule.** Act on a player-specific tell after you have seen it match the hand once in a borderline spot, and twice before a big decision. Little: "Test your reads at low stakes ... in a spot where you could make a reasonable argument for either action anyway."
6. **Keep notes.** For each regular, record: open sizes and the hands each size showed; quick-call habits; bet motion with value vs bluff; whether he rechecks suits; whether he talks in big pots. Population patterns (sections 1-4) are the prior; your notes are the update.
7. **Don't show that you read tells.** O'Kearney: "if you make it obvious you are scrutinising opponents for tells, they may elect to give you false information."

---

## Sources

### Zachary Elwood
- Reading Poker Tells blog and FAQ: https://www.readingpokertells.com/faqs/
- The FAQ pages used: timing tells, immediate snap calls, quick flop checks, most important tells, tells of a bluff, false/reverse tells, defensive chip behavior, eye contact, double-checking cards, neck pulse, "how much is it", explaining a bet. URLs are cited inline above.
- Blog posts and articles:
  - Poker tells at live $1-2: https://www.readingpokertells.com/2012/11/poker-tells-at-live-1-2-no-limit/
  - Snap-call theorem: https://www.readingpokertells.com/2013/01/elwoods-snap-call-theorem/
  - Checking quickly vs slowly: https://www.readingpokertells.com/2011/01/checking-quickly-vs-taking-a-long-time-to-check/
  - Betting motions: https://www.readingpokertells.com/2011/04/betting-movement-tells-betting-forcefully-vs-betting-gently/
  - Misconceptions: https://www.readingpokertells.com/2010/05/three-major-misconceptions-about-poker-tells/
  - Upswing "7 Poker Tells": https://upswingpoker.com/poker-tells-live-common-list/
  - PokerNews attention-grabbing theory (parts 1 and 2), cited inline
  - Verbal Poker Tells table of contents: https://www.readingpokertells.com/products/verbal-poker-tells/
  - Substack posts on leveling and inducing statements, cited inline

### Mike Caro
- Caro's Book of Poker Tells (PDF mirrors): https://bjolfur.is/wp-content/uploads/2011/04/Mike-Caro-Book-of-Poker-Tells.pdf and https://pokerbooks.lt/books/en/Caros_Book_of_Poker_Tells.pdf
- poker1.com articles on shaking hands, favorite tells, all-diamond flops, reverse tells, and "The truth about tells": URLs inline.

### Bart Hanson / Crush Live Poker
Articles on weak bet-sizing tells, bet-sizing patterns, evaluating the turn, river play, block bets, raises to overbets, small flop raises, preflop raise sizing, responding to donks, and value-betting the river: https://crushlivepoker.com/articles/...

### Red Chip Poker
- Kat Martin: Avoid and Exploit; Betting Fashions; 26 Tips.
- Doug Hull: donk-bet trends; betting patterns; hidden dynamics.
- Hull/SplitSuit 3-bet podcast.
- URLs inline.

### Upswing
- Godshall on preflop sizing tells: https://upswingpoker.com/preflop-sizing-tells/
- Population underbluffing data: https://upswingpoker.com/3-cash-game-exploits-regs-backed-by-data/
- Brad Owen interview.

### Jonathan Little
- https://pokercoaching.com/blog/live-poker-tells/
- https://pokercoaching.com/blog/poker-face/

### Alec Torelli
- Bet sizing guide: https://www.consciouspoker.com/blog/poker-bet-sizing-strategy/
- PokerNews WSOP Day 3 article
- Podcast interview on shaking hands and fast calls

### Other sources
- Ed Miller, unforced bets: https://www.cardplayer.com/poker-news/20651-poker-strategy-with-ed-miller-beware-of-unforced-bets
- PokerNews:
  - Woolley on suit checks: https://www.pokernews.com/strategy/strategy-vault-does-your-opponent-have-flush-how-to-tell-32041.htm
  - Limp-reraise tips
  - Ashley Adams on sighs
- 2+2 Live Low-stakes:
  - "list your Low limit tells" (2024): https://twoplustwo.com/Live-No-Limit-Holdem-Cash/13cye/list-your-Low-limit-tells
  - Limp-reraisers: https://forumserver.twoplustwo.com/170/live-no-limit-holdem-cash/dealing-limp-reraisers-1-2-a-1506569/
  - River overbets: https://twoplustwo.com/Live-No-Limit-Holdem-Cash/13geh/In-terms-of-river-over-bet-bluffing-frequency
  - River min-raise: https://twoplustwo.com/Live-No-Limit-Holdem-Cash/13c3n/Top-pair-top-kicker-gets-min-raised-on-the-river
- Alexander Fitzgerald (poker.org):
  - 6 reads: https://www.poker.org/poker-strategy/6-poker-reads-you-can-make-without-seeing-your-opponents-cards-afZQC4Q0kikT/
  - 5 population reads: https://www.poker.org/poker-strategy/5-population-reads-that-can-make-you-more-money-at-low-and-mid-stakes-poker-agdPS8C0UUcH/
- Dara O'Kearney: http://www.pokerplayer365.com/poker-strategy/dara-okearney-telling-the-story/
- David Lappin on sizing tells: https://www.legaluspokersites.com/blogs/reading-bet-sizing-tells/
- Slepian et al. 2013: https://www.columbia.edu/~ms4992/Pubs/2013_Slepian-Young-Rutchick-Ambady_Poker_PychSci.pdf
- Ignition pool frequencies: https://anongto.com/blog/ignition-pool-cbet-and-fold-frequencies/

### Gaps in the research
- **Reddit r/livepoker:** both the JSON endpoints and Pullpush timed out or returned 403 from this machine, so 2+2 Live Low-stakes threads stand in for Reddit.
- **Andrew Neeme and Brad Owen:** I found no written tell-specific content from them. Their influence appears only indirectly (vlog-driven overbet and meet-up dynamics, above).
- **Measured reliability:** no source gives measured live reliability for any tell except Caro's hand-over-mouth sample and the Slepian lab study. All other percentages are expert estimates or online-database figures.
