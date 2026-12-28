//! Los cuerpos geométricos: sus caras, cómo ruedan sobre ellas y cómo las pierden.

use crate::barra::{LARGO, MEDIO_ALTO, MEDIO_ANCHO, PARTES};
use crate::mates::*;

/// Radianes por segundo con los que cae sobre una cara al pararse.
const ASENTAR: f32 = 5.0;

/// Una cara, o una punta en los estrellados: lo que se pierde con cada impacto.
#[derive(Clone)]
struct Cara {
    triangulos: Vec<[V3; 3]>,
    /// Si los triángulos salen del centro de la cara, y solo su lado de fuera es una arista.
    abanico: bool,
    /// Si solo tienen arista uno de cada dos, los pares.
    alternos: bool,
    normal: V3,
    centro: V3,
}

/// Un cuerpo de radio 1 centrado en el origen.
#[derive(Clone)]
pub struct Forma {
    caras: Vec<Cara>,
    /// Lo que puede tocar el suelo.
    vertices: Vec<V3>,
    /// Direcciones que mira hacia abajo cuando descansa.
    apoyos: Vec<V3>,
}

fn aureo() -> f32 {
    (1.0 + 5f32.sqrt()) / 2.0
}

/// Los 12 vértices de un icosaedro, que son también las normales de un dodecaedro.
fn vertices_12() -> Vec<V3> {
    let mut v = Vec::new();
    for a in [-1.0, 1.0] {
        for b in [-aureo(), aureo()] {
            v.extend([[0.0, a, b], [a, b, 0.0], [b, 0.0, a]].map(unitario));
        }
    }
    v
}

/// Los 20 vértices de un dodecaedro, que son también las normales de un icosaedro.
fn vertices_20() -> Vec<V3> {
    let mut v = vertices_8();
    for a in [-1.0 / aureo(), 1.0 / aureo()] {
        for b in [-aureo(), aureo()] {
            v.extend([[a, 0.0, b], [b, a, 0.0], [0.0, b, a]].map(unitario));
        }
    }
    v
}

fn vertices_8() -> Vec<V3> {
    (0..8)
        .map(|i| unitario([0, 1, 2].map(|eje| if i >> eje & 1 == 0 { -1.0 } else { 1.0 })))
        .collect()
}

fn vertices_6() -> Vec<V3> {
    let mut v = vec![[0.0; 3]; 6];
    for (i, vertice) in v.iter_mut().enumerate() {
        vertice[i / 2] = if i % 2 == 0 { -1.0 } else { 1.0 };
    }
    v
}

/// Los vértices más lejanos en una dirección, en sentido antihorario vistos desde fuera.
fn poligono(normal: V3, vertices: &[V3]) -> Vec<V3> {
    let lejos = (vertices.iter()).fold(f32::MIN, |m, v| m.max(escalar(*v, normal)));
    let mut cara: Vec<V3> = (vertices.iter().copied())
        .filter(|v| escalar(*v, normal) > lejos - 1e-3)
        .collect();
    let u = unitario(resta(cara[0], por(normal, lejos)));
    let w = vectorial(normal, u);
    let angulo = |v: &V3| escalar(*v, w).atan2(escalar(*v, u));
    cara.sort_by(|a, b| angulo(a).total_cmp(&angulo(b)));
    cara
}

fn media(puntos: &[V3]) -> V3 {
    let total = puntos.iter().fold([0.0; 3], |a, b| suma(a, *b));
    por(total, 1.0 / puntos.len() as f32)
}

impl Forma {
    fn convexa(normales: Vec<V3>, vertices: Vec<V3>) -> Self {
        let caras = (normales.iter())
            .map(|&normal| {
                let borde = poligono(normal, &vertices);
                let centro = media(&borde);
                let abanico = borde.len() > 3;
                let triangulos = if abanico {
                    (0..borde.len())
                        .map(|i| [centro, borde[i], borde[(i + 1) % borde.len()]])
                        .collect()
                } else {
                    vec![[borde[0], borde[1], borde[2]]]
                };
                Cara {
                    triangulos,
                    abanico,
                    alternos: false,
                    normal,
                    centro,
                }
            })
            .collect();
        Self {
            caras,
            vertices,
            apoyos: normales,
        }
    }

