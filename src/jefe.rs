//! El jefe final: vuela sobre el laberinto y busca al jugador con la mirada, que alumbra lo
//! que ve como una linterna.

use crate::atencion::Atencion;
use crate::config::Config;
use crate::enemigos::{Jugador, se_ven};
use crate::mates::*;
use crate::solido::{Forma, Solido};
use crate::tablero::Tablero;

/// Lo que mide del centro a las puntas largas, y la parte en la que se le acierta.
pub const RADIO_JEFE: f32 = 1.5;
pub const IMPACTO_JEFE: f32 = 1.1;
/// Lo que vuela por encima de los bloques.
const SOBRE_LOS_BLOQUES: f32 = 2.6;
/// Radianes por segundo que gira la mirada al buscar, y al seguir algo.
const GIRO_BUSCANDO: f32 = 0.9;
const GIRO_SIGUIENDO: f32 = 1.6;
/// Segundos que tarda en disparar desde que ve al jugador: da tiempo a esconderse.
const REACCION: f32 = 0.9;
/// Segundos que vigila donde lo vio, o de donde le vino un disparo.
const VIGILAR: f32 = 5.0;
/// Distancia a la que se queda de lo que mira.
const CERCA: f32 = 5.0;
/// Lo lejos del jugador que pasa al buscarlo, y segundos que va hacia un sitio como mucho.
const RODEO: f32 = 13.0;
const CAMBIAR: f32 = 9.0;
/// Huecos por segundo que gana o pierde en un segundo.
const EMPUJE: f32 = 4.0;

pub struct Jefe {
    pub solido: Solido,
    pub centro: V3,
    /// Hacia dónde mira.
    pub foco: V3,
    /// Coseno de lo que se abre la mirada a cada lado, y hasta dónde llega.
    pub coseno: f32,
    pub vision: f32,
    pub ve: bool,
    pub atencion: Atencion,
    /// Si lo ha descubierto en este instante.
    pub sorprendido: bool,
    /// Lo que vigila, y los segundos que le quedan.
    alerta: Option<(V3, f32)>,
    /// Impactos que aguanta todavía, y los del principio.
    pub vida: usize,
    pub total: usize,
    pub color: u32,
    pub dano: usize,
    rapidez: f32,
    cadencia: f32,
    espera: f32,
    marcha: [f32; 2],
    destino: [f32; 2],
    cambiar: f32,
    reloj: f32,
}

fn separacion(a: [f32; 2], b: [f32; 2]) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

/// Gira una dirección hacia otra, como mucho un ángulo.
pub fn girar_hacia(de: V3, a: V3, maximo: f32) -> V3 {
    let eje = vectorial(de, a);
    let angulo = largo(eje).atan2(escalar(de, a));
    // Justo al revés no hay un eje: vale cualquiera de pie.
    let eje = if largo(eje) < 1e-4 {
        [0.0, 1.0, 0.0]
    } else {
        unitario(eje)
    };
    unitario(Giro::new(eje, angulo.min(maximo)).girar(de))
}

impl Jefe {
    pub fn new(config: &Config, tablero: &Tablero, azar: &mut Azar) -> Self {
        // Empieza en la esquina que toque, lejos de la salida.
        let [x, z] = [tablero.columnas, tablero.filas].map(|total| {
            let lado = if azar.parte() < 0.5 { 0.1 } else { 0.9 };
            total as f32 * lado
        });
        let alto = config.altura_bloques.max(config.altura_muros) + SOBRE_LOS_BLOQUES;
        let inicio = tablero.inicio();
        let foco = unitario([inicio[0] - x, -alto, inicio[1] - z]);
        Self {
            solido: Solido::new(Forma::gran_icosaedro_estrellado(), RADIO_JEFE),
            centro: [x, alto, z],
            foco,
            coseno: (config.foco_jefe.to_radians() / 2.0).cos(),
            vision: config.vision_jefe,
            ve: false,
            atencion: Atencion::NINGUNA,
            sorprendido: false,
            alerta: None,
            vida: config.vida_jefe,
            total: config.vida_jefe,
            color: config.color_jefe,
            dano: config.dano_jefe,
            rapidez: config.velocidad_jefe,
            cadencia: config.espera_jefe,
            espera: 0.0,
            marcha: [0.0; 2],
            destino: inicio,
            cambiar: CAMBIAR,
            reloj: 0.0,
        }
    }

