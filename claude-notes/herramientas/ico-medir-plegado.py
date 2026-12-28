# Añade a una copia un aviso cada vez que un ortoedro baja de cierta apretura, y dice con qué lo ha hecho.
import sys
d=sys.argv[1]
p=d+'/src/barra.rs'; t=open(p).read()
def tras(firma, nombre):
    global t
    i=t.index(firma); j=t.index('{\n',i)+2
    t=t[:j]+f'        let _aviso = self.apretura(PARTES);\n'+t[j:]
    return
tras('pub fn seguir(','seguir'); tras('pub fn invertir(','invertir')
a='''            self.recortar();
        }
        self.curvar(libre);
'''
assert t.count(a)==1
t=t.replace(a,a+'        aviso("seguir", _aviso, self.apretura(PARTES), self.apretura(PARTES / 4));\n')
a='''        self.del_reves = !self.del_reves;
        self.curvar(libre);
'''
assert t.count(a)==1
t=t.replace(a,a+'        aviso("invertir", _aviso, self.apretura(PARTES), self.apretura(PARTES / 4));\n')
a='''        *self = nueva;
        Vuelta::Girando'''
assert t.count(a)==1
t=t.replace(a,'        aviso("girar", self.apretura(PARTES), nueva.apretura(PARTES), nueva.apretura(PARTES / 4));\n'+a)
t=t.replace('#[cfg(test)]\nmod tests {','''fn aviso(que: &str, antes: f32, ahora: f32, delante: f32) {
    for tope in [0.6, 0.55, 0.5, 0.45] {
        if antes > tope && ahora <= tope { eprintln!("MIDE {que} {tope} delante {}", if delante <= tope { "si" } else { "no" }); }
    }
}

#[cfg(test)]
mod tests {''',1)
open(p,'w').write(t)
p=d+'/src/mundo.rs'; t=open(p).read()
a='assert!(barra.apretura(PARTES) > 0.45,'; assert t.count(a)==1
t=t.replace(a,'assert!(barra.apretura(PARTES) > 0.0,'); open(p,'w').write(t)
