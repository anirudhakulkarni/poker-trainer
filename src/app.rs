use crate::{cards::*, db::*, game::*, hh, icm, policy::*, ranges, sim::*, solver, spot::*};
use rayon::prelude::*;
use serde_json::{json, Value};

/// The regulars. A name always means the same person with the same way of playing, at every table and in every drill, so you can learn them like real players.
pub const CAST: [(&str, usize); 34] = [("Ray", REC), ("Linda", REC), ("Sofia", REC), ("Walt", REC), ("Earl", REC), ("Ruth", REC), ("Carl", REC), ("Mei", REC), ("Andre", REC), ("Yuki", REC), ("Dee", STATION), ("Tess", STATION), ("Joanne", STATION), ("Hank", STATION), ("Kim", STATION), ("Grace", FIT), ("Victor", FIT), ("Marcus", FIT), ("Priya", FIT), ("Omar", NIT), ("Nina", NIT), ("Luis", NIT), ("Tommy", TAG), ("Ben", TAG), ("Iris", TAG), ("Jonah", TAG), ("Rosa", LAG), ("Felix", LAG), ("Vince", MANIAC), ("Lola", MANIAC), ("Elena", PRO), ("Theo", PRO), ("Pearl", NIT), ("Gus", STATION)];
/// Someone who isn't at the table yet, picked to suit the kind of table.
/// The regulars stay from session to session, but the table must stay what it says it is. Any type with more seats than its share
/// (rounded, plus one seat of slack) gives a seat to the type the table is shortest of. Types the table never has always give way.
fn balance(table: &str, who: &mut Vec<(String, usize)>, r: &mut Rng) {
    let w = mixw(table); let tot: f32 = w.iter().map(|x| x.1).sum(); let seats = who.len() as f32; let want = |p: usize| w.iter().find(|x| x.0 == p).map_or(0.0, |x| x.1 / tot * seats);
    for _ in 0..8 { let n = |p: usize| who.iter().filter(|x| x.1 == p).count() as f32;
        let over = who.iter().map(|x| x.1).filter(|p| n(*p) > want(*p).round() + if want(*p) > 0.0 { 1.0 } else { 0.0 }).max_by(|a, b| (n(*a) - want(*a)).partial_cmp(&(n(*b) - want(*b))).unwrap_or(std::cmp::Ordering::Equal)); let Some(over) = over else { break };
        let under = w.iter().map(|x| x.0).max_by(|a, b| (want(*a) - n(*a)).partial_cmp(&(want(*b) - n(*b))).unwrap_or(std::cmp::Ordering::Equal)).unwrap_or(REC);
        let taken: Vec<String> = who.iter().map(|x| x.0.clone()).collect(); let pick: Vec<&(&str, usize)> = CAST.iter().filter(|x| x.1 == under && !taken.iter().any(|t| t == x.0)).collect(); if pick.is_empty() { break; }
        let out: Vec<usize> = (0..who.len()).filter(|i| who[*i].1 == over).collect(); let k = out[r.below(out.len())]; let x = pick[r.below(pick.len())]; who[k] = (x.0.into(), x.1); }
    // the easy and typical tables promise callers, so one seat is always a calling station: it comes from the type furthest above its share
    if want(STATION) >= 0.5 && !who.iter().any(|x| x.1 == STATION) { let n = |p: usize| who.iter().filter(|x| x.1 == p).count() as f32; let gap = |i: usize| n(who[i].1) - want(who[i].1);
        if let Some(k) = (0..who.len()).max_by(|a, b| gap(*a).partial_cmp(&gap(*b)).unwrap_or(std::cmp::Ordering::Equal)) { let c: Vec<&(&str, usize)> = CAST.iter().filter(|x| x.1 == STATION).collect(); let x = c[r.below(c.len())]; who[k] = (x.0.into(), x.1); } }
}
fn newcomer(table: &str, taken: &[String], r: &mut Rng) -> (String, usize) {
    for _ in 0..60 { let p = mix(table, r); let c: Vec<&(&str, usize)> = CAST.iter().filter(|x| x.1 == p && !taken.iter().any(|t| t == x.0)).collect(); if !c.is_empty() { let x = c[r.below(c.len())]; return (x.0.into(), x.1); } }
    let c: Vec<&(&str, usize)> = CAST.iter().filter(|x| !taken.iter().any(|t| t == x.0)).collect(); let x = c[r.below(c.len())]; (x.0.into(), x.1)
}
/// Older saved hands used names at random. In drills, give each player the name of a regular who really plays that way.
pub fn recast(s: &mut Spot) {
    let who = |n: &str| CAST.iter().find(|x| x.0 == n).map(|x| x.1); let mut used: Vec<String> = (0..s.n).filter(|i| *i != s.hero && who(&s.names[*i]) == Some(s.profs[*i] as usize)).map(|i| s.names[i].clone()).collect();
    for i in 0..s.n { if i == s.hero || who(&s.names[i]) == Some(s.profs[i] as usize) { continue; } if let Some(x) = CAST.iter().find(|x| x.1 == s.profs[i] as usize && !used.iter().any(|u| u == x.0)) { s.names[i] = x.0.into(); used.push(x.0.into()); } }
}
pub struct Seat { name: String, prof: usize, stack: i32, hero: bool }
pub struct Play { tourney: bool, table: String, seats: Vec<Seat>, btn: usize, hand: usize, spot: Spot, b: Built, lost: f32, grades: Vec<Grade>, net: f32, given: f32, played: usize, over: Option<Value>, acted: bool, finished: bool, tour: i64, note: String, added: i32, came: String, sent: Option<(i64, String, Value)>, focus: f32, jump: Option<String> }
pub struct App { pub db: Db, pub play: Option<Play>, pub cur: Option<(Spot, i64, String)>, pub last: Option<Spot>, pub grade: Value, pub q: Value, pub rng: Rng, pub act: Option<Act>, pub again: Vec<(i64, i64)>, pub seen_cards: Vec<i64>, pub turns: i64, pub last_h: Option<usize>, pub calc_again: Option<String>, pub parked: Option<Play> }

/// Who sits at each table, as shares of the seats.
fn mixw(table: &str) -> &'static [(usize, f32)] { match table { "tough" => &[(REC, 0.22), (FIT, 0.10), (TAG, 0.28), (PRO, 0.18), (LAG, 0.14), (NIT, 0.04), (STATION, 0.04)], "mixed" => &[(REC, 0.36), (STATION, 0.12), (FIT, 0.12), (NIT, 0.10), (TAG, 0.14), (LAG, 0.09), (MANIAC, 0.07)], _ => &[(REC, 0.46), (STATION, 0.20), (FIT, 0.13), (NIT, 0.10), (TAG, 0.07), (MANIAC, 0.04)] } }
pub fn mix(table: &str, r: &mut Rng) -> usize {
    let w = mixw(table); let t: f32 = w.iter().map(|x| x.1).sum(); let mut x = r.f() * t; for (p, q) in w { if x < *q { return *p; } x -= q; } w[0].0
}
fn stakes(s: &Value) -> (i32, i32, i32) { match s["stakes"].as_str().unwrap_or("1/3") { "2/5" => (2, 5, 8), "1/2" => (1, 2, 7), "5/10" => (5, 10, 10), _ => (1, 3, 7) } }
fn dealt(n: usize, r: &mut Rng) -> ([[u8; 2]; MX], [u8; 5]) { let mut g = G::new(n, 0, 1, 2, 0, 0, &vec![100; n]); crate::calib::deal(&mut g, r); (g.hole, g.board) }

