// Developer checks: do the bots behave like the players they model, and are the grades sound?
use crate::{cards::*, game::*, policy::*, sim::*};
use rayon::prelude::*;
pub const SOFT: [usize; 8] = [REC, REC, STATION, REC, NIT, FIT, TAG, REC];
pub const MIXED: [usize; 8] = [REC, TAG, STATION, REC, FIT, LAG, NIT, REC];
pub const TOUGH: [usize; 8] = [TAG, PRO, REC, LAG, TAG, FIT, PRO, REC];
pub fn deal(g: &mut G, r: &mut Rng) { let mut d: [u8; 52] = std::array::from_fn(|i| i as u8); for i in 0..2 * g.n + 5 { let j = i + r.below(52 - i); d.swap(i, j); } for i in 0..g.n { g.hole[i] = [d[2 * i], d[2 * i + 1]]; } g.board.copy_from_slice(&d[2 * g.n..2 * g.n + 5]); }
#[derive(Default, Clone)]
struct S { n: f64, vpip: f64, pfr: f64, tb: f64, tbo: f64, saw: f64, wtsd: f64, won: f64, bets: f64, calls: f64, cbo: f64, cb: f64, fcb: f64, fcbo: f64, net: f64, sq: f64 }
pub fn stats() {
    for (name, tbl) in [("soft", SOFT), ("mixed", MIXED), ("tough", TOUGH)] {
        let n = 400_000usize;
        let res = (0..96usize).into_par_iter().map(|ch| {
            let mut s = vec![S::default(); 9]; let mut r = Rng::new(ch as u64 * 991 + 3); let mut flops = 0f64; let mut ways = 0f64; let mut pots = 0f64;
            for h in 0..n / 96 {
                let mut g = G::new(9, h % 9, 1, 3, 0, 7, &[300; 9]); deal(&mut g, &mut r);
                let mut pf = [0u8; MX]; pf[0] = SOLID as u8; for i in 0..8 { pf[i + 1] = tbl[i] as u8; }
                let (mut v, mut p, mut b3) = ([false; 9], [false; 9], [false; 9]); let mut b3o = [false; 9]; let mut sawf = false;
                while !g.done {
                    let i = g.turn; let a = bot_act(&g, &pf, 0.0, &mut r); let q = pf[i] as usize;
                    if g.street == 0 { if g.raises == 1 && g.opener as usize != i { b3o[i] = true; } match a { Act::Call if g.to_call() > 0 => v[i] = true, Act::To(_) => { v[i] = true; p[i] = true; if g.raises == 1 { b3[i] = true; } } _ => {} } }
                    else { match a { Act::To(_) => s[q].bets += 1.0, Act::Call if g.to_call() > 0 => s[q].calls += 1.0, _ => {} }
                        if g.street == 1 && g.cur == 0 && g.aggr == i as i8 { s[q].cbo += 1.0; if let Act::To(_) = a { s[q].cb += 1.0; } }
                        if g.street == 1 && g.raises == 1 && g.cur_aggr == g.aggr { s[q].fcbo += 1.0; if a == Act::Fold { s[q].fcb += 1.0; } } }
                    g.apply(a);
                    if g.street == 1 && !sawf { sawf = true; flops += 1.0; ways += g.live() as f64; for i in 0..9 { if !g.is_folded(i) { s[pf[i] as usize].saw += 1.0; } } }
                }
                pots += g.pot() as f64 / 3.0;
                let o = g.settle();
                for i in 0..9 { let q = pf[i] as usize; let d = (o[i] - 300) as f64 / 3.0; s[q].n += 1.0; s[q].net += d; s[q].sq += d * d; s[q].vpip += v[i] as u8 as f64; s[q].pfr += p[i] as u8 as f64; s[q].tb += b3[i] as u8 as f64; s[q].tbo += b3o[i] as u8 as f64; if g.live() > 1 && g.street == 3 && !g.is_folded(i) { s[q].wtsd += 1.0; if o[i] > 300 { s[q].won += 1.0; } } }
            }
            (s, flops, ways, pots)
        }).reduce(|| (vec![S::default(); 9], 0., 0., 0.), |mut a, b| { for i in 0..9 { let (x, y) = (&mut a.0[i], &b.0[i]); macro_rules! ad { ($($f:ident)*) => { $(x.$f += y.$f;)* } } ad!(n vpip pfr tb tbo saw wtsd won bets calls cbo cb fcb fcbo net sq); } (a.0, a.1 + b.1, a.2 + b.2, a.3 + b.3) });
        println!("\n== {name}: flop seen {:.0}%, {:.1} players/flop, avg pot {:.1}bb", 100. * res.1 / n as f64, res.2 / res.1, res.3 / n as f64);
        println!("{:18}{:>7}{:>6}{:>6}{:>6}{:>7}{:>7}{:>6}{:>7}{:>9}{:>10}", "player", "VPIP", "PFR", "3bet", "AF", "cbet", "f2cb", "WTSD", "W$SD", "bb/100", "sd/100");
        for (i, x) in res.0.iter().enumerate().filter(|(_, x)| x.n > 0.0) { let m = x.net / x.n; println!("{:18}{:7.1}{:6.1}{:6.1}{:6.1}{:7.0}{:7.0}{:6.0}{:7.0}{:9.1}{:10.0}", PROFS[i].name, 100. * x.vpip / x.n, 100. * x.pfr / x.n, 100. * x.tb / x.tbo, x.bets / x.calls, 100. * x.cb / x.cbo, 100. * x.fcb / x.fcbo, 100. * x.wtsd / x.saw, 100. * x.won / x.wtsd, 100. * m, (x.sq / x.n - m * m).sqrt() * 10.); }
    }
}
pub fn hs() {
    for (h, b) in [("AsJd", "Jh7c2d"), ("AsJd", "Jh7c2d5s9c"), ("QsQd", "Jh7c2d5s9c"), ("8s7d", "Jh7c2d5s9c"), ("As4d", "Jh7c2d5s9c"), ("JsTd", "Jh7c2d5s9c"), ("AsKd", "KhTc9d8s2c"), ("AsAd", "KhTh9d8s2h"), ("2s3d", "KhTc9d8s2c"), ("9s8s", "7h6c2d"), ("AhKd", "Qc7s2d")] {
        let x = parse_cards(h); let bd = parse_cards(b); let mut rk = [0u32; NC]; board_ranks(&bd, &mut rk); let k = tb().idx[x[0] as usize][x[1] as usize] as usize; let d = describe([x[0], x[1]], &bd); println!("{h} {b:12} hs {:.3} hit {:.2}  {}", hs_of(&rk, rk[k]), d.draw.hit(), d.label); }
    let p = pre_rank(); let mut o: Vec<usize> = (0..169).collect(); o.sort_by(|a, b| p[*a].partial_cmp(&p[*b]).unwrap());
    println!("{}", o.iter().take(75).map(|i| format!("{}:{:.0}", h169_name(*i), p[*i] * 100.)).collect::<Vec<_>>().join(" "));
}
pub fn spots() {
    // hand-built spots with a known right answer
    let run = |title: &str, hero: &str, board: &str, acts: &[Act], prof: usize| {
        let mut g = G::new(9, 0, 1, 3, 0, 7, &[300; 9]); let mut pf = [prof as u8; MX]; pf[0] = SOLID as u8; // hero is the button, seat 0
        let mut rg = Ranges::new(9); let b = parse_cards(board); for (i, c) in b.iter().enumerate() { g.board[i] = *c; }
        for a in acts { rg.observe(&g, &pf, 0.0, *a); g.apply(*a); }
        let me = g.turn; let h = parse_cards(hero); g.hole[me] = [h[0], h[1]];
        let c = candidates(&g); let t = std::time::Instant::now(); let r = rollout(&g, &rg, &pf, &None, 0.0, &c, 12000, 5);
        println!("{title}\n   {} | eq {:.0}% pot {} call {} | {:.0}ms", g.pos(me), r.eq * 100., g.pot(), g.to_call(), t.elapsed().as_secs_f64() * 1e3);
        println!("   {}", r.evs.iter().enumerate().map(|(i, e)| format!("{}{:?} {:+.2}(±{:.2}) fo{:.0}%", if i == r.best { "*" } else { "" }, e.act, e.ev, e.d_se, e.foldout * 100.)).collect::<Vec<_>>().join("  "));
    };
    use Act::*; let f = Fold;
    run("UTG rec folds round to BTN, 72o: fold", "7s2d", "", &[f, f, f, f, f, f], REC);
    run("BTN AA first in: raise", "AsAd", "", &[f, f, f, f, f, f], REC);
    run("UTG KJo (bot tags): fold", "KsJd", "", &[], TAG);
    run("UTG AQo", "AsQd", "", &[], REC);
    run("UTG 99", "9s9d", "", &[], REC);
    run("UTG T9s", "Ts9s", "", &[], REC);
    run("UTG A8o: fold", "As8d", "", &[], REC);
    run("BTN AQo over 2 rec limpers: raise big", "AsQd", "", &[Call, f, Call, f, f, f], REC);
    run("BTN 55 over 3 limpers: overlimp", "5s5d", "", &[Call, Call, Call, f, f, f], REC);
    run("QQ vs nit 3bet (BTN opened)", "QsQd", "", &[f, f, f, f, f, f, To(12), f, To(45)], NIT);
    run("AA vs nit 3bet: raise", "AsAd", "", &[f, f, f, f, f, f, To(12), f, To(45)], NIT);
    let hu = |x: &[Act]| { let mut v = vec![f, f, f, f, f, f, To(12), f, Call]; v.extend_from_slice(x); v };
    run("c-bet AK high dry vs fit-or-fold: bet small", "AsKd", "Qc7s2d", &hu(&[Call]), FIT);
    run("c-bet AK high dry vs station: check more", "AsKd", "Qc7s2d", &hu(&[Call]), STATION);
    run("TPTK flop vs station: bet big", "AsQd", "Qc7s2d", &hu(&[Call]), STATION);
    run("river TPTK vs station, checked to: bet big", "AsQd", "Qc7s2d5h9c", &hu(&[Call, To(16), Call, Call, To(38), Call, Call]), STATION);
    run("river missed draw vs station: check", "JsTs", "Qs7s2d5h4c", &hu(&[Call, To(16), Call, Call, To(38), Call, Call]), STATION);
    run("river missed draw vs fit: bluff?", "JsTs", "Qs7s2d5h4c", &hu(&[Call, To(16), Call, Call, To(38), Call, Call]), FIT);
    run("river TPTK facing pot bet from nit raise line: fold", "AsQd", "Qc7s2d5h9c", &hu(&[Call, To(16), To(50), Call, To(80)]), NIT);
    run("river TPTK facing pot bet from maniac: call", "AsQd", "Qc7s2d5h9c", &hu(&[Call, To(16), Call, Call, Call, To(50)]), MANIAC);
    run("flush draw flop facing 2/3 bet", "As4s", "Ks7s2d", &hu(&[To(18)]), REC);
    run("gutshot river-less facing pot bet: fold", "Jc8d", "Qs9s2d", &hu(&[To(26)]), REC);
    run("set on flop vs rec bet: raise", "7c7d", "Ks7s2d", &hu(&[To(18)]), REC);
}
/// Does following the grader's top choice actually win more than the baseline style? Same cards for both.
pub fn improve(n: usize) {
    for (name, tbl) in [("soft", SOFT), ("tough", TOUGH)] {
        let rows: Vec<(f64, f64)> = (0..n).map(|h| {
            let mut out = [0f64; 2];
            for mode in 0..2 {
                let mut r = Rng::new(h as u64 * 7 + 1); let mut g = G::new(9, h % 9, 1, 3, 0, 7, &[300; 9]); deal(&mut g, &mut r);
                let mut pf = [0u8; MX]; for i in 0..8 { pf[i + 1] = tbl[i] as u8; } let mut rg = Ranges::new(9); let mut rb = Rng::new(h as u64 * 13 + 2);
                while !g.done {
                    let a = if g.turn == 0 && mode == 1 { let c = candidates(&g); let x = rollout(&g, &rg, &pf, &None, 0.0, &c, 960, r.next()); let base = { let mut q = Rng::new(h as u64 + 99); bot_act(&g, &pf, 0.0, &mut q) };
                            let b = &x.evs[x.best]; let near = (0..c.len()).min_by_key(|i| match (c[*i], base) { (Act::To(a), Act::To(b)) => (a - b).abs(), (a, b) if a == b => 0, _ => 99999 }).unwrap();
                            if b.ev - x.evs[near].ev > 2.0 * x.evs[near].d_se { b.act } else { base } }
                        else if g.turn == 0 { let mut q = Rng::new(h as u64 + 99); bot_act(&g, &pf, 0.0, &mut q) } else { bot_act(&g, &pf, 0.0, &mut rb) };
                    if g.turn != 0 { rg.observe(&g, &pf, 0.0, a); } g.apply(a);
                }
                out[mode] = (g.settle()[0] - 300) as f64 / 3.0;
            }
            (out[0], out[1])
        }).collect();
        let m = |f: &dyn Fn(&(f64, f64)) -> f64| { let a = rows.iter().map(|x| f(x)).sum::<f64>() / n as f64; let v = rows.iter().map(|x| (f(x) - a).powi(2)).sum::<f64>() / n as f64; (a * 100., (v / n as f64).sqrt() * 100.) };
        let (a, b, d) = (m(&|x| x.0), m(&|x| x.1), m(&|x| x.1 - x.0));
        println!("{name}: baseline {:+.1}±{:.1}  grader {:+.1}±{:.1}  gain {:+.1}±{:.1} bb/100", a.0, a.1, b.0, b.1, d.0, d.1);
    }
}
pub fn tiers() {
    let mut r = Rng::new(5); let mut m: std::collections::BTreeMap<(usize, String), Vec<f32>> = Default::default();
    for _ in 0..3000 { for nb in 3..=5 { let mut b: Vec<u8> = vec![]; while b.len() < nb { let c = r.below(52) as u8; if !b.contains(&c) { b.push(c) } } let p = board_pct(&b);
        for _ in 0..40 { let k = r.below(NC); if p[k] < 0.0 { continue; } let d = describe(tb().combos[k], &b); let l = d.label.split(" + ").next().unwrap().to_string(); let l = l.split('(').next().unwrap().trim().to_string() + if l.contains("kicker") { l.split(", ").last().unwrap() } else { "" }; let l = if l.contains("high") && !l.contains("ace") { "lower high".into() } else if l.starts_with("pocket") { "pocket under one".into() } else { l }; m.entry((nb, l)).or_default().push(p[k]); } } }
    for ((n, l), mut v) in m { if v.len() < 60 { continue; } v.sort_by(|a, b| a.partial_cmp(b).unwrap()); let q = |x: f32| v[((v.len() - 1) as f32 * x) as usize]; println!("{n} {l:34} n{:6}  10% {:.2}  50% {:.2}  90% {:.2}", v.len(), q(0.1), q(0.5), q(0.9)); }
}
pub fn why(n: usize) {
    use std::collections::HashMap;
    for (name, tbl) in [("soft", SOFT), ("tough", TOUGH)] {
        let mut m: HashMap<String, (f64, usize, String)> = HashMap::new(); let mut tot: HashMap<String, usize> = HashMap::new();
        for h in 0..n {
            let mut r = Rng::new(h as u64 * 7 + 1); let mut g = G::new(9, h % 9, 1, 3, 0, 7, &[300; 9]); deal(&mut g, &mut r);
            let mut pf = [0u8; MX]; for i in 0..8 { pf[i + 1] = tbl[i] as u8; } let mut rg = Ranges::new(9); let mut rb = Rng::new(h as u64 * 13 + 2);
            while !g.done && !g.is_folded(0) {
                let a = bot_act(&g, &pf, 0.0, &mut rb);
                if g.turn == 0 {
                    let c = candidates(&g); let x = rollout(&g, &rg, &pf, &None, 0.0, &c, 960, r.next());
                    let near = (0..c.len()).min_by_key(|i| match (c[*i], a) { (Act::To(a), Act::To(b)) => (a - b).abs(), (a, b) if a == b => 0, _ => 99999 }).unwrap();
                    let b = &x.evs[x.best]; let gain = b.ev - x.evs[near].ev; let pot = g.pot(); let tc = g.to_call();
                    let nm = |a: Act| match a { Act::Fold => "fold".into(), Act::Call => if tc > 0 { "call".into() } else { "check".to_string() }, Act::To(x) => if g.street == 0 { "raise".into() } else { let f = (x - g.cur) as f32 / (pot + tc) as f32; format!("bet{}", if f < 0.45 { "S" } else if f < 0.8 { "M" } else if f < 1.2 { "P" } else { "XL" }) } };
                    let d = describe(g.hole[0], g.shown()); let fac = if tc > 0 { "facing" } else { "open" };
                    let k0 = format!("{} {} tier{} {}way", ["pre", "flop", "turn", "river"][g.street as usize], fac, d.tier, g.live().min(3));
                    *tot.entry(k0.clone()).or_default() += 1;
                    if gain > 2.0 * x.evs[near].d_se && gain > 0.2 { let e = m.entry(format!("{k0}: {} -> {}", nm(a), nm(b.act))).or_insert((0.0, 0, String::new())); e.0 += gain as f64; e.1 += 1; if e.1 <= 2 { e.2 += &format!(" [{}{} {} pot{} {:.1}]", card_str(g.hole[0][0]), card_str(g.hole[0][1]), g.shown().iter().map(|c| card_str(*c)).collect::<String>(), pot, gain); } }
                }
                if g.turn != 0 { rg.observe(&g, &pf, 0.0, a); } g.apply(a);
            }
        }
        let mut v: Vec<_> = m.into_iter().collect(); v.sort_by(|a, b| b.1 .0.partial_cmp(&a.1 .0).unwrap());
        println!("== {name}"); for (k, x) in v.iter().take(26) { println!("{:6.1} bb/100  n{:5}  {k} {}", x.0 * 100. / n as f64, x.1, x.2); }
    }
}
/// How often each kind of decision comes up per 100 hands for a solid player.
pub fn freq() {
    let mut m: std::collections::BTreeMap<&str, usize> = Default::default(); let n = 40000; let mut r = Rng::new(3);
    for h in 0..n { let mut g = G::new(9, h % 9, 1, 3, 0, 7, &[300; 9]); deal(&mut g, &mut r); let mut pf = [0u8; MX]; for i in 0..8 { pf[i + 1] = SOFT[i] as u8; } while !g.done { if g.turn == 0 { *m.entry(crate::spot::concept(&g)).or_default() += 1; } let a = bot_act(&g, &pf, 0.0, &mut r); g.apply(a); } }
    for (k, v) in m { println!("{k:20} {:.1}", v as f64 * 100.0 / n as f64); }
}
/// Grade simulated players with the same grader the app uses, to set honest level thresholds.
pub fn level(n: usize) {
    use crate::spot::*; use std::collections::HashMap;
    for (tn, tbl) in [("soft", SOFT), ("mixed", MIXED), ("tough", TOUGH)] { for who in [SOLID, REC, STATION] {
        let (mut tot, mut dec, mut bad) = (0f64, 0usize, 0usize); let mut by: HashMap<&str, (f64, usize)> = HashMap::new(); let mut r = Rng::new(77);
        for h in 0..n {
            let mut g = G::new(9, h % 9, 1, 3, 0, 7, &[300; 9]); deal(&mut g, &mut r); let mut pf = [0u8; MX]; for i in 0..8 { pf[i + 1] = tbl[i] as u8; }
            let mut s = Spot { n: 9, btn: h % 9, sb: 1, bb: 3, ante: 0, drop: 7, stacks: vec![300; 9], profs: pf, names: vec!["X".into(); 9], prize: None, pressure: 0.0, hero: 0, hole: g.hole, board: g.board, acts: vec![] };
            while !g.done && !g.is_folded(0) {
                let a = if g.turn == 0 { let mut q = pf; q[0] = who as u8; let a = bot_act(&g, &q, 0.0, &mut r); let b = s.build(); let x = analyse(&s, &b, Some(a), 4800); tot += x.loss as f64; dec += 1; bad += (x.loss > 0.0) as usize; let e = by.entry(x.concept).or_default(); e.0 += x.loss as f64; e.1 += 1; a } else { bot_act(&g, &pf, 0.0, &mut r) };
                s.acts.push(a); g.apply(a);
            }
        }
        let mut v: Vec<_> = by.into_iter().collect(); v.sort_by(|a, b| b.1 .0.partial_cmp(&a.1 .0).unwrap());
        println!("{tn:6} {:16} gives up {:6.1}bb/100, right {:.0}% | {}", PROFS[who].name, tot * 100. / n as f64, 100. - 100. * bad as f64 / dec as f64, v.iter().take(7).map(|(k, x)| format!("{k} {:.1} ({:.2} ea)", x.0 * 100. / n as f64, x.0 / x.1 as f64)).collect::<Vec<_>>().join(", "));
    } }
}

