"""Step 6: every drill type, started from the Drills page's own buttons, answered right and wrong, to its finish screen."""
from drive import *
import random, re
random.seed(11)
BAD = re.compile(r'\$\{|undefined|NaN|\bnull\b|\[object|\$-|\{\{|\}\}|‹|›|\bthe the\b|\ba a\b|,,')
w = Win(); w.js("(()=>{window.__errs=[];addEventListener('error',e=>window.__errs.push(e.message));addEventListener('unhandledrejection',e=>window.__errs.push(String(e.reason)));return 1})()")
for view in ['info', 'fast']:
    w.js(f"(async()=>{{await api('settings',{{views:{{...S.settings.views,drills:'{view}'}}}});S=await api('stats');return 1}})()", 0.3)
    w.go('drills'); w.shot(f'06-drills-{view}'); print(f'== Drills page ({view}):', w.text('main', 700).replace('\n', ' | ')[:600])
w.js("(async()=>{await api('settings',{views:{...S.settings.views,drills:'info'}});S=await api('stats');return 1})()", 0.3)
STARTS = [('review', "document.querySelector('[data-a*=review]').click()"), ('decisions', "document.querySelector('#spgo').click()"),
          ('decisions-close', "document.querySelector('#lv').value='3';document.querySelector('#lv').dispatchEvent(new Event('change'));document.querySelector('#spgo').click()"),
          ('starting', "document.querySelector('#chgo').click()"), ('equity', "document.querySelector('[data-a*=equity]').click()"),
          ('who', "document.querySelector('[data-a*=who]').click()"), ('push-bubble', "document.querySelector('#stg').value='bubble';document.querySelector('#psgo').click()")]
for name, start in STARTS:
    w.go('drills', wait=1.5); w.js(f"(()=>{{{start};return 1}})()", 2.5)
    asked = 0; bad = []
    for step in range(70):
        s = w.js("""(()=>({nx:!!document.querySelector('#nx'), eq:!!document.querySelector('#eq'), pick:document.querySelectorAll('.pick:not([disabled])').length,
          acts:[...document.querySelectorAll('.acts button:not(#nx)')].map(b=>b.innerText.split('\\n')[0]), again:!!document.querySelector('#ag'), head:(document.querySelector('.top h2')||document.querySelector('h1')||{}).innerText||''}))()""")
        if s['again'] or (not s['nx'] and not s['eq'] and not s['pick'] and not s['acts']):
            w.shot(f'06-{name}-finish'); print(f'== {name}: finished after {asked} answers:', w.text('main', 400).replace('\n', ' | ')[:330]); break
        if s['nx']:
            t = w.text('.coach', 3000) or ''; bad += BAD.findall(t)
            if asked in (1, 4): w.shot(f'06-{name}-answer-{asked}')
            w.js("(()=>{document.querySelector('#nx').click();return 1})()", 1.0); continue
        if asked == 0: w.shot(f'06-{name}-question')
        asked += 1
        if s['eq']: w.js(f"(()=>{{const e=document.querySelector('#eq');e.value={random.randint(5,90)};e.dispatchEvent(new Event('input'));document.querySelector('#eqgo').click();return 1}})()", 1.5)
        elif s['pick']: w.js("(()=>{const p=[...document.querySelectorAll('.pick:not([disabled])')];p[Math.floor(Math.random()*p.length)].click();return 1})()", 1.0)
        elif s['acts']: w.js(f"(()=>{{const b=[...document.querySelectorAll('.acts button:not(#nx)')];b[{random.randint(0,9)}%b.length].click();return 1}})()", 1.6)
    else: w.shot(f'06-{name}-toolong'); print(f'== {name}: still going after 70 steps, head', s['head'])
    if bad: print('   BROKEN TEXT', bad)
print('errors', w.errors())
