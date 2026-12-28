//! El cuerpo del ortoedro: una barra larga que se curva para seguir el camino de su parte delantera.

use crate::mates::*;
use std::f32::consts::{PI, TAU};

/// Lo que mide, en huecos: el largo, y la mitad del ancho y del alto.
pub const LARGO: f32 = 3.72;
pub const MEDIO_ANCHO: f32 = 0.38;
pub const MEDIO_ALTO: f32 = 0.44;
/// Lo que se separa de los muros su línea central, sin redondear: algo más que medio ancho, porque la
/// curva va por dentro de las esquinas.
pub const SEPARADO: f32 = 0.46;
/// Partes en las que se divide a lo largo para curvarla.
pub const PARTES: usize = 24;
/// Lo que se separan los puntos del rastro.
const ESPACIO: f32 = 0.06;
/// Huecos a cada lado de una esquina en los que la redondea.
const CURVA: f32 = 0.6;
/// Radianes que le pueden faltar para darse por girada.
const DERECHA: f32 = 0.03;

type Sitio = [f32; 2];

/// Cómo acaba un intento de girar.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Vuelta {
    /// Ya está donde quería.
    Lista,
    Girando,
    /// No tiene sitio.
    Choca,
}

#[derive(Clone)]
pub struct Barra {
    /// Por dónde ha pasado, desde la parte delantera hasta la de atrás.
    rastro: Vec<Sitio>,
    /// Su línea central, ya redondeada: cada punto y hacia dónde va, de delante atrás.
    curva: Vec<(Sitio, Sitio)>,
    /// Si anda al revés de como está hecha: por los dos lados es igual, y no necesita dar la vuelta.
    del_reves: bool,
}

fn lejos(a: Sitio, b: Sitio) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

fn entre(a: Sitio, b: Sitio, parte: f32) -> Sitio {
    [0, 1].map(|i| a[i] + (b[i] - a[i]) * parte)
}

/// La misma diferencia de ángulos, entre -PI y PI.
fn corta(angulo: f32) -> f32 {
    (angulo + PI).rem_euclid(TAU) - PI
}

impl Barra {
    /// Recta, con el centro en un sitio.
    pub fn new(centro: Sitio, angulo: f32) -> Self {
        let (s, c) = angulo.sin_cos();
        let cuantos = (LARGO / ESPACIO).ceil() as usize;
        let rastro = (0..=cuantos).map(|i| {
            let d = LARGO * (0.5 - i as f32 / cuantos as f32);
            [centro[0] + c * d, centro[1] + s * d]
        });
        let mut barra = Self {
            rastro: rastro.collect(),
            curva: Vec::new(),
            del_reves: false,
        };
        barra.curvar(|_| true);
        barra
    }

    /// Calcula la línea central a partir del rastro. La redondea todo lo que la deja `libre`, que dice
    /// si un punto suyo no toca ningún muro.
    fn curvar(&mut self, libre: impl Fn(Sitio) -> bool) {
        // Lo recorrido hasta cada punto del rastro.
        let mut hasta = vec![0.0];
        for par in self.rastro.windows(2) {
            hasta.push(hasta[hasta.len() - 1] + lejos(par[0], par[1]));
        }
        let en = |s: f32| {
            let i = hasta.partition_point(|h| *h < s).clamp(1, hasta.len() - 1);
            let parte = (s - hasta[i - 1]) / (hasta[i] - hasta[i - 1]).max(1e-6);
            entre(self.rastro[i - 1], self.rastro[i], parte.clamp(0.0, 1.0))
        };
        let sitio = |i: usize| LARGO * i as f32 / PARTES as f32;
        // La media de lo que cada punto tiene alrededor.
        let suave = |s: f32, medio: f32| {
            let suma = (-4..=4).fold([0.0; 2], |a, k| {
                let p = en(s + medio * k as f32 / 4.0);
                [a[0] + p[0], a[1] + p[1]]
            });
            suma.map(|n| n / 9.0)
        };
        // De cuánto alrededor: en las puntas no hay con qué hacerla, y junto a una esquina el rastro
        // ya va redondeado.
        let mut medios: Vec<f32> = (0..=PARTES)
            .map(|i| {
                let s = sitio(i);
                let tope = CURVA.min(s).min(LARGO - s);
                (0..8)
                    .map(|k| tope * (1.0 - k as f32 / 8.0))
                    .find(|medio| libre(suave(s, *medio)))
                    .unwrap_or(0.0)
            })
            .collect();
        // Sin cambios bruscos entre un punto y el siguiente.
        let paso = sitio(1);
        for i in 1..=PARTES {
            medios[i] = medios[i].min(medios[i - 1] + paso);
        }
        for i in (0..PARTES).rev() {
            medios[i] = medios[i].min(medios[i + 1] + paso);
        }
        let puntos: Vec<Sitio> = (medios.iter().enumerate())
            .map(|(i, medio)| {
                // Al cambiarlo puede haber dejado de caber. El rastro siempre cabe.
                (0..4)
                    .map(|k| suave(sitio(i), medio * (1.0 - k as f32 / 4.0)))
                    .find(|p| libre(*p))
                    .unwrap_or(en(sitio(i)))
            })
            .collect();
        self.curva = (0..=PARTES)
            .map(|i| {
                let (a, b) = (puntos[i.saturating_sub(1)], puntos[(i + 1).min(PARTES)]);
                let largo = lejos(a, b).max(1e-6);
                (puntos[i], [(b[0] - a[0]) / largo, (b[1] - a[1]) / largo])
            })
            .collect();
    }

