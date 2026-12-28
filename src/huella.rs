//! La luz que el icosaedro y los enemigos dejan en los cuadritos del suelo por los que pasan y en
//! los que tienen alrededor.

use crate::tablero::{CUERPO, Cuadro, Tablero};

/// Segundos que tarda en encenderse un cuadrito.
const ENCENDERSE: f32 = 0.12;
/// Huecos sobre el suelo a los que ya no lo alumbran.
const DESPEGADO: f32 = 1.2;
/// Lo que puede cambiar la altura del suelo sin que la luz se corte, y en una rampa.
const DESNIVEL: f32 = 0.3;
const DESNIVEL_RAMPA: f32 = 1.8;
/// Lo que se avanza de una vez al mirar si la luz llega.
const PASO: f32 = 0.12;

/// Algo que alumbra el suelo.
pub struct Foco {
    pub sitio: [f32; 2],
    pub pies: f32,
    pub color: u32,
}

pub struct Huella {
    /// Cuadritos por hueco, y los que hay a lo ancho y a lo largo.
    cuadritos: usize,
    lados: [usize; 2],
    /// Huecos a los que llega cada foco, y segundos que tarda en apagarse del todo un cuadrito.
    alcance: f32,
    apagarse: f32,
    /// La luz de cada cuadrito, de 0 a 1, y su color: 1 en el centro y 0 donde acaba.
    luces: Vec<(f32, u32)>,
    /// La que le toca en este instante.
    pide: Vec<(f32, u32)>,
    /// Los que están encendidos.
    encendidos: Vec<usize>,
}

/// El trozo de tablero en el que hay luz, por filas: rojo, verde, azul y fuerza.
pub struct Ventana {
    pub desde: [usize; 2],
    pub lados: [usize; 2],
    pub datos: Vec<u8>,
}

impl Huella {
    pub fn new(tablero: &Tablero, cuadritos: usize, alcance: f32, apagarse: f32) -> Self {
        let lados = [tablero.columnas, tablero.filas].map(|huecos| huecos * cuadritos);
        let total = lados[0] * lados[1];
        Self {
            cuadritos,
            lados,
            alcance,
            apagarse,
            luces: vec![(0.0, 0); total],
            pide: vec![(0.0, 0); total],
            encendidos: Vec::new(),
        }
    }

    pub fn avanzar(
        &mut self,
        segundos: f32,
        tablero: &Tablero,
        focos: impl IntoIterator<Item = Foco>,
    ) {
        for foco in focos {
            let suelo = tablero.tope(foco.sitio, CUERPO);
            let cerca = 1.0 - ((foco.pies - suelo) / DESPEGADO).clamp(0.0, 1.0);
            if cerca > 0.0 {
                self.alumbrar(tablero, &foco, suelo, cerca);
            }
        }
        let (luces, pide) = (&mut self.luces, &mut self.pide);
        let apagarse = self.apagarse;
        self.encendidos.retain(|i| {
            let (quiere, color) = std::mem::take(&mut pide[*i]);
            let luz = &mut luces[*i];
            if quiere >= luz.0 {
                *luz = ((luz.0 + segundos / ENCENDERSE).min(quiere), color);
            } else {
                luz.0 = (luz.0 - segundos / apagarse).max(quiere);
            }
            luz.0 > 0.0
        });
    }

    /// Pide luz para los cuadritos a los que llega un foco, que está sobre un suelo de esa altura.
    /// No pasa a través de los muros, ni sube ni baja a otra altura si no es por una rampa.
    fn alumbrar(&mut self, tablero: &Tablero, foco: &Foco, suelo: f32, fuerza: f32) {
        let (d, divisiones) = (self.cuadritos as f32, tablero.divisiones as f32);
        let ([x, z], alcance) = (foco.sitio, self.alcance);
        let tramo = |c: f32, total: usize| {
            let desde = ((c - alcance) * d).floor().max(0.0) as usize;
            let hasta = ((c + alcance) * d).ceil().max(0.0) as usize;
            desde..hasta.min(total)
        };
        let sigue = |x: f32, z: f32| {
            let Some(altura) = tablero.altura(x, z) else {
                return false;
            };
            let cuadro = tablero.cuadro((x * divisiones) as usize, (z * divisiones) as usize);
            let cabe = if matches!(cuadro, Cuadro::Rampa(_)) {
                DESNIVEL_RAMPA
            } else {
                DESNIVEL
            };
            (altura - suelo).abs() <= cabe
        };
        for f in tramo(z, self.lados[1]) {
            for c in tramo(x, self.lados[0]) {
                let [a, b] = [c, f].map(|c| (c as f32 + 0.5) / d);
                let lejos = (a - x).hypot(b - z);
                let i = f * self.lados[0] + c;
                let luz = fuerza * (1.0 - lejos / alcance);
                // Si ya le llega más de otro, no hace falta mirar.
                if luz <= self.pide[i].0 {
                    continue;
                }
                let pasos = (lejos / PASO).ceil().max(1.0) as usize;
                let llega = (1..=pasos).rev().all(|i| {
                    let parte = i as f32 / pasos as f32;
                    sigue(x + (a - x) * parte, z + (b - z) * parte)
                });
                if llega {
                    if self.pide[i].0 == 0.0 && self.luces[i].0 == 0.0 {
                        self.encendidos.push(i);
                    }
                    self.pide[i] = (luz, foco.color);
                }
            }
        }
    }

