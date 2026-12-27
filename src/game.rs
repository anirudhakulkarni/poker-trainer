// No-limit hold'em hand state. Small and Copy so millions of rollouts stay cheap.
use crate::cards::*;
pub const MX: usize = 9;

#[derive(Clone, Copy, PartialEq, Debug, serde::Serialize, serde::Deserialize)]
pub enum Act { Fold, Call, To(i32) }

#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
pub struct G {
    pub n: usize, pub btn: usize, pub sb: i32, pub bb: i32,
    pub start: [i32; MX], pub stack: [i32; MX], pub bet: [i32; MX], pub total: [i32; MX],
    pub folded: u16, pub allin: u16, pub acted: u16,
    pub street: u8, pub turn: usize, pub cur: i32, pub last_raise: i32,
    pub raises: u8,      // bets+raises this street (blinds not counted)
    pub aggr: i8,        // last aggressor on an earlier street (initiative), -1 none
    pub cur_aggr: i8,    // last aggressor this street
    pub pf_raises: u8, pub opener: i8, pub limpers: u8, pub callers: u8, // preflop story
    pub checked_to: bool,
    pub board: [u8; 5], pub hole: [[u8; 2]; MX],
    pub dead: i32, pub drop: i32, pub done: bool, pub street_pot: i32,
    pub bet_post: u16, // who has bet or raised after the flop
    pub limped: u16, // who entered by limping
    pub bet_live: u8, // how many players were in when the last bet or raise was made
    pub pf_tell: u8, // how strong the last raise before the flop was: 1 a raise, 2 a re-raise, 3 a limp then re-raise or a third raise
    pub pfa: i8, // who made it
    pub pfin: [i32; MX], // chips each player had put in when the flop came
    pub betted: [u8; MX], // number of streets each player has bet/raised
}
impl G {
    pub fn new(n: usize, btn: usize, sb: i32, bb: i32, ante: i32, drop: i32, stacks: &[i32]) -> G {
        let mut g = G { n, btn, sb, bb, start: [0; MX], stack: [0; MX], bet: [0; MX], total: [0; MX], folded: 0, allin: 0, acted: 0, street: 0, turn: 0, cur: bb, last_raise: bb,
            raises: 0, aggr: -1, cur_aggr: -1, pf_raises: 0, opener: -1, limpers: 0, callers: 0, checked_to: false, board: [0; 5], hole: [[0; 2]; MX], dead: 0, drop, done: false, street_pot: 0, bet_post: 0, limped: 0, pfin: [0; MX], bet_live: 0, pf_tell: 0, pfa: -1, betted: [0; MX] };
        for i in 0..n { g.start[i] = stacks[i]; g.stack[i] = stacks[i]; }
        let (s, b) = if n == 2 { (btn, (btn + 1) % n) } else { ((btn + 1) % n, (btn + 2) % n) };
        g.post(s, sb); g.post(b, bb);
        // big-blind ante: dead money, so it never counts towards anyone's bet. The blind is covered first if chips are short.
        if ante > 0 { let a = ante.min(g.stack[b]); g.stack[b] -= a; g.dead = a; if g.stack[b] == 0 { g.allin |= 1 << b; } }
        g.street_pot = g.pot();
        g.turn = (b + 1) % n;
        if !g.can_act(g.turn) { g.advance(); }
        g
    }
    fn post(&mut self, i: usize, x: i32) { let x = x.min(self.stack[i]); self.stack[i] -= x; self.bet[i] += x; self.total[i] += x; if self.stack[i] == 0 { self.allin |= 1 << i; } }
    #[inline] pub fn is_folded(&self, i: usize) -> bool { self.folded >> i & 1 == 1 }
    #[inline] pub fn is_allin(&self, i: usize) -> bool { self.allin >> i & 1 == 1 }
    #[inline] fn can_act(&self, i: usize) -> bool { !self.is_folded(i) && !self.is_allin(i) && (self.acted >> i & 1 == 0 || self.bet[i] < self.cur) }
    #[inline] pub fn pot(&self) -> i32 { self.total[..self.n].iter().sum::<i32>() + self.dead }
    /// The part of the pot you can actually win: nobody can lose more to you than you put in.
    pub fn pot_for_me(&self) -> i32 { let t = self.total[self.turn] + self.to_call(); self.total[..self.n].iter().map(|x| (*x).min(t)).sum::<i32>() + self.dead }
    /// Has this player put chips in after the flop?
    #[inline] pub fn in_after_flop(&self, i: usize) -> bool { self.street > 0 && self.total[i] > self.pfin[i] }
    /// Someone still in acts after you on later streets.
    pub fn acts_after(&self, me: usize, i: usize) -> bool { let o = |x: usize| (x + 2 * self.n - self.btn - 1) % self.n; o(i) > o(me) }
    #[inline] pub fn to_call(&self) -> i32 { (self.cur - self.bet[self.turn]).min(self.stack[self.turn]).max(0) }
    #[inline] pub fn live(&self) -> u32 { self.n as u32 - (self.folded as u32).count_ones() }
    pub fn bb_seat(&self) -> usize { if self.n == 2 { (self.btn + 1) % 2 } else { (self.btn + 2) % self.n } }
    pub fn sb_seat(&self) -> usize { if self.n == 2 { self.btn } else { (self.btn + 1) % self.n } }
    /// index into POS9: 8 BB, 7 SB, 6 BTN, 5 CO ...
    pub fn pos(&self, i: usize) -> usize {
        if i == self.bb_seat() { return 8; }
        if i == self.sb_seat() && self.n > 2 { return 7; }
        if i == self.btn { return if self.n == 2 { 7 } else { 6 }; }
        6 - (self.btn + self.n - i) % self.n
    }
    /// The chip bets are rounded to: $1 in cash games. In tournaments, the biggest real chip up to a quarter of the big blind, so nobody bets 481.
    pub fn chip(&self) -> i32 { if self.bb < 50 { 1 } else { [1000, 500, 100].into_iter().find(|c| *c <= self.bb / 4).unwrap_or(25) } }
    pub fn round_chips(&self, x: f32) -> i32 { let u = self.chip(); (x / u as f32).round() as i32 * u }
    pub fn min_to(&self) -> i32 { if self.cur == 0 { self.bb } else { self.cur + self.last_raise } }
    pub fn max_to(&self) -> i32 { self.bet[self.turn] + self.stack[self.turn] }
    pub fn can_raise(&self) -> bool { self.max_to() > self.cur && (0..self.n).any(|i| i != self.turn && !self.is_folded(i) && !self.is_allin(i)) }
    /// Largest amount that matters: the biggest opponent stack still able to call.
    pub fn eff_to(&self) -> i32 { let o = (0..self.n).filter(|i| *i != self.turn && !self.is_folded(*i)).map(|i| self.bet[i] + self.stack[i]).max().unwrap_or(0); self.max_to().min(o) }
    pub fn in_position(&self, i: usize) -> bool {
        // last to act among live players postflop
        let ord = |x: usize| (x + self.n - self.btn - 1) % self.n;
        (0..self.n).all(|j| j == i || self.is_folded(j) || self.is_allin(j) || ord(j) < ord(i))
    }
    pub fn clean(&self, a: Act) -> Act {
        match a {
            Act::Fold if self.to_call() == 0 => Act::Call,
            Act::To(x) => {
                if !self.can_raise() { return Act::Call; }
                let mx = self.max_to(); let x = x.max(self.min_to()).min(mx);
                if x <= self.cur { Act::Call } else { Act::To(x) }
            }
            a => a,
        }
    }
    pub fn apply(&mut self, a: Act) {
        let i = self.turn;
        match self.clean(a) {
            Act::Fold => { self.folded |= 1 << i; }
            Act::Call => { if self.street == 0 && self.raises == 0 && self.cur > self.bet[i] { self.limped |= 1 << i; }
                let c = self.to_call();
                if self.street == 0 && c > 0 { if self.raises == 0 { self.limpers += 1; } else { self.callers += 1; } }
                self.stack[i] -= c; self.bet[i] += c; self.total[i] += c;
                if self.stack[i] == 0 { self.allin |= 1 << i; }
                self.acted |= 1 << i;
            }
            Act::To(x) => {
                let d = x - self.bet[i];
                self.stack[i] -= d; self.bet[i] = x; self.total[i] += d;
                if self.stack[i] == 0 { self.allin |= 1 << i; }
                self.last_raise = (x - self.cur).max(self.last_raise); self.cur = x;
                self.raises += 1; self.bet_live = self.live() as u8; self.cur_aggr = i as i8; self.acted = 1 << i; self.betted[i] += 1; if self.street > 0 { self.bet_post |= 1 << i; }
                if self.street == 0 { if self.raises == 1 { self.opener = i as i8; } self.pf_raises = self.raises; self.callers = 0; }
            }
        }
        if self.live() == 1 { self.done = true; return; }
        self.advance();
    }
    fn advance(&mut self) {
        for k in 1..=self.n { let j = (self.turn + k) % self.n; if self.can_act(j) {
            // a lone player with chips who already matches has nothing to decide
            let others = (0..self.n).any(|x| x != j && !self.is_folded(x) && !self.is_allin(x));
            if !others && self.bet[j] >= self.cur { continue; }
            self.turn = j; return; } }
        self.next_street();
    }
    fn next_street(&mut self) {
        loop {
            if self.street == 4 - 1 { self.done = true; return; }
            self.street += 1;
            if self.cur_aggr >= 0 { self.aggr = self.cur_aggr; }
            self.cur_aggr = -1; self.bet = [0; MX]; self.cur = 0; self.last_raise = self.bb; self.raises = 0; self.acted = 0; self.street_pot = self.pot(); if self.street == 1 { self.pfin = self.total; self.pfa = self.aggr; self.pf_tell = if self.aggr < 0 { 0 } else if self.pf_raises >= 3 || self.pf_raises >= 2 && self.limped >> self.aggr & 1 == 1 { 3 } else if self.pf_raises >= 2 { 2 } else { 1 }; }
            let able = (0..self.n).filter(|i| !self.is_folded(*i) && !self.is_allin(*i)).count();
            if able >= 2 { for k in 1..=self.n { let j = (self.btn + k) % self.n; if self.can_act(j) { self.turn = j; return; } } }
        }
    }
    pub fn nboard(&self) -> usize { [0, 3, 4, 5][self.street as usize] }
    pub fn shown(&self) -> &[u8] { &self.board[..self.nboard()] }
    pub fn rake(&self) -> i32 { if self.street == 0 { 0 } else { self.drop.min(self.pot() / 3) } }
    /// Final stacks. Returns uncalled money, splits side pots, takes the drop from the first pot.
    pub fn settle(&self) -> [i32; MX] {
        let mut out = self.stack;
        let mut t = self.total;
        // uncalled bet back
        let mut s: Vec<i32> = t[..self.n].to_vec(); s.sort_unstable();
        let (mx, sec) = (s[self.n - 1], s[self.n - 2]);
        if mx > sec { let i = (0..self.n).find(|i| t[*i] == mx).unwrap(); out[i] += mx - sec; t[i] = sec; }
        let mut rake = if self.street == 0 { 0 } else { self.drop.min((t.iter().sum::<i32>() + self.dead) / 3) };
        if self.live() == 1 {
            let w = (0..self.n).find(|i| !self.is_folded(*i)).unwrap();
            out[w] += t.iter().sum::<i32>() + self.dead - rake; return out;
        }
        let bm: u64 = self.board.iter().map(|c| bit(*c)).fold(0, |a, b| a | b);
        let mut v = [0u32; MX];
        for i in 0..self.n { if !self.is_folded(i) { v[i] = eval(bm | bit(self.hole[i][0]) | bit(self.hole[i][1])); } }
        let mut dead = self.dead;
        loop {
            let lv = (0..self.n).filter(|i| !self.is_folded(*i) && t[*i] > 0).map(|i| t[i]).min();
            let Some(lv) = lv else { let rest: i32 = t.iter().sum(); if rest > 0 { // folded dead money above the live layers
                let best = (0..self.n).filter(|i| !self.is_folded(*i)).max_by_key(|i| v[*i]).unwrap(); out[best] += rest; } break };
            let elig: Vec<usize> = (0..self.n).filter(|i| !self.is_folded(*i) && t[*i] > 0).collect();
            let mut p = dead; dead = 0; for i in 0..self.n { let x = t[i].min(lv); p += x; t[i] -= x; }
            let r = rake.min(p); p -= r; rake -= r;
            let b = elig.iter().map(|i| v[*i]).max().unwrap();
            let w: Vec<usize> = elig.into_iter().filter(|i| v[*i] == b).collect();
            for (k, i) in w.iter().enumerate() { out[*i] += p / w.len() as i32 + ((k as i32) < p % w.len() as i32) as i32; }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn random_hands_conserve_chips() {
        let mut r = Rng::new(7);
        for t in 0..300_000u64 {
            let n = 2 + r.below(8); let st: Vec<i32> = (0..n).map(|_| 1 + r.below(400) as i32).collect();
            let mut g = G::new(n, r.below(n), 1, 3, if t % 3 == 0 { 3 } else { 0 }, if t % 2 == 0 { 7 } else { 0 }, &st);
            let mut d: Vec<u8> = (0..52).collect();
            for i in 0..23 { let j = i + r.below(52 - i); d.swap(i, j); }
            for i in 0..n { g.hole[i] = [d[2 * i], d[2 * i + 1]]; } g.board.copy_from_slice(&d[18..23]);
            let mut k = 0;
            while !g.done { let a = match r.below(10) { 0..=1 => Act::Fold, 2..=6 => Act::Call, 7 => Act::To(g.max_to()), _ => Act::To(g.cur * 2 + r.below(60) as i32) };
                assert!(!g.is_folded(g.turn) && !g.is_allin(g.turn), "actor can act"); g.apply(a); k += 1; assert!(k < 400); }
            let o = g.settle(); let a: i32 = st.iter().sum(); let b: i32 = o[..n].iter().sum();
            let lost = a - b; assert!(lost >= 0 && lost <= g.drop, "lost {lost}"); assert!(o[..n].iter().all(|x| *x >= 0));
        }
    }
    #[test]
    fn ante_goes_to_the_winner() {
        let mut g = G::new(3, 0, 50, 100, 100, 0, &[1000, 1000, 1000]); let p = |s: &str| { let v = parse_cards(s); [v[0], v[1]] };
        g.hole[0] = p("AsAh"); g.hole[1] = p("7c2d"); g.hole[2] = p("KsKh"); g.board.copy_from_slice(&parse_cards("2c7d9hJc3s")); assert_eq!(g.pot(), 250);
        g.apply(Act::To(250)); g.apply(Act::Fold); g.apply(Act::Call); while !g.done { g.apply(Act::Call); }
        assert_eq!(&g.settle()[..3], &[1400, 950, 650]);
    }
    #[test]
    fn side_pot() {
        let mut g = G::new(3, 0, 1, 2, 0, 0, &[100, 50, 200]);
        g.hole = [[0; 2]; MX];
        let p = |s: &str| { let v = parse_cards(s); [v[0], v[1]] };
        g.hole[0] = p("KsKh"); g.hole[1] = p("AsAh"); g.hole[2] = p("QsQh"); g.board.copy_from_slice(&parse_cards("2c7d9hJc3s"));
        g.apply(Act::To(100)); g.apply(Act::Call); g.apply(Act::Call);
        assert!(g.done); assert_eq!(&g.settle()[..3], &[100, 150, 100]);
    }
    #[test]
    fn bb_option_and_positions() {
        let mut g = G::new(9, 0, 1, 3, 0, 7, &[300; 9]);
        assert_eq!(g.pos(0), 6); assert_eq!(g.pos(1), 7); assert_eq!(g.pos(2), 8); assert_eq!(g.pos(3), 0); assert_eq!(g.pos(8), 5);
        for _ in 0..8 { g.apply(Act::Call); }
        assert_eq!(g.street, 0); assert_eq!(g.turn, 2); assert_eq!(g.limpers, 8); g.apply(Act::Call); assert_eq!(g.street, 1); assert_eq!(g.turn, 1);
    }
}
