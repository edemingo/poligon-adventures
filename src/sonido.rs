//! Los sonidos: se fabrican al empezar, sin ficheros, y se mezclan en un hilo aparte.

use crate::mates::*;
use std::f32::consts::TAU;
use std::ffi::{c_char, c_int, c_long, c_uint, c_ulong, c_void};
use std::sync::mpsc::{Receiver, Sender, TryRecvError, channel};

const RITMO: usize = 48_000;
/// Instantes que se mezclan de una vez, y microsegundos que se adelanta la tarjeta: lo que
/// tarda en oírse algo.
const TROZO: usize = 256;
const ADELANTO: c_uint = 35_000;
/// Sonidos que pueden oírse a la vez.
const VOCES: usize = 28;
/// Distancia a la que algo se oye la mitad.
const MEDIA: f32 = 9.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sonido {
    TiroNormal,
    TiroRapido,
    TiroTridente,
    TiroCanon,
    TiroEnemigo,
    TiroJefe,
    /// Un disparo contra el laberinto.
    Choque,
    /// Una cara que salta, de un enemigo, del jefe o propia.
    HiereEnemigo,
    HiereJefe,
    HierePropio,
    /// Una ayuda o una diana que se rompe.
    Rompe,
    EstallaEnemigo,
    EstallaJefe,
    EstallaPropio,
    /// Un enemigo ha descubierto al jugador.
    Alarma,
    /// El icosaedro cambia de cara de apoyo.
    Paso,
    /// Un dodecaedro estrellado que revienta: se estrella como una lámpara contra el suelo.
    Estrella,
    RecogeArma,
    RecogeSalud,
    /// Cada segundo de la cuenta atrás, y el final.
    Cuenta,
    Salida,
    /// Al superar un nivel, y al ganar la partida.
    Superado,
    Victoria,
    /// Un tetraedro que pasa flotando, y el disparo suyo que hace ir más despacio.
    Levita,
    Frena,
    /// Los enemigos que ruedan, cada uno con su paso.
    PasoOctaedro,
    PasoDodecaedro,
    PasoEstrellado,
    /// El jefe, que vuela.
    LevitaJefe,
    /// Un hexaedro que pasa flotando.
    LevitaHexaedro,
    LevitaOrtoedro,
}

use Sonido::*;

/// En el mismo orden que el enumerado.
pub const SONIDOS: [Sonido; 31] = [
    TiroNormal,
    TiroRapido,
    TiroTridente,
    TiroCanon,
    TiroEnemigo,
    TiroJefe,
    Choque,
    HiereEnemigo,
    HiereJefe,
    HierePropio,
    Rompe,
    EstallaEnemigo,
    EstallaJefe,
    EstallaPropio,
    Alarma,
    Paso,
    Estrella,
    RecogeArma,
    RecogeSalud,
    Cuenta,
    Salida,
    Superado,
    Victoria,
    Levita,
    Frena,
    PasoOctaedro,
    PasoDodecaedro,
    PasoEstrellado,
    LevitaJefe,
    LevitaHexaedro,
    LevitaOrtoedro,
];

/// Algo que ha sonado en el mundo.
#[derive(Clone, Copy, Debug)]
pub struct Suceso {
    pub sonido: Sonido,
    pub sitio: V3,
    /// Por encima de 1 suena más agudo; por debajo, más grave.
    pub tono: f32,
}

/// Lo fuerte que llega a cada oído algo que está en un sitio, con el frente en un ángulo.
pub fn oidos(yo: V3, frente: f32, sitio: V3) -> [f32; 2] {
    let hasta = resta(sitio, yo);
    let lejos = largo(hasta);
    let fuerza = 1.0 / (1.0 + (lejos / MEDIA).powi(2));
    let [fx, fz] = crate::mundo::hacia(frente);
    // De -1, a la izquierda, a 1. Lo que está muy cerca suena en el centro.
    let lado = (hasta[2] * fx - hasta[0] * fz) / lejos.max(2.0) * 0.75;
    let angulo = (lado + 1.0) * TAU / 8.0;
    [fuerza * angulo.cos(), fuerza * angulo.sin()].map(|v| v * std::f32::consts::SQRT_2)
}

// --- Fabricar los sonidos ---

/// Una onda de la que se va sumando todo lo que suena.
struct Onda {
    muestras: Vec<f32>,
    ruido: Azar,
}

impl Onda {
    fn new(segundos: f32) -> Self {
        Self {
            muestras: vec![0.0; (segundos * RITMO as f32) as usize],
            ruido: Azar::new(),
        }
    }

