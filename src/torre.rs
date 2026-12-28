//! Los ortoedros: torres que flotan de pie por fuera del tablero, una por lado, y lo vigilan yendo y
//! viniendo. Disparan con el cañón giratorio que llevan encima.

use crate::jefe::girar_hacia;
use crate::mates::*;
use crate::mundo::RADIO;
use crate::tablero::Tablero;

/// Los lados del tablero: no hay más de una en cada uno.
pub const LADOS: usize = 4;
/// Lo que mide de alto, y la mitad de lo que mide a lo largo de su lado y de fondo.
pub const ALTO: f32 = 11.16;
pub const MEDIO_ANCHO: f32 = 1.32;
pub const MEDIO_FONDO: f32 = 1.14;
/// A qué altura flota su base: cinco veces la del icosaedro.
pub const ALTURA: f32 = 5.0 * 2.0 * RADIO;
/// Lo que hay del borde del tablero a su centro, y lo que se queda de cada esquina, para no chocar con
/// la del lado de al lado.
pub const FUERA: f32 = 2.2;
const ESQUINA: f32 = 1.0;
/// La mitad de lo que mide la cabeza en la que gira el cañón, y lo que hay de su centro a la boca.
pub const CABEZA: V3 = [0.85, 0.7, 0.85];
pub const CANON: f32 = 2.7;
/// Lo que mira hacia abajo cuando no ve a nadie.
const CAIDA: f32 = -0.45;
/// Radianes que gira el cañón por segundo, y lo que se puede desviar para disparar.
const GIRO: f32 = 2.5;
const PUNTERIA: f32 = 0.02;

#[derive(Clone)]
pub struct Torre {
    /// Arriba, abajo, izquierda y derecha.
    lado: usize,
    /// Hacia dónde va por su lado: 1 o -1.
    sentido: f32,
    /// Hacia dónde apunta el cañón.
    pub canon: V3,
}

impl Torre {
    /// `parte` es por dónde de su lado empieza, de 0 a 1.
    pub fn new(lado: usize, parte: f32, tablero: &Tablero) -> (Self, [f32; 2]) {
        let mut torre = Self {
            lado,
            sentido: if parte < 0.5 { 1.0 } else { -1.0 },
            canon: [0.0; 3],
        };
        torre.canon = torre.al_frente();
        let ([ancho, largo], eje) = (medidas(tablero), torre.eje());
        let mut sitio = [
            [0.0, -FUERA],
            [0.0, largo + FUERA],
            [-FUERA, 0.0],
            [ancho + FUERA, 0.0],
        ][lado];
        let hasta = [ancho, largo][eje] - ESQUINA;
        sitio[eje] = ESQUINA + (hasta - ESQUINA) * parte;
        (torre, sitio)
    }

    /// Lo que mide desde el centro hasta cada lado, según hacia dónde esté puesta.
    pub fn medios(&self) -> V3 {
        let mut medios = [MEDIO_ANCHO, ALTO / 2.0, MEDIO_FONDO];
        if self.eje() == 1 {
            medios.reverse();
        }
        medios
    }

    /// El eje por el que va y viene.
    pub fn eje(&self) -> usize {
        self.lado / 2
    }

    /// Hacia el tablero, y algo hacia el suelo.
    fn al_frente(&self) -> V3 {
        let [x, z] = [[0.0, 1.0], [0.0, -1.0], [1.0, 0.0], [-1.0, 0.0]][self.lado];
        unitario([x, CAIDA, z])
    }

    /// Avanza por su lado. Al llegar a la esquina se da la vuelta.
    pub fn patrullar(&mut self, sitio: &mut [f32; 2], paso: f32, tablero: &Tablero) {
        let eje = self.eje();
        let hasta = medidas(tablero)[eje] - ESQUINA;
        sitio[eje] += self.sentido * paso;
        if sitio[eje] <= ESQUINA {
            self.sentido = 1.0;
        } else if sitio[eje] >= hasta {
            self.sentido = -1.0;
        }
        sitio[eje] = sitio[eje].clamp(ESQUINA, hasta);
    }

    /// Gira el cañón hacia un punto, o al frente si no hay ninguno. `desde` es el centro de la cabeza.
    /// Devuelve si ya le apunta.
    pub fn apuntar(&mut self, desde: V3, blanco: Option<V3>, segundos: f32) -> bool {
        let hacia = blanco.map_or(self.al_frente(), |b| unitario(resta(b, desde)));
        self.canon = girar_hacia(self.canon, hacia, GIRO * segundos);
        blanco.is_some() && largo(resta(self.canon, hacia)) < PUNTERIA
    }
}

fn medidas(tablero: &Tablero) -> [f32; 2] {
    [tablero.columnas as f32, tablero.filas as f32]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;

    #[test]
    fn va_y_viene_por_fuera_de_su_lado() {
        let config = Config {
            columnas: 11,
            filas: 15,
            ..Config::default()
        };
        let tablero = Tablero::new(&config, Some("")).unwrap();
        for lado in 0..LADOS {
            let (mut torre, mut sitio) = Torre::new(lado, 0.3, &tablero);
            let (eje, fijo) = (torre.eje(), sitio[1 - torre.eje()]);
            let (mut min, mut max) = (f32::MAX, f32::MIN);
            for _ in 0..3000 {
                torre.patrullar(&mut sitio, 0.03, &tablero);
                (min, max) = (min.min(sitio[eje]), max.max(sitio[eje]));
                assert_eq!(sitio[1 - eje], fijo);
            }
            let total = medidas(&tablero);
            assert!(fijo < -MEDIO_FONDO || fijo > total[1 - eje] + MEDIO_FONDO);
            assert_eq!([min, max], [ESQUINA, total[eje] - ESQUINA]);
            // Al frente es hacia el tablero.
            let medio = total[1 - eje] / 2.0;
            assert!(torre.canon[[2, 0][eje]] * (medio - fijo) > 0.0);
        }
    }

    #[test]
    fn el_canon_gira_hasta_apuntar() {
        let tablero = Tablero::new(&Config::default(), Some("")).unwrap();
        let (mut torre, [x, z]) = Torre::new(0, 0.5, &tablero);
        let (desde, blanco) = ([x, 15.0, z], [x + 9.0, 0.3, z + 6.0]);
        assert!(!torre.apuntar(desde, Some(blanco), 0.01));
        let mut veces = 0;
        while !torre.apuntar(desde, Some(blanco), 0.01) {
            veces += 1;
            assert!(veces < 200);
        }
        for _ in 0..200 {
            assert!(!torre.apuntar(desde, None, 0.01));
        }
        assert!(largo(resta(torre.canon, torre.al_frente())) < 1e-3);
    }
}
