//! The training plan: how well each skill holds up (mastery), what to practice next (belts and active corrections),
//! which spots the focused table deals, and "Today's session", which strings it all together behind one button.
use crate::{app::*, cards::*, db::*, ranges, spot::*};
use rusqlite::params;
use serde_json::{json, Value};
use std::collections::HashMap;

/// Decisions that say something about skill: real cash hands, jump-in spots and decision drills.
const SKILL: &str = "mode IN ('cash','focus','spot')";
pub const BIG: [&str; 4] = ["vs_river_bet", "vs_turn_bet", "vs_postflop_raise", "vs_3bet"];
pub const BELT1: [&str; 10] = ["open", "limpers", "vs_raise", "vs_3bet", "bb_defend", "vs_river_bet", "vs_turn_bet", "vs_postflop_raise", "river_bet", "barrel"];
const CALC1: [(&str, &str); 3] = [("signs", "Counting signs of strength"), ("price", "The price of a call"), ("outs", "Counting a draw")];
const BELT2: [&str; 5] = ["cbet", "cbet_multi", "stab", "draws", "vs_flop_bet"];
/// The chart quiz that goes with each kind of decision before the flop.
pub fn modules(c: &str) -> &'static [&'static str] { match c { "open" => &["early", "late"], "limpers" => &["limp"], "vs_raise" => &["vsraise"], "vs_3bet" => &["vs3"], "bb_defend" => &["bb"], _ => &[] } }
/// Each skill as one rule, the way he'd say it at the table. These restate the rulebook; they add nothing to it.
pub fn rule(c: &str) -> &'static str { match c {
    "open" => "Everyone folded to you: raise the hands on your seat's chart and fold the rest.",
    "limpers" => "Someone limped: raise the best hands, play behind only with the hands the chart lists, fold the rest.",
    "vs_raise" => "Someone raised: fold most hands. Re-raise only the best and call with a few.",
    "vs_3bet" => "Someone re-raised: that's real strength. Go on with only the top few hands.",
    "bb_defend" => "In the big blind against a raise: call only the chart's hands. Money already in the pot isn't yours.",
    "vs_river_bet" => "A river bet is 2 signs of strength before anything else. Count them, then compare your win chance with the price.",
    "vs_turn_bet" => "Facing a turn bet: count their signs of strength, then compare your win chance with the price.",
    "vs_flop_bet" => "Facing a flop bet: count their signs of strength, then compare your win chance with the price.",
    "vs_postflop_raise" => "A raise after the flop adds 2 signs of strength. One pair is usually a fold.",
    "river_bet" => "On the river, bet only if worse hands will call more than half the time you're called.",
    "barrel" => "On the turn, bet top pair or better again. With less, check.",
    "cbet" => "One opponent, and you raised before the flop: bet top pair or better for value. With less, usually bet about a third of the pot. That only has to work 25% of the time, 30% with a safety margin, and we estimate most players fold 30% to 45%. With less than top pair, check against a calling station, someone nearly all-in, someone who has shown interest, or in a re-raised pot. If the minimum bet is more than a third of the pot, bet only when the folds you expect reach bet ÷ (pot + bet), plus 5 points.",
    "cbet_multi" => "Several opponents: bet top pair or better, and check the rest. Someone usually has a piece.",
    "stab" => "Checked to you and you didn't raise before the flop: bet top pair or better. Otherwise usually check.",
    "draws" => "With a draw: count the cards that complete it, turn that into a chance, and compare it with the price.",
    _ => "Compare your win chance against their likely hands with the price." } }

/// Small additions to older databases. Safe to run every start.
pub fn init(db: &Db) {
    let _ = db.0.execute("ALTER TABLE decisions ADD COLUMN think INT DEFAULT 0", []); // fails harmlessly once it exists
    let _ = db.0.execute("ALTER TABLE decisions ADD COLUMN live INT DEFAULT 0", []);
    let _ = db.0.execute_batch("CREATE TABLE IF NOT EXISTS sessions(id INTEGER PRIMARY KEY, ts INT, minutes REAL, kind TEXT, guess_play TEXT, guess_run TEXT, right INT, total INT, lost REAL, luck REAL, notes TEXT);");
    if db.get("think_filled").is_some() { return; }
    // earlier decisions: the time taken was logged next to the grade, in the same second and with the same cost
    let mut log: HashMap<(i64, i64), i64> = HashMap::new();
    if let Ok(mut s) = db.0.prepare("SELECT ts, json_extract(data,'$.loss'), json_extract(data,'$.think') FROM events WHERE kind='grade'") { if let Ok(r) = s.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, f64>(1).unwrap_or(0.0), r.get::<_, i64>(2).unwrap_or(0)))) { for (t, l, k) in r.filter_map(|x| x.ok()) { if k > 0 { log.insert((t, (l * 1000.0).round() as i64), k); } } } }
    let ids: Vec<(i64, i64, f64)> = db.0.prepare("SELECT id,ts,loss FROM decisions WHERE coalesce(think,0)=0").ok().map(|mut s| s.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?))).map(|r| r.filter_map(|x| x.ok()).collect()).unwrap_or_default()).unwrap_or_default();
    if let Ok(tx) = db.0.unchecked_transaction() { for (id, t, l) in ids { let k = (l * 1000.0).round() as i64; if let Some(x) = [0, -1, 1].iter().find_map(|d| log.get(&(t + d, k))) { let _ = db.0.execute("UPDATE decisions SET think=? WHERE id=?", params![x, id]); } } let _ = tx.commit(); }
    db.set("think_filled", &json!(true));
}

fn median(mut v: Vec<i64>) -> Option<i64> { if v.is_empty() { return None; } v.sort(); Some(v[v.len() / 2]) }
struct Dec { loss: f64, right: bool, blunder: bool, unsure: bool, think: i64 }

/// How a skill stands: 1 blind spot, 2 known gap, 3 knows it but still thinking, 4 automatic. 0 when there's too little to say.
/// `flags` is whether he uses "Not sure?" at all: without any flags, silence isn't confidence.
pub fn level(n: usize, right: f64, sure_wrong: f64, unsure: f64, slow: bool, flags: bool, blunders: usize) -> i64 {
    if n < 12 { return 0; }
    if right < 0.70 || flags && sure_wrong >= 0.15 && right < 0.85 { 1 } else if right < 0.85 { 2 } else if right < 0.90 || slow || unsure > 0.15 || blunders > 0 { 3 } else { 4 }
}
pub const LEVELS: [&str; 5] = ["Too few yet", "Blind spot", "Known gap", "Knows it, still thinking", "Automatic"];

fn answers(db: &Db, kind: &str, mods: &[&str], n: usize) -> (usize, f64, Option<i64>) {
    let l: Vec<(i64, i64)> = mods.iter().flat_map(|m| db.0.prepare("SELECT ok,ms,id FROM drills WHERE kind=? AND module=? ORDER BY id DESC LIMIT ?").ok().map(|mut s| s.query_map(params![kind, m, n as i64], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1).unwrap_or(0)))).map(|r| r.filter_map(|x| x.ok()).collect::<Vec<_>>()).unwrap_or_default()).unwrap_or_default()).collect();
    (l.len(), l.iter().map(|x| x.0 as f64).sum::<f64>() / l.len().max(1) as f64, median(l.iter().map(|x| x.1).filter(|x| *x > 0).collect()))
}

