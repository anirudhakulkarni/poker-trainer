// A spot is a full record of a decision: enough to replay it, grade it, explain it and drill it again.
use crate::{cards::*, game::*, icm, policy::*, ranges::*, rules, sim::*};
use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize)]
pub struct Spot { pub n: usize, pub btn: usize, pub sb: i32, pub bb: i32, pub ante: i32, pub drop: i32, pub stacks: Vec<i32>, pub profs: [u8; MX], pub names: Vec<String>, pub prize: Option<Prize>, pub pressure: f32, pub hero: usize, pub hole: [[u8; 2]; MX], pub board: [u8; 5], pub acts: Vec<Act> }
pub struct Built { pub g: G, pub rg: Ranges, pub start_g: G, pub start_rg: Ranges, pub street_acts: Vec<Act> }
impl Spot {
    pub fn fresh(&self) -> G { let mut g = G::new(self.n, self.btn, self.sb, self.bb, self.ante, self.drop, &self.stacks); g.hole = self.hole; g.board = self.board; g }
    pub fn build(&self) -> Built {
        let mut g = self.fresh(); let mut rg = Ranges::new(self.n); let mut sg = g; let mut sr = rg.clone(); let mut sa = vec![];
        for a in &self.acts { let st = g.street; rg.observe(&g, &self.profs, self.pressure, *a); g.apply(*a); if g.street != st { sg = g; sr = rg.clone(); sa.clear(); } else { sa.push(*a); } }
        Built { g, rg, start_g: sg, start_rg: sr, street_acts: sa }
    }
    /// Same decision with suits renamed, so a review tests the idea and not the memory of the picture.
    pub fn disguise(&self, r: &mut Rng) -> Spot {
        let mut p = [0u8, 1, 2, 3]; for i in 0..4 { let j = i + r.below(4 - i); p.swap(i, j); }
        let f = |c: u8| (c & !3) | p[(c & 3) as usize]; let mut s = self.clone();
        for h in s.hole.iter_mut() { for c in h.iter_mut() { *c = f(*c); } } for c in s.board.iter_mut() { *c = f(*c); } s
    }
}
pub const CONCEPTS: [(&str, &str, f32); 17] = [ // id, label, how often it comes up per 100 hands (measured in simulation)
    ("open", "Opening the pot", 40.0), ("limpers", "Playing over limpers", 37.0), ("vs_raise", "Facing a raise", 17.0), ("bb_defend", "Defending the big blind", 4.3), ("vs_3bet", "Facing a re-raise", 1.2),
    ("cbet", "Continuation bets, one opponent", 3.3), ("cbet_multi", "Continuation bets, several opponents", 3.1), ("stab", "Betting without the lead", 15.8), ("barrel", "Betting the turn", 5.6), ("river_bet", "Betting the river", 9.2),
    ("vs_flop_bet", "Facing a flop bet", 4.3), ("vs_turn_bet", "Facing a turn bet", 2.1), ("vs_river_bet", "Facing a river bet", 1.6), ("draws", "Playing draws", 0.9), ("vs_postflop_raise", "Facing a postflop raise", 0.4), ("shove", "Short stack: shove or fold", 0.0), ("vs_shove", "Facing an all-in before the flop", 0.1)];
pub fn concept(g: &G) -> &'static str {
    let i = g.turn; let c = ctx(g, &[0; MX], 0.0);
    if g.street == 0 {
        if g.raises > 0 && g.is_allin(g.cur_aggr as usize) { return "vs_shove"; }
        if c.short && g.raises == 0 { return "shove"; }
        return match g.raises { 0 if g.limpers == 0 => "open", 0 => "limpers", 1 if g.pos(i) == 8 => "bb_defend", 1 => "vs_raise", _ => "vs_3bet" };
    }
    if g.to_call() == 0 {
        if g.street == 3 { return "river_bet"; }
        return if g.aggr == i as i8 { if g.street == 2 { "barrel" } else if c.nopp == 1 { "cbet" } else { "cbet_multi" } } else { "stab" };
    }
    if g.raises >= 2 { return "vs_postflop_raise"; }
    let d = describe(g.hole[i], g.shown()); if g.street < 3 && d.draw.hit() > 0.15 && d.tier <= 2 { return "draws"; }
    ["", "vs_flop_bet", "vs_turn_bet", "vs_river_bet"][g.street as usize]
}
pub fn concept_label(id: &str) -> &'static str { CONCEPTS.iter().find(|c| c.0 == id).map(|c| c.1).unwrap_or("Other") }

