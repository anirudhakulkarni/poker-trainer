import re, json
txt=open(__import__('os').path.join(__import__('os').path.dirname(__import__('os').path.abspath(__file__)),'../../..','review/books/text/modern-poker-theory-acevedo-michael.txt')).read().split('\n')
page=None; caps={}
i=0
while i<len(txt):
    l=txt[i]
    m=re.match(r'^\[\[page (\d+)\]\]',l)
    if m: page=int(m.group(1))
    m=re.match(r'^Hand Range (\d+):\s*(.*)$',l)
    if m:
        n=int(m.group(1)); cap=m.group(2).strip(); pg=page
        j=i+1; extra=[]
        while j<len(txt) and len(extra)<4:
            t=txt[j].strip()
            if t.startswith('[[page'): j+=1; continue
            if t=='' : j+=1; continue
            if ('•' in t or re.search(r'\d+(\.\d+)?%',t)) and len(t)<120 and not t.startswith('Hand Range'):
                extra.append(t); j+=1; continue
            if cap=='' and len(t)<80 and not extra:
                cap=t; j+=1; continue
            break
        full=(cap+' '+' '.join(extra)).strip()
        if n not in caps: caps[n]={'page':pg,'caption':full}
    i+=1
json.dump(caps,open('captions.json','w'),indent=0)
for n in sorted(caps):
    if n>=27: print(n,caps[n]['page'],caps[n]['caption'][:150])
