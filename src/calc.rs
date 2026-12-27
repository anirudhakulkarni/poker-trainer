// Short table drills. Answers come from the rulebook, not from a rollout.
use crate::{cards::{self, Rng}, game::{Act, G, MX}, rules, spot::Spot};
use serde_json::{json, Value};

pub const KINDS: [&str; 7] = ["signs", "means", "price", "outs", "folds", "combos", "base"];

// The rows of rules::WIN, named as the rest of the app names them.
const HANDS: [&str; 11] = rules::CLS;
const STREETS: [&str; 3] = ["Flop", "Turn", "River"];
const BASE: [(&str, f64, usize, bool); 8] = [
    ("A river raise is a bluff (nothing)", 11.5, 777, true),
    ("Any river bet is a bluff", 20.0, 6_342, true),
    ("A river bet with three of one suit out, and no pair on the board, is a bluff", 13.7, 1_328, true),
    ("A river bet on a paired board is a bluff", 25.0, 3_133, true),
    ("A turn raise has nothing, no pair and no draw", 10.0, 1_555, true),
    ("A river raise is two pair or better", 70.0, 777, false),
    ("A river bet is two pair or better", 44.0, 6_342, false),
    ("A 3-bet before the flop is QQ or better, or AK", 27.0, 6_252, false),
];

fn question(kind: &str, ask: String, lines: Vec<String>, answer: f64, tol: f64, steps: Vec<String>, secs: u32) -> Value {
    json!({"kind": kind, "ask": ask, "lines": lines, "cards": [], "board": [], "input": "number", "unit": "%", "answer": answer, "tol": tol, "steps": steps, "secs": secs})
}
fn card_list(cs: &[u8]) -> Vec<String> { cs.iter().map(|c| cards::card_str(*c)).collect() }
fn shown(q: &mut Value, hand: &[u8], board: &[u8]) { q["cards"] = json!(card_list(hand)); q["board"] = json!(card_list(board)); }
fn compact(mut steps: Vec<String>) -> Vec<String> {
    if steps.len() > 3 { let rest = steps.drain(2..).collect::<Vec<_>>().join("; "); steps.push(rest); } steps
}
fn number(x: f64) -> String {
    let s = format!("{x:.1}"); s.trim_end_matches('0').trim_end_matches('.').to_string()
}

/// Return None for an unknown kind or when the bounded search finds no spot.
pub fn new(kind: &str, st: &Value, table: &str, r: &mut Rng) -> Option<Value> {
    match kind {
        "signs" => signs(st, table, r).map(|(q, _)| q),
        "means" => {
            let (cls, count) = (r.below(HANDS.len()), r.below(4)); let street = r.below(3).min(count); // a turn bet is at least one sign, a river bet at least two
            let answer = rules::WIN[cls][count];
            Some(question(kind, format!("They show {count} sign{} of strength. You have {}. About how often do you win?", if count == 1 { "" } else { "s" }, HANDS[cls]),
                vec![format!("{}: one opponent, on an ordinary board.", STREETS[street])],
                answer as f64, 6.0, vec![format!("The rulebook's table, {}: {}% at 0 signs, {}% at 1, {}% at 2, {}% at 3 or more.", HANDS[cls], rules::WIN[cls][0], rules::WIN[cls][1], rules::WIN[cls][2], rules::WIN[cls][3])], 12))
        }
        "price" => {
            let (pot, bet) = money(r); let callers = r.below(3);
            let final_pot = pot + bet * (callers as i32 + 2);
            let answer = 100.0 * bet as f64 / final_pot as f64;
            Some(question(kind, "How often must you win to call?".into(), vec![format!("Pot before the bet: ${pot}."), match callers { 0 => format!("They bet ${bet}."), 1 => format!("They bet ${bet} and 1 player has called."), _ => format!("They bet ${bet} and {callers} players have called.") }, format!("Your call costs ${bet}.")], answer, 3.0,
                vec![format!("The pot after you call: ${pot} plus {} bets of ${bet} = ${final_pot}.", callers + 2), format!("Your ${bet} / ${final_pot} = {answer:.0}%.")], 15))
        }
        "outs" => outs(r),
        "folds" => {
            let (pot, bet) = money(r); let answer = 100.0 * bet as f64 / (bet + pot) as f64;
            Some(question(kind, format!("You bet ${bet} into ${pot} with nothing. How often must they fold?"), vec!["One opponent. You lose whenever they call.".into()], answer, 3.0,
                vec![format!("You risk ${bet} to win ${pot}."), format!("${bet} / (${bet} + ${pot}) = {answer:.0}%.")], 12))
        }
        "combos" => Some(combos(r)),
        "tells" => Some(crate::tells::new(r)),
        "base" => {
            let (event, answer, n, bluff) = BASE[r.below(BASE.len())];
            Some(question(kind, format!("{event}. How often is that true?"), vec!["From live $1/$2 hands with every card shown.".into()], answer, 5.0,
                vec![format!("{}% in {n} cases with every card shown.", number(answer)), if event.starts_with("A 3-bet") { "So about three re-raises in four are something weaker than QQ or AK.".into() } else if event.starts_with("A turn") { "Another 8.3% had only a draw, so weak hands were behind most of the time.".into() } else if bluff { "If you only beat a bluff, this is the win rate to compare with the call price.".into() } else { "Two pair or better beats every one-pair hand you hold.".into() }, "A pot-sized bet needs 33% to call; a half-pot bet needs 25%.".into()], 10))
        }
        _ => None,
    }
}

