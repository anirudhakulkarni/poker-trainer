# Poker Trainer

**A passion project.** I'm learning poker from scratch and wanted a coach that shows its working: one clear answer for every decision, and the numbers behind it. So I'm building one, for myself, in my spare time. It isn't a product. It's opinionated, it changes often, and I'm sharing the code because I enjoy it.

It's a Mac app with a phone view: a Rust engine, a plain JavaScript interface and a small Swift window. You play hands against simulated players, every decision is graded, and your mistakes become your next practice.

The unusual part is that [the app also works on itself](#the-loop). Codex checks what it taught me, Claude fixes what's wrong, and nothing gets installed unless it passes every test.

![A graded decision: the table on the left, the verdict and the arithmetic behind it on the right](docs/screenshots/decision.webp)

*You win about 15%, you need 32%, so fold. Every number is explained underneath.*

## The idea

Most poker advice is "it depends". I wanted "x > y, so z": something I can work out at a real table with no computer.

- **Before the flop**, a chart decides.
- **After the flop**, a fixed rulebook decides. Count the signs of strength, look up how often your hand wins, compare that with the price.
- **A simulation runs alongside** and shows what a choice costs. After the flop, it never overrules the rulebook.

The rulebook you study is the one that grades you, so the two can't disagree.

## What's in it

**Play.** Cash games and tournaments against eight types of player, from the calling station to the maniac. The regulars keep their names and habits, so you can learn to read them. Live mode hides the pot size, percentages and player types, as in a real casino.

**Practise.** A 10, 25 or 45 minute session built around your most expensive leak. Mistakes come back after 1, 3, 7, 16 and 35 days until they stick.

| Today | Leaks |
|---|---|
| ![Today page with a practice session and three things to fix](docs/screenshots/today.webp) | ![Leaks page showing what each kind of mistake costs](docs/screenshots/leaks.webp) |

**Study.** 25 short lessons, eight drills, the full rulebook, and a page on tells that says which ones have evidence behind them.

| Drills | Rulebook |
|---|---|
| ![Eight drills, from past mistakes to shove or fold](docs/screenshots/drills.webp) | ![The rulebook, with a button to test it in simulation](docs/screenshots/rulebook.webp) |

![A lesson on playing the flop after you raised](docs/screenshots/lesson.webp)

**On your phone.** Play from anywhere while the Mac does the work. You can also host a home game: each friend holds a button to see their own cards, a shared screen shows the table, and bots can fill seats.

<p>
  <img src="docs/screenshots/phone-play.webp" width="300" alt="Playing a hand on a phone">
  <img src="docs/screenshots/phone-home-game.webp" width="300" alt="A home game on a phone, holding a button to see your cards">
</p>

*Screenshots use a demo profile filled by a script playing badly on purpose, not my real results.*

## The loop

My biggest worry is learning something wrong. A beginner can't spot bad advice, so the app has to be checked by something other than me.

```mermaid
flowchart TD
    A[I play hands] --> B[Codex reviews what the app told me]
    A --> C[The app records mistakes and what I read or skip]
    B --> D[Claude picks up to 10 problems and confirms them in the code]
    C --> D
    D --> E{Changes the strategy?}
    E -- yes --> F[Codex must agree]
    E -- no --> G[Build and test]
    F -- agreed --> G
    F -- disagreed --> H[Leave it alone and note why]
    G --> I{Passes the gate?}
    I -- yes --> J[Install and write the changelog]
    I -- no --> K[Roll back to the snapshot]
    J --> A
```

1. **Play.** Every decision is saved with its grade. The app also records which explanations I read, and whether reading them stops the mistake.
2. **Second opinion.** After 10 hands, Codex gets the hands and the exact words on screen. It works out each play itself, then says where the app was wrong or unclear. While it finds nothing serious, the gap between checks doubles, up to 40 hands.
3. **Fix.** [`loop/run.sh`](loop/run.sh) takes a snapshot, then starts Claude with no one watching. Claude ranks the problems, checks each against the current code and makes small changes. It works on a copy of my data and can't install anything.
4. **Agree.** Strategy changes go through [`review/agree.py`](review/agree.py). Codex answers agree, agree with a specific change, or disagree. If they don't agree, the app stays as it is.
5. **Gate.** [`loop/gate.sh`](loop/gate.sh) has to pass before anything is installed:
   - the unit tests
   - 400 simulated hands, with no grade contradicting its own explanation
   - every main screen at Mac and phone size, with no broken text, overflow or script errors
   - a full practice session, start to finish
   - if grading changed, every past decision graded again with none lost
6. **Install or undo.** A pass is installed and written up in a changelog. A failure is rolled back.

The script is written to be started every 30 minutes, but it does nothing unless the Mac is plugged in and online, I'm not playing, and there's something new to learn from. It runs at most four times a day.

**One real fix it made:** with a short stack in the big blind, the app folded T9 suited but called with T9 offsuit, which is the weaker hand. The loop corrected the rule and graded my old hands again.

**It fails too.** One run broke the unit tests and was rolled back. For several runs, Codex's notes reached Claude as an empty file, until the loop found that bug and fixed it.

## Does the rulebook win?

In simulation, yes, against weaker tables. This is a player following it exactly for 30,000 hands per table at $1/$2, with 50 big blinds and the casino's cut included:

| Table | Big blinds won per 100 hands |
|---|---|
| Easy | +44 ± 11 |
| Typical | +28 ± 10 |
| Tough | +4 ± 7 (could be zero) |

These are simulated opponents and an earlier version of the rules. They aren't a promise about real games. You can run the test yourself from the Rulebook page.

## Build it

You need macOS 13 or later, Rust and the Xcode command line tools.

```sh
./build.sh
```

This installs `Poker Trainer.app` in `~/Applications`.

For the phone view, install and sign in to [ngrok](https://ngrok.com), then run `./phone.sh`. It prints a private link with a secret key in it. `./phone.sh stop` turns it off.

The loop is set up for my Mac. It needs the Claude and Codex command line tools, a schedule, and a `loop/prompt.md` of your own, because mine has personal notes and isn't in the repo.

## Privacy

Your hands and progress are saved on your Mac, and the core app works offline. Three things use the internet:

- **Codex checks** send recent hands to OpenAI. If you have Codex installed, **these are on by default**. You can turn them off in the app.
- **Asking the coach a question** uses Claude if it's installed and you're online. Otherwise it uses a local model or built-in answers.
- **The phone link** goes through ngrok.

## Where things are

| Folder | What it holds |
|---|---|
| `src/` | The Rust engine: game, simulated players, rulebook, grading, solver |
| `web/` | The interface and lessons |
| `mac/` | The Mac window and icon |
| `loop/` | The improvement loop and its gate |
| `review/` | Checks, audits and research notes |

## Credits

- Postflop solving: [postflop-solver](https://github.com/b-inary/postflop-solver) by b-inary (AGPL-3.0-or-later)
- 9-max 100bb preflop charts: RangeConverter. Other chart sources are in [`review/charts/SOURCES.md`](review/charts/SOURCES.md)
- Player types and their ranges: PokerStrategy.com

## Licence

The code is AGPL-3.0-or-later, see [`LICENSE`](LICENSE). Third-party charts and ranges belong to their owners.

This is a study tool. Don't use it for help while playing online for real money.
