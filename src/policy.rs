// Player models. A policy maps (public state, own hand) to action probabilities, so the same
// function drives the bots AND lets the analyser infer their range from what they did.
use crate::{cards::*, game::*, ranges::*};

use std::sync::OnceLock;

#[derive(Clone, Copy)]
pub struct Prof {
    pub id: &'static str, pub name: &'static str, pub blurb: &'static str, pub beat: &'static str,
    pub chart: bool, pub adapt: f32,
    pub vpip: f32, pub pfr: f32, pub cr: f32, pub tb: f32, pub c3: f32, pub fb: f32, pub posa: f32, pub open: f32,
    pub vt: [f32; 3], pub vf: f32, pub cb: [f32; 3], pub stab: f32, pub donk: f32,
    pub ct: [f32; 3], pub sl: [f32; 3], pub sz: f32, pub chase: f32, pub rt: [f32; 3], pub rf: f32, pub br: f32, pub fl: f32,
    pub tell: bool, pub resp: f32, pub stick: f32,
}
const BASE: Prof = Prof { id: "solid", name: "You (solid)", blurb: "", beat: "", chart: true, adapt: 1.0,
    vpip: 0.2, pfr: 0.16, cr: 0.1, tb: 0.05, c3: 0.04, fb: 0.015, posa: 1.0, open: 4.0,
    vt: [0.85, 0.85, 0.82], vf: 0.95, cb: [0.58, 0.40, 0.26], stab: 0.34, donk: 0.08,
    ct: [0.66, 0.70, 0.68], sl: [0.20, 0.23, 0.26], sz: 1.0, chase: 1.0, rt: [0.955, 0.935, 0.925], rf: 0.8, br: 0.10, fl: 0.15, tell: false, resp: 0.5, stick: 0.5 };
