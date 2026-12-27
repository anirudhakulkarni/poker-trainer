from drive import *
w=Win()
w.js("(async()=>{await api('settings',{views:{...S.settings.views,play:'info'}});S=await api('stats');return 1})()",0.5)
api('play_start',{'mode':'tourney','table':'mixed'})  # replace the cash table so the lobby shows
w.js("(async()=>{view='play';P.s=null;await lobby();return 1})()",3); w.shot('02-lobby-info2'); print(w.text('main',1500).replace('\n',' | '))