    /// Un tono que baja de una frecuencia a otra y se apaga. `caida` son los segundos en los
    /// que queda en un tercio; `aspereza`, de 0, una onda pura, a 1.
    fn tono(
        mut self,
        cuando: f32,
        de: f32,
        a: f32,
        caida: f32,
        fuerza: f32,
        aspereza: f32,
    ) -> Self {
        let mut fase = 0.0;
        for (i, m) in self.muestras.iter_mut().skip(desde(cuando)).enumerate() {
            let t = i as f32 / RITMO as f32;
            let frecuencia = a + (de - a) * (-t / (caida * 0.8)).exp();
            fase = (fase + frecuencia / RITMO as f32).fract();
            let pura = (fase * TAU).sin();
            // Al recortarla salen los armónicos.
            let aspera = (pura * (1.0 + 7.0 * aspereza)).tanh();
            *m += aspera * fuerza * (-t / caida).exp();
        }
        self
    }

    /// Ruido que se va oscureciendo: de dejar pasar una frecuencia a otra.
    fn soplo(mut self, cuando: f32, de: f32, a: f32, caida: f32, fuerza: f32) -> Self {
        let (mut uno, mut dos) = (0.0, 0.0);
        for (i, m) in self.muestras.iter_mut().skip(desde(cuando)).enumerate() {
            let t = i as f32 / RITMO as f32;
            let corte = a + (de - a) * (-t / caida).exp();
            let k = 1.0 - (-TAU * corte / RITMO as f32).exp();
            uno += (self.ruido.parte() * 2.0 - 1.0 - uno) * k;
            dos += (uno - dos) * k;
            // Cuanto más grave, menos se oye: se compensa.
            *m += dos * fuerza * (-t / caida).exp() / k.sqrt();
        }
        self
    }

    /// Un golpe en cristal o en metal: varios tonos que no casan entre sí.
    fn timbre(mut self, cuando: f32, tonos: &[f32], caida: f32, fuerza: f32) -> Self {
        for (i, tono) in tonos.iter().enumerate() {
            let i = i as f32;
            let parte = fuerza / (1.0 + 0.5 * i);
            self = self.tono(cuando, *tono, *tono, caida / (1.0 + 0.35 * i), parte, 0.0);
        }
        self
    }

    /// Entra y sale poco a poco, de forma que al empezar otra igual a la mitad no se nota.
    fn ola(mut self) -> Self {
        let total = self.muestras.len() as f32;
        for (i, m) in self.muestras.iter_mut().enumerate() {
            *m *= (i as f32 / total * TAU / 2.0).sin().powi(2);
        }
        self
    }

    /// La deja con un máximo, sin chasquidos al empezar ni al acabar.
    fn acabada(mut self, maximo: f32) -> Vec<f32> {
        let total = self.muestras.len();
        let (entra, sale) = (RITMO / 1000, RITMO / 40);
        for (i, m) in self.muestras.iter_mut().enumerate() {
            *m *= (i as f32 / entra as f32).min(1.0);
            *m *= ((total - 1 - i) as f32 / sale as f32).min(1.0);
        }
        let mayor = self.muestras.iter().fold(1e-6, |a: f32, b| a.max(b.abs()));
        self.muestras.iter_mut().for_each(|m| *m *= maximo / mayor);
        self.muestras
    }
}

fn desde(cuando: f32) -> usize {
    (cuando * RITMO as f32) as usize
}

const CRISTAL: [f32; 5] = [2093.0, 3170.0, 4310.0, 5630.0, 7040.0];
const METAL: [f32; 5] = [233.0, 391.0, 617.0, 941.0, 1390.0];

/// Unas notas seguidas, cada una con su octava alta para que brillen.
fn notas(segundos: f32, entre: f32, caida: f32, aspereza: f32, tonos: &[f32]) -> Onda {
    (tonos.iter().enumerate()).fold(Onda::new(segundos), |onda, (i, t)| {
        let cuando = i as f32 * entre;
        onda.tono(cuando, *t, *t, caida, 0.6, aspereza).tono(
            cuando,
            t * 2.0,
            t * 2.0,
            caida * 0.6,
            0.2,
            0.0,
        )
    })
}

