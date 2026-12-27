import sys; sys.argv=[sys.argv[0],*sys.argv[1:]]
exec(open(S0:=sys.argv[1]+'/v20.py').read().split('P=[')[0])
run2("hb",base+["--enemigos","6","--atacantes","0"],[(["a"],6,"durante")]); run2("hc",base+["--enemigos","6","--atacantes","6"],[(["a"],6,"durante")])
