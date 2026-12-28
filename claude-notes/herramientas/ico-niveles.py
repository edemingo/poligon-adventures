import random,sys
TR={'>':'v','v':'>','<':'^','^':'<'}; FX={'>':'<','<':'>'}; FY={'^':'v','v':'^'}
def gira(piezas,w,rng):
    tr,fx,fy=[rng.random()<.5 for _ in range(3)]; out=[]
    for k,a,b,c,d in piezas:           # tipo, columnas a-b, filas c-d
        if tr: k,a,b,c,d=TR.get(k,k),c,d,a,b
        if fx: k,a,b=FX.get(k,k),w+1-b,w+1-a
        if fy: k,c,d=FY.get(k,k),w+1-d,w+1-c
        out.append((k,a,b,c,d))
    return out
def esquina(w): # bloque en una esquina, con una rampa por cada lado libre
    return [('b',7,w,7,w),('>',2,6,9,10),('v',9,10,2,6)]
def doble(w):   # bloque de lado a lado con dos rampas iguales
    return [('b',1,w,7,w),('v',2,3,2,6),('v',w-2,w-1,2,6)]
def centro(w):  # bloque en medio, con una rampa a cada lado, y pilares
    m=(w+1)//2
    p=[('b',7,w-6,5,w-4),('>',2,6,m,m+1),('<',w-5,w-1,m,m+1)]
    if w>=17: p+=[('#',a,a+1,c,c+1) for a in (3,w-3) for c in (3,w-3)]
    return p
class Mapa:
    def __init__(s,n): s.n=n; s.muro=set(); s.piezas=[]
    def pon(s,ps,x,y):
        for k,a,b,c,d in ps:
            if k=='#': s.muro|={(x+i,y+j) for i in range(a,b+1) for j in range(c,d+1)}
            else: s.piezas.append((k,x+a,x+b,y+c,y+d))
    def texto(s,titulo,enem,jefe=False):
        n=s.n; t=f"# {titulo}\nhorizontales = {n}\nverticales = {n}\n\n"
        t+="# En este nivel solo está el gran icosaedro estrellado\njefe = 1\n" if jefe else "# Enemigos de este nivel\n"
        for q,v in zip(("tetraedros","hexaedros","octaedros","dodecaedros","estrellados","ortoedros"),enem): t+=f"{q} = {v}\n"
        t+=f"\n# El icosaedro empieza en {n//2+1},{n//2+1}, que tiene que quedar libre.\n\n# Bloques, cada uno con sus dos rampas\n"
        r=lambda a,b: str(a) if a==b else f"{a}-{b}"
        i=0; fila=[]
        for k,a,b,c,d in s.piezas:
            if k=='b' and fila: t+=' '.join(fila)+'\n'; fila=[]
            fila.append(f"{k}{r(a,b)},{r(c,d)}")
        t+=' '.join(fila)+'\n\n# Muros\n'
        # tramos: los más largos primero
        q=set(s.muro); out=[]
        while q:
            mejor=None
            for (x,y) in sorted(q):
                for dx,dy in((1,0),(0,1)):
                    if (x-dx,y-dy) in q: continue
                    l=1
                    while (x+dx*l,y+dy*l) in q: l+=1
                    if mejor is None or l>mejor[0]: mejor=(l,x,y,dx,dy)
            l,x,y,dx,dy=mejor
            q-={(x+dx*i,y+dy*i) for i in range(l)}
            out.append((y,x,f"{r(x,x+dx*(l-1))},{r(y,y+dy*(l-1))}"))
        linea=''
        for _,_,p in sorted(out):
            if len(linea)+len(p)>90: t+=linea.strip()+'\n'; linea=''
            linea+=p+' '
        return t+linea.strip()+'\n'