/// Old grader against new grader against solid play, same cards and same opponents.
pub fn versus(n: usize) {
    use std::sync::atomic::Ordering::Relaxed;
    for (name, tbl) in [("soft", SOFT), ("mixed", MIXED), ("tough", TOUGH)] {
        let mut rows = vec![];
        for h in 0..n { let mut out = [0f64; 3];
            for mode in 0..3 { MODE.store(if mode == 1 { 0 } else { 3 }, Relaxed);
                let mut r = Rng::new(h as u64 * 7 + 1); let mut g = G::new(9, h % 9, 1, 3, 0, 7, &[300; 9]); deal(&mut g, &mut r); let mut pf = [0u8; MX]; for i in 0..8 { pf[i + 1] = tbl[i] as u8; } let mut rg = Ranges::new(9); let mut rb = Rng::new(h as u64 * 13 + 2); let mut sd = Rng::new(h as u64 + 5);
                while !g.done {
                    let a = if g.turn == 0 { let base = { let mut q = Rng::new(h as u64 + 99); bot_act(&g, &pf, 0.0, &mut q) }; if mode == 0 { base } else { let c = candidates(&g); let x = rollout(&g, &rg, &pf, &None, 0.0, &c, 1440, sd.next()); let b = &x.evs[x.best]; let near = (0..c.len()).min_by_key(|i| match (c[*i], base) { (Act::To(a), Act::To(b)) => (a - b).abs(), (a, b) if a == b => 0, _ => 99999 }).unwrap(); if b.ev - x.evs[near].ev > 2.0 * x.evs[near].d_se { b.act } else { base } } } else { bot_act(&g, &pf, 0.0, &mut rb) };
                    if g.turn != 0 { rg.observe(&g, &pf, 0.0, a); } g.apply(a);
                } out[mode] = (g.settle()[0] - 300) as f64 / 3.0; }
            rows.push(out); }
        let m = |f: &dyn Fn(&[f64; 3]) -> f64| { let a = rows.iter().map(|x| f(x)).sum::<f64>() / n as f64; let v = rows.iter().map(|x| (f(x) - a).powi(2)).sum::<f64>() / n as f64; format!("{:+.1}±{:.1}", a * 100., (v / n as f64).sqrt() * 100.) };
        println!("{name}: solid {}  old grader {}  new grader {}  | new-solid {}  new-old {}", m(&|x| x[0]), m(&|x| x[1]), m(&|x| x[2]), m(&|x| x[2] - x[0]), m(&|x| x[2] - x[1]));
    }
}

