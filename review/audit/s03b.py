from drive import *
w=Win(); w.js("(()=>{window.__errs=[];addEventListener('error',e=>window.__errs.push(e.message));return 1})()")
api('settings',{'table':'soft','feedback':'now','wait':True,'quiz':False,'fast':False})
w.js("(async()=>{S=await api('stats');view='play';P.show(P.s=await api('play_start',{mode:'cash',table:'soft'}));return 1})()",3)
def until(cond,t=25):
    for _ in range(int(t/0.4)):
        v=w.js(cond)
        if v: return v
        time.sleep(0.4)
turn="(()=>!!document.querySelector('.acts [data-o]'))()"
def advance():
    for _ in range(40):
        if w.js(turn): return True
        w.js("(()=>{const b=document.querySelector('#ct')||[...document.querySelectorAll('.acts button')].find(b=>/^Next hand/.test(b.innerText))||document.querySelector('#nx');if(b)b.click();return 1})()",1.2)
    return False
advance()
# 1. keyboard: "U" saves the spot, then a custom amount in "Other"
w.js("(()=>{document.dispatchEvent(new KeyboardEvent('keydown',{key:'u',bubbles:true}));return 1})()",0.8); w.shot('03b-1-saved'); print('after U:', w.text('.coach',300).replace('\n',' | '))
has_amt=w.js("(()=>!!document.querySelector('#amt'))()")
if has_amt:
    w.js("(()=>{const a=document.querySelector('#amt');a.value='3';document.querySelector('#amtgo').click();return a.placeholder})()",0.6); w.shot('03b-2-toolow'); print('too-low amount placeholder:', w.js("(()=>document.querySelector('#amt')?.placeholder)()"))
    w.js("(()=>{const a=document.querySelector('#amt');a.value=String(Number(a.min)+3);document.querySelector('#amtgo').click();return 1})()",2); until("(()=>!!document.querySelector('.coach .ver'))()"); w.shot('03b-3-custom'); print('custom raise verdict:', w.text('.coach .ver',200).replace('\n',' | '))
advance()
# 2. keyboard F / C
k=w.js("(()=>[...document.querySelectorAll('.acts [data-o] kbd')].map(x=>x.innerText))()"); print('keys on buttons', k)
w.js("(()=>{document.dispatchEvent(new KeyboardEvent('keydown',{key:'c',bubbles:true}));return 1})()",2); until("(()=>!!document.querySelector('.coach .ver'))()"); print('C key ->', w.text('.coach .ver',150).replace('\n',' | '))
w.js("(()=>{document.dispatchEvent(new KeyboardEvent('keydown',{key:' ',bubbles:true}));return 1})()",1.5); print('Space continued:', not w.js("(()=>!!document.querySelector('#ct'))()"))
advance()
# 3. Earlier hands, and back
w.js("(()=>{document.querySelector('#prev').click();return 1})()",2.5); w.shot('03b-4-earlier'); print('earlier hands:', w.text('main',500).replace('\n',' | '))
w.js("(()=>{const b=[...document.querySelectorAll('button')].find(b=>/Back to/.test(b.innerText));if(b)b.click();return b?b.innerText:'no back button'})()",3); print('back ->', w.text('.top h2',100))
# 4. end-of-hand feedback
api('settings',{'feedback':'end'}); w.js("(async()=>{S=await api('stats');return 1})()",0.3)
for i in range(4):
    advance(); w.js("(()=>{const b=[...document.querySelectorAll('.acts [data-o]')];b[b.length>1?1:0].click();return 1})()",2.5)
w.shot('03b-5-endmode'); print('end mode, right panel:', w.text('.coach',500).replace('\n',' | '))
api('settings',{'feedback':'now'})
# 5. Leave table
w.js("(()=>{document.querySelector('#leave').click();return 1})()",3); w.shot('03b-6-left'); print('after leave:', w.text('main',400).replace('\n',' | '))
print('errors', w.errors())
