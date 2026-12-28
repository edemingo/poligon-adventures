//! Los enemigos: qué tipos hay, qué ven y qué deciden hacer.

use crate::atencion::{Atencion, DUDA};
use crate::barra::{Barra, LARGO, MEDIO_ALTO, MEDIO_ANCHO, PARTES, SEPARADO, Vuelta};
use crate::config::Config;
use crate::cuerpo::{Cuerpo, ESCALON, HOLGURA, Obstaculos, TERCIOS};
use crate::mates::*;
use crate::solido::{Forma, Solido};
use crate::sonido::Sonido;
use crate::tablero::{CUERPO, PEGADO, Tablero};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tipo {
    Tetraedro,
    Hexaedro,
    Octaedro,
    Dodecaedro,
    Estrellado,
    GranEstrellado,
    Ortoedro,
}

pub const TIPOS: [Tipo; 7] = [
    Tipo::Tetraedro,
    Tipo::Hexaedro,
    Tipo::Octaedro,
    Tipo::Dodecaedro,
    Tipo::Estrellado,
    Tipo::GranEstrellado,
    Tipo::Ortoedro,
];

impl Tipo {
    /// Nombre en la configuración.
    pub fn nombre(self) -> &'static str {
        match self {
            Self::Tetraedro => "tetraedros",
            Self::Hexaedro => "hexaedros",
            Self::Octaedro => "octaedros",
            Self::Dodecaedro => "dodecaedros",
            Self::Estrellado => "estrellados",
            Self::GranEstrellado => "grandes-estrellados",
            Self::Ortoedro => "ortoedros",
        }
    }

    fn solido(self) -> Solido {
        let (forma, radio) = match self {
            Self::Tetraedro => (Forma::tetraedro(), 0.46),
            Self::Hexaedro => (Forma::hexaedro(), 0.44),
            Self::Octaedro => (Forma::octaedro(), 0.44),
            Self::Dodecaedro => (Forma::dodecaedro(), 0.42),
            Self::Estrellado => (Forma::estrellado(), 0.52),
            Self::GranEstrellado => (Forma::gran_estrellado(), 0.56),
            Self::Ortoedro => (Forma::ortoedro(), 1.0),
        };
        Solido::new(forma, radio)
    }

    /// Lo agudo que suena: los mayores, más graves.
    pub fn tono(self) -> f32 {
        match self {
            Self::Tetraedro => 1.3,
            Self::Hexaedro => 1.0,
            Self::Octaedro => 1.18,
            Self::Dodecaedro => 0.78,
            Self::Estrellado => 0.7,
            Self::GranEstrellado => 0.6,
            Self::Ortoedro => 0.55,
        }
    }

    /// Cómo suena al rodar; los que flotan no dan pasos. También, su tono.
    pub fn paso(self) -> Option<(Sonido, f32)> {
        match self {
            Self::Tetraedro | Self::Hexaedro | Self::Ortoedro => None,
            Self::Octaedro => Some((Sonido::PasoOctaedro, 1.0)),
            Self::Dodecaedro => Some((Sonido::PasoDodecaedro, 1.0)),
            Self::Estrellado => Some((Sonido::PasoEstrellado, 1.0)),
            Self::GranEstrellado => Some((Sonido::PasoEstrellado, 0.8)),
        }
    }

    /// Lo que se oye al moverse los que flotan, en vez de rodar.
    pub fn zumbido(self) -> Option<Sonido> {
        match self {
            Self::Tetraedro => Some(Sonido::Levita),
            Self::Hexaedro => Some(Sonido::LevitaHexaedro),
            Self::Ortoedro => Some(Sonido::LevitaOrtoedro),
            _ => None,
        }
    }

    /// Los que con sus disparos hacen ir más despacio.
    pub fn frena(self) -> bool {
        self == Self::Tetraedro
    }

    /// Los que huyen a esconderse cuando les disparan, aunque vean al jugador.
    pub fn huye(self) -> bool {
        self == Self::Tetraedro
    }

    /// Los que no disparan: se lanzan contra el jugador.
    pub fn embiste(self) -> bool {
        self == Self::Dodecaedro
    }

    /// Los largos, que se curvan en las esquinas y disparan de costado tres proyectiles a la vez.
    pub fn es_largo(self) -> bool {
        self == Self::Ortoedro
    }

    /// Los que buscan al jugador aunque no lo vean.
    pub fn caza(self) -> bool {
        matches!(self, Self::Estrellado | Self::GranEstrellado)
    }
}

/// Distancia a la que deja de acercarse.
const CERCA: f32 = 2.5;
/// Segundos que tarda en reaccionar al ver al jugador.
const REACCION: f32 = 0.6;
/// Segundos que se queda parado después de golpear al jugador, y lo cerca que tiene que estar de él
/// para darle, en horizontal y en altura.
const REPOSO: f32 = 1.2;
const CONTACTO: f32 = HOLGURA + 0.08;
const CONTACTO_ALTURA: f32 = 0.5;
/// Segundos huyendo a partir de los que otro disparo es que lo hostigan: uno solo pasa cerca varios
/// instantes seguidos.
const ACOSO: f32 = 0.3;
/// Altura del saltito que da al descubrir al jugador.
const BRINCO: f32 = 0.3;
/// Sitios que prueba de una vez al elegir adónde va en su ronda.
const INTENTOS: usize = 2;
/// Segundos entre dos cálculos del camino en una persecución.
const RECALCULAR: f32 = 0.5;
/// En alerta, por cuánto se multiplica la distancia a la que ve, y huecos que recorre como mucho
/// para ponerse a cubierto.
const ATENTO: f32 = 2.5;
const REFUGIO: f32 = 12.0;
/// Lo que tiene que sobrar a cada lado en un escondite.
const MARGEN: f32 = 0.1;
/// Segundos después de recibir un disparo en los que tiene preferencia para responder.
const RESPUESTA: f32 = 5.0;

/// El ortoedro: huecos a los que se planta para ponerse de costado, y segundos que se mueve a otro
/// sitio si donde está no puede girarse.
const ALCANCE: f32 = 6.0;
const DESENCAJARSE: f32 = 3.0;
/// Lo que se puede desviar el jugador de la línea de un cañón para que dispare: así cubren entre los
/// tres todo el costado. Y lo que puede estar más arriba o más abajo.
const DESVIO: f32 = LARGO / 6.0;
const DESNIVEL: f32 = 0.35;
/// Lo que sube por encima del edificio más alto: lo que mide él.
const SOBREVOLAR: f32 = 2.0 * MEDIO_ALTO;
/// Segundos entre dos búsquedas de un sitio desde el que disparar.
const BUSCAR: f32 = 1.0;
/// Huecos de más que tiene que ahorrar para ponerse a andar hacia atrás.
const CAMBIAR: f32 = 1.0;
/// A cuántos huecos de la punta su propio cuerpo empieza a estorbarle.
const PROPIO: f32 = 1.2;
/// Altura del centro del jugador cuando está en el suelo.
const PIES_JUGADOR: f32 = 0.32;
/// Segundos sin poder moverse hasta que se deja rozar.
const TRABADO: f32 = 3.0;
/// Lo que se separa de su propio cuerpo al dar la vuelta.
const GIRO: f32 = 1.0;