#[derive(Clone, Serialize)]
pub struct Opt { pub kind: &'static str, pub to: i32, pub label: String, pub ev: f32, pub se: f32, pub foldout: f32, pub chart: Option<f32>, pub chosen: bool, pub best: bool, pub risky: bool, pub proven: bool, /// close by the table rule, but the simulated cost is above what the grade lets go
    #[serde(skip)] pub costly: bool, pub test: Option<rules::Test> }
#[derive(Clone, Serialize)]
pub struct OppView { pub seat: usize, pub name: String, pub prof: &'static str, pub pos: &'static str, pub beats: f32, pub parts: Vec<(String, f32)>, pub sample: Vec<(String, f32)>, pub beat: Vec<String>, pub beat_parts: Vec<(String, f32)> }
#[derive(Clone, Serialize)]
pub struct Grade { pub verdict: &'static str, pub loss: f32, pub money: String, pub err: &'static str, pub err_label: &'static str, pub concept: &'static str, pub concept_label: &'static str, pub headline: String, pub why: Vec<String>, pub nums: std::collections::BTreeMap<&'static str, String>, pub rule: String, pub opts: Vec<Opt>, pub eq: f32, pub need: f32, pub pot: i32, pub to_call: i32, pub hand: String, pub opps: Vec<OppView>, pub chart_key: Option<String>, pub chart: Option<Chart>, pub steps: Vec<(String, String)>, pub live: String, pub cmps: Vec<rules::Cmp>, pub reason: String, pub real: String, pub cost: String, pub bbv: i32, pub alt: Option<usize>, pub way: String, pub way_short: String, pub rule_id: &'static str, pub rule_play: String, pub exception: String, pub checked: bool, pub exact: Option<rules::Cmp>, pub chart_note: Option<String>, pub unpriced: bool, pub close: bool, pub agree: bool, pub unit: &'static str, pub hu: bool, pub street: u8 }

pub fn kind(a: Act, tc: i32) -> &'static str { match a { Act::Fold => "fold", Act::Call => if tc > 0 { "call" } else { "check" }, Act::To(_) => "raise" } }
pub fn money(g: &G, x: i32, cash: bool) -> String { let _ = g; if cash { format!("${x}") } else { format!("{x}") } }
pub fn label(g: &G, a: Act, cash: bool) -> String {
    let tc = g.to_call();
    match a { Act::Fold => "Fold".into(), Act::Call => if tc > 0 && tc >= g.stack[g.turn] { format!("Call all-in {}", money(g, tc, cash)) } else if tc > 0 { if g.street == 0 && g.raises == 0 { "Limp".into() } else { format!("Call {}", money(g, tc, cash)) } } else { "Check".into() },
        Act::To(x) => { let p = (x - g.cur) as f32 / (g.pot() + tc).max(1) as f32 * 100.0; if x >= g.max_to() { format!("All-in {}", money(g, x, cash)) } else if g.cur == 0 { format!("Bet {} ({:.0}% pot)", money(g, x, cash), p) } else { format!("Raise to {}", money(g, x, cash)) } } }
}
const TN: [&str; 7] = ["Nothing", "Ace-high", "Weak or middle pair", "Top pair", "Overpair", "Two pair, trips or set", "Straight or better"];
pub fn range_view(g: &G, w: &W, me: usize, seat: usize, names: &[String], profs: &[u8; MX]) -> OppView {
    let t = tb(); let b = g.shown(); let dead: u64 = b.iter().chain(g.hole[me].iter()).map(|c| bit(*c)).fold(0, |a, x| a | x);
    let mut parts: Vec<(String, f32)> = vec![]; let mut beats = 0.0; let mut tot = 0.0; let mut by = [0f32; 169]; let mut win = [0i32; 169];
    let mut acc = [0f32; 8]; let mut bac = [0f32; 8]; let mine = if b.len() >= 3 { eval(dead) } else { 0 }; let bm: u64 = b.iter().map(|c| bit(*c)).fold(0, |a, x| a | x);
    if b.len() >= 3 { for k in 0..NC { if t.mask[k] & dead == 0 { win[t.h169[k] as usize] += if eval(bm | t.mask[k]) > mine { 1 } else { -1 }; } } }
    for k in 0..NC { if t.mask[k] & dead != 0 || w[k] <= 0.0 { continue; } tot += w[k]; by[t.h169[k] as usize] += w[k];
        if b.len() >= 3 { let d = describe(t.combos[k], b); let i = if d.tier <= 1 && d.draw.hit() > 0.15 { 7 } else { d.tier as usize }; acc[i] += w[k]; let v = eval(bm | t.mask[k]); if v > mine { beats += w[k]; bac[i] += w[k]; }  } }
    let tot = f32::max(tot, 1e-9); // "straight or better" only where some two cards make a straight or a flush
    let run = b.len() >= 3 && t.mask.iter().any(|m| m & bm == 0 && matches!(eval(bm | m) >> 26, 4 | 5 | 8));
    if b.len() >= 3 { for i in [6, 5, 4, 3, 2, 7, 1, 0] { let f = acc[i] / tot; if f > 0.004 { parts.push((if i == 7 { "Draw, no pair".into() } else if i == 6 && !run { "Full house or better".into() } else { TN[i].to_string() }, f)); } } }
    let mut o: Vec<usize> = (0..169).filter(|i| by[*i] > 0.0).collect(); o.sort_by(|a, c| (by[*c] / h169_combos(*c) as f32).partial_cmp(&(by[*a] / h169_combos(*a) as f32)).unwrap());
    let mx = o.iter().map(|i| by[*i] / h169_combos(*i) as f32).fold(0.0, f32::max).max(1e-9);
    OppView { seat, name: names[seat].clone(), prof: PROFS[profs[seat] as usize].name, pos: POS[g.pos(seat)], beats: beats / tot, parts, sample: o.into_iter().map(|i| (h169_name(i), by[i] / h169_combos(i) as f32 / mx)).filter(|x| x.1 > 0.03).collect(), beat: (0..169).filter(|i| win[*i] > 0).map(h169_name).collect(), beat_parts: [6usize, 5, 4, 3, 2, 7, 1, 0].iter().filter(|i| bac[**i] / tot > 0.005).map(|i| (if *i == 7 { "a draw with higher cards".to_string() } else if *i == 6 && !run { "a full house or better".to_string() } else { ["higher cards", "ace-high", "a weak or middle pair", "top pair", "an overpair", "two pair, trips or a set", "a straight or better"][*i].to_string() }, bac[*i] / tot)).collect() }
}
pub const POS: [&str; 9] = ["UTG", "UTG+1", "MP", "LJ", "HJ", "CO", "BTN", "SB", "BB"];

pub fn analyse(s: &Spot, b: &Built, chosen: Option<Act>, sims: usize) -> Grade {
    let g = &b.g; let me = g.turn; let cash = s.prize.is_none(); let tc = g.to_call(); let pot = g.pot();
    let mut c = candidates(g); let ch = chosen.map(|a| g.clean(a)); if let Some(a) = ch { if !c.contains(&a) { c.push(a); } }
    let r = rollout(g, &b.rg, &s.profs, &s.prize, s.pressure, &c, sims, 0x5eed ^ s.hole[me][0] as u64 * 977 ^ pot as u64);
    let h = tb().h169[tb().idx[g.hole[me][0] as usize][g.hole[me][1] as usize] as usize] as usize;
    let cx = ctx(g, &s.profs, 0.0); let made: Option<Chart> = nash_chart(g, s); let stat: Option<&'static Chart> = if g.street > 0 || made.is_some() || (g.raises > 0 && g.is_allin(g.cur_aggr as usize)) { None } else if cx.short && g.raises > 0 && !cash { charts().get("SHORT:RAISED") } else if !cash && tc > 0 && g.raises == 0 && g.limpers > 0 && g.stack[me] + g.bet[me] <= 12 * g.bb { charts().get("SHORT:LIMPED") } else { chart_for(g, me, cx.resp) };
    let deep = (g.eff_to() - g.bet[me]) as f32 / tc.max(1) as f32; let limp = stat.and_then(|c| over_limp(g, c)); let made = made.or_else(|| limp.as_ref().or(stat).filter(|c| g.raises > 0 && deep < 15.0 && !c.key.starts_with("SHORT")).map(shallow)).or(limp.clone()).or_else(|| stat.filter(|c| cash && short_open(c, g.eff_to() as f32 / g.bb as f32)).map(|c| no_connectors(c)));
    let chart: Option<&Chart> = made.as_ref().or(stat); let mut r = r; if g.street == 0 && tc > 0 { r.eq = eq_in(g, &b.rg, 12_000); }
    let cf = |a: Act| chart.map(|c| match a { Act::Fold => if tc == 0 { 0.0 } else { (1.0 - c.raise[h] - c.call[h]).max(0.0) }, Act::Call => if tc > 0 && tc >= g.stack[me] { c.call[h].max(c.raise[h]) } else { c.call[h] }, Act::To(x) => if (c.key.starts_with("NASH") || c.key.starts_with("SHORT")) && x < g.eff_to() { 0.0 } else { c.raise[h] } });
    // convert prize money to big blinds of chips so losses are comparable across formats
    if tc == 0 { let z = r.evs.iter().find(|e| e.act == Act::Call).map(|e| e.ev).unwrap_or(0.0); if z < 0.0 { for e in r.evs.iter_mut() { e.ev -= z; } } }
    let to_bb = match &s.prize { None => 1.0, Some(p) => { let t: i32 = s.stacks.iter().sum::<i32>() + p.others.iter().sum::<i32>(); (t as f64 / p.pool / s.bb as f64) as f32 } };
    let ev: Vec<f32> = r.evs.iter().map(|e| e.ev * to_bb).collect(); let pbb = pot as f32 / g.bb as f32; let tol = (0.015 * pbb).max(0.12);
    let mut best = r.best; let mut note = None;
    let mut agree = true;
    if chart.is_some() { // Before the flop the chart decides. The simulation plays later streets better than a learner can, so it flatters weak hands.
        let std = if chart.unwrap().key.starts_with("NASH") || chart.unwrap().key.starts_with("SHORT") { i32::MAX } else { std_raise(g).0 }; let near = |a: Act| if let Act::To(x) = a { -(x as i64 - std as i64).abs() } else { 0 };
        let top = (0..c.len()).max_by(|a, d| (cf(c[*a]).unwrap(), near(c[*a]) as f32).partial_cmp(&(cf(c[*d]).unwrap(), near(c[*d]) as f32)).unwrap()).unwrap();
        if kind(c[top], tc) != kind(c[best], tc) && cf(c[best]).unwrap() < 0.4 && ev[best] - ev[top] > 0.15 { agree = false;
            note = Some(if kind(c[best], tc) == "fold" { if g.raises > 0 { "The simulation slightly prefers folding here. The gap is small, so follow the chart.".to_string() } else { "The simulation slightly prefers folding here, because these opponents call so often that raising wins the blinds less. The gap is small, so follow the chart.".to_string() } } else { format!("Against these opponents the simulation likes {} a little more. Don't copy that yet: it assumes near-perfect play after the flop, and this hand gets hard to play.", match kind(c[best], tc) { "raise" => "raising", "check" => "checking", _ => if g.raises == 0 { "limping" } else { "calling" } }) }); }
        best = top;
    }
    // After the flop the rulebook is the answer. When the full simulation disagrees by real money, that's shown as a side note and never as a mistake.
    let mut dec = if g.street > 0 { Some(rules::decide(g, &s.profs, &s.names, s.pressure, cash)) } else { None };
    if let Some(d) = dec.as_mut() { if d.id == "B1" && g.street == 3 && rules::plays_board(g.hole[me], g.shown()) && !rules::board_unbeatable(g.shown()) { let x = (r.eq * 100.0).round() as i32; let ok = x >= d.need; d.have = x; d.kind = if ok { "call" } else { "fold" };
        if let Some(k) = d.cmps.iter_mut().rev().find(|k| k.id == "B1") { k.lv = if x < 5 { "under 5%".to_string() } else { format!("{x}%") }; k.op = if ok { "≥" } else { "<" }; k.then = if ok { "Call".into() } else { "Fold".into() }; k.left = if x < 5 { "Your share of the pot" } else { "Your share of the pot about" }.into(); k.parts = vec![("Your estimated share against the hands they'd bet this way, counting a tie as a split (the app's count)".into(), k.lv.clone())]; } } } let ri = dec.as_ref().map(|d| rules::pick(g, d, &c)); let slack = (0.06 * pbb).max(1.5);
    // A bluff that only looks best because simulated players fold isn't taught as the answer. The rulebook stands and the bet is marked.
    let mut risky = vec![false; c.len()];
    if let (Some(i), Some(d)) = (ri, &dec) { if d.kind != "raise" { let opp = (1..g.n).map(|k| (me + k) % g.n).filter(|j| !g.is_folded(*j)); let who: Vec<usize> = opp.collect(); let top = ev.iter().enumerate().filter(|(j, _)| kind(c[*j], tc) != "raise").map(|x| *x.1).fold(f32::MIN, f32::max);
        for j in 0..c.len() { if kind(c[j], tc) == "raise" && ev[j] > top { let w: (f32, f32) = who.iter().map(|o| { let x = reply(g, &b.rg, &s.profs, s.pressure, c[j], *o); (x.worse, x.better) }).fold((0.0, 0.0), |a, x| (a.0 + x.0, a.1 + x.1)); risky[j] = w.0 <= w.1; } }
        if risky[best] { best = (0..c.len()).filter(|j| !risky[*j]).max_by(|x, y| ev[*x].partial_cmp(&ev[*y]).unwrap()).unwrap_or(i); } } }
    // Checking a hand that worse hands would pay is never taught as better than betting it.
    if let (Some(i), Some(d)) = (ri, &dec) { if d.id == "C1" && kind(c[best], tc) == "check" { let w = (0..g.n).filter(|j| *j != me && !g.is_folded(*j)).map(|o| reply(g, &b.rg, &s.profs, s.pressure, c[i], o)).fold((0.0, 0.0), |a, x| (a.0 + x.worse, a.1 + x.better)); if w.0 >= w.1 { best = i; } } }
    if let (Some(i), Some(d)) = (ri, &dec) { let z = rules::see(g, &s.profs); let b_ = kind(c[best], tc);
        if d.kind == "call" && b_ == "fold" && z.outs >= 8 && !z.allin { best = i; } // it doesn't count what a hidden draw wins when it hits
        let price = tc as f32 / (g.pot_for_me() + tc) as f32;
        if d.kind == "call" && b_ == "fold" && r.eq >= price { best = i; } // you win often enough for the price, so never teach a fold
        if d.kind == "fold" && b_ == "call" && z.outs < 8 && r.eq + 0.02 < price { best = i; } // short of the price with little to hit
        if d.kind == "check" && b_ == "raise" { let small = (0..c.len()).filter(|j| kind(c[*j], tc) == "raise").min_by_key(|j| if let Act::To(x) = c[*j] { x } else { i32::MAX }).unwrap_or(i); best = if ev[small] > ev[i] { small } else { i }; }
        if d.kind == "fold" && b_ == "call" && z.outs < 8 && z.who == 0 && (z.raised || g.street >= 2 && z.size == 2) { risky[best] = true; best = i; } } // quiet players' big late bets are stronger than simulated ones
    let wrong_side = dec.as_ref().map(|d| { let price = tc as f32 / (g.pot_for_me() + tc).max(1) as f32; tc > 0 && (d.kind == "call" && r.eq + 0.02 < price || d.kind == "fold" && r.eq > price + 0.03) }).unwrap_or(false);
    let exc = ri.map(|i| kind(c[i], tc) != kind(c[best], tc) && ev[best] - ev[i] > if wrong_side { (0.02 * pbb).max(0.5) } else { slack }).unwrap_or(false); let alt = if exc { Some(best) } else { None }; if let Some(i) = ri { best = i; }
    if g.street == 0 && chart.is_none() && kind(c[best], tc) == "raise" { let big = ["AA", "KK", "QQ", "AKs", "AKo"].contains(&h169_name(h).as_str()); if !big { best = (0..c.len()).filter(|j| kind(c[*j], tc) != "raise").max_by(|x, y| ev[*x].partial_cmp(&ev[*y]).unwrap()).unwrap_or(best); } }
    // an all-in before the flop: the price against what they'd have, judged from how they got there
    let ai = if g.street == 0 && chart.is_none() && tc > 0 && g.cur_aggr >= 0 { Some(rules::all_in(g, &s.profs, h)) } else { None };
    if let Some(x) = &ai { let at = |k: &str| (0..c.len()).find(|i| kind(c[*i], tc) == k); if !x.calls() { if let Some(i) = at("fold") { best = i; } } else if kind(c[best], tc) == "fold" { if let Some(i) = at("call") { best = i; } } }
    // does this option beat the rule's play by more than the simulation's margin of error (95%)? The error is for the paired difference.
    let proven = |i: usize| { let se = if i == r.best { r.evs[best].d_se } else if best == r.best { r.evs[i].d_se } else { r.evs[i].d_se.max(r.evs[best].d_se) } * to_bb; i != best && ev[i] - ev[best] - 1.96 * se >= 0.0 };
    let ci = ch.map(|a| c.iter().position(|x| *x == a).unwrap());
    // HAVE and NEED within 5 points after the flop: never "way off". Folding or calling is fine unless the simulated cost is above the tolerance (agreed with Codex, 2026-12-24).
    let tight = g.street > 0 && tc > 0 && dec.as_ref().map(|d| (d.have - d.need).abs() <= 5).unwrap_or(false);
    let coin = g.street > 0 && { let z = rules::see(g, &s.profs); z.allin && g.street == 1 && z.cls <= 1 && z.outs > 0 };
    // a draw that needs later winnings may be folded, and so may a coin-flip all-in: those cost nothing whatever the simulation says
    let excused = |i: usize| dec.as_ref().map(|d| d.later > 0 && kind(c[i], tc) == "fold" || coin && kind(c[i], tc) != "raise" && (d.have - d.need).abs() <= 2).unwrap_or(false);
    let costly = |i: usize| tight && dec.as_ref().map(|d| d.kind != "raise").unwrap_or(false) && kind(c[i], tc) != "raise" && kind(c[i], tc) != kind(c[best], tc) && !excused(i) && !alt.map(|a| kind(c[a], tc) == kind(c[i], tc)).unwrap_or(false) && ev[best] - ev[i] - r.evs[i].d_se * to_bb > slack;
    let (mut verdict, mut loss, mut err, mut el) = ("", 0.0, "", ""); let mut unpriced = false;
    let close = false;
    if let Some(i) = ci {
        loss = (ev[best] - ev[i] - r.evs[i].d_se * to_bb).max(0.0);
        if close && (kind(c[i], tc) == "fold" || kind(c[i], tc) == kind(c[best], tc)) { loss = 0.0; }
        let f = cf(c[i]).unwrap_or(0.0); if f >= 0.4 { loss = 0.0; }
        // off the chart: a mistake even when the simulation can't price it. 0.15bb only marks it for tracking and is never shown as a cost.
        let off = chart.is_some() && f < 0.1 && kind(c[i], tc) != kind(c[best], tc); if off && loss <= tol { loss = 0.15; unpriced = true; }
        let same = kind(c[i], tc) == kind(c[best], tc);
        if let Some(x) = &ai { let (a, b) = (kind(c[i], tc), kind(c[best], tc)); if a != b && a != "raise" { if x.close { loss = 0.0; } else if loss <= tol { loss = 0.15; unpriced = true; } } }
        let thin = dec.as_ref().map(|d| d.id == "C1" && { let sn = rules::see(g, &s.profs); rules::thin(&sn) || rules::maniac_turn(g, &s.profs, &sn) || rules::river_nokicker(g, &sn) || rules::regular_flop(g, &s.profs, &sn) }).unwrap_or(false) && kind(c[i], tc) == "check";
        let failed = dec.as_ref().map(|d| d.id == "C2" && d.kind == "raise" && Some(i) != ri && if let Act::To(x) = c[i] { let (f, p, _) = rules::bluff(g, &s.profs, &s.names, x - g.bet[me]); f < p + rules::MARGIN } else { false }).unwrap_or(false);
        let near = dec.as_ref().map(|d| tc > 0 && d.kind != "raise" && kind(c[i], tc) != "raise" && (d.have - d.need).abs() <= 5 || d.kind == "raise" && tc > 0 && kind(c[i], tc) == "call").unwrap_or(false);
        let second = dec.as_ref().map(|d| d.why_not == "medium" && rules::second_ok(&rules::see(g, &s.profs))).unwrap_or(false) && if let Act::To(x) = c[i] { (x - g.bet[me]) as f32 <= 0.45 * g.pot() as f32 } else { false };
        let drew = dec.as_ref().map(|d| d.why_not == "draw" && rules::draw_ok(&rules::see(g, &s.profs))).unwrap_or(false) && if let Act::To(x) = c[i] { (x - g.bet[me]) as f32 <= 0.45 * g.pot() as f32 && proven(i) } else { false };
        let hedge = excused(i) || dec.as_ref().map(|d| d.payer && matches!(c[i], Act::To(x) if (x - g.bet[me]) as f32 >= 0.6 * g.pot() as f32)).unwrap_or(false); // two thirds is fine where the full pot is best
        if g.street > 0 { if Some(i) == ri || hedge || thin || second || drew || alt.map(|a| kind(c[a], tc) == kind(c[i], tc)).unwrap_or(false) || near && loss <= (0.06 * pbb).max(1.5) || same && !failed && loss <= (0.08 * pbb).max(1.0) { loss = 0.0; } else if (!same || failed) && loss <= tol { loss = 0.15; unpriced = true; } }
        if loss <= tol && !unpriced { loss = 0.0; } else {
            let strong = r.eq > 0.5 || (g.live() > 2 && r.eq > 1.3 / g.live() as f32);
            (err, el) = match (kind(c[i], tc), kind(c[best], tc)) { ("raise", "raise") => ("size", "Wrong size"), ("call", "fold") => ("loose_call", "Called too much"), ("raise", "fold") => ("loose_raise", "Too aggressive"), ("fold", _) => ("overfold", "Folded too much"),
                (_, "raise") => if strong { ("missed_value", "Missed value") } else { ("missed_bluff", "Missed a bluff") }, ("raise", _) => if strong { ("thin", "Bet when checking or calling was better") } else { ("bad_bluff", "Bluffed the wrong spot") }, _ => ("other", "Wrong play") };
        }
        if g.street == 0 && !err.is_empty() { el = match (kind(c[i], tc), kind(c[best], tc)) { ("fold", _) => "Folded too much", ("call", "fold") => if g.raises == 0 { "Played a hand that should be folded" } else { "Called too much" }, ("raise", "fold") => "Raised a hand that should be folded", (_, "raise") => "Should have raised", ("raise", "call") => "Raised when calling was better", _ => el }; if err == "missed_bluff" { err = "missed_value"; } }
        verdict = if loss == 0.0 { if i == best || f >= 0.4 || same && g.street == 0 { "best" } else { "good" } } else if loss <= (0.04 * pbb).max(0.6) { "inaccuracy" } else if loss <= (0.12 * pbb).max(2.5) { "mistake" } else { "blunder" };
    }
    let opps: Vec<OppView> = (0..g.n).filter(|i| *i != me && !g.is_folded(*i) && (g.street > 0 || g.acted >> i & 1 == 1 || g.cur_aggr == *i as i8)).map(|i| range_view(g, &b.rg.w[i], me, i, &s.names, &s.profs)).collect();
    let need = tc as f32 / (g.pot_for_me() + tc).max(1) as f32; let d = describe(g.hole[me], g.shown()); let cn = concept(g);
    let opts: Vec<Opt> = (0..c.len()).map(|i| Opt { kind: kind(c[i], tc), to: if let Act::To(x) = c[i] { x } else { 0 }, label: label(g, c[i], cash), ev: r.evs[i].ev, se: r.evs[i].d_se, foldout: r.evs[i].foldout, chart: cf(c[i]), chosen: Some(i) == ci, best: i == best, risky: risky[i] && i != best, proven: proven(i), costly: costly(i), test: None }).collect();
    let dec_have: Option<(i32, i32)> = dec.as_ref().filter(|d| tc > 0 && d.need > 0).map(|d| (d.have, d.need)).or_else(|| ai.as_ref().map(|x| (x.have, x.need)));
    let mut gr = Grade { live: String::new(), verdict, loss, money: if cash { format!("${:.2}", loss * g.bb as f32) } else { format!("${:.2} of prize money", loss / to_bb) }, err, err_label: el, concept: cn, concept_label: concept_label(cn), headline: String::new(), why: vec![], nums: Default::default(), rule: String::new(), opts, eq: r.eq, need, pot, to_call: tc, hand: if g.street > 0 { rules::real_name(g.hole[me], g.shown()) } else { d.label }, opps, chart_key: chart.map(|c| c.key.clone()), chart: made.clone(), steps: vec![], cmps: vec![], reason: String::new(), real: if g.street > 0 { rules::real_name(g.hole[me], g.shown()) } else { String::new() }, cost: String::new(), bbv: g.bb, alt, way: String::new(), way_short: String::new(), rule_id: "", rule_play: String::new(), exception: String::new(), checked: true, exact: None, chart_note: note, unpriced, close, agree, unit: if cash { "bb" } else { "$" }, hu: g.live() == 2 && g.street > 0, street: g.street };
    // called far too cheaply, or folded far too easily: the rule and the full count both say so, by a wide margin
    if let (true, None, Some(i)) = (tc > 0 && !tight, chart, ci) { let price = tc as f32 / (g.pot_for_me() + tc).max(1) as f32; let gap = r.eq - price; let (k, b_) = (kind(c[i], tc), kind(c[best], tc)); let p = |x: f32| (x * 100.0).round() as i32; let street = ["preflop", "flop", "turn", "river"][g.street as usize];
        let (hv, nd) = dec_have.unwrap_or((p(r.eq), p(price)));
        if k == "call" && b_ == "fold" && gap <= -0.10 { gr.way = format!("Way off on the price: {} is far below the {nd}% you need.", if hv < 5 { "under 5%".into() } else { format!("{hv}%") }); gr.way_short = format!("P|{street}|called|{}|{}", p(price), p(r.eq)); }
        if k == "fold" && b_ != "fold" && gap >= 0.15 { gr.way = if hv >= nd { format!("Way off on the price: {hv}% is far above the {nd}% you need.") } else { "Way off on the price: you had plenty for this call.".into() }; gr.way_short = format!("P|{street}|folded|{}|{}", p(price), p(r.eq)); }
        if !gr.way_short.is_empty() && gr.verdict != "blunder" { gr.verdict = if gap.abs() >= 0.2 { "blunder" } else { "mistake" }; } }
    // just calling with a hand well inside the raising range: the simulation barely minds, but it's a habit that costs a beginner a lot
    if let (Some(c_), Some(i)) = (chart, ci) { if g.raises == 0 && tc > 0 && kind(c[i], tc) == "call" && kind(c[best], tc) == "raise" && rules::way_off(c_, h, false).is_some() { if gr.verdict != "blunder" { gr.verdict = "mistake"; } gr.way = format!("{} is one of the best hands you can have here, so build the pot now.", h169_name(h)); gr.way_short = format!("{}|{}|only limped", h169_name(h), POS[g.pos(me)]); } }
    // miles from the chart, not a borderline slip: always a big mistake, whatever the simulation says it cost
    if let (Some(c_), Some(i)) = (chart, ci) { let k = kind(c[i], tc); if k != "check" && k != kind(c[best], tc) && gr.loss > 0.0 { if let Some((share, rank)) = rules::way_off(c_, h, k != "fold") { let p = |x: f32| format!("{}%", (x * 100.0).round().max(1.0)); let nm = h169_name(h);
        gr.verdict = "blunder"; gr.way = if k == "fold" { format!("Way off. You'd play about the top {} of hands here, and {nm} is in the top {}.", p(share), p(rank)) } else { format!("Way off. You'd play about the top {} of hands here, and you have to go down to about the top {} to reach {nm}.", p(share), p(rank)) }; gr.way_short = format!("{nm}|{}|{}", POS[g.pos(me)], match k { "fold" => "folded", "raise" => if g.raises > 0 { "re-raised" } else { "raised" }, _ => if g.raises > 0 { "called a raise" } else { "limped" } }); } } }
    crate::explain::explain(&mut gr, g, s, &b.rg, &r, best, ci, &c, h, sims, chart, dec, ri, exc); gr
}

/// Explains one square of the range chart: how many ways remain, what it would be, and what each of their actions says about it.
pub fn why_hand(s: &Spot, seat: usize, h: usize) -> serde_json::Value {
    use serde_json::json; let t = tb(); let b = s.build(); let me = s.hero; let g = &b.g; let nm = h169_name(h); let who = &s.names[seat];
    let seen: u64 = g.shown().iter().chain(g.hole[me].iter()).map(|c| bit(*c)).fold(0, |a, x| a | x); let all = h169_combos(h); let ks: Vec<usize> = (0..NC).filter(|k| t.h169[*k] as usize == h && t.mask[*k] & seen == 0).collect();
    let w = &b.rg.w[seat]; let tot: f32 = (0..NC).filter(|k| t.mask[*k] & seen == 0).map(|k| w[k]).sum::<f32>().max(1e-9); let share = ks.iter().map(|k| w[*k]).sum::<f32>() / tot; let mut lines: Vec<String> = vec![];
    let avg = (0..NC).filter(|k| t.mask[*k] & seen == 0).count() as f32; let fair = ks.len() as f32 / avg;
    let (ra, rb) = { let (r, c) = (h / 13, h % 13); (12 - r.min(c) as u8, 12 - r.max(c) as u8) };
    if ks.is_empty() { return json!({"title": format!("{nm} is impossible"), "lines": [format!("The cards it needs are already on the board or in your hand.")], "steps": []}); }
    if g.street > 0 {
        let d = describe(t.combos[ks[0]], g.shown()); let bm: u64 = g.shown().iter().map(|c| bit(*c)).fold(0, |a, x| a | x); let mine = eval(seen); let up = ks.iter().filter(|k| eval(bm | t.mask[**k]) > mine).count(); let eqn = ks.iter().filter(|k| eval(bm | t.mask[**k]) == mine).count();
        let l = &d.label; let art = if l.starts_with("nut ") { "the " } else if ["overpair", "open-ended"].iter().any(|x| l.starts_with(x)) { "an " } else if ["set", "straight", "flush", "full", "small", "gutshot"].iter().any(|x| l.starts_with(x)) { "a " } else { "" };
        lines.push(format!("It would be {art}{l} and {}.", if up * 2 > ks.len() { "beat your hand" } else if eqn * 2 > ks.len() { "tie with your hand" } else { "lose to your hand" }));
    }
    if ks.len() < all { let cnt = |r: u8| g.shown().iter().chain(g.hole[me].iter()).filter(|c| **c >> 2 == r).count(); let mut v = vec![]; for r in if ra == rb { vec![ra] } else { vec![ra, rb] } { let n = cnt(r); if n > 0 { v.push(format!("{} {}{}", ["", "one", "two", "three", "four"][n.min(4)], rname(r), if n > 1 { if r == 4 { "es" } else { "s" } } else { "" })); } }
        lines.push(format!("There {} {} way{} to hold it instead of {all}, because you can already see {}.", if ks.len() == 1 { "is only" } else { "are" }, ks.len(), if ks.len() == 1 { "" } else { "s" }, v.join(" and "))); }
    else { lines.push(format!("There are {all} ways to hold it. Offsuit hands have 12, pairs 6 and suited hands 4.")); }
    // replay their decisions
    let mut g = s.fresh(); let mut steps = vec![]; let mut low: Option<(f32, String)> = None;
    for a in &s.acts { if g.turn == seat { let c = ctx(&g, &s.profs, s.pressure); let pr = &PROFS[s.profs[seat] as usize]; let a = g.clean(*a);
            let pct = if g.street > 0 { board_pct(g.shown()) } else { vec![] }; let mut q = 0.0; for k in &ks { let d = if g.street == 0 { preflop(&g, &c, pr, h) } else { postflop(&g, &c, pr, pct[*k], &draws(t.combos[*k], g.shown())) }; q += match a { Act::Fold => d.fold, Act::Call => d.call, Act::To(_) => d.r.iter().sum::<f32>() }; } let q = q / ks.len() as f32;
            let did = match a { Act::Fold => "fold", Act::Call => if g.to_call() == 0 { "check" } else if g.street == 0 && g.raises == 0 { "limp" } else { "call" }, Act::To(_) => if g.cur == 0 { "bet" } else { "raise" } }; let st = ["before the flop", "on the flop", "on the turn", "on the river"][g.street as usize];
            steps.push(json!({"t": format!("{} {st}", match did { "fold" => "Folded", "check" => "Checked", "limp" => "Limped", "call" => "Called", "bet" => "Bet", _ => "Raised" }), "p": q})); if low.as_ref().map(|l| q < l.0).unwrap_or(true) { low = Some((q, format!("{did} {st}"))); } }
        g.apply(*a); }
    let rel = share / fair.max(1e-9); let dens = |x: usize| (0..NC).filter(|k| t.h169[*k] as usize == x && t.mask[*k] & seen == 0).map(|k| w[k]).sum::<f32>() / h169_combos(x) as f32; let top = (0..169).map(dens).fold(0.0, f32::max).max(1e-9); let r = dens(h) / top;
    let word = if r > 0.66 { "very likely" } else if r > 0.33 { "fairly likely" } else if r > 0.03 { "possible" } else { "unlikely" }; let one = if share >= 0.1 { format!("{:.0}%", share * 100.0) } else if share >= 0.001 { format!("{:.1}%", share * 100.0) } else { "under 0.1%".into() };
    if let Some((q, d)) = low { if q < 0.45 { lines.push(format!("A {} would {d} with it only about {:.0}% of the time, so it mostly drops out.", PROFS[s.profs[seat] as usize].noun(), (q * 100.0).max(1.0))); } else if rel > 1.0 { lines.push(format!("Everything {who} did fits this hand.")); } }
    json!({"title": format!("{nm} is {word}: {one} of {who}'s hands"), "lines": lines, "steps": steps})
}

/// Short stacks in tournaments: the exact shove-or-fold answer, with prize money included.
pub fn nash_chart(g: &G, s: &Spot) -> Option<Chart> {
    let pz = s.prize.as_ref()?; let me = g.turn; if g.street > 0 || g.n < 2 { return None; } let cx = ctx(g, &s.profs, 0.0); let first = (g.bb_seat() + 1) % g.n; let order: Vec<usize> = (0..g.n).map(|k| (first + k) % g.n).collect(); let at = |x: usize| order.iter().position(|y| *y == x).unwrap();
    let st: Vec<f64> = order.iter().map(|i| s.stacks[*i] as f64).collect(); let mine = s.stacks[me] as f64 / s.bb as f64; let shove = g.raises == 0 && g.limpers == 0 && at(me) < g.n - 1 && (cx.short || mine <= 13.0); let call = g.raises == 1 && g.callers == 0 && g.limpers == 0 && g.opener >= 0 && g.is_allin(g.opener as usize) && g.cur <= 16 * s.bb; if !shove && !call { return None; }
    let p = icm::push_fold(&st, s.sb as f64, s.bb as f64, s.ante as f64, &pz.pay, 70); let mut c = if shove { let mut c = Chart::new("NASH:SHOVE", &format!("Shove or fold with {:.0} big blinds", mine.max(1.0)), "Exact shove-or-fold equilibrium with prize money"); c.raise = p.push[at(me)].clone(); c } else { let mut c = Chart::new("NASH:CALL", "Calling an all-in", "Exact shove-or-fold equilibrium with prize money"); c.call = p.call[at(g.opener as usize)][at(me)].clone(); c };
    for v in c.raise.iter_mut().chain(c.call.iter_mut()) { if *v < 0.12 { *v = 0.0 } else if *v > 0.88 { *v = 1.0 } } Some(c)
}

/// Small pairs and suited connectors rarely hit, so they need deep stacks to pay off: 15 times the call.
pub fn speculative(h: usize) -> bool { let (r, q) = (h / 13, h % 13); if r == q { r >= 5 } else { q > r && r >= 2 && q - r <= 2 } }
/// Under 70 big blinds the small suited connectors stop being opens before the button. The short-stack book charts drop them, and at 50 big blinds they lost
/// in the simulation too (hijack 76s-54s: -1.0 and -0.7bb on the easy and mixed tables), although those opponents flatter every hand you play (`poker-trainer pre`, 2026-12-23).
const SMALL_SC: [&str; 3] = ["76s", "65s", "54s"];
fn short_open(c: &Chart, bb: f32) -> bool { bb < 70.0 && ["RFI:MP", "RFI:LJ", "RFI:HJ", "RFI:CO"].contains(&c.key.as_str()) }
fn no_connectors(c: &Chart) -> Chart { let mut x = c.clone(); for n in SMALL_SC { x.raise[h169_parse(n).unwrap()] = 0.0; } x.key = format!("{}~50", c.key); x.title = format!("{}. With less than 70 big blinds, small suited connectors fold", c.title); x }
/// Against a wide raise (a late seat against the big blind, or a maniac) the better of those hands also win without hitting, so only the small ones and the weak
/// offsuit connectors drop out. No suited hand folds while its offsuit version calls (agreed with Codex, 2026-12-25).
const WIDE: [&str; 4] = ["VSR:BB:CO", "VSR:BB:BTN", "VSR:BB:SB", "VSRM:ANY"];
fn too_short(key: &str, h: usize) -> bool { let (r, q) = (h / 13, h % 13); if !WIDE.contains(&key) { speculative(h) } else if r == q { r >= 8 } else if q > r { r >= 6 } else { ["JTo", "J9o", "T9o", "98o"].contains(&h169_name(h).as_str()) } }
/// Would the chart call this hand with deeper stacks?
pub fn stack_folds(c: &Chart, h: usize) -> bool { c.key.ends_with("~S") && charts().get(c.key.split('~').next().unwrap()).map(|b| b.call[h] > c.call[h]).unwrap_or(false) }
pub fn shallow(c: &Chart) -> Chart { let mut x = c.clone(); x.key = format!("{}~S", c.key); x.title = format!("{}. Stacks are under 15 times the call, so {}", c.title, if WIDE.contains(&c.key.as_str()) { "small pairs, small suited hands and weak offsuit connectors don't just call" } else { "don't just call with small pairs and suited connectors" }); for h in 0..169 { if too_short(&c.key, h) { x.call[h] = 0.0; } } x }
/// A late raise over a limper is stronger than a first-in steal, so the big blind uses the chart for a raise from the hijack (agreed with Codex, 2026-12-25).
/// Tight raisers and maniacs already have charts of their own.
pub fn over_limp(g: &G, c: &Chart) -> Option<Chart> { if g.raises != 1 || g.limpers == 0 || !WIDE[..3].contains(&c.key.as_str()) { return None; } let mut x = charts()["VSR:BB:HJ"].clone(); x.key = "VSR:BB:HJ~L".into(); x.title = "BB facing a raise over a limper. It's stronger than a first-in steal, so use the chart for a raise from the hijack".into(); Some(x) }

#[cfg(test)]
mod review_dump {
    /// With less than 70 big blinds, 76s to 54s fold from the middle seats. At 70 or more, on the button, and for every other hand, nothing changes.
    #[test]
    fn short_stacks_drop_small_connectors() {
        use super::*; let mut seen = 0;
        for (seat, name) in [(2usize, "MP"), (3, "LJ"), (4, "HJ"), (5, "CO"), (6, "BTN")] { for bb in [50, 69, 70, 100] { for (hand, cards) in [("76s", [20u8, 16]), ("54s", [12, 8]), ("ATs", [48, 32])] {
            let cards = { let t = crate::cards::tb(); let want = crate::cards::h169_parse(hand).unwrap(); let k = (0..crate::cards::NC).find(|k| t.h169[*k] as usize == want).unwrap(); let _ = cards; t.combos[k] };
            let mut hole = [[0u8; 2]; MX]; let mut free = (0..52u8).filter(|c| !cards.contains(c)); for h in hole.iter_mut().take(9) { *h = [free.next().unwrap(), free.next().unwrap()]; } let board = std::array::from_fn(|_| free.next().unwrap());
            let probe = G::new(9, 0, 1, 2, 0, 7, &[bb * 2; 9]); let me = (0..9).find(|i| probe.pos(*i) == seat).unwrap(); hole[me] = cards; let folds = (0..9).filter(|i| probe.pos(*i) < seat).count();
            let s = Spot { n: 9, btn: 0, sb: 1, bb: 2, ante: 0, drop: 7, stacks: vec![bb * 2; 9], profs: [0; MX], names: vec!["X".into(); 9], prize: None, pressure: 0.0, hero: me, hole, board, acts: vec![Act::Fold; folds] };
            let b = s.build(); assert_eq!(b.g.turn, me); let g = analyse(&s, &b, None, 2400); let raise = g.opts.iter().find(|o| o.best).unwrap().kind == "raise"; let key = g.chart_key.clone().unwrap(); seen += 1;
            let short = bb < 70 && seat < 6; assert_eq!(key.ends_with("~50"), short, "{name} {bb} {key}"); if hand == "ATs" { assert!(raise, "{name} {bb} ATs"); } else if short { assert!(!raise, "{name} {bb} {hand}"); } else if seat == 6 { assert!(raise, "{name} {bb} {hand}"); } } } }
        assert_eq!(seen, 60);
    }
    /// Under 15 times the call: against wide raises only the small hands drop out, and never a suited hand whose offsuit version calls. Other charts keep the full filter.
    #[test]
    fn short_stack_filter_keeps_suited_above_offsuit() {
        use super::*; let at = |c: &Chart, n: &str| { let h = h169_parse(n).unwrap(); c.raise[h] + c.call[h] };
        for k in WIDE { let base = &charts()[k]; let c = shallow(base); for r in 0..13 { for q in r + 1..13 { let (s, o) = (r * 13 + q, q * 13 + r); assert!(c.raise[s] + c.call[s] + 0.01 >= c.raise[o] + c.call[o], "{k}: {} folds, {} calls", h169_name(s), h169_name(o)); } }
            for n in ["88", "77", "QJs", "JTs"] { assert_eq!(at(&c, n), at(base, n), "{k} {n}"); assert!(at(&c, n) > 0.9, "{k} {n}"); }
            for n in ["66", "22", "87s", "76s", "54s", "JTo", "T9o", "98o"] { let h = h169_parse(n).unwrap(); assert_eq!(c.call[h], 0.0, "{k} {n}"); } assert_eq!(c.raise, base.raise); }
        let c = shallow(&charts()["VSR:BB:BTN"]); assert!(at(&c, "T9s") > 0.9 && at(&c, "98s") > 0.9 && stack_folds(&c, h169_parse("66").unwrap()) && !stack_folds(&c, h169_parse("88").unwrap()));
        for (k, base) in charts().iter().filter(|x| x.0.starts_with("VSR") && !WIDE.contains(&x.0.as_str())) { let c = shallow(base); for h in 0..169 { assert_eq!(c.call[h], if speculative(h) { 0.0 } else { base.call[h] }, "{k} {}", h169_name(h)); } }
    }
    /// A small-blind raise over a limper uses the chart for a hijack raise; the same raise with nobody in keeps its own.
    #[test]
    fn a_raise_over_a_limper_is_respected() {
        use super::*; let p = PROFS.iter().position(|p| p.resp > 0.35 && p.resp <= 0.75).unwrap() as u8;
        for (stack, limp, want) in [(400, true, "VSR:BB:HJ~L"), (100, true, "VSR:BB:HJ~L~S"), (400, false, "VSR:BB:SB"), (100, false, "VSR:BB:SB~S")] {
            let mut free = 0..52u8; let mut hole = [[0u8; 2]; MX]; let k9 = { let t = tb(); let w = h169_parse("K9o").unwrap(); t.combos[(0..NC).find(|k| t.h169[*k] as usize == w).unwrap()] }; let mut next = || free.by_ref().find(|c| !k9.contains(c)).unwrap(); for h in hole.iter_mut().take(9) { *h = [next(), next()]; } hole[2] = k9; let board = std::array::from_fn(|_| next());
            let mut acts = vec![Act::Fold; 8]; if limp { acts[3] = Act::Call; } acts[7] = Act::To(10);
            let s = Spot { n: 9, btn: 0, sb: 1, bb: 2, ante: 0, drop: 7, stacks: vec![stack; 9], profs: [p; MX], names: vec!["X".into(); 9], prize: None, pressure: 0.0, hero: 2, hole, board, acts };
            let b = s.build(); assert_eq!(b.g.turn, 2); let g = analyse(&s, &b, None, 2400); assert_eq!(g.chart_key.as_deref(), Some(want)); assert_eq!(g.opts.iter().find(|o| o.best).unwrap().kind, if limp { "fold" } else { "call" }, "{want}"); assert_eq!(g.rule.contains("over a limper"), limp, "{}", g.rule); assert_eq!(g.rule.contains("under 15 times"), stack == 100, "{}", g.rule); assert!(crate::watch::audit(&g).is_empty()); }
    }
    /// The label says how much of the need is the price and how much is safety, and the parts add up. A big pair is what three signs mean after a re-raise.
    #[test]
    fn labels_split_price_from_safety() {
        use super::*; use crate::calib::deal; use crate::sim::bot_act; let mut r = Rng::new(77); let names: Vec<String> = ["You", "Ann", "Bob", "Cat", "Dan", "Eve"].iter().map(|x| x.to_string()).collect(); let mut n = [0; 4];
        let sum = |l: &str| l.split(|c: char| !(c.is_ascii_digit() || c == '%')).filter(|x| x.ends_with('%')).filter_map(|x| x.trim_end_matches('%').parse::<i32>().ok()).sum::<i32>();
        for h in 0..300_000usize { if n.iter().all(|x| *x >= 40) { break; } let mut g = G::new(6, h % 6, 1, 2, 0, 0, &[200; 6]); deal(&mut g, &mut r); let mut pf = [0u8; MX]; for i in 0..6 { pf[i] = r.below(PROFS.len()) as u8; }
            while !g.done && !g.is_folded(0) { if g.turn == 0 && g.street > 0 { let d = rules::decide(&g, &pf, &names, 0.0, true); if let Some(k) = d.cmps.iter().rev().find(|k| k.key) { let nd: i32 = k.rv.trim_end_matches('%').parse().unwrap_or(-1);
                        if k.right.starts_with("You need:") { n[0] += 1; assert!(k.right.ends_with("% price + 5% safety"), "{}", k.right); assert_eq!(sum(&k.right), nd, "{}", k.right); } else if k.right == "You need" { n[1] += 1; } else if k.right.starts_with("Folds a $") { n[2] += 1; assert_eq!(sum(k.right.split(':').nth(1).unwrap()), nd, "{}", k.right); } }
                    if g.cur_aggr > 0 && g.pf_tell >= 2 && g.pfa == g.cur_aggr && rules::signs(&g, &pf).0 == 3 { n[3] += 1; let w = rules::tier_words(&g, 3); assert!(w == "usually has a big pair or better" || w.contains("full house"), "{w}"); } }
                let a = bot_act(&g, &pf, 0.0, &mut r); g.apply(a); } }
        assert!(n.iter().all(|x| *x >= 40), "{n:?}");
    }
    /// A flop draw that needs later winnings, a full pot into a calling station, and a near all-in: both accepted answers cost nothing, and the reason is on screen.
    #[test]
    fn both_answers_are_fine() {
        use super::*; use crate::calib::deal; use crate::policy::PROFS; use crate::sim::bot_act;
        let mut r = Rng::new(2026); let mut n = [0; 4]; let names: Vec<String> = ["You", "Ann", "Bob", "Cat", "Dan", "Eve"].iter().map(|x| x.to_string()).collect(); let show = std::env::var("SHOW").is_ok();
        for h in 0..400_000usize { if n.iter().all(|x| *x >= 6) { break; }
            let st = [100, 200, 400][h % 3]; let mut g = G::new(6, h % 6, 1, 2, 0, 0, &[st; 6]); deal(&mut g, &mut r); let mut pf = [0u8; MX]; for i in 0..6 { pf[i] = r.below(PROFS.len()) as u8; }
            let mut s = Spot { n: 6, btn: h % 6, sb: 1, bb: 2, ante: 0, drop: 0, stacks: vec![st; 6], profs: pf, names: names.clone(), prize: None, pressure: 0.0, hero: 0, hole: g.hole, board: g.board, acts: vec![] };
            while !g.done && !g.is_folded(0) {
                if g.turn == 0 && g.street > 0 { let d = crate::rules::decide(&g, &pf, &names, 0.0, true); let z = crate::rules::see(&g, &pf); let tc = g.to_call();
                    let coin = z.allin && g.street == 1 && z.cls <= 1 && z.outs > 0 && (d.have - d.need).abs() <= 2; let past = tc > 0 && crate::rules::past_cap(&g, &pf) > 0 && d.id == "B1";
                    let which = if d.later > 0 { 0 } else if d.payer { 1 } else if coin { 2 } else if past { 3 } else { 9 };
                    if which < 4 && n[which] < 6 { n[which] += 1; let b = s.build(); let two = Act::To(g.bet[0] + (g.pot() as f32 * 0.67).round() as i32);
                        let picks: Vec<Act> = match which { 0 | 2 => vec![Act::Fold, Act::Call], 1 => vec![two, Act::To(g.bet[0] + g.pot())], _ => vec![Act::Call] };
                        for a in picks { let a = g.clean(a); let x = analyse(&s, &b, Some(a), 4800); let j = serde_json::to_string(&x).unwrap();
                            if show && n[which] <= 2 { println!("{which} {a:?} {} loss {} | {} | {} | {:?}", x.verdict, x.loss, x.headline, x.rule, x.why); }
                            if which < 3 { assert_eq!(x.loss, 0.0, "{which} {a:?} {} {}", x.headline, x.rule); }
                            if which == 0 { assert!(j.contains("You need to win about $"), "{j}"); } if which == 1 && x.verdict != "best" { assert!(j.contains("Two thirds is fine"), "{j}"); } if which == 3 { assert!(j.contains("the count was already at 3"), "{j}"); } } } }
                let a = bot_act(&g, &pf, 0.0, &mut r); s.acts.push(a); g.apply(a); } }
        assert!(n[0] >= 6 && n[1] >= 6 && n[2] >= 3 && n[3] >= 6, "{n:?}");
    }

