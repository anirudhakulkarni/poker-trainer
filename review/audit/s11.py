"""Step 11: a real home game on the test copy. Host page on the Mac, the table screen, and two phones (390x844) on the
wifi port, the way friends reach it. Play hands through the phones' own buttons, peek, reconnect, bad link, guest limits,
end the game, then read it back in Past games."""
from drive import *
import random, re, urllib.error
random.seed(5)
BAD = re.compile(r'\$\{|undefined|NaN|\bnull\b|\[object|\{\{|\}\}|Infinity')
WIFI = 'http://127.0.0.1:7796'
def bad(w, tag):
    t = w.js("document.body.innerText") or ''; b = sorted(set(BAD.findall(t)))
    over = w.js("document.scrollingElement.scrollWidth>innerWidth+2")
    e = w.js("(()=>window.__errs||[])()")
    for p in ([f'broken text {b}'] if b else []) + (['page wider than the screen'] if over else []) + ([f'JS errors {e}'] if e else []): print(f'   !! {tag}: {p}')
    return t
ERR = "(()=>{window.__errs=[];addEventListener('error',e=>window.__errs.push(e.message));addEventListener('unhandledrejection',e=>window.__errs.push(String(e.reason)));return 1})()"
host = Win(url='http://127.0.0.1:7797/home'); host.js(ERR)
host.js("(()=>{document.querySelector('#n0').value='Ana';document.querySelector('#n1').value='Ben';document.querySelector('#n2').value='';document.querySelector('#chips').value='200';document.querySelector('#go').click();return 1})()", 2.5)
host.shot('11-host-links'); print('== host after Start:', bad(host, 'host')[:500].replace('\n', ' | '))
host.js("(()=>{const b=document.querySelector('#addb');if(b)b.click();return !!b})()", 2.5)
L = api('home/links'); print('seats:', [(s['name'], s['bot']) for s in L['seats']], 'screen', L['screen'])
key = {s['name']: s['url'].split('p=')[1] for s in L['seats'] if s['url']}
screen = Win(url=WIFI + L['screen']); screen.js(ERR)
ph = {n: Win(390, 844, url=f'{WIFI}/home?p={key[n]}') for n in ('Ana', 'Ben')}
for n, w in ph.items(): w.js(ERR)
time.sleep(2); ph['Ana'].shot('11-phone-before-deal'); screen.shot('11-screen-before-deal')
print('== Ana before deal:', bad(ph['Ana'], 'Ana')[:300].replace('\n', ' | '))
STATE = "(()=>({btn:['fold','call','raise','deal'].filter(i=>{const b=document.querySelector('#'+i);return b&&b.offsetParent&&!b.disabled}), txt:document.body.innerText.slice(0,200)}))()"
hands = 0; shots = set(); t0 = time.time(); reconnected = False
while hands < 12 and time.time() - t0 < 900:
    moved = False
    for n, w in ph.items():
        s = w.js(STATE)
        if not s: continue
        if 'deal' in s['btn']:
            if hands and 'showdown' not in shots:
                for m, x in ph.items(): x.shot(f'11-phone-{m}-end-{hands}')
                screen.shot(f'11-screen-end-{hands}'); t = bad(screen, 'screen end')
                if re.search(r'wins', t): shots.add('showdown') if len(re.findall(r'[AKQJT2-9][♠♥♦♣]', t)) >= 9 else None
            w.js("document.querySelector('#deal').click()", 1.5); hands += 1; moved = True; break
        b = s['btn']
        if b and b != ['deal']:
            if 'turn' not in shots:
                w.js("(()=>{const h=document.querySelector('#hold');if(h)h.dispatchEvent(new PointerEvent('pointerdown',{bubbles:true}));return 1})()", 0.5)
                w.shot(f'11-phone-{n}-turn-peek'); w.js("(()=>{window.dispatchEvent(new PointerEvent('pointerup',{bubbles:true}));return 1})()"); shots.add('turn')
            r = random.random(); pick = 'raise' if r < .25 and 'raise' in b else 'fold' if r < .35 and 'fold' in b else 'call' if 'call' in b else b[0]
            if pick == 'raise' and random.random() < .5: w.js("(()=>{const u=document.querySelector('#up');if(u){u.click();u.click()}return 1})()", 0.3)
            w.js(f"document.querySelector('#{pick}').click()", 1.2); moved = True
            if hands == 4 and not reconnected and n == 'Ben':
                w.close(); time.sleep(3); ph['Ben'] = Win(390, 844, url=f'{WIFI}/home?p={key["Ben"]}'); ph['Ben'].js(ERR); time.sleep(1.5)
                ph['Ben'].shot('11-phone-Ben-reopened'); print('== Ben reopened his link mid-game:', bad(ph['Ben'], 'Ben reopened')[:200].replace('\n', ' | ')); reconnected = True
            break
    if not moved: time.sleep(1.0)
print('hands dealt', hands, 'in', int(time.time() - t0), 's')
for n, w in ph.items(): print(f'== {n} now:', bad(w, n)[:300].replace('\n', ' | '))
w = Win(390, 844, url=f'{WIFI}/home?p=wrongkey123'); time.sleep(1.5); w.shot('11-phone-badlink'); print('== bad link:', w.js("document.body.innerText.slice(0,200)"))
for path in ['/', '/api/stats', '/api/home/links', '/api/home/report']:
    try: r = urllib.request.urlopen(urllib.request.Request(WIFI + path, data=b'{}' if 'api' in path else None), timeout=10); print('   guest', path, r.status, r.read(120))
    except urllib.error.HTTPError as e: print('   guest', path, e.code)
host.js("location.reload()", 2.5); host.shot('11-host-during'); print('== host during game:', bad(host, 'host during')[:600].replace('\n', ' | '))
host.js("(()=>{const b=document.querySelector('#rep');if(b)b.click();return !!b})()", 3); host.shot('11-host-report'); print('== report:', bad(host, 'report')[:900].replace('\n', ' | '))
time.sleep(8)   # let the background reviews finish
api('home/end'); host.js("location.reload()", 3); host.shot('11-host-after-end'); print('== host after end:', bad(host, 'host end')[:700].replace('\n', ' | '))
sid = host.js("(()=>{const a=document.querySelector('#past a, #past [data-id], #past button');return a?(a.href||a.dataset.id||a.innerText):''})()"); print('past entry:', sid)
ss = api('home/sessions'); print('sessions:', len(ss), ss[0] if ss else '')
if ss:
    host.open(f"http://127.0.0.1:7797/home?session={ss[0]['id']}"); time.sleep(3); host.shot('11-session'); print('== session page:', bad(host, 'session')[:1500].replace('\n', ' | '))
    host.js("(()=>{document.querySelectorAll('details').forEach(d=>d.open=true);return 1})()", 1); host.shot('11-session-open'); bad(host, 'session open')
print('screen errors', screen.js("(()=>window.__errs||[])()"))