pub const SOLID: usize = 0; pub const REC: usize = 1; pub const STATION: usize = 2; pub const NIT: usize = 3;
pub const FIT: usize = 4; pub const TAG: usize = 5; pub const LAG: usize = 6; pub const MANIAC: usize = 7; pub const PRO: usize = 8;
pub static PROFS: [Prof; 9] = [
    BASE,
    Prof { id: "rec", name: "Recreational", blurb: "Limps a lot, calls too much, rarely raises.", beat: "Raise their limps with good hands, bet big for value, skip big bluffs. Their raises mean strength.", chart: false, adapt: 0.0,
        vpip: 0.36, pfr: 0.065, cr: 0.20, tb: 0.021, c3: 0.035, fb: 0.006, posa: 0.35, open: 5.0, vt: [0.88, 0.89, 0.87], vf: 0.80, cb: [0.34, 0.16, 0.09], stab: 0.2, donk: 0.14,
        ct: [0.605, 0.605, 0.60], sl: [0.14, 0.17, 0.24], sz: 0.4, chase: 1.5, rt: [0.975, 0.958, 0.945], rf: 0.65, br: 0.015, fl: 0.12, tell: true, resp: 0.82, stick: 0.75, ..BASE },
    Prof { id: "station", name: "Calling station", blurb: "Plays half the deck and won't fold a pair.", beat: "Never bluff. Bet every good pair for value on all three streets, and bet big.", chart: false, adapt: 0.0,
        vpip: 0.50, pfr: 0.035, cr: 0.34, tb: 0.016, c3: 0.07, fb: 0.005, posa: 0.15, open: 4.0, vt: [0.92, 0.93, 0.91], vf: 0.75, cb: [0.22, 0.10, 0.05], stab: 0.12, donk: 0.1,
        ct: [0.51, 0.52, 0.50], sl: [0.10, 0.12, 0.17], sz: 0.2, chase: 2.2, rt: [0.986, 0.972, 0.960], rf: 0.6, br: 0.005, fl: 0.25, tell: true, resp: 0.92, stick: 0.95, ..BASE },
    Prof { id: "nit", name: "Nit", blurb: "Waits for premium hands. Big bets are the real thing.", beat: "Steal their blinds and fold when they fight back. Never pay off their raises with one pair.", chart: false, adapt: 0.0,
        vpip: 0.13, pfr: 0.055, cr: 0.06, tb: 0.021, c3: 0.014, fb: 0.006, posa: 0.4, open: 5.0, vt: [0.90, 0.91, 0.90], vf: 0.9, cb: [0.38, 0.14, 0.05], stab: 0.14, donk: 0.05,
        ct: [0.72, 0.75, 0.72], sl: [0.20, 0.24, 0.27], sz: 0.7, chase: 0.9, rt: [0.986, 0.975, 0.965], rf: 0.6, br: 0.005, fl: 0.02, tell: true, resp: 0.95, stick: 0.3, ..BASE },
    Prof { id: "fit", name: "Fit-or-fold", blurb: "Sees flops, then gives up without a real hand.", beat: "Bet small on most flops when heads-up. Slow down when they call or raise.", chart: false, adapt: 0.0,
        vpip: 0.27, pfr: 0.07, cr: 0.15, tb: 0.021, c3: 0.025, fb: 0.006, posa: 0.4, open: 4.5, vt: [0.88, 0.89, 0.87], vf: 0.85, cb: [0.40, 0.14, 0.06], stab: 0.16, donk: 0.1,
        ct: [0.72, 0.74, 0.70], sl: [0.16, 0.20, 0.26], sz: 0.6, chase: 1.0, rt: [0.976, 0.96, 0.95], rf: 0.6, br: 0.01, fl: 0.03, tell: true, resp: 0.85, stick: 0.22, ..BASE },
    Prof { id: "tag", name: "Solid regular", blurb: "Tight, aggressive, positional.", beat: "Stay out of marginal pots with them. Value bet a little thinner, bluff a little on scary cards.", adapt: 0.0, resp: 0.6, stick: 0.45, ..BASE },
    Prof { id: "lag", name: "Loose-aggressive", blurb: "Plays many hands and keeps betting.", beat: "Call down lighter with good pairs. Let them bluff instead of raising them off it.", chart: false, adapt: 0.0,
        vpip: 0.31, pfr: 0.23, cr: 0.13, tb: 0.085, c3: 0.07, fb: 0.025, posa: 1.0, open: 4.0, vt: [0.82, 0.82, 0.79], vf: 0.95, cb: [0.72, 0.52, 0.36], stab: 0.5, donk: 0.16,
        ct: [0.63, 0.67, 0.65], sl: [0.18, 0.22, 0.25], sz: 0.9, chase: 1.2, rt: [0.935, 0.915, 0.905], rf: 0.8, br: 0.22, fl: 0.3, tell: false, resp: 0.3, stick: 0.5, ..BASE },
    Prof { id: "maniac", name: "Maniac", blurb: "Raises and bluffs with anything.", beat: "Wait for a decent hand, then call them down. Don't try to bluff them.", chart: false, adapt: 0.0,
        vpip: 0.52, pfr: 0.36, cr: 0.22, tb: 0.15, c3: 0.14, fb: 0.05, posa: 0.5, open: 6.0, vt: [0.76, 0.77, 0.75], vf: 0.95, cb: [0.80, 0.66, 0.52], stab: 0.65, donk: 0.3,
        ct: [0.55, 0.57, 0.56], sl: [0.14, 0.16, 0.20], sz: 0.5, chase: 1.8, rt: [0.89, 0.875, 0.865], rf: 0.8, br: 0.30, fl: 0.4, tell: false, resp: 0.1, stick: 0.7, ..BASE },
    Prof { id: "pro", name: "Strong pro", blurb: "Near-balanced and adjusts to the table.", beat: "Little to exploit. Avoid them out of position and play sound poker.", adapt: 0.6, resp: 0.5, stick: 0.5,
        cb: [0.64, 0.46, 0.32], br: 0.15, ..BASE },
];
impl Prof { /// for use mid-sentence, after "a"
    pub fn noun(&self) -> String { match self.id { "rec" | "fit" | "lag" => format!("{} player", self.name.to_lowercase()), _ => self.name.to_lowercase() } } }
pub fn prof_idx(id: &str) -> usize { PROFS.iter().position(|p| p.id == id).unwrap_or(REC) }

