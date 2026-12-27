# Poker Trainer

A poker learning app for the Mac, with a phone view. Rust engine, web UI, small Swift window. It runs offline and saves everything on your own machine.

You play hands against simulated regulars and every decision is graded: a chart before the flop, a fixed rulebook after it.

## Build

Needs macOS, Rust and the Xcode command line tools.

    ./build.sh

`./phone.sh` shares the running app with your phone through ngrok.

## Credits

- Postflop solving: [postflop-solver](https://github.com/b-inary/postflop-solver) by b-inary (AGPL-3.0-or-later)
- 9-max 100bb preflop charts: RangeConverter
- Player types and their ranges: PokerStrategy.com

## Licence

The code is AGPL-3.0-or-later, see `LICENSE`. Third-party charts and ranges belong to their owners.
