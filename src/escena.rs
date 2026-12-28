//! Cámara y dibujo en 3D con OpenGL.

use crate::armas::{Arma, Premio};
use crate::atencion::{Atencion, Senal};
use crate::config::Config;
use crate::cuerpo::Cuerpo;
use crate::enemigos::{Enemigo, se_ven};
use crate::huella::Ventana;
use crate::jefe::Jefe;
use crate::mates::*;
use crate::mundo::{self, ALTURA_DIANA, Mira, Mundo, RADIO, RADIO_DIANA};
use crate::tablero::{Cuadro, Tablero};
use crate::torre::{CABEZA, CANON, Torre};
use eframe::egui::{self, Pos2, Rect, vec2};
use eframe::egui_glow::{CallbackFn, ShaderVersion};
use eframe::glow::{self, HasContext};
use std::sync::{Arc, Mutex};

/// Grados que se ven en vertical, como poco y como mucho. Con menos, la mira se saldría de la
/// ventana; con más, los bordes se deforman demasiado.
pub const APERTURA_MIN: f32 = 55.0;
pub const APERTURA_MAX: f32 = 100.0;
/// Grados que cambia con cada paso de la rueda, y rapidez con la que llega a ellos.
const PASO_RUEDA: f32 = 5.0;
const ABRIR: f32 = 12.0;
/// Radianes que mira la cámara hacia abajo si no se apunta muy arriba, y huecos a los que sigue al icosaedro.
const INCLINACION: f32 = 0.32;
const DISTANCIA: f32 = 4.5;
/// Lo más que se acerca para que un muro no lo tape.
const CERCA: f32 = 1.2;
/// Altura sobre el centro del icosaedro del punto al que mira.
const ENCIMA: f32 = 0.55;
/// Rapidez con la que la cámara se pone detrás de la mira, y lo más que se separa de ella.
const ALCANZAR: f32 = 7.0;
const SEPARACION: f32 = 0.35;
/// Radianes sobre el horizonte hasta los que baja y sube la mira: casi en vertical los dos.
const ALZA_MIN: f32 = -1.3;
const ALZA_MAX: f32 = 1.55;
/// Lo que sube la mira sobre el centro de la ventana antes de que la cámara suba con ella.
const HOLGURA: f32 = 0.4;
/// Alza por debajo de la cual la cámara se va poniendo encima, y cuánto más deprisa que la
/// mira: así la mira queda siempre por delante del icosaedro.
const PICADO: f32 = -0.41;
const RITMO_PICADO: f32 = 1.2;
/// Lo más que baja la cámara al mirar hacia arriba, para no meterse en el suelo.
const ORBITA_MIN: f32 = -0.05;
const LEJOS: f32 = 200.0;

/// La mira y la cámara que la sigue por detrás del icosaedro.
pub struct Camara {
    /// Hacia dónde apunta la mira, en horizontal: es el frente del icosaedro.
    pub frente: f32,
    /// Ángulo de la mira sobre el horizonte.
    alza: f32,
    /// Hacia dónde mira la cámara, que llega un poco después.
    giro: f32,
    distancia: f32,
    ojo: V3,
    /// Grados que se ven en vertical, y los que se han pedido con la rueda.
    apertura: f32,
    pedida: f32,
}

impl Camara {
    pub fn new(apertura: f32) -> Self {
        Self {
            apertura,
            pedida: apertura,
            frente: 0.0,
            alza: -0.15,
            giro: 0.0,
            distancia: DISTANCIA,
            ojo: [0.0; 3],
        }
    }

    /// Mueve la mira con el ratón, en píxeles.
    pub fn apuntar(&mut self, raton: egui::Vec2, sensibilidad: f32) {
        let giro = raton * 0.0022 * sensibilidad;
        self.frente += giro.x;
        self.alza = (self.alza - giro.y).clamp(ALZA_MIN, ALZA_MAX);
    }

    /// Abre o cierra lo que se ve, en pasos de la rueda: hacia arriba se cierra.
    pub fn abrir(&mut self, pasos: f32) {
        self.pedida = (self.pedida - pasos * PASO_RUEDA).clamp(APERTURA_MIN, APERTURA_MAX);
    }

    /// Grados que se ven en vertical, sin contar lo que falte por abrir o cerrar.
    pub fn apertura_pedida(&self) -> f32 {
        self.pedida
    }

    /// Tangente de medio ángulo de visión en vertical.
    fn tangente(&self) -> f32 {
        (self.apertura.to_radians() / 2.0).tan()
    }

    /// Se coloca detrás del icosaedro sin meterse en los muros.
    pub fn seguir(&mut self, centro: V3, tablero: &Tablero, segundos: f32) {
        self.apertura = self.pedida + (self.apertura - self.pedida) * (-ABRIR * segundos).exp();
        let falta = self.frente - self.giro;
        let queda = (falta * (-ALCANZAR * segundos).exp()).clamp(-SEPARACION, SEPARACION);
        self.giro = self.frente - queda;
        let objetivo = suma(centro, [0.0, ENCIMA, 0.0]);
        let atras = por(self.direccion(-self.inclinacion().max(ORBITA_MIN)), -1.0);
        // Nunca se mete en un muro. Si uno tapa al icosaedro, se acerca hasta que se vea, pero
        // sin saltos.
        // Al mirar al cielo se acerca, para que el disparo salga casi desde la vista.
        let arriba = ((self.alza - HOLGURA) / (ALZA_MAX - HOLGURA)).max(0.0);
        let distancia = DISTANCIA * (1.0 - 0.7 * arriba);
        let cabe = mundo::despejado(tablero, objetivo, atras, distancia);
        let se_ve = |d: f32| {
            let hasta = resta(suma(objetivo, por(atras, d)), centro);
            mundo::despejado(tablero, centro, unitario(hasta), largo(hasta)) >= largo(hasta)
        };
        let mut buena = cabe;
        while buena > CERCA && !se_ve(buena) {
            buena -= 0.1;
        }
        let queda = (self.distancia - buena) * (-ALCANZAR * segundos).exp();
        self.distancia = (buena + queda).min(cabe);
        self.ojo = suma(objetivo, por(atras, self.distancia));
    }

    /// Radianes que mira hacia abajo la cámara, que acompaña a la mira.
    fn inclinacion(&self) -> f32 {
        INCLINACION.min(HOLGURA - self.alza) + RITMO_PICADO * (PICADO - self.alza).max(0.0)
    }

    /// Hacia donde mira la cámara, con otro ángulo sobre el horizonte.
    fn direccion(&self, alza: f32) -> V3 {
        let ([x, z], (s, c)) = (mundo::hacia(self.giro), alza.sin_cos());
        [x * c, s, z * c]
    }

    /// Derecha, arriba y adelante.
    fn ejes(&self) -> [V3; 3] {
        let [x, z] = mundo::hacia(self.giro);
        let adelante = self.direccion(-self.inclinacion());
        let derecha = [-z, 0.0, x];
        [derecha, vectorial(derecha, adelante), adelante]
    }

    /// Dirección de la mira.
    fn rayo(&self) -> V3 {
        let ([x, z], (s, c)) = (mundo::hacia(self.frente), self.alza.sin_cos());
        [x * c, s, z * c]
    }

    /// La línea de la mira, hasta lo que se ve en ella.
    pub fn mira_en(&self, mundo: &Mundo) -> Mira {
        let (ojo, rayo) = (self.ojo, self.rayo());
        // Lo que hay entre la cámara y el icosaedro no cuenta: dispararía hacia atrás.
        let ([x, z], hueco) = (mundo::hacia(self.frente), resta(mundo.centro(), ojo));
        let mut hasta = (hueco[0] * x + hueco[2] * z + 0.35) / self.alza.cos();
        while hasta < LEJOS {
            let punto = suma(ojo, por(rayo, hasta));
            if mundo.hay_algo(punto) {
                return Mira { ojo, rayo, hasta };
            }
            hasta += 0.04;
        }
        Mira {
            ojo,
            rayo,
            hasta: f32::INFINITY,
        }
    }

    /// Punto de la ventana donde se ve un punto de la escena que está delante.
    pub fn proyectar(&self, zona: Rect, punto: V3) -> Pos2 {
        let v = resta(punto, self.ojo);
        let [x, y, z] = self.ejes().map(|eje| escalar(eje, v));
        let escala = zona.height() / 2.0 / self.tangente() / z;
        zona.center() + vec2(x, -y) * escala
    }

    pub fn mira(&self, zona: Rect) -> Pos2 {
        self.proyectar(zona, suma(self.ojo, self.rayo()))
    }

    /// Matriz por columnas, como la espera OpenGL.
    fn matriz(&self, aspecto: f32) -> [f32; 16] {
        let [derecha, arriba, adelante] = self.ejes();
        // Con la vista muy abierta, las esquinas llegan casi a los muros de al lado.
        let cerca = 0.03;
        let a = (LEJOS + cerca) / (LEJOS - cerca);
        let b = -2.0 * LEJOS * cerca / (LEJOS - cerca);
        let filas = [
            (por(derecha, 1.0 / self.tangente() / aspecto), 0.0),
            (por(arriba, 1.0 / self.tangente()), 0.0),
            (por(adelante, a), b),
            (adelante, 0.0),
        ];
        let mut m = [0.0; 16];
        for (f, (eje, extra)) in filas.into_iter().enumerate() {
            for c in 0..3 {
                m[c * 4 + f] = eje[c];
            }
            m[12 + f] = extra - escalar(eje, self.ojo);
        }
        m
    }
}

/// Vértices: posición (3), normal (3), color y opacidad (4), y un extra (3) que depende
/// del modo del shader.
#[derive(Default)]
struct Malla(Vec<f32>);

const PARTES: [i32; 4] = [3, 3, 4, 3];
const POR_VERTICE: usize = 13;
/// Dónde va la opacidad de un vértice.
const OPACIDAD: usize = 9;

/// Qué tipo de superficie es, en el extra de la malla sólida.
const LISA: V3 = [0.0; 3];
const SUELO: V3 = [1.0, 0.0, 0.0];
const PROPIA: V3 = [0.0, 1.0, 0.0];
/// Lo que miden de ancho las franjas de la zona segura, y los huecos que hay entre ellas.
const FRANJA: f32 = 0.32;

/// En el cristal, lo lejos que está cada esquina de los tres lados: los bordes se marcan.
const ESQUINAS: [V3; 3] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
/// Lo mismo, si solo es un borde el lado que no toca a la primera esquina.
const BORDE: [V3; 3] = [[1.0; 3], [0.0, 1.0, 1.0], [0.0, 1.0, 1.0]];
/// El cañón de las torres, siempre rojo para que se vea a quién apunta.
const COLOR_CANON: V3 = [0.95, 0.35, 0.25];
/// Se suma al brillo de una cara que se ha perdido: se pinta oscura.
const PERDIDA: f32 = 2.0;
/// En las torres, en vez del daño: lo que es macizo, y los filos, que no tienen sombra.
const MACIZO: f32 = 2.0;
const FILOS: f32 = 3.0;

fn rgb(color: u32) -> V3 {
    let [_, r, g, b] = color.to_be_bytes().map(|c| c as f32 / 255.0);
    [r, g, b]
}

impl Malla {
    fn vertice(&mut self, sitio: V3, normal: V3, [r, g, b]: V3, opacidad: f32, extra: V3) {
        self.0.extend(sitio);
        self.0.extend(normal);
        self.0.extend([r, g, b, opacidad]);
        self.0.extend(extra);
    }

    fn triangulo(&mut self, cara: [V3; 3], color: V3, opacidad: f32, extra: [V3; 3]) {
        let normal = unitario(vectorial(resta(cara[1], cara[0]), resta(cara[2], cara[0])));
        for (sitio, extra) in cara.into_iter().zip(extra) {
            self.vertice(sitio, normal, color, opacidad, extra);
        }
    }