#[inline(always)] fn sig(x: f32) -> f32 { if x > 8.0 { 1.0 } else if x < -8.0 { 0.0 } else { 1.0 / (1.0 + (-x).exp()) } }

/// Percentile of each starting hand, 0 = best. Blend of heads-up and five-way equity.
pub fn pre_rank() -> &'static [f32; 169] {
    static P: OnceLock<[f32; 169]> = OnceLock::new();
    P.get_or_init(|| {
        // Plain threads, not rayon: rayon workers call this function while grading, and if they wait on this OnceLock while it
        // waits on them for its own parallel loop, everything stops. With its own threads it can always finish.
        let one = |h: usize| -> f32 {
            let t = tb(); let k = (0..NC).find(|k| t.h169[*k] as usize == h).unwrap();
            let c = t.combos[k]; let mut r = Rng::new(h as u64 + 11); let (mut e1, mut e4) = (0.0, 0.0);
            const N: usize = 30000;
            for _ in 0..N {
                let mut used = t.mask[k]; let mut d = [0u64; 13];
                for x in d.iter_mut() { loop { let b = bit(r.below(52) as u8); if used & b == 0 { used |= b; *x = b; break; } } }
                let bm = d[0] | d[1] | d[2] | d[3] | d[4]; let me = eval(bm | bit(c[0]) | bit(c[1]));
                let mut best = 0; let mut ties = 0;
                for o in 0..4 { let v = eval(bm | d[5 + 2 * o] | d[6 + 2 * o]); if o == 0 { e1 += if me > v { 1.0 } else if me == v { 0.5 } else { 0.0 }; } if v > best { best = v; ties = 1 } else if v == best { ties += 1 } }
                e4 += if me > best { 1.0 } else if me == best { 1.0 / (1.0 + ties as f32) } else { 0.0 };
            }
            (e1 / N as f32 - 0.5) / 0.13 + (e4 / N as f32 - 0.2) / 0.075
        };
        let mut score = vec![0f32; 169]; let k = std::thread::available_parallelism().map(|x| x.get()).unwrap_or(4).max(1); let per = 169usize.div_ceil(k);
        std::thread::scope(|sc| { for (ci, part) in score.chunks_mut(per).enumerate() { let one = &one; sc.spawn(move || { for (j, x) in part.iter_mut().enumerate() { *x = one(ci * per + j); } }); } });
        let mut o: Vec<usize> = (0..169).collect(); o.sort_by(|a, b| score[*b].partial_cmp(&score[*a]).unwrap());
        let mut out = [0f32; 169]; let mut acc = 0.0;
        for i in o { let n = h169_combos(i) as f32; out[i] = (acc + n * 0.5) / 1326.0; acc += n; }
        out
    })
}
/// Same ranking, but the way casual players see it when they call or limp: any pair might hit a set, suited looks pretty.
pub fn call_rank() -> &'static [f32; 169] {
    static P: OnceLock<[f32; 169]> = OnceLock::new();
    P.get_or_init(|| { let p = pre_rank(); let mut sc: Vec<(f32, usize)> = (0..169).map(|i| { let (r, c) = (i / 13, i % 13); let gap = if r > c { r - c } else { c - r }; (if r == c { p[i] * 0.42 } else if c > r { p[i] * if gap <= 2 { 0.70 } else { 0.86 } } else { p[i] * 1.06 }, i) }).collect();
        sc.sort_by(|a, b| a.partial_cmp(b).unwrap()); let mut o = [0f32; 169]; let mut acc = 0.0; for (_, i) in sc { let n = h169_combos(i) as f32; o[i] = (acc + n * 0.5) / 1326.0; acc += n; } o })
}
struct Ct { rfi: [Option<&'static Chart>; 9], l1: [Option<&'static Chart>; 9], l2: [Option<&'static Chart>; 9], vsr: [[Option<&'static Chart>; 9]; 9], vsrt: [Option<&'static Chart>; 9], vs3: [[Option<&'static Chart>; 9]; 9], any3: &'static Chart, tight3: &'static Chart, loose3: &'static Chart, loose1: &'static Chart, limped: &'static Chart, any4: &'static Chart }
fn ct() -> &'static Ct {
    static C: OnceLock<Ct> = OnceLock::new();
    C.get_or_init(|| { let m = charts(); let g = |k: String| m.get(&k);
        Ct { rfi: std::array::from_fn(|p| g(format!("RFI:{}", POS9[p]))), l1: std::array::from_fn(|p| g(format!("LIMP1:{}", POS9[p]))), l2: std::array::from_fn(|p| g(format!("LIMP2:{}", POS9[p]))),
            vsr: std::array::from_fn(|p| std::array::from_fn(|q| g(format!("VSR:{}:{}", POS9[p], POS9[q])))), vsrt: std::array::from_fn(|p| g(format!("VSRT:{}", POS9[p]))), vs3: std::array::from_fn(|p| std::array::from_fn(|q| g(format!("VS3:{}:{}", POS9[p], POS9[q])))),
            any3: &m["VS3:ANY"], tight3: &m["VS3:TIGHT"], loose3: &m["VS3:LOOSE"], loose1: &m["VSRM:ANY"], limped: &m["LIMPED:ANY"], any4: &m["VS4:ANY"] } })
}
/// The chart that covers this preflop decision, if any.
/// resp: how value-heavy the last raiser is. Quiet players who re-raise get their own, much tighter chart.
pub fn chart_for(g: &G, i: usize, resp: f32) -> Option<&'static Chart> {
    if g.street != 0 { return None; }
    let c = ct(); let p = g.pos(i);
    match g.raises {
        0 if g.limpers == 0 => c.rfi[p], 0 if g.limpers == 1 => c.l1[p], 0 => c.l2[p],
        1 if g.opener as usize != i && resp < 0.2 && g.acted >> i & 1 == 0 => Some(c.loose1),
        1 if g.opener as usize != i && g.limped >> i & 1 == 1 => Some(c.limped),
        1 if g.opener as usize != i && resp > 0.75 && g.acted >> i & 1 == 0 && c.vsrt[p].is_some() => c.vsrt[p],
        1 if g.opener as usize != i => c.vsr[p][g.pos(g.opener as usize)].or(Some(c.limped)),
        2 if g.opener as usize == i => if resp > 0.75 { Some(c.tight3) } else if resp < 0.2 { Some(c.loose3) } else { c.vs3[p][g.pos(g.cur_aggr as usize)].or(Some(c.any3)) },
        _ => Some(c.any4),
    }
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Dist { pub fold: f32, pub call: f32, pub r: [f32; 4] }
pub struct Ctx { pub sizes: [i32; 4], pub f: f32, pub po: f32, pub nopp: u32, pub init: bool, pub ip: bool, pub stick: f32, pub resp: f32, pub can_raise: bool, pub prize: f32, pub short: bool, pub bb_eff: f32, pub pre: bool }

