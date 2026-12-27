// The tells drill: what a behavior means, and how to work one into a decision. Sources: review/tells/TELLS.md and evidence.md.
// Settled with Codex (review/agreements/2026-12-23-002011.json): nobody has measured how far these behaviors move a bluff rate at $1/$2, so the
// call-or-fold questions state their own numbers and say they are practice numbers. No tell is ever given a size of its own.
use crate::cards::Rng;
use serde_json::{json, Value};

const MEAN: [&str; 3] = ["Strong hand", "Weak or medium hand", "Nothing you can use"];

/// (what you see, 0 strong / 1 weak or medium / 2 nothing, why)
const READ: [(&str, usize, &str); 18] = [
    ("A recreational player sighs and shrugs, then raises the river.", 0, "Someone torn between calling and folding doesn't suddenly raise. In live hands with every card shown, 70% of river raises were two pair or better."),
    ("A recreational player says \u{201c}I guess I have to\u{201d}, then makes a big river bet.", 0, "Sounding weak while putting chips in usually means the opposite. It's the tell the experts and forums agree on most."),
    ("A player who mostly just calls bets the full pot on the river.", 0, "Passive players who bet 80% of the pot or more on the river won 74% of showdowns, in online hands."),
    ("A recreational player makes a big bet, then chats easily and teases you while you think.", 0, "Several experts agree that small-stakes players who are relaxed and talkative after a big bet usually have it. Bluffers tend to go quiet."),
    ("A player on their phone puts it down, then raises the river.", 0, "The river raise is the sign: 70% were two pair or better. Putting the phone down adds nothing you can rely on."),
    ("A recreational player check-raises the river.", 0, "At $1/$2, river raises were nothing only 11.5% of the time. No behavior is needed to fold one pair here."),
    ("A recreational player calls your flop bet instantly.", 1, "Strong hands make people stop and think about raising. Instant flop calls were strong 16% of the time, against 35% after a long think, in filmed higher-stakes games."),
    ("On the river, a player thinks for a long time and then just calls.", 1, "Medium hands took 1.8 times as long to call as strong ones, in filmed higher-stakes games."),
    ("While you decide whether to bet, a recreational player picks up chips and holds them ready.", 1, "They want you to check. Someone with a strong hand wants your bet and stays still."),
    ("While you decide whether to bet, a recreational player says \u{201c}be careful\u{201d}.", 1, "A warning is meant to stop your bet. Someone with a strong hand wants you to bet."),
    ("Before the flop, the player on your left holds their cards ready to throw away before their turn.", 1, "They've already decided to fold. It's one of the most honest things you'll see, and it helps you steal."),
    ("A stranger looks up and to the left before betting.", 2, "Eye direction as a sign of lying is folklore."),
    ("A stranger crosses their arms after betting.", 2, "Nothing links crossed arms to bluffing in poker."),
    ("A stranger touches their neck after a big bet.", 2, "It shows tension at most, and big value bets are tense too."),
    ("A stranger's pulse is racing in their neck after a big bet.", 2, "Excitement rises for big value bets and for bluffs alike."),
    ("A stranger's hands shake while they bet.", 2, "It's excitement, and it goes with both. It can mean strength in someone whose hands are normally steady, and you haven't watched this player."),
    ("A stranger stares straight at you after a big bet.", 2, "Experts read this in opposite ways, and in studies of lying, eye contact predicted nothing."),
    ("A stranger's face goes completely blank after they bet.", 2, "Judging hands from faces alone did slightly worse than guessing."),
];
/// Practice numbers for the call-or-fold questions: how often the bet is a bluff, how many times likelier the behavior is with one kind of hand, and which.
const PRIOR: [i32; 5] = [15, 20, 25, 30, 40];
const TIMES: [(f64, &str); 3] = [(1.5, "one and a half times"), (2.0, "twice"), (3.0, "three times")];
/// The new bluff rate, in percent: odds divided by `times` when the behavior goes with strong hands (dir -1), multiplied when it goes with bluffs (1).
pub fn after(prior: f64, times: f64, dir: i32) -> f64 { let o = prior / (100.0 - prior) * times.powi(dir); 100.0 * o / (1.0 + o) }

