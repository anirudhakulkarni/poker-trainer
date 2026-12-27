from drive import *
w=Win()
for view in ['fast','info']:
    w.js(f"(async()=>{{await api('settings',{{views:{{...S.settings.views,play:'{view}'}}}});S=await api('stats');return 1}})()",0.5)
    w.js("(async()=>{P.s=null;lobby();return 1})()",2.5); w.shot(f'02-lobby-{view}'); print(f'== lobby {view}:', w.text('main',1400).replace('\n',' | '))
# an Easy table is open, but the setting says Typical: Play from the menu should open Typical
api('settings',{'table':'soft'}); s=api('play_start',{'mode':'cash','table':'soft'}); print('opened', s['table'])
api('settings',{'table':'mixed'}); w.js("(async()=>{S=await api('stats');return 1})()",0.5)
w.go('play',wait=4); now=api('play_now'); print('after Play from the menu, table is', now.get('table'), '| heading:', w.text('.top h2',200))
w.shot('02-play-opened')
# Today's Play card should name the table that will open
w.go('today'); print('today card:', w.text('.act1',200).replace('\n',' | '))
print('errors', w.errors())
