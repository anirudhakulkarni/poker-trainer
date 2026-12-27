"""Audit driver: the INSTALLED app on a copy of the user's data, rendered by review/look (the Mac app's WebKit).
   python3 -I drive.py start            copy data, start the installed binary on port 7797 (prints the data folder)
   python3 -I drive.py stop
Scripts import it:  from drive import *   then  w = Win(1794, 1130); w.go('today'); w.shot('01-today')"""
import json, os, subprocess, sys, time, urllib.request, shutil, tempfile
HERE = os.path.dirname(os.path.abspath(__file__)); SHOTS = HERE + '/shots'; LOOK = os.path.dirname(HERE) + '/look'
APP = os.path.expanduser('~/Applications/Poker Trainer.app/Contents/MacOS/poker-trainer'); REAL = os.path.expanduser('~/Library/Application Support/Poker Trainer')
STATE = HERE + '/.env.json'; PORT = 7797

def api(op, b={}, port=None):
    r = urllib.request.Request(f'http://127.0.0.1:{port or PORT}/api/' + op, data=json.dumps(b).encode())
    return json.load(urllib.request.urlopen(r, timeout=300))

class Win:
    """One window. w(...) runs JavaScript in the page and returns its value; shot() saves what's on screen."""
    def __init__(self, w=1794, h=1130, url=None):
        self.p = subprocess.Popen([LOOK, str(w), str(h), 'dark'], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True)
        self.open(url or f'http://127.0.0.1:{PORT}/'); time.sleep(2.5)
    def cmd(self, c, t=30):
        import select
        self.p.stdin.write(c.replace('\n', ' ') + '\n'); self.p.stdin.flush()
        r, _, _ = select.select([self.p.stdout], [], [], t)
        if not r: raise TimeoutError('the window did not answer in %ds: %s' % (t, c[:80]))
        l = self.p.stdout.readline()
        try: return json.loads(l)
        except Exception: return {'ok': False, 'value': l}
    def open(self, url): return self.cmd('open ' + url)
    def js(self, code, wait=0.0):
        v = self.cmd('js ' + code); time.sleep(wait); return v.get('value')
    def go(self, view, a=None, wait=2.5): return self.js(f"(async()=>{{await go({json.dumps(view)},{json.dumps(a or {})});return 1}})()", wait)
    def shot(self, name):
        os.makedirs(SHOTS, exist_ok=True); f = f'{SHOTS}/{name}.png'; self.cmd('shot ' + f); return f
    def text(self, sel='main', n=4000): return self.js(f"(()=>{{const e=document.querySelector({json.dumps(sel)});return e?e.innerText.slice(0,{n}):'(none)'}})()")
    def errors(self): return self.js("(()=>window.__errs||[])()")
    def close(self):
        try: self.p.kill()
        except Exception: pass

def start():
    d = tempfile.mkdtemp(prefix='poker-audit-'); r = subprocess.run(['sqlite3', '-readonly', REAL + '/trainer.db', f'.backup {d}/trainer.db'], capture_output=True, text=True)
    if r.returncode: sys.exit(r.stderr)
    shutil.copy(REAL + '/eq169.bin', d)
    env = {**os.environ, 'POKER_DATA': d, 'POKER_PORT': str(PORT), 'POKER_WIFI': '7796', 'POKER_KEY': 'audit0123456789abcdef0123'}
    env.pop('POKER_WEB', None)
    p = subprocess.Popen([APP], env=env, stdout=open(d + '/server.log', 'w'), stderr=subprocess.STDOUT, start_new_session=True)
    for _ in range(60):
        try: api('stats'); break
        except Exception: time.sleep(1)
    json.dump({'data': d, 'pid': p.pid}, open(STATE, 'w')); print('data', d, 'pid', p.pid)

def stop():
    try: s = json.load(open(STATE)); os.kill(s['pid'], 15); print('stopped', s['pid'])
    except Exception as e: print('nothing to stop', e)

if __name__ == '__main__':
    {'start': start, 'stop': stop}[sys.argv[1]]()