    pub fn sitio(&self) -> [f32; 2] {
        [self.centro[0], self.centro[2]]
    }

    /// Si está pendiente de un sitio, aunque no vea al jugador.
    pub fn alerta(&self) -> bool {
        self.alerta.is_some()
    }

    /// Lo cargado que está el disparo, de 0 a 1.
    pub fn carga(&self) -> f32 {
        if self.ve {
            1.0 - (self.espera / self.cadencia).clamp(0.0, 1.0)
        } else {
            0.0
        }
    }

    /// Si un punto cae dentro de su mirada, sin nada en medio.
    pub fn alcanza(&self, tablero: &Tablero, punto: V3) -> bool {
        let hasta = resta(punto, self.centro);
        let lejos = largo(hasta);
        lejos <= self.vision
            && escalar(hasta, self.foco) >= self.coseno * lejos
            && se_ven(tablero, self.centro, punto)
    }

    /// Pierde la pista del jugador.
    pub fn olvidar(&mut self) {
        (self.ve, self.alerta) = (false, None);
        self.cambiar = 0.0;
    }

    /// Recibe un disparo que viene de un sitio, y se vuelve hacia él. Devuelve las puntas que
    /// pierde: van cayendo a medida que se queda sin vida.
    pub fn herir(&mut self, impactos: usize, rumbo: V3, tirador: V3) -> Vec<(V3, V3)> {
        self.vida = self.vida.saturating_sub(impactos);
        self.alerta = Some((tirador, VIGILAR));
        let quedan = (self.vida * self.solido.total()).div_ceil(self.total);
        let sobran = self.solido.quedan().saturating_sub(quedan);
        (0..sobran)
            .map_while(|_| self.solido.perder(por(rumbo, -1.0)))
            .collect()
    }

    /// Devuelve si dispara.
    pub fn avanzar(
        &mut self,
        segundos: f32,
        tablero: &Tablero,
        jugador: Option<Jugador>,
        azar: &mut Azar,
    ) -> bool {
        self.reloj += segundos;
        self.espera = (self.espera - segundos).max(0.0);
        let veia = self.ve;
        self.ve = jugador.is_some_and(|j| self.alcanza(tablero, j.centro));
        if let (true, Some(j)) = (self.ve, jugador) {
            self.alerta = Some((j.centro, VIGILAR));
            if !veia {
                self.espera = self.espera.max(REACCION);
            }
        } else if let Some((_, falta)) = &mut self.alerta {
            *falta -= segundos;
            if *falta <= 0.0 {
                self.olvidar();
            }
        }
        self.sorprendido = self.atencion.avanzar(segundos, self.ve);
        self.volar(segundos, tablero, jugador, azar);
        self.mirar(segundos);
        self.solido.girar([0.3, 1.0, 0.1], 0.5 * segundos);
        let dispara = self.ve && self.espera == 0.0;
        if dispara {
            self.espera = self.cadencia;
        }
        dispara
    }

