#!/usr/bin/env python3
"""His learning numbers, from a COPY of the database.   python3 -I metrics.py [trainer.db]   (no path: makes its own copy)
Prints one JSON object. "right" is a verdict of best or good. Practice hands (mode focus, spot) count toward skill, never toward results."""
import json, os, statistics as st, subprocess, sys, tempfile, sqlite3, collections, time
REAL = os.path.expanduser('~/Library/Application Support/Poker Trainer/trainer.db')
def copy():
    p = tempfile.mkdtemp(prefix='poker-metrics-') + '/trainer.db'; subprocess.run(['sqlite3', '-readonly', REAL, f'.backup {p}'], check=True); return p
db = sqlite3.connect(sys.argv[1] if len(sys.argv) > 1 else copy()); q = lambda s, *a: db.execute(s, a).fetchall()
has = lambda t, c: any(r[1] == c for r in q(f'pragma table_info({t})')); right = lambda v: v in ('best', 'good')
think = 'think' if has('decisions', 'think') else '0'
rows = q(f"SELECT id,ts,mode,concept,loss,verdict,pot,unsure,{think} FROM decisions WHERE mode IN ('cash','focus','spot') ORDER BY id")
by = collections.defaultdict(list); [by[r[3]].append(r) for r in rows]; hands = q("SELECT count(*) FROM hands WHERE mode='cash'")[0][0]
flags = sum(r[7] or 0 for r in rows); con = {}
for c, l in sorted(by.items(), key=lambda x: -sum(r[4] for r in x[1])):
    w = l[-60:]; t = [r[8] for r in w if r[8]]; cash = [r for r in l if r[2] == 'cash']
    con[c] = {'decisions': len(l), 'right60': round(100 * sum(right(r[5]) for r in w) / len(w), 1), 'lost_per_100_hands': round(100 * sum(r[4] for r in cash) / max(hands, 1), 2), 'blunders30': sum(r[5] == 'blunder' for r in l[-30:]),
              'think_ms': int(st.median(t)) if t else None, 'unsure_share': round(sum(r[7] or 0 for r in w) / len(w), 3), 'sure_and_wrong60': sum((not r[7]) and not right(r[5]) for r in w) if flags >= 10 else None, 'avg_pot_bb': round(sum(r[6] for r in l) / len(l), 1)}
last = q("SELECT lost,ts FROM hands WHERE mode='cash' ORDER BY id DESC LIMIT 200"); since = last[-1][1] if last else 0
dr = q("SELECT kind,module,count(*),avg(ok) FROM drills GROUP BY 1,2"); med = lambda k, m: (lambda t: int(st.median(t)) if t else None)([r[0] for r in q('SELECT ms FROM drills WHERE kind=? AND module=? AND ms>0', k, m)])
rev = q("SELECT count(*),avg(ok) FROM drills WHERE kind='review'")[0]; rev7 = q("SELECT count(*),avg(ok) FROM drills WHERE kind='review' AND ts>?", time.time() - 7 * 86400)[0]
o = {'at': time.strftime('%Y-%m-%d %H:%M'), 'cash_hands': hands, 'decisions': len(rows), 'given_up_per_100_last200': round(100 * sum(r[0] for r in last) / max(len(last), 1), 1), 'given_up_per_100_all': round(100 * q("SELECT coalesce(sum(lost),0) FROM hands WHERE mode='cash'")[0][0] / max(hands, 1), 1),
     'blunders_per_100_last200': round(100 * q("SELECT count(*) FROM decisions WHERE mode='cash' AND verdict='blunder' AND ts>=?", since)[0][0] / max(len(last), 1), 1),
     'reviews': {'answers': rev[0], 'right': round(100 * (rev[1] or 0), 1), 'answers_7d': rev7[0], 'right_7d': round(100 * (rev7[1] or 0), 1)}, 'cards': q('SELECT count(*) FROM cards')[0][0], 'cards_due': q('SELECT count(*) FROM cards WHERE due<=?', int(time.time()))[0][0], 'unsure_flags': flags,
     'drills': {f'{k}:{m}' if m else k: {'n': n, 'right': round(100 * a, 1), 'ms': med(k, m)} for k, m, n, a in dr}, 'days': {d: {'n': n, 'right': round(100 * a, 1)} for d, n, a in q("SELECT date(ts,'unixepoch','localtime'),count(*),avg(verdict IN ('best','good')) FROM decisions GROUP BY 1")}, 'concepts': con}
print(json.dumps(o, indent=1))
