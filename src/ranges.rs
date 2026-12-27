// Range text ("22+, A2s+, KTs+, AQo+, A5s-A4s") and preflop charts.
use crate::cards::*;
use std::collections::HashMap;
use std::sync::OnceLock;

pub fn parse_range(s: &str) -> Vec<usize> {
    let mut out = vec![];
    for tok in s.split(|c: char| c == ',' || c == ';' || c.is_whitespace()).map(|x| x.trim().trim_end_matches('*')).filter(|x| !x.is_empty()) {
        let f = |x: &str| -> Option<(usize, usize, char)> {
            let b = x.as_bytes();
            let p = |y: u8| RANKS.iter().position(|z| *z == y);
            Some((p(*b.first()?)?, p(*b.get(1)?)?, b.get(2).map(|c| *c as char).unwrap_or('p')))
        };
        let mut push = |a: usize, b: usize, k: char| {
            let n = if a == b { format!("{}{}", RANKS[a] as char, RANKS[b] as char) } else { format!("{}{}{}", RANKS[a] as char, RANKS[b] as char, k) };
            if let Some(i) = h169_parse(&n) { if !out.contains(&i) { out.push(i); } } else { panic!("bad range token {tok}") }
        };
        if let Some(t) = tok.strip_suffix('+') {
            let (a, b, k) = f(t).unwrap_or_else(|| panic!("bad {tok}"));
            if a == b { for r in a..13 { push(r, r, 'p'); } } else { for r in b..a { push(a, r, k); } }
        } else if let Some((x, y)) = tok.split_once('-') {
            let (a, b, k) = f(x).unwrap(); let (c, d, _) = f(y).unwrap();
            if a == b { for r in c.min(a)..=c.max(a) { push(r, r, 'p'); } } else { assert_eq!(a, c, "{tok}"); for r in d.min(b)..=d.max(b) { push(a, r, k); } }
        } else { let (a, b, k) = f(tok).unwrap_or_else(|| panic!("bad {tok}")); push(a, b, k); }
    }
    out
}

