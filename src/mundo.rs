//! Lo que pasa en la partida: rodar, saltar, disparar y romper dianas. Sin gráficos.

use crate::config::Config;
use crate::mates::*;
use crate::solido::{RADIO, Solido};
use crate::tablero::{CUERPO, Tablero};

/// Altura del salto, en huecos, y segundos que dura.
const ALTURA_SALTO: f32 = 0.6;
const TIEMPO_SALTO: f32 = 0.55;
/// Segundos que se recuerda una orden dada un poco antes de tiempo.
const RECORDAR: f32 = 0.12;
/// Lo más que se avanza de una vez sin mirar si hay algo.
const PASO: f32 = 0.05;
/// Huecos por segundo y segundos de vida de un disparo.
const VELOCIDAD_DISPARO: f32 = 18.0;
const VIDA_DISPARO: f32 = 2.5;
pub const RADIO_DIANA: f32 = 0.32;
pub const ALTURA_DIANA: f32 = 0.6;
pub const TIEMPO_DESTELLO: f32 = 0.45;

/// Lo que pide quien juega en un instante.
#[derive(Clone, Copy, Default)]
pub struct Ordenes {
    /// Hacia la derecha y hacia el frente, de -1 a 1.
    pub mover: [f32; 2],
    pub saltar: bool,
    pub disparar: bool,
    /// Ángulo hacia el que está el frente: 0 es hacia el fondo (-z).
    pub frente: f32,
    /// Punto en el que está la mira.
    pub blanco: V3,
}

pub struct Disparo {
    pub sitio: V3,
    pub rumbo: V3,
    vida: f32,
}

pub struct Destello {
    pub sitio: V3,
    /// Segundos que lleva.
    pub edad: f32,
    pub diana: bool,
}

pub struct Mundo {
    pub tablero: Tablero,
    pub solido: Solido,
    /// Posición sobre el tablero y altura del punto en el que se apoya.
    pub sitio: [f32; 2],
    pub pies: f32,
    subida: f32,
    en_el_aire: bool,
    quiere_saltar: f32,
    quiere_disparar: f32,
    velocidad: f32,
    /// Disparos que quedan, con decimales.
    energia: f32,
    capacidad: f32,
    cadencia: f32,
    recarga: f32,
    /// Segundos que faltan para poder disparar otra vez.
    espera: f32,
    pub disparos: Vec<Disparo>,
    pub dianas: Vec<[f32; 2]>,
    pub total_dianas: usize,
    pub destellos: Vec<Destello>,
    pub reloj: f32,
}

/// Vector horizontal que apunta hacia un ángulo.
pub fn hacia(angulo: f32) -> [f32; 2] {
    let (s, c) = angulo.sin_cos();
    [s, -c]
}

impl Mundo {
    pub fn new(config: &Config, tablero: Tablero) -> Self {
        let dianas = repartir(&tablero, config.dianas);
        let capacidad = config.disparos as f32;
        Self {
            solido: Solido::new(),
            sitio: tablero.inicio(),
            pies: 0.0,
            subida: 0.0,
            en_el_aire: false,
            quiere_saltar: 0.0,
            quiere_disparar: 0.0,
            velocidad: config.velocidad,
            energia: capacidad,
            capacidad,
            cadencia: config.cadencia,
            recarga: config.cadencia * (1.0 - config.recarga_lenta / 100.0),
            espera: 0.0,
            disparos: Vec::new(),
            total_dianas: dianas.len(),
            dianas,
            destellos: Vec::new(),
            reloj: 0.0,
            tablero,
        }
    }

    /// Parte de la barra de energía que está llena, de 0 a 1. Es también el brillo.
    pub fn brillo(&self) -> f32 {
        self.energia / self.capacidad
    }

    pub fn puede_disparar(&self) -> bool {
        // El margen perdona los errores de redondeo de la recarga.
        self.energia > 0.999
    }

    pub fn ganada(&self) -> bool {
        self.total_dianas > 0 && self.dianas.is_empty()
    }

    /// Centro del icosaedro.
    pub fn centro(&self) -> V3 {
        [
            self.sitio[0],
            self.pies + self.solido.altura(),
            self.sitio[1],
        ]
    }

    pub fn avanzar(&mut self, segundos: f32, ordenes: &Ordenes) {
        self.reloj += segundos;
        self.saltar(segundos, ordenes.saltar);
        self.mover(segundos, ordenes);
        self.disparar(segundos, ordenes);
        self.mover_disparos(segundos);
        for destello in &mut self.destellos {
            destello.edad += segundos;
        }
        self.destellos.retain(|d| d.edad < TIEMPO_DESTELLO);
    }

