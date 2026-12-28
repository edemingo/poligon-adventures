//! Las armas del icosaedro y las ayudas que dan las dianas.

use crate::config::Config;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Arma {
    /// La de siempre: sin límite, pero gasta energía.
    Normal,
    /// Automática y muy rápida.
    Rapida,
    /// Tres proyectiles a la vez, en triángulo.
    Tridente,
    /// Lenta, y cada disparo vale por muchos.
    Canon,
}

/// En el orden de sus huecos y de sus teclas.
pub const ARMAS: [Arma; 4] = [Arma::Normal, Arma::Rapida, Arma::Tridente, Arma::Canon];

impl Arma {
    /// Como sale en la pantalla.
    pub fn nombre(self) -> &'static str {
        match self {
            Self::Normal => "Blaster",
            Self::Rapida => "Rapid fire",
            Self::Tridente => "triGun",
            Self::Canon => "Cannon",
        }
    }

    /// Ninguno se parece al de un enemigo: así se sabe de quién es cada disparo.
    pub fn color(self, config: &Config) -> u32 {
        match self {
            Self::Normal => config.color,
            Self::Rapida => 0x2EE6D6,
            Self::Tridente => 0x8CF01E,
            Self::Canon => 0xDCE4F5,
        }
    }

    /// Disparos por segundo.
    pub fn cadencia(self, config: &Config) -> f32 {
        match self {
            Self::Normal => config.cadencia,
            Self::Rapida => config.cadencia_rapida,
            Self::Tridente => config.cadencia_tridente,
            Self::Canon => config.cadencia_canon,
        }
    }

    /// Disparos que trae al recogerla.
    pub fn municion(self, config: &Config) -> usize {
        match self {
            Self::Normal => 0,
            Self::Rapida => config.municion_rapida,
            Self::Tridente => config.municion_tridente,
            Self::Canon => config.municion_canon,
        }
    }
}

/// Las armas que se tienen y lo que les queda.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Arsenal {
    pub actual: Arma,
    municion: [usize; 4],
}

impl Arsenal {
    pub fn new() -> Self {
        Self {
            actual: Arma::Normal,
            municion: [0; 4],
        }
    }

    /// Las del principio de la partida: la normal y las que diga la configuración, o todas con el
    /// truco.
    pub fn inicial(config: &Config) -> Self {
        let mut arsenal = Self::new();
        arsenal.asegurar(config);
        arsenal.completar(config);
        arsenal
    }

    /// Al empezar una serie de niveles, no se tiene menos de lo que da al principio.
    pub fn asegurar(&mut self, config: &Config) {
        for (quedan, inicio) in self.municion[1..].iter_mut().zip(config.inicio) {
            *quedan = inicio.max(*quedan);
        }
    }

    /// Con el truco, añade las armas que falten.
    pub fn completar(&mut self, config: &Config) {
        for arma in ARMAS {
            if config.todas_las_armas && !self.tiene(arma) {
                self.recoger(arma, arma.municion(config));
            }
        }
    }

    /// Los disparos que le quedan a un arma; la normal no los cuenta.
    pub fn quedan(&self, arma: Arma) -> usize {
        self.municion[arma as usize]
    }

    pub fn tiene(&self, arma: Arma) -> bool {
        arma == Arma::Normal || self.quedan(arma) > 0
    }

    pub fn recoger(&mut self, arma: Arma, disparos: usize) {
        self.municion[arma as usize] += disparos;
    }

    /// Cambia a un arma si la tiene.
    pub fn elegir(&mut self, arma: Arma) {
        if self.tiene(arma) {
            self.actual = arma;
        }
    }

    /// Pasa a la siguiente de las que tiene.
    pub fn siguiente(&mut self) {
        let desde = self.actual as usize;
        let mut otras = (1..=4).map(|i| ARMAS[(desde + i) % 4]);
        self.actual = otras.find(|a| self.tiene(*a)).unwrap_or(Arma::Normal);
    }

    /// Gasta un disparo del arma que lleva. Al acabarse, vuelve a la normal.
    pub fn gastar(&mut self) {
        let quedan = &mut self.municion[self.actual as usize];
        *quedan = quedan.saturating_sub(1);
        if !self.tiene(self.actual) {
            self.actual = Arma::Normal;
        }
    }
}

/// Lo que da una diana.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Premio {
    Salud,
    Arma(Arma),
}

pub const PREMIOS: [Premio; 4] = [
    Premio::Salud,
    Premio::Arma(Arma::Rapida),
    Premio::Arma(Arma::Tridente),
    Premio::Arma(Arma::Canon),
];

impl Premio {
    pub fn color(self, config: &Config) -> u32 {
        match self {
            Self::Salud => 0xFF4FA0,
            Self::Arma(arma) => arma.color(config),
        }
    }
}

/// Una diana con un premio dentro, o el premio si ya se ha roto.
pub struct Ayuda {
    pub sitio: [f32; 2],
    pub premio: Premio,
    pub color: u32,
    pub abierta: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solo_se_cambia_a_las_armas_que_se_tienen() {
        let mut a = Arsenal::new();
        a.siguiente();
        a.elegir(Arma::Canon);
        assert_eq!(a.actual, Arma::Normal);
        a.recoger(Arma::Tridente, 2);
        a.recoger(Arma::Canon, 1);
        let vuelta: Vec<_> = (0..3)
            .map(|_| {
                a.siguiente();
                a.actual
            })
            .collect();
        assert_eq!(vuelta, [Arma::Tridente, Arma::Canon, Arma::Normal]);
        // Al gastarla se pierde y vuelve la normal, que no se acaba.
        a.elegir(Arma::Canon);
        a.gastar();
        assert!(a.actual == Arma::Normal && !a.tiene(Arma::Canon));
        a.gastar();
        assert!(a.tiene(Arma::Normal) && a.quedan(Arma::Tridente) == 2);
        a.recoger(Arma::Tridente, 50);
        assert_eq!(a.quedan(Arma::Tridente), 52);
    }
}