/// A pot and a bet you'd really see at $1/$2: a third of the pot up to one and a half times it, in $5 steps.
fn money(r: &mut Rng) -> (i32, i32) { let pot = 5 * (2 + r.below(27)) as i32; let f = [0.33, 0.5, 0.5, 0.67, 0.75, 1.0, 1.0, 1.5][r.below(8)]; (pot, ((pot as f32 * f / 5.0).round() as i32 * 5).clamp(5, 150)) }

// story() lives in app in this version of the engine. Keep its action order.
fn signs(st: &Value, table: &str, r: &mut Rng) -> Option<(Value, Spot)> {
    let start = std::time::Instant::now();
    for attempt in 0..3 {
        if attempt > 0 && start.elapsed().as_millis() >= 220 { break; }
        let want = ["vs_flop_bet", "vs_turn_bet", "vs_river_bet"][r.below(3)];
        let Some(s) = crate::app::gen_spot(Some(want), 1, None, st, table, true, r.next()) else { continue };
        let g = s.build().g;
        if g.street == 0 || g.cur_aggr < 0 || g.to_call() == 0 || g.turn != s.hero { continue; }
        let bettor = g.cur_aggr as usize; let name = &s.names[bettor];
        let profile = crate::policy::PROFS[s.profs[bettor] as usize].name;
        let mut lines = vec![];
        for street in crate::app::story(&s) {
            let label = match street["street"].as_str()? { "Preflop" => "Before the flop", "Flop" => "Flop", "Turn" => "Turn", _ => "River" };
            let acts: Vec<String> = street["acts"].as_array()?.iter().map(|a| {
                let who = a["who"].as_str().unwrap_or("Player");
                let action = a["t"].as_str().unwrap_or("checks").to_string();
                if who == "You" { let (verb, rest) = action.split_once(' ').map(|(v, r)| (v, format!(" {r}"))).unwrap_or((&action, String::new())); return format!("You {}{rest}", if verb == "goes" { "go" } else { verb.strip_suffix('s').unwrap_or(verb) }); }
                format!("{who} {action}")
            }).collect();
            lines.push(format!("{label}: {}.", if acts.is_empty() { "no bet yet".into() } else { acts.join("; ") }));
        }
        lines.push(format!("You face a bet from {name} ({profile}). Your call costs ${}.", g.to_call()));
        let (answer, reasons, _) = rules::signs(&g, &s.profs);
        let steps = compact(reasons.into_iter().map(|(why, n)| format!("{n}: {why}.")).collect());
        let mut q = question("signs", "How many signs of strength?".into(), lines, answer as f64, 0.0, steps, 15);
        q["input"] = json!("choice"); q["unit"] = json!("");
        q["choices"] = json!((0..4).map(|n| json!({"v": n, "l": if n == 3 { "3 or more".into() } else { n.to_string() }})).collect::<Vec<_>>());
        shown(&mut q, &s.hole[s.hero], g.shown()); return Some((q, s));
    }
    None
}

