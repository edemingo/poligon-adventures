import sys
exec(open(sys.argv[1]+'/v20.py').read().split('P=[')[0])
extra=['--vista','2d'] if DOS else []
run2('n'+sys.argv[4],base+extra+['--enemigos','6','--atacantes','0'],[(['a'],4,'despues'),(['z'],3.0,'durante'),(['a'],1.5,'despues')])