/// prize: 0 for cash, up to 1 as tournament prize pressure rises
pub fn ctx(g: &G, profs: &[u8; MX], prize: f32) -> Ctx {
    let i = g.turn; let pot = g.pot(); let tc = g.to_call(); let pr = &PROFS[profs[i] as usize];
    let mut stick = 0.0; let mut k = 0.0; let mut n = 0;
    for j in 0..g.n { if j != i && !g.is_folded(j) { n += 1; if !g.is_allin(j) { stick += PROFS[profs[j] as usize].stick; k += 1.0; } } }
    let resp = if g.cur_aggr >= 0 { PROFS[profs[g.cur_aggr as usize] as usize].resp } else { 0.5 };
    let mx = g.max_to(); let eff = g.eff_to(); let base = (pot - tc).max(1);
    let round = |x: f32| -> i32 { let x = x.round() as i32; let u = g.chip(); (x + u / 2) / u * u };
    let mut s = if g.street == 0 {
        let b = g.bb as f32;
        if g.raises == 0 { let t = (pr.open + g.limpers as f32) * b * if g.bb >= 20 { 0.6 } else { 1.0 }; [round(t), round(t), round(t * 1.5), mx] }
        else { let ip = g.in_position(i) || g.pos(i) == 6; let t = g.cur as f32 * (if g.raises == 1 { if ip { 3.0 } else { 3.8 } } else { 2.3 }) + g.callers as f32 * g.cur as f32; [round(t), round(t), round(t * 1.3), mx] }
    } else if tc == 0 && g.cur == 0 { let p = pot as f32; [round(p * 0.33), round(p * 0.62), round(p), mx] }
    else { let c = g.cur as f32; [round(c * 2.6), round(c * 3.2), round(c * 4.2), mx] };
    for x in s.iter_mut().take(3) { *x = (*x).max(g.min_to()); if *x as f32 >= g.bet[i] as f32 + 0.6 * (eff - g.bet[i]) as f32 { *x = mx; } }
    Ctx { pre: g.street == 0, sizes: s, f: tc as f32 / base as f32, po: tc as f32 / (pot + tc).max(1) as f32, nopp: n, init: g.aggr == i as i8, ip: g.in_position(i), stick: if k > 0.0 { stick / k } else { 0.5 }, resp,
        can_raise: g.can_raise(), prize, short: g.street == 0 && (eff as f32) <= 13.0 * g.bb as f32, bb_eff: eff as f32 / g.bb as f32 }
}

