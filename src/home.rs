//! Home game: real people, one table, chips kept by the app. Each player's phone shows only their own two cards and their buttons;
//! a big screen in the middle shows the board, the bets and the pot. The same engine as the trainer runs the betting, side pots included.
use crate::cards::*;
use crate::game::{Act, G, MX};
use crate::spot::{analyse, Spot};
use serde_json::{json, Value};
use std::sync::atomic::{AtomicU64, Ordering::SeqCst};
use std::sync::Mutex;

pub struct Seat { pub name: String, pub key: String, pub host: bool, pub bot: Option<usize> }
pub struct Home { pub seats: Vec<Seat>, pub screen: String, pub btn: usize, pub hand: u32, pub g: Option<G>, pub stacks: Vec<i32>, buyins: Vec<i32>, pub chips: i32, pub sb: i32, pub bb: i32,
    began: Vec<i32>, last: Vec<String>, fold_st: Vec<Option<u8>>, pub acts: u32, street: u8, note: String, log: Vec<Act>, done_hand: u32, pub recs: Vec<Value>, pub day: String, pub id: u64 }

pub static GAME: Mutex<Option<Home>> = Mutex::new(None);
pub static VER: AtomicU64 = AtomicU64::new(1);
/// Changes whenever the server restarts (an update, say), so open pages know to reload themselves.
pub static RUN: std::sync::OnceLock<u64> = std::sync::OnceLock::new();
pub static BELL: tokio::sync::Notify = tokio::sync::Notify::const_new();
pub fn changed() { VER.fetch_add(1, SeqCst); BELL.notify_waiters(); }
static BOTS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// Lets any bot whose turn it is act, after a short pause so people can follow the action. One runner at a time.
pub fn kick() { if BOTS.swap(true, SeqCst) { return; } std::thread::spawn(|| { loop { std::thread::sleep(std::time::Duration::from_millis(1400)); let mut g = GAME.lock().unwrap_or_else(|e| e.into_inner()); let Some(h) = g.as_mut() else { break }; if h.bot_turn().is_none() { break; } let mut r = Rng::new(seed()); h.bot_move(&mut r); h.save(); drop(g); changed(); } BOTS.store(false, SeqCst); if GAME.lock().map(|g| g.as_ref().map_or(false, |h| h.bot_turn().is_some())).unwrap_or(false) { kick(); } }); }

/// Unpredictable numbers from the operating system: the shuffle and the links can't be guessed.
fn random(n: usize) -> Vec<u8> { use std::io::Read; let mut b = vec![0u8; n]; let ok = std::fs::File::open("/dev/urandom").and_then(|mut f| f.read_exact(&mut b)).is_ok(); if !ok { let mut r = Rng::new(seed()); for x in b.iter_mut() { *x = r.next() as u8; } } b }
fn key() -> String { random(12).iter().map(|x| format!("{x:02x}")).collect() }

