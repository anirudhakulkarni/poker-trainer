//! Usage tracking, kept on this Mac. The page sends small batches of events (screens, clicks, sections read,
//! terms looked up, time on feedback); `report` turns them into answers: where the time goes, what gets read
//! after a decision, whether reading it stops the same mistake, and whether each kind of decision is improving.
use crate::db::Db;
use rusqlite::params;
use serde_json::{json, Value};

fn init(db: &Db) {
    let _ = db.0.execute_batch("CREATE TABLE IF NOT EXISTS track(id INTEGER PRIMARY KEY, ts REAL, sid TEXT, dev TEXT, kind TEXT, view TEXT, target TEXT, ms INT, data TEXT);
        CREATE INDEX IF NOT EXISTS t1 ON track(ts); CREATE INDEX IF NOT EXISTS t2 ON track(kind);");
}

/// Store a batch: {sid, dev, ev: [{t, k, v, x, ms, d}]}. At most 500 events a batch, text capped.
pub fn save(db: &Db, v: &Value) -> Value {
    init(db);
    let sid: String = v["sid"].as_str().unwrap_or("").chars().take(16).collect(); let dev: String = v["dev"].as_str().unwrap_or("").chars().take(8).collect();
    let Some(ev) = v["ev"].as_array() else { return json!({"error": "no events"}) };
    let tx = db.0.unchecked_transaction(); let mut n = 0;
    for e in ev.iter().take(500) {
        let k: String = e["k"].as_str().unwrap_or("").chars().take(16).collect(); if k.is_empty() { continue; }
        let d = if e["d"].is_null() { String::new() } else { let t = e["d"].to_string(); if t.len() > if k == "attn" { 150_000 } else { 4000 } { continue; } t };
        let t = e["t"].as_f64().unwrap_or(crate::db::now() as f64);
        let view: String = e["v"].as_str().unwrap_or("").chars().take(24).collect(); let x: String = e["x"].as_str().unwrap_or("").chars().take(80).collect();
        if db.0.execute("INSERT INTO track(ts,sid,dev,kind,view,target,ms,data) VALUES(?1,?2,?3,?4,?5,?6,?7,?8)", params![t, sid, dev, k, view, x, e["ms"].as_i64().unwrap_or(0), d]).is_ok() { n += 1; }
    }
    if let Ok(t) = tx { let _ = t.commit(); }
    json!({"ok": n})
}

fn label(c: &str) -> &'static str { crate::spot::concept_label(c) }
fn bad(v: &str) -> bool { v == "mistake" || v == "blunder" }
fn right(v: &str) -> bool { v == "best" || v == "good" }

pub fn report(db: &Db) -> Value {
    init(db);
    let now = crate::db::now() as f64; let since = now - 14.0 * 86400.0;
    let q = |sql: &str, p: &[&dyn rusqlite::ToSql]| -> Vec<Vec<Value>> {
        let Ok(mut s) = db.0.prepare(sql) else { return vec![] }; let n = s.column_count();
        s.query_map(p, |r| Ok((0..n).map(|i| match r.get_ref(i) { Ok(rusqlite::types::ValueRef::Integer(x)) => json!(x), Ok(rusqlite::types::ValueRef::Real(x)) => json!(x), Ok(rusqlite::types::ValueRef::Text(t)) => json!(String::from_utf8_lossy(t)), _ => Value::Null }).collect::<Vec<Value>>()))
            .map(|it| it.filter_map(|x| x.ok()).collect()).unwrap_or_default()
    };
    let first = q("SELECT min(ts), count(*), count(DISTINCT sid) FROM track", &[]);
    let (start, events, sessions) = first.first().map(|r| (r[0].as_f64().unwrap_or(now), r[1].as_i64().unwrap_or(0), r[2].as_i64().unwrap_or(0))).unwrap_or((now, 0, 0));
    // where the time goes: visible, active minutes per screen
    let screens: Vec<Value> = q("SELECT view, sum(kind='view'), sum(CASE WHEN kind='leave' THEN ms ELSE 0 END), avg(CASE WHEN kind='leave' THEN json_extract(data,'$.depth') END), max(ts), sum(CASE WHEN kind='leave' AND ts>=?1 THEN ms ELSE 0 END), sum(kind='view' AND ts>=?1) FROM track WHERE view<>'' GROUP BY view ORDER BY 3 DESC", &[&since])
        .into_iter().map(|r| json!({"view": r[0], "visits": r[1], "min": r[2].as_f64().unwrap_or(0.0) / 60000.0, "depth": r[3], "last": r[4], "min14": r[5].as_f64().unwrap_or(0.0) / 60000.0, "visits14": r[6]})).collect();
    // what gets read after a decision
    let fb = q("SELECT ms, data FROM track WHERE kind='fb_done' ORDER BY id", &[]);
    let mut secs: std::collections::BTreeMap<String, (i64, i64, i64, i64)> = Default::default(); // seen after mistakes, opened after mistakes, seen after others, opened after others
    let (mut nm, mut no, mut dm, mut do_): (i64, i64, Vec<f64>, Vec<f64>) = (0, 0, vec![], vec![]);
    let mut read = (0i64, 0i64); let mut skip = (0i64, 0i64); // (mistakes followed by a same-kind decision, of those repeated)
    for r in &fb {
        let ms = r[0].as_f64().unwrap_or(0.0); let d: Value = serde_json::from_str(r[1].as_str().unwrap_or("{}")).unwrap_or(json!({}));
        let verdict = d["verdict"].as_str().unwrap_or(""); let m = bad(verdict); if m { nm += 1; dm.push(ms); } else { no += 1; do_.push(ms); }
        let has = |k: &str, w: &str| d[k].as_array().map(|a| a.iter().any(|x| x.as_str() == Some(w))).unwrap_or(false);
        for w in ["work", "chart", "opts", "range", "ask"] { let e = secs.entry(w.to_string()).or_default(); let (s, o) = (has("seen", w) as i64, has("opened", w) as i64); if m { e.0 += s; e.1 += o; } else { e.2 += s; e.3 += o; } }
        if m { if let (Some(did), Some(c)) = (d["did"].as_i64(), d["concept"].as_str()) {
            let next = q("SELECT verdict FROM decisions WHERE id>?1 AND concept=?2 ORDER BY id LIMIT 1", &[&did, &c]);
            if let Some(nv) = next.first().and_then(|x| x[0].as_str().map(|s| s.to_string())) {
                let rd = ms >= 8000.0 && (has("seen", "work") || has("opened", "work")); let t = if rd { &mut read } else { &mut skip }; t.0 += 1; t.1 += bad(&nv) as i64; } } }
    }
    let med = |v: &mut Vec<f64>| -> Value { if v.is_empty() { return Value::Null; } v.sort_by(|a, b| a.partial_cmp(b).unwrap()); json!(v[v.len() / 2] / 1000.0) };
    let sections: Vec<Value> = secs.iter().map(|(k, e)| json!({"key": k, "seen_m": if nm > 0 { json!(e.0 as f64 / nm as f64) } else { Value::Null }, "open_m": if nm > 0 { json!(e.1 as f64 / nm as f64) } else { Value::Null }, "seen_o": if no > 0 { json!(e.2 as f64 / no as f64) } else { Value::Null }})).collect();
    // are you learning: each kind of decision, earlier against the latest 60
    let mut learn = vec![];
    for r in q("SELECT concept, count(*) FROM decisions WHERE mode='cash' GROUP BY concept HAVING count(*)>=60 ORDER BY 2 DESC", &[]) {
        let c = r[0].as_str().unwrap_or("").to_string(); let n = r[1].as_i64().unwrap_or(0);
        let v: Vec<String> = q("SELECT verdict FROM decisions WHERE mode='cash' AND concept=?1 ORDER BY id", &[&c]).into_iter().filter_map(|x| x[0].as_str().map(|s| s.to_string())).collect();
        let k = 60.min(v.len() / 2); let (a, b) = (&v[..v.len() - k], &v[v.len() - k..]); let pr = |s: &[String]| s.iter().filter(|x| right(x)).count() as f64 / s.len().max(1) as f64;
        learn.push(json!({"concept": c, "label": label(&c), "n": n, "then": pr(a), "now": pr(b), "k": k}));
    }
    // all cash decisions, right in each block of 100
    let all: Vec<String> = q("SELECT verdict FROM decisions WHERE mode='cash' ORDER BY id", &[]).into_iter().filter_map(|x| x[0].as_str().map(|s| s.to_string())).collect();
    let blocks: Vec<Value> = all.chunks(100).filter(|c| c.len() >= 50).map(|c| json!(c.iter().filter(|x| right(x)).count() as f64 / c.len() as f64)).collect();
    // how long decisions take, per day (from the play screen's own timer)
    let think: Vec<Value> = q("SELECT date(ts,'unixepoch','localtime') d, count(*), avg(ms) FROM track WHERE kind='act' AND ms>300 AND ms<300000 GROUP BY d ORDER BY d", &[]).into_iter().map(|r| json!({"day": r[0], "n": r[1], "sec": r[2].as_f64().unwrap_or(0.0) / 1000.0})).collect();
    let terms: Vec<Value> = q("SELECT target, count(*) FROM track WHERE kind='term' GROUP BY target ORDER BY 2 DESC LIMIT 12", &[]).into_iter().map(|r| json!({"term": r[0], "n": r[1]})).collect();
    let clicks: Vec<Value> = q("SELECT view, target, count(*) FROM track WHERE kind='click' AND ts>=?1 GROUP BY view, target ORDER BY 3 DESC LIMIT 20", &[&since]).into_iter().map(|r| json!({"view": r[0], "target": r[1], "n": r[2]})).collect();
    let errors: Vec<Value> = q("SELECT target, count(*), max(ts), view FROM track WHERE kind='error' GROUP BY target, view ORDER BY 3 DESC LIMIT 5", &[]).into_iter().map(|r| json!({"msg": r[0], "n": r[1], "last": r[2], "view": r[3]})).collect();
    let modes: Vec<Value> = q("SELECT json_extract(data,'$.mode'), count(*) FROM track WHERE kind='view' GROUP BY 1", &[]).into_iter().map(|r| json!({"mode": r[0], "n": r[1]})).collect();
    let devs: Vec<Value> = q("SELECT dev, count(DISTINCT sid), sum(CASE WHEN kind='leave' THEN ms ELSE 0 END) FROM track GROUP BY dev", &[]).into_iter().map(|r| json!({"dev": r[0], "sessions": r[1], "min": r[2].as_f64().unwrap_or(0.0) / 60000.0})).collect();
    // attention: each block of text, how long it was on screen against the time it takes to read (about 4 words a second)
    let mut att: std::collections::BTreeMap<String, std::collections::BTreeMap<String, (f64, f64, f64, f64)>> = Default::default(); let mut heat: std::collections::BTreeMap<String, std::collections::BTreeMap<String, f64>> = Default::default();
    for r in q("SELECT view, data FROM track WHERE kind='attn'", &[]) {
        let v = r[0].as_str().unwrap_or("").to_string(); let d: Value = serde_json::from_str(r[1].as_str().unwrap_or("{}")).unwrap_or(json!({}));
        let a = att.entry(v.clone()).or_default(); for it in d["it"].as_array().into_iter().flatten() { let k = it[0].as_str().unwrap_or("").to_string(); let e = a.entry(k).or_insert((0.0, 0.0, 0.0, 0.0)); e.0 += it[1].as_f64().unwrap_or(0.0); e.1 += it[2].as_f64().unwrap_or(0.0); e.2 = it[3].as_f64().unwrap_or(0.0); e.3 += it[4].as_f64().unwrap_or(it[1].as_f64().unwrap_or(0.0)); }
        let h = heat.entry(v).or_default(); if let Some(m) = d["heat"].as_object() { for (k, n) in m { *h.entry(k.clone()).or_insert(0.0) += n.as_f64().unwrap_or(0.0); } }
    }
    let attn: Vec<Value> = att.iter().map(|(v, a)| {
        let need = |w: f64| (w * 250.0).max(1200.0); let words: f64 = a.values().map(|e| e.2).sum(); let read: f64 = a.values().map(|e| e.2 * (e.3 / need(e.2)).min(1.0)).sum();
        let mut blocks: Vec<Value> = a.iter().map(|(k, e)| json!({"k": k, "v": e.0, "h": e.1, "w": e.2, "r": e.3, "share": e.3 / need(e.2), "text": k.splitn(3, '|').nth(2).unwrap_or("")})).collect(); blocks.sort_by(|x, y| y["w"].as_f64().partial_cmp(&x["w"].as_f64()).unwrap());
        let skipped: Vec<Value> = blocks.iter().filter(|b| b["w"].as_f64().unwrap_or(0.0) >= 8.0 && b["share"].as_f64().unwrap_or(0.0) < 0.4).take(6).cloned().collect();
        json!({"view": v, "words": words, "read": if words > 0.0 { json!(read / words) } else { Value::Null }, "skipped": skipped, "blocks": blocks.into_iter().take(250).collect::<Vec<_>>(), "heat": heat.get(v).cloned().unwrap_or_default()})
    }).collect();
    json!({"attn": attn, "since": start, "events": events, "sessions": sessions, "screens": screens, "feedback": {"mistakes": nm, "others": no, "dwell_m": med(&mut dm), "dwell_o": med(&mut do_), "sections": sections},
        "repeat": {"read": {"n": read.0, "again": read.1}, "skip": {"n": skip.0, "again": skip.1}}, "learn": learn, "blocks": blocks, "think": think, "terms": terms, "clicks": clicks, "errors": errors, "modes": modes, "devices": devs})
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn saves_and_reports() {
        let db = Db(rusqlite::Connection::open_in_memory().unwrap());
        let _ = db.0.execute_batch("CREATE TABLE decisions(id INTEGER PRIMARY KEY, ts INT, mode TEXT, concept TEXT, err TEXT, loss REAL, verdict TEXT, pot REAL, spot TEXT, act TEXT, unsure INT DEFAULT 0, way TEXT DEFAULT '');
            INSERT INTO decisions(id,mode,concept,verdict) VALUES(1,'cash','open','mistake'),(2,'cash','open','best'),(3,'cash','open','mistake'),(4,'cash','open','mistake');");
        let r = save(&db, &json!({"sid": "s1", "dev": "mac", "ev": [
            {"t": 1.0, "k": "view", "v": "play", "d": {"mode": "fast"}}, {"t": 2.0, "k": "leave", "v": "play", "ms": 120000, "d": {"depth": 0.8}},
            {"t": 3.0, "k": "fb_done", "v": "play", "ms": 9000, "d": {"did": 1, "verdict": "mistake", "concept": "open", "seen": ["work"], "opened": []}},
            {"t": 4.0, "k": "fb_done", "v": "play", "ms": 1000, "d": {"did": 3, "verdict": "mistake", "concept": "open", "seen": [], "opened": []}},
            {"t": 5.0, "k": "term", "v": "play", "x": "limp"}, {"k": ""}]}));
        assert_eq!(r["ok"], 5);
        let o = report(&db);
        assert_eq!(o["screens"][0]["view"], "play"); assert!((o["screens"][0]["min"].as_f64().unwrap() - 2.0).abs() < 1e-9);
        assert_eq!(o["repeat"]["read"]["n"], 1); assert_eq!(o["repeat"]["read"]["again"], 0); // read it, next 'open' was right
        assert_eq!(o["repeat"]["skip"]["n"], 1); assert_eq!(o["repeat"]["skip"]["again"], 1); // skipped it, next 'open' was a mistake
        assert_eq!(o["feedback"]["mistakes"], 2); assert_eq!(o["terms"][0]["term"], "limp");
    }
}

/// The improvement loop's record for the Improve page: its change log, when it last ran, and whether it's paused.
pub fn loop_state() -> Value {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("loop");
    let log = std::fs::read_to_string(dir.join("CHANGELOG.md")).unwrap_or_default();
    let st: Value = std::fs::read_to_string(dir.join("state.json")).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or(json!({}));
    let mut logs: Vec<_> = std::fs::read_dir(dir.join("logs")).map(|r| r.filter_map(|e| e.ok()).map(|e| e.path()).filter(|p| p.extension().map(|x| x == "log").unwrap_or(false)).collect()).unwrap_or_default(); logs.sort();
    let last = logs.last().and_then(|p| std::fs::read_to_string(p).ok()).map(|t| t.lines().filter(|l| l.starts_with("=== ")).last().unwrap_or("").trim_matches(|c| c == '=' || c == ' ').to_string()).unwrap_or_default();
    json!({"installed": dir.join("run.sh").exists(), "paused": dir.join("pause").exists(), "log": log.chars().take(6000).collect::<String>(), "state": st, "last": last})
}
