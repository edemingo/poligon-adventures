//! Lo que pasa en la partida: el jugador, los disparos, los impactos y las vidas. Sin gráficos.

use crate::armas::{Arma, Arsenal, Ayuda, PREMIOS, Premio};
use crate::atencion::Atencion;
use crate::barra::LARGO;
use crate::config::Config;
use crate::cuerpo::Cuerpo;
use crate::enemigos::{Enemigo, Jugador, TIPOS, Tipo, repartir_turnos, se_ven};
use crate::huella::{Foco, Huella};
use crate::jefe::{IMPACTO_JEFE, Jefe};
use crate::mates::*;
use crate::solido::{Forma, Solido};
use crate::sonido::{Sonido, Suceso};
use crate::tablero::{CUERPO, Tablero};

/// Distancia del centro del icosaedro a sus vértices, en huecos.
pub const RADIO: f32 = 0.4;
/// Lo que se acerca un disparo al centro de un cuerpo para darle.
const IMPACTO: f32 = 0.42;
/// Segundos que se ve la explosión antes de volver a empezar.
const ELIMINADO: f32 = 1.8;
/// Lo más cerca de la salida que aparece un enemigo.
const LEJOS_DE_LA_SALIDA: f32 = 5.5;
/// Segundos que se recuerda una orden dada un poco antes de tiempo.
const RECORDAR: f32 = 0.12;
/// Lo más que se avanza de una vez sin mirar si hay algo.
const PASO: f32 = 0.05;
/// Huecos por segundo y segundos de vida de un disparo.
const VELOCIDAD_DISPARO: f32 = 18.0;
const VIDA_DISPARO: f32 = 10.0;
/// Huecos que tarda, como poco, un disparo en ponerse en la línea de la mira.
const ENTRAR: f32 = 3.0;
pub const RADIO_DIANA: f32 = 0.32;
pub const ALTURA_DIANA: f32 = 0.6;
const TIEMPO_DESTELLO: f32 = 0.45;
/// Lo cerca que hay que pasar de una ayuda para recogerla.
const RECOGER: f32 = 0.75;
/// Lo cerca y lo lejos del jugador que sale una ayuda, si hay sitio.
const AYUDA_CERCA: f32 = 6.0;
const AYUDA_LEJOS: f32 = 28.0;
/// Segundos que tarda en apartarse el icosaedro cuando lo arrollan.
const EMPUJON: f32 = 0.15;
/// Lo que se separan de la mira los tres proyectiles del tridente, hacia la derecha y hacia arriba: en
/// triángulo, y tan juntos que caben los tres en un enemigo.
const TRIANGULO: [[f32; 2]; 3] = [[0.0, 0.2], [-0.1732, -0.1], [0.1732, -0.1]];
/// Segundos entre un pasito y otro como poco: rodando cambia de cara hasta 18 veces por segundo, y
/// todas seguidas sonarían a carraca.
const ENTRE_PASOS: f32 = 0.095;
/// Segundos al empezar en los que colocarse no cuenta como un paso.
const PRIMER_PASO: f32 = 0.1;
/// Huecos a los que tiene que pasar un disparo de un enemigo para que reaccione.
const ROZA: f32 = 1.3;
/// Huecos a los que llega la luz del icosaedro o de un enemigo en el suelo, y lo lejos que tiene que
/// estar este para que no se dibuje.
const HUELLA: f32 = 0.66;
const HUELLAS_LEJOS: f32 = 18.0;
/// Segundos entre dos pasos de un enemigo como poco, los huecos a los que se oyen y de cuántos a la
/// vez: los más cercanos.
const ENTRE_PISADAS: f32 = 0.14;
const PISADAS: f32 = 9.0;
const PISAN: usize = 3;
/// Segundos entre un zumbido de los que flotan y el siguiente, que se funde con él, los huecos a los
/// que se oyen y cuántos de cada tipo a la vez: los más cercanos.
const ENTRE_ZUMBIDOS: f32 = 0.6;
const ZUMBIDO: f32 = 9.0;
const ZUMBAN: usize = 2;
/// Color de la combustión en el centro de una explosión.
const FUEGO: u32 = 0xFF9A3C;

/// Lo que pide quien juega en un instante.
#[derive(Clone, Copy, Default)]
pub struct Ordenes {
    /// Hacia la derecha y hacia el frente, de -1 a 1.
    pub mover: [f32; 2],
    pub saltar: bool,
    pub disparar: bool,
    /// Pasar a la siguiente arma, o a una.
    pub otra_arma: bool,
    pub arma: Option<Arma>,
    /// Ángulo hacia el que está el frente: 0 es hacia el fondo (-z).
    pub frente: f32,
    pub mira: Mira,
}

/// La línea que va del ojo a lo que se ve en el punto de mira.
#[derive(Clone, Copy, Default)]
pub struct Mira {
    pub ojo: V3,
    pub rayo: V3,
    /// Distancia del ojo a lo que se apunta; infinita si es el cielo.
    pub hasta: f32,
}

/// Sale del icosaedro, se pone enseguida en la línea de la mira y sigue por ella: así va
/// exactamente a lo que se apunta y pasa por donde pasa la vista.
pub struct Disparo {
    pub sitio: V3,
    pub rumbo: V3,
    /// Punto de la línea de la mira que queda más cerca del icosaedro, y su dirección.
    origen: V3,
    rayo: V3,
    /// Lo que se separa de la línea al salir, y huecos en los que se junta con ella.
    desvio: V3,
    entrada: f32,
    recorrido: f32,
    vida: f32,
    pub color: u32,
    /// Lo grande que se ve.
    pub tamano: f32,
    /// Las caras que quita, si es de un enemigo.
    dano: Option<usize>,
    /// Si hace ir más despacio, como los de los tetraedros.
    frena: bool,
    /// Si es del jugador, los impactos por los que vale.
    impactos: usize,
}

impl Disparo {
    /// El que entra con más suavidad en la línea de la mira sin chocar antes con nada: si la
    /// mira ve por encima de un muro, el disparo también lo pasa.
    fn new(centro: V3, mira: &Mira, tablero: &Tablero, color: u32) -> Self {
        let libre = |disparo: &Self| {
            let mut prueba = Self { ..*disparo };
            while prueba.recorrido < prueba.entrada {
                prueba.avanzar(PASO / 2.0);
                let [x, y, z] = prueba.sitio;
                if tablero.altura(x, z).is_some_and(|altura| y <= altura) {
                    return false;
                }
            }
            true
        };
        let entero = Self::que_entra(centro, mira, color);
        ([1.0, 0.6, 0.35, 0.2, 0.1, 0.05].into_iter())
            .map(|parte| Self {
                entrada: entero.entrada * parte,
                ..entero
            })
            .find(libre)
            .unwrap_or(entero)
    }

    fn que_entra(centro: V3, mira: &Mira, color: u32) -> Self {
        let cerca = escalar(resta(centro, mira.ojo), mira.rayo);
        let origen = suma(mira.ojo, por(mira.rayo, cerca));
        let desvio = resta(centro, origen);
        // Antes de llegar a lo que se apunta ya tiene que estar en la línea.
        let entrada = (ENTRAR.max(largo(desvio) * 3.0)).min((mira.hasta - cerca) * 0.8);
        Self {
            sitio: centro,
            rumbo: mira.rayo,
            origen,
            rayo: mira.rayo,
            desvio,
            entrada: entrada.max(0.01),
            recorrido: 0.0,
            vida: VIDA_DISPARO,
            color,
            tamano: 1.0,
            dano: None,
            frena: false,
            impactos: 1,
        }
    }

    /// El de un enemigo, derecho a su blanco.
    fn enemigo(centro: V3, blanco: V3, color: u32, dano: usize) -> Self {
        let hasta = resta(blanco, centro);
        let mira = Mira {
            ojo: centro,
            rayo: unitario(hasta),
            hasta: largo(hasta),
        };
        Self {
            dano: Some(dano),
            ..Self::que_entra(centro, &mira, color)
        }
    }

    fn avanzar(&mut self, paso: f32) {
        self.recorrido += paso;
        let falta = (1.0 - self.recorrido / self.entrada).max(0.0);
        let linea = suma(self.origen, por(self.rayo, self.recorrido));
        let nuevo = suma(linea, por(self.desvio, falta * falta));
        self.rumbo = unitario(resta(nuevo, self.sitio));
        self.sitio = nuevo;
    }
}

/// Resplandor que crece y se apaga.
pub struct Destello {
    pub sitio: V3,
    pub color: u32,
    pub radio: f32,
    edad: f32,
}

impl Destello {
    /// Parte de su tiempo que lleva, de 0 a 1.
    pub fn parte(&self) -> f32 {
        self.edad / TIEMPO_DESTELLO
    }
}

/// Trozo alargado que salta en una explosión.
pub struct Particula {
    pub sitio: V3,
    pub velocidad: V3,
    pub color: u32,
    edad: f32,
    vida: f32,
}