/// Does he play worse after a big pot or a big mistake? For each time it happened: right decisions in the 20 after, less the 20 before,
/// so a bad early week can't pass for tilt. It counts as real only beyond two and a half standard errors, over at least 10 times,
/// because three questions are asked at once.
pub fn pressure(db: &Db) -> Value {
    let d: Vec<(i64, bool, bool)> = db.0.prepare("SELECT ts,verdict FROM decisions WHERE mode='cash' ORDER BY id").ok().map(|mut s| s.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?))).map(|r| r.filter_map(|x| x.ok()).map(|(t, v)| (t, v == "best" || v == "good", v == "blunder")).collect()).unwrap_or_default()).unwrap_or_default();
    let pots = |q: &str| -> Vec<i64> { db.0.prepare(&format!("SELECT ts FROM hands WHERE mode='cash' AND {q} ORDER BY id")).ok().map(|mut s| s.query_map([], |r| r.get(0)).map(|r| r.filter_map(|x| x.ok()).collect()).unwrap_or_default()).unwrap_or_default() };
    let one = |id: &str, label: &str, at: Vec<i64>| {
        let share = |x: &[(i64, bool, bool)]| x.iter().filter(|y| y.1).count() as f64 / x.len() as f64;
        let g: Vec<f64> = at.iter().filter_map(|t| { let i = d.partition_point(|x| x.0 <= *t); let j = d.partition_point(|x| x.0 < *t - 180); // the hand itself, about three minutes, is left out
            let a: Vec<_> = d[i..].iter().take(20).take_while(|x| x.0 - t < 1800).copied().collect(); let b: Vec<_> = d[..j].iter().rev().take(20).take_while(|x| t - x.0 < 1980).copied().collect(); if a.len() < 8 || b.len() < 8 { None } else { Some(share(&a) - share(&b)) } }).collect();
        let n = g.len(); let m = g.iter().sum::<f64>() / n.max(1) as f64; let se = if n > 1 { (g.iter().map(|x| (x - m).powi(2)).sum::<f64>() / (n - 1) as f64 / n as f64).sqrt() } else { 0.0 };
        json!({"id": id, "label": label, "n": n, "diff": m, "pm": 2.5 * se, "real": n >= 10 && se > 0.0 && m.abs() > 2.5 * se}) };
    json!([one("lost", "Losing a pot of 30 big blinds or more", pots("net<=-30")), one("won", "Winning a pot of 30 big blinds or more", pots("net>=30")), one("own", "A big mistake of your own", d.iter().filter(|x| x.2).map(|x| x.0).collect())])
}
/// Does he remember his cards? Answers to "which suits are yours", and hands past the flop with a single look, before any feedback showed them.
/// The trend compares his first 20 answers with his last 20 and is clear only beyond two standard errors. Hints stop at 9 of the last 10.
pub fn cards(db: &Db) -> Value {
    let rows = |t: &str, f: &str| -> Vec<(i64, i64)> { db.0.prepare(&format!("SELECT coalesce(json_extract(data,'$.{f}'),0), coalesce(json_extract(data,'$.st'),0) FROM track WHERE kind='cards' AND target='{t}' ORDER BY id")).ok().map(|mut s| s.query_map([], |r| Ok((r.get(0)?, r.get(1)?))).map(|r| r.filter_map(|x| x.ok()).collect()).unwrap_or_default()).unwrap_or_default() };
    let a: Vec<i64> = rows("suits", "ok").iter().map(|x| x.0).collect(); let n = a.len(); let sum = |x: &[i64]| x.iter().sum::<i64>();
    let h: Vec<i64> = rows("hand", "looks").iter().filter(|x| x.1 > 0).map(|x| x.0).collect();
    let trend = if n >= 40 { let (w, l) = (sum(&a[..20]) as f64 / 20.0, sum(&a[n - 20..]) as f64 / 20.0); let p = (w + l) / 2.0; let se = (p * (1.0 - p) / 10.0).sqrt(); json!({"was": w, "now": l, "clear": (l - w).abs() > 2.0 * se && l != w}) } else { Value::Null };
    json!({"suits": {"n": n, "right": sum(&a)}, "hands": {"n": h.len(), "once": h.iter().filter(|x| **x == 1).count()}, "trend": trend, "hint": n < 10 || sum(&a[n - 10..]) < 9})
}
/// His worst, middle and best play each week: blocks of 50 cash decisions, sorted by what the mistakes cost, in thirds. Big blinds per 100 decisions.
pub fn abc(db: &Db) -> Value {
    let d: Vec<(String, f64)> = db.0.prepare("SELECT date(ts,'unixepoch','localtime','-6 days','weekday 1'),loss FROM decisions WHERE mode='cash' ORDER BY id").ok().map(|mut s| s.query_map([], |r| Ok((r.get(0)?, r.get(1)?))).map(|r| r.filter_map(|x| x.ok()).collect()).unwrap_or_default()).unwrap_or_default();
    let mut w: std::collections::BTreeMap<String, Vec<f64>> = Default::default(); for (k, l) in d { w.entry(k).or_default().push(l); }
    json!(w.iter().filter_map(|(k, l)| { let mut b: Vec<f64> = l.chunks(50).filter(|c| c.len() == 50).map(|c| c.iter().sum::<f64>() * 2.0).collect(); if b.len() < 3 { return None; } b.sort_by(|x, y| y.partial_cmp(x).unwrap()); let n = b.len(); let t = n / 3; let avg = |x: &[f64]| x.iter().sum::<f64>() / x.len() as f64; Some(json!({"week": k, "n": l.len(), "worst": avg(&b[..t]), "mid": avg(&b[t..n - t]), "best": avg(&b[n - t..])})) }).collect::<Vec<_>>())
}
/// The last seven days next to the seven before, with the target for each number. Null when there's too little to say.
pub fn weekly(db: &Db, now: i64) -> Value {
    let one = |q: &str, a: i64, b: i64| db.0.query_row(q, params![a, b], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, f64>(1).unwrap_or(0.0), r.get::<_, f64>(2).unwrap_or(0.0)))).unwrap_or((0, 0.0, 0.0));
    let wk = |k: i64| (now - (k + 1) * 604_800, now - k * 604_800);
    let row = |label: &str, unit: &str, min: i64, low: bool, target: f64, f: &dyn Fn(i64, i64) -> (i64, f64, f64)| { let v = |k: i64| { let (a, b) = wk(k); let (n, x, _) = f(a, b); if n >= min { json!(x) } else { Value::Null } }; let (a, b) = wk(0); let (n0, m0, s0) = f(a, b); let (a1, b1) = wk(1); let (n1, m1, s1) = f(a1, b1); let clear = n0 >= min && n1 >= min && (m0 - m1).abs() > 2.0 * ((s0 - m0 * m0).max(0.0) / n0 as f64 + (s1 - m1 * m1).max(0.0) / n1 as f64).sqrt(); json!({"clear": clear, "label": label, "unit": unit, "now": v(0), "was": v(1), "n": n0, "min": min, "low": low, "target": target}) };
    let rows = vec![
        row("Given up per 100 cash hands", "bb", 100, true, 28.0, &|a, b| one("SELECT count(*),coalesce(avg(lost),0)*100.0,avg(lost*lost)*10000.0 FROM hands WHERE mode='cash' AND ts>? AND ts<=?", a, b)),
        row("Decisions right", "%", 60, false, 90.0, &|a, b| one(&format!("SELECT count(*),coalesce(avg(verdict IN ('best','good')),0)*100.0,avg(verdict IN ('best','good'))*10000.0 FROM decisions WHERE {SKILL} AND ts>? AND ts<=?"), a, b)),
        row("Past mistakes right, first try", "%", 20, false, 75.0, &|a, b| one("SELECT count(*),coalesce(avg(ok),0)*100.0,avg(ok)*10000.0 FROM drills WHERE kind='review' AND ts>? AND ts<=?", a, b)),
        row("Signs of strength counted right", "%", 20, false, 85.0, &|a, b| one("SELECT count(*),coalesce(avg(ok),0)*100.0,avg(ok)*10000.0 FROM drills WHERE (kind='signs' OR kind='calc' AND module='signs') AND ts>? AND ts<=?", a, b)),
    ];
    let hands = { let (a, b) = wk(0); one("SELECT count(*),0.0,0.0 FROM hands WHERE mode='cash' AND ts>? AND ts<=?", a, b).0 }; let days = { let (a, b) = wk(0); one("SELECT count(DISTINCT (?2-ts)/86400),0.0,0.0 FROM decisions WHERE ts>?1 AND ts<=?2", a, b).0 };
    json!({"rows": rows, "hands": hands, "days": days})
}
/// How long his quicker and slower live-mode actions took, in seconds: the 10th and 90th percentile of the last `n` since `from`.
pub fn tempo(db: &Db, from: i64, n: i64) -> Value {
    let mut t: Vec<i64> = db.0.prepare("SELECT think FROM decisions WHERE live=1 AND think>0 AND ts>=? ORDER BY id DESC LIMIT ?").ok().map(|mut s| s.query_map(params![from, n], |r| r.get(0)).map(|r| r.filter_map(|x| x.ok()).collect()).unwrap_or_default()).unwrap_or_default();
    if t.len() < 10 { return Value::Null; } t.sort(); let q = |p: f64| t[((t.len() - 1) as f64 * p).round() as usize] as f64 / 1000.0; json!({"lo": q(0.1), "hi": q(0.9), "n": t.len()})
}
/// Play without the app's help, next to his normal play at the same tables. Passed within 3 points, after 60 decisions of each.
pub fn live(db: &Db) -> Value {
    let f = |l: i64, n: i64| db.0.query_row("SELECT count(*),coalesce(avg(ok),0)*1.0 FROM (SELECT verdict IN ('best','good') ok FROM decisions WHERE mode='cash' AND coalesce(live,0)=? ORDER BY id DESC LIMIT ?)", params![l, n], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, f64>(1)?))).unwrap_or((0, 0.0));
    let ((n, r), (un, ur)) = (f(1, 100), f(0, 200)); let (pn, pr, _) = answers(db, "pot", &[""], 40);
    json!({"n": n, "right": r, "usual": if un >= 60 { json!(ur) } else { Value::Null }, "ok": n >= 60 && un >= 60 && r >= ur - 0.03, "tempo": tempo(db, 0, 60), "pot": {"n": pn, "right": pr}})
}
/// Every skill's numbers, level, belt and gate, plus the three corrections to work on now.
pub fn mastery(db: &Db) -> Value {
    let mut by: HashMap<String, Vec<Dec>> = HashMap::new();
    if let Ok(mut s) = db.0.prepare(&format!("SELECT concept,loss,verdict,coalesce(unsure,0),coalesce(think,0) FROM decisions WHERE {SKILL} ORDER BY id")) { if let Ok(r) = s.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, f64>(1)?, r.get::<_, String>(2)?, r.get::<_, i64>(3)?, r.get::<_, i64>(4)?))) { for (c, loss, v, u, t) in r.filter_map(|x| x.ok()) { by.entry(c).or_default().push(Dec { loss, right: v == "best" || v == "good", blunder: v == "blunder", unsure: u > 0, think: t }); } } }
    let flags = by.values().flatten().filter(|d| d.unsure).count() >= 10; let mut l: Vec<Value> = vec![]; let none: Vec<Dec> = vec![];
    for (id, name, freq) in CONCEPTS.iter() {
        let v = by.get(*id).unwrap_or(&none); let w = &v[v.len().saturating_sub(60)..]; let n = w.len(); let share = |f: &dyn Fn(&Dec) -> bool| w.iter().filter(|d| f(d)).count() as f64 / n.max(1) as f64;
        let right = share(&|d| d.right); let unsure = share(&|d| d.unsure); let sw = share(&|d| !d.unsure && !d.right); let bl = v[v.len().saturating_sub(30)..].iter().filter(|d| d.blunder).count();
        let (now_t, all_t) = (median(w[n.saturating_sub(30)..].iter().map(|d| d.think).filter(|t| *t > 0).collect()), median(v.iter().map(|d| d.think).filter(|t| *t > 0).collect()));
        let slow = matches!((now_t, all_t), (Some(a), Some(b)) if a as f64 > 1.1 * b as f64);
        // what it costs per 100 hands: his recent average mistake, leaning on a cautious guess while there are few decisions, times how often the spot comes up
        let cost = (w.iter().map(|d| d.loss).sum::<f64>() + 8.0 * prior(id)) / (n as f64 + 8.0) * *freq as f64;
        let belt = if BELT1.contains(id) { 1 } else if BELT2.contains(id) { 2 } else { 5 }; let bar = if belt == 1 { 0.90 } else { 0.85 };
        let ms = modules(id); let (cn, cr, cms) = if ms.is_empty() { (0, 0.0, None) } else { answers(db, "chart", ms, 40 / ms.len()) }; let chart_ok = ms.is_empty() || cn >= 30 && cr >= 0.90 && cms.unwrap_or(99_999) < 5000;
        let play_ok = v.len() >= 60 && right >= bar && bl == 0;
        l.push(json!({"id": id, "label": name, "kind": "decision", "n": v.len(), "right": if n > 0 { json!(right) } else { Value::Null }, "blunders": bl, "unsure": unsure, "sure_wrong": if flags { json!(sw) } else { Value::Null }, "think": now_t, "cost": cost, "level": level(n, right, sw, unsure, slow, flags, bl), "belt": belt, "bar": bar, "need": 60usize.saturating_sub(v.len()), "chart": if ms.is_empty() { Value::Null } else { json!({"n": cn, "right": cr, "ms": cms, "ok": chart_ok}) }, "pass": play_ok && chart_ok, "rule": rule(id)}));
    }
    for (id, name) in CALC1 { let (n, r, ms) = answers(db, "calc", &[id], 40); let ok = n >= 30 && r >= 0.90 && ms.unwrap_or(99_999) < 8000; l.push(json!({"id": id, "label": name, "kind": "calc", "n": n, "right": if n > 0 { json!(r) } else { Value::Null }, "think": ms, "level": level(n, r, 0.0, 0.0, ms.unwrap_or(0) > 8000, false, 0), "belt": 1, "bar": 0.90, "need": 30usize.saturating_sub(n), "cost": 0.0, "pass": ok, "rule": ""})); }
    let belt = if l.iter().filter(|x| x["belt"] == 1).all(|x| x["pass"] == true) { if l.iter().filter(|x| x["belt"] == 2).all(|x| x["pass"] == true) { 3 } else { 2 } } else { 1 };
    let lv = live(db); let (tn, tr, _) = answers(db, "tells", &["tells"], 60); let b3 = (lv["ok"] == true) as i64 + (tn >= 60 && tr >= 0.85) as i64; let belt = if belt == 3 && b3 == 2 { 4 } else { belt };
    let f = |x: &Value, k: &str| x[k].as_f64().unwrap_or(0.0); let mut open: Vec<&Value> = l.iter().filter(|x| x["kind"] == "decision" && x["pass"] != true && x["belt"].as_i64().unwrap_or(9) == belt.min(2)).collect(); let thin = |x: &Value| x["n"].as_u64().unwrap_or(0) < 5; // corrections come from evidence: skills he has hardly met yet wait
    open.sort_by(|a, b| thin(a).cmp(&thin(b)).then(f(b, "cost").partial_cmp(&f(a, "cost")).unwrap()).then(f(a, "right").partial_cmp(&f(b, "right")).unwrap()));
    let active: Vec<Value> = open.iter().take(3).map(|x| json!({"id": x["id"], "label": x["label"], "cost": x["cost"], "right": x["right"], "level": x["level"], "rule": x["rule"]})).collect();
    let cnt = |b: i64| { let v: Vec<&Value> = l.iter().filter(|x| x["belt"] == b).collect(); json!({"passed": v.iter().filter(|x| x["pass"] == true).count(), "of": v.len()}) };
    json!({"belt": belt, "belts": {"1": cnt(1), "2": cnt(2), "3": {"passed": b3, "of": 2}}, "live": lv, "tells": {"n": tn, "right": tr}, "active": active, "levels": LEVELS, "flags": flags, "skills": l})
}
/// The seven things that say he's ready for a first live game, each with where it stands now.
pub fn ready(db: &Db, m: &Value) -> Value {
    let sk: Vec<&Value> = m["skills"].as_array().into_iter().flatten().collect(); let p = |x: f64| format!("{:.0}%", x * 100.0);
    let b1 = &m["belts"]["1"]; let big: Vec<&&Value> = sk.iter().filter(|x| BIG.contains(&x["id"].as_str().unwrap_or(""))).collect(); let bigok = |x: &Value| x["n"].as_u64().unwrap_or(0) >= 60 && x["right"].as_f64().unwrap_or(0.0) >= 0.90;
    let (cn, cr, cms) = { let l: Vec<(i64, i64)> = db.0.prepare("SELECT ok,ms FROM drills WHERE kind='calc' ORDER BY id DESC LIMIT 60").ok().map(|mut s| s.query_map([], |r| Ok((r.get(0)?, r.get(1).unwrap_or(0)))).map(|r| r.filter_map(|x| x.ok()).collect()).unwrap_or_default()).unwrap_or_default(); (l.len(), l.iter().map(|x| x.0 as f64).sum::<f64>() / l.len().max(1) as f64, median(l.iter().map(|x| x.1).collect())) };
    let (tn, tl): (i64, f64) = db.0.query_row("SELECT count(*),coalesce(avg(lost),0)*100.0 FROM (SELECT lost FROM hands WHERE mode='cash' AND tbl='mixed' ORDER BY id DESC LIMIT 500)", [], |r| Ok((r.get(0)?, r.get(1)?))).unwrap_or((0, 0.0));
    let t = db.get("simrun_last").unwrap_or(Value::Null); let (bb, pm) = (t["rulebook"]["bb100"].as_f64().unwrap_or(0.0), t["rulebook"]["pm"].as_f64().unwrap_or(0.0)); let tok = t.is_object() && bb - pm > 0.0;
    let row = |ok: bool, t: &str, now: String| json!({"ok": ok, "t": t, "now": now});
    let lvr = { let l = &m["live"]; let n = l["n"].as_i64().unwrap_or(0); row(l["ok"] == true, "Live mode: as good without the app's help", if n == 0 { "Not started. Turn on live mode on the Play page.".into() } else { format!("{} right over your last {n} live decisions{}. It needs 60, within 3 points of your normal play.", p(l["right"].as_f64().unwrap_or(0.0)), l["usual"].as_f64().map_or(String::new(), |u| format!(", {} normally", p(u)))) }) };
    let tells = { let (n, r, _) = answers(db, "tells", &["tells"], 60); row(n >= 60 && r >= 0.85, "Reading tells: 85% right", if n == 0 { "Not started. It's on the Drills page.".into() } else { format!("{} right over your last {n}. It needs 60.", p(r)) }) };
    json!([
        row(b1["passed"] == b1["of"] && b1["of"].as_u64().unwrap_or(0) > 0, "First belt passed: the $1/$2 core", format!("{} of {} skills so far.", b1["passed"], b1["of"])),
        row(big.iter().all(|x| bigok(x)), "Facing big bets and raises: 90% right", big.iter().map(|x| format!("{} {}", x["label"].as_str().unwrap_or(""), match x["right"].as_f64() { Some(r) => format!("{} of {}", p(r), x["n"].as_u64().unwrap_or(0).min(60)), None => "not met yet".into() })).collect::<Vec<_>>().join(", ") + ". Each needs 60 decisions."),
        row(cn >= 60 && cr >= 0.90 && cms.unwrap_or(99_999) < 8000, "Table arithmetic: 90% right in under 8 seconds", if cn == 0 { "Not started.".into() } else { format!("{} right over your last {cn}, {:.1} seconds each.", p(cr), cms.unwrap_or(0) as f64 / 1000.0) }),
        lvr,
        tells,
        row(tn >= 500 && tl < 25.0, "Typical table: under 25 big blinds given up per 100 hands", if tn == 0 { "No hands at the Typical table yet.".into() } else { format!("{tl:.0} over your last {tn} hands there. It needs 500.") }),
        row(tok, "The rulebook wins at your table", if t.is_object() { format!("Last test: {bb:+.0} big blinds per 100 hands, give or take {pm:.0}.") } else { "Run the test on the Rulebook page.".into() }),
    ])
}
/// A cautious guess at the average mistake (in big blinds) before there's data.
pub fn prior(id: &str) -> f64 { match id { "open" => 0.10, "limpers" => 0.14, "vs_raise" => 0.4, "bb_defend" => 0.5, "vs_3bet" => 3.5, "vs_shove" | "shove" => 1.0, "stab" => 0.6, "barrel" => 2.4, "cbet" => 1.2, "cbet_multi" => 2.0, "river_bet" => 1.8, "vs_river_bet" => 5.0, "vs_turn_bet" => 4.5, "vs_flop_bet" => 2.1, "draws" => 3.0, _ => 13.0 } }