    /// El punto de la línea central que está a una parte de su largo, de 0 a 1, y hacia dónde va ahí.
    pub fn punto(&self, parte: f32) -> (Sitio, Sitio) {
        let n = parte.clamp(0.0, 1.0) * PARTES as f32;
        let i = (n as usize).min(PARTES - 1);
        let ((a, va), (b, vb)) = (self.curva[i], self.curva[i + 1]);
        let rumbo = entre(va, vb, n - i as f32);
        let largo = rumbo[0].hypot(rumbo[1]).max(1e-6);
        (entre(a, b, n - i as f32), rumbo.map(|r| r / largo))
    }

    pub fn centro(&self) -> Sitio {
        self.punto(0.5).0
    }

    /// Las dos puntas, la de delante primero.
    pub fn puntas(&self) -> [Sitio; 2] {
        [self.curva[0].0, self.curva[PARTES].0]
    }

    /// Puntos de su línea central, para saber si choca o si algo la toca.
    pub fn linea(&self) -> impl Iterator<Item = Sitio> {
        self.curva.iter().map(|(p, _)| *p)
    }

    /// Los puntos por los que ha pasado, sin redondear.
    pub fn rastro(&self) -> impl Iterator<Item = Sitio> {
        self.rastro.iter().copied()
    }

    /// Lo que se acercan a las demás, sin contar las que tienen seguidas, unas cuantas de sus partes de
    /// delante: poco, si se pliega sobre sí mismo.
    pub fn apretura(&self, delante: usize) -> f32 {
        let lejanos = PARTES * 3 / 8;
        (self.curva.iter().enumerate().take(delante))
            .flat_map(|(i, (a, _))| {
                (self.curva.iter().skip(i + lejanos)).map(move |(b, _)| lejos(*a, *b))
            })
            .fold(f32::MAX, f32::min)
    }

    /// Lo que estorba a los demás: dos filas de puntos, porque es más ancha que ellos.
    pub fn estorbos(&self) -> impl Iterator<Item = Sitio> {
        (self.curva.iter().step_by(3))
            .flat_map(|([x, z], [dx, dz])| [-0.14, 0.14].map(|lado| [x - dz * lado, z + dx * lado]))
    }

    /// Deja de andar por delante y empieza a hacerlo por detrás.
    pub fn invertir(&mut self, libre: impl Fn(Sitio) -> bool) {
        self.recortar();
        self.rastro.reverse();
        self.del_reves = !self.del_reves;
        self.curvar(libre);
    }

    /// La lleva entera a otro lado, sin girarla.
    pub fn trasladar(&mut self, paso: Sitio) {
        let mueve = |p: &mut Sitio| *p = [p[0] + paso[0], p[1] + paso[1]];
        self.rastro.iter_mut().for_each(mueve);
        self.curva.iter_mut().for_each(|(p, _)| mueve(p));
    }

    /// Quita del rastro lo que ya no ocupa.
    fn recortar(&mut self) {
        let mut falta = LARGO;
        for i in 1..self.rastro.len() {
            let tramo = lejos(self.rastro[i - 1], self.rastro[i]);
            if tramo >= falta {
                self.rastro[i] = entre(self.rastro[i - 1], self.rastro[i], falta / tramo.max(1e-6));
                self.rastro.truncate(i + 1);
                return;
            }
            falta -= tramo;
        }
    }

    /// Lleva la parte delantera a un sitio cercano. El resto pasa por donde ella ha pasado.
    pub fn seguir(&mut self, delante: Sitio, libre: impl Fn(Sitio) -> bool) {
        // Los puntos muy juntos no aportan nada.
        if lejos(self.rastro[0], self.rastro[1]) < ESPACIO {
            self.rastro[0] = delante;
        } else {
            self.rastro.insert(0, delante);
        }
        let largo: f32 = (self.rastro.windows(2)).map(|p| lejos(p[0], p[1])).sum();
        if largo > LARGO + 2.0 * ESPACIO {
            self.recortar();
        }
        self.curvar(libre);
    }

