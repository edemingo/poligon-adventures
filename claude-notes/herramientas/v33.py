import sys
exec(open(sys.argv[1]+'/v20.py').read().split('P=[')[0])
run2('y',['--plantilla',S+'/largo.txt','--tamano-hueco','1.6','--altura-muros','0.6','--enemigos','0','--hechiceros','0','--cofres','0','--vision','0'],[(['Right'],.03,'x'),(['x'],.9,'durante'),([],.02,'durante'),([],.02,'durante')])