/// How often the focused table should jump into each kind of spot: where he's wrong, times the money in the middle, with extra weight on the
/// active three. No kind gets more than 40%, and in the first belt the big-bet spots together get at least 35%.
pub fn weights(m: &Value, pots: &HashMap<String, f64>) -> Vec<(String, f64)> {
    let act: Vec<&str> = m["active"].as_array().map(|a| a.iter().filter_map(|x| x["id"].as_str()).collect()).unwrap_or_default();
    let mut w: Vec<(String, f64)> = m["skills"].as_array().into_iter().flatten().filter(|x| x["kind"] == "decision").filter_map(|x| { let id = x["id"].as_str()?; if ["open", "limpers", "shove", "vs_shove"].contains(&id) || x["belt"].as_i64().unwrap_or(9) > m["belt"].as_i64().unwrap_or(1).max(2) { return None; }
        let r = x["right"].as_f64().unwrap_or(0.6); let pot = pots.get(id).copied().unwrap_or(20.0).clamp(4.0, 60.0); Some((id.to_string(), (1.0 - r + 0.05) * pot * if act.contains(&id) { 1.5 } else { 1.0 })) }).collect();
    if w.is_empty() { return w; } let norm = |w: &mut Vec<(String, f64)>| { let t: f64 = w.iter().map(|x| x.1).sum(); for x in w.iter_mut() { x.1 /= t; } }; norm(&mut w);
    if m["belt"] == 1 { let big: f64 = w.iter().filter(|x| BIG.contains(&x.0.as_str())).map(|x| x.1).sum(); if big > 0.0 && big < 0.35 { for x in w.iter_mut() { x.1 *= if BIG.contains(&x.0.as_str()) { 0.35 / big } else { 0.65 / (1.0 - big) }; } } }
    // Facing a raise before the flop costs the most in total but its pots are small, so pot size alone hides it: 35% of the practice until he's right 85% of the time.
    let lag = m["skills"].as_array().into_iter().flatten().any(|x| x["id"] == "vs_raise" && x["n"].as_u64().unwrap_or(0) >= 20 && x["right"].as_f64().unwrap_or(1.0) < 0.85);
    let vr = w.iter().find(|x| x.0 == "vs_raise").map(|x| x.1).unwrap_or(1.0); let bigs: f64 = w.iter().filter(|x| BIG.contains(&x.0.as_str())).map(|x| x.1).sum(); let keep = if m["belt"] == 1 { bigs.clamp(0.0, 0.35) } else { 0.0 };
    if lag && vr < 0.35 { let rest = 1.0 - vr - keep; if rest > 1e-9 { let k = (0.65 - keep) / rest; // the big-bet spots keep their 35%, everything else shares what's left
        for x in w.iter_mut() { if x.0 == "vs_raise" { x.1 = 0.35; } else if BIG.contains(&x.0.as_str()) { x.1 = if bigs > 0.0 { x.1 / bigs * (keep + (bigs - keep) * k) } else { 0.0 }; } else { x.1 *= k; } } } }
    for _ in 0..4 { let over: f64 = w.iter().map(|x| (x.1 - 0.40).max(0.0)).sum(); if over < 1e-9 { break; } let room: f64 = w.iter().filter(|x| x.1 < 0.40).map(|x| x.1).sum(); if room <= 0.0 { break; } for x in w.iter_mut() { if x.1 >= 0.40 { x.1 = 0.40; } else { x.1 += over * x.1 / room; } } }
    w
}
pub fn pots(db: &Db) -> HashMap<String, f64> { db.0.prepare(&format!("SELECT concept,avg(pot) FROM decisions WHERE {SKILL} GROUP BY concept")).ok().map(|mut s| s.query_map([], |r| Ok((r.get(0)?, r.get(1)?))).map(|r| r.filter_map(|x| x.ok()).collect()).unwrap_or_default()).unwrap_or_default() }
pub fn pick(w: &[(String, f64)], x: f32) -> Option<String> { let t: f64 = w.iter().map(|a| a.1).sum(); let mut k = x as f64 * t; for (c, p) in w { if k < *p { return Some(c.clone()); } k -= p; } w.last().map(|a| a.0.clone()) }
/// How hard the jump-in should be: harder once he's right 85% of the time.
pub fn difficulty(m: &Value, c: &str) -> i64 { if m["skills"].as_array().into_iter().flatten().any(|x| x["id"] == c && x["n"].as_u64().unwrap_or(0) >= 20 && x["right"].as_f64().unwrap_or(0.0) >= 0.85) { 3 } else { 2 } }

