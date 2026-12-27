// Cards: id = rank*4 + suit, rank 0..12 (2..A), suit 0..3 (c d h s). Same encoding as postflop-solver.
use std::sync::OnceLock;

pub const NC: usize = 1326;
pub type Combo = [u8; 2];
pub const RANKS: &[u8; 13] = b"23456789TJQKA";
pub const SUITS: &[u8; 4] = b"cdhs";

#[inline(always)]
pub fn bit(c: u8) -> u64 { 1u64 << ((c & 3) as u32 * 16 + (c >> 2) as u32) }
pub fn card_str(c: u8) -> String { format!("{}{}", RANKS[(c >> 2) as usize] as char, SUITS[(c & 3) as usize] as char) }
pub fn parse_card(s: &str) -> Option<u8> {
    let b = s.as_bytes();
    if b.len() != 2 { return None; }
    let r = RANKS.iter().position(|x| *x == b[0])?;
    let t = SUITS.iter().position(|x| *x == b[1])?;
    Some((r * 4 + t) as u8)
}
pub fn parse_cards(s: &str) -> Vec<u8> {
    let t: Vec<char> = s.chars().filter(|c| !c.is_whitespace()).collect();
    t.chunks(2).filter_map(|c| parse_card(&c.iter().collect::<String>())).collect()
}

pub struct Tables {
    pub combos: [Combo; NC],
    pub mask: [u64; NC],
    pub idx: [[u16; 52]; 52],
    pub h169: [u8; NC],
    pub straight: Vec<u8>, // 13-bit rank mask -> 0 none, else high rank + 1
}
static T: OnceLock<Tables> = OnceLock::new();
pub fn tb() -> &'static Tables {
    T.get_or_init(|| {
        let mut combos = [[0u8; 2]; NC];
        let mut mask = [0u64; NC];
        let mut idx = [[0u16; 52]; 52];
        let mut h = [0u8; NC];
        let mut k = 0;
        for a in 0..52u8 {
            for b in (a + 1)..52u8 {
                combos[k] = [a, b];
                mask[k] = bit(a) | bit(b);
                idx[a as usize][b as usize] = k as u16;
                idx[b as usize][a as usize] = k as u16;
                h[k] = h169_of(a, b);
                k += 1;
            }
        }
        let mut straight = vec![0u8; 8192];
        for m in 0..8192u32 {
            let w = (m << 1) | (m >> 12 & 1); // bit0 = low ace
            for hi in (4..14).rev() {
                let need = 0b11111 << (hi - 4);
                if w & need == need { straight[m as usize] = hi as u8; break; }
            }
        }
        Tables { combos, mask, idx, h169: h, straight }
    })
}
/// 13x13 grid index: row/col from ace down; above diagonal suited, below offsuit.
pub fn h169_of(a: u8, b: u8) -> u8 {
    let (ra, rb) = (12 - (a >> 2), 12 - (b >> 2));
    let (hi, lo) = if ra <= rb { (ra, rb) } else { (rb, ra) };
    if a & 3 == b & 3 { hi * 13 + lo } else { lo * 13 + hi }
}
pub fn h169_name(i: usize) -> String {
    let (r, c) = (i / 13, i % 13);
    let f = |x: usize| RANKS[12 - x] as char;
    if r == c { format!("{}{}", f(r), f(c)) } else if c > r { format!("{}{}s", f(r), f(c)) } else { format!("{}{}o", f(c), f(r)) }
}
pub fn h169_combos(i: usize) -> usize { let (r, c) = (i / 13, i % 13); if r == c { 6 } else if c > r { 4 } else { 12 } }
pub fn h169_parse(s: &str) -> Option<usize> {
    let b = s.as_bytes();
    let f = |x: u8| RANKS.iter().position(|y| *y == x).map(|p| 12 - p);
    let (a, c) = (f(*b.first()?)?, f(*b.get(1)?)?);
    let (hi, lo) = (a.min(c), a.max(c));
    if a == c { Some(a * 13 + c) } else if b.get(2) == Some(&b's') { Some(hi * 13 + lo) } else if b.get(2) == Some(&b'o') { Some(lo * 13 + hi) } else { None }
}