/// Reference value: play each option out from the decision, re-planning with the grader at every later decision.
pub fn truth(g: &G, rg: &Ranges, pf: &[u8; MX], c: &[Act], n: usize, seed: u64) -> Vec<(f64, f64)> {
    let me = g.turn; let t = tb(); let dead: u64 = g.shown().iter().chain(g.hole[me].iter()).map(|x| bit(*x)).fold(0, |a, b| a | b);
    let opp: Vec<usize> = (0..g.n).filter(|i| *i != me && !g.is_folded(*i)).collect(); let sm: Vec<Sampler> = opp.iter().map(|i| Sampler::new(&rg.w[*i], dead)).collect();
    let rows: Vec<Vec<f64>> = (0..n).into_par_iter().map(|k| { let mut r = Rng::new(seed ^ (k as u64 + 3) * 104729); let mut x = *g; let mut used;
        loop { used = dead; let mut ok = true; for (j, o) in opp.iter().enumerate() { let q = sm[j].draw(&mut r); if t.mask[q] & used != 0 { ok = false; break; } used |= t.mask[q]; x.hole[*o] = t.combos[q]; } if ok { break; } }
        for b in g.nboard()..5 { loop { let z = r.below(52) as u8; if used & bit(z) == 0 { used |= bit(z); x.board[b] = z; break; } } }
        let s0 = r.next();
        c.iter().map(|a| { if *a == Act::Fold { return 0.0; } let mut y = x; let mut rr = Rng::new(s0); let mut rg = rg.clone(); y.apply(*a);
            while !y.done { let a = if y.turn == me { let cs = candidates(&y); let v = rollout_one(&y, &rg, pf, &None, 0.0, &cs, 480, rr.next(), false); cs[v.best] } else { let a = bot_act(&y, pf, 0.0, &mut rr); rg.observe(&y, pf, 0.0, a); a }; y.apply(a); }
            (y.settle()[me] - g.stack[me]) as f64 / g.bb as f64 }).collect() }).collect();
    (0..c.len()).map(|i| { let m = rows.iter().map(|r| r[i]).sum::<f64>() / n as f64; let v = rows.iter().map(|r| (r[i] - m).powi(2)).sum::<f64>() / n as f64; (m, (v / n as f64).sqrt()) }).collect()
}
pub fn gold(hands: usize) {
    let mut r = Rng::new(4242); let mut cat: std::collections::BTreeMap<&str, Vec<[f64; 4]>> = Default::default(); let mut shown = 0;
    for h in 0..hands {
        let tbl = [SOFT, MIXED, TOUGH][h % 3]; let mut g = G::new(9, r.below(9), 1, 3, 0, 7, &[300; 9]); deal(&mut g, &mut r); let mut pf = [0u8; MX]; for i in 0..8 { pf[i + 1] = tbl[i] as u8; } let mut rg = Ranges::new(9);
        while !g.done && !g.is_folded(0) {
            if g.turn == 0 && g.street > 0 && g.to_call() > 0 {
                let d = describe(g.hole[0], g.shown()); let c = candidates(&g); let v = rollout_one(&g, &rg, &pf, &None, 0.0, &c, 4800, r.next(), false); let w = rollout_one(&g, &rg, &pf, &None, 0.0, &c, 4800, r.next(), true);
                let po = g.to_call() as f32 / (g.pot() + g.to_call()) as f32; let k = if d.tier >= 5 && v.best == 0 { if v.eq >= po { "strong hand, grader folds, equity covers price" } else { "strong hand, grader folds, equity short" } } else if d.tier >= 5 { "strong hand, grader continues" } else if v.best == 0 && v.eq >= po { "weaker hand, grader folds, equity covers price" } else { "other" };
                let lim = if k == "other" { 60 } else if k.starts_with("strong hand, grader c") { 60 } else { 110 };
                if cat.get(k).map(|x| x.len()).unwrap_or(0) < lim && g.street < 3 {
                    let tr = truth(&g, &rg, &pf, &c[..2], 120, r.next()); cat.entry(k).or_default().push([v.evs[1].ev as f64, w.evs[1].ev as f64, tr[1].0, tr[1].1]);
                    if k.starts_with("strong hand, grader folds, equity c") && shown < 12 { shown += 1; println!("  {}{} on {} call {} into {} eq {:.0}% need {:.0}% | call EV: grader {:+.1}, range-aware {:+.1}, played out {:+.1}±{:.1}", card_str(g.hole[0][0]), card_str(g.hole[0][1]), g.shown().iter().map(|c| card_str(*c)).collect::<String>(), g.to_call(), g.pot(), v.eq * 100., po * 100., v.evs[1].ev, w.evs[1].ev, tr[1].0, tr[1].1); }
                }
            }
            let a = if g.turn == 0 { let mut q = r.clone(); r.next(); bot_act(&g, &pf, 0.0, &mut q) } else { bot_act(&g, &pf, 0.0, &mut r) }; if g.turn != 0 { rg.observe(&g, &pf, 0.0, a); } g.apply(a);
        }
    }
    println!("\nEV of calling compared with folding, flop and turn, in bb");
    for (k, v) in cat { let n = v.len() as f64; let m = |i: usize| v.iter().map(|x| x[i]).sum::<f64>() / n; let sd = (v.iter().map(|x| (x[2] - m(2)).powi(2)).sum::<f64>() / n / n).sqrt(); let wrong = v.iter().filter(|x| x[0] < 0.0 && x[2] > 2.0 * x[3]).count();
        println!("{k:48} n{:4}  grader {:+6.1}  range-aware {:+6.1}  played out {:+6.1}±{:.1}   clearly wrong folds {}", v.len(), m(0), m(1), m(2), sd, wrong); }
}
/// When the app calls something a mistake, is it one? Checks flagged decisions against the played-out reference.
pub fn audit(per: usize) {
    use crate::spot::*; let mut r = Rng::new(909); let mut cat: std::collections::BTreeMap<String, Vec<[f64; 3]>> = Default::default(); let t0 = std::time::Instant::now();
    for h in 0..200_000usize {
        if t0.elapsed().as_secs() > 520 { break; }
        let tbl = [SOFT, MIXED, TOUGH][h % 3]; let mut g = G::new(9, r.below(9), 1, 3, 0, 7, &[300; 9]); deal(&mut g, &mut r); let mut pf = [0u8; MX]; for i in 0..8 { pf[i + 1] = tbl[i] as u8; }
        let style = [REC, STATION, SOLID, LAG, FIT][r.below(5)]; let mut s = Spot { n: 9, btn: g.btn, sb: 1, bb: 3, ante: 0, drop: 7, stacks: vec![300; 9], profs: pf, names: vec!["X".into(); 9], prize: None, pressure: 0.0, hero: 0, hole: g.hole, board: g.board, acts: vec![] };
        while !g.done && !g.is_folded(0) {
            let a = if g.turn == 0 { let mut q = pf; q[0] = style as u8; let a = bot_act(&g, &q, 0.0, &mut r);
                if g.street > 0 || g.raises > 0 { let b = s.build(); let x = analyse(&s, &b, Some(a), 4800);
                    if x.loss > 0.0 { let cs: Vec<Act> = x.opts.iter().filter(|o| o.best || o.chosen).map(|o| match o.kind { "fold" => Act::Fold, "raise" => Act::To(o.to), _ => Act::Call }).collect(); let bi = x.opts.iter().filter(|o| o.best || o.chosen).position(|o| o.best).unwrap(); let tc = g.to_call();
                        let cover = x.eq >= x.need; let k = format!("{:8} {:6}->{:6}{}", ["preflop", "flop", "turn", "river"][g.street as usize], kind(cs[1 - bi], tc), kind(cs[bi], tc), if tc > 0 && kind(cs[bi], tc) == "fold" { if cover { " equity covers" } else { " equity short" } } else { "" });
                        if cat.get(&k).map(|v| v.len()).unwrap_or(0) < per { let tr = truth(&g, &b.rg, &pf, &cs, 200, r.next()); cat.entry(k).or_default().push([x.loss as f64, tr[bi].0 - tr[1 - bi].0, (tr[0].1.powi(2) + tr[1].1.powi(2)).sqrt()]); } } }
                a } else { bot_act(&g, &pf, 0.0, &mut r) };
            s.acts.push(a); g.apply(a);
        }
        if h % 50 == 0 && cat.len() > 20 && cat.values().all(|v| v.len() >= per) { break; }
    }
    println!("{:38}{:>5}{:>12}{:>18}{:>16}", "chosen -> grader's best", "n", "says lost", "really lost", "wrong flags");
    for (k, v) in cat { let n = v.len() as f64; if n < 5.0 { continue; } let m = |i: usize| v.iter().map(|x| x[i]).sum::<f64>() / n; let mt = m(1); let se = (v.iter().map(|x| (x[1] - mt).powi(2)).sum::<f64>()).sqrt() / n; println!("{k:38}{:5}{:10.1}bb{:10.1}±{:<5.1}bb{:10.0}%", v.len(), m(0), mt, se, 100. * v.iter().filter(|x| x[1] < -2.0 * x[2]).count() as f64 / n); }
}