/// Un sitio al que va por el aire un ortoedro, y cómo se posa en él.
#[derive(Clone, Copy)]
struct Vuelo {
    sitio: [f32; 2],
    angulo: f32,
    altura: f32,
    /// Si está llegando, y si ya está encima.
    cerca: bool,
    encima: bool,
}

/// Lo que los enemigos saben del jugador; no hay si está eliminado o en la zona segura.
#[derive(Clone, Copy)]
pub struct Jugador {
    pub sitio: [f32; 2],
    pub centro: V3,
}

pub struct Enemigo {
    pub tipo: Tipo,
    pub cuerpo: Cuerpo,
    pub color: u32,
    pub dano: usize,
    rapidez: f32,
    /// La que lleva al embestir o al huir.
    carrera: f32,
    vision: f32,
    /// Segundos entre disparos.
    cadencia: f32,
    /// Centro de la zona que patrulla y su radio, si se limita a una. Quien la tiene no se para.
    zona: Option<([f32; 2], f32)>,
    ruta: Vec<[f32; 2]>,
    pub ve: bool,
    pub atencion: Atencion,
    /// Si lo ha descubierto en este instante.
    pub sorprendido: bool,
    /// Si es de los que pueden disparar ahora.
    turno: bool,
    /// Dónde vio al jugador por última vez, y segundos que lo seguirá buscando.
    visto: Option<[f32; 2]>,
    olvido: f32,
    /// De dónde le han disparado, si está en alerta.
    peligro: Option<V3>,
    /// Segundos que le quedan de preferencia para responder a un disparo.
    agredido: f32,
    /// Si le han vuelto a disparar mientras huía: puede responder una vez.
    hostigado: bool,
    /// Segundos para el siguiente disparo, o para volver a embestir.
    espera: f32,
    /// Si en este instante se ha desplazado.
    pub se_mueve: bool,
    /// Cuándo sonó su último paso.
    pub paso: f32,
    recalcular: f32,
    descanso: f32,
    atascado: f32,
    /// Segundos que le quedan de buscar un sitio donde girarse, si es largo.
    encajado: f32,
    /// Si alguien le ha cortado el paso y tiene que salir por el otro lado.
    retrocede: bool,
    /// Segundos que lleva sin poder dar un paso.
    trabado: f32,
    /// A qué altura va, si es largo, y adónde vuela.
    nivel: f32,
    vuelo: Option<Vuelo>,
    /// Si tiene cerca al jugador.
    a_tiro: bool,
    /// Si ve al jugador, pero no hay desde dónde dispararle: no gasta turno.
    sin_puesto: bool,
}

/// Si dos puntos se ven, sin muros de por medio.
pub fn se_ven(tablero: &Tablero, a: V3, b: V3) -> bool {
    let pasos = (largo(resta(b, a)) / 0.08).ceil().max(1.0);
    (0..=pasos as usize).all(|i| {
        let [x, y, z] = suma(a, por(resta(b, a), i as f32 / pasos));
        tablero.altura(x, z).is_none_or(|altura| y > altura)
    })
}

fn separacion(a: [f32; 2], b: [f32; 2]) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

/// Si al ir en línea recta de un sitio a otro se pasa demasiado cerca de algo. De lo que se aleja, da
/// igual lo cerca que esté.
fn pasa_por([x, z]: [f32; 2], hasta: [f32; 2], estorban: &[([f32; 2], f32)]) -> bool {
    let (dx, dz) = (hasta[0] - x, hasta[1] - z);
    estorban.iter().any(|([px, pz], margen)| {
        let parte = ((px - x) * dx + (pz - z) * dz) / (dx * dx + dz * dz).max(1e-6);
        let parte = parte.min(1.0);
        parte > 0.0 && separacion([x + dx * parte, z + dz * parte], [*px, *pz]) < *margen
    })
}

/// Las bocas de los tres cañones de un ortoedro, por el costado que da a un punto, y hacia dónde miran.
fn canones(barra: &Barra, alto: f32, blanco: V3) -> impl Iterator<Item = (V3, [f32; 2])> {
    let ([x, z], parte) = barra.mas_cerca([blanco[0], blanco[2]]);
    let [dx, dz] = barra.punto(parte).1;
    let lado = 1f32.copysign(dx * (blanco[2] - z) - dz * (blanco[0] - x));
    TERCIOS.iter().map(move |t| {
        let ([x, z], [dx, dz]) = barra.punto(*t);
        let normal = [-dz * lado, dx * lado];
        let boca = [
            x + normal[0] * MEDIO_ANCHO,
            alto,
            z + normal[1] * MEDIO_ANCHO,
        ];
        (boca, normal)
    })
}

/// Si el jugador está enfrente de alguno de los cañones, a su altura y sin nada en medio.
fn encara(barra: &Barra, alto: f32, tablero: &Tablero, jugador: Jugador) -> bool {
    let [x, y, z] = jugador.centro;
    (y - alto).abs() < DESNIVEL
        && canones(barra, alto, jugador.centro).any(|(boca, [nx, nz])| {
            let (hx, hz) = (x - boca[0], z - boca[2]);
            let lejos = hx * nx + hz * nz;
            lejos > 0.0
                && (hx * nz - hz * nx).abs() < DESVIO
                && se_ven(tablero, boca, suma(boca, [nx * lejos, 0.0, nz * lejos]))
        })
}

/// Un sitio cualquiera del suelo en el que quepa un ortoedro.
fn aterrizaje(tablero: &Tablero, azar: &mut Azar) -> Option<Vuelo> {
    use std::f32::consts::FRAC_PI_4;
    (0..INTENTOS * 4).find_map(|_| {
        // Por el centro de los huecos, que es por donde van los pasillos.
        let sitio = [tablero.columnas, tablero.filas]
            .map(|t| (azar.parte() * t as f32).floor().min(t as f32 - 1.0) + 0.5);
        let angulo = [0.0, 2.0, 1.0, 3.0]
            .map(|i| i * FRAC_PI_4)
            .into_iter()
            .find(|a| {
                Barra::new(sitio, *a)
                    .linea()
                    .all(|p| tablero.cabe_a(p, 0.0, 0.02))
            })?;
        Some(Vuelo {
            sitio,
            angulo,
            altura: 0.0,
            cerca: false,
            encima: false,
        })
    })
}

