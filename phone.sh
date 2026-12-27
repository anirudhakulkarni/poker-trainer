#!/bin/zsh
# Play Poker Trainer from your phone, from anywhere. No app and no account on the phone.
#   ./phone.sh        start, and print the link (and show it as a code to scan)
#   ./phone.sh stop   stop: the public address goes dead
# The game runs on this Mac and the phone is only the screen. It uses the same saved hands and progress as the Mac app.
# The link holds a secret key. Anyone who finds the address without the key gets "forbidden".
HERE="${0:A:h}"; D="$HOME/Library/Application Support/Poker Trainer/phone"; B="$HOME/Applications/Poker Trainer.app/Contents/MacOS/poker-trainer"
mkdir -p "$D"; chmod 700 "$D"; cd "$D"
alive() { [[ -f "$D/$1.pid" ]] && ps -p "$(cat "$D/$1.pid")" -o command= 2>/dev/null | grep -q "$2"; }
halt() { alive $1 $2 && kill "$(cat "$D/$1.pid")"; rm -f "$D/$1.pid"; }
url() { curl -s -m 2 http://127.0.0.1:4040/api/tunnels | /usr/bin/python3 -c 'import json,sys; print(next((t["public_url"] for t in json.load(sys.stdin)["tunnels"] if t["config"]["addr"].endswith(":7790")), ""))' 2>/dev/null; }
if [[ "$1" == stop ]]; then halt ngrok ngrok; halt server poker-trainer; echo "Stopped. The link is dead until you start it again."; exit 0; fi
halt server poker-trainer; sleep 0.5 # always start the newest version
[[ -s "$D/key" ]] || (umask 077; openssl rand -hex 12 > "$D/key")
POKER_PORT=7789 POKER_WIFI=7790 POKER_KEY="$(cat "$D/key")" nohup "$B" > "$D/server.log" 2>&1 & echo $! > "$D/server.pid"; disown
[[ "$1" == server ]] && exit 0
if ! alive ngrok ngrok; then nohup ngrok http 127.0.0.1:7790 --inspect=false --log=stdout --log-level=warn > "$D/ngrok.log" 2>&1 & echo $! > "$D/ngrok.pid"; disown; fi
for i in {1..30}; do P=$(url); [[ -n "$P" ]] && break; sleep 0.5; done
[[ -n "$P" ]] || { echo "ngrok didn't start:"; tail -5 "$D/ngrok.log"; exit 1; }
U="$P/?k=$(cat "$D/key")"; (umask 077; swift "$HERE/mac/qr.swift" "$U" "$D/code.png" 2>/dev/null); [[ "$1" == quiet ]] || open "$D/code.png"
echo "Open this on your phone:"; echo "  $U"