    fn volar(
        &mut self,
        segundos: f32,
        tablero: &Tablero,
        jugador: Option<Jugador>,
        azar: &mut Azar,
    ) {
        let sitio = self.sitio();
        let parar = if let Some(([x, _, z], _)) = self.alerta {
            self.destino = [x, z];
            CERCA
        } else {
            self.cambiar -= segundos;
            if self.cambiar <= 0.0 || separacion(self.destino, sitio) < 1.5 {
                self.cambiar = CAMBIAR;
                // Da vueltas cerca de él sin saber dónde está; si no hay a quién buscar,
                // por cualquier parte.
                let lados = [tablero.columnas, tablero.filas].map(|n| n as f32);
                self.destino = [0, 1].map(|i| {
                    let parte = azar.parte();
                    let nuevo = match jugador {
                        Some(j) => j.sitio[i] + (parte * 2.0 - 1.0) * RODEO,
                        None => parte * lados[i],
                    };
                    nuevo.clamp(1.0, lados[i] - 1.0)
                });
            }
            0.5
        };
        let falta = separacion(self.destino, sitio);
        let rapidez = self.rapidez * ((falta - parar) / 1.5).clamp(0.0, 1.0);
        for (i, eje) in [0, 2].into_iter().enumerate() {
            let quiere = (self.destino[i] - sitio[i]) / falta.max(1e-3) * rapidez;
            let cambio = EMPUJE * segundos;
            self.marcha[i] += (quiere - self.marcha[i]).clamp(-cambio, cambio);
            self.centro[eje] += self.marcha[i] * segundos;
        }
    }

