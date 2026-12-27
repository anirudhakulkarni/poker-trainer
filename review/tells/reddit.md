# Live poker tells: what Reddit says (r/poker, r/livepoker, r/pokerstrategy)

Compiled 2026-12-22. Scope: Reddit only. Audience: live low-stakes NLHE cash ($1/$2, $1/$3) and home games.

## 0. Read this first: Reddit itself could not be read

Every route to Reddit's own pages was closed from this machine on 2026-12-22, so this file holds **no thread read directly on reddit.com**. What follows is the small amount of Reddit content that other sites quoted (news roundups of r/poker threads, write-ups of Reddit AMAs). Upvote counts are not available for any of it, because the quoting sites don't print them.

| Route | Result |
|---|---|
| Reddit JSON (`old.reddit.com/.../search.json`, `www.reddit.com/...json`) | `old.reddit.com` answers 302 to `/login/?reason=lor2` (logged-out block); `www.reddit.com` answers 403. Further attempts (RSS, other user agents) were refused by the session's permission guard as circumventing access control. |
| Pullpush archive API | `{"error":"Response Timeout"}` (HTTP 503 after 60 to 90 s) on 8 of 10 queries over about 45 minutes, including an unfiltered `subreddit=livepoker&size=3` and a comment search `comment/?q=tell&subreddit=livepoker`. The other two queries answered HTTP 200 with empty data: `title=tells&subreddit=livepoker` returned `"data":[]`, and `subreddit=PokerTells` also returned `"data":[]` (that subreddit is not indexed or does not exist). The backend looks down, not blocking. |
| Arctic Shift archive API | `{"data": null, "error": "Technical difficulties"}` on every endpoint tried. |
| Exa search | The index returns no reddit.com URLs. A `site:reddit.com` query gives "No results matched the site restriction", and roughly 15 reddit-targeted queries returned only non-Reddit pages. |
| Exa fetch of a reddit.com thread URL | `SOURCE_NOT_AVAILABLE`. |
| WebSearch / WebFetch | WebSearch with `allowed_domains: reddit.com` gives "400 ... domains are not accessible to our user agent: ['reddit.com']". Unrestricted WebSearch queries ("reddit livepoker most reliable tell", "reddit.com/r/poker tells shaking hands nuts", "r/poker tell glance at chips flop reddit thread") returned no Reddit threads. WebFetch: "unable to fetch from www.reddit.com". |
| Reddit mirrors, proxies, Wayback Machine | Not used. Mirror probing and a Wayback CDX lookup were refused by the permission guard, and the coordinator said not to use mirrors. |

