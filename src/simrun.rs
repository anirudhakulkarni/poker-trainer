//! "Test the rulebook": a player who takes the rulebook's answer on every decision plays as many hands as you ask, against the
//! table you pick, and you watch the money. The same deals are played by the solid-regular bot in that seat as a yardstick.
//! Runs in the background on all but two cores, so the app stays usable, and can be stopped at any time.
use crate::calib::deal;
use crate::cards::*;
use crate::game::*;
use crate::sim::bot_act;
use crate::spot::{analyse, Spot};
use rayon::prelude::*;
use serde_json::{json, Value};
use std::sync::{atomic::{AtomicBool, Ordering::SeqCst}, Mutex};

#[derive(Clone)]
pub struct Cfg { pub table: String, pub hands: usize, pub deep: i32, pub sb: i32, pub bb: i32, pub drop: i32, pub compare: bool, pub seed: u64 }
#[derive(Default)]
struct St { running: bool, done: usize, cfg: Option<Cfg>, sum: [f64; 3], sq: [f64; 3], rake: f64, series: Vec<(usize, f64, f64)>, started: f64, ended: f64, stopped: bool }
static STATE: Mutex<Option<St>> = Mutex::new(None);
static STOP: AtomicBool = AtomicBool::new(false);
fn now() -> f64 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs_f64()).unwrap_or(0.0) }

/// One hand, in big blinds: what the rulebook player won, what the solid regular won on the same deal, and the drop taken.
pub fn one(c: &Cfg, h: usize) -> (f64, f64, f64) {
    let mut out = [0f64; 2]; let mut rake = 0.0; let runs = if c.compare { 2 } else { 1 };
    for who in 0..runs {
        let mut r = Rng::new(c.seed.wrapping_mul(1_000_003) ^ (h as u64 * 7919 + 17)); let mut pf = [0u8; MX]; for i in 1..9 { pf[i] = crate::app::mix(&c.table, &mut r) as u8; }
        let st: Vec<i32> = (0..9).map(|i| if i == 0 { c.deep * c.bb } else { (((c.deep as f32) * (0.45 + 1.1 * r.f())) as i32).max(10) * c.bb }).collect();
        let mut g = G::new(9, h % 9, c.sb, c.bb, 0, c.drop, &st); deal(&mut g, &mut r);
        let mut s = Spot { n: 9, btn: h % 9, sb: c.sb, bb: c.bb, ante: 0, drop: c.drop, stacks: st.clone(), profs: pf, names: vec!["X".into(); 9], prize: None, pressure: 0.0, hero: 0, hole: g.hole, board: g.board, acts: vec![] };
        let mut rb = Rng::new(c.seed ^ (h as u64 * 104729 + 3));
        while !g.done {
            let a = if g.turn == 0 {
                if who == 0 { let b = s.build(); let x = analyse(&s, &b, None, 2400); let o = x.opts.iter().find(|o| o.best).or(x.opts.first()).unwrap(); if o.to > 0 { Act::To(o.to) } else if o.kind == "fold" { Act::Fold } else { Act::Call } }
                else { let mut q = pf; q[0] = crate::policy::SOLID as u8; bot_act(&g, &q, 0.0, &mut rb) }
            } else { bot_act(&g, &pf, 0.0, &mut rb) };
            s.acts.push(a); g.apply(a);
        }
        let e = g.settle(); out[who] = (e[0] - st[0]) as f64 / c.bb as f64; if who == 0 { rake = (st.iter().sum::<i32>() - e[..9].iter().sum::<i32>()) as f64 / c.bb as f64; }
    }
    (out[0], out[1], rake)
}

