import sys
exec(open(sys.argv[1]+'/v20.py').read().split('P=[')[0])
v=sys.argv[4]; assert not find(root)
p=subprocess.Popen([exe,'--plantilla',"abierto1.txt, laberinto.txt",'--vista',v],env=env)
ida=[(['Right'],.5,0),(['Left'],.8,1)]
try:
    time.sleep(2.5)
    for i,(ks,seg,foto) in enumerate([([],.5,1)]):
        w=find(root); assert w and p.poll() is None
        for k in ks: ev(w,k.encode(),1)
        time.sleep(seg)
        if foto: subprocess.run(['import','-window',hex(find(root)),f'{S}/r{v}{i}.png'],timeout=15)
        w2=find(root)
        for k in (ks if w2 else []): ev(w2,k.encode(),0)
        time.sleep(.1)
finally: p.terminate(); p.wait()