pub fn preflop(g: &G, c: &Ctx, pr: &Prof, h: usize) -> Dist {
    let i = g.turn; let p = pre_rank()[h]; let tc = g.to_call(); let pos = g.pos(i);
    let soft = |th: f32| sig((th - p) / (0.13 * th + 0.003)); let pc = if pr.chart { p } else { call_rank()[h] }; let softc = |th: f32| sig((th - pc) / (0.13 * th + 0.003));
    let mut d = Dist::default();
    let behind = (1..g.n).take_while(|k| { let j = (i + k) % g.n; j != g.cur_aggr as usize || g.raises == 0 }).filter(|k| { let j = (i + k) % g.n; !g.is_folded(j) && !g.is_allin(j) && (g.acted >> j & 1 == 0) }).count();
    let allin_bet = g.raises > 0 && (tc >= g.stack[i] || g.is_allin(g.cur_aggr as usize));
    if c.short && !allin_bet && g.raises <= 1 {
        // jam-or-fold zone
        let t = [0.62, 0.62, 0.40, 0.31, 0.255, 0.215, 0.18, 0.155, 0.135][behind.min(8)];
        let mut th = t * (10.0 / c.bb_eff.max(2.0)).powf(0.6);
        if g.raises == 1 { th = th.min(0.2) * 0.5; } else { th *= 0.8f32.powi(g.limpers as i32); }
        th = (th * if pr.chart { 1.0 } else { 0.55 + 0.9 * pr.pfr } * (1.0 - 0.25 * c.prize)).min(0.9);
        let j = soft(th); d.r[3] = j;
        if tc == 0 { d.call = 1.0 - j; } else { let l = if pr.chart { 0.0 } else { (soft(pr.vpip * 0.7) - j).max(0.0) * 0.6 }; d.call = l; d.fold = 1.0 - j - l; }
        return d;
    }
    if allin_bet {
        // facing a shove: call range from price and how wide they shove
        let shove_bb = g.cur as f32 / g.bb as f32;
        let base = if g.raises >= 2 { if pr.chart { 0.026 } else { (pr.c3 * 0.75).max(0.012) } } else if shove_bb > 25.0 { 0.04 } else { (0.5 / shove_bb.max(1.5)).min(0.5) + 0.055 };
        let price = (0.45 / c.po.max(0.05)).min(4.0).powf(1.4);
        let th = (base * price * if pr.chart || g.raises >= 2 { 1.0 } else { 0.7 + 1.2 * pr.cr } * (1.0 - 0.45 * c.prize) / (1.0 + 0.25 * g.callers as f32)).min(0.95);
        let x = soft(th); d.call = x; d.fold = 1.0 - x; return d;
    }
    if pr.chart {
        let ch = chart_for(g, i, if pr.adapt > 0.0 { c.resp } else { 0.5 });
        let (mut r, mut k) = match ch { Some(c) => (c.raise[h], c.call[h]), None => (0.0, 0.0) };
        if g.raises == 1 && g.callers > 0 { r *= if p < 0.05 { 1.0 } else { 0.5 }; if c.ip || pos >= 6 || c.po < 0.22 { k = k.max((ct().l2[6].unwrap().call[h]) * 0.7).min(1.0 - r); } }
        if tc == 0 { k = 1.0 - r; }
        d.r[0] = r; d.call = k; d.fold = (1.0 - r - k).max(0.0);
    } else {
        let late = match pos { 6 => 1.35, 5 => 1.2, 4 => 1.05, 7 => 1.0, 8 => 1.0, 3 => 0.95, _ => 0.82 };
        let pf = 1.0 + (late - 1.0) * (0.4 + 1.6 * pr.posa);
        match g.raises {
            0 => {
                let r = soft(pr.pfr * pf * 0.9f32.powi(g.limpers as i32)) * if pr.pfr < 0.1 && p < 0.010 { 0.72 } else { 0.88 }; // casual players slow-play aces and kings about a quarter of the time
                let l = softc(pr.vpip * pf * if g.limpers > 0 { 1.12 } else { 1.0 });
                d.r[0] = r; if tc == 0 { d.call = 1.0 - r } else { d.call = (l - r).max(0.0) * if pr.pfr > 0.15 && g.limpers == 0 { 0.15 } else { 1.0 }; d.fold = 1.0 - d.call - r; }
            }
            1 => {
                let openbb = g.cur as f32 / g.bb as f32; let already = g.bet[i] as f32 / g.cur as f32;
                let trap = g.limped >> i & 1 == 1; let r = if trap && pr.pfr < 0.1 { soft(0.011) * 0.95 } else { soft(pr.tb) * 0.9 }; // a limp and then a raise is a trap with the best pairs
                let th = pr.cr * (4.5 / openbb.max(1.5)).powf(0.55) * (if already > 0.0 && pos != 8 && pos != 7 { 1.45 } else { 1.0 } + 0.9 * already + 0.12 * g.callers as f32) * (1.0 + (pf - 1.0) * 0.5);
                let k = softc(th.min(0.8)); d.r[0] = r; d.call = (k - r).max(0.0); d.fold = 1.0 - r - d.call;
            }
            _ => { let mine = if g.opener as usize == i || g.betted[i] > 0 { 1.25 } else { 0.7 }; let r = soft(pr.fb) * 0.9; let k = soft(pr.c3 * mine * (0.36 / c.po.max(0.1)).powf(0.8)); d.r[if pr.pfr < 0.1 { 0 } else { 3 }] = r; d.call = (k - r).max(0.0); d.fold = 1.0 - r - d.call; }
        }
    }
    if !c.can_raise { d.call += d.r.iter().sum::<f32>(); d.r = [0.0; 4]; }
    d
}

