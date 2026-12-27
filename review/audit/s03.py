"""Step 3: play the Easy table through the real buttons. Half the hands sensibly, half with deliberate mistakes.
Every feedback panel is photographed and its text checked for broken output; a log line per decision goes to s03.log."""
from drive import *
import random, re, sys
TABLE = sys.argv[1] if len(sys.argv) > 1 else 'soft'; HANDS = int(sys.argv[2]) if len(sys.argv) > 2 else 45; TAG = sys.argv[3] if len(sys.argv) > 3 else '03'
random.seed(7)
api('settings', {'table': TABLE, 'feedback': 'now', 'wait': True, 'quiz': True, 'fast': True})
w = Win(); w.js("(()=>{window.__errs=[];addEventListener('error',e=>window.__errs.push(e.message));addEventListener('unhandledrejection',e=>window.__errs.push(String(e.reason)));return 1})()")
w.js("(async()=>{S=await api('stats');return 1})()", 0.3)
w.js(f"(async()=>{{view='play';P.show(P.s=await api('play_start',{{mode:'cash',table:'{TABLE}'}}));return 1}})()", 3)
LOG = open(f'{HERE}/{TAG}.log', 'w'); BAD = re.compile(r'undefined|NaN|\bnull\b|\[object|\$-|−\$-|\{\{|\}\}|‹|›|\bthe the\b|\ba a\b|\s\.\s|,,|\.\.(?!\.)')
STRONG = re.compile(r'two pair|three of a kind|a set|trips|straight|flush|full house|four of a kind|overpair')
state = lambda: w.js("""(()=>{const a=[...document.querySelectorAll('.acts [data-o]')].map(b=>b.innerText.split('\\n')[0]);
  return {acts:a, ct:!!document.querySelector('#ct'), nxt:[...document.querySelectorAll('.acts button')].some(b=>/^Next hand/.test(b.innerText)),
  qk:!!document.querySelector('.qk button'), nx:!!document.querySelector('#nx'), hand:(typeof P!=='undefined'&&P.s&&P.s.view&&P.s.view.hand)||(typeof Q!=='undefined'&&Q&&Q.view&&Q.view.hand)||'', head:(document.querySelector('.top h2')||{}).innerText||''}})()""")
hands = 0; n = 0; verdicts = {}; flagged = []; mode = 'good'; last_head = ''
t_end = time.time() + 60 * 40
while hands < HANDS and time.time() < t_end:
    s = None
    for _ in range(60):
        s = state()
        if s and (s['acts'] or s['ct'] or s['nxt'] or s['nx']): break
        time.sleep(0.4)
    if not s or not (s['acts'] or s['ct'] or s['nxt'] or s['nx']): LOG.write('STUCK ' + json.dumps(s) + '\n'); w.shot(f'{TAG}-stuck-{n}'); break
    if s['nxt']:
        if s['head'] != last_head: hands += 1; last_head = s['head']; mode = 'good' if hands % 2 else 'mistake'
        if hands % 9 == 0: w.shot(f'{TAG}-end-{hands}')
        w.js("(()=>{[...document.querySelectorAll('.acts button')].find(b=>/^Next hand/.test(b.innerText)).click();return 1})()", 1.5); continue
    if s['nx'] and not s['acts']:
        w.shot(f'{TAG}-review-{n}'); w.js("(()=>{document.querySelector('#nx').click();return 1})()", 1.5); continue
    if s['ct']:
        w.js("(()=>{document.querySelector('#ct').click();return 1})()", 1.2); continue
    # our turn. Sometimes answer the practice box first, right or wrong.
    if s['qk'] and random.random() < 0.5:
        w.js("(()=>{const b=[...document.querySelectorAll('.qk button')];b[Math.floor(Math.random()*b.length)].click();return 1})()", 0.6)
        w.shot(f'{TAG}-quiz-{n}')
    acts = s['acts']; hand = s['hand'].lower()
    def pick():
        if mode == 'mistake': return random.choice(acts)
        strong = STRONG.search(hand) or re.search(r'\b(aa|kk|qq|jj|tt|ak|aq)\b|pair of (aces|kings|queens)', hand)
        if strong: return next((a for a in acts if a.startswith(('Raise', 'Bet'))), next((a for a in acts if a.startswith(('Call', 'Check'))), acts[0]))
        if 'pair' in hand: return next((a for a in acts if a.startswith(('Check', 'Call'))), acts[0])
        return next((a for a in acts if a.startswith(('Check', 'Fold'))), acts[0])
    a = pick()
    w.js(f"(()=>{{[...document.querySelectorAll('.acts [data-o]')].find(b=>b.innerText.split('\\n')[0]=={json.dumps(a)}).click();return 1}})()", 1.8)
    for _ in range(30):
        r = w.js("(()=>{const v=document.querySelector('.coach .ver');return v?{cls:v.className,text:document.querySelector('.coach').innerText}:null})()")
        if r: break
        time.sleep(0.3)
    n += 1
    if not r: LOG.write(f'{n}\tNO FEEDBACK after {a}\n'); continue
    vd = r['cls'].replace('ver', '').strip(); verdicts[vd] = verdicts.get(vd, 0) + 1
    over = w.js("(()=>{const c=document.querySelector('.coach');return c.scrollWidth>c.clientWidth+2})()")
    bad = BAD.findall(r['text'])
    f = w.shot(f'{TAG}-{n:03d}-{vd}')
    LOG.write(f"{n}\t{mode}\t{s['head']}\t{hand[:60]!r}\tchose {a}\t{vd}\t{r['text'].splitlines()[1] if len(r['text'].splitlines())>1 else ''}\t{'OVERFLOW ' if over else ''}{'BAD:'+repr(bad) if bad else ''}\n"); LOG.flush()
    if bad or over: flagged.append((n, bad, over))
print('hands', hands, 'decisions', n, 'verdicts', verdicts, 'flagged', flagged, 'js errors', w.errors())