#[inline(always)]
fn top(mut m: u32, n: u32) -> u32 { while m.count_ones() > n { m &= m - 1; } m }
#[inline(always)]
fn hi(m: u32) -> u32 { if m == 0 { 0 } else { 1 << (31 - m.leading_zeros()) } }

/// Hand value of 5..7 cards. Higher is better. Category is v >> 26.
#[inline(always)]
pub fn eval(m: u64) -> u32 {
    let st = &tb().straight;
    eval_t(m, st)
}
#[inline(always)]
pub fn eval_t(m: u64, st: &[u8]) -> u32 {
    let s0 = (m & 0x1fff) as u32; let s1 = (m >> 16 & 0x1fff) as u32;
    let s2 = (m >> 32 & 0x1fff) as u32; let s3 = (m >> 48 & 0x1fff) as u32;
    let r = s0 | s1 | s2 | s3;
    let mut fl = 0u32;
    if s0.count_ones() >= 5 { fl = s0 } else if s1.count_ones() >= 5 { fl = s1 } else if s2.count_ones() >= 5 { fl = s2 } else if s3.count_ones() >= 5 { fl = s3 }
    if fl != 0 { let x = st[fl as usize]; if x > 0 { return 8 << 26 | x as u32; } }
    let a = s0 & s1; let b = s2 & s3; let o = s0 | s1; let p = s2 | s3;
    let quads = a & b;
    if quads != 0 { let q = hi(quads); return 7 << 26 | q << 13 | hi(r & !q); }
    let trips = (a & p) | (b & o);
    let pairs = a | b | (o & p);
    if trips != 0 {
        let t = hi(trips); let pr = pairs & !t;
        if pr != 0 { return 6 << 26 | t << 13 | hi(pr); }
        if fl != 0 { return 5 << 26 | top(fl, 5); }
        let x = st[r as usize]; if x > 0 { return 4 << 26 | x as u32; }
        return 3 << 26 | t << 13 | top(r & !t, 2);
    }
    if fl != 0 { return 5 << 26 | top(fl, 5); }
    let x = st[r as usize]; if x > 0 { return 4 << 26 | x as u32; }
    if pairs != 0 {
        if pairs.count_ones() >= 2 { let t = top(pairs, 2); return 2 << 26 | t << 13 | hi(r & !t); }
        return 1 << 26 | pairs << 13 | top(r & !pairs, 3);
    }
    top(r, 5)
}
pub const CATS: [&str; 9] = ["high card", "pair", "two pair", "three of a kind", "straight", "flush", "full house", "four of a kind", "straight flush"];