fn pack(ask: &str, lines: Vec<String>, choices: &[&str], answer: usize, steps: Vec<String>) -> Value {
    json!({"kind": "tells", "ask": ask, "lines": lines, "cards": [], "board": [], "input": "choice", "unit": "", "choices": choices.iter().enumerate().map(|(i, l)| json!({"v": i + 1, "l": l})).collect::<Vec<_>>(), "answer": answer + 1, "tol": 0.1, "steps": steps, "secs": 12})
}
pub fn new(r: &mut Rng) -> Value { if r.below(2) == 0 { read(r) } else { decide(r) } }
fn read(r: &mut Rng) -> Value {
    let m = r.below(3); let l: Vec<_> = READ.iter().filter(|x| x.1 == m).collect(); let (see, m, why) = *l[r.below(l.len())];
    let use_it = match m { 0 => "So fold one pair, and bet only your best hands into it.", 1 => "So bet your good hands, and bluff a little more often.", _ => "So go by the betting and the price, as if you hadn't seen it." };
    pack("What does it tell you?", vec![see.into()], &MEAN, m, vec![why.into(), use_it.into()])
}
/// (pot, bet, prior, which of TIMES, direction). Kept apart so the test can work every one of them out again.
type Deal = (i32, i32, i32, usize, i32);
fn deals() -> Vec<Deal> {
    let mut v = vec![]; for (pot, bet) in [(40, 10), (80, 20), (60, 20), (90, 30), (40, 20), (80, 40), (60, 60)] { for p in PRIOR { for t in 0..TIMES.len() { for d in [-1, 1, 0] { if d == 0 && t > 0 { continue; } if (after(p as f64, TIMES[t].0, d) - need(pot, bet)).abs() >= 3.0 { v.push((pot, bet, p, t, d)); } } } } } v
}
fn need(pot: i32, bet: i32) -> f64 { 100.0 * bet as f64 / (pot + 2 * bet) as f64 }
fn flips(q: &Deal) -> bool { let n = need(q.0, q.1); (q.2 as f64 > n) != (after(q.2 as f64, TIMES[q.3].0, q.4) > n) }
fn decide(r: &mut Rng) -> Value {
    // calls and folds equally often, and in half of the questions the behavior changes the answer, so neither habit passes
    let (call, flip) = (r.below(2) == 0, r.below(2) == 0);
    let l: Vec<_> = deals().into_iter().filter(|q| (after(q.2 as f64, TIMES[q.3].0, q.4) > need(q.0, q.1)) == call && flips(q) == flip).collect(); build(l[r.below(l.len())])
}
fn build((pot, bet, p, t, dir): Deal) -> Value {
    let (times, word) = TIMES[t]; let x = after(p as f64, times, dir); let nd = need(pot, bet); let call = x > nd; let one = |v: f64| { let s = format!("{v:.1}"); s.trim_end_matches(".0").to_string() };
    let see = match dir { -1 => format!("You've watched this player. What they just did is {word} as likely with a strong hand as with a bluff."), 1 => format!("You've watched this player. What they just did is {word} as likely with a bluff as with a strong hand."), _ => "What they just did is equally likely with a strong hand and with a bluff.".into() };
    let odds = (100 - p) as f64 / p as f64; let new = odds / times.powi(dir);
    let mv = if dir == 0 { format!("Equally likely either way, so nothing moves. It stays at {p}%.") } else { format!("{p}% is 1 bluff to {} strong hands. {} by {}: 1 to {}, or {x:.0}%.", one(odds), if dir < 0 { "Multiply the strong hands" } else { "Divide the strong hands" }, one(times), one(new)) };
    pack("Call or fold?", vec![format!("River, one opponent. Your hand only beats a bluff. The pot is ${pot} and they bet ${bet}."), format!("Practice numbers: this bet is a bluff {p}% of the time. {see}")], &["Call", "Fold"], if call { 0 } else { 1 },
        vec![mv, format!("The price: ${bet} \u{f7} (${pot} + ${bet} + ${bet}) = {nd:.0}%. {x:.0}% is {}, so {}.", if call { "more" } else { "less" }, if call { "call" } else { "fold" }), "These numbers are made up for practice. At a real table they're guesses, so let a tell settle only close decisions.".into()])
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn answers_match_bayes_and_the_price() {
        assert!((after(20.0, 2.0, 0) - 20.0).abs() < 1e-9); assert!((after(50.0, 2.0, 1) - 200.0 / 3.0).abs() < 1e-9);
        let d = deals(); let mut kinds = [[0; 2]; 2];
        for q in &d { let (pot, bet, p, t, dir) = *q; let p0 = p as f64 / 100.0; let (b, st) = match dir { -1 => (1.0, TIMES[t].0), 1 => (TIMES[t].0, 1.0), _ => (1.0, 1.0) }; let post = p0 * b / (p0 * b + (1.0 - p0) * st); let price = bet as f64 / (pot + 2 * bet) as f64;
            // the call is right exactly when it wins money on average
            let ev = post * (pot + bet) as f64 - (1.0 - post) * bet as f64; let call = ev > 0.0; assert_eq!(call, post > price); let v = build(*q); assert_eq!(v["answer"], json!(if call { 1 } else { 2 }), "{v}"); assert!((post - price).abs() >= 0.0299);
            let s1 = v["steps"][1].as_str().unwrap(); assert!(s1.ends_with(if call { "so call." } else { "so fold." }), "{s1}"); assert!(v["steps"][2].as_str().unwrap().contains("made up")); assert!(v["lines"][1].as_str().unwrap().starts_with("Practice numbers"));
            kinds[call as usize][(call != (p0 > price)) as usize] += 1; }
        assert!(kinds.iter().flatten().all(|x| *x >= 4), "{kinds:?}");
    }
    #[test]
    fn readings_cover_all_three_and_hide_the_answer() {
        let mut r = Rng::new(3); let mut seen = [0; 3]; let mut both = [0; 2];
        for _ in 0..600 { let q = new(&mut r); let p = crate::calc::public(&q); for k in ["answer", "steps"] { assert!(p.get(k).is_none()); } let a = q["answer"].as_u64().unwrap() as usize - 1; if q["choices"].as_array().unwrap().len() == 3 { seen[a] += 1; } else { both[a] += 1; }
            assert!(crate::calc::check(&q, a as f64 + 1.0)["ok"] == true); assert!(crate::calc::check(&q, ((a + 1) % 2) as f64 + 1.0)["ok"] == false || a == 2); }
        assert!(seen.iter().chain(both.iter()).all(|x| *x > 60), "{seen:?} {both:?}");
    }
}