impl Particula {
    /// Lo que le queda, de 1 a 0.
    pub fn resto(&self) -> f32 {
        1.0 - self.edad / self.vida
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Final {
    Victoria,
    Derrota,
}

/// Lo que puede haber en un punto.
enum Blanco {
    Tablero,
    Enemigo(usize),
    Jefe,
    Diana(usize),
    Ayuda(usize),
}

pub struct Mundo {
    pub tablero: Tablero,
    pub cuerpo: Cuerpo,
    color: u32,
    /// La luz que deja en el suelo, y la de los enemigos.
    pub huella: Huella,
    pub huella_enemigos: Huella,
    /// Cuándo sonó el último pasito.
    paso: f32,
    quiere_saltar: f32,
    quiere_disparar: f32,
    velocidad: f32,
    /// Segundos que le quedan de ir más despacio, y desde que empezó.
    freno: f32,
    frenado: f32,
    /// Si lo han dejado parado y aún no se le ha pasado del todo: hasta entonces no lo frenan más.
    paralizado: bool,
    /// Lo que se ve de la zona segura, de 0 a 1: al abandonarla se va borrando.
    zona: f32,
    /// Hacia dónde lo está apartando un golpe, en huecos por segundo, y los segundos que le quedan.
    empujado: ([f32; 2], f32),
    /// Disparos que quedan, con decimales.
    energia: f32,
    capacidad: f32,
    cadencia: f32,
    recarga: f32,
    /// Segundos que faltan para poder disparar otra vez.
    espera: f32,
    pub vidas: usize,
    /// Segundos que faltan para volver a empezar, si lo han eliminado.
    eliminado: Option<f32>,
    /// Segundos que lleva quieto y sin recibir daño.
    quieto: f32,
    espera_curacion: f32,
    ritmo_curacion: f32,
    /// Segundos desde el último impacto recibido.
    pub herido: f32,
    pub enemigos: Vec<Enemigo>,
    pub total_enemigos: usize,
    pub jefe: Option<Jefe>,
    /// Segundos para el siguiente zumbido de los que flotan.
    zumbido: f32,
    /// Y para el del jefe.
    zumbido_jefe: f32,
    /// Caras que quita cada disparo del jugador.
    dano: usize,
    pub disparos: Vec<Disparo>,
    pub dianas: Vec<[f32; 2]>,
    pub total_dianas: usize,
    pub arsenal: Arsenal,
    pub ayudas: Vec<Ayuda>,
    /// Lo que queda por salir, y los segundos que faltan para lo siguiente.
    premios: Vec<Premio>,
    espera_ayuda: f32,
    /// Lo último que se ha recogido, y los segundos que hace.
    pub recogido: Option<(Premio, f32)>,
    config: Config,
    color_dianas: u32,
    pub destellos: Vec<Destello>,
    pub particulas: Vec<Particula>,
    /// Lo que ha sonado desde la última vez que se escuchó.
    pub sucesos: Vec<Suceso>,
    pub reloj: f32,
    azar: Azar,
}

/// Vector horizontal que apunta hacia un ángulo.
pub fn hacia(angulo: f32) -> [f32; 2] {
    let (s, c) = angulo.sin_cos();
    [s, -c]
}

fn icosaedro(sitio: [f32; 2]) -> Cuerpo {
    Cuerpo::new(Solido::new(Forma::icosaedro(), RADIO), sitio)
}

impl Mundo {
    pub fn new(config: &Config, tablero: Tablero) -> Self {
        let mut sitios = huecos(&tablero, 1.5);
        let dianas = coger(&mut sitios, config.dianas, 0.0, &tablero, "dianas");
        // Los largos, primero: necesitan más sitio.
        let largos = config.clases[Tipo::Ortoedro as usize].cuantos;
        let mut enemigos = coger_largos(&mut sitios, largos, config, &tablero);
        for (clase, tipo) in config.clases.iter().zip(TIPOS) {
            if tipo.es_largo() {
                continue;
            }
            let lejos = LEJOS_DE_LA_SALIDA;
            let sitios = coger(&mut sitios, clase.cuantos, lejos, &tablero, tipo.nombre());
            enemigos.extend((sitios.into_iter()).map(|sitio| Enemigo::new(tipo, sitio, config)));
        }
        let capacidad = config.disparos as f32;
        let mut azar = Azar::new();
        Self {
            cuerpo: icosaedro(tablero.inicio()),
            color: config.color,
            paso: 0.0,
            huella: Huella::new(&tablero, config.cuadritos, HUELLA, 1.3),
            huella_enemigos: Huella::new(&tablero, config.cuadritos, HUELLA, 1.8),
            quiere_saltar: 0.0,
            quiere_disparar: 0.0,
            velocidad: config.velocidad,
            freno: 0.0,
            frenado: 0.0,
            paralizado: false,
            zona: 1.0,
            empujado: ([0.0; 2], 0.0),
            energia: capacidad,
            capacidad,
            cadencia: config.cadencia,
            recarga: config.cadencia * (1.0 - config.recarga_lenta / 100.0),
            espera: 0.0,
            vidas: config.vidas,
            eliminado: None,
            quieto: 0.0,
            espera_curacion: config.espera_curacion,
            ritmo_curacion: config.ritmo_curacion,
            herido: f32::INFINITY,
            total_enemigos: enemigos.len(),
            jefe: (config.jefe).then(|| Jefe::new(config, &tablero, &mut azar)),
            zumbido: 0.0,
            zumbido_jefe: 0.0,
            dano: config.dano,
            enemigos,
            disparos: Vec::new(),
            total_dianas: dianas.len(),
            arsenal: Arsenal::inicial(config),
            ayudas: Vec::new(),
            premios: repartir_premios(config.ayudas, &mut azar),
            espera_ayuda: config.espera_ayudas * (0.5 + azar.parte()),
            recogido: None,
            config: config.clone(),
            dianas,
            color_dianas: config.color_dianas,
            destellos: Vec::new(),
            particulas: Vec::new(),
            sucesos: Vec::new(),
            reloj: 0.0,
            azar,
            tablero,
        }
    }

    /// Parte de la barra de energía que está llena, de 0 a 1. Es también el brillo.
    pub fn brillo(&self) -> f32 {
        self.energia / self.capacidad
    }

    /// Si no le queda energía para un disparo. Las demás armas no la gastan.
    pub fn agotado(&self) -> bool {
        if self.arsenal.actual != Arma::Normal {
            return false;
        }
        // El margen perdona los errores de redondeo de la recarga.
        self.energia <= 0.999
    }

    /// Con energía para un disparo, y fuera de la zona segura: desde ella no se dispara.
    pub fn puede_disparar(&self) -> bool {
        !self.agotado() && !self.a_salvo()
    }

    /// Cómo ha acabado la partida, si ha acabado y ya se ha visto la última explosión. Se gana
    /// al eliminar a todos los enemigos; las dianas solo cuentan si no había ninguno.
    pub fn fin(&self) -> Option<Final> {
        if self.vidas == 0 {
            return (self.eliminado == Some(0.0)).then_some(Final::Derrota);
        }
        let quieto = self.destellos.is_empty() && self.particulas.is_empty();
        (self.ganada() && quieto && self.vivo()).then_some(Final::Victoria)
    }

    /// Si el objetivo es eliminar a alguien.
    pub fn hay_que_eliminar(&self) -> bool {
        self.total_enemigos > 0 || self.config.jefe
    }

    /// Si ya se ha cumplido el objetivo.
    fn ganada(&self) -> bool {
        if self.hay_que_eliminar() {
            self.enemigos.is_empty() && self.jefe.is_none()
        } else {
            self.total_dianas > 0 && self.dianas.is_empty()
        }
    }

    /// Si está en el tablero, y no esperando a volver.
    pub fn vivo(&self) -> bool {
        self.eliminado.is_none()
    }

    /// El centro de la zona segura, su radio y lo que se ve de ella, de 0 a 1.
    pub fn zona(&self) -> [f32; 4] {
        let [x, z] = self.tablero.inicio();
        [x, z, RADIO * self.config.zona_segura, self.zona]
    }

    /// Si está en la zona segura: ni lo ven ni lo alcanzan.
    pub fn a_salvo(&self) -> bool {
        self.tablero.a_salvo(self.cuerpo.sitio, 0.0)
    }

    /// Centro del icosaedro.
    pub fn centro(&self) -> V3 {
        self.cuerpo.centro()
    }

    /// Si va más despacio por un disparo: los segundos que lleva así y los que le quedan.
    pub fn frenado(&self) -> Option<(f32, f32)> {
        (self.freno > 0.0 && self.vivo()).then_some((self.frenado, self.freno))
    }

    /// Los disparos que lo frenan: se le pasan de uno en uno.
    fn frenos(&self) -> f32 {
        // El margen, por el redondeo.
        (self.freno / self.config.tiempo_freno - 1e-3)
            .ceil()
            .max(0.0)
    }

    /// Lo que va más despacio por ellos, de 0 a 1: con 1 no se puede mover.
    pub fn lentitud(&self) -> f32 {
        (self.frenos() * self.config.freno / 100.0).min(1.0)
    }

    pub fn avanzar(&mut self, segundos: f32, ordenes: &Ordenes) {
        self.reloj += segundos;
        self.herido += segundos;
        self.freno = (self.freno - segundos).max(0.0);
        self.paralizado &= self.freno > 0.0;
        self.frenado += segundos;
        if let Some(falta) = self.eliminado {
            self.eliminado = Some((falta - segundos).max(0.0));
            if falta <= segundos && self.vidas > 0 {
                self.volver();
            }
        } else {
            self.saltar(segundos, ordenes.saltar);
            self.mover(segundos, ordenes);
            if !self.a_salvo() {
                // Al abandonar la zona segura, ya no protege: no se puede volver a ella.
                self.tablero.radio_seguro = 0.0;
            }
            self.pisar();
            self.recoger();
            self.cambiar_arma(ordenes);
            self.disparar(segundos, ordenes);
            self.curar(segundos, ordenes);
        }
        if self.tablero.radio_seguro == 0.0 {
            self.zona = (self.zona - segundos / self.config.borrado_zona.max(1e-3)).max(0.0);
        }
        self.sacar_ayudas(segundos);
        self.mover_enemigos(segundos);
        self.alumbrar(segundos);
        self.mover_jefe(segundos);
        self.mover_disparos(segundos);
        for destello in &mut self.destellos {
            destello.edad += segundos;
        }
        self.destellos.retain(|d| d.edad < TIEMPO_DESTELLO);
        for p in &mut self.particulas {
            p.edad += segundos;
            p.velocidad[1] -= 5.0 * segundos;
            let antes = p.sitio[1];
            p.sitio = suma(p.sitio, por(p.velocidad, segundos));
            // Se queda en lo que tenga debajo.
            let suelo = self.tablero.altura(p.sitio[0], p.sitio[2]).unwrap_or(0.0);
            let suelo = if antes >= suelo { suelo } else { 0.0 };
            p.sitio[1] = p.sitio[1].max(suelo + 0.02);
        }
        self.particulas.retain(|p| p.edad < p.vida);
    }

    /// Enciende el suelo alrededor del icosaedro y de los enemigos que no están muy lejos.
    fn alumbrar(&mut self, segundos: f32) {
        let propio = (self.vivo()).then_some(Foco {
            sitio: self.cuerpo.sitio,
            pies: self.cuerpo.pies,
            color: self.color,
        });
        self.huella.avanzar(segundos, &self.tablero, propio);
        let [x, z] = self.cuerpo.sitio;
        let cerca = |c: &Cuerpo| (c.sitio[0] - x).hypot(c.sitio[1] - z) < HUELLAS_LEJOS;
        let suyos = (self.enemigos.iter())
            .filter(|e| cerca(&e.cuerpo))
            .flat_map(|e| {
                (e.cuerpo.sitios().into_iter()).map(|sitio| Foco {
                    sitio,
                    pies: e.cuerpo.pies,
                    color: e.color,
                })
            });
        (self.huella_enemigos).avanzar(segundos, &self.tablero, suyos);
    }

    /// Vuelve entero al punto de partida. Los enemigos siguen como estaban.
    fn volver(&mut self) {
        self.cuerpo = icosaedro(self.tablero.inicio());
        self.eliminado = None;
        self.empujado.1 = 0.0;
        self.quieto = 0.0;
        self.energia = self.capacidad;
        (self.espera, self.quiere_saltar, self.quiere_disparar) = (0.0, 0.0, 0.0);
        // Vuelve a estar protegido, y quien estuviera ahí se aparta.
        self.zona = 1.0;
        self.tablero.radio_seguro = RADIO * self.config.zona_segura;
        for i in 0..self.enemigos.len() {
            let otros: Vec<_> = (self.enemigos.iter().enumerate())
                .filter(|(j, _)| *j != i)
                .flat_map(|(_, e)| e.cuerpo.estorbos())
                .collect();
            self.enemigos[i].despejar(&self.tablero, &otros);
        }
    }

    fn saltar(&mut self, segundos: f32, pide: bool) {
        self.quiere_saltar = if pide {
            RECORDAR
        } else {
            self.quiere_saltar - segundos
        };
        if self.quiere_saltar > 0.0 && self.cuerpo.saltar() {
            self.quiere_saltar = 0.0;
        }
        let suelo = self.tablero.tope(self.cuerpo.sitio, CUERPO);
        let otros: Vec<_> = (self.enemigos.iter())
            .flat_map(|e| e.cuerpo.estorbos())
            .collect();
        self.cuerpo
            .caer(segundos, self.cuerpo.debajo(suelo, &otros));
    }

    fn mover(&mut self, segundos: f32, ordenes: &Ordenes) {
        let [lado, frente] = ordenes.mover;
        let largo = lado.hypot(frente);
        let mut paso = [0.0; 2];
        if largo > 0.0 {
            let ([fx, fz], [lx, lz]) = (
                hacia(ordenes.frente),
                hacia(ordenes.frente + std::f32::consts::FRAC_PI_2),
            );
            // En diagonal no se va más deprisa.
            let distancia = self.velocidad * (1.0 - self.lentitud()) * segundos / largo;
            paso = [
                (fx * frente + lx * lado) * distancia,
                (fz * frente + lz * lado) * distancia,
            ];
        }
        // Un golpe lo aparta, quiera o no.
        let (rumbo, falta) = self.empujado;
        let dura = falta.min(segundos);
        self.empujado.1 -= dura;
        paso = [0, 1].map(|i| paso[i] + rumbo[i] * dura);
        let otros: Vec<_> = (self.enemigos.iter())
            .flat_map(|e| e.cuerpo.estorbos())
            .collect();
        let tope = |sitio| self.tablero.tope(sitio, CUERPO);
        self.cuerpo.mover(paso, segundos, tope, &otros);
    }

    /// Suena un pasito cada vez que cambia la cara en la que se apoya, y al caer.
    fn pisar(&mut self) {
        let Some(apoyo) = self.cuerpo.pisa() else {
            return;
        };
        if self.reloj > PRIMER_PASO && self.reloj - self.paso >= ENTRE_PASOS {
            self.paso = self.reloj;
            // Cada cara suena algo distinta.
            let tono = 0.88 + 0.06 * (apoyo % 5) as f32;
            self.suena(Sonido::Paso, self.centro(), tono);
        }
    }

    /// Lo mismo con los enemigos que ruedan. Solo suenan los más cercanos, y cada tipo a lo suyo.
    fn pisar_enemigos(&mut self) {
        let yo = self.centro();
        let mut cerca = Vec::new();
        for (i, e) in self.enemigos.iter_mut().enumerate() {
            let (pisa, lejos) = (e.cuerpo.pisa(), largo(resta(e.cuerpo.centro(), yo)));
            if e.tipo.paso().is_some() && lejos < PISADAS {
                cerca.push((lejos, i, pisa));
            }
        }
        cerca.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, i, pisa) in cerca.into_iter().take(PISAN) {
            let e = &mut self.enemigos[i];
            let (Some(apoyo), Some((sonido, tono))) = (pisa, e.tipo.paso()) else {
                continue;
            };
            if self.reloj > PRIMER_PASO && self.reloj - e.paso >= ENTRE_PISADAS {
                e.paso = self.reloj;
                let centro = e.cuerpo.centro();
                self.suena(sonido, centro, tono * (0.92 + 0.05 * (apoyo % 4) as f32));
            }
        }
    }

    fn disparar(&mut self, segundos: f32, ordenes: &Ordenes) {
        // La recarga empieza cuando ya se podría disparar otra vez: así, disparando sin
        // parar, la barra da justo para los disparos que caben en ella.
        let arma = self.arsenal.actual;
        let recargando = if arma == Arma::Normal {
            (segundos - self.espera).max(0.0)
        } else {
            segundos
        };
        let sobra = if self.espera > 0.0 {
            (segundos - self.espera).max(0.0)
        } else {
            0.0
        };
        self.espera = (self.espera - segundos).max(0.0);
        self.energia = (self.energia + self.recarga * recargando).min(self.capacidad);

        self.quiere_disparar = if ordenes.disparar {
            RECORDAR
        } else if arma == Arma::Rapida {
            // Al soltar no sale ni uno más.
            0.0
        } else {
            self.quiere_disparar - segundos
        };
        if self.quiere_disparar > 0.0 && self.espera == 0.0 && self.puede_disparar() {
            self.quiere_disparar = 0.0;
            if arma == Arma::Normal && !self.config.sin_gasto {
                self.energia = (self.energia - 1.0).max(0.0);
            }
            // Lo que sobró del fotograma cuenta para el siguiente: si no, el tiro rápido iría más
            // despacio de lo que dice su cadencia.
            let sobra = if arma == Arma::Normal { 0.0 } else { sobra };
            self.espera = 1.0 / arma.cadencia(&self.config) - sobra;
            let tiro = match arma {
                Arma::Normal => Sonido::TiroNormal,
                Arma::Rapida => Sonido::TiroRapido,
                Arma::Tridente => Sonido::TiroTridente,
                Arma::Canon => Sonido::TiroCanon,
            };
            self.suena(tiro, self.centro(), 1.0);
            self.soltar(arma, &ordenes.mira);
            if !self.config.sin_gasto {
                self.arsenal.gastar();
            }
        }
    }

    /// Los proyectiles de un disparo.
    fn soltar(&mut self, arma: Arma, mira: &Mira) {
        let (centro, color) = (self.centro(), arma.color(&self.config));
        let puntas: &[[f32; 2]] = match arma {
            Arma::Tridente => &TRIANGULO,
            _ => &[[0.0; 2]],
        };
        for punta in puntas {
            let mira = correr(mira, *punta);
            let mut disparo = Disparo::new(centro, &mira, &self.tablero, color);
            match arma {
                Arma::Canon => {
                    disparo.impactos = self.config.potencia_canon;
                    disparo.tamano = 2.4;
                }
                Arma::Rapida => disparo.tamano = 0.75,
                _ => {}
            }
            self.disparos.push(disparo);
        }
    }

    fn cambiar_arma(&mut self, ordenes: &Ordenes) {
        let antes = self.arsenal.actual;
        if ordenes.otra_arma {
            self.arsenal.siguiente();
        }
        if let Some(arma) = ordenes.arma {
            self.arsenal.elegir(arma);
        }
        if self.arsenal.actual != antes {
            // No hereda la espera de un arma más lenta.
            self.espera = self.espera.min(1.0 / self.cadencia);
        }
    }

    /// Cada cierto tiempo sale una ayuda, si no hay ya demasiadas.
    fn sacar_ayudas(&mut self, segundos: f32) {
        if let Some((_, hace)) = &mut self.recogido {
            *hace += segundos;
        }
        if self.ayudas.len() >= self.config.ayudas_a_la_vez || self.ganada() {
            return;
        }
        self.espera_ayuda -= segundos;
        if self.espera_ayuda > 0.0 {
            return;
        }
        self.espera_ayuda = self.config.espera_ayudas * (0.5 + self.azar.parte());
        let yo = self.cuerpo.sitio;
        let lejos = |s: &[f32; 2]| (s[0] - yo[0]).hypot(s[1] - yo[1]);
        let mut sitios = huecos(&self.tablero, 1.5);
        sitios.retain(|s| self.ayudas.iter().all(|a| a.sitio != *s) && lejos(s) > 1.5);
        let buenos = |s: &&[f32; 2]| (AYUDA_CERCA..AYUDA_LEJOS).contains(&lejos(s));
        let Some(sitio) = sitios.iter().find(buenos).or(sitios.first()).copied() else {
            return;
        };
        if let Some(premio) = self.premios.pop() {
            let color = premio.color(&self.config);
            self.destello([sitio[0], ALTURA_DIANA, sitio[1]], color, 1.0);
            self.ayudas.push(Ayuda {
                sitio,
                premio,
                color,
                abierta: false,
            });
        }
    }

    /// Coge las ayudas por las que pasa. La salud se queda ahí si no falta ninguna cara.
    fn recoger(&mut self) {
        let ([x, z], pies) = (self.cuerpo.sitio, self.cuerpo.pies);
        let entero = self.cuerpo.solido.quedan() == self.cuerpo.solido.total();
        let coge = |a: &Ayuda| {
            let cerca = (a.sitio[0] - x).hypot(a.sitio[1] - z) < RECOGER && pies < 1.0;
            cerca && !(entero && a.premio == Premio::Salud)
        };
        while let Some(i) = self.ayudas.iter().position(coge) {
            let ayuda = self.ayudas.remove(i);
            match ayuda.premio {
                Premio::Salud => {
                    for _ in 0..self.config.caras_salud {
                        self.cuerpo.solido.recuperar();
                    }
                }
                Premio::Arma(arma) => self.arsenal.recoger(arma, arma.municion(&self.config)),
            }
            self.recogido = Some((ayuda.premio, 0.0));
            self.destello(self.centro(), ayuda.color, 1.2);
            let sonido = match ayuda.premio {
                Premio::Salud => Sonido::RecogeSalud,
                Premio::Arma(_) => Sonido::RecogeArma,
            };
            self.suena(sonido, self.centro(), 1.0);
        }
    }

    /// Quieto un rato y sin recibir daño, va recuperando caras.
    fn curar(&mut self, segundos: f32, ordenes: &Ordenes) {
        if ordenes.mover != [0.0; 2] || ordenes.saltar {
            self.quieto = 0.0;
            return;
        }
        self.quieto += segundos;
        if self.quieto >= self.espera_curacion + self.ritmo_curacion {
            self.quieto -= self.ritmo_curacion;
            if let Some(sitio) = self.cuerpo.solido.recuperar() {
                self.destello(suma(self.centro(), sitio), self.color, 0.35);
            }
        }
    }

    fn mover_enemigos(&mut self, segundos: f32) {
        let a_salvo = self.a_salvo();
        if a_salvo {
            // Al entrar en la zona segura le pierden la pista.
            self.enemigos.iter_mut().for_each(Enemigo::perder_de_vista);
        }
        let jugador = (self.vivo() && !a_salvo).then(|| Jugador {
            sitio: self.cuerpo.sitio,
            centro: self.centro(),
        });
        let atacantes = [self.config.atacantes, self.config.atacantes_tetraedros];
        repartir_turnos(&mut self.enemigos, atacantes, jugador);
        let mut enemigos = std::mem::take(&mut self.enemigos);
        let mut golpes = Vec::new();
        let mut descargados = 0;
        for i in 0..enemigos.len() {
            let mut otros: Vec<_> = (enemigos.iter().enumerate())
                .filter(|(j, _)| *j != i)
                .flat_map(|(_, e)| e.cuerpo.estorbos())
                .collect();
            if self.vivo() {
                otros.push((self.cuerpo.sitio, self.cuerpo.pies));
            }
            let e = &mut enemigos[i];
            if self.paralizado && e.tipo.frena() {
                // Al liberarse le queda lo que tardan en cargar para escapar.
                e.descargar(descargados);
                descargados += e.ve as usize;
            }
            let dispara = e.avanzar(segundos, &self.tablero, jugador, &otros, &mut self.azar);
            if e.sorprendido {
                self.suena(Sonido::Alarma, e.cuerpo.centro(), e.tipo.tono());
            }
            let pies = self.cuerpo.pies;
            if jugador.is_some_and(|j| e.arrolla(j, pies)) {
                golpes.push((e.cuerpo.centro(), e.dano));
            }
            if let (true, Some(jugador)) = (dispara, jugador) {
                let centro = e.cuerpo.centro();
                for (boca, blanco) in e.tiros(jugador.centro) {
                    let mut disparo = Disparo::enemigo(boca, blanco, e.color, e.dano);
                    disparo.frena = e.tipo.frena();
                    self.disparos.push(disparo);
                    if e.tipo.es_largo() {
                        self.destello(boca, e.color, 0.45);
                    }
                }
                self.suena(Sonido::TiroEnemigo, centro, e.tipo.tono());
            }
        }
        self.enemigos = enemigos;
        for (desde, dano) in golpes {
            self.arrollar(desde, dano);
        }
        self.pisar_enemigos();
        self.zumbar(segundos);
    }

    /// Los que flotan se oyen levitar al pasar cerca, cada tipo a lo suyo.
    fn zumbar(&mut self, segundos: f32) {
        self.zumbido = (self.zumbido - segundos).max(0.0);
        if self.zumbido > 0.0 {
            return;
        }
        let yo = self.centro();
        for sonido in TIPOS.into_iter().filter_map(Tipo::zumbido) {
            let mut pasan: Vec<_> = (self.enemigos.iter())
                .filter(|e| e.tipo.zumbido() == Some(sonido) && e.se_mueve)
                .map(|e| (largo(resta(e.cuerpo.centro(), yo)), e.cuerpo.centro()))
                .filter(|(lejos, _)| *lejos < ZUMBIDO)
                .collect();
            pasan.sort_by(|a, b| a.0.total_cmp(&b.0));
            for (_, sitio) in pasan.into_iter().take(ZUMBAN) {
                self.zumbido = ENTRE_ZUMBIDOS;
                self.suena(sonido, sitio, 1.0);
            }
        }
    }

    fn mover_jefe(&mut self, segundos: f32) {
        let jugador = (self.vivo() && !self.a_salvo()).then(|| Jugador {
            sitio: self.cuerpo.sitio,
            centro: self.centro(),
        });
        let Some(jefe) = &mut self.jefe else { return };
        if jugador.is_none() && (jefe.ve || jefe.alerta()) {
            jefe.olvidar();
        }
        let dispara = jefe.avanzar(segundos, &self.tablero, jugador, &mut self.azar);
        if jefe.sorprendido {
            let sitio = jefe.centro;
            self.suena(Sonido::Alarma, sitio, 0.5);
        }
        // Zumba siempre, porque nunca se posa. De lejos se va perdiendo solo.
        self.zumbido_jefe = (self.zumbido_jefe - segundos).max(0.0);
        if let (true, Some(jefe)) = (self.zumbido_jefe == 0.0, &self.jefe) {
            let sitio = jefe.centro;
            self.zumbido_jefe = ENTRE_ZUMBIDOS;
            self.suena(Sonido::LevitaJefe, sitio, 1.0);
        }
        let Some(jefe) = &self.jefe else { return };
        if let (true, Some(jugador)) = (dispara, jugador) {
            let centro = jefe.centro;
            let mut disparo = Disparo::enemigo(centro, jugador.centro, jefe.color, jefe.dano);
            disparo.tamano = 2.2;
            let color = jefe.color;
            self.disparos.push(disparo);
            self.destello(centro, color, 1.8);
            self.suena(Sonido::TiroJefe, centro, 1.0);
        }
    }

    fn herir_jefe(&mut self, impactos: usize, rumbo: V3) {
        let tirador = self.centro();
        let Some(jefe) = &mut self.jefe else { return };
        let puntas = jefe.herir(impactos, rumbo, tirador);
        let (centro, color, vida) = (jefe.centro, jefe.color, jefe.vida);
        for (sitio, normal) in puntas {
            self.saltar_cara(suma(centro, sitio), normal, color);
        }
        if vida == 0 {
            self.jefe = None;
            // Revienta a lo grande.
            self.destello(centro, color, 6.0);
            self.suena(Sonido::EstallaJefe, self.centro(), 1.0);
            for _ in 0..7 {
                let lado = [0; 3].map(|_| (self.azar.parte() - 0.5) * 2.4);
                self.reventar(suma(centro, lado), color);
            }
        }
    }

    /// Lo que hay en un punto, o a menos de cierta distancia si no es del tablero.
    fn que_hay(&self, punto: V3, margen: f32) -> Option<Blanco> {
        let [x, y, z] = punto;
        let cerca = |centro: V3, radio: f32| largo(resta(punto, centro)) < radio + margen;
        let enemigo = |e: &Enemigo| e.cuerpo.toca(punto, IMPACTO, margen);
        let diana = |[a, b]: &[f32; 2]| cerca([*a, ALTURA_DIANA, *b], RADIO_DIANA);
        if (self.jefe.iter()).any(|j| cerca(j.centro, IMPACTO_JEFE)) {
            Some(Blanco::Jefe)
        } else if let Some(i) = self.enemigos.iter().position(enemigo) {
            Some(Blanco::Enemigo(i))
        } else if let Some(i) = self.dianas.iter().position(diana) {
            Some(Blanco::Diana(i))
        } else if let Some(i) = (self.ayudas.iter()).position(|a| !a.abierta && diana(&a.sitio)) {
            Some(Blanco::Ayuda(i))
        } else {
            let choca = (self.tablero.altura(x, z)).is_some_and(|altura| y <= altura);
            choca.then_some(Blanco::Tablero)
        }
    }

    /// Si en un punto hay algo a lo que apuntar.
    pub fn hay_algo(&self, punto: V3) -> bool {
        self.que_hay(punto, 0.0).is_some()
    }

    fn mover_disparos(&mut self, segundos: f32) {
        let pasos = (VELOCIDAD_DISPARO * segundos / PASO).ceil().max(1.0) as usize;
        let paso = VELOCIDAD_DISPARO * segundos / pasos as f32;
        let (columnas, filas) = (self.tablero.columnas, self.tablero.filas);
        let mut disparos = std::mem::take(&mut self.disparos);
        disparos.retain_mut(|d| {
            d.vida -= segundos;
            for _ in 0..pasos {
                d.avanzar(paso);
                if self.impacta(d, paso) {
                    return false;
                }
                self.rozar(d);
            }
            // Los enemigos, fuera del tablero ya no tienen a qué darle.
            let [x, _, z] = d.sitio;
            let dentro = |n: f32, total: usize| n > -5.0 && n < total as f32 + 5.0;
            d.vida > 0.0 && (d.dano.is_none() || dentro(x, columnas) && dentro(z, filas))
        });
        // Volver a empezar puede haber dejado alguno nuevo.
        disparos.append(&mut self.disparos);
        self.disparos = disparos;
    }

    /// Los enemigos por los que pasa cerca un disparo del jugador reaccionan como si les diera,
    /// si no hay un muro en medio.
    fn rozar(&mut self, d: &Disparo) {
        if d.dano.is_some() {
            return;
        }
        for e in &mut self.enemigos {
            let centro = e.cuerpo.mas_cerca(d.sitio);
            if largo(resta(centro, d.sitio)) < ROZA && se_ven(&self.tablero, d.sitio, centro) {
                e.recibir(suma(d.origen, d.desvio), self.config.alerta_enemigos);
            }
        }
    }

    /// Comprueba si un disparo ha dado en algo, y hace lo que toque.
    fn impacta(&mut self, d: &Disparo, paso: f32) -> bool {
        // Un paso atrás, para que el destello no quede dentro de un muro.
        let antes = suma(d.sitio, por(d.rumbo, -paso));
        let [x, y, z] = d.sitio;
        if let Some(dano) = d.dano {
            // Los de los enemigos pasan entre ellos, pero no entran en la zona segura.
            if self.tablero.a_salvo([x, z], 0.0) {
                self.destello(antes, d.color, 0.3);
                self.suena(Sonido::Choque, antes, 1.0);
                return true;
            }
            if self.vivo() && largo(resta(d.sitio, self.centro())) < IMPACTO + 0.05 {
                if d.frena {
                    self.frenar(d.color);
                }
                self.herir(dano, por(d.rumbo, -1.0));
                return true;
            }
            let choca = (self.tablero.altura(x, z)).is_some_and(|altura| y <= altura);
            if choca {
                self.destello(antes, d.color, 0.5);
                self.suena(Sonido::Choque, antes, 1.0);
            }
            return choca;
        }
        match self.que_hay(d.sitio, 0.06) {
            None => return false,
            Some(Blanco::Tablero) => {
                self.destello(antes, d.color, 0.5);
                // Un disparo mayor da un golpe más grave.
                self.suena(Sonido::Choque, antes, d.tamano.powf(-0.5));
            }
            Some(Blanco::Jefe) => {
                self.destello(antes, d.color, 0.7);
                self.suena(Sonido::HiereJefe, antes, 1.0);
                self.herir_jefe(d.impactos, d.rumbo);
            }
            Some(Blanco::Enemigo(i)) => {
                let (habia, tipo) = (self.enemigos.len(), self.enemigos[i].tipo);
                // De donde salió el disparo, aunque el jugador ya no esté ahí.
                let origen = suma(d.origen, d.desvio);
                self.enemigos[i].recibir(origen, self.config.alerta_enemigos);
                for _ in 0..d.impactos {
                    self.herir_enemigo(i, por(d.rumbo, -1.0), d.sitio);
                    if self.enemigos.len() < habia {
                        break;
                    }
                }
                let sonido = if self.enemigos.len() < habia {
                    if tipo.caza() {
                        Sonido::Estrella
                    } else {
                        Sonido::EstallaEnemigo
                    }
                } else {
                    Sonido::HiereEnemigo
                };
                // El de los estrellados ya es solo suyo.
                let tono = if sonido == Sonido::Estrella {
                    1.0
                } else {
                    tipo.tono()
                };
                self.suena(sonido, antes, tono);
            }
            Some(Blanco::Ayuda(i)) => {
                // Se rompe y queda lo que tenía dentro.
                let ayuda = &mut self.ayudas[i];
                ayuda.abierta = true;
                let (color, [x, z]) = (ayuda.color, ayuda.sitio);
                let sitio = [x, ALTURA_DIANA, z];
                self.particulas(sitio, [0.0; 3], color, 30);
                self.destello(sitio, color, 1.0);
                self.suena(Sonido::Rompe, sitio, 1.0);
            }
            Some(Blanco::Diana(i)) => {
                let [x, z] = self.dianas.remove(i);
                self.destello([x, ALTURA_DIANA, z], self.color_dianas, 1.4);
                self.suena(Sonido::Rompe, [x, ALTURA_DIANA, z], 1.0);
            }
        }
        true
    }

    /// Un disparo de un tetraedro: no hace daño, pero va más despacio un tiempo. Con otro antes de que
    /// se le pase, más despacio todavía, hasta quedarse parado. Desde ahí, ninguno más hasta que se
    /// libere del todo: si no, no podría escapar.
    fn frenar(&mut self, color: u32) {
        if self.config.freno == 0.0 || self.paralizado || self.ganada() {
            return;
        }
        if self.freno == 0.0 {
            self.frenado = 0.0;
        }
        // Cada uno dura lo suyo entero, y al pasarse se queda en el anterior.
        let hasta_pararlo = (100.0 / self.config.freno).ceil();
        self.freno = (self.frenos() + 1.0).min(hasta_pararlo) * self.config.tiempo_freno;
        self.paralizado = self.lentitud() >= 1.0;
        self.suena(Sonido::Frena, self.centro(), 1.0);
        self.destello(self.centro(), color, 1.0);
    }

    /// Un enemigo que embiste golpea al jugador desde un sitio: le quita caras y lo aparta.
    fn arrollar(&mut self, desde: V3, dano: usize) {
        // Otro ha podido eliminarlo en este mismo instante.
        if self.ganada() || !self.vivo() {
            return;
        }
        let hacia = resta(desde, self.centro());
        let lejos = hacia[0].hypot(hacia[2]).max(1e-3);
        let rapidez = self.config.empuje * 2.0 * RADIO / EMPUJON;
        self.empujado = ([0, 2].map(|i| -hacia[i] / lejos * rapidez), EMPUJON);
        self.suena(Sonido::Choque, desde, 0.5);
        self.herir(dano, unitario(hacia));
    }

    /// El jugador recibe un impacto que viene de una dirección.
    fn herir(&mut self, dano: usize, desde: V3) {
        let centro = self.centro();
        if dano == 0 {
            return;
        }
        if self.config.sin_dano && !self.a_salvo() {
            // Con el truco da, pero no hace nada.
            self.suena(Sonido::Choque, centro, 1.0);
        }
        // Lo que aún vuele al eliminar al último ya no hace daño.
        if self.config.sin_dano || self.a_salvo() || self.ganada() {
            return;
        }
        (self.herido, self.quieto) = (0.0, 0.0);
        if self.cuerpo.solido.quedan() == 0 {
            self.reventar(centro, self.color);
            self.suena(Sonido::EstallaPropio, centro, 1.0);
            self.vidas -= 1;
            self.eliminado = Some(ELIMINADO);
            self.disparos.clear();
            self.freno = 0.0;
            self.enemigos.iter_mut().for_each(Enemigo::olvidar);
            if let Some(jefe) = &mut self.jefe {
                jefe.atencion = Atencion::NINGUNA;
            }
            return;
        }
        // Cuanto más daño, más grave.
        self.suena(Sonido::HierePropio, centro, 1.1 - 0.06 * dano.min(6) as f32);
        for _ in 0..dano {
            if let Some((sitio, normal)) = self.cuerpo.solido.perder(desde) {
                self.saltar_cara(suma(centro, sitio), normal, self.color);
            }
        }
    }

    /// Un impacto que viene de una dirección y da en un punto.
    fn herir_enemigo(&mut self, i: usize, desde: V3, punto: V3) {
        let e = &mut self.enemigos[i];
        let (centro, color) = (e.cuerpo.centro(), e.color);
        // Como al jugador: solo lo elimina un impacto cuando ya no le quedaban caras.
        let Some(quita) = e.encajar(self.dano) else {
            self.destello(punto, color, 0.35);
            return;
        };
        let caras: Vec<_> = (0..quita)
            .map_while(|_| e.cuerpo.perder(desde, punto))
            .collect();
        if caras.is_empty() {
            for parte in self.enemigos.remove(i).cuerpo.centros() {
                self.reventar(parte, color);
            }
        }
        for (sitio, normal) in caras {
            self.saltar_cara(suma(centro, sitio), normal, color);
        }
    }

    /// La pequeña explosión de una cara al perderla: trozos alargados y una llama en el centro.
    fn saltar_cara(&mut self, sitio: V3, normal: V3, color: u32) {
        self.particulas(sitio, por(normal, 1.6), color, 18);
        self.destello(sitio, FUEGO, 0.28);
    }

    /// La explosión de un cuerpo entero.
    fn reventar(&mut self, sitio: V3, color: u32) {
        self.particulas(sitio, [0.0, 1.0, 0.0], color, 60);
        self.particulas(sitio, [0.0; 3], FUEGO, 15);
        self.destello(sitio, color, 1.6);
        self.destello(sitio, FUEGO, 0.8);
    }

    fn suena(&mut self, sonido: Sonido, sitio: V3, tono: f32) {
        self.sucesos.push(Suceso {
            sonido,
            sitio,
            tono,
        });
    }

    fn destello(&mut self, sitio: V3, color: u32, radio: f32) {
        self.destellos.push(Destello {
            sitio,
            color,
            radio,
            edad: 0.0,
        });
    }

    fn particulas(&mut self, sitio: V3, empuje: V3, color: u32, cuantas: usize) {
        for _ in 0..cuantas {
            let velocidad = suma(por(self.azar.flecha(), 2.4), empuje);
            self.particulas.push(Particula {
                sitio,
                velocidad,
                color,
                edad: 0.0,
                vida: 0.35 + 0.35 * self.azar.parte(),
            });
        }
    }
}

/// Las ayudas de un nivel, al azar: no se repite ninguna hasta que han salido todas.
fn repartir_premios(cuantos: usize, azar: &mut Azar) -> Vec<Premio> {
    let mut premios = Vec::new();
    while premios.len() < cuantos {
        let mut otros = PREMIOS;
        azar.barajar(&mut otros);
        premios.extend(otros);
    }
    // Se sacan por el final.
    premios.truncate(cuantos);
    premios
}

/// La misma línea de la mira, corrida hacia la derecha y hacia arriba según se ve.
fn correr(mira: &Mira, [lado, alto]: [f32; 2]) -> Mira {
    // También al apuntar hacia arriba: el plano es el de la vista.
    let derecha = unitario(vectorial(mira.rayo, [0.0, 1.0, 0.0]));
    let arriba = vectorial(derecha, mira.rayo);
    Mira {
        ojo: suma(mira.ojo, suma(por(derecha, lado), por(arriba, alto))),
        ..*mira
    }
}

/// Los centros de los huecos a los que se puede llegar, barajados, sin los más cercanos a la
/// salida.
fn huecos(tablero: &Tablero, lejos: f32) -> Vec<[f32; 2]> {
    let llega = tablero.alcanzables();
    let mitad = tablero.divisiones / 2;
    let mut sitios = Vec::new();
    for f in 0..tablero.filas {
        for c in 0..tablero.columnas {
            let (x, z) = (
                c * tablero.divisiones + mitad,
                f * tablero.divisiones + mitad,
            );
            let sitio = [c as f32 + 0.5, f as f32 + 0.5];
            // Encima de un obstáculo, un enemigo empezaría metido en él.
            let libre = tablero.tope(sitio, CUERPO) == 0.0;
            if libre && llega[z * tablero.ancho() + x] && de_la_salida(tablero, sitio) >= lejos {
                sitios.push(sitio);
            }
        }
    }
    Azar::new().barajar(&mut sitios);
    sitios
}

fn de_la_salida(tablero: &Tablero, [x, z]: [f32; 2]) -> f32 {
    let [a, b] = tablero.inicio();
    (x - a).hypot(z - b)
}

/// Saca de la lista unos cuantos sitios, a poder ser lejos de la salida.
fn coger(
    sitios: &mut Vec<[f32; 2]>,
    cuantos: usize,
    lejos: f32,
    tablero: &Tablero,
    nombre: &str,
) -> Vec<[f32; 2]> {
    let mut cogidos = Vec::new();
    for lejos in [lejos, 0.0] {
        sitios.retain(|s| {
            let vale = cogidos.len() < cuantos && de_la_salida(tablero, *s) >= lejos;
            if vale {
                cogidos.push(*s);
            }
            !vale
        });
    }
    if cogidos.len() < cuantos {
        eprintln!("aviso: solo caben {} {nombre} de {cuantos}", cogidos.len());
    }
    cogidos
}

/// Los ortoedros, donde quepan enteros. Quita de la lista los sitios que ocupan.
fn coger_largos(
    sitios: &mut Vec<[f32; 2]>,
    cuantos: usize,
    config: &Config,
    tablero: &Tablero,
) -> Vec<Enemigo> {
    let mut cogidos: Vec<Enemigo> = Vec::new();
    if cuantos == 0 {
        return cogidos;
    }
    let anchurosos = tablero.anchurosos();
    let comunicado = |[x, z]: [f32; 2]| {
        let [c, f] = [x, z].map(|n| (n * tablero.divisiones as f32) as usize);
        anchurosos[f * tablero.ancho() + c]
    };
    for lejos in [LEJOS_DE_LA_SALIDA + LARGO / 2.0, 0.0] {
        while cogidos.len() < cuantos {
            let nuevo = (sitios.iter())
                .filter(|s| de_la_salida(tablero, **s) >= lejos && comunicado(**s))
                .find_map(|s| Enemigo::largo(*s, config, tablero));
            let Some(nuevo) = nuevo else { break };
            let [x, z] = nuevo.cuerpo.sitio;
            sitios.retain(|s| (s[0] - x).hypot(s[1] - z) > LARGO);
            cogidos.push(nuevo);
        }
    }
    if cogidos.len() < cuantos {
        let nombre = Tipo::Ortoedro.nombre();
        eprintln!("aviso: solo caben {} {nombre} de {cuantos}", cogidos.len());
    }
    cogidos
}

/// Hasta dónde se puede alejar la cámara de un punto sin que un muro la tape.
pub fn despejado(tablero: &Tablero, desde: V3, rumbo: V3, distancia: f32) -> f32 {
    let mut d = RADIO;
    while d < distancia {
        let [x, y, z] = suma(desde, por(rumbo, d));
        if tablero.altura(x, z).is_some_and(|altura| y < altura + 0.1) {
            return (d - 0.1).max(RADIO);
        }
        d += PASO;
    }
    distancia
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::armas::ARMAS;
    use crate::atencion::Senal;
    use crate::barra::{MEDIO_ANCHO, PARTES};
    use std::f32::consts::{FRAC_PI_2, FRAC_PI_4};

    const DT: f32 = 1.0 / 60.0;

    fn mundo(mapa: &str) -> Mundo {
        let config = Config {
            columnas: 11,
            filas: 11,
            con_obstaculos: true,
            // Las pruebas empiezan en la salida: con zona segura no pasaría nada.
            zona_segura: 0.0,
            ..Config::default()
        }
        .sin_enemigos();
        let tablero = Tablero::new(&config, Some(mapa)).unwrap();
        Mundo::new(&config, tablero)
    }

    /// Un mundo de 11 x 11 con un enemigo en un sitio.
    fn con_enemigo(mapa: &str, tipo: Tipo, sitio: [f32; 2]) -> Mundo {
        let mut m = mundo(mapa);
        m.enemigos = vec![Enemigo::new(tipo, sitio, &Config::default())];
        m.total_enemigos = 1;
        m
    }

    fn separacion(a: [f32; 2], b: [f32; 2]) -> f32 {
        (a[0] - b[0]).hypot(a[1] - b[1])
    }

    fn pasar(m: &mut Mundo, segundos: f32, ordenes: Ordenes) {
        for _ in 0..(segundos / DT).round() as usize {
            m.avanzar(DT, &ordenes);
        }
    }

    /// La mira puesta en un punto, vista desde el propio icosaedro.
    fn apunta(m: &Mundo, blanco: V3) -> Mira {
        let hasta = resta(blanco, m.centro());
        Mira {
            ojo: m.centro(),
            rayo: unitario(hasta),
            hasta: largo(hasta),
        }
    }

    fn cerca(a: [f32; 2], b: [f32; 2]) {
        assert!((a[0] - b[0]).hypot(a[1] - b[1]) < 0.02, "{a:?} no es {b:?}");
    }

    #[test]
    fn el_frente_lo_marca_la_mira() {
        for (mover, frente, llega) in [
            ([0.0, 1.0], 0.0, [5.5, 3.5]),
            ([0.0, 1.0], FRAC_PI_2, [7.5, 5.5]),
            ([1.0, 0.0], 0.0, [7.5, 5.5]),
            ([-1.0, 0.0], FRAC_PI_2, [5.5, 3.5]),
            // Las diagonales van a la misma velocidad.
            ([1.0, 1.0], 0.0, [6.914, 4.086]),
            ([1.0, 1.0], -FRAC_PI_4, [5.5, 3.5]),
        ] {
            let mut m = mundo("");
            pasar(
                &mut m,
                0.5,
                Ordenes {
                    mover,
                    frente,
                    ..Default::default()
                },
            );
            cerca(m.cuerpo.sitio, llega);
        }
    }

    #[test]
    fn los_muros_paran_y_en_diagonal_se_resbala() {
        let mut m = mundo("1-11,4");
        pasar(
            &mut m,
            1.0,
            Ordenes {
                mover: [1.0, 1.0],
                ..Default::default()
            },
        );
        assert!(
            (m.cuerpo.sitio[1] - 4.3).abs() < 0.05,
            "{:?}",
            m.cuerpo.sitio
        );
        assert!((m.cuerpo.sitio[0] - 5.5 - 4.0 / 2f32.sqrt()).abs() < 0.05);
        // Tampoco se sale del tablero.
        let mut m = mundo("");
        pasar(
            &mut m,
            5.0,
            Ordenes {
                mover: [1.0, 0.0],
                ..Default::default()
            },
        );
        assert!((m.cuerpo.sitio[0] - 10.7).abs() < 0.05);
    }

    #[test]
    fn pasa_los_obstaculos_deprisa_y_los_muros_no() {
        for (mapa, saltando, pasa) in [
            // También se sube a ellos sin saltar.
            ("o1-11,4.3", false, true),
            ("o1-11,4.3", true, true),
            ("1-11,4.3", true, false),
        ] {
            let mut m = mundo(mapa);
            for i in 0..90 {
                let saltar = saltando && i % 6 == 0;
                m.avanzar(
                    DT,
                    &Ordenes {
                        mover: [0.0, 1.0],
                        saltar,
                        ..Default::default()
                    },
                );
            }
            assert_eq!(
                m.cuerpo.sitio[1] < 3.0,
                pasa,
                "{mapa} {saltando} {:?}",
                m.cuerpo.sitio
            );
        }
    }

    #[test]
    fn se_puede_subir_a_un_obstaculo_y_bajar() {
        let mut m = mundo("o1-11,3-4");
        let andar = Ordenes {
            mover: [0.0, 1.0],
            ..Default::default()
        };
        pasar(&mut m, 0.15, andar);
        m.avanzar(
            DT,
            &Ordenes {
                saltar: true,
                ..andar
            },
        );
        pasar(&mut m, 0.6, andar);
        pasar(&mut m, 0.5, Ordenes::default());
        assert_eq!(m.cuerpo.pies, 0.25);
        pasar(&mut m, 1.0, andar);
        assert_eq!(m.cuerpo.pies, 0.0);
    }

    #[test]
    fn la_barra_da_para_cinco_disparos_y_se_recarga_un_20_por_ciento_mas_despacio() {
        let mut m = mundo("");
        let dispara = Ordenes {
            disparar: true,
            mira: apunta(&m, [5.5, 50.0, 0.0]),
            ..Default::default()
        };
        let mut veces = Vec::new();
        for i in 0..150 {
            let antes = m.energia;
            m.avanzar(DT, &dispara);
            if m.energia < antes - 0.5 {
                veces.push((i as f32 * DT, m.brillo()));
            }
        }
        // Cinco seguidos, uno cada tercio de segundo, y el brillo baja en proporción.
        for (n, (cuando, brillo)) in veces[..5].iter().enumerate() {
            assert!((cuando - n as f32 / 3.0).abs() < 0.04, "{veces:?}");
            assert!((brillo - (4.0 - n as f32) / 5.0).abs() < 0.01, "{veces:?}");
        }
        // El sexto espera a que se recargue uno entero: 1/3 y luego 1/(3 * 0.8) segundos.
        assert!((veces[5].0 - veces[4].0 - 0.75).abs() < 0.05, "{veces:?}");

        // Sin disparar, se llena en 5 / (3 * 0.8) segundos.
        let mut m = mundo("");
        m.energia = 0.0;
        pasar(&mut m, 2.0, Ordenes::default());
        assert!(m.brillo() < 0.98);
        pasar(&mut m, 0.1, Ordenes::default());
        assert_eq!(m.brillo(), 1.0);
    }

    #[test]
    fn el_disparo_va_a_la_mira_rompe_la_diana_y_lo_para_un_muro() {
        for (mapa, queda) in [("", 0), ("4-8,3", 1), ("o4-8,3", 0)] {
            let mut m = mundo(mapa);
            m.dianas = vec![[6.5, 1.5]];
            m.total_dianas = 1;
            let mira = apunta(&m, [6.5, ALTURA_DIANA, 1.5]);
            m.avanzar(
                DT,
                &Ordenes {
                    disparar: true,
                    mira,
                    ..Default::default()
                },
            );
            pasar(&mut m, 0.5, Ordenes::default());
            assert_eq!(m.dianas.len(), queda, "{mapa}");
            assert_eq!((m.vidas > 0 && m.dianas.is_empty()), queda == 0);
            assert!(m.disparos.is_empty());
        }
    }

    #[test]
    fn reparte_las_dianas_donde_se_llega() {
        let config = Config {
            columnas: 5,
            filas: 5,
            dianas: 100,
            ..Config::default()
        }
        .sin_enemigos();
        let tablero = Tablero::new(&config, Some("2,1-5")).unwrap();
        let m = Mundo::new(&config, tablero);
        assert!(m.dianas.iter().all(|[x, _]| *x > 2.0));
        assert!((1..15).contains(&m.dianas.len()));
    }

    #[test]
    fn cada_impacto_quita_una_cara_y_el_siguiente_a_la_ultima_elimina() {
        let mut m = con_enemigo("", Tipo::Octaedro, [3.5, 3.5]);
        for quedan in (0..20).rev() {
            m.herir(1, [1.0, 0.0, 0.0]);
            assert_eq!(m.cuerpo.solido.quedan(), quedan);
        }
        assert!(m.vivo() && !m.particulas.is_empty() && !m.destellos.is_empty());
        m.enemigos[0].cuerpo.solido.perder([1.0, 0.0, 0.0]);
        m.cuerpo.sitio = [8.5, 8.5];
        m.herir(1, [1.0, 0.0, 0.0]);
        assert!(!m.vivo() && m.vidas == 2 && m.fin().is_none());
        // Vuelve entero a la salida, y los enemigos siguen como estaban.
        pasar(&mut m, ELIMINADO + 0.1, Ordenes::default());
        assert!(m.vivo());
        assert_eq!(m.cuerpo.sitio, m.tablero.inicio());
        assert_eq!(m.cuerpo.solido.quedan(), 20);
        assert_eq!(m.enemigos[0].cuerpo.solido.quedan(), 7);
        for _ in 0..2 {
            m.herir(50, [1.0, 0.0, 0.0]);
            assert!(m.vivo(), "aunque quite muchas, falta un disparo más");
            m.herir(1, [1.0, 0.0, 0.0]);
            pasar(&mut m, ELIMINADO + 0.1, Ordenes::default());
        }
        assert_eq!((m.vidas, m.fin()), (0, Some(Final::Derrota)));
    }

    #[test]
    fn un_enemigo_pierde_dos_caras_por_disparo_y_cae_con_uno_mas() {
        for (tipo, caras) in TIPOS.into_iter().zip([4, 6, 8, 12, 12, 20]) {
            let mut m = con_enemigo("", tipo, [5.5, 2.5]);
            m.enemigos[0].cuerpo.solido.asentar(9.0);
            for disparos in 1..=caras / 2 {
                m.herir_enemigo(0, [0.0, 0.0, 1.0], [0.0; 3]);
                assert_eq!(m.enemigos[0].cuerpo.solido.quedan(), caras - 2 * disparos);
            }
            assert!(m.fin().is_none());
            m.herir_enemigo(0, [0.0, 0.0, 1.0], [0.0; 3]);
            pasar(&mut m, 1.0, Ordenes::default());
            assert_eq!(m.fin(), Some(Final::Victoria));
        }
    }

    #[test]
    fn se_gana_al_eliminar_al_ultimo_enemigo_aunque_queden_dianas() {
        let config = Config {
            dianas: 5,
            ..Config::default()
        };
        let tablero = Tablero::new(&config, Some("")).unwrap();
        let mut m = Mundo::new(&config, tablero);
        assert_eq!((m.enemigos.len(), m.dianas.len()), (18, 5));
        while !m.enemigos.is_empty() {
            pasar(&mut m, 1.0, Ordenes::default());
            assert!(m.fin().is_none());
            m.herir_enemigo(0, [0.0, 0.0, 1.0], [0.0; 3]);
        }
        pasar(&mut m, 2.0, Ordenes::default());
        assert_eq!((m.fin(), m.dianas.len()), (Some(Final::Victoria), 5));
    }

    #[test]
    fn el_disparo_propio_da_al_enemigo() {
        let mut m = con_enemigo("", Tipo::Hexaedro, [5.5, 2.5]);
        let mira = apunta(&m, m.enemigos[0].cuerpo.centro());
        let dispara = Ordenes {
            disparar: true,
            mira,
            ..Default::default()
        };
        m.avanzar(DT, &dispara);
        pasar(&mut m, 0.3, Ordenes::default());
        assert_eq!(m.enemigos[0].cuerpo.solido.quedan(), 4);
        // Si solo le queda una, la pierde, pero no cae hasta el siguiente.
        for _ in 0..3 {
            m.enemigos[0].cuerpo.solido.perder([0.0, 0.0, 1.0]);
        }
        m.herir_enemigo(0, [0.0, 0.0, 1.0], [0.0; 3]);
        assert_eq!(m.enemigos[0].cuerpo.solido.quedan(), 0);
        m.herir_enemigo(0, [0.0, 0.0, 1.0], [0.0; 3]);
        assert!(m.enemigos.is_empty());
    }

    #[test]
    fn los_que_disparan_quitan_sus_caras_cada_tres_segundos() {
        for (tipo, dano) in [
            (Tipo::Hexaedro, 1),
            (Tipo::Octaedro, 1),
            (Tipo::Estrellado, 3),
        ] {
            let mut m = con_enemigo("", tipo, [5.5, 2.0]);
            pasar(&mut m, 1.2, Ordenes::default());
            assert_eq!(m.cuerpo.solido.quedan(), 20 - dano, "{tipo:?}");
            pasar(&mut m, 2.0, Ordenes::default());
            assert_eq!(m.cuerpo.solido.quedan(), 20 - dano, "{tipo:?}");
            pasar(&mut m, 1.0, Ordenes::default());
            assert_eq!(m.cuerpo.solido.quedan(), 20 - 2 * dano, "{tipo:?}");
        }
        // Detrás de un muro no ven ni disparan.
        let mut m = con_enemigo("1-11,4", Tipo::Octaedro, [5.5, 2.0]);
        pasar(&mut m, 5.0, Ordenes::default());
        assert_eq!(m.cuerpo.solido.quedan(), 20);
    }

    #[test]
    fn solo_disparan_dos_a_la_vez_y_el_turno_pasa_a_otro() {
        let quien = |m: &Mundo| -> Vec<u32> {
            let mut colores: Vec<_> = m.disparos.iter().map(|d| d.color).collect();
            colores.sort();
            colores.dedup();
            colores
        };
        let mut m = mundo("");
        let config = Config::default();
        // Cinco que disparan alrededor, y cada uno con su color para reconocerlo.
        for (i, sitio) in [[5.5, 2.5], [2.5, 5.5], [8.5, 5.5], [5.5, 9.5], [1.5, 1.5]]
            .into_iter()
            .enumerate()
        {
            let mut e = Enemigo::new(Tipo::Octaedro, sitio, &config);
            e.color = i as u32;
            m.enemigos.push(e);
        }
        let mut vistos = Vec::new();
        for _ in 0..600 {
            m.avanzar(DT, &Ordenes::default());
            vistos.extend(quien(&m));
        }
        vistos.sort();
        vistos.dedup();
        assert_eq!(vistos.len(), 2, "{vistos:?}");

        // Al eliminar a uno de los dos, entra otro.
        let fuera = vistos[0];
        m.enemigos.retain(|e| e.color != fuera);
        let mut nuevos = Vec::new();
        for _ in 0..300 {
            m.avanzar(DT, &Ordenes::default());
            nuevos.extend(quien(&m));
        }
        nuevos.sort();
        nuevos.dedup();
        assert_eq!(nuevos.len(), 2, "{nuevos:?}");
        assert!(nuevos.contains(&vistos[1]) && !nuevos.contains(&fuera));
    }

    /// Le da un disparo al primer enemigo desde donde está el jugador.
    fn acertar(m: &mut Mundo) {
        let caras = m.enemigos[0].cuerpo.solido.quedan();
        let mira = apunta(m, m.enemigos[0].cuerpo.centro());
        m.espera = 0.0;
        m.avanzar(
            DT,
            &Ordenes {
                disparar: true,
                mira,
                ..Default::default()
            },
        );
        for _ in 0..60 {
            if m.enemigos[0].cuerpo.solido.quedan() < caras {
                return;
            }
            m.avanzar(DT, &Ordenes::default());
        }
        panic!("no le ha dado");
    }

    fn con_vista(mapa: &str, tipo: Tipo, sitio: [f32; 2], vision: f32) -> Mundo {
        let mut m = con_enemigo(mapa, tipo, sitio);
        let config = Config {
            vision_enemigos: vision,
            ..Config::default()
        };
        m.enemigos = vec![Enemigo::new(tipo, sitio, &config)];
        m
    }

    #[test]
    fn al_recibir_un_disparo_de_lejos_ve_quien_ha_sido_y_contraataca() {
        for tipo in [Tipo::Hexaedro, Tipo::Octaedro, Tipo::Dodecaedro] {
            let mut m = con_vista("", tipo, [5.5, 1.5], 2.0);
            pasar(&mut m, 0.1, Ordenes::default());
            assert!(!m.enemigos[0].ve);
            acertar(&mut m);
            pasar(&mut m, 0.1, Ordenes::default());
            let senal = |m: &Mundo| m.enemigos[0].atencion.senal().map(|s| s.0);
            assert!(m.enemigos[0].ve);
            assert_eq!(senal(&m), Some(Senal::Descubre));
            m.sucesos.clear();
            pasar(&mut m, 1.2, Ordenes::default());
            assert_eq!(senal(&m), Some(Senal::Ataca));
            let dispara = m.sucesos.iter().any(|s| s.sonido == Sonido::TiroEnemigo);
            // El dodecaedro no dispara: se le echa encima.
            assert_eq!(dispara, tipo != Tipo::Dodecaedro);
            let lejos = separacion(m.enemigos[0].cuerpo.sitio, m.cuerpo.sitio);
            assert!(dispara || lejos < 2.5, "{lejos}");
        }
    }

    #[test]
    fn el_dodecaedro_embiste_sin_disparar_y_en_cada_golpe_quita_dos_caras_y_aparta() {
        let mut m = con_enemigo("", Tipo::Dodecaedro, [5.5, 0.5]);
        let antes = m.cuerpo.sitio;
        pasar(&mut m, 0.5, Ordenes::default());
        assert_eq!(m.enemigos[0].cuerpo.sitio, [5.5, 0.5]);
        // Va un 10 % más lento que el jugador.
        pasar(&mut m, 0.2, Ordenes::default());
        let sitio = m.enemigos[0].cuerpo.sitio;
        pasar(&mut m, 0.3, Ordenes::default());
        let rapidez = separacion(sitio, m.enemigos[0].cuerpo.sitio) / 0.3;
        assert!((rapidez - 3.6).abs() < 0.05, "{rapidez}");
        while m.cuerpo.solido.quedan() == 20 {
            m.avanzar(DT, &Ordenes::default());
            assert!(m.reloj < 3.0 && m.disparos.is_empty());
        }
        assert_eq!(m.cuerpo.solido.quedan(), 18);
        // Lo aparta la mitad de lo que mide, hacia donde iba, y espera un momento.
        pasar(&mut m, 1.0, Ordenes::default());
        cerca(m.cuerpo.sitio, [antes[0], antes[1] + RADIO]);
        assert_eq!(m.cuerpo.solido.quedan(), 18);
        // Después vuelve a la carga.
        pasar(&mut m, 0.6, Ordenes::default());
        assert_eq!(m.cuerpo.solido.quedan(), 16);
        assert!(m.disparos.is_empty());
    }

    #[test]
    fn el_golpe_del_dodecaedro_no_mete_en_un_muro_ni_llega_a_quien_esta_a_salvo() {
        // El muro está justo detrás del jugador.
        let mut m = con_enemigo("1-11,7", Tipo::Dodecaedro, [5.5, 2.5]);
        pasar(&mut m, 6.0, Ordenes::default());
        assert!(m.cuerpo.solido.quedan() <= 16 && m.cuerpo.sitio[1] < 6.0);
        assert!(m.tablero.cabe_en(m.cuerpo.sitio));
        // Con el truco no quita caras, pero aparta.
        let mut m = con_enemigo("", Tipo::Dodecaedro, [5.5, 2.5]);
        m.config.sin_dano = true;
        let antes = m.cuerpo.sitio;
        pasar(&mut m, 2.2, Ordenes::default());
        assert_eq!(m.cuerpo.solido.quedan(), 20);
        assert!(separacion(antes, m.cuerpo.sitio) > 0.3);
        // En la zona segura, nada.
        let config = Config {
            columnas: 11,
            filas: 11,
            ..Config::default()
        }
        .sin_enemigos();
        let mut m = Mundo::new(&config, Tablero::new(&config, Some("")).unwrap());
        m.enemigos = vec![Enemigo::new(Tipo::Dodecaedro, [5.5, 2.5], &config)];
        let antes = m.cuerpo.sitio;
        pasar(&mut m, 8.0, Ordenes::default());
        assert_eq!((m.cuerpo.solido.quedan(), m.cuerpo.sitio), (20, antes));
    }

    #[test]
    fn los_dodecaedros_embisten_todos_a_la_vez_sin_gastar_turnos() {
        let mut m = mundo("");
        for sitio in [[5.5, 1.5], [1.5, 5.5], [9.5, 5.5]] {
            (m.enemigos).push(Enemigo::new(Tipo::Dodecaedro, sitio, &Config::default()));
        }
        m.enemigos
            .push(Enemigo::new(Tipo::Octaedro, [5.5, 9.5], &Config::default()));
        pasar(&mut m, 1.1, Ordenes::default());
        for e in &m.enemigos[..3] {
            assert!(separacion(e.cuerpo.sitio, m.cuerpo.sitio) < 3.0);
        }
        assert!(m.sucesos.iter().any(|s| s.sonido == Sonido::TiroEnemigo));
    }

    #[test]
    fn si_no_ve_quien_le_dispara_se_cubre_veinte_segundos() {
        for tipo in [Tipo::Tetraedro, Tipo::Octaedro, Tipo::Dodecaedro] {
            let mut m = con_vista("2-3,3", tipo, [5.5, 1.5], 0.5);
            acertar(&mut m);
            let peligro = m.centro();
            let senal = |m: &Mundo| m.enemigos[0].atencion.senal().map(|s| s.0);
            pasar(&mut m, 0.1, Ordenes::default());
            assert_eq!(senal(&m), Some(Senal::Alerta));
            pasar(&mut m, 5.9, Ordenes::default());
            // Ya está detrás del muro, y ahí se queda.
            let sitio = m.enemigos[0].cuerpo.sitio;
            assert!(!se_ven(&m.tablero, peligro, m.enemigos[0].cuerpo.centro()));
            assert!(!m.enemigos[0].ve && sitio[1] < 2.0, "{tipo:?} {sitio:?}");
            pasar(&mut m, 13.5, Ordenes::default());
            assert_eq!(senal(&m), Some(Senal::Alerta));
            assert_eq!(m.enemigos[0].cuerpo.sitio, sitio);
            pasar(&mut m, 0.8, Ordenes::default());
            assert_eq!(senal(&m), None);
            // Después vuelve a su ronda.
            pasar(&mut m, 4.0, Ordenes::default());
            assert_ne!(m.enemigos[0].cuerpo.sitio, sitio, "{tipo:?}");
        }
        // Sin nada detrás de lo que ponerse, se aleja.
        let mut m = con_vista("", Tipo::Octaedro, [5.5, 2.5], 0.5);
        acertar(&mut m);
        pasar(&mut m, 6.0, Ordenes::default());
        assert!(separacion(m.enemigos[0].cuerpo.sitio, m.cuerpo.sitio) > 5.0);
    }

    #[test]
    fn el_que_recibe_un_disparo_responde_aunque_otros_tengan_el_turno() {
        let mut m = mundo("");
        let config = Config::default();
        for (i, sitio) in [[5.5, 1.5], [3.5, 5.5], [7.5, 5.5]].into_iter().enumerate() {
            let mut e = Enemigo::new(Tipo::Octaedro, sitio, &config);
            e.color = i as u32;
            m.enemigos.push(e);
        }
        m.total_enemigos = 3;
        m.config.sin_dano = true;
        let tiran = |m: &mut Mundo, segundos: f32| {
            let mut quienes = Vec::new();
            for _ in 0..(segundos / DT) as usize {
                m.avanzar(DT, &Ordenes::default());
                quienes.extend(
                    m.disparos
                        .iter()
                        .filter(|d| d.dano.is_some())
                        .map(|d| d.color),
                );
            }
            quienes.sort();
            quienes.dedup();
            quienes
        };
        // El primero es el más lejano, y le toca esperar.
        assert_eq!(tiran(&mut m, 2.0), [1, 2]);
        acertar(&mut m);
        m.disparos.clear();
        let quienes = tiran(&mut m, 1.0);
        assert!(quienes.contains(&0) && quienes.len() <= 2, "{quienes:?}");
    }

    #[test]
    fn tambien_reaccionan_a_los_disparos_que_pasan_cerca() {
        // Dispara a un lado del enemigo, a cierta distancia.
        let tras = |mapa: &str, lado: f32| {
            let mut m = con_vista(mapa, Tipo::Octaedro, [5.5, 1.5], 0.5);
            let [x, y, z] = m.enemigos[0].cuerpo.centro();
            let mira = apunta(&m, [x + lado, y, z]);
            let ordenes = Ordenes {
                disparar: true,
                mira,
                ..Default::default()
            };
            m.avanzar(DT, &ordenes);
            pasar(&mut m, 0.4, Ordenes::default());
            assert_eq!(m.enemigos[0].cuerpo.solido.quedan(), 8);
            m.enemigos[0].atencion.senal().map(|s| s.0)
        };
        assert_eq!(tras("", 1.0), Some(Senal::Alerta));
        assert_eq!(tras("", 3.0), None);
        // Con un muro en medio no se entera.
        assert_eq!(tras("6.5,1-3", 1.0), None);
    }

    #[test]
    fn suenan_las_ayudas_y_los_estrellados_al_romperse() {
        for (premio, sonido) in [
            (Premio::Salud, Sonido::RecogeSalud),
            (Premio::Arma(Arma::Canon), Sonido::RecogeArma),
        ] {
            let mut m = mundo("");
            m.cuerpo.solido.perder([0.0, 1.0, 0.0]);
            let aqui = ayuda(&m, premio, m.cuerpo.sitio);
            m.ayudas.push(aqui);
            m.avanzar(DT, &Ordenes::default());
            assert!(m.ayudas.is_empty() && m.sucesos.iter().any(|s| s.sonido == sonido));
        }
        for (tipo, sonido) in [
            (Tipo::Estrellado, Sonido::Estrella),
            (Tipo::Dodecaedro, Sonido::EstallaEnemigo),
        ] {
            let mut m = con_enemigo("", tipo, [5.5, 1.5]);
            while m.enemigos[0].cuerpo.solido.quedan() > 0 {
                m.herir_enemigo(0, [0.0, 0.0, 1.0], [0.0; 3]);
            }
            let mira = apunta(&m, m.enemigos[0].cuerpo.centro());
            let ordenes = Ordenes {
                disparar: true,
                mira,
                ..Default::default()
            };
            m.avanzar(DT, &ordenes);
            pasar(&mut m, 0.4, Ordenes::default());
            assert!(m.enemigos.is_empty() && m.sucesos.iter().any(|s| s.sonido == sonido));
        }
    }

    #[test]
    fn cada_uno_va_a_su_velocidad() {
        for (tipo, parte) in TIPOS.into_iter().zip([0.45, 0.48, 0.48, 0.48, 0.51, 0.51]) {
            let mut m = con_enemigo("", tipo, [5.5, 0.5]);
            if tipo.embiste() {
                // Si lo ve, se lanza más deprisa: que vaya adonde lo vio.
                m.enemigos[0] = Enemigo::new(
                    tipo,
                    [5.5, 0.5],
                    &Config {
                        vision_enemigos: 1.0,
                        ..Config::default()
                    },
                );
                m.enemigos[0].ha_visto([5.5, 5.5]);
            }
            pasar(&mut m, 0.1, Ordenes::default());
            let antes = m.enemigos[0].cuerpo.sitio;
            pasar(&mut m, 0.3, Ordenes::default());
            let rapidez = separacion(antes, m.enemigos[0].cuerpo.sitio) / 0.3;
            assert!((rapidez - 4.0 * parte).abs() < 0.05, "{tipo:?} {rapidez}");
        }
    }

    #[test]
    fn el_hexaedro_no_sale_de_su_zona_y_el_octaedro_persigue_por_detras_de_los_muros() {
        let mut m = con_enemigo("", Tipo::Hexaedro, [3.5, 3.5]);
        m.cuerpo.sitio = [9.5, 9.5];
        for _ in 0..1200 {
            m.avanzar(DT, &Ordenes::default());
            assert!(separacion(m.enemigos[0].cuerpo.sitio, [3.5, 3.5]) < 6.2);
        }
        // Nunca se queda quieto: ni en su ronda, ni en un rincón, ni si ve a alguien o le disparan.
        for (mapa, jugador, dispara) in [
            ("", [10.5, 10.5], false),
            ("1-5,5 5,1-5 3,2-3", [9.5, 9.5], false),
            ("", [4.5, 3.5], false),
            ("5,1-11", [9.5, 3.5], true),
        ] {
            let mut m = con_enemigo(mapa, Tipo::Hexaedro, [1.5, 1.5]);
            m.config.sin_dano = true;
            m.cuerpo.sitio = jugador;
            let mut parado = 0;
            let mut lejos = 0f32;
            for i in 0..3600 {
                let antes = m.enemigos[0].cuerpo.sitio;
                if dispara && i % 300 == 0 {
                    m.enemigos[0].recibir([9.5, 0.4, 3.5], 20.0);
                }
                m.avanzar(DT, &Ordenes::default());
                let e = &m.enemigos[0];
                lejos = lejos.max(separacion(e.cuerpo.sitio, [1.5, 1.5]));
                parado = if separacion(antes, e.cuerpo.sitio) > 0.005 {
                    0
                } else {
                    parado + 1
                };
                // Si topa con alguien, se da la vuelta enseguida.
                assert!(parado < 24, "'{mapa}' {:?}", e.cuerpo.sitio);
            }
            assert!(lejos > 2.0, "'{mapa}' {lejos}");
        }

        // Lo ve por el hueco del muro; luego se esconde, y va a buscarlo donde lo vio.
        let mut m = con_enemigo("1-9,7", Tipo::Octaedro, [10.5, 1.5]);
        m.cuerpo.sitio = [10.5, 9.0];
        pasar(&mut m, 0.2, Ordenes::default());
        assert!(m.enemigos[0].ve);
        m.cuerpo.sitio = [3.5, 9.5];
        pasar(&mut m, 6.5, Ordenes::default());
        assert!(
            m.enemigos[0].ve,
            "lo encuentra: {:?}",
            m.enemigos[0].cuerpo.sitio
        );
        assert!(m.enemigos[0].cuerpo.sitio[1] > 6.0);
    }

    #[test]
    fn salen_cuatro_ayudas_por_nivel_y_nunca_mas_de_dos_a_la_vez() {
        let con_ayudas = || {
            let mut m = mundo("1-11,2");
            m.config.ayudas = 4;
            m.premios = repartir_premios(4, &mut m.azar);
            m.total_enemigos = 1;
            m.enemigos = vec![Enemigo::new(Tipo::Hexaedro, [0.5, 0.5], &m.config)];
            m
        };
        let mut m = con_ayudas();
        // Sin recogerlas, se quedan en dos.
        for _ in 0..200 {
            m.sacar_ayudas(1.0);
            assert!(m.ayudas.len() <= 2);
        }
        assert_eq!((m.ayudas.len(), m.premios.len()), (2, 2));
        // Recogiéndolas salen las cuatro, distintas, y ninguna más.
        let mut m = con_ayudas();
        let mut vistas = Vec::new();
        for _ in 0..600 {
            m.sacar_ayudas(1.0);
            vistas.extend(m.ayudas.drain(..).map(|a| {
                assert!(m.tablero.cabe_en(a.sitio));
                a.premio
            }));
        }
        assert_eq!(vistas.len(), 4);
        assert!(PREMIOS.iter().all(|p| vistas.contains(p)));
    }

    fn ayuda(m: &Mundo, premio: Premio, sitio: [f32; 2]) -> Ayuda {
        let color = premio.color(&m.config);
        Ayuda {
            sitio,
            premio,
            color,
            abierta: false,
        }
    }

    #[test]
    fn la_diana_se_rompe_de_un_disparo_y_al_pasar_da_su_premio() {
        let mut m = mundo("");
        m.ayudas = vec![ayuda(&m, Premio::Arma(Arma::Canon), [5.5, 2.5])];
        let mira = apunta(&m, [5.5, ALTURA_DIANA, 2.5]);
        m.avanzar(
            DT,
            &Ordenes {
                disparar: true,
                mira,
                ..Default::default()
            },
        );
        pasar(&mut m, 0.5, Ordenes::default());
        assert!(m.ayudas[0].abierta && !m.arsenal.tiene(Arma::Canon));
        let rueda = Ordenes {
            mover: [0.0, 1.0],
            ..Default::default()
        };
        pasar(&mut m, 1.0, rueda);
        assert!(m.ayudas.is_empty() && m.arsenal.quedan(Arma::Canon) == 10);
        // La salud devuelve cinco caras; entero, se queda en el sitio.
        m.ayudas = vec![ayuda(&m, Premio::Salud, m.cuerpo.sitio)];
        pasar(&mut m, 0.1, Ordenes::default());
        assert_eq!(m.ayudas.len(), 1);
        for _ in 0..7 {
            m.cuerpo.solido.perder([0.0, 1.0, 0.0]);
        }
        pasar(&mut m, 0.1, Ordenes::default());
        assert!(m.ayudas.is_empty());
        assert_eq!(m.cuerpo.solido.quedan(), m.cuerpo.solido.total() - 2);
    }

    #[test]
    fn cada_arma_tiene_su_municion_y_no_gasta_energia() {
        // Contra el muro de al lado, para que no se acumulen.
        for (arma, segundos, tiros) in [
            (Arma::Rapida, 2.0, 20),
            (Arma::Tridente, 2.0, 6),
            (Arma::Canon, 2.0, 2),
        ] {
            let mut m = mundo("");
            m.arsenal.recoger(arma, arma.municion(&m.config));
            let antes = m.arsenal.quedan(arma);
            let mira = apunta(&m, [5.5, 40.0, 5.4]);
            m.avanzar(
                DT,
                &Ordenes {
                    arma: Some(arma),
                    mira,
                    ..Default::default()
                },
            );
            assert_eq!(m.arsenal.actual, arma);
            pasar(
                &mut m,
                segundos,
                Ordenes {
                    disparar: true,
                    mira,
                    ..Default::default()
                },
            );
            let gastados = antes - m.arsenal.quedan(arma);
            assert!(gastados.abs_diff(tiros) <= 1, "{arma:?} {gastados}");
            let cada = if arma == Arma::Tridente { 3 } else { 1 };
            assert_eq!(m.disparos.len(), gastados * cada, "{arma:?}");
            assert_eq!(m.brillo(), 1.0);
        }
        // Al acabarse sigue la normal, que sí la gasta.
        let mut m = mundo("");
        m.arsenal.recoger(Arma::Rapida, 3);
        let mira = apunta(&m, [5.5, 40.0, 5.4]);
        let tira = Ordenes {
            arma: Some(Arma::Rapida),
            disparar: true,
            mira,
            ..Default::default()
        };
        pasar(&mut m, 1.0, tira);
        assert!(m.arsenal.actual == Arma::Normal && m.brillo() < 1.0);
    }

    #[test]
    fn el_tridente_va_en_triangulo_y_no_se_abre() {
        // De frente, y también hacia arriba.
        for blanco in [[5.5, 0.3, 0.5], [5.5, 6.0, 0.5]] {
            let mut m = mundo("");
            m.arsenal.recoger(Arma::Tridente, 1);
            let mira = apunta(&m, blanco);
            let tira = Ordenes {
                arma: Some(Arma::Tridente),
                disparar: true,
                mira,
                ..Default::default()
            };
            m.avanzar(DT, &tira);
            let mut vistos = 0;
            for _ in 0..2 {
                pasar(&mut m, 0.11, Ordenes::default());
                let sitios: Vec<_> = m.disparos.iter().map(|d| d.sitio).collect();
                assert_eq!(sitios.len(), 3);
                if m.disparos[0].recorrido < m.disparos[0].entrada {
                    continue;
                }
                // Los tres a la misma distancia unos de otros, y la mira en medio.
                let lado = 0.2 * 3f32.sqrt();
                for (a, b) in [(0, 1), (1, 2), (2, 0)] {
                    let hay = largo(resta(sitios[a], sitios[b]));
                    assert!((hay - lado).abs() < 0.01, "{blanco:?} {hay}");
                }
                let medio = por(sitios.iter().fold([0.0; 3], |s, p| suma(s, *p)), 1.0 / 3.0);
                let hasta = resta(medio, mira.ojo);
                let fuera = largo(resta(hasta, por(mira.rayo, escalar(hasta, mira.rayo))));
                assert!(fuera < 0.01, "{blanco:?} {fuera}");
                // Uno arriba y dos abajo.
                assert!(sitios[0][1] > sitios[1][1] + 0.1);
                assert!((sitios[1][1] - sitios[2][1]).abs() < 0.01);
                vistos += 1;
            }
            assert!(vistos > 0, "{blanco:?}");
        }
    }

    #[test]
    fn el_tridente_acierta_con_los_tres_de_cerca_y_de_lejos() {
        for z in [3.5, 0.5] {
            let mut m = con_enemigo("", Tipo::Dodecaedro, [5.5, z]);
            m.arsenal.recoger(Arma::Tridente, 1);
            let mira = apunta(&m, m.enemigos[0].cuerpo.centro());
            let tira = Ordenes {
                arma: Some(Arma::Tridente),
                disparar: true,
                mira,
                ..Default::default()
            };
            m.avanzar(DT, &tira);
            while !m.disparos.is_empty() {
                m.avanzar(DT / 4.0, &Ordenes::default());
            }
            assert_eq!(m.enemigos[0].cuerpo.solido.quedan(), 12 - 3 * m.dano, "{z}");
        }
    }

    #[test]
    fn el_canon_vale_por_diez() {
        // El dodecaedro cae con siete normales: diez de golpe lo eliminan.
        for (arma, queda) in [(Arma::Normal, 1), (Arma::Canon, 0)] {
            let mut m = con_enemigo("", Tipo::Dodecaedro, [5.5, 2.5]);
            m.arsenal.recoger(Arma::Canon, 1);
            let mira = apunta(&m, m.enemigos[0].cuerpo.centro());
            m.avanzar(
                DT,
                &Ordenes {
                    arma: Some(arma),
                    disparar: true,
                    mira,
                    ..Default::default()
                },
            );
            pasar(&mut m, 0.4, Ordenes::default());
            assert_eq!(m.enemigos.len(), queda, "{arma:?}");
        }
    }

    #[test]
    fn al_jefe_se_le_gana_a_disparos_y_los_suyos_quitan_cinco_caras() {
        let mut m = mundo("");
        m.config.jefe = true;
        // Despacio, para que no esquive ningún disparo por azar.
        m.config.velocidad_jefe = 0.5;
        let mut jefe = Jefe::new(&m.config, &m.tablero, &mut m.azar);
        (jefe.centro[0], jefe.centro[2]) = (5.5, 1.5);
        jefe.foco = unitario(resta(m.centro(), jefe.centro));
        m.jefe = Some(jefe);
        assert_eq!(m.fin(), None);
        // A los 0.9 segundos dispara, y el siguiente llega dos después.
        pasar(&mut m, 2.0, Ordenes::default());
        assert_eq!(m.cuerpo.solido.quedan(), 15);
        pasar(&mut m, 2.0, Ordenes::default());
        assert_eq!(m.cuerpo.solido.quedan(), 10);
        // En la zona segura no lo encuentra.
        m.tablero.radio_seguro = 1.0;
        pasar(&mut m, 5.0, Ordenes::default());
        assert!(m.cuerpo.solido.quedan() >= 10 && !m.jefe.as_ref().unwrap().ve);
        // El cañón le quita diez de vida, y nueve más lo dejan casi vencido.
        m.tablero.radio_seguro = 0.0;
        m.arsenal.recoger(Arma::Canon, 20);
        let mut tiros = 0;
        while let Some(jefe) = &m.jefe {
            assert_eq!(jefe.vida, 100 - 10 * tiros);
            while m.cuerpo.solido.recuperar().is_some() {}
            let mira = apunta(&m, jefe.centro);
            (m.espera, m.arsenal.actual) = (0.0, Arma::Canon);
            m.avanzar(
                DT,
                &Ordenes {
                    disparar: true,
                    mira,
                    ..Default::default()
                },
            );
            // Lo que tarda en llegar.
            let antes = m.jefe.as_ref().map(|j| j.vida);
            for _ in 0..90 {
                m.avanzar(DT, &Ordenes::default());
                if m.jefe.as_ref().map(|j| j.vida) != antes {
                    break;
                }
            }
            tiros += 1;
            assert!(tiros <= 10);
        }
        assert_eq!(tiros, 10);
        pasar(&mut m, 4.0, Ordenes::default());
        assert_eq!(m.fin(), Some(Final::Victoria));
    }

    #[test]
    fn los_trucos_quitan_el_dano_y_el_gasto_y_dan_las_armas() {
        let mut m = mundo("");
        // Sin truco pierde caras; con él, ni una.
        m.herir(3, [0.0, 1.0, 0.0]);
        assert_eq!(m.cuerpo.solido.quedan(), 17);
        m.config.sin_dano = true;
        for _ in 0..50 {
            m.herir(5, [0.0, 1.0, 0.0]);
        }
        assert!(m.cuerpo.solido.quedan() == 17 && m.vidas == 3);

        let config = Config {
            todas_las_armas: true,
            ..m.config.clone()
        };
        let mut m = Mundo::new(&config, Tablero::new(&config, Some("")).unwrap());
        assert_eq!(ARMAS.map(|a| m.arsenal.quedan(a)), [0, 100, 50, 10]);
        let mira = apunta(&m, [5.5, 40.0, 5.4]);
        let tira = |arma| Ordenes {
            arma: Some(arma),
            disparar: true,
            mira,
            ..Default::default()
        };
        // Con todas las armas, la munición se gasta igual.
        pasar(&mut m, 1.5, tira(Arma::Canon));
        assert_eq!(m.arsenal.quedan(Arma::Canon), 8);
        m.config.sin_gasto = true;
        for arma in ARMAS {
            let antes = m.arsenal.clone();
            m.disparos.clear();
            pasar(&mut m, 3.0, tira(arma));
            assert_eq!(m.arsenal.quedan(arma), antes.quedan(arma));
            assert!(m.disparos.len() >= 3 && m.brillo() == 1.0, "{arma:?}");
        }
    }

    #[test]
    fn suenan_los_disparos_los_impactos_y_las_explosiones() {
        let oido = |m: &mut Mundo| {
            let sonidos = m.sucesos.drain(..).map(|s| s.sonido);
            sonidos.filter(|s| *s != Sonido::Alarma).collect::<Vec<_>>()
        };
        // Cada arma, su disparo; el tridente, uno solo aunque salgan tres.
        for (arma, tiro) in [
            (Arma::Normal, Sonido::TiroNormal),
            (Arma::Rapida, Sonido::TiroRapido),
            (Arma::Tridente, Sonido::TiroTridente),
            (Arma::Canon, Sonido::TiroCanon),
        ] {
            let mut m = con_enemigo("", Tipo::Dodecaedro, [5.5, 2.5]);
            m.arsenal.recoger(arma, 1);
            let mira = apunta(&m, m.enemigos[0].cuerpo.centro());
            m.avanzar(
                DT,
                &Ordenes {
                    arma: Some(arma),
                    disparar: true,
                    mira,
                    ..Default::default()
                },
            );
            assert_eq!(oido(&mut m), [tiro]);
            m.arsenal.actual = Arma::Normal;
            for _ in 0..30 {
                m.avanzar(DT, &Ordenes::default());
                m.sucesos.retain(|s| s.sonido != Sonido::Alarma);
                if !m.sucesos.is_empty() {
                    break;
                }
            }
            // El cañón lo elimina: suena la explosión, y no diez golpes.
            let da = if arma == Arma::Canon {
                Sonido::EstallaEnemigo
            } else {
                Sonido::HiereEnemigo
            };
            assert_eq!(oido(&mut m), [da], "{arma:?}");
        }
        // Un disparo contra un muro.
        let mut m = mundo("1-11,3");
        let mira = apunta(&m, [5.5, 0.5, 2.5]);
        m.avanzar(
            DT,
            &Ordenes {
                disparar: true,
                mira,
                ..Default::default()
            },
        );
        pasar(&mut m, 0.5, Ordenes::default());
        assert_eq!(oido(&mut m), [Sonido::TiroNormal, Sonido::Choque]);
        // Los golpes propios, y el que elimina.
        m.herir(20, [0.0, 1.0, 0.0]);
        m.herir(1, [0.0, 1.0, 0.0]);
        assert_eq!(oido(&mut m), [Sonido::HierePropio, Sonido::EstallaPropio]);
        // Los de un enemigo.
        let mut m = con_enemigo("", Tipo::Hexaedro, [5.5, 2.5]);
        pasar(&mut m, 1.5, Ordenes::default());
        let mut suenan = oido(&mut m);
        suenan.retain(|s| *s != Sonido::LevitaHexaedro);
        assert_eq!(suenan, [Sonido::TiroEnemigo, Sonido::HierePropio]);
    }

    #[test]
    fn al_descubrir_al_jugador_salta_y_da_la_alarma_una_sola_vez() {
        let alarmas = |m: &mut Mundo| {
            let suenan = m.sucesos.drain(..).filter(|s| s.sonido == Sonido::Alarma);
            suenan.count()
        };
        for tipo in TIPOS {
            let mut m = con_enemigo("", tipo, [5.5, 1.5]);
            m.config.sin_dano = true;
            let mut alto = 0f32;
            for _ in 0..60 {
                m.avanzar(DT, &Ordenes::default());
                alto = alto.max(m.enemigos[0].cuerpo.pies);
            }
            assert!((0.2..0.35).contains(&alto), "{tipo:?} {alto}");
            assert_eq!(m.enemigos[0].cuerpo.pies, 0.0);
            let senal = |m: &Mundo| m.enemigos[0].atencion.senal().map(|s| s.0);
            assert_eq!(senal(&m), Some(Senal::Descubre));
            assert_eq!(alarmas(&mut m), 1);
            // Mientras lo ve, y si lo pierde un instante, no vuelve a hacerlo.
            pasar(&mut m, 2.0, Ordenes::default());
            m.enemigos[0].ve = false;
            pasar(&mut m, 1.0, Ordenes::default());
            assert_eq!(alarmas(&mut m), 0, "{tipo:?}");
            assert_eq!(senal(&m), Some(Senal::Ataca));
            // En la zona segura lo pierde: lo busca cinco segundos.
            m.tablero.radio_seguro = 1.0;
            pasar(&mut m, 1.0, Ordenes::default());
            assert_eq!(senal(&m), Some(Senal::Busca));
            pasar(&mut m, 3.9, Ordenes::default());
            assert_eq!(senal(&m), Some(Senal::Busca));
            pasar(&mut m, 0.3, Ordenes::default());
            assert_eq!(senal(&m), None);
            assert_eq!(alarmas(&mut m), 0);
            m.tablero.radio_seguro = 0.0;
            m.enemigos = vec![Enemigo::new(tipo, [5.5, 1.5], &m.config)];
            pasar(&mut m, 0.5, Ordenes::default());
            assert_eq!(alarmas(&mut m), 1);
            // Si se olvida de él y lo encuentra otra vez, sí.
            m.enemigos[0].olvidar();
            pasar(&mut m, 0.5, Ordenes::default());
            assert_eq!(alarmas(&mut m), 1, "{tipo:?}");
        }
        // Sin verlo, nada.
        let mut m = con_enemigo("1-11,3", Tipo::Hexaedro, [5.5, 1.5]);
        pasar(&mut m, 2.0, Ordenes::default());
        assert!(alarmas(&mut m) == 0 && m.enemigos[0].atencion.senal().is_none());
        // El jefe también avisa.
        let mut m = mundo("");
        m.config.jefe = true;
        let mut jefe = Jefe::new(&m.config, &m.tablero, &mut m.azar);
        (jefe.centro[0], jefe.centro[2]) = (5.5, 1.5);
        jefe.foco = unitario(resta(m.centro(), jefe.centro));
        m.jefe = Some(jefe);
        pasar(&mut m, 3.0, Ordenes::default());
        assert_eq!(alarmas(&mut m), 1);
    }

    #[test]
    fn suena_un_pasito_al_cambiar_de_cara_y_al_caer() {
        let pasos = |m: &mut Mundo| {
            let suenan = m.sucesos.drain(..).filter(|s| s.sonido == Sonido::Paso);
            suenan.count()
        };
        let mut m = mundo("");
        // Quieto no suena.
        pasar(&mut m, 2.0, Ordenes::default());
        assert_eq!(pasos(&mut m), 0);
        for frente in [0.0, 0.4, FRAC_PI_4, FRAC_PI_2] {
            let mut m = mundo("");
            pasar(&mut m, 0.2, Ordenes::default());
            let rueda = Ordenes {
                mover: [0.0, 1.0],
                frente,
                ..Default::default()
            };
            pasar(&mut m, 1.0, rueda);
            let dados = pasos(&mut m);
            assert!((6..=11).contains(&dados), "{frente} {dados}");
            // Al parar, como mucho el de acabar de caer sobre una cara.
            pasar(&mut m, 1.0, Ordenes::default());
            assert!(pasos(&mut m) <= 1);
        }
        // En el aire, ninguno; al caer, uno.
        m.avanzar(
            DT,
            &Ordenes {
                saltar: true,
                ..Default::default()
            },
        );
        pasar(&mut m, 0.4, Ordenes::default());
        assert_eq!(pasos(&mut m), 0);
        pasar(&mut m, 0.4, Ordenes::default());
        assert_eq!(pasos(&mut m), 1);
    }

    /// Un bloque a la derecha con una rampa que sube hacia él.
    const CUESTA: &str = "b8-11,1-11 >2-7,3-4";

    #[test]
    fn el_jugador_sube_y_baja_la_rampa_y_se_cae_del_bloque() {
        let mut m = mundo(CUESTA);
        m.cuerpo.sitio = [1.0, 3.0];
        let anda = |x: f32| Ordenes {
            mover: [x, 0.0],
            ..Default::default()
        };
        pasar(&mut m, 1.0, anda(1.0));
        assert!(m.cuerpo.pies > 1.0 && m.cuerpo.pies < 3.0);
        // Quieto en la cuesta no se escurre, y desde ella se puede saltar.
        let antes = (m.cuerpo.sitio, m.cuerpo.pies);
        pasar(&mut m, 0.5, Ordenes::default());
        assert_eq!((m.cuerpo.sitio, m.cuerpo.pies), antes);
        m.avanzar(
            DT,
            &Ordenes {
                saltar: true,
                ..Default::default()
            },
        );
        pasar(&mut m, 0.2, Ordenes::default());
        assert!(m.cuerpo.pies > antes.1 + 0.4);
        pasar(&mut m, 1.0, anda(1.0));
        assert!((m.cuerpo.pies - 3.2).abs() < 1e-4 && m.cuerpo.sitio[0] > 8.0);
        // Baja por donde subió, pegado al suelo.
        pasar(&mut m, 0.8, anda(-1.0));
        let suelo = m.tablero.tope(m.cuerpo.sitio, CUERPO);
        assert!(m.cuerpo.pies == suelo && suelo > 0.5 && suelo < 3.0);
        // Desde arriba, se cae.
        (m.cuerpo.sitio, m.cuerpo.pies) = ([8.5, 9.0], 3.2);
        pasar(&mut m, 2.0, anda(-1.0));
        assert_eq!(m.cuerpo.pies, 0.0);
        assert!(m.cuerpo.sitio[0] < 7.0);
    }

    #[test]
    fn el_jugador_trepa_por_las_paredes_y_se_cae_si_no_avanza() {
        let anda = |x: f32, z: f32| Ordenes {
            mover: [x, z],
            ..Default::default()
        };
        // Un muro y un bloque.
        for (mapa, alto) in [("7,1-11", 2.4), ("b7-11,1-11", 3.2)] {
            let mut m = mundo(mapa);
            m.cuerpo.sitio = [5.0, 9.0];
            pasar(&mut m, 0.6, anda(1.0, 0.0));
            let (sitio, pies) = (m.cuerpo.sitio, m.cuerpo.pies);
            assert!(
                pies > 0.2 && pies < alto && sitio[0] < 5.72,
                "{pies} {sitio:?}"
            );
            // Sin avanzar no se queda pegado, ni al ir de lado.
            pasar(&mut m, 1.0, Ordenes::default());
            assert_eq!(m.cuerpo.pies, 0.0);
            pasar(&mut m, 0.4, anda(0.3, 1.0));
            assert_eq!(m.cuerpo.pies, 0.0);
            // Saltando no se trepa más deprisa.
            m.cuerpo.sitio = [5.69, 6.0];
            let salta = Ordenes {
                saltar: true,
                ..anda(1.0, 0.0)
            };
            for _ in 0..(0.5 / DT) as usize {
                m.avanzar(DT, &salta);
            }
            assert!(m.cuerpo.pies < 1.6, "{}", m.cuerpo.pies);
            // Hasta arriba.
            let mut arriba = false;
            for _ in 0..(4.0 / DT) as usize {
                m.avanzar(DT, &anda(1.0, 0.0));
                arriba |= m.cuerpo.pies == alto && m.cuerpo.sitio[0] > 6.0;
            }
            assert!(arriba, "{mapa} {:?} {}", m.cuerpo.sitio, m.cuerpo.pies);
        }
        // Del tablero no se sale.
        let mut m = mundo("");
        m.cuerpo.sitio = [10.0, 9.0];
        pasar(&mut m, 2.0, anda(1.0, 0.0));
        assert_eq!(m.cuerpo.pies, 0.0);
    }

    #[test]
    fn los_que_ruedan_trepan_y_los_que_flotan_no() {
        for tipo in TIPOS {
            // Un muro de lado a lado, y el jugador detrás.
            let mut m = con_enemigo("1-11,5", tipo, [5.5, 2.5]);
            m.config.sin_dano = true;
            let (mut pasa, mut alto) = (false, 0f32);
            for _ in 0..(20.0 / DT) as usize {
                (m.cuerpo.sitio, m.cuerpo.pies) = ([5.5, 9.5], 0.0);
                m.enemigos[0].ha_visto([5.5, 9.5]);
                m.avanzar(DT, &Ordenes::default());
                pasa |= m.enemigos[0].cuerpo.sitio[1] > 4.0;
                alto = alto.max(m.enemigos[0].cuerpo.pies);
            }
            assert_eq!(
                pasa && alto > 2.3,
                m.enemigos[0].cuerpo.trepa(),
                "{tipo:?} {alto}"
            );
        }
    }

    #[test]
    fn los_enemigos_suben_por_la_rampa_y_alcanzan_al_que_esta_arriba() {
        for tipo in [Tipo::Tetraedro, Tipo::Octaedro, Tipo::GranEstrellado] {
            let mut m = con_enemigo(CUESTA, tipo, [1.0, 3.0]);
            (m.cuerpo.sitio, m.cuerpo.pies) = ([10.5, 3.0], 3.2);
            // Lo ha visto subir.
            m.enemigos[0].ha_visto([10.5, 3.0]);
            let mut lejos = f32::INFINITY;
            for _ in 0..(8.0 / DT) as usize {
                m.avanzar(DT, &Ordenes::default());
                (m.cuerpo.sitio, m.cuerpo.pies) = ([10.5, 3.0], 3.2);
                m.cuerpo.solido.recuperar();
                m.cuerpo.solido.recuperar();
                m.cuerpo.solido.recuperar();
                lejos = lejos.min(separacion(m.enemigos[0].cuerpo.sitio, [10.5, 3.0]));
            }
            assert!(
                m.enemigos[0].cuerpo.pies == 3.2 && lejos < 2.8,
                "{tipo:?} {lejos}"
            );
        }
    }

    #[test]
    fn todos_pasan_por_encima_de_los_obstaculos_a_su_velocidad() {
        // Una fila de obstáculos de lado a lado: para llegar hay que subirse a ella.
        let mapa = (1..=11).map(|c| format!("o{c},5 ")).collect::<String>();
        // El ortoedro no salta.
        for tipo in TIPOS.into_iter().filter(|t| !t.es_largo()) {
            let mut m = mundo(&mapa);
            m.cuerpo.sitio = [5.5, 8.5];
            // El hexaedro solo cruza si su zona llega al otro lado.
            let config = Config {
                zona_hexaedros: 20.0,
                ..Config::default()
            };
            m.enemigos = vec![Enemigo::new(tipo, [5.5, 2.5], &config)];
            let mut lejos: f32 = 0.0;
            for _ in 0..(6.0 / DT) as usize {
                m.avanzar(DT, &Ordenes::default());
                m.cuerpo.solido.recuperar();
                m.cuerpo.sitio = [5.5, 8.5];
                lejos = lejos.max(m.enemigos[0].cuerpo.sitio[1]);
            }
            assert!(lejos > 5.4, "{tipo:?} {lejos}");
        }
    }

    #[test]
    fn el_estrellado_caza_sin_ver_y_salta_los_obstaculos() {
        let mapa = "2-11,4 o1,4.3";
        let mut m = con_enemigo(mapa, Tipo::GranEstrellado, [9.5, 1.5]);
        m.cuerpo.sitio = [9.5, 9.5];
        pasar(&mut m, 8.0, Ordenes::default());
        // Se ha subido al muro, y desde ahí ya lo ve.
        assert!(
            m.enemigos[0].cuerpo.sitio[1] > 3.0,
            "{:?}",
            m.enemigos[0].cuerpo.sitio
        );
        // Un octaedro que no lo ha visto no sabe dónde está.
        let m = con_enemigo(mapa, Tipo::Octaedro, [9.5, 1.5]);
        assert!(!m.enemigos[0].ve);
    }

    #[test]
    fn el_tetraedro_frena_la_mitad_con_un_disparo_y_del_todo_con_dos() {
        let anda = Ordenes {
            mover: [1.0, 0.0],
            ..Default::default()
        };
        // Lo que anda en un cuarto de segundo, desde el mismo sitio.
        let anda_un_rato = |m: &mut Mundo| {
            let antes = m.cuerpo.sitio;
            pasar(m, 0.25, anda);
            let anda = m.cuerpo.sitio[0] - antes[0];
            m.cuerpo.sitio = antes;
            anda
        };
        let mut m = con_enemigo("", Tipo::Tetraedro, [5.5, 2.0]);
        let normal = anda_un_rato(&mut m);
        while m.frenado().is_none() {
            m.avanzar(DT, &Ordenes::default());
            assert!(m.reloj < 3.0);
        }
        assert!(m.sucesos.iter().any(|s| s.sonido == Sonido::Frena));
        assert!((m.frenado().unwrap().1 - 3.5).abs() < 1e-3);
        m.enemigos[0].cuerpo.sitio = [0.5, 0.5];
        m.enemigos.clear();
        assert!((anda_un_rato(&mut m) / normal - 0.5).abs() < 0.01);
        pasar(&mut m, 3.2, Ordenes::default());
        assert!(m.frenado().is_some());
        pasar(&mut m, 0.1, Ordenes::default());
        assert!(m.frenado().is_none());
        assert!((anda_un_rato(&mut m) / normal - 1.0).abs() < 0.01);
        assert_eq!(m.cuerpo.solido.quedan(), 20);
        // Con otro antes de que se pase no se puede mover. Más de dos no suman.
        m.total_enemigos = 0;
        m.frenar(0);
        pasar(&mut m, 2.0, Ordenes::default());
        m.frenar(0);
        m.frenar(0);
        assert_eq!((m.frenado().unwrap().1, m.lentitud()), (7.0, 1.0));
        assert_eq!(anda_un_rato(&mut m), 0.0);
        // Se le pasan de uno en uno.
        pasar(&mut m, 3.0, anda);
        assert_eq!(m.lentitud(), 1.0);
        pasar(&mut m, 0.4, Ordenes::default());
        assert!((anda_un_rato(&mut m) / normal - 0.5).abs() < 0.01);
        // Y hasta que se libera del todo, otro no lo vuelve a frenar.
        let queda = m.frenado().unwrap().1;
        m.frenar(0);
        assert_eq!(m.frenado().unwrap().1, queda);
        pasar(&mut m, 3.3, Ordenes::default());
        assert!(m.frenado().is_none() && m.lentitud() == 0.0);
        m.frenar(0);
        // Al eliminarlo se le pasa.
        m.enemigos = vec![Enemigo::new(Tipo::Hexaedro, [0.5, 0.5], &m.config)];
        (0..21).for_each(|_| m.herir(1, [1.0, 0.0, 0.0]));
        assert!(!m.vivo() && m.frenado().is_none());
    }

    #[test]
    fn los_tetraedros_no_disparan_al_que_han_paralizado_hasta_que_se_libera() {
        for cuantos in [1, 2] {
            let mut m = con_enemigo("", Tipo::Tetraedro, [5.5, 2.0]);
            if cuantos == 2 {
                let otro = Enemigo::new(Tipo::Tetraedro, [2.0, 5.5], &m.config);
                m.enemigos.push(otro);
            }
            let mut visto = vec![0.0];
            let (mut parado, mut libre) = (false, None);
            // Hasta que lo paran dos veces.
            while visto.iter().filter(|v| **v == 1.0).count() < 2 {
                let tiros = |m: &Mundo| {
                    let suyos = m.sucesos.iter().filter(|s| s.sonido == Sonido::TiroEnemigo);
                    suyos.count()
                };
                m.sucesos.clear();
                let antes_parado = m.paralizado;
                m.avanzar(DT, &Ordenes::default());
                assert!(m.reloj < 40.0, "{visto:?}");
                if visto.last() != Some(&m.lentitud()) {
                    visto.push(m.lentitud());
                }
                if m.lentitud() == 1.0 {
                    parado = true;
                } else if parado && m.frenado().is_none() {
                    (parado, libre) = (false, Some(m.reloj));
                }
                if tiros(&m) > 0 {
                    assert!(!antes_parado, "dispara estando parado");
                    // Le da tiempo a escapar.
                    if let Some(libre) = libre.take() {
                        assert!(m.reloj - libre > 2.8, "{}", m.reloj - libre);
                    }
                }
            }
            // Se le pasa del todo antes de que lo vuelvan a parar.
            // Y aunque sean dos, primero uno y luego otro.
            assert!(visto.ends_with(&[1.0, 0.5, 0.0, 0.5, 1.0]), "{visto:?}");
        }
    }

    #[test]
    fn el_tetraedro_huye_si_le_disparan_y_se_esconde_hasta_que_se_le_pasa() {
        // Ve al jugador, y tiene un muro cerca para esconderse.
        let mut m = con_enemigo("2-4,3", Tipo::Tetraedro, [5.5, 1.5]);
        m.config.sin_dano = true;
        pasar(&mut m, 0.2, Ordenes::default());
        assert!(m.enemigos[0].ve);
        acertar(&mut m);
        let senal = |m: &Mundo| m.enemigos[0].atencion.senal().map(|s| s.0);
        // Huye sin responder, más deprisa que cuando persigue.
        let antes = m.enemigos[0].cuerpo.sitio;
        pasar(&mut m, 0.3, Ordenes::default());
        let rapidez = separacion(antes, m.enemigos[0].cuerpo.sitio) / 0.3;
        assert!(rapidez > 2.5 && rapidez < 3.1, "{rapidez}");
        assert_eq!(senal(&m), Some(Senal::Alerta));
        pasar(&mut m, 5.0, Ordenes::default());
        let sitio = m.enemigos[0].cuerpo.sitio;
        assert!(!m.enemigos[0].ve && !m.sucesos.iter().any(|s| s.sonido == Sonido::TiroEnemigo));
        // De ahí no sale hasta que se le pasa.
        pasar(&mut m, 14.0, Ordenes::default());
        assert_eq!(m.enemigos[0].cuerpo.sitio, sitio);
        pasar(&mut m, 5.0, Ordenes::default());
        assert_ne!(m.enemigos[0].cuerpo.sitio, sitio);
    }

    #[test]
    fn el_tetraedro_hostigado_dispara_una_vez_y_sigue_huyendo() {
        // Sin escondite: solo puede alejarse.
        let mut m = con_enemigo("", Tipo::Tetraedro, [5.5, 2.5]);
        m.config.sin_dano = true;
        let tiros = |m: &Mundo| {
            let suyos = m.sucesos.iter().filter(|s| s.sonido == Sonido::TiroEnemigo);
            suyos.count()
        };
        pasar(&mut m, 0.2, Ordenes::default());
        acertar(&mut m);
        pasar(&mut m, 4.0, Ordenes::default());
        assert!(m.enemigos[0].ve);
        assert_eq!(tiros(&m), 0);
        let lejos = separacion(m.enemigos[0].cuerpo.sitio, m.cuerpo.sitio);
        assert!(lejos > 4.0, "{lejos}");
        // Le vuelve a dar mientras huye.
        let origen = m.centro();
        m.enemigos[0].recibir(origen, 20.0);
        pasar(&mut m, 1.5, Ordenes::default());
        assert_eq!(tiros(&m), 1);
        assert!(m.frenado().is_some());
        pasar(&mut m, 5.0, Ordenes::default());
        assert_eq!(tiros(&m), 1);
        assert!(separacion(m.enemigos[0].cuerpo.sitio, m.cuerpo.sitio) > 4.0);
    }

    #[test]
    fn el_jefe_zumba_sin_parar_hasta_que_lo_eliminan() {
        let mut m = mundo("");
        let config = Config {
            jefe: true,
            ..m.config.clone()
        };
        m.jefe = Some(Jefe::new(&config, &m.tablero, &mut m.azar));
        m.config.sin_dano = true;
        let zumbidos = |m: &mut Mundo| {
            m.sucesos.clear();
            pasar(m, 6.0, Ordenes::default());
            let suyo = |s: &&Suceso| s.sonido == Sonido::LevitaJefe;
            m.sucesos.iter().filter(suyo).count()
        };
        let suenan = zumbidos(&mut m);
        assert!((9..=11).contains(&suenan), "{suenan}");
        m.jefe = None;
        assert_eq!(zumbidos(&mut m), 0);
    }

    #[test]
    fn los_enemigos_dejan_en_el_suelo_una_estela_de_su_color() {
        let mut m = con_enemigo("", Tipo::Octaedro, [5.5, 0.8]);
        let color = m.enemigos[0].color.to_be_bytes();
        pasar(&mut m, 0.5, Ordenes::default());
        // La luz que hay en un sitio, de 0 a 255.
        let hay = |m: &Mundo, sitio: [f32; 2]| {
            let v = m.huella_enemigos.ventana();
            let d = m.config.cuadritos as f32;
            let [x, z] = [0, 1].map(|i| ((sitio[i] * d) as usize).checked_sub(v.desde[i]));
            let (Some(x), Some(z)) = (x, z) else { return 0 };
            if x >= v.lados[0] || z >= v.lados[1] {
                return 0;
            }
            let punto = &v.datos[(z * v.lados[0] + x) * 4..][..4];
            assert!(punto[3] == 0 || punto[..3] == color[1..]);
            punto[3]
        };
        let sitio = m.enemigos[0].cuerpo.sitio;
        assert!(hay(&m, sitio) > 220);
        // Al irse se apaga poco a poco.
        m.enemigos.clear();
        let mut antes = hay(&m, sitio);
        for _ in 0..6 {
            pasar(&mut m, 0.25, Ordenes::default());
            assert!(hay(&m, sitio) < antes);
            antes = hay(&m, sitio);
        }
        assert!(antes > 0);
        pasar(&mut m, 0.5, Ordenes::default());
        assert_eq!(hay(&m, sitio), 0);
    }

    #[test]
    fn cada_enemigo_que_rueda_suena_a_su_manera_solo_si_esta_cerca() {
        let pasos = |m: &mut Mundo, segundos: f32| {
            m.sucesos.clear();
            pasar(m, segundos, Ordenes::default());
            let paso = |s: &&Suceso| {
                TIPOS
                    .iter()
                    .any(|t| t.paso().is_some_and(|p| p.0 == s.sonido))
            };
            m.sucesos.iter().filter(paso).copied().collect::<Vec<_>>()
        };
        for tipo in TIPOS {
            let mut m = con_enemigo("", tipo, [5.5, 0.8]);
            m.config.sin_dano = true;
            m.enemigos[0] = Enemigo::new(
                tipo,
                [5.5, 0.8],
                &Config {
                    zona_hexaedros: 20.0,
                    ..Config::default()
                },
            );
            let suenan = pasos(&mut m, 1.0);
            let Some((sonido, _)) = tipo.paso() else {
                assert!(suenan.is_empty());
                continue;
            };
            assert!((2..=8).contains(&suenan.len()), "{tipo:?} {}", suenan.len());
            assert!(suenan.iter().all(|s| s.sonido == sonido), "{tipo:?}");
            // Al llegar se para, y ya no suena, salvo el que embiste una y otra vez.
            pasar(&mut m, 4.0, Ordenes::default());
            let callado = pasos(&mut m, 2.0).is_empty();
            assert_eq!(callado, !tipo.embiste(), "{tipo:?}");
        }
        // De lejos no se oyen, y de muchos, solo tres.
        let mut m = mundo("");
        m.cuerpo.sitio = [0.5, 0.5];
        m.enemigos = vec![Enemigo::new(Tipo::Estrellado, [10.5, 10.5], &m.config)];
        assert!(pasos(&mut m, 0.5).is_empty());
        m.cuerpo.sitio = [5.5, 5.5];
        m.config.sin_dano = true;
        m.enemigos = [[0.5, 1.0], [10.0, 1.5], [1.0, 9.5], [9.5, 9.8], [5.5, 0.5]]
            .map(|sitio| Enemigo::new(Tipo::Estrellado, sitio, &m.config))
            .into();
        for _ in 0..60 {
            let ahora = pasos(&mut m, DT);
            assert!(ahora.len() <= PISAN);
        }
    }

    #[test]
    fn solo_disparan_dos_tetraedros_a_la_vez_sin_quitar_el_turno_a_los_demas() {
        let mut m = mundo("");
        m.config.sin_dano = true;
        let sitios = [[5.5, 2.5], [2.5, 5.5], [8.5, 5.5], [5.5, 9.0], [2.5, 2.5]];
        for (i, sitio) in sitios.into_iter().enumerate() {
            for (tipo, color, z) in [(Tipo::Tetraedro, 100, 0.0), (Tipo::Octaedro, 0, 0.8)] {
                let mut e = Enemigo::new(tipo, [sitio[0], sitio[1] + z], &m.config);
                e.color = color + i as u32;
                m.enemigos.push(e);
            }
        }
        m.total_enemigos = m.enemigos.len();
        let mut colores = std::collections::BTreeSet::new();
        for _ in 0..600 {
            m.avanzar(DT, &Ordenes::default());
            colores.extend(m.disparos.iter().map(|d| (d.color, d.frena)));
        }
        let frenan = colores.iter().filter(|c| c.1).count();
        assert_eq!((frenan, colores.len()), (2, 4), "{colores:?}");
        assert!(colores.iter().all(|c| c.1 == (c.0 >= 100)));
        assert!(m.frenado().is_none_or(|f| f.1 <= 7.0));
    }

    #[test]
    fn el_hexaedro_se_acerca_al_que_ve_en_su_zona_y_le_dispara() {
        for sitio in [[5.5, 0.5], [0.5, 5.5], [9.5, 9.5]] {
            let mut m = con_enemigo("", Tipo::Hexaedro, sitio);
            let mut cerca = f32::MAX;
            for _ in 0..180 {
                m.avanzar(DT, &Ordenes::default());
                cerca = cerca.min(separacion(m.enemigos[0].cuerpo.sitio, m.cuerpo.sitio));
            }
            assert!(cerca < 2.6, "{sitio:?} {cerca}");
            assert!(m.sucesos.iter().any(|s| s.sonido == Sonido::TiroEnemigo));
        }
    }

    #[test]
    fn el_hexaedro_flota_como_el_tetraedro_y_zumba_a_su_manera() {
        let mut m = con_enemigo("", Tipo::Hexaedro, [5.5, 2.5]);
        m.config.sin_dano = true;
        let mut altos = (f32::MAX, f32::MIN);
        for _ in 0..600 {
            m.avanzar(DT, &Ordenes::default());
            let e = &m.enemigos[0];
            assert!((e.cuerpo.solido.altura() - 0.44).abs() < 1e-3);
            if !e.cuerpo.en_el_aire() {
                let alto = e.cuerpo.altura() - 0.44;
                altos = (altos.0.min(alto), altos.1.max(alto));
            }
        }
        assert!(altos.0 > 0.05 && altos.1 < 0.2 && altos.1 - altos.0 > 0.08);
        let cuantos = |sonido| m.sucesos.iter().filter(|s| s.sonido == sonido).count();
        // Cada 0,6 segundos, porque no para.
        assert!((14..=17).contains(&cuantos(Sonido::LevitaHexaedro)));
        assert_eq!(cuantos(Sonido::Levita), 0);
    }

    #[test]
    fn el_tetraedro_flota_de_punta_sin_rodar_y_zumba_al_pasar() {
        let mut m = con_enemigo("", Tipo::Tetraedro, [5.5, 0.8]);
        let (mut anduvo, mut altos) = (0.0, (f32::MAX, f32::MIN));
        for _ in 0..(10.0 / DT) as usize {
            let antes = m.enemigos[0].cuerpo.sitio;
            m.avanzar(DT, &Ordenes::default());
            let e = &m.enemigos[0];
            anduvo += separacion(antes, e.cuerpo.sitio);
            // De punta, la altura es la del vértice: apoyado en una cara sería un tercio.
            assert!((e.cuerpo.solido.altura() - 0.46).abs() < 1e-3);
            if !e.cuerpo.en_el_aire() {
                let alto = e.cuerpo.altura() - 0.46;
                altos = (altos.0.min(alto), altos.1.max(alto));
            }
        }
        assert!(anduvo > 1.5, "{anduvo}");
        assert!(altos.0 > 0.05 && altos.1 < 0.2 && altos.1 - altos.0 > 0.08);
        let zumbidos = |m: &Mundo| {
            (m.sucesos.iter())
                .filter(|s| s.sonido == Sonido::Levita)
                .count()
        };
        // Solo mientras se mueve, y seguidos.
        let suena = zumbidos(&m);
        assert!((1..=17).contains(&suena), "{suena}");
        m.sucesos.clear();
        m.enemigos[0].cuerpo.sitio = [5.5, 3.5];
        pasar(&mut m, 0.7, Ordenes::default());
        m.sucesos.clear();
        pasar(&mut m, 2.0, Ordenes::default());
        assert_eq!(zumbidos(&m), 0);
    }

    #[test]
    fn en_la_zona_segura_ni_lo_ven_ni_lo_alcanzan() {
        let config = Config {
            columnas: 11,
            filas: 11,
            vision_enemigos: 50.0,
            ..Config::default()
        }
        .sin_enemigos();
        let tablero = Tablero::new(&config, Some("")).unwrap();
        for tipo in TIPOS {
            let mut m = Mundo::new(&config, tablero.clone());
            m.enemigos = vec![Enemigo::new(tipo, [5.5, 1.5], &config)];
            for _ in 0..600 {
                m.avanzar(DT, &Ordenes::default());
                assert!(!m.enemigos[0].ve && m.disparos.is_empty());
                // Por encima sí se puede pasar volando.
                let e = &m.enemigos[0].cuerpo;
                assert!(e.pies > 0.8 || !m.tablero.a_salvo(e.sitio, CUERPO - 0.01));
            }
            // Fuera lo ven. Si se elimina y vuelve, lo que ya venía se deshace en el borde.
            m.enemigos = vec![Enemigo::new(tipo, [5.5, 1.5], &config)];
            m.cuerpo.sitio = [5.5, 4.6];
            // El que embiste no dispara: basta con que vaya hacia él.
            let ataca = |m: &Mundo| {
                let e = &m.enemigos[0];
                !m.disparos.is_empty() || e.tipo.embiste() && e.cuerpo.sitio[1] > 2.0
            };
            while !ataca(&m) && m.reloj < 30.0 {
                m.avanzar(DT, &Ordenes::default());
                m.cuerpo.sitio = [5.5, 4.6];
            }
            assert!(m.enemigos[0].ve, "{tipo:?}");
            assert!(m.reloj < 30.0, "{tipo:?}");
            m.volver();
            pasar(&mut m, 2.0, Ordenes::default());
            assert!(!m.enemigos[0].ve && m.disparos.is_empty());
            assert_eq!(m.cuerpo.solido.quedan(), 20, "{tipo:?}");
            assert!(m.frenado().is_none());
        }
    }

    #[test]
    fn la_zona_segura_se_borra_al_abandonarla_y_vuelve_al_reaparecer() {
        let config = Config {
            columnas: 15,
            filas: 15,
            ..Config::default()
        }
        .sin_enemigos();
        let mut m = Mundo::new(&config, Tablero::new(&config, Some("")).unwrap());
        // Mientras no salga, ahí sigue.
        pasar(&mut m, 5.0, Ordenes::default());
        assert!(m.a_salvo() && m.zona()[3] == 1.0);
        let anda = Ordenes {
            mover: [0.0, 1.0],
            ..Default::default()
        };
        while m.a_salvo() {
            m.avanzar(DT, &anda);
        }
        // Se borra poco a poco, pero ya no protege: ni volviendo.
        assert!(m.zona()[3] > 0.9);
        pasar(&mut m, 0.5, Ordenes::default());
        assert!((0.4..0.6).contains(&m.zona()[3]));
        m.cuerpo.sitio = m.tablero.inicio();
        assert!(!m.a_salvo() && m.tablero.cabe_en(m.cuerpo.sitio));
        pasar(&mut m, 0.6, Ordenes::default());
        assert_eq!(m.zona()[3], 0.0);
        // Al reaparecer está entera, y quien estuviera en medio se ha apartado.
        for tipo in TIPOS {
            for sitio in [[7.5, 7.5], [8.1, 7.3]] {
                m.enemigos = vec![
                    Enemigo::new(tipo, sitio, &config),
                    Enemigo::new(Tipo::Octaedro, [7.0, 7.9], &config),
                ];
                m.tablero.radio_seguro = 0.0;
                m.volver();
                assert!(m.a_salvo() && m.zona()[3] == 1.0);
                for e in &m.enemigos {
                    let sitios = e.cuerpo.sitios();
                    assert!((sitios.iter()).all(|s| !m.tablero.a_salvo(*s, CUERPO - 0.01)));
                    assert!(separacion(e.cuerpo.sitio, sitio) < 4.0);
                }
                let [a, b] = [0, 1].map(|i| m.enemigos[i].cuerpo.centro());
                let cerca = m.enemigos[0].cuerpo.mas_cerca(b);
                assert!(
                    separacion([cerca[0], cerca[2]], [b[0], b[2]]) > 0.6,
                    "{a:?} {b:?}"
                );
                pasar(&mut m, 1.0, Ordenes::default());
            }
        }
    }

    #[test]
    fn desde_la_zona_segura_no_se_dispara() {
        let config = Config::default().sin_enemigos();
        let tablero = Tablero::new(&config, Some("")).unwrap();
        let mut m = Mundo::new(&config, tablero);
        let dispara = Ordenes {
            disparar: true,
            mira: apunta(&m, [10.5, 0.5, 2.0]),
            ..Default::default()
        };
        pasar(&mut m, 1.0, dispara);
        assert!(m.disparos.is_empty() && m.brillo() == 1.0);
        // Al salir, sí.
        m.cuerpo.sitio[1] -= 1.0;
        m.avanzar(DT, &dispara);
        assert_eq!(m.disparos.len(), 1);
    }

    #[test]
    fn quieto_cinco_segundos_recupera_una_cara_cada_dos() {
        let quedan = |m: &Mundo| m.cuerpo.solido.quedan();
        let mut m = mundo("");
        m.herir(4, [1.0, 0.0, 0.0]);
        pasar(&mut m, 6.9, Ordenes::default());
        assert_eq!(quedan(&m), 16);
        pasar(&mut m, 0.2, Ordenes::default());
        assert_eq!(quedan(&m), 17);
        pasar(&mut m, 2.0, Ordenes::default());
        assert_eq!(quedan(&m), 18);
        // Un impacto o un movimiento, y hay que volver a esperar los cinco.
        m.herir(1, [1.0, 0.0, 0.0]);
        pasar(&mut m, 6.9, Ordenes::default());
        assert_eq!(quedan(&m), 17);
        let anda = Ordenes {
            mover: [1.0, 0.0],
            ..Default::default()
        };
        pasar(&mut m, 0.1, anda);
        pasar(&mut m, 6.9, Ordenes::default());
        assert_eq!(quedan(&m), 17);
        // Hasta tenerlas todas, y ni una más. Los enemigos no se curan.
        let ciego = Config {
            vision_enemigos: 1.0,
            ..Config::default()
        };
        m.enemigos = vec![Enemigo::new(Tipo::Hexaedro, [1.5, 1.5], &ciego)];
        m.enemigos[0].cuerpo.solido.perder([1.0, 0.0, 0.0]);
        m.cuerpo.sitio = [10.5, 10.5];
        pasar(&mut m, 20.0, Ordenes::default());
        assert_eq!((quedan(&m), m.enemigos[0].cuerpo.solido.quedan()), (20, 5));
    }

    #[test]
    fn nadie_se_mete_en_otro_ni_en_un_muro() {
        let mut config = Config {
            columnas: 12,
            filas: 12,
            bloqueados: 25,
            obstaculos: 12,
            ..Config::default()
        };
        for clase in &mut config.clases {
            clase.cuantos = 3;
        }
        config.clases[Tipo::Ortoedro as usize].cuantos = 1;
        let tablero = Tablero::new(&config, None).unwrap();
        let mut m = Mundo::new(&config, tablero);
        // Con los muros al azar, el largo puede no caber.
        let largos = (m.enemigos.iter()).filter(|e| e.tipo.es_largo()).count();
        assert_eq!(m.enemigos.len(), 18 + largos);
        for i in 0..1800 {
            let frente = (i / 90) as f32;
            let ordenes = Ordenes {
                mover: [0.0, 1.0],
                saltar: i % 50 == 0,
                frente,
                ..Default::default()
            };
            m.avanzar(DT, &ordenes);
            for (n, e) in m.enemigos.iter().enumerate() {
                let c = &e.cuerpo;
                let tope = m.tablero.tope(c.sitio, CUERPO);
                assert!(
                    tope <= c.pies + 1e-3,
                    "{:?} {tope} {} {:?}",
                    e.tipo,
                    c.pies,
                    c.sitio
                );
                for otro in &m.enemigos[..n] {
                    // El largo es siempre el primero.
                    let suyo = otro.cuerpo.mas_cerca(c.centro());
                    let d = separacion(c.sitio, [suyo[0], suyo[2]]);
                    let alturas = (c.pies - otro.cuerpo.pies).abs();
                    let tope = if otro.tipo.es_largo() { 0.44 } else { 0.6 };
                    assert!(
                        d > tope || alturas > 0.3,
                        "{d} {:?} {:?} {} {}",
                        otro.tipo,
                        e.tipo,
                        otro.cuerpo.pies,
                        c.pies
                    );
                }
            }
        }
    }

    /// Que no se mete en nada un ortoedro, ni sube más de la cuenta, y si está muy doblado.
    fn vigilar_barra(m: &Mundo, e: &Enemigo) -> bool {
        let barra = e.cuerpo.barra.as_ref().unwrap();
        // En lo alto, las puntas pueden asomar fuera del tablero.
        for p in barra.linea() {
            let tope = m.tablero.tope(p, MEDIO_ANCHO - 0.03);
            let fuera = tope.is_infinite() && e.cuerpo.pies > 0.0;
            assert!(
                fuera || tope < e.cuerpo.pies + 0.1,
                "{p:?} {tope} {}",
                e.cuerpo.pies
            );
        }
        assert!(e.cuerpo.pies <= m.tablero.techo() + 0.89 || e.cuerpo.en_el_aire());
        // Ni se pliega sobre sí mismo.
        assert!(barra.apretura(PARTES) > 0.45, "{:?}", barra.linea().next());
        let [a, b] = [barra.punto(0.0).1, barra.punto(1.0).1];
        a[0] * b[0] + a[1] * b[1] < 0.3
    }

    #[test]
    fn el_ortoedro_se_pone_de_costado_y_lanza_tres_disparos_a_su_ritmo() {
        let mut m = con_enemigo("", Tipo::Ortoedro, [5.5, 5.5]);
        m.config.sin_dano = true;
        // De frente no puede disparar: primero se tiene que girar.
        m.cuerpo.sitio = [10.0, 5.5];
        let mut salvas = Vec::new();
        let mut antes = 0;
        while m.reloj < 12.0 {
            m.avanzar(DT, &Ordenes::default());
            m.cuerpo.sitio = [10.0, 5.5];
            if m.disparos.len() > antes {
                assert_eq!(m.disparos.len(), antes + 3);
                salvas.push(m.reloj);
            }
            antes = m.disparos.len();
        }
        assert!((0.7..2.5).contains(&salvas[0]), "{salvas:?}");
        for par in salvas.windows(2) {
            assert!(
                (par[1] - par[0] - m.config.espera_ortoedros).abs() < 0.05,
                "{salvas:?}"
            );
        }
        assert!(salvas.len() >= 5);
        m.disparos.clear();
        // Ha quedado de lado, sin moverse del sitio.
        let [dx, _] = m.enemigos[0].cuerpo.barra.as_ref().unwrap().punto(0.5).1;
        assert!(dx.abs() < 0.05);
        cerca(m.enemigos[0].cuerpo.sitio, [5.5, 5.5]);
        // Van los tres a la par y en horizontal, sin apuntar: solo da el de en medio.
        m.config.sin_dano = false;
        while m.disparos.is_empty() {
            m.avanzar(DT, &Ordenes::default());
        }
        for d in &m.disparos {
            assert!(
                d.rumbo[1].abs() < 1e-3 && d.rumbo[0] > 0.999,
                "{:?}",
                d.rumbo
            );
        }
        let quedan = m.cuerpo.solido.quedan();
        pasar(&mut m, 0.6, Ordenes::default());
        assert_eq!(m.cuerpo.solido.quedan(), quedan - 1);
    }

    #[test]
    fn doblado_cada_canon_del_ortoedro_dispara_derecho_hacia_fuera() {
        let mut m = con_enemigo("", Tipo::Ortoedro, [3.5, 5.5]);
        let e = &mut m.enemigos[0];
        let barra = e.cuerpo.barra.as_mut().unwrap();
        for i in 0..64 {
            let vuelta = (i as f32 * 0.05 - 1.2).max(0.0);
            barra.seguir([5.36 + (i as f32 * 0.05).min(1.2), 5.5 + vuelta], |_| true);
        }
        let cortes = [1.0 / 6.0, 0.5, 5.0 / 6.0].map(|t| barra.punto(t));
        let tiros = e.tiros([3.0, 0.3, 9.0]);
        for ((_, [dx, dz]), (boca, blanco)) in cortes.into_iter().zip(&tiros) {
            let [x, y, z] = resta(*blanco, *boca);
            assert!((x * dx + z * dz).abs() < 0.01 && y == 0.0);
        }
        // Y no van paralelos, porque está doblado.
        let [a, _, c] = [0, 1, 2].map(|i| unitario(resta(tiros[i].1, tiros[i].0)));
        assert!(escalar(a, c) < 0.5);
    }

    #[test]
    fn el_ortoedro_busca_por_el_suelo_y_solo_sube_junto_al_bloque_del_jugador() {
        // A la vuelta de un muro, y encima de un bloque al que no llega ninguna rampa.
        for (mapa, yo, pies) in [("3-11,5", [6.5, 9.0], 0.0), ("b4-8,7-11", [6.0, 9.0], 3.2)] {
            let mut m = con_enemigo(mapa, Tipo::Ortoedro, [5.5, 1.5]);
            m.config.sin_dano = true;
            m.enemigos[0].ha_visto(yo);
            m.enemigos[0].peligro = Some([yo[0], pies + 0.4, yo[1]]);
            let (mut alto, mut tiros) = (0f32, 0);
            while m.reloj < 40.0 {
                (m.cuerpo.sitio, m.cuerpo.pies) = (yo, pies);
                let antes = m.disparos.len();
                m.avanzar(DT, &Ordenes::default());
                let e = &m.enemigos[0];
                vigilar_barra(&m, e);
                alto = alto.max(e.cuerpo.pies);
                if e.cuerpo.pies > 0.6 {
                    // Sube y baja al lado del bloque. Al girar en lo alto se separa un poco.
                    let cerca = if e.cuerpo.pies < 3.0 { 3.0 } else { 2.5 };
                    let barra = e.cuerpo.barra.as_ref().unwrap();
                    assert!(barra.linea().any(|p| p[1] > cerca), "{:?}", e.cuerpo.sitio);
                }
                if m.disparos.len() >= antes + 3 {
                    tiros += 1;
                    // A la altura del jugador.
                    assert!((e.cuerpo.pies - pies).abs() < 0.35);
                }
            }
            assert!(tiros >= 3, "{mapa} {tiros}");
            assert_eq!(alto > 1.0, pies > 0.0, "{mapa} {alto}");
        }
    }

    #[test]
    fn si_no_tiene_donde_ponerse_el_ortoedro_no_sube_ni_dispara() {
        // Un pozo de un hueco.
        let mut m = con_enemigo("5-7,5 5-7,7 5,6 7,6", Tipo::Ortoedro, [5.5, 2.5]);
        m.enemigos[0].ha_visto([5.5, 5.5]);
        for _ in 0..(12.0 / DT) as usize {
            m.cuerpo.sitio = [5.5, 5.5];
            m.avanzar(DT, &Ordenes::default());
            assert!(m.disparos.is_empty() && m.enemigos[0].cuerpo.pies < 1.0);
        }
    }

    #[test]
    fn cada_cara_del_ortoedro_aguanta_tres_impactos() {
        let mut m = con_enemigo("", Tipo::Ortoedro, [5.5, 2.5]);
        m.enemigos[0].cuerpo.solido.asentar(9.0);
        for impactos in 1..=42 {
            m.herir_enemigo(0, [0.0, 0.0, 1.0], [0.0; 3]);
            assert_eq!(m.enemigos[0].cuerpo.solido.quedan(), 14 - impactos / 3);
        }
        assert!(m.fin().is_none());
        m.herir_enemigo(0, [0.0, 0.0, 1.0], [0.0; 3]);
        pasar(&mut m, 1.0, Ordenes::default());
        assert_eq!(m.fin(), Some(Final::Victoria));
    }

    #[test]
    fn el_ortoedro_pierde_la_cara_en_la_que_le_dan_y_se_le_da_en_todo_su_largo() {
        for x in [3.9, 5.5, 7.1] {
            let mut m = con_vista("", Tipo::Ortoedro, [5.5, 2.5], 0.5);
            m.cuerpo.sitio = [5.5, 6.5];
            // A falta de un impacto para perder una cara.
            assert!((0..2).all(|_| m.enemigos[0].encajar(1).is_none()));
            let blanco = [x, m.enemigos[0].cuerpo.centro()[1], 2.5];
            assert!(m.hay_algo(blanco) && !m.hay_algo([x, blanco[1], 3.0]));
            assert!(!m.hay_algo([x, blanco[1] + 0.5, 2.5]));
            let mira = apunta(&m, blanco);
            m.avanzar(
                DT,
                &Ordenes {
                    disparar: true,
                    mira,
                    ..Default::default()
                },
            );
            pasar(&mut m, 0.4, Ordenes::default());
            assert_eq!(m.enemigos[0].cuerpo.solido.quedan(), 13, "{x}");
        }
        assert_eq!(Tipo::Ortoedro.nombre(), "ortoedros");
    }

    #[test]
    fn hecho_un_ovillo_en_un_rincon_el_ortoedro_sale() {
        let args = ["--plantilla", "levels/theHunt/mapa4.txt"].map(String::from);
        let leer = |m: &str| std::fs::read_to_string(m).map_err(|e| e.to_string());
        let (config, texto) = Config::leer("", &args, leer).unwrap().remove(0);
        let config = config.sin_enemigos();
        let tablero = Tablero::new(&config, texto.as_deref()).unwrap();
        let mut m = Mundo::new(&config, tablero);
        let mut e = Enemigo::new(Tipo::Ortoedro, [8.8, 10.5], &config);
        let barra = e.cuerpo.barra.as_mut().unwrap();
        // Entra derecho y se vuelve sobre sí mismo.
        let mut punta = barra.puntas()[0];
        for hasta in [[10.9, 10.52], [11.15, 10.72], [10.98, 11.13], [10.51, 11.5]] {
            let desde = punta;
            for i in 1..=10 {
                punta = [0, 1].map(|k| desde[k] + (hasta[k] - desde[k]) * i as f32 / 10.0);
                barra.seguir(punta, |p| m.tablero.pasa_ancho(p));
            }
        }
        e.cuerpo.sitio = barra.centro();
        let salida = e.cuerpo.sitio;
        m.enemigos = vec![e];
        let mut lejos = 0f32;
        for _ in 0..(40.0 / DT) as usize {
            m.mover_enemigos(DT);
            vigilar_barra(&m, &m.enemigos[0]);
            lejos = lejos.max(separacion(m.enemigos[0].cuerpo.sitio, salida));
        }
        assert!(lejos > 4.0, "{lejos}");
    }

    #[test]
    fn los_ortoedros_recorren_todos_los_niveles_sin_tocar_un_muro_ni_atascarse() {
        let niveles = [("default", 3..=10), ("theHunt", 1..=5)];
        let niveles = niveles
            .into_iter()
            .flat_map(|(serie, n)| n.map(move |n| format!("levels/{serie}/mapa{n}.txt")));
        let total = &std::sync::atomic::AtomicUsize::new(0);
        let vuelos = &std::sync::atomic::AtomicUsize::new(0);
        // A la vez, que son muchos.
        std::thread::scope(|s| {
            for mapa in niveles {
                s.spawn(move || {
                    let args = ["--plantilla".to_owned(), mapa.clone()];
                    let leer = |m: &str| std::fs::read_to_string(m).map_err(|e| e.to_string());
                    let (mut config, texto) = Config::leer("", &args, leer).unwrap().remove(0);
                    config = config.sin_enemigos();
                    config.clases[Tipo::Ortoedro as usize].cuantos = 4;
                    config.vision_enemigos = 1.0;
                    let tablero = Tablero::new(&config, texto.as_deref()).unwrap();
                    let mut m = Mundo::new(&config, tablero);
                    assert_eq!(m.enemigos.len(), 4, "{mapa}");
                    let mut andado = [0.0; 4];
                    let (mut doblados, mut volando, mut seguido) = (0, 0, [0; 4]);
                    for _ in 0..(45.0 / DT) as usize {
                        let antes: Vec<_> = m.enemigos.iter().map(|e| e.cuerpo.sitio).collect();
                        m.mover_enemigos(DT);
                        for (i, e) in m.enemigos.iter().enumerate() {
                            doblados += vigilar_barra(&m, e) as usize;
                            volando += (e.cuerpo.pies > 1.0) as usize;
                            // Se asoma y baja: no se queda arriba.
                            seguido[i] = if e.cuerpo.pies > 1.0 {
                                seguido[i] + 1
                            } else {
                                0
                            };
                            assert!(
                                (seguido[i] as f32 * DT) < 10.0,
                                "{mapa} {:?}",
                                e.cuerpo.sitio
                            );
                            andado[i] += separacion(antes[i], e.cuerpo.sitio);
                        }
                    }
                    total.fetch_add(doblados, std::sync::atomic::Ordering::Relaxed);
                    vuelos.fetch_add(volando, std::sync::atomic::Ordering::Relaxed);
                    assert!(
                        andado.iter().all(|a| *a > 10.0),
                        "{mapa} {andado:?} {doblados} {:.1?}",
                        (m.enemigos.iter())
                            .map(|e| e.cuerpo.sitios())
                            .collect::<Vec<_>>()
                    );
                });
            }
        });
        // Entre todos se han doblado muchas veces, y se han asomado a los bloques solo a ratos.
        let vuelos = vuelos.load(std::sync::atomic::Ordering::Relaxed);
        let pasos = 13 * 4 * (45.0 / DT) as usize;
        assert!(
            (pasos / 200..pasos / 4).contains(&vuelos),
            "{vuelos} de {pasos}"
        );
        assert!(total.load(std::sync::atomic::Ordering::Relaxed) > 500);
    }
}
