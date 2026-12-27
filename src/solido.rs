//! El icosaedro: sus caras y cómo rueda sobre ellas.

use crate::mates::*;

/// Distancia del centro a los vértices, en huecos.
pub const RADIO: f32 = 0.4;

/// Radianes por segundo con los que cae sobre una cara al pararse.
const ASENTAR: f32 = 5.0;

pub type Cara = [V3; 3];

/// Las 20 caras de un icosaedro regular de radio 1, vistas desde fuera en sentido antihorario.
pub fn caras() -> Vec<Cara> {
    let aureo = (1.0 + 5f32.sqrt()) / 2.0;
    let mut v = Vec::new();
    for a in [-1.0, 1.0] {
        for b in [-aureo, aureo] {
            v.extend([[0.0, a, b], [a, b, 0.0], [b, 0.0, a]].map(unitario));
        }
    }
    // Son cara los tríos de vértices vecinos: los que están a una arista de distancia.
    let vecinos = |a: V3, b: V3| largo(resta(a, b)) < 1.2;
    let mut caras = Vec::new();
    for i in 0..12 {
        for j in i + 1..12 {
            for k in j + 1..12 {
                let [a, b, c] = [v[i], v[j], v[k]];
                if vecinos(a, b) && vecinos(b, c) && vecinos(a, c) {
                    let fuera = escalar(vectorial(resta(b, a), resta(c, a)), a) > 0.0;
                    caras.push(if fuera { [a, b, c] } else { [a, c, b] });
                }
            }
        }
    }
    caras
}

pub struct Solido {
    caras: Vec<Cara>,
    giro: Giro,
}

impl Solido {
    /// Un icosaedro apoyado en una cara.
    pub fn new() -> Self {
        let mut solido = Self {
            caras: caras(),
            giro: Giro::NINGUNO,
        };
        solido.asentar(f32::INFINITY);
        solido
    }

    /// Las caras tal como están ahora, alrededor de su centro y con su tamaño.
    pub fn caras(&self) -> impl Iterator<Item = Cara> {
        self.caras
            .iter()
            .map(|cara| cara.map(|v| por(self.giro.girar(v), RADIO)))
    }

    /// Altura del centro sobre el suelo: la del vértice más bajo.
    pub fn altura(&self) -> f32 {
        self.caras().flatten().map(|v| -v[1]).fold(0.0, f32::max)
    }

    /// Rueda sin resbalar: vuelca sobre el vértice o la arista en que se apoya.
    pub fn rodar(&mut self, dx: f32, dz: f32) {
        let distancia = dx.hypot(dz);
        if distancia > 1e-6 {
            let eje = [dz / distancia, 0.0, -dx / distancia];
            self.giro = self.giro.luego(Giro::new(eje, distancia / self.altura()));
        }
    }

    /// Cae poco a poco sobre la cara que tiene más cerca del suelo.
    pub fn asentar(&mut self, segundos: f32) {
        const ABAJO: V3 = [0.0, -1.0, 0.0];
        let normal = (self.caras())
            .map(|[a, b, c]| unitario(suma(suma(a, b), c)))
            .max_by(|a, b| escalar(*a, ABAJO).total_cmp(&escalar(*b, ABAJO)))
            .expect("tiene 20 caras");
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

    #[test]
    fn es_un_icosaedro_regular() {
        let caras = caras();
        assert_eq!(caras.len(), 20);
        for [a, b, c] in caras {
            for (p, q) in [(a, b), (b, c), (c, a)] {
                assert!((largo(resta(p, q)) - 1.05146).abs() < 1e-3);
            }
        }
    }

    #[test]
    fn se_para_apoyado_en_una_cara() {
        let mut s = Solido::new();
        // Distancia del centro a las caras de un icosaedro.
        let plano = RADIO * 0.79465;
        assert!((s.altura() - plano).abs() < 1e-3);
        s.rodar(0.13, 0.05);
        assert!(s.altura() > plano + 0.005);
        for _ in 0..60 {
            s.asentar(1.0 / 60.0);
        }
        assert!((s.altura() - plano).abs() < 1e-3);
    }

    /// El vértice en que se apoya no se mueve del sitio mientras avanza.
    #[test]
    fn rueda_sin_resbalar() {
        let mut s = Solido::new();
        let paso = 0.001;
        for _ in 0..3000 {
            let vertices = |s: &Solido| s.caras().flatten().collect::<Vec<_>>();
            let antes = vertices(&s);
            let apoyo = (0..60)
                .min_by(|a, b| antes[*a][1].total_cmp(&antes[*b][1]))
                .unwrap();
            s.rodar(paso, 0.0);
            let movido = vertices(&s)[apoyo][0] - antes[apoyo][0] + paso;
            assert!(movido.abs() < 2e-5, "{movido}");
        }
    }
}