fn fabricar(sonido: Sonido) -> Vec<f32> {
    match sonido {
        // Los del jugador: de agudo y corto a grave y largo, según el arma.
        TiroNormal => Onda::new(0.24)
            .tono(0.0, 1150.0, 210.0, 0.065, 0.8, 0.25)
            .soplo(0.0, 6000.0, 900.0, 0.02, 0.10)
            .acabada(0.34),
        TiroRapido => Onda::new(0.11)
            .tono(0.0, 1900.0, 620.0, 0.028, 0.8, 0.35)
            .soplo(0.0, 9000.0, 3000.0, 0.01, 0.12)
            .acabada(0.25),
        TiroTridente => Onda::new(0.36)
            .tono(0.0, 560.0, 125.0, 0.09, 0.6, 0.3)
            .tono(0.018, 700.0, 158.0, 0.09, 0.5, 0.3)
            .tono(0.036, 880.0, 198.0, 0.09, 0.5, 0.3)
            .soplo(0.0, 3000.0, 400.0, 0.05, 0.05)
            .acabada(0.40),
        TiroCanon => Onda::new(1.0)
            .tono(0.0, 230.0, 40.0, 0.24, 1.0, 0.45)
            .soplo(0.0, 3500.0, 120.0, 0.11, 0.30)
            .tono(0.0, 900.0, 110.0, 0.05, 0.4, 0.5)
            .acabada(0.75),
        // Los de los enemigos, más ásperos y apagados.
        TiroEnemigo => Onda::new(0.34)
            .tono(0.0, 520.0, 130.0, 0.11, 0.7, 0.9)
            .tono(0.0, 527.0, 134.0, 0.11, 0.5, 0.9)
            .acabada(0.34),
        TiroJefe => Onda::new(1.3)
            .tono(0.0, 330.0, 46.0, 0.32, 0.8, 0.9)
            .tono(0.0, 341.0, 48.5, 0.32, 0.7, 0.9)
            .soplo(0.0, 2500.0, 150.0, 0.25, 0.22)
            .acabada(0.75),
        Choque => Onda::new(0.16)
            .soplo(0.0, 2600.0, 300.0, 0.025, 0.4)
            .tono(0.0, 240.0, 90.0, 0.035, 0.6, 0.0)
            .acabada(0.22),
        HiereEnemigo => Onda::new(0.34)
            .timbre(0.0, &CRISTAL, 0.09, 0.5)
            .soplo(0.0, 9000.0, 2500.0, 0.02, 0.25)
            .tono(0.0, 330.0, 140.0, 0.04, 0.4, 0.2)
            .acabada(0.36),
        HiereJefe => Onda::new(0.8)
            .timbre(0.0, &METAL, 0.26, 0.6)
            .soplo(0.0, 5000.0, 700.0, 0.03, 0.25)
            .acabada(0.42),
        // El propio, más grave: no se confunde con acertar.
        HierePropio => Onda::new(0.55)
            .tono(0.0, 190.0, 60.0, 0.13, 1.0, 0.4)
            .timbre(0.0, &CRISTAL.map(|t| t * 0.55), 0.12, 0.35)
            .soplo(0.0, 3500.0, 400.0, 0.05, 0.25)
            .acabada(0.62),
        Rompe => [0.0, 0.03, 0.07, 0.12, 0.18]
            .into_iter()
            .enumerate()
            .fold(Onda::new(0.6), |onda, (i, cuando)| {
                let agudo = [1.0, 1.31, 0.87, 1.52, 1.17][i];
                onda.timbre(cuando, &CRISTAL.map(|t| t * agudo), 0.08, 0.35)
            })
            .soplo(0.0, 9000.0, 1800.0, 0.05, 0.25)
            .acabada(0.36),
        EstallaEnemigo => Onda::new(1.1)
            .soplo(0.0, 5000.0, 160.0, 0.22, 0.6)
            .tono(0.0, 170.0, 38.0, 0.2, 0.9, 0.3)
            .timbre(0.05, &CRISTAL, 0.12, 0.12)
            .timbre(0.13, &CRISTAL.map(|t| t * 1.27), 0.1, 0.09)
            .acabada(0.62),
        // Varias seguidas, y la última es la mayor.
        EstallaJefe => [(0.0, 0.8), (0.22, 0.6), (0.4, 0.7), (0.62, 0.6), (0.9, 1.3)]
            .into_iter()
            .fold(Onda::new(3.6), |onda, (cuando, fuerza)| {
                onda.soplo(cuando, 4500.0, 110.0, 0.35 + 0.35 * cuando, 0.5 * fuerza)
                    .tono(cuando, 150.0, 31.0, 0.3 + 0.4 * cuando, 0.9 * fuerza, 0.35)
            })
            .timbre(0.9, &METAL, 1.0, 0.25)
            .acabada(0.95),
        // Dos pitidos, el segundo más agudo.
        Alarma => Onda::new(0.34)
            .tono(0.0, 830.0, 830.0, 0.035, 0.7, 0.35)
            .tono(0.0, 835.0, 835.0, 0.035, 0.4, 0.35)
            .tono(0.095, 1245.0, 1245.0, 0.06, 0.8, 0.35)
            .tono(0.095, 1252.0, 1252.0, 0.06, 0.4, 0.35)
            .acabada(0.36),
        // Un toquecito de cristal sobre piedra: corto y flojo, porque se repite mucho.
        Paso => Onda::new(0.07)
            .tono(0.0, 620.0, 260.0, 0.012, 0.8, 0.0)
            .timbre(0.0, &[1480.0, 2350.0], 0.012, 0.3)
            .soplo(0.0, 3500.0, 900.0, 0.006, 0.12)
            .acabada(0.13),
        // El golpe y una lluvia de trozos, cada vez más pequeños y espaciados.
        Estrella => (0..14)
            .fold(Onda::new(1.7), |onda, i| {
                let parte = i as f32 / 14.0;
                let agudo = [0.62, 1.31, 0.87, 1.52, 1.08][i % 5] * (0.8 + 0.5 * parte);
                let cuando = 0.02 + 1.05 * parte.powf(1.6);
                let fuerza = 0.5 * (1.0 - 0.75 * parte);
                onda.timbre(cuando, &CRISTAL.map(|t| t * agudo), 0.10, fuerza)
            })
            .soplo(0.0, 11_000.0, 1500.0, 0.14, 0.55)
            .tono(0.0, 210.0, 45.0, 0.12, 0.9, 0.4)
            .acabada(0.70),
        // Tres notas que suben deprisa.
        RecogeArma => notas(0.55, 0.055, 0.12, 0.25, &[523.3, 784.0, 1046.5]).acabada(0.40),
        // Dos, más suaves y largas.
        RecogeSalud => notas(0.8, 0.10, 0.17, 0.0, &[659.3, 987.8]).acabada(0.42),
        Cuenta => notas(0.22, 0.0, 0.05, 0.15, &[660.0]).acabada(0.38),
        Salida => notas(0.6, 0.0, 0.15, 0.15, &[1320.0]).acabada(0.45),
        Superado => notas(1.0, 0.11, 0.17, 0.2, &[523.3, 659.3, 784.0, 1046.5]).acabada(0.50),
        // Una fanfarria que acaba en un acorde.
        Victoria => notas(
            3.2,
            0.16,
            0.17,
            0.25,
            &[523.3, 523.3, 523.3, 698.5, 880.0, 784.0, 880.0],
        )
        .tono(1.12, 523.3, 523.3, 0.55, 0.5, 0.2)
        .tono(1.12, 698.5, 698.5, 0.55, 0.5, 0.2)
        .tono(1.12, 880.0, 880.0, 0.55, 0.5, 0.2)
        .tono(1.12, 1046.5, 1046.5, 0.55, 0.6, 0.2)
        .acabada(0.65),
        // Un zumbido suave que late: dos tonos casi iguales y su quinta. Más flojo que los pasitos,
        // porque no para. Los tonos encajan con los del siguiente, que empieza a 0,6 s.
        Levita => Onda::new(1.2)
            .tono(0.0, 220.0, 220.0, 1e6, 0.6, 0.0)
            .tono(0.0, 225.0, 225.0, 1e6, 0.5, 0.0)
            .tono(0.0, 330.0, 330.0, 1e6, 0.35, 0.0)
            .tono(0.0, 445.0, 445.0, 1e6, 0.2, 0.0)
            .ola()
            .acabada(0.032),
        // Un motor grande y grave que late despacio. Es áspero para que tenga armónicos: en unos
        // altavoces pequeños los graves solos no se oirían. También encaja con el siguiente.
        LevitaJefe => Onda::new(1.2)
            .tono(0.0, 70.0, 70.0, 1e6, 0.6, 0.35)
            .tono(0.0, 215.0 / 3.0, 215.0 / 3.0, 1e6, 0.3, 0.35)
            .tono(0.0, 105.0, 105.0, 1e6, 0.3, 0.2)
            .tono(0.0, 210.0, 210.0, 1e6, 0.15, 0.1)
            .ola()
            .acabada(0.10),
        // Un transformador eléctrico: más grave que el tetraedro, algo áspero y con un temblor
        // rápido. También encaja con el siguiente.
        // Como las máquinas de un barco.
        LevitaOrtoedro => Onda::new(1.2)
            .tono(0.0, 82.0, 82.0, 1e6, 0.7, 0.15)
            .tono(0.0, 88.0, 88.0, 1e6, 0.4, 0.15)
            .tono(0.0, 164.0, 164.0, 1e6, 0.3, 0.0)
            .ola()
            .acabada(0.032),
        LevitaHexaedro => Onda::new(1.2)
            .tono(0.0, 120.0, 120.0, 1e6, 0.6, 0.12)
            .tono(0.0, 130.0, 130.0, 1e6, 0.35, 0.12)
            .tono(0.0, 240.0, 240.0, 1e6, 0.25, 0.0)
            .tono(0.0, 360.0, 360.0, 1e6, 0.12, 0.0)
            .ola()
            .acabada(0.030),
        // Los pasos de los enemigos, más flojos que los propios. Una uña sobre cristal, seca y aguda.
        PasoOctaedro => Onda::new(0.07)
            .timbre(0.0, &[2950.0, 4180.0, 5300.0], 0.011, 0.7)
            .soplo(0.0, 9000.0, 4000.0, 0.004, 0.10)
            .acabada(0.085),
        // Una piedra pesada.
        PasoDodecaedro => Onda::new(0.17)
            .tono(0.0, 170.0, 72.0, 0.032, 0.9, 0.35)
            .soplo(0.0, 900.0, 250.0, 0.018, 0.18)
            .acabada(0.045),
        // Dos puntas de metal, una detrás de otra.
        PasoEstrellado => Onda::new(0.16)
            .timbre(0.0, &METAL.map(|t| t * 3.1), 0.020, 0.6)
            .timbre(0.032, &METAL.map(|t| t * 3.9), 0.024, 0.5)
            .soplo(0.0, 6000.0, 2500.0, 0.008, 0.10)
            .acabada(0.085),
        // Algo que se queda sin fuerza.
        Frena => Onda::new(0.7)
            .tono(0.0, 760.0, 150.0, 0.17, 0.7, 0.05)
            .tono(0.0, 1140.0, 226.0, 0.13, 0.3, 0.0)
            .acabada(0.32),
        // Una explosión y algo que se apaga.
        EstallaPropio => Onda::new(1.8)
            .soplo(0.0, 4500.0, 130.0, 0.3, 0.55)
            .tono(0.0, 160.0, 34.0, 0.3, 0.9, 0.3)
            .tono(0.08, 880.0, 70.0, 0.5, 0.35, 0.15)
            .timbre(0.04, &CRISTAL.map(|t| t * 0.7), 0.3, 0.15)
            .acabada(0.80),
    }
}