    fn cara(&mut self, esquina: V3, u: V3, v: V3, color: V3, extra: V3) {
        let [a, b, c, d] = [
            esquina,
            suma(esquina, u),
            suma(esquina, suma(u, v)),
            suma(esquina, v),
        ];
        for cara in [[a, b, c], [a, c, d]] {
            self.triangulo(cara, color, 1.0, [extra; 3]);
        }
    }

    /// Los cuatro lados de una caja y, si se pide, la tapa.
    fn caja(&mut self, min: V3, max: V3, color: V3, tapa: Option<V3>) {
        let [dx, dy, dz] = resta(max, min);
        let (x, y, z) = ([dx, 0.0, 0.0], [0.0, dy, 0.0], [0.0, 0.0, dz]);
        self.cara(min, z, y, color, LISA);
        self.cara(suma(min, suma(x, z)), por(z, -1.0), y, color, LISA);
        self.cara(suma(min, x), por(x, -1.0), y, color, LISA);
        self.cara(suma(min, z), x, y, color, LISA);
        if let Some(extra) = tapa {
            self.cara(suma(min, suma(y, z)), x, por(z, -1.0), color, extra);
        }
    }

    /// Como una caja, pero con la tapa en cuesta: la altura de cada esquina va aparte.
    fn cuna(&mut self, min: [f32; 2], max: [f32; 2], altura: impl Fn([f32; 2]) -> f32, color: V3) {
        let esquinas = [min, [min[0], max[1]], max, [max[0], min[1]]];
        let abajo = esquinas.map(|[x, z]| [x, 0.0, z]);
        let arriba = esquinas.map(|[x, z]| [x, altura([x, z]), z]);
        let mut poner = |cara: [V3; 3], extra: V3| {
            // En el arranque de la cuesta los lados no tienen altura.
            let normal = vectorial(resta(cara[1], cara[0]), resta(cara[2], cara[0]));
            if largo(normal) > 1e-6 {
                self.triangulo(cara, color, 1.0, [extra; 3]);
            }
        };
        for i in 0..4 {
            let j = (i + 1) % 4;
            poner([abajo[i], abajo[j], arriba[j]], LISA);
            poner([abajo[i], arriba[j], arriba[i]], LISA);
        }
        poner([arriba[0], arriba[1], arriba[2]], SUELO);
        poner([arriba[0], arriba[2], arriba[3]], SUELO);
    }

    /// Mancha de luz alargada entre dos puntos.
    fn estela(&mut self, camara: &Camara, a: V3, b: V3, medio: f32, color: V3, fuerza: f32) {
        let [_, _, adelante] = camara.ejes();
        let lado = vectorial(resta(b, a), adelante);
        let lado = por(lado, medio / largo(lado).max(1e-6));
        let esquinas = [
            (a, -1.0, [-1.0, -1.0]),
            (a, 1.0, [1.0, -1.0]),
            (b, 1.0, [1.0, 1.0]),
            (b, -1.0, [-1.0, 1.0]),
        ];
        for i in [0, 1, 2, 0, 2, 3] {
            let (punto, signo, [x, y]) = esquinas[i];
            let sitio = suma(punto, por(lado, signo));
            self.vertice(sitio, adelante, color, fuerza, [x, y, 0.1]);
        }
    }

    /// Mancha de luz redonda que siempre mira a la cámara.
    fn halo(&mut self, camara: &Camara, centro: V3, radio: f32, color: V3, fuerza: f32) {
        let [derecha, arriba, adelante] = camara.ejes();
        let esquinas = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]];
        for i in [0, 1, 2, 0, 2, 3] {
            let [x, y]: [f32; 2] = esquinas[i];
            let sitio = suma(
                centro,
                suma(por(derecha, x * radio), por(arriba, y * radio)),
            );
            self.vertice(sitio, adelante, color, fuerza, [x, y, radio * 1.8]);
        }
    }
}

/// Todo lo que no se mueve: el suelo, su borde, los muros y los obstáculos.
fn malla_tablero(config: &Config, tablero: &Tablero) -> Malla {
    let mut malla = Malla::default();
    let (ancho, largo) = (tablero.columnas as f32, tablero.filas as f32);
    malla.caja(
        [0.0, -0.3, 0.0],
        [ancho, 0.0, largo],
        rgb(config.color_suelo),
        Some(SUELO),
    );

    // Junta los cuadros iguales en rectángulos: primero a lo ancho y luego hacia abajo.
    let (w, h) = (tablero.ancho(), tablero.largo());
    let mut hechos = vec![false; w * h];
    let d = tablero.divisiones as f32;
    for z in 0..h {
        for x in 0..w {
            let cuadro = tablero.cuadro(x, z);
            let libre = |hechos: &[bool], c: usize, f: usize| {
                tablero.cuadro(c, f) == cuadro && !hechos[f * w + c]
            };
            // Las rampas van aparte.
            if matches!(cuadro, Cuadro::Libre | Cuadro::Rampa(_)) || hechos[z * w + x] {
                continue;
            }
            let c = (x..w).find(|c| !libre(&hechos, *c, z)).unwrap_or(w);
            let f = (z..h)
                .find(|f| (x..c).any(|c| !libre(&hechos, c, *f)))
                .unwrap_or(h);
            for fila in z..f {
                hechos[fila * w + x..fila * w + c].fill(true);
            }
            let color = match cuadro {
                Cuadro::Muro => config.color_muros,
                Cuadro::Bloque => config.color_bloques,
                _ => config.color_obstaculos,
            };
            let (min, max) = (
                [x as f32 / d, 0.0, z as f32 / d],
                [
                    c as f32 / d,
                    tablero.altura_de(cuadro, [0.0; 2]),
                    f as f32 / d,
                ],
            );
            // Por encima de un bloque se anda: lleva la cuadrícula, como el suelo.
            let tapa = if cuadro == Cuadro::Bloque {
                SUELO
            } else {
                LISA
            };
            malla.caja(min, max, rgb(color), Some(tapa));
        }
    }
    for rampa in tablero.rampas() {
        // La cuesta y el rellano.
        let (mut antes, mut despues) = (*rampa, *rampa);
        if rampa.crece {
            antes.max[rampa.eje] = rampa.rellano();
            despues.min[rampa.eje] = rampa.rellano();
        } else {
            antes.min[rampa.eje] = rampa.rellano();
            despues.max[rampa.eje] = rampa.rellano();
        }
        for trozo in [antes, despues] {
            malla.cuna(
                trozo.min,
                trozo.max,
                |sitio| rampa.altura(sitio),
                rgb(config.color_bloques),
            );
        }
    }
    malla
}

/// Las piezas de lo que da una ayuda: el centro y los medios lados de cada caja, y si es del
/// color del premio o de metal. Los cañones apuntan hacia -z.
fn piezas(premio: Premio) -> &'static [([f32; 3], [f32; 3], bool)] {
    match premio {
        // Una cruz.
        Premio::Salud => &[
            ([0.0, 0.0, 0.0], [0.11, 0.34, 0.11], true),
            ([-0.225, 0.0, 0.0], [0.115, 0.11, 0.11], true),
            ([0.225, 0.0, 0.0], [0.115, 0.11, 0.11], true),
        ],
        Premio::Arma(Arma::Normal) => &[([0.0, 0.0, 0.0], [0.08, 0.08, 0.35], true)],
        // Tres cañones finos en un cuerpo, con su cargador.
        Premio::Arma(Arma::Rapida) => &[
            ([0.0, 0.0, 0.2], [0.13, 0.11, 0.2], false),
            ([-0.08, 0.04, -0.2], [0.03, 0.03, 0.2], true),
            ([0.08, 0.04, -0.2], [0.03, 0.03, 0.2], true),
            ([0.0, -0.05, -0.2], [0.03, 0.03, 0.2], true),
            ([0.0, -0.21, 0.18], [0.05, 0.1, 0.09], true),
        ],
        // Un mango con tres puntas, de pie.
        Premio::Arma(Arma::Tridente) => &[
            ([0.0, -0.22, 0.0], [0.05, 0.17, 0.05], false),
            ([0.0, 0.0, 0.0], [0.3, 0.05, 0.06], false),
            ([-0.25, 0.2, 0.0], [0.05, 0.15, 0.05], true),
            ([0.0, 0.25, 0.0], [0.05, 0.2, 0.05], true),
            ([0.25, 0.2, 0.0], [0.05, 0.15, 0.05], true),
        ],
        // Un tubo grueso con la boca más ancha.
        Premio::Arma(Arma::Canon) => &[
            ([0.0, 0.0, 0.05], [0.13, 0.13, 0.27], false),
            ([0.0, 0.0, -0.3], [0.2, 0.2, 0.08], true),
            ([0.0, 0.0, 0.36], [0.17, 0.17, 0.04], true),
            ([0.0, -0.21, 0.1], [0.05, 0.08, 0.07], false),
        ],
    }
}

/// Una ayuda ya abierta, flotando y dando vueltas.
fn poner_premio(malla: &mut Malla, premio: Premio, color: V3, centro: V3, giro: Giro) {
    for (sitio, medios, vivo) in piezas(premio) {
        let color = if *vivo { color } else { [0.42, 0.45, 0.52] };
        let sitio = suma(centro, giro.girar(*sitio));
        let lados = [0, 1, 2].map(|i| por(giro.girar(ESQUINAS[i]), medios[i]));
        poner_caja(malla, sitio, lados, color);
    }
}

/// Una caja dada por su centro y sus medios lados, con un tono en cada par de caras: con luz
/// propia, si no, no se distinguirían.
fn poner_caja(malla: &mut Malla, centro: V3, lados: [V3; 3], color: V3) {
    for i in 0..3 {
        for signo in [1.0, -1.0] {
            let (u, v) = (por(lados[(i + 1) % 3], signo), lados[(i + 2) % 3]);
            let fuera = suma(centro, por(lados[i], signo));
            let esquina = resta(resta(fuera, u), v);
            let tono = [0.72, 1.0, 0.86][i];
            malla.cara(esquina, por(u, 2.0), por(v, 2.0), por(color, tono), PROPIA);
        }
    }
}

fn color_senal(senal: Senal) -> V3 {
    match senal {
        Senal::Descubre => [1.0; 3],
        Senal::Ataca => [1.0, 0.13, 0.10],
        Senal::Busca => [0.16, 0.52, 1.0],
        Senal::Alerta => [1.0, 0.78, 0.05],
    }
}

/// El tamaño de una señal: aparece de golpe, crece un poco de más y vuelve al suyo, y se encoge
/// al irse.
fn aparicion(hace: f32, queda: f32) -> f32 {
    let entra = (hace / 0.12).min(1.0);
    let rebote = 0.35 * (1.0 - ((hace - 0.12) / 0.15).clamp(0.0, 1.0));
    entra * (1.0 + rebote * entra) * (queda / 0.15).min(1.0)
}

/// La derecha, el arriba y el frente de algo que está de pie mirando a la cámara.
fn de_cara(sitio: V3, ojo: V3) -> [V3; 3] {
    let [x, _, z] = resta(ojo, sitio);
    let lejos = x.hypot(z).max(1e-3);
    let frente = [x / lejos, 0.0, z / lejos];
    [vectorial([0.0, 1.0, 0.0], frente), [0.0, 1.0, 0.0], frente]
}

/// Uno de los rayos de la descarga: una línea quebrada que se afina hacia la punta.
struct Rayo {
    puntos: Vec<V3>,
    /// Lo claro que es cada punto, de 1 a 0, que es el color del icosaedro.
    claro: Vec<f32>,
}

