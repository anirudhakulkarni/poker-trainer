from drive import *
api('settings',{'feedback':'now','wait':False,'quiz':False})
w=Win(); w.js("(()=>{window.__errs=[];addEventListener('error',e=>window.__errs.push(e.message));addEventListener('unhandledrejection',e=>window.__errs.push(String(e.reason)));return 1})()")
w.js("(async()=>{S=await api('stats');view='play';P.show(P.s=await api('play_start',{mode:'tourney',table:'mixed'}));return 1})()",3)
idle=0
MODE=sys.argv[1] if len(sys.argv)>1 else 'shove'
for i in range(int(sys.argv[2]) if len(sys.argv)>2 else 300):
    s=w.js("""(()=>({acts:[...document.querySelectorAll('.acts [data-o]')].map(b=>b.innerText.split('\\n')[0]), btns:[...document.querySelectorAll('.acts button')].map(b=>b.innerText.split('\\n')[0]), ag:!!document.querySelector('#ag'), head:(document.querySelector('.top h2')||document.querySelector('h1')||{}).innerText||'', busy, st:(document.querySelector('.work')||{}).dataset?.st}))()""")
    if s['ag']: w.shot(f'05c-finish-{MODE}'); print('FINISH:', w.text('main',500).replace('\n',' | ')); break
    if s['acts']:
        idle=0; pick=(next((x for x in s['acts'] if x.startswith(('Check','Fold'))), s['acts'][0]) if MODE=='fold' else next((x for x in s['acts'] if x.startswith('All-in')), s['acts'][-1])); w.js(f"(()=>{{[...document.querySelectorAll('.acts [data-o]')].find(b=>b.innerText.split('\\n')[0]=={json.dumps(pick)}).click();return 1}})()",1.5); continue
    b=next((x for x in s['btns'] if x.startswith(('Next hand','Continue','Next','See result'))),None)
    if b: idle=0; w.js(f"(()=>{{[...document.querySelectorAll('.acts button')].find(x=>x.innerText.split('\\n')[0]=={json.dumps(b)}).click();return 1}})()",1.2); continue
    idle+=1
    if idle==12:
        w.shot('05c-stuck'); print('STUCK for 6s:', json.dumps(s)); print('server:', {k:v for k,v in api('play_now').items() if k in ('hand','left','finished','seq')}); print('page errors', w.errors())
        print('screen:', w.text('main',700).replace('\n',' | ')); break
    time.sleep(0.5)
print('steps', i)