// --- Mezclarlos ---

/// Un sonido que hay que empezar: lo fuerte que va a cada oído y su tono.
struct Pedido {
    sonido: Sonido,
    oidos: [f32; 2],
    tono: f32,
}

struct Voz {
    pedido: Pedido,
    /// Por dónde va, en muestras.
    sitio: f32,
}

struct Mezcla {
    ondas: Vec<Vec<f32>>,
    voces: Vec<Voz>,
    volumen: f32,
}

impl Mezcla {
    fn new(volumen: f32) -> Self {
        Self {
            ondas: SONIDOS.map(fabricar).into(),
            voces: Vec::new(),
            volumen,
        }
    }

    fn empezar(&mut self, pedido: Pedido) {
        if self.voces.len() >= VOCES {
            // La que menos le queda por sonar deja su sitio.
            let queda = |v: &Voz| self.ondas[v.pedido.sonido as usize].len() as f32 - v.sitio;
            let i = (0..self.voces.len())
                .min_by(|a, b| queda(&self.voces[*a]).total_cmp(&queda(&self.voces[*b])));
            self.voces.swap_remove(i.unwrap_or(0));
        }
        self.voces.push(Voz { pedido, sitio: 0.0 });
    }

    /// Llena un trozo, con los dos oídos alternos.
    fn llenar(&mut self, salida: &mut [i16]) {
        for par in salida.chunks_exact_mut(2) {
            let mut suma = [0.0; 2];
            for voz in &mut self.voces {
                let onda = &self.ondas[voz.pedido.sonido as usize];
                let i = voz.sitio as usize;
                if i + 1 < onda.len() {
                    let parte = voz.sitio.fract();
                    let m = onda[i] * (1.0 - parte) + onda[i + 1] * parte;
                    for (s, oido) in suma.iter_mut().zip(voz.pedido.oidos) {
                        *s += m * oido;
                    }
                }
                voz.sitio += voz.pedido.tono;
            }
            for (hueco, s) in par.iter_mut().zip(suma) {
                // Si se juntan muchos, se aprietan en vez de romperse.
                *hueco = ((s * self.volumen).tanh() * 32_000.0) as i16;
            }
        }
        let ondas = &self.ondas;
        (self.voces).retain(|v| (v.sitio as usize) + 1 < ondas[v.pedido.sonido as usize].len());
    }
}

