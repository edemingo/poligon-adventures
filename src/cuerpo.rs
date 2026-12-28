//! Lo que tienen en común el jugador y los enemigos: rodar o flotar, saltar, caer y estorbarse.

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
pub const HOLGURA: f32 = 0.64;
/// Los que flotan: lo que se separa su punta del suelo, lo que sube y baja, y los radianes por
/// segundo de ese vaivén y de sus vueltas.
const FLOTA: f32 = 0.12;
const VAIVEN: f32 = 0.05;
const MECERSE: f32 = 2.4;
const VUELTAS: f32 = 1.1;

/// Sitio y altura de los pies de los otros cuerpos.
pub type Obstaculos = [([f32; 2], f32)];

pub struct Cuerpo {
    pub solido: Solido,
    /// Posición sobre el tablero y altura del punto en el que se apoya.
    pub sitio: [f32; 2],
    pub pies: f32,
    subida: f32,
    en_el_aire: bool,
    /// Si flota sobre una punta en vez de rodar: por dónde va su vaivén.
    flota: Option<f32>,
    /// La cara en la que se apoya, y si estaba en el aire.
    apoyo: usize,
    volaba: bool,
}

impl Cuerpo {
    pub fn new(solido: Solido, sitio: [f32; 2]) -> Self {
        Self {
            solido,
            sitio,
            pies: 0.0,
            subida: 0.0,
            en_el_aire: false,
            flota: None,
            apoyo: 0,
            volaba: true,
        }
    }

    /// Uno que flota de punta, sin rodar nunca.
    pub fn flotante(mut solido: Solido, sitio: [f32; 2]) -> Self {
        solido.de_punta();
        Self {
            // Cada uno a su aire.
            flota: Some(sitio[0] * 1.7 + sitio[1] * 2.3),
            ..Self::new(solido, sitio)
        }
    }

    /// Se mece y da vueltas despacio, si es de los que flotan.
    pub fn flotar(&mut self, segundos: f32) {
        if let Some(fase) = &mut self.flota {
            *fase = (*fase + MECERSE * segundos) % std::f32::consts::TAU;
            self.solido.girar([0.0, 1.0, 0.0], VUELTAS * segundos);
        }
    }

    /// La cara en la que se acaba de apoyar, si ha cambiado o si acaba de caer.
    pub fn pisa(&mut self) -> Option<usize> {
        if self.flota.is_some() {
            return None;
        }
        let (vuela, apoyo) = (self.en_el_aire, self.solido.apoyo(self.apoyo));
        let cambia = !vuela && (self.volaba || apoyo != self.apoyo);
        (self.volaba, self.apoyo) = (vuela, apoyo);
        cambia.then_some(apoyo)
    }

    /// Al pararse cae sobre una cara, si no flota.
    pub fn asentar(&mut self, segundos: f32) {
        if self.flota.is_none() {
            self.solido.asentar(segundos);
        }
    }

    /// Altura del centro sobre los pies.
    pub fn altura(&self) -> f32 {
        let flota = (self.flota).map_or(0.0, |fase| FLOTA + VAIVEN * fase.sin());
        self.solido.altura() + flota
    }

    pub fn centro(&self) -> V3 {
        let [x, z] = self.sitio;
        [x, self.pies + self.altura(), z]
    }

    #[cfg(test)]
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

    /// Rueda o flota ese desplazamiento, o lo que le dejen. `tope` es la altura de lo que hay en un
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
        if self.flota.is_some() {
            return;
        }
        let (dx, dz) = (self.sitio[0] - antes[0], self.sitio[1] - antes[1]);
        if largo > 0.0 && dx.hypot(dz) > 0.05 * largo {
            self.solido.rodar(dx, dz);
        } else {
            self.solido.asentar(segundos);
        }
    }
}
