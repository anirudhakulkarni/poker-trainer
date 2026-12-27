from drive import *
w=Win()
# the app's own error trap, so script errors on any page are caught
w.js("(()=>{window.__errs=[];addEventListener('error',e=>window.__errs.push(e.message));addEventListener('unhandledrejection',e=>window.__errs.push(String(e.reason)));return 1})()")
for view in ['info','fast']:
    w.js(f"(async()=>{{await api('settings',{{views:{{...S.settings.views,today:'{view}'}}}});S=await api('stats');return 1}})()",0.5)
    w.go('today'); w.shot(f'01-today-{view}'); print(f'===== TODAY {view}'); print(w.text('main',2500))
print('errors', w.errors())
