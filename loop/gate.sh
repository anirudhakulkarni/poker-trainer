#!/bin/zsh
# The install gate. Builds the working tree and checks it; prints GATE_OK last, or GATE_FAIL <reason>.
#   loop/gate.sh            (from anywhere; never touches the real data, only copies)
P="${0:A:h:h}"; T="$P/loop/work/gate"; REAL="$HOME/Library/Application Support/Poker Trainer"
export CARGO_TARGET_DIR="$P/target-dev" _ZO_DOCTOR=0
rm -rf "$T"; mkdir -p "$T"
fail(){ [[ -n "$qpid" ]] && kill $qpid 2>/dev/null; echo "GATE_FAIL $1"; exit 1; }
cd "$P" || fail "no project"
node --check web/app.js >/dev/null 2>&1 || fail "app.js syntax"
node -e "require('fs').readFileSync('web/home.html','utf8')" || fail "home.html unreadable"
cargo build --release --locked 2>&1 | grep -q "^error" && fail "build"
cargo test --release --no-run --locked >/dev/null 2>&1 || fail "test build"
B=$(ls -t target-dev/release/deps/poker_trainer-* | grep -v '\.d$' | head -1)
mkdir -p "$T/td" && cp "$REAL/eq169.bin" "$T/td/" || fail "eq169"
R=$(POKER_DATA="$T/td" perl -e 'alarm 600; exec @ARGV' "$B" 2>&1 | grep "test result"); echo "tests: $R"
[[ "$R" == *" 0 failed"* ]] || fail "unit tests"
mkdir -p "$T/qa" && sqlite3 -readonly "$REAL/trainer.db" ".backup $T/qa/trainer.db" && cp "$REAL/eq169.bin" "$T/qa/" || fail "data copy"
(perl -e 'alarm 1500; exec @ARGV' review/qa/check.sh "$P/target-dev/release/poker-trainer" "$T/qa" 400 7795 2>&1 | grep -v zoxide | tail -1 > "$T/q.out") & qpid=$!
# grading changed? then re-grade a copy and check nothing was lost
NEW=$(grep -o 'pub const RULES: i64 = [0-9]*' src/watch.rs | grep -o '[0-9]*$'); OLD=$(sqlite3 -readonly "$REAL/trainer.db" "select v from kv where k='rules_version'")
if [[ "$NEW" != "$OLD" ]]; then
  mkdir -p "$T/rg" && sqlite3 -readonly "$REAL/trainer.db" ".backup $T/rg/trainer.db" && cp "$REAL/eq169.bin" "$T/rg/"
  n0=$(sqlite3 "$T/rg/trainer.db" "select count(*)||'/'||(select count(*) from hands) from decisions")
  POKER_DATA="$T/rg" POKER_PORT=7792 "$P/target-dev/release/poker-trainer" > "$T/rg/log" 2>&1 & pid=$!
  for i in {1..180}; do sleep 5; [[ "$(sqlite3 "$T/rg/trainer.db" "select v from kv where k='rules_version'" 2>/dev/null)" == "$NEW" ]] && break; done; sleep 3; kill $pid 2>/dev/null
  n1=$(sqlite3 "$T/rg/trainer.db" "select count(*)||'/'||(select count(*) from hands) from decisions"); ok=$(sqlite3 "$T/rg/trainer.db" "pragma integrity_check")
  echo "regrade rules $OLD->$NEW: $n0 -> $n1, $(sqlite3 "$T/rg/trainer.db" "select v from kv where k='regraded'"), integrity $ok"
  [[ "$n0" == "$n1" && "$ok" == "ok" && "$(sqlite3 "$T/rg/trainer.db" "select v from kv where k='rules_version'")" == "$NEW" ]] || fail "regrade"
fi
# every screen, desktop and phone, rendered by WebKit: no broken text, no overflow, no script errors
# (the two sizes run side by side, each with its own server and copy of the data)
pg(){ local d="$T/pg$1" pid; mkdir -p "$d" && sqlite3 -readonly "$REAL/trainer.db" ".backup $d/trainer.db" && cp "$REAL/eq169.bin" "$d/"
  POKER_DATA="$d" POKER_PORT=$2 POKER_WEB="$P/web" "$P/target-dev/release/poker-trainer" > "$d/log" 2>&1 & pid=$!; sleep 5
  perl -e 'alarm 900; exec @ARGV' /usr/bin/python3 -I "$P/loop/pages.py" $2 $1 > "$d/out" 2>&1; kill $pid 2>/dev/null; }
pg 1794 7793 & p1=$!; pg 390 7794 & p2=$!; wait $p1; wait $p2
while kill -0 $p1 2>/dev/null || kill -0 $p2 2>/dev/null; do sleep 1; done  # wait can return early when another job ends
PG=PAGES_OK
for w in 1794 390; do L=$(tail -1 "$T/pg$w/out"); echo "pages $w: $L"; [[ "$L" == "PAGES_OK"* ]] || { cat "$T/pg$w/out"; PG="$L at $w"; }; done
wait $qpid; Q=$(cat "$T/q.out"); echo "consistency: $Q"
[[ "$Q" == "CONTRADICTIONS 0" ]] || fail "consistency: $Q"
[[ "$PG" == "PAGES_OK"* ]] || fail "pages: $PG"
echo GATE_OK