/// Si un punto de un ortoedro, al pasar de un sitio a otro, choca con alguien. De quien ya tiene pegado
/// se puede alejar.
fn choca_barra(antes: [f32; 2], ahora: [f32; 2], pies: f32, otros: &Obstaculos) -> bool {
    otros.iter().any(|(otro, suyos)| {
        let d = separacion(ahora, *otro);
        (suyos - pies).abs() < 0.6 && d < HOLGURA + 0.14 && d < separacion(antes, *otro)
    })
}

/// Reparte los turnos de disparo entre los que ven al jugador. Quien tiene uno lo conserva
/// mientras lo vea; los que quedan libres son para los más cercanos. Los que acaban de recibir un
/// disparo van antes, aunque tengan que quitárselo a otro.
/// Los tetraedros tienen los suyos aparte, que son los segundos de `atacantes`. Los que embisten no
/// los necesitan.
pub fn repartir_turnos(enemigos: &mut [Enemigo], atacantes: [usize; 2], jugador: Option<Jugador>) {
    for e in enemigos.iter_mut().filter(|e| e.sin_puesto) {
        e.turno = false;
    }
    for (frenan, atacantes) in [false, true].into_iter().zip(atacantes) {
        let mut suyos: Vec<_> = (enemigos.iter_mut())
            .filter(|e| e.tipo.frena() == frenan && !e.tipo.embiste() && !e.sin_puesto)
            .collect();
        repartir(&mut suyos, atacantes, jugador);
    }
}

fn repartir(enemigos: &mut [&mut Enemigo], atacantes: usize, jugador: Option<Jugador>) {
    let mut libres = atacantes;
    for e in enemigos.iter_mut() {
        e.turno &= e.ataca() && libres > 0;
        libres -= e.turno as usize;
    }
    let Some(jugador) = jugador else { return };
    let responde = |e: &Enemigo| e.agredido > 0.0;
    let piden = (enemigos.iter())
        .filter(|e| e.ataca() && !e.turno && responde(e))
        .count();
    let ceden = (enemigos.iter_mut()).filter(|e| e.turno && !responde(e));
    for e in ceden.take(piden.saturating_sub(libres)) {
        e.turno = false;
        libres += 1;
    }
    let mut esperan: Vec<_> = (enemigos.iter_mut())
        .filter(|e| e.ataca() && !e.turno)
        .collect();
    let lejos = |e: &Enemigo| separacion(e.cuerpo.sitio, jugador.sitio);
    esperan.sort_by(|a, b| {
        let antes = responde(b).cmp(&responde(a));
        antes.then(lejos(a).total_cmp(&lejos(b)))
    });
    for e in esperan.into_iter().take(libres) {
        e.turno = true;
        e.espera = e.espera.max(REACCION);
    }
}

impl Enemigo {
    pub fn new(tipo: Tipo, sitio: [f32; 2], config: &Config) -> Self {
        let clase = &config.clases[tipo as usize];
        Self {
            tipo,
            cuerpo: if tipo.es_largo() {
                Cuerpo::largo(tipo.solido(), Barra::new(sitio, 0.0))
            } else if tipo.zumbido().is_some() {
                Cuerpo::flotante(tipo.solido(), sitio)
            } else {
                Cuerpo::new(tipo.solido(), sitio)
            },
            color: clase.color,
            dano: clase.dano,
            rapidez: config.velocidad * (1.0 - clase.lentitud / 100.0),
            carrera: {
                let lentitud = if tipo.huye() {
                    config.lentitud_huida
                } else {
                    config.lentitud_embestida
                };
                config.velocidad * (1.0 - lentitud / 100.0)
            },
            vision: config.vision_enemigos,
            cadencia: if tipo.es_largo() {
                config.espera_ortoedros
            } else {
                config.espera_enemigos
            },
            zona: (tipo == Tipo::Hexaedro).then_some((sitio, config.zona_hexaedros)),
            ruta: Vec::new(),
            ve: false,
            atencion: Atencion::NINGUNA,
            sorprendido: false,
            turno: false,
            visto: None,
            olvido: 0.0,
            peligro: None,
            agredido: 0.0,
            hostigado: false,
            espera: 0.0,
            se_mueve: false,
            paso: 0.0,
            recalcular: 0.0,
            // Cada uno empieza su ronda en un momento, para no calcularlas todas a la vez.
            descanso: (sitio[0] * 0.37 + sitio[1] * 0.61).fract(),
            atascado: 0.0,
            encajado: 0.0,
            retrocede: false,
            trabado: 0.0,
            nivel: 0.0,
            vuelo: None,
            a_tiro: false,
            sin_puesto: false,
        }
    }

    /// Un ortoedro en un sitio, hacia donde quepa; `None` si no cabe.
    pub fn largo(sitio: [f32; 2], config: &Config, tablero: &Tablero) -> Option<Self> {
        use std::f32::consts::FRAC_PI_4;
        // Mejor por los pasillos que en diagonal.
        let barra = ([0.0, 2.0, 1.0, 3.0].into_iter())
            .map(|i| Barra::new(sitio, i * FRAC_PI_4))
            .find(|b| b.linea().all(|p| tablero.cabe_ancho(p)))?;
        let mut nuevo = Self::new(Tipo::Ortoedro, sitio, config);
        nuevo.cuerpo.barra = Some(barra);
        Some(nuevo)
    }

    /// Lo cargado que está, de 0 a 1: es lo que brilla. Si espera su turno, poco.
    pub fn brillo(&self) -> f32 {
        if self.tipo.embiste() {
            return 1.0 - 0.75 * (self.espera / REPOSO).clamp(0.0, 1.0);
        }
        if self.ve && !self.turno {
            return 0.3;
        }
        1.0 - 0.75 * (self.espera / self.cadencia).clamp(0.0, 1.0)
    }

    /// Le dan con un disparo que ha salido de un sitio. Si no ve quién ha sido, o si es de los que
    /// huyen, se queda un tiempo en alerta.
    pub fn recibir(&mut self, origen: V3, alerta: f32) {
        if self.agredido == 0.0 && !self.tipo.embiste() {
            // Responde enseguida, pero solo al primero: si no, dispararía más cuanto más le dan.
            self.espera = self.espera.min(REACCION);
        }
        self.agredido = RESPUESTA;
        self.hostigado |= self.huyendo() && self.atencion.alarmado() > ACOSO;
        if self.ve && !self.tipo.huye() || self.tipo.caza() || alerta == 0.0 {
            return;
        }
        let nuevo = !self.atencion.en_alerta()
            || (self.peligro).is_none_or(|p| largo(resta(p, origen)) > 1.5);
        if nuevo {
            self.ruta.clear();
            self.recalcular = 0.0;
        }
        self.atencion.alertar(alerta);
        (self.peligro, self.visto) = (Some(origen), None);
    }

