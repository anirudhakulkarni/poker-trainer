"""Step 5: two tournaments through the real screens: play tight, shove the strong hands, until the finish screen."""
from drive import *
import random, re
random.seed(int(sys.argv[1]) if len(sys.argv)>1 else 3)
api('settings',{'feedback':'now','wait':False,'quiz':False})
w=Win(); w.js("(()=>{window.__errs=[];addEventListener('error',e=>window.__errs.push(e.message));return 1})()")
STRONG=re.compile(r'pocket (aces|kings|queens|jacks|tens|nines)|ace-king|ace-queen|set|two pair|three of a kind|straight|flush|full house|overpair|top pair')
for k in range(2):
    w.js("(async()=>{S=await api('stats');view='play';P.show(P.s=await api('play_start',{mode:'tourney',table:'mixed'}));return 1})()",3)
    shots=0; t0=time.time(); bubble=False
    while time.time()-t0<900:
        s=w.js("""(()=>{const a=[...document.querySelectorAll('.acts [data-o]')].map(b=>b.innerText.split('\\n')[0]);
          return {acts:a, ct:!!document.querySelector('#ct'), nx:[...document.querySelectorAll('.acts button')].some(b=>/^Next hand/.test(b.innerText)),
          over:!!document.querySelector('#ag'), head:(document.querySelector('.top h2')||{}).innerText||'', hand:(P.s&&P.s.view&&P.s.view.hand)||''}})()""")
        if not s: time.sleep(0.5); continue
        if s['over']: w.shot(f'05-{k}-finish'); print('FINISH', k, w.text('main',500).replace('\n',' | ')); break
        if '· 4 left' in s['head'] and not bubble: bubble=True; w.shot(f'05-{k}-bubble-table')
        if s['ct']: w.js("(()=>{document.querySelector('#ct').click();return 1})()",0.8); continue
        if s['nx']: w.js("(()=>{[...document.querySelectorAll('.acts button')].find(b=>/^Next hand/.test(b.innerText)).click();return 1})()",1.0); continue
        if s['acts']:
            a=s['acts']; h=s['hand'].lower()
            pick=next((x for x in a if x.startswith('All-in')),a[-1]) if STRONG.search(h) else next((x for x in a if x.startswith(('Check','Fold'))),a[0])
            if random.random()<0.08: pick=random.choice(a)   # the odd mistake
            w.js(f"(()=>{{[...document.querySelectorAll('.acts [data-o]')].find(b=>b.innerText.split('\\n')[0]=={json.dumps(pick)}).click();return 1}})()",1.6)
            v=w.js("(()=>{const v=document.querySelector('.coach .ver');return v?v.className+' | '+document.querySelector('.coach').innerText.slice(0,240).replace(/\\n/g,' '):null})()")
            if v and ('blunder' in v or 'mistake' in v) and shots<6: shots+=1; w.shot(f'05-{k}-mistake-{shots}'); print('  ', s['head'], '|', pick, '|', v[:230])
            continue
        time.sleep(0.4)
    else: w.shot(f'05-{k}-timeout'); print('TIMEOUT', k, s)
print('errors', w.errors())
