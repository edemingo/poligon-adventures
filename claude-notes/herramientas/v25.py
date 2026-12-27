import sys
exec(open(sys.argv[1]+'/v20.py').read().split('P=[')[0])
extra=['--vista','2d'] if DOS else []
run2('e'+sys.argv[4],base+extra+['--enemigos','6','--atacantes','1'],[(['x'],1.0,'durante'),(['a'],.6,'durante'),(['x'],1.6,'despues')])