    /// Una punta sobre cada cara de un cuerpo que mide `nucleo` por dentro.
    fn estrellada(puntas: Vec<V3>, interior: Vec<V3>, nucleo: f32) -> Self {
        let dentro: Vec<V3> = interior.iter().map(|v| por(*v, nucleo)).collect();
        let caras = (puntas.iter())
            .map(|&punta| {
                let borde = poligono(punta, &dentro);
                Cara {
                    triangulos: (0..borde.len())
                        .map(|i| [borde[i], borde[(i + 1) % borde.len()], punta])
                        .collect(),
                    abanico: false,
                    alternos: false,
                    normal: punta,
                    centro: por(suma(media(&borde), punta), 0.5),
                }
            })
            .collect();
        Self {
            caras,
            vertices: puntas,
            apoyos: interior,
        }
    }

    pub fn tetraedro() -> Self {
        let vertices: Vec<V3> = [[1, 1, 1], [1, -1, -1], [-1, 1, -1], [-1, -1, 1]]
            .map(|v| unitario(v.map(|c| c as f32)))
            .into();
        let normales = vertices.iter().map(|v| por(*v, -1.0)).collect();
        Self::convexa(normales, vertices)
    }

    pub fn hexaedro() -> Self {
        Self::convexa(vertices_6(), vertices_8())
    }

    pub fn octaedro() -> Self {
        Self::convexa(vertices_8(), vertices_6())
    }

    pub fn dodecaedro() -> Self {
        Self::convexa(vertices_12(), vertices_20())
    }

    pub fn icosaedro() -> Self {
        Self::convexa(vertices_20(), vertices_12())
    }

    /// Una barra a lo largo de x, que ya mide lo suyo: se usa con radio 1. Sus lados largos tienen tres
    /// caras cada uno, partidas en trozos para poder curvarlas.
    pub fn ortoedro() -> Self {
        let medio = [LARGO / 2.0, MEDIO_ALTO, MEDIO_ANCHO];
        let punto = |signos: V3| [0, 1, 2].map(|i| medio[i] * signos[i]);
        let mut caras = Vec::new();
        // Alrededor de x: arriba, un lado, abajo y el otro.
        let esquinas = [[1.0, -1.0], [1.0, 1.0], [-1.0, 1.0], [-1.0, -1.0]];
        for i in 0..4 {
            let ([ya, za], [yb, zb]) = (esquinas[i], esquinas[(i + 1) % 4]);
            let normal = [0.0, (ya + yb) / 2.0, (za + zb) / 2.0];
            let trozos = PARTES / 3;
            for tercio in 0..3 {
                let x = |k: usize| 2.0 * (tercio * trozos + k) as f32 / PARTES as f32 - 1.0;
                let triangulos = (0..trozos).flat_map(|k| {
                    let [p, q] = [x(k), x(k + 1)].map(|x| [punto([x, ya, za]), punto([x, yb, zb])]);
                    let m = media(&[p[0], p[1], q[0], q[1]]);
                    // Las aristas son solo las que van a lo largo.
                    let mut suyos = vec![[m, q[0], p[0]], [m, p[0], p[1]]];
                    suyos.extend([[m, p[1], q[1]], [m, q[1], q[0]]]);
                    suyos
                });
                let en_medio = x(trozos / 2);
                caras.push(Cara {
                    triangulos: triangulos.collect(),
                    abanico: true,
                    alternos: true,
                    normal,
                    centro: punto([en_medio, normal[1], normal[2]]),
                });
            }
        }
        for signo in [-1.0, 1.0] {
            let normal = [signo, 0.0, 0.0];
            let mut borde = esquinas.map(|[y, z]| punto([signo, y, z]));
            if signo < 0.0 {
                borde.reverse();
            }
            let centro = punto(normal);
            caras.push(Cara {
                triangulos: (0..4)
                    .map(|i| [centro, borde[i], borde[(i + 1) % 4]])
                    .collect(),
                abanico: true,
                alternos: false,
                normal,
                centro,
            });
        }
        Self {
            caras,
            vertices: vertices_8()
                .into_iter()
                .map(|v| punto(v.map(f32::signum)))
                .collect(),
            apoyos: vertices_6(),
        }
    }

