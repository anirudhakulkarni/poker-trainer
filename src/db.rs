use rusqlite::{params, Connection};
use serde_json::{json, Value};
use std::path::PathBuf;
pub fn dir() -> PathBuf { let p = PathBuf::from(std::env::var("POKER_DATA").unwrap_or_else(|_| format!("{}/Library/Application Support/Poker Trainer", std::env::var("HOME").unwrap()))); let _ = std::fs::create_dir_all(&p); p }
pub fn now() -> i64 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs() as i64 }
pub struct Db(pub Connection);
const STEPS: [i64; 7] = [1, 3, 7, 16, 35, 80, 180];
impl Db {
    pub fn open() -> Db {
        let c = Connection::open(dir().join("trainer.db")).expect("open database"); let _ = c.busy_timeout(std::time::Duration::from_secs(20));
        c.execute_batch("PRAGMA journal_mode=WAL;
            CREATE TABLE IF NOT EXISTS decisions(id INTEGER PRIMARY KEY, ts INT, mode TEXT, concept TEXT, err TEXT, loss REAL, verdict TEXT, pot REAL, spot TEXT, act TEXT, unsure INT DEFAULT 0);
            CREATE TABLE IF NOT EXISTS hands(id INTEGER PRIMARY KEY, ts INT, mode TEXT, tbl TEXT, net REAL, lost REAL, played INT);
            CREATE TABLE IF NOT EXISTS cards(id INTEGER PRIMARY KEY, kind TEXT, concept TEXT, payload TEXT UNIQUE, created INT, due INT, reps INT DEFAULT 0, lapses INT DEFAULT 0, cost REAL DEFAULT 0);
            CREATE TABLE IF NOT EXISTS drills(id INTEGER PRIMARY KEY, ts INT, kind TEXT, module TEXT, ok INT, err REAL, ms INT);
            CREATE TABLE IF NOT EXISTS history(id INTEGER PRIMARY KEY, ts INT, mode TEXT, tbl TEXT, pos TEXT, cards TEXT, board TEXT, net REAL, lost REAL, played INT, spot TEXT, text TEXT);
            CREATE TABLE IF NOT EXISTS events(id INTEGER PRIMARY KEY, ts INT, kind TEXT, rule TEXT, data TEXT);
            CREATE TABLE IF NOT EXISTS live(id INTEGER PRIMARY KEY, ts INT, who INT, street INT, size INT, fold INT);
            CREATE INDEX IF NOT EXISTS e1 ON events(kind);
            CREATE TABLE IF NOT EXISTS advice(id INTEGER PRIMARY KEY, ts INT, decision INT, live INT, rules INT, mode TEXT, hand TEXT, board TEXT, act TEXT, rule TEXT, verdict TEXT, best TEXT, headline TEXT, data TEXT, now_rules INT, now_best TEXT, now_headline TEXT);
            CREATE INDEX IF NOT EXISTS a1 ON advice(decision);
            CREATE TABLE IF NOT EXISTS people(name TEXT PRIMARY KEY, hands INT DEFAULT 0, vpip INT DEFAULT 0, pfr INT DEFAULT 0, limp INT DEFAULT 0, agg INT DEFAULT 0, call INT DEFAULT 0, faced INT DEFAULT 0, folded INT DEFAULT 0, sd INT DEFAULT 0, won INT DEFAULT 0, last INT DEFAULT 0, guess TEXT DEFAULT '');
            CREATE TABLE IF NOT EXISTS kv(k TEXT PRIMARY KEY, v TEXT);
            CREATE INDEX IF NOT EXISTS d1 ON decisions(ts); CREATE INDEX IF NOT EXISTS c1 ON cards(due);").expect("create tables"); let _ = c.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |_| Ok(()));
        let _ = c.execute("ALTER TABLE decisions ADD COLUMN way TEXT DEFAULT ''", []); // fails harmlessly once it exists
        let d = Db(c); crate::learn::init(&d); d
    }
    pub fn get(&self, k: &str) -> Option<Value> { self.0.query_row("SELECT v FROM kv WHERE k=?", [k], |r| r.get::<_, String>(0)).ok().and_then(|s| serde_json::from_str(&s).ok()) }
    pub fn set(&self, k: &str, v: &Value) { let _ = self.0.execute("INSERT INTO kv VALUES(?1,?2) ON CONFLICT(k) DO UPDATE SET v=?2", params![k, v.to_string()]); }
    pub fn decision(&self, mode: &str, concept: &str, err: &str, loss: f32, verdict: &str, pot: f32, spot: &str, act: &str) -> i64 {
        let _ = self.0.execute("INSERT INTO decisions(ts,mode,concept,err,loss,verdict,pot,spot,act) VALUES(?,?,?,?,?,?,?,?,?)", params![now(), mode, concept, err, loss, verdict, pot, spot, act]); self.0.last_insert_rowid() }
    pub fn hand(&self, mode: &str, tbl: &str, net: f32, lost: f32, played: bool) { let _ = self.0.execute("INSERT INTO hands(ts,mode,tbl,net,lost,played) VALUES(?,?,?,?,?,?)", params![now(), mode, tbl, net, lost, played as i32]); }
    /// Stores a complete hand. Returns its row id, which also makes the hand number unique.
    pub fn history(&self, ts: i64, mode: &str, tbl: &str, pos: &str, cards: &str, board: &str, net: f32, lost: f32, played: bool, spot: &str) -> i64 {
        let _ = self.0.execute("INSERT INTO history(ts,mode,tbl,pos,cards,board,net,lost,played,spot,text) VALUES(?,?,?,?,?,?,?,?,?,?,'')", params![ts, mode, tbl, pos, cards, board, net, lost, played as i32, spot]); self.0.last_insert_rowid() }
    pub fn history_text(&self, id: i64, t: &str) { let _ = self.0.execute("UPDATE history SET text=? WHERE id=?", params![t, id]); }
    pub fn hand_text(&self, id: i64) -> Option<String> { self.0.query_row(if id > 0 { "SELECT text FROM history WHERE id=?1" } else { "SELECT text FROM history WHERE ?1<=0 ORDER BY id DESC LIMIT 1" }, [id], |r| r.get(0)).ok() }
    pub fn hands(&self, all: bool) -> Value { json!({"total": self.0.query_row("SELECT count(*) FROM history", [], |r| r.get::<_, i64>(0)).unwrap_or(0), "rows": self.rows(&format!("SELECT id,ts,mode,pos,cards,board,net,lost FROM history {} ORDER BY id DESC LIMIT 150", if all { "" } else { "WHERE played=1" }), |r| Ok(json!({"id": r.get::<_, i64>(0)?, "ts": r.get::<_, i64>(1)?, "mode": r.get::<_, String>(2)?, "pos": r.get::<_, String>(3)?, "cards": r.get::<_, String>(4)?, "board": r.get::<_, String>(5)?, "net": r.get::<_, f64>(6)?, "lost": r.get::<_, f64>(7)?})))}) }
    pub fn drill(&self, kind: &str, module: &str, ok: bool, err: f32, ms: i64) { let _ = self.0.execute("INSERT INTO drills(ts,kind,module,ok,err,ms) VALUES(?,?,?,?,?,?)", params![now(), kind, module, ok as i32, err, ms]); }
    /// At most 20 new cards a day. Once full, a costlier mistake replaces the cheapest one, so reviews stay short and worth doing.
    pub fn add_card(&self, kind: &str, concept: &str, payload: &str, cost: f32) {
        let day = "reps=0 AND lapses=0 AND date(created,'unixepoch','localtime')=date('now','localtime')";
        let known: bool = self.0.query_row("SELECT count(*) FROM cards WHERE payload=?", [payload], |r| r.get::<_, i64>(0)).unwrap_or(0) > 0;
        if !known && self.0.query_row(&format!("SELECT count(*) FROM cards WHERE {day}"), [], |r| r.get::<_, i64>(0)).unwrap_or(0) >= 20 {
            let low: Option<(i64, f64)> = self.0.query_row(&format!("SELECT id,cost FROM cards WHERE {day} ORDER BY cost LIMIT 1"), [], |r| Ok((r.get(0)?, r.get(1)?))).ok();
            match low { Some((id, c)) if c < cost as f64 => { let _ = self.0.execute("DELETE FROM cards WHERE id=?", [id]); } _ => return }
        }
        let _ = self.0.execute("INSERT INTO cards(kind,concept,payload,created,due,cost) VALUES(?1,?2,?3,?4,?5,?6) ON CONFLICT(payload) DO UPDATE SET due=?5, reps=0, lapses=lapses+1, cost=max(cost,?6)", params![kind, concept, payload, now(), now() + 600, cost]); }
    pub fn due(&self) -> i64 { self.0.query_row("SELECT count(*) FROM cards WHERE due<=?", [now()], |r| r.get(0)).unwrap_or(0) }
    /// The costliest card that's due, leaving out the ones waiting to come round again.
    pub fn next_card(&self, skip: &[i64]) -> Option<(i64, String, String, String, i64)> { let not = skip.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(","); self.0.query_row(&format!("SELECT id,kind,concept,payload,reps FROM cards WHERE due<=? AND id NOT IN ({not}) ORDER BY cost*(1+lapses) DESC, due LIMIT 1"), [now()], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?))).ok() }
    pub fn card(&self, id: i64) -> Option<(i64, String, String, String, i64)> { self.0.query_row("SELECT id,kind,concept,payload,reps FROM cards WHERE id=?", [id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?))).ok() }
    /// Returns days until the next look (0 = again in ten minutes).
    /// `again` marks a repeat inside the same session: it was already sent back once, so another miss doesn't send it back further.
    pub fn answer_card(&self, id: i64, ok: bool, again: bool) -> i64 {
        let reps: i64 = self.0.query_row("SELECT reps FROM cards WHERE id=?", [id], |r| r.get(0)).unwrap_or(0);
        if ok { let d = STEPS[(reps as usize).min(STEPS.len() - 1)]; let _ = self.0.execute("UPDATE cards SET reps=reps+1, due=? WHERE id=?", params![now() + d * 86400 - 4 * 3600, id]); d } else { let _ = if again { self.0.execute("UPDATE cards SET due=? WHERE id=?", params![now() + 600, id]) } else { self.0.execute("UPDATE cards SET reps=max(0,reps-2), lapses=lapses+1, due=? WHERE id=?", params![now() + 600, id]) }; 0 }
    }
    fn rows(&self, q: &str, f: impl FnMut(&rusqlite::Row) -> rusqlite::Result<Value>) -> Vec<Value> { let mut s = self.0.prepare(q).unwrap(); let r = s.query_map([], f).unwrap().filter_map(|x| x.ok()).collect(); r }
    pub fn stats(&self) -> Value {
        let one = |q: &str| self.0.query_row(q, [], |r| r.get::<_, f64>(0)).unwrap_or(0.0);
        let hands = one("SELECT count(*)*1.0 FROM hands WHERE mode='cash'"); let lost = one("SELECT coalesce(sum(lost),0)*1.0 FROM hands WHERE mode='cash'"); let net = one("SELECT coalesce(sum(net),0)*1.0 FROM hands WHERE mode='cash'");
        let recent: Vec<(f64, f64)> = { let mut s = self.0.prepare("SELECT lost,net FROM hands WHERE mode='cash' ORDER BY id").unwrap(); let r = s.query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().filter_map(|x| x.ok()).collect(); r };
        let blk = (recent.len() / 24).max(25); let mut trend = vec![]; let mut cum = 0.0; let mut given = 0.0;
        for (i, ch) in recent.chunks(blk).enumerate() { if ch.len() < blk && i > 0 && ch.len() < blk / 2 { cum += ch.iter().map(|x| x.1).sum::<f64>(); continue; } let l: f64 = ch.iter().map(|x| x.0).sum(); cum += ch.iter().map(|x| x.1).sum::<f64>(); given += l; let end = i * blk + ch.len(); let w = &recent[end.saturating_sub(200)..end]; trend.push(json!({"hands": end, "lost100": w.iter().map(|x| x.0).sum::<f64>() / w.len() as f64 * 100.0, "net": cum, "given": given})); }
        let last: Vec<&(f64, f64)> = recent.iter().rev().take(200).collect(); let l200 = if last.is_empty() { Value::Null } else { json!(last.iter().map(|x| x.0).sum::<f64>() / last.len() as f64 * 100.0) };
        let by = self.rows("SELECT concept, sum(mode='cash'), coalesce(sum(CASE WHEN mode='cash' THEN loss END),0), count(*), sum(loss>0), coalesce(sum(CASE WHEN mode!='cash' THEN loss END),0) FROM (SELECT * FROM decisions ORDER BY id DESC LIMIT 3000) GROUP BY concept", |r| Ok(json!([r.get::<_, String>(0)?, r.get::<_, f64>(1)?, r.get::<_, f64>(2)?, r.get::<_, f64>(3)?, r.get::<_, f64>(4)?, r.get::<_, f64>(5)?])));
        let mut leaks: Vec<Value> = crate::spot::CONCEPTS.iter().map(|(id, label, freq)| {
            let z = json!([id, 0.0, 0.0, 0.0, 0.0, 0.0]); let v = by.iter().find(|x| x[0] == *id).unwrap_or(&z); let f = |i: usize| v[i].as_f64().unwrap_or(0.0); let (n, l, all, bad, dl) = (f(1), f(2), f(3), f(4), f(5)); let dn = all - n;
            let prior = crate::learn::prior(id);
            let mean = (l + 0.4 * dl + 8.0 * prior) / (n + 0.4 * dn + 8.0);
            json!({"id": id, "label": label, "n": all, "bad": bad, "acc": if all > 0.0 { json!(1.0 - bad / all) } else { Value::Null }, "per100": if hands > 0.0 { l / hands * 100.0 } else { 0.0 }, "expected": mean * *freq as f64, "sure": n + 0.4 * dn >= 12.0 }) }).collect();
        leaks.sort_by(|a, b| b["expected"].as_f64().partial_cmp(&a["expected"].as_f64()).unwrap());
        let errs = self.rows("SELECT err, count(*), sum(loss) FROM (SELECT * FROM decisions ORDER BY id DESC LIMIT 3000) WHERE loss>0 GROUP BY err ORDER BY 3 DESC", |r| Ok(json!({"err": r.get::<_, String>(0)?, "n": r.get::<_, i64>(1)?, "loss": r.get::<_, f64>(2)?})));
        let mods = self.rows("SELECT kind, module, count(*), avg(ok), avg(abs(err)), avg(err), avg(ms) FROM (SELECT *, row_number() OVER (PARTITION BY kind,module ORDER BY id DESC) rn FROM drills) WHERE rn<=40 GROUP BY kind,module", |r| Ok(json!({"kind": r.get::<_, String>(0)?, "module": r.get::<_, String>(1)?, "n": r.get::<_, i64>(2)?, "acc": r.get::<_, f64>(3)?, "abs": r.get::<_, f64>(4)?, "bias": r.get::<_, f64>(5)?, "ms": r.get::<_, f64>(6)?})));
        let days = self.rows("SELECT DISTINCT date(ts,'unixepoch','localtime') d FROM (SELECT ts FROM decisions UNION ALL SELECT ts FROM drills) ORDER BY d DESC LIMIT 400", |r| Ok(json!(r.get::<_, String>(0)?)));
        let streak = one("WITH RECURSIVE a(d) AS (SELECT DISTINCT date(ts,'unixepoch','localtime') FROM (SELECT ts FROM decisions UNION ALL SELECT ts FROM drills)), s(d,n) AS (SELECT CASE WHEN EXISTS(SELECT 1 FROM a WHERE d=date('now','localtime')) THEN date('now','localtime') ELSE date('now','localtime','-1 day') END, 0 UNION ALL SELECT date(s.d,'-1 day'), n+1 FROM s WHERE s.d IN (SELECT d FROM a)) SELECT max(n)*1.0 FROM s");
        let t = |q: &str| one(&format!("SELECT count(*)*1.0 FROM {q} AND date(ts,'unixepoch','localtime')=date('now','localtime')"));
        // the shape of the mistakes before the flop: hands that should have been folded, and how many were offsuit
        let pre: Vec<(String, String)> = { let mut s = self.0.prepare("SELECT err,spot FROM decisions WHERE loss>0 AND concept IN('open','limpers','vs_raise','bb_defend') ORDER BY id DESC LIMIT 200").unwrap(); let r = s.query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().filter_map(|x| x.ok()).collect(); r };
        let loose: Vec<&(String, String)> = pre.iter().filter(|x| x.0 == "loose_call" || x.0 == "loose_raise").collect(); let off = loose.iter().filter(|x| serde_json::from_str::<Value>(&x.1).ok().map(|s| { let h = &s["hole"][s["hero"].as_u64().unwrap_or(0) as usize]; let (a, b) = (h[0].as_u64().unwrap_or(0), h[1].as_u64().unwrap_or(0)); a % 4 != b % 4 && a / 4 != b / 4 }).unwrap_or(false)).count();
        let way = self.rows("SELECT id, way FROM decisions WHERE coalesce(way,'')!='' AND id>(SELECT coalesce(max(id),0)-400 FROM decisions) ORDER BY id DESC", |r| Ok(json!([r.get::<_, i64>(0)?, r.get::<_, String>(1)?])));
        let pren = one("SELECT count(*)*1.0 FROM decisions WHERE id>(SELECT coalesce(max(id),0)-400 FROM decisions) AND concept IN('open','limpers','vs_raise','bb_defend','vs_3bet')");
        // are you getting better? every block of 100 cash decisions, graded by the same current rules
        let all: Vec<(String, String)> = { let mut q = self.0.prepare("SELECT verdict,concept FROM decisions WHERE mode='cash' ORDER BY id").unwrap(); let r = q.query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().filter_map(|x| x.ok()).collect(); r }; let pre_ = |c: &str| ["open", "limpers", "vs_raise", "bb_defend", "vs_3bet", "vs_shove"].contains(&c);
        let blocks: Vec<Value> = all.chunks(100).filter(|c| c.len() == 100).map(|c| { let f = |k: i32| { let x: Vec<&(String, String)> = c.iter().filter(|d| k == 0 || pre_(&d.1) == (k == 1)).collect(); if x.is_empty() { Value::Null } else { json!((x.iter().filter(|d| d.0 == "best" || d.0 == "good").count() as f64 / x.len() as f64 * 100.0).round()) } }; json!([f(0), f(1), f(2), c.iter().filter(|d| d.0 == "blunder").count()]) }).collect();
        json!({"blocks": blocks, "way": way, "way_of": pren, "pattern": {"wrong": pre.len(), "loose": loose.len(), "offsuit": off}, "hands": hands, "net": net, "lost": lost, "lost100": if hands > 0.0 { json!(lost / hands * 100.0) } else { Value::Null }, "last200": l200, "trend": trend, "leaks": leaks, "errs": errs, "drills": mods, "days": days.len(), "streak": streak, "due": self.due(), "cards": one("SELECT count(*)*1.0 FROM cards"),
            "decisions": one("SELECT count(*)*1.0 FROM decisions"),
            "today": {"hands": t("hands WHERE played=1"), "spots": t("decisions WHERE mode='spot'"), "reviews": t("drills WHERE kind='review'"), "charts": t("drills WHERE kind='chart'"), "equity": t("drills WHERE kind='equity'"), "who": t("drills WHERE kind='who'"), "push": t("drills WHERE kind='push'")},
            "regraded": self.get("regraded"), "lessons": self.get("lessons").unwrap_or(json!({})), "settings": self.settings(),
            "recent": self.rows("SELECT id, ts, mode, concept, err, loss, verdict FROM decisions WHERE loss>0 ORDER BY id DESC LIMIT 30", |r| Ok(json!({"id": r.get::<_, i64>(0)?, "ts": r.get::<_, i64>(1)?, "mode": r.get::<_, String>(2)?, "concept": crate::spot::concept_label(&r.get::<_, String>(3)?), "err": r.get::<_, String>(4)?, "loss": r.get::<_, f64>(5)?, "verdict": r.get::<_, String>(6)?})))})
    }
    pub fn settings(&self) -> Value {
        let mut d = json!({"stakes": "1/3", "stack": 100, "reveal": true, "fast": true, "feedback": "now", "speed": 1, "level": 1, "table": "soft", "coach": "auto", "wait": true, "mixrev": true, "second": true, "topup": true, "quiz": true, "live": "auto", "hide": true, "hideboard": false});
        if let Some(Value::Object(m)) = self.get("settings") { for (k, v) in m { d[k] = v; } } d
    }
}
