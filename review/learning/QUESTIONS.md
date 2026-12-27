# Open questions and things that didn't work

- 2026-12-22: "You win about 0%" shows when many players are still in (Q8 on 3-6-3-8-10, river). The fold is right, the number isn't. Fixed: it shows "under 5%".
- 2026-12-22: `rule_exp` (asking for the rule after a mistake, half the time) is decided about 2027-01-06.
- 2026-12-22: `metrics.py` must keep first-try reviews (`review`) apart from same-session repeats (`again`).
- 2026-12-22: limping behind. The books and Codex wanted most of it gone (only 22-66 and 54s-T9s, two or more limpers). `poker-trainer limps 600 50` says otherwise: against folding, every group gains behind two or more limpers (+1.1 to +5.8bb), and with one limper nothing loses. Charts kept. Weakest: suited connectors and gappers behind one limper (0 to +0.8bb). Take this data to Codex before raising it again.
- 2026-12-22: weak top pair multiway (P2.1 item 5): Codex wants the bet accepted only when enough worse hands call. The app can't grade that without guessing ranges. Present rule kept (a third of the pot or check).
- 2026-12-22: signs of strength for size and callers (item 6, agreed) and draws at 2% a card (item 7, wording open) change the count the win table was fitted on. Refit first, then ship both together.
- 2026-12-22: streets of value by opponent (item 8, agreed) is not built yet. Check it with `versus` and `winrate`.
- 2026-12-23: tells as cues in Play (P3.2 part 3): Codex rejected giving any tell a fixed size (2026-12-23-002011.json). Cues can be shown, but must not change the grade.
- 2026-12-23: the all-in table (A6) gives "limped, then re-raised" by a quiet player as AA, KK. Live data has 33% QQ+ or AK and 16% AA or KK across all players. Check with Codex. Settled (agreements/2026-12-23-015105.json): AA, KK stays as a cautious start, worded that way, and widens to QQ+ and AK only on a read. No grading change.

- 2026-12-23: **the simulator flatters every hand he plays.** `poker-trainer pre` shows calling a raise with AA beats re-raising it by 3 to 23bb, because opponents keep betting into hidden strong hands. So it can't judge calling against re-raising, and "gains against folding" is an upper limit. A hand that loses there should fold; a hand that gains there may still lose in reality. Fix the opponents (they should slow down after a call by a strong range) before using it for either.
- 2026-12-23: that weakens the evidence for limping behind (+1.1 to +5.8bb above). Charts kept, and the Rulebook now says to fold the weak ones when unsure. Recheck once the opponents are fixed.
- 2026-12-23: re-raise charts were solved at 100bb but still grade hands at 50bb. Codex: grade only within the depth they were solved for. The Ranges page says so; grading is unchanged.
- 2026-12-23: a third-of-the-pot draw condition "only against a player who's betting" was tested and lost 0.3 to 1.2bb per 100. Not used.
- 2026-12-23: two bets instead of three against tight players (item 8): no effect in 2 million paired deals (0.00 +/- 0.03). Not graded.

- 2026-12-23: cues at the table (P3.2 part 3) dropped. Codex (agreements/2026-12-23-014839.json): a cue generated from the real cards is perfect information, so it can change the right play while the grade ignores it. Generated at random, it would teach him that behaviour means nothing. Neither is worth building; the Reading people drill covers recall. Reopen only with measured rates at $1/$2.
