//! Los enemigos: qué tipos hay, qué ven y qué deciden hacer.

use crate::atencion::{Atencion, DUDA};
use crate::config::Config;
use crate::cuerpo::{Cuerpo, ESCALON, Obstaculos};
use crate::mates::*;
use crate::solido::{Forma, Solido};
use crate::tablero::{CUERPO, Tablero};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tipo {
    Tetraedro,
    Hexaedro,
    Octaedro,
    Dodecaedro,
    Estrellado,
    GranEstrellado,
}

pub const TIPOS: [Tipo; 6] = [
    Tipo::Tetraedro,
    Tipo::Hexaedro,
    Tipo::Octaedro,
    Tipo::Dodecaedro,
    Tipo::Estrellado,
    Tipo::GranEstrellado,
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
        }
    }

    fn dispara(self) -> bool {
        self != Self::Tetraedro
    }

    /// Los que buscan al jugador aunque no lo vean.
    pub fn caza(self) -> bool {
        matches!(self, Self::Estrellado | Self::GranEstrellado)
    }

    /// Distancia a la que deja de acercarse.
    fn cerca(self) -> f32 {
        match self {
            Self::Tetraedro => 1.4,
            _ => 2.5,
        }
    }
}

/// Segundos que tarda en reaccionar al ver al jugador.
const REACCION: f32 = 0.6;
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
/// Segundos después de recibir un disparo en los que tiene preferencia para responder.
const RESPUESTA: f32 = 5.0;
/// Un tetraedro: distancias a las que lanza una losa y a las que levanta una barrera,
/// segundos que avisa antes de lanzarla y los que espera después de cada cosa.
const LANZAR: f32 = 2.3;
const LEVANTAR: f32 = 7.0;
const AVISO: f32 = 0.5;
const ENTRE_BARRERAS: f32 = 4.0;