def laberinto(n,s,salas,extra,seed):
    """n x n celdas de s-1 huecos con muros de 1; salas: lista de (celdas por lado, plantilla)."""
    rng=random.Random(seed); m=Mapa(s*n-1); mid=n//2; ocup={}; zonas=[]
    for lado,plantilla in salas:
        for _ in range(5000):
            x,y=rng.randrange(0,n-lado+1),rng.randrange(0,n-lado+1)
            mia={(x+i,y+j) for i in range(lado) for j in range(lado)}
            cerca={(a+i,b+j) for a,b in mia for i in(-1,0,1) for j in(-1,0,1)}
            if (mid,mid) in cerca or cerca&ocup.keys(): continue
            break
        else: sys.exit(f"no cabe una sala, semilla {seed}")
        w=lado*s-1; ps=gira(plantilla(w),w,rng); ident=len(zonas)
        for c in mia: ocup[c]=ident
        zonas.append((mia,w,ps,x,y)); m.pon(ps,x*s,y*s)
    celdas=[(i,j) for i in range(n) for j in range(n)]
    abierto=set()
    def lados(c): return [(c[0]+i,c[1]+j) for i,j in((1,0),(-1,0),(0,1),(0,-1)) if 0<=c[0]+i<n and 0<=c[1]+j<n]
    par=lambda a,b: (min(a,b),max(a,b))
    # árbol por los pasillos
    vistos={(mid,mid)}; pila=[(mid,mid)]
    while pila:
        c=pila[-1]; ops=[d for d in lados(c) if d not in vistos and d not in ocup]
        if not ops: pila.pop(); continue
        d=rng.choice(ops); vistos.add(d); abierto.add(par(c,d)); pila.append(d)
    libres=[c for c in celdas if c not in ocup]; assert len(vistos)==len(libres)
    # sin callejones, y con atajos
    for c in rng.sample(libres,len(libres)):
        ops=[d for d in lados(c) if d not in ocup and par(c,d) not in abierto]
        hay=sum(par(c,d) in abierto for d in lados(c))
        if ops and (hay<2 or rng.random()<extra): abierto.add(par(c,rng.choice(ops)))
    for mia,w,ps,x,y in zonas:
        puertas=[]
        lleno={(x*s+i,y*s+j) for k,a,b,c,d in ps for i in range(a,b+1) for j in range(c,d+1)}
        for c in mia:
            for d in lados(c):
                if d in mia: abierto.add(par(c,d)); continue
                dx,dy=d[0]-c[0],d[1]-c[1]
                if dx: franja={((c[0]+1)*s-1 if dx>0 else c[0]*s+1, c[1]*s+j) for j in range(1,s)}
                else: franja={(c[0]*s+i,(c[1]+1)*s-1 if dy>0 else c[1]*s+1) for i in range(1,s)}
                if not franja&lleno: puertas.append(par(c,d))
        rng.shuffle(puertas); k=max(3,len(puertas)*2//5); assert len(puertas)>=2
        abierto|=set(puertas[:k])
    for i in range(n):
        for j in range(n):
            for a,b in((1,0),(0,1)):
                d=(i+a,j+b)
                if d[0]<n and d[1]<n and par((i,j),d) not in abierto:
                    for t in range(1,s): m.muro.add(((i+1)*s,j*s+t) if a else (i*s+t,(j+1)*s))
    for i in range(1,n):
        for j in range(1,n):
            x,y=i*s,j*s
            if {(x+1,y),(x-1,y),(x,y+1),(x,y-1)}&m.muro: m.muro.add((x,y))
    return m
def ciudad(n,seed,vacias):
    """n x n manzanas de 11 huecos separadas por calles de 1, sin muros entre ellas."""
    rng=random.Random(seed); s=12; m=Mapa(s*n-1); mid=n//2
    pil=lambda w:[('#',a,a+1,c,c+1) for a in(2,6,9) for c in(2,6,9)]
    ele=lambda w:[('#',2,8,2,2),('#',2,2,3,8),('#',5,10,5,5),('#',10,10,6,10),('#',5,5,8,10)]
    cruz=lambda w:[('#',2,4,6,6),('#',8,10,6,6),('#',6,6,2,4),('#',6,6,8,10)]
    patio=lambda w:[('#',2,4,2,2),('#',8,10,2,2),('#',2,4,10,10),('#',8,10,10,10),('#',2,2,3,4),('#',10,10,3,4),('#',2,2,8,9),('#',10,10,8,9)]
    resto=[(i,j) for i in range(n) for j in range(n) if (i,j)!=(mid,mid)]
    rng.shuffle(resto); m.pon(patio(11),mid*s,mid*s)
    for q,(i,j) in enumerate(resto):
        if q<vacias: f=rng.choice([pil,ele,ele,cruz,patio])
        else: f=rng.choice([esquina,esquina,doble])
        m.pon(gira(f(11),11,rng),i*s,j*s)
    return m
# Uso, desde la carpeta icosaedro/: python3 ico-niveles.py default|theHunt [-v]. Sobrescribe los mapas de esa serie.
serie=sys.argv[1] if len(sys.argv)>1 else "default"
SERIES={
"theHunt":lambda:[
 (1,"Azoteas",ciudad(5,101,7),(8,6,7,6,1)),
 (2,"La batida",laberinto(11,6,[(3,centro),(3,centro),(3,centro),(2,esquina),(2,doble)],.12,102),(8,6,7,7,2)),
 (3,"La madriguera",laberinto(19,4,[(5,centro),(5,centro),(3,esquina),(3,esquina),(3,doble)],.06,103),(8,5,8,8,3)),
 (4,"Coto de caza",ciudad(7,104,24),(9,5,8,9,4)),
 (5,"Las atalayas",laberinto(13,6,[(3,centro),(3,centro),(3,centro),(3,centro),(3,centro),(2,esquina)],.12,105),(9,4,9,11,5)),
 (6,"La presa, con el jefe final",laberinto(21,4,[(5,centro),(5,centro),(5,centro),(5,centro),(3,esquina),(3,doble)],.08,106),(0,0,0,0)),
],
"default":lambda:[
 (2,"Pasillos",laberinto(13,4,[(3,esquina),(3,esquina),(3,doble),(3,esquina)],.10,2),(7,7,6,3)),
 (3,"Ciudad",ciudad(5,3,14),(7,8,6,4)),
 (4,"Avenidas",laberinto(9,6,[(3,centro),(2,esquina),(2,doble)],.10,4),(8,8,6,4)),
 (5,"Pasillos con plazas",laberinto(15,4,[(5,centro),(5,centro),(3,esquina),(3,doble)],.10,5),(8,9,7,4)),
 (6,"Ciudad alta",ciudad(5,6,9),(9,8,7,6)),
 (7,"Grandes avenidas",laberinto(11,6,[(3,centro),(3,centro),(2,esquina),(2,esquina),(2,doble)],.12,7),(9,7,8,7)),
 (8,"Laberinto profundo",laberinto(17,4,[(5,centro),(3,esquina),(3,esquina),(3,doble),(3,doble)],.06,8),(9,7,9,8,1)),
 (9,"Metrópolis",ciudad(7,9,26),(10,6,9,10,2)),
 (10,"Fortalezas",laberinto(13,6,[(3,centro),(3,centro),(3,centro),(3,centro),(2,esquina),(2,esquina)],.12,10),(10,6,10,12,3)),
 (11,"El gran laberinto, con el jefe final",laberinto(21,4,[(5,centro),(5,centro),(5,centro),(3,esquina),(3,esquina),(3,doble),(3,doble)],.08,11),(0,0,0,0)),
]}
N=SERIES[serie]()
for k,t,m,e in N:
    open(f"levels/{serie}/mapa{k}.txt","w").write(m.texto(f"Nivel {k}: {t}. Se lee como {"mapa1.txt" if serie=="default" else "levels/default/mapa1.txt"}.",e,k==N[-1][0]))
    print(k,t,m.n,sum(e),sum(p[0]=='b' for p in m.piezas))
    if '-v' in sys.argv:
        g=[['.']*(m.n+1) for _ in range(m.n+1)]
        for x,y in m.muro: g[y][x]='#'
        for q,a,b,c,d in m.piezas:
            for y in range(c,d+1):
                for x in range(a,b+1): g[y][x]=q if q!='b' else 'B'
        g[m.n//2+1][m.n//2+1]='@'
        print('\n'.join(''.join(f[1:]) for f in g[1:]))