/// Un número de -1 a 1 que solo depende de la semilla y de cuál se pide.
fn suerte(semilla: u32, cual: u32) -> f32 {
    let semilla = semilla.wrapping_add(cual);
    let mut n = semilla.wrapping_mul(0x9E37_79B9) ^ 0x5BD1_E995;
    n = (n ^ (n >> 15)).wrapping_mul(0x85EB_CA6B);
    n = (n ^ (n >> 13)).wrapping_mul(0xC2B2_AE35);
    n ^= n >> 16;
    (n >> 8) as f32 / (1 << 23) as f32 - 1.0
}

/// Los rayos que echa el icosaedro cuando va más despacio: unos salen del centro hacia fuera y
/// otros le recorren el cuerpo. En cada chispazo son distintos, y ninguno baja del suelo.
fn descarga(centro: V3, reloj: f32) -> Vec<Rayo> {
    const CHISPAZOS: f32 = 16.0;
    const RECTOS: u32 = 8;
    const ARCOS: u32 = 5;
    const TRAMOS: u32 = 8;
    let sobre_el_suelo = |[x, y, z]: V3| [x, y.max(0.01), z];
    let paso = (reloj * CHISPAZOS) as u32;
    let mut rayos = Vec::new();
    for i in 0..RECTOS {
        let semilla = paso.wrapping_mul(977).wrapping_add(i * 131);
        // Repartidos por toda la esfera, con algo de azar.
        let y = 1.0 - 2.0 * (i as f32 + 0.5) / RECTOS as f32 + 0.12 * suerte(semilla, 0);
        let y = y.clamp(-1.0, 1.0);
        let (s, c) = (i as f32 * 2.4 + paso as f32 * 1.7 + 0.4 * suerte(semilla, 1)).sin_cos();
        let plano = (1.0 - y * y).sqrt();
        let rumbo = [plano * c, y, plano * s];
        let largo = RADIO * 1.5 * (0.88 + 0.2 * suerte(semilla, 2));
        let [u, v] = alrededor(rumbo);
        let puntos = (0..=TRAMOS).map(|k| {
            let parte = k as f32 / TRAMOS as f32;
            let tuerce = RADIO * 0.22 * (parte * 4.0).min(1.0);
            let lado = suma(
                por(u, tuerce * suerte(semilla, 10 + 2 * k)),
                por(v, tuerce * suerte(semilla, 11 + 2 * k)),
            );
            sobre_el_suelo(suma(centro, suma(por(rumbo, largo * parte), lado)))
        });
        rayos.push(Rayo {
            puntos: puntos.collect(),
            // Claro al salir del cuerpo, y en la punta no.
            claro: (0..=TRAMOS)
                .map(|k| ((0.95 - k as f32 / TRAMOS as f32) / 0.4).clamp(0.0, 1.0))
                .collect(),
        });
    }
    for i in 0..ARCOS {
        let semilla = paso.wrapping_mul(613).wrapping_add(i * 97 + 7000);
        let eje = [0, 1, 2].map(|k| suerte(semilla, k));
        let eje = unitario(suma(eje, [0.0, 0.0, 0.01]));
        let [u, v] = alrededor(eje);
        let desde = suerte(semilla, 3) * std::f32::consts::PI;
        let puntos = (0..=TRAMOS + 1).map(|k| {
            let (s, c) = (desde + k as f32 * 0.2).sin_cos();
            let lado = por(eje, 0.15 * suerte(semilla, 70 + k));
            let rumbo = unitario(suma(suma(por(u, c), por(v, s)), lado));
            let radio = RADIO * (1.12 + 0.13 * suerte(semilla, 50 + k));
            sobre_el_suelo(suma(centro, por(rumbo, radio)))
        });
        rayos.push(Rayo {
            puntos: puntos.collect(),
            // Claro en medio, y en las dos puntas no.
            claro: (0..=TRAMOS + 1)
                .map(|k| (2.0 * k as f32 / (TRAMOS + 1) as f32 - 1.0).abs())
                .map(|lejos| (1.2 - lejos * 1.3).clamp(0.0, 1.0))
                .collect(),
        });
    }
    rayos
}

/// Cuánto se ve la descarga: sale de golpe y se apaga al irse.
fn fuerza_descarga((hace, queda): (f32, f32)) -> f32 {
    (hace / 0.05).min(1.0) * (queda / 0.25).min(1.0)
}

/// Un trozo recto de un rayo, ya recortado: cada punta con lo clara que es.
struct Tramo {
    puntas: [(V3, f32); 2],
    /// Lo que le queda de grueso y de luz, de 1 a casi un tercio.
    resto: f32,
}

/// Lo que se ve de la descarga: solo lo que asoma alrededor del cuerpo, que queda limpio.
fn tramos(centro: V3, ojo: V3, reloj: f32) -> Vec<Tramo> {
    let mirada = unitario(resta(centro, ojo));
    let tapado = |punto: V3| {
        let d = resta(punto, centro);
        largo(resta(d, por(mirada, escalar(d, mirada)))) < RADIO * 0.93
    };
    let entre = |a: (V3, f32), b: (V3, f32), parte: f32| {
        let sitio = suma(a.0, por(resta(b.0, a.0), parte));
        (sitio, a.1 + (b.1 - a.1) * parte)
    };
    let mut tramos = Vec::new();
    for rayo in descarga(centro, reloj) {
        let cuantos = rayo.puntos.len() as f32;
        let puntos: Vec<_> = rayo.puntos.into_iter().zip(rayo.claro).collect();
        for (k, par) in puntos.windows(2).enumerate() {
            let puntas = match [tapado(par[0].0), tapado(par[1].0)] {
                [true, true] => continue,
                [false, false] => [par[0], par[1]],
                [dentro, _] => {
                    // Cruza el borde del cuerpo: empieza justo ahí.
                    let (mut a, b) = if dentro {
                        (par[0], par[1])
                    } else {
                        (par[1], par[0])
                    };
                    let mut fuera = b;
                    for _ in 0..8 {
                        let medio = entre(a, fuera, 0.5);
                        if tapado(medio.0) {
                            a = medio;
                        } else {
                            fuera = medio;
                        }
                    }
                    [fuera, b]
                }
            };
            let resto = 1.0 - 0.65 * k as f32 / cuantos;
            tramos.push(Tramo { puntas, resto });
        }
    }
    tramos
}

/// Lo que hay del centro de un tramo a su borde, de cara a la cámara.
fn costado(tramo: &Tramo, camara: &Camara, medio: f32) -> V3 {
    let [(a, _), (b, _)] = tramo.puntas;
    let lado = vectorial(resta(b, a), camara.ejes()[2]);
    por(lado, medio * tramo.resto / largo(lado).max(1e-6))
}

/// Los rayos en sí, de color sólido: solo con luz no se distinguirían sobre un suelo claro.
fn malla_descarga(mundo: &Mundo, camara: &Camara, color: V3) -> Malla {
    let blanco = [1.0; 3];
    let mut malla = Malla::default();
    let Some(tiempos) = mundo.frenado() else {
        return malla;
    };
    // Más gruesos cuanto más lo frenan.
    let medio = (0.007 + 0.013 * mundo.lentitud()) * fuerza_descarga(tiempos);
    for tramo in tramos(mundo.centro(), camara.ojo, mundo.reloj) {
        let lado = costado(&tramo, camara, medio);
        let [a, b] = tramo.puntas;
        for ((sitio, claro), signo) in [
            (a, -1.0),
            (a, 1.0),
            (b, 1.0),
            (a, -1.0),
            (b, 1.0),
            (b, -1.0),
        ] {
            let color = suma(por(color, 1.0 - 0.45 * claro), por(blanco, 0.45 * claro));
            let sitio = suma(sitio, por(lado, signo));
            malla.vertice(sitio, [0.0, 1.0, 0.0], color, 1.0, PROPIA);
        }
    }
    malla
}

/// El resplandor de la descarga.
fn alumbrar_descarga(malla: &mut Malla, camara: &Camara, mundo: &Mundo, color: V3, fuerza: f32) {
    malla.halo(camara, mundo.centro(), RADIO * 2.4, color, 0.45 * fuerza);
    let adelante = camara.ejes()[2];
    for tramo in tramos(mundo.centro(), camara.ojo, mundo.reloj) {
        let lado = costado(&tramo, camara, 0.05);
        let [(a, _), (b, _)] = tramo.puntas;
        for (sitio, signo) in [
            (a, -1.0),
            (a, 1.0),
            (b, 1.0),
            (a, -1.0),
            (b, 1.0),
            (b, -1.0),
        ] {
            let sitio = suma(sitio, por(lado, signo));
            let brillo = 0.35 * fuerza * tramo.resto;
            malla.vertice(sitio, adelante, color, brillo, [signo, 0.0, 0.02]);
        }
    }
}

/// La señal de un enemigo, de pie en un sitio.
fn poner_senal(malla: &mut Malla, atencion: &Atencion, base: V3, ojo: V3, tamano: f32) {
    let Some((senal, hace, queda)) = atencion.senal() else {
        return;
    };
    let escala = tamano * aparicion(hace, queda);
    if escala <= 0.0 {
        return;
    }
    let base = suma(base, [0.0, 0.05 * tamano * (hace * 3.0).sin(), 0.0]);
    let color = color_senal(senal);
    if senal == Senal::Busca {
        // De cara a la cámara: girando no se leerían.
        let [derecha, _, frente] = de_cara(base, ojo);
        let (cerca, medio) = (por(derecha, 0.19 * escala), [0.0, 0.31 * escala, 0.0]);
        let ejes = [derecha, [0.0, 1.0, 0.0], frente].map(|e| por(e, escala));
        // La de abrir es la misma, cabeza abajo.
        let vuelta = [por(ejes[0], -1.0), por(ejes[1], -1.0), ejes[2]];
        poner_interrogacion(malla, suma(resta(base, cerca), medio), vuelta, color);
        poner_interrogacion(malla, suma(suma(base, cerca), medio), ejes, color);
    } else {
        poner_exclamacion(malla, base, hace * 3.0, escala, color);
    }
}

/// Una cuña de seis lados y su punto.
fn poner_exclamacion(malla: &mut Malla, base: V3, giro: f32, escala: f32, color: V3) {
    const LADOS: usize = 6;
    let punto = |alto: f32, radio: f32, i: usize| {
        let angulo = i as f32 * std::f32::consts::TAU / LADOS as f32 + giro;
        let (s, c) = angulo.sin_cos();
        suma(base, por([c * radio, alto, s * radio], escala))
    };
    // De abajo arriba: altura y radio de cada anillo, del punto y de la cuña.
    for anillos in [
        [(0.0, 0.0), (0.075, 0.085), (0.15, 0.0)],
        [(0.21, 0.045), (0.56, 0.11), (0.63, 0.0)],
    ] {
        for (n, par) in anillos.windows(2).enumerate() {
            let [(y0, r0), (y1, r1)] = [par[0], par[1]];
            for i in 0..LADOS {
                let tono = por(color, [0.78, 0.92][(i + n) % 2]);
                let [a, b] = [punto(y0, r0, i), punto(y0, r0, i + 1)];
                let [c, d] = [punto(y1, r1, i), punto(y1, r1, i + 1)];
                for (cara, vale) in [([a, c, b], r0 > 0.0), ([b, c, d], r1 > 0.0)] {
                    if vale {
                        malla.triangulo(cara, tono, 1.0, [PROPIA; 3]);
                    }
                }
            }
        }
    }
}