    /// Si está huyendo del jugador o escondido de él.
    fn huyendo(&self) -> bool {
        self.tipo.huye() && self.atencion.en_alerta()
    }

    /// Si quiere disparar al jugador: el que huye, solo cuando lo hostigan.
    fn ataca(&self) -> bool {
        self.ve && (!self.huyendo() || self.hostigado)
    }

    /// Lo rápido que va ahora.
    fn rapidez(&self) -> f32 {
        if self.tipo.embiste() && self.ve || self.huyendo() {
            self.carrera
        } else {
            self.rapidez
        }
    }

    /// Si golpea al jugador en este instante. Después se queda parado un momento.
    pub fn arrolla(&mut self, jugador: Jugador, pies: f32) -> bool {
        let da = self.tipo.embiste()
            && self.ve
            && self.espera == 0.0
            && separacion(self.cuerpo.sitio, jugador.sitio) <= CONTACTO
            && (self.cuerpo.pies - pies).abs() < CONTACTO_ALTURA;
        if da {
            self.espera = REPOSO;
            self.ruta.clear();
        }
        da
    }

    #[cfg(test)]
    pub fn ha_visto(&mut self, sitio: [f32; 2]) {
        (self.visto, self.olvido) = (Some(sitio), DUDA);
    }

    /// Deja de buscar al jugador si lo estaba haciendo, aunque se queda con la duda.
    pub fn perder_de_vista(&mut self) {
        if self.ve || self.visto.is_some() {
            self.soltar();
        }
    }

    /// Olvida al jugador del todo.
    pub fn olvidar(&mut self) {
        self.soltar();
        self.atencion = Atencion::NINGUNA;
        (self.peligro, self.agredido, self.hostigado) = (None, 0.0, false);
    }

    fn soltar(&mut self) {
        (self.ve, self.visto) = (false, None);
        self.ruta.clear();
    }

    /// Devuelve si dispara.
    pub fn avanzar(
        &mut self,
        segundos: f32,
        tablero: &Tablero,
        jugador: Option<Jugador>,
        otros: &Obstaculos,
        azar: &mut Azar,
    ) -> bool {
        self.espera = (self.espera - segundos).max(0.0);
        self.agredido = (self.agredido - segundos).max(0.0);
        self.mirar(segundos, tablero, jugador);
        // El que huye no ataca, aunque lo vea: sigue en alerta.
        let ataca = self.ve && !self.huyendo();
        self.sorprendido = self.atencion.avanzar(segundos, ataca);
        self.hostigado &= self.huyendo();
        if self.sorprendido {
            self.cuerpo.brincar(BRINCO);
        }
        if self.tipo.es_largo() {
            self.cuerpo.posar(segundos, self.nivel);
        } else {
            self.cuerpo
                .caer(segundos, tablero.tope(self.cuerpo.sitio, CUERPO));
        }

        self.cuerpo.flotar(segundos);

        if self.tipo.es_largo() {
            self.navegar(segundos, tablero, jugador, otros, azar);
        } else {
            self.moverse(segundos, tablero, jugador, otros, azar);
        }
        let dispara = jugador.is_some_and(|j| self.apunta(tablero, j))
            && self.turno
            && self.ataca()
            && self.espera == 0.0;
        if dispara {
            self.espera = self.cadencia;
            self.hostigado = false;
        }
        dispara
    }

    /// Sus disparos contra un punto: de dónde salen y hacia dónde van. Los largos no apuntan: sus tres
    /// cañones están fijos, y disparan en horizontal, derechos hacia fuera por el costado que da al
    /// jugador.
    pub fn tiros(&self, blanco: V3) -> Vec<(V3, V3)> {
        let centro = self.cuerpo.centro();
        let Some(barra) = &self.cuerpo.barra else {
            return vec![(centro, blanco)];
        };
        canones(barra, centro[1], blanco)
            .map(|(boca, [nx, nz])| (boca, suma(boca, [nx * 10.0, 0.0, nz * 10.0])))
            .collect()
    }

    /// Si está en posición de disparar: los largos, con el jugador enfrente de algún cañón.
    fn apunta(&self, tablero: &Tablero, jugador: Jugador) -> bool {
        (self.cuerpo.barra.as_ref())
            .is_none_or(|b| encara(b, self.cuerpo.centro()[1], tablero, jugador))
    }

    /// Lo que hace el ortoedro. Patrulla a ras de suelo, doblándose por los pasillos, o por el aire.
    /// Si busca al jugador, se eleva por encima de los edificios y va derecho. Para atacarlo baja a su
    /// altura, donde quepa, y le ofrece el costado.
    fn navegar(
        &mut self,
        segundos: f32,
        tablero: &Tablero,
        jugador: Option<Jugador>,
        otros: &Obstaculos,
        azar: &mut Azar,
    ) {
        let sitio = self.cuerpo.sitio;
        let techo = tablero.techo() + SOBREVOLAR;
        (self.se_mueve, self.sin_puesto) = (false, false);
        self.recalcular -= segundos;
        self.encajado = (self.encajado - segundos).max(0.0);
        // Un poco más si ya lo tenía, para no dudar en el borde.
        let alcance = ALCANCE + if self.a_tiro { 1.0 } else { 0.0 };
        let a_tiro =
            (jugador.filter(|_| self.ve)).filter(|j| separacion(j.sitio, sitio) <= alcance);
        if a_tiro.is_some() && !self.a_tiro {
            self.recalcular = 0.0;
        }
        self.a_tiro = a_tiro.is_some();
        let busca = match self.peligro {
            Some([x, _, z]) if self.atencion.en_alerta() && !self.ve => Some([x, z]),
            _ => self.visto,
        };
        if let Some(j) = a_tiro {
            self.ruta.clear();
            let altura = (j.centro[1] - PIES_JUGADOR).max(0.0);
            if self.sirve(tablero, j, altura) {
                self.vuelo = None;
                let sube = self.elevar(altura, segundos, tablero, otros);
                let gira = self.ofrecer_costado(j, altura, segundos, tablero, otros);
                self.se_mueve = sube || gira;
                return;
            }
            let vale = self.vuelo.is_some_and(|v| {
                let barra = Barra::new(v.sitio, v.angulo);
                (v.altura - altura).abs() < DESNIVEL
                    && encara(&barra, altura + self.cuerpo.altura(), tablero, j)
            });
            if !vale && self.recalcular <= 0.0 {
                self.recalcular = BUSCAR;
                self.vuelo = self.puesto(tablero, j, altura, otros);
            }
            // Si no hay desde dónde, lo vigila desde arriba.
            self.sin_puesto = self.vuelo.is_none();
            if self.sin_puesto {
                self.se_mueve = self.elevar(techo, segundos, tablero, otros);
                return;
            }
        } else if let Some([x, z]) = busca {
            self.ruta.clear();
            if self.recalcular <= 0.0 {
                self.recalcular = BUSCAR;
                self.vuelo = Some(Vuelo {
                    sitio: [
                        x.clamp(1.0, tablero.columnas as f32 - 1.0),
                        z.clamp(1.0, tablero.filas as f32 - 1.0),
                    ],
                    angulo: (z - sitio[1]).atan2(x - sitio[0]),
                    altura: techo,
                    cerca: false,
                    encima: false,
                });
            }
        } else if self.vuelo.is_none() && self.ruta.is_empty() {
            self.descanso -= segundos;
            if self.descanso <= 0.0 {
                self.descanso = 0.4 + azar.parte();
                // La mitad de las veces, por el suelo.
                if self.nivel == 0.0 && azar.parte() < 0.5 {
                    let destino =
                        [tablero.columnas, tablero.filas].map(|t| azar.parte() * t as f32);
                    self.trazar(tablero, destino);
                } else {
                    self.vuelo = aterrizaje(tablero, azar);
                }
            }
        }
        if self.vuelo.is_some() {
            self.volar(techo, segundos, tablero, otros);
        } else if self.nivel == 0.0 {
            self.avanzar_barra(segundos, tablero, otros);
        }
    }

