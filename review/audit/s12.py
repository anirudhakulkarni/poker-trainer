"""Step 12: the trainer at phone size (390x844), as the user sees it through phone.sh: every page, plus a few hands and a drill."""
from drive import *
import re
BAD = re.compile(r'\$\{|undefined|NaN|\bnull\b|\[object|\{\{|\}\}|Infinity')
w = Win(390, 844); w.js("(()=>{window.__errs=[];addEventListener('error',e=>window.__errs.push(e.message));return 1})()")
def check(tag):
    r = w.js("""(()=>{const W=innerWidth;const o=[...document.querySelectorAll('body *')].filter(e=>{const b=e.getBoundingClientRect();if(!(b.width>0&&b.right>W+2))return false;for(let p=e.parentElement;p;p=p.parentElement){const s=getComputedStyle(p);if(/(auto|scroll|hidden)/.test(s.overflowX))return false}return getComputedStyle(e).position!=='fixed'});
      const tiny=[...document.querySelectorAll('button,a,select,input')].filter(e=>{const b=e.getBoundingClientRect();return e.offsetParent&&b.width>0&&(b.height<30||b.width<30)}).length;
      return {t:document.body.innerText, o:o.slice(0,4).map(e=>e.tagName+'.'+e.className+' "'+(e.innerText||'').slice(0,25)+'" right='+Math.round(e.getBoundingClientRect().right)), sw:document.scrollingElement.scrollWidth, tiny}})()""")
    b = sorted(set(BAD.findall(r['t'])))
    if b: print(f'   !! {tag}: broken text {b}')
    if r['o'] or r['sw'] > 392: print(f"   !! {tag}: wider than the phone (page {r['sw']}px): {r['o']}")
    if r['tiny'] > 3: print(f"   .. {tag}: {r['tiny']} controls smaller than 30px")
    e = w.errors()
    if e: print(f'   !! {tag}: JS errors {e}'); w.js("(()=>{window.__errs=[];return 1})()")
for v in ['today', 'play', 'drills', 'learn', 'rules', 'ranges', 'leaks', 'trends', 'style', 'hands', 'people', 'improve', 'settings']:
    w.go(v, wait=2.5); check(v); w.shot(f'12-{v}')
w.js("(async()=>{await api('settings',{feedback:'now',wait:false,quiz:false});S=await api('stats');view='play';P.show(P.s=await api('play_start',{table:'soft'}));return 1})()", 3)
for i in range(40):
    s = w.js("(()=>({a:[...document.querySelectorAll('.acts [data-o]')].length,n:[...document.querySelectorAll('.acts button')].map(b=>b.innerText.split('\\n')[0])}))()")
    if s['a']:
        if i < 6: w.shot(f'12-hand-act-{i}')
        w.js("(()=>{const b=[...document.querySelectorAll('.acts [data-o]')];b[b.length>1?1:0].click();return 1})()", 1.6); check('hand after action')
        if i < 6: w.shot(f'12-hand-feedback-{i}')
        continue
    b = next((x for x in s['n'] if x.startswith(('Next', 'Continue'))), None)
    if b: w.js(f"(()=>{{[...document.querySelectorAll('.acts button')].find(x=>x.innerText.startsWith({json.dumps(b)})).click();return 1}})()", 1.2); continue
    time.sleep(0.6)
w.go('drills', wait=1.5); w.js("(()=>{document.querySelector('[data-a*=equity]').click();return 1})()", 2.5); w.shot('12-drill-q'); check('drill question')
w.js("(()=>{const e=document.querySelector('#eq');if(e){e.value=40;e.dispatchEvent(new Event('input'));document.querySelector('#eqgo').click()}return 1})()", 1.5); w.shot('12-drill-answer'); check('drill answer')
w.go('rules', wait=2); w.shot('12-rules-sim'); check('rules sim')
print('done', w.errors())