/// A hand so far outside the chart that folding needs no thought.
pub fn clear_fold(g: &G, me: usize) -> bool {
    let h = tb().h169[tb().idx[g.hole[me][0] as usize][g.hole[me][1] as usize] as usize] as usize;
    g.to_call() > 0 && pre_rank()[h] > 0.30 && chart_for(g, me, 0.5).map(|c| { let nb = [h.wrapping_sub(1), h + 1, h.wrapping_sub(13), h + 13]; c.raise[h] + c.call[h] < 0.01 && nb.iter().all(|x| *x >= 169 || c.raise[*x] + c.call[*x] < 0.01) }).unwrap_or(false)
}
/// What the table looks like. Opponent cards only appear once the hand is over.
pub fn view(s: &Spot, g: &G, reveal: bool, end: Option<&[i32]>) -> Value {
    let me = s.hero; let cash = s.prize.is_none(); let hero_turn = !g.done && g.turn == me && !g.is_folded(me);
    let seats: Vec<Value> = (0..g.n).map(|i| json!({"name": s.names[i], "hero": i == me, "stack": end.map(|e| e[i]).unwrap_or(g.stack[i]), "bet": g.bet[i], "folded": g.is_folded(i), "allin": g.is_allin(i), "pos": POS[g.pos(i)], "btn": i == g.btn, "turn": !g.done && g.turn == i,
        "type": if i == me { Value::Null } else if reveal { json!({"id": PROFS[s.profs[i] as usize].id, "name": PROFS[s.profs[i] as usize].name, "blurb": PROFS[s.profs[i] as usize].blurb, "beat": PROFS[s.profs[i] as usize].beat}) } else { Value::Null },
        "cards": if i == me || (g.done && !g.is_folded(i) && g.live() > 1) { json!([card_str(g.hole[i][0]), card_str(g.hole[i][1])]) } else { Value::Null }, "won": end.map(|e| e[i] - g.stack[i]).unwrap_or(0), "profit": end.map(|e| e[i] - s.stacks[i]).unwrap_or(0)})).collect();
    // at a showdown, what everyone made and the five cards that made it
    let mut seats = seats; if g.done && g.live() > 1 && g.street == 3 { for i in 0..g.n { if g.is_folded(i) && i != me { continue; } let h = g.hole[i]; let b = g.shown(); let n = crate::rules::dealer_name(h, b); let shared = eval(b.iter().fold(0, |a, c| a | bit(*c))) == eval(b.iter().chain(h.iter()).fold(0, |a, c| a | bit(*c)));
        seats[i]["made"] = json!(n); seats[i]["shared"] = json!(shared); seats[i]["rank"] = json!(eval(b.iter().chain(h.iter()).fold(0, |a, c| a | bit(*c)))); seats[i]["five"] = json!(best_five(h, b).iter().map(|c| card_str(*c)).collect::<Vec<_>>()); } }
    let mut v = json!({"seats": seats, "board": g.shown().iter().map(|c| card_str(*c)).collect::<Vec<_>>(), "pot": g.pot(), "street": g.street, "bb": g.bb, "sb": g.sb, "ante": s.ante, "cash": cash, "done": g.done, "heroTurn": hero_turn, "hero": me});
    if g.street > 0 { let nm = { let d = describe(g.hole[me], g.shown()).label; let r = crate::rules::real_name(g.hole[me], g.shown()); let r = r.split(". It").next().unwrap_or("").replace(", one of them on the board", "").replace(", both on the board", ""); if d.ends_with("-high") && !d.contains('(') { r } else if r.starts_with("two pair") && !d.starts_with("two pair") { format!("{d} ({r})") } else if let Some(k) = d.find("-high)") { let q = d[..k].rfind(" (").unwrap_or(k); d[..q].to_string() } else { d } }; v["hand"] = json!(nm); } else { v["hand"] = json!(describe(g.hole[me], &[]).label); }
    if hero_turn {
        let c = candidates(g); v["toCall"] = json!(g.to_call()); v["mine"] = json!(g.pot_for_me()); if g.street > 0 && g.to_call() > 0 && g.cur_aggr >= 0 && crate::rules::premium(g, &s.profs).is_none() { let (n, list, _) = crate::rules::signs(g, &s.profs); v["quiz"] = json!({"signs": n, "list": list, "means": crate::rules::tier_words(g, n), "price": (g.to_call() as f32 / (g.pot_for_me() + g.to_call()).max(1) as f32 * 100.0).round(), "who": s.names[g.cur_aggr as usize]}); } v["need"] = json!(g.to_call() as f32 / (g.pot_for_me() + g.to_call()).max(1) as f32); v["min"] = json!(g.min_to().min(g.max_to())); v["max"] = json!(g.max_to()); v["eff"] = json!(g.eff_to()); v["canRaise"] = json!(g.can_raise()); v["cur"] = json!(g.cur);
        v["opts"] = json!(c.iter().map(|a| json!({"kind": kind(*a, g.to_call()), "to": if let Act::To(x) = a { *x } else { 0 }, "label": label(g, *a, cash)})).collect::<Vec<_>>());
    }
    v
}
fn act_text(g: &G, a: Act, s: &Spot) -> String { let a = g.clean(a); let l = label(g, a, s.prize.is_none()); match a { Act::Fold => "folds".into(), Act::Call => if g.to_call() == 0 { "checks".into() } else if g.street == 0 && g.raises == 0 { "limps".into() } else { l.replace("Call", "calls") }, _ => l.replace("Bet", "bets").replace("Raise to", "raises to").replace("All-in", "is all-in,") } }
/// Action so far, in words, grouped by street.
pub fn story(s: &Spot) -> Vec<Value> {
    let mut g = s.fresh(); let mut out: Vec<(u8, Vec<Value>)> = vec![(0, vec![])];
    for a in &s.acts { let st = g.street; if out.last().unwrap().0 != st { out.push((st, vec![])); } let i = g.turn; let t = act_text(&g, *a, s); if !(t == "folds" && st == 0 && i != s.hero) { out.last_mut().unwrap().1.push(json!({"who": if i == s.hero { "You" } else { &s.names[i] }, "pos": POS[g.pos(i)], "t": t, "hero": i == s.hero})); } g.apply(*a); }
    if out.last().unwrap().0 != g.street && !g.done { out.push((g.street, vec![])); }
    out.into_iter().map(|(st, v)| { let name = ["Preflop", "Flop", "Turn", "River"][st as usize]; let cards: Vec<String> = match st { 0 => vec![], 1 => s.board[..3].iter().map(|c| card_str(*c)).collect(), 2 => vec![card_str(s.board[3])], _ => vec![card_str(s.board[4])] }; json!({"street": name, "acts": v, "cards": cards}) }).collect()
}
/// Removes the clickable-number markers from explanation text.
pub fn plain(s: &str) -> String { let mut o = String::new(); let mut skip = false; for c in s.chars() { match c { '‹' => skip = true, '|' if skip => skip = false, '›' => {} _ if skip => {} c => o.push(c) } } o }
fn parse_act(v: &Value) -> Act { match v["kind"].as_str().unwrap_or("") { "fold" => Act::Fold, "raise" => Act::To(v["to"].as_i64().unwrap_or(0) as i32), _ => Act::Call } }

/// Deal hands until one reaches a decision worth studying.
pub fn gen_spot(concept_want: Option<&str>, level: i64, want_kind: Option<&str>, st: &Value, table: &str, eq_only: bool, seed: u64) -> Option<Spot> {
    let (sb, bb, drop) = stakes(st); let deep = st["stack"].as_i64().unwrap_or(100) as i32;
    (0..24_000u64).into_par_iter().find_map_any(|k| {
        let mut r = Rng::new(seed ^ k.wrapping_mul(0x9E37)); let n = 9; let hero = r.below(n); let (hole, board) = dealt(n, &mut r);
        let mut profs = [0u8; MX]; let mut names: Vec<String> = vec![]; for i in 0..n { if i == hero { profs[i] = SOLID as u8; names.push("You".into()); } else { let (nm, p) = newcomer(table, &names, &mut r); profs[i] = p as u8; names.push(nm); } }
        let stacks: Vec<i32> = (0..n).map(|i| if i == hero { deep * bb } else { ((deep as f32 * (0.45 + 1.1 * r.f())) as i32) * bb }).collect();
        let mut s = Spot { n, btn: r.below(n), sb, bb, ante: 0, drop, stacks, profs, names, prize: None, pressure: 0.0, hero, hole, board, acts: vec![] };
        let mut g = s.fresh();
        while !g.done && !g.is_folded(hero) {
            if g.turn == hero {
                let c = concept(&g); let hit = match concept_want { Some(w) => w == c, None => g.street > 0 || (c != "open" && c != "limpers" && r.f() < 0.25) };
                if hit && eq_only { if g.street > 0 && g.live() <= 3 && r.f() < 0.5 { return Some(s); } }
                else if hit {
                    let b = s.build(); let cs = candidates(&g); let x = rollout(&g, &b.rg, &s.profs, &None, 0.0, &cs, 1920, r.next()); let tc = g.to_call(); let bk = kind(cs[x.best], tc);
                    let other = (0..cs.len()).filter(|i| kind(cs[*i], tc) != bk).map(|i| x.evs[i].ev).fold(f32::MIN, f32::max); let gap = x.evs[x.best].ev - other; let p = g.pot() as f32 / bb as f32;
                    let (lo, hi) = match level { 1 => ((0.10 * p).max(1.2), 0.9 * p), 2 => ((0.05 * p).max(0.7), 0.6 * p), _ => ((0.025 * p).max(0.35), 0.22 * p) }; let pre = if g.street == 0 { 0.35 } else { 1.0 };
                    // before the flop, only use spots where the chart and the simulation give the same answer
                    if g.street == 0 && g.raises <= 1 { if let Some(ch) = chart_for(&g, hero, ctx(&g, &s.profs, 0.0).resp).map(|c| crate::spot::over_limp(&g, c).unwrap_or_else(|| c.clone())) { let t = tb(); let h = t.h169[t.idx[g.hole[hero][0] as usize][g.hole[hero][1] as usize] as usize] as usize; let f = match bk { "fold" => 1.0 - ch.raise[h] - ch.call[h], "raise" => ch.raise[h], _ => ch.call[h] }; if f < 0.9 { let a = bot_act(&g, &s.profs, 0.0, &mut r); s.acts.push(a); g.apply(a); continue; } } }
                    if !close_to_fold(&g, &None, &x.evs, x.eq) && gap >= lo * pre && gap <= hi.max(lo * 3.0) && want_kind.map(|w| w == bk || (k > 12_000)).unwrap_or(true) && x.evs.iter().all(|e| e.d_se < gap.max(0.5)) { return Some(s); }
                }
            }
            let a = bot_act(&g, &s.profs, 0.0, &mut r); s.acts.push(a); g.apply(a);
        }
        None
    })
}