    /// Pequeño dodecaedro estrellado: 12 puntas de cinco lados sobre un dodecaedro.
    pub fn estrellado() -> Self {
        Self::estrellada(vertices_12(), vertices_20(), 0.5628)
    }

    /// Gran dodecaedro estrellado: 20 puntas de tres lados.
    pub fn gran_estrellado() -> Self {
        Self::estrellada(vertices_20(), vertices_12(), 0.4195)
    }

    /// Gran icosaedro estrellado, el jefe: 12 puntas largas de cinco lados y 20 más cortas de
    /// tres, sobre un cuerpo con esas 32 caras.
    pub fn gran_icosaedro_estrellado() -> Self {
        // Las esquinas de ese cuerpo están en mitad de las aristas de un icosaedro.
        let v = vertices_12();
        let mut interior = Vec::new();
        for (i, a) in v.iter().enumerate() {
            let vecinos = v[..i].iter().filter(|b| escalar(*a, **b) > 0.4);
            interior.extend(vecinos.map(|b| unitario(suma(*a, *b))));
        }
        let mut forma = Self::estrellada([v, vertices_20()].concat(), interior, 0.5);
        for cara in &mut forma.caras[12..] {
            for triangulo in &mut cara.triangulos {
                triangulo[2] = por(triangulo[2], 0.72);
            }
        }
        forma
    }
}

#[derive(Clone)]
pub struct Solido {
    forma: Forma,
    radio: f32,
    giro: Giro,
    /// Las caras que conserva, y las que ha perdido, por orden.
    vivas: Vec<bool>,
    perdidas: Vec<usize>,
}

/// Un triángulo tal como está ahora, alrededor del centro del cuerpo.
pub struct Triangulo {
    pub esquinas: [V3; 3],
    pub abanico: bool,
    /// Si no se le marca ninguna arista.
    pub liso: bool,
    /// Si es de una cara que conserva.
    pub viva: bool,
}

impl Solido {
    /// Un cuerpo entero, apoyado en una cara.
    pub fn new(forma: Forma, radio: f32) -> Self {
        let mut solido = Self {
            vivas: vec![true; forma.caras.len()],
            perdidas: Vec::new(),
            forma,
            radio,
            giro: Giro::NINGUNO,
        };
        solido.asentar(f32::INFINITY);
        solido
    }

    pub fn total(&self) -> usize {
        self.vivas.len()
    }

    /// Caras que le quedan.
    pub fn quedan(&self) -> usize {
        self.total() - self.perdidas.len()
    }

    pub fn triangulos(&self) -> impl Iterator<Item = Triangulo> {
        (self.forma.caras.iter().zip(&self.vivas)).flat_map(|(cara, viva)| {
            cara.triangulos.iter().enumerate().map(|(i, t)| Triangulo {
                esquinas: t.map(|v| por(self.giro.girar(v), self.radio)),
                abanico: cara.abanico,
                liso: cara.alternos && i % 2 == 1,
                viva: *viva,
            })
        })
    }

    /// Pierde la cara que más mira hacia una dirección. Devuelve su centro, respecto al del
    /// cuerpo, y hacia dónde miraba.
    pub fn perder(&mut self, hacia: V3) -> Option<(V3, V3)> {
        self.perder_la_de_mas(|solido, i| {
            escalar(solido.giro.girar(solido.forma.caras[i].normal), hacia)
        })
    }

