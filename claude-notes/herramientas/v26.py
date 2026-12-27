import sys
exec(open(sys.argv[1]+'/v20.py').read().split('P=[')[0])
extra=['--vista','2d'] if DOS else []
R=lambda *k:(list(k),.75,'despues')
vuelta=[(['a'],.3,'durante'),(['Down'],.5,'x'),(['Left'],.6,'despues'),(['Up'],.75,'x'),(['Right'],.2,'x'),(['Down'],.35,'x'),(['Right'],.4,'despues'),(['Up'],.6,'x'),(['Right'],.5,'x'),(['Down'],.75,'x'),(['a'],1.6,'durante')]
run2('c'+sys.argv[4],base+extra+['--enemigos','2','--atacantes','0','--cofres','4','--vision','0'],vuelta)