// --- La tarjeta de sonido ---

/// La salida de audio de ALSA. Se busca al arrancar en vez de al compilar: así no hay que
/// instalar nada para compilar el juego, y sin ella se juega en silencio.
struct Tarjeta {
    pcm: *mut c_void,
    escribir: unsafe extern "C" fn(*mut c_void, *const c_void, c_ulong) -> c_long,
    recuperar: unsafe extern "C" fn(*mut c_void, c_int, c_int) -> c_int,
    cerrar: unsafe extern "C" fn(*mut c_void) -> c_int,
    /// Las funciones valen mientras siga cargada.
    _biblioteca: libloading::Library,
}

type Abrir = unsafe extern "C" fn(*mut *mut c_void, *const c_char, c_int, c_int) -> c_int;
type Ajustar =
    unsafe extern "C" fn(*mut c_void, c_int, c_int, c_uint, c_uint, c_int, c_uint) -> c_int;

impl Tarjeta {
    fn abrir() -> Result<Self, String> {
        let error = |e: libloading::Error| e.to_string();
        // SAFETY: los tipos son los de alsa/pcm.h, y el puntero solo se usa si se ha abierto.
        unsafe {
            let biblioteca = libloading::Library::new("libasound.so.2").map_err(error)?;
            let abrir: Abrir = *biblioteca.get(b"snd_pcm_open\0").map_err(error)?;
            let ajustar: Ajustar = *biblioteca.get(b"snd_pcm_set_params\0").map_err(error)?;
            let mut pcm = std::ptr::null_mut();
            // Para sonar (0), y esperando a que haya sitio (0).
            let codigo = abrir(&mut pcm, c"default".as_ptr(), 0, 0);
            if codigo < 0 {
                return Err(format!("no se puede abrir la salida (error {codigo})"));
            }
            let tarjeta = Self {
                pcm,
                escribir: *biblioteca.get(b"snd_pcm_writei\0").map_err(error)?,
                recuperar: *biblioteca.get(b"snd_pcm_recover\0").map_err(error)?,
                cerrar: *biblioteca.get(b"snd_pcm_close\0").map_err(error)?,
                _biblioteca: biblioteca,
            };
            // Enteros de 16 bits (2, los de Intel y ARM) en pares alternos (3), dos oídos, y que
            // cambie el ritmo si la tarjeta no admite este.
            let codigo = ajustar(pcm, 2, 3, 2, RITMO as c_uint, 1, ADELANTO);
            if codigo < 0 {
                return Err(format!("la salida no admite el formato (error {codigo})"));
            }
            Ok(tarjeta)
        }
    }

