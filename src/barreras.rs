//! Lo que levantan los tetraedros: barreras que cortan el paso y losas que lanzan.

use crate::mates::*;
use crate::tablero::{CUERPO, Cuadro, Tablero};

/// Lo que mide una barrera: más alta que un salto y casi dos huecos de larga.
pub const ALTURA: f32 = 0.9;
const MEDIO_LARGO: f32 = 0.9;
/// Segundos que aguanta, y los que tarda en subir y en bajar.
const DURA: f32 = 10.0;
const SUBE: f32 = 0.25;
/// Distancia al jugador a la que sale.
const DELANTE: f32 = 1.3;

/// Barrera quieta. Solo para al jugador y a sus disparos.
pub struct Barrera {
    pub min: [f32; 2],
    pub max: [f32; 2],
    /// Altura del suelo en el que está.
    pub base: f32,
    pub edad: f32,
    pub color: u32,
}

impl Barrera {
    /// Corta el paso a quien está en `sitio` y va hacia `rumbo`. Puede no caber.
    pub fn new(tablero: &Tablero, sitio: [f32; 2], rumbo: [f32; 2], color: u32) -> Option<Self> {
        let d = tablero.divisiones as f32;
        let total = [tablero.ancho(), tablero.largo()];
        // Se pone de través, siguiendo los cuadros del suelo.
        let fondo = if rumbo[0].abs() > rumbo[1].abs() {
            0
        } else {
            1
        };
        let lado = 1 - fondo;
        let medio = [0, 1].map(|i| ((sitio[i] + rumbo[i] * DELANTE) * d).floor());
        let suelo = |c: [f32; 2]| {
            let [x, z] = c.map(|c| (c + 0.5) / d);
            tablero.altura(x, z).unwrap_or(f32::INFINITY)
        };
        // A la altura del jugador, más o menos: no al pie de un bloque en el que está subido.
        let nivel = suelo(medio);
        if (nivel - tablero.tope(sitio, CUERPO)).abs() > ALTURA {
            return None;
        }
        let libre = |n: f32| {
            let mut c = medio;
            c[lado] += n;
            if c[0] < 0.0 || c[1] < 0.0 || c[0] >= total[0] as f32 || c[1] >= total[1] as f32 {
                return false;
            }
            // Ni sobre un muro, ni sobre el jugador, ni tapando la zona segura.
            let cerca = |i: usize| sitio[i] - sitio[i].clamp(c[i] / d, (c[i] + 1.0) / d);
            let centro = tablero.centro_de(c[0] as usize, c[1] as usize);
            tablero.cuadro(c[0] as usize, c[1] as usize) != Cuadro::Muro
                && !tablero.a_salvo(centro, CUERPO)
                && (suelo(c) - nivel).abs() <= tablero.altura_obstaculo
                && cerca(0).hypot(cerca(1)) > CUERPO + 0.1
        };
        let mitad = (MEDIO_LARGO * d).round() as i32;
        if !libre(0.0) {
            return None;
        }
        let hasta = |signo: i32| {
            let cabe = (1..=mitad).take_while(|n| libre((n * signo) as f32));
            cabe.count() as f32
        };
        let (menos, mas) = (hasta(-1), hasta(1));
        let base = (-(menos as i32)..=mas as i32).map(|n| {
            let mut c = medio;
            c[lado] += n as f32;
            suelo(c)
        });
        let base = base.fold(nivel, f32::min);
        let (mut min, mut max) = (medio, medio.map(|c| c + 1.0));
        min[lado] -= menos;
        max[lado] += mas;
        Some(Self {
            min: min.map(|c| c / d),
            max: max.map(|c| c / d),
            base,
            edad: 0.0,
            color,
        })
    }

    /// Lo que levanta del suelo en el que está.
    pub fn altura(&self) -> f32 {
        ALTURA * (self.edad.min(DURA - self.edad) / SUBE).clamp(0.02, 1.0)
    }

    pub fn acabada(&self) -> bool {
        self.edad >= DURA
    }

    pub fn centro(&self) -> V3 {
        let medio = [0, 1].map(|i| (self.min[i] + self.max[i]) / 2.0);
        [medio[0], self.base + self.altura() / 2.0, medio[1]]
    }

    /// Lo que hay de un sitio a ella, en horizontal.
    pub fn separacion(&self, [x, z]: [f32; 2]) -> f32 {
        let fuera = |c: f32, i: usize| c - c.clamp(self.min[i], self.max[i]);
        fuera(x, 0).hypot(fuera(z, 1))
    }

    pub fn contiene(&self, [x, y, z]: V3, margen: f32) -> bool {
        let y = y - self.base;
        y >= -margen && y <= self.altura() + margen && self.separacion([x, z]) <= margen
    }
}

/// Losa que un tetraedro lanza contra el jugador.
pub struct Losa {
    pub sitio: V3,
    /// Hacia dónde va, en horizontal.
    pub rumbo: [f32; 2],
    /// Lo que sube por cada hueco que avanza.
    pub sube: f32,
    pub edad: f32,
    pub dano: usize,
    pub color: u32,
}

/// Medio ancho, medio alto y medio grosor.
pub const LOSA: V3 = [0.55, 0.36, 0.08];
const VELOCIDAD: f32 = 7.0;
const VUELO: f32 = 0.9;

impl Losa {
    pub fn avanzar(&mut self, segundos: f32) {
        self.edad += segundos;
        self.sitio[0] += self.rumbo[0] * VELOCIDAD * segundos;
        self.sitio[1] += self.sube * VELOCIDAD * segundos;
        self.sitio[2] += self.rumbo[1] * VELOCIDAD * segundos;
    }

    pub fn acabada(&self) -> bool {
        self.edad >= VUELO
    }

    pub fn contiene(&self, punto: V3, margen: f32) -> bool {
        let [x, y, z] = resta(punto, self.sitio);
        let [a, b] = self.rumbo;
        let de_lado = (x * -b + z * a).abs();
        let de_frente = (x * a + z * b).abs();
        de_lado < LOSA[0] + margen && y.abs() < LOSA[1] + margen && de_frente < LOSA[2] + margen
    }
}