/// Ranks of every combo on a board. 0 = blocked.
pub fn board_ranks(board: &[u8], out: &mut [u32; NC]) {
    let t = tb();
    let bm: u64 = board.iter().map(|c| bit(*c)).fold(0, |a, b| a | b);
    let st = &t.straight[..];
    for i in 0..NC { out[i] = if t.mask[i] & bm != 0 { 0 } else { eval_t(bm | t.mask[i], st) }; }
}
#[inline]
pub fn hs_of(ranks: &[u32; NC], r: u32) -> f32 {
    let (mut lt, mut eq, mut n) = (0u32, 0u32, 0u32);
    for &x in ranks.iter() { n += (x != 0) as u32; lt += (x != 0 && x < r) as u32; eq += (x == r) as u32; }
    (lt as f32 + 0.5 * eq as f32) / n as f32
}
/// Strength percentile of every combo on this board (0 worst .. 1 best), -1 if blocked.
pub fn board_pct(board: &[u8]) -> Vec<f32> {
    let mut rk = [0u32; NC];
    board_ranks(board, &mut rk);
    let mut s: Vec<u32> = rk.iter().copied().filter(|x| *x != 0).collect();
    s.sort_unstable();
    let n = s.len() as f32;
    rk.iter().map(|&r| if r == 0 { -1.0 } else {
        let lo = s.partition_point(|x| *x < r) as f32; let h = s.partition_point(|x| *x <= r) as f32;
        (lo + (h - lo) * 0.5) / n
    }).collect()
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Draw { pub fd: bool, pub nfd: bool, pub st_ranks: u8, pub over: u8 }
impl Draw {
    /// chance to complete on the next card
    #[inline] pub fn hit(&self) -> f32 {
        let mut outs = 0.0;
        if self.fd { outs += 9.0 }
        let per = if self.fd { 3.0 } else { 4.0 };
        outs += per * self.st_ranks.min(3) as f32;
        outs / 46.5
    }
}
pub fn draws(h: Combo, board: &[u8]) -> Draw {
    let mut d = Draw::default();
    if board.len() >= 5 || board.len() < 3 { return d; }
    let st = &tb().straight;
    let bm: u64 = board.iter().map(|c| bit(*c)).fold(0, |a, b| a | b);
    let m = bm | bit(h[0]) | bit(h[1]);
    let rk = |m: u64| ((m | m >> 16 | m >> 32 | m >> 48) & 0x1fff) as u32;
    for s in 0..4u32 {
        let t = (m >> (16 * s) & 0x1fff) as u32; let b = (bm >> (16 * s) & 0x1fff) as u32;
        if t.count_ones() == 4 && b.count_ones() < 4 {
            d.fd = true;
            let missing = !b & 0x1fff; // highest card of suit not on board
            if t & !b & hi(missing) != 0 { d.nfd = true; }
        }
        if t.count_ones() >= 5 { d = Draw::default(); return d; }
    }
    let (r, b) = (rk(m), rk(bm));
    let base = st[r as usize];
    if base == 0 {
        for x in 0..13 {
            let q = st[(r | 1 << x) as usize];
            if q > 0 && q > st[(b | 1 << x) as usize] { d.st_ranks += 1; }
        }
    }
    let maxb = 31 - b.leading_zeros();
    d.over = ((h[0] >> 2) as u32 > maxb) as u8 + ((h[1] >> 2) as u32 > maxb) as u8;
    d
}