    /// Si donde está, a esa altura, puede disparar al jugador o ponerse de costado para hacerlo.
    fn sirve(&self, tablero: &Tablero, jugador: Jugador, altura: f32) -> bool {
        let Some(barra) = &self.cuerpo.barra else {
            return false;
        };
        let [x, z] = self.cuerpo.sitio;
        let alto = altura + self.cuerpo.altura();
        let cabe = |b: &Barra| b.linea().all(|p| tablero.cabe_a(p, altura, 0.0));
        if !cabe(barra) {
            return false;
        }
        let de_lado = (jugador.sitio[0] - x).atan2(z - jugador.sitio[1]);
        let girada = Barra::new([x, z], de_lado);
        encara(barra, alto, tablero, jugador)
            || self.encajado == 0.0 && encara(&girada, alto, tablero, jugador) && cabe(&girada)
    }

    /// El sitio más a mano para posarse con el jugador enfrente de un cañón.
    fn puesto(
        &self,
        tablero: &Tablero,
        jugador: Jugador,
        altura: f32,
        otros: &Obstaculos,
    ) -> Option<Vuelo> {
        use std::f32::consts::FRAC_PI_4;
        let [x, z] = jugador.sitio;
        let alto = altura + self.cuerpo.altura();
        let mut mejor: Option<(f32, Vuelo)> = None;
        for eje in 0..4 {
            let angulo = eje as f32 * FRAC_PI_4;
            let (s, c) = angulo.sin_cos();
            for (lejos, canon) in (3..=12).flat_map(|k| [0.0, 1.0, -1.0].map(|n| (k, n))) {
                for lado in [-1.0, 1.0] {
                    let (d, o) = (lado * lejos as f32 / 2.0, canon * LARGO / 3.0);
                    let mut sitio = [x - s * d - c * o, z + c * d - s * o];
                    // Por el centro de los pasillos.
                    if eje % 2 == 0 {
                        let i = 1 - eje / 2;
                        sitio[i] = sitio[i].floor() + 0.5;
                    }
                    let cuesta = separacion(sitio, self.cuerpo.sitio)
                        + (separacion(sitio, jugador.sitio) - CERCA).abs() / 2.0;
                    if mejor.is_some_and(|(menos, _)| cuesta >= menos) {
                        continue;
                    }
                    let cabe = (-6..=6).all(|k| {
                        let l = k as f32 / 12.0 * LARGO;
                        let p = [sitio[0] + c * l, sitio[1] + s * l];
                        tablero.cabe_a(p, altura, 0.02)
                            && !(otros.iter()).any(|(otro, pies)| {
                                (pies - altura).abs() < 1.0 && separacion(p, *otro) < HOLGURA + 0.2
                            })
                    });
                    if cabe && encara(&Barra::new(sitio, angulo), alto, tablero, jugador) {
                        let vuelo = Vuelo {
                            sitio,
                            angulo,
                            altura,
                            cerca: false,
                            encima: false,
                        };
                        mejor = Some((cuesta, vuelo));
                    }
                }
            }
        }
        mejor.map(|(_, vuelo)| vuelo)
    }

    /// Sube o baja despacio hacia una altura, sin meterse en lo que tenga debajo. Devuelve si se mueve.
    fn elevar(
        &mut self,
        altura: f32,
        segundos: f32,
        tablero: &Tablero,
        otros: &Obstaculos,
    ) -> bool {
        let Some(barra) = &self.cuerpo.barra else {
            return false;
        };
        let suelo = (barra.linea())
            .map(|p| tablero.tope(p, MEDIO_ANCHO - 0.02))
            .filter(|tope| tope.is_finite())
            .fold(0.0, f32::max);
        let hasta = altura.max(suelo);
        // Encima de nadie baja.
        let pisa = hasta < self.nivel
            && otros.iter().any(|(otro, pies)| {
                (-0.3..1.0).contains(&(self.nivel - pies))
                    && separacion(barra.mas_cerca(*otro).0, *otro) < HOLGURA + 0.14
            });
        if pisa {
            self.trabado = (self.trabado + segundos).min(TRABADO + 1.0);
            return false;
        }
        let paso = self.rapidez * segundos;
        let antes = self.nivel;
        self.nivel += (hasta - antes).clamp(-paso, paso);
        self.nivel != antes
    }