/// Lo que un enemigo hace además de moverse.
pub enum Acto {
    Disparar,
    Levantar,
    Lanzar,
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
    vision: f32,
    /// Segundos entre disparos.
    cadencia: f32,
    /// Centro de la zona que vigila y su radio, si se limita a una.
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
    /// Segundos para el siguiente disparo o barrera.
    espera: f32,
    /// Segundos que faltan para lanzar la losa que está preparando.
    pub aviso: Option<f32>,
    recalcular: f32,
    descanso: f32,
    atascado: f32,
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

/// Reparte los turnos de disparo entre los que ven al jugador. Quien tiene uno lo conserva
/// mientras lo vea; los que quedan libres son para los más cercanos. Los que acaban de recibir un
/// disparo van antes, aunque tengan que quitárselo a otro.
pub fn repartir_turnos(enemigos: &mut [Enemigo], atacantes: usize, jugador: Option<Jugador>) {
    let mut libres = atacantes;
    for e in enemigos.iter_mut() {
        e.turno &= e.ve && libres > 0;
        libres -= e.turno as usize;
    }
    let Some(jugador) = jugador else { return };
    let responde = |e: &Enemigo| e.agredido > 0.0;
    let piden = (enemigos.iter())
        .filter(|e| e.ve && !e.turno && e.tipo.dispara() && responde(e))
        .count();
    let ceden = (enemigos.iter_mut()).filter(|e| e.turno && !responde(e));
    for e in ceden.take(piden.saturating_sub(libres)) {
        e.turno = false;
        libres += 1;
    }
    let mut esperan: Vec<_> = (enemigos.iter_mut())
        .filter(|e| e.ve && !e.turno && e.tipo.dispara())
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
            cuerpo: Cuerpo::new(tipo.solido(), sitio),
            color: clase.color,
            dano: clase.dano,
            rapidez: config.velocidad * (1.0 - clase.lentitud / 100.0),
            vision: config.vision_enemigos,
            cadencia: config.espera_enemigos,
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
            espera: 0.0,
            aviso: None,
            recalcular: 0.0,
            // Cada uno empieza su ronda en un momento, para no calcularlas todas a la vez.
            descanso: (sitio[0] * 0.37 + sitio[1] * 0.61).fract(),
            atascado: 0.0,
        }
    }

    /// Lo cargado que está, de 0 a 1: es lo que brilla. Si espera su turno, poco.
    pub fn brillo(&self) -> f32 {
        if self.ve && self.tipo.dispara() && !self.turno {
            return 0.3;
        }
        let total = if self.tipo == Tipo::Tetraedro {
            ENTRE_BARRERAS
        } else {
            self.cadencia
        };
        1.0 - 0.75 * (self.espera / total).clamp(0.0, 1.0)
    }

    /// Lo formada que está la losa que prepara, de 0 a 1.
    pub fn lista(&self) -> f32 {
        1.0 - self.aviso.unwrap_or(0.0) / AVISO
    }

    /// Le dan con un disparo que ha salido de un sitio. Si no ve quién ha sido, se queda un
    /// tiempo en alerta.
    pub fn recibir(&mut self, origen: V3, alerta: f32) {
        if self.agredido == 0.0 {
            // Responde enseguida, pero solo al primero: si no, dispararía más cuanto más le dan.
            self.espera = self.espera.min(REACCION);
        }
        self.agredido = RESPUESTA;
        if self.ve || self.tipo.caza() || alerta == 0.0 {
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

    #[cfg(test)]
    pub fn ha_visto(&mut self, sitio: [f32; 2]) {
        (self.visto, self.olvido) = (Some(sitio), DUDA);
    }

    /// Deja de buscar al jugador si lo estaba haciendo, aunque se queda con la duda.
    pub fn perder_de_vista(&mut self) {
        if self.ve || self.visto.is_some() || self.aviso.is_some() {
            self.soltar();
        }
    }

    /// Olvida al jugador del todo.
    pub fn olvidar(&mut self) {
        self.soltar();
        self.atencion = Atencion::NINGUNA;
        (self.peligro, self.agredido) = (None, 0.0);
    }

    fn soltar(&mut self) {
        (self.ve, self.visto, self.aviso) = (false, None, None);
        self.ruta.clear();
    }

    pub fn avanzar(
        &mut self,
        segundos: f32,
        tablero: &Tablero,
        jugador: Option<Jugador>,
        otros: &Obstaculos,
        azar: &mut Azar,
    ) -> Option<Acto> {
        self.espera = (self.espera - segundos).max(0.0);
        self.agredido = (self.agredido - segundos).max(0.0);
        self.mirar(segundos, tablero, jugador);
        self.sorprendido = self.atencion.avanzar(segundos, self.ve);
        if self.sorprendido {
            self.cuerpo.brincar(BRINCO);
        }
        self.cuerpo
            .caer(segundos, tablero.tope(self.cuerpo.sitio, CUERPO));

        let destino = if self.aviso.is_some() {
            None
        } else {
            self.decidir(segundos, tablero, jugador, azar)
        };
        let antes = self.cuerpo.sitio;
        if let Some(destino) = destino {
            self.ir(destino, segundos, tablero, otros);
        } else {
            self.cuerpo.solido.asentar(segundos);
        }
        // Si algo no lo deja avanzar un rato, busca otro camino.
        let avanza = separacion(antes, self.cuerpo.sitio) > 0.3 * self.rapidez * segundos;
        self.atascado = if destino.is_none() || avanza {
            0.0
        } else {
            self.atascado + segundos
        };
        if self.atascado > 1.0 {
            self.atascado = 0.0;
            self.ruta.clear();
        }
        self.actuar(segundos, jugador)
    }

    fn mirar(&mut self, segundos: f32, tablero: &Tablero, jugador: Option<Jugador>) {
        let veia = self.ve;
        let centro = self.cuerpo.centro();
        let alerta = self.atencion.en_alerta();
        let vision = self.vision * if alerta { ATENTO } else { 1.0 };
        self.ve = jugador.is_some_and(|j| {
            separacion(j.sitio, self.cuerpo.sitio) <= vision && se_ven(tablero, centro, j.centro)
        });
        if self.ve {
            self.visto = jugador.map(|j| j.sitio);
            self.olvido = DUDA;
            self.peligro = jugador.map(|j| j.centro);
            if !veia {
                self.espera = self.espera.max(REACCION);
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
        azar: &mut Azar,
    ) -> Option<[f32; 2]> {
        let sitio = self.cuerpo.sitio;
        self.recalcular -= segundos;
        if let (false, true, Some(peligro)) = (self.ve, self.atencion.en_alerta(), self.peligro) {
            return self.cubrirse(tablero, peligro);
        }
        if let Some((casa, radio)) = self.zona {
            // Vigila su zona. Si ve al jugador se acerca, pero sin salir de ella.
            if let (true, Some(j)) = (self.ve, jugador) {
                let lejos = separacion(j.sitio, casa).max(0.01);
                let parte = (radio / lejos).min(1.0);
                let borde = [0, 1].map(|i| casa[i] + (j.sitio[i] - casa[i]) * parte);
                let ir = separacion(j.sitio, sitio) > self.tipo.cerca()
                    && separacion(borde, sitio) > 0.2
                    && tablero.recto(sitio, borde);
                return ir.then_some(borde);
            }
        } else {
            let blanco = if self.tipo.caza() || self.ve {
                jugador.map(|j| j.sitio)
            } else {
                self.visto
            };
            if let Some(blanco) = blanco {
                if self.ve && separacion(blanco, sitio) <= self.tipo.cerca() {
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
                return self.siguiente(tablero);
            }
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
        self.siguiente(tablero)
    }

    /// Va a donde no lo vean desde el peligro, y se queda ahí.
    fn cubrirse(&mut self, tablero: &Tablero, peligro: V3) -> Option<[f32; 2]> {
        let alto = self.cuerpo.solido.altura();
        // El cuerpo entero: el centro y los dos lados.
        let oculto = |[x, z]: [f32; 2], pies: f32| {
            let (dx, dz) = (x - peligro[0], z - peligro[2]);
            let lejos = dx.hypot(dz).max(1e-3);
            [0.0, CUERPO, -CUERPO].into_iter().all(|lado| {
                let punto = [x - dz / lejos * lado, pies + alto, z + dx / lejos * lado];
                !se_ven(tablero, peligro, punto)
            })
        };
        let sitio = self.cuerpo.sitio;
        if oculto(sitio, self.cuerpo.pies) {
            self.ruta.clear();
            return None;
        }
        if self.ruta.is_empty() && self.recalcular <= 0.0 {
            self.recalcular = RECALCULAR;
            let de = [peligro[0], peligro[2]];
            self.ruta = tablero.refugio(sitio, de, REFUGIO, |p| oculto(p, tablero.tope(p, CUERPO)));
        }
        self.siguiente(tablero)
    }

    fn ronda(&self, tablero: &Tablero, azar: &mut Azar) -> Vec<[f32; 2]> {
        let dentro =
            |p: [f32; 2]| (self.zona).is_none_or(|(casa, radio)| separacion(p, casa) <= radio);
        // Si salió de su zona para cubrirse, tiene que poder volver.
        let fuera = !dentro(self.cuerpo.sitio);
        // Si no encuentra adónde ir, lo intenta otra vez al rato: buscar camino es lento.
        for _ in 0..INTENTOS {
            let destino = match self.zona {
                Some((casa, radio)) => casa.map(|c| c + (azar.parte() * 2.0 - 1.0) * radio),
                None => [tablero.columnas, tablero.filas].map(|total| azar.parte() * total as f32),
            };
            if dentro(destino) && tablero.cabe_en(destino) {
                let ruta = tablero.camino(self.cuerpo.sitio, destino, |p| fuera || dentro(p));
                if !ruta.is_empty() {
                    return ruta;
                }
            }
        }
        Vec::new()
    }

    /// El punto más avanzado de la ruta al que se puede ir en línea recta.
    fn siguiente(&mut self, tablero: &Tablero) -> Option<[f32; 2]> {
        let sitio = self.cuerpo.sitio;
        let vista = self.ruta.len().min(12);
        let directo = (0..vista)
            .rev()
            .find(|i| tablero.recto(sitio, self.ruta[*i]));
        self.ruta.drain(..directo.unwrap_or(0));
        if separacion(*self.ruta.first()?, sitio) < 0.1 {
            self.ruta.remove(0);
        }
        self.ruta.first().copied()
    }

    fn ir(&mut self, destino: [f32; 2], segundos: f32, tablero: &Tablero, otros: &Obstaculos) {
        let falta = separacion(destino, self.cuerpo.sitio).max(1e-4);
        let distancia = (self.rapidez * segundos).min(falta);
        let rumbo = [0, 1].map(|i| (destino[i] - self.cuerpo.sitio[i]) / falta);
        // Salta lo que se puede saltar. Las cuestas suben menos que un escalón.
        let delante = [0, 1].map(|i| self.cuerpo.sitio[i] + rumbo[i] * 0.05);
        let sube = tablero.tope(delante, CUERPO) - self.cuerpo.pies;
        if sube > ESCALON && sube <= tablero.altura_obstaculo + 1e-4 {
            self.cuerpo.saltar();
        }
        let tope = |sitio| tablero.tope_enemigo(sitio);
        (self.cuerpo).mover(rumbo.map(|c| c * distancia), segundos, tope, otros);
    }

    fn actuar(&mut self, segundos: f32, jugador: Option<Jugador>) -> Option<Acto> {
        let distancia = largo(resta(jugador?.centro, self.cuerpo.centro()));
        if self.tipo.dispara() {
            if self.turno && self.ve && self.espera == 0.0 {
                self.espera = self.cadencia;
                return Some(Acto::Disparar);
            }
            return None;
        }
        if let Some(aviso) = &mut self.aviso {
            *aviso -= segundos;
            if *aviso <= 0.0 {
                self.aviso = None;
                self.espera = ENTRE_BARRERAS;
                return Some(Acto::Lanzar);
            }
        } else if self.ve && self.espera == 0.0 {
            if distancia <= LANZAR {
                self.aviso = Some(AVISO);
            } else if distancia <= LEVANTAR {
                self.espera = ENTRE_BARRERAS;
                return Some(Acto::Levantar);
            }
        }
        None
    }
}
