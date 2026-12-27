// Range tracking and EV estimation by rollouts.
use crate::{cards::*, game::*, icm, policy::*};
use rayon::prelude::*;

pub type W = Vec<f32>; // weight per combo
#[derive(Clone)]
pub struct Ranges { pub w: Vec<W> }
impl Ranges {
    pub fn new(n: usize) -> Self { Ranges { w: vec![vec![1.0; NC]; n] } }
    /// Bayes update after player g.turn takes action a (call before applying it).
    pub fn observe(&mut self, g: &G, profs: &[u8; MX], prize: f32, a: Act) {
        let i = g.turn; let c = ctx(g, profs, prize); let pr = &PROFS[profs[i] as usize]; let t = tb(); let w = &mut self.w[i];
        let a = g.clean(a);
        if g.street == 0 {
            let l: Vec<f32> = (0..169).map(|h| like(&preflop(g, &c, pr, h), &c, a)).collect();
            for k in 0..NC { w[k] *= l[t.h169[k] as usize]; }
        } else {
            let b = g.shown(); let pct = board_pct(b);
            for k in 0..NC { if pct[k] < 0.0 { w[k] = 0.0 } else if w[k] > 0.0 { let d = draws(t.combos[k], b); w[k] *= like(&postflop(g, &c, pr, pct[k], &d), &c, a); } }
        }
        let m = w.iter().cloned().fold(0.0, f32::max); if m > 0.0 { for x in w.iter_mut() { *x /= m; } }
    }
}
pub fn bot_act(g: &G, profs: &[u8; MX], prize: f32, r: &mut Rng) -> Act {
    let i = g.turn; let c = ctx(g, profs, prize); let pr = &PROFS[profs[i] as usize]; let h = g.hole[i]; let t = tb(); let k = t.idx[h[0] as usize][h[1] as usize] as usize;
    let d = if g.street == 0 { preflop(g, &c, pr, t.h169[k] as usize) } else { let mut rk = [0u32; NC]; board_ranks(g.shown(), &mut rk); let hs = hs_of(&rk, rk[k]); postflop(g, &c, pr, hs, &draws(h, g.shown())) };
    g.clean(pick(&d, &c, r.f()))
}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct Prize { pub pay: Vec<f64>, pub pool: f64, pub others: Vec<i32> }
/// What final stacks are worth to a seat: chips for cash, prize money for tournaments.
/// `start` is what everyone had when the hand began: it decides the order of players who bust in the same hand.
pub fn value(st: &[i32], start: &[i32], seat: usize, prize: &Option<Prize>) -> f32 {
    match prize { None => st[seat] as f32, Some(p) => { let mut s: Vec<f64> = st.iter().map(|x| *x as f64).collect(); s.extend(p.others.iter().map(|x| *x as f64)); let mut b: Vec<f64> = start.iter().map(|x| *x as f64).collect(); b.extend(p.others.iter().map(|x| *x as f64)); (icm::icm_start(&s, &b, &p.pay, seat) * p.pool) as f32 } }
}

#[derive(Clone, Debug, serde::Serialize)]
pub struct Ev { pub act: Act, pub ev: f32, pub se: f32, pub foldout: f32, pub d_se: f32 }
pub struct Roll { pub evs: Vec<Ev>, pub eq: f32, pub best: usize, pub ahead: Vec<f32> }

pub static MODE: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(3); // developer switch for comparing graders
pub const LATER: [f32; 4] = [0.0, 0.10, 0.065, 0.0];
pub struct Sampler { cum: Vec<f32>, id: Vec<u16> }
impl Sampler {
    pub fn new(w: &W, dead: u64) -> Self { let t = tb(); let mut cum = vec![]; let mut id = vec![]; let mut a = 0.0;
        for k in 0..NC { if w[k] > 0.0005 && t.mask[k] & dead == 0 { a += w[k]; cum.push(a); id.push(k as u16); } }
        if id.is_empty() { for k in 0..NC { if t.mask[k] & dead == 0 { a += 1.0; cum.push(a); id.push(k as u16); } } }
        Sampler { cum, id } }
    #[inline] pub fn draw(&self, r: &mut Rng) -> usize { let x = r.f() * self.cum[self.cum.len() - 1]; self.id[self.cum.partition_point(|c| *c <= x).min(self.id.len() - 1)] as usize }
}