    /// Va por el aire adonde vuela: sube, gira hacia allí, cruza por encima de todo, se coloca y baja.
    fn volar(&mut self, techo: f32, segundos: f32, tablero: &Tablero, otros: &Obstaculos) {
        let Some(mut vuelo) = self.vuelo else {
            return;
        };
        let falta = separacion(vuelo.sitio, self.cuerpo.sitio);
        // Al girar se le mueve un poco el centro: una vez cerca, ya no vuelve a encararse.
        vuelo.cerca |= falta < 0.5;
        vuelo.encima |= falta < 0.01;
        self.vuelo = Some(vuelo);
        if !vuelo.encima && self.nivel < techo - 0.01 {
            self.se_mueve = self.elevar(techo, segundos, tablero, otros);
            return;
        }
        let paso = self.rapidez * segundos;
        let pies = self.cuerpo.pies;
        let Some(barra) = &mut self.cuerpo.barra else {
            return;
        };
        let hacia = [0, 1].map(|i| vuelo.sitio[i] - barra.centro()[i]);
        let angulo = if vuelo.cerca {
            vuelo.angulo
        } else {
            hacia[1].atan2(hacia[0])
        };
        // Ahí arriba no hay nada con lo que chocar.
        let gira = barra.girar(angulo, paso / (LARGO / 2.0), |_| true, |_, _| true);
        self.cuerpo.sitio = barra.centro();
        if gira == Vuelta::Girando {
            self.se_mueve = true;
            return;
        }
        if vuelo.encima {
            let antes = self.trabado;
            self.se_mueve = self.elevar(vuelo.altura, segundos, tablero, otros);
            // Ya ha llegado, o hay alguien debajo que no se quita.
            if !self.se_mueve && (self.trabado == antes || self.trabado >= TRABADO) {
                (self.vuelo, self.trabado) = (None, 0.0);
            }
            return;
        }
        let parte = (paso / falta).min(1.0);
        let paso = hacia.map(|h| h * parte);
        let choca = self.trabado < TRABADO
            && (barra.linea())
                .any(|p| choca_barra(p, [p[0] + paso[0], p[1] + paso[1]], pies, otros));
        if choca {
            self.trabado = (self.trabado + segundos).min(TRABADO + 1.0);
            return;
        }
        barra.trasladar(paso);
        self.cuerpo.sitio = barra.centro();
        self.se_mueve = true;
        self.trabado = (self.trabado - segundos / 2.0).max(0.0);
    }

    /// Se gira para que el jugador le quede enfrente del costado. Devuelve si se mueve.
    fn ofrecer_costado(
        &mut self,
        jugador: Jugador,
        altura: f32,
        segundos: f32,
        tablero: &Tablero,
        otros: &Obstaculos,
    ) -> bool {
        let [x, z] = self.cuerpo.sitio;
        let (dx, dz) = (jugador.sitio[0] - x, jugador.sitio[1] - z);
        let pies = self.cuerpo.pies;
        let alto = altura + self.cuerpo.altura();
        // Las puntas van tan deprisa como cuando avanza.
        let paso = self.rapidez * segundos / (LARGO / 2.0);
        let Some(barra) = &mut self.cuerpo.barra else {
            return false;
        };
        let encarado = encara(barra, alto, tablero, jugador);
        // Si solo lo ve un cañón de una punta, al girar lo perdería.
        if encarado && !se_ven(tablero, [x, alto, z], jugador.centro) {
            return false;
        }
        let cabe = |antes, ahora| {
            tablero.cabe_a(ahora, altura, 0.0) && !choca_barra(antes, ahora, pies, otros)
        };
        let libre = |p| tablero.tope(p, MEDIO_ANCHO) <= altura + 0.05;
        let vuelta = barra.girar(dx.atan2(-dz), paso, libre, cabe);
        self.cuerpo.sitio = barra.centro();
        if vuelta == Vuelta::Choca && !encarado {
            self.encajado = DESENCAJARSE;
        }
        vuelta == Vuelta::Girando
    }

    /// Busca el camino a un sitio, por delante o por detrás: lo que esté más cerca.
    fn trazar(&mut self, tablero: &Tablero, destino: [f32; 2]) {
        self.ruta.clear();
        let Some(barra) = &mut self.cuerpo.barra else {
            return;
        };
        // Su propio cuerpo también estorba: si no, se plegaría sobre sí mismo. Si no encuentra salida,
        // maniobra más pegado a él.
        let (giro, de_lado) = if self.trabado < TRABADO {
            (GIRO + 0.05, -0.15)
        } else {
            (0.7, -0.5)
        };
        let cuerpo: Vec<_> = barra.linea().step_by(2).collect();
        let lejos = PROPIO * PARTES as f32 / LARGO / 2.0;
        let caminos = [false, true].map(|al_reves| {
            let mut suyo = cuerpo.clone();
            if al_reves {
                suyo.reverse();
            }
            let punta = suyo[0];
            let frente = [0, 1].map(|i| punta[i] - suyo[1][i]);
            let largo = frente[0].hypot(frente[1]).max(1e-6);
            let resto = suyo.split_off(lejos.ceil() as usize);
            let libre = |p: [f32; 2]| {
                // Ni sale hacia atrás: antes tiene que ponerse de lado.
                let avanza = (p[0] - punta[0]) * frente[0] + (p[1] - punta[1]) * frente[1];
                (avanza > de_lado * largo * separacion(p, punta) || separacion(p, punta) > GIRO)
                    && resto.iter().all(|q| separacion(p, *q) > giro)
            };
            let camino = tablero.camino_ancho(punta, destino, libre);
            let cuesta = camino.len() as f32 / tablero.divisiones as f32;
            (camino, cuesta)
        });
        let [(delante, a), (detras, b)] = caminos;
        let sigue = a <= b + CAMBIAR && !self.retrocede;
        if detras.is_empty() || !delante.is_empty() && sigue {
            self.ruta = delante;
        } else {
            barra.invertir(|p| tablero.pasa_ancho(p));
            self.ruta = detras;
        }
        if !self.ruta.is_empty() {
            self.retrocede = false;
        }
    }

