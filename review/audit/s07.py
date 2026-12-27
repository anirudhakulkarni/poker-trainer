"""Steps 7-10: every lesson (read, answer every quiz question, half wrong on purpose), then every remaining page in both views:
open everything, click every tab / segment / harmless button, and check for broken text, overflow and script errors."""
from drive import *
import re, sys
BAD = re.compile(r'\$\{|undefined|NaN|\bnull\b|\[object|\$-|\{\{|\}\}|\bthe the\b|\ba a\b|,,|Infinity|\$\$')
SKIP = re.compile(r'delete|reset|forget|clear|remove|end game|leave|sign|undo|start over|erase|run$|stop|play|start|review$|copy', re.I)
w = Win(); w.js("(()=>{window.__errs=[];addEventListener('error',e=>window.__errs.push(e.message));addEventListener('unhandledrejection',e=>window.__errs.push(String(e.reason)));return 1})()")
def check(tag):
    r = w.js("""(()=>{const m=document.querySelector('main');const t=m.innerText;const W=innerWidth;
      const over=[...m.querySelectorAll('*')].filter(e=>{const b=e.getBoundingClientRect();return b.width>0&&b.right>W+2&&getComputedStyle(e).position!=='fixed'&&!e.closest('[style*=overflow],.scroll,.tbl,.hscroll')}).slice(0,4).map(e=>e.tagName+'.'+e.className+' '+(e.innerText||'').slice(0,30));
      return {t, over, sw:document.scrollingElement.scrollWidth>W+2}})()""")
    bad = sorted(set(BAD.findall(r['t']))); probs = []
    if bad: probs.append(f'broken text {bad}: ' + ' | '.join(re.findall(r'.{0,50}(?:' + '|'.join(map(re.escape, bad)) + r').{0,50}', r['t'])[:3]))
    if r['over'] or r['sw']: probs.append(f"overflow {r['over']} page-wide={r['sw']}")
    e = w.errors()
    if e: probs.append(f'JS errors {e}'); w.js("(()=>{window.__errs=[];return 1})()")
    for p in probs: print(f'   !! {tag}: {p[:400]}')
    return r['t']
only = sys.argv[1:] or ['lessons', 'learn', 'rules', 'ranges', 'leaks', 'trends', 'style', 'hands', 'players', 'improve', 'settings']
if 'lessons' in only:
    ids = w.js("LESSONS.map(l=>l.id)"); print('== lessons:', len(ids))
    for k, i in enumerate(ids):
        w.go('lesson', {'id': i}, wait=1.2); check(f'lesson {i}')
        n = w.js("document.querySelectorAll('.qz').length")
        for q in range(n): w.js(f"(()=>{{const z=document.querySelectorAll('.qz')[{q}];const b=z.querySelectorAll('button');b[({q}+{k})%2?0:b.length-1].click();return 1}})()", 0.15)
        time.sleep(0.6); t = check(f'lesson {i} answered')
        fin = w.js("(()=>{const f=document.querySelector('#fin');return f&&!f.hidden?f.innerText:''})()")
        if k in (0, len(ids)//2, len(ids)-1): w.shot(f'07-lesson-{i}')
        if n and not fin: print(f'   !! lesson {i}: answered all {n} questions but no finish buttons appeared')
    print('   lessons done')
for v in [x for x in only if x != 'lessons']:
    for mode in ['info', 'fast']:
        w.js(f"(async()=>{{await api('settings',{{views:{{...S.settings.views,{v if v!='rules' else 'rules'}:'{mode}'}}}});S=await api('stats');return 1}})()", 0.3)
        w.go(v, wait=2.5); t = check(f'{v} {mode}'); w.shot(f'07-{v}-{mode}')
        w.js("(()=>{document.querySelectorAll('main details').forEach(d=>d.open=true);return 1})()", 0.6); check(f'{v} {mode} details open')
        print(f'== {v} ({mode}): {len(t)} chars:', t[:260].replace('\n', ' | '))
        if mode == 'fast': continue
        labels = w.js("""(()=>[...document.querySelectorAll('main button, main .seg button, main [data-go], main .tab, main [role=tab]')].filter(b=>!b.disabled&&b.offsetParent).map((b,i)=>[i,(b.innerText||b.getAttribute('aria-label')||'').trim().split('\\n')[0].slice(0,40)]))()""") or []
        clicked = 0
        for i, lab in labels[:40]:
            if not lab or SKIP.search(lab): continue
            w.go(v, wait=1.5)
            ok = w.js(f"""(()=>{{const b=[...document.querySelectorAll('main button, main .seg button, main [data-go], main .tab, main [role=tab]')].filter(b=>!b.disabled&&b.offsetParent)[{i}];if(!b)return 0;b.click();return 1}})()""", 1.6)
            if ok: clicked += 1; check(f'{v} after "{lab}"')
        print(f'   clicked {clicked} controls on {v}')
w.js("(async()=>{await api('settings',{views:{}});return 1})()")
print('errors', w.errors())