/// Un gancho hecho de barras y su punto, alrededor de un centro. Los ejes son su derecha, su
/// arriba y hacia dónde mira.
fn poner_interrogacion(malla: &mut Malla, centro: V3, ejes: [V3; 3], color: V3) {
    const GRUESO: f32 = 0.038;
    const TRAZO: [[f32; 2]; 7] = [
        [-0.13, 0.13],
        [-0.09, 0.24],
        [0.02, 0.28],
        [0.12, 0.21],
        [0.12, 0.10],
        [0.0, 0.0],
        [0.0, -0.12],
    ];
    let en = |[x, y]: [f32; 2]| suma(centro, suma(por(ejes[0], x), por(ejes[1], y)));
    for par in TRAZO.windows(2) {
        let [[x0, y0], [x1, y1]] = [par[0], par[1]];
        let largo = (x1 - x0).hypot(y1 - y0);
        let (dx, dy) = ((x1 - x0) / largo, (y1 - y0) / largo);
        let a_lo_largo = suma(por(ejes[0], dx), por(ejes[1], dy));
        let a_lo_ancho = suma(por(ejes[0], -dy), por(ejes[1], dx));
        // Un poco más larga, para tapar las esquinas.
        let lados = [
            por(a_lo_largo, largo / 2.0 + GRUESO * 0.6),
            por(a_lo_ancho, GRUESO),
            por(ejes[2], GRUESO),
        ];
        let medio = en([(x0 + x1) / 2.0, (y0 + y1) / 2.0]);
        poner_caja(malla, medio, lados, color);
    }
    let lados = ejes.map(|e| por(e, GRUESO * 1.25));
    poner_caja(malla, en([0.0, -0.25]), lados, color);
}

/// Las dianas de práctica y las ayudas, cerradas o abiertas, y las señales.
fn malla_dianas(mundo: &Mundo, ojo: V3, color: V3) -> Malla {
    let mut malla = Malla::default();
    for ayuda in mundo.ayudas.iter().filter(|a| a.abierta) {
        let [x, z] = ayuda.sitio;
        let alto = ALTURA_DIANA + 0.06 * (mundo.reloj * 2.0 + x).sin();
        let giro = Giro::new([0.0, 1.0, 0.0], mundo.reloj * 1.6 + x);
        poner_premio(
            &mut malla,
            ayuda.premio,
            rgb(ayuda.color),
            [x, alto, z],
            giro,
        );
    }
    for e in &mundo.enemigos {
        let [x, y, z] = e.cuerpo.cabeza();
        // La de las torres, grande y por encima, que está lejos.
        let (sube, tamano) = if e.tipo.vigila() {
            (1.0, 3.0)
        } else {
            (0.55, 1.0)
        };
        poner_senal(&mut malla, &e.atencion, [x, y + sube, z], ojo, tamano);
    }
    if let Some(jefe) = &mundo.jefe {
        let [x, y, z] = jefe.centro;
        // Vuela tan alto que encima se saldría de la pantalla: va por debajo de las puntas.
        poner_senal(&mut malla, &jefe.atencion, [x, y - 3.3, z], ojo, 2.4);
    }
    let cerradas = mundo.ayudas.iter().filter(|a| !a.abierta);
    let practica = mundo.dianas.iter().map(|sitio| (sitio, color));
    let todas = practica.chain(cerradas.map(|a| (&a.sitio, por(rgb(a.color), 0.8))));
    for (i, ([x, z], color)) in todas.enumerate() {
        let giro = Giro::new([0.0, 1.0, 0.0], mundo.reloj * 1.2 + i as f32);
        let alto = ALTURA_DIANA + 0.05 * (mundo.reloj * 2.0 + i as f32).sin();
        for a in [-1.0, 1.0] {
            for b in [-1.0, 1.0] {
                for c in [-1.0, 1.0] {
                    let mut cara = [[a, 0.0, 0.0], [0.0, b * 1.25, 0.0], [0.0, 0.0, c]];
                    if a * b * c < 0.0 {
                        cara.swap(0, 1);
                    }
                    let cara = cara.map(|v| suma([*x, alto, *z], por(giro.girar(v), RADIO_DIANA)));
                    malla.triangulo(cara, color, 1.0, [PROPIA; 3]);
                }
            }
        }
    }
    malla
}

/// Dos direcciones perpendiculares a otra, la segunda lo más vertical que se pueda.
fn alrededor(rumbo: V3) -> [V3; 2] {
    let u = vectorial([0.0, 1.0, 0.0], rumbo);
    let u = if largo(u) < 1e-3 {
        [1.0, 0.0, 0.0]
    } else {
        unitario(u)
    };
    [u, vectorial(rumbo, u)]
}

/// El haz de la mirada en el aire, hasta donde llegue al suelo.
fn poner_haz(malla: &mut Malla, jefe: &Jefe) {
    const LADOS: usize = 32;
    let [u, v] = alrededor(jefe.foco);
    let tangente = (1.0 - jefe.coseno * jefe.coseno).sqrt() / jefe.coseno;
    let (desde, color) = (jefe.centro, rgb(jefe.color));
    let punta = |i: usize| {
        let (s, c) = (i as f32 * std::f32::consts::TAU / LADOS as f32).sin_cos();
        let lado = suma(por(u, c), por(v, s));
        let rumbo = unitario(suma(jefe.foco, por(lado, tangente)));
        let suelo = if rumbo[1] < -0.05 {
            desde[1] / -rumbo[1]
        } else {
            f32::MAX
        };
        suma(desde, por(rumbo, suelo.min(jefe.vision)))
    };
    let fuerza = if jefe.ve { 0.34 } else { 0.22 };
    for i in 0..LADOS {
        for (sitio, claro) in [(desde, 0.0), (punta(i), 0.62), (punta(i + 1), 0.62)] {
            malla.vertice(sitio, jefe.foco, color, fuerza, [claro, 0.0, 0.0]);
        }
    }
}

/// Un cristal es transparente: sus caras se dibujan aparte, las de detrás primero.
fn poner_cuerpo(malla: &mut Malla, cuerpo: &Cuerpo, color: V3, brillo: f32) {
    for t in cuerpo.triangulos() {
        let bordes = if t.abanico { BORDE } else { ESQUINAS };
        let brillo = if t.viva { brillo } else { brillo + PERDIDA };
        malla.triangulo(t.esquinas, color, brillo, bordes);
    }
}

/// Una torre: un bloque de una pieza, con la cabeza y el cañón, que apunta hacia donde sea.
fn poner_torre(malla: &mut Malla, cuerpo: &Cuerpo, torre: &Torre, color: V3, dano: f32) {
    poner_bloque(malla, cuerpo.centro(), torre.medios(), color, dano);
    poner_bloque(malla, cuerpo.cabeza(), CABEZA, color, dano);
    poner_canon(malla, cuerpo.cabeza(), torre.canon);
}

/// Una caja con los filos marcados. En el extra va cada punto respecto al centro, para las grietas.
fn poner_bloque(malla: &mut Malla, centro: V3, medios: V3, color: V3, dano: f32) {
    const FILO: f32 = 0.03;
    let claro = suma(por(color, 0.5), [0.45; 3]);
    for eje in 0..3 {
        let [a, b] = [(eje + 1) % 3, (eje + 2) % 3];
        for signo in [-1.0, 1.0] {
            let mut normal = [0.0; 3];
            normal[eje] = signo;
            for (u, v) in [(-1, -1), (1, -1), (1, 1), (-1, -1), (1, 1), (-1, 1)] {
                let mut punto = [0.0; 3];
                punto[eje] = signo * medios[eje];
                punto[a] = signo * u as f32 * medios[a];
                punto[b] = v as f32 * medios[b];
                malla.vertice(suma(centro, punto), normal, color, dano, punto);
            }
        }
    }
    // Después de las caras, que así tapan a los filos de detrás.
    for eje in 0..3 {
        let [a, b] = [(eje + 1) % 3, (eje + 2) % 3];
        for (u, v) in [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] {
            let mut filo = centro;
            filo[a] += u * medios[a];
            filo[b] += v * medios[b];
            let mut medio = [FILO; 3];
            medio[eje] += medios[eje];
            let desde = malla.0.len();
            malla.caja(resta(filo, medio), suma(filo, medio), claro, Some(LISA));
            for vertice in malla.0[desde..].chunks_exact_mut(POR_VERTICE) {
                vertice[OPACIDAD] = FILOS;
            }
        }
    }
}

/// El cañón de una torre.
fn poner_canon(malla: &mut Malla, centro: V3, hacia: V3) {
    const LADOS: usize = 12;
    const GRUESO: f32 = 0.42;
    let lado = unitario(vectorial([0.0, 1.0, 0.0], hacia));
    let alto = vectorial(hacia, lado);
    let aro = |lejos: f32, i: usize| {
        let (s, c) = (i as f32 * std::f32::consts::TAU / LADOS as f32).sin_cos();
        let fuera = suma(por(lado, c * GRUESO), por(alto, s * GRUESO));
        suma(centro, suma(por(hacia, lejos), fuera))
    };
    let punta = suma(centro, por(hacia, CANON));
    for i in 0..LADOS {
        let [a, b, c, d] = [
            aro(0.0, i),
            aro(0.0, i + 1),
            aro(CANON, i + 1),
            aro(CANON, i),
        ];
        for cara in [[a, b, c], [a, c, d], [punta, d, c]] {
            malla.triangulo(cara, COLOR_CANON, MACIZO, [LISA; 3]);
        }
    }
}

/// Las torres. Lo más lejano va primero.
fn malla_torres(mundo: &Mundo, camara: &Camara) -> Malla {
    let lejos = |e: &Enemigo| largo(resta(e.cuerpo.centro(), camara.ojo));
    let mut torres: Vec<_> = (mundo.enemigos.iter())
        .filter_map(|e| Some((e, e.cuerpo.torre.as_ref()?)))
        .collect();
    torres.sort_by(|(a, _), (b, _)| lejos(b).total_cmp(&lejos(a)));
    let mut malla = Malla::default();
    for (e, torre) in torres {
        poner_torre(&mut malla, &e.cuerpo, torre, rgb(e.color), e.danado());
    }
    malla
}

/// Todo lo que es de cristal: el icosaedro y los enemigos. Lo más lejano va primero.
fn malla_cristal(mundo: &Mundo, camara: &Camara, color: V3) -> Malla {
    let mut cosas: Vec<(f32, Malla)> = Vec::new();
    let mut poner = |sitio: V3, dibuja: &dyn Fn(&mut Malla)| {
        let mut malla = Malla::default();
        dibuja(&mut malla);
        cosas.push((largo(resta(sitio, camara.ojo)), malla));
    };
    if mundo.vivo() {
        poner(mundo.centro(), &|malla| {
            poner_cuerpo(malla, &mundo.cuerpo, color, mundo.brillo());
        });
    }
    for e in mundo.enemigos.iter().filter(|e| !e.tipo.vigila()) {
        let centro = e.cuerpo.centro();
        poner(centro, &|malla| {
            poner_cuerpo(malla, &e.cuerpo, rgb(e.color), e.brillo());
        });
    }
    if let Some(jefe) = &mundo.jefe {
        poner(jefe.centro, &|malla| {
            for t in jefe.solido.triangulos() {
                let brillo = if t.viva { 0.8 } else { 0.4 + PERDIDA };
                let cara = t.esquinas.map(|v| suma(v, jefe.centro));
                malla.triangulo(cara, rgb(jefe.color), brillo, ESQUINAS);
            }
        });
    }
    cosas.sort_by(|a, b| b.0.total_cmp(&a.0));
    Malla(cosas.into_iter().flat_map(|(_, malla)| malla.0).collect())
}