    fn saltar(&mut self, segundos: f32, pide: bool) {
        self.quiere_saltar = if pide {
            RECORDAR
        } else {
            self.quiere_saltar - segundos
        };
        let gravedad = 8.0 * ALTURA_SALTO / (TIEMPO_SALTO * TIEMPO_SALTO);
        if !self.en_el_aire && self.quiere_saltar > 0.0 {
            self.quiere_saltar = 0.0;
            self.en_el_aire = true;
            self.subida = gravedad * TIEMPO_SALTO / 2.0;
        }
        let suelo = self.tablero.tope(self.sitio, CUERPO);
        if !self.en_el_aire && suelo < self.pies {
            // Se ha salido de encima de un obstáculo.
            self.en_el_aire = true;
            self.subida = 0.0;
        }
        if self.en_el_aire {
            self.pies += self.subida * segundos - gravedad * segundos * segundos / 2.0;
            self.subida -= gravedad * segundos;
            if self.pies <= suelo {
                self.pies = suelo;
                self.subida = 0.0;
                self.en_el_aire = false;
            }
        }
    }

    fn mover(&mut self, segundos: f32, ordenes: &Ordenes) {
        let [lado, frente] = ordenes.mover;
        let largo = lado.hypot(frente);
        let antes = self.sitio;
        if largo > 0.0 {
            let ([fx, fz], [lx, lz]) = (
                hacia(ordenes.frente),
                hacia(ordenes.frente + std::f32::consts::FRAC_PI_2),
            );
            // En diagonal no se va más deprisa.
            let distancia = self.velocidad * segundos / largo;
            let paso = [
                (fx * frente + lx * lado) * distancia,
                (fz * frente + lz * lado) * distancia,
            ];
            let veces = (self.velocidad * segundos / PASO).ceil().max(1.0);
            for _ in 0..veces as usize {
                // Cada eje por su lado: contra una pared, resbala a lo largo de ella.
                for eje in 0..2 {
                    let mut nuevo = self.sitio;
                    nuevo[eje] += paso[eje] / veces;
                    if self.tablero.tope(nuevo, CUERPO) <= self.pies {
                        self.sitio = nuevo;
                    }
                }
            }
        }
        let (dx, dz) = (self.sitio[0] - antes[0], self.sitio[1] - antes[1]);
        if dx.hypot(dz) > 0.05 * self.velocidad * segundos {
            self.solido.rodar(dx, dz);
        } else {
            self.solido.asentar(segundos);
        }
    }

    fn disparar(&mut self, segundos: f32, ordenes: &Ordenes) {
        // La recarga empieza cuando ya se podría disparar otra vez: así, disparando sin
        // parar, la barra da justo para los disparos que caben en ella.
        let recargando = (segundos - self.espera).max(0.0);
        self.espera = (self.espera - segundos).max(0.0);
        self.energia = (self.energia + self.recarga * recargando).min(self.capacidad);

        self.quiere_disparar = if ordenes.disparar {
            RECORDAR
        } else {
            self.quiere_disparar - segundos
        };
        if self.quiere_disparar > 0.0 && self.espera == 0.0 && self.puede_disparar() {
            self.quiere_disparar = 0.0;
            self.energia = (self.energia - 1.0).max(0.0);
            self.espera = 1.0 / self.cadencia;
            let centro = self.centro();
            let rumbo = unitario(resta(ordenes.blanco, centro));
            self.disparos.push(Disparo {
                sitio: centro,
                rumbo,
                vida: VIDA_DISPARO,
            });
        }
    }