// ---- review cards that come back changed
/// The same decision with other cards: everything you can see moves up or down one or two ranks, and it only counts if the rulebook gives the same answer for the same reason.
pub fn sibling(s: &Spot, r: &mut Rng) -> Spot {
    let base = s.disguise(r); let b0 = base.build(); let Some(k0) = key(&base, &b0) else { return base }; let shown = [0, 3, 4, 5][(b0.g.street as usize).min(3)];
    let mut ds = [1i32, -1, 2, -2]; for i in 0..3 { let j = i + r.below(4 - i); ds.swap(i, j); }
    for d in ds {
        let mv = |c: u8| -> Option<u8> { let x = (c >> 2) as i32 + d; if (0..13).contains(&x) { Some((x as u8) << 2 | (c & 3)) } else { None } };
        let me = base.hero; let (Some(a), Some(b)) = (mv(base.hole[me][0]), mv(base.hole[me][1])) else { continue }; let bd: Vec<Option<u8>> = base.board[..shown].iter().map(|c| mv(*c)).collect(); if bd.iter().any(|x| x.is_none()) { continue; }
        let mut t = base.clone(); t.hole[me] = [a, b]; for (i, c) in bd.iter().enumerate() { t.board[i] = c.unwrap(); }
        // cards nobody can see are dealt again so none appears twice
        let mut used: Vec<u8> = vec![a, b]; used.extend(t.board[..shown].iter()); let mut deck: Vec<u8> = (0..52).filter(|c| !used.contains(c)).collect(); for i in (1..deck.len()).rev() { let j = r.below(i + 1); deck.swap(i, j); } let mut k = 0;
        for i in 0..t.n { if i != me { t.hole[i] = [deck[k], deck[k + 1]]; k += 2; } } for i in shown..5 { t.board[i] = deck[k]; k += 1; }
        let bt = t.build(); if bt.g.done || bt.g.turn != me { continue; } if key(&t, &bt) == Some(k0.clone()) { return t; }
    }
    base
}
/// What the rulebook says and which comparison says it.
fn key(s: &Spot, b: &Built) -> Option<(String, String)> { let g = analyse(s, b, None, 3000); g.opts.iter().find(|o| o.best).map(|o| (o.kind.to_string(), g.rule_id.to_string())) }
/// Another hand from the same chart family with the same clear answer, near the edge where the mistake was.
pub fn chart_sibling(k: &str, h: usize, last: Option<usize>, r: &mut Rng) -> usize {
    let c = &ranges::charts()[k]; let act = |i: usize| -> Option<usize> { let f = [(1.0 - c.raise[i] - c.call[i]).max(0.0), c.call[i], c.raise[i]]; (0..3).find(|j| f[*j] >= 0.75) }; let fam = |i: usize| { let (a, b) = (i / 13, i % 13); if a == b { 0 } else if b > a { 1 } else { 2 } };
    let Some(a) = act(h) else { return h }; let (r0, q0) = (h / 13, h % 13);
    let v: Vec<usize> = (0..169).filter(|i| fam(*i) == fam(h) && act(*i) == Some(a) && Some(*i) != last && { let (x, y) = (i / 13, i % 13); x.abs_diff(r0) + y.abs_diff(q0) <= 2 }).collect();
    if v.is_empty() { h } else { v[r.below(v.len())] }
}