    /// Lo mismo, pero la que tiene el centro más cerca de un punto, respecto al del cuerpo.
    pub fn perder_cerca(&mut self, punto: V3) -> Option<(V3, V3)> {
        self.perder_la_de_mas(|solido, i| -largo(resta(solido.centro_de(i), punto)))
    }

    fn perder_la_de_mas(&mut self, cuanto: impl Fn(&Self, usize) -> f32) -> Option<(V3, V3)> {
        let i = (0..self.vivas.len())
            .filter(|i| self.vivas[*i])
            .max_by(|a, b| cuanto(self, *a).total_cmp(&cuanto(self, *b)))?;
        self.vivas[i] = false;
        self.perdidas.push(i);
        Some((
            self.centro_de(i),
            self.giro.girar(self.forma.caras[i].normal),
        ))
    }

    /// Recupera la última cara perdida. Devuelve su centro, respecto al del cuerpo.
    pub fn recuperar(&mut self) -> Option<V3> {
        let i = self.perdidas.pop()?;
        self.vivas[i] = true;
        Some(self.centro_de(i))
    }

    fn centro_de(&self, cara: usize) -> V3 {
        por(self.giro.girar(self.forma.caras[cara].centro), self.radio)
    }

    /// La cara sobre la que está. Si dos están casi igual de bajas, sigue siendo la de antes.
    pub fn apoyo(&self, antes: usize) -> usize {
        let abajo = |i: usize| -self.giro.girar(self.forma.apoyos[i])[1];
        let nueva = (0..self.forma.apoyos.len())
            .max_by(|a, b| abajo(*a).total_cmp(&abajo(*b)))
            .expect("tiene caras");
        if abajo(nueva) > abajo(antes) + 0.02 {
            nueva
        } else {
            antes
        }
    }

    /// Da vueltas en el aire.
    pub fn girar(&mut self, eje: V3, angulo: f32) {
        self.giro = self.giro.luego(Giro::new(unitario(eje), angulo));
    }

    /// Se pone derecho sobre uno de sus vértices.
    pub fn de_punta(&mut self) {
        const ABAJO: V3 = [0.0, -1.0, 0.0];
        let punta = self.forma.vertices[0];
        let eje = vectorial(punta, ABAJO);
        self.giro = Giro::new(unitario(eje), largo(eje).atan2(escalar(punta, ABAJO)));
    }

    /// Altura del centro sobre el suelo: la del vértice más bajo.
    pub fn altura(&self) -> f32 {
        let bajo = (self.forma.vertices.iter()).map(|v| -self.giro.girar(*v)[1]);
        bajo.fold(0.0, f32::max) * self.radio
    }

    /// Rueda sin resbalar: vuelca sobre el vértice o la arista en que se apoya.
    pub fn rodar(&mut self, dx: f32, dz: f32) {
        let distancia = dx.hypot(dz);
        if distancia > 1e-6 {
            let eje = [dz / distancia, 0.0, -dx / distancia];
            self.giro = (self.giro).luego(Giro::new(eje, distancia / self.altura()));
        }
    }

