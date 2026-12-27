// Free-text questions. Claude when there's internet, a model already running on this Mac if not, built-in answers otherwise.
// Runs outside the app lock, so play never waits for it.
use serde_json::{json, Value};
use std::{io::{Read, Write}, net::{TcpStream, ToSocketAddrs}, process::{Command, Stdio}, time::{Duration, Instant}};
const SYS: &str = "You are the coach inside a poker training app. The player is new to poker but very comfortable with probability and expected value, so don't explain those. Answer their question about this hand directly in the first sentence. If the question contains a misunderstanding, clear it up first. Use plain words and short sentences, and define any poker term the first time you use it. Use only numbers given in the context. If a number isn't there, reason without one. The app's EV figures come from simulation against these specific opponents: treat them as correct unless the context marks them close. The player must be able to do this at a real table with no computer. When they ask how to work something out, give the steps from the rulebook in the context with this hand's own numbers, ending in one comparison such as 'HAVE 45 is at least NEED 28, so call'. Never tell them to compute something only the app can, such as the full count or an EV; say those are the app's check. If the hand is marked as an exception, say what makes it one. Call opponents by name or 'they', never 'he' or 'she'. At most 110 words. Plain text only: no headings, no lists, no markdown.";
pub fn online() -> bool {
    let (t, r) = std::sync::mpsc::channel(); std::thread::spawn(move || { let ok = ("api.anthropic.com", 443).to_socket_addrs().ok().and_then(|mut a| a.next()).map(|a| TcpStream::connect_timeout(&a, Duration::from_millis(1500)).is_ok()).unwrap_or(false); let _ = t.send(ok); });
    r.recv_timeout(Duration::from_millis(2500)).unwrap_or(false)
}
pub fn local() -> bool { TcpStream::connect_timeout(&"127.0.0.1:8081".parse().unwrap(), Duration::from_millis(150)).is_ok() }
pub fn claude() -> Option<String> { let h = std::env::var("HOME").unwrap_or_default(); [format!("{h}/.local/bin/claude"), "/opt/homebrew/bin/claude".into(), "/usr/local/bin/claude".into()].into_iter().find(|p| std::path::Path::new(p).exists()) }
pub fn status() -> Value { json!({"online": online(), "claude": claude().is_some(), "local": local()}) }
fn run(mut c: Command, input: &str, secs: u64) -> Option<String> {
    let mut p = c.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().ok()?; p.stdin.take()?.write_all(input.as_bytes()).ok()?;
    let mut out = p.stdout.take()?; let rd = std::thread::spawn(move || { let mut s = String::new(); let _ = out.read_to_string(&mut s); s }); let t = Instant::now();
    loop { match p.try_wait() { Ok(Some(st)) => { let s = rd.join().ok()?; return if st.success() && !s.trim().is_empty() { Some(s.trim().to_string()) } else { None }; } Ok(None) if t.elapsed().as_secs() > secs => { let _ = p.kill(); let _ = p.wait(); return None; } Ok(None) => std::thread::sleep(Duration::from_millis(60)), Err(_) => return None } }
}
fn ask_claude(prompt: &str) -> Option<String> {
    let mut c = Command::new(claude()?); c.args(["-p", "--model", "sonnet", "--tools", "", "--strict-mcp-config", "--setting-sources", "", "--no-session-persistence", "--system-prompt", SYS]).current_dir(crate::db::dir()).env("PATH", "/usr/bin:/bin:/usr/sbin:/sbin:/usr/local/bin:/opt/homebrew/bin"); run(c, prompt, 40)
}
fn ask_local(prompt: &str) -> Option<String> {
    let mut c = Command::new("/usr/bin/curl"); c.args(["-s", "-m", "60", "http://127.0.0.1:8081/v1/messages", "-H", "content-type: application/json", "-H", "x-api-key: local", "-H", "anthropic-version: 2023-06-01", "--data-binary", "@-"]);
    let b = json!({"model": "local", "max_tokens": 400, "system": SYS, "messages": [{"role": "user", "content": prompt}], "thinking": {"type": "disabled"}}).to_string();
    let v: Value = serde_json::from_str(&run(c, &b, 65)?).ok()?; v["content"].as_array()?.iter().find_map(|x| x["text"].as_str()).map(|s| s.trim().to_string()).filter(|s| !s.is_empty())
}
const TERMS: [(&[&str], &str); 16] = [
    (&["equity"], "Equity is how often you'd win if all the cards came out now, counting splits as half. 40% equity in a $100 pot is worth $40 before any more betting."),
    (&["pot odds", "price", "need "], "The price is your call divided by the pot after you call. Calling $20 to win $60 needs 20/80, or 25% equity."),
    (&["implied"], "Implied odds are the extra money you expect to win on later streets when you hit. They let you call a draw at a price that looks slightly too high now."),
    (&["semi-bluff", "semi bluff"], "A semi-bluff is a bet with a hand that isn't best yet but can improve. You win if they fold, and you can still win if they call."),
    (&["c-bet", "cbet", "continuation"], "A continuation bet is a flop bet by the player who raised before the flop. It works because most hands miss most flops."),
    (&["position"], "Position means acting last. You see what everyone does before you decide, so the same hand earns more in late seats."),
    (&["kicker"], "A kicker is your side card. With the same pair, the higher kicker wins the pot."),
    (&["blocker"], "A blocker is a card in your hand that makes certain hands less likely for them. If you hold an ace, they have AA half as often: 3 ways instead of 6."),
    (&["range"], "A range is every hand they could have, weighted by how likely each one is. Each action they take makes some hands more likely and others less."),
    (&["limp"], "Limping is just calling the big blind instead of raising. It's usually a weak or medium hand."),
    (&["spr", "stack-to-pot"], "SPR is the smaller stack divided by the pot. Below 3, one good pair is enough to play for everything. Above 10, you want much better."),
    (&["icm", "bubble"], "ICM turns tournament chips into prize money. Near the money, losing chips hurts more than winning the same number helps, so you call all-ins less often."),
    (&["station"], "A calling station calls with almost any pair and rarely raises. Don't bluff them, and bet your good hands big."),
    (&["nit"], "A nit plays very few hands. When they raise, they nearly always have something strong."),
    (&["draw", "outs"], "A draw is a hand that needs one more card. Multiply your outs, the cards that complete it, by 2 to get the percentage chance on the next card."),
    (&["drop", "rake"], "The drop is the fee the card room takes from each pot. At low stakes it's large compared with the blinds, so thin edges disappear."),
];
fn builtin(q: &str, ctx: &Value) -> String {
    let l = q.to_lowercase(); let j = |k: &str| ctx[k].as_array().map(|a| a.iter().filter_map(|x| x.as_str()).collect::<Vec<_>>().join(" ")).unwrap_or_default(); let hands = j("hand_notes"); if !hands.is_empty() { return hands; }
    if l.starts_with("what is") || l.starts_with("what's") || l.starts_with("what does") || l.contains("mean") { if let Some(t) = TERMS.iter().find(|t| t.0.iter().any(|k| l.contains(k))) { return t.1.into(); } }
    let w = j("why"); let r = ctx["rule"].as_str().unwrap_or(""); if w.is_empty() { return TERMS.iter().find(|t| t.0.iter().any(|k| l.contains(k))).map(|t| t.1.to_string()).unwrap_or("I can't answer that one without a connection. Ask again when you're online.".into()); }
    let o = ctx["options"].as_array().map(|a| a.iter().filter_map(|x| Some(format!("{} earns {:+.1}", x["action"].as_str()?, x["ev"].as_f64()?))).collect::<Vec<_>>().join(", ")).unwrap_or_default();
    format!("{w} Compared with folding, {o}. {r}")
}
pub fn answer(q: &str, ctx: &Value, mode: &str) -> Value {
    let prompt = format!("Context from the app, as JSON:\n{ctx}\n\nThe player's question: {q}"); let mut note = "";
    if mode != "builtin" {
        if claude().is_some() && online() { if let Some(a) = ask_claude(&prompt) { return json!({"answer": a, "source": "claude"}); } note = "Claude didn't answer"; } else { note = if claude().is_some() { "You're offline" } else { "Claude Code isn't installed" }; }
        if local() { if let Some(a) = ask_local(&prompt) { return json!({"answer": a, "source": "local", "note": note}); } }
    }
    json!({"answer": builtin(q, ctx), "source": "builtin", "note": note})
}