/// "Which comparison decides this?": the one the rulebook used, and two others from the same stage of the hand.
pub fn why_question(g: &Grade, r: &mut Rng) -> Value {
    let all: &[(&str, &str)] = if g.street == 0 { return Value::Null } else if g.to_call > 0 { &[("B1", "My win chance against the price of calling"), ("B2", "Whether I'm strong enough to raise"), ("C2", "How often a bluff gets everyone to fold")] } else { &[("C1", "Whether worse hands will call a bet"), ("C2", "How often a bluff gets everyone to fold"), ("B1", "My win chance against the price of calling")] };
    let id = g.rule_id; if !all.iter().any(|x| x.0 == id) { return Value::Null; } let mut o: Vec<Value> = all.iter().map(|(k, t)| json!({"t": t, "ok": *k == id})).collect(); for i in (1..o.len()).rev() { let j = r.below(i + 1); o.swap(i, j); }
    json!({"ask": "Before you see the answer: which comparison decides this one?", "opts": o})
}
/// After a costly mistake: which rule applies next time? The wrong ones are the habits the rule replaces.
pub fn rule_question(g: &Grade, r: &mut Rng) -> Value {
    let ck = g.chart_key.clone().unwrap_or_default(); let fam = if g.street > 0 { g.rule_id } else if ck.starts_with("RFI") { "RFI" } else if ck.starts_with("LIMP") { "LIMP" } else if ck.starts_with("VSR:BB") || ck == "VSRT:BB" { "BB" } else if ck.starts_with("VSR") { "VSR" } else if ck.starts_with("VS3") || ck.starts_with("VS4") { "VS3" } else if ck.starts_with("NASH") || ck.starts_with("SHORT") { "SHORT" } else { "A6" };
    let (ok, a, b) = match fam {
        "RFI" => ("Raise if the hand is on this seat's chart. Otherwise fold.", "Limp when the hand is close, to see a cheap flop.", "Raise two high cards from any seat."),
        "LIMP" => ("Raise the best hands. Play behind only with the hands the chart lists.", "The price is good, so play almost anything.", "Fold everything except big pairs."),
        "VSR" => ("Fold most hands. Re-raise only the best, call with a few.", "Call with the same hands you would have raised first in.", "Re-raise weak suited hands on the button, because everyone will usually fold."),
        "VS3" => ("A re-raise is real strength. Go on with only the top few hands.", "You already put chips in, so call.", "Call with any pair and hope to hit a set."),
        "BB" => ("Play only the hands on the big blind chart. Fold the rest.", "You already have a blind in, so call with almost anything.", "Only play aces, kings and queens."),
        "SHORT" => ("With a short stack, go all-in with the chart's hands and fold the rest.", "Call small and see the flop first.", "Wait for aces or kings."),
        "A6" => ("Compare your win chance against their likely hands with the price.", "Call if your hand is better than average.", "Call because you already have chips in."),
        "B1" => ("Count their signs of strength, then compare your win chance with the price.", "Call with top pair or better, whatever they did.", "Call if the pot is big enough."),
        "B2" => ("Raise two pair or better, and let worse hands pay.", "Raise one pair to find out where you stand.", "Raise so they can't draw out on you."),
        "C1" => ("Bet when worse hands will call: usually top pair or better.", "Bet any pair so nobody sees a free card.", "Bet because they checked."),
        "C2" => ("Bluff only when they fold often enough to pay for the bet. Otherwise check.", "Bluff more when more players are in, because the pot is bigger.", "Bluff whenever you missed."),
        _ => return Value::Null };
    let mut o = vec![json!({"t": ok, "ok": true}), json!({"t": a, "ok": false}), json!({"t": b, "ok": false})]; for i in (1..3).rev() { let j = r.below(i + 1); o.swap(i, j); }
    json!({"ask": "Next time, which rule decides this?", "id": fam, "opts": o})
}

