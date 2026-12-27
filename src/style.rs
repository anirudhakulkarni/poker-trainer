// Which standard player type are you? The types and their full-ring ranges are PokerStrategy.com's published ones
// ("How to Use PokerTracker Stats"), used unchanged. Bayes' rule turns your counts into odds for each type.
use crate::{db::Db, game::*, spot::Spot};
use serde_json::{json, Value};
pub struct Type { pub id: &'static str, pub name: &'static str, pub vpip: [f64; 2], pub pfr: [f64; 2], pub wts: [f64; 2], pub af: [f64; 2], pub what: &'static str, pub good: &'static str, pub beat: &'static str, pub fix: &'static str }
pub const TYPES: [Type; 7] = [
    Type { id: "rock", name: "Rock", vpip: [5., 12.], pfr: [0., 7.], wts: [18., 28.], af: [0.5, 3.5], what: "You play very few hands, almost all of them strong.", good: "You rarely lose a big pot with a bad hand.", beat: "They steal your blinds and fold whenever you bet, so your good hands don't get paid.", fix: "Open more hands from the cutoff and button. That's where tight players give up the most." },
    Type { id: "tp", name: "Tight-passive", vpip: [13., 20.], pfr: [0., 5.], wts: [18., 32.], af: [0.5, 4.0], what: "You pick good hands, then call with them instead of raising.", good: "Your hand selection is already sound.", beat: "They fold when you finally raise, and see cheap cards when you don't.", fix: "When you're first in, raise or fold. Most hands you limp with now should be raises or folds." },
    Type { id: "tag", name: "Tight-aggressive", vpip: [13., 20.], pfr: [7., 13.], wts: [16., 28.], af: [0.5, 4.0], what: "You play a limited set of hands and raise most of them.", good: "This is the style most coaches teach first, and usually the most profitable one to learn.", beat: "Good players fold to your big bets and attack when you check.", fix: "Keep the base. Add value bets on the river, and call less against passive players." },
    Type { id: "lp", name: "Loose-passive", vpip: [23., 40.], pfr: [0., 10.], wts: [22., 35.], af: [0.5, 4.0], what: "You see a lot of flops and mostly call.", good: "You're in plenty of pots, so you'll get lots of practice after the flop.", beat: "They raise your limps with better hands and value bet you on every street.", fix: "Cut the hands you limp and call with. Fixing this saves more than anything you can learn after the flop." },
    Type { id: "lag", name: "Loose-aggressive", vpip: [23., 40.], pfr: [15., 28.], wts: [22., 28.], af: [1.5, 4.0], what: "You play many hands and keep the pressure on.", good: "You win pots without the best hand, and your big hands get paid.", beat: "They wait for a good pair and call you down.", fix: "Against players who never fold, bluff less. This style needs the most skill, so tighten up in early seats first." },
    Type { id: "maniac", name: "Maniac", vpip: [30., 75.], pfr: [25., 65.], wts: [21., 35.], af: [4.0, 7.0], what: "You raise and bet with almost anything.", good: "Nobody can put you on a hand.", beat: "They sit back with a decent hand and let you bet it for them.", fix: "Halve the hands you raise with, and stop bluffing people who call." },
    Type { id: "station", name: "Calling station", vpip: [20., 100.], pfr: [0., 10.], wts: [35., 80.], af: [0.0, 1.5], what: "You play many hands and rarely fold once you have something.", good: "You're almost impossible to bluff.", beat: "They never bluff you and bet every good hand big.", fix: "Before calling a turn or river bet, check the price and ask what this player bluffs with." },
];
/// The rulebook's showdown numbers at each table, measured with `poker-trainer targets 2500`: (table, went to showdown %, won at showdown %, hands).
pub const SHOWDOWN: [(&str, f64, f64, u32); 3] = [("soft", 41.2, 44.4, 2500), ("mixed", 36.3, 49.3, 2500), ("tough", 31.8, 47.5, 2500)];
#[derive(Clone, Default, Debug)]
pub struct Cnt { pub hands: u32, pub vpip: u32, pub pfr: u32, pub limp: u32, pub tbo: u32, pub tb: u32, pub agg: u32, pub call: u32, pub saw: u32, pub sd: u32, pub won: u32, pub cbo: u32, pub cb: u32, pub fco: u32, pub fc: u32 }
fn add(a: &mut Cnt, b: &Cnt) { a.limp += b.limp; a.tbo += b.tbo; a.tb += b.tb; a.agg += b.agg; a.call += b.call; a.saw += b.saw; a.sd += b.sd; a.won += b.won; a.cbo += b.cbo; a.cb += b.cb; a.fco += b.fco; a.fc += b.fc; }
fn ln_bin(k: f64, n: f64, p: f64) -> f64 { let p = p.clamp(1e-4, 1.0 - 1e-4); k * p.ln() + (n - k) * (1.0 - p).ln() }
/// Average likelihood over a published range, every value in it equally likely beforehand.
fn avg(lo: f64, hi: f64, f: impl Fn(f64) -> f64) -> f64 { const M: usize = 40; let v: Vec<f64> = (0..M).map(|i| f(lo + (hi - lo) * (i as f64 + 0.5) / M as f64)).collect(); let m = v.iter().cloned().fold(f64::MIN, f64::max); m + (v.iter().map(|x| (x - m).exp()).sum::<f64>() / M as f64).ln() }
pub fn odds(c: &Cnt) -> Vec<f64> {
    let n = c.hands as f64; let l: Vec<f64> = TYPES.iter().map(|t| {
        let mut s = avg(t.vpip[0] / 100., t.vpip[1] / 100., |v| ln_bin(c.vpip as f64, n, v)) + avg(t.pfr[0] / 100., t.pfr[1] / 100., |p| ln_bin(c.pfr as f64, n, p));
        // Showdown rate is left out on purpose: in live-style limped pots even a solid regular reaches showdown 40-55% of the
        // time, against a published 19 to 25%, and using it mislabelled most players in testing.
        if c.agg + c.call > 0 { s += avg(t.af[0], t.af[1], |a| ln_bin(c.agg as f64, (c.agg + c.call) as f64, a / (1.0 + a))); } s }).collect();
    let m = l.iter().cloned().fold(f64::MIN, f64::max); let z: f64 = l.iter().map(|x| (x - m).exp()).sum(); l.iter().map(|x| (x - m).exp() / z).collect()
}
/// Adds one of the hero's decisions to the counts. Returns whether it was voluntary money and a raise before the flop.
pub fn tally(c: &mut Cnt, g: &G, me: usize, a: Act) -> (bool, bool) {
    let a = g.clean(a); let tc = g.to_call(); let raise = matches!(a, Act::To(_)); let call = a == Act::Call && tc > 0;
    if g.street == 0 { if g.raises == 1 && g.opener as usize != me { c.tbo += 1; if raise { c.tb += 1; } } if g.raises == 0 && call { c.limp += 1; } return (raise || call, raise); }
    if raise { c.agg += 1; } if call { c.call += 1; }
    if g.street == 1 && g.cur == 0 && g.aggr == me as i8 { c.cbo += 1; if raise { c.cb += 1; } }
    if g.street == 1 && g.raises == 1 && g.cur_aggr == g.aggr && g.aggr != me as i8 { c.fco += 1; if a == Act::Fold { c.fc += 1; } }
    (false, false)
}
/// Tournaments on their own, since prize money and rising blinds don't mix with cash numbers: each tournament's finish and prize
/// (read from the saved hand histories), and how your decisions went over time.
/// Where you stand at each table: hands, results, what mistakes cost, and how many decisions were right. Decisions are matched to the
/// hand they were made in by time.
pub fn tables(db: &Db) -> Value {
    let q = |s: &str, f: &mut dyn FnMut(&rusqlite::Row)| { let mut st = db.0.prepare(s).unwrap(); let mut r = st.query([]).unwrap(); while let Ok(Some(x)) = r.next() { f(x); } };
    let mut hands: Vec<(i64, String, f64, f64)> = vec![]; q("SELECT ts,tbl,net,lost FROM hands WHERE mode='cash' ORDER BY ts,id", &mut |r| hands.push((r.get(0).unwrap_or(0), r.get(1).unwrap_or_default(), r.get(2).unwrap_or(0.0), r.get(3).unwrap_or(0.0))));
    let mut right: std::collections::HashMap<String, (u32, u32)> = Default::default(); let mut p = 0;
    q("SELECT ts,verdict FROM decisions WHERE mode='cash' ORDER BY ts,id", &mut |r| { let t: i64 = r.get(0).unwrap_or(0); while p < hands.len() && hands[p].0 < t { p += 1; } if p >= hands.len() { return; } let v: String = r.get(1).unwrap_or_default(); let e = right.entry(hands[p].1.clone()).or_default(); e.0 += 1; if v == "best" || v == "good" { e.1 += 1; } });
    let per = |t: &str| { let h: Vec<&(i64, String, f64, f64)> = hands.iter().filter(|x| x.1 == t).collect(); let n = h.len() as f64; let (d, ok) = right.get(t).copied().unwrap_or((0, 0)); let last: Vec<&&(i64, String, f64, f64)> = h.iter().rev().take(200).collect();
        json!({"hands": h.len(), "won100": if n > 0.0 { h.iter().map(|x| x.2).sum::<f64>() / n * 100.0 } else { 0.0 }, "lost100": if n > 0.0 { h.iter().map(|x| x.3).sum::<f64>() / n * 100.0 } else { 0.0 }, "recent100": if last.is_empty() { Value::Null } else { json!(last.iter().map(|x| x.3).sum::<f64>() / last.len() as f64 * 100.0) }, "decisions": d, "right": ok}) };
    let t = tourney(db); json!({"soft": per("soft"), "mixed": per("mixed"), "tough": per("tough"), "tourney": {"hands": t["hands"], "played": t["played"], "cashes": t["cashes"], "prizes": t["prizes"], "decisions": t["decisions"], "right": t["right"]}})
}
pub fn tourney(db: &Db) -> Value {
    let q = |s: &str, f: &mut dyn FnMut(&rusqlite::Row)| { let mut st = db.0.prepare(s).unwrap(); let mut r = st.query([]).unwrap(); while let Ok(Some(x)) = r.next() { f(x); } };
    let mut ts: Vec<(String, i64, i64, usize, Option<(i64, i64)>)> = vec![]; // id, first, last, hands, (place, prize)
    q("SELECT ts,text FROM history WHERE mode='tourney' ORDER BY id", &mut |r| { let t: i64 = r.get(0).unwrap_or(0); let x: String = r.get(1).unwrap_or_default();
        let id = x.split("Tournament #").nth(1).and_then(|y| y.split(|c: char| !c.is_ascii_digit()).next()).unwrap_or("").to_string();
        if ts.last().map_or(true, |l| l.0 != id) { ts.push((id.clone(), t, t, 0, None)); } let l = ts.last_mut().unwrap(); l.2 = t; l.3 += 1;
        if let Some(p) = x.split("Hero finished the tournament in ").nth(1) { let place: i64 = p.chars().take_while(|c| c.is_ascii_digit()).collect::<String>().parse().unwrap_or(0); let prize: i64 = p.split("received $").nth(1).and_then(|y| y.split('.').next()).and_then(|y| y.parse().ok()).unwrap_or(0); l.4 = Some((place, prize)); }
        if x.contains("Hero wins the tournament") { l.4 = Some((1, 450)); } });
    let mut hands: Vec<(i64, f64)> = vec![]; q("SELECT ts,lost FROM hands WHERE mode='tourney' ORDER BY id", &mut |r| hands.push((r.get(0).unwrap_or(0), r.get(1).unwrap_or(0.0))));
    let mut dec: Vec<(bool, bool)> = vec![]; // after the flop?, right?
    q("SELECT spot,verdict FROM decisions WHERE mode='tourney' ORDER BY id", &mut |r| { let v: String = r.get(1).unwrap_or_default(); let post = serde_json::from_str::<Spot>(&r.get::<_, String>(0).unwrap_or_default()).map(|s| { let mut g = s.fresh(); for a in &s.acts { g.apply(*a); } g.street > 0 }).unwrap_or(false); dec.push((post, v == "best" || v == "good")); });
    let w = 100usize; let step = (hands.len() / 30).max(5); let mut ev = vec![]; let mut k = 20.min(hands.len());
    while hands.len() >= 20 { let lo = k.saturating_sub(w); ev.push(json!({"hands": k, "ev": hands[lo..k].iter().map(|x| x.1).sum::<f64>() / (k - lo) as f64 * 100.0})); if k == hands.len() { break; } k = (k + step).min(hands.len()); }
    let dw = 60usize; let mut right = vec![]; let mut k = 20.min(dec.len()); let dstep = (dec.len() / 30).max(5);
    while dec.len() >= 20 { let lo = k.saturating_sub(dw); let sl = &dec[lo..k]; let pc = |post: bool| { let x: Vec<&(bool, bool)> = sl.iter().filter(|d| d.0 == post).collect(); if x.len() < 8 { Value::Null } else { json!(x.iter().filter(|d| d.1).count() as f64 / x.len() as f64 * 100.0) } };
        right.push(json!({"decisions": k, "pre": pc(false), "post": pc(true)})); if k == dec.len() { break; } k = (k + dstep).min(dec.len()); }
    let done: Vec<&(String, i64, i64, usize, Option<(i64, i64)>)> = ts.iter().filter(|t| t.4.is_some()).collect();
    json!({"hands": hands.len(), "decisions": dec.len(), "right": dec.iter().filter(|d| d.1).count(), "tournaments": ts.iter().rev().map(|t| json!({"start": t.1, "end": t.2, "hands": t.3, "place": t.4.map(|x| x.0), "prize": t.4.map(|x| x.1)})).collect::<Vec<_>>(),
        "played": done.len(), "prizes": done.iter().map(|t| t.4.unwrap().1).sum::<i64>(), "cashes": done.iter().filter(|t| t.4.unwrap().1 > 0).count(), "ev": ev, "rightTrend": right, "window": w, "dwindow": dw})
}
/// `table`: only hands from that table (soft, mixed or tough); None for every cash hand.
pub fn report(db: &Db, table: Option<&str>) -> Value {
    let q = |s: &str, f: &mut dyn FnMut(&rusqlite::Row)| { let mut st = db.0.prepare(s).unwrap(); let mut r = st.query([]).unwrap(); while let Ok(Some(x)) = r.next() { f(x); } };
    // every cash hand in order, then attach your decisions to the hand they belong to
    let mut rows: Vec<(i64, f64, f64, bool)> = vec![]; let mut tbls: Vec<String> = vec![]; q("SELECT ts,net,lost,played,tbl FROM hands WHERE mode='cash' ORDER BY id", &mut |r| { rows.push((r.get(0).unwrap_or(0), r.get(1).unwrap_or(0.), r.get(2).unwrap_or(0.), r.get::<_, i64>(3).unwrap_or(0) == 1)); tbls.push(r.get(4).unwrap_or_default()); });
    // each decision comes with what the rulebook said at the time (re-graded if the rules changed since)
    let mut gs: Vec<(String, i64, i64, Vec<(Spot, Act, String, bool)>)> = vec![];
    q("SELECT d.ts,d.spot,d.act,COALESCE(a.now_best,a.best,''),d.verdict FROM decisions d LEFT JOIN advice a ON a.decision=d.id WHERE d.mode='cash' ORDER BY d.id", &mut |r| { let (t, s, a, b, vd): (i64, String, String, String, String) = (r.get(0).unwrap_or(0), r.get(1).unwrap_or_default(), r.get(2).unwrap_or_default(), r.get(3).unwrap_or_default(), r.get(4).unwrap_or_default()); if let (Ok(s), Ok(a)) = (serde_json::from_str::<Spot>(&s), serde_json::from_str::<Act>(&a)) { let k = format!("{:?}{:?}{}", s.hole, s.board, s.btn); let ok = vd == "best" || vd == "good"; match gs.last_mut() { Some(g) if g.0 == k => { g.2 = t; g.3.push((s, a, b, ok)); } _ => gs.push((k, t, t, vec![(s, a, b, ok)])) } } });
    let nh = rows.len(); let mut v = vec![(false, false); nh]; let mut at = 0; let mut vb = vec![(false, false); nh];
    let (mut ph, mut pb, mut dq) = (vec![Cnt::default(); nh], vec![Cnt::default(); nh], vec![[0u32; 4]; nh]); // per hand: yours, the rulebook's, and [decisions, right] before and after the flop
    let book = |g: &G, b: &str| match b { "fold" => Some(Act::Fold), "call" | "check" => Some(Act::Call), "raise" | "bet" | "allin" => Some(Act::To(g.cur * 3 + g.bb)), _ => None };
    for i in 0..gs.len() { let next = gs.get(i + 1).map(|g| g.1).unwrap_or(i64::MAX); let Some(j) = (at..rows.len()).find(|j| rows[*j].3 && rows[*j].0 >= gs[i].2) else { break }; if rows[j].0 > next { continue; } at = j + 1;
        for (s, a, b, ok) in &gs[i].3 { let mut g = s.fresh(); for x in &s.acts { g.apply(*x); } let (x, y) = tally(&mut ph[j], &g, s.hero, *a); v[j].0 |= x; v[j].1 |= y; if let Some(b) = book(&g, b) { let (x, y) = tally(&mut pb[j], &g, s.hero, b); vb[j].0 |= x; vb[j].1 |= y; } let k = if g.street == 0 { 0 } else { 2 }; dq[j][k] += 1; dq[j][k + 1] += *ok as u32; } }
    // the saved hand histories, matched to hands in order: hands folded for you still count as times someone raised before you, and showdowns come from here
    let mut p = 0; q("SELECT ts,spot,played FROM history WHERE mode='cash' ORDER BY id", &mut |r| { let t: i64 = r.get(0).unwrap_or(0); while p < nh && rows[p].0 < t { p += 1; } if p >= nh { return; } let j = p; p += 1; let Ok(s) = serde_json::from_str::<Spot>(&r.get::<_, String>(1).unwrap_or_default()) else { return };
        if r.get::<_, i64>(2).unwrap_or(1) == 0 { let mut g = s.fresh(); for a in &s.acts { if g.street == 0 && !g.done && g.turn == s.hero { if g.raises == 1 && g.opener as usize != s.hero { ph[j].tbo += 1; pb[j].tbo += 1; } break; } g.apply(*a); } }
        let mut g = s.fresh(); let mut saw = false; for a in &s.acts { g.apply(*a); if g.street > 0 && !g.is_folded(s.hero) { saw = true; } } if saw { ph[j].saw += 1; if !g.is_folded(s.hero) && g.live() > 1 { ph[j].sd += 1; let e = g.settle()[s.hero] - g.stack[s.hero]; if e > 0 { ph[j].won += 1; } } } });
    // one table only: keep that table's hands, in order, and everything worked out for them
    let tf = table.filter(|t| ["soft", "mixed", "tough"].contains(t)); let keep: Vec<usize> = (0..nh).filter(|j| tf.map_or(true, |t| tbls[*j] == t)).collect();
    let rows: Vec<(i64, f64, f64, bool)> = keep.iter().map(|j| rows[*j]).collect(); let ph: Vec<Cnt> = keep.iter().map(|j| ph[*j].clone()).collect(); let pb: Vec<Cnt> = keep.iter().map(|j| pb[*j].clone()).collect();
    let dq: Vec<[u32; 4]> = keep.iter().map(|j| dq[*j]).collect(); let v: Vec<(bool, bool)> = keep.iter().map(|j| v[*j]).collect(); let vb: Vec<(bool, bool)> = keep.iter().map(|j| vb[*j]).collect(); let nh = rows.len();
    let sum = |p: &[Cnt], v: &[(bool, bool)]| { let mut c = Cnt { hands: v.len() as u32, vpip: v.iter().filter(|x| x.0).count() as u32, pfr: v.iter().filter(|x| x.1).count() as u32, ..Default::default() }; for x in p { add(&mut c, x); } c };
    let (c, bk) = (sum(&ph, &v), sum(&pb, &vb));
    let n = nh; let skipped = rows.iter().filter(|r| !r.3).count(); let p = odds(&c); let best = (0..7).max_by(|a, b| p[*a].partial_cmp(&p[*b]).unwrap()).unwrap();
    let w = (n / 8).max(25); let trail: Vec<Value> = (1..=n / w).map(|k| { let s = &v[..(k * w).min(n)]; let m = s.len() as f64; json!([s.iter().filter(|x| x.0).count() as f64 / m * 100., s.iter().filter(|x| x.1).count() as f64 / m * 100., k * w]) }).collect();
    // after losing a big pot, do you play differently for the next ten hands?
    let mut hot = vec![false; n]; for i in 0..n { if rows[i].1 <= -30.0 { for h in hot.iter_mut().take((i + 11).min(n)).skip(i + 1) { *h = true; } } }
    let part = |on: bool| { let ix: Vec<usize> = (0..n).filter(|i| hot[*i] == on).collect(); let m = ix.len().max(1) as f64; json!({"n": ix.len(), "vpip": ix.iter().filter(|i| v[**i].0).count() as f64 / m * 100., "lost": ix.iter().map(|i| rows[*i].2).sum::<f64>() / m * 100.}) };
    let f = |k: u32, d: u32| if d > 0 { json!(k as f64 / d as f64 * 100.) } else { Value::Null };
    // Target: what the rulebook did. High or low only when the gap is bigger than luck explains for that many chances (two standard errors, and at least 3 points).
    let (sdw, sdn, sdh) = SHOWDOWN.iter().find(|x| x.0 == tf.unwrap_or(db.settings()["table"].as_str().unwrap_or("soft"))).map(|x| (x.1, x.2, x.3)).unwrap_or((SHOWDOWN[0].1, SHOWDOWN[0].2, SHOWDOWN[0].3));
    let side = |you: f64, tgt: f64, obs: u32| -> &'static str { if obs == 0 { return ""; } let p = tgt.clamp(1., 99.) / 100.; let m = (2. * (p * (1. - p) / obs as f64).sqrt() * 100.).max(3.); if you > tgt + m { "High" } else if you < tgt - m { "Low" } else { "On target" } };
    let pc = |k: u32, d: u32| if d > 0 { Some(k as f64 / d as f64 * 100.) } else { None };
    let stat = |id: &str, name: &str, val: Value, obs: u32, tgt: Option<f64>, need: u32, have: u32, how: String| { let st = match (val.as_f64(), tgt) { (Some(x), Some(t)) => if id == "af" { side(x / (1. + x) * 100., t / (1. + t) * 100., obs) } else { side(x, t, obs) }, _ => "" }; json!({"id": id, "name": name, "val": val, "obs": obs, "tgt": tgt, "st": st, "need": need, "have": have, "how": how}) };
    let bt = |k: u32, d: u32| if d > 0 { format!(" The rulebook would have done it in {k} of those {d}.") } else { String::new() };
    // trends: every point is your last 200 hands (fewer at the start), with the rulebook's answers in the same spots
    let w = 200; let stp = (nh / 30).max(20); let mut pts = vec![]; let mut k = 50.min(nh);
    while nh >= 50 { let lo = k.saturating_sub(w); let (u, b) = (sum(&ph[lo..k], &v[lo..k]), sum(&pb[lo..k], &vb[lo..k])); let d = dq[lo..k].iter().fold([0u32; 4], |a, x| [a[0] + x[0], a[1] + x[1], a[2] + x[2], a[3] + x[3]]); let m = (k - lo) as u32;
        let r = |a: u32, d: u32, x: u32, e: u32| json!([pc(a, d), pc(x, e), d]);
        pts.push(json!({"hands": k, "m": m, "ev": rows[lo..k].iter().map(|x| x.2).sum::<f64>() / m as f64 * 100., "pre": [pc(d[1], d[0]), Value::Null, d[0]], "post": [pc(d[3], d[2]), Value::Null, d[2]],
            "vpip": r(u.vpip, m, b.vpip, m), "pfr": r(u.pfr, m, b.pfr, m), "limp": r(u.limp, m, b.limp, m), "tb": r(u.tb, u.tbo, b.tb, b.tbo), "cb": r(u.cb, u.cbo, b.cb, b.cbo), "fc": r(u.fc, u.fco, b.fc, b.fco),
            "af": r(u.agg, u.agg + u.call, b.agg, b.agg + b.call), "wts": [pc(u.sd, u.saw), Some(sdw), u.saw], "wsd": [pc(u.won, u.sd), Some(sdn), u.sd]}));
        if k == nh { break; } k = (k + stp).min(nh); }
    json!({"hands": n, "skipped": skipped, "best": best, "types": TYPES.iter().enumerate().map(|(i, t)| json!({"id": t.id, "name": t.name, "p": p[i], "vpip": t.vpip, "pfr": t.pfr, "wts": t.wts, "af": t.af, "what": t.what, "good": t.good, "beat": t.beat, "fix": t.fix})).collect::<Vec<_>>(), "trail": trail, "after": part(true), "usual": part(false),
        "vpip": f(c.vpip, c.hands), "pfr": f(c.pfr, c.hands), "stats": [
            stat("vpip", "Hands played (VPIP)", f(c.vpip, c.hands), c.hands, pc(bk.vpip, bk.hands), 100, c.hands, format!("You put money in by choice before the flop in {} of {} hands. Posting a blind doesn't count. With the same cards the rulebook played {}. The published range for a solid full-ring player is 13 to 20%.", c.vpip, c.hands, bk.vpip)),
            stat("pfr", "Hands raised (PFR)", f(c.pfr, c.hands), c.hands, pc(bk.pfr, bk.hands), 100, c.hands, format!("You raised before the flop in {} of {} hands. With the same cards the rulebook raised {}. The published range is 8 to 14%.", c.pfr, c.hands, bk.pfr)),
            stat("af", "Aggression factor", if c.call > 0 { json!(c.agg as f64 / c.call as f64) } else { Value::Null }, c.agg + c.call, if bk.call > 0 { Some(bk.agg as f64 / bk.call as f64) } else { None }, 150, c.hands, format!("After the flop you bet or raised {} times and called {} times. Divide the first by the second. In the same spots the rulebook would have bet or raised {} times and called {} times. The published range of 1.5 to 3.5 is for online games; against players who call too much, betting your good hands pushes it far higher.", c.agg, c.call, bk.agg, bk.call)),
            stat("wts", "Went to showdown", f(c.sd, c.saw), c.saw, Some(sdw), 500, c.hands, format!("You reached showdown in {} of the {} hands where you saw a flop. The target is the rulebook playing {sdh} hands at your table: it gets to showdown {sdw:.0}% of the time, because many small pots are checked down.", c.sd, c.saw)),
            stat("wsd", "Won at showdown", f(c.won, c.sd), c.sd, Some(sdn), 1000, c.hands, format!("You won {} of {} showdowns. The rulebook, playing {sdh} hands at your table, wins {sdn:.0}% of its showdowns. Lower than that with many showdowns means calling with weak hands.", c.won, c.sd)),
            stat("tb", "Re-raised before the flop", f(c.tb, c.tbo), c.tbo, pc(bk.tb, bk.tbo), 150, c.hands, format!("You re-raised {} of the {} times someone raised before you.{}", c.tb, c.tbo, bt(bk.tb, bk.tbo))),
            stat("limp", "Limped", f(c.limp, c.hands), c.hands, pc(bk.limp, bk.hands), 100, c.hands, format!("You just called the big blind in {} of {} hands. With the same cards the rulebook limped {}, all of them behind other limpers.", c.limp, c.hands, bk.limp)),
            stat("cb", "Continuation bet", f(c.cb, c.cbo), c.cbo, pc(bk.cb, bk.cbo), 500, c.hands, format!("You bet the flop {} of the {} times you had raised before it and nobody had bet.{}", c.cb, c.cbo, bt(bk.cb, bk.cbo))),
            stat("fc", "Folded to a flop bet from the raiser", f(c.fc, c.fco), c.fco, pc(bk.fc, bk.fco), 500, c.hands, format!("You folded {} of the {} times the raiser bet the flop into you.{}", c.fc, c.fco, bt(bk.fc, bk.fco)))], "trend": pts, "w": w, "table": tf})
}