// A shuffled deck, drawn without replacement, is also used for the combo drill.
fn deck(r: &mut Rng) -> Vec<u8> {
    let mut d: Vec<u8> = (0..52).collect();
    for i in 0..d.len() - 1 { let j = i + r.below(d.len() - i); d.swap(i, j); } d
}
// Make a real two-player state by checking to the chosen street, then betting.
fn draw_game(hand: [u8; 2], board: &[u8], allin: bool) -> G {
    let mut g = G::new(2, 0, 1, 2, 0, 0, &[200, 200]);
    g.hole[0] = hand;
    for (to, from) in g.board.iter_mut().zip(board) { *to = *from; }
    while g.street < board.len() as u8 - 2 { g.apply(Act::Call); }
    g.apply(Act::To(if allin { g.max_to() } else { 2 })); g
}
fn outs(r: &mut Rng) -> Option<Value> {
    // A low, fixed limit keeps even an unlucky draw search cheap.
    for attempt in 0..64 {
        // Finish with a known clean draw if random deals found none.
        let d = if attempt == 63 { cards::parse_cards("Ah Jh Kh 9h 2c 3s") } else { deck(r) };
        let hand = [d[0], d[1]]; let case = r.below(3);
        let board = &d[2..if case == 0 { 6 } else { 5 }];
        let desc = cards::describe(hand, board);
        if !desc.draw.fd && desc.draw.st_ranks == 0 { continue; }
        let g = draw_game(hand, board, case == 2); let seen = rules::see(&g, &[0; MX]);
        if seen.outs <= 0 || seen.draw.is_empty() || (case == 2 && seen.cls > 1) { continue; }
        // Teach only clean counts here. The full rulebook handles cards that
        // complete a draw but are likely to give someone else a better hand.
        if rules::outs(hand, board).0 != seen.outs { continue; }
        let mask = hand.iter().chain(board).fold(0, |m, c| m | cards::bit(*c));
        let bm = board.iter().fold(0, |m, c| m | cards::bit(*c));
        let finish: Vec<u8> = (0..52).filter(|c| {
            if mask & cards::bit(*c) != 0 { return false; }
            let cat = cards::eval(mask | cards::bit(*c)) >> 26;
            cat >= 4 && cat != 6 && cat != 7 && cards::eval(bm | cards::bit(*c)) >> 26 < cat
        }).collect();
        if finish.len() != seen.outs as usize { continue; }
        let k = if seen.street == 2 { 2 } else if seen.allin { 4 } else { 3 };
        let case_line = if seen.street == 2 { "Turn. One card to come." } else if seen.allin { "Flop, and all the chips are in. You see both cards." } else { "Flop. There can still be betting on the turn." };
        let answer = if k == 4 { rules::allin_pct(seen.outs) } else { seen.outs * k };
        let mut q = question("outs", "Your draw: about how often does it get there, the way the rulebook counts it?".into(), vec![case_line.into()], answer as f64, 3.0,
            vec![format!("{}: {} cards complete it.", { let d = seen.draw; d[..1].to_uppercase() + &d[1..] }, seen.outs), format!("{} cards make {answer}%. {}", seen.outs, match k { 2 => "One card to come: 2% each.", 4 => if seen.outs > 8 { "All-in on the flop: 4% for each of the first eight, 3% for the rest." } else { "All-in on the flop: 4% each." }, _ => "On the flop it's 2% each for the next card, plus 1% for what you win later, because there's plenty of money left behind." })], 15);
        shown(&mut q, &hand, board); return Some(q);
    }
    None
}
fn combos(r: &mut Rng) -> Value {
    let d = deck(r); let (hand, board) = (&d[..2], &d[2..5]);
    let a = r.below(13) as u8; let mode = r.below(3);
    let b = if mode == 0 { a } else { (a + 1 + r.below(12) as u8) % 13 };
    let (a, b) = (a.max(b), a.min(b)); let suited = mode == 2;
    let ranks = format!("{}{}", cards::RANKS[a as usize] as char, cards::RANKS[b as usize] as char);
    let name = if a == b { format!("{ranks} (a pair)") } else if suited { format!("suited {ranks} (same suit)") } else { format!("{ranks} (any suits)") };
    let used: Vec<u8> = hand.iter().chain(board).copied().collect();
    let mut count = 0;
    for x in 0..52u8 { for y in x + 1..52u8 {
        if used.contains(&x) || used.contains(&y) { continue; }
        if (x >> 2 == a && y >> 2 == b || x >> 2 == b && y >> 2 == a) && (!suited || x & 3 == y & 3) { count += 1; }
    } }
    let base = if a == b { 6 } else if suited { 4 } else { 16 };
    let remaining = |rank| 4 - used.iter().filter(|c| **c >> 2 == rank).count();
    let why = if a == b { let n = remaining(a); format!("{n} cards of that rank remain: {n} x {} / 2 = {count}.", n.saturating_sub(1)) }
        else if suited { format!("{count} suits still have both cards left.") }
        else { format!("{} cards of the first rank x {} of the second = {count}.", remaining(a), remaining(b)) };
    let mut q = question("combos", format!("How many combinations of {name} can they still have?"), vec!["Use your two cards and the flop to rule out cards they cannot hold.".into()], count as f64, 0.0,
        vec![format!("With no cards shown, {ranks} has {base} combinations{}.", if suited { " of the same suit" } else { "" }), format!("Remove the shown cards: {} combinations are blocked.", base - count), why], 20);
    q["unit"] = json!("combos"); shown(&mut q, hand, board); q
}

