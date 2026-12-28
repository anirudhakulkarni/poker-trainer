#!/bin/zsh
# Poker Trainer improvement loop, started by launchd every 30 minutes (ai.poker.loop).
# Runs only on AC power, online, when he isn't playing, at most 4 times a day, and only when there is new work.
# Headless Claude fixes what it and Codex agree is wrong; this script snapshots first, gates, installs or rolls back.
P="${0:A:h:h}"; L="$P/loop"; W="$L/work"; REAL="$HOME/Library/Application Support/Poker Trainer"; STATE="$L/state.json"
LOG="$L/logs/$(date +%Y-%m-%d).log"; export _ZO_DOCTOR=0 PATH="/usr/local/bin:/opt/homebrew/bin:$HOME/.local/bin:$HOME/.cargo/bin:$PATH"
cd "$P" || exit 1
[[ -e "$L/pause" ]] && (( $(date +%s) - $(stat -f %m "$L/pause") < 10800 )) && exit 0   # someone is editing the code: touch loop/pause (expires after 3 hours)
pmset -g batt | grep -q "AC Power" || exit 0                               # never on battery
/sbin/ping -c1 -t3 api.openai.com >/dev/null 2>&1 || exit 0                # Codex and Claude need the network
mkdir "$L/lock" 2>/dev/null || exit 0; trap 'rmdir "$L/lock"' EXIT
st(){ /usr/bin/python3 -I -c "import json,sys;s=json.load(open('$STATE')) if __import__('os').path.exists('$STATE') else {};print(s.get(sys.argv[1],''))" "$1"; }
today=$(date +%Y-%m-%d); [[ "$(st day)" == "$today" ]] && runs=$(st runs) || runs=0; (( runs >= 4 )) && exit 0
# he's playing or studying right now? (last tracked activity, the Mac app's hand, the home game)
lastact=$(sqlite3 -readonly "$REAL/trainer.db" "select coalesce(max(ts),0) from track" 2>/dev/null || echo 0)
(( $(date +%s) - ${lastact%.*} < 1200 )) && exit 0
curl -s -m 5 -X POST -d '{}' http://127.0.0.1:7788/api/play_now | /usr/bin/python3 -I -c "import json,sys;s=json.load(sys.stdin);sys.exit(1 if s.get('hand') and not s.get('finished') else 0)" 2>/dev/null || exit 0
curl -s -m 5 -X POST -d '{}' http://127.0.0.1:7789/api/home/state | grep -q '"players"' && exit 0
# new work since the last run?
lc=$(st last_codex); lc=${lc:-0}; ld=$(st last_decision); ld=${ld:-0}
nc=$(sqlite3 -readonly "$REAL/trainer.db" "select count(*) from events where kind='codex' and id>$lc"); nd=$(sqlite3 -readonly "$REAL/trainer.db" "select coalesce(max(id),0) from decisions")
(( nc == 0 && nd - ld < 40 )) && exit 0
{
echo "=== $(date) === codex events $nc, new decisions $((nd - ld))"
rm -rf "$W"; mkdir -p "$W/inputs"
sqlite3 -readonly "$REAL/trainer.db" ".backup $W/inputs/trainer.db" && cp "$REAL/eq169.bin" "$W/inputs/"
sqlite3 -bail     "$W/inputs/trainer.db" "select json_group_array(json_object('id',id,'ts',ts,'check',json(data))) from events where kind='codex' and id>$lc" > "$W/inputs/codex.json"
POKER_DATA="$W/inputs" POKER_PORT=7791 "$HOME/Applications/Poker Trainer.app/Contents/MacOS/poker-trainer" > "$W/server.log" 2>&1 & sp=$!; sleep 6
for op in insights stats; do curl -s -m 120 -X POST -d '{}' "http://127.0.0.1:7791/api/$op" > "$W/inputs/$op.json"; done; kill $sp 2>/dev/null
grep "Fix: open" review/audit/FINDINGS.md > "$W/inputs/audit_open.txt" 2>/dev/null
cp "$W/inputs/eq169.bin" "$W/eq169.bin"
snap="$L/snapshots/$(date +%Y%m%d-%H%M%S).tgz"; tar czf "$snap" src web mac Cargo.toml Cargo.lock build.sh review/agree.py review/look.swift review/qa && echo "snapshot $snap"
/usr/bin/python3 -I - "$STATE" "$today" $((runs + 1)) <<'PY'
import json,sys,os; p,d,n=sys.argv[1:]; s=json.load(open(p)) if os.path.exists(p) else {}; s.update(day=d,runs=int(n)); json.dump(s,open(p,'w'))
PY
POKER_DATA="$W/td" perl -e 'alarm 5400; exec @ARGV' "$HOME/.local/bin/claude" -p "$(cat "$L/prompt.md")" --model opus --add-dir "$P" \
  --allowedTools "Read" "Edit" "Write" "Glob" "Grep" "Bash(cargo build:*)" "Bash(cargo test:*)" "Bash(CARGO_TARGET_DIR=target-dev cargo build:*)" "Bash(CARGO_TARGET_DIR=target-dev cargo test:*)" "Bash(POKER_DATA=loop/work CARGO_TARGET_DIR=target-dev cargo test:*)" "Bash(python3 -I review/agree.py:*)" "Bash(sqlite3 loop/work/:*)" "Bash(sqlite3 -readonly loop/work/:*)" "Bash(node --check:*)" "Bash(ls:*)" "Bash(mkdir:*)" "Bash(grep:*)" \
  --disallowedTools "Edit(Cargo.toml)" "Edit(Cargo.lock)" "Edit(build.sh)" "Edit(phone.sh)" "Edit(loop/**)" "Edit(review/qa/**)" \
  --permission-mode dontAsk > "$W/claude.out" 2>&1
# Claude may only touch the copy of the data in loop/work (sqlite3 is scoped there, cp is gone) and may not change dependencies,
# the build, the gate or its own prompt: the real database, Cargo.toml/Cargo.lock, build.sh and loop/ are off limits.
# An Edit(path) deny rule covers Write too (Claude Code checks every file-editing tool against Edit rules).
echo "claude exit $?"; tail -40 "$W/claude.out"
verdict=$(tail -1 "$W/claude.out" | tr -d '[:space:]')
if [[ "$verdict" == "CHANGED" ]]; then
  G=$("$L/gate.sh" 2>&1); echo "$G"
  if [[ "$(echo "$G" | tail -1)" == "GATE_OK" ]]; then
    ./build.sh 2>&1 | grep -E "^Built|rror"
    { echo "## $(date '+%a %b %-d, %-I:%M %p')"; cat "$W/changes.md" 2>/dev/null; echo; } | cat - "$L/CHANGELOG.md" 2>/dev/null > "$W/cl" && mv "$W/cl" "$L/CHANGELOG.md"
    osascript -e 'display notification "The app fixed itself from your last hands. Quit and reopen to get it; details on the Improve page." with title "Poker Trainer improved"' 2>/dev/null
    ok=1
  else
    echo "GATE FAILED: rolling back to $snap"; tar xzf "$snap" -C "$P"; ok=0
    { echo "## $(date '+%a %b %-d, %-I:%M %p') (rolled back)"; echo "A change failed the checks and was undone: $(echo "$G" | tail -1)"; echo; } | cat - "$L/CHANGELOG.md" 2>/dev/null > "$W/cl" && mv "$W/cl" "$L/CHANGELOG.md"
  fi
else ok=1; fi
if (( ok )); then
  /usr/bin/python3 -I - "$STATE" "$W/handled.json" "$nd" <<'PY'
import json,sys,os; p,h,nd=sys.argv[1:]; s=json.load(open(p)) if os.path.exists(p) else {}
ids=(json.load(open(h)).get('codex_ids',[]) if os.path.exists(h) else []); ids=[int(x) for x in ids if str(x).isdigit()]
if ids: s['last_codex']=max([s.get('last_codex',0)]+ids)
s['last_decision']=int(nd); json.dump(s,open(p,'w'))
PY
fi
} >> "$LOG" 2>&1
find "$L/logs" -name '*.log' -mtime +30 -delete; ls -t "$L"/snapshots/*.tgz 2>/dev/null | tail -n +21 | xargs rm -f 2>/dev/null
