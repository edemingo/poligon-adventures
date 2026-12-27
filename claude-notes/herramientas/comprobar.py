import re,shlex,subprocess,tempfile,os
E=os.path.abspath('target/debug/cuadrado'); S=os.environ['S']
doc=open('MANUAL-CONFIGURACION.md').read()
src=open('src/lib.rs').read()
uso=set(re.findall(r'^  --([a-z-]+)',src,re.M))
tab=set(re.findall(r'^\| `([a-z-]+)` \|',doc,re.M))
print('faltan',uso-tab,'sobran',tab-uso)
def prueba(args,cwd='.'):
    # el último valor es inválido adrede: si lo demás está bien, es el único error
    r=subprocess.run([E]+args+['--vista','fin'],capture_output=True,text=True,timeout=10,cwd=cwd)
    return r.stderr.splitlines()[0]
for l in re.findall(r'^cargo run -- (.*)$',doc,re.M):
    print(prueba(shlex.split(l)),'|',l)
d=tempfile.mkdtemp(dir=S)
open(d+'/m.txt','w').write(re.search(r'```text\n(.*?)```',doc,re.S)[1])
# rangos y valores por defecto, contra la ayuda del programa
for n,v in re.findall(r'^\| `([a-z-]+)` \| ([\d.]+ a [\d.]+) \|',doc,re.M):
    a,b=v.split(' a ')
    dentro=[prueba([f'--{n}={x}'],d) for x in (a,b)]
    fuera=prueba([f'--{n}={float(b)+1 if "." in a else int(b)+1}'],d)
    print(n,v,all('vista no' in x for x in dentro),'no válido' in fuera)
fila=re.findall(r'^\| `([a-z-]+)` \|.*?\| `?([^|`]+)`? \| [^|]+\|$',doc,re.M)
for n,p in fila:
    m=re.search(r'^  --'+n+r' .*(?:\n {20,}.*)*',src,re.M)[0]; print(n,'manual:',p,'| ayuda:',re.findall(r'\(([^)]*)\)',m)[-1:] )
print(d)