    pub fn ventana(&self) -> Ventana {
        let sitio = |i: usize| [i % self.lados[0], i / self.lados[0]];
        let Some(uno) = self.encendidos.first() else {
            return Ventana {
                desde: [0; 2],
                lados: [1; 2],
                datos: vec![0; 4],
            };
        };
        let (mut desde, mut hasta) = (sitio(*uno), sitio(*uno));
        for i in &self.encendidos {
            let [x, z] = sitio(*i);
            desde = [desde[0].min(x), desde[1].min(z)];
            hasta = [hasta[0].max(x), hasta[1].max(z)];
        }
        let lados = [0, 1].map(|i| hasta[i] - desde[i] + 1);
        let mut datos = vec![0; lados[0] * lados[1] * 4];
        for i in &self.encendidos {
            let ([x, z], (luz, color)) = (sitio(*i), self.luces[*i]);
            let [_, r, g, b] = color.to_be_bytes();
            let n = ((z - desde[1]) * lados[0] + x - desde[0]) * 4;
            datos[n..n + 4].copy_from_slice(&[r, g, b, (luz * 255.0).round() as u8]);
        }
        Ventana {
            desde,
            lados,
            datos,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;

    const DT: f32 = 1.0 / 60.0;

    fn tablero(mapa: &str) -> Tablero {
        let config = Config {
            columnas: 11,
            filas: 11,
            ..Config::default()
        };
        Tablero::new(&config, Some(mapa)).unwrap()
    }

    fn foco(sitio: [f32; 2], pies: f32, color: u32) -> Foco {
        Foco { sitio, pies, color }
    }

    fn encendida(tablero: &Tablero, sitio: [f32; 2], pies: f32) -> Huella {
        let mut huella = Huella::new(tablero, 5, 2.1, 1.3);
        huella.avanzar(1.0, tablero, [foco(sitio, pies, 0)]);
        huella
    }

    fn luz(h: &Huella, x: usize, z: usize) -> f32 {
        h.luces[z * h.lados[0] + x].0
    }

    #[test]
    fn alumbra_menos_cuanto_mas_lejos_y_se_apaga_poco_a_poco() {
        let t = tablero("");
        let mut huella = encendida(&t, [5.5, 5.5], 0.0);
        let fila: Vec<_> = (27..40).map(|x| luz(&huella, x, 27)).collect();
        assert!(fila[0] > 0.99 && fila[12] == 0.0);
        assert!(
            fila.windows(2).all(|p| p[0] > p[1] || p[0] == 0.0),
            "{fila:?}"
        );
        // Al irse se queda encendida un rato, cada vez menos.
        let mut antes = luz(&huella, 27, 27);
        for _ in 0..70 {
            huella.avanzar(DT, &t, []);
            let ahora = luz(&huella, 27, 27);
            assert!(ahora < antes && ahora > 0.0);
            antes = ahora;
        }
        huella.avanzar(0.3, &t, []);
        assert!(huella.encendidos.is_empty());
        assert_eq!(huella.ventana().datos, [0; 4]);
    }

    #[test]
    fn no_atraviesa_muros_ni_alumbra_desde_el_aire() {
        let t = tablero("1-11,5");
        let huella = encendida(&t, [5.5, 5.4], 0.0);
        assert!(huella.encendidos.len() > 50);
        // El muro ocupa los cuadros 20 a 24.
        assert!(huella.encendidos.iter().all(|i| i / 55 >= 25));
        let t = tablero("");
        let suelo = luz(&encendida(&t, [5.5, 5.5], 0.0), 27, 27);
        let saltando = luz(&encendida(&t, [5.5, 5.5], 0.6), 27, 27);
        assert!(saltando > 0.3 && saltando < suelo * 0.7);
        assert!(encendida(&t, [5.5, 5.5], 2.0).encendidos.is_empty());
    }

    #[test]
    fn la_ventana_lleva_cada_luz_a_su_cuadro() {
        // En una esquina, para que se recorte.
        let huella = encendida(&tablero(""), [0.5, 10.5], 0.0);
        let v = huella.ventana();
        assert_eq!(v.datos.len(), v.lados[0] * v.lados[1] * 4);
        assert_eq!((v.desde[0], v.desde[1] + v.lados[1]), (0, 55));
        let fuerza = |i: &usize| v.datos[i * 4 + 3];
        let mayor = (0..v.datos.len() / 4).max_by_key(fuerza).unwrap();
        let sitio = [mayor % v.lados[0], mayor / v.lados[0]];
        assert_eq!([sitio[0] + v.desde[0], sitio[1] + v.desde[1]], [2, 52]);
    }

    #[test]
    fn cada_cuadro_es_del_foco_que_mas_lo_alumbra() {
        let t = tablero("");
        let mut h = Huella::new(&t, 5, 2.1, 1.3);
        for _ in 0..30 {
            let focos = [
                foco([4.5, 5.5], 0.0, 0xFF0000),
                foco([6.5, 5.5], 0.0, 0x0000FF),
            ];
            h.avanzar(DT, &t, focos);
        }
        let color = |h: &Huella, x: usize| h.luces[27 * 55 + x].1;
        assert_eq!(
            [22, 25, 29, 32].map(|x| color(&h, x)),
            [0xFF0000, 0xFF0000, 0x0000FF, 0x0000FF]
        );
        // Ninguno está apuntado dos veces.
        let mut sin_repetir = h.encendidos.clone();
        sin_repetir.sort();
        sin_repetir.dedup();
        assert_eq!(sin_repetir.len(), h.encendidos.len());
        // La estela conserva el color de quien la dejó.
        h.avanzar(0.5, &t, [foco([6.5, 5.5], 0.0, 0x0000FF)]);
        assert_eq!(color(&h, 22), 0xFF0000);
        assert!(luz(&h, 22, 27) > 0.3 && luz(&h, 22, 27) < 0.7);
    }
}