/// Human description of a hand. tier: 0 air, 1 high-card showdown, 2 weak pair, 3 top pair, 4 overpair, 5 two pair/trips/set, 6 straight or better
pub struct Desc { pub label: String, pub tier: u8, pub draw: Draw }
fn rn(r: u8) -> &'static str { ["twos", "threes", "fours", "fives", "sixes", "sevens", "eights", "nines", "tens", "jacks", "queens", "kings", "aces"][r as usize] }
pub fn rname(r: u8) -> &'static str { ["two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "jack", "queen", "king", "ace"][r as usize] }
pub fn describe(h: Combo, board: &[u8]) -> Desc {
    let (a, b) = if h[0] >> 2 >= h[1] >> 2 { (h[0] >> 2, h[1] >> 2) } else { (h[1] >> 2, h[0] >> 2) };
    if board.len() < 3 {
        let l = if a == b { format!("pocket {}", rn(a)) } else { format!("{}-{} {}", rname(a), rname(b), if h[0] & 3 == h[1] & 3 { "suited" } else { "offsuit" }) };
        return Desc { label: l, tier: 0, draw: Draw::default() };
    }
    let dr = draws(h, board);
    let bm: u64 = board.iter().map(|c| bit(*c)).fold(0, |x, y| x | y);
    let v = eval(bm | bit(h[0]) | bit(h[1]));
    let bv = if board.len() >= 5 { eval(bm) } else { 0 };
    let cat = v >> 26;
    let mut cnt = [0u8; 13];
    for c in board { cnt[(c >> 2) as usize] += 1; }
    let mut br: Vec<u8> = (0..13u8).filter(|r| cnt[*r as usize] > 0).collect();
    br.reverse();
    let paired_board = cnt.iter().any(|x| *x >= 2);
    if board.len() == 5 && v == bv { return Desc { label: "playing the board".into(), tier: 0, draw: dr }; }
    let one_pair = |r: u8| -> (String, u8) {
        let pos = br.iter().position(|x| *x == r).unwrap_or(0);
        let k = if a == r { b } else { a };
        let kick = if k == 12 || (r == 12 && k == 11) { "top kicker" } else if k >= 9 { "good kicker" } else { "weak kicker" };
        match pos { 0 => (format!("top pair ({}), {}", rn(r), kick), 3), 1 => (format!("second pair ({})", rn(r)), 2), _ => (format!("low pair ({})", rn(r)), 2) }
    };
    let pocket = |r: u8| -> (String, u8) {
        let above = br.iter().filter(|x| **x > r).count();
        match above { 0 => (format!("overpair ({})", rn(r)), 4), 1 => (format!("pocket {} with one higher card on the board", rn(r)), 2), n => (format!("pocket {} with {} higher cards on the board", rn(r), ["", "one", "two", "three", "four", "five"][(n as usize).min(5)]), 2) }
    };
    let high = || -> (String, u8) { (format!("{}-high", rname(a)), if a == 12 { 1 } else { 0 }) };
    let (label, tier) = match cat {
        8 => ("straight flush".to_string(), 6),
        7 => if cnt.iter().any(|x| *x == 4) { (format!("quads on board, {} kicker", rname(a)), 1) } else { ("four of a kind".to_string(), 6) },
        6 => ("full house".to_string(), 6),
        5 => {
            let s = (0..4u32).find(|s| ((bm | bit(h[0]) | bit(h[1])) >> (16 * s) & 0x1fff).count_ones() >= 5).unwrap();
            let b = (bm >> (16 * s) & 0x1fff) as u32; let mine = ((bit(h[0]) | bit(h[1])) >> (16 * s) & 0x1fff) as u32;
            (if mine & hi(!b & 0x1fff) != 0 { "nut flush".into() } else { "flush".to_string() }, 6)
        }
        4 => ("straight".to_string(), 6),
        3 => if a == b { (format!("set of {}", rn(a)), 5) } else if cnt[a as usize] == 2 { (format!("trip {}", rn(a)), 5) } else if cnt[b as usize] == 2 { (format!("trip {}", rn(b)), 5) } else { high() },
        2 => {
            let (pa, pb) = (cnt[a as usize] > 0, cnt[b as usize] > 0);
            let bp = (0..13u8).rev().find(|r| cnt[*r as usize] >= 2); if a == b { pocket(a) } else if pa && pb && bp.map(|r| r > b).unwrap_or(false) { one_pair(a) } else if pa && pb { (format!("two pair ({} and {})", rn(a), rn(b)), 5) } else if pa { one_pair(a) } else if pb { one_pair(b) } else { high() }
        }
        1 => if a == b { pocket(a) } else if cnt[a as usize] > 0 && !paired_board { one_pair(a) } else if cnt[b as usize] > 0 && !paired_board { one_pair(b) } else { high() },
        _ => high(),
    };
    let mut label = label;
    if tier < 6 {
        let mut e = vec![];
        if dr.fd { e.push(if dr.nfd { "nut flush draw" } else { "flush draw" }); }
        if dr.st_ranks >= 2 { let r = board.iter().chain(h.iter()).fold(0u32, |a, x| a | 1 << (x >> 2)); let w = r << 1 | (r >> 12 & 1); e.push(if (1..10).any(|i| w >> i & 15 == 15) { "open-ended straight draw" } else { "double inside straight draw" }); } else if dr.st_ranks == 1 { e.push("gutshot"); }
        if !e.is_empty() { label = if tier <= 1 { format!("{} ({})", e.join(" + "), label) } else { format!("{} + {}", label, e.join(" + ")) }; }
        else if tier <= 1 && dr.over == 2 { label = "two overcards".into(); }
    }
    Desc { label, tier, draw: dr }
}