/// The caller can send this copy to the page without leaking the solution.
pub fn public(q: &Value) -> Value {
    let mut out = q.clone();
    if let Some(m) = out.as_object_mut() { for k in ["answer", "tol", "steps"] { m.remove(k); } } out
}

pub fn check(q: &Value, given: f64) -> Value {
    let answer = q["answer"].as_f64().unwrap_or(0.0); let tol = q["tol"].as_f64().unwrap_or(0.0);
    let ok = given.is_finite() && (given - answer).abs() <= tol;
    let unit = q["unit"].as_str().unwrap_or("");
    let label = |n| match unit { "$" => format!("${}", number(n)), "combos" => format!("{} combos", number(n)), _ => format!("{}{unit}", number(n)) };
    if let Some(c) = q["choices"].as_array().filter(|_| q["kind"] == "tells") { let a = answer as usize; return json!({"ok": ok, "answer": answer, "given": if given.is_finite() { json!(given) } else { json!("none") }, "steps": q["steps"], "text": format!("{}{}", if ok { "Right. " } else { "It's: " }, c[a - 1]["l"].as_str().unwrap_or(""))}); }
    let label = |n: f64| if unit == "%" && (n - 11.5).abs() > 0.01 && (n - 13.7).abs() > 0.01 { format!("{n:.0}%") } else { label(n) }; let text = if ok { format!("Right. {}.", label(answer)) } else if given.is_finite() { format!("It's {}. You said {}.", label(answer), label(given)) } else { format!("It's {}. Please give a finite number.", label(answer)) };
    // JSON has no numeric representation for a non-finite submission.
    let given = if given.is_finite() { json!(given) } else { json!("not a finite number") };
    json!({"ok": ok, "answer": answer, "given": given, "steps": q["steps"].as_array().cloned().unwrap_or_else(|| vec![json!("Use the rulebook's answer.")]), "text": text})
}

#[cfg(test)]
mod tests {
    use super::*;