/// Lo que solo es luz: el interior y el halo de los cuerpos, los disparos, los destellos y
/// los trozos que saltan.
fn malla_luz(mundo: &Mundo, camara: &Camara, color: V3) -> Malla {
    let mut malla = Malla::default();
    let blanco = [1.0; 3];
    let mut cuerpo = |centro: V3, color: V3, brillo: f32, halo: f32| {
        malla.halo(camara, centro, RADIO * halo, color, 0.45 * brillo);
        let dentro = suma(por(color, 0.75), por(blanco, 0.25));
        malla.halo(camara, centro, RADIO * 1.05, dentro, 0.75 * brillo);
    };
    if mundo.vivo() {
        cuerpo(mundo.centro(), color, mundo.brillo(), 3.2);
    }
    let (mut senales, mut bocas) = (Vec::new(), Vec::new());
    for e in &mundo.enemigos {
        // El resplandor se vería a través de los muros, y los delataría.
        let vigila = e.tipo.vigila();
        let centro = if vigila {
            e.cuerpo.boca()
        } else {
            e.cuerpo.centro()
        };
        if se_ven(&mundo.tablero, camara.ojo, centro) {
            if vigila {
                // Se enciende según se acerca su disparo.
                bocas.push((centro, e.brillo()));
            } else {
                cuerpo(centro, rgb(e.color), 0.7 * e.brillo(), 2.6);
            }
        }
        if se_ven(&mundo.tablero, camara.ojo, e.cuerpo.cabeza()) {
            senales.extend(e.atencion.senal().map(|s| (e.cuerpo.cabeza(), s)));
        }
    }
    for (boca, brillo) in bocas {
        malla.halo(camara, boca, 2.4, COLOR_CANON, 0.9 * brillo);
    }
    for ([x, y, z], (senal, hace, queda)) in senales {
        // Un fogonazo al salir, y después un resplandor.
        let fuerza = 0.18 + 0.35 * (1.0 - hace).max(0.0);
        let sitio = [x, y + 0.87, z];
        malla.halo(
            camara,
            sitio,
            0.55,
            color_senal(senal),
            fuerza * queda.min(1.0),
        );
    }
    if let Some(tiempos) = mundo.frenado() {
        alumbrar_descarga(&mut malla, camara, mundo, color, fuerza_descarga(tiempos));
    }
    if let Some(jefe) = &mundo.jefe {
        let color = rgb(jefe.color);
        if se_ven(&mundo.tablero, camara.ojo, jefe.centro) {
            malla.halo(camara, jefe.centro, 2.8, color, 0.5);
            // Por dentro se enciende según se acerca su disparo.
            let dentro = suma(por(color, 0.7), por(blanco, 0.3));
            malla.halo(
                camara,
                jefe.centro,
                1.0 + 0.6 * jefe.carga(),
                dentro,
                0.5 + 0.5 * jefe.carga(),
            );
        }
        poner_haz(&mut malla, jefe);
    }
    for a in &mundo.ayudas {
        let sitio = [a.sitio[0], ALTURA_DIANA, a.sitio[1]];
        if se_ven(&mundo.tablero, camara.ojo, sitio) {
            let late = 0.16 + 0.07 * (mundo.reloj * 4.0).sin();
            malla.halo(camara, sitio, 0.9, rgb(a.color), late);
        }
    }
    for d in &mundo.disparos {
        let color = rgb(d.color);
        let t = d.tamano;
        for i in 0..6 {
            let cola = suma(d.sitio, por(d.rumbo, i as f32 * -0.09 * t));
            let resto = 1.0 - i as f32 / 6.0;
            malla.halo(camara, cola, 0.24 * t * resto, color, resto);
        }
        malla.halo(camara, d.sitio, 0.12 * t, blanco, 1.0);
    }
    for d in &mundo.destellos {
        let parte = d.parte();
        let radio = d.radio * (0.3 + 0.7 * parte);
        malla.halo(camara, d.sitio, radio, rgb(d.color), 1.0 - parte);
        let nucleo = (1.0 - 2.0 * parte).max(0.0);
        malla.halo(camara, d.sitio, d.radio * 0.4, blanco, nucleo);
    }
    for p in &mundo.particulas {
        let cola = suma(p.sitio, por(p.velocidad, -0.07));
        let color = suma(por(rgb(p.color), 0.8), por(blanco, 0.2));
        malla.estela(camara, cola, p.sitio, 0.022, color, 1.6 * p.resto());
    }
    malla
}

/// Luces que caben en el shader.
const LUCES: usize = 16;

const VERTICES: &str = "
precision highp float;
layout(location = 0) in vec3 a_sitio;
layout(location = 1) in vec3 a_normal;
layout(location = 2) in vec4 a_color;
layout(location = 3) in vec3 a_extra;
uniform mat4 u_matriz;
uniform highp int u_modo;
out vec3 v_sitio;
out vec3 v_normal;
out vec4 v_color;
out vec3 v_extra;
void main() {
    v_sitio = a_sitio;
    v_normal = a_normal;
    v_color = a_color;
    v_extra = a_extra;
    gl_Position = u_matriz * vec4(a_sitio, 1.0);
    if (u_modo == 2) {
        // La luz se ve por delante de lo que tiene cerca: si no, el suelo la cortaria.
        vec4 cerca = u_matriz * vec4(a_sitio - a_normal * a_extra.z, 1.0);
        gl_Position.z = cerca.z / cerca.w * gl_Position.w;
    }
}
";

const FRAGMENTOS: &str = "
precision highp float;
in vec3 v_sitio;
in vec3 v_normal;
in vec4 v_color;
in vec3 v_extra;
uniform highp int u_modo;
uniform vec3 u_ojo;
uniform float u_divisiones;
// Los de la luz del suelo, que son mas pequenos.
uniform float u_cuadritos;
uniform vec4 u_luces[LUCES];
uniform vec3 u_colores[LUCES];
uniform vec4 u_sombra;
// La mirada del jefe: sitio y coseno de lo que se abre (0, si no hay), direccion y alcance.
uniform vec4 u_foco;
uniform vec4 u_foco_rumbo;
uniform vec3 u_foco_color;
// La zona segura: centro, radio y lo que se ve de ella; y el color de sus franjas.
uniform vec4 u_zona;
uniform vec3 u_zona_color;
// Altura de cada cuadro del tablero, y la mayor de todas.
uniform highp sampler2D u_alturas;
uniform float u_alto;
// La luz del icosaedro en los cuadros del suelo, y el cuadro en el que empieza la textura.
uniform highp sampler2D u_huella;
uniform ivec2 u_huella_desde;
// Lo mismo, la de los enemigos: su color y su fuerza.
uniform highp sampler2D u_suya;
uniform ivec2 u_suya_desde;
out vec4 f_color;

// Si un punto se ve desde el jefe. Solo hay que mirar hasta donde acaban los muros.
bool alumbrado(vec3 desde, vec3 rumbo, float lejos) {
    float tramo = lejos;
    if (rumbo.y > 0.001) tramo = min(tramo, max(u_alto - desde.y, 0.0) / rumbo.y);
    ivec2 lados = textureSize(u_alturas, 0);
    for (int i = 0; i < 96; i++) {
        vec3 p = desde + rumbo * tramo * (float(i) + 0.5) / 96.0;
        ivec2 c = ivec2(floor(p.xz * u_divisiones));
        if (c.x < 0 || c.y < 0 || c.x >= lados.x || c.y >= lados.y) continue;
        if (p.y < texelFetch(u_alturas, c, 0).r * 8.0 - 0.06) return false;
    }
    return true;
}

// La luz de un cuadrito del suelo, si esta en la textura, que solo tiene un trozo.
vec4 cuadrito(highp sampler2D textura, ivec2 c) {
    ivec2 lados = textureSize(textura, 0);
    if (c.x < 0 || c.y < 0 || c.x >= lados.x || c.y >= lados.y) return vec4(0.0);
    vec4 luz = texelFetch(textura, c, 0);
    return vec4(luz.rgb * luz.a, luz.a);
}

// La luz en un punto del suelo: pasa poco a poco de cada cuadrito a los de al lado, sin escalones.
vec4 resplandor(highp sampler2D textura, ivec2 desde) {
    vec2 p = v_sitio.xz * u_cuadritos - 0.5;
    ivec2 c = ivec2(floor(p)) - desde;
    vec2 parte = fract(p);
    vec4 cerca = mix(cuadrito(textura, c), cuadrito(textura, c + ivec2(1, 0)), parte.x);
    vec4 lejos = mix(cuadrito(textura, c + ivec2(0, 1)), cuadrito(textura, c + ivec2(1, 1)), parte.x);
    vec4 luz = mix(cerca, lejos, parte.y);
    return vec4(luz.rgb / max(luz.a, 1e-4), luz.a);
}

// Las grietas de una torre en un punto de una cara: 1 en la raja, y menos en el resplandor de al lado.
// Son los limites entre celdas al azar. Con mas dano hay mas, y son mas anchas y brillantes.
float grieta(vec2 p, float dano) {
    p += 0.18 * vec2(sin(p.y * 5.0), sin(p.x * 6.0));
    vec2 celda = floor(p);
    float cerca = 9.0;
    float otra = 9.0;
    float suerte = 0.0;
    float la_otra = 0.0;
    for (int i = -1; i <= 1; i++) for (int j = -1; j <= 1; j++) {
        vec2 c = celda + vec2(i, j);
        vec2 azar = fract(sin(vec2(dot(c, vec2(127.1, 311.7)), dot(c, vec2(269.5, 183.3)))) * 43758.5);
        float d = distance(p, c + azar);
        if (d < cerca) {
            otra = cerca;
            la_otra = suerte;
            cerca = d;
            suerte = azar.x;
        } else if (d < otra) {
            otra = d;
            la_otra = azar.x;
        }
    }
    float hasta = otra - cerca;
    // La misma para los dos lados de cada raja.
    float media = 0.5 * (suerte + la_otra);
    float sale = smoothstep(media - 0.08, media + 0.08, 0.15 + 1.1 * dano);
    float ancho = 0.02 + 0.10 * dano;
    float raja = 1.0 - smoothstep(ancho * 0.5, ancho + 0.01 + min(fwidth(hasta), 0.2), hasta);
    float brilla = 0.55 * dano * exp(-hasta * 7.0);
    return sale * max(raja * (0.75 + 0.25 * dano), brilla);
}