pub fn postflop(g: &G, c: &Ctx, pr: &Prof, hs: f32, dr: &Draw) -> Dist {
    let st = (g.street - 1) as usize; let k = (c.nopp.max(1) - 1) as i32; let mut d = Dist::default();
    let mut s = hs.max(0.0).powf(1.0 + 0.30 * k as f32);
    // everyone who has already checked has shown weakness: they count for less than people still to act, and your own hand looks better
    if g.to_call() == 0 && g.cur == 0 { let chk = (0..g.n).filter(|i| *i != g.turn && !g.is_folded(*i) && g.acted >> i & 1 == 1).count() as f32; if chk > 0.0 { let wait = (c.nopp as f32 - chk).max(0.0); let up = 1.0 - (1.0 - hs) * [0.94f32, 0.90, 0.84][st].powf(chk); s = up.max(0.0).powf(1.0 + 0.30 * (wait + 0.3 * chk - 1.0).max(0.0)); } }
    let hit = if st < 2 { dr.hit() } else { 0.0 };
    if g.to_call() == 0 {
        if !c.can_raise { d.call = 1.0; return d; }
        let vt = pr.vt[st] - if c.init { 0.04 } else { 0.0 } - pr.adapt * (c.stick - 0.5) * 0.16;
        let pv = sig((s - vt) / 0.022) * pr.vf;
        let base = if c.init { pr.cb[st] } else if c.ip { pr.stab } else { pr.donk };
        let shape = if hit > 0.15 { 1.5 } else if hit > 0.07 { 1.2 } else if hs < 0.5 { 1.0 } else if st == 0 { 0.7 } else { 0.22 };
        let ad = (1.0 + pr.adapt * ((1.0 - c.stick) * 2.0 - 1.0)).clamp(0.02, 1.7);
        let pb = (base * shape * ad * 0.42f32.powi(k)).min(0.85) * (1.0 - sig((s - vt) / 0.022));
        let vs = if pr.tell { if s > 0.95 { [0.1, 0.5, 0.4] } else { [0.45, 0.45, 0.10] } } else if pr.adapt > 0.0 && c.stick > 0.6 { [0.05, 0.40, 0.55] } else { [0.30, 0.50, 0.20] };
        let bs = if st == 0 { [0.6, 0.35, 0.05] } else { [0.15, 0.6, 0.25] };
        for z in 0..3 { d.r[z] = pv * vs[z] + pb * bs[z]; }
        d.call = 1.0 - pv - pb;
    } else {
        // casual players look at their cards, not the price: past a pot-sized bet, bigger barely changes what they call with
        let f = if pr.tell && c.f > 1.0 { 1.0 + (c.f.min(3.0) - 1.0) * 0.2 } else { c.f.min(2.2) };
        let mut ct = pr.ct[st] + pr.sl[st] * (f - 0.66) + if pr.tell { 0.010 } else { 0.025 } * k as f32;
        // a second or third bet from the same player gets more respect than the first
        if st > 0 && g.cur_aggr >= 0 { let prior = (g.betted[g.cur_aggr as usize].saturating_sub(1)).min(3) as f32; ct += prior * if pr.tell { 0.035 } else { 0.045 }; }
        if st == 2 { ct += 0.012; }
        if g.raises >= 2 { ct += 0.10 * pr.sz.max(0.4); }
        let w = [0.35, 0.65, 1.0][st];
        ct += pr.adapt * (c.resp - 0.5) * 0.40 * w * (0.5 + f.min(1.5) * 0.6) * if g.raises >= 2 { 1.25 } else { 1.0 };
        ct += c.prize * 0.05;
        let wd = if pr.chart { 0.028 } else { 0.042 }; let ct = ct.min(0.985); let (cur, off, wide) = if pr.chart { (0.12, 0.10, 1.3) } else { (0.15, 0.13, 1.6) }; // some calls come from curiosity
        let made = (1.0 - cur) * sig((hs - ct) / wd) + cur * sig((hs - ct + off) / (wd * wide));
        let nocards = g.is_allin(g.cur_aggr.max(0) as usize) || g.to_call() >= g.stack[g.turn];
        let dv = if nocards { hit * if st == 0 { 1.9 } else { 1.0 } } else { hit * if st == 0 { 1.5 } else { 1.0 } * 1.35 };
        let dc = if hit > 0.05 { sig((dv * pr.chase - c.po) / 0.03) } else { 0.0 };
        let fl = if st == 0 && g.raises == 1 && k == 0 { pr.fl * if dr.over > 0 || hs > 0.4 { 1.0 } else { 0.3 } * (1.0 - (f - 0.5).clamp(0.0, 0.8)) } else { 0.0 };
        let cont = made.max(dc).max(fl);
        let rt = (pr.rt[st] + if g.raises >= 2 { (1.0 - pr.rt[st]) * 0.5 } else { 0.0 } + pr.adapt * (c.resp - 0.5) * 0.04).min(0.992);
        let pr_v = sig((s - rt) / 0.009) * pr.rf;
        let pr_b = if g.raises == 1 { pr.br * if hit > 0.15 { 1.4 } else if hs < 0.45 { 0.35 } else { 0.1 } * 0.4f32.powi(k) * (1.0 + pr.adapt * ((1.0 - c.stick) * 2.0 - 1.0)).clamp(0.02, 1.7) } else { 0.0 };
        let mut rr = (pr_v + pr_b * (1.0 - pr_v)).min(0.95);
        if !c.can_raise { rr = 0.0; }
        let cc = (cont - rr).max(0.0).max(if pr_v > 0.0 { (1.0 - rr) * sig((s - rt) / 0.009) } else { 0.0 });
        d.r[0] = rr * 0.6; d.r[1] = rr * 0.4; d.call = cc.min(1.0 - rr); d.fold = (1.0 - rr - d.call).max(0.0);
    }
    d
}