const LV: [(i32, i32, i32); 11] = [(50, 100, 0), (75, 150, 150), (100, 200, 200), (150, 300, 300), (200, 400, 400), (300, 600, 600), (400, 800, 800), (600, 1200, 1200), (1000, 2000, 2000), (1500, 3000, 3000), (2500, 5000, 5000)];
impl Play {
    /// Which moment of which hand this is. It moves on with every action anyone takes.
    fn seq(&self) -> i64 { self.hand as i64 * 1000 + self.spot.acts.len() as i64 }
    fn new(tourney: bool, table: &str, st: &Value, lineup: Vec<String>, r: &mut Rng) -> Play {
        let mut who: Vec<(String, usize)> = lineup.iter().filter_map(|n| CAST.iter().find(|x| x.0 == n).map(|x| (x.0.to_string(), x.1))).take(8).collect(); for _ in 0..2 { if who.len() == 8 && r.f() < 0.35 { let k = r.below(8); who.remove(k); } }
        while who.len() < 8 { let t: Vec<String> = who.iter().map(|x| x.0.clone()).collect(); let x = newcomer(table, &t, r); let k = r.below(who.len() + 1); who.insert(k, x); }
        if !tourney { balance(table, &mut who, r); }
        let bb = stakes(st).1; let deep = st["stack"].as_i64().unwrap_or(100) as i32;
        let seats: Vec<Seat> = (0..9).map(|i| Seat { name: if i == 0 { "You".into() } else { who[i - 1].0.clone() }, prof: if i == 0 { SOLID } else { who[i - 1].1 }, stack: if tourney { 4000 } else if i == 0 { deep * bb } else { ((deep as f32 * (0.45 + 1.1 * r.f())) as i32) * bb }, hero: i == 0 }).collect();
        let s = Spot { n: 2, btn: 0, sb: 1, bb: 2, ante: 0, drop: 0, stacks: vec![10, 10], profs: [0; MX], names: vec!["You".into(), "".into()], prize: None, pressure: 0.0, hero: 0, hole: [[0, 1]; MX], board: [4, 5, 6, 7, 8], acts: vec![] }; let b = s.build();
        Play { tourney, table: table.into(), seats, btn: r.below(9), hand: 0, spot: s, b, lost: 0.0, grades: vec![], net: 0.0, given: 0.0, played: 0, over: None, acted: false, finished: true, tour: now(), note: String::new(), added: 0, came: String::new(), sent: None, focus: 0.0, jump: None }
    }
    pub fn is_tourney(&self) -> bool { self.tourney }
    pub fn mid_hand(&self) -> bool { !self.finished && self.over.is_none() }
    /// Back to ordinary hands.
    pub fn relax(&mut self) { self.focus = 0.0; }
    fn mode(&self) -> &'static str { if self.tourney { "tourney" } else if self.jump.is_some() { "focus" } else { "cash" } }
    /// A set spot in the middle of a hand. The seats, stacks and running total at the table stay as they are; the action so far is replayed quickly.
    fn jump_in(&mut self, concept: &str, s: Spot, reveal: bool) -> (Value, Vec<Value>) {
        self.hand += 1; self.lost = 0.0; self.grades.clear(); self.acted = false; self.finished = false; self.jump = Some(concept.into()); self.note.clear(); self.came.clear();
        let acts = s.acts.clone(); self.spot = s; self.spot.acts = vec![]; self.b = self.spot.build(); let v0 = view(&self.spot, &self.b.g, reveal, None); let mut fr = vec![];
        for a in acts { let g = self.b.g; let t = act_text(&g, a, &self.spot); self.step(a); let mut v = view(&self.spot, &self.b.g, reveal, None); v["heroTurn"] = json!(false); fr.push(json!({"seat": g.turn, "text": t, "view": v, "newStreet": self.b.g.street != g.street, "quick": true})); }
        (v0, fr)
    }
    fn deal(&mut self, st: &Value, r: &mut Rng) {
        let (mut sb, mut bb, mut drop) = stakes(st); let mut ante = 0; let deep = st["stack"].as_i64().unwrap_or(100) as i32;
        self.hand += 1; self.lost = 0.0; self.grades.clear(); self.acted = false; self.finished = false; self.jump = None;
        if self.tourney { let l = LV[((self.hand - 1) / 10).min(10)]; sb = l.0; bb = l.1; ante = l.2; drop = 0; }
        else { let mut leave: Vec<String> = vec![]; for s in self.seats.iter_mut() { if s.hero { let want = deep * bb; let auto = st["topup"] != false; if self.hand == 0 { s.stack = s.stack.max(want); } else if s.stack < bb { self.note = format!("You were out of chips, so you bought in again for ${want}."); s.stack = want; } else if s.stack < want && auto { self.added += want - s.stack; self.note = format!("You added ${} to get back to ${want}.", self.added); s.stack = want; } else if s.stack > 3 * want && auto { self.note = format!("You had ${}, so you put ${} away and kept ${want} on the table.", s.stack, s.stack - want); s.stack = want; } } else if s.stack < 30 * bb { s.stack = deep * bb; if r.f() < 0.15 { leave.push(s.name.clone()); } } else if s.stack > 3 * deep * bb { s.stack = 2 * deep * bb; } } for l in leave { let t: Vec<String> = self.seats.iter().map(|s| s.name.clone()).collect(); let (n, p) = newcomer(&self.table, &t, r); if let Some(s) = self.seats.iter_mut().find(|s| s.name == l) { self.came = format!("{l} left and {n} sat down."); s.name = n; s.prof = p; } } }
        let n = self.seats.len(); self.btn = (self.btn + 1) % n; let (hole, board) = dealt(n, r); let mut profs = [0u8; MX]; for i in 0..n { profs[i] = self.seats[i].prof as u8; }
        let names: Vec<String> = self.seats.iter().map(|s| s.name.clone()).collect();
        self.spot = Spot { n, btn: self.btn, sb, bb, ante, drop, stacks: self.seats.iter().map(|s| s.stack).collect(), profs, names, prize: if self.tourney { Some(Prize { pay: if n >= 3 { vec![0.5, 0.3, 0.2] } else { vec![0.625, 0.375] }, pool: if n >= 3 { 900.0 } else { 720.0 }, others: vec![] }) } else { None },
            pressure: if self.tourney { match n { 4 => 0.8, 5 => 0.4, 3 => 0.35, 6 => 0.25, 2 => 0.0, _ => 0.12 } } else { 0.0 }, hero: self.seats.iter().position(|s| s.hero).unwrap(), hole, board, acts: vec![] };
        self.b = self.spot.build();
    }
    fn step(&mut self, a: Act) { let g = &self.b.g; let a = g.clean(a); let st = g.street; let (g0, pr) = (*g, self.spot.profs); self.b.rg.observe(&g0, &pr, self.spot.pressure, a); self.b.g.apply(a); self.spot.acts.push(a);
        if self.b.g.street != st { self.b.start_g = self.b.g; self.b.start_rg = self.b.rg.clone(); self.b.street_acts.clear(); } else { self.b.street_acts.push(a); } }
    fn run(&mut self, r: &mut Rng, frames: &mut Vec<Value>, reveal: bool, show: bool) {
        while !self.b.g.done && (self.b.g.turn != self.spot.hero || self.b.g.is_folded(self.spot.hero)) {
            let g = self.b.g; let a = bot_act(&g, &self.spot.profs, self.spot.pressure, r); let t = act_text(&g, a, &self.spot); self.step(a);
            if show { let mut v = view(&self.spot, &self.b.g, reveal, None); v["heroTurn"] = json!(false); frames.push(json!({"seat": g.turn, "text": t, "view": v, "newStreet": self.b.g.street != g.street})); }
        }
    }
}
impl App {
    fn st(&self) -> Value { self.db.settings() }
    /// Live mode: no pot counter, no labels, feedback after the hand. "auto" turns it on once the first belt is passed.
    pub fn live_on(&self) -> bool { match &self.st()["live"] { Value::Bool(b) => *b, _ => self.db.get("belt1_done") == Some(json!(true)) } }
    /// Set spots and tournaments keep the normal view.
    fn live(&self, p: &Play) -> bool { !p.tourney && p.jump.is_none() && self.live_on() }
    pub fn play_start(&mut self, v: &Value) -> Value { let st = self.st(); let t = v["table"].as_str().unwrap_or("soft").to_string(); let tourney = v["mode"] == "tourney"; let line: Vec<String> = if tourney { vec![] } else { self.db.get(&format!("lineup:{t}")).and_then(|x| serde_json::from_value(x).ok()).unwrap_or_default() }; self.play = Some(Play::new(tourney, &t, &st, line, &mut self.rng)); if v["focus"] == true && !tourney { self.play_next_with(Some(0.5)) } else { self.play_next() } }
    /// Sits down without dealing. A tournament in progress is kept for later.
    pub fn sit(&mut self, t: &str) { if self.play.as_ref().map_or(false, |p| p.tourney && p.over.is_none()) { self.parked = self.play.take(); } let st = self.st(); let line: Vec<String> = self.db.get(&format!("lineup:{t}")).and_then(|x| serde_json::from_value(x).ok()).unwrap_or_default(); self.play = Some(Play::new(false, t, &st, line, &mut self.rng)); }
    /// The next hand, setting how often a hand jumps straight to a decision in his costliest spots.
    pub fn play_next_with(&mut self, focus: Option<f32>) -> Value { if let (Some(f), Some(p)) = (focus, self.play.as_mut()) { p.focus = f; } self.play_next() }
    /// Adds what everyone did in this hand to what you've seen of them. Only public actions and shown cards count.
    fn watch_people(&self, s: &Spot, g: &G, e: &[i32]) {
        let mut x = s.fresh(); let n = s.n; let (mut v, mut p, mut l, mut ag, mut ca, mut fa, mut fo) = ([0; MX], [0; MX], [0; MX], [0; MX], [0; MX], [0; MX], [0; MX]);
        for a in &s.acts { let i = x.turn; let a = x.clean(*a); let tc = x.to_call(); let up = matches!(a, Act::To(_)); let call = a == Act::Call && tc > 0; if x.street == 0 { if up || call { v[i] = 1; } if up { p[i] = 1; } if call && x.raises == 0 { l[i] = 1; } } else { if up { ag[i] += 1; } if call { ca[i] += 1; } if tc > 0 { fa[i] += 1; if a == Act::Fold { fo[i] += 1; } } } x.apply(a); }
        let show = g.live() > 1 && g.street == 3; let tx = self.db.0.unchecked_transaction();
        for i in 0..n { if i == s.hero { continue; } let sd = (show && !g.is_folded(i)) as i32; let won = (sd == 1 && e[i] > s.stacks[i]) as i32; let _ = self.db.0.execute("INSERT INTO people(name,hands,vpip,pfr,limp,agg,call,faced,folded,sd,won,last) VALUES(?1,1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11) ON CONFLICT(name) DO UPDATE SET hands=hands+1,vpip=vpip+?2,pfr=pfr+?3,limp=limp+?4,agg=agg+?5,call=call+?6,faced=faced+?7,folded=folded+?8,sd=sd+?9,won=won+?10,last=?11", rusqlite::params![s.names[i], v[i], p[i], l[i], ag[i], ca[i], fa[i], fo[i], sd, won, now()]); }
        if let Ok(t) = tx { let _ = t.commit(); }
    }
    /// The regulars, with everything you've seen them do. Their type is only included once you've named it or asked to see labels.
    pub fn people(&self) -> Value {
        let live = self.live_on(); let reveal = !live && self.st()["reveal"].as_bool().unwrap_or(true); let rows: std::collections::HashMap<String, (Vec<i64>, String)> = { let mut q = self.db.0.prepare("SELECT name,hands,vpip,pfr,limp,agg,call,faced,folded,sd,won,last,guess FROM people").unwrap(); let r = q.query_map([], |r| Ok((r.get::<_, String>(0)?, ((1..12).map(|i| r.get::<_, i64>(i).unwrap_or(0)).collect(), r.get::<_, String>(12).unwrap_or_default())))).unwrap().filter_map(|x| x.ok()).collect(); r };
        let mut l: Vec<Value> = CAST.iter().map(|(n, p)| { let (c, g) = rows.get(*n).cloned().unwrap_or((vec![0; 11], String::new())); let pr = &PROFS[*p]; let known = reveal || !g.is_empty(); json!({"name": n, "hands": c[0], "vpip": c[1], "pfr": c[2], "limp": c[3], "agg": c[4], "call": c[5], "faced": c[6], "folded": c[7], "sd": c[8], "won": c[9], "guess": g, "right": !g.is_empty() && g == pr.id, "type": if known { json!({"id": pr.id, "name": pr.name, "blurb": pr.blurb, "beat": pr.beat}) } else { Value::Null }}) }).collect();
        l.sort_by_key(|x| -x["hands"].as_i64().unwrap_or(0)); json!({"people": l, "reveal": reveal, "live": live, "types": PROFS[1..].iter().map(|p| json!({"id": p.id, "name": p.name})).collect::<Vec<_>>()})
    }
    pub fn guess(&mut self, v: &Value) -> Value {
        let n = v["name"].as_str().unwrap_or(""); let Some(p) = CAST.iter().find(|x| x.0 == n) else { return json!({"error": "That player isn't one of the regulars."}) }; let g = v["type"].as_str().unwrap_or(""); if !PROFS[1..].iter().any(|x| x.id == g) { return json!({"error": "Pick one of the types."}); }
        let _ = self.db.0.execute("INSERT INTO people(name,guess) VALUES(?1,?2) ON CONFLICT(name) DO UPDATE SET guess=?2", rusqlite::params![n, g]); let pr = &PROFS[p.1]; self.db.drill("read", pr.id, g == pr.id, 0.0, 0); json!({"right": g == pr.id, "type": {"id": pr.id, "name": pr.name, "blurb": pr.blurb, "beat": pr.beat}})
    }
    pub fn play_next(&mut self) -> Value {
        let st = self.st(); let reveal = st["reveal"].as_bool().unwrap_or(true); let fast = st["fast"].as_bool().unwrap_or(true);
        let Some(mut p) = self.play.take() else { return json!({"none": true}) };
        if p.over.is_some() { let o = json!({"over": p.over}); self.play = Some(p); return o; }
        if !p.finished { let o = self.pstate(&p, vec![], 0, None); self.play = Some(p); return o; }
        let mut skipped = 0; self.turns += 1;
        if p.focus > 0.0 && !p.tourney && self.rng.f() < p.focus {
            let m = crate::learn::mastery(&self.db); let w = crate::learn::weights(&m, &crate::learn::pots(&self.db)); let x = self.rng.f();
            if let Some(c) = crate::learn::pick(&w, x) { let lv = crate::learn::difficulty(&m, &c); let ks: &[&str] = match c.as_str() { "cbet" | "cbet_multi" | "stab" | "barrel" | "river_bet" => &["check", "raise"], _ => &["fold", "fold", "call"] }; let k = ks[self.rng.below(ks.len())]; let sd = self.rng.next();
                if let Some(s) = gen_spot(Some(&c), lv, Some(k), &st, &p.table, false, sd).or_else(|| gen_spot(Some(&c), 3, None, &st, &p.table, false, sd + 1)) { let (s0, fr) = p.jump_in(&c, s, reveal); let mut o = self.pstate(&p, fr, 0, None); o["start"] = s0; self.play = Some(p); return o; } }
        }
        loop {
            p.deal(&st, &mut self.rng); let reveal = reveal && !self.live(&p); let mut fr = vec![]; let s0 = view(&p.spot, &p.b.g, reveal, None); p.run(&mut self.rng, &mut fr, reveal, true);
            let g = &p.b.g; let me = p.spot.hero;
            if fast && !g.done && !p.tourney && skipped < 40 { // obvious folds are dealt and folded for you so each minute holds more real decisions
                let junk = clear_fold(g, me);
                if junk { p.step(Act::Fold); p.run(&mut self.rng, &mut vec![], reveal, false); self.finish(&mut p); skipped += 1; continue; }
            }
            if g.done { let res = self.finish(&mut p); if fast && skipped < 40 && !p.tourney { skipped += 1; continue; } let mut o = self.pstate(&p, fr, skipped, None); o["start"] = s0; o["result"] = res; self.play = Some(p); return o; }
            let mut o = self.pstate(&p, fr, skipped, None); o["start"] = s0; self.play = Some(p); return o;
        }
    }
    fn pstate(&self, p: &Play, frames: Vec<Value>, skipped: usize, grade: Option<&Grade>) -> Value {
        let live = self.live(p); let reveal = !live && self.st()["reveal"].as_bool().unwrap_or(true); let end = if p.b.g.done { Some(p.b.g.settle()) } else { None };
        let mut vw = view(&p.spot, &p.b.g, reveal, end.as_ref().map(|e| &e[..p.spot.n])); { let mut q = self.db.0.prepare_cached("SELECT hands,vpip,pfr,agg,call,faced,folded,guess FROM people WHERE name=?").unwrap(); if let Some(a) = vw["seats"].as_array_mut() { for x in a.iter_mut() { let n = x["name"].as_str().unwrap_or("").to_string(); if let Ok((c, g)) = q.query_row([&n], |r| Ok(((0..7).map(|i| r.get::<_, i64>(i).unwrap_or(0)).collect::<Vec<i64>>(), r.get::<_, String>(7).unwrap_or_default()))) { x["seen"] = json!(c); if !reveal && !g.is_empty() { if let Some(pr) = CAST.iter().find(|y| y.0 == n).map(|y| &PROFS[y.1]) { x["type"] = json!({"id": pr.id, "name": pr.name, "blurb": pr.blurb, "beat": pr.beat}); } } } } } }
        json!({"seq": p.seq(), "view": vw, "came": p.came, "frames": frames, "story": story(&p.spot), "skipped": skipped, "note": p.note, "bbv": p.spot.bb, "hand": p.hand, "net": p.net, "given": p.given, "played": p.played, "jump": p.jump.as_ref().map(|c| concept_label(c)), "focus": p.focus > 0.0, "tourney": p.tourney, "left": p.seats.len(), "grade": grade, "table": p.table, "live": live})
    }
    fn finish(&mut self, p: &mut Play) -> Value {
        let e = p.b.g.settle(); let me = p.spot.hero; let bb = p.spot.bb as f32; let d = e[me] - p.spot.stacks[me]; let net = d as f32 / bb; p.finished = true;
        let set = p.jump.is_some(); // a set spot: it counts toward skill, never toward the table's results
        if !set { for (i, s) in p.seats.iter_mut().enumerate() { s.stack = e[i]; } self.watch_people(&p.spot, &p.b.g, &e); } if !p.tourney && !set { let l: Vec<&String> = p.seats.iter().filter(|s| !s.hero).map(|s| &s.name).collect(); self.db.set(&format!("lineup:{}", p.table), &json!(l)); }
        if !p.tourney && !set { p.net += net; } if !set { p.given += p.lost; p.played += 1; }
        self.db.hand(p.mode(), &p.table, net, p.lost, p.acted);
        // keep the whole hand, including ones folded for you, so a tracker's statistics come out right
        let (ts, mode) = (now(), p.mode()); let cs = |c: &[u8]| c.iter().map(|x| card_str(*x)).collect::<Vec<_>>().join(" "); let tbl = format!("Trainer {}", match p.table.as_str() { "tough" => "Tough", "mixed" => "Typical", _ => "Easy" });
        let id = self.db.history(ts, mode, &p.table, POS[p.b.g.pos(me)], &cs(&p.spot.hole[me]), &cs(p.b.g.shown()), net, p.lost, p.acted, &serde_json::to_string(&p.spot).unwrap());
        let m = hh::Meta { no: ts * 100 + id % 100, ts, table: tbl, tour: if p.tourney { Some((p.tour, ((p.hand - 1) / 10).min(10))) } else { None } }; let txt = hh::write(&p.spot, &m); self.db.history_text(id, &txt); if !set { hh::append(&p.spot, &m, &txt); } if p.acted { crate::second::tick(&self.db); }
        let w: Vec<Value> = (0..p.spot.n).filter(|i| e[*i] > p.spot.stacks[*i]).map(|i| json!({"name": p.spot.names[i], "hero": i == me, "won": e[i] - p.spot.stacks[i], "hand": if p.b.g.live() > 1 { { let n = crate::rules::dealer_name(p.b.g.hole[i], p.b.g.shown()); n[..1].to_lowercase() + &n[1..] } } else { String::new() }})).collect();
        let mut o = json!({"net": d, "netbb": net, "lost": p.lost, "winners": w, "showdown": p.b.g.live() > 1, "rake": (p.spot.stacks.iter().take(p.spot.n).sum::<i32>() - e.iter().take(p.spot.n).sum::<i32>()).max(0), "mistakes": p.grades.iter().filter(|g| g.loss > 0.0).count(), "decisions": p.grades.len()});
        if p.tourney { let before = p.seats.len(); let hero_out = p.seats[me].stack == 0; let alive = p.seats.iter().filter(|s| s.stack > 0).count();
            if hero_out || alive == 1 {
                // if others went out in the same hand, whoever started it with more chips finishes higher; an exact tie shares the prizes
                let (place, pay, tied) = if hero_out { let st0 = &p.spot.stacks; let mine = st0[me]; let out: Vec<usize> = (0..p.seats.len()).filter(|i| *i != me && p.seats[*i].stack == 0).collect();
                        let above = out.iter().filter(|i| st0[**i] > mine).count(); let tie = out.iter().filter(|i| st0[**i] == mine).count(); let place = alive + 1 + above; let pays = [450, 270, 180];
                        (place, (0..=tie).map(|k| pays.get(place - 1 + k).copied().unwrap_or(0)).sum::<i32>() / (tie as i32 + 1), tie) } else { (1, 450, 0) };
                p.over = Some(json!({"place": place, "pay": pay, "tied": tied, "given": p.given, "hands": p.hand})); o["over"] = p.over.clone().unwrap(); }
            else if alive < before { let bn = p.seats[p.btn].name.clone(); let order: Vec<String> = (0..before).map(|k| p.seats[(p.btn + before - k) % before].name.clone()).collect(); p.seats.retain(|s| s.stack > 0); let tgt = order.into_iter().find(|n| p.seats.iter().any(|s| s.name == *n)).unwrap_or(bn); p.btn = p.seats.iter().position(|s| s.name == tgt).unwrap_or(0); } }
        o
    }
    fn record(&mut self, mode: &str, s: &Spot, g: &Grade, a: Act) -> i64 {
        let sj = serde_json::to_string(s).unwrap(); let id = self.db.decision(mode, g.concept, g.err, g.loss, g.verdict, g.pot as f32 / s.bb as f32, &sj, &serde_json::to_string(&a).unwrap()); crate::watch::keep(&self.db, id, crate::db::now(), mode, s, &serde_json::to_string(&a).unwrap(), g, true); if !g.way_short.is_empty() { let _ = self.db.0.execute("UPDATE decisions SET way=? WHERE id=?", rusqlite::params![g.way_short, id]); }
        if g.verdict == "mistake" || g.verdict == "blunder" || (g.verdict == "inaccuracy" && (g.loss > 0.35 || g.chart_key.is_some())) { self.card(s, g, &sj); } self.last = Some(s.clone()); self.grade = json!(g); self.grade["did"] = json!(id); id
    }
    fn card(&self, s: &Spot, g: &Grade, sj: &str) { if let Some(k) = g.chart_key.as_ref().filter(|k| g.street == 0 && !k.contains('~') && crate::ranges::charts().contains_key(k.as_str())) { let h = s.hole[s.hero]; self.db.add_card("chart", g.concept, &json!({"key": k, "h": tb().h169[tb().idx[h[0] as usize][h[1] as usize] as usize]}).to_string(), g.loss.max(0.3)); } else { self.db.add_card("spot", g.concept, sj, g.loss.max(0.3)); } }
    pub fn play_act(&mut self, v: &Value) -> Value {
        let Some(mut p) = self.play.take() else { return json!({"none": true}) };
        // a phone can lose the answer on the way: the same tap sent twice gets the same answer, and a tap meant for an earlier moment changes nothing
        let (at, key) = (v["seq"].as_i64(), json!([v["kind"], v["to"]]).to_string());
        if let (Some(n), Some((m, k, o))) = (at, &p.sent) { if n == *m && key == *k { let o = o.clone(); self.play = Some(p); return o; } }
        if p.finished || p.b.g.done || p.b.g.turn != p.spot.hero || at.map_or(false, |n| n != p.seq()) { let mut o = self.pstate(&p, vec![], 0, None); o["stale"] = json!(true); self.play = Some(p); return o; }
        let seq0 = p.seq(); p.note.clear(); p.came.clear(); p.added = 0;
        let live = self.live(&p); let reveal = !live && self.st()["reveal"].as_bool().unwrap_or(true); let a = p.b.g.clean(parse_act(v)); let t0 = std::time::Instant::now(); let mut gr = analyse(&p.spot, &p.b, Some(a), 24_000); gr.checked = crate::watch::grade(&self.db, p.mode(), &p.spot, &gr, &serde_json::to_string(&a).unwrap(), v["think"].as_i64().unwrap_or(0), t0.elapsed().as_millis() as i64); self.act = Some(a);
        let sp = p.spot.clone(); let id = self.record(p.mode(), &sp, &gr, a); self.took(id, v); if live { let _ = self.db.0.execute("UPDATE decisions SET live=1 WHERE id=?", [id]); } if v["unsure"] == true { let _ = self.db.0.execute("UPDATE decisions SET unsure=1 WHERE id=?", [id]); self.card(&sp, &gr, &serde_json::to_string(&sp).unwrap()); }
        let before = act_text(&p.b.g, a, &sp); p.lost += gr.loss; p.acted = true; p.grades.push(gr.clone()); p.step(a); let mut vv = view(&p.spot, &p.b.g, reveal, None); vv["heroTurn"] = json!(false); let mut fr = vec![json!({"seat": sp.hero, "text": before, "view": vv})];
        let folded = p.b.g.is_folded(p.spot.hero); p.run(&mut self.rng, &mut fr, reveal, !folded);
        let res = if p.b.g.done { Some(self.finish(&mut p)) } else { None };
        let mut o = self.pstate(&p, fr, 0, Some(&gr)); o["id"] = json!(id); if !live { self.rule_ask(id, &gr, &mut o); } if let Some(r) = res { o["result"] = r; o["grades"] = json!(p.grades); } p.sent = at.map(|_| (seq0, key, o.clone())); self.play = Some(p); o
    }
    fn took(&self, id: i64, v: &Value) { let _ = self.db.0.execute("UPDATE decisions SET think=? WHERE id=?", rusqlite::params![v["think"].as_i64().unwrap_or(0).clamp(0, 600_000), id]); }
    /// After a mistake of a big blind or more: one tap on the rule that applies next time. For two weeks every other mistake goes without, to measure whether asking helps.
    fn rule_ask(&mut self, id: i64, g: &Grade, o: &mut Value) {
        if g.loss < 1.0 { return; } let q = crate::learn::rule_question(g, &mut self.rng); if q.is_null() { return; }
        let done: i64 = self.db.0.query_row("SELECT count(*) FROM drills WHERE kind='rule' AND module=? AND ok=1 AND date(ts,'unixepoch','localtime')=date('now','localtime')", [q["id"].as_str().unwrap_or("")], |r| r.get(0)).unwrap_or(0);
        let mode = self.db.get("rule_exp").and_then(|x| x.as_str().map(|y| y.to_string())).unwrap_or("half".into()); let ask = done < 2 && (mode == "on" || mode == "half" && id % 2 == 0);
        o["exp"] = json!(if done >= 2 { "known" } else if ask { "asked" } else { "not asked" }); if ask { o["ask"] = q; }
    }
    /// Where the hand stands now, without dealing: lets a second screen, or a phone that was asleep, catch up.
    pub fn play_now(&mut self) -> Value { let Some(p) = self.play.take() else { return json!({"none": true}) }; let o = if p.over.is_some() || p.finished { json!({"seq": p.seq(), "finished": true, "table": p.table, "tourney": p.tourney}) } else { self.pstate(&p, vec![], 0, None) }; self.play = Some(p); o }
    pub fn spot_new(&mut self, v: &Value) -> Value {
        let st = self.st(); let lv = v["level"].as_i64().or(st["level"].as_i64()).unwrap_or(1); let c = v["concept"].as_str().filter(|x| !x.is_empty()); let t = st["table"].as_str().unwrap_or("soft").to_string();
        let ks: &[&str] = match c { Some("cbet" | "cbet_multi" | "stab" | "barrel" | "river_bet") => &["check", "raise"], Some("draws" | "vs_flop_bet" | "vs_turn_bet" | "vs_river_bet" | "vs_postflop_raise" | "vs_raise" | "bb_defend" | "vs_3bet") => &["fold", "call", "fold", "call", "raise"], None => &["check", "raise", "raise", "fold", "call"], _ => &["fold", "raise", "call"] };
        let k = ks[self.rng.below(ks.len())]; let seed = self.rng.next();
        let s = gen_spot(c, lv, Some(k), &st, &t, false, seed).or_else(|| gen_spot(c, 3, None, &st, &t, false, seed + 1));
        match s { Some(s) => self.serve(s, 0, "spot"), None => json!({"error": "Couldn't find a spot like that. Try another topic."}) }
    }
    fn serve(&mut self, s: Spot, card: i64, mode: &str) -> Value { let b = s.build(); let rv = self.st()["reveal"].as_bool().unwrap_or(true); let o = json!({"view": view(&s, &b.g, rv, None), "story": story(&s), "card": card, "concept": concept_label(concept(&b.g))}); self.cur = Some((s, card, mode.into())); o }
    pub fn spot_act(&mut self, v: &Value) -> Value {
        let Some((s, card, mode)) = self.cur.take() else { return json!({"none": true}) }; let b = s.build(); let a = b.g.clean(parse_act(v)); let t0 = std::time::Instant::now(); let mut gr = analyse(&s, &b, Some(a), 24_000); gr.checked = crate::watch::grade(&self.db, if card > 0 { "review" } else { &mode }, &s, &gr, &serde_json::to_string(&a).unwrap(), v["think"].as_i64().unwrap_or(0), t0.elapsed().as_millis() as i64); self.act = Some(a); self.last = Some(s.clone()); self.grade = json!(gr);
        if card > 0 { let ok = gr.loss <= 0.35; let d = self.card_done(card, ok, gr.concept, gr.loss, v["ms"].as_i64().unwrap_or(0)); let why = crate::learn::why_question(&gr, &mut self.rng); return json!({"grade": gr, "next": d, "ok": ok, "due": self.db.due(), "ask": why}); }
        let id = self.record(&mode, &s, &gr, a); self.took(id, v); if v["unsure"] == true { let _ = self.db.0.execute("UPDATE decisions SET unsure=1 WHERE id=?", [id]); self.card(&s, &gr, &serde_json::to_string(&s).unwrap()); } json!({"grade": gr, "id": id})
    }
    pub fn review_next(&mut self) -> Value {
        self.turns += 1; let t = self.turns; let wait: Vec<i64> = self.again.iter().map(|x| x.0).collect();
        // a card missed a few items ago comes first; then the costliest one due; then any miss still waiting
        let id = self.again.iter().find(|x| x.1 <= t).map(|x| x.0); let c = id.and_then(|i| self.db.card(i)).or_else(|| self.db.next_card(&wait)).or_else(|| self.again.first().and_then(|x| self.db.card(x.0)));
        let Some(c) = c else { self.again.clear(); return json!({"none": true, "due": 0}) }; let re = wait.contains(&c.0); self.serve_card(c, re)
    }
    /// A miss is waiting and enough other things have gone by.
    pub fn again_ready(&self) -> bool { self.again.iter().any(|x| x.1 <= self.turns + 1) }
    /// Shows a card as a sibling of the original: other cards, same decision, same answer.
    pub fn serve_card(&mut self, c: (i64, String, String, String, i64), again: bool) -> Value {
        let (id, kind, _, p, reps) = c; if !self.seen_cards.contains(&id) { self.seen_cards.push(id); }
        let mut o = if kind == "chart" { let x: Value = serde_json::from_str(&p).unwrap(); let k = x["key"].as_str().unwrap().to_string(); let h = crate::learn::chart_sibling(&k, x["h"].as_u64().unwrap() as usize, self.last_h, &mut self.rng); self.last_h = Some(h); self.chart_q(&k, h, "review", id) } else { let s: Spot = serde_json::from_str(&p).unwrap(); let mut s = crate::learn::sibling(&s, &mut self.rng); recast(&mut s); self.serve(s, id, "review") };
        o["kind"] = json!(kind); o["reps"] = json!(reps); o["due"] = json!(self.db.due()); o["again"] = json!(again); o
    }
    /// Files the answer. A miss comes back after three to five other items until it's right once; only then is its next date set. Returns days until then, 0 for later in this session.
    fn card_done(&mut self, id: i64, ok: bool, concept: &str, loss: f32, ms: i64) -> i64 {
        let re = self.again.iter().any(|x| x.0 == id); self.again.retain(|x| x.0 != id); let d = self.db.answer_card(id, ok, re); self.db.drill(if re { "again" } else { "review" }, concept, ok, loss, ms);
        if !ok { let k = self.turns + 4 + self.rng.below(3) as i64; self.again.push((id, k)); } d
    }
    // ---- table arithmetic
    pub fn calc_new(&mut self, v: &Value) -> Value {
        let st = self.st(); let t = st["table"].as_str().unwrap_or("soft").to_string(); let want = v["kind"].as_str().filter(|k| crate::calc::KINDS.contains(k) || *k == "tells").map(|x| x.to_string());
        // a missed kind is asked again at once; otherwise the kinds he gets wrong, or is slow at, come up more
        let k = want.or_else(|| self.calc_again.take()).unwrap_or_else(|| { let w: Vec<(String, f64)> = crate::calc::KINDS.iter().zip([3.0, 2.0, 2.0, 2.0, 1.0, 1.0, 1.0]).map(|(k, b)| { let (n, a): (i64, f64) = self.db.0.query_row("SELECT count(*),coalesce(avg(ok AND ms<8000),0)*1.0 FROM (SELECT ok,ms FROM drills WHERE kind='calc' AND module=? ORDER BY id DESC LIMIT 40)", [k], |r| Ok((r.get(0)?, r.get(1)?))).unwrap_or((0, 0.0)); (k.to_string(), b * if n < 5 { 1.0 } else { 1.1 - a }) }).collect(); let x = self.rng.f(); crate::learn::pick(&w, x).unwrap_or("price".into()) });
        for k in [k.as_str(), "price"] { if let Some(q) = crate::calc::new(k, &st, &t, &mut self.rng) { let p = crate::calc::public(&q); self.q = q; self.q["calc"] = json!(true); return p; } } json!({"error": "No question found."})
    }
    pub fn calc_answer(&mut self, v: &Value) -> Value {
        if self.q["calc"] != true { return json!({"none": true}); } let q = std::mem::take(&mut self.q); let x = v["value"].as_f64().unwrap_or(f64::NAN); let mut r = crate::calc::check(&q, x); let ok = r["ok"] == true; let k = q["kind"].as_str().unwrap_or("").to_string(); let ms = v["ms"].as_i64().unwrap_or(0);
        let e = x - q["answer"].as_f64().unwrap_or(0.0); let tell = k == "tells"; self.db.drill(if tell { "tells" } else { "calc" }, &k, ok, if e.is_finite() { e as f32 } else { 0.0 }, ms); self.turns += 1; if !ok && !tell { self.calc_again = Some(k); } r["slow"] = json!(ok && !tell && ms > 8000); r["ms"] = json!(ms); r
    }
    /// One-tap questions after an answer: which comparison decides it, or which rule applies next time.
    pub fn asked(&mut self, v: &Value) -> Value { let k = if v["kind"] == "rule" { "rule" } else { "reason" }; let m: String = v["module"].as_str().unwrap_or("").chars().take(24).collect(); self.db.drill(k, &m, v["ok"] == true, 0.0, v["ms"].as_i64().unwrap_or(0)); json!({}) }
    /// Your own hands where the price and your chance of winning were far apart, for the lesson on prices.
    pub fn prices(&self) -> Value {
        let rows: Vec<(i64, i64, String, String)> = { let mut q = self.db.0.prepare("SELECT id,ts,spot,way FROM decisions WHERE way LIKE 'P|%' ORDER BY id DESC LIMIT 10").unwrap(); let r = q.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))).unwrap().filter_map(|x| x.ok()).collect(); r };
        let l: Vec<Value> = rows.iter().filter_map(|(id, ts, sp, way)| { let s: Spot = serde_json::from_str(sp).ok()?; let b = s.build(); let g = &b.g; let me = s.hero; let w: Vec<&str> = way.split('|').collect(); if w.len() < 5 { return None; } let a = g.cur_aggr.max(0) as usize; let (t, _, why) = crate::rules::signs(g, &s.profs);
            Some(json!({"id": id, "ts": ts, "cards": [card_str(g.hole[me][0]), card_str(g.hole[me][1])], "board": g.shown().iter().map(|c| card_str(*c)).collect::<Vec<_>>(), "pot": g.pot_for_me(), "call": g.to_call(), "cash": s.prize.is_none(), "street": w[1], "act": w[2], "need": w[3].parse::<i32>().unwrap_or(0), "had": w[4].parse::<i32>().unwrap_or(0), "who": s.names[a], "hand": if g.street > 0 { crate::rules::words(g, crate::rules::see(g, &s.profs).cls) } else { String::new() }, "tell": if g.street > 0 { format!("{} {}, because {why}.", s.names[a], crate::rules::tier_words(g, t)) } else { String::new() }})) }).collect();
        json!({"hands": l})
    }
    pub fn replay(&mut self, v: &Value) -> Value {
        let r: Result<(String, String), _> = self.db.0.query_row("SELECT spot,act FROM decisions WHERE id=?", [v["id"].as_i64().unwrap_or(0)], |r| Ok((r.get(0)?, r.get(1)?)));
        let Ok((s, a)) = r else { return json!({"error": "That hand isn't stored."}) }; let s: Spot = serde_json::from_str(&s).unwrap(); let a: Act = serde_json::from_str(&a).unwrap(); let b = s.build(); let g = analyse(&s, &b, Some(a), 24_000); self.last = Some(s.clone()); self.grade = json!(g);
        { let then = self.db.0.query_row("SELECT headline,rules,live,json_extract(data,'$.reason'),best FROM advice WHERE decision=?", [v["id"].as_i64().unwrap_or(0)], |r| Ok(json!({"said": r.get::<_, String>(0)?, "rules": r.get::<_, i64>(1)?, "live": r.get::<_, i64>(2)? == 1, "why": r.get::<_, String>(3)?, "best": r.get::<_, String>(4)?}))).unwrap_or(Value::Null); json!({"view": view(&s, &b.g, true, None), "story": story(&s), "grade": g, "then": then, "rules": crate::watch::RULES}) }
    }
    /// A finished hand, with every decision you made in it graded again. id 0 is the latest hand.
    pub fn hand_review(&mut self, v: &Value) -> Value {
        let id = v["id"].as_i64().unwrap_or(0); let q = "SELECT id,ts,mode,pos,net,spot FROM history WHERE ";
        let sql = if id > 0 { format!("{q} id=?1") } else { format!("{q} played=1 AND ?1=0 ORDER BY id DESC LIMIT 1") };
        let row: Result<(i64, i64, String, String, f64, String), _> = self.db.0.query_row(&sql, [id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?)));
        let Ok((id, ts, mode, pos, net, sj)) = row else { return json!({"error": "No earlier hands yet. Play one first."}) };
        let Ok(full) = serde_json::from_str::<Spot>(&sj) else { return json!({"error": "That hand can't be opened."}) };
        let near = |op: &str, dir: &str| self.db.0.query_row(&format!("SELECT id FROM history WHERE played=1 AND id{op}?1 ORDER BY id {dir} LIMIT 1"), [id], |r| r.get::<_, i64>(0)).ok();
        let (older, newer) = (near("<", "DESC"), near(">", "ASC"));
        let mut ds: Vec<(Spot, Value)> = vec![]; let mut s = full.clone(); s.acts = vec![];
        for a in &full.acts {
            let b = s.build();
            if !b.g.done && b.g.turn == s.hero { let a = b.g.clean(*a); let g = analyse(&s, &b, Some(a), 24_000); let o = json!({"view": view(&s, &b.g, true, None), "story": story(&s), "grade": g, "act": act_text(&b.g, a, &s)}); ds.push((s.clone(), o)); }
            s.acts.push(*a);
        }
        let b = full.build(); let e = b.g.settle();
        if let Some(d) = ds.first() { self.last = Some(d.0.clone()); self.grade = d.1["grade"].clone(); }
        json!({"id": id, "ts": ts, "mode": mode, "pos": pos, "net": net, "older": older, "newer": newer, "decisions": ds.into_iter().map(|x| x.1).collect::<Vec<_>>(), "end": {"view": view(&full, &b.g, true, Some(&e[..full.n])), "story": story(&full)}})
    }
    /// Points the coach at one decision of the hand being viewed.
    pub fn hand_focus(&mut self, v: &Value) -> Value {
        let q: Result<String, _> = self.db.0.query_row("SELECT spot FROM history WHERE id=?", [v["id"].as_i64().unwrap_or(0)], |r| r.get(0));
        let Some(full) = q.ok().and_then(|x| serde_json::from_str::<Spot>(&x).ok()) else { return json!({}) };
        let mut s = full.clone(); s.acts = vec![]; let mut k = v["at"].as_u64().unwrap_or(0);
        for a in &full.acts {
            let b = s.build();
            if !b.g.done && b.g.turn == s.hero { if k == 0 { let g = analyse(&s, &b, Some(b.g.clean(*a)), 24_000); self.grade = json!(g); self.last = Some(s); break; } k -= 1; }
            s.acts.push(*a);
        }
        json!({})
    }
    // ---- preflop charts
    fn module(m: &str, k: &str) -> bool { match m { "early" => ["RFI:UTG", "RFI:UTG1", "RFI:MP", "RFI:LJ"].contains(&k), "late" => ["RFI:HJ", "RFI:CO", "RFI:BTN", "RFI:SB"].contains(&k), "limp" => k.starts_with("LIMP"), "bb" => k.starts_with("VSR:BB") || k == "VSRT:BB", "vsraise" => k.starts_with("VSR") && !k.starts_with("VSR:BB") && k != "VSRT:BB", "vs3" => k.starts_with("VS3") && k != "VS3:ANY" || k == "VS4:ANY", _ => false } }
    fn chart_q(&mut self, key: &str, h: usize, module: &str, card: i64) -> Value {
        let c = &ranges::charts()[key]; let t = tb(); let ks: Vec<usize> = (0..NC).filter(|k| t.h169[*k] as usize == h).collect(); let k = ks[self.rng.below(ks.len())]; let co = t.combos[k];
        let mut cs = [co[0], co[1]]; if cs[0] >> 2 < cs[1] >> 2 { cs.swap(0, 1); } self.q = json!({"kind": "chart", "key": key, "h": h, "module": module, "card": card});
        json!({"key": key, "title": c.title, "cards": [card_str(cs[0]), card_str(cs[1])], "hand": h169_name(h), "free": key.starts_with("LIMP") && key.ends_with("BB"), "limp": key.starts_with("LIMP"), "rfi": key.starts_with("RFI"), "card": card, "module": module})
    }
    pub fn chart_new(&mut self, v: &Value) -> Value {
        let m = v["module"].as_str().unwrap_or("early").to_string(); let mut ks: Vec<&String> = ranges::charts().keys().filter(|k| Self::module(&m, k)).collect(); ks.sort(); let key = ks[self.rng.below(ks.len())].clone(); let c = &ranges::charts()[&key]; let top = |i: usize| if c.raise[i] >= 0.5 { 2 } else if c.call[i] >= 0.5 { 1 } else { 0 };
        let edge: Vec<usize> = (0..169).filter(|i| { let (r, q) = (i / 13, i % 13); let mut n = vec![]; if r > 0 { n.push(i - 13); } if r < 12 { n.push(i + 13); } if q > 0 { n.push(i - 1); } if q < 12 { n.push(i + 1); } n.iter().any(|x| top(*x) != top(*i)) }).collect();
        let want = self.rng.below(3); let same: Vec<usize> = edge.iter().copied().filter(|i| top(*i) == want).collect();
        let h = if self.rng.f() < 0.78 && !edge.is_empty() { let p = if same.is_empty() { &edge } else { &same }; p[self.rng.below(p.len())] } else { let a: Vec<usize> = (0..169).filter(|i| pre_rank()[*i] < 0.55).collect(); a[self.rng.below(a.len())] };
        self.chart_q(&key, h, &m, 0)
    }
    pub fn chart_answer(&mut self, v: &Value) -> Value {
        let q = self.q.clone(); if q["kind"] != "chart" { return json!({"none": true}); } let key = q["key"].as_str().unwrap(); let h = q["h"].as_u64().unwrap() as usize; let c = &ranges::charts()[key]; let f = [(1.0 - c.raise[h] - c.call[h]).max(0.0), c.call[h], c.raise[h]]; let k = match v["kind"].as_str().unwrap_or("") { "fold" => 0, "raise" => 2, _ => 1 };
        let ok = f[k] >= 0.4; let card = q["card"].as_i64().unwrap_or(0); let m = q["module"].as_str().unwrap(); let mut next = -1; let ms = v["ms"].as_i64().unwrap_or(0);
        if card > 0 { next = self.card_done(card, ok, "chart", 0.0, ms); } else { self.turns += 1; self.db.drill("chart", m, ok, 0.0, ms); if !ok { self.db.add_card("chart", match m { "limp" => "limpers", "bb" => "bb_defend", "vsraise" => "vs_raise", "vs3" => "vs_3bet", _ => "open" }, &json!({"key": key, "h": h}).to_string(), 0.5); } }
        let bi = (0..3).max_by(|a, b| f[*a].partial_cmp(&f[*b]).unwrap()).unwrap(); let (r, l) = c.pct(); let free = key.starts_with("LIMP") && key.ends_with("BB"); let nm = |i: usize| match i { 0 => "fold", 1 => if free { "check" } else if key.starts_with("LIMP") && !key.starts_with("LIMPED") { "limp behind" } else { "call" }, _ => "raise" };
        let mixed = f[bi] < 0.75; let names: Vec<&str> = (0..3).filter(|i| f[*i] >= 0.4).map(nm).collect();
        let cut = ranges::cutoff(c, h); let off = h / 13 > h % 13; let short = key.starts_with("NASH") || key.starts_with("SHORT");
        // a common preflop mistake is playing an offsuit hand that should be folded, so that case gets its own first line
        let loose = if !ok && bi == 0 && k > 0 && off && !short { format!("{} is offsuit and below this seat's cut-off, so fold it. Two decent cards of different suits lose money here.", h169_name(h)) } else { String::new() };
        self.q = Value::Null;
        json!({"ok": ok, "cut": cut, "loose": loose, "freq": f, "best": nm(bi), "text": if mixed { format!("{} is a borderline hand here: {} are both fine.", h169_name(h), names.join(" and ")) } else { format!("{} is a {} here.", h169_name(h), nm(bi)) },
            "sub": if l > 0.5 && !free { format!("In this seat you raise {r:.0}% of hands and {} with {l:.0}%.", nm(1)) } else { format!("In this seat you raise {r:.0}% of hands.") }, "chart": c, "h": h, "next": next, "due": self.db.due()})
    }
    // ---- reading ranges
    pub fn equity_new(&mut self) -> Value { let st = self.st(); let sd = self.rng.next(); let Some(s) = gen_spot(None, 1, None, &st, "mixed", true, sd) else { return json!({"error": "No spot found."}) }; let mut o = self.serve(s, 0, "equity"); o["view"]["opts"] = json!([]); o }
    pub fn equity_answer(&mut self, v: &Value) -> Value {
        let Some((s, _, _)) = self.cur.take() else { return json!({"none": true}) }; let b = s.build(); let g = analyse(&s, &b, None, 24_000); let x = v["guess"].as_f64().unwrap_or(50.0) as f32 / 100.0; let e = x - g.eq; let ok = e.abs() <= 0.08; self.db.drill("equity", concept(&b.g), ok, e * 100.0, v["ms"].as_i64().unwrap_or(0)); self.last = Some(s); self.grade = json!(g); json!({"grade": g, "err": e, "ok": ok})
    }
    // ---- who wins
    pub fn who_new(&mut self) -> Value {
        let t = tb(); let _ = t;
        loop { let mut d: Vec<u8> = (0..52).collect(); for i in 0..9 { let j = i + self.rng.below(52 - i); d.swap(i, j); } let bd = &d[4..9]; let bm = bd.iter().map(|c| bit(*c)).fold(0, |a, b| a | b); let (a, b) = (eval(bm | bit(d[0]) | bit(d[1])), eval(bm | bit(d[2]) | bit(d[3]))); let (ca, cb) = (a >> 26, b >> 26);
            let want = self.rng.f(); if ca.max(cb) < 1 || (want < 0.55 && ca != cb) || (want > 0.8 && ca.max(cb) < 3) { continue; }
            let nm = |v: u32| { let x = hh::made(v).to_lowercase().replace("deuce", "two").replace("twos", "twos"); x[..1].to_uppercase() + &x[1..] }; let five = |h: [u8; 2]| best_five(h, bd).iter().map(|c| card_str(*c)).collect::<Vec<_>>();
            return json!({"a": [card_str(d[0]), card_str(d[1])], "b": [card_str(d[2]), card_str(d[3])], "board": bd.iter().map(|c| card_str(*c)).collect::<Vec<_>>(), "win": if a > b { "a" } else if b > a { "b" } else { "tie" }, "an": nm(a), "bn": nm(b), "a5": five([d[0], d[1]]), "b5": five([d[2], d[3]]), "why": why_wins([d[0], d[1]], [d[2], d[3]], bd)}); }
    }
    // ---- short-stack shove/fold
    pub fn push_new(&mut self, v: &Value) -> Value {
        let r = &mut self.rng; let stage = v["stage"].as_str().unwrap_or("any").to_string(); let stage = if stage == "any" { ["early", "bubble", "final"][r.below(3)].to_string() } else { stage };
        let n = match stage.as_str() { "bubble" => 4, "final" => 5 + r.below(5), _ => 5 + r.below(5) }; let bb = 2.0; let mut st: Vec<f64> = (0..n).map(|_| (4.0 + 17.0 * r.f() as f64 * if r.f() < 0.25 { 1.8 } else { 1.0 }).round() * bb).collect();
        let call = r.f() < 0.4; let (i, j) = if call { let i = r.below(n - 1); (i, i + 1 + r.below(n - i - 1)) } else { let i = r.below(n - 1); (i, i) }; let hero = if call { j } else { i }; st[hero] = st[hero].min(13.0 * bb);
        let pay: Vec<f64> = if stage == "early" { vec![] } else { vec![0.5, 0.3, 0.2] }; let p = icm::push_fold(&st, 1.0, 2.0, 2.0, &pay, 60); let rg = if call { p.call[i][j].clone() } else { p.push[i].clone() };
        // favour hands near the edge of the range
        let pr = pre_rank(); let width = icm::pct(&rg) / 100.0; let h = loop { let h = tb().h169[r.below(NC)] as usize; if (pr[h] - width).abs() < 0.16 || r.f() < 0.12 { break h; } };
        let ks: Vec<usize> = (0..NC).filter(|k| tb().h169[*k] as usize == h).collect(); let c = tb().combos[ks[r.below(ks.len())]]; let ps: Vec<&str> = (0..n).map(|k| POS[if k == n - 1 { 8 } else if k == n - 2 { 7 } else { 6 - (n - 3 - k) }]).collect();
        let eq = if call { icm::eq_vs(h, &p.push[i]) } else { 0.0 }; let need = if call { p.need[i][j] } else { 0.0 }; let chip_need = { let a = st[i].min(if j == n - 1 { st[j] - 2.0 } else { st[j] }); let post = if j == n - 1 { 2.0 } else if j == n - 2 { 1.0 } else { 0.0 }; let dead = 5.0 - [0.0, if i == n - 2 { 1.0 } else { 0.0 }].iter().sum::<f64>() - post; ((a - f64::min(post, a)) / (2.0 * a + dead)) as f32 };
        let act = rg[h] > 0.5; self.q = json!({"kind": "push", "act": act, "stage": stage, "call": call, "freq": rg[h], "range": rg, "h": h, "eq": eq, "need": need, "chip": chip_need, "pct": icm::pct(&rg), "shover": icm::pct(&p.push[i]), "ev": if call { 0.0 } else { p.ev_push[i][h] * if pay.is_empty() { 0.5 } else { 900.0 } }});
        json!({"stage": stage, "stacks": st.iter().map(|x| x / bb).collect::<Vec<_>>(), "pos": ps, "hero": hero, "shover": if call { json!(i) } else { Value::Null }, "cards": [card_str(c[1]), card_str(c[0])], "hand": h169_name(h), "left": n})
    }
    pub fn push_answer(&mut self, v: &Value) -> Value {
        let q = self.q.clone(); if q["kind"] != "push" { return json!({"none": true}); } let f = q["freq"].as_f64().unwrap(); let yes = v["go"] == true; let ok = if yes { f >= 0.3 } else { f <= 0.7 }; self.db.drill("push", q["stage"].as_str().unwrap(), ok, 0.0, v["ms"].as_i64().unwrap_or(0)); self.q = Value::Null; let n = h169_name(q["h"].as_u64().unwrap() as usize); let pc = |k: &str| format!("{:.0}%", q[k].as_f64().unwrap() * 100.0);
        let why = if q["call"] == true { let icm = q["stage"] != "early"; vec![format!("They shove about {:.0}% of hands. {n} has {} equity against that.", q["shover"].as_f64().unwrap(), pc("eq")), if icm { format!("You need {} here. By chips alone it would be {}, and prize pressure adds the rest.", pc("need"), pc("chip")) } else { format!("The price means you need {}.", pc("need")) }] }
            else { let e = q["ev"].as_f64().unwrap(); vec![format!("The right shoving range here is the top {:.0}% of hands or so.", q["pct"].as_f64().unwrap()), if q["stage"] == "early" { format!("Shoving {n} is worth {e:+.2} big blinds compared with folding.") } else { format!("Shoving {n} changes your share of a $900 prize pool by {}{:.2}.", if e < 0.0 { "-$" } else { "+$" }, e.abs()) }] };
        let g = if q["call"] == true { "Call" } else { "Shove" }; json!({"ok": ok, "best": if q["act"] == true { g } else { "Fold" }, "why": why, "range": q["range"], "h": q["h"], "call": q["call"]})
    }
    pub fn hand_copy(&self, v: &Value) -> Value {
        let Some(t) = self.db.hand_text(v["id"].as_i64().unwrap_or(0)).filter(|t| !t.is_empty()) else { return json!({"error": "That hand isn't stored."}) }; if v["peek"] == true { return json!({"text": t}); }
        use std::io::Write; let ok = std::process::Command::new("/usr/bin/pbcopy").stdin(std::process::Stdio::piped()).spawn().ok().map(|mut p| { let w = p.stdin.take().map(|mut i| i.write_all(t.as_bytes()).is_ok()).unwrap_or(false); w && p.wait().map(|s| s.success()).unwrap_or(false) }).unwrap_or(false);
        if ok { json!({"ok": true}) } else { json!({"error": "Couldn't reach the clipboard. Open the hand and copy the text."}) }
    }
    pub fn hands_folder(&self) -> Value { let f = hh::folder(); let _ = std::process::Command::new("/usr/bin/open").arg(&f).spawn(); json!({"path": f.display().to_string()}) }
    /// Everything the coach may rely on when answering a question about the last decision.
    pub fn ask_ctx(&self, v: &Value) -> Value {
        if let Some(l) = v["lesson"].as_str() { return json!({"lesson": l.chars().take(6000).collect::<String>()}); }
        let Some(s) = &self.last else { return json!({}) }; let g = &self.grade; let q = v["q"].as_str().unwrap_or(""); let b = s.build(); let me = s.hero; let cs = |c: &[u8]| c.iter().map(|x| card_str(*x)).collect::<Vec<_>>().join(" ");
        let st: Vec<String> = story(s).iter().map(|r| format!("{} {}: {}", r["street"].as_str().unwrap_or(""), r["cards"].as_array().map(|c| c.iter().filter_map(|x| x.as_str()).collect::<Vec<_>>().join(" ")).unwrap_or_default(), r["acts"].as_array().map(|a| a.iter().map(|x| format!("{} ({}) {}", x["who"].as_str().unwrap_or(""), x["pos"].as_str().unwrap_or(""), x["t"].as_str().unwrap_or(""))).collect::<Vec<_>>().join(", ")).unwrap_or_default())).collect();
        let opps: Vec<Value> = g["opps"].as_array().map(|a| a.iter().map(|o| json!({"name": o["name"], "seat": o["pos"], "type": o["prof"], "share_of_their_hands_that_beat_you": o["beats"], "likely_hand_types": o["parts"], "most_likely_hands": o["sample"].as_array().map(|x| x.iter().take(14).map(|y| y[0].clone()).collect::<Vec<_>>())})).collect()).unwrap_or_default();
        // hands named in the question, such as 55 or AKs
        let mut notes = vec![]; let up = q.replace("10", "T"); for w in up.split(|c: char| !c.is_ascii_alphanumeric()) { let mut w = w.to_string(); if w.len() < 2 || w.len() > 3 { continue; } let f: String = w.chars().take(2).collect::<String>().to_uppercase(); if !f.chars().all(|c| "23456789TJQKA".contains(c)) || w.chars().take(2).any(|c| c.is_ascii_lowercase() && c != 't') { continue; } let sfx = w.chars().nth(2).map(|c| c.to_ascii_lowercase()); w = f.clone(); let pair = f.as_bytes()[0] == f.as_bytes()[1]; if !pair { match sfx { Some('s') | Some('o') => w.push(sfx.unwrap()), None => w.push('s'), _ => continue } } else if sfx.is_some() && sfx != Some('s') { continue; }
            if let Some(h) = h169_parse(&w) { for o in g["opps"].as_array().unwrap_or(&vec![]) { if notes.len() >= 4 { break; } let x = why_hand(s, o["seat"].as_u64().unwrap_or(0) as usize, h); let l: Vec<&str> = x["lines"].as_array().unwrap().iter().filter_map(|y| y.as_str()).collect(); notes.push(format!("{}. {}", x["title"].as_str().unwrap_or(""), l.join(" "))); } } }
        let own = { let r = crate::style::report(&self.db, None); if r["hands"].as_u64().unwrap_or(0) >= 25 { r["types"][r["best"].as_u64().unwrap_or(0) as usize]["name"].clone() } else { Value::Null } };
        json!({"your_cards": cs(&b.g.hole[me]), "your_hand": g["hand"], "board": cs(b.g.shown()), "big_blind": s.bb, "format": if s.prize.is_none() { "live cash game" } else { "tournament" }, "action": st, "pot": g["pot"], "to_call": g["to_call"], "your_equity": g["eq"], "equity_needed_to_call": g["need"], "opponents": opps,
            "options_note": if g["agree"] == false { "Before the flop the standard chart decides. The simulation disagreed slightly, so its numbers are left out on purpose. Support the chart." } else { "" }, "options": g["opts"].as_array().filter(|_| g["agree"] != false).map(|a| a.iter().map(|o| json!({"action": o["label"], "ev": o["ev"], "everyone_folds": o["foldout"], "best": o["best"], "player_chose": o["chosen"]})).collect::<Vec<_>>()), "ev_unit": g["unit"], "verdict": g["verdict"], "headline": g["headline"], "steps_shown_to_player": g["steps"].as_array().map(|a| a.iter().map(|x| format!("{}: {}", x[0].as_str().unwrap_or(""), plain(x[1].as_str().unwrap_or("")))).collect::<Vec<_>>()), "why": g["why"].as_array().map(|a| a.iter().filter_map(|x| x.as_str()).map(plain).collect::<Vec<_>>()), "how_numbers_were_computed": g["nums"], "rule": g["rule"], "rule_id": g["rule_id"], "rulebook_says": g["rule_play"], "comparison": g["cmps"], "exception": plain(g["exception"].as_str().unwrap_or("")), "rulebook": crate::rules::text(), "hand_notes": notes, "this_players_own_style": own})
    }
    /// Saves the hand on screen with what the player thinks is wrong.
    pub fn flag(&self, v: &Value) -> Value {
        let Some(s) = &self.last else { return json!({"error": "Play a decision first."}) }; let g = &self.grade; let c = |x: &Value, n: usize| x.as_str().unwrap_or("").chars().take(n).collect::<String>(); let shown: Vec<String> = g["cmps"].as_array().map(|a| a.iter().map(|x| format!("{} {} {} {} {} → {}", c(&x["left"], 40), c(&x["lv"], 40), c(&x["op"], 8), c(&x["right"], 40), c(&x["rv"], 40), c(&x["then"], 60))).collect()).unwrap_or_default();
        crate::watch::log(&self.db, "flag", g["rule_id"].as_str().unwrap_or(""), &json!({"why": c(&v["why"], 80), "note": c(&v["note"], 600), "shown": format!("{} | {} {}", g["headline"].as_str().unwrap_or(""), shown.join("; "), plain(g["exception"].as_str().unwrap_or(""))), "spot": s, "act": self.act.map(|a| serde_json::to_string(&a).unwrap())})); json!({"ok": true})
    }
    pub fn why(&self, v: &Value) -> Value { match (&self.last, v["hand"].as_str().and_then(h169_parse), v["seat"].as_u64()) { (Some(s), Some(h), Some(i)) if (i as usize) < s.n => why_hand(s, i as usize, h), _ => json!({"error": "Play a decision first."}) } }
    pub fn solve(&mut self) -> Value {
        let Some(s) = self.last.clone() else { return json!({"error": "Play a decision first."}) }; let b = s.build(); let me = b.g.turn;
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| solver::solve(&b.start_g, &b.rg, &b.street_acts, me, b.g.hole[me]))) { Ok(Ok(x)) => json!(x), Ok(Err(e)) => json!({"error": e}), Err(_) => json!({"error": "The solver couldn't handle this spot."}) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tables_keep_their_mix() {
        let mut r = Rng::new(5); let mut who: Vec<(String, usize)> = ["Linda", "Nina", "Lola", "Omar", "Pearl", "Yuki", "Mei", "Luis"].iter().map(|n| (n.to_string(), CAST.iter().find(|x| x.0 == *n).unwrap().1)).collect();
        balance("soft", &mut who, &mut r); let nits = who.iter().filter(|x| x.1 == NIT).count(); assert!(nits <= 2, "{who:?}");
        assert_eq!(who.iter().filter(|x| ["Linda", "Yuki", "Mei"].contains(&x.0.as_str())).count(), 3, "recreational regulars keep their seats: {who:?}");
        let mut names = std::collections::HashSet::new(); assert!(who.iter().all(|x| names.insert(x.0.clone())), "no one twice");
        for t in ["soft", "mixed", "tough"] { for s in 0..200 { let mut r = Rng::new(s); let mut w: Vec<(String, usize)> = vec![]; while w.len() < 8 { let tk: Vec<String> = w.iter().map(|x| x.0.clone()).collect(); w.push(newcomer(t, &tk, &mut r)); } let before = w.clone(); balance(t, &mut w, &mut r); assert_eq!(w.len(), 8); if t != "tough" { assert!(w.iter().any(|x| x.1 == STATION), "{t} has no calling station: {before:?} -> {w:?}"); } if t == "soft" { assert!(w.iter().filter(|x| x.1 == NIT).count() <= 2, "{before:?} -> {w:?}"); } } }
    }
}
