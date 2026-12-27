//! Vectores, giros y azar.

use std::hash::{BuildHasher, RandomState};

pub type V3 = [f32; 3];

pub fn suma(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

pub fn resta(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub fn por(a: V3, n: f32) -> V3 {
    a.map(|c| c * n)
}

pub fn escalar(a: V3, b: V3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub fn vectorial(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

pub fn largo(a: V3) -> f32 {
    escalar(a, a).sqrt()
}

pub fn unitario(a: V3) -> V3 {
    por(a, 1.0 / largo(a).max(1e-9))
}

/// Orientación en el espacio, como cuaternión (x, y, z, w).
#[derive(Clone, Copy, Debug)]
pub struct Giro([f32; 4]);

impl Giro {
    pub const NINGUNO: Self = Self([0.0, 0.0, 0.0, 1.0]);

    /// Giro alrededor de un eje unitario.
    pub fn new(eje: V3, angulo: f32) -> Self {
        let (s, c) = (angulo / 2.0).sin_cos();
        Self([eje[0] * s, eje[1] * s, eje[2] * s, c])
    }

    /// Este giro y, después, el otro.
    pub fn luego(self, otro: Self) -> Self {
        let ([bx, by, bz, bw], [ax, ay, az, aw]) = (self.0, otro.0);
        let q = [
            aw * bx + ax * bw + ay * bz - az * by,
            aw * by - ax * bz + ay * bw + az * bx,
            aw * bz + ax * by - ay * bx + az * bw,
            aw * bw - ax * bx - ay * by - az * bz,
        ];
        // Los errores de redondeo se irían acumulando.
        let n = q.iter().map(|c| c * c).sum::<f32>().sqrt();
        Self(q.map(|c| c / n))
    }

    pub fn girar(self, v: V3) -> V3 {
        let [x, y, z, w] = self.0;
        let t = por(vectorial([x, y, z], v), 2.0);
        suma(suma(v, por(t, w)), vectorial([x, y, z], t))
    }
}

/// Números al azar, distintos en cada ejecución.
pub struct Azar(u64);

impl Azar {
    pub fn new() -> Self {
        Self(RandomState::new().hash_one(0) | 1)
    }

    /// Un número de 0 a `hasta`, sin incluirlo.
    pub fn menor(&mut self, hasta: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        ((self.0 >> 16) % hasta.max(1) as u64) as usize
    }

    /// Un número de 0 a 1.
    pub fn parte(&mut self) -> f32 {
        self.menor(1 << 20) as f32 / (1 << 20) as f32
    }

    /// Una dirección cualquiera, y de paso un largo de 0 a 1.
    pub fn flecha(&mut self) -> V3 {
        loop {
            let v = [0; 3].map(|_| self.parte() * 2.0 - 1.0);
            if (0.01..1.0).contains(&largo(v)) {
                return v;
            }
        }
    }

    pub fn barajar<T>(&mut self, lista: &mut [T]) {
        for i in (1..lista.len()).rev() {
            lista.swap(i, self.menor(i + 1));
        }
    }
}