impl Home {
    pub fn new(names: &[String], chips: i32, sb: i32, bb: i32) -> Home {
        let n = names.len(); let seats = names.iter().enumerate().map(|(i, x)| Seat { name: x.clone(), key: key(), host: i == 0, bot: None }).collect();
        Home { seats, screen: key(), btn: random(1)[0] as usize % n, hand: 0, g: None, stacks: vec![chips; n], buyins: vec![1; n], chips, sb, bb, began: vec![chips; n], last: vec![String::new(); n], fold_st: vec![None; n], acts: 0, street: 0, note: String::new(), log: vec![], done_hand: 0, recs: vec![], day: today(), id: now() }
    }
    /// The game survives a restart or an update: same links, same chip counts. A hand in progress is dealt again.
    pub fn save(&self) { let v = json!({"seats": self.seats.iter().map(|s| json!({"name": s.name, "key": s.key, "host": s.host, "bot": s.bot})).collect::<Vec<_>>(), "screen": self.screen, "btn": self.btn, "hand": self.hand, "stacks": if self.over() { &self.stacks } else { &self.began }, "buyins": self.buyins, "chips": self.chips, "sb": self.sb, "bb": self.bb, "id": self.id, "day": self.day});
        let p = crate::db::dir().join("home.json"); let t = p.with_extension("tmp"); if std::fs::write(&t, v.to_string()).is_ok() { use std::os::unix::fs::PermissionsExt; let _ = std::fs::set_permissions(&t, std::fs::Permissions::from_mode(0o600)); let _ = std::fs::rename(&t, &p); } }
    pub fn load() -> Option<Home> { let v: Value = serde_json::from_str(&std::fs::read_to_string(crate::db::dir().join("home.json")).ok()?).ok()?; let seats: Vec<Seat> = v["seats"].as_array()?.iter().map(|s| Seat { name: s["name"].as_str().unwrap_or("?").into(), key: s["key"].as_str().unwrap_or("").into(), host: s["host"] == true, bot: s["bot"].as_u64().map(|x| x as usize) }).collect(); let n = seats.len(); if n < 2 { return None; }
        let num = |k: &str, d: i32| v[k].as_i64().map(|x| x as i32).unwrap_or(d); let list = |k: &str, d: i32| -> Vec<i32> { v[k].as_array().map(|a| a.iter().map(|x| x.as_i64().unwrap_or(d as i64) as i32).collect()).filter(|a: &Vec<i32>| a.len() == n).unwrap_or(vec![d; n]) }; let chips = num("chips", 200);
        Some(Home { seats, screen: v["screen"].as_str()?.into(), btn: num("btn", 0) as usize % n, hand: num("hand", 0) as u32, g: None, stacks: list("stacks", chips), buyins: list("buyins", 1), chips, sb: num("sb", 1), bb: num("bb", 2), began: vec![chips; n], last: vec![String::new(); n], fold_st: vec![None; n], acts: 0, street: 0, note: String::new(), log: vec![], done_hand: 0, recs: vec![], day: v["day"].as_str().map(String::from).unwrap_or_else(today), id: v["id"].as_u64().unwrap_or_else(now) }) }
    /// Bots are the trainer's own simulated players. They join or leave between hands; everyone else keeps their seat and link.
    pub fn add_bot(&mut self, kind: &str) -> Result<(), &'static str> {
        use crate::policy::{MANIAC, REC, TAG}; if !self.over() { return Err("Finish the hand first."); } if self.seats.len() >= MX { return Err("The table is full."); }
        let (name, p) = match kind { "rec" => ("Ray", REC), "maniac" => ("Vince", MANIAC), _ => ("Tommy", TAG) }; let name = format!("{name} (bot)"); if self.seats.iter().any(|s| s.name == name) { return Err("That bot is already playing."); }
        self.seats.push(Seat { name, key: key(), host: false, bot: Some(p) }); self.stacks.push(self.chips); self.buyins.push(1); self.began.push(self.chips); self.last.push(String::new()); self.fold_st.push(None); self.g = None; self.note = "A bot joined the table.".into(); Ok(())
    }
    pub fn remove_bot(&mut self, name: &str) -> Result<(), &'static str> {
        if !self.over() { return Err("Finish the hand first."); } let Some(i) = self.seats.iter().position(|s| s.name == name && s.bot.is_some()) else { return Err("No such bot.") };
        for v in [&mut self.stacks, &mut self.buyins, &mut self.began] { v.remove(i); } self.seats.remove(i); self.last.remove(i); self.fold_st.remove(i); if self.btn >= self.seats.len() || i < self.btn { self.btn = (self.btn + self.seats.len() - 1) % self.seats.len(); } self.g = None; self.note = "The bot left the table.".into(); Ok(())
    }
    pub fn bot_turn(&self) -> Option<usize> { let g = self.g.as_ref()?; if g.done { return None; } self.seats[g.turn].bot.map(|_| g.turn) }
    /// The bot decides exactly as the trainer's opponents do. It reads the people at the table as recreational players.
    pub fn bot_move(&mut self, r: &mut Rng) { let Some(i) = self.bot_turn() else { return }; let mut pf = [crate::policy::REC as u8; MX]; for (j, s) in self.seats.iter().enumerate() { if let Some(p) = s.bot { pf[j] = p as u8; } }
        let a = crate::sim::bot_act(self.g.as_ref().unwrap(), &pf, 0.0, r); let (k, to) = match a { Act::Fold => ("fold", 0), Act::Call => ("call", 0), Act::To(x) => ("raise", x) }; let _ = self.act(i, k, to); }
    pub fn forget() { let _ = std::fs::remove_file(crate::db::dir().join("home.json")); }
    /// New chip amounts between hands, same people and links: everyone restarts with the new stack.
    pub fn config(&mut self, chips: i32, sb: i32, bb: i32) { if !self.over() || chips < 2 * bb || sb < 1 || bb < sb { return; } self.chips = chips; self.sb = sb; self.bb = bb; self.stacks = vec![chips; self.seats.len()]; self.buyins = vec![1; self.seats.len()]; self.note = format!("New game: everyone starts with {chips}, blinds {sb}/{bb}."); }
    pub fn over(&self) -> bool { self.g.as_ref().map_or(true, |g| g.done) }
    /// A fresh shuffle every hand; the button moves one seat left. Anyone out of chips buys back in for the starting amount.
    pub fn deal(&mut self) {
        let n = self.seats.len(); if self.hand > 0 { self.btn = (self.btn + 1) % n; } self.hand += 1; self.note.clear();
        let out: Vec<usize> = (0..n).filter(|i| self.stacks[*i] == 0).collect(); for i in &out { self.stacks[*i] = self.chips; self.buyins[*i] += 1; } let re: Vec<String> = out.iter().map(|i| self.seats[*i].name.clone()).collect();
        if !re.is_empty() { self.note = format!("{} bought back in for {}.", re.join(" and "), self.chips); }
        let s = random(8); let mut r = Rng::new(u64::from_le_bytes(s.try_into().unwrap()) ^ seed()); let mut d: Vec<u8> = (0..52).collect(); for i in 0..51 { let j = i + r.below(52 - i); d.swap(i, j); }
        let mut g = G::new(n, self.btn, self.sb, self.bb, 0, 0, &self.stacks); for i in 0..n { g.hole[i] = [d[2 * i], d[2 * i + 1]]; } for k in 0..5 { g.board[k] = d[2 * n + k]; }
        self.began = self.stacks.clone(); self.log.clear(); self.last = vec![String::new(); n]; self.fold_st = vec![None; n]; self.street = 0; self.acts += 1;
        let (sbs, bbs) = (g.sb_seat(), g.bb_seat()); self.last[sbs] = format!("small blind {}", g.bet[sbs]); self.last[bbs] = format!("big blind {}", g.bet[bbs]);
        self.g = Some(g); self.finish();
    }
    /// One player's action. Only the player whose turn it is can act; the engine makes any amount legal (at least a full raise, at most all-in).
    pub fn act(&mut self, i: usize, kind: &str, to: i32) -> Result<(), &'static str> {
        let Some(g) = self.g.as_mut() else { return Err("No hand yet.") }; if g.done { return Err("The hand is over."); } if g.turn != i { return Err("It isn't your turn."); }
        let a = g.clean(match kind { "fold" => Act::Fold, "raise" => Act::To(to), _ => Act::Call }); let tc = g.to_call(); let st = g.street;
        self.last[i] = match a { Act::Fold => "folds".into(), Act::Call => if tc == 0 { "checks".into() } else if tc >= g.stack[i] { format!("calls {tc}, all-in") } else { format!("calls {tc}") },
            Act::To(x) => { let all = x == g.max_to(); if g.cur == 0 { format!("bets {x}{}", if all { ", all-in" } else { "" }) } else { format!("raises to {x}{}", if all { ", all-in" } else { "" }) } } };
        if a == Act::Fold { self.fold_st[i] = Some(st); }
        self.log.push(a); g.apply(a); self.acts += 1;
        if g.street != self.street && !g.done { self.street = g.street; for (j, l) in self.last.iter_mut().enumerate() { if !g.is_folded(j) { l.clear(); } } }
        self.finish(); Ok(())
    }
    fn finish(&mut self) { if let Some(g) = &self.g { if g.done { let e = g.settle(); for i in 0..self.seats.len() { self.stacks[i] = e[i]; } if self.done_hand != self.hand { self.done_hand = self.hand; self.record(); } } } }
    /// Every finished hand is kept, with everyone's cards and every action, in "Home games/<date>.jsonl", then graded in the background.
    fn record(&mut self) {
        let g = self.g.as_ref().unwrap(); let n = self.seats.len(); let cs = |c: &[u8]| c.iter().map(|x| card_str(*x)).collect::<Vec<_>>().join(" ");
        let rec = json!({"game": self.id, "hand": self.hand, "ts": std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0), "btn": self.btn, "blinds": [self.sb, self.bb], "names": self.seats.iter().map(|s| s.name.clone()).collect::<Vec<_>>(), "bots": self.seats.iter().map(|s| s.bot).collect::<Vec<_>>(),
            "stacks": self.began, "holes": (0..n).map(|i| cs(&g.hole[i])).collect::<Vec<_>>(), "board": cs(&g.board), "shown": g.nboard(), "acts": self.log, "won": (0..n).map(|i| self.stacks[i] - self.began[i]).collect::<Vec<_>>(), "result": self.view(None)["result"], "review": Value::Null});
        if cfg!(test) { self.recs.push(rec); return; } // tests deal thousands of hands: keep them out of the files and the grader
        let d = crate::db::dir().join("Home games"); let _ = std::fs::create_dir_all(&d); use std::io::Write; if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(d.join(format!("{}.jsonl", self.day))) { let _ = writeln!(f, "{rec}"); }
        let mut sp = Spot { n, btn: self.btn, sb: self.sb, bb: self.bb, ante: 0, drop: 0, stacks: self.began.clone(), profs: [crate::policy::REC as u8; MX], names: self.seats.iter().map(|s| s.name.clone()).collect(), prize: None, pressure: 0.0, hero: 0, hole: g.hole, board: g.board, acts: vec![] };
        for (j, s) in self.seats.iter().enumerate() { if let Some(p) = s.bot { sp.profs[j] = p as u8; } } let bots: Vec<bool> = self.seats.iter().map(|s| s.bot.is_some()).collect(); let (acts, hand, screen, day, gid) = (self.log.clone(), self.hand, self.screen.clone(), self.day.clone(), self.id);
        self.recs.push(rec);
        std::thread::spawn(move || { let r = review(sp, &acts, &bots); let mut gl = GAME.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(h) = gl.as_mut().filter(|h| h.screen == screen) { if let Some(x) = h.recs.iter_mut().find(|x| x["hand"] == hand) { x["review"] = r.clone(); } }
            drop(gl); use std::io::Write; if let Ok(mut f) = std::fs::OpenOptions::new().append(true).open(crate::db::dir().join("Home games").join(format!("{day}.jsonl"))) { let _ = writeln!(f, "{}", json!({"game": gid, "review_of": hand, "review": r})); } changed(); });
    }
    /// The session so far, for the host: each person's decisions, how many were right, what they cost, and the biggest mistakes.
    pub fn report(&self) -> Value {
        let n = self.seats.len(); let mut by: Vec<(u32, u32, f64, Vec<Value>)> = vec![(0, 0, 0.0, vec![]); n]; let mut pending = 0;
        for r in &self.recs { let Some(items) = r["review"].as_array() else { pending += 1; continue }; for x in items { let i = x["seat"].as_u64().unwrap_or(0) as usize; if i >= n { continue; } let e = &mut by[i]; e.0 += 1; if x["ok"] == true { e.1 += 1; } e.2 += x["loss"].as_f64().unwrap_or(0.0);
            if x["ok"] != true { let mut y = x.clone(); y["hand"] = r["hand"].clone(); y["cards"] = r["holes"][i].clone(); y["board"] = json!(r["board"].as_str().unwrap_or("").split(' ').take(x["shown"].as_u64().unwrap_or(0) as usize).collect::<Vec<_>>().join(" ")); e.3.push(y); } } }
        json!({"hands": self.recs.len(), "pending": pending, "players": (0..n).filter(|i| self.seats[*i].bot.is_none()).map(|i| { let mut m = by[i].3.clone(); m.sort_by(|a, b| b["loss"].as_f64().partial_cmp(&a["loss"].as_f64()).unwrap_or(std::cmp::Ordering::Equal));
            json!({"name": self.seats[i].name, "decisions": by[i].0, "right": by[i].1, "lost": by[i].2, "mistakes": m}) }).collect::<Vec<_>>()})
    }
    fn showdown(&self) -> bool { self.g.as_ref().map_or(false, |g| g.done && g.live() > 1) }
    fn pos(&self, i: usize) -> &'static str { let n = self.seats.len(); let k = (i + n - self.btn) % n; if n == 2 { ["Button, small blind", "Big blind"][k] } else { match k { 0 => "Button", 1 => "Small blind", 2 => "Big blind", 3 => "Under the gun", _ if k == n - 1 => "Cutoff", _ => "Middle" } } }
    /// What one screen may see. `who` is a player's seat, or None for the table screen. Hole cards go only to their owner,
    /// except at showdown, when the hands still in are turned face up.
    pub fn view(&self, who: Option<usize>) -> Value {
        let n = self.seats.len(); let cs = |c: &[u8]| c.iter().map(|x| card_str(*x)).collect::<Vec<_>>(); let over = self.over(); let sd = self.showdown();
        let board: Vec<u8> = match &self.g { Some(g) if sd => g.board.to_vec(), Some(g) => g.shown().to_vec(), None => vec![] };
        let players: Vec<Value> = (0..n).map(|i| { let g = self.g.as_ref(); let folded = g.map_or(false, |g| g.is_folded(i)); let open = g.is_some() && (who == Some(i) || (sd && !folded)); let hole = g.map(|g| g.hole[i]).unwrap_or([0, 0]);
            json!({"name": self.seats[i].name, "bot": self.seats[i].bot.is_some(), "pos": self.pos(i), "btn": i == self.btn, "folded": folded, "allin": g.map_or(false, |g| g.is_allin(i) && !g.done), "you": who == Some(i),
                "stack": if over { self.stacks[i] } else { g.map_or(self.stacks[i], |g| g.stack[i]) }, "bet": if over { 0 } else { g.map_or(0, |g| g.bet[i]) }, "turn": !over && g.map_or(false, |g| g.turn == i), "last": self.last[i],
                "cards": if open { json!(cs(&hole)) } else { Value::Null }, "made": if open && board.len() >= 3 { json!(crate::rules::dealer_name(hole, &board)) } else { Value::Null }, "five": if open && board.len() == 5 && (sd || who == Some(i)) { let f = best_five(hole, &board); json!(f.iter().map(|c| json!([card_str(*c), hole.contains(c)])).collect::<Vec<_>>()) } else { Value::Null },
                "won": if over && self.g.is_some() { self.stacks[i] - self.began[i] } else { 0 }, "net": self.stacks[i] - self.buyins[i] * self.chips, "buyins": self.buyins[i]}) }).collect();
        let res = if over && self.g.is_some() { let w: Vec<usize> = (0..n).filter(|i| self.stacks[*i] > self.began[*i]).collect(); let g = self.g.as_ref().unwrap();
            let tie = sd && w.len() > 1 && { let bm = g.board.iter().fold(0, |a, x| a | bit(*x)); let v: Vec<u32> = w.iter().map(|i| eval(bm | bit(g.hole[*i][0]) | bit(g.hole[*i][1]))).collect(); v.iter().all(|x| *x == v[0]) };
            if tie { format!("{} split the pot of {} with {}.", w.iter().map(|i| self.seats[*i].name.clone()).collect::<Vec<_>>().join(" and "), w.iter().map(|i| self.stacks[*i] - self.began[*i] + g.total[*i]).sum::<i32>(), lower(&crate::rules::dealer_name(g.hole[w[0]], &g.board))) } else {
            w.iter().map(|i| { let h = if sd { format!(" with {}", lower(&crate::rules::dealer_name(g.hole[*i], &g.board))) } else { String::new() }; format!("{} wins {}{h}", self.seats[*i].name, self.stacks[*i] - self.began[*i] + g.total[*i]) }).collect::<Vec<_>>().join(". ") + "." } } else { String::new() };
        let mut v = json!({"run": *RUN.get_or_init(seed), "ver": VER.load(SeqCst), "hand": self.hand, "acts": self.acts, "board": cs(&board), "pot": self.g.as_ref().map_or(0, |g| if g.done { 0 } else { g.pot() }), "players": players, "over": over, "showdown": sd, "result": res, "note": self.note, "me": who, "blinds": [self.sb, self.bb], "chips": self.chips});
        if let (Some(i), Some(g)) = (who, self.g.as_ref()) { if !g.done && g.turn == i { let tc = g.to_call(); let pot = g.pot();
            let clamp = |x: i32| x.max(g.min_to()).min(g.max_to()); let size = |f: f64| clamp(g.cur + ((pot + tc) as f64 * f).round() as i32);
            v["move"] = json!({"call": tc, "cur": g.cur, "can_raise": g.can_raise(), "min": g.min_to().min(g.max_to()), "max": g.max_to(), "bet": g.cur == 0, "half": size(0.5), "pot_size": size(1.0), "stack": g.stack[i]}); } }
        if let Some(i) = who { if self.seats[i].host && over && self.g.is_some() { v["coach"] = self.coach(i); }
            if over { if let Some(r) = self.recs.iter().rev().find(|r| r["hand"] == self.hand) { v["review"] = match r["review"].as_array() { Some(a) => json!(a.iter().filter(|x| x["seat"] == i).cloned().collect::<Vec<_>>()), None => json!("pending") }; } } } v
    }
    /// After the hand, for the host only: what you held at each street and how often it wins against that many random hands.
    /// Real players who stay in hold better than random hands, so this is an upper guide, not a verdict.
    fn coach(&self, i: usize) -> Value {
        let g = self.g.as_ref().unwrap(); let n = self.seats.len(); let sd = self.showdown(); let reached = if sd { 3 } else { g.street }; let last = self.fold_st[i].unwrap_or(reached).min(reached);
        let rows: Vec<Value> = (0..=last).map(|st| { let k = [0, 3, 4, 5][st as usize]; let opp = (0..n).filter(|j| *j != i && self.fold_st[*j].map_or(true, |f| f >= st)).count().max(1);
            let made = if k >= 3 { crate::rules::dealer_name(g.hole[i], &g.board[..k]) } else { h169_name(h169_of(g.hole[i][0], g.hole[i][1]) as usize) }; let name = ["Before the flop", "Flop", "Turn", "River"][st as usize];
            json!({"street": name, "made": made, "opp": opp, "win": equity(g.hole[i], &g.board[..k], opp, 4000, self.hand as u64 * 97 + st as u64)}) }).collect();
        let f = self.fold_st[i].map(|s| ["before the flop", "on the flop", "on the turn", "on the river"][s as usize]); json!({"rows": rows, "folded": f})
    }
}
fn now() -> u64 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0) }
/// Every saved hand, read back from "Home games", grouped into games. Reviews are matched to their hands; any missing (the app was closed
/// before grading finished) are graded now and saved.
fn read_all() -> Vec<(u64, String, Vec<Value>)> {
    let d = crate::db::dir().join("Home games"); let Ok(rd) = std::fs::read_dir(&d) else { return vec![] }; let mut games: Vec<(u64, String, Vec<Value>)> = vec![];
    let mut files: Vec<_> = rd.filter_map(|e| e.ok()).map(|e| e.path()).filter(|p| p.extension().map_or(false, |x| x == "jsonl")).collect(); files.sort();
    for f in files { let day = f.file_stem().and_then(|x| x.to_str()).unwrap_or("").to_string(); let Ok(t) = std::fs::read_to_string(&f) else { continue }; let mut revs: Vec<Value> = vec![];
        for l in t.lines() { let Ok(v) = serde_json::from_str::<Value>(l) else { continue }; if v.get("review_of").is_some() { revs.push(v); continue; } let gid = v["game"].as_u64().unwrap_or(0);
            match games.iter_mut().find(|g| g.0 == gid && (gid != 0 || g.1 == day)) { Some(g) => g.2.push(v), None => games.push((gid, day.clone(), vec![v])) } }
        for r in revs { let gid = r["game"].as_u64().unwrap_or(0); if let Some(g) = games.iter_mut().find(|g| g.0 == gid && (gid != 0 || g.1 == day)) { if let Some(h) = g.2.iter_mut().find(|h| h["hand"] == r["review_of"]) { h["review"] = r["review"].clone(); } } } }
    games
}
fn spot_of(h: &Value) -> Option<(Spot, Vec<Act>, Vec<bool>)> {
    let names: Vec<String> = h["names"].as_array()?.iter().map(|x| x.as_str().unwrap_or("").to_string()).collect(); let n = names.len(); if n < 2 || n > MX { return None; }
    let mut hole = [[0u8; 2]; MX]; for (i, x) in h["holes"].as_array()?.iter().enumerate().take(n) { let c = parse_cards(x.as_str()?); if c.len() != 2 { return None; } hole[i] = [c[0], c[1]]; }
    let b = parse_cards(h["board"].as_str()?); if b.len() != 5 { return None; } let mut board = [0u8; 5]; board.copy_from_slice(&b);
    let mut profs = [crate::policy::REC as u8; MX]; let bots: Vec<bool> = (0..n).map(|i| { let p = h["bots"][i].as_u64(); if let Some(p) = p { profs[i] = p as u8; } p.is_some() }).collect();
    let acts: Vec<Act> = serde_json::from_value(h["acts"].clone()).ok()?; let stacks: Vec<i32> = serde_json::from_value(h["stacks"].clone()).ok()?;
    Some((Spot { n, btn: h["btn"].as_u64()? as usize, sb: h["blinds"][0].as_i64()? as i32, bb: h["blinds"][1].as_i64()? as i32, ante: 0, drop: 0, stacks, profs, names, prize: None, pressure: 0.0, hero: 0, hole, board, acts: vec![] }, acts, bots))
}
/// What happened, in order, in words a person would say at the table.
fn timeline(sp: &Spot, acts: &[Act]) -> Vec<Value> {
    let mut g = sp.fresh(); let mut out = vec![]; let mut st = 9; let cs = |c: &[u8]| c.iter().map(|x| card_str(*x)).collect::<Vec<_>>();
    for a in acts { if g.done { break; } if g.street != st { st = g.street; let name = ["Before the flop", "Flop", "Turn", "River"][st.min(3) as usize]; out.push(json!({"street": name, "board": cs(g.shown()), "pot": g.pot()})); }
        let i = g.turn; let a = g.clean(*a); let tc = g.to_call(); let t = match a { Act::Fold => "folds".to_string(), Act::Call => if tc == 0 { "checks".into() } else { format!("calls {tc}{}", if tc >= g.stack[i] { ", all-in" } else { "" }) },
            Act::To(x) => format!("{} {x}{}", if g.cur == 0 { "bets" } else { "raises to" }, if x == g.max_to() { ", all-in" } else { "" }) };
        out.push(json!({"who": i, "text": t})); g.apply(a); }
    out
}
fn graded(h: &mut Value) -> bool { if h["review"].is_array() { return false; } let Some((sp, acts, bots)) = spot_of(h) else { return false }; h["review"] = review(sp, &acts, &bots); true }
/// The list of past games: when, who, how many hands, and who won what.
pub fn sessions() -> Value {
    let mut g = read_all(); g.sort_by(|a, b| b.2.first().map(|h| h["ts"].as_u64()).cmp(&a.2.first().map(|h| h["ts"].as_u64())));
    json!(g.iter().map(|(id, day, hs)| { let names: Vec<String> = hs.last().and_then(|h| h["names"].as_array()).map(|a| a.iter().map(|x| x.as_str().unwrap_or("").to_string()).collect()).unwrap_or_default();
        let net: Vec<i64> = (0..names.len()).map(|i| hs.iter().filter(|h| h["names"][i].as_str() == Some(names[i].as_str())).map(|h| h["won"][i].as_i64().unwrap_or(0)).sum()).collect();
        json!({"id": format!("{day}:{id}"), "day": day, "start": hs.first().map(|h| h["ts"].clone()), "end": hs.last().map(|h| h["ts"].clone()), "hands": hs.len(), "players": names.iter().enumerate().map(|(i, n)| json!({"name": n, "net": net[i], "bot": hs.last().map_or(false, |h| h["bots"][i].is_u64())})).collect::<Vec<_>>()}) }).collect::<Vec<_>>())
}
/// One past game in full: everyone's results, what each person should work on, and every hand with its graded decisions.
pub fn session(id: &str) -> Value {
    let (day, gid) = id.split_once(':').map(|(d, g)| (d.to_string(), g.parse::<u64>().unwrap_or(0))).unwrap_or_default();
    let Some((_, _, mut hs)) = read_all().into_iter().find(|g| g.0 == gid && g.1 == day) else { return json!({"error": "That game isn't saved."}) };
    let mut fresh = vec![]; for h in hs.iter_mut() { if graded(h) { fresh.push(json!({"game": gid, "review_of": h["hand"], "review": h["review"]})); } }
    if !fresh.is_empty() { use std::io::Write; if let Ok(mut f) = std::fs::OpenOptions::new().append(true).open(crate::db::dir().join("Home games").join(format!("{day}.jsonl"))) { for x in &fresh { let _ = writeln!(f, "{x}"); } } }
    let names: Vec<String> = hs.last().and_then(|h| h["names"].as_array()).map(|a| a.iter().map(|x| x.as_str().unwrap_or("").to_string()).collect()).unwrap_or_default();
    let mut people = vec![]; for (pi, name) in names.iter().enumerate() { if hs.last().map_or(false, |h| h["bots"][pi].is_u64()) { continue; }
        let (mut dec, mut right, mut lost, mut net, mut played) = (0, 0, 0.0, 0i64, 0); let mut by: Vec<(String, f64, u32)> = vec![]; let mut worst: Vec<Value> = vec![];
        for h in &hs { let Some(i) = h["names"].as_array().and_then(|a| a.iter().position(|x| x.as_str() == Some(name.as_str()))) else { continue }; played += 1; net += h["won"][i].as_i64().unwrap_or(0);
            for x in h["review"].as_array().into_iter().flatten().filter(|x| x["seat"] == i) { dec += 1; let l = x["loss"].as_f64().unwrap_or(0.0); lost += l; if x["ok"] == true { right += 1; continue; }
                let k = x["spot"].as_str().unwrap_or(x["street"].as_str().unwrap_or("")).to_string(); match by.iter_mut().find(|b| b.0 == k) { Some(b) => { b.1 += l; b.2 += 1 } None => by.push((k, l, 1)) }
                let mut y = x.clone(); y["hand"] = h["hand"].clone(); y["cards"] = h["holes"][i].clone(); worst.push(y); } }
        by.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal)); worst.sort_by(|a, b| b["loss"].as_f64().partial_cmp(&a["loss"].as_f64()).unwrap_or(std::cmp::Ordering::Equal)); worst.truncate(3);
        people.push(json!({"name": name, "hands": played, "net": net, "decisions": dec, "right": right, "lost": lost, "leaks": by.iter().take(3).map(|b| json!({"spot": b.0, "lost": b.1, "times": b.2})).collect::<Vec<_>>(), "worst": worst})); }
    let hands: Vec<Value> = hs.iter().map(|h| { let tl = spot_of(h).map(|(sp, acts, _)| timeline(&sp, &acts)).unwrap_or_default();
        json!({"hand": h["hand"], "ts": h["ts"], "names": h["names"], "btn": h["btn"], "holes": h["holes"], "board": h["board"], "shown": h["shown"], "won": h["won"], "result": h["result"], "review": h["review"], "timeline": tl}) }).collect();
    json!({"id": id, "day": day, "start": hs.first().map(|h| h["ts"].clone()), "hands": hands, "people": people, "blinds": hs.last().map(|h| h["blinds"].clone())})
}
fn today() -> String { let t = std::process::Command::new("date").arg("+%Y-%m-%d").output().ok().and_then(|o| String::from_utf8(o.stdout).ok()).unwrap_or_default(); let t = t.trim(); if t.len() == 10 { t.to_string() } else { "game".into() } }
/// Grades every decision a person made in one hand, the same way the trainer grades yours. People are read as recreational players, bots as what they are.
/// Three-handed the charts still apply: the button, small blind and big blind face what a nine-player table folded round to them faces.
fn review(mut sp: Spot, acts: &[Act], bots: &[bool]) -> Value {
    let mut out = vec![];
    for k in 0..acts.len() { sp.acts = acts[..k].to_vec(); let mut g = sp.fresh(); for a in &sp.acts { g.apply(*a); } let i = g.turn; if bots.get(i) == Some(&true) || g.done { continue; }
        sp.hero = i; let b = sp.build(); let a = b.g.clean(acts[k]); let x = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| analyse(&sp, &b, Some(a), 8000))); let Ok(x) = x else { continue };
        let did = x.opts.iter().find(|o| o.chosen).map(|o| o.label.clone()).unwrap_or_default();
        let st = ["Before the flop", "Flop", "Turn", "River"][b.g.street.min(3) as usize]; out.push(json!({"seat": i, "street": st, "spot": x.concept_label, "shown": b.g.nboard(), "did": chips(&did), "ok": x.verdict == "best" || x.verdict == "good", "verdict": x.verdict, "loss": x.loss, "headline": chips(&x.headline), "reason": chips(&crate::second::plain(&x.reason)), "rule": chips(&crate::second::plain(&x.rule))})); }
    json!(out)
}
/// The home game plays for chips, so amounts drop the dollar sign.
fn chips(s: &str) -> String { s.replace('$', "") }
fn lower(s: &str) -> String { let mut c = s.chars(); match c.next() { Some(f) => f.to_lowercase().collect::<String>() + c.as_str(), None => String::new() } }
const _: () = assert!(MX >= 9);