void main() {
    if (u_modo == 2) {
        float r = 1.0 - clamp(length(v_extra.xy), 0.0, 1.0);
        f_color = vec4(v_color.rgb * v_color.a * r * r, 0.0);
        return;
    }
    vec3 normal = normalize(v_normal);
    vec3 mirada = normalize(u_ojo - v_sitio);
    if (u_modo == 3) {
        // Las torres: los filos, el canon y el bloque, que se agrieta entero segun el dano.
        float claro = 0.5 + 0.5 * dot(normal, normalize(vec3(0.35, 1.0, 0.55)));
        if (v_color.a > 1.5) {
            f_color = vec4(v_color.rgb * (v_color.a > 2.5 ? 1.0 : 0.45 + 0.6 * claro), 1.0);
            return;
        }
        vec2 p = abs(normal.x) > 0.5 ? v_extra.zy : abs(normal.y) > 0.5 ? v_extra.xz : v_extra.xy;
        float raja = grieta(p * 0.9 + normal.xz * 7.3, v_color.a) * step(0.001, v_color.a);
        vec3 color = v_color.rgb * (0.5 + 0.2 * claro) * (1.0 - 0.35 * v_color.a);
        f_color = vec4(mix(color, vec3(1.0, 0.45, 0.15), raja), max(0.62, raja));
        return;
    }
    if (u_modo == 1) {
        // Cristal: la luz de dentro sale por las caras segun la carga que queda.
        float frontal = abs(dot(normal, mirada));
        float borde = 1.0 - frontal;
        float luz = 0.22 + 0.16 * max(normal.y, 0.0);
        bool perdida = v_color.a > 1.5;
        float brillo = perdida ? v_color.a - 2.0 : v_color.a;
        vec3 color = v_color.rgb * (luz + brillo * (0.25 + 0.45 * frontal));
        float lado = min(v_extra.x, min(v_extra.y, v_extra.z));
        float arista = 1.0 - smoothstep(0.0, 0.02 + fwidth(lado), lado);
        vec3 claro = mix(v_color.rgb, vec3(1.0), 0.55);
        color = mix(color, claro * (0.4 + 0.6 * brillo), arista * 0.9);
        if (perdida) {
            // Una cara perdida queda oscura y se transparenta algo. Las del otro lado no se pintan: se
            // verian a traves de las que conserva, y parecerian perdidas tambien.
            vec3 oscuro = mix(v_color.rgb * 0.07, color, 0.6 * arista);
            f_color = vec4(oscuro, gl_FrontFacing ? 0.6 : 0.0);
            return;
        }
        if (!gl_FrontFacing) color *= 0.8;
        // Reflejo de la luz de arriba.
        float reflejo = pow(max(dot(reflect(-mirada, normal), normalize(vec3(0.4, 1.0, 0.3))), 0.0), 24.0);
        color += 0.35 * reflejo;
        f_color = vec4(color, clamp(0.40 + 0.30 * borde * borde + 0.5 * arista + 0.3 * reflejo, 0.0, 1.0));
        return;
    }
    vec3 color = v_color.rgb;
    float alto = 0.5 + 0.5 * dot(normal, normalize(vec3(0.35, 1.0, 0.55)));
    float luz = 0.30 + 0.55 * alto;
    if (v_extra.y > 0.5) luz += 0.45;
    if (normal.y > 0.5 && v_sitio.y < u_sombra.y + 0.01) {
        luz *= 1.0 - 0.45 * (1.0 - smoothstep(0.1, u_sombra.w, distance(v_sitio.xz, u_sombra.xz)));
    }
    vec3 total = color * luz;
    for (int i = 0; i < LUCES; i++) {
        if (u_luces[i].w <= 0.0) continue;
        vec3 hasta = u_luces[i].xyz - v_sitio;
        float d2 = dot(hasta, hasta);
        // En el suelo, la del icosaedro es la de su huella.
        if (i == 0 && v_extra.x > 0.5) continue;
        float cara = 0.25 + 0.75 * max(dot(normal, hasta) / sqrt(d2 + 1e-4), 0.0);
        if (dot(normal, hasta) <= 0.0) cara = 0.0;
        total += (color * 0.8 + 0.2) * u_colores[i] * u_luces[i].w * cara / (1.0 + 1.4 * d2);
    }
    if (v_extra.x > 0.5) {
        vec4 propia = resplandor(u_huella, u_huella_desde);
        // La de los enemigos, mas floja y por debajo.
        vec4 suya = resplandor(u_suya, u_suya_desde);
        total = mix(total, suya.rgb, 0.60 * smoothstep(0.0, 0.85, suya.a));
        total = mix(total, propia.rgb, 0.85 * smoothstep(0.0, 0.85, propia.a));
        vec2 d = v_sitio.xz - u_zona.xy;
        if (u_zona.w > 0.0 && v_sitio.y < 0.01) {
            // Franjas oblicuas sin nada entre medias, con una en el centro. Se ven aunque no haya luz.
            float fino = fwidth(length(d));
            float dentro = 1.0 - smoothstep(u_zona.z - fino, u_zona.z + fino, length(d));
            float cruza = abs(mod((d.x + d.y) * 0.7071 / FRANJA + 1.0, 2.0) - 1.0) - 0.5;
            float ancho = fwidth((d.x + d.y) * 0.7071 / FRANJA);
            float franja = 1.0 - smoothstep(-ancho, ancho, cruza);
            total = mix(total, u_zona_color * (luz + 0.45), dentro * franja * u_zona.w);
        }
    }
    if (u_foco.w > 0.0) {
        vec3 hasta = u_foco.xyz - v_sitio;
        float lejos = length(hasta);
        vec3 rumbo = hasta / lejos;
        float centrado = dot(-rumbo, u_foco_rumbo.xyz);
        if (centrado > u_foco.w && lejos < u_foco_rumbo.w && dot(normal, rumbo) > 0.0
            && alumbrado(v_sitio + normal * 0.05, rumbo, lejos)) {
            // El borde, marcado: fuera de el no se ve nada.
            float dentro = (centrado - u_foco.w) / (1.0 - u_foco.w);
            float fuerza = 0.55 + 0.5 * dentro + 0.5 * (1.0 - smoothstep(0.0, 0.10, dentro));
            total += (color * 0.8 + 0.2) * u_foco_color * fuerza;
        }
    }
    f_color = vec4(total, 1.0);
}
";

struct Buffer {
    vao: glow::VertexArray,
    vbo: glow::Buffer,
    vertices: i32,
}

impl Buffer {
    fn new(gl: &glow::Context) -> Result<Self, String> {
        // SAFETY: llamadas de OpenGL con el contexto activo y objetos recién creados.
        unsafe {
            let (vao, vbo) = (gl.create_vertex_array()?, gl.create_buffer()?);
            gl.bind_vertex_array(Some(vao));
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(vbo));
            let mut desde = 0;
            for (i, numeros) in PARTES.into_iter().enumerate() {
                gl.enable_vertex_attrib_array(i as u32);
                let paso = POR_VERTICE as i32 * 4;
                gl.vertex_attrib_pointer_f32(i as u32, numeros, glow::FLOAT, false, paso, desde);
                desde += numeros * 4;
            }
            gl.bind_vertex_array(None);
            Ok(Self {
                vao,
                vbo,
                vertices: 0,
            })
        }
    }

    fn cargar(&mut self, gl: &glow::Context, malla: &Malla) {
        let bytes: Vec<u8> = malla.0.iter().flat_map(|n| n.to_ne_bytes()).collect();
        // SAFETY: el contexto está activo y el buffer es suyo.
        unsafe {
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(self.vbo));
            gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, &bytes, glow::DYNAMIC_DRAW);
        }
        self.vertices = (malla.0.len() / POR_VERTICE) as i32;
    }

    fn dibujar(&self, gl: &glow::Context) {
        // SAFETY: el contexto está activo y el objeto es suyo.
        unsafe {
            gl.bind_vertex_array(Some(self.vao));
            gl.draw_arrays(glow::TRIANGLES, 0, self.vertices);
        }
    }
}

fn compilar(gl: &glow::Context) -> Result<glow::Program, String> {
    let version = ShaderVersion::get(gl);
    if !version.is_new_shader_interface() {
        return Err("la tarjeta gráfica no admite OpenGL 3".into());
    }
    let cabecera = if version.is_embedded() {
        "#version 300 es\n"
    } else {
        "#version 330 core\n"
    };
    // SAFETY: llamadas de OpenGL con el contexto activo; se comprueban los errores.
    unsafe {
        let programa = gl.create_program()?;
        for (tipo, codigo) in [
            (glow::VERTEX_SHADER, VERTICES),
            (glow::FRAGMENT_SHADER, FRAGMENTOS),
        ] {
            let shader = gl.create_shader(tipo)?;
            gl.shader_source(
                shader,
                &format!("{cabecera}#define LUCES {LUCES}\n#define FRANJA {FRANJA:?}\n{codigo}"),
            );
            gl.compile_shader(shader);
            if !gl.get_shader_compile_status(shader) {
                return Err(gl.get_shader_info_log(shader));
            }
            gl.attach_shader(programa, shader);
            gl.delete_shader(shader);
        }
        gl.link_program(programa);
        if !gl.get_program_link_status(programa) {
            return Err(gl.get_program_info_log(programa));
        }
        Ok(programa)
    }
}

/// Lo que hay que dibujar en un fotograma.
struct Imagen {
    matriz: [f32; 16],
    ojo: V3,
    dianas: Malla,
    descarga: Malla,
    torres: Malla,
    cristal: Malla,
    luz: Malla,
    luces: [f32; LUCES * 4],
    colores: [f32; LUCES * 3],
    /// Sitio y radio de la sombra.
    sombra: [f32; 4],
    /// La mirada del jefe, como la espera el shader.
    foco: [f32; 4],
    foco_rumbo: [f32; 4],
    foco_color: V3,
    zona: [f32; 4],
    zona_color: V3,
    /// La luz del icosaedro en el suelo y la de los enemigos.
    huellas: [Ventana; 2],
}

/// La altura de cada cuadro del tablero, de 0 a 8, para saber qué tapa la luz del jefe.
struct Alturas {
    ancho: usize,
    largo: usize,
    datos: Vec<u8>,
}

impl Alturas {
    fn new(tablero: &Tablero) -> Self {
        let (ancho, largo) = (tablero.ancho(), tablero.largo());
        let medio = |i: usize| (i as f32 + 0.5) / tablero.divisiones as f32;
        let datos = (0..ancho * largo).map(|i| {
            let altura = tablero.altura(medio(i % ancho), medio(i / ancho));
            (altura.unwrap_or(0.0) / 8.0 * 255.0).round() as u8
        });
        Self {
            datos: datos.collect(),
            ancho,
            largo,
        }
    }

    fn cargar(&self, gl: &glow::Context, textura: glow::Texture) {
        cargar_textura(
            gl,
            glow::TEXTURE1,
            textura,
            [self.ancho, self.largo],
            &self.datos,
        );
    }
}

/// Pone en la tarjeta gráfica una textura de uno o de cuatro números por punto.
fn cargar_textura(
    gl: &glow::Context,
    unidad: u32,
    textura: glow::Texture,
    [ancho, largo]: [usize; 2],
    datos: &[u8],
) {
    let (guarda, trae) = if datos.len() == ancho * largo {
        (glow::R8, glow::RED)
    } else {
        assert_eq!(datos.len(), ancho * largo * 4);
        (glow::RGBA8, glow::RGBA)
    };
    // SAFETY: llamadas de OpenGL con el contexto activo; los datos miden ancho x largo.
    unsafe {
        gl.active_texture(unidad);
        gl.bind_texture(glow::TEXTURE_2D, Some(textura));
        gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, 1);
        gl.tex_image_2d(
            glow::TEXTURE_2D,
            0,
            guarda as i32,
            ancho as i32,
            largo as i32,
            0,
            trae,
            glow::UNSIGNED_BYTE,
            glow::PixelUnpackData::Slice(Some(datos)),
        );
        gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, 4);
        for filtro in [glow::TEXTURE_MIN_FILTER, glow::TEXTURE_MAG_FILTER] {
            gl.tex_parameter_i32(glow::TEXTURE_2D, filtro, glow::NEAREST as i32);
        }
        gl.active_texture(glow::TEXTURE0);
    }
}

struct Pintor {
    programa: glow::Program,
    tablero: Buffer,
    /// El tablero de otro nivel, que todavía no está en la tarjeta gráfica.
    nuevo: Option<(Malla, Alturas)>,
    alturas: glow::Texture,
    huellas: [glow::Texture; 2],
    /// Lo más alto que hay en el tablero.
    alto: f32,
    movil: Buffer,
    luz: Buffer,
    cielo: V3,
    divisiones: f32,
    cuadritos: f32,
}