    fn mover_disparos(&mut self, segundos: f32) {
        let pasos = (VELOCIDAD_DISPARO * segundos / PASO).ceil().max(1.0) as usize;
        let paso = VELOCIDAD_DISPARO * segundos / pasos as f32;
        let (tablero, dianas, destellos) = (&self.tablero, &mut self.dianas, &mut self.destellos);
        self.disparos.retain_mut(|d| {
            d.vida -= segundos;
            for _ in 0..pasos {
                d.sitio = suma(d.sitio, por(d.rumbo, paso));
                let [x, y, z] = d.sitio;
                let tocada = (dianas.iter()).position(|[a, b]| {
                    largo(resta(d.sitio, [*a, ALTURA_DIANA, *b])) < RADIO_DIANA + 0.08
                });
                let choca = tablero.altura(x, z).is_some_and(|altura| y <= altura);
                if tocada.is_some() || choca {
                    let sitio = match tocada {
                        Some(i) => {
                            let [x, z] = dianas.remove(i);
                            [x, ALTURA_DIANA, z]
                        }
                        // Un paso atrás, para que el destello no quede dentro del muro.
                        None => suma(d.sitio, por(d.rumbo, -paso)),
                    };
                    destellos.push(Destello {
                        sitio,
                        edad: 0.0,
                        diana: tocada.is_some(),
                    });
                    return false;
                }
            }
            d.vida > 0.0
        });
    }
}

/// Coloca las dianas en huecos a los que se puede llegar, lejos de la salida y separadas.
fn repartir(tablero: &Tablero, cuantas: usize) -> Vec<[f32; 2]> {
    let llega = tablero.alcanzables();
    let mitad = tablero.divisiones / 2;
    let mut sitios = Vec::new();
    for f in 0..tablero.filas {
        for c in 0..tablero.columnas {
            let (x, z) = (
                c * tablero.divisiones + mitad,
                f * tablero.divisiones + mitad,
            );
            let sitio = [c as f32 + 0.5, f as f32 + 0.5];
            let [a, b] = tablero.inicio();
            if llega[z * tablero.ancho() + x] && (sitio[0] - a).hypot(sitio[1] - b) >= 1.5 {
                sitios.push(sitio);
            }
        }
    }
    Azar::new().barajar(&mut sitios);
    sitios.truncate(cuantas);
    if sitios.len() < cuantas {
        eprintln!("aviso: solo caben {} dianas de {cuantas}", sitios.len());
    }
    sitios
}