// ---- Today's session
fn today(db: &Db) -> String { db.0.query_row("SELECT date('now','localtime')", [], |r| r.get(0)).unwrap_or_default() }
/// How a session's minutes are split: warm-up questions, minutes of table arithmetic, reviews at most, minutes in all.
pub fn plan(minutes: f64) -> (i64, f64, i64) { if minutes <= 12.0 { (2, 1.5, 5) } else if minutes <= 30.0 { (3, 3.0, 12) } else { (3, 4.0, 14) } }
impl App {
    pub fn session_state(&self) -> Value { let s = self.db.get("session").unwrap_or(Value::Null); if s["day"] == json!(today(&self.db)) && s["done"] != true { s } else { Value::Null } }
    pub fn session_start(&mut self, v: &Value) -> Value {
        let m = v["minutes"].as_f64().unwrap_or(25.0).clamp(5.0, 90.0); let (w, c, r) = plan(m); let ma = mastery(&self.db); let active = ma["active"].clone();
        // cards for skills that are already automatic wait a month, so today's reviews go where they're needed
        for x in ma["skills"].as_array().into_iter().flatten().filter(|x| x["level"] == 4) { let _ = self.db.0.execute("UPDATE cards SET due=?1 WHERE concept=?2 AND due<=?3", params![now() + 30 * 86400, x["id"].as_str().unwrap_or(""), now()]); }
        self.db.set("session", &json!({"day": today(&self.db), "start": now(), "minutes": m, "warm": w, "calc": c, "cards_max": r, "ms": 0, "block": "warm", "n_warm": 0, "calc_ms": 0, "n_calc": 0, "n_cards": 0, "n": 0, "active": active, "since_card": 0, "done": false}));
        self.seat();
        self.session_next(&json!({}))
    }
    fn seat(&mut self) { if self.play.as_ref().map_or(true, |p| p.is_tourney()) { let t = self.db.settings()["table"].as_str().unwrap_or("soft").to_string(); self.sit(&t); } }
    /// The next thing to do. `ms` is the active time spent on the last one.
    pub fn session_next(&mut self, v: &Value) -> Value {
        let mut s = self.session_state(); if s.is_null() { return json!({"none": true}); } let ms = v["ms"].as_i64().unwrap_or(0).clamp(0, 180_000); let geti = |s: &Value, k: &str| s[k].as_i64().unwrap_or(0);
        s["ms"] = json!(geti(&s, "ms") + ms); if s["block"] == "calc" { s["calc_ms"] = json!(geti(&s, "calc_ms") + ms); } let total = s["minutes"].as_f64().unwrap_or(25.0) * 60_000.0; let act: Vec<String> = s["active"].as_array().map(|a| a.iter().filter_map(|x| x["id"].as_str().map(|y| y.to_string())).collect()).unwrap_or_default();
        let wrap = |a: &App, s: &mut Value, ty: &str, mut o: Value| { s["n"] = json!(s["n"].as_i64().unwrap_or(0) + 1); a.db.set("session", s); o["ses"] = json!({"type": ty, "block": s["block"], "ms": s["ms"], "minutes": s["minutes"], "n": s["n"], "active": s["active"]}); o };
        self.seat();
        // an unfinished hand is always finished first
        if v["resume"] == true { if self.play.as_ref().map_or(false, |p| p.mid_hand()) && s["block"] == "play" { let o = self.play_next_with(None); return wrap(self, &mut s, "hand", o); } }
        if s["block"] == "warm" {
            if geti(&s, "n_warm") < geti(&s, "warm") { let i = geti(&s, "n_warm") as usize; if let Some(c) = act.get(i % act.len().max(1)) { let c = c.clone(); if let Some(o) = self.card_for(&c) { s["n_warm"] = json!(i + 1); let mut o = o; o["rule"] = json!(rule(&c)); return wrap(self, &mut s, "card", o); } } }
            s["block"] = json!("calc");
        }
        if s["block"] == "calc" {
            if (geti(&s, "calc_ms") as f64) < s["calc"].as_f64().unwrap_or(3.0) * 60_000.0 && geti(&s, "n_calc") < 40 {
                let k = geti(&s, "n_calc"); s["n_calc"] = json!(k + 1);
                // every third question is a starting hand for whichever chart gate is still open
                if k % 3 == 2 { if let Some(m) = self.open_chart(&act) { let o = self.chart_new(&json!({"module": m})); return wrap(self, &mut s, "chart", o); } }
                if let Some(o) = self.calc_new(&json!({})) .as_object().filter(|o| !o.contains_key("error")).cloned() { return wrap(self, &mut s, "calc", Value::Object(o)); }
            }
            s["block"] = json!("play"); s["since_card"] = json!(2);
        }
        if s["block"] == "play" && (geti(&s, "ms") as f64) < total - 60_000.0 {
            let k = geti(&s, "since_card"); let again = self.again_ready(); let more = geti(&s, "n_cards") < geti(&s, "cards_max");
            if again || k >= 3 && more { let o = self.review_next(); if o["none"] != true { s["since_card"] = json!(0); if !again { s["n_cards"] = json!(geti(&s, "n_cards") + 1); } return wrap(self, &mut s, "card", o); } }
            s["since_card"] = json!(k + 1); let o = self.play_next_with(Some(0.5)); return wrap(self, &mut s, "hand", o);
        }
        s["block"] = json!("cool"); self.db.set("session", &s); json!({"ses": {"type": "cool", "block": "cool", "ms": s["ms"], "minutes": s["minutes"], "n": s["n"], "active": s["active"]}})
    }
    /// The chart quiz most in need: an active skill whose chart gate isn't passed, else any first-belt chart that isn't.
    fn open_chart(&mut self, act: &[String]) -> Option<String> {
        let m = mastery(&self.db); let bad = |id: &str| m["skills"].as_array().into_iter().flatten().any(|x| x["id"] == id && x["chart"].is_object() && x["chart"]["ok"] != true);
        let mut c: Vec<&str> = act.iter().map(|x| x.as_str()).filter(|x| bad(x)).collect(); if c.is_empty() || self.rng.f() < 0.3 { c = BELT1.iter().copied().filter(|x| bad(x)).collect(); } if c.is_empty() { return None; } let c = c[self.rng.below(c.len())]; let ms = modules(c); Some(ms[self.rng.below(ms.len())].to_string())
    }
    /// One of his own past mistakes in this skill, due or not, that he hasn't seen today.
    fn card_for(&mut self, concept: &str) -> Option<Value> {
        let skip: Vec<i64> = self.again.iter().map(|x| x.0).chain(self.seen_cards.iter().copied()).collect();
        let l: Vec<(i64, String, String, String, i64)> = self.db.0.prepare("SELECT id,kind,concept,payload,reps FROM cards WHERE concept=? ORDER BY due<=strftime('%s','now') DESC, cost*(1+lapses) DESC LIMIT 12").ok()?.query_map([concept], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?))).ok()?.filter_map(|x| x.ok()).collect();
        let c = l.into_iter().find(|x| !skip.contains(&x.0))?; Some(self.serve_card(c, false))
    }
    /// The end: he says how he thinks it went, then sees how it went.
    pub fn session_end(&mut self, v: &Value) -> Value {
        let s = self.db.get("session").unwrap_or(Value::Null); let start = s["start"].as_i64().unwrap_or(0); if start == 0 { return json!({"none": true}); }
        let (luck, allins, net) = self.luck(start);
        let d = &self.db.0; let q1 = |q: &str| d.query_row(q, [start], |r| r.get::<_, f64>(0)).unwrap_or(0.0);
        let (right, total) = (q1(&format!("SELECT coalesce(sum(verdict IN ('best','good')),0)*1.0 FROM decisions WHERE {SKILL} AND ts>=?")), q1(&format!("SELECT count(*)*1.0 FROM decisions WHERE {SKILL} AND ts>=?")));
        let lost = q1(&format!("SELECT coalesce(sum(loss),0)*1.0 FROM decisions WHERE {SKILL} AND ts>=?")); let (rn, rr) = (q1("SELECT count(*)*1.0 FROM drills WHERE kind='review' AND ts>=?"), q1("SELECT coalesce(sum(ok),0)*1.0 FROM drills WHERE kind='review' AND ts>=?")); let (cn, cr) = (q1("SELECT count(*)*1.0 FROM drills WHERE kind IN ('calc','chart') AND ts>=?"), q1("SELECT coalesce(sum(ok),0)*1.0 FROM drills WHERE kind IN ('calc','chart') AND ts>=?"));
        let worst = d.query_row(&format!("SELECT d.id,d.concept,d.loss,coalesce(a.headline,'') FROM decisions d LEFT JOIN advice a ON a.decision=d.id WHERE d.{SKILL} AND d.ts>=? AND d.loss>0.3 ORDER BY d.loss DESC LIMIT 1"), [start], |r| Ok(json!({"id": r.get::<_, i64>(0)?, "label": concept_label(&r.get::<_, String>(1)?), "loss": r.get::<_, f64>(2)?, "best": r.get::<_, String>(3)?}))).unwrap_or(Value::Null);
        let m = mastery(&self.db); let was = d.query_row(&format!("SELECT avg(verdict IN ('best','good')) FROM (SELECT verdict FROM decisions WHERE {SKILL} AND ts<? ORDER BY id DESC LIMIT 200)"), [start], |r| r.get::<_, f64>(0)).ok();
        let mins = s["ms"].as_f64().unwrap_or(0.0) / 60_000.0; let next = m["active"][0].clone();
        if s["done"] != true { let _ = d.execute("INSERT INTO sessions(ts,minutes,kind,guess_play,guess_run,right,total,lost,luck,notes) VALUES(?,?,?,?,?,?,?,?,?,?)", params![start, mins, "session", v["play"].as_str().unwrap_or(""), v["run"].as_str().unwrap_or(""), right as i64, total as i64, lost, luck, json!({"net": net, "allins": allins, "reviews": [rr, rn], "calc": [cr, cn]}).to_string()]); let mut s = s.clone(); s["done"] = json!(true); self.db.set("session", &s); if let Some(p) = self.play.as_mut() { p.relax(); } if let Some(p) = self.parked.take() { self.play = Some(p); } }
        json!({"minutes": mins, "right": right, "total": total, "lost": lost, "usual": was, "reviews": [rr, rn], "calc": [cr, cn], "worst": worst, "luck": luck, "allins": allins, "net": net, "tempo": tempo(&self.db, start, 500), "next": next, "streak": self.streak()})
    }
    /// Days in a row with a finished session of ten minutes or more.
    pub fn streak(&self) -> i64 {
        let l: Vec<String> = self.db.0.prepare("SELECT DISTINCT date(ts,'unixepoch','localtime') FROM sessions WHERE minutes>=8.5 ORDER BY 1 DESC LIMIT 400").ok().map(|mut s| s.query_map([], |r| r.get(0)).map(|r| r.filter_map(|x| x.ok()).collect()).unwrap_or_default()).unwrap_or_default();
        let day = |k: i64| self.db.0.query_row("SELECT date('now','localtime',?)", [format!("-{k} day")], |r| r.get::<_, String>(0)).unwrap_or_default(); let mut k = if l.first() == Some(&day(0)) { 0 } else { 1 }; let mut n = 0; while l.contains(&day(k)) { n += 1; k += 1; } n
    }
    /// Luck in the hands where all the money went in early: what he won, less what those chips win on average.
    fn luck(&mut self, start: i64) -> (f64, i64, f64) {
        let l: Vec<(String, f64)> = self.db.0.prepare("SELECT spot,net FROM history WHERE mode='cash' AND ts>=?").ok().map(|mut s| s.query_map([start], |r| Ok((r.get(0)?, r.get(1)?))).map(|r| r.filter_map(|x| x.ok()).collect()).unwrap_or_default()).unwrap_or_default();
        let (mut luck, mut n, mut net) = (0.0, 0, 0.0); for (sj, w) in l { net += w; let Ok(s) = serde_json::from_str::<Spot>(&sj) else { continue }; if let Some(e) = allin_ev(&s, 600, &mut self.rng) { n += 1; luck += w - e; } } (luck, n, net)
    }
}
/// If the betting ended before the river with cards still to come and the hero in it, what he wins on average (big blinds).
pub fn allin_ev(s: &Spot, runs: usize, r: &mut Rng) -> Option<f64> {
    let mut g = s.fresh(); let mut st = 0; for a in &s.acts { if g.done { break; } st = g.street; let a = g.clean(*a); g.apply(a); } if !g.done || g.live() < 2 || g.is_folded(s.hero) || st >= 3 { return None; }
    let shown = [0, 3, 4, 5][st as usize]; let mut used: Vec<u8> = s.board[..shown].to_vec(); for i in 0..s.n { if !g.is_folded(i) { used.extend(s.hole[i]); } } let deck: Vec<u8> = (0..52).filter(|c| !used.contains(c)).collect(); let mut t = 0.0;
    for _ in 0..runs { let mut x = g; let mut d = deck.clone(); for i in shown..5 { let j = r.below(d.len()); x.board[i] = d.swap_remove(j); } t += (x.settle()[s.hero] - s.stacks[s.hero]) as f64; } Some(t / runs as f64 / s.bb as f64)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::*;
    fn db() -> Db { let d = Db(rusqlite::Connection::open_in_memory().unwrap()); d.0.execute_batch("CREATE TABLE decisions(id INTEGER PRIMARY KEY, ts INT, mode TEXT, concept TEXT, err TEXT, loss REAL, verdict TEXT, pot REAL, spot TEXT, act TEXT, unsure INT DEFAULT 0, way TEXT DEFAULT ''); CREATE TABLE drills(id INTEGER PRIMARY KEY, ts INT, kind TEXT, module TEXT, ok INT, err REAL, ms INT); CREATE TABLE cards(id INTEGER PRIMARY KEY, kind TEXT, concept TEXT, payload TEXT UNIQUE, created INT, due INT, reps INT DEFAULT 0, lapses INT DEFAULT 0, cost REAL DEFAULT 0); CREATE TABLE events(id INTEGER PRIMARY KEY, ts INT, kind TEXT, rule TEXT, data TEXT); CREATE TABLE kv(k TEXT PRIMARY KEY, v TEXT);").unwrap(); init(&d); d }
    fn put(d: &Db, c: &str, n: usize, wrong: usize, v: &str, loss: f64) { for i in 0..n { let bad = i < wrong; d.0.execute("INSERT INTO decisions(ts,mode,concept,err,loss,verdict,pot,spot,act,think) VALUES(1,'cash',?,'',?,?,20,'','',3000)", params![c, if bad { loss } else { 0.0 }, if bad { v } else { "best" }]).unwrap(); } }
    #[test] fn levels() {
        assert_eq!(level(5, 1.0, 0.0, 0.0, false, false, 0), 0); assert_eq!(level(60, 0.65, 0.35, 0.0, false, false, 0), 1); assert_eq!(level(60, 0.8, 0.2, 0.0, false, true, 0), 1, "sure and wrong is a blind spot once he uses the flag"); assert_eq!(level(60, 0.8, 0.2, 0.0, false, false, 0), 2, "without flags, silence isn't confidence");
        assert_eq!(level(60, 0.87, 0.1, 0.0, false, true, 0), 3); assert_eq!(level(60, 0.95, 0.05, 0.0, true, true, 0), 3); assert_eq!(level(60, 0.95, 0.05, 0.2, false, true, 0), 3); assert_eq!(level(60, 0.95, 0.05, 0.0, false, true, 0), 4);  assert_eq!(level(60, 0.95, 0.05, 0.0, false, true, 1), 3, "a recent blunder means it isn't automatic"); }
    #[test] fn belts_and_active() {
        let d = db(); put(&d, "river_bet", 70, 0, "", 0.0); put(&d, "vs_river_bet", 40, 12, "blunder", 12.0); put(&d, "vs_raise", 60, 15, "mistake", 1.0); put(&d, "cbet", 60, 30, "mistake", 9.0);
        let m = mastery(&d); let f = |id: &str| m["skills"].as_array().unwrap().iter().find(|x| x["id"] == id).unwrap().clone();
        assert_eq!(m["belt"], 1); assert_eq!(m["belts"]["1"]["of"], 13); assert_eq!(f("river_bet")["pass"], true); assert_eq!(f("river_bet")["level"], 4); assert_eq!(f("vs_river_bet")["pass"], false); assert_eq!(f("vs_raise")["level"], 2);
        let a: Vec<&str> = m["active"].as_array().unwrap().iter().map(|x| x["id"].as_str().unwrap()).collect(); assert_eq!(a.len(), 3); assert!(!a.contains(&"cbet"), "the second belt waits"); assert!(!a.contains(&"river_bet"), "passed skills aren't corrections"); assert!(a.contains(&"vs_raise"));
        // a chart gate opens only with fast, right answers
        for _ in 0..40 { d.drill("chart", "early", true, 0.0, 2000); d.drill("chart", "late", true, 0.0, 2500); } put(&d, "open", 60, 0, "", 0.0); let m = mastery(&d); assert_eq!(m["skills"].as_array().unwrap().iter().find(|x| x["id"] == "open").unwrap()["pass"], true); }
    #[test] fn pressure_and_thirds() {
        let d = db(); d.0.execute_batch("CREATE TABLE hands(id INTEGER PRIMARY KEY, ts INT, mode TEXT, tbl TEXT, net REAL, lost REAL, played INT);").unwrap();
        let dec = |t: i64, bad: bool| { d.0.execute("INSERT INTO decisions(ts,mode,concept,err,loss,verdict,pot,spot,act) VALUES(?,'cash','open','',?,?,20,'','')", params![t, if bad { 1.0 } else { 0.0 }, if bad { "mistake" } else { "best" }]).unwrap(); };
        // twelve sittings a day apart: 20 decisions, a big loss, then 20 more. After the loss he gets every second one wrong
        for s in 0..12i64 { let t = 1_700_000_000 + s * 86400; for i in 0..20 { dec(t + i * 30, i % 10 == s % 10); } d.0.execute("INSERT INTO hands(ts,mode,tbl,net,lost,played) VALUES(?,'cash','soft',-50,0,1)", [t + 800]).unwrap(); for i in 0..20 { dec(t + 830 + i * 30, i % 2 == 0 && i > (s % 3)); } }
        let p = pressure(&d); assert_eq!(p[0]["n"], 12); assert_eq!(p[0]["real"], true, "{p}"); assert!(p[0]["diff"].as_f64().unwrap() < -0.3); assert_eq!(p[1]["n"], 0); assert_eq!(p[1]["real"], false);
        let a = abc(&d); let x = &a[0]; assert!(x["worst"].as_f64() >= x["mid"].as_f64() && x["mid"].as_f64() >= x["best"].as_f64(), "{a}"); }
    #[test] fn cards_memory() {
        let d = db(); assert_eq!(cards(&d)["hint"], true); let add = |x: &str, v: Value| { crate::insights::save(&d, &json!({"sid": "t", "dev": "mac", "ev": [{"k": "cards", "v": "play", "x": x, "d": v}]})); };
        for i in 0..20 { add("suits", json!({"ok": i % 2 == 0, "st": 1})); } let c = cards(&d); assert_eq!(c["suits"]["n"], 20); assert_eq!(c["suits"]["right"], 10); assert!(c["trend"].is_null()); assert_eq!(c["hint"], true);
        for _ in 0..20 { add("suits", json!({"ok": true, "st": 1})); } let c = cards(&d); assert_eq!(c["trend"]["clear"], true, "{c}"); assert_eq!(c["hint"], false);
        for (l, st) in [(1, 1), (2, 2), (1, 0)] { add("hand", json!({"looks": l, "st": st})); } let c = cards(&d); assert_eq!(c["hands"]["n"], 2, "hands that end before the flop don't count"); assert_eq!(c["hands"]["once"], 1); }
    #[test] fn weekly_numbers() {
        let d = db(); d.0.execute_batch("CREATE TABLE hands(id INTEGER PRIMARY KEY, ts INT, mode TEXT, tbl TEXT, net REAL, lost REAL, played INT);").unwrap(); let now = 1_700_000_000i64;
        for (n, ago, lost) in [(100, 1, 0.2), (100, 8, 0.5), (50, 20, 9.0)] { for _ in 0..n { d.0.execute("INSERT INTO hands(ts,mode,tbl,net,lost,played) VALUES(?,'cash','soft',0,?,1)", params![now - ago * 86400, lost]).unwrap(); } }
        let w = weekly(&d, now); let r = &w["rows"][0]; assert!((r["now"].as_f64().unwrap() - 20.0).abs() < 1e-6 && (r["was"].as_f64().unwrap() - 50.0).abs() < 1e-6, "{r}"); assert_eq!(w["hands"], 100); assert_eq!(r["clear"], true, "a steady 30bb change is clear"); assert!(w["days"].as_i64().unwrap() <= 7); assert!(w["rows"][1]["now"].is_null(), "too few decisions to say"); }
    #[test] fn live_gate() {
        let d = db(); put(&d, "open", 100, 10, "mistake", 1.0); assert_eq!(live(&d)["ok"], false); assert!(tempo(&d, 0, 60).is_null());
        let add = |n: usize, wrong: usize| { put(&d, "open", n, wrong, "mistake", 1.0); d.0.execute("UPDATE decisions SET live=1 WHERE id>(SELECT max(id)-? FROM decisions)", [n as i64]).unwrap(); };
        add(50, 5); assert_eq!(live(&d)["ok"], false, "too few"); add(10, 1); let l = live(&d); assert_eq!(l["n"], 60); assert_eq!(l["ok"], true, "{l}"); assert!((l["usual"].as_f64().unwrap() - 0.9).abs() < 1e-9, "live hands stay out of the normal rate"); assert_eq!(tempo(&d, 0, 60)["lo"], 3.0);
        add(20, 10); assert_eq!(live(&d)["ok"], false, "13 points worse than normal"); }
    #[test] fn focus_weights() {
        let d = db(); put(&d, "vs_raise", 60, 30, "mistake", 1.0); put(&d, "vs_river_bet", 60, 1, "mistake", 1.0); let m = mastery(&d); let p: HashMap<String, f64> = [("vs_raise".to_string(), 60.0)].into_iter().collect(); let w = weights(&m, &p); let t: f64 = w.iter().map(|x| x.1).sum();
        assert!((t - 1.0).abs() < 1e-6, "{t}"); assert!(w.iter().all(|x| x.1 <= 0.4001), "{w:?}"); let big: f64 = w.iter().filter(|x| BIG.contains(&x.0.as_str())).map(|x| x.1).sum(); assert!(big >= 0.34, "{big} {w:?}"); assert!(!w.iter().any(|x| x.0 == "open")); assert_eq!(pick(&w, 0.0), Some(w[0].0.clone())); }
    #[test] fn facing_a_raise_comes_first_until_85() {
        // small pots, 80% right: still 35% of the practice, and the big-bet spots keep theirs. Above 85% the floor is gone.
        for (bad, floor) in [(12, true), (3, false)] { let d = db(); put(&d, "vs_raise", 60, bad, "mistake", 1.0); put(&d, "vs_river_bet", 60, 10, "mistake", 1.0); put(&d, "stab", 60, 20, "mistake", 1.0); let m = mastery(&d); let p: HashMap<String, f64> = [("vs_raise".to_string(), 8.8), ("vs_river_bet".to_string(), 60.0)].into_iter().collect();
            let w = weights(&m, &p); let t: f64 = w.iter().map(|x| x.1).sum(); let v = w.iter().find(|x| x.0 == "vs_raise").unwrap().1; let big: f64 = w.iter().filter(|x| BIG.contains(&x.0.as_str())).map(|x| x.1).sum(); assert!((t - 1.0).abs() < 1e-6, "{t}"); assert!(w.iter().all(|x| x.1 >= 0.0 && x.1 <= 0.4001), "{w:?}"); assert!(big >= 0.34, "{big} {w:?}"); if floor { assert!(v >= 0.349, "{v} {w:?}"); } else { assert!(v < 0.2, "{v} {w:?}"); } } }
    #[test] fn questions_have_one_answer() {
        let mut r = Rng::new(5); let st = json!({"stakes": "1/2", "stack": 50}); for (i, c) in ["vs_turn_bet", "river_bet", "vs_raise"].iter().enumerate() { let s = gen_spot(Some(c), 2, None, &st, "soft", false, 77 + i as u64).unwrap(); let b = s.build(); let g = analyse(&s, &b, None, 3000);
            for q in [rule_question(&g, &mut r), why_question(&g, &mut r)] { if q.is_null() { continue; } assert_eq!(q["opts"].as_array().unwrap().iter().filter(|o| o["ok"] == true).count(), 1, "{q}"); } } }
    #[test] fn siblings_keep_the_answer() {
        let mut r = Rng::new(9); let st = json!({"stakes": "1/2", "stack": 50}); let mut moved = 0; for i in 0..6 { let s = gen_spot(Some("vs_turn_bet"), 2, None, &st, "soft", false, 100 + i).unwrap(); let t = sibling(&s, &mut r); let (a, b) = (s.build(), t.build()); assert_eq!(key(&s, &a).unwrap().0, key(&t, &b).unwrap().0); let mut c: Vec<u8> = t.board.to_vec(); for i in 0..t.n { c.extend(t.hole[i]); } let n = c.len(); c.sort(); c.dedup(); assert_eq!(c.len(), n, "no card twice"); if s.hole[s.hero][0] >> 2 != t.hole[t.hero][0] >> 2 { moved += 1; } } assert!(moved >= 2, "{moved}");
        let k = "RFI:UTG"; let h = h169_parse("KTo").unwrap(); let c = &ranges::charts()[k]; for _ in 0..20 { let x = chart_sibling(k, h, Some(h), &mut r); assert!(c.raise[x] < 0.25, "a fold stays a fold"); } }
    #[test] fn allin_luck() {
        // aces against kings, all-in before the flop: aces win about 82%
        let st = json!({"stakes": "1/2", "stack": 50}); let _ = st; let mut s = Spot { n: 2, btn: 0, sb: 1, bb: 2, ante: 0, drop: 0, stacks: vec![100, 100], profs: [0; MX], names: vec!["You".into(), "A".into()], prize: None, pressure: 0.0, hero: 0, hole: [[0, 1]; MX], board: [3, 9, 17, 26, 32], acts: vec![Act::To(100), Act::Call] }; s.hole[0] = [48, 49]; s.hole[1] = [44, 45];
        let e = allin_ev(&s, 4000, &mut Rng::new(3)).unwrap(); assert!((e - 32.0).abs() < 3.0, "{e}"); s.acts = vec![Act::Fold]; assert!(allin_ev(&s, 10, &mut Rng::new(3)).is_none()); }
}