/// The five cards that count, in the order they're compared: pairs and sets first, then kickers from the top.
pub fn best_five(h: Combo, board: &[u8]) -> Vec<u8> {
    let all: Vec<u8> = h.iter().chain(board.iter()).copied().collect(); let n = all.len(); let mut best = (0u32, vec![]);
    for a in 0..n { for b in a + 1..n { for c in b + 1..n { for d in c + 1..n { for e in d + 1..n { let f = [all[a], all[b], all[c], all[d], all[e]]; let v = eval(f.iter().map(|x| bit(*x)).fold(0, |x, y| x | y)); if v > best.0 { best = (v, f.to_vec()); } } } } } }
    let mut f = best.1; let cat = best.0 >> 26; let cnt = |r: u8, f: &[u8]| f.iter().filter(|x| **x >> 2 == r).count(); let g = f.clone(); let wheel = (cat == 4 || cat == 8) && best.0 & 0xff == 4;
    f.sort_by_key(|c| { let r = *c >> 2; let r = if wheel && r == 12 { -1 } else { r as i32 }; (-(cnt(*c >> 2, &g) as i32), -r) }); f
}
fn rns(r: u8) -> String { rn(r).to_string() }
/// One sentence on why one hand beats another at showdown.
pub fn why_wins(a: Combo, b: Combo, board: &[u8]) -> String {
    let m = |h: Combo| eval(h.iter().chain(board.iter()).map(|x| bit(*x)).fold(0, |x, y| x | y)); let (va, vb) = (m(a), m(b)); let art = |c: u32| match c { 0 => "just a high card", 1 => "a pair", 2 => "two pair", 3 => "three of a kind", 4 => "a straight", 5 => "a flush", 6 => "a full house", 7 => "four of a kind", _ => "a straight flush" };
    if va == vb { return format!("Both players have {} and their best five cards rank the same.", art(va >> 26)); }
    let (w, l, vw, vl) = if va > vb { (a, b, va, vb) } else { (b, a, vb, va) }; let (cw, cl) = (vw >> 26, vl >> 26);
    if cw != cl { let x = art(cw); let y = art(cl); return format!("{} beats {y}.", x[..1].to_uppercase() + &x[1..]); }
    let (fw, fl) = (best_five(w, board), best_five(l, board)); let i = (0..5).find(|i| fw[*i] >> 2 != fl[*i] >> 2).unwrap_or(0); let (x, y) = (fw[i] >> 2, fl[i] >> 2); let one = format!("{} beats {}", if x == 12 || x == 6 { format!("an {}", rname(x)) } else { format!("a {}", rname(x)) }, if y == 12 || y == 6 { format!("an {}", rname(y)) } else { format!("a {}", rname(y)) }); let many = format!("{} beat {}", rns(x), rns(y));
    let same = |r: u8| rns(r);
    match cw {
        1 if i < 2 => format!("Both have a pair, and {many}."), 1 => format!("Both have a pair of {}, so the next highest card decides: {one}.", same(fw[0] >> 2)),
        2 if i < 2 => format!("Both have two pair. Compare the higher pair first: {many}."), 2 if i < 4 => format!("Both have two pair with {} on top, so the second pair decides: {many}.", same(fw[0] >> 2)), 2 => format!("Both have the same two pair, so the fifth card decides: {one}."),
        3 if i < 3 => format!("Both have three of a kind, and {many}."), 3 => format!("Both have three {}, so the next highest card decides: {one}.", same(fw[0] >> 2)),
        4 | 8 => format!("Both have a straight. The one that goes higher wins: {one}."), 5 => format!("Both have a flush. The highest card that differs decides: {one}."),
        6 if i < 3 => format!("Both have a full house. Compare the three of a kind first: {many}."), 6 => format!("Both have a full house with three {}, so the pair decides: {many}.", same(fw[0] >> 2)), 7 if i < 4 => format!("Both have four of a kind, and {many}."), 7 => format!("Both have the same four of a kind, so the fifth card decides: {one}."),
        _ => format!("Nobody has a pair, so the highest card that differs decides: {one}."),
    }
}
#[derive(Clone)]
pub struct Rng(pub u64);
impl Rng {
    pub fn new(s: u64) -> Self { Rng(s.wrapping_mul(0x9E3779B97F4A7C15) ^ 0xD1B54A32D192ED03) }
    #[inline(always)] pub fn next(&mut self) -> u64 { self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15); let mut z = self.0; z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9); z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB); z ^ (z >> 31) }
    #[inline(always)] pub fn f(&mut self) -> f32 { (self.next() >> 40) as f32 / (1u64 << 24) as f32 }
    #[inline(always)] pub fn below(&mut self, n: usize) -> usize { ((self.next() >> 32) * n as u64 >> 32) as usize }
}
pub fn seed() -> u64 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos() as u64 }