impl Pintor {
    fn pintar(&mut self, gl: &glow::Context, imagen: &Imagen) {
        if let Some((malla, alturas)) = self.nuevo.take() {
            self.tablero.cargar(gl, &malla);
            alturas.cargar(gl, self.alturas);
        }
        for (textura, ventana) in self.huellas.iter().zip(&imagen.huellas) {
            cargar_textura(gl, glow::TEXTURE2, *textura, ventana.lados, &ventana.datos);
        }
        // SAFETY: llamadas de OpenGL con el contexto activo. Al terminar egui repone su
        // estado, salvo la profundidad y las caras ocultas, que se dejan como estaban.
        unsafe {
            let u = |nombre| gl.get_uniform_location(self.programa, nombre);
            let modo = |n| gl.uniform_1_i32(u("u_modo").as_ref(), n);
            gl.use_program(Some(self.programa));
            gl.uniform_matrix_4_f32_slice(u("u_matriz").as_ref(), false, &imagen.matriz);
            gl.uniform_3_f32_slice(u("u_ojo").as_ref(), &imagen.ojo);
            gl.uniform_1_f32(u("u_divisiones").as_ref(), self.divisiones);
            gl.uniform_1_f32(u("u_cuadritos").as_ref(), self.cuadritos);
            gl.uniform_4_f32_slice(u("u_luces").as_ref(), &imagen.luces);
            gl.uniform_3_f32_slice(u("u_colores").as_ref(), &imagen.colores);
            gl.uniform_4_f32_slice(u("u_sombra").as_ref(), &imagen.sombra);
            gl.uniform_4_f32_slice(u("u_foco").as_ref(), &imagen.foco);
            gl.uniform_4_f32_slice(u("u_foco_rumbo").as_ref(), &imagen.foco_rumbo);
            gl.uniform_3_f32_slice(u("u_foco_color").as_ref(), &imagen.foco_color);
            gl.uniform_4_f32_slice(u("u_zona").as_ref(), &imagen.zona);
            gl.uniform_3_f32_slice(u("u_zona_color").as_ref(), &imagen.zona_color);
            gl.uniform_1_f32(u("u_alto").as_ref(), self.alto);
            gl.uniform_1_i32(u("u_alturas").as_ref(), 1);
            let nombres = [("u_huella", "u_huella_desde"), ("u_suya", "u_suya_desde")];
            for (i, (nombre, desde)) in nombres.into_iter().enumerate() {
                gl.uniform_1_i32(u(nombre).as_ref(), 2 + i as i32);
                let [x, z] = imagen.huellas[i].desde.map(|c| c as i32);
                gl.uniform_2_i32(u(desde).as_ref(), x, z);
                gl.active_texture(glow::TEXTURE2 + i as u32);
                gl.bind_texture(glow::TEXTURE_2D, Some(self.huellas[i]));
            }
            gl.active_texture(glow::TEXTURE1);
            gl.bind_texture(glow::TEXTURE_2D, Some(self.alturas));
            gl.active_texture(glow::TEXTURE0);

            gl.enable(glow::DEPTH_TEST);
            gl.depth_func(glow::LEQUAL);
            gl.depth_mask(true);
            gl.disable(glow::BLEND);
            gl.enable(glow::CULL_FACE);
            gl.front_face(glow::CCW);
            gl.cull_face(glow::BACK);
            let [r, g, b] = self.cielo;
            gl.clear_color(r, g, b, 1.0);
            gl.clear_depth_f32(1.0);
            gl.clear(glow::COLOR_BUFFER_BIT | glow::DEPTH_BUFFER_BIT);

            modo(0);
            self.tablero.dibujar(gl);
            self.movil.cargar(gl, &imagen.dianas);
            self.movil.dibujar(gl);

            // Las torres: transparentes, pero de ellas solo se ve lo de delante.
            modo(3);
            gl.enable(glow::BLEND);
            gl.blend_equation(glow::FUNC_ADD);
            gl.blend_func_separate(
                glow::SRC_ALPHA,
                glow::ONE_MINUS_SRC_ALPHA,
                glow::ZERO,
                glow::ONE,
            );
            self.movil.cargar(gl, &imagen.torres);
            self.movil.dibujar(gl);

            // Las caras de detrás del cristal, la luz de dentro y las caras de delante.
            gl.depth_mask(false);
            self.movil.cargar(gl, &imagen.cristal);
            let cristal = |caras| {
                modo(1);
                gl.enable(glow::CULL_FACE);
                gl.cull_face(caras);
                gl.blend_func_separate(
                    glow::SRC_ALPHA,
                    glow::ONE_MINUS_SRC_ALPHA,
                    glow::ZERO,
                    glow::ONE,
                );
                self.movil.dibujar(gl);
            };
            cristal(glow::FRONT);
            modo(2);
            gl.disable(glow::CULL_FACE);
            gl.blend_func(glow::ONE, glow::ONE);
            self.luz.cargar(gl, &imagen.luz);
            self.luz.dibujar(gl);
            cristal(glow::BACK);
            // Al final, para que ninguna luz le quite el color.
            modo(0);
            gl.disable(glow::CULL_FACE);
            gl.disable(glow::BLEND);
            self.movil.cargar(gl, &imagen.descarga);
            self.movil.dibujar(gl);
            gl.depth_mask(true);
            gl.disable(glow::DEPTH_TEST);
            gl.bind_vertex_array(None);
        }
    }
}

pub struct Escena {
    pintor: Arc<Mutex<Pintor>>,
    color: V3,
    color_dianas: V3,
    color_zona: V3,
}

impl Escena {
    pub fn new(gl: &glow::Context, config: &Config, tablero: &Tablero) -> Result<Self, String> {
        let pintor = Pintor {
            programa: compilar(gl)?,
            tablero: Buffer::new(gl)?,
            nuevo: Some((malla_tablero(config, tablero), Alturas::new(tablero))),
            // SAFETY: el contexto está activo.
            alturas: unsafe { gl.create_texture()? },
            // SAFETY: lo mismo.
            huellas: unsafe { [gl.create_texture()?, gl.create_texture()?] },
            alto: config.altura_bloques.max(config.altura_muros),
            movil: Buffer::new(gl)?,
            luz: Buffer::new(gl)?,
            cielo: rgb(config.color_cielo),
            divisiones: tablero.divisiones as f32,
            cuadritos: config.cuadritos as f32,
        };
        Ok(Self {
            pintor: Arc::new(Mutex::new(pintor)),
            color: rgb(config.color),
            color_dianas: rgb(config.color_dianas),
            color_zona: rgb(config.color_zona),
        })
    }

    /// Pone el tablero y los colores de otro nivel.
    pub fn cambiar(&mut self, config: &Config, tablero: &Tablero) {
        let mut pintor = self.pintor.lock().unwrap_or_else(|e| e.into_inner());
        pintor.nuevo = Some((malla_tablero(config, tablero), Alturas::new(tablero)));
        pintor.alto = config.altura_bloques.max(config.altura_muros);
        pintor.cielo = rgb(config.color_cielo);
        pintor.divisiones = tablero.divisiones as f32;
        pintor.cuadritos = config.cuadritos as f32;
        self.color = rgb(config.color);
        self.color_dianas = rgb(config.color_dianas);
        self.color_zona = rgb(config.color_zona);
    }