/// Hasta dónde se puede alejar la cámara de un punto sin que un muro la tape.
pub fn despejado(tablero: &Tablero, desde: V3, rumbo: V3, distancia: f32) -> f32 {
    let mut d = RADIO;
    while d < distancia {
        let [x, y, z] = suma(desde, por(rumbo, d));
        if tablero.altura(x, z).is_some_and(|altura| y < altura + 0.1) {
            return (d - 0.1).max(RADIO);
        }
        d += PASO;
    }
    distancia
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::{FRAC_PI_2, FRAC_PI_4};

    const DT: f32 = 1.0 / 60.0;

    fn mundo(mapa: &str) -> Mundo {
        let config = Config {
            columnas: 11,
            filas: 11,
            dianas: 0,
            ..Config::default()
        };
        let tablero = Tablero::new(&config, Some(mapa)).unwrap();
        Mundo::new(&config, tablero)
    }

    fn pasar(m: &mut Mundo, segundos: f32, ordenes: Ordenes) {
        for _ in 0..(segundos / DT).round() as usize {
            m.avanzar(DT, &ordenes);
        }
    }

    fn cerca(a: [f32; 2], b: [f32; 2]) {
        assert!((a[0] - b[0]).hypot(a[1] - b[1]) < 0.02, "{a:?} no es {b:?}");
    }

    #[test]
    fn el_frente_lo_marca_la_mira() {
        for (mover, frente, llega) in [
            ([0.0, 1.0], 0.0, [5.5, 3.5]),
            ([0.0, 1.0], FRAC_PI_2, [7.5, 5.5]),
            ([1.0, 0.0], 0.0, [7.5, 5.5]),
            ([-1.0, 0.0], FRAC_PI_2, [5.5, 3.5]),
            // Las diagonales van a la misma velocidad.
            ([1.0, 1.0], 0.0, [6.914, 4.086]),
            ([1.0, 1.0], -FRAC_PI_4, [5.5, 3.5]),
        ] {
            let mut m = mundo("");
            pasar(
                &mut m,
                0.5,
                Ordenes {
                    mover,
                    frente,
                    ..Default::default()
                },
            );
            cerca(m.sitio, llega);
        }
    }

    #[test]
    fn los_muros_paran_y_en_diagonal_se_resbala() {
        let mut m = mundo("1-11,4");
        pasar(
            &mut m,
            1.0,
            Ordenes {
                mover: [1.0, 1.0],
                ..Default::default()
            },
        );
        assert!((m.sitio[1] - 4.3).abs() < 0.05, "{:?}", m.sitio);
        assert!((m.sitio[0] - 5.5 - 4.0 / 2f32.sqrt()).abs() < 0.05);
        // Tampoco se sale del tablero.
        let mut m = mundo("");
        pasar(
            &mut m,
            5.0,
            Ordenes {
                mover: [1.0, 0.0],
                ..Default::default()
            },
        );
        assert!((m.sitio[0] - 10.7).abs() < 0.05);
    }

    #[test]
    fn salta_los_obstaculos_pero_no_los_muros() {
        for (mapa, saltando, pasa) in [
            ("o1-11,4.3", false, false),
            ("o1-11,4.3", true, true),
            ("1-11,4.3", true, false),
        ] {
            let mut m = mundo(mapa);
            for i in 0..90 {
                let saltar = saltando && i % 6 == 0;
                m.avanzar(
                    DT,
                    &Ordenes {
                        mover: [0.0, 1.0],
                        saltar,
                        ..Default::default()
                    },
                );
            }
            assert_eq!(m.sitio[1] < 3.0, pasa, "{mapa} {saltando} {:?}", m.sitio);
        }
    }

    #[test]
    fn se_puede_subir_a_un_obstaculo_y_bajar() {
        let mut m = mundo("o1-11,3-4");
        let andar = Ordenes {
            mover: [0.0, 1.0],
            ..Default::default()
        };
        pasar(&mut m, 0.15, andar);
        m.avanzar(
            DT,
            &Ordenes {
                saltar: true,
                ..andar
            },
        );
        pasar(&mut m, 0.6, andar);
        pasar(&mut m, 0.5, Ordenes::default());
        assert_eq!(m.pies, 0.25);
        pasar(&mut m, 1.0, andar);
        assert_eq!(m.pies, 0.0);
    }

    #[test]
    fn la_barra_da_para_tres_disparos_y_se_recarga_un_20_por_ciento_mas_despacio() {
        let mut m = mundo("");
        let dispara = Ordenes {
            disparar: true,
            blanco: [5.5, 50.0, 0.0],
            ..Default::default()
        };
        let mut veces = Vec::new();
        for i in 0..150 {
            let antes = m.energia;
            m.avanzar(DT, &dispara);
            if m.energia < antes - 0.5 {
                veces.push((i as f32 * DT, m.brillo()));
            }
        }
        // Tres seguidos, uno cada tercio de segundo, y el brillo baja en proporción.
        for (n, (cuando, brillo)) in veces[..3].iter().enumerate() {
            assert!((cuando - n as f32 / 3.0).abs() < 0.04, "{veces:?}");
            assert!((brillo - (2.0 - n as f32) / 3.0).abs() < 0.01, "{veces:?}");
        }
        // El cuarto espera a que se recargue uno entero: 1/3 y luego 1/(3 * 0.8) segundos.
        assert!((veces[3].0 - veces[2].0 - 0.75).abs() < 0.05, "{veces:?}");

        // Sin disparar, se llena en 3 / (3 * 0.8) segundos.
        let mut m = mundo("");
        m.energia = 0.0;
        pasar(&mut m, 1.2, Ordenes::default());
        assert!(m.brillo() < 0.98);
        pasar(&mut m, 0.1, Ordenes::default());
        assert_eq!(m.brillo(), 1.0);
    }

    #[test]
    fn el_disparo_va_a_la_mira_rompe_la_diana_y_lo_para_un_muro() {
        for (mapa, queda) in [("", 0), ("4-8,3", 1), ("o4-8,3", 0)] {
            let mut m = mundo(mapa);
            m.dianas = vec![[6.5, 1.5]];
            m.total_dianas = 1;
            let blanco = [6.5, ALTURA_DIANA, 1.5];
            m.avanzar(
                DT,
                &Ordenes {
                    disparar: true,
                    blanco,
                    ..Default::default()
                },
            );
            pasar(&mut m, 0.5, Ordenes::default());
            assert_eq!(m.dianas.len(), queda, "{mapa}");
            assert_eq!(m.ganada(), queda == 0);
            assert!(m.disparos.is_empty());
        }
    }

    #[test]
    fn reparte_las_dianas_donde_se_llega() {
        let config = Config {
            columnas: 5,
            filas: 5,
            dianas: 100,
            ..Config::default()
        };
        let tablero = Tablero::new(&config, Some("2,1-5")).unwrap();
        let m = Mundo::new(&config, tablero);
        assert!(m.dianas.iter().all(|[x, _]| *x > 2.0));
        assert!((1..15).contains(&m.dianas.len()));
    }
}