    fn clean(v: &Value, key: &str) {
        match v {
            Value::Null => panic!("null in {key}"),
            Value::String(s) => { assert!(!s.is_empty() || key == "unit"); assert!(!s.contains('—')); },
            Value::Array(a) => for x in a { clean(x, key); },
            Value::Object(m) => for (k, x) in m { clean(x, k); },
            _ => (),
        }
        let s = v.to_string(); assert!(!s.contains("null") && !s.contains("NaN"));
    }
    fn common(q: &Value) {
        clean(q, "question");
        let steps = q["steps"].as_array().unwrap(); assert!((1..=3).contains(&steps.len()));
        for s in steps { assert!(!s.as_str().unwrap().trim().is_empty()); }
        let p = public(q); let mut want = q.clone();
        for k in ["answer", "tol", "steps"] { assert!(p.get(k).is_none()); want.as_object_mut().unwrap().remove(k); }
        assert_eq!(p, want); clean(&p, "public");
        let answer = q["answer"].as_f64().unwrap(); let tol = q["tol"].as_f64().unwrap();
        for (given, ok) in [(answer, true), (answer + tol + 5.0, false)] {
            let c = check(q, given); assert_eq!(c["ok"], ok); assert_eq!(c["answer"], answer); assert_eq!(c["given"], given); assert_eq!(c["steps"], q["steps"]); clean(&c, "check");
        }
        let cs: Vec<u8> = q["cards"].as_array().unwrap().iter().chain(q["board"].as_array().unwrap()).map(|s| cards::parse_card(s.as_str().unwrap()).unwrap()).collect();
        let mut unique = cs.clone(); unique.sort_unstable(); unique.dedup(); assert_eq!(cs.len(), unique.len());
        if q["input"] == "choice" { assert_eq!(tol, 0.0); assert!(q["choices"].as_array().unwrap().iter().any(|c| c["v"].as_f64() == Some(answer))); }
    }
    fn dollars(s: &str) -> Vec<f64> {
        s.split('$').skip(1).map(|x| x.chars().take_while(|c| c.is_ascii_digit()).collect::<String>().parse().unwrap()).collect()
    }
    fn cards_at(q: &Value, key: &str) -> Vec<u8> { q[key].as_array().unwrap().iter().map(|s| cards::parse_card(s.as_str().unwrap()).unwrap()).collect() }

