//! La luz que el icosaedro deja en los cuadros del suelo que pisa y en los que tiene alrededor.

use crate::tablero::{CUERPO, Cuadro, Tablero};
use std::collections::HashMap;

/// Huecos a los que llega.
const ALCANCE: f32 = 2.1;
/// Segundos que tarda en apagarse del todo un cuadro, y en encenderse.
const APAGARSE: f32 = 1.3;
const ENCENDERSE: f32 = 0.12;
/// Huecos sobre el suelo a los que ya no lo alumbra.
const DESPEGADO: f32 = 1.2;
/// Lo que puede cambiar la altura del suelo sin que la luz se corte, y en una rampa.
const DESNIVEL: f32 = 0.3;
const DESNIVEL_RAMPA: f32 = 1.8;

/// Lo que se avanza de una vez al mirar si la luz llega.
const PASO: f32 = 0.12;

pub struct Huella {
    /// La luz de cada cuadrito encendido, de 0 a 1: 1 en el centro y 0 donde acaba.
    luces: HashMap<(usize, usize), f32>,
    /// Cuadritos por hueco.
    cuadritos: usize,
}

/// El trozo de tablero en el que hay luz, por filas, de 0 a 255.
pub struct Ventana {
    pub desde: [usize; 2],
    pub lados: [usize; 2],
    pub datos: Vec<u8>,
}

impl Huella {
    pub fn new(cuadritos: usize) -> Self {
        Self {
            luces: HashMap::new(),
            cuadritos,
        }
    }

    /// `cuerpo` es el sitio del icosaedro y la altura de sus pies, si está en el tablero.
    pub fn avanzar(&mut self, segundos: f32, tablero: &Tablero, cuerpo: Option<([f32; 2], f32)>) {
        let mut pide = HashMap::new();
        if let Some((sitio, pies)) = cuerpo {
            let suelo = tablero.tope(sitio, CUERPO);
            let cerca = 1.0 - ((pies - suelo) / DESPEGADO).clamp(0.0, 1.0);
            if cerca > 0.0 {
                alrededor(tablero, self.cuadritos, sitio, suelo, |cuadro, luz| {
                    pide.insert(cuadro, luz * cerca);
                });
            }
        }
        self.luces.retain(|cuadro, luz| {
            let quiere = pide.remove(cuadro).unwrap_or(0.0);
            *luz = if quiere > *luz {
                (*luz + segundos / ENCENDERSE).min(quiere)
            } else {
                (*luz - segundos / APAGARSE).max(quiere)
            };
            *luz > 0.0
        });
        for (cuadro, quiere) in pide {
            self.luces.insert(cuadro, quiere.min(segundos / ENCENDERSE));
        }
    }

    pub fn ventana(&self) -> Ventana {
        let Some(uno) = self.luces.keys().next() else {
            return Ventana {
                desde: [0; 2],
                lados: [1; 2],
                datos: vec![0],
            };
        };
        let (mut desde, mut hasta) = ([uno.0, uno.1], [uno.0, uno.1]);
        for (x, z) in self.luces.keys() {
            desde = [desde[0].min(*x), desde[1].min(*z)];
            hasta = [hasta[0].max(*x), hasta[1].max(*z)];
        }
        let lados = [0, 1].map(|i| hasta[i] - desde[i] + 1);
        let mut datos = vec![0; lados[0] * lados[1]];
        for ((x, z), luz) in &self.luces {
            datos[(z - desde[1]) * lados[0] + x - desde[0]] = (luz * 255.0).round() as u8;
        }
        Ventana {
            desde,
            lados,
            datos,
        }
    }
}

