// Independent Chip Model and shove/fold equilibrium.
use crate::cards::*;
use rayon::prelude::*;
use std::sync::OnceLock;

/// Share of the prize pool for one seat (Malmuth-Harville). pay sums to 1.
/// Like `icm`, but players who bust in the same hand are placed by the chips they started that hand with:
/// more chips finishes higher, and exact ties share those places' prizes. That's the tournament rule.
pub fn icm_start(st: &[f64], start: &[f64], pay: &[f64], seat: usize) -> f64 {
    if st[seat] > 0.0 { return icm(st, pay, seat); }
    let alive = st.iter().filter(|x| **x > 0.0).count(); let me = start.get(seat).copied().unwrap_or(0.0);
    let out: Vec<f64> = (0..st.len()).filter(|i| st[*i] <= 0.0).map(|i| start.get(i).copied().unwrap_or(0.0)).collect();
    let above = out.iter().filter(|x| **x > me).count(); let tied = out.iter().filter(|x| **x == me).count().max(1);
    (0..tied).map(|k| pay.get(alive + above + k).copied().unwrap_or(0.0)).sum::<f64>() / tied as f64
}
pub fn icm(st: &[f64], pay: &[f64], seat: usize) -> f64 {
    fn rec(st: &[f64], used: u32, left: f64, pay: &[f64], k: usize, seat: usize) -> f64 {
        if k >= pay.len() || left <= 0.0 { return 0.0; }
        let mut v = 0.0;
        if st[seat] > 0.0 { v += st[seat] / left * pay[k]; }
        if k + 1 < pay.len() { for i in 0..st.len() { if i != seat && used >> i & 1 == 0 && st[i] > 0.0 { v += st[i] / left * rec(st, used | 1 << i, left - st[i], pay, k + 1, seat); } } }
        v
    }
    if st[seat] <= 0.0 { // busted: collects the next prize only if fewer players remain than places
        let alive = st.iter().filter(|x| **x > 0.0).count(); let out = st.iter().filter(|x| **x <= 0.0).count();
        let s: f64 = pay.iter().skip(alive).take(out).sum(); return s / out as f64;
    }
    rec(st, 0, st.iter().sum(), pay, 0, seat)
}
/// All-in equity of every starting hand against every other, by simulation, cached on disk by the caller.
pub fn eq169() -> &'static Vec<f32> {
    static E: OnceLock<Vec<f32>> = OnceLock::new();
    E.get_or_init(|| {
        let p = crate::db::dir().join("eq169.bin");
        if let Ok(b) = std::fs::read(&p) { if b.len() == 169 * 169 * 4 { return b.chunks(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect(); } }
        let t = tb(); let mut by: Vec<Vec<usize>> = vec![vec![]; 169]; for k in 0..NC { by[t.h169[k] as usize].push(k); }
        let rows: Vec<Vec<f32>> = (0..169usize).into_par_iter().map(|a| { let mut r = Rng::new(a as u64 * 31 + 5);
            (0..169).map(|b| { if b < a { return 0.0; } let mut s = 0.0; const N: usize = 40000;
                for _ in 0..N { let (x, y) = loop { let x = by[a][r.below(by[a].len())]; let y = by[b][r.below(by[b].len())]; if t.mask[x] & t.mask[y] == 0 { break (x, y); } };
                    let mut u = t.mask[x] | t.mask[y]; let mut bm = 0; for _ in 0..5 { loop { let c = bit(r.below(52) as u8); if u & c == 0 { u |= c; bm |= c; break; } } }
                    let (p, q) = (eval(bm | t.mask[x]), eval(bm | t.mask[y])); s += if p > q { 1.0 } else if p == q { 0.5 } else { 0.0 }; }
                s / N as f32 }).collect() }).collect();
        let mut m = vec![0f32; 169 * 169];
        for a in 0..169 { for b in a..169 { let e = if a == b { 0.5 } else { rows[a][b] }; m[a * 169 + b] = e; m[b * 169 + a] = 1.0 - e; } }
        let _ = std::fs::write(&p, m.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>());
        m
    })
}
#[derive(serde::Serialize, Clone)]
pub struct PushFold { pub push: Vec<Vec<f32>>, pub call: Vec<Vec<Vec<f32>>>, pub ev_push: Vec<Vec<f32>>, pub need: Vec<Vec<f32>> }
/// Shove/fold equilibrium. Seats are in acting order (last two are SB, BB). At most one caller is modelled.
/// EVs are in share of prize pool (or chips when pay is empty), relative to folding.
pub fn push_fold(st: &[f64], sb: f64, bb: f64, ante: f64, pay: &[f64], iters: usize) -> PushFold {
    let n = st.len(); let e = eq169();
    // the big blind's ante is dead money: it goes to whoever wins and isn't part of the big blind's bet
    let da = ante.min((st[n - 1] - bb).max(0.0)); let mut st = st.to_vec(); st[n - 1] -= da;
    let val = |s: &[f64], i: usize| if pay.is_empty() { s[i] } else { icm(s, pay, i) };
    let post: Vec<f64> = (0..n).map(|i| if i == n - 1 { bb.min(st[i]) } else if i == n - 2 { sb.min(st[i]) } else { 0.0 }).collect();
    let dead: f64 = post.iter().sum::<f64>() + da;
    // conflict weights: combos of b available given a
    let cw: Vec<f32> = { let t = tb(); let mut m = vec![0f32; 169 * 169]; for x in 0..NC { for y in 0..NC { if t.mask[x] & t.mask[y] == 0 { m[t.h169[x] as usize * 169 + t.h169[y] as usize] += 1.0; } } }
        for a in 0..169 { let c = h169_combos(a) as f32; for b in 0..169 { m[a * 169 + b] /= c * 1225.0; } } m };
    let behind: Vec<f64> = (0..n).map(|i| st[i] - post[i]).collect();
    // outcome values
    let steal: Vec<f64> = (0..n).map(|i| { let mut s = behind.clone(); s[i] = st[i] - post[i] + dead; val(&s, i) }).collect();
    let walk: Vec<f64> = (0..n).map(|i| { let mut s = behind.clone(); s[n - 1] += dead; val(&s, i) }).collect();
    let mut pf = PushFold { push: vec![vec![0.5; 169]; n], call: vec![vec![vec![0.3; 169]; n]; n], ev_push: vec![vec![0.0; 169]; n], need: vec![vec![0.0; n]; n] };
    let outcome = |i: usize, j: usize| { // i shoves, j calls: (i wins: vi, vj), (j wins: vi, vj), and value to j of folding
        let a = st[i].min(st[j]); let d = dead - post[i] - post[j];
        let mk = |iw: bool| { let mut s = behind.clone(); s[i] = st[i] - a; s[j] = st[j] - a; let p = 2.0 * a + d; if iw { s[i] += p } else { s[j] += p } (val(&s, i), val(&s, j)) };
        let f = { let mut s = behind.clone(); s[i] += dead; val(&s, j) };
        (mk(true), mk(false), f)
    };
    let oc: Vec<Vec<_>> = (0..n).map(|i| (0..n).map(|j| if j > i { Some(outcome(i, j)) } else { None }).collect()).collect();
    for i in 0..n - 1 { for j in i + 1..n { let ((_, jl), (_, jw), f) = oc[i][j].unwrap(); pf.need[i][j] = ((f - jl) / (jw - jl)) as f32; } }
    for it in 1..=iters {
        let lr = (2.0 / (it as f64 + 2.0)) as f32;
        for i in 0..n - 1 {
            for j in i + 1..n { let ((_, jl), (_, jw), f) = oc[i][j].unwrap(); let ps = pf.push[i].clone();
                let br: Vec<f32> = (0..169).into_par_iter().map(|h| { let (mut w, mut q) = (0f64, 0f64); for x in 0..169 { let p = (cw[h * 169 + x] * ps[x]) as f64; w += p; q += p * e[h * 169 + x] as f64; }
                    if w <= 0.0 { return 0.0; } let eqh = q / w; if eqh * jw + (1.0 - eqh) * jl > f { 1.0 } else { 0.0 } }).collect();
                for h in 0..169 { pf.call[i][j][h] += lr * (br[h] - pf.call[i][j][h]); } }
            // value of folding for i: continue down the line approx = walk unless later players shove; use fold-through value
            let fold_v = { let mut s = behind.clone(); s[n - 1] += dead; if pay.is_empty() { behind[i] } else { val(&s, i) } };
            let calls: Vec<Vec<f32>> = (i + 1..n).map(|j| pf.call[i][j].clone()).collect();
            let ev: Vec<f32> = (0..169).into_par_iter().map(|h| { let mut alive = 1.0f64; let mut v = 0.0;
                for j in i + 1..n { let c = &calls[j - i - 1]; let (mut p, mut q) = (0f64, 0f64); for x in 0..169 { let w = (cw[h * 169 + x] * c[x]) as f64; p += w; q += w * e[h * 169 + x] as f64; }
                    if p > 0.0 { let eqh = q / p; let ((iw, _), (il, _), _) = oc[i][j].unwrap(); v += alive * p * (eqh * iw + (1.0 - eqh) * il); } alive *= 1.0 - p; }
                (v + alive * steal[i] - fold_v) as f32 }).collect();
            for h in 0..169 { let b = if ev[h] > 0.0 { 1.0 } else { 0.0 }; pf.push[i][h] += lr * (b - pf.push[i][h]); }
            pf.ev_push[i] = ev;
        }
    }
    let _ = walk; pf
}
/// Equity of hand h against a weighted range of starting hands, with card removal.
pub fn eq_vs(h: usize, range: &[f32]) -> f32 {
    let t = tb(); let e = eq169(); let (mut w, mut q) = (0.0, 0.0); let k = (0..NC).find(|k| t.h169[*k] as usize == h).unwrap();
    for y in 0..NC { if t.mask[k] & t.mask[y] == 0 { let x = t.h169[y] as usize; w += range[x]; q += range[x] * e[h * 169 + x]; } } if w > 0.0 { q / w } else { 0.5 }
}
pub fn pct(v: &[f32]) -> f32 { (0..169).map(|h| v[h] * h169_combos(h) as f32).sum::<f32>() / 13.26 }
#[cfg(test)]
mod start_tests { use super::*;
    #[test] fn same_hand_busts_go_by_starting_chips() { let pay = [0.5, 0.3, 0.2];
        // four left, two bust together: the one who started with more takes 3rd, the other gets nothing
        assert_eq!(icm_start(&[5000.0, 0.0, 3000.0, 0.0], &[2000.0, 1500.0, 2500.0, 900.0], &pay, 1), 0.2);
        assert_eq!(icm_start(&[5000.0, 0.0, 3000.0, 0.0], &[2000.0, 1500.0, 2500.0, 900.0], &pay, 3), 0.0);
        // an exact tie shares 3rd and 4th
        assert_eq!(icm_start(&[5000.0, 0.0, 3000.0, 0.0], &[2000.0, 1500.0, 2500.0, 1500.0], &pay, 1), 0.1);
        // survivors are unchanged
        assert_eq!(icm_start(&[5000.0, 0.0, 3000.0, 0.0], &[2000.0, 1500.0, 2500.0, 900.0], &pay, 0), icm(&[5000.0, 0.0, 3000.0, 0.0], &pay, 0)); } }
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn heads_up_nash() {
        std::env::set_var("POKER_DATA", "/tmp/claude-poker-test");
        for (s, p, c) in [(10.0, 58.3, 37.4), (5.0, 73.0, 63.0), (15.0, 48.0, 27.0)] { let r = push_fold(&[s * 2.0, s * 2.0], 1.0, 2.0, 0.0, &[], 400); println!("{s}bb push {:.1} (known ~{p}) call {:.1} (known ~{c})", pct(&r.push[0]), pct(&r.call[0][1])); }
        let t = std::time::Instant::now(); let r = push_fold(&[10.0; 9].map(|x| x * 2.0), 1.0, 2.0, 2.0, &[0.5, 0.3, 0.2], 80); println!("9-max 10bb ICM: {:?} {:?}", r.push.iter().take(8).map(|v| pct(v).round()).collect::<Vec<_>>(), t.elapsed());
        let r = push_fold(&[20.0; 4], 1.0, 2.0, 2.0, &[0.5, 0.3, 0.2], 80); println!("bubble 4 left 10bb: {:?} BB call vs SB {:.0}", r.push.iter().take(3).map(|v| pct(v).round()).collect::<Vec<_>>(), pct(&r.call[2][3]));
        let r = push_fold(&[20.0; 4], 1.0, 2.0, 2.0, &[], 80); println!("same, chips only: {:?} BB call vs SB {:.0}", r.push.iter().take(3).map(|v| pct(v).round()).collect::<Vec<_>>(), pct(&r.call[2][3]));
        let r = push_fold(&[20.0; 9], 1.0, 2.0, 2.0, &[], 100); println!("9-max 10bb chips max: {:?} btn K8s {} utg QTo {}", r.push.iter().take(8).map(|v| pct(v).round()).collect::<Vec<_>>(), r.push[6][h169_parse("K8s").unwrap()], r.push[0][h169_parse("QTo").unwrap()]);
        let r = push_fold(&[20.0, 20.0], 1.0, 2.0, 0.0, &[], 400); assert!((pct(&r.push[0]) - 58.3).abs() < 2.5); assert!((pct(&r.call[0][1]) - 37.4).abs() < 2.5);
    }
    #[test]
    fn icm_known() {
        // ten players, 1000 each, 50/30/20: doubling up is worth 18.44% of the pool (GTO Wizard's worked example)
        let mut s = vec![1000.0; 10]; let p = [0.5, 0.3, 0.2];
        assert!((icm(&s, &p, 0) - 0.1).abs() < 1e-9);
        s[0] = 2000.0; s[1] = 0.0; assert!((icm(&s, &p, 0) - 0.18444).abs() < 1e-4, "{}", icm(&s, &p, 0));
        let t: f64 = (0..10).map(|i| icm(&s, &p, i)).sum(); assert!((t - 1.0).abs() < 1e-9);
    }
}