/// How far the quick estimate of a call is from the played-out value, as a share of the final pot, by spare equity.
pub fn callbias(per: usize) {
    let mut r = Rng::new(31337); let ed = [-0.10f32, -0.05, 0.0, 0.05, 0.12, 0.25]; let mut v: Vec<Vec<[f64; 3]>> = vec![vec![]; 5]; let t0 = std::time::Instant::now();
    for h in 0..400_000usize { if t0.elapsed().as_secs() > 420 || v.iter().all(|x| x.len() >= per) { break; }
        let tbl = [SOFT, SOFT, MIXED, TOUGH][h % 4]; let mut g = G::new(9, r.below(9), 1, 3, 0, 7, &[300; 9]); deal(&mut g, &mut r); let mut pf = [0u8; MX]; for i in 0..8 { pf[i + 1] = tbl[i] as u8; } let mut rg = Ranges::new(9); let style = [SOLID, REC][h % 2] as u8;
        while !g.done && !g.is_folded(0) {
            if g.turn == 0 && (g.street == 1 || g.street == 2) && g.to_call() > 0 { let c = [Act::Fold, Act::Call]; let x = rollout_one(&g, &rg, &pf, &None, 0.0, &c, 4800, r.next(), false); let fin = (g.pot() + g.to_call()) as f64 / 3.0; let d = x.eq - g.to_call() as f32 / (g.pot() + g.to_call()) as f32;
                if let Some(b) = (0..5).find(|b| d >= ed[*b] && d < ed[*b + 1]) { if v[b].len() < per { let t = truth(&g, &rg, &pf, &c, 150, r.next()); v[b].push([x.evs[1].ev as f64 / fin, t[1].0 / fin, fin]); } } }
            let a = if g.turn == 0 { let mut q = pf; q[0] = style; bot_act(&g, &q, 0.0, &mut r) } else { bot_act(&g, &pf, 0.0, &mut r) }; if g.turn != 0 { rg.observe(&g, &pf, 0.0, a); } g.apply(a);
        } }
    for b in 0..5 { let x = &v[b]; let n = x.len() as f64; let m = |i: usize| x.iter().map(|y| y[i]).sum::<f64>() / n; let d = m(1) - m(0); let se = (x.iter().map(|y| (y[1] - y[0] - d).powi(2)).sum::<f64>()).sqrt() / n; println!("spare equity {:+.0}..{:+.0}%  n{:4}  quick {:+.3}  played out {:+.3}  gap {:+.3}±{:.3} of final pot (avg {:.0}bb)", ed[b] * 100., ed[b + 1] * 100., x.len(), m(0), m(1), d, se, m(2)); }
}
/// The same bias for every kind of action, flop and turn, so a correction doesn't tilt one against another.
pub fn kindbias(per: usize) {
    let mut r = Rng::new(555); let mut m: std::collections::BTreeMap<(&str, u8, bool), Vec<f64>> = Default::default(); let t0 = std::time::Instant::now();
    for h in 0..400_000usize { if t0.elapsed().as_secs() > 480 { break; }
        let tbl = [SOFT, SOFT, MIXED, TOUGH][h % 4]; let mut g = G::new(9, r.below(9), 1, 3, 0, 7, &[300; 9]); deal(&mut g, &mut r); let mut pf = [0u8; MX]; for i in 0..8 { pf[i + 1] = tbl[i] as u8; } let mut rg = Ranges::new(9); let style = [SOLID, REC][h % 2] as u8;
        while !g.done && !g.is_folded(0) {
            if g.turn == 0 && (g.street == 1 || g.street == 2) && g.live() <= 4 { let tc = g.to_call(); let mut c: Vec<Act> = candidates(&g).into_iter().filter(|a| *a != Act::Fold).collect(); c.truncate(3); let need = c.iter().any(|a| m.get(&(crate::spot::kind(*a, tc), g.street, tc > 0)).map(|x| x.len()).unwrap_or(0) < per);
                if need { let x = rollout_one(&g, &rg, &pf, &None, 0.0, &c, 4800, r.next(), false); let t = truth(&g, &rg, &pf, &c, 110, r.next()); let p = (g.pot() + tc) as f64 / 3.0; for (i, a) in c.iter().enumerate() { m.entry((crate::spot::kind(*a, tc), g.street, tc > 0)).or_default().push((t[i].0 - x.evs[i].ev as f64) / p); } } }
            let a = if g.turn == 0 { let mut q = pf; q[0] = style; bot_act(&g, &q, 0.0, &mut r) } else { bot_act(&g, &pf, 0.0, &mut r) }; if g.turn != 0 { rg.observe(&g, &pf, 0.0, a); } g.apply(a);
        }
        if m.len() >= 8 && m.values().all(|x| x.len() >= per) { break; } }
    for ((k, s, f), v) in m { let n = v.len() as f64; let a = v.iter().sum::<f64>() / n; let se = v.iter().map(|x| (x - a).powi(2)).sum::<f64>().sqrt() / n; println!("{:5} {:6} {:12} n{:4}  gap {:+.3}±{:.3} of pot", ["", "flop", "turn"][s as usize], k, if f { "facing a bet" } else { "unopened" }, v.len(), a, se); }
}
/// The bots have known styles. Does the classifier name them?
pub fn archetype(skip: bool) {
    use crate::style::*; let want = [(REC, "lp"), (STATION, "station"), (NIT, "rock"), (FIT, "lp"), (TAG, "tag"), (LAG, "lag"), (MANIAC, "maniac"), (PRO, "tag")];
    println!("{:18}{:>12}{:>12}{:>12}   typical read at 300 hands", "bot", "25 hands", "100 hands", "300 hands");
    for (q, w) in want { let mut out = vec![]; let mut last = String::new();
        for n in [25usize, 100, 300] { let runs = 200; let r: Vec<(usize, f64, Cnt)> = (0..runs).into_par_iter().map(|k| { let mut r = Rng::new(k as u64 * 37 + n as u64 * 1009 + q as u64); let mut c = Cnt { hands: n as u32, ..Default::default() };
                for h in 0..n { let tbl = if k % 2 == 0 { SOFT } else { MIXED }; let mut g = G::new(9, h % 9, 1, 3, 0, 7, &[300; 9]); deal(&mut g, &mut r); let mut pf = [0u8; MX]; pf[0] = q as u8; for i in 0..8 { pf[i + 1] = tbl[i] as u8; } let (mut v, mut p, mut saw) = (false, false, false);
                    let mut first = true; while !g.done { let mut a = bot_act(&g, &pf, 0.0, &mut r); if g.turn == 0 { if skip && first && g.street == 0 && crate::app::clear_fold(&g, 0) { a = Act::Fold; } first = false; let (x, y) = tally(&mut c, &g, 0, a); v |= x; p |= y; } g.apply(a); if g.street > 0 && !g.is_folded(0) { saw = true; } }
                    c.vpip += v as u32; c.pfr += p as u32; if saw { c.saw += 1; if !g.is_folded(0) && g.live() > 1 { c.sd += 1; } } }
                let o = odds(&c); let b = (0..7).max_by(|a, b| o[*a].partial_cmp(&o[*b]).unwrap()).unwrap(); (b, o[b], c) }).collect();
            out.push(100. * r.iter().filter(|x| TYPES[x.0].id == w).count() as f64 / runs as f64);
            if n == 300 { let mut cnt = [0; 7]; for x in &r { cnt[x.0] += 1; } let b = (0..7).max_by_key(|i| cnt[*i]).unwrap(); let s = |f: &dyn Fn(&Cnt) -> f64| r.iter().map(|x| f(&x.2)).sum::<f64>() / runs as f64; last = format!("{} | VPIP {:.0} PFR {:.0} AF {:.1} WTSD {:.0} | sure {:.0}%", TYPES[b].name, s(&|c| c.vpip as f64 / 3.), s(&|c| c.pfr as f64 / 3.), s(&|c| c.agg as f64 / c.call.max(1) as f64), s(&|c| 100. * c.sd as f64 / c.saw.max(1) as f64), 100. * r.iter().map(|x| x.1).sum::<f64>() / runs as f64); } }
        println!("{:18}{:>11.0}%{:>11.0}%{:>11.0}%   {last}", PROFS[q].name, out[0], out[1], out[2]); }
}
pub fn kings() {
    for (nm, prof) in [("table of solid regulars", TAG), ("table of recreational players", REC)] { let mut out = vec![];
        for h in ["K9s", "K8s", "K7s", "K6s", "K5s", "K4s", "K3s", "K2s", "A9s", "A6s", "A5s", "A4s", "A2s", "Q9s", "76s", "98s"] { let i = h169_parse(h).unwrap(); let k = (0..NC).find(|k| tb().h169[*k] as usize == i).unwrap();
            let mut g = G::new(9, 0, 1, 3, 0, 7, &[300; 9]); let mut pf = [prof as u8; MX]; let mut rg = Ranges::new(9); for _ in 0..2 { rg.observe(&g, &pf, 0.0, Act::Fold); g.apply(Act::Fold); } pf[g.turn] = SOLID as u8; g.hole[g.turn] = tb().combos[k];
            let x = rollout(&g, &rg, &pf, &None, 0.0, &[Act::Fold, Act::To(9)], 400_000, 11); let e = &x.evs[1]; out.push(format!("{h} {:+.2}", e.ev)); let _ = e.se; if h == "K2s" || h == "98s" { out.push(format!("(±{:.2})", x.evs[1].se)); } }
        println!("MP raise to 3bb, {nm}: {}", out.join("  ")); }
}
/// How often each player type folds to a bet, by street, size and what they hold. Compared against what coaches report.
pub fn folds() {
    use std::collections::BTreeMap; type K = (usize, u8, u8); let parts: Vec<(BTreeMap<K, [f64; 2]>, BTreeMap<(usize, u8, usize), [f64; 2]>)> = (0..96u64).into_par_iter().map(|ch| { let mut m: BTreeMap<K, [f64; 2]> = BTreeMap::new(); let mut t: BTreeMap<(usize, u8, usize), [f64; 2]> = BTreeMap::new(); let mut r = Rng::new(ch * 71 + 5);
        for h in 0..2500usize { let tbl = if h % 2 == 0 { SOFT } else { MIXED }; let mut g = G::new(9, h % 9, 1, 3, 0, 7, &[300; 9]); deal(&mut g, &mut r); let mut pf = [0u8; MX]; for i in 0..8 { pf[i + 1] = tbl[i] as u8; }
            while !g.done { let i = g.turn;
                // whenever someone could bet, ask what every opponent behind would do against each size
                if g.street > 0 && g.cur == 0 && g.live() <= 4 && r.f() < 0.5 { let pot = g.pot() as f32; for (s, f) in [0.33f32, 0.66, 1.0].iter().enumerate() { let mut x = g; x.apply(Act::To(((pot * f).round() as i32).max(3))); if x.done || x.turn == i { continue; } let j = x.turn; if x.to_call() >= x.stack[j] { continue; }
                        let c = ctx(&x, &pf, 0.0); let mut rk = [0u32; NC]; board_ranks(x.shown(), &mut rk); let hh = x.hole[j]; let k = tb().idx[hh[0] as usize][hh[1] as usize] as usize; let d = postflop(&x, &c, &PROFS[pf[j] as usize], hs_of(&rk, rk[k]), &draws(hh, x.shown())); let q = pf[j] as usize; let e = m.entry((q, g.street, s as u8)).or_default(); e[0] += d.fold as f64; e[1] += 1.0;
                        if s == 0 || s == 1 { let ds = describe(hh, x.shown()); let ti = if ds.tier == 2 { if ds.label.starts_with("second") || ds.label.contains("one higher card") { 3 } else { 2 } } else if ds.tier >= 3 { (ds.tier as usize + 1).min(5) } else { ds.tier as usize }; if s == 0 { let e = t.entry((q, g.street, ti)).or_default(); e[0] += d.fold as f64; e[1] += 1.0; } } } }
                let a = bot_act(&g, &pf, 0.0, &mut r); g.apply(a); } } (m, t) }).collect();
    let (mut m, mut t): (BTreeMap<K, [f64; 2]>, BTreeMap<(usize, u8, usize), [f64; 2]>) = Default::default(); for (a, b) in parts { for (k, v) in a { let e = m.entry(k).or_default(); e[0] += v[0]; e[1] += v[1]; } for (k, v) in b { let e = t.entry(k).or_default(); e[0] += v[0]; e[1] += v[1]; } }
    println!("{:17}{:>26}{:>26}{:>26}", "folds to a bet of", "flop 1/3  2/3  pot", "turn 1/3  2/3  pot", "river 1/3  2/3  pot"); let p = |v: Option<&[f64; 2]>| v.map(|v| format!("{:4.0}%", 100. * v[0] / v[1])).unwrap_or("   -".into());
    for q in 0..9 { if !m.contains_key(&(q, 1, 0)) { continue; } println!("{:17}{}", PROFS[q].name, (1..4u8).map(|s| format!("{:>26}", (0..3u8).map(|z| p(m.get(&(q, s, z)))).collect::<Vec<_>>().join(" "))).collect::<String>()); }
    println!("\\nfolds to a one-third pot bet, by hand     air  ace-hi low pair 2nd pair top pair+"); for q in 0..9 { for s in [1u8, 3] { if t.contains_key(&(q, s, 2)) { println!("{:17}{:6}              {}", PROFS[q].name, if s == 1 { "flop" } else { "river" }, (0..5).map(|z| format!("{:>7}", p(t.get(&(q, s, z))))).collect::<String>()); } } }
}

