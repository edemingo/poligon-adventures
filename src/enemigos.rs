//! Los enemigos: qué tipos hay, qué ven y qué deciden hacer.

use crate::atencion::{Atencion, DUDA};
use crate::config::Config;
use crate::cuerpo::{Cuerpo, ESCALON, HOLGURA, Obstaculos};
use crate::mates::*;
use crate::solido::{Forma, Solido};
use crate::sonido::Sonido;
use crate::tablero::{CUERPO, PEGADO, Tablero};
use crate::torre::Torre;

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

    /// Las torres, que vigilan desde fuera del tablero.
    pub fn vigila(self) -> bool {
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
    pub peligro: Option<V3>,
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
    /// Los impactos que aguanta cada cara, si no es la de todos, y los que lleva la de ahora.
    dureza: Option<usize>,
    golpes: usize,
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

/// Reparte los turnos de disparo entre los que ven al jugador. Quien tiene uno lo conserva
/// mientras lo vea; los que quedan libres son para los más cercanos. Los que acaban de recibir un
/// disparo van antes, aunque tengan que quitárselo a otro.
/// Los tetraedros tienen los suyos aparte, que son los segundos de `atacantes`. Los que embisten y
/// las torres no los necesitan.
pub fn repartir_turnos(enemigos: &mut [Enemigo], atacantes: [usize; 2], jugador: Option<Jugador>) {
    for e in enemigos.iter_mut().filter(|e| e.tipo.vigila()) {
        e.turno = e.ataca();
    }
    for (frenan, atacantes) in [false, true].into_iter().zip(atacantes) {
        let mut suyos: Vec<_> = (enemigos.iter_mut())
            .filter(|e| e.tipo.frena() == frenan && !e.tipo.embiste() && !e.tipo.vigila())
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
            cuerpo: if tipo.zumbido().is_some() {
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
            vision: if tipo.vigila() {
                config.vision_ortoedros
            } else {
                config.vision_enemigos
            },
            cadencia: if tipo.vigila() {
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
            dureza: tipo.vigila().then_some(config.dureza_ortoedros),
            golpes: 0,
        }
    }

    /// El ortoedro de un lado del tablero. `parte` es por dónde de él empieza, de 0 a 1.
    pub fn torre(lado: usize, parte: f32, config: &Config, tablero: &Tablero) -> Self {
        let (torre, sitio) = Torre::new(lado, parte, tablero);
        let tipo = Tipo::Ortoedro;
        Self {
            cuerpo: Cuerpo::vigilante(tipo.solido(), torre, sitio),
            ..Self::new(tipo, sitio, config)
        }
    }

    /// Si está en el suelo de la zona segura, que acaba de volver, se pone en el sitio más cercano.
    pub fn despejar(&mut self, tablero: &Tablero, otros: &Obstaculos) {
        let sitio = self.cuerpo.sitio;
        if !tablero.a_salvo(sitio, CUERPO) {
            return;
        }
        let ocupado = |p: [f32; 2]| otros.iter().any(|(o, _)| separacion(*o, p) < HOLGURA + 0.2);
        let huecos = (0..tablero.filas)
            .flat_map(|f| (0..tablero.columnas).map(move |c| [c as f32 + 0.5, f as f32 + 0.5]))
            .filter(|s| tablero.cabe_en(*s) && !ocupado(*s));
        let lejos = |s: &[f32; 2]| separacion(*s, sitio);
        let Some(nuevo) = huecos.min_by(|a, b| lejos(a).total_cmp(&lejos(b))) else {
            return;
        };
        self.cuerpo.sitio = nuevo;
        self.cuerpo.pies = tablero.tope(nuevo, CUERPO);
        self.ruta.clear();
    }

    /// Descarga su disparo: tiene que volver a cargarlo entero. Si hay otros antes, espera un poco más
    /// por cada uno, para no disparar todos a la vez.
    pub fn descargar(&mut self, antes: usize) {
        self.espera = self.cadencia * (1.0 + antes as f32 / 2.0);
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
        if self.tipo.vigila() {
            self.cuerpo.flotar(segundos);
            let dispara = self.vigilar(segundos, tablero, jugador) && self.espera == 0.0;
            if dispara {
                self.espera = self.cadencia;
            }
            return dispara;
        }
        if self.sorprendido && !self.cuerpo.tapado(otros) {
            self.cuerpo.brincar(BRINCO);
        }
        let suelo = tablero.tope(self.cuerpo.sitio, CUERPO);
        self.cuerpo.caer(segundos, self.cuerpo.debajo(suelo, otros));
        self.cuerpo.flotar(segundos);
        self.moverse(segundos, tablero, jugador, otros, azar);
        let dispara = self.turno && self.ataca() && self.espera == 0.0;
        if dispara {
            self.espera = self.cadencia;
            self.hostigado = false;
        }
        dispara
    }

    /// Recibe un impacto de los que quitan unas cuantas caras. Devuelve las que pierde de verdad, o nada
    /// si la que tiene debajo aguanta.
    pub fn encajar(&mut self, caras: usize) -> Option<usize> {
        let Some(dureza) = self.dureza else {
            return Some(caras);
        };
        self.golpes += 1;
        if self.golpes < dureza && self.cuerpo.solido.quedan() > 0 {
            return None;
        }
        self.golpes = 0;
        Some(1)
    }

    /// El daño que lleva, de 0 a 1: cuenta también los impactos que no han llegado a quitarle una cara.
    pub fn danado(&self) -> f32 {
        let (solido, dureza) = (&self.cuerpo.solido, self.dureza.unwrap_or(1));
        let lleva = (solido.total() - solido.quedan()) * dureza + self.golpes;
        (lleva as f32 / (solido.total() * dureza) as f32).min(1.0)
    }

    /// Lo que hace una torre: va y viene por su lado, y si ve al jugador le apunta el cañón. Devuelve si
    /// dispara.
    fn vigilar(&mut self, segundos: f32, tablero: &Tablero, jugador: Option<Jugador>) -> bool {
        let sabe = self.ve || self.atencion.en_alerta();
        let blanco = self.peligro.filter(|_| sabe && jugador.is_some());
        let (desde, paso) = (self.cuerpo.cabeza(), self.rapidez * segundos);
        let Some(torre) = &mut self.cuerpo.torre else {
            return false;
        };
        torre.patrullar(&mut self.cuerpo.sitio, paso, tablero);
        self.se_mueve = true;
        torre.apuntar(desde, blanco, segundos) && self.ve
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
        self.se_mueve = self.cuerpo.trepando()
            || separacion(antes, self.cuerpo.sitio) > 0.3 * self.rapidez() * segundos;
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
        let ojo = self.cuerpo.cabeza();
        let alerta = self.atencion.en_alerta();
        let vision = self.vision * if alerta { ATENTO } else { 1.0 };
        self.ve = jugador.is_some_and(|j| {
            separacion(j.sitio, self.cuerpo.sitio) <= vision && se_ven(tablero, ojo, j.centro)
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
            // A media pared no se para: se caería.
            let para = !self.tipo.embiste() && !self.cuerpo.trepando();
            if self.ve && para && separacion(blanco, sitio) <= CERCA {
                return None;
            }
            if tablero.recto(sitio, blanco, self.cuerpo.trepa()) {
                self.ruta.clear();
                return (separacion(blanco, sitio) > 0.1).then_some(blanco);
            }
            if self.recalcular <= 0.0 || self.ruta.is_empty() {
                self.recalcular = RECALCULAR;
                self.ruta = self.camino(tablero, blanco);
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
                && tablero.recto(sitio, borde, false)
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
            self.ruta = tablero.refugio(sitio, de, REFUGIO, self.cuerpo.trepa(), vale);
        }
        let estorba = self
            .huyendo()
            .then_some(([peligro[0], peligro[2]], PEGADO * 0.8));
        self.siguiente(tablero, estorba.as_slice())
    }

    /// El camino a un sitio: los que ruedan, trepando por las paredes si así llegan antes.
    fn camino(&self, tablero: &Tablero, destino: [f32; 2]) -> Vec<[f32; 2]> {
        if self.cuerpo.trepa() {
            tablero.camino_trepando(self.cuerpo.sitio, destino)
        } else {
            tablero.camino(self.cuerpo.sitio, destino, |_| true)
        }
    }

    fn ronda(&self, tablero: &Tablero, azar: &mut Azar) -> Vec<[f32; 2]> {
        // Si no encuentra adónde ir, lo intenta otra vez al rato: buscar camino es lento.
        for _ in 0..INTENTOS {
            let destino = [tablero.columnas, tablero.filas].map(|t| azar.parte() * t as f32);
            if tablero.cabe_en(destino) {
                let ruta = self.camino(tablero, destino);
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
            !pasa_por(sitio, self.ruta[*i], estorban)
                && tablero.recto(sitio, self.ruta[*i], self.cuerpo.trepa())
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
