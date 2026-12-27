// Writes complete hands as PokerStars-style text, the format every major tracker and analyser imports.
use crate::{cards::*, game::*, policy::PROFS, spot::Spot};
pub struct Meta { pub no: i64, pub ts: i64, pub table: String, pub tour: Option<(i64, usize)> } // tournament id and blind level
const R1: [&str; 13] = ["Deuce", "Three", "Four", "Five", "Six", "Seven", "Eight", "Nine", "Ten", "Jack", "Queen", "King", "Ace"];
fn pl(r: u32) -> String { if r == 4 { "Sixes".into() } else { format!("{}s", R1[r as usize]) } }
pub fn made(v: u32) -> String {
    let (c, a, b) = (v >> 26, v >> 13 & 0x1fff, v & 0x1fff); let hi = |m: u32| 31 - m.leading_zeros(); let lo = |m: u32| m.trailing_zeros();
    let run = |x: u32| format!("{} to {}", R1[if x == 4 { 12 } else { x as usize - 5 }], R1[x as usize - 1]);
    match c { 8 if b == 13 => "a Royal Flush".into(), 8 => format!("a straight flush, {}", run(b)), 7 => format!("four of a kind, {}", pl(hi(a))), 6 => format!("a full house, {} full of {}", pl(hi(a)), pl(hi(b))), 5 => format!("a flush, {} high", R1[hi(b) as usize]),
        4 => format!("a straight, {}", run(b)), 3 => format!("three of a kind, {}", pl(hi(a))), 2 => format!("two pair, {} and {}", pl(hi(a)), pl(lo(a))), 1 => format!("a pair of {}", pl(hi(a))), _ => format!("high card {}", R1[hi(b) as usize]) }
}
/// Pots after the uncalled bet is returned and the drop is taken, with who gets what. Matches G::settle.
pub fn pots(g: &G) -> (Option<(usize, i32)>, i32, Vec<(i32, Vec<(usize, i32)>)>) {
    let mut t = g.total; let mut s: Vec<i32> = t[..g.n].to_vec(); s.sort_unstable(); let (mx, sec) = (s[g.n - 1], s[g.n - 2]); let mut back = None;
    if mx > sec { let i = (0..g.n).find(|i| t[*i] == mx).unwrap(); back = Some((i, mx - sec)); t[i] = sec; }
    let mut rake = if g.street == 0 { 0 } else { g.drop.min((t.iter().sum::<i32>() + g.dead) / 3) }; let taken = rake; let mut out = vec![];
    if g.live() == 1 { let w = (0..g.n).find(|i| !g.is_folded(*i)).unwrap(); let p = t.iter().sum::<i32>() + g.dead - rake; return (back, taken, vec![(p, vec![(w, p)])]); }
    let bm: u64 = g.board.iter().map(|c| bit(*c)).fold(0, |a, b| a | b); let v = |i: usize| eval(bm | bit(g.hole[i][0]) | bit(g.hole[i][1])); let mut dead = g.dead;
    loop { let el: Vec<usize> = (0..g.n).filter(|i| !g.is_folded(*i) && t[*i] > 0).collect(); let Some(lv) = el.iter().map(|i| t[*i]).min() else { break };
        let mut p = dead; dead = 0; for i in 0..g.n { let x = t[i].min(lv); p += x; t[i] -= x; } let r = rake.min(p); p -= r; rake -= r;
        let b = el.iter().map(|i| v(*i)).max().unwrap(); let w: Vec<usize> = el.into_iter().filter(|i| v(*i) == b).collect(); let k = w.len() as i32;
        out.push((p, w.iter().enumerate().map(|(j, i)| (*i, p / k + ((j as i32) < p % k) as i32)).collect())); }
    (back, taken, out)
}
/// Eastern time, as PokerStars writes it.
fn et(ts: i64) -> String { format!("{} PT [{} ET]", zone(ts, 3), zone(ts, 0)) }
fn zone(ts: i64, west: i64) -> String {
    let civil = |d: i64| { let z = d + 719468; let era = z.div_euclid(146097); let doe = z.rem_euclid(146097); let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365; let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); let mp = (5 * doy + 2) / 153; let m = if mp < 10 { mp + 3 } else { mp - 9 }; (yoe + era * 400 + (m <= 2) as i64, m, doy - (153 * mp + 2) / 5 + 1) };
    let f = |t: i64| { let (y, m, d) = civil(t.div_euclid(86400)); let s = t.rem_euclid(86400); (y, m, d, s) }; let (_, m, d, s) = f(ts - 5 * 3600); let wd = |t: i64| (t.div_euclid(86400) + 4).rem_euclid(7); let first_sun = |day: i64, w: i64| (day - 1 - w).rem_euclid(7); // 0 = Sunday; weekday of the 1st
    let w1 = first_sun(0, 0); let _ = w1; let dow1 = (wd(ts - 5 * 3600) - (d - 1)).rem_euclid(7); let sun1 = 1 + (7 - dow1) % 7;
    let dst = match m { 4..=10 => true, 3 => d > sun1 + 7 || (d == sun1 + 7 && s >= 7200), 11 => d < sun1 || (d == sun1 && s < 3600), _ => false };
    let (y, m, d, s) = f(ts - if dst { 4 } else { 5 } * 3600); let _ = (y, m, d, s); let (y, m, d, s) = f(ts - (if dst { 4 } else { 5 } + west) * 3600); format!("{y}/{m:02}/{d:02} {}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
}
const ROMAN: [&str; 11] = ["I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX", "X", "XI"];
pub fn write(s: &Spot, m: &Meta) -> String {
    let cash = s.prize.is_none(); let d = |x: i32| if cash { format!("${x}") } else { x.to_string() }; let cs = |c: &[u8]| c.iter().map(|x| card_str(*x)).collect::<Vec<_>>().join(" ");
    let nm: Vec<String> = (0..s.n).map(|i| if i == s.hero { "Hero".into() } else { format!("{}_{}", s.names[i], match PROFS[s.profs[i] as usize].id { "rec" => "Rec", "station" => "Station", "nit" => "Nit", "fit" => "FitFold", "tag" => "Reg", "lag" => "LAG", "maniac" => "Maniac", _ => "Pro" }) }).collect();
    let mut o: Vec<String> = vec![]; let mut g = s.fresh();
    match m.tour { None => { o.push(format!("PokerStars Hand #{}:  Hold'em No Limit (${}/${} USD) - {}", m.no, s.sb, s.bb, et(m.ts))); o.push(format!("Table '{}' 9-max Seat #{} is the button", m.table, s.btn + 1)); }
        Some((id, lv)) => { o.push(format!("PokerStars Hand #{}: Tournament #{id}, $100+$0 USD Hold'em No Limit - Level {} ({}/{}) - {}", m.no, ROMAN[lv.min(10)], s.sb, s.bb, et(m.ts))); o.push(format!("Table '{id} 1' 9-max Seat #{} is the button", s.btn + 1)); } }
    for i in 0..s.n { o.push(format!("Seat {}: {} ({} in chips)", i + 1, nm[i], d(s.stacks[i]))); }
    let (sb, bb) = (g.sb_seat(), g.bb_seat()); if g.dead > 0 { o.push(format!("{}: posts the ante {}", nm[bb], d(g.dead))); }
    let ai = |g: &G, i: usize| if g.stack[i] == 0 { " and is all-in" } else { "" }; let sbx = s.stacks[sb].min(s.sb); let bbx = s.stacks[bb].min(s.bb);
    o.push(format!("{}: posts small blind {}{}", nm[sb], d(sbx), if s.stacks[sb] <= s.sb { " and is all-in" } else { "" })); o.push(format!("{}: posts big blind {}{}", nm[bb], d(bbx), if g.stack[bb] == 0 { " and is all-in" } else { "" }));
    o.push("*** HOLE CARDS ***".into()); o.push(format!("Dealt to Hero [{}]", cs(&s.hole[s.hero])));
    let mut shown = 0u8; let mut fold_at = [9u8; MX]; let mut put = [false; MX]; let street = |o: &mut Vec<String>, k: u8| { let b = &s.board; o.push(match k { 1 => format!("*** FLOP *** [{}]", cs(&b[..3])), 2 => format!("*** TURN *** [{}] [{}]", cs(&b[..3]), cs(&b[3..4])), _ => format!("*** RIVER *** [{}] [{}]", cs(&b[..4]), cs(&b[4..5])) }); };
    let mut last = None;
    for a in &s.acts {
        while shown < g.street { shown += 1; street(&mut o, shown); }
        let i = g.turn; let a = g.clean(*a); let (cur, tc) = (g.cur, g.to_call()); let st = g.street; g.apply(a);
        o.push(match a { Act::Fold => { fold_at[i] = st; format!("{}: folds", nm[i]) } Act::Call if tc == 0 => format!("{}: checks", nm[i]), Act::Call => { put[i] = true; format!("{}: calls {}{}", nm[i], d(tc), ai(&g, i)) }
            Act::To(x) => { put[i] = true; last = Some(i); if cur == 0 { format!("{}: bets {}{}", nm[i], d(x), ai(&g, i)) } else { format!("{}: raises {} to {}{}", nm[i], d(x - cur), d(x), ai(&g, i)) } } });
        if g.done { break; }
    }
    let (back, rake, ps) = pots(&g); if let Some((i, x)) = back { o.push(format!("Uncalled bet ({}) returned to {}", d(x), nm[i])); }
    while shown < g.street { shown += 1; street(&mut o, shown); }
    let sd = g.live() > 1; let bm: u64 = s.board.iter().map(|c| bit(*c)).fold(0, |a, b| a | b); let v = |i: usize| made(eval(bm | bit(s.hole[i][0]) | bit(s.hole[i][1]))); let mut won = [0i32; MX];
    if sd { o.push("*** SHOW DOWN ***".into()); let st = last.filter(|i| !g.is_folded(*i)).unwrap_or((g.btn + 1) % g.n); for k in 0..g.n { let i = (st + k) % g.n; if !g.is_folded(i) { o.push(format!("{}: shows [{}] ({})", nm[i], cs(&s.hole[i]), v(i))); } } }
    let np = ps.len(); let label = |k: usize| if np == 1 { "pot".to_string() } else if k == 0 { "main pot".into() } else if np == 2 { "side pot".into() } else { format!("side pot-{k}") };
    for (k, (_, w)) in ps.iter().enumerate().rev() { for (i, x) in w { won[*i] += x; o.push(format!("{} collected {} from {}", nm[*i], d(*x), label(k))); } }
    if !sd { let w = ps[0].1[0].0; o.push(format!("{}: doesn't show hand", nm[w])); }
    let end = g.settle(); if m.tour.is_some() { let mut out: Vec<usize> = (0..s.n).filter(|i| end[*i] == 0).collect(); out.sort_by_key(|i| s.stacks[*i]); let left = s.n - out.len();
        for (k, i) in out.iter().enumerate() { let pl = s.n - k; let suf = match pl { 1 => "st", 2 => "nd", 3 => "rd", _ => "th" }; o.push(format!("{} finished the tournament in {pl}{suf} place{}", nm[*i], match pl { 2 => " and received $270.00.", 3 => " and received $180.00.", _ => "" })); }
        if left == 1 { let w = (0..s.n).find(|i| end[*i] > 0).unwrap(); o.push(format!("{} wins the tournament and receives $450.00 - congratulations!", nm[w])); } }
    o.push("*** SUMMARY ***".into()); let tot: i32 = ps.iter().map(|p| p.0).sum::<i32>() + rake;
    let det = if np > 1 { format!(" Main pot {}.{}", d(ps[0].0), (1..np).map(|k| format!(" {} {}.", if np == 2 { "Side pot".to_string() } else { format!("Side pot-{k}") }, d(ps[k].0))).collect::<String>()) } else { String::new() };
    o.push(format!("Total pot {}{det} | Rake {}", d(tot), d(rake))); if g.street > 0 { o.push(format!("Board [{}]", cs(g.shown()))); }
    for i in 0..s.n { let mut tag = String::new(); if i == g.btn { tag += " (button)"; } if i == sb { tag += " (small blind)"; } else if i == bb { tag += " (big blind)"; }
        let r = if fold_at[i] < 9 { match fold_at[i] { 0 => format!("folded before Flop{}", if put[i] || i == sb || i == bb { "" } else { " (didn't bet)" }), 1 => "folded on the Flop".into(), 2 => "folded on the Turn".into(), _ => "folded on the River".into() } } else if !sd { format!("collected ({})", d(won[i])) } else if won[i] > 0 { format!("showed [{}] and won ({}) with {}", cs(&s.hole[i]), d(won[i]), v(i)) } else { format!("showed [{}] and lost with {}", cs(&s.hole[i]), v(i)) };
        o.push(format!("Seat {}: {}{tag} {r}", i + 1, nm[i])); }
    o.join("\n") + "\n"
}
pub fn folder() -> std::path::PathBuf { let p = crate::db::dir().join("Hand histories"); let _ = std::fs::create_dir_all(&p); p }
/// Adds one hand to today's file, the way a poker client would.
pub fn append(s: &Spot, m: &Meta, text: &str) {
    use std::io::Write; let e = et(m.ts); let day: String = e[..10].replace('/', ""); let f = match m.tour { None => format!("HH{day} {} - ${}-${} - USD No Limit Hold'em.txt", m.table, s.sb, s.bb), Some((id, _)) => format!("HH{day} T{id} No Limit Hold'em $100 + $0.txt") };
    if let Ok(mut h) = std::fs::OpenOptions::new().create(true).append(true).open(folder().join(f)) { let _ = h.write_all(format!("{text}\n\n").as_bytes()); }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pots_match_settle() {
        let mut r = Rng::new(21);
        for t in 0..200_000u64 { let n = 2 + r.below(8); let st: Vec<i32> = (0..n).map(|_| 2 + r.below(300) as i32).collect(); let mut g = G::new(n, r.below(n), 1, 3, if t % 3 == 0 { 3 } else { 0 }, if t % 2 == 0 { 7 } else { 0 }, &st); crate::calib::deal(&mut g, &mut r);
            while !g.done { let a = match r.below(10) { 0..=1 => Act::Fold, 2..=6 => Act::Call, 7 => Act::To(g.max_to()), _ => Act::To(g.cur * 2 + r.below(60) as i32) }; g.apply(a); }
            let (b, _, p) = pots(&g); let mut o = g.stack; if let Some((i, x)) = b { o[i] += x; } for (_, w) in p { for (i, x) in w { o[i] += x; } } assert_eq!(&o[..n], &g.settle()[..n]); }
    }
    #[test]
    fn words_and_time() {
        let v = |s: &str| made(eval(parse_cards(s).iter().map(|c| bit(*c)).fold(0, |a, b| a | b)));
        assert_eq!(v("5dKd9d3d2hTd7d"), "a flush, King high"); assert_eq!(v("AcTc9d3d2hTd7d"), "a pair of Tens"); assert_eq!(v("QsTs8h7s8dTh2c"), "two pair, Tens and Eights"); assert_eq!(v("Ah2d3c4s5h9dKc"), "a straight, Ace to Five"); assert_eq!(v("AsKsQsJsTs2d3d"), "a Royal Flush"); assert_eq!(v("6s6h6dAcAh2d3d"), "a full house, Sixes full of Aces"); assert_eq!(v("6s6h6dAcKh2d3d"), "three of a kind, Sixes");
        assert_eq!(et(1797395047), "2026/12/15 20:24:07 PT [2026/12/15 23:24:07 ET]"); assert_eq!(et(1783000000), "2026/07/02 6:46:40 PT [2026/07/02 9:46:40 ET]"); assert_eq!(zone(1793511000, 0), "2026/11/01 1:30:00"); assert_eq!(zone(1793514600, 0), "2026/11/01 1:30:00");
    }
}