    #[test]
    fn calc_signs() {
        let st = json!({"stakes": "1/2", "stack": 100});
        for seed in 0..40 {
            let (q, s) = signs(&st, ["soft", "mixed", "tough"][seed as usize % 3], &mut Rng::new(901 + seed)).expect("signs spot");
            common(&q); let g = s.build().g; let (answer, reasons, _) = rules::signs(&g, &s.profs);
            assert_eq!(q["answer"].as_f64().unwrap(), answer as f64); assert!(g.street > 0 && g.to_call() > 0);
            let steps = q["steps"].as_array().unwrap().iter().map(|s| s.as_str().unwrap()).collect::<Vec<_>>().join("; ");
            for (why, n) in reasons { assert!(steps.contains(&why) && steps.contains(&n)); }
            let lines = q["lines"].to_string(); let bettor = g.cur_aggr as usize;
            assert!(lines.contains(&s.names[bettor])); assert!(lines.contains(crate::policy::PROFS[s.profs[bettor] as usize].name));
            assert_eq!(q["choices"][3]["l"], "3 or more");
        }
        common(&new("signs", &st, "mixed", &mut Rng::new(77)).unwrap());
    }
    #[test]
    fn calc_other_kinds() {
        // An independent copy catches a wrong row, column or base-rate entry.
        let win = [[20,15,10,10],[30,20,15,10],[30,25,15,10],[35,30,20,15],[50,40,30,20],[60,50,40,25],[65,55,45,30],[80,70,65,50],[90,85,80,70],[90,90,90,80],[60,55,50,35]];
        let rates = [11.5,20.0,13.7,25.0,10.0,70.0,44.0,27.0]; let samples = [777,6342,1328,3133,1555,777,6342,6252];
        for kind in &KINDS[1..] { for seed in 0..80 {
            let mut r = Rng::new(12_301 + seed); let mut replay = Rng::new(12_301 + seed);
            let q = new(kind, &json!({"stakes": "1/2"}), "mixed", &mut r).expect(kind); common(&q);
            let answer = q["answer"].as_f64().unwrap();
            let expected = match *kind {
                "means" => {
                    let (row, col) = (replay.below(11), replay.below(4)); let street = replay.below(3).min(col);
                    assert!(q["ask"].as_str().unwrap().contains(HANDS[row])); assert!(q["ask"].as_str().unwrap().contains(&format!("{col} sign")));
                    assert!(q["lines"][0].as_str().unwrap().starts_with(STREETS[street])); win[row][col] as f64
                }
                "price" => {
                    let pot = dollars(q["lines"][0].as_str().unwrap())[0]; let bet = dollars(q["lines"][1].as_str().unwrap())[0];
                    let n: f64 = q["lines"][1].as_str().unwrap().split(" and ").nth(1).map(|x| x.split_whitespace().next().unwrap().parse().unwrap()).unwrap_or(0.0);
                    assert!((5.0..=150.0).contains(&pot) && (5.0..=150.0).contains(&bet)); assert!((0.0..=2.0).contains(&n));
                    100.0 * bet / (pot + bet + n * bet + bet)
                }
                "folds" => { let v = dollars(q["ask"].as_str().unwrap()); 100.0 * v[0] / (v[0] + v[1]) }
                "outs" => {
                    let h = cards_at(&q, "cards"); let b = cards_at(&q, "board"); let allin = q["lines"][0].as_str().unwrap().contains("all the chips");
                    let g = draw_game([h[0], h[1]], &b, allin); let s = rules::see(&g, &[0; MX]);
                    assert!(s.outs > 0 && !s.draw.is_empty()); let d = cards::describe([h[0], h[1]], &b); assert!(d.draw.fd || d.draw.st_ranks > 0);
                    assert_eq!(s.allin, allin); (if b.len() == 4 { 2 * s.outs } else if allin { if s.outs > 8 { 32 + 3 * (s.outs - 8) } else { 4 * s.outs } } else { 3 * s.outs }) as f64
                }
                "combos" => {
                    let ask = q["ask"].as_str().unwrap(); let name = ask.split("combinations of ").nth(1).unwrap(); let suited = name.starts_with("suited ");
                    let ranks = name.trim_start_matches("suited ").as_bytes(); let a = cards::RANKS.iter().position(|c| *c == ranks[0]).unwrap() as u8; let b = cards::RANKS.iter().position(|c| *c == ranks[1]).unwrap() as u8;
                    let used: Vec<u8> = cards_at(&q, "cards").into_iter().chain(cards_at(&q, "board")).collect();
                    let left = |rank| (0..4u8).filter(|s| !used.contains(&(rank * 4 + s))).count();
                    if a == b { let n = left(a); (n * n.saturating_sub(1) / 2) as f64 }
                    else if suited { (0..4u8).filter(|s| !used.contains(&(a * 4 + s)) && !used.contains(&(b * 4 + s))).count() as f64 }
                    else { (left(a) * left(b)) as f64 }
                }
                "base" => { let i = replay.below(8); assert!(q["ask"].as_str().unwrap().starts_with(BASE[i].0)); assert_eq!(BASE[i].0.starts_with("A 3-bet"), q["steps"][1].as_str().unwrap().contains("re-raises")); assert!(q["steps"][0].as_str().unwrap().contains(&samples[i].to_string())); rates[i] }
                _ => unreachable!(),
            };
            assert!((answer - expected).abs() < 1e-10, "{kind}: {q}");
        } }
    }
    #[test]
    fn calc_boundaries() {
        assert!(new("unknown", &json!({}), "mixed", &mut Rng::new(1)).is_none());
        let q = question("price", "How often?".into(), vec!["Test.".into()], 25.0, 3.0, vec!["One in four.".into()], 10);
        for x in [22.0, 25.0, 28.0] { assert_eq!(check(&q, x)["ok"], true); }
        for x in [21.999, 28.001, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] { let c = check(&q, x); assert_eq!(c["ok"], false); clean(&c, "check"); }
    }
}