    /// Manda un trozo y espera a que haya sitio para otro. Devuelve si sigue funcionando.
    fn mandar(&self, trozo: &[i16]) -> bool {
        let mut mandados = 0;
        while mandados < trozo.len() / 2 {
            let resto = &trozo[mandados * 2..];
            // SAFETY: la salida está abierta y se le dice lo que mide el trozo.
            let n = unsafe {
                (self.escribir)(
                    self.pcm,
                    resto.as_ptr().cast(),
                    (resto.len() / 2) as c_ulong,
                )
            };
            if n >= 0 {
                mandados += n as usize;
            // SAFETY: como arriba. Si se quedó sin datos, sigue después de avisarla.
            } else if unsafe { (self.recuperar)(self.pcm, n as c_int, 1) } < 0 {
                return false;
            }
        }
        true
    }
}

impl Drop for Tarjeta {
    fn drop(&mut self) {
        // SAFETY: está abierta, y no se vuelve a usar.
        unsafe { (self.cerrar)(self.pcm) };
    }
}

/// Por donde el juego pide que suene algo.
pub struct Altavoz {
    #[cfg(test)]
    pub historia: Vec<Sonido>,
    pedidos: Option<Sender<Pedido>>,
    azar: Azar,
}

impl Altavoz {
    /// Uno que no suena.
    pub fn mudo() -> Self {
        Self {
            #[cfg(test)]
            historia: Vec::new(),
            pedidos: None,
            azar: Azar::new(),
        }
    }

    /// Con un volumen de 0 a 1.
    pub fn new(volumen: f32) -> Self {
        if volumen <= 0.0 {
            return Self::mudo();
        }
        let (pedidos, recibe) = channel();
        std::thread::spawn(move || {
            if let Err(e) = sonar(volumen, &recibe) {
                eprintln!("aviso: se juega sin sonido: {e}");
            }
        });
        Self {
            #[cfg(test)]
            historia: Vec::new(),
            pedidos: Some(pedidos),
            azar: Azar::new(),
        }
    }

    /// Hace sonar lo que ha pasado en un instante, oído desde un sitio.
    pub fn sonar(&mut self, sucesos: &[Suceso], yo: V3, frente: f32) {
        #[cfg(test)]
        self.historia.extend(sucesos.iter().map(|s| s.sonido));
        let Some(pedidos) = &self.pedidos else { return };
        for (i, suceso) in sucesos.iter().enumerate() {
            // Muchos iguales a la vez solo harían más ruido.
            let iguales = sucesos[..i].iter().filter(|s| s.sonido == suceso.sonido);
            let oidos = oidos(yo, frente, suceso.sitio);
            if iguales.count() >= 2 || oidos[0].max(oidos[1]) < 0.02 {
                continue;
            }
            // Ninguno suena exactamente igual que el anterior.
            let tono = suceso.tono * (0.96 + 0.08 * self.azar.parte());
            // Si el hilo ha acabado, no hay quien lo oiga.
            let _ = pedidos.send(Pedido {
                sonido: suceso.sonido,
                oidos,
                tono,
            });
        }
    }
}

