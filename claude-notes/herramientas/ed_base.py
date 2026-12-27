import re
def ed(f,cambios):
    t=open(f).read()
    for a,b,*n in cambios:
        n=n[0] if n else 1
        assert t.count(a)==n,(f,t.count(a),a)
        t=t.replace(a,b)
    open(f,'w').write(t)