    /// HAVE and NEED within 5 points after the flop: never "way off", and the words on each option match what it costs.
    #[test]
    fn close_prices_are_never_way_off() {
        use super::*; use crate::calib::deal; use crate::sim::bot_act; let mut r = Rng::new(1912); let names: Vec<String> = ["You", "Ann", "Bob", "Cat", "Dan", "Eve"].iter().map(|x| x.to_string()).collect(); let (mut seen, mut costly) = (0, 0);
        for h in 0..200_000usize { if seen >= 160 && costly >= 2 || seen >= 1200 { break; }
            let mut g = G::new(6, h % 6, 1, 2, 0, 0, &[200; 6]); deal(&mut g, &mut r); let mut pf = [0u8; MX]; for i in 0..6 { pf[i] = r.below(PROFS.len()) as u8; }
            let mut s = Spot { n: 6, btn: h % 6, sb: 1, bb: 2, ante: 0, drop: 0, stacks: vec![200; 6], profs: pf, names: names.clone(), prize: None, pressure: 0.0, hero: 0, hole: g.hole, board: g.board, acts: vec![] };
            while !g.done && !g.is_folded(0) {
                if g.turn == 0 && g.street > 0 && g.to_call() > 0 { let d = rules::decide(&g, &pf, &names, 0.0, true); let pb = g.street == 3 && rules::plays_board(g.hole[0], g.shown());
                    if d.kind != "raise" && !pb && (d.have - d.need).abs() <= 5 { seen += 1; let b = s.build(); for a in [Act::Fold, Act::Call] { let x = analyse(&s, &b, Some(a), 2400); let o = x.opts.iter().find(|o| o.chosen).unwrap(); let t = o.test.as_ref().unwrap(); let line = t.lines.join(" ");
                        assert!(x.way.is_empty() && x.way_short.is_empty(), "{}", x.way); assert_eq!(x.loss > 0.0, line.contains("costs more here"), "{} {line}", x.loss); assert!(crate::watch::audit(&x).is_empty(), "{:?}", crate::watch::audit(&x));
                        if x.loss > 0.0 { costly += 1; assert_eq!(t.mark, "no"); assert!(!line.contains("fine too")); } if x.opts.iter().any(|o| o.costly) { assert!(!x.reason.contains("either choice is reasonable"), "{}", x.reason); } } } }
                let a = bot_act(&g, &pf, 0.0, &mut r); s.acts.push(a); g.apply(a); } }
        assert!(seen >= 160 && costly >= 2, "{seen} {costly}");
    }
    #[test] #[ignore]
    fn outs_dump() { use crate::cards::parse_card as pc; for (h, b) in [("Th Jc", "9h Qd 4s"), ("Th Jc", "9h Qd 4s 6h"), ("Th Qc", "7c As Js"), ("Th Qc", "7c As Js 7h"), ("9c Ts", "7s 9h 8c"), ("4d 4c", "2c Ad 3h")] { let hh: Vec<u8> = h.split(' ').map(|x| pc(x).unwrap()).collect(); let bb: Vec<u8> = b.split(' ').map(|x| pc(x).unwrap()).collect(); println!("{h} on {b}: class {:?} outs() {:?}", crate::rules::class([hh[0], hh[1]], &bb), crate::rules::outs([hh[0], hh[1]], &bb)); } }
    /// The same real spot with other cards: `HID=<history id> AT=<hero decision no. in that hand, from 1> HOLES="Kc Qd,Kc Jd"`
    #[test] #[ignore]
    fn swap_ev() { use super::*; let db = crate::db::Db::open(); let id: i64 = std::env::var("HID").unwrap().parse().unwrap(); let at: usize = std::env::var("AT").map(|x| x.parse().unwrap()).unwrap_or(1);
        let sj: String = db.0.query_row("SELECT spot FROM history WHERE id=?", [id], |r| r.get(0)).unwrap(); let full: Spot = serde_json::from_str(&sj).unwrap(); let mut s = full.clone(); s.acts = vec![]; let mut k = 0;
        for a in &full.acts { let b = s.build(); if !b.g.done && b.g.turn == s.hero { k += 1; if k == at { break; } } s.acts.push(*a); }
        for h in std::env::var("HOLES").unwrap().split(',') { let c: Vec<u8> = h.trim().split(' ').map(|x| crate::cards::parse_card(x).unwrap()).collect(); let mut t = s.clone(); for i in 0..t.n { if i != t.hero && (t.hole[i].contains(&c[0]) || t.hole[i].contains(&c[1])) { let free: Vec<u8> = (0..52u8).filter(|x| !c.contains(x) && !t.board.contains(x) && !(0..t.n).any(|j| t.hole[j].contains(x))).collect(); t.hole[i] = [free[0], free[1]]; } } t.hole[t.hero] = [c[0], c[1]];
            let b = t.build(); let x = analyse(&t, &b, None, 48_000); println!("{h} at {}: {} | rule: {}", POS[b.g.pos(t.hero)], x.opts.iter().map(|o| format!("{} {:+.2}±{:.2}", o.label, o.ev, o.se)).collect::<Vec<_>>().join(" | "), x.opts.iter().find(|o| o.best).map(|o| o.label.clone()).unwrap_or_default()); } }
    #[test] #[ignore]
    fn find_spots() { use super::*; let db = crate::db::Db::open(); let mut st = db.0.prepare("SELECT id,spot FROM history WHERE played=1 ORDER BY id").unwrap(); let rows: Vec<(i64, String)> = st.query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().filter_map(|x| x.ok()).collect();
        let (mut bb2, mut bb1, mut hj) = (vec![], vec![], vec![]); for (id, sj) in rows { let Ok(full) = serde_json::from_str::<Spot>(&sj) else { continue }; let mut s = full.clone(); s.acts = vec![]; for a in &full.acts { let b = s.build(); let g = &b.g; if g.turn == s.hero && !g.done { if g.street == 0 && g.raises == 0 { let lim = g.limped.count_ones() as usize; let p = POS[g.pos(s.hero)]; if p == "BB" && lim >= 2 { bb2.push(id) } else if p == "BB" && lim == 1 { bb1.push(id) } else if p == "HJ" && lim == 0 { hj.push(id) } } break; } s.acts.push(*a); } }
        println!("BB2 {:?}\nBB1 {:?}\nHJ {:?}", bb2.iter().rev().take(8).collect::<Vec<_>>(), bb1.iter().rev().take(6).collect::<Vec<_>>(), hj.iter().rev().take(6).collect::<Vec<_>>()); }
    #[test] #[ignore]
    fn charts_dump() { use crate::ranges::*; let mut ks: Vec<&String> = charts().keys().collect(); ks.sort(); println!("keys: {:?}", ks);
        for k in std::env::var("CH").unwrap_or_default().split(',') { let Some(c) = charts().get(k) else { continue }; println!("== {k}: {}", c.title); for h in std::env::var("HANDS").unwrap_or_default().split(',') { if let Some(i) = crate::cards::h169_parse(h) { println!("  {h}: raise {:.2} call {:.2} | {}", c.raise[i], c.call[i], cutoff(c, i)); } } } }
    #[test] #[ignore]
    fn names() { use super::*; use crate::cards::parse_card as pc; for (h, b) in [("Ks 9c", "Qd Kc 5s Jh 5d"), ("Qc 3h", "Jh 9s 6d Qh Js"), ("4d 4c", "2c Ad 3h"), ("Kd 4d", "8s Kc Jc 5c 5h"), ("Qd Jd", "As Kd Ts"), ("9h 9c", "9d 4s 4h"), ("Ah Kc", "Ad 7c 7s 2h"), ("8h 8c", "Kd 5s 2h")] { println!("straights {b}: {:?}", rules::two_card_straights(&b.split(' ').map(|x| pc(x).unwrap()).collect::<Vec<u8>>()));
        let hh: Vec<u8> = h.split(' ').map(|x| pc(x).unwrap()).collect(); let bb: Vec<u8> = b.split(' ').map(|x| pc(x).unwrap()).collect(); let mut g = G::new(2, 0, 1, 2, 0, 0, &[200, 200]); g.hole[g.turn] = [hh[0], hh[1]]; for (i, c) in bb.iter().enumerate() { g.board[i] = *c; } g.street = match bb.len() { 3 => 1, 4 => 2, _ => 3 }; let (cls, _, _) = rules::class([hh[0], hh[1]], &bb);
        println!("{h} on {b}: cls {cls} | words: {} | real: {}", rules::words(&g, cls), rules::real_name([hh[0], hh[1]], &bb)); } }
    /// Charts where a weaker kicker is played more than a stronger one of the same family (pairs excluded).
    #[test] #[ignore]
    fn chart_gaps() { use crate::ranges::*; let mut ks: Vec<&String> = charts().keys().collect(); ks.sort(); let only = std::env::var("ONLY").unwrap_or_default();
        for k in ks { if !only.is_empty() && !k.starts_with(&only) { continue; } let c = &charts()[k]; let play = |i: usize| c.raise[i] + c.call[i];
            for r in 0..13usize { for suited in [true, false] { let idx: Vec<usize> = (r + 1..13).map(|q| if suited { r * 13 + q } else { q * 13 + r }).collect(); // r is the high card; strongest kicker first
                let mut gaps = vec![]; for (j, i) in idx.iter().enumerate() { let v = play(*i); if j > 0 && idx[..j].iter().any(|x| play(*x) + 0.2 < v) { gaps.push(format!("{} {:.2} > {}", crate::cards::h169_name(*i), v, idx[..j].iter().filter(|x| play(**x) + 0.2 < v).map(|x| format!("{} {:.2}", crate::cards::h169_name(*x), play(*x))).collect::<Vec<_>>().join(" "))); } }
                if !gaps.is_empty() { println!("{k}: {}", gaps.join(" | ")); } } } } }
    /// Round 3: one hand from one seat, many deals at the trainer's easy-table lineup: average EV of fold, limp and raise. `SEAT=3 LIMPS=0 HANDS=K9s,K8s N=30`
    #[test] #[ignore]
    fn pre_sweep() { use super::*; let seat: usize = std::env::var("SEAT").unwrap().parse().unwrap(); let limps: usize = std::env::var("LIMPS").map(|x| x.parse().unwrap()).unwrap_or(0); let n: usize = std::env::var("N").map(|x| x.parse().unwrap()).unwrap_or(30);
        for hn in std::env::var("HANDS").unwrap().split(',') { let hi = crate::cards::h169_parse(hn).unwrap(); let combo = (0..crate::cards::NC).find(|k| crate::cards::tb().h169[*k] as usize == hi).unwrap(); let hc = crate::cards::tb().combos[combo]; let mut r = crate::cards::Rng::new(5 + hi as u64); let mut sum = std::collections::BTreeMap::<String, (f64, usize)>::new();
            for _ in 0..n { let mut d: Vec<u8> = (0..52u8).filter(|c| !hc.contains(c)).collect(); for i in 0..d.len() - 1 { let j = i + r.below(d.len() - i); d.swap(i, j); } let mut hole = [[0u8; 2]; MX]; let mut k = 0; for i in 0..9 { if i == seat { hole[i] = hc; } else { hole[i] = [d[k], d[k + 1]]; k += 2; } }
                let mut pf = [0u8; MX]; for i in 1..9 { pf[i] = crate::calib::SOFT[i - 1] as u8; } pf[0] = crate::policy::REC as u8; let mut s = Spot { n: 9, btn: 0, sb: 1, bb: 2, ante: 0, drop: 7, stacks: vec![200; 9], profs: pf, names: (0..9).map(|i| format!("P{i}")).collect(), prize: None, pressure: 0.0, hero: seat, hole, board: [d[k], d[k + 1], d[k + 2], d[k + 3], d[k + 4]], acts: vec![] };
                let mut g = s.fresh(); let mut lim = 0; while g.turn != seat { let a = if lim < limps { lim += 1; Act::Call } else { Act::Fold }; s.acts.push(a); g.apply(a); }
                if std::env::var("RAISE").is_ok() { s.acts.push(Act::Call); g.apply(Act::Call); let mut up = false; while g.turn != seat { let a = if !up { up = true; Act::To(10) } else { Act::Fold }; s.acts.push(a); g.apply(a); } }
                let b = s.build(); let x = analyse(&s, &b, None, 12_000); let mut seen = std::collections::HashSet::new(); for o in &x.opts { if seen.insert(o.kind) { let e = sum.entry(o.kind.to_string()).or_default(); e.0 += o.ev as f64; e.1 += 1; } } }
            println!("{hn} seat {seat} limpers {limps}: {}", sum.iter().map(|(k, (t, c))| format!("{k} {:+.2}", t / *c as f64)).collect::<Vec<_>>().join(" | ")); } }
    #[test] #[ignore]
    fn notes() { use crate::ranges::*; for (k, h) in [("VS3:HJ:SB", "A5s"), ("VS3:HJ:SB", "K6s"), ("VS3:MP:CO", "A4s"), ("VS3:HJ:SB", "ATs"), ("RFI:UTG", "K5s")] { println!("{k} {h}: {:?}", crate::rules::skip_note(&charts()[k], crate::cards::h169_parse(h).unwrap())); } }
    #[test] #[ignore]
    fn dpb() { use super::*; use crate::cards::parse_card as pc; for (h, b) in [("9h 9c", "Td Tc 4s 4h"), ("5h 5c", "Td Tc 4s 4h"), ("9h 9c", "Td Tc 4s 4h Kd"), ("Jh Jc", "Td Tc 4s 4h"), ("Qd Th", "6c 3h 7h 5s 4h")] { let hh: Vec<u8> = h.split(' ').map(|x| pc(x).unwrap()).collect(); let bb: Vec<u8> = b.split(' ').map(|x| pc(x).unwrap()).collect();
        let mut g = G::new(2, 0, 1, 2, 0, 0, &[200, 200]); g.hole[g.turn] = [hh[0], hh[1]]; for (i, c) in bb.iter().enumerate() { g.board[i] = *c; } g.street = match bb.len() { 3 => 1, 4 => 2, _ => 3 }; let s = crate::rules::see(&g, &[1u8; MX]); println!("{h} on {b}: cls {} | {}", s.cls, crate::rules::words(&g, s.cls)); } }
    /// How the app grades another action at a real decision: `HID=<history id> AT=<decision no. in hand> ACT=check|call|fold|raise:<to>`
    #[test] #[ignore]
    fn grade_alt() { use super::*; let db = crate::db::Db::open(); let id: i64 = std::env::var("HID").unwrap().parse().unwrap(); let at: usize = std::env::var("AT").unwrap().parse().unwrap(); let act = std::env::var("ACT").unwrap();
        let sj: String = db.0.query_row("SELECT spot FROM history WHERE id=?", [id], |r| r.get(0)).unwrap(); let full: Spot = serde_json::from_str(&sj).unwrap(); let mut s = full.clone(); s.acts = vec![]; let mut k = 0;
        for a in &full.acts { let b = s.build(); if !b.g.done && b.g.turn == s.hero { k += 1; if k == at { break; } } s.acts.push(*a); }
        let b = s.build(); let a = match act.as_str() { "fold" => Act::Fold, "check" | "call" => Act::Call, x => Act::To(x.trim_start_matches("raise:").parse().unwrap()) }; let x = analyse(&s, &b, Some(b.g.clean(a)), 24_000); println!("{} -> verdict {} loss {:.2} | {}", act, x.verdict, x.loss, x.headline); }
    /// One saved decision, graded now, with every line the screen shows: `DID=<decisions id>`
    #[test] #[ignore]
    fn grade_dec() { use super::*; let db = crate::db::Db::open(); let id: i64 = std::env::var("DID").unwrap().parse().unwrap(); let (sj, aj): (String, String) = db.0.query_row("SELECT spot,act FROM decisions WHERE id=?", [id], |r| Ok((r.get(0)?, r.get(1)?))).unwrap();
        let s: Spot = serde_json::from_str(&sj).unwrap(); let a: Act = serde_json::from_str(&aj).unwrap(); let b = s.build(); let x = analyse(&s, &b, Some(b.g.clean(a)), 24_000); let v = serde_json::to_value(&x).unwrap();
        println!("HEADLINE {}\nREASON {}\nRULE {}", x.headline, crate::second::plain(&x.reason), x.rule); for o in &x.opts { println!("OPT {} | {}", o.label, o.test.as_ref().map(|t| t.lines.join(" / ")).unwrap_or_default()); } println!("STEPS {}", v["steps"]); }
    /// The bubble spot from a real screen: 4 left, 100/200 ante 200, CO all-in for 700, hero SB with J2s and 2,675 behind, a 30,592 big blind still to act.
    #[test] #[ignore]
    fn bubble() { use super::*; use crate::cards::parse_card as pc; let mut hole = [[0u8; 2]; MX]; let cs = ["As Kd", "9c 9d", "7h 2c", "Qs Tc"]; for (i, h) in cs.iter().enumerate() { let v: Vec<u8> = h.split(' ').map(|x| pc(x).unwrap()).collect(); hole[i] = [v[0], v[1]]; }
        let mut pf = [crate::policy::REC as u8; MX]; pf[3] = crate::policy::TAG as u8; let mut s = Spot { n: 4, btn: 1, sb: 100, bb: 200, ante: 200, drop: 0, stacks: vec![700, 5000, 2775, 30992], profs: pf, names: vec!["Earl".into(), "Pearl".into(), "You".into(), "Yuki".into()], prize: Some(crate::sim::Prize { pay: vec![450.0, 270.0, 180.0], pool: 900.0, others: vec![] }), pressure: 0.6, hero: 2, hole, board: [pc("2c").unwrap(), pc("5d").unwrap(), pc("8s").unwrap(), pc("Kc").unwrap(), pc("3d").unwrap()], acts: vec![] };
        let mut g = s.fresh(); for a in [Act::To(700), Act::Fold] { s.acts.push(a); g.apply(a); } assert_eq!(g.turn, 2); println!("to call {} of {}", g.to_call(), g.stack[2]);
        let b = s.build(); let x = analyse(&s, &b, Some(Act::Fold), 12_000); let v = serde_json::to_value(&x).unwrap(); println!("HEADLINE {}\nREASON {}\nRULE {}", x.headline, crate::second::plain(&x.reason), x.rule); for o in &x.opts { println!("OPT {} | {}", o.label, o.test.as_ref().map(|t| t.lines.join(" / ")).unwrap_or_default()); } for st in v["steps"].as_array().into_iter().flatten() { println!("STEP {}", st); } }
    /// Round 3 evidence: random real-looking spots, the rule's play against checking, by the simulation. `KIND=maniac|river N=40`
    #[test] #[ignore]
    fn spot_sweep() { use super::*; use crate::policy::*; let kind = std::env::var("KIND").unwrap(); let n: usize = std::env::var("N").map(|x| x.parse().unwrap()).unwrap_or(40); let mut r = crate::cards::Rng::new(91); let (mut k, mut tot, mut wins, mut rows) = (0, 0.0f64, 0, vec![]);
        while k < n { let mut d: Vec<u8> = (0..52).collect(); for i in 0..51 { let j = i + r.below(52 - i); d.swap(i, j); }
            if let (Ok(h), Ok(f)) = (std::env::var("HERO"), std::env::var("FLOP")) { let fix: Vec<u8> = h.split(' ').chain(f.split(' ')).map(|x| crate::cards::parse_card(x).unwrap()).collect(); d.retain(|c| !fix.contains(c)); let mut e = vec![]; e.extend_from_slice(&d[..4]); e.extend_from_slice(&fix[..2]); e.extend_from_slice(&d[4..16]); e.extend_from_slice(&fix[2..]); e.extend_from_slice(&d[16..]); d = e; }
            let mut hole = [[0u8; 2]; MX]; for i in 0..9 { hole[i] = [d[2 * i], d[2 * i + 1]]; } let board = [d[18], d[19], d[20], d[21], d[22]];
            let mut pf = [REC as u8; MX]; let mut s = Spot { n: 9, btn: 0, sb: 1, bb: 2, ante: 0, drop: 0, stacks: vec![200; 9], profs: pf, names: (0..9).map(|i| format!("P{i}")).collect(), prize: None, pressure: 0.0, hero: 2, hole, board, acts: vec![] };
            let mut g = s.fresh(); let push = |s: &mut Spot, g: &mut G, a: Act| { s.acts.push(a); g.apply(a); };
            if kind == "maniac" { pf[0] = match std::env::var("RAISER").as_deref() { Ok("rec") => REC, Ok("tag") => TAG, Ok("nit") => NIT, Ok("lag") => LAG, Ok("station") => STATION, _ => MANIAC } as u8; s.profs = pf; s.hero = 2; for _ in 0..6 { push(&mut s, &mut g, Act::Fold); } push(&mut s, &mut g, Act::To(6)); push(&mut s, &mut g, Act::Fold); push(&mut s, &mut g, Act::Call); }
            else { s.hero = 1; for (i, a) in [(3, Act::Call), (4, Act::Call), (5, Act::Call), (6, Act::Fold), (7, Act::Fold), (8, Act::Fold), (0, Act::Call), (1, Act::Call), (2, Act::Call)] { let _ = i; push(&mut s, &mut g, a); }
                for _st in 0..2 { let x = g.pot() / 3; push(&mut s, &mut g, Act::To(x)); while g.turn != 1 && !g.done && g.street == _st + 1 { push(&mut s, &mut g, Act::Call); } } }
            if g.done || g.turn != s.hero { continue; } let see = crate::rules::see(&g, &s.profs); let want = if kind == "maniac" { g.street == 1 && (see.cls == 4 || see.cls == 5) } else { g.street == 3 && see.cls == 4 && g.live() >= 4 }; if !want { continue; }
            let b = s.build(); let x = analyse(&s, &b, None, 24_000); let ck = x.opts.iter().find(|o| o.kind == "check").map(|o| o.ev).unwrap_or(0.0); let rule = x.opts.iter().find(|o| o.best).unwrap(); let bet = x.opts.iter().filter(|o| o.kind == "raise").map(|o| o.ev).fold(f32::MIN, f32::max);
            k += 1; tot += (ck - bet) as f64; if ck >= bet { wins += 1; } rows.push(format!("{} on {}: cls {} | check {:+.2} best bet {:+.2} | rule {}", crate::cards::card_str(s.hole[s.hero][0]) + &crate::cards::card_str(s.hole[s.hero][1]), g.shown().iter().map(|c| crate::cards::card_str(*c)).collect::<Vec<_>>().join(" "), see.cls, ck, bet, rule.label)); }
        let rb: Vec<&String> = rows.iter().filter(|x| !x.ends_with("Check")).collect(); let diffs: Vec<f64> = rb.iter().map(|x| { let c: f64 = x.split("check ").nth(1).unwrap().split(' ').next().unwrap().parse().unwrap(); let b: f64 = x.split("best bet ").nth(1).unwrap().split(' ').next().unwrap().parse().unwrap(); c - b }).collect();
        println!("Where the rule bets: {} spots, checking minus betting mean {:+.2}bb, checking better in {}", diffs.len(), diffs.iter().sum::<f64>() / diffs.len().max(1) as f64, diffs.iter().filter(|d| **d > 0.0).count());
        for x in rows.iter().take(12) { println!("{x}"); } println!("{kind}: {n} spots. Checking minus the best bet: mean {:+.2}bb. Checking at least as good in {wins}/{n}.", tot / n as f64); }
    /// Reprints what an automatic Codex check saw: `POKER_DATA=<copy> DUMP_LAST=<history id> DUMP_N=10 cargo test --release dump_review -- --ignored --nocapture`
    #[test] #[ignore]
    fn dump_review() {
        use super::*; let last: i64 = std::env::var("DUMP_LAST").unwrap().parse().unwrap(); let n: i64 = std::env::var("DUMP_N").map(|x| x.parse().unwrap()).unwrap_or(10);
        let db = crate::db::Db::open(); let mut st = db.0.prepare("SELECT id,spot FROM history WHERE played=1 AND id<=? ORDER BY id DESC LIMIT ?").unwrap(); let mut rows: Vec<(i64, String)> = st.query_map([last, n], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().filter_map(|x| x.ok()).collect(); rows.reverse();
        let cards = |v: &[u8]| v.iter().map(|x| card_str(*x)).collect::<Vec<_>>().join(" "); let plain = |s: &str| { let mut o = String::new(); let mut it = s.split('‹'); o += it.next().unwrap_or(""); for p in it { if let Some((a, b)) = p.split_once('›') { o += a.split_once('|').map(|x| x.1).unwrap_or(a); o += b; } } o }; let mut k = 0;
        for (i, (id, sj)) in rows.iter().enumerate() { let full: Spot = serde_json::from_str(sj).unwrap(); println!("\n=== HAND {} (history {id}) ===", i + 1); let mut s = full.clone(); s.acts = vec![];
            for a in &full.acts { let b = s.build(); let g = &b.g; if !g.done && g.turn == s.hero { k += 1; let a = g.clean(*a); let x = analyse(&s, &b, Some(a), 24_000); let chosen = x.opts.iter().find(|o| o.chosen).map(|o| o.label.clone()).unwrap_or_default();
                    let others: Vec<String> = (0..g.n).filter(|i| *i != s.hero && !g.is_folded(*i)).map(|i| format!("{} {} ({})", s.names[i], POS[g.pos(i)], PROFS[s.profs[i] as usize].name)).collect();
                    println!("Decision {k}. You: {} in {}, {} behind. Board: {}. Pot {}. To call {}. Still in: {}\n  Story: {}\n  Chose: {chosen} | Best: {} | {}", cards(&g.hole[s.hero]), POS[g.pos(s.hero)], g.stack[s.hero], if g.street == 0 { "-".into() } else { cards(g.shown()) }, g.pot(), g.to_call(), others.join("; "), crate::app::story(&s).iter().map(|r| format!("{}: {}", r["street"].as_str().unwrap_or(""), r["acts"].as_array().map(|a| a.iter().map(|x| format!("{} {}", x["who"].as_str().unwrap_or(""), x["t"].as_str().unwrap_or(""))).collect::<Vec<_>>().join(", ")).unwrap_or_default())).collect::<Vec<_>>().join(" / "), x.opts.iter().find(|o| o.best).map(|o| o.label.clone()).unwrap_or_default(), x.headline);
                    if let Some(c) = x.cmps.iter().rev().find(|c| c.key) { println!("  {} {} {} {} {} => {}", c.left, c.lv, c.op, c.right, c.rv, c.then); for (p, q) in c.parts.iter().chain(c.rparts.iter()) { println!("    {p}: {q}"); } }
                    if std::env::var("DUMP_EV").is_ok() { println!("  SIM eq {:.1}% exact {:?}: {}", x.eq * 100.0, x.exact.as_ref().map(|c| c.lv.clone()), x.opts.iter().map(|o| format!("{} {:+.2}±{:.2}bb{}", o.label, o.ev, o.se, if o.best { " [rule]" } else { "" })).collect::<Vec<_>>().join(" | ")); }
                    println!("  Reason: {}\n  Next time: {}", plain(&x.reason), x.rule); if !x.exception.is_empty() { println!("  Exception: {}", plain(&x.exception)); } }
                s.acts.push(*a); } }
    }
}
