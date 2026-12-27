#!/bin/zsh
# The rulebook's consistency check: plays N cash hands against a copy of the data and checks every after-the-flop
# grade agrees with itself (comparison, chosen option, verdict, cost). Prints "CONTRADICTIONS <n>" last.
#   review/qa/check.sh <poker-trainer binary> <data folder with trainer.db and eq169.bin> [hands] [port]
B="$1"; D="$2"; N="${3:-400}"; PORT="${4:-7795}"; HERE="${0:A:h}"
POKER_DATA="$D" POKER_PORT=$PORT "$B" > "$D/check-server.log" 2>&1 & S=$!
trap 'kill $S 2>/dev/null' EXIT
for i in {1..60}; do curl -s -m 1 -o /dev/null -X POST -d '{}' http://127.0.0.1:$PORT/api/stats && break; sleep 1; done
OUT=$(mktemp -t corpus).pkl
/usr/bin/python3 -I "$HERE/corpus.py" $PORT ${RANDOM} "$OUT" $N || { echo "CONTRADICTIONS 999 (the check couldn't play hands)"; exit 1; }
R=$(/usr/bin/python3 -I "$HERE/consistency.py" "$OUT"); echo "$R"
/usr/bin/python3 -I -c "
import ast,sys; l=sys.argv[1].split('\n')[0].split(' ',1); c=ast.literal_eval(l[1]); print('CONTRADICTIONS', sum(v for k,v in c.items() if k!='simulation disagrees'))" "$R"