pub fn start(v: &Value) -> Value {
    let mut g = STATE.lock().unwrap_or_else(|e| e.into_inner()); if g.as_ref().map_or(false, |s| s.running) { return json!({"error": "A test is already running."}); }
    let (sb, bb, drop) = match v["stakes"].as_str().unwrap_or("1/2") { "1/3" => (1, 3, 7), "2/5" => (2, 5, 8), "5/10" => (5, 10, 10), _ => (1, 2, 7) };
    let table = v["table"].as_str().filter(|t| ["soft", "mixed", "tough"].contains(t)).unwrap_or("soft").to_string();
    let c = Cfg { table, hands: v["hands"].as_u64().unwrap_or(5000).clamp(100, 200_000) as usize, deep: v["deep"].as_i64().unwrap_or(100).clamp(20, 300) as i32, sb, bb, drop: if v["drop"] == false { 0 } else { drop }, compare: v["compare"] != false, seed: v["seed"].as_u64().unwrap_or_else(|| now() as u64) };
    *g = Some(St { running: true, cfg: Some(c.clone()), started: now(), series: vec![(0, 0.0, 0.0)], ..Default::default() }); STOP.store(false, SeqCst); drop_guard(g);
    std::thread::spawn(move || run(c)); json!({"ok": true})
}
fn drop_guard<T>(_g: T) {}
fn run(c: Cfg) {
    let k = std::thread::available_parallelism().map(|x| x.get()).unwrap_or(4).saturating_sub(2).max(1);
    let Ok(pool) = rayon::ThreadPoolBuilder::new().num_threads(k).build() else { finish(true); return };
    let step = (c.hands / 200).clamp(50, 500); let mut at = 0;
    while at < c.hands && !STOP.load(SeqCst) {
        let end = (at + step).min(c.hands); let rows: Vec<(f64, f64, f64)> = pool.install(|| (at..end).into_par_iter().map(|h| one(&c, h)).collect());
        let mut g = STATE.lock().unwrap_or_else(|e| e.into_inner()); let Some(s) = g.as_mut() else { return };
        for (a, b, r) in rows { let d = a - b; for (i, x) in [a, b, d].iter().enumerate() { s.sum[i] += x; s.sq[i] += x * x; } s.rake += r; }
        s.done = end; s.series.push((end, s.sum[0] * c.bb as f64, s.sum[1] * c.bb as f64)); at = end;
    }
    finish(STOP.load(SeqCst));
}
fn finish(stopped: bool) { if let Some(s) = STATE.lock().unwrap_or_else(|e| e.into_inner()).as_mut() { s.running = false; s.stopped = stopped; s.ended = now(); } }
pub fn stop() -> Value { STOP.store(true, SeqCst); json!({"ok": true}) }

/// Where the test stands: money won so far, per 100 hands with ± two standard errors, the yardstick, the drop, and the running total.
pub fn state() -> Value {
    let g = STATE.lock().unwrap_or_else(|e| e.into_inner()); let Some(s) = g.as_ref() else { return json!({"none": true}) }; let c = s.cfg.clone().unwrap(); let n = s.done.max(1) as f64;
    let rate = |i: usize| { let m = s.sum[i] / n; let v = (s.sq[i] / n - m * m).max(0.0); json!({"bb100": m * 100.0, "pm": 2.0 * (v / n).sqrt() * 100.0, "dollars": s.sum[i] * c.bb as f64}) };
    let el = (if s.running { now() } else { s.ended }) - s.started;
    json!({"running": s.running, "stopped": s.stopped, "done": s.done, "total": c.hands, "elapsed": el, "eta": if s.done > 0 && s.running { el / s.done as f64 * (c.hands - s.done) as f64 } else { 0.0 },
        "cfg": {"table": c.table, "hands": c.hands, "deep": c.deep, "stakes": format!("{}/{}", c.sb, c.bb), "drop": c.drop, "compare": c.compare, "bb": c.bb},
        "rulebook": rate(0), "solid": if c.compare { rate(1) } else { Value::Null }, "diff": if c.compare { rate(2) } else { Value::Null }, "drop100": s.rake / n * 100.0,
        "series": s.series.iter().map(|x| json!({"hands": x.0, "rb": x.1, "solid": x.2})).collect::<Vec<_>>()})
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_hand_is_deterministic_and_chips_add_up() {
        let c = super::Cfg { table: "soft".into(), hands: 10, deep: 50, sb: 1, bb: 2, drop: 0, compare: true, seed: 9 };
        let a = super::one(&c, 3); let b = super::one(&c, 3); assert_eq!(a, b, "same seed, same hand");
        assert_eq!(a.2, 0.0, "no drop when it's switched off");
    }
}