/// Lo que hace el hilo del sonido hasta que se cierra el juego.
fn sonar(volumen: f32, pedidos: &Receiver<Pedido>) -> Result<(), String> {
    let mut mezcla = Mezcla::new(volumen);
    let tarjeta = Tarjeta::abrir()?;
    let mut trozo = [0; TROZO * 2];
    loop {
        loop {
            match pedidos.try_recv() {
                Ok(pedido) => mezcla.empezar(pedido),
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => return Ok(()),
            }
        }
        mezcla.llenar(&mut trozo);
        if !tarjeta.mandar(&trozo) {
            return Err("la salida ha dejado de funcionar".into());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// La frecuencia media, por las veces que cruza el cero mientras se oye bien.
    fn agudeza(onda: &[f32]) -> f32 {
        let (mut cruces, mut oidas) = (0.0, 0.0);
        let medio = onda.iter().map(|m| m.abs()).sum::<f32>() / onda.len() as f32;
        for trozo in onda.chunks(480) {
            let media = trozo.iter().map(|m| m.abs()).sum::<f32>() / trozo.len() as f32;
            if media > medio {
                oidas += trozo.len() as f32;
                cruces += trozo.windows(2).filter(|p| p[0] * p[1] < 0.0).count() as f32;
            }
        }
        cruces / 2.0 / (oidas / RITMO as f32)
    }

    #[test]
    fn los_sonidos_no_chasquean_ni_se_pasan_y_cada_arma_tiene_el_suyo() {
        for (i, sonido) in SONIDOS.into_iter().enumerate() {
            assert_eq!(sonido as usize, i);
            let onda = fabricar(sonido);
            let mayor = onda.iter().fold(0.0, |a: f32, m| a.max(m.abs()));
            assert!((0.03..=1.0).contains(&mayor), "{sonido:?} {mayor}");
            assert!(
                onda[0].abs() < 0.01 && onda[onda.len() - 1].abs() < 0.01,
                "{sonido:?}"
            );
            // Al final ya casi no se oía: no se corta de golpe.
            let final_ = &onda[onda.len() * 9 / 10..];
            let resto = final_.iter().fold(0.0, |a: f32, m| a.max(m.abs()));
            assert!(resto < mayor * 0.2, "{sonido:?} {resto} de {mayor}");
        }
        // De la más ligera a la más pesada: cada vez más grave y más larga.
        let armas = [TiroRapido, TiroNormal, TiroTridente, TiroCanon].map(fabricar);
        for par in armas.windows(2) {
            assert!(par[0].len() < par[1].len());
            let (a, b) = (agudeza(&par[0]), agudeza(&par[1]));
            assert!(a > b, "{a} {b}");
        }
    }

    /// Lo más fuerte que suena una onda, en trozos de 20 ms.
    fn fuerza(onda: &[f32]) -> f32 {
        let media = |t: &[f32]| (t.iter().map(|m| m * m).sum::<f32>() / t.len() as f32).sqrt();
        onda.chunks(RITMO / 50).map(media).fold(0.0, f32::max)
    }

    #[test]
    fn los_pasos_de_los_enemigos_son_mas_flojos_que_los_propios_y_todos_distintos() {
        let propio = fuerza(&fabricar(Paso));
        let pasos = [Paso, PasoOctaedro, PasoDodecaedro, PasoEstrellado];
        let medidas = pasos.map(|p| {
            let onda = fabricar(p);
            (p, fuerza(&onda) / propio, agudeza(&onda))
        });
        println!("{medidas:?}");
        for (p, parte, _) in &medidas[1..] {
            assert!((0.45..0.9).contains(parte), "{p:?} {parte}");
        }
        let mut agudos = medidas.map(|m| m.2);
        agudos.sort_by(f32::total_cmp);
        for par in agudos.windows(2) {
            assert!(par[1] > par[0] * 1.3, "{agudos:?}");
        }
    }

    #[test]
    fn el_jefe_zumba_mas_grave_y_fuerte_que_los_tetraedros_y_sin_cortes() {
        let (jefe, tetraedro) = (fabricar(LevitaJefe), fabricar(Levita));
        println!(
            "{} {}",
            fuerza(&jefe) / fuerza(&fabricar(Paso)),
            agudeza(&jefe)
        );
        assert!(fuerza(&jefe) > fuerza(&tetraedro) * 2.0);
        assert!(agudeza(&jefe) * 2.0 < agudeza(&tetraedro));
        // Pero no tapa lo que importa.
        assert!(fuerza(&jefe) < fuerza(&fabricar(TiroJefe)) * 0.4);
        // Late, pero no llega a callarse entre uno y otro.
        let medio = jefe.len() / 2;
        let seguido: Vec<_> = (0..medio).map(|i| jefe[i] + jefe[i + medio]).collect();
        let latidos = seguido.chunks(RITMO / 10).map(fuerza);
        let (menos, mas) = latidos.fold((f32::MAX, 0.0), |(a, b): (f32, f32), f| {
            (a.min(f), b.max(f))
        });
        assert!(mas < menos * 3.0, "{menos} {mas}");
    }

    #[test]
    fn los_hexaedros_zumban_entre_el_tetraedro_y_el_jefe() {
        let [jefe, hexa, tetra] = [LevitaJefe, LevitaHexaedro, Levita].map(fabricar);
        let paso = fuerza(&fabricar(Paso));
        println!("{} {}", fuerza(&hexa) / paso, agudeza(&hexa));
        assert!(agudeza(&hexa) > agudeza(&jefe) * 1.3 && agudeza(&hexa) * 1.3 < agudeza(&tetra));
        // Dos a la vez, menos que un pasito, que lleva ruido y no siempre mide lo mismo.
        assert!(fuerza(&hexa) * 2f32.sqrt() < paso * 0.95);
        // Uno detrás de otro, sin cortes.
        let medio = hexa.len() / 2;
        let seguido: Vec<_> = (0..medio).map(|i| hexa[i] + hexa[i + medio]).collect();
        let latidos = seguido.chunks(RITMO / 5).map(fuerza);
        let (menos, mas) = latidos.fold((f32::MAX, 0.0), |(a, b): (f32, f32), f| {
            (a.min(f), b.max(f))
        });
        assert!(mas < menos * 1.15, "{menos} {mas}");
    }

    #[test]
    fn los_ortoedros_zumban_mas_grave_que_los_hexaedros_y_sin_cortes() {
        let [orto, hexa] = [LevitaOrtoedro, LevitaHexaedro].map(fabricar);
        let paso = fuerza(&fabricar(Paso));
        println!("{} {}", fuerza(&orto) / paso, agudeza(&orto));
        assert!(agudeza(&orto) * 1.3 < agudeza(&hexa));
        assert!(fuerza(&orto) * 2f32.sqrt() < paso * 0.95);
        let medio = orto.len() / 2;
        let seguido: Vec<_> = (0..medio).map(|i| orto[i] + orto[i + medio]).collect();
        let latidos = seguido.chunks(RITMO / 5).map(fuerza);
        let (menos, mas) = latidos.fold((f32::MAX, 0.0), |(a, b): (f32, f32), f| {
            (a.min(f), b.max(f))
        });
        assert!(mas < menos * 1.25, "{menos} {mas}");
    }

    #[test]
    fn los_tetraedros_se_oyen_menos_que_los_pasitos_y_sin_cortes() {
        let (levita, paso) = (fabricar(Levita), fabricar(Paso));
        // Dos a la vez, que son los que suenan como mucho.
        let (dos, uno) = (fuerza(&levita) * 2f32.sqrt(), fuerza(&paso));
        println!("zumbido {dos}, pasito {uno}");
        assert!(dos < uno * 0.8, "{dos} {uno}");
        // Uno detrás de otro, el volumen no sube ni baja más que por su latido.
        let medio = levita.len() / 2;
        let seguido: Vec<_> = (0..medio).map(|i| levita[i] + levita[i + medio]).collect();
        let latidos = seguido.chunks(RITMO / 5).map(fuerza);
        let (menos, mas) = latidos.fold((f32::MAX, 0.0), |(a, b): (f32, f32), f| {
            (a.min(f), b.max(f))
        });
        assert!(mas < menos * 1.15, "{menos} {mas}");
    }

    #[test]
    fn se_oye_mas_lo_cercano_y_por_su_lado() {
        let yo = [5.0, 0.3, 5.0];
        let [i, d] = oidos(yo, 0.0, yo);
        assert!((i - 1.0).abs() < 0.01 && (d - 1.0).abs() < 0.01);
        // Con el frente hacia -z, +x queda a la derecha.
        let [i, d] = oidos(yo, 0.0, [11.0, 0.3, 5.0]);
        assert!(d > i * 2.0, "{i} {d}");
        let [i, d] = oidos(yo, std::f32::consts::PI, [11.0, 0.3, 5.0]);
        assert!(i > d * 2.0, "{i} {d}");
        let lejos = oidos(yo, 0.0, [5.0, 0.3, -40.0]);
        assert!(lejos[0] < 0.1);
    }

    #[test]
    fn la_mezcla_acaba_en_silencio_y_no_se_rompe_con_muchos() {
        let mut mezcla = Mezcla::new(1.0);
        let mut trozo = [0; TROZO * 2];
        mezcla.llenar(&mut trozo);
        assert!(trozo.iter().all(|m| *m == 0));
        for i in 0..100 {
            let sonido = SONIDOS[i % SONIDOS.len()];
            let (oidos, tono) = ([1.0, 0.0], 1.0);
            mezcla.empezar(Pedido {
                sonido,
                oidos,
                tono,
            });
        }
        assert_eq!(mezcla.voces.len(), VOCES);
        mezcla.llenar(&mut trozo);
        // Solo por el oído izquierdo.
        assert!(trozo.iter().step_by(2).any(|m| *m != 0));
        assert!(trozo.iter().skip(1).step_by(2).all(|m| *m == 0));
        for _ in 0..RITMO * 4 / TROZO {
            mezcla.llenar(&mut trozo);
        }
        assert!(mezcla.voces.is_empty() && trozo.iter().all(|m| *m == 0));
    }
}
