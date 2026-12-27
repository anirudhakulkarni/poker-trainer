# first run: a brand-new data folder
import subprocess,tempfile,shutil,os,time,json,urllib.request
from drive import Win, APP, REAL
d=tempfile.mkdtemp(prefix='poker-fresh-'); shutil.copy(REAL+'/eq169.bin',d)
env={**os.environ,'POKER_DATA':d,'POKER_PORT':'7794'}; env.pop('POKER_WEB',None)
p=subprocess.Popen([APP],env=env,stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
time.sleep(3)
w=Win(url='http://127.0.0.1:7794/')
for v in ['today','play','drills','learn','leaks','trends','style','hands','players','improve']:
    w.go(v,wait=2); w.shot('01b-fresh-'+v); t=w.text('main',600).replace('\n',' | '); print(f'== {v}: {t[:420]}')
p.kill()
