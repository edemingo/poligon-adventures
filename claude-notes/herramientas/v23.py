import sys; sys.argv=[sys.argv[0],*sys.argv[1:]]
exec(open(S0:=sys.argv[1]+'/v20.py').read().split('P=[')[0])
run2("mb",base+["--enemigos","4"],[(["a"],1.5,"durante")]); run2("mc",base+["--minimapa","no"],[(["a"],.2,"durante")])