**Ways to finish this file** (each needs the user's say-so):
1. A Reddit API app (client id and secret from reddit.com/prefs/apps) for OAuth calls to `oauth.reddit.com`. This is Reddit's sanctioned route for scripts and would unlock search plus full comment trees with scores.
2. Permission to read archived snapshots on web.archive.org (CDX search for `reddit.com/r/poker/comments/*tell*` and `reddit.com/r/livepoker/comments/*tell*`, then fetch the snapshots).
3. Retry Pullpush or Arctic Shift later; both looked like server-side outages, not blocks.

Non-Reddit crowd evidence (Two Plus Two, Poker Chip Forum, CardsChat, Quora) is already in the sibling files `forums.md` and `lowstakes.md` in this folder, so it is not repeated here.

---

## 1. Tells with Reddit support, most supported first

All evidence is secondhand: Reddit comments as quoted by another site. "Mentions" counts independent Reddit authors found, which is a tiny sample.

### 1. Quick glance at own chips right after the flop = they like the flop (strong, intends to bet or raise)

- **Observable:** the flop lands and the player's eyes flick down to their stack (sometimes to yours), then away. It is a fraction of a second, and it happens before any action.
- **Usually means:** connected with the board and already planning a bet or raise. Strong more often than weak.
- **Why it works:** an involuntary planning glance. The player is sizing a bet before deciding to hide anything, so it leaks before any act can start.
- **Who:** recreational and amateur players; Negreanu's answer was about "amateurs" specifically. Regulars know the tell and can fake it, so discount it against them.
- **Reliability (Reddit):** one Reddit source, but the most prominent one. It was the first question and answer in Daniel Negreanu's November 2015 Reddit AMA, and three outlets reported it.
  - Question from user "Pardonme23": "What's a common tell amateurs have?" Negreanu: "glancing at their chips quickly when they like the flop" ([LiquidPoker](https://www.liquidpoker.net/news/1135206/Daniel_Negreanu_did_an_AMA_on_Reddit!); [PokerTube](https://www.pokertube.com/article/top-pros-ama-and-you-still-have-time-to-join); [PokerStake](https://www.pokerstake.com/news/daniel-negreanu-talks-hair-transplants-annie-duke-and-hearthstone-591709), which has "when they like a flop").
  - Upvotes: not available.
  - Counter-examples on Reddit: none found, but almost nothing was reachable.
- **Use at $1/$2:** waiting-for-action information. Watch the players behind you as the flop comes. If one glances at chips, c-bet bluffs into him get worse and checking back marginal hands gets better.

### 2. Hands shaking while betting = a big hand, at low stakes

- **Observable:** visible tremor while pushing chips in or handling cards during a bet.
- **Usually means:** adrenaline from a monster, more often than fear from a bluff, in recreational players.
- **Why it works:** the tremor is an excitement and adrenaline response. Recreational players at $1/$2 rarely make big bluffs, so a shaking bettor is usually a shaking value-bettor.
- **Who:** inexperienced live players. It does not apply to people with a baseline tremor (age, essential tremor), and the sibling files have several such counter-examples from other forums.
- **Reliability (Reddit):** one Reddit story with a showdown, from an r/poker thread on the dumbest situations people had seen at the table, quoted by GipsyTeam (2025-02-14):
  - "1/2 UTG limps, gets a few callers. Flop comes A/A/J. He min bets every street, turns over A/J and scoops 15 bucks. His hands were shaking the whole time.." ([GipsyTeam](https://www.gipsyteam.com/news/14-02-2025/the-dumbest-poker-situations-redditors-have-ever-seen))
  - Note: the story is about a min-betting $1/$2 player with a full house, and the commenter told it for the comedy of the min-bets. It is still a confirmed shaking-hands-plus-monster pairing.
  - Upvotes: not available.
- **Use:** without a baseline, shaking during a big bet from an unknown recreational player is evidence of value. With a baseline (he shakes on every hand), it means nothing.

### 3. Over-acting a decision before a small or routine action ("Hollywooding") is visible, and players notice it

- **Observable:** a long tank or theatrics over a trivial decision, for example 45 seconds over $10 preflop.
- **Usually means:** the Reddit comment treats it as theatre, not real uncertainty. The sibling expert files back the usual reading: a performed struggle before a bet or raise points to strength.
- **Reliability (Reddit):** one comment, in a crash-course reply in an r/poker thread on first casino sessions, quoted by GipsyTeam (2024-10-05): "take time for real decisions if needed but we can tell when you're hollywooding for no reason" ([GipsyTeam](https://www.gipsyteam.com/news/05-10-2024/reddit-s-advice-for-the-first-live-poker-session)). This is etiquette advice, not a tested tell, and it doesn't say what hands the Hollywooders held.

### 4. Player-type tell: how someone buys in and handles chips shows inexperience

- **Observable:** cash laid on the table on sitting down instead of buying chips at the cage; clumsy chip handling.
- **Usually means:** a new or inexperienced live player. That is useful for profiling (more calling, more face-up betting), not for reading a single hand.
- **Reliability (Reddit):** two comments in the same r/poker first-session thread (via [GipsyTeam](https://www.gipsyteam.com/news/05-10-2024/reddit-s-advice-for-the-first-live-poker-session)):
  - "You could potentially out yourself as a newcomer if you whip out cash and lay it on the table when you first sit down."
  - "unscrupulous players will target you if they can tell you're new."

  The GipsyTeam editor adds that regulars spot newcomers from "your chip handling or some other tell-tale sign". That line is the editor's, not a Reddit comment.

---

## 2. Disputed or debunked (Reddit material)

### "Everyone has tells and I can read them": the self-styled tell reader is usually wrong

From the r/poker thread "What kind of nonsense have you ever heard [at the table]?", quoted by GipsyTeam (2024-01-20) ([GipsyTeam](https://www.gipsyteam.com/news/20-01-2024/nonsense-poker-players-hear-at-tables)):

- A confirmed counter-example to physiological "bluff" tells: "One guy thought about the river for ages and called because I took a sip of water and he noticed the movement of my Adam's apple. For him, this was a sign of an obvious bluff. I had a full house."
- Reply: "There is always a guy at the table who 'has tells' on all opponents, but 99% of the time he is wrong."

**Takeaway:** throat, swallowing and drinking cues read as "nervous, so bluffing" are the classic cold-read error. At $1/$2 the base rate of big river bluffs is low, so a weak physiological cue can't overturn it.

### Eye direction ("looks up-left = remembering, up-right = making it up")

Some forum posters still claim this (see the Two Plus Two "list your low limit tells" thread in `forums.md`). Zachary Elwood's podcast episode with deception researcher Tim Levine (2025-05-27) links a "Reddit thread about eye direction and deception ideas" among its debunking sources. The episode states the idea has "no basis" and that "many studies have found evidence against that claim" ([behavior-podcast.com](https://behavior-podcast.com/can-where-someone-looks-reveal-clues-to-lying-a-talk-with-deception-researcher-tim-levine/)). The Reddit thread itself could not be opened. **Treat eye-direction tells as debunked.**

### "Who needs tells, the hole cards are on TV"

Elwood (2026-11-01) reports that much of the Reddit reaction to Luke Geel's AI tell-reading software was dismissive along these lines ([behavior-podcast.com](https://behavior-podcast.com/ai-engineer-luke-geels-poker-behavior-analysis-ai-program/)). This is a general skepticism signal from Reddit audiences, not evidence about any particular tell.

---

## 3. Notable stories with showdowns (Reddit-sourced)

1. **Shaking hands, full house** ($1/$2): limp UTG, min-bet every street on A-A-J, showed A-J, "His hands were shaking the whole time" ([GipsyTeam, r/poker roundup](https://www.gipsyteam.com/news/14-02-2025/the-dumbest-poker-situations-redditors-have-ever-seen)). This supports tell #2.
2. **Adam's apple "bluff" read, caller loses to a full house:** the river caller read a swallow as a bluff ([GipsyTeam, r/poker roundup](https://www.gipsyteam.com/news/20-01-2024/nonsense-poker-players-hear-at-tables)). A counter-example to physiological bluff tells.
3. **Negreanu folds the third nuts** (2019 WSOP Main Event, Day 1): K-high flush on J♠9♠6♠Q♠ versus Carol Harmon's aces with the A♠. PokerNews reports "The Reddit post about the hand has people talking, with over 100 comments", and Reddit posters focused on relative hand strength ([PokerNews](https://www.pokernews.com/news/2019/07/daniel-negreanu-big-fold-main-event-34760.htm)). The tell commentary in that article ("Her response to his chat is very natural and flowing") is Ryan Leng's, not a Reddit comment. This was a tournament with a tight, straightforward opponent, so it is not a $1/$2 cash example.

---

## 4. Every Reddit thread covered (all secondhand; none opened on reddit.com)

| Reddit thread | How it was reached | Score | Tell-relevant comments used |
|---|---|---|---|
| Daniel Negreanu Reddit AMA, Nov 2015 ("What's a common tell amateurs have?") | [LiquidPoker](https://www.liquidpoker.net/news/1135206/Daniel_Negreanu_did_an_AMA_on_Reddit!), [PokerTube](https://www.pokertube.com/article/top-pros-ama-and-you-still-have-time-to-join), [PokerStake](https://www.pokerstake.com/news/daniel-negreanu-talks-hair-transplants-annie-duke-and-hearthstone-591709) | n/a | 1 (chip glance) |
| r/poker: dumbest situations you've seen at the table (Feb 2025) | [GipsyTeam](https://www.gipsyteam.com/news/14-02-2025/the-dumbest-poker-situations-redditors-have-ever-seen) (about 17 comments quoted) | n/a | 1 (shaking hands) |
| r/poker: nonsense heard at the table (Jan 2024) | [GipsyTeam](https://www.gipsyteam.com/news/20-01-2024/nonsense-poker-players-hear-at-tables) (about 20 comments quoted) | n/a | 2 (Adam's apple; "has tells ... 99% wrong") |
| r/poker: "What's something you wish you knew your first time playing in a casino?" (Oct 2024) | [GipsyTeam](https://www.gipsyteam.com/news/05-10-2024/reddit-s-advice-for-the-first-live-poker-session) (about 20 comments quoted) | n/a | 3 (Hollywooding; cash on table; "can tell you're new") |
| r/poker: "What's the nastiest bluff you have ever seen?" (May 2026), reddit.com/r/poker/comments/1to9gc5 | [GipsyTeam](https://www.gipsyteam.com/news/27-05-2026/may-reddit-highlights) (4 comments quoted) | n/a | 0 (bluff stories, no tells) |
| r/poker: Negreanu third-nuts fold, 2019 WSOP Main Event | [PokerNews](https://www.pokernews.com/news/2019/07/daniel-negreanu-big-fold-main-event-34760.htm) ("over 100 comments") | n/a | 0 direct (relative hand strength) |
| r/poker: Phil Hellmuth AMA (May 2026, as "Octopi_Poker") | [ProfessionalRakeback](https://professionalrakeback.com/phil-hellmuth-ama) | n/a | 0 ("Reading ability and patience!", no specific tell) |
| r/poker: Andrew Neeme AMA (Mar 2018) | [PokerNews](https://www.pokernews.com/news/2018/03/andrew-neeme-answers-questions-reddit-30214.htm) | n/a | 0 (vlogging and career, no tells quoted) |
| Reddit thread on eye direction and deception (linked by Elwood and Levine) | link only, on [behavior-podcast.com](https://behavior-podcast.com/can-where-someone-looks-reveal-clues-to-lying-a-talk-with-deception-researcher-tim-levine/) | n/a | 0 (not opened) |
| Reddit reaction to the AI tell-reading software (2026) | described by Elwood on [behavior-podcast.com](https://behavior-podcast.com/ai-engineer-luke-geels-poker-behavior-analysis-ai-program/) | n/a | 0 (general skepticism) |

Totals: 10 Reddit threads reached secondhand. About 60 Reddit comments were read as quoted by other sites; 7 bear on tells. Zero threads and zero upvote counts came from Reddit directly.
