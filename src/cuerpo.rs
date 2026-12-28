//! Lo que tienen en común el jugador y los enemigos: rodar o flotar, saltar, caer y estorbarse.

use crate::mates::*;
use crate::solido::{Solido, Triangulo};
use crate::torre::{ALTO, ALTURA, CABEZA, CANON, MEDIO_ANCHO, MEDIO_FONDO, Torre};

/// Altura del salto, en huecos, y segundos que dura.
const ALTURA_SALTO: f32 = 0.6;
const TIEMPO_SALTO: f32 = 0.55;
const GRAVEDAD: f32 = 8.0 * ALTURA_SALTO / (TIEMPO_SALTO * TIEMPO_SALTO);
/// Lo más que se avanza de una vez sin mirar si hay algo.
const PASO: f32 = 0.05;
/// Lo que sube o baja como mucho en cada paso sin saltar ni caer: así se sigue una cuesta.
pub const ESCALON: f32 = 0.04;
/// Lo que sube por una pared por cada hueco que andaría.
pub const TREPAR: f32 = 0.5;
/// La parte de su paso que tiene que ir contra la pared: de refilón, resbala a lo largo de ella.
const DE_FRENTE: f32 = 0.75;
/// Lo que queda por encima de otro cuerpo el que se le apoya encima.
const ENCIMA: f32 = 0.62;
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
    /// Si es una torre, de las que vigilan desde fuera del tablero.
    pub torre: Option<Torre>,
    /// La cara en la que se apoya, y si estaba en el aire.
    apoyo: usize,
    volaba: bool,
    /// Si está subiendo por una pared: en cuanto deja de avanzar, cae.
    trepando: bool,
    agarrado: bool,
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
            torre: None,
            apoyo: 0,
            volaba: true,
            trepando: false,
            agarrado: false,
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

    /// Una torre que flota de pie.
    pub fn vigilante(mut solido: Solido, torre: Torre, sitio: [f32; 2]) -> Self {
        if torre.eje() == 1 {
            solido.girar([0.0, 1.0, 0.0], std::f32::consts::FRAC_PI_2);
        }
        Self {
            pies: ALTURA - FLOTA,
            flota: Some(sitio[0] * 1.7 + sitio[1] * 2.3),
            torre: Some(torre),
            ..Self::new(solido, sitio)
        }
    }

    /// Lo que estorba a los demás: las torres, fuera del tablero, nada.
    pub fn estorbos(&self) -> Option<([f32; 2], f32)> {
        self.torre.is_none().then_some((self.sitio, self.pies))
    }

    /// Los centros de sus partes: uno, o varios a lo alto si es una torre.
    pub fn centros(&self) -> Vec<V3> {
        let centro = self.centro();
        if self.torre.is_none() {
            return vec![centro];
        }
        [-0.4, -0.2, 0.0, 0.2, 0.4]
            .map(|parte| suma(centro, [0.0, ALTO * parte, 0.0]))
            .to_vec()
    }

    /// Lo más alto que tiene: el centro, o el de la cabeza si es una torre.
    pub fn cabeza(&self) -> V3 {
        let alto = ALTO / 2.0 + CABEZA[1];
        let sube = self.torre.as_ref().map_or(0.0, |_| alto);
        suma(self.centro(), [0.0, sube, 0.0])
    }

    /// De dónde salen sus disparos.
    pub fn boca(&self) -> V3 {
        let canon = self.torre.as_ref().map_or([0.0; 3], |t| t.canon);
        suma(self.cabeza(), por(canon, CANON))
    }

    /// Lo más cercano a un punto de su línea central, o su centro si no es una torre.
    pub fn mas_cerca(&self, punto: V3) -> V3 {
        let [x, y, z] = self.centro();
        if self.torre.is_none() {
            return [x, y, z];
        }
        [x, punto[1].clamp(y - ALTO / 2.0, y + ALTO / 2.0), z]
    }

    /// Si algo que está en un punto lo toca. `radio` es el de los que no son torres.
    pub fn toca(&self, punto: V3, radio: f32, margen: f32) -> bool {
        let Some(torre) = &self.torre else {
            return largo(resta(punto, self.centro())) < radio + margen;
        };
        let dentro = |centro: V3, medios: V3| {
            let d = resta(punto, centro);
            (0..3).all(|i| d[i].abs() < medios[i] + margen)
        };
        let mut medios = [MEDIO_ANCHO, ALTO / 2.0, MEDIO_FONDO];
        if torre.eje() == 1 {
            medios.reverse();
        }
        dentro(self.centro(), medios) || dentro(self.cabeza(), CABEZA)
    }

    /// Pierde la cara que recibe un impacto: viene de una dirección y le ha dado en un punto.
    /// Devuelve dónde está, respecto al centro, y hacia dónde miraba.
    pub fn perder(&mut self, desde: V3, punto: V3) -> Option<(V3, V3)> {
        if self.torre.is_some() {
            self.solido.perder_cerca(resta(punto, self.centro()))
        } else {
            self.solido.perder(desde)
        }
    }

    /// Los triángulos de sus caras, cada uno en su sitio.
    pub fn triangulos(&self) -> impl Iterator<Item = Triangulo> {
        let centro = self.centro();
        self.solido.triangulos().map(move |mut t| {
            t.esquinas = t.esquinas.map(|v| suma(v, centro));
            t
        })
    }

    /// Se mece y da vueltas despacio, si es de los que flotan.
    pub fn flotar(&mut self, segundos: f32) {
        if let Some(fase) = &mut self.flota {
            *fase = (*fase + MECERSE * segundos) % std::f32::consts::TAU;
            if self.torre.is_none() {
                self.solido.girar([0.0, 1.0, 0.0], VUELTAS * segundos);
            }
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

    /// Los que ruedan suben por las paredes; los que flotan, no.
    pub fn trepa(&self) -> bool {
        self.flota.is_none()
    }

    pub fn trepando(&self) -> bool {
        self.trepando
    }

    /// Salta si está en el suelo.
    pub fn saltar(&mut self) -> bool {
        let puede = !self.en_el_aire && !self.trepando;
        if puede {
            self.en_el_aire = true;
            self.subida = GRAVEDAD * TIEMPO_SALTO / 2.0;
        }
        puede
    }

    /// Si tiene a otro justo encima, contra el que chocaría al dar un saltito.
    pub fn tapado(&self, otros: &Obstaculos) -> bool {
        let [a, b] = self.sitio;
        otros.iter().any(|([x, z], pies)| {
            (0.05..1.3).contains(&(pies - self.pies)) && (a - x).hypot(b - z) < HOLGURA
        })
    }

    /// Un saltito de una altura, si está en el suelo.
    pub fn brincar(&mut self, altura: f32) {
        if self.saltar() {
            self.subida = (2.0 * GRAVEDAD * altura).sqrt();
        }
    }

    /// La altura de lo que tiene debajo: el suelo, u otro cuerpo si le ha caído encima.
    pub fn debajo(&self, suelo: f32, otros: &Obstaculos) -> f32 {
        let [x, z] = self.sitio;
        (otros.iter())
            .filter(|(sitio, pies)| {
                self.pies > pies + ENCIMA - 0.12
                    && (sitio[0] - x).hypot(sitio[1] - z) < HOLGURA - 0.02
            })
            .map(|(_, pies)| pies + ENCIMA)
            .fold(suelo, f32::max)
    }

    /// Sube o cae hasta lo que tenga debajo.
    pub fn caer(&mut self, segundos: f32, suelo: f32) {
        if std::mem::take(&mut self.trepando) && suelo < self.pies {
            // Sigue agarrado hasta ver si avanza.
            self.agarrado = true;
            return;
        }
        if !self.en_el_aire && (self.pies..self.pies + 0.2).contains(&suelo) {
            // Quien tiene debajo se levanta.
            self.pies = suelo;
        }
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
        let agarrado = std::mem::take(&mut self.agarrado);
        // Lo que ha empujado contra una pared, y lo alta que es.
        let (mut empuje, mut pared) = ([0.0; 2], 0f32);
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
                    let sigue = !self.en_el_aire && !agarrado && altura >= self.pies - ESCALON;
                    if altura > self.pies || sigue {
                        self.pies = altura;
                    }
                } else if !choca && altura.is_finite() && paso[eje].abs() > DE_FRENTE * largo {
                    empuje[eje] += paso[eje] / veces;
                    pared = pared.max(altura);
                }
            }
        }
        if self.flota.is_some() {
            return;
        }
        let trepado = self.trepar(empuje, pared, otros);
        if agarrado && !self.trepando && self.pies > tope(self.sitio) {
            // Ha dejado de avanzar: se suelta.
            self.en_el_aire = true;
            self.subida = 0.0;
        }
        if trepado > 0.0 {
            // Rueda pared arriba.
            let fuerza = empuje[0].hypot(empuje[1]);
            self.solido
                .rodar(empuje[0] / fuerza * trepado, empuje[1] / fuerza * trepado);
            return;
        }
        let (dx, dz) = (self.sitio[0] - antes[0], self.sitio[1] - antes[1]);
        if largo > 0.0 && dx.hypot(dz) > 0.05 * largo {
            self.solido.rodar(dx, dz);
        } else {
            self.solido.asentar(segundos);
        }
    }

    /// Sube por la pared contra la que empuja. Devuelve cuánto.
    fn trepar(&mut self, empuje: [f32; 2], pared: f32, otros: &Obstaculos) -> f32 {
        let fuerza = empuje[0].hypot(empuje[1]);
        // Mientras sube de un salto no se agarra.
        if fuerza == 0.0 || self.en_el_aire && self.subida > 0.0 {
            return 0.0;
        }
        let antes = self.pies;
        let nuevo = (antes + fuerza * TREPAR).min(pared);
        // Ni se mete en quien tenga encima.
        let choca = otros.iter().any(|(sitio, pies)| {
            let d = (self.sitio[0] - sitio[0]).hypot(self.sitio[1] - sitio[1]);
            d < HOLGURA && (0.0..0.8).contains(&(pies - nuevo))
        });
        if choca {
            return 0.0;
        }
        (self.trepando, self.en_el_aire, self.subida) = (true, false, 0.0);
        self.pies = nuevo;
        self.pies - antes
    }
}