/// Chance to win (ties count as a share) against `opp` random hands, by dealing out the rest many times.
pub fn equity(h: Combo, board: &[u8], opp: usize, n: usize, s: u64) -> f64 {
    let mut r = Rng::new(s + 11); let dead: u64 = h.iter().chain(board.iter()).fold(0, |a, x| a | bit(*x)); let mut tot = 0.0;
    for _ in 0..n { let mut used = dead; let mut take = |r: &mut Rng| loop { let c = r.below(52) as u8; if used & bit(c) == 0 { used |= bit(c); return c; } };
        let mut b = board.to_vec(); while b.len() < 5 { b.push(take(&mut r)); } let bm = b.iter().fold(0, |a, x| a | bit(*x)); let me = eval(bm | bit(h[0]) | bit(h[1]));
        let mut ties = 1; let mut lose = false; for _ in 0..opp { let v = eval(bm | bit(take(&mut r)) | bit(take(&mut r))); if v > me { lose = true; } else if v == me { ties += 1; } }
        if !lose { tot += 1.0 / ties as f64; } }
    tot / n as f64 * 100.0
}

#[cfg(test)]
mod tests {
    use super::*;
    fn three() -> Home { Home::new(&["A".into(), "B".into(), "C".into()], 200, 1, 2) }
    fn turn(h: &Home) -> usize { h.g.as_ref().unwrap().turn }
    #[test]
    fn only_your_own_cards() {
        let mut h = three(); h.deal();
        for who in [Some(0), Some(1), Some(2), None] { let v = h.view(who); for (i, p) in v["players"].as_array().unwrap().iter().enumerate() { assert_eq!(p["cards"].is_null(), who != Some(i), "seat {i} seen by {who:?}"); } }
        let f = turn(&h); h.act(f, "fold", 0).unwrap(); while !h.over() { let t = turn(&h); h.act(t, "call", 0).unwrap(); }
        for who in [Some(0), Some(1), Some(2), None] { let v = h.view(who); let p = v["players"].as_array().unwrap(); for i in 0..3 { assert_eq!(p[i]["cards"].is_null(), i == f && who != Some(f), "showdown: seat {i} seen by {who:?}"); } }
        assert!(h.view(None)["coach"].is_null() && !h.view(Some(0))["coach"].is_null());
        let g = h.g.as_ref().unwrap(); let mut seen = std::collections::HashSet::new(); for c in g.hole[..3].iter().flatten().chain(g.board.iter()) { assert!(seen.insert(*c), "a card was dealt twice"); }
    }
    #[test]
    fn chips_add_up_and_only_the_player_to_act_can_act() {
        for k in 0..300 { let mut h = three(); for _ in 0..8 { h.deal(); let mut r = Rng::new(k * 7 + h.hand as u64);
            while !h.over() { let t = turn(&h); let o = (t + 1) % 3; assert!(h.act(o, "call", 0).is_err()); let x = r.below(10); let (kind, to) = if x < 2 { ("fold", 0) } else if x < 7 { ("call", 0) } else { ("raise", 2 + r.below(250) as i32) }; h.act(t, kind, to).unwrap(); }
            let total: i32 = h.stacks.iter().sum(); assert_eq!(total, 200 * h.buyins.iter().sum::<i32>(), "chips leaked in game {k}"); } }
    }
    #[test]
    fn side_pot_all_in() {
        let mut h = three(); h.stacks = vec![50, 200, 200]; h.btn = 0; h.deal(); // A is button and acts first three-handed
        let t = turn(&h); h.act(t, "raise", 1000).unwrap(); assert!(h.g.as_ref().unwrap().is_allin(t));
        while !h.over() { let t = turn(&h); h.act(t, "call", 0).unwrap(); }
        assert_eq!(h.stacks.iter().sum::<i32>(), 450); assert!(h.view(None)["board"].as_array().unwrap().len() == 5);
    }
    #[test]
    fn button_moves_and_busted_players_rebuy() { let mut h = three(); h.deal(); let b = h.btn; h.stacks = vec![0, 300, 300]; h.g.as_mut().unwrap().done = true; h.deal(); assert_eq!(h.btn, (b + 1) % 3); assert_eq!(h.buyins[0], 2); assert!(h.note.contains("A bought back in")); }
    #[test]
    fn bots_play_legally_and_links_stay() {
        let mut h = three(); let keys: Vec<String> = h.seats.iter().map(|s| s.key.clone()).collect(); h.add_bot("tag").unwrap(); h.add_bot("maniac").unwrap(); assert_eq!(h.seats.len(), 5); assert!(h.seats.iter().take(3).map(|s| s.key.clone()).eq(keys.iter().cloned()));
        let mut r = Rng::new(3); for _ in 0..400 { h.deal(); let mut k = 0; while !h.over() { k += 1; assert!(k < 200); if h.bot_turn().is_some() { h.bot_move(&mut r); } else { let t = turn(&h); h.act(t, if r.below(3) == 0 { "fold" } else { "call" }, 0).unwrap(); } } assert_eq!(h.stacks.iter().sum::<i32>(), 200 * h.buyins.iter().sum::<i32>()); }
        h.remove_bot("Vince (bot)").unwrap(); assert_eq!(h.seats.len(), 4); h.deal(); assert!(h.btn < 4);
    }
    #[test]
    fn every_hand_is_reviewed() {
        let mut h = three(); h.deal(); while !h.over() { let t = turn(&h); h.act(t, "call", 0).unwrap(); } assert_eq!(h.recs.len(), 1);
        let r = &h.recs[0]; let g = h.g.as_ref().unwrap(); let mut sp = Spot { n: 3, btn: h.btn, sb: 1, bb: 2, ante: 0, drop: 0, stacks: vec![200; 3], profs: [crate::policy::REC as u8; MX], names: vec!["A".into(), "B".into(), "C".into()], prize: None, pressure: 0.0, hero: 0, hole: g.hole, board: g.board, acts: vec![] };
        sp.acts = vec![]; let v = review(sp, &h.log, &[false, false, false]); let a = v.as_array().unwrap(); assert_eq!(a.len(), h.log.len(), "one review per decision"); assert!(a.iter().all(|x| !x["headline"].as_str().unwrap().is_empty())); assert_eq!(r["acts"].as_array().unwrap().len(), h.log.len());
    }
    #[test]
    fn past_games_read_back() {
        let mut h = three(); h.deal(); while !h.over() { let t = turn(&h); h.act(t, "call", 0).unwrap(); } let r = h.recs[0].clone();
        let (sp, acts, bots) = spot_of(&r).expect("a saved hand rebuilds"); assert_eq!(acts.len(), h.log.len()); assert!(!bots.iter().any(|b| *b));
        let tl = timeline(&sp, &acts); assert_eq!(tl.iter().filter(|x| x.get("who").is_some()).count(), acts.len()); assert_eq!(tl[0]["street"], "Before the flop");
        let mut r2 = r.clone(); assert!(graded(&mut r2) && r2["review"].as_array().unwrap().len() == acts.len());
    }
    #[test]
    fn equity_is_sane() { let aa = [parse_card("As").unwrap(), parse_card("Ah").unwrap()]; let e = equity(aa, &[], 1, 20000, 1); assert!((e - 85.2).abs() < 1.5, "AA vs one random hand {e}"); let e2 = equity(aa, &[], 2, 20000, 2); assert!((e2 - 73.5).abs() < 1.5, "AA vs two {e2}"); }
}