    pub fn dibujar(&self, ui: &egui::Ui, zona: Rect, mundo: &Mundo, camara: &Camara) {
        let (mut luces, mut colores) = ([0.0; LUCES * 4], [0.0; LUCES * 3]);
        // La primera es la del icosaedro: su fuerza es la energía que le queda.
        let propia = if mundo.vivo() {
            1.1 * mundo.brillo()
        } else {
            0.0
        };
        let mut todas = vec![(mundo.centro(), propia, self.color)];
        todas.extend((mundo.disparos.iter()).map(|d| (d.sitio, 0.7, rgb(d.color))));
        todas.extend((mundo.destellos.iter()).map(|d| {
            let fuerza = d.radio.min(1.4) * (1.0 - d.parte());
            (d.sitio, fuerza, rgb(d.color))
        }));
        todas.extend((mundo.ayudas.iter()).map(|a| {
            let [x, z] = a.sitio;
            // Pegada al suelo: lo alumbra sin quemar el propio objeto.
            ([x, 0.1, z], 0.25, rgb(a.color))
        }));
        todas.extend((mundo.enemigos.iter()).map(|e| {
            let fuerza = 0.55 * e.brillo();
            (e.cuerpo.centro(), fuerza, rgb(e.color))
        }));
        // Si no caben todas, las que alumbran más cerca.
        let lejos = |sitio: V3| largo(resta(sitio, mundo.centro()));
        todas[1..].sort_by(|a, b| lejos(a.0).total_cmp(&lejos(b.0)));
        for (i, ([x, y, z], fuerza, color)) in todas.into_iter().take(LUCES).enumerate() {
            luces[i * 4..][..4].copy_from_slice(&[x, y, z, fuerza]);
            colores[i * 3..][..3].copy_from_slice(&color);
        }
        let [x, z] = mundo.cuerpo.sitio;
        // Sin icosaedro no hay sombra: bajo el suelo no se ve.
        let suelo = if mundo.vivo() {
            mundo.tablero.altura(x, z).unwrap_or(0.0)
        } else {
            -9.0
        };
        let (mut foco, mut foco_rumbo, mut foco_color) = ([0.0; 4], [0.0; 4], [0.0; 3]);
        if let Some(jefe) = &mundo.jefe {
            let ([x, y, z], [a, b, c]) = (jefe.centro, jefe.foco);
            foco = [x, y, z, jefe.coseno];
            foco_rumbo = [a, b, c, jefe.vision];
            foco_color = por(rgb(jefe.color), if jefe.ve { 0.7 } else { 0.55 });
        }
        let imagen = Imagen {
            foco,
            foco_rumbo,
            foco_color,
            zona: mundo.zona(),
            zona_color: self.color_zona,
            huellas: [&mundo.huella, &mundo.huella_enemigos].map(|h| h.ventana()),
            matriz: camara.matriz(zona.aspect_ratio()),
            ojo: camara.ojo,
            dianas: malla_dianas(mundo, camara.ojo, self.color_dianas),
            descarga: malla_descarga(mundo, camara, self.color),
            torres: malla_torres(mundo, camara),
            cristal: malla_cristal(mundo, camara, self.color),
            luz: malla_luz(mundo, camara, self.color),
            luces,
            colores,
            sombra: [x, suelo, z, RADIO * 1.1],
        };
        let pintor = Arc::clone(&self.pintor);
        ui.painter().add(egui::PaintCallback {
            rect: zona,
            callback: Arc::new(CallbackFn::new(move |_, p| {
                pintor
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .pintar(p.gl(), &imagen);
            })),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::armas::PREMIOS;
    use eframe::egui::pos2;

    const ZONA: Rect = Rect {
        min: Pos2::ZERO,
        max: pos2(1280.0, 720.0),
    };

    /// El volumen que encierra una malla: solo es positivo si sus caras miran hacia fuera.
    fn volumen(malla: &Malla) -> f32 {
        let caras = malla.0.chunks_exact(POR_VERTICE * 3);
        let trozo = |c: &[f32]| {
            let [a, b, d] = [0, 1, 2].map(|i| {
                let v = &c[i * POR_VERTICE..];
                [v[0], v[1], v[2]]
            });
            escalar(a, vectorial(b, d)) / 6.0
        };
        caras.map(trozo).sum()
    }

    #[test]
    fn el_bloque_de_una_torre_es_de_una_pieza_y_mira_hacia_fuera() {
        for medios in [[1.32, 5.58, 1.14], CABEZA] {
            let mut malla = Malla::default();
            poner_bloque(&mut malla, [0.0; 3], medios, [1.0; 3], 0.5);
            // Dos triángulos por cara, y nada más que los filos aparte.
            let (bloque, filos) = malla.0.split_at(12 * 3 * POR_VERTICE);
            let lleno = 8.0 * medios.iter().product::<f32>();
            assert!((volumen(&Malla(bloque.to_vec())) / lleno - 1.0).abs() < 1e-3);
            assert!(bloque.chunks(POR_VERTICE).all(|v| v[OPACIDAD] == 0.5));
            assert!(filos.chunks(POR_VERTICE).all(|v| v[OPACIDAD] == FILOS));
        }
        let mut canon = Malla::default();
        poner_canon(&mut canon, [0.0; 3], unitario([0.3, -0.5, 0.8]));
        assert!(volumen(&canon) > 1.0);
    }

    #[test]
    fn las_senales_miran_hacia_fuera_y_se_van() {
        let mut atencion = Atencion::NINGUNA;
        for (segundos, ve, se_ve) in [
            (0.5, true, true),
            (2.0, true, true),
            (1.0, false, true),
            (3.0, false, true),
            (1.1, false, false),
        ] {
            for _ in 0..(segundos * 60.0) as usize {
                atencion.avanzar(1.0 / 60.0, ve);
            }
            for ojo in [[5.0, 2.0, 0.0], [-3.0, 1.0, 4.0]] {
                let mut malla = Malla::default();
                poner_senal(&mut malla, &atencion, [0.0; 3], ojo, 1.0);
                assert_eq!(!malla.0.is_empty(), se_ve, "{segundos} {ve}");
                assert!(!se_ve || volumen(&malla) > 1e-3, "{segundos} {ve}");
                assert!(malla.0.iter().all(|n| n.is_finite()));
            }
        }
    }

    #[test]
    fn la_descarga_sale_del_centro_chisporrotea_y_se_apaga() {
        let centro = [3.0, RADIO, 5.0];
        for k in 0..200 {
            let rayos = descarga(centro, k as f32 / 16.0 + 0.01);
            let nacen = rayos.iter().filter(|r| r.puntos[0] == centro).count();
            assert_eq!(nacen, 8);
            // Todos llevan los dos tonos.
            for rayo in &rayos {
                assert_eq!(rayo.puntos.len(), rayo.claro.len());
                assert!(rayo.claro.contains(&0.0) && rayo.claro.iter().any(|c| *c > 0.9));
            }
            // Y ninguno pasa por delante del cuerpo.
            let ojo = [3.0, 2.0, 9.0];
            let mirada = unitario(resta(centro, ojo));
            let vistos = tramos(centro, ojo, k as f32 / 16.0 + 0.01);
            assert!(vistos.len() > 10);
            for (sitio, _) in vistos.iter().flat_map(|t| t.puntas) {
                let d = resta(sitio, centro);
                let lejos = largo(resta(d, por(mirada, escalar(d, mirada))));
                assert!(lejos > RADIO * 0.92, "{lejos}");
            }
            for p in rayos.iter().flat_map(|r| &r.puntos) {
                let lejos = largo(resta(*p, centro));
                assert!(p[1] > 0.0 && lejos < RADIO * 2.5, "{p:?}");
            }
        }
        // Cambia en cada chispazo, y no entre uno y otro.
        let punta = |reloj| descarga(centro, reloj)[0].puntos[8];
        assert_eq!(punta(1.01), punta(1.05));
        assert_ne!(punta(1.01), punta(1.07));
        // Con el juego abierto mucho tiempo tampoco se desborda nada.
        descarga(centro, 1e9);
        assert_eq!(fuerza_descarga((1.0, 2.0)), 1.0);
        assert!(fuerza_descarga((3.0, 0.05)) < 0.3 && fuerza_descarga((3.0, 0.0)) == 0.0);
    }

    fn mundo(mapa: &str) -> Mundo {
        let config = Config {
            columnas: 15,
            filas: 15,
            // Desde la zona segura no se dispara.
            zona_segura: 0.0,
            ..Config::default()
        }
        .sin_enemigos();
        Mundo::new(&config, Tablero::new(&config, Some(mapa)).unwrap())
    }

    #[test]
    fn la_rueda_abre_y_cierra_sin_perder_la_mira() {
        let m = mundo("");
        let mut c = Camara::new(75.0);
        let ancho = |c: &Camara| {
            let lado = suma(m.centro(), [1.0, 0.0, 0.0]);
            (c.proyectar(ZONA, lado) - c.proyectar(ZONA, m.centro())).x
        };
        let quieta = |c: &mut Camara| (0..200).for_each(|_| c.seguir(m.centro(), &m.tablero, 0.02));
        quieta(&mut c);
        let normal = ancho(&c);
        for (pasos, grados) in [(1.0, 70.0), (-2.0, 85.0), (50.0, 55.0), (-50.0, 100.0)] {
            let mut c = Camara::new(75.0);
            c.abrir(pasos);
            assert_eq!(c.apertura_pedida(), grados);
            quieta(&mut c);
            // Cerrada, todo se ve más grande.
            assert_eq!(ancho(&c) > normal, grados < 75.0);
            // La mira se ve se apunte adonde se apunte.
            for i in 0..80 {
                c.apuntar(vec2(37.0, if i < 40 { 60.0 } else { -60.0 }), 1.0);
                c.seguir(m.centro(), &m.tablero, 0.02);
                assert!(ZONA.shrink(18.0).contains(c.mira(ZONA)), "{grados} {i}");
            }
        }
    }

    #[test]
    fn el_disparo_va_por_la_linea_de_la_mira() {
        for mapa in ["", "2,1-15 1-15,2 14,1-15", "1-15,6"] {
            for alto in [
                900.0, 500.0, 300.0, 100.0, 0.0, -60.0, -150.0, -400.0, -5000.0,
            ] {
                for lado in [0.0, 120.0, -700.0] {
                    let caso = format!("{mapa} {lado} {alto}");
                    let mut m = mundo(mapa);
                    let mut c = Camara::new(75.0);
                    c.apuntar(vec2(lado, alto), 1.0);
                    for _ in 0..200 {
                        c.seguir(m.centro(), &m.tablero, 0.02);
                    }
                    assert!(ZONA.contains(c.mira(ZONA)), "{caso}");
                    assert!(c.ojo[1] > 0.3, "{caso}");
                    let mira = c.mira_en(&m);
                    let blanco = suma(mira.ojo, por(mira.rayo, mira.hasta.min(50.0)));
                    // Bajo el suelo no se apunta; más allá del borde del tablero, sí.
                    let fuera = m.tablero.altura(blanco[0], blanco[2]).is_none();
                    assert!(blanco[1] > -0.1 || fuera, "{caso} {blanco:?}");
                    // El blanco queda delante, no detrás.
                    let ([x, z], v) = (mundo::hacia(c.frente), resta(blanco, m.centro()));
                    assert!(
                        mira.hasta.is_infinite() || v[0] * x + v[2] * z > 0.2,
                        "{caso}"
                    );

                    let mut ordenes = mundo::Ordenes {
                        disparar: true,
                        mira,
                        ..Default::default()
                    };
                    let mut pasos = 0;
                    loop {
                        m.avanzar(1.0 / 60.0, &ordenes);
                        ordenes.disparar = false;
                        pasos += 1;
                        let Some(d) = m.disparos.first() else { break };
                        // A los 0,4 segundos ya está justo en la mira, y ahí se queda.
                        if pasos > 24 {
                            let lejos = (c.proyectar(ZONA, d.sitio) - c.mira(ZONA)).length();
                            assert!(lejos < 1.0, "{caso}: a {lejos} px");
                        }
                        if pasos > 300 {
                            break;
                        }
                    }
                    if let Some(d) = m.destellos.first() {
                        assert!(largo(resta(d.sitio, blanco)) < 0.25, "{caso}");
                    } else {
                        assert!(mira.hasta.is_infinite() && pasos > 300, "{caso}");
                    }
                }
            }
        }
    }

    #[test]
    fn el_frente_queda_en_linea_con_la_mira() {
        let m = mundo("");
        let mut c = Camara::new(75.0);
        c.apuntar(vec2(2000.0, 0.0), 1.0);
        c.seguir(m.centro(), &m.tablero, 0.02);
        assert!(ZONA.contains(c.mira(ZONA)));
        for _ in 0..200 {
            c.seguir(m.centro(), &m.tablero, 0.02);
        }
        let ([x, z], v) = (mundo::hacia(c.frente), resta(m.centro(), c.ojo));
        assert!((v[0] * z - v[2] * x).abs() < 1e-3);
        assert!((c.mira(ZONA).x - ZONA.center().x).abs() < 0.5);
    }

    #[test]
    fn la_matriz_coincide_con_la_proyeccion() {
        let m = mundo("");
        let mut c = Camara::new(75.0);
        c.apuntar(vec2(300.0, 0.0), 1.0);
        c.seguir(m.centro(), &m.tablero, 0.02);
        let t = c.matriz(ZONA.aspect_ratio());
        let [x, y, z] = [9.0, 0.7, 5.0];
        let fila = |f: usize| t[f] * x + t[4 + f] * y + t[8 + f] * z + t[12 + f];
        let ventana = ZONA.center() + vec2(fila(0) * 640.0, -fila(1) * 360.0) / fila(3);
        assert!((ventana - c.proyectar(ZONA, [x, y, z])).length() < 0.05);
    }

    #[test]
    fn la_camara_no_se_mete_en_los_muros() {
        let m = mundo("1-15,9.3");
        let mut c = Camara::new(75.0);
        c.seguir(m.centro(), &m.tablero, 0.02);
        assert!(
            m.tablero
                .altura(c.ojo[0], c.ojo[2])
                .is_none_or(|a| a == 0.0 || c.ojo[1] > a)
        );
        assert!(c.ojo[2] < 8.5);
    }

    #[test]
    fn un_muro_no_tapa_al_icosaedro() {
        for mapa in ["1-15,9", "1-15,10", "1-15,11"] {
            let m = mundo(mapa);
            let mut c = Camara::new(75.0);
            for _ in 0..200 {
                c.seguir(m.centro(), &m.tablero, 0.02);
            }
            let hasta = resta(c.ojo, m.centro());
            let libre = mundo::despejado(&m.tablero, m.centro(), unitario(hasta), 9.0);
            assert!(libre >= largo(hasta) - 0.1, "{mapa}");
        }
    }

    #[test]
    fn las_caras_de_las_mallas_miran_hacia_fuera() {
        let mut malla = Malla::default();
        malla.caja([0.0; 3], [1.0; 3], [1.0; 3], Some(LISA));
        poner_caja(
            &mut malla,
            [0.5; 3],
            ESQUINAS.map(|e| por(e, 0.5)),
            [1.0; 3],
        );
        for v in malla.0.chunks_exact(POR_VERTICE) {
            let fuera = resta([v[0], v[1], v[2]], [0.5; 3]);
            assert!(escalar(fuera, [v[3], v[4], v[5]]) > 0.4);
        }
        let mut m = mundo("");
        m.dianas = vec![[3.5, 3.5]];
        for v in malla_dianas(&m, [0.0; 3], [1.0; 3])
            .0
            .chunks_exact(POR_VERTICE)
        {
            let fuera = resta([v[0], v[1], v[2]], [3.5, ALTURA_DIANA, 3.5]);
            assert!(escalar(fuera, [v[3], v[4], v[5]]) > 0.1);
        }
        // La primera caja de cada premio, girada.
        for premio in PREMIOS {
            let (sitio, medios, _) = piezas(premio)[0];
            let giro = Giro::new([0.0, 1.0, 0.0], 0.7);
            let mut malla = Malla::default();
            poner_premio(&mut malla, premio, [1.0; 3], [0.0; 3], giro);
            for v in malla.0.chunks_exact(POR_VERTICE).take(36) {
                let fuera = resta([v[0], v[1], v[2]], giro.girar(sitio));
                let lejos = escalar(fuera, [v[3], v[4], v[5]]);
                assert!(
                    medios.iter().any(|m| (lejos - m).abs() < 1e-4),
                    "{premio:?}"
                );
            }
        }
    }
}