    /// Gira sobre su centro, y se endereza, hasta quedar a lo largo de un ángulo por uno de sus dos
    /// lados. `cabe` dice si un punto suyo puede pasar de un sitio a otro.
    pub fn girar(
        &mut self,
        angulo: f32,
        paso: f32,
        libre: impl Fn(Sitio) -> bool,
        cabe: impl Fn(Sitio, Sitio) -> bool,
    ) -> Vuelta {
        let [dx, dz] = self.punto(0.5).1;
        // Al ángulo o a su contrario, el que esté más cerca.
        let falta = corta(angulo - dz.atan2(dx));
        let destino = if falta.abs() > PI / 2.0 {
            angulo + PI
        } else {
            angulo
        };
        let mut nueva = self.clone();
        nueva.recortar();
        let viejo = nueva.rastro.clone();
        let mut lista = true;
        // Cada tramo gira por su cuenta, y se vuelven a juntar desde el centro hacia fuera.
        let tramos: Vec<Sitio> = (viejo.windows(2))
            .map(|p| {
                let (dx, dz) = (p[1][0] - p[0][0], p[1][1] - p[0][1]);
                let falta = corta(destino - dz.atan2(dx));
                lista &= falta.abs() < DERECHA || dx.hypot(dz) < 1e-4;
                let (s, c) = falta.clamp(-paso, paso).sin_cos();
                [dx * c - dz * s, dx * s + dz * c]
            })
            .collect();
        if lista {
            return Vuelta::Lista;
        }
        let medio = viejo.len() / 2;
        for (i, tramo) in tramos.iter().enumerate().skip(medio) {
            nueva.rastro[i + 1] = [0, 1].map(|e| nueva.rastro[i][e] + tramo[e]);
        }
        for i in (0..medio).rev() {
            nueva.rastro[i] = [0, 1].map(|e| nueva.rastro[i + 1][e] - tramos[i][e]);
        }
        nueva.curvar(&libre);
        // Ni el rastro se puede meter en un muro: al andar, el cuerpo tiraría hacia ahí.
        let se_mete = |(antes, ahora): (&Sitio, &Sitio)| libre(*antes) && !libre(*ahora);
        if viejo.iter().zip(&nueva.rastro).any(se_mete) {
            return Vuelta::Choca;
        }
        if !(self.linea().zip(nueva.linea())).all(|(antes, ahora)| cabe(antes, ahora)) {
            return Vuelta::Choca;
        }
        *self = nueva;
        Vuelta::Girando
    }

    /// El punto de su línea central más cercano a otro, y a qué parte de su largo está.
    pub fn mas_cerca(&self, [x, z]: Sitio) -> (Sitio, f32) {
        let mut mejor = (self.curva[0].0, 0.0, f32::MAX);
        for (i, par) in self.curva.windows(2).enumerate() {
            let ([ax, az], [bx, bz]) = (par[0].0, par[1].0);
            let (dx, dz) = (bx - ax, bz - az);
            let parte = ((x - ax) * dx + (z - az) * dz) / (dx * dx + dz * dz).max(1e-6);
            let parte = parte.clamp(0.0, 1.0);
            let punto = [ax + dx * parte, az + dz * parte];
            let d = lejos(punto, [x, z]);
            if d < mejor.2 {
                mejor = (punto, (i as f32 + parte) / PARTES as f32, d);
            }
        }
        (mejor.0, mejor.1)
    }

    /// Dónde queda un punto del ortoedro recto, con su largo en x y el centro en el origen, y una
    /// dirección suya. La altura no cambia.
    pub fn doblar(&self, [x, y, z]: V3, [nx, ny, nz]: V3) -> (V3, V3) {
        let parte = x / LARGO + 0.5;
        let parte = if self.del_reves { 1.0 - parte } else { parte };
        let ([px, pz], [mut dx, mut dz]) = self.punto(parte);
        if self.del_reves {
            (dx, dz) = (-dx, -dz);
        }
        (
            [px - dz * z, y, pz + dx * z],
            [nx * dx - nz * dz, ny, nx * dz + nz * dx],
        )
    }

