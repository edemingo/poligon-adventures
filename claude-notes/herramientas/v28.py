import sys
exec(open(sys.argv[1]+'/v20.py').read().split('P=[')[0])
extra=['--vista','2d'] if DOS else []
run2('q'+sys.argv[4],base+extra+['--enemigos','3','--atacantes','2','--cofres','2','--objetos','12','--vision','0'],[(['a'],4,'durante'),(['Right','Down'],.28,'durante'),(['Down'],.3,'durante'),(['Left'],.35,'durante')])