/// How the hero plays later streets inside a rollout. `e` is the chance of being ahead of the ranges tracked at the
/// decision being graded, `nb` how many bets have gone in since. Bluffs and draws follow the solid style.
pub fn hero_later(g: &G, c: &Ctx, e: f32, nb: f32, hs: f32, dr: &Draw) -> Dist {
    let base = postflop(g, c, &PROFS[SOLID], hs, dr); let st = (g.street - 1) as usize; let mut d = Dist::default();
    if g.to_call() == 0 {
        if !c.can_raise { d.call = 1.0; return d; }
        let vt = 0.60 - (c.stick - 0.5) * 0.14 + 0.055 * nb; let pv = sig((e - vt) / 0.03) * 0.96;
        let vs = if c.stick > 0.6 { [0.05, 0.40, 0.55] } else { [0.30, 0.50, 0.20] };
        let weak = if e < 0.35 { (base.r.iter().sum::<f32>()).min(0.8) } else { 0.0 }; let bs = if st == 0 { [0.6, 0.35, 0.05] } else { [0.15, 0.6, 0.25] };
        for z in 0..3 { d.r[z] = pv * vs[z] + (1.0 - pv) * weak * bs[z]; } d.call = 1.0 - d.r.iter().sum::<f32>();
    } else {
        let w = [0.6, 0.85, 1.0][st]; let m = (0.03 + 0.25 * c.resp) * w * (0.65 + 0.35 * c.f.min(1.6)) + if g.raises >= 2 { 0.12 * c.resp + 0.03 } else { 0.0 };
        let made = sig((e - m - c.po) / 0.025); let hit = if st < 2 { dr.hit() } else { 0.0 };
        let nocards = g.is_allin(g.cur_aggr.max(0) as usize) || g.to_call() >= g.stack[g.turn]; let dv = if nocards { hit * if st == 0 { 1.9 } else { 1.0 } } else { hit * if st == 0 { 1.5 } else { 1.0 } * 1.35 };
        let dc = if hit > 0.05 { sig((dv + (e - m).max(0.0) * 0.5 - c.po) / 0.03) } else { 0.0 }; let cont = made.max(dc);
        let rr = if c.can_raise { sig((e - m * 0.6 - 0.78) / 0.02) * 0.85 } else { 0.0 };
        d.r[0] = rr * 0.6; d.r[1] = rr * 0.4; d.call = (cont - rr).max(0.0); d.fold = (1.0 - rr - d.call).max(0.0);
    }
    d
}
/// Pick an action from a distribution with one uniform draw.
pub fn pick(d: &Dist, c: &Ctx, u: f32) -> Act {
    let mut x = u * (d.fold + d.call + d.r.iter().sum::<f32>());
    if x < d.fold { return Act::Fold; } x -= d.fold;
    if x < d.call { return Act::Call; } x -= d.call;
    for k in 0..4 { if x < d.r[k] { return Act::To(c.sizes[k]); } x -= d.r[k]; }
    Act::Call
}
/// Likelihood of an observed action.
pub fn like(d: &Dist, c: &Ctx, a: Act) -> f32 {
    const E: f32 = 0.004;
    match a {
        Act::Fold => d.fold + E, Act::Call => d.call + E,
        Act::To(x) => {
            let best = (0..4).min_by_key(|k| (c.sizes[*k] - x).abs()).unwrap(); let v = c.sizes[best];
            (0..4).filter(|k| c.sizes[*k] == v).map(|k| d.r[k]).sum::<f32>() + 0.12 * d.r.iter().sum::<f32>() + if c.pre { 2e-5 } else { E * 0.5 }
        }
    }
}