    fn mirar(&mut self, segundos: f32) {
        let (blanco, giro) = if let Some((sitio, _)) = self.alerta {
            // Si ya no lo ve, repasa los alrededores.
            let vaiven = if self.ve { 0.0 } else { 1.4 };
            let [x, y, z] = sitio;
            let (a, b) = ((self.reloj * 1.7).sin(), (self.reloj * 1.1).cos());
            ([x + a * vaiven, y, z + b * vaiven], GIRO_SIGUIENDO)
        } else {
            // Barre el suelo por delante, de lado a lado.
            let [x, z] = [0, 1].map(|i| self.destino[i] - self.sitio()[i]);
            let angulo = x.atan2(-z) + 1.1 * (self.reloj * 0.7).sin();
            let lejos = 6.0 + 3.0 * (self.reloj * 0.43).sin();
            let [dx, dz] = crate::mundo::hacia(angulo);
            let [x, _, z] = self.centro;
            ([x + dx * lejos, 0.0, z + dz * lejos], GIRO_BUSCANDO)
        };
        let quiere = unitario(resta(blanco, self.centro));
        self.foco = girar_hacia(self.foco, quiere, giro * segundos);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    fn tablero(mapa: &str) -> (Config, Tablero) {
        let config = Config {
            columnas: 41,
            filas: 41,
            ..Config::default()
        };
        let tablero = Tablero::new(&config, Some(mapa)).unwrap();
        (config, tablero)
    }

    fn en(sitio: [f32; 2]) -> Jugador {
        let centro = [sitio[0], 0.3, sitio[1]];
        Jugador { sitio, centro }
    }

    /// Un jefe parado en un sitio y mirando a un punto del suelo.
    fn mirando(config: &Config, t: &Tablero, [x, z]: [f32; 2], punto: V3) -> Jefe {
        let mut jefe = Jefe::new(config, t, &mut Azar::new());
        (jefe.centro[0], jefe.centro[2]) = (x, z);
        jefe.foco = unitario(resta(punto, jefe.centro));
        jefe
    }

    #[test]
    fn solo_ve_lo_que_alumbra_y_los_muros_lo_tapan() {
        let (config, t) = tablero("");
        let jefe = mirando(&config, &t, [20.5, 20.5], [26.5, 0.3, 20.5]);
        assert!(jefe.alcanza(&t, [26.5, 0.3, 20.5]));
        // A su espalda, justo debajo o a un lado no ve nada.
        for [x, z] in [[14.5, 20.5], [20.5, 20.5], [26.5, 26.5]] {
            assert!(!jefe.alcanza(&t, [x, 0.3, z]), "{x} {z}");
        }
        // Pegado detrás de un muro no se le ve; algo más lejos, sí.
        let (config, t) = tablero("26,1-41");
        let jefe = mirando(&config, &t, [20.5, 20.5], [27.0, 0.3, 20.5]);
        assert!(!jefe.alcanza(&t, [26.4, 0.3, 20.5]));
        assert!(!jefe.alcanza(&t, [27.0, 0.3, 20.5]));
        assert!(jefe.alcanza(&t, [29.5, 0.3, 20.5]) || jefe.coseno > 0.9);
    }

    #[test]
    fn dispara_cada_dos_segundos_con_un_margen_para_esconderse() {
        let (config, t) = tablero("");
        let mut jefe = mirando(&config, &t, [20.5, 20.5], [26.5, 0.3, 20.5]);
        let mut azar = Azar::new();
        let mut tiros = Vec::new();
        for i in 0..60 * 8 {
            if jefe.avanzar(DT, &t, Some(en([26.5, 20.5])), &mut azar) {
                tiros.push(i as f32 * DT);
            }
            assert!(jefe.ve);
        }
        assert!((tiros[0] - REACCION).abs() < 0.05, "{tiros:?}");
        assert_eq!(tiros.len(), 4);
        for par in tiros.windows(2) {
            assert!((par[1] - par[0] - 2.0).abs() < 0.05, "{tiros:?}");
        }
    }

    #[test]
    fn busca_al_jugador_volando_por_encima_de_todo_y_acaba_encontrandolo() {
        let (config, t) = tablero("b5-12,7-12 v6-7,1-6 1-30,15");
        let mut azar = Azar::new();
        let mut encontrado = 0;
        for _ in 0..10 {
            let mut jefe = Jefe::new(&config, &t, &mut azar);
            let alto = jefe.centro[1];
            assert!(alto - RADIO_JEFE > config.altura_bloques);
            for _ in 0..60 * 120 {
                let antes = jefe.sitio();
                jefe.avanzar(DT, &t, Some(en([20.5, 20.5])), &mut azar);
                assert_eq!(jefe.centro[1], alto);
                assert!(separacion(antes, jefe.sitio()) <= config.velocidad_jefe * DT * 1.45);
                assert!(jefe.sitio().iter().all(|c| (0.0..=41.0).contains(c)));
                assert!((largo(jefe.foco) - 1.0).abs() < 1e-3);
                if jefe.ve {
                    encontrado += 1;
                    break;
                }
            }
        }
        assert!(encontrado >= 8, "{encontrado}");
    }

    #[test]
    fn un_disparo_lo_hace_volverse_y_las_puntas_caen_con_la_vida() {
        let (config, t) = tablero("");
        let mut jefe = mirando(&config, &t, [20.5, 20.5], [14.5, 0.3, 20.5]);
        let (yo, mut azar) = (en([27.5, 20.5]), Azar::new());
        assert!(!jefe.avanzar(DT, &t, Some(yo), &mut azar) && !jefe.ve);
        jefe.herir(1, [0.0, 1.0, 0.0], yo.centro);
        let mut pasos = 0;
        while !jefe.ve {
            jefe.avanzar(DT, &t, Some(yo), &mut azar);
            pasos += 1;
            assert!(pasos < 60 * 4);
        }
        let puntas = jefe.solido.total();
        jefe.herir(config.vida_jefe / 2 - 1, [0.0, 1.0, 0.0], yo.centro);
        assert_eq!(
            (jefe.vida, jefe.solido.quedan()),
            (config.vida_jefe / 2, puntas / 2)
        );
        jefe.herir(9999, [0.0, 1.0, 0.0], yo.centro);
        assert_eq!((jefe.vida, jefe.solido.quedan()), (0, 0));
        // Sin nadie a quien buscar pierde la pista.
        jefe.olvidar();
        assert!(!jefe.alerta() && !jefe.avanzar(DT, &t, None, &mut azar));
    }
}
