import sys
exec(open(sys.argv[1]+'/v20.py').read().split('P=[')[0])
open(S+'/pasillo.txt','w').write('1-7,1-2 1-7,4-5 1,3 7,3\n')
base=['--plantilla',S+'/pasillo.txt','--horizontales','7','--verticales','5','--tamano-hueco','2.6','--enemigos','0','--cofres','3','--vision','0','--altura-muros','0.6']
extra=['--vista','2d'] if DOS else []
run2('p'+sys.argv[4],base+extra,[(['a'],.3,'durante'),(['Right'],.1,'x'),(['Up'],.4,'x'),(['Right'],.6,'durante'),(['Left'],.8,'durante')])