#[derive(Clone, serde::Serialize)]
pub struct Chart { pub key: String, pub title: String, pub source: &'static str, pub raise: Vec<f32>, pub call: Vec<f32> }
impl Chart {
    pub fn new(key: &str, title: &str, source: &'static str) -> Self { Chart { key: key.into(), title: title.into(), source, raise: vec![0.0; 169], call: vec![0.0; 169] } }
    fn r(mut self, s: &str, f: f32) -> Self { for i in parse_range(s) { self.raise[i] = f; } self }
    fn c(mut self, s: &str, f: f32) -> Self { for i in parse_range(s) { self.call[i] = f.min(1.0 - self.raise[i]); } self }
    pub fn pct(&self) -> (f32, f32) {
        let (mut r, mut c) = (0.0, 0.0);
        for i in 0..169 { let n = h169_combos(i) as f32; r += n * self.raise[i]; c += n * self.call[i]; }
        (r / 13.26, c / 13.26)
    }
}
pub const SOLVER: &str = "Solver (RangeConverter 9-max 100bb live)";
const LIVE: &str = "Live adjustment built for this trainer";
const WEAK_SUITED: &str = "K9s K8s K6s K5s A8s A7s A6s A3s 65s";
pub const POS9: [&str; 9] = ["UTG", "UTG1", "MP", "LJ", "HJ", "CO", "BTN", "SB", "BB"];

pub fn charts() -> &'static HashMap<String, Chart> {
    static C: OnceLock<HashMap<String, Chart>> = OnceLock::new();
    C.get_or_init(|| {
        let mut m = HashMap::new();
        for c in parse_rc(include_str!("../assets/charts_9max.txt")).into_iter().chain(custom()) { m.insert(c.key.clone(), c); }
        // Live nine-handed, 4-big-blind opens: the weaker suited opens from early seats depend on who is behind (simulated: +1 to +2bb against calling stations,
        // -1bb with a maniac behind), so they're optional; K7s and lower lost from the hijack at every table tested. Agreed with Codex 2026-12-18.
        // round 3 (Codex, simulated at the easy-table lineup): from UTG to MP, raising K9s or worse loses 0.2 to 0.7bb, while KTs gains about 0.6. One clean cut-off, no gaps.
        for k in ["RFI:UTG", "RFI:UTG1", "RFI:MP"] { if let Some(c) = m.get_mut(k) { for i in parse_range("A9s-A2s") { if c.raise[i] > 0.0 { c.raise[i] = 0.5; } } for i in parse_range("K9s-K2s") { c.raise[i] = 0.0; c.call[i] = 0.0; } for i in parse_range("KQo AJo") { c.raise[i] = 0.5; } } }
        // the lojack played K6s and K5s but folded K7s: raising K8s down to K5s there lost in the simulation too, so the weak kings below K8s all fold
        if let Some(c) = m.get_mut("RFI:LJ") { for i in parse_range("K7s-K2s") { c.raise[i] = 0.0; c.call[i] = 0.0; } }
        // one limper, lojack: QTs limping (+3.5bb) and raising (+1.8bb) both beat folding by a wide margin, and the next two seats already raise it
        if let Some(c) = m.get_mut("LIMP1:LJ") { for i in parse_range("QJs QTs") { c.raise[i] = 0.5; c.call[i] = 0.5; } }
        // two or more limpers, early seats: every suited ace limps behind profitably (+4 to +6bb in the simulation), not just ATs, A9s and half of A5s
        // you limped, then someone raised: calling with any suited ace below AQs lost about 2bb in the simulation, and the wheel aces lost as much as A9s-A6s, so they fold too
        if let Some(c) = m.get_mut("LIMPED:ANY") { for i in parse_range("A5s-A2s") { c.raise[i] = 0.0; c.call[i] = 0.0; } }
        for k in ["LIMP2:UTG1", "LIMP2:MP", "LIMP2:LJ"] { if let Some(c) = m.get_mut(k) { for i in parse_range("A8s-A2s") { if c.raise[i] < 0.5 { c.call[i] = 1.0 - c.raise[i]; } } } }
        // facing an early or middle raise, the solver half folds and half re-raises some weak suited hands, so it earns about the same either way. Live players call more,
        // so they fold (agreed with Codex, 2026-12-25; The Course p.75-77 drops bluff re-raises in loose games). Hands that mix call and raise keep their mix.
        for a in &POS9[1..8] { for b in &POS9[..5] { if let Some(c) = m.get_mut(&format!("VSR:{a}:{b}")) { let mut hit = false;
            for i in parse_range(WEAK_SUITED) { if c.raise[i] == 0.5 && c.call[i] == 0.0 { c.raise[i] = 0.0; hit = true; } } if hit { c.title += ". Weak suited re-raises are folds here: the solver is indifferent, and live players call more"; } } } }
        if let Some(c) = m.get_mut("RFI:HJ") { for i in parse_range("K9s") { c.raise[i] = 1.0; } for i in parse_range("K8s") { c.raise[i] = 0.5; } for i in parse_range("K7s-K2s") { c.raise[i] = 0.0; } }
        m
    })
}
fn parse_rc(t: &str) -> Vec<Chart> {
    let mut out: Vec<Chart> = vec![];
    for l in t.lines().map(|x| x.trim()) {
        if let Some(p) = l.strip_suffix(" opening range") { out.push(Chart::new(&format!("RFI:{p}"), &format!("{p}: everyone folded to you"), SOLVER)); continue; }
        if let Some((a, b)) = l.split_once(" facing a raise from ") { out.push(Chart::new(&format!("VSR:{a}:{b}"), &format!("{a} facing a raise from {b}"), SOLVER)); continue; }
        if let Some((a, b)) = l.split_once(" facing a 3-bet from ") { out.push(Chart::new(&format!("VS3:{a}:{b}"), &format!("{a} opened, {b} re-raised"), SOLVER)); continue; }
        let Some(c) = out.last_mut() else { continue };
        let Some((head, hands)) = l.split_once(": ") else { continue };
        let mut put = |act: &str, f: f32| {
            for i in parse_range(hands) { if act.starts_with("raise") || act.starts_with("all-in") { c.raise[i] += f } else if act.starts_with("call") { c.call[i] += f } }
        };
        if let Some(a) = head.strip_prefix("Always ") { put(a, 1.0); }
        else if head.starts_with("Half ") { for p in head.split(", ") { let a = p.trim_start_matches("Half ").trim_start_matches("half "); if !a.starts_with("fold") { put(a, 0.5); } } }
    }
    out
}
fn custom() -> Vec<Chart> {
    let mut v = vec![];
    // Big blind against a live-size open (4-5bb) with a heavy drop.
    for p in ["UTG", "UTG1", "MP"] { v.push(Chart::new(&format!("VSR:BB:{p}"), &format!("BB facing a raise from {p}"), LIVE)
        .r("QQ+ AKs", 1.0).r("AKo A5s", 0.5).c("JJ-22 AQs-ATs KQs-KTs QJs-QTs JTs T9s 98s 87s 76s AQo", 1.0).c("AKo", 0.5)); }
    for p in ["LJ", "HJ"] { v.push(Chart::new(&format!("VSR:BB:{p}"), &format!("BB facing a raise from {p}"), LIVE)
        .r("QQ+ AKs AKo", 1.0).r("JJ AQs A5s A4s KQs", 0.5).c("TT-22 AJs-A7s A3s KJs-K9s QJs-Q9s JTs-J9s T9s-T8s 98s 87s 76s 65s AQo AJo KQo", 1.0).c("JJ AQs A5s A4s KQs", 0.5)); }
    v.push(Chart::new("VSR:BB:CO", "BB facing a raise from CO", LIVE)
        .r("TT+ AQs+ AKo", 1.0).r("AQo AJs A5s A4s KQs K9s", 0.5).c("99-22 ATs-A6s A3s-A2s KJs-KTs K8s-K7s QJs-Q8s JTs-J8s T9s-T8s 98s-97s 87s-86s 76s-75s 65s 54s AJo ATo KQo KJo QJo", 1.0).c("AQo AJs A5s A4s KQs K9s", 0.5));
    v.push(Chart::new("VSR:BB:BTN", "BB facing a raise from BTN", LIVE)
        .r("99+ AJs+ AQo+ KQs", 1.0).r("ATs A5s A4s A3s KJs K9s J9s T8s AJo KQo", 0.5).c("88-22 A9s-A6s A2s KTs K8s-K4s QJs-Q6s JTs J8s-J7s T9s T7s 98s-96s 87s-86s 76s-75s 65s-64s 54s ATo-A8o KJo-KTo QJo-QTo JTo T9o", 1.0).c("ATs A5s A4s A3s KJs K9s J9s T8s AJo KQo", 0.5));
    v.push(Chart::new("VSR:BB:SB", "BB facing a raise from SB", LIVE)
        .r("99+ AJs+ AQo+ KQs", 1.0).r("ATs A5s-A2s KJs K8s Q9s J8s T7s AJo KQo", 0.5).c("88-22 A9s-A6s KTs-K9s K7s-K2s QJs-QTs Q8s-Q5s JTs-J9s J7s T9s-T8s 98s-96s 87s-85s 76s-75s 65s-64s 54s ATo-A5o KJo-K9o QJo-Q9o JTo-J9o T9o 98o", 1.0).c("ATs A5s-A2s KJs K8s Q9s J8s T7s AJo KQo", 0.5));
    // Limpers in front
    for p in ["UTG1", "MP", "LJ"] {
        v.push(Chart::new(&format!("LIMP1:{p}"), &format!("{p}: one limper in front"), LIVE).r("99+ ATs+ KJs+ AJo+ KQo", 1.0).r("88 A9s KTs QJs", 0.5).c("77-55 JTs", 0.5).c("88", 0.5));
        v.push(Chart::new(&format!("LIMP2:{p}"), &format!("{p}: two or more limpers"), LIVE).r("TT+ AJs+ KQs AQo+", 1.0).r("99 AJo KQo", 0.5).c("88-22 ATs-A9s KJs-KTs QJs-QTs JTs T9s", 1.0).c("99 KQo A5s 98s 87s", 0.5));
    }
    for p in ["HJ", "CO"] {
        v.push(Chart::new(&format!("LIMP1:{p}"), &format!("{p}: one limper in front"), LIVE).r("77+ A8s+ KTs+ QTs+ JTs ATo+ KJo+", 1.0).r("66 A7s A5s K9s A9o QJo", 0.5).c("55-22 A6s A4s-A2s Q9s J9s T9s 98s 87s 76s", 1.0).c("66 A7s A5s K9s", 0.5));
        v.push(Chart::new(&format!("LIMP2:{p}"), &format!("{p}: two or more limpers"), LIVE).r("99+ ATs+ KJs+ AJo+ KQo", 1.0).r("88 KTs QJs", 0.5).c("77-22 A9s-A2s K9s QTs-Q9s JTs-J9s T9s-T8s 98s 87s 76s 65s", 1.0).c("88 KTs QJs KJo ATo", 0.5));
    }
    v.push(Chart::new("LIMP1:BTN", "BTN: one limper in front", LIVE).r("66+ A5s+ K9s+ Q9s+ J9s+ T9s A9o+ KTo+ QTo+ JTo", 1.0).r("55 A4s-A3s K8s T8s 98s A8o", 0.5).c("44-22 A2s K7s-K5s Q8s J8s 97s 87s-86s 76s-75s 65s 54s", 1.0).c("55 A4s-A3s K8s T8s 98s", 0.5));
    v.push(Chart::new("LIMP2:BTN", "BTN: two or more limpers", LIVE).r("88+ ATs+ KTs+ QJs AJo+ KQo", 1.0).r("77 A9s QTs JTs KJo ATo", 0.5).c("66-22 A8s-A2s K9s-K6s Q9s-Q8s J9s-J8s T9s-T8s 98s-97s 87s-86s 76s-75s 65s 54s QJo", 1.0).c("77 A9s QTs JTs KJo ATo KTo JTo", 0.5));
    v.push(Chart::new("LIMP1:SB", "SB: one limper in front", LIVE).r("TT+ AJs+ KQs AQo+", 1.0).r("99 ATs KJs AJo KQo", 0.5).c("88-22 A9s-A2s KTs-K8s QJs-Q9s JTs-J8s T9s-T8s 98s-97s 87s 76s 65s 54s ATo KJo QJo JTo", 1.0).c("99 ATs KJs AJo KQo", 0.5));
    v.push(Chart::new("LIMP2:SB", "SB: two or more limpers", LIVE).r("TT+ AJs+ KQs AQo+", 1.0).c("99-22 ATs-A2s KJs-K6s QJs-Q8s JTs-J8s T9s-T7s 98s-97s 87s-86s 76s-75s 65s 54s AJo-A9o KQo-KTo QJo-QTo JTo T9o", 1.0));
    // raising AT and KJ offsuit or better beat checking in 9 of 10 of the learner's own big-blind spots (simulated, agreed with Codex 2026-12-18)
    v.push(Chart::new("LIMP1:BB", "BB: one limper, free check", LIVE).r("TT+ ATs+ KJs+ ATo+ KJo+", 1.0).r("99-88 QJs QJo", 0.5));
    v.push(Chart::new("LIMP2:BB", "BB: two or more limpers, free check", LIVE).r("TT+ ATs+ KJs+ ATo+ KJo+", 1.0).r("99 QJs QJo", 0.5));
    for c in v.iter_mut().filter(|c| c.key.ends_with(":BB") && c.key.starts_with("LIMP")) { for i in 0..169 { c.call[i] = 1.0 - c.raise[i]; } }
    v.push(Chart::new("VS3:ANY", "You opened, someone re-raised", LIVE).r("KK+ AKs", 1.0).r("AKo", 0.5).c("QQ-TT AQs-AJs KQs", 1.0).c("AKo", 0.5));
    v.push(Chart::new("VS3:TIGHT", "You opened, a player who rarely re-raises did", LIVE).r("KK+", 1.0).c("QQ AKs", 1.0).c("AKo", 0.5));
    // Most live players raise only good hands, from any seat. Solver charts assume they raise far more, so these are tighter and have no bluffs.
    for p in ["UTG1", "MP", "LJ"] { v.push(Chart::new(&format!("VSRT:{p}"), &format!("{p} facing a raise from a tight player"), LIVE).r("KK+ AKs", 1.0).r("QQ", 0.5).c("JJ-77 AQs AKo", 1.0).c("QQ 66-22 AJs KQs", 0.5)); }
    for p in ["HJ", "CO", "BTN"] { v.push(Chart::new(&format!("VSRT:{p}"), &format!("{p} facing a raise from a tight player"), LIVE).r("KK+ AKs", 1.0).r("QQ AKo", 0.5).c("JJ-22 AQs-AJs KQs", 1.0).c("QQ AKo ATs KJs QJs JTs AQo", 0.5)); }
    v.push(Chart::new("VSRT:SB", "SB facing a raise from a tight player", LIVE).r("KK+ AKs", 1.0).r("QQ AKo", 0.5).c("JJ-88 AQs", 1.0).c("QQ AKo", 0.5));
    v.push(Chart::new("VSRT:BB", "BB facing a raise from a tight player", LIVE).r("KK+ AKs", 1.0).r("QQ AKo", 0.5).c("JJ-22 AQs-ATs KQs", 1.0).c("QQ AKo AQo A9s KJs-KTs QJs JTs T9s 98s 87s", 0.5));
    v.push(Chart::new("VSRM:ANY", "A player who raises almost anything raised", LIVE).r("TT+ AQs+ AQo+", 1.0).r("99 AJs", 0.5).c("99 AJs 88-22 ATs-A8s KQs-KTs QJs-QTs JTs AJo-ATo KQo", 1.0));
    v.push(Chart::new("LIMPED:ANY", "You limped in, then someone raised", LIVE).r("QQ+ AKs", 1.0).r("AKo", 0.5).c("JJ-22 AQs-ATs KQs-KTs QJs-QTs JTs T9s 98s 87s 76s AQo", 1.0).c("AKo A5s-A2s KQo", 0.5));
    v.push(Chart::new("SHORT:LIMPED", "Short stack, someone limped in front", LIVE).r("77+ ATs+ KQs AJo+", 1.0).r("66-55 A9s-A8s KJs ATo KQo", 0.5));
    v.push(Chart::new("VS3:LOOSE", "You opened, a player who re-raises many weak hands did", LIVE).r("TT+ AQs+ AKo", 1.0).c("99-77 AJs-ATs KQs-KJs AQo-AJo", 1.0).c("66-22 QJs JTs KQo ATo", 0.5));
    v.push(Chart::new("SHORT:RAISED", "Short stack, someone raised in front", LIVE).r("TT+ AQs+ AQo+", 1.0).r("99 88 AJs KQs", 0.5));
    v.push(Chart::new("VS4:ANY", "Facing two or more raises", LIVE).r("KK+", 1.0).c("QQ AKs", 0.5));
    v
}

/// Why a square on a chart is coloured the way it is.
pub fn why_square(key: &str, h: usize) -> serde_json::Value {
    let c = &charts()[key]; let nm = h169_name(h); let (r, q) = (h / 13, h % 13); let free = key.starts_with("LIMP") && key.ends_with(":BB"); let act = |i: usize| -> (u8, f32) { let f = (1.0 - c.raise[i] - c.call[i]).max(0.0); let v = [f, c.call[i], c.raise[i]]; let b = (0..3).max_by(|a, b| v[*a].partial_cmp(&v[*b]).unwrap()).unwrap(); (b as u8, v[b]) };
    let verb = |a: u8| match a { 0 => "fold", 1 => if free { "check" } else if key.starts_with("LIMP") && !key.starts_with("LIMPED") { "limp behind" } else { "call" }, _ => "raise" }; let (a, f) = act(h); let mixed = f < 0.75; let mut l: Vec<String> = vec![]; let solver = c.source == SOLVER; let playing = c.raise[h] + c.call[h];
    let title = if mixed { let v = [(1.0 - playing).max(0.0), c.call[h], c.raise[h]]; let n: Vec<&str> = (0..3u8).filter(|i| v[*i as usize] >= 0.3).map(verb).collect(); format!("{nm}: {} or {}", n[0], n.last().unwrap()) } else { format!("{nm}: {}", verb(a)) };
    if free { // big blind with no raise: staying in costs nothing, so hand strength only matters for raising
        let lines = if a == 1 && !mixed { vec!["Checking is free: your big blind is already in and nobody raised. Any hand can take a free look at the flop, however weak.".to_string(), format!("{nm} isn't strong enough to raise. You'd be building a bigger pot and acting early for the rest of the hand.")] }
            else if mixed { vec!["Raising and checking are worth almost the same here, so either is fine.".to_string(), "Checking is free, so there's no reason to fold.".into()] }
            else { vec!["It's ahead of most hands that limp, so make them pay to see the flop.".to_string(), "You'll act early after the flop, so raise big: 4bb plus 1bb for each limper, and 1bb more.".into()] };
        return serde_json::json!({"title": title, "lines": lines});
    }
    if mixed { l.push("The two plays are worth almost the same here, so it hardly matters which you pick. The chart does each half the time.".into()); if playing < 0.75 { l.push("While you're learning, fold it. You lose almost nothing.".into()); } }
    // same high card and suitedness, different kicker, different answer
    if r != q { let same: Vec<usize> = if q > r { (r + 1..13).map(|k| r * 13 + k).collect() } else { (q + 1..13).map(|k| k * 13 + q).collect() }; let me = same.iter().position(|x| *x == h).unwrap(); let on = |i: usize| c.raise[i] + c.call[i] > 0.2;
        let odd: Vec<String> = if on(h) { same.iter().take(me).rev().take_while(|i| !on(**i)).map(|i| h169_name(*i)).collect() } else { same.iter().skip(me + 1).take(5).filter(|i| on(**i)).map(|i| h169_name(*i)).collect() };
        if !odd.is_empty() { let mut o = odd.clone(); if on(h) { o.reverse(); } let list = if o.len() == 1 { o[0].clone() } else { format!("{} and {}", o[..o.len() - 1].join(", "), o.last().unwrap()) }; let wheel = r == 0 && q > r;
            if wheel { l.push(if on(h) && q >= 9 { format!("It's played when {list} {} because it can also make a straight from ace to five.", if o.len() == 1 { "isn't" } else { "aren't" }) } else { format!("{list} {} played instead because the small card can also make a straight from ace to five.", if o.len() == 1 { "is" } else { "are" }) }); }
            else { l.push(format!("{list} {} a different colour, but the real gap is tiny. The solver plays only a few hands like this and picks them by very small margins.", if o.len() == 1 { "has" } else { "have" })); if solver { l.push("This chart also rounds to the nearest 50%, which makes small differences look big.".into()); } } } }
    let (hi, lo) = (12 - r.min(q), 12 - r.max(q)); let gap = hi - lo;
    if l.is_empty() || (!mixed && l.len() < 2) { l.push(if r == q { if playing > 0.5 { if hi >= 8 { "A big pair is often the best hand already and doesn't need help from the flop.".into() } else { "A small pair becomes three of a kind on the flop about 1 time in 8, and then it can win a big pot.".to_string() } } else { "It only becomes three of a kind about 1 time in 8, and from here that isn't often enough to pay for the misses.".into() } }
        else if playing > 0.5 { if lo >= 8 { "Two high cards make top pair with a good second card, so they beat the hands that call.".into() } else if hi == 12 { if q > r { "It can make the best possible flush, and an ace makes it harder for others to hold a big hand.".into() } else { "An ace is often ahead of the few hands left to act.".to_string() } } else if q > r && gap <= 2 { "Suited and close together, it makes flushes and straights that win big pots.".into() } else if a == 1 { "It's cheap to see a flop here, and now and then this hand makes something big.".into() } else if q > r { "It makes a high flush and some good top pairs. That's enough from this seat.".into() } else if ["BTN", "SB", "CO"].iter().any(|p| key.starts_with(&format!("RFI:{p}"))) { "Few players are left to act, so a hand this good is usually ahead.".into() } else { "It beats enough of the hands they can have here.".into() } }
        else if q < r { if lo >= 7 || hi == 12 { "It looks good, but when it makes a pair, someone often has the same pair with a better second card.".into() } else { "It rarely makes more than a weak pair, and without matching suits it has little else going for it.".into() } } else { "Matching suits help only a little: you flop a flush about 1 time in 118. The pairs it makes are usually weak.".into() }); }
    serde_json::json!({"title": title, "lines": l})
}

fn many(r: usize) -> String { let x = 12 - r; if x == 4 { "sixes".into() } else { format!("{}s", rname(x as u8)) } }
/// The cut-off a person would memorize for this kind of hand: "Suited kings: raise K9s or better."
#[cfg(test)]
mod tests {
    use super::*;
    /// Weak suited re-raises fold against early and middle raises. Strong hands, A5s and A4s, and hands that mix calling with raising are untouched.
    #[test]
    fn weak_suited_reraises_fold_against_early_raises() {
        let at = |k: &str, h: &str| { let i = h169_parse(h).unwrap(); let c = &charts()[k]; (c.raise[i], c.call[i]) };
        for (k, h) in [("VSR:LJ:UTG1", "K6s"), ("VSR:CO:UTG", "A3s"), ("VSR:HJ:MP", "65s"), ("VSR:CO:LJ", "K9s"), ("VSR:BTN:LJ", "K8s"), ("VSR:BTN:HJ", "A6s")] { assert_eq!(at(k, h), (0.0, 0.0), "{k} {h}"); }
        for (k, h, want) in [("VSR:BTN:HJ", "K9s", (0.5, 0.5)), ("VSR:CO:MP", "65s", (0.5, 0.5)), ("VSR:CO:HJ", "A8s", (1.0, 0.0)), ("VSR:MP:UTG", "A5s", (0.5, 0.0)), ("VSR:CO:UTG", "AA", (1.0, 0.0))] { assert_eq!(at(k, h), want, "{k} {h}"); }
        assert!(charts()["VSR:LJ:UTG1"].title.contains("Weak suited re-raises")); assert!(!charts()["VSR:MP:UTG"].title.contains("Weak suited"));
    }
}
pub fn cutoff(c: &Chart, h: usize) -> String {
    let (r, q) = (h / 13, h % 13); let free = c.key.starts_with("LIMP") && c.key.ends_with(":BB"); let cv = if free { "check" } else if c.key.starts_with("LIMP") && !c.key.starts_with("LIMPED") { "limp behind with" } else { "call with" }; let rv = if c.key.starts_with("NASH") { "shove" } else if c.key.starts_with("VSR") || c.key.starts_with("VS") || c.key.starts_with("LIMPED") { "re-raise" } else { "raise" };
    let (idx, fam): (Vec<usize>, String) = if r == q { ((0..13).map(|i| i * 14).collect(), "Pairs".into()) } else if q > r { ((r + 1..13).map(|k| r * 13 + k).collect(), format!("Suited {}{}", many(r), if r == 0 { "" } else { " with a lower card" })) } else { ((q + 1..13).map(|k| k * 13 + q).collect(), format!("Offsuit {}{}", many(q), if q == 0 { "" } else { " with a lower card" })) };
    let span = |f: &dyn Fn(usize) -> bool| -> Option<String> { let on: Vec<usize> = (0..idx.len()).filter(|i| f(idx[*i])).collect(); if on.is_empty() { return None; } let mut runs: Vec<(usize, usize)> = vec![]; for i in on { match runs.last_mut() { Some(x) if x.1 + 1 == i => x.1 = i, _ => runs.push((i, i)) } }
        Some(runs.iter().map(|(a, b)| if *a == 0 && *b > 0 { if *b + 1 == idx.len() { if r == q { "any pair".to_string() } else { "all of them".to_string() } } else { format!("{} or better", h169_name(idx[*b])) } } else if a == b { h169_name(idx[*a]) } else { format!("{} down to {}", h169_name(idx[*a]), h169_name(idx[*b])) }).collect::<Vec<_>>().join(", ")) };
    // hands on the line are named once, with the two plays that are both fine, so the rule never gives a hand one play and then a choice
    let is_mid = |i: usize| { let (x, y) = (c.raise[i], if free { 0.0 } else { c.call[i] }); let z = (1.0 - x - y).max(0.0); x.max(y).max(z) < 0.75 };
    let ra = span(&|i| c.raise[i] >= 0.75); let ca = if free { None } else { span(&|i| c.call[i] + c.raise[i] >= 0.75 && c.raise[i] < 0.75 && !is_mid(i)) };
    let fv = if free { "check" } else { "fold" }; let cv1 = if free { "check" } else if c.key.starts_with("LIMP") && !c.key.starts_with("LIMPED") { "limp behind" } else { "call" };
    let mut groups: Vec<(String, Vec<String>)> = vec![]; for i in idx.iter().filter(|i| is_mid(**i)) { let (x, y) = (c.raise[*i], if free { 0.0 } else { c.call[*i] }); let z = (1.0 - x - y).max(0.0); let mut o = [(x, rv), (y, cv1), (z, fv)]; o.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap()); let pair = if o[1].0 <= 0.0 { o[0].1.to_string() } else { let mut p = [o[0].1, o[1].1]; p.sort_by_key(|v| [rv, cv1, fv].iter().position(|w| w == v)); format!("{} or {}", p[0], p[1]) }; match groups.iter_mut().find(|g| g.0 == pair) { Some(g) => g.1.push(h169_name(*i)), None => groups.push((pair, vec![h169_name(*i)])) } }
    let edge: String = groups.iter().map(|(p, v)| { let names = match v.len() { 1 => v[0].clone(), k => format!("{} and {}", v[..k - 1].join(", "), v[k - 1]) }; format!(" {names}: either {p} is fine.") }).collect();
    let main = match (ra, ca) { (Some(a), Some(b)) => format!("{fam}: {rv} {a}, and {cv} {b}."), (Some(a), None) => format!("{fam}: {rv} {a}."), (None, Some(b)) => format!("{fam}: {cv} {b}."), _ => if free { format!("{fam}: check them all.") } else { format!("{fam}: fold them all here.") } };
    let edge = if ["RFI:UTG", "RFI:UTG1", "RFI:MP"].contains(&c.key.as_str()) && edge.contains("either raise or fold") { format!("{edge} Prefer folding those when an aggressive player is still to act behind you.") } else { edge };
    if !edge.is_empty() && (main.ends_with("fold them all here.") || main.ends_with("check them all.")) { format!("{fam}:{edge} {} the rest.", if free { "Check" } else { "Fold" }) } else if free && main.starts_with(&format!("{fam}: {rv} ")) { format!("{main}{edge} Check the rest.") } else { main + &edge }
}