/// Expected value of each candidate action for the player to act, relative to folding now.
/// Every action is tested on the same sampled cards, so differences are much less noisy than levels.
///
/// After this decision you could play the rest of the hand in more than one way, so each option is worth at least the
/// better of two continuations: the solid style, and one that uses what we know about their ranges.
pub fn rollout(g: &G, rg: &Ranges, profs: &[u8; MX], prize: &Option<Prize>, pressure: f32, cands: &[Act], sims: usize, seed: u64) -> Roll {
    let mode = MODE.load(std::sync::atomic::Ordering::Relaxed);
    if mode < 2 { return rollout_one(g, rg, profs, prize, pressure, cands, sims, seed, mode == 1); }
    if mode == 3 {
        // Playing spots out in full showed that continuing on the flop or turn is worth more than this quick estimate says,
        // by a similar share of the pot for calls and raises (about 0.2 on the flop, 0.13 on the turn). Half of that is
        // credited, since nobody plays later streets perfectly. It only matters when folding is an option.
        let mut r = rollout_one(g, rg, profs, prize, pressure, cands, sims, seed, false); let tc = g.to_call();
        if tc > 0 && (g.street == 1 || g.street == 2) && tc < g.stack[g.turn] && (0..g.n).any(|i| i != g.turn && !g.is_folded(i) && !g.is_allin(i)) && r.eq + 0.02 >= tc as f32 / (g.pot_for_me() + tc) as f32 { let per = match prize { None => 1.0 / g.bb as f32, Some(p) => (p.pool / (g.start[..g.n].iter().sum::<i32>() + p.others.iter().sum::<i32>()) as f64) as f32 };
            let add = LATER[g.street as usize] * (g.pot() + tc) as f32 * per; for e in r.evs.iter_mut() { if e.act != Act::Fold { e.ev += add; } }
            r.best = (0..r.evs.len()).max_by(|x, y| r.evs[*x].ev.partial_cmp(&r.evs[*y].ev).unwrap()).unwrap();
            if r.evs[r.best].act != Act::Fold { if let Some(i) = r.evs.iter().position(|e| e.act == Act::Fold) { let s = r.evs[i].d_se.max(r.evs[r.best].d_se); r.evs[i].d_se = s; } } r.evs[r.best].d_se = 0.0; }
        return r;
    }
    let a = rollout_one(g, rg, profs, prize, pressure, cands, sims, seed, false); if g.street == 3 && g.to_call() >= g.stack[g.turn] { return a; }
    let b = rollout_one(g, rg, profs, prize, pressure, cands, sims, seed, true);
    let mut evs = vec![]; for i in 0..cands.len() { evs.push(if b.evs[i].ev > a.evs[i].ev { b.evs[i].clone() } else { a.evs[i].clone() }); }
    let best = (0..evs.len()).max_by(|x, y| evs[*x].ev.partial_cmp(&evs[*y].ev).unwrap()).unwrap();
    for i in 0..evs.len() { evs[i].d_se = if i == best { 0.0 } else { a.evs[i].d_se.max(b.evs[i].d_se).max(a.evs[best].d_se.max(b.evs[best].d_se)) }; }
    Roll { evs, eq: a.eq, best, ahead: a.ahead }
}
pub fn rollout_one(g: &G, rg: &Ranges, profs: &[u8; MX], prize: &Option<Prize>, pressure: f32, cands: &[Act], sims: usize, seed: u64, aware: bool) -> Roll {
    let me = g.turn; let t = tb(); let nc = cands.len(); let nb = g.nboard();
    // A call is also tried with a careful plan: check, and fold to any later bet without two pair or better. The better plan sets its price.
    let ci = cands.iter().position(|a| *a == Act::Call).filter(|_| g.to_call() > 0 && (g.street == 1 || g.street == 2) && !aware); let mut all = cands.to_vec(); if ci.is_some() { all.push(Act::Call); } let na = all.len();
    let dead: u64 = g.shown().iter().chain(g.hole[me].iter()).map(|c| bit(*c)).fold(0, |a, b| a | b);
    let opp: Vec<usize> = (0..g.n).filter(|i| *i != me && !g.is_folded(*i)).collect();
    let smp: Vec<Sampler> = opp.iter().map(|i| Sampler::new(&rg.w[*i], dead)).collect();
    let fold_v = { let mut x = *g; x.stack[me] = g.stack[me]; // baseline: chips kept by folding right now
        value(&{ let mut s = x.stack; let pot: i32 = g.pot(); let sh = pot / opp.len().max(1) as i32; for o in &opp { s[*o] += sh; } s[..g.n].to_vec() }, &g.start[..g.n], me, prize) };
    let mut hp = *profs; hp[me] = SOLID as u8;
    let nb0: u32 = g.betted.iter().map(|x| *x as u32).sum();
    let wn: Vec<W> = opp.iter().map(|i| rg.w[*i].clone()).collect();
    let chunks = 48; let per = (sims / chunks).max(1);
    let shown: Vec<u32> = { let mut r = Box::new([0u32; NC]); if nb >= 3 { board_ranks(g.shown(), &mut r); } r.to_vec() };
    let acc = (0..chunks).into_par_iter().map(|ch| {
        let mut r = Rng::new(seed ^ (ch as u64 + 1) * 7919);
        let mut sum = vec![0f64; na]; let mut sq = vec![0f64; na]; let mut cross = vec![0f64; na * na]; let mut fo = vec![0u32; na]; let mut eq = 0f64; let mut ahead = vec![0f64; opp.len()];
        let mut rk = [[0u32; NC]; 3]; let mut v = vec![0f32; na];
        for _ in 0..per {
            let mut x = *g; let mut used;
            loop { used = dead; let mut ok = true; for (j, o) in opp.iter().enumerate() { let k = smp[j].draw(&mut r); if t.mask[k] & used != 0 { ok = false; break; } used |= t.mask[k]; x.hole[*o] = t.combos[k]; } if ok { break; } }
            for b in nb..5 { loop { let c = r.below(52) as u8; if used & bit(c) == 0 { used |= bit(c); x.board[b] = c; break; } } }
            let mut have = [false; 3]; let mut ah = [[-1f32; 3]; MX];
            let mut hs = [[-1f32; 3]; MX]; let mut dr = [[None::<Draw>; 3]; MX];
            // equity if everyone went to showdown
            { let bm = x.board.iter().map(|c| bit(*c)).fold(0, |a, b| a | b); let m = eval(bm | bit(x.hole[me][0]) | bit(x.hole[me][1])); let mut tie = 1.0; let mut win = true;
              for (j, o) in opp.iter().enumerate() { let y = eval(bm | bit(x.hole[*o][0]) | bit(x.hole[*o][1])); if y > m { win = false; } else if y == m { tie += 1.0; }
                  if nb >= 3 { let a = shown[t.idx[x.hole[*o][0] as usize][x.hole[*o][1] as usize] as usize]; let b = shown[t.idx[x.hole[me][0] as usize][x.hole[me][1] as usize] as usize]; ahead[j] += if a > b { 1.0 } else if a == b { 0.5 } else { 0.0 }; } }
              if win { eq += 1.0 / tie; } }
            let s0 = r.next();
            for (ai, a) in all.iter().enumerate() { let careful = ai >= nc;
                if *a == Act::Fold { v[ai] = fold_v; continue; }
                let mut y = x; y.apply(*a); let mut rr = Rng::new(s0); let mut steps = 0;
                let after = y.street; let mut all_fold = true;
                while !y.done {
                    let i = y.turn; let c = ctx(&y, &hp, pressure); let pr = &PROFS[hp[i] as usize]; let h = y.hole[i]; let k = t.idx[h[0] as usize][h[1] as usize] as usize;
                    let d = if careful && i == me { let bm = y.shown().iter().fold(0u64, |a, x| a | bit(*x)); let big = { let q = eval(bm | bit(h[0]) | bit(h[1])) >> 26; q >= 2 && q > eval(bm) >> 26 }; if y.to_call() > 0 && !big { Dist { fold: 1.0, ..Default::default() } } else { Dist { call: 1.0, ..Default::default() } } } else if y.street == 0 { preflop(&y, &c, pr, t.h169[k] as usize) } else {
                        let s = y.street as usize - 1;
                        if hs[i][s] < 0.0 { if !have[s] { let b = y.board; board_ranks(&b[..s + 3], &mut rk[s]); have[s] = true; } hs[i][s] = hs_of(&rk[s], rk[s][k]); dr[i][s] = Some(draws(h, &y.board[..s + 3])); }
                        if i == me && aware {
                            let mut e = 1.0; let mine = rk[s][k];
                            for (j, o) in opp.iter().enumerate() { if y.is_folded(*o) { continue; }
                                if ah[j][s] < 0.0 { let (mut a, mut t) = (0f32, 0f32); let (w, r) = (&wn[j], &rk[s]); for q in 0..NC { let v = if r[q] == 0 { 0.0 } else { w[q] }; t += v; a += if r[q] < mine { v } else if r[q] == mine { 0.5 * v } else { 0.0 }; } ah[j][s] = a / t.max(1e-9); }
                                e *= ah[j][s]; }
                            let nb = y.betted.iter().map(|x| *x as u32).sum::<u32>() - nb0; hero_later(&y, &c, e, nb as f32, hs[i][s], &dr[i][s].unwrap())
                        } else { postflop(&y, &c, pr, hs[i][s], &dr[i][s].unwrap()) } };
                    let z = y.clean(pick(&d, &c, rr.f()));
                    if i != me && z != Act::Fold && y.street == after { all_fold = false; }
                    y.apply(z); steps += 1; if steps > 200 { break; }
                }
                if y.done && y.live() == 1 && all_fold && y.street == after { fo[ai] += 1; }
                v[ai] = value(&y.settle()[..g.n], &y.start[..g.n], me, prize);
            }
            for a in 0..na { let q = v[a] as f64; sum[a] += q; sq[a] += q * q; for b in 0..na { let d = q - v[b] as f64; cross[a * na + b] += d * d; } }
        }
        (sum, cross, fo, eq, ahead, sq)
    }).reduce(|| (vec![0.0; na], vec![0.0; na * na], vec![0; na], 0.0, vec![0.0; opp.len()], vec![0.0; na]), |mut a, b| {
        for i in 0..na { a.0[i] += b.0[i]; a.2[i] += b.2[i]; a.5[i] += b.5[i]; } for i in 0..na * na { a.1[i] += b.1[i]; } a.3 += b.3; for i in 0..a.4.len() { a.4[i] += b.4[i]; } a });
    let n = (chunks * per) as f64; let unit = if prize.is_some() { 1.0 } else { g.bb as f64 };
    let m0: Vec<f64> = acc.0.iter().map(|x| x / n).collect(); let ix = |a: usize| match ci { Some(c) if a == c && m0[nc] > m0[c] => nc, _ => a }; let m: Vec<f64> = (0..nc).map(|a| m0[ix(a)]).collect();
    let best = (0..nc).max_by(|a, b| m[*a].partial_cmp(&m[*b]).unwrap()).unwrap();
    let evs = (0..nc).map(|a| { let d = m[best] - m[a]; let var = (acc.1[ix(best) * na + ix(a)] / n - d * d).max(0.0); Ev { act: cands[a], ev: ((m[a] - fold_v as f64) / unit) as f32, se: (((acc.5[ix(a)] / n - m[a] * m[a]).max(0.0) / n).sqrt() / unit) as f32, foldout: acc.2[ix(a)] as f32 / n as f32, d_se: ((var / n).sqrt() / unit) as f32 } }).collect();
    Roll { evs, eq: (acc.3 / n) as f32, best, ahead: acc.4.iter().map(|x| (x / n) as f32).collect() }
}
/// True when the later-street credit alone decides between folding and continuing. Those are honest coin-flips.
pub fn close_to_fold(g: &G, prize: &Option<Prize>, evs: &[Ev], eq: f32) -> bool {
    let tc = g.to_call(); if eq + 0.02 < tc as f32 / (g.pot() + tc).max(1) as f32 { return false; } if tc == 0 || !(g.street == 1 || g.street == 2) { return false; }
    let per = match prize { None => 1.0 / g.bb as f32, Some(p) => (p.pool / (g.start[..g.n].iter().sum::<i32>() + p.others.iter().sum::<i32>()) as f64) as f32 }; let add = LATER[g.street as usize] * (g.pot() + tc) as f32 * per;
    let f = evs.iter().find(|e| e.act == Act::Fold).map(|e| e.ev).unwrap_or(0.0); let m = evs.iter().filter(|e| e.act != Act::Fold).map(|e| e.ev).fold(f32::MIN, f32::max); m > f && m - add < f
}
/// Sensible options for the player to act.
/// The standard raise before the flop: 4bb plus 1 per limper (2.2bb in tournaments), then 3 times a raise, or 4 times if you'll act first later.
pub fn std_raise(g: &G) -> (i32, bool) {
    let me = g.turn; let first = (0..g.n).any(|i| i != me && !g.is_folded(i) && (g.acted >> i & 1 == 1 || g.cur_aggr == i as i8) && g.acts_after(me, i)); let bb = g.bb as f32; let c = g.cur as f32;
    let x = match g.raises { 0 => (if g.bb >= 20 { 2.2 } else { 4.0 } + g.limpers as f32 + if g.limpers > 0 && first { 1.0 } else { 0.0 }) * bb, 1 => c * (if first { 4.0 } else { 3.0 } + g.callers as f32), _ => 2.2 * c }; (g.round_chips(x), first)
}
pub fn candidates(g: &G) -> Vec<Act> {
    let mut v = vec![]; let tc = g.to_call(); let pot = g.pot() as f32; let bb = g.bb as f32; let eff = g.eff_to();
    if tc > 0 { v.push(Act::Fold); } v.push(Act::Call);
    if g.can_raise() {
        let mut s: Vec<f32> = vec![];
        if g.street == 0 { s.push(std_raise(g).0 as f32);
            if g.raises == 0 { let l = g.limpers as f32; let k = if g.bb >= 20 { [3.0] } else { [6.0] }; s.push((k[0] + 1.5 * l) * bb); }
            else { let c = g.cur as f32; let k = g.callers as f32; s.extend(if g.raises == 1 { [(5.0 + k) * c] } else { [2.8 * c] }); }
            if eff as f32 <= 30.0 * bb || g.raises >= 2 { s.push(eff as f32); }
        } else if g.cur == 0 { s.extend([0.33 * pot, 0.66 * pot, pot]); if (eff as f32) < 1.6 * pot { s.push(eff as f32); } }
        else { let c = g.cur as f32; s.extend([2.5 * c, 3.8 * c]); if (eff as f32) < 1.6 * (pot + tc as f32) + g.bet[g.turn] as f32 { s.push(eff as f32); } }
        let u = if g.bb >= 50 { g.chip() } else if g.bb >= 5 && g.cur > 0 { 5 } else { 1 };
        for x in s { let mut x = ((x / u as f32).round() as i32 * u).max(g.min_to()); if x as f32 > 0.8 * eff as f32 { x = eff; } if let Act::To(x) = g.clean(Act::To(x)) { if !v.contains(&Act::To(x)) { v.push(Act::To(x)); } } }
    }
    v
}

