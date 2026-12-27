"""Gate check: render every screen of a test server with WebKit (review/look), at the Mac window size and phone size,
in both views, play a few hands and a drill, and fail on broken text, overflow or script errors.
   python3 -I loop/pages.py <port>      (the server must run on a COPY of the data)   last line: PAGES_OK n | PAGES_FAIL ..."""
import json, os, re, select, subprocess, sys, time, urllib.request
PORT = int(sys.argv[1]); LOOK = os.path.dirname(os.path.dirname(os.path.abspath(__file__))) + '/review/look'
BAD = re.compile(r'\$\{|undefined|NaN|\bnull\b|\[object|\{\{|\}\}|Infinity|\$\$')
VIEWS = ['today', 'play', 'drills', 'learn', 'rules', 'ranges', 'leaks', 'trends', 'style', 'hands', 'people', 'insights', 'improve', 'settings', 'card', 'tells']
def api(op, b={}): return json.load(urllib.request.urlopen(urllib.request.Request(f'http://127.0.0.1:{PORT}/api/' + op, data=json.dumps(b).encode()), timeout=120))
class Win:
    def __init__(s, w, h):
        s.p = subprocess.Popen([LOOK, str(w), str(h), 'dark'], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True); s.cmd(f'open http://127.0.0.1:{PORT}/'); time.sleep(2.5)
    def cmd(s, c, t=45):
        s.p.stdin.write(c.replace('\n', ' ') + '\n'); s.p.stdin.flush(); r, _, _ = select.select([s.p.stdout], [], [], t)
        if not r: raise TimeoutError(c[:60])
        try: return json.loads(s.p.stdout.readline())
        except Exception: return {}
    def js(s, code, wait=0.0): v = s.cmd('js ' + code).get('value'); time.sleep(wait); return v
    def close(s): s.p.kill()
probs = []; checks = 0
def check(w, tag, W):
    global checks; checks += 1
    r = w.js("""(()=>{const W=innerWidth;const o=[...document.querySelectorAll('main *')].filter(e=>{const b=e.getBoundingClientRect();if(!(b.width>0&&b.right>W+2))return false;for(let p=e.parentElement;p;p=p.parentElement){if(/(auto|scroll|hidden)/.test(getComputedStyle(p).overflowX))return false}return getComputedStyle(e).position!=='fixed'}).length;
      return {t:document.body.innerText, o, e:window.__errs||[]}})()""") or {}
    b = sorted(set(BAD.findall(r.get('t', ''))))
    if b: probs.append(f'{tag}: broken text {b}: ' + ' | '.join(re.findall(r'.{0,40}(?:' + '|'.join(map(re.escape, b)) + r').{0,40}', r['t'])[:2]))
    if r.get('o'): probs.append(f'{tag}: {r["o"]} elements wider than the {W}px window')
    if r.get('e'): probs.append(f'{tag}: script errors {r["e"][:3]}'); w.js("(()=>{window.__errs=[];return 1})()")
ERR = "(()=>{window.__errs=[];addEventListener('error',e=>window.__errs.push(e.message));addEventListener('unhandledrejection',e=>window.__errs.push(String(e.reason)));return 1})()"
LIVE = """(async()=>{const sl=ms=>new Promise(r=>setTimeout(r,ms)),bad=[];let q=0,h=0,sq=0;window.SUITQ=1;const T=setInterval(()=>{const b=document.querySelector('[data-sq]:not(:disabled)');if(b){sq++;b.click()}},50);for(let i=0;i<150&&!(q>1&&h>2&&sq);i++){for(let k=0;k<60&&busy;k++)await sl(50);const s=P.s;if(!s||view!=='play'){bad.push('left the table');break}
 if(s.result){h++;await P.next();continue}
 const m=main.innerText.match(/Pot \\$|% pot|in the pot\\.|Price/);if(m)bad.push('shows '+m[0]);if(!s.live)bad.push('live mode off');if(document.querySelectorAll('.ty:not(.md)').length&&!s.view.seats.some(x=>x.type))bad.push('player type shown');
 if($('#pqv')){q++;$('#pqv').value=s.view.pot;$('#pqg').click();if(!/✓/.test($('.qk')?.innerText||''))bad.push('right count marked wrong')}
 const c=$('[data-pk=me]');if(!c)bad.push('cards not face down');else{if(/You have/.test($('.coach')?.innerText||''))bad.push('hand named while face down');if(!HC.looks){c.click();if(!c.classList.contains('up')||getComputedStyle(c.querySelector('.fr')).visibility!=='visible')bad.push('cards did not turn over');HC.until=0}}await P.act(s.view.opts.find(x=>x.kind==='call')||s.view.opts[0])}clearInterval(T);window.SUITQ=undefined;return JSON.stringify({bad,q,h,sq})})()"""