    /// Lleva la parte delantera por la ruta.
    fn avanzar_barra(&mut self, segundos: f32, tablero: &Tablero, otros: &Obstaculos) {
        let Some(barra) = &mut self.cuerpo.barra else {
            return;
        };
        let punta = barra.puntas()[0];
        let detras = (PROPIO * PARTES as f32 / LARGO).ceil() as usize;
        let propio: Vec<_> = (barra.linea().skip(detras).step_by(2))
            .map(|p| (p, GIRO))
            .collect();
        // Hacia atrás nunca: volvería por encima de sí mismo.
        let atras = barra.punto(0.0).1;
        let avanza = |[x, z]: [f32; 2]| {
            let (dx, dz) = (x - punta[0], z - punta[1]);
            dx * atras[0] + dz * atras[1] < 0.2 * dx.hypot(dz)
        };
        let vista = self.ruta.len().min(12);
        let directo = (0..vista).rev().find(|i| {
            avanza(self.ruta[*i])
                && tablero.recto_ancho(punta, self.ruta[*i])
                && !pasa_por(punta, self.ruta[*i], &propio)
        });
        self.ruta.drain(..directo.unwrap_or(0));
        if (self.ruta.first()).is_some_and(|p| separacion(*p, punta) < 0.02) {
            self.ruta.remove(0);
        }
        let Some(destino) = self.ruta.first() else {
            self.trabado = (self.trabado + segundos).min(TRABADO + 1.0);
            self.atascado = 0.0;
            return;
        };
        let falta = separacion(*destino, punta).max(1e-4);
        let parte = (self.rapidez * segundos / falta).min(1.0);
        let paso = [0, 1].map(|i| (destino[i] - punta[i]) * parte);
        // Si una esquina no lo deja, por el eje que pueda.
        let distancia = falta * parte;
        let por_eje = [0, 1].map(|i| {
            let mut nueva = punta;
            nueva[i] += (destino[i] - punta[i]).clamp(-distancia, distancia);
            nueva
        });
        let nuevas = [
            [punta[0] + paso[0], punta[1] + paso[1]],
            por_eje[0],
            por_eje[1],
        ];
        // Entre dos cuadros por los que cabe justo, roza un poco la esquina. Y de donde ya no debería
        // estar siempre puede salir.
        let cabe = |sitio| tablero.tope(sitio, SEPARADO - 0.04) == 0.0;
        let pies = self.cuerpo.pies;
        let nueva = nuevas.into_iter().find(|nueva| {
            separacion(*nueva, punta) > 1e-3
                && (avanza(*nueva) || *nueva == nuevas[0])
                && (cabe(*nueva) || !cabe(punta))
                && !choca_barra(punta, *nueva, pies, otros)
        });
        if let Some(nueva) = nueva {
            let antes = barra.clone();
            barra.seguir(nueva, |p| tablero.pasa_ancho(p));
            // Al enderezarse, el resto del cuerpo también se puede arrimar a alguien. Si dos se
            // bloquean el uno al otro, al rato se dejan rozar para soltarse.
            let aprieta = self.trabado < TRABADO
                && otros.iter().any(|(otro, suyos)| {
                    let a = |barra: &Barra| separacion(barra.mas_cerca(*otro).0, *otro);
                    (suyos - pies).abs() < 0.6 && a(barra) < 0.6 && a(barra) < a(&antes) - 1e-4
                });
            // Ni se pliega sobre sí mismo.
            let [ahora, previa] = [&*barra, &antes].map(|b| b.apretura(PARTES / 4));
            let pliega = ahora < 0.6 && ahora < previa;
            if aprieta || pliega {
                *barra = antes;
            } else {
                self.cuerpo.sitio = barra.centro();
                self.se_mueve = true;
                self.atascado = 0.0;
                // Poco a poco: con un solo paso no se suelta.
                self.trabado = (self.trabado - segundos / 2.0).max(0.0);
            }
        }
        if !self.se_mueve {
            self.trabado = (self.trabado + segundos).min(TRABADO + 1.0);
            self.atascado += segundos;
            if self.atascado > 1.0 {
                self.atascado = 0.0;
                self.ruta.clear();
                self.retrocede = true;
            }
        }
    }

    fn moverse(
        &mut self,
        segundos: f32,
        tablero: &Tablero,
        jugador: Option<Jugador>,
        otros: &Obstaculos,
        azar: &mut Azar,
    ) {
        let destino = self.decidir(segundos, tablero, jugador, otros, azar);
        let antes = self.cuerpo.sitio;
        if let Some(destino) = destino {
            self.ir(destino, segundos, tablero, otros);
        } else {
            self.cuerpo.asentar(segundos);
        }
        // Si algo no lo deja avanzar un rato, busca otro camino.
        self.se_mueve = separacion(antes, self.cuerpo.sitio) > 0.3 * self.rapidez() * segundos;
        self.atascado = if destino.is_none() || self.se_mueve {
            0.0
        } else {
            self.atascado + segundos
        };
        let paciencia = if self.zona.is_some() { 0.2 } else { 1.0 };
        if self.atascado > paciencia {
            self.atascado = 0.0;
            self.ruta.clear();
        }
    }

    fn mirar(&mut self, segundos: f32, tablero: &Tablero, jugador: Option<Jugador>) {
        let veia = self.ve;
        // El que embiste y ya lo perseguía no se para a pensarlo otra vez.
        let sigue = self.tipo.embiste() && self.visto.is_some();
        let centros = self.cuerpo.centros();
        let alerta = self.atencion.en_alerta();
        let vision = self.vision * if alerta { ATENTO } else { 1.0 };
        self.ve = jugador.is_some_and(|j| {
            separacion(j.sitio, self.cuerpo.sitio) <= vision
                && centros.iter().any(|c| se_ven(tablero, *c, j.centro))
        });
        if self.ve {
            self.visto = jugador.map(|j| j.sitio);
            self.olvido = DUDA;
            self.peligro = jugador.map(|j| j.centro);
            if !veia {
                if !sigue {
                    self.espera = self.espera.max(REACCION);
                }
                self.ruta.clear();
            }
        } else if alerta {
            // No va a buscarlo: se cubre de donde lo vio.
            if self.visto.take().is_some() {
                self.ruta.clear();
                self.recalcular = 0.0;
            }
        } else if self.visto.is_some() {
            // Va adonde lo vio, y si no lo encuentra lo olvida.
            self.olvido -= segundos;
            if self.olvido <= 0.0 {
                self.soltar();
            }
        }
    }

    /// Adónde ir ahora, si es que tiene que moverse.
    fn decidir(
        &mut self,
        segundos: f32,
        tablero: &Tablero,
        jugador: Option<Jugador>,
        otros: &Obstaculos,
        azar: &mut Azar,
    ) -> Option<[f32; 2]> {
        let sitio = self.cuerpo.sitio;
        self.recalcular -= segundos;
        if self.tipo.embiste() && self.espera > 0.0 {
            return None;
        }
        if let Some(zona) = self.zona {
            return self.patrullar(zona, tablero, jugador, otros, azar);
        }
        let se_cubre = self.huyendo() || self.atencion.en_alerta() && !self.ve;
        if let (true, Some(peligro)) = (se_cubre, self.peligro) {
            return self.cubrirse(tablero, peligro);
        }
        let blanco = if self.tipo.caza() || self.ve {
            jugador.map(|j| j.sitio)
        } else {
            self.visto
        };
        if let Some(blanco) = blanco {
            if self.ve && !self.tipo.embiste() && separacion(blanco, sitio) <= CERCA {
                return None;
            }
            if tablero.recto(sitio, blanco) {
                self.ruta.clear();
                return (separacion(blanco, sitio) > 0.1).then_some(blanco);
            }
            if self.recalcular <= 0.0 || self.ruta.is_empty() {
                self.recalcular = RECALCULAR;
                self.ruta = tablero.camino(sitio, blanco, |_| true);
            }
            return self.siguiente(tablero, &[]);
        }
        // Ronda: de un sitio al azar a otro, con una pausa en cada uno.
        if self.ruta.is_empty() {
            self.descanso -= segundos;
            if self.descanso <= 0.0 {
                self.descanso = 0.4 + azar.parte();
                self.ruta = self.ronda(tablero, azar);
                if self.ruta.is_empty() {
                    self.descanso = 0.1;
                }
            }
        }
        self.siguiente(tablero, &[])
    }

