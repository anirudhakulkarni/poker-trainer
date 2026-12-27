from drive import *
api('settings',{'feedback':'now','wait':False,'quiz':False})
w=Win(); w.js("(async()=>{S=await api('stats');view='play';P.show(P.s=await api('play_start',{mode:'tourney',table:'mixed'}));return 1})()",3)
log=[]
for i in range(400):
    try:
        s=w.js("""(()=>({acts:[...document.querySelectorAll('.acts [data-o]')].map(b=>b.innerText.split('\\n')[0]), nx:[...document.querySelectorAll('.acts button')].map(b=>b.innerText.split('\\n')[0]), ag:!!document.querySelector('#ag'), head:(document.querySelector('.top h2')||document.querySelector('h1')||{}).innerText||''}))()""")
    except TimeoutError as e: print('HUNG at step', i, log[-3:]); w.shot('05b-hung'); break
    log.append(s['head'])
    if s['ag']: w.shot('05b-finish'); print('FINISH:', w.text('main',600).replace('\n',' | ')); break
    if s['acts']:
        pick=next((x for x in s['acts'] if x.startswith('All-in')), s['acts'][-1]); w.js(f"(()=>{{[...document.querySelectorAll('.acts [data-o]')].find(b=>b.innerText.split('\\n')[0]=={json.dumps(pick)}).click();return 1}})()",1.5); continue
    b=next((x for x in s['nx'] if x.startswith(('Next hand','Continue','Next'))),None)
    if b: w.js(f"(()=>{{[...document.querySelectorAll('.acts button')].find(x=>x.innerText.split('\\n')[0]=={json.dumps(b)}).click();return 1}})()",1.2); continue
    time.sleep(0.5)
print('steps', i, 'last heads', log[-4:])