/// Equity before the flop against the players who have put money in by choice, not those still waiting to act.
pub fn eq_in(g: &G, rg: &Ranges, n: usize) -> f32 {
    let me = g.turn; let t = tb(); let dead = bit(g.hole[me][0]) | bit(g.hole[me][1]); let bb = g.bb_seat(); let opp: Vec<usize> = (0..g.n).filter(|i| *i != me && !g.is_folded(*i) && (g.acted >> i & 1 == 1 || g.cur_aggr == *i as i8 || g.bet[*i] > if *i == bb { g.bb } else { g.sb })).collect(); if opp.is_empty() { return 0.5; }
    let sm: Vec<Sampler> = opp.iter().map(|i| Sampler::new(&rg.w[*i], dead)).collect();
    let s: f64 = (0..48u64).into_par_iter().map(|c| { let mut r = Rng::new(c * 17 + 3); let mut w = 0.0; for _ in 0..n / 48 { let mut used; let mut h = [0u64; MX]; loop { used = dead; let mut ok = true; for (j, s) in sm.iter().enumerate() { let k = s.draw(&mut r); if t.mask[k] & used != 0 { ok = false; break; } used |= t.mask[k]; h[j] = t.mask[k]; } if ok { break; } }
        let mut bm = 0; for _ in 0..5 { loop { let b = bit(r.below(52) as u8); if used & b == 0 { used |= b; bm |= b; break; } } } let m = eval(bm | dead); let mut tie = 1.0; let mut win = true; for x in h.iter().take(sm.len()) { let y = eval(bm | x); if y > m { win = false; break; } if y == m { tie += 1.0; } } if win { w += 1.0 / tie; } } w }).sum();
    (s / (n / 48 * 48) as f64) as f32
}
/// How one opponent answers a bet: how often they fold, and whether what calls is better or worse than your hand.
#[derive(Default, Clone)]
pub struct Reply { pub fold: f32, pub worse: f32, pub better: f32, pub nothing: f32, pub parts: Vec<(usize, f32)>, pub bparts: Vec<(usize, f32)>, pub beat: f32, pub bfold: f32, pub names_fold: Vec<(usize, f32)>, pub names_call: Vec<(usize, f32)> }
pub fn reply(g: &G, rg: &Ranges, profs: &[u8; MX], pressure: f32, bet: Act, who: usize) -> Reply {
    let t = tb(); let me = g.turn; let b = g.shown(); let mut y = *g; y.apply(bet); if y.done { return Reply::default(); } y.turn = who; let c = ctx(&y, profs, pressure); let pr = &PROFS[profs[who] as usize]; let pct = board_pct(b); let dead: u64 = b.iter().chain(g.hole[me].iter()).map(|x| bit(*x)).fold(0, |a, x| a | x); let bm: u64 = b.iter().map(|x| bit(*x)).fold(0, |a, x| a | x); let mine = eval(dead);
    let mut r = Reply::default(); let mut tot = 0.0; let (mut p, mut q) = ([0f32; 8], [0f32; 8]); let (mut nf, mut nc) = ([0f32; 169], [0f32; 169]);
    for k in 0..NC { let w = rg.w[who][k]; if w <= 0.0 || t.mask[k] & dead != 0 { continue; } let h = t.combos[k]; let d = draws(h, b); let z = postflop(&y, &c, pr, pct[k], &d); tot += w; r.fold += w * z.fold; let ds = describe(h, b); let i = if ds.tier <= 1 && d.hit() > 0.15 { 7 } else { ds.tier as usize }; if ds.tier <= 1 { r.nothing += w; }
        let go = w * (1.0 - z.fold); { let v = eval(bm | t.mask[k]); let x = t.h169[k] as usize; if v > mine { r.beat += w; r.bfold += w * z.fold; nf[x] += w * z.fold; } else if v < mine { nc[x] += go; } } let v = eval(bm | t.mask[k]); if v > mine { r.better += go; q[i] += go; } else if v < mine { r.worse += go; p[i] += go; } }
    let tot = f32::max(tot, 1e-9); r.fold /= tot; r.worse /= tot; r.better /= tot; r.nothing /= tot; let srt = |a: [f32; 8]| { let mut v: Vec<(usize, f32)> = (0..8).map(|i| (i, a[i] / tot)).filter(|x| x.1 > 0.01).collect(); v.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap()); v }; r.parts = srt(p); r.bparts = srt(q); r.bfold = if r.beat > 1e-9 { r.bfold / r.beat } else { 0.0 }; r.beat /= tot; let top = |a: [f32; 169]| { let mut v: Vec<(usize, f32)> = (0..169).filter(|i| a[*i] / tot > 0.002).map(|i| (i, a[i] / tot)).collect(); v.sort_by(|x, y| y.1.partial_cmp(&x.1).unwrap()); v.truncate(8); v }; r.names_fold = top(nf); r.names_call = top(nc); r
}