    /// Recorre su zona sin pararse nunca. Si ve al jugador se acerca, sin salir de ella, y al llegar
    /// sigue dando vueltas.
    fn patrullar(
        &mut self,
        (casa, radio): ([f32; 2], f32),
        tablero: &Tablero,
        jugador: Option<Jugador>,
        otros: &Obstaculos,
        azar: &mut Azar,
    ) -> Option<[f32; 2]> {
        let sitio = self.cuerpo.sitio;
        // Los que tiene a su altura, para rodearlos.
        let estorban: Vec<_> = (otros.iter())
            .filter(|(_, pies)| (pies - self.cuerpo.pies).abs() < 0.6)
            .map(|(otro, _)| (*otro, HOLGURA + 0.05))
            .collect();
        if let (true, true, Some(j)) = (self.ve, self.ruta.is_empty(), jugador) {
            let lejos = separacion(j.sitio, casa).max(0.01);
            let parte = (radio / lejos).min(1.0);
            let borde = [0, 1].map(|i| casa[i] + (j.sitio[i] - casa[i]) * parte);
            // Va hacia el jugador: a él no lo rodea, se para antes.
            let mut los_demas = estorban.clone();
            los_demas.retain(|(otro, _)| *otro != j.sitio);
            if separacion(j.sitio, sitio) > CERCA
                && separacion(borde, sitio) > 0.2
                && tablero.recto(sitio, borde)
                && !pasa_por(sitio, borde, &los_demas)
            {
                return Some(borde);
            }
        }
        if let Some(destino) = self.siguiente(tablero, &estorban) {
            return Some(destino);
        }
        // De quien ya tiene pegado se puede alejar.
        let libre = |p| {
            (estorban.iter())
                .all(|(otro, margen)| separacion(p, *otro) > margen.min(separacion(sitio, *otro)))
        };
        // Ni empieza rozando de lado al que tiene pegado.
        let pegados: Vec<_> = estorban.iter().map(|(otro, _)| (*otro, HOLGURA)).collect();
        let sale = |p| separacion(p, sitio) > 0.4 || !pasa_por(sitio, p, &pegados);
        let dentro = |p| separacion(p, casa) <= radio && libre(p) && sale(p);
        self.ruta = tablero.paseo(sitio, azar, dentro);
        self.siguiente(tablero, &estorban)
    }

    /// Va a donde no lo vean desde el peligro, y se queda ahí.
    fn cubrirse(&mut self, tablero: &Tablero, peligro: V3) -> Option<[f32; 2]> {
        let alto = self.cuerpo.altura();
        // El cuerpo entero: el centro y los dos lados.
        let oculto = |[x, z]: [f32; 2], pies: f32, medio: f32| {
            let (dx, dz) = (x - peligro[0], z - peligro[2]);
            let lejos = dx.hypot(dz).max(1e-3);
            [0.0, medio, -medio].into_iter().all(|lado| {
                let punto = [x - dz / lejos * lado, pies + alto, z + dx / lejos * lado];
                !se_ven(tablero, punto, peligro)
            })
        };
        let sitio = self.cuerpo.sitio;
        if oculto(sitio, self.cuerpo.pies, CUERPO) {
            self.ruta.clear();
            return None;
        }
        // Si lo ve, el peligro se mueve, y puede que ya no valga el sitio al que iba.
        if (self.ruta.is_empty() || self.ve) && self.recalcular <= 0.0 {
            self.recalcular = RECALCULAR;
            let de = [peligro[0], peligro[2]];
            // Con margen a los lados y por arriba: los que flotan suben y bajan.
            let vale = |p| {
                let pies = tablero.tope(p, CUERPO);
                oculto(p, pies, CUERPO)
                    && oculto(p, pies, CUERPO + MARGEN)
                    && oculto(p, pies + MARGEN, CUERPO)
            };
            self.ruta = tablero.refugio(sitio, de, REFUGIO, vale);
        }
        let estorba = self
            .huyendo()
            .then_some(([peligro[0], peligro[2]], PEGADO * 0.8));
        self.siguiente(tablero, estorba.as_slice())
    }

    fn ronda(&self, tablero: &Tablero, azar: &mut Azar) -> Vec<[f32; 2]> {
        // Si no encuentra adónde ir, lo intenta otra vez al rato: buscar camino es lento.
        for _ in 0..INTENTOS {
            let destino = [tablero.columnas, tablero.filas].map(|t| azar.parte() * t as f32);
            if tablero.cabe_en(destino) {
                let ruta = tablero.camino(self.cuerpo.sitio, destino, |_| true);
                if !ruta.is_empty() {
                    return ruta;
                }
            }
        }
        Vec::new()
    }

    /// El punto más avanzado de la ruta al que se puede ir en línea recta, sin pasar cerca de lo que
    /// estorba.
    fn siguiente(&mut self, tablero: &Tablero, estorban: &[([f32; 2], f32)]) -> Option<[f32; 2]> {
        let sitio = self.cuerpo.sitio;
        let vista = self.ruta.len().min(12);
        let directo = (0..vista).rev().find(|i| {
            !pasa_por(sitio, self.ruta[*i], estorban) && tablero.recto(sitio, self.ruta[*i])
        });
        self.ruta.drain(..directo.unwrap_or(0));
        // Al último hay que llegar de verdad: un escondite puede no tapar desde un poco antes.
        let llega = if self.ruta.len() == 1 { 0.02 } else { 0.1 };
        if separacion(*self.ruta.first()?, sitio) < llega {
            self.ruta.remove(0);
        }
        self.ruta.first().copied()
    }

    fn ir(&mut self, destino: [f32; 2], segundos: f32, tablero: &Tablero, otros: &Obstaculos) {
        let falta = separacion(destino, self.cuerpo.sitio).max(1e-4);
        let distancia = (self.rapidez() * segundos).min(falta);
        let rumbo = [0, 1].map(|i| (destino[i] - self.cuerpo.sitio[i]) / falta);
        // Salta lo que se puede saltar. Las cuestas suben menos que un escalón.
        let delante = [0, 1].map(|i| self.cuerpo.sitio[i] + rumbo[i] * 0.05);
        let sube = tablero.tope(delante, CUERPO) - self.cuerpo.pies;
        if sube > ESCALON && sube <= tablero.altura_obstaculo + 1e-4 {
            self.cuerpo.saltar();
        }
        let tope = |sitio| tablero.tope_enemigo(sitio);
        // Lo poco que se desvía de un eje lo corrige de una vez: en un pasillo justo, rozaría la
        // esquina sin llegar a pasar.
        let paso = [0, 1].map(|i| {
            let desvio = destino[i] - self.cuerpo.sitio[i];
            if desvio.abs() < 0.01 {
                desvio
            } else {
                rumbo[i] * distancia
            }
        });
        self.cuerpo.mover(paso, segundos, tope, otros);
    }
}
