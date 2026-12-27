import sys,os,subprocess,time
S,exe=sys.argv[1:3]
DOS=sys.argv[4]=='2d'
def vale(t): return bool(t) and (t.startswith(b'Cuadrado - ') if DOS else t==b'Cuadrado')
exec(open(S+'/keys.py').read().split('w=find(root)')[0].replace('n.value==b"Cuadrado"','vale(n.value)'))
X.XStringToKeysym.restype=c_ulong
env={k:v for k,v in os.environ.items() if k!='WAYLAND_DISPLAY'}
def ev(w,name,down):
    k=X.XKeysymToKeycode(d,c_ulong(X.XStringToKeysym(name))); t,m=((2,1) if down else (3,2))
    e=E(); e.k=K(t,0,1,d,w,root,0,int(time.monotonic()*1000)&0xffffffff,1,1,1,1,0,k,1)
    X.XSendEvent(d,W(w),1,c_long(m),byref(e)); X.XFlush(d)


def tap(w,k): ev(w,k,1); time.sleep(.04); ev(w,k,0)

import threading
H=CFUNCTYPE(c_int,c_void_p,c_void_p)(lambda a,b:0); X.XSetErrorHandler(H)
def run(pre,args):
    assert not find(root),'ya hay un juego abierto'
    p=subprocess.Popen([exe]+args,env=env)
    try:
        w=None
        for _ in range(30):
            time.sleep(.2); assert p.poll() is None,'cerrado'
            w=find(root)
            if w: break
        assert w
        def cap(n):
            assert p.poll() is None,('cerrado',pre,n,p.poll())
            subprocess.run(['import','-window',hex(w),f'{S}/{pre}{n}.png'],timeout=15)
        time.sleep(1.2); cap(0)
        time.sleep(1.8); tap(w,b'x'); time.sleep(1.15); cap(1); time.sleep(.9); cap(2)
        time.sleep(17); cap(3)
        tap(w,b'1'); time.sleep(.5); cap(4)
        time.sleep(22); cap(5)
        tap(w,b'2')
        try: print(pre,'cerrado con el 2, codigo',p.wait(3))
        except subprocess.TimeoutExpired: print(pre,'NO se cierra con el 2')
    finally:
        if p.poll() is None: p.terminate(); p.wait()

def run(pre,args,teclas):
    assert not find(root),'ya hay un juego abierto'
    p=subprocess.Popen([exe]+args,env=env)
    try:
        w=None
        for _ in range(30):
            time.sleep(.2); assert p.poll() is None,'cerrado'
            w=find(root)
            if w: break
        assert w; time.sleep(1.2)
        for i,k in enumerate([None]+teclas):
            if k:
                for t in k.split(): tap(w,t.encode()); time.sleep(.25)
                time.sleep(.5)
            assert p.poll() is None
            subprocess.run(['import','-window',hex(w),f'{S}/{pre}{i}.png'],timeout=15)
    finally: p.terminate(); p.wait()
def run2(pre,args,pasos):
    assert not find(root),'ya hay un juego abierto'
    p=subprocess.Popen([exe]+args,env=env)
    try:
        w=None
        for _ in range(30):
            time.sleep(.2); assert p.poll() is None,'cerrado'
            w=find(root)
            if w: break
        assert w; time.sleep(1.2)
        for i,(ks,seg,luego) in enumerate(pasos):
            for k in ks: ev(w,k.encode(),1)
            time.sleep(seg)
            if luego=='durante': subprocess.run(['import','-window',hex(w),f'{S}/{pre}{i}.png'],timeout=15)
            for k in ks: ev(w,k.encode(),0)
            time.sleep(.6 if luego=='despues' else .1)
            if luego=='despues': subprocess.run(['import','-window',hex(w),f'{S}/{pre}{i}.png'],timeout=15)
            assert p.poll() is None
    finally: p.terminate(); p.wait()
printf=0
open(S+'/sala.txt','w').write('1-9,1 1-9,9 1,2-8 9,2-8 4,3-4\n')
base=['--plantilla',S+'/sala.txt','--horizontales','9','--verticales','9','--tamano-hueco','2.6','--altura-muros','2']
P=[(['Right'],.02,'despues'),(['Right','Up'],.9,'durante'),(['Left','Down'],.1,'despues'),(['x'],1.05,'durante')]
if DOS:
    base[5]='1.5' if 0 else base[5]; run2('h2',base+['--vista','2d','--enemigos','4','--divisiones','5'],P)
else:
    run2('h1',base+['--enemigos','4','--divisiones','1'],P); run2('h4',base+['--enemigos','4','--divisiones','4','--personaje','cubo'],P)