/// Real bets only, two players left, as hand-history studies count them.
pub fn realfolds() {
    use std::collections::BTreeMap; let m = (0..96u64).into_par_iter().map(|ch| { let mut m: BTreeMap<(String, &'static str), [f64; 2]> = BTreeMap::new(); let mut r = Rng::new(ch * 131 + 9);
        for h in 0..6000usize { let tbl = [SOFT, MIXED, TOUGH][h % 3]; let mut g = G::new(9, h % 9, 1, 3, 0, 7, &[300; 9]); deal(&mut g, &mut r); let mut pf = [0u8; MX]; pf[0] = REC as u8; for i in 0..8 { pf[i + 1] = tbl[i] as u8; } let mut bets = 0u8; let mut st = 0u8;
            while !g.done { if g.street != st { st = g.street; } let i = g.turn; let a = bot_act(&g, &pf, 0.0, &mut r); let a = g.clean(a);
                if g.street > 0 && g.live() == 2 && g.raises == 1 && g.to_call() > 0 { let f = a == Act::Fold; let q = PROFS[pf[i] as usize].name; let z = g.cur as f32 / (g.pot() - g.cur) as f32; let s = ["", "flop", "turn", "river"][g.street as usize];
                    let mut add = |k: String, w: &'static str| { let e = m.entry((k, w)).or_default(); e[0] += f as u8 as f64; e[1] += 1.0; }; add(s.into(), "ALL"); add(s.into(), q); if g.street == 1 && g.cur_aggr == g.aggr { add("flop c-bet".into(), "ALL"); } if g.street == 3 { add(format!("river {}", if z < 0.45 { "1/3 pot" } else if z < 0.8 { "2/3 pot" } else { "pot+" }), "ALL"); add(format!("river after {}", if bets >= 2 { "2 bets" } else if bets == 1 { "1 bet" } else { "checks" }), "ALL"); } }
                if let Act::To(_) = a { if g.street > 0 && g.street < 3 && g.raises == 0 { bets += 1; } } g.apply(a); } } m }).reduce(BTreeMap::new, |mut a, b| { for (k, v) in b { let e = a.entry(k).or_default(); e[0] += v[0]; e[1] += v[1]; } a });
    println!("heads-up folds to a bet: {}", m.iter().filter(|x| x.0 .1 == "ALL").map(|(k, v)| format!("{} {:.0}%", k.0, 100. * v[0] / v[1])).collect::<Vec<_>>().join(" | ")); println!("real low-stakes data:    flop c-bet 35% | turn 36-42% | river 49%, half pot 43%, pot 62%");
    for p in PROFS.iter().skip(1) { println!("  {:17} {}", p.name, ["flop", "turn", "river"].iter().filter_map(|s| m.get(&(s.to_string(), p.name)).map(|v| format!("{s} {:.0}%", 100. * v[0] / v[1]))).collect::<Vec<_>>().join("  ")); }
}
/// Decisions with what a person could see, the true equity and what every option earns. Used to fit the rulebook.
pub fn dump(hands: usize) {
    use crate::rules::*; let out: Vec<String> = (0..240u64).into_par_iter().flat_map_iter(|ch| { let mut v = vec![]; let mut r = Rng::new(ch * 977 + 41);
        for h in 0..hands / 240 { let tbl = [SOFT, SOFT, MIXED, TOUGH][h % 4]; let mut g = G::new(9, r.below(9), 1, 3, 0, 7, &[300; 9]); deal(&mut g, &mut r); let mut pf = [0u8; MX]; for i in 0..8 { pf[i + 1] = tbl[i] as u8; } let mut rg = Ranges::new(9); let style = [SOLID, SOLID, REC, LAG][(r.next() % 4) as usize] as u8;
            while !g.done && !g.is_folded(0) { if g.turn == 0 && g.street > 0 { let s = see(&g, &pf); let c = candidates(&g); let x = rollout(&g, &rg, &pf, &None, 0.0, &c, 1920, r.next()); let tc = g.to_call(); let p = g.pot() as f32 / 3.0; let ev = |k: &str| x.evs.iter().filter(|e| crate::spot::kind(e.act, tc) == k).map(|e| format!("{:.3}", e.ev)).collect::<Vec<_>>().join("/");
                        let live: Vec<usize> = (1..9).filter(|i| !g.is_folded(*i)).collect(); let ids = live.iter().map(|i| format!("{}{}{}", pf[*i], if g.in_after_flop(*i) { "c" } else { "" }, if g.betted[*i] > 0 { "b" } else { "" })).collect::<Vec<_>>().join("-"); let first = if tc == 0 { x.evs.iter().skip(1).map(|e| format!("{:.3}", e.foldout)).collect::<Vec<_>>().join("/") } else { String::new() };
                        v.push(format!("{},{},{},{},{},{},{},{},{:.4},{:.4},{:.2},{:.2},{},{},{},{},{},{},{:.2},{},{},{},{}", s.cls, s.outs, s.street, s.extra, s.scary, if tc > 0 { s.size as i32 } else { -1 }, s.raised as u8, s.who, s.need, x.eq, p, s.sticky, if tc > 0 { ev("fold") } else { String::new() }, if tc > 0 { ev("call") } else { ev("check") }, ev("raise"), ids, first, s.allin as u8, s.spr, s.clean as u8, s.pfr_behind as u8, s.behind, if g.cur_aggr >= 0 { g.betted[g.cur_aggr as usize] } else { 0 })); }
                let a = if g.turn == 0 { let mut q = pf; q[0] = style; bot_act(&g, &q, 0.0, &mut r) } else { bot_act(&g, &pf, 0.0, &mut r) }; if g.turn != 0 { rg.observe(&g, &pf, 0.0, a); } g.apply(a); } } v.into_iter() }).collect();
    println!("cls,outs,street,extra,scary,size,raised,who,need,eq,pot,sticky,fold,passive,raise,ids,folds,allin,spr,clean,pfrb,behind,bets"); for l in out { println!("{l}"); }
}

/// The rulebook after the flop, at speed: no simulation behind any answer. The same deals every time, so two builds can be compared directly.
pub fn play(n: usize, deep: i32) {
    use crate::rules::*; let nm: Vec<String> = (0..9).map(|_| "X".to_string()).collect();
    for t in ["soft", "mixed", "tough"] {
            let v: Vec<f32> = (0..n).into_par_iter().map(|h| { let mut r = Rng::new(h as u64 * 7919 + 17); let mut pf = [0u8; MX]; for i in 1..9 { pf[i] = crate::app::mix(t, &mut r) as u8; } let st: Vec<i32> = (0..9).map(|i| if i == 0 { deep * 2 } else { (((deep as f32) * (0.45 + 1.1 * r.f())) as i32).max(10) * 2 }).collect();
                let mut g = G::new(9, h % 9, 1, 2, 0, 7, &st); deal(&mut g, &mut r); let mut q = pf; q[0] = SOLID as u8;
                while !g.done { let mut rb = Rng::new((h as u64 * 104729 + 3) ^ (g.turn as u64 * 7907 + g.street as u64 * 131 + g.cur as u64 * 17 + g.pot() as u64 * 1009)); let a = if g.turn == 0 { if g.street == 0 { bot_act(&g, &q, 0.0, &mut rb) } else { let c = candidates(&g); c[pick(&g, &decide(&g, &pf, &nm, 0.0, true), &c)] } } else { bot_act(&g, &pf, 0.0, &mut rb) }; g.apply(a); }
                (g.settle()[0] - st[0]) as f32 / 2.0 }).collect();
            let ms = |f: &dyn Fn(usize) -> f64| { let m = (0..n).map(|i| f(i)).sum::<f64>() / n as f64; let s = (0..n).map(|i| (f(i) - m).powi(2)).sum::<f64>() / n as f64; (m * 100.0, 2.0 * (s / n as f64).sqrt() * 100.0) }; let (m, e) = ms(&|i| v[i] as f64);
            println!("{t}: {m:+.2} ±{e:.2} bb/100"); }
}
/// What each kind of hand is worth before the flop at this depth: fold, call and raise on the same deals, then the charts and the rulebook to the end.
/// Read it one way only: these opponents keep betting into hidden strong hands (calling with AA beats re-raising it), so every hand looks better than it is,
/// and call against re-raise means nothing. A hand that loses even here should fold.
/// One line per table, spot and group of hands: how the chart plays it, and call and raise against folding in big blinds, with 2 standard errors.
pub fn pre(n: usize, deep: i32) {
    use crate::rules::*; let nm: Vec<String> = (0..9).map(|_| "X".to_string()).collect();
    let groups: Vec<(&str, Vec<usize>)> = ["66-22", "99-77", "JJ-TT", "QQ", "AKs AKo", "AQs", "AQo", "AJs-ATs", "A9s-A6s", "A5s-A2s", "AJo", "ATo", "KQs", "KJs-KTs", "K9s-K6s", "KQo", "KJo KTo", "QJs-QTs JTs", "T9s 98s 87s", "76s 65s 54s", "Q9s J9s T8s 97s 86s", "QJo QTo JTo", "A9o-A5o", "AA", "KK"].iter().map(|x| (*x, crate::ranges::parse_range(x))).collect();
    let chart_act = |g: &G, pf: &[u8; MX], q: &[u8; MX]| -> (Act, String, [f32; 2]) { let h = h169_of(g.hole[0][0], g.hole[0][1]) as usize; let cx = ctx(g, q, 0.0); let c = candidates(g); let up = c.iter().copied().find(|a| matches!(a, Act::To(_)));
        if g.raises > 0 && g.is_allin(g.cur_aggr as usize) { return (if all_in(g, pf, h).calls() { Act::Call } else { Act::Fold }, String::new(), [0.0; 2]); }
        let Some(ch) = chart_for(g, 0, cx.resp) else { return (if g.to_call() > 0 { Act::Fold } else { Act::Call }, String::new(), [0.0; 2]) }; let d = (g.eff_to() - g.bet[0]) as f32 / g.to_call().max(1) as f32;
        let lim = crate::spot::over_limp(g, ch); let ch = lim.as_ref().unwrap_or(ch); let sh; let ch = if g.raises > 0 && d < 15.0 { sh = crate::spot::shallow(ch); &sh } else { ch }; let (r, k) = (ch.raise[h], ch.call[h]);
        (if r >= 0.5 && up.is_some() { up.unwrap() } else if r + k >= 0.5 { Act::Call } else if g.to_call() == 0 { Act::Call } else { Act::Fold }, ch.key.clone(), [k, r]) };
    let big = std::env::var("BIG").is_ok(); use std::sync::atomic::{AtomicUsize, Ordering::Relaxed}; static AFT: [AtomicUsize; 5] = [const { AtomicUsize::new(0) }; 5]; // after a re-raise: all, everyone folded, called, raised again
    let only: usize = std::env::args().nth(4).and_then(|x| x.parse().ok()).unwrap_or(3); // 0 nobody raised, 1 one raise (split by callers and by stack to call), 2 your raise was raised
    let seat = |p: usize| ["early", "early", "early", "LJ-HJ", "LJ-HJ", "CO", "BTN", "SB", "BB"][p];
    for t in ["soft", "mixed", "tough"] {
        let rows: Vec<(String, usize, [f32; 2], f32, f32)> = (0..n).into_par_iter().filter_map(|k| { let mut r = Rng::new(k as u64 * 6151 + 29); let gi = if big { [2, 3, 4, 23, 24][k % 5] } else { k % groups.len() }; let mut pf = [0u8; MX]; for i in 1..9 { pf[i] = crate::app::mix(t, &mut r) as u8; } let mut q = pf; q[0] = SOLID as u8;
            let st: Vec<i32> = (0..9).map(|i| if i == 0 { deep * 2 } else { (((deep as f32) * (0.45 + 1.1 * r.f())) as i32).max(10) * 2 }).collect(); let mut g = G::new(9, r.below(9), 1, 2, 0, 7, &st); deal(&mut g, &mut r);
            // swap in a hand from the group; the rest of the deck stays random
            let hand = loop { let a = r.below(52) as u8; let b = r.below(52) as u8; if a != b && groups[gi].1.contains(&(h169_of(a, b) as usize)) { break [a, b]; } };
            for z in 0..2 { let old = g.hole[0][z]; let new = hand[z]; if old == new { continue; } for i in 0..9 { for y in 0..2 { if (i, y) != (0, z) && g.hole[i][y] == new { g.hole[i][y] = old; } } } for y in 0..5 { if g.board[y] == new { g.board[y] = old; } } g.hole[0][z] = new; }
            let want = if only < 3 { only } else { r.below(3) }; // which kind of spot this deal is for: nobody raised, one raise, or your raise was raised
            loop { if g.done || g.street > 0 || g.is_folded(0) { return None; } if g.turn != 0 { let a = bot_act(&g, &pf, 0.0, &mut r); g.apply(a); continue; }
                let kind = if g.raises == 0 { 0 } else if g.raises == 1 && g.opener != 0 { 1 } else if g.raises == 2 && g.opener == 0 { 2 } else { 3 }; if kind == want { break; } if kind == 3 || kind > want { return None; } if want == 2 && kind == 0 { let c = candidates(&g); let a = c.iter().copied().find(|a| matches!(a, Act::To(_)))?; g.apply(a); continue; } return None; }
            if g.raises > 0 && g.is_allin(g.cur_aggr as usize) { return None; }
            let (_, key, mix) = chart_act(&g, &pf, &q); if key.is_empty() { return None; } let rs = PROFS[pf[g.cur_aggr.max(0) as usize] as usize].resp; let who = if g.raises == 0 { "" } else if rs > 0.75 { " tight" } else if rs < 0.35 { " wild" } else { " usual" };
            let spot = if want == 0 { if g.limpers == 0 { format!("open {}", POS9_[g.pos(0)]) } else { format!("limp{} {}", g.limpers.min(2), seat(g.pos(0))) } } else if want == 1 { let x = g.cur as f32 / 2.0; let d = (g.eff_to() - g.bet[0]) as f32 / g.to_call().max(1) as f32; if only == 1 { format!("R{who} {} {}", ["0 callers", "1 caller", "2+ callers"][(g.callers as usize).min(2)], if d < 6.0 { "<6x" } else if d < 10.0 { "6-10x" } else if d < 15.0 { "10-15x" } else { "15x+" }) } else { format!("raised{who} {} {}", if x < 4.5 { "small" } else { "big" }, seat(g.pos(0))) } } else { format!("reraised{who} {}", if g.in_position(0) { "in pos" } else { "out of pos" }) };
            let run = |a: Act| -> f32 { let mut x = g; let fold0 = g.stack[0]; x.apply(a); if big && want == 1 && gi == 3 { if let Act::To(_) = a { let mut y = x; while !y.done && y.street == 0 && y.turn != 0 { let b = bot_act(&y, &pf, 0.0, &mut Rng::new(k as u64 * 31 + y.turn as u64)); y.apply(b); } AFT[0].fetch_add(1, Relaxed); AFT[if y.done { 1 } else if y.street > 0 { 2 } else { 3 }].fetch_add(1, Relaxed); AFT[4].fetch_add((x.cur * 10 / g.cur) as usize, Relaxed); } } while !x.done { let mut rb = Rng::new((k as u64 * 104729 + 3) ^ (x.turn as u64 * 7907 + x.street as u64 * 131 + x.cur as u64 * 17 + x.pot() as u64 * 1009)); let a = if x.turn == 0 { if x.street == 0 { x.clean(chart_act(&x, &pf, &q).0) } else { let c = candidates(&x); c[pick(&x, &decide(&x, &pf, &nm, 0.0, true), &c)] } } else { bot_act(&x, &pf, 0.0, &mut rb) }; x.apply(a); } (x.settle()[0] - fold0) as f32 / 2.0 };
            let c = candidates(&g); let up = c.iter().copied().find(|a| matches!(a, Act::To(_))); Some((spot, gi, mix, run(Act::Call), up.map(|a| run(a)).unwrap_or(f32::NAN))) }).collect();
        let mut m: std::collections::BTreeMap<(String, usize), Vec<([f32; 2], f32, f32)>> = Default::default(); for (s, g, x, a, b) in rows { m.entry((s, g)).or_default().push((x, a, b)); }
        for ((s, g), v) in m { let v: Vec<_> = v.into_iter().filter(|x| !x.2.is_nan()).collect(); let k = v.len() as f64; if k < 300.0 { continue; } let ms = |f: &dyn Fn(&([f32; 2], f32, f32)) -> f64| { let a = v.iter().map(|x| f(x)).sum::<f64>() / k; let b = v.iter().map(|x| (f(x) - a).powi(2)).sum::<f64>() / k; (a, 2.0 * (b / k).sqrt()) };
            let (c, ce) = ms(&|x| x.1 as f64); let (r, re) = ms(&|x| x.2 as f64); let (d, de) = ms(&|x| (x.2 - x.1) as f64); let (pc, _) = ms(&|x| x.0[0] as f64); let (pr, _) = ms(&|x| x.0[1] as f64);
            println!("{deep},{t},{s},{},{k},{pc:.2},{pr:.2},{c:.3},{ce:.3},{r:.3},{re:.3},{d:.3},{de:.3}", groups[g].0); }
        if big { let a: Vec<f64> = AFT.iter().map(|x| x.swap(0, Relaxed) as f64).collect(); eprintln!("{t}: after re-raising QQ: all fold {:.0}%, called {:.0}%, raised again {:.0}%; size {:.1}x", a[1] / a[0] * 100., a[2] / a[0] * 100., a[3] / a[0] * 100., a[4] / a[0] / 10.); } }
}
const POS9_: [&str; 9] = crate::ranges::POS9;
/// Every call-or-fold decision after the flop with the true chance of winning, counted against the cards the others really hold. Used to refit the win table.
pub fn refit(hands: usize) {
    use crate::rules::*; use std::io::Write; let nm: Vec<String> = (0..9).map(|_| "X".to_string()).collect(); let t = tb();
    let out: Vec<String> = (0..480u64).into_par_iter().flat_map_iter(|ch| { let mut v = vec![]; let mut r = Rng::new(ch * 977 + 41);
        for h in 0..hands / 480 { let mut g = G::new(9, r.below(9), 1, 2, 0, 7, &[[100, 200, 200, 300][h % 4]; 9]); deal(&mut g, &mut r); let mut pf = [0u8; MX]; for i in 1..9 { pf[i] = crate::app::mix(["soft", "mixed", "tough"][h % 3], &mut r) as u8; } let style = [SOLID, SOLID, REC, LAG, STATION][r.below(5)] as u8;
            while !g.done && !g.is_folded(0) {
                if g.turn == 0 && g.street > 0 && g.to_call() > 0 && premium(&g, &pf).is_none() {
                    let s = see(&g, &pf); let d = decide(&g, &pf, &nm, 0.0, true); let (col, _, _) = signs(&g, &pf); let a = g.cur_aggr.max(0) as usize; let callers = s.extra - s.behind.min(s.extra); let known = g.shown().len();
                    let live: Vec<usize> = (1..9).filter(|i| !g.is_folded(*i)).collect(); let used: u64 = (0..9).filter(|i| *i == 0 || live.contains(i)).flat_map(|i| g.hole[i]).chain(g.shown().iter().copied()).fold(0, |m, c| m | bit(c));
                    let k = if known == 5 { 1 } else { 160 }; let mut w = 0.0f32; for _ in 0..k { let mut u = used; let mut bm = g.shown().iter().fold(0u64, |m, c| m | bit(*c)); let mut n = known; while n < 5 { let z = r.below(52) as u8; if u & bit(z) == 0 { u |= bit(z); bm |= bit(z); n += 1; } }
                        let me = eval(bm | bit(g.hole[0][0]) | bit(g.hole[0][1])); let mut ties = 1; let mut lost = false; for i in &live { let o = eval(bm | bit(g.hole[*i][0]) | bit(g.hole[*i][1])); if o > me { lost = true; break; } if o == me { ties += 1; } } if !lost { w += 1.0 / ties as f32; } }
                    let f = if g.street_pot > 0 { if g.raises >= 2 { g.to_call() as f32 / (g.pot() - g.to_call()).max(1) as f32 } else { g.cur as f32 / g.street_pot as f32 } } else { 0.0 };
                    v.push(format!("{ch},{},{},{},{},{},{},{},{},{},{:.3},{},{},{},{},{},{:.4},{:.4},{},{},{},{},{}", s.cls, s.outs, s.street, s.scary, s.allin as u8, col, callers, s.behind, s.raised as u8, f, (g.betted[a] >= 2) as u8, if g.pf_tell >= 2 && g.pfa as usize == a { g.pf_tell } else { 0 }, (PROFS[pf[a] as usize].resp < 0.35) as u8, (PROFS[pf[a] as usize].resp > 0.75) as u8, (g.bet_live >= 4) as u8, s.need, w / k as f32, d.have, g.pot_for_me() + g.to_call(), g.to_call(), class(g.hole[a], g.shown()).0, live.iter().filter(|i| **i == a || g.is_allin(**i) || g.acted >> **i & 1 == 1).map(|i| class(g.hole[*i], g.shown()).0).max().unwrap_or(0)));
                }
                let a = if g.turn == 0 { let mut q = pf; q[0] = style; bot_act(&g, &q, 0.0, &mut r) } else { bot_act(&g, &pf, 0.0, &mut r) }; g.apply(a);
            } } v.into_iter() }).collect(); let _ = t;
    let o = std::io::stdout(); let mut o = std::io::BufWriter::new(o.lock()); let _ = writeln!(o, "chunk,cls,outs,street,scary,allin,old,callers,behind,raised,f,earlier,pf,man,quiet,many,need,eq,have,win,tc,bettor,best"); for l in out { let _ = writeln!(o, "{l}"); }
}
/// Plays real hands with the rulebook after the flop, against the same cards played by a solid regular and by the full simulation. Before the flop all three use the charts.
pub fn rulebook(n: usize) {
    use crate::rules::*; let nm: Vec<String> = (0..9).map(|_| "X".to_string()).collect();
    for (name, tbl) in [("soft", SOFT), ("mixed", MIXED), ("tough", TOUGH)] {
        let rows: Vec<[f64; 3]> = (0..n).into_par_iter().map(|h| { let mut out = [0f64; 3]; for mode in 0..3 { let mut r = Rng::new(h as u64 * 7 + 1); let mut g = G::new(9, h % 9, 1, 3, 0, 7, &[300; 9]); deal(&mut g, &mut r); let mut pf = [0u8; MX]; for i in 0..8 { pf[i + 1] = tbl[i] as u8; } let mut rb = Rng::new(h as u64 * 31 + 5); let mut q = Rng::new(h as u64 + 99); let mut rg = Ranges::new(9); let mut sd = Rng::new(h as u64 + 12345);
                while !g.done { let a = if g.turn == 0 { let base = bot_act(&g, &pf, 0.0, &mut q); if mode == 0 || g.street == 0 { base } else { let c = candidates(&g); if mode == 1 { c[pick(&g, &decide(&g, &pf, &nm, 0.0, true), &c)] } else { let x = rollout(&g, &rg, &pf, &None, 0.0, &c, 1440, sd.next()); c[x.best] } } } else { bot_act(&g, &pf, 0.0, &mut rb) }; if mode == 2 && g.turn != 0 { rg.observe(&g, &pf, 0.0, a); } g.apply(a); }
                out[mode] = (g.settle()[0] - 300) as f64 / 3.0; } out }).collect();
        let m = |f: &dyn Fn(&[f64; 3]) -> f64| { let a = rows.iter().map(|x| f(x)).sum::<f64>() / n as f64; let v = rows.iter().map(|x| (f(x) - a).powi(2)).sum::<f64>() / n as f64; format!("{:+.0}±{:.0}", a * 100., (v / n as f64).sqrt() * 100.) };
        println!("{name}: solid {}  rulebook {}  full simulation {}  | rulebook-solid {}  sim-rulebook {}", m(&|x| x[0]), m(&|x| x[1]), m(&|x| x[2]), m(&|x| x[1] - x[0]), m(&|x| x[2] - x[1]));
    }
}
/// A quiet player re-raises your open: what calling, folding and raising again are worth for each strong hand.
pub fn tight() {
    for (r3, st) in [(45, 300), (60, 300), (45, 600)] { println!("re-raise to ${r3}, stacks ${st}"); for hs in ["AA", "KK", "QQ", "JJ", "TT", "77", "AKs", "AKo", "AQs", "KQs"] { let h = h169_parse(hs).unwrap(); let t = tb(); let k = (0..NC).find(|k| t.h169[*k] as usize == h).unwrap(); let mut o = vec![];
        for (who, nm) in [(REC, "rec"), (NIT, "nit"), (SOLID, "regular")] { let mut pf = [REC as u8; MX]; pf[1] = SOLID as u8; pf[4] = who as u8; let mut s = crate::spot::Spot { n: 9, btn: 4, sb: 1, bb: 3, ante: 0, drop: 7, stacks: vec![st; 9], profs: pf, names: vec!["X".into(); 9], prize: None, pressure: 0.0, hero: 1, hole: [[0; 2]; MX], board: [0; 5], acts: vec![] };
            // seats: button 4, blinds 5 and 6, first to act 7, 8, 0, then hero in the middle
            s.hole[1] = t.combos[k]; s.acts = vec![Act::Fold, Act::Fold, Act::Fold, Act::To(15), Act::Fold, Act::Fold, Act::To(r3), Act::Fold, Act::Fold]; let b = s.build(); if b.g.turn != 1 { o.push(format!("{nm}: wrong seat")); continue; } let c = candidates(&b.g); let x = rollout(&b.g, &b.rg, &s.profs, &None, 0.0, &c, 24000, 5); o.push(format!("{nm} {}", x.evs.iter().map(|e| format!("{}{:+.1}", match e.act { Act::Fold => "F".to_string(), Act::Call => "C".into(), Act::To(x) => format!("R{x} ") }, e.ev)).collect::<Vec<_>>().join(" "))); }
        println!("  {hs:4} {}", o.join("  |  ")); } }
}
/// Who is all-in before the flop, by how they got there: what the range tracker believes against what those players really held.
pub fn jams(n: usize) {
    use std::collections::BTreeMap; let t = tb(); let grp = |h: usize| { let x = h169_name(h); match x.as_str() { "AA" | "KK" => 0, "QQ" | "AKs" | "AKo" => 1, "JJ" | "TT" | "AQs" | "AQo" => 2, _ => if pre_rank()[h] < 0.10 { 3 } else if pre_rank()[h] < 0.25 { 4 } else { 5 } } };
    let out: Vec<Vec<(String, [f64; 6], usize)>> = (0..240u64).into_par_iter().map(|ch| { let mut v = vec![]; let mut r = Rng::new(ch * 991 + 17); for q in 0..n / 240 { let tbl = [SOFT, SOFT, MIXED, TOUGH][q % 4]; let st = [150, 300, 300, 600][(q / 4) % 4]; let mut g = G::new(9, r.below(9), 1, 3, 0, 7, &[st; 9]); deal(&mut g, &mut r); let mut pf = [0u8; MX]; for i in 0..8 { pf[i + 1] = tbl[i] as u8; } let mut rg = Ranges::new(9); let mut limped = [false; 9];
        while !g.done && g.street == 0 { let i = g.turn; let a = bot_act(&g, &pf, 0.0, &mut r); let a = g.clean(a); if a == Act::Call && g.raises == 0 && g.to_call() > 0 { limped[i] = true; } let was = g.raises; let lim = limped[i]; rg.observe(&g, &pf, 0.0, a); let h = g.hole[i]; g.apply(a);
            if was >= 1 && matches!(a, Act::To(_)) { let mut m = [0f64; 6]; let mut tot = 0.0; for k in 0..NC { let w = rg.w[i][k] as f64; m[grp(t.h169[k] as usize)] += w; tot += w; } for x in m.iter_mut() { *x /= tot.max(1e-9); } let kind = if lim { "limped, then re-raised" } else if was == 1 { "re-raised" } else { "re-raised a re-raise" }; v.push((format!("{kind} | {}", if PROFS[pf[i] as usize].chart { "regular" } else { "casual/tight" }), m, grp(t.h169[t.idx[h[0] as usize][h[1] as usize] as usize] as usize))); } } } v }).collect();
    let mut b: BTreeMap<String, ([f64; 6], [f64; 6], f64)> = BTreeMap::new(); for (k, m, real) in out.into_iter().flatten() { let e = b.entry(k).or_default(); for i in 0..6 { e.0[i] += m[i]; } e.1[real] += 1.0; e.2 += 1.0; }
    println!("{:44} {:>6}  AA/KK  QQ/AK  TT-JJ/AQ  top10  top25  rest", "", "n"); for (k, (a, c, n)) in b { println!("{k:44} {n:>6}  tracker {}", a.iter().map(|x| format!("{:3.0}%", 100.0 * x / n)).collect::<Vec<_>>().join("  ")); println!("{:52} really  {}", "", c.iter().map(|x| format!("{:3.0}%", 100.0 * x / n)).collect::<Vec<_>>().join("  ")); }
}
/// Every all-in faced before the flop: which named range best matches what that player would have, by how they got there.
pub fn shoves(n: usize) {
    use std::collections::BTreeMap; let t = tb(); let groups: Vec<(&str, Vec<f32>)> = crate::rules::SHOVE.iter().map(|g| (g.0, crate::rules::range_of(g.1))).collect(); let refs: Vec<usize> = ["AQo", "JJ", "KQs", "99", "AKo", "ATs", "55"].iter().map(|h| h169_parse(h).unwrap()).collect(); let ge: Vec<Vec<f32>> = groups.iter().map(|g| refs.iter().map(|h| crate::icm::eq_vs(*h, &g.1)).collect()).collect();
    let out: Vec<Vec<(String, Vec<f32>)>> = (0..240u64).into_par_iter().map(|ch| { let mut v = vec![]; let mut r = Rng::new(ch * 1291 + 7); for q in 0..n / 240 { let tbl = [SOFT, SOFT, MIXED, TOUGH][q % 4]; let mut st = [0i32; 9]; for x in st.iter_mut() { *x = [24, 45, 80, 150, 300, 300][r.below(6)]; } let mut g = G::new(9, r.below(9), 1, 3, 0, 7, &st); deal(&mut g, &mut r); let mut pf = [0u8; MX]; for i in 0..8 { pf[i + 1] = tbl[i] as u8; } pf[0] = SOLID as u8; let mut rg = Ranges::new(9);
        while !g.done && g.street == 0 { let i = g.turn; if g.raises > 0 && g.cur_aggr >= 0 && g.is_allin(g.cur_aggr as usize) && g.to_call() > 0 { let a = g.cur_aggr as usize; let mut w = [0f32; 169]; for k in 0..NC { w[t.h169[k] as usize] += rg.w[a][k]; } for h in 0..169 { w[h] /= h169_combos(h) as f32; } let bb = g.start[a] as f32 / g.bb as f32; let p = &PROFS[pf[a] as usize];
                let key = format!("{} | {} | {}", if p.resp > 0.75 { "quiet" } else if p.resp < 0.35 { "loose" } else { "solid" }, if g.limped >> a & 1 == 1 { "limped first" } else if g.raises == 1 { "first raise" } else if g.raises == 2 { "re-raise" } else { "third raise+" }, if bb <= 12.0 { " <=12bb" } else if bb <= 30.0 { "13-30bb" } else { " >30bb" }); v.push((key, refs.iter().map(|h| crate::icm::eq_vs(*h, &w)).collect())); }
            let a = bot_act(&g, &pf, 0.0, &mut r); rg.observe(&g, &pf, 0.0, a); let _ = i; g.apply(a); } } v }).collect();
    let mut b: BTreeMap<String, (Vec<f64>, f64)> = BTreeMap::new(); for (k, e) in out.into_iter().flatten() { let x = b.entry(k).or_insert((vec![0.0; 7], 0.0)); for i in 0..7 { x.0[i] += e[i] as f64; } x.1 += 1.0; }
    println!("{:38} {:>6}  AQo JJ KQs 99 AKo ATs 55   best match", "", "n"); for (k, (e, n)) in b { if n < 25.0 { continue; } let m: Vec<f64> = e.iter().map(|x| x / n).collect(); let mut d: Vec<(f64, &str)> = groups.iter().enumerate().map(|(i, g)| (m.iter().zip(&ge[i]).map(|(a, b)| (a - *b as f64).abs()).sum::<f64>() / 7.0, g.0)).collect(); d.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap()); println!("{k:38} {n:>6}  {}   {} (off {:.0}), then {} ({:.0})", m.iter().map(|x| format!("{:2.0}", x * 100.0)).collect::<Vec<_>>().join("  "), d[0].1, d[0].0 * 100.0, d[1].1, d[1].0 * 100.0); }
}
/// How much a second or third player already in an all-in pot takes off your chances, against the first player's range alone.
pub fn multi() {
    use crate::rules::*; let t = tb(); let gs: Vec<Vec<f32>> = SHOVE.iter().map(|g| range_of(g.1)).collect(); let w = |g: usize| { let mut v: W = vec![0.0; NC].try_into().unwrap_or_else(|_| panic!()); for k in 0..NC { v[k] = gs[g][t.h169[k] as usize]; } v };
    for (a, b) in [(1usize, 2usize), (2, 2), (3, 3), (4, 3), (1, 3)] { print!("shover {:9} caller {:9}", SHOVE[a].0, SHOVE[b].0); for hs in ["AA", "QQ", "AKo", "AQo", "JJ", "KQs", "88"] { let h = h169_parse(hs).unwrap(); let k = (0..NC).find(|k| t.h169[*k] as usize == h).unwrap(); let dead = t.mask[k]; let (s1, s2) = (Sampler::new(&w(a), dead), Sampler::new(&w(b), dead)); let mut r = Rng::new(9); let n = 60000; let mut q = 0.0; for _ in 0..n { let (x, y) = loop { let x = s1.draw(&mut r); let y = s2.draw(&mut r); if t.mask[x] & t.mask[y] == 0 { break (x, y); } }; let mut used = dead | t.mask[x] | t.mask[y]; let mut bm = 0; for _ in 0..5 { loop { let c = bit(r.below(52) as u8); if used & c == 0 { used |= c; bm |= c; break; } } } let (m, u, v) = (eval(bm | dead), eval(bm | t.mask[x]), eval(bm | t.mask[y])); if m >= u && m >= v { q += 1.0 / (1 + (m == u) as i32 + (m == v) as i32) as f64; } } let one = crate::icm::eq_vs(h, &gs[a]) as f64; print!("  {hs} {:.0}->{:.0}", one * 100.0, q / n as f64 * 100.0); } println!(); }
}

/// How often each simulated player would have done what they did after the flop in a saved hand: `poker-trainer opps <history id>`.
pub fn opps(id: i64) {
    let db = crate::db::Db::open(); let sj: String = db.0.query_row("SELECT spot FROM history WHERE id=?", [id], |r| r.get(0)).expect("no such hand"); let s: crate::spot::Spot = serde_json::from_str(&sj).unwrap(); let mut g = s.fresh(); let t = tb();
    for a in &s.acts { let i = g.turn; if g.street > 0 && i != s.hero { let b = g.shown(); let c = ctx(&g, &s.profs, s.pressure); let pr = &PROFS[s.profs[i] as usize]; let h = g.hole[i]; let k = t.idx[h[0] as usize][h[1] as usize] as usize; let pct = board_pct(b); let d = draws(h, b); let z = postflop(&g, &c, pr, pct[k], &d); let bet: f32 = z.r.iter().sum();
        println!("street {} {:8} {:12} {} {} | {:30} | stronger than {:3.0}% of hands | fold {:3.0}% check/call {:3.0}% bet/raise {:3.0}% | did {:?}", g.street, s.names[i], pr.name, crate::cards::card_str(h[0]), crate::cards::card_str(h[1]), crate::rules::dealer_name(h, b), (1.0 - pct[k]).max(pct[k]) * 100.0, z.fold * 100.0, z.call * 100.0, bet * 100.0, a); } g.apply(*a); }
}

/// What the rulebook's own numbers look like: it plays every one of the hero's decisions at each table, as the app deals it
/// ($1/$2, 100 big blinds, $7 drop, regulars drawn the way Play draws them). These are the Style page's targets.
pub fn targets(n: usize) {
    use crate::style::{tally, Cnt}; use crate::spot::{analyse, Spot};
    for t in ["soft", "mixed", "tough"] {
        let rows: Vec<(Cnt, bool, bool)> = (0..n).into_par_iter().map(|h| {
            let mut r = Rng::new(h as u64 * 31 + 7); let mut c = Cnt { hands: 1, ..Default::default() }; let (mut vp, mut pr) = (false, false);
            let mut g = G::new(9, h % 9, 1, 2, 0, 7, &[200; 9]); deal(&mut g, &mut r); let mut pf = [0u8; MX]; for i in 1..9 { pf[i] = crate::app::mix(t, &mut r) as u8; }
            let mut s = Spot { n: 9, btn: h % 9, sb: 1, bb: 2, ante: 0, drop: 7, stacks: vec![200; 9], profs: pf, names: vec!["X".into(); 9], prize: None, pressure: 0.0, hero: 0, hole: g.hole, board: g.board, acts: vec![] };
            let mut saw = false;
            while !g.done {
                let a = if g.turn == 0 { let b = s.build(); let x = analyse(&s, &b, None, 2400); let o = x.opts.iter().find(|o| o.best).or(x.opts.first()).unwrap(); let a = if o.to > 0 { Act::To(o.to) } else if o.kind == "fold" { Act::Fold } else { Act::Call }; let (v, p) = tally(&mut c, &g, 0, a); vp |= v; pr |= p; a } else { bot_act(&g, &pf, 0.0, &mut r) };
                s.acts.push(a); g.apply(a); if g.street > 0 && !g.is_folded(0) { saw = true; }
            }
            if saw { c.saw = 1; if !g.is_folded(0) && g.live() > 1 { c.sd = 1; if g.settle()[0] > 200 { c.won = 1; } } }
            (c, vp, pr) }).collect();
        let mut c = Cnt::default(); for (x, v, p) in &rows { c.hands += 1; c.vpip += *v as u32; c.pfr += *p as u32; c.limp += x.limp; c.tbo += x.tbo; c.tb += x.tb; c.agg += x.agg; c.call += x.call; c.saw += x.saw; c.sd += x.sd; c.won += x.won; c.cbo += x.cbo; c.cb += x.cb; c.fco += x.fco; c.fc += x.fc; }
        let p = |k: u32, d: u32| format!("{:.1}% ±{:.1} (n={d})", 100. * k as f64 / d.max(1) as f64, 196. * ((k as f64 / d.max(1) as f64) * (1. - k as f64 / d.max(1) as f64) / d.max(1) as f64).sqrt());
        println!("{t}: vpip {} | pfr {} | af {:.2} ({}/{}) | wts {} | wsd {} | 3bet {} | limp {} | cbet {} | fold to cbet {}", p(c.vpip, c.hands), p(c.pfr, c.hands), c.agg as f64 / c.call.max(1) as f64, c.agg, c.call, p(c.sd, c.saw), p(c.won, c.sd), p(c.tb, c.tbo), p(c.limp, c.hands), p(c.cb, c.cbo), p(c.fc, c.fco));
    }
}

/// Does the rulebook make money? A player who takes the rulebook's answer on every decision plays `n` hands at each table, against
/// players drawn the way Play draws them, at $1/$2 with the drop and `deep` big blinds (others start with 45% to 155% of that).
/// The same deals are also played by the solid-regular bot in that seat, as a yardstick. Prints big blinds won per 100 hands, ± 2 standard errors.
pub fn winrate(n: usize, deep: i32) {
    use crate::spot::{analyse, Spot};
    for t in ["soft", "mixed", "tough"] {
        let rows: Vec<(f64, f64, f64)> = (0..n).into_par_iter().map(|h| {
            let mut out = [0f64; 2]; let mut rake = 0f64;
            for who in 0..2 {
                let mut r = Rng::new(h as u64 * 7919 + 17); let mut pf = [0u8; MX]; for i in 1..9 { pf[i] = crate::app::mix(t, &mut r) as u8; }
                let st: Vec<i32> = (0..9).map(|i| if i == 0 { deep * 2 } else { (((deep as f32) * (0.45 + 1.1 * r.f())) as i32).max(10) * 2 }).collect();
                let mut g = G::new(9, h % 9, 1, 2, 0, 7, &st); deal(&mut g, &mut r);
                let mut s = Spot { n: 9, btn: h % 9, sb: 1, bb: 2, ante: 0, drop: 7, stacks: st.clone(), profs: pf, names: vec!["X".into(); 9], prize: None, pressure: 0.0, hero: 0, hole: g.hole, board: g.board, acts: vec![] };
                let mut rb = Rng::new(h as u64 * 104729 + 3);
                while !g.done {
                    let a = if g.turn == 0 { if who == 0 { let b = s.build(); let x = analyse(&s, &b, None, 2400); let o = x.opts.iter().find(|o| o.best).or(x.opts.first()).unwrap(); if o.to > 0 { Act::To(o.to) } else if o.kind == "fold" { Act::Fold } else { Act::Call } } else { let mut q = pf; q[0] = crate::policy::SOLID as u8; bot_act(&g, &q, 0.0, &mut rb) } } else { bot_act(&g, &pf, 0.0, &mut rb) };
                    s.acts.push(a); g.apply(a);
                }
                let e = g.settle(); out[who] = (e[0] - st[0]) as f64 / 2.0; if who == 0 { rake = (st.iter().sum::<i32>() - e[..9].iter().sum::<i32>()) as f64 / 2.0; }
            }
            (out[0], out[1], rake) }).collect();
        let m = |f: &dyn Fn(&(f64, f64, f64)) -> f64| { let a = rows.iter().map(|x| f(x)).sum::<f64>() / n as f64; let v = rows.iter().map(|x| (f(x) - a).powi(2)).sum::<f64>() / n as f64; (a * 100.0, 2.0 * (v / n as f64).sqrt() * 100.0) };
        let (rb, rbe) = m(&|x| x.0); let (sb, sbe) = m(&|x| x.1); let (d, de) = m(&|x| x.0 - x.1); let (rk, _) = m(&|x| x.2);
        println!("{t}: rulebook {rb:+.1} ±{rbe:.1} bb/100 | solid regular {sb:+.1} ±{sbe:.1} | rulebook minus solid {d:+.1} ±{de:.1} | table drop {rk:.1} bb/100 | {n} hands");
    }
}

/// Is limping behind worth it? Deals hands from one group to the hero, lets the table act, and keeps the deals where nobody has raised and
/// one, or at least two, players have limped. The hero limps, then follows the rulebook. Prints big blinds won compared with folding, ± 2 standard errors.
pub fn limps(n: usize, deep: i32) {
    use crate::spot::{analyse, Spot};
    let groups = [("pairs 22-66", "66-22"), ("suited connectors 54s-T9s", "T9s 98s 87s 76s 65s 54s"), ("suited aces A2s-A9s", "A9s-A2s"), ("other suited hands", "K9s-K6s Q9s-Q8s J9s-J8s T8s 97s 86s 75s"), ("offsuit KJo ATo QJo KTo JTo", "KJo ATo QJo KTo JTo")];
    for t in ["soft", "mixed"] { for (sn, seats) in [("cutoff, button", vec![1usize, 0]), ("small blind", vec![8])] { for two in [false, true] { for (gn, gr) in groups {
        let hs = crate::ranges::parse_range(gr);
        let rows: Vec<f64> = (0..n).into_par_iter().map(|k| {
            let mut r = Rng::new(k as u64 * 6151 + 29);
            loop {
                // hero is seat 0; the button is `b` seats after him: 0 on the button, 1 in the cutoff, 8 in the small blind
                let btn = seats[k % seats.len()]; let mut pf = [0u8; MX]; for i in 1..9 { pf[i] = crate::app::mix(t, &mut r) as u8; }
                let st: Vec<i32> = (0..9).map(|i| if i == 0 { deep * 2 } else { (((deep as f32) * (0.45 + 1.1 * r.f())) as i32).max(10) * 2 }).collect();
                let mut g = G::new(9, btn, 1, 2, 0, 7, &st); deal(&mut g, &mut r); if !hs.contains(&(h169_of(g.hole[0][0], g.hole[0][1]) as usize)) { continue; }
                let mut s = Spot { n: 9, btn, sb: 1, bb: 2, ante: 0, drop: 7, stacks: st.clone(), profs: pf, names: vec!["X".into(); 9], prize: None, pressure: 0.0, hero: 0, hole: g.hole, board: g.board, acts: vec![] };
                while !g.done && g.turn != 0 { let a = bot_act(&g, &pf, 0.0, &mut r); s.acts.push(a); g.apply(a); }
                if g.done || g.street > 0 || g.raises > 0 || (g.limpers >= 2) != two || g.limpers == 0 { continue; }
                let posted = g.total[0] as f64; s.acts.push(Act::Call); g.apply(Act::Call);
                while !g.done { let a = if g.turn == 0 { let b = s.build(); let x = analyse(&s, &b, None, 1200); let o = x.opts.iter().find(|o| o.best).or(x.opts.first()).unwrap(); if o.to > 0 { Act::To(o.to) } else if o.kind == "fold" { Act::Fold } else { Act::Call } } else { bot_act(&g, &pf, 0.0, &mut r) }; s.acts.push(a); g.apply(a); }
                return (g.settle()[0] as f64 - st[0] as f64 + posted) / 2.0;
            } }).collect();
        let m = rows.iter().sum::<f64>() / n as f64; let v = rows.iter().map(|x| (x - m).powi(2)).sum::<f64>() / n as f64;
        println!("{t:5} | {sn:14} | {} | {gn:28} | {m:+.2} ±{:.2} bb against folding", if two { "2+ limpers" } else { "1 limper  " }, 2.0 * (v / n as f64).sqrt());
    } } } }
}