/// Los cuadros a los que llega la luz desde un sitio, que está a la altura `suelo`. No pasa a
/// través de los muros, ni sube ni baja a otra altura si no es por una rampa.
fn alrededor(
    tablero: &Tablero,
    cuadritos: usize,
    [x, z]: [f32; 2],
    suelo: f32,
    mut pon: impl FnMut((usize, usize), f32),
) {
    let (d, divisiones) = (cuadritos as f32, tablero.divisiones as f32);
    let tramo = |c: f32, huecos: usize| {
        let desde = ((c - ALCANCE) * d).floor().max(0.0) as usize;
        let hasta = ((c + ALCANCE) * d).ceil().max(0.0) as usize;
        desde..hasta.min(huecos * cuadritos)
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
    for f in tramo(z, tablero.filas) {
        for c in tramo(x, tablero.columnas) {
            let [a, b] = [c, f].map(|c| (c as f32 + 0.5) / d);
            let lejos = (a - x).hypot(b - z);
            if lejos >= ALCANCE {
                continue;
            }
            let pasos = (lejos / PASO).ceil().max(1.0) as usize;
            let llega = (1..=pasos).rev().all(|i| {
                let parte = i as f32 / pasos as f32;
                sigue(x + (a - x) * parte, z + (b - z) * parte)
            });
            if llega {
                pon((c, f), 1.0 - lejos / ALCANCE);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;

    fn tablero(mapa: &str) -> Tablero {
        let config = Config {
            columnas: 11,
            filas: 11,
            ..Config::default()
        };
        Tablero::new(&config, Some(mapa)).unwrap()
    }

    fn encendida(tablero: &Tablero, sitio: [f32; 2], pies: f32) -> Huella {
        let mut huella = Huella::new(5);
        huella.avanzar(1.0, tablero, Some((sitio, pies)));
        huella
    }

    #[test]
    fn alumbra_menos_cuanto_mas_lejos_y_se_apaga_poco_a_poco() {
        let t = tablero("");
        let mut huella = encendida(&t, [5.5, 5.5], 0.0);
        let luz = |h: &Huella, x: usize| h.luces.get(&(x, 27)).copied().unwrap_or(0.0);
        let fila: Vec<_> = (27..40).map(|x| luz(&huella, x)).collect();
        assert!(fila[0] > 0.99 && fila[12] == 0.0);
        assert!(
            fila.windows(2).all(|p| p[0] > p[1] || p[0] == 0.0),
            "{fila:?}"
        );
        // Al irse se queda encendida un rato, cada vez menos.
        let mut antes = luz(&huella, 27);
        for _ in 0..70 {
            huella.avanzar(1.0 / 60.0, &t, None);
            let ahora = luz(&huella, 27);
            assert!(ahora < antes && ahora > 0.0);
            antes = ahora;
        }
        huella.avanzar(0.3, &t, None);
        assert!(huella.luces.is_empty());
        assert_eq!(huella.ventana().datos, [0]);
    }

    #[test]
    fn no_atraviesa_muros_ni_alumbra_desde_el_aire() {
        let t = tablero("1-11,5");
        let huella = encendida(&t, [5.5, 5.4], 0.0);
        assert!(huella.luces.len() > 50);
        // El muro ocupa los cuadros 20 a 24.
        assert!(huella.luces.keys().all(|(_, z)| *z >= 25));
        let t = tablero("");
        let suelo = encendida(&t, [5.5, 5.5], 0.0).luces[&(27, 27)];
        let saltando = encendida(&t, [5.5, 5.5], 0.6).luces[&(27, 27)];
        assert!(saltando > 0.3 && saltando < suelo * 0.7);
        assert!(encendida(&t, [5.5, 5.5], 2.0).luces.is_empty());
    }

    #[test]
    fn la_ventana_lleva_cada_luz_a_su_cuadro() {
        // En una esquina, para que se recorte.
        let huella = encendida(&tablero(""), [0.5, 10.5], 0.0);
        let v = huella.ventana();
        assert_eq!(v.datos.len(), v.lados[0] * v.lados[1]);
        assert_eq!((v.desde[0], v.desde[1] + v.lados[1]), (0, 55));
        let mayor = (0..v.datos.len()).max_by_key(|i| v.datos[*i]).unwrap();
        let sitio = [mayor % v.lados[0], mayor / v.lados[0]];
        assert_eq!([sitio[0] + v.desde[0], sitio[1] + v.desde[1]], [2, 52]);
    }
}
