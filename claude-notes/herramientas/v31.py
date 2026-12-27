import sys
sys.argv=[sys.argv[0],sys.argv[1],sys.argv[2],'x','3d']
exec(open(sys.argv[1]+'/v20.py').read().split('P=[')[0].replace("t==b'Cuadrado'","t==b'Laberinto'"))
p=subprocess.Popen([exe,'abierto1.txt'],env=env)
try:
    time.sleep(3); assert p.poll() is None
    subprocess.run(['import','-window',hex(find(root)),S+'/ed0.png'],timeout=15)
finally: p.terminate(); p.wait()
