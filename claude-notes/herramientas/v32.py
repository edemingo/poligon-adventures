import sys
exec(open(sys.argv[1]+'/v20.py').read().split('P=[')[0])
extra=['--vista','2d'] if DOS else ['--altura-muros','1']
run2('w'+sys.argv[4],base+extra+['--enemigos','1','--hechiceros','2','--cofres','2','--objetos','3','--vision','0'],[([],.35,'durante') for _ in range(9)])