    /// Cae poco a poco sobre la cara que tiene más cerca del suelo.
    pub fn asentar(&mut self, segundos: f32) {
        const ABAJO: V3 = [0.0, -1.0, 0.0];
        let normal = (self.forma.apoyos.iter())
            .map(|n| self.giro.girar(*n))
            .max_by(|a, b| escalar(*a, ABAJO).total_cmp(&escalar(*b, ABAJO)))
            .expect("tiene caras");
        let eje = vectorial(normal, ABAJO);
        let angulo = largo(eje).atan2(escalar(normal, ABAJO));
        if angulo > 1e-4 {
            let paso = angulo.min(ASENTAR * segundos);
            self.giro = self.giro.luego(Giro::new(unitario(eje), paso));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn todas() -> [(Forma, usize, usize); 7] {
        [
            (Forma::tetraedro(), 4, 3),
            (Forma::hexaedro(), 6, 4),
            (Forma::octaedro(), 8, 3),
            (Forma::dodecaedro(), 12, 5),
            (Forma::icosaedro(), 20, 3),
            (Forma::estrellado(), 12, 5),
            (Forma::gran_estrellado(), 20, 3),
        ]
    }

    #[test]
    fn cada_cuerpo_tiene_sus_caras_y_son_regulares() {
        for (n, (forma, caras, lados)) in todas().into_iter().enumerate() {
            assert_eq!(forma.caras.len(), caras);
            let mut aristas = Vec::new();
            for cara in &forma.caras {
                let cuantos = if cara.abanico || n > 4 { lados } else { 1 };
                assert_eq!(cara.triangulos.len(), cuantos);
                for [a, b, c] in &cara.triangulos {
                    // Miran hacia fuera.
                    let normal = vectorial(resta(*b, *a), resta(*c, *a));
                    assert!(escalar(normal, media(&[*a, *b, *c])) > 0.0);
                    aristas.push(largo(resta(*b, if n > 4 { *a } else { *c })));
                    if n > 4 {
                        // Las puntas de una estrella de cinco puntas: lado áureo.
                        let razon = largo(resta(*c, *a)) / largo(resta(*b, *a));
                        assert!((razon - aureo()).abs() < 2e-3, "{razon}");
                    }
                }
            }
            assert!(aristas.iter().all(|a| (a - aristas[0]).abs() < 1e-3));
        }
    }

    #[test]
    fn pierde_las_caras_de_una_en_una_empezando_por_la_que_recibe() {
        for (forma, caras, _) in todas() {
            let mut s = Solido::new(forma, 0.4);
            let lado = unitario([1.0, 0.2, 0.1]);
            for quedan in (0..caras).rev() {
                let (centro, _) = s.perder(lado).unwrap();
                if quedan == caras - 1 {
                    assert!(escalar(centro, lado) > 0.0);
                }
                assert_eq!(s.quedan(), quedan);
            }
            assert!(s.perder(lado).is_none());
            for quedan in 1..=caras {
                assert!(s.recuperar().is_some());
                assert_eq!(s.quedan(), quedan);
            }
            assert!(s.recuperar().is_none() && s.triangulos().all(|t| t.viva));
        }
    }

    #[test]
    fn se_para_apoyado_en_una_cara() {
        for (forma, _, _) in todas() {
            let mut s = Solido::new(forma, 0.4);
            let plano = s.altura();
            s.rodar(0.07, 0.03);
            assert!(s.altura() > plano + 0.002);
            for _ in 0..90 {
                s.asentar(1.0 / 60.0);
            }
            assert!((s.altura() - plano).abs() < 1e-3);
        }
    }

    /// El vértice en que se apoya no se mueve del sitio mientras avanza.
    #[test]
    fn rueda_sin_resbalar() {
        for (forma, _, _) in todas() {
            let mut s = Solido::new(forma, 0.4);
            let paso = 0.001;
            for _ in 0..3000 {
                let vertices = |s: &Solido| -> Vec<V3> {
                    let girar = |v: &V3| por(s.giro.girar(*v), s.radio);
                    s.forma.vertices.iter().map(girar).collect()
                };
                let antes = vertices(&s);
                let apoyo = (0..antes.len())
                    .min_by(|a, b| antes[*a][1].total_cmp(&antes[*b][1]))
                    .unwrap();
                s.rodar(paso, 0.0);
                let movido = vertices(&s)[apoyo][0] - antes[apoyo][0] + paso;
                assert!(movido.abs() < 5e-5, "{movido}");
            }
        }
    }
}
