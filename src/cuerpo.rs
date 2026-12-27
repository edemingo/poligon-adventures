//! Lo que tienen en común el jugador y los enemigos: rodar, saltar, caer y estorbarse.

use crate::mates::*;
use crate::solido::Solido;

/// Altura del salto, en huecos, y segundos que dura.
const ALTURA_SALTO: f32 = 0.6;
const TIEMPO_SALTO: f32 = 0.55;
const GRAVEDAD: f32 = 8.0 * ALTURA_SALTO / (TIEMPO_SALTO * TIEMPO_SALTO);
/// Lo más que se avanza de una vez sin mirar si hay algo.
const PASO: f32 = 0.05;
/// Lo que sube o baja como mucho en cada paso sin saltar ni caer: así se sigue una cuesta.
pub const ESCALON: f32 = 0.04;
/// Lo más cerca que están los centros de dos cuerpos.
const HOLGURA: f32 = 0.64;

/// Sitio y altura de los pies de los otros cuerpos.
pub type Obstaculos = [([f32; 2], f32)];

pub struct Cuerpo {
    pub solido: Solido,
    /// Posición sobre el tablero y altura del punto en el que se apoya.
    pub sitio: [f32; 2],
    pub pies: f32,
    subida: f32,
    en_el_aire: bool,
}

impl Cuerpo {
    pub fn new(solido: Solido, sitio: [f32; 2]) -> Self {
        Self {
            solido,
            sitio,
            pies: 0.0,
            subida: 0.0,
            en_el_aire: false,
        }
    }

    pub fn centro(&self) -> V3 {
        let [x, z] = self.sitio;
        [x, self.pies + self.solido.altura(), z]
    }

    pub fn en_el_aire(&self) -> bool {
        self.en_el_aire
    }

    /// Salta si está en el suelo.
    pub fn saltar(&mut self) -> bool {
        let puede = !self.en_el_aire;
        if puede {
            self.en_el_aire = true;
            self.subida = GRAVEDAD * TIEMPO_SALTO / 2.0;
        }
        puede
    }

    /// Un saltito de una altura, si está en el suelo.
    pub fn brincar(&mut self, altura: f32) {
        if self.saltar() {
            self.subida = (2.0 * GRAVEDAD * altura).sqrt();
        }
    }

    /// Sube o cae hasta lo que tenga debajo.
    pub fn caer(&mut self, segundos: f32, suelo: f32) {
        if !self.en_el_aire && suelo < self.pies {
            // Se ha salido de encima de algo.
            self.en_el_aire = true;
            self.subida = 0.0;
        }
        if self.en_el_aire {
            self.pies += self.subida * segundos - GRAVEDAD * segundos * segundos / 2.0;
            self.subida -= GRAVEDAD * segundos;
            if self.pies <= suelo {
                self.pies = suelo;
                self.subida = 0.0;
                self.en_el_aire = false;
            }
        }
    }

    /// Rueda ese desplazamiento, o lo que le dejen. `tope` es la altura de lo que hay en un
    /// sitio.
    pub fn mover(
        &mut self,
        paso: [f32; 2],
        segundos: f32,
        tope: impl Fn([f32; 2]) -> f32,
        otros: &Obstaculos,
    ) {
        let antes = self.sitio;
        let largo = paso[0].hypot(paso[1]);
        let veces = (largo / PASO).ceil().max(1.0);
        let lejos = |a: [f32; 2], b: [f32; 2]| (a[0] - b[0]).hypot(a[1] - b[1]);
        for _ in 0..veces as usize {
            // Cada eje por su lado: contra una pared, resbala a lo largo de ella.
            for eje in 0..2 {
                let mut nuevo = self.sitio;
                nuevo[eje] += paso[eje] / veces;
                // De otro cuerpo siempre se puede uno alejar.
                let choca = otros.iter().any(|(sitio, pies)| {
                    let d = lejos(nuevo, *sitio);
                    (pies - self.pies).abs() < 0.6 && d < HOLGURA && d < lejos(self.sitio, *sitio)
                });
                let altura = tope(nuevo);
                if !choca && altura <= self.pies + ESCALON {
                    self.sitio = nuevo;
                    if altura > self.pies || !self.en_el_aire && altura >= self.pies - ESCALON {
                        self.pies = altura;
                    }
                }
            }
        }
        let (dx, dz) = (self.sitio[0] - antes[0], self.sitio[1] - antes[1]);
        if largo > 0.0 && dx.hypot(dz) > 0.05 * largo {
            self.solido.rodar(dx, dz);
        } else {
            self.solido.asentar(segundos);
        }
    }
}