try:
    for W, H in [x for x in [(1794, 1130), (390, 844)] if len(sys.argv) < 3 or str(x[0]) == sys.argv[2]]:
        w = Win(W, H); w.js(ERR)
        for mode in ['info', 'fast']:
            for v in VIEWS:
                w.js(f"(async()=>{{await api('settings',{{views:{{...(S.settings.views||{{}}),{v}:'{mode}'}}}});S=await api('stats');await go('{v}');return 1}})()", 2.2)
                w.js("(()=>{document.querySelectorAll('main details').forEach(d=>d.open=true);return 1})()", 0.4); check(w, f'{v} {mode} {W}px', W)
        w.js("(async()=>{await api('settings',{feedback:'now',wait:false,quiz:false});S=await api('stats');view='play';P.show(P.s=await api('play_start',{table:'mixed'}));return 1})()", 3)
        for i in range(24):
            s = w.js("(()=>({a:[...document.querySelectorAll('.acts [data-o]')].length,n:[...document.querySelectorAll('.acts button')].map(b=>b.innerText.split('\\n')[0])}))()") or {}
            if s.get('a'): w.js(f"(()=>{{const b=[...document.querySelectorAll('.acts [data-o]')];b[{i}%b.length].click();return 1}})()", 1.6); check(w, f'hand feedback {W}px', W); continue
            nx = next((x for x in s.get('n', []) if x.startswith(('Next', 'Continue', 'See result'))), None)
            if nx: w.js(f"(()=>{{[...document.querySelectorAll('.acts button')].find(x=>x.innerText.startsWith({json.dumps(nx)})).click();return 1}})()", 1.2); continue
            time.sleep(0.5)
        w.js("(async()=>{await go('drills');document.querySelector('#spgo')?.click();return 1})()", 3); check(w, f'drill {W}px', W)
        w.js("(()=>{const b=[...document.querySelectorAll('.acts button')];if(b[0])b[0].click();return 1})()", 1.5); check(w, f'drill answer {W}px', W)
        for k in ['signs', 'means', 'price', 'outs', 'folds', 'combos', 'base']:
            w.js(f"(async()=>{{await go('drill',{{type:'calc',kind:'{k}'}});return 1}})()", 0.8); check(w, f'arithmetic {k} {W}px', W)
            w.js("(()=>{const c=document.querySelector('.acts [data-c]'),v=document.querySelector('#cv');if(c)c.click();else if(v){v.value=20;document.querySelector('#cg').click()}return 1})()", 0.6); check(w, f'arithmetic answer {k} {W}px', W)
            if not w.js("(()=>!!document.querySelector('.steps1 p'))()"): probs.append(f'arithmetic {k} {W}px: no worked steps after answering')
        for i in range(6):
            w.js("(async()=>{await go('drill',{type:'tells'});return 1})()", 0.6); check(w, f'tells {W}px', W)
            w.js("(()=>{const b=document.querySelector('[data-c]');if(b)b.click();return 1})()", 0.6); check(w, f'tells answer {W}px', W)
        w.js("(async()=>{await api('settings',{views:{}});S=await api('stats');await go('ranges');return 1})()", 1.0); check(w, f'ranges {W}px', W)
        w.js("(()=>{window.__errs.length=0;document.querySelector('.cg [data-h]').click();return 1})()", 1.2); check(w, f'ranges click {W}px', W)
        if not w.js("(()=>!window.__errs.length&&!!document.querySelector('.wh')?.innerText.trim())()"): probs.append(f'ranges {W}px: clicking a hand fails or explains nothing: {w.js("window.__errs.join()")}')
        o = w.js("(()=>{const [a,b]=document.querySelector('.rg').children;const x=a.getBoundingClientRect(),y=b.getBoundingClientRect(),g=[...a.querySelectorAll('*')].reduce((m,e)=>Math.max(m,e.getBoundingClientRect().right),0);return (y.top>=x.bottom-1||y.left>=g-1)&&g<=innerWidth+1?'ok':'overlap'})()")
        if o != 'ok': probs.append(f'ranges {W}px: text and chart {o}')
        for l in ('tells', 'streets', 'sizes', 'table', 'spr', 'limpers', 'cbet', 'later', 'bluff'):
            w.js("(async()=>{await go('lesson',{id:'%s'});return 1})()" % l, 0.8); check(w, f'{l} lesson {W}px', W)
        # live mode: no pot, percentages, price or player types until the hand is over; the pot question accepts the right count
        w.js("(async()=>{await api('settings',{live:true,speed:9,mixrev:false});S=await api('stats');window.POTQ=1;P.s=null;await go('play',{resume:false});return 1})()", 1); check(w, f'live lobby {W}px', W)
        w.js("(async()=>{P.show(P.s=await api('play_start',{mode:'cash',table:'soft'}));return 1})()", 1.5)
        r = w.js(LIVE.replace('\n', ' '), 0.3) or '{}'; check(w, f'live hand {W}px', W); r = json.loads(r)
        if r.get('bad') or not r.get('q') or not r.get('h') or not r.get('sq'): probs.append(f'live mode {W}px: {r}')
        w.js("(async()=>{await api('settings',{live:false,speed:1});S=await api('stats');return 1})()", 0.5)
        # a whole session, start to finish, through its own buttons, skipping ahead with Space while others act; 40 seconds are added per item so it reaches every part
        w.js("(async()=>{await SE.start(10);return 1})()", 1); blocks = set(); done = False
        for i in range(260):  # only stops a stuck session; a normal one takes 70 to 140
            s = w.js("(()=>{const q=s=>[...document.querySelectorAll(s)];if(!SE.on)return {end:document.querySelector('h1')?.innerText};const b=SE.it?.block,pick=l=>{const x=l[%d%%l.length];x.click();return {b,k:1}};const a=q('.askq [data-q]').filter(x=>!x.disabled);if(a.length)return pick(a);const ct=document.querySelector('#ct');if(ct)return pick([ct]);const nx=document.querySelector('#nx');if(nx){SE.t0-=40000;return pick([nx])}const p=q('[data-p]');if(p.length)return pick(p);const v=document.querySelector('#cv');if(v&&document.querySelector('#cg')){v.value=20;return pick([document.querySelector('#cg')])}const sq=q('[data-sq]').filter(x=>!x.disabled);if(sq.length)return pick(sq);const o=q('.acts [data-o],.acts [data-k],.acts [data-c]');if(o.length)return pick(o);if(busy&&keys.space)keys.space();return {b}})()" % i, 0.35) or {}
            if s.get('b') and s.get('k') and (s['b'] not in blocks or i % 12 == 0): blocks.add(s['b']); check(w, f"session {s['b']} {W}px", W)
            if s.get('end'): done = s['end'] == 'Session done'; break
        check(w, f'session end {W}px', W)
        if not done or not {'warm', 'calc', 'play', 'cool'} <= blocks: probs.append(f'session {W}px: finished {done}, parts seen {sorted(blocks)}')
        w.close()
except Exception as e:
    probs.append(f'driver: {e}')
print('\n'.join(probs[:30]))
print(f'PAGES_OK {checks}' if not probs else f'PAGES_FAIL {len(probs)} problems in {checks} checks')
