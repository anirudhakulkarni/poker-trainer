// Balanced-play check: solves the current street onward for two players with the open-source postflop-solver.
use crate::{cards::*, game::*, sim::*};
use postflop_solver as ps;
#[derive(serde::Serialize)]
pub struct Sol { pub actions: Vec<String>, pub freq: Vec<f32>, pub ev: Vec<f32>, pub range_freq: Vec<f32>, pub exploit: f32, pub ms: u128, pub mem_mb: u64, pub equity: f32, pub hands: usize }
/// start: state and ranges when this street began; acts: what happened since; me: the player to study.
pub fn solve(start: &G, rg: &Ranges, acts: &[Act], me: usize, hole: Combo) -> Result<Sol, String> {
    let t0 = std::time::Instant::now();
    let live: Vec<usize> = (0..start.n).filter(|i| !start.is_folded(*i)).collect();
    if live.len() != 2 { return Err("The solver covers two-player pots only.".into()); }
    if start.street == 0 { return Err("The solver covers flop, turn and river.".into()); }
    let ord = |x: usize| (x + start.n - start.btn - 1) % start.n;
    let (oop, ip) = if ord(live[0]) < ord(live[1]) { (live[0], live[1]) } else { (live[1], live[0]) };
    let me_p = if me == oop { 0 } else { 1 };
    let eff = start.stack[oop].min(start.stack[ip]); let pot = start.street_pot;
    if eff <= 0 { return Err("A player is already all-in, so there is nothing left to solve.".into()); }
    let mk = |w: &W| { let m = w.iter().cloned().fold(0.0, f32::max).max(1e-9); let v: Vec<f32> = w.iter().map(|x| { let y = x / m; if y < 0.02 { 0.0 } else { y } }).collect(); ps::Range::from_raw_data(&v) };
    let mut wm = rg.w[me].clone(); let k = tb().idx[hole[0] as usize][hole[1] as usize] as usize; let mx = wm.iter().cloned().fold(0.0, f32::max); wm[k] = wm[k].max(0.25 * mx);
    let wo = &rg.w[if me == oop { ip } else { oop }];
    let (ro, ri) = if me == oop { (mk(&wm)?, mk(wo)?) } else { (mk(wo)?, mk(&wm)?) };
    let b = start.shown();
    let mut fl = [b[0], b[1], b[2]]; fl.sort_unstable();
    let cc = ps::CardConfig { range: [ro, ri], flop: fl, turn: if b.len() > 3 { b[3] } else { ps::NOT_DEALT }, river: if b.len() > 4 { b[4] } else { ps::NOT_DEALT } };
    // make sure the real bet sizes exist in the tree
    let (mut bets, mut raises) = (vec![], vec![]); let mut cur = 0;
    for a in acts { if let Act::To(x) = a { if cur == 0 { bets.push(format!("{}c", x)); } else { raises.push(format!("{}c", x - cur)); } cur = *x; } }
    let street = start.street; let j = |base: &[&str], ex: &[String]| base.iter().map(|s| s.to_string()).chain(ex.iter().cloned()).collect::<Vec<_>>().join(",");
    let _ = &raises;
    let (b0, b1) = match street { 3 => (j(&["33%", "66%", "100%", "a"], &bets), "60%,a".to_string()), 2 => (j(&["33%", "75%", "a"], &bets), "60%,a".to_string()), _ => (j(&["33%", "75%"], &bets), "66%".to_string()) };
    let opt = |b: &str, r: &str| ps::BetSizeOptions::try_from((b, r)).map_err(|e| e.to_string());
    let now = opt(&b0, if street == 1 { "3x" } else { "2.7x,a" })?; let later = opt(&b1, if street == 1 { "3x" } else { "3x,a" })?;
    let pick = |s: u8| if s == street { [now.clone(), now.clone()] } else { [later.clone(), later.clone()] };
    let tc = ps::TreeConfig { initial_state: match street { 1 => ps::BoardState::Flop, 2 => ps::BoardState::Turn, _ => ps::BoardState::River }, starting_pot: pot, effective_stack: eff, rake_rate: 0.0, rake_cap: 0.0,
        flop_bet_sizes: pick(1), turn_bet_sizes: pick(2), river_bet_sizes: pick(3), turn_donk_sizes: None, river_donk_sizes: None, add_allin_threshold: 1.5, force_allin_threshold: 0.2, merging_threshold: 0.1 };
    let tree = ps::ActionTree::new(tc)?; let mut game = ps::PostFlopGame::with_config(cc, tree)?;
    let (_, comp) = game.memory_usage(); let mem = comp / 1_000_000;
    if comp > 5_000_000_000 { return Err(format!("This spot needs {:.1} GB of memory, so I skipped it.", comp as f64 / 1e9)); }
    game.allocate_memory(true);
    // Walk to the decision and lock the path to what really happened. The ranges passed in are the ones at the decision,
    // so this solves the game from here on, even after a bet a perfect player would never make.
    let mut path = vec![];
    for a in acts {
        let av = game.available_actions(); let amt = |x: &ps::Action| match x { ps::Action::Bet(v) | ps::Action::Raise(v) | ps::Action::AllIn(v) => Some(*v), _ => None };
        let i = match a { Act::Fold => av.iter().position(|x| *x == ps::Action::Fold), Act::Call => av.iter().position(|x| matches!(x, ps::Action::Check | ps::Action::Call)),
            Act::To(x) => av.iter().enumerate().filter_map(|(i, y)| amt(y).map(|v| (i, (v - x).abs()))).min_by_key(|y| y.1).map(|y| y.0) }.ok_or("Could not match the betting line to the solver tree.")?;
        let nh = game.private_cards(game.current_player()).len(); let mut lk = vec![0f32; av.len() * nh]; lk[i * nh..(i + 1) * nh].fill(1.0); game.lock_current_strategy(&lk); path.push(i); game.play(i);
    }
    game.back_to_root();
    let ex = ps::solve(&mut game, match street { 3 => 400, 2 => 160, _ => 60 }, pot as f32 * if street == 1 { 0.012 } else { 0.005 }, false);
    for i in path { game.play(i); }
    if game.is_terminal_node() || game.is_chance_node() || game.current_player() != me_p { return Err("Could not match the betting line to the solver tree.".into()); }
    game.cache_normalized_weights();
    let cards = game.private_cards(me_p); let hh = if hole[0] < hole[1] { (hole[0], hole[1]) } else { (hole[1], hole[0]) };
    let h = cards.iter().position(|c| *c == hh).ok_or("Your hand is outside the solver range.")?; let n = cards.len();
    let av = game.available_actions(); let st = game.strategy(); let ev = game.expected_values_detail(me_p); let w = game.normalized_weights(me_p); let tw: f32 = w.iter().sum();
    let name = |x: &ps::Action| match x { ps::Action::Fold => "Fold".into(), ps::Action::Check => "Check".into(), ps::Action::Call => "Call".into(), ps::Action::Bet(v) => format!("Bet {v}"), ps::Action::Raise(v) => format!("Raise to {v}"), ps::Action::AllIn(v) => format!("All-in {v}"), _ => "?".to_string() };
    let na = av.len(); let e: Vec<f32> = (0..na).map(|a| ev[a * n + h]).collect(); let base = e[0];
    Ok(Sol { actions: av.iter().map(name).collect(), freq: (0..na).map(|a| st[a * n + h]).collect(), ev: e.iter().map(|x| (x - base) / start.bb as f32).collect(),
        range_freq: (0..na).map(|a| (0..n).map(|i| st[a * n + i] * w[i]).sum::<f32>() / tw.max(1e-9)).collect(), exploit: ex / pot as f32 * 100.0, ms: t0.elapsed().as_millis(), mem_mb: mem, equity: game.equity(me_p)[h], hands: n })
}
