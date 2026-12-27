//! Lo pendiente que está un enemigo del jugador, y la señal que lleva encima.

/// Segundos que se ve la exclamación blanca.
pub const SORPRESA: f32 = 1.1;
/// Segundos que busca al jugador después de perderlo de vista.
pub const DUDA: f32 = 5.0;
/// Segundos sin verlo que no cuentan: al rozar una esquina la señal parpadearía.
const PARPADEO: f32 = 0.25;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Senal {
    /// Una exclamación blanca: lo acaba de descubrir.
    Descubre,
    /// Una exclamación roja: lo ve y va a por él.
    Ataca,
    /// Dos interrogaciones azules: lo ha perdido de vista.
    Busca,
}

#[derive(Clone, Copy)]
pub struct Atencion {
    viendo: bool,
    /// Segundos desde que lo descubrió, y desde que lo ve o lo ha perdido.
    sorpresa: f32,
    desde: f32,
    sin_ver: f32,
}

impl Atencion {
    /// Sin saber nada del jugador.
    pub const NINGUNA: Self = Self {
        viendo: false,
        sorpresa: f32::INFINITY,
        desde: f32::INFINITY,
        sin_ver: 0.0,
    };

    /// Devuelve si lo acaba de descubrir. Encontrarlo mientras lo busca no es una sorpresa.
    pub fn avanzar(&mut self, segundos: f32, ve: bool) -> bool {
        self.sorpresa += segundos;
        self.desde += segundos;
        self.sin_ver = if ve { 0.0 } else { self.sin_ver + segundos };
        if ve && !self.viendo {
            let buscaba = self.desde < DUDA;
            (self.viendo, self.desde) = (true, 0.0);
            if !buscaba {
                self.sorpresa = 0.0;
            }
            return !buscaba;
        }
        if self.viendo && self.sin_ver > PARPADEO {
            (self.viendo, self.desde) = (false, self.sin_ver);
        }
        false
    }

    /// La señal que lleva, los segundos que hace que salió y los que le quedan.
    pub fn senal(&self) -> Option<(Senal, f32, f32)> {
        if self.viendo {
            if self.sorpresa < SORPRESA {
                // No se encoge: la roja ocupa su sitio.
                return Some((Senal::Descubre, self.sorpresa, f32::INFINITY));
            }
            let hace = self.desde.min(self.sorpresa - SORPRESA);
            return Some((Senal::Ataca, hace, f32::INFINITY));
        }
        let hace = self.desde - PARPADEO;
        (self.desde < DUDA).then_some((Senal::Busca, hace.max(0.0), DUDA - self.desde))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blanca_al_descubrir_roja_al_atacar_y_azul_cinco_segundos_al_perderlo() {
        const DT: f32 = 1.0 / 60.0;
        let mut a = Atencion::NINGUNA;
        // Pasa un tiempo viéndolo o no; devuelve las sorpresas y la señal del final.
        let mut pasa = |segundos: f32, ve: bool| {
            let veces = (segundos / DT).round() as usize;
            let sorpresas = (0..veces).filter(|_| a.avanzar(DT, ve)).count();
            (sorpresas, a.senal().map(|s| s.0))
        };
        assert_eq!(pasa(3.0, false), (0, None));
        assert_eq!(pasa(1.0, true), (1, Some(Senal::Descubre)));
        assert_eq!(pasa(0.2, true), (0, Some(Senal::Ataca)));
        assert_eq!(pasa(20.0, true), (0, Some(Senal::Ataca)));
        // Un instante sin verlo no cambia nada.
        assert_eq!(pasa(0.2, false), (0, Some(Senal::Ataca)));
        assert_eq!(pasa(0.1, true), (0, Some(Senal::Ataca)));
        assert_eq!(pasa(0.4, false), (0, Some(Senal::Busca)));
        assert_eq!(pasa(4.5, false), (0, Some(Senal::Busca)));
        // Si lo encuentra antes de olvidarlo, ataca sin sorprenderse.
        assert_eq!(pasa(0.1, true), (0, Some(Senal::Ataca)));
        assert_eq!(pasa(4.9, false), (0, Some(Senal::Busca)));
        assert_eq!(pasa(0.2, false), (0, None));
        assert_eq!(pasa(0.1, true), (1, Some(Senal::Descubre)));
    }
}