    /// Lo contrario: dónde estaría un punto si estuviera recto.
    pub fn estirar(&self, [x, y, z]: V3) -> V3 {
        let ([px, pz], parte) = self.mas_cerca([x, z]);
        let [dx, dz] = self.punto(parte).1;
        let (parte, lado) = (parte - 0.5, dx * (z - pz) - dz * (x - px));
        if self.del_reves {
            [-parte * LARGO, y, -lado]
        } else {
            [parte * LARGO, y, lado]
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn largo_de(barra: &Barra) -> f32 {
        (barra.curva.windows(2))
            .map(|p| lejos(p[0].0, p[1].0))
            .sum()
    }

    /// Dobla una esquina de pasillos de un hueco y devuelve cómo está en cada instante.
    fn por_la_esquina() -> Vec<Barra> {
        let mut barra = Barra::new([2.5, 0.5], 0.0);
        let mut pasos = Vec::new();
        let mut delante = barra.puntas()[0];
        for i in 0..400 {
            if delante[0] < 6.5 {
                delante[0] = (delante[0] + 0.02).min(6.5);
            } else {
                delante[1] += 0.02;
            }
            barra.seguir(delante, |_| true);
            if i % 5 == 0 {
                pasos.push(barra.clone());
            }
        }
        pasos
    }

    #[test]
    fn dobla_las_esquinas_de_un_pasillo_de_un_hueco_sin_tocar_los_muros() {
        let pasos = por_la_esquina();
        let mut doblada = false;
        for barra in &pasos {
            // Los pasillos: z de 0 a 1 hasta la esquina, y x de 6 a 7 a partir de ella.
            for [x, z] in barra.linea() {
                let esquina = (6.0 - x).max(0.0).hypot((z - 1.0).max(0.0));
                assert!(z > 0.37 && x < 6.63, "{x} {z}");
                if x < 6.0 && z > 1.0 {
                    panic!("dentro del muro: {x} {z}");
                }
                let hasta = (x - 6.0).min(0.0).hypot((z - 1.0).min(0.0));
                assert!(esquina == 0.0 || z < 1.0 || x > 6.0);
                // La punta del muro, a más de medio ancho.
                assert!((x - 6.0).hypot(z - 1.0) > MEDIO_ANCHO, "{x} {z} {hasta}");
            }
            let mide = largo_de(barra);
            assert!((LARGO - 0.5..LARGO + 0.01).contains(&mide), "{mide}");
            let [a, b] = [barra.punto(0.0).1, barra.punto(1.0).1];
            doblada |= (a[0] * b[0] + a[1] * b[1]).abs() < 0.1;
        }
        assert!(doblada);
        // Al final sale recta por el otro pasillo.
        let ultima = pasos.last().unwrap();
        assert!(ultima.linea().all(|[x, _]| (x - 6.5).abs() < 0.03));
    }

    #[test]
    fn da_la_vuelta_sin_que_se_note_y_se_estira_donde_se_doblo() {
        for barra in por_la_esquina().iter_mut() {
            let punto = |b: &Barra, p| b.doblar(p, [0.0, 0.0, 1.0]);
            let sitios = [[1.5, 0.2, 0.38], [-1.2, 0.0, -0.38], [0.3, 0.44, 0.1]];
            let antes = sitios.map(|p| punto(barra, p));
            for (p, (sitio, _)) in sitios.iter().zip(antes) {
                let otra_vez = barra.estirar(sitio);
                assert!(largo(resta(*p, otra_vez)) < 0.15, "{p:?} {otra_vez:?}");
            }
            let puntas = barra.puntas();
            barra.invertir(|_| true);
            assert!(lejos(puntas[0], barra.puntas()[1]) < 0.02);
            for (p, (sitio, normal)) in sitios.iter().zip(antes) {
                let (s, n) = punto(barra, *p);
                assert!(largo(resta(s, sitio)) < 0.05, "{s:?} {sitio:?}");
                assert!(escalar(n, normal) > 0.98);
            }
        }
    }

    #[test]
    fn gira_sobre_su_centro_se_endereza_y_avisa_si_no_cabe() {
        let mut barra = por_la_esquina()[40].clone();
        let centro = barra.centro();
        let mut veces = 0;
        while barra.girar(0.7, 0.05, |_| true, |_, _| true) == Vuelta::Girando {
            veces += 1;
            assert!(veces < 100);
        }
        assert!((largo_de(&barra) - LARGO).abs() < 0.05);
        assert!(lejos(centro, barra.centro()) < 0.4);
        let [dx, dz] = barra.punto(0.2).1;
        assert!((dx * 0.7f32.sin() - dz * 0.7f32.cos()).abs() < 0.05);
        let antes = barra.puntas();
        assert_eq!(
            barra.girar(2.0, 0.05, |_| true, |_, _| false),
            Vuelta::Choca
        );
        assert_eq!(barra.puntas(), antes);
    }
}