#[cfg(test)]
mod tests {
    use super::*;
    use rayon::prelude::*;
    #[test]
    fn all_seven_card_hands() {
        let st = &tb().straight;
        let c: [u64; 9] = (0..52u8).into_par_iter().map(|a| {
            let mut k = [0u64; 9];
            for b in a + 1..52 { let m2 = bit(a) | bit(b); for c in b + 1..52 { let m3 = m2 | bit(c); for d in c + 1..52 { let m4 = m3 | bit(d);
                for e in d + 1..52 { let m5 = m4 | bit(e); for f in e + 1..52 { let m6 = m5 | bit(f); for g in f + 1..52 { k[(eval_t(m6 | bit(g), st) >> 26) as usize] += 1; } } } } } }
            k
        }).reduce(|| [0; 9], |mut x, y| { for i in 0..9 { x[i] += y[i]; } x });
        assert_eq!(c, [23294460, 58627800, 31433400, 6461620, 6180020, 4047644, 3473184, 224848, 41584]);
    }
    #[test]
    fn ordering() {
        let e = |s: &str| eval(parse_cards(s).iter().map(|c| bit(*c)).fold(0, |a, b| a | b));
        assert!(e("AsKsQsJsTs2d3d") > e("9s8s7s6s5s2d3d"));
        assert!(e("Ah2d3c4s5h9d9c") > e("AhAdAcKsQh9d8c"));
        assert!(e("6h2d3c4s5h9dKc") > e("Ah2d3c4s5h9dKc"));
        assert!(e("AhAdKcKs2h3d9c") > e("AhAdQcQsKh3d9c"));
        assert_eq!(e("AhKdQcJs9h2d3c"), e("AsKhQdJc9d2c4c"));
        assert!(e("2h2d2c3s3h4d4c") > e("AhKhQhJh9h2d3c"));
    }
    #[test]
    fn reasons() {
        let w = |a: &str, b: &str, bd: &str| { let (a, b) = (parse_cards(a), parse_cards(b)); why_wins([a[0], a[1]], [b[0], b[1]], &parse_cards(bd)) };
        assert_eq!(w("Kc2d", "Tc2s", "ThJd4dKd4s"), "Both have two pair. Compare the higher pair first: kings beat tens.");
        assert_eq!(w("AsKs", "AdQc", "Ah9s6d5c2h"), "Both have a pair of aces, so the next highest card decides: a king beats a queen.");
        assert_eq!(w("AsKs", "QdQc", "Ah9s6d5cQh"), "Three of a kind beats a pair."); assert_eq!(w("6s7c", "Ad2c", "3h4s5dKcKh"), "Both have a straight. The one that goes higher wins: a seven beats a five.");
        assert_eq!(w("2c2d", "9s9h", "TsJsQdKhAc"), "Both players have a straight and their best five cards rank the same.");
        assert_eq!(best_five([parse_card("Kc").unwrap(), parse_card("2d").unwrap()], &parse_cards("ThJd4dKd4s")).iter().map(|c| c >> 2).collect::<Vec<_>>(), vec![11, 11, 2, 2, 9]);
    }
    #[test]
    fn descriptions() {
        let d = |h: &str, b: &str| { let h = parse_cards(h); describe([h[0], h[1]], &parse_cards(b)).label };
        assert_eq!(d("AsJd", "Jh7c2d"), "top pair (jacks), top kicker");
        assert_eq!(d("QsQd", "Jh7c2d"), "overpair (queens)");
        assert_eq!(d("7s7d", "Jh7c2d"), "set of sevens");
        assert_eq!(d("AhKh", "Qh7h2d"), "nut flush draw (ace-high)");
        assert_eq!(d("9s8s", "7h6c2d"), "open-ended straight draw (nine-high)");
        assert_eq!(d("AsKd", "Jh7c2d"), "two overcards");
        assert_eq!(d("As5d", "Jh7c7d"), "ace-high");
        assert_eq!(d("AsJd", "Jh7c7d"), "top pair (jacks), top kicker");
        assert_eq!(d("2s2d", "AhKcQdJsTh"), "playing the board");
    }
}
