# Deja una sola rampa de 3 huecos de ancho en cada bloque de los mapas. Se ejecuta desde icosaedro/, y
# después de ico-niveles.py si se vuelven a generar: python3 ico-rampas.py. Sobrescribe los mapas.
import glob,re,sys
ANCHO=3
def tramo(t):
    a,_,b=t.partition('-'); a=int(a.split('.')[0]); return a,int((b or str(a)).split('.')[0])
def pieza(p):
    m=re.fullmatch(r'([bo<>^v]?)([\d.\-]+),([\d.\-]+)',p); return (m[1],*tramo(m[2]),*tramo(m[3]))
def celdas(q): return {(x,y) for x in range(q[1],q[2]+1) for y in range(q[3],q[4]+1)}
r=lambda a,b: str(a) if a==b else f"{a}-{b}"
escribe=lambda q: f"{q[0]}{r(q[1],q[2])},{r(q[3],q[4])}"
def fin(q): # el hueco del bloque en el que acaba
    k,a,b,c,d=q; mx,my=(a+b)//2,(c+d)//2
    return {'>':(b+1,my),'<':(a-1,my),'v':(mx,d+1),'^':(mx,c-1)}[k]
for f in sorted(glob.glob('levels/*/mapa*.txt')):
    lineas=open(f).read().split('\n'); n=60; todo=[]
    for i,l in enumerate(lineas):
        if m:=re.match(r'horizontales *= *(\d+)',l): n=int(m[1])
        if l.lstrip().startswith('#') or '=' in l: continue
        todo+=[(i,p,pieza(p)) for p in l.split()]
    bloques=[q for _,_,q in todo if q[0]=='b']; rampas=[(i,p,q) for i,p,q in todo if q[0] in '<>^v' and q[0]]
    ocupado={}
    for _,p,q in todo:
        if q[0]=='o': continue   # los obstáculos se recortan
        for c in celdas(q): ocupado.setdefault(c,set()).add(p)
    centro=(n//2+1,)*2; cambia={}
    for b in bloques:
        suyas=[x for x in rampas if fin(x[2]) in celdas(b)]
        if len(suyas)==1 and min(suyas[0][2][2]-suyas[0][2][1],suyas[0][2][4]-suyas[0][2][3])==ANCHO-1: continue
        nombres={p for _,p,_ in suyas}; mejor=None
        for orden,(_,p,q) in enumerate(suyas):
            e=3 if q[0] in '<>' else 1       # lo que se ensancha: filas o columnas
            for d in range(-(ANCHO-2),1):
                w=list(q); w[e]+=d; w[e+1]=w[e]+ANCHO-1; w=tuple(w)
                if not(b[e]<=w[e] and w[e+1]<=b[e+1]) or min(w[1:])<1 or max(w[1:])>n: continue
                mias=celdas(w)
                if centro in mias or any(ocupado.get(c,set())-nombres for c in mias): continue
                # Que no quede una rendija de un hueco entre la rampa y un muro: mejor pegada o con sitio.
                lados=[w[e]-1,w[e+1]+1]; medio=(w[1]+w[2])//2 if e==3 else (w[3]+w[4])//2
                libre=lambda k:(c:=(medio,k) if e==3 else (k,medio)) and 1<=k<=n and not ocupado.get(c,set())-nombres
                centrada=abs((w[e]+w[e+1])-(b[e]+b[e+1]))
                nota=(-sum(map(libre,lados)),centrada,orden)
                if mejor is None or nota<mejor[0]: mejor=(nota,p,w)
        if mejor is None: sys.exit(f"{f}: no cabe la rampa de {escribe(b)}")
        for i,p,q in todo:
            if q[0]=='o' and celdas(q)&celdas(mejor[2]):
                # Se queda el trozo más largo de los que no pisa la rampa.
                col,fil=p[1:].split(','); e=0 if re.fullmatch(r'\d+-\d+',col) else 1; a,z=tramo((col,fil)[e]); w=mejor[2]
                trozos=[(x,y) for x,y in((a,min(z,w[1+2*e]-1)),(max(a,w[2+2*e]+1),z)) if x<=y]
                x,y=max(trozos,key=lambda s:s[1]-s[0],default=(0,0)); s=r(x,y)
                cambia[i,p]=('o'+(f"{s},{fil}" if e==0 else f"{col},{s}")) if trozos else ''
        for i,p,_ in suyas: cambia[i,p]=escribe(mejor[2]) if p==mejor[1] else ''
    for (i,p),q in cambia.items(): lineas[i]=' '.join(x for x in (q if x==p else x for x in lineas[i].split()) if x)
    t='\n'.join(lineas).replace('cada uno con sus dos rampas','cada uno con su rampa').replace('un bloque con sus dos rampas','un bloque con su rampa')
    open(f,'w').write(t); print(f,len(bloques),'bloques',sum(1 for q in cambia.values() if q and q[0] in '<>^v'),'rampas')
