//! Cámara y dibujo en 3D con OpenGL.

use crate::config::Config;
use crate::mates::*;
use crate::mundo::{self, ALTURA_DIANA, Mira, Mundo, RADIO_DIANA, TIEMPO_DESTELLO};
use crate::solido::RADIO;
use crate::tablero::{Cuadro, Tablero};
use eframe::egui::{self, Pos2, Rect, vec2};
use eframe::egui_glow::{CallbackFn, ShaderVersion};
use eframe::glow::{self, HasContext};
use std::sync::{Arc, Mutex};

/// Tangente de medio ángulo de visión en vertical (60 grados).
const APERTURA: f32 = 0.577_350_3;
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
}

impl Camara {
    pub fn new() -> Self {
        Self {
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

    /// Se coloca detrás del icosaedro sin meterse en los muros.
    pub fn seguir(&mut self, centro: V3, tablero: &Tablero, segundos: f32) {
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

    /// La línea de la mira, hasta el punto del tablero o de una diana que se ve en ella.
    pub fn mira_en(&self, mundo: &Mundo) -> Mira {
        let (ojo, rayo) = (self.ojo, self.rayo());
        // Lo que hay entre la cámara y el icosaedro no cuenta: dispararía hacia atrás.
        let ([x, z], hueco) = (mundo::hacia(self.frente), resta(mundo.centro(), ojo));
        let mut hasta = (hueco[0] * x + hueco[2] * z + 0.35) / self.alza.cos();
        while hasta < LEJOS {
            let punto = suma(ojo, por(rayo, hasta));
            let diana =
                |[x, z]: &[f32; 2]| largo(resta(punto, [*x, ALTURA_DIANA, *z])) < RADIO_DIANA;
            let suelo = mundo.tablero.altura(punto[0], punto[2]);
            if suelo.is_some_and(|altura| punto[1] <= altura) || mundo.dianas.iter().any(diana) {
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
        let escala = zona.height() / 2.0 / APERTURA / z;
        zona.center() + vec2(x, -y) * escala
    }

    pub fn mira(&self, zona: Rect) -> Pos2 {
        self.proyectar(zona, suma(self.ojo, self.rayo()))
    }

    /// Matriz por columnas, como la espera OpenGL.
    fn matriz(&self, aspecto: f32) -> [f32; 16] {
        let [derecha, arriba, adelante] = self.ejes();
        let cerca = 0.05;
        let a = (LEJOS + cerca) / (LEJOS - cerca);
        let b = -2.0 * LEJOS * cerca / (LEJOS - cerca);
        let filas = [
            (por(derecha, 1.0 / APERTURA / aspecto), 0.0),
            (por(arriba, 1.0 / APERTURA), 0.0),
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

/// Qué tipo de superficie es, en el extra de la malla sólida.
const LISA: V3 = [0.0; 3];
const SUELO: V3 = [1.0, 0.0, 0.0];
const PROPIA: V3 = [0.0, 1.0, 0.0];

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
            if cuadro == Cuadro::Libre || hechos[z * w + x] {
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
                _ => config.color_obstaculos,
            };
            let (min, max) = (
                [x as f32 / d, 0.0, z as f32 / d],
                [c as f32 / d, tablero.altura_de(cuadro), f as f32 / d],
            );
            malla.caja(min, max, rgb(color), Some(LISA));
        }
    }
    malla
}

fn malla_dianas(mundo: &Mundo, color: V3) -> Malla {
    let mut malla = Malla::default();
    for (i, [x, z]) in mundo.dianas.iter().enumerate() {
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

/// Un cristal es transparente: sus caras se dibujan aparte, las de detrás primero.
fn malla_icosaedro(mundo: &Mundo, color: V3) -> Malla {
    let mut malla = Malla::default();
    let centro = mundo.centro();
    for cara in mundo.solido.caras() {
        let esquinas = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        malla.triangulo(cara.map(|v| suma(v, centro)), color, 1.0, esquinas);
    }
    malla
}

/// Lo que solo es luz: el interior y el halo del icosaedro, los disparos y los destellos.
fn malla_luz(mundo: &Mundo, camara: &Camara, color: V3, diana: V3) -> Malla {
    let mut malla = Malla::default();
    let (brillo, centro) = (mundo.brillo(), mundo.centro());
    let blanco = [1.0; 3];
    malla.halo(camara, centro, RADIO * 3.2, color, 0.45 * brillo);
    malla.halo(
        camara,
        centro,
        RADIO * 1.05,
        suma(por(color, 0.75), por(blanco, 0.25)),
        0.75 * brillo,
    );
    for d in &mundo.disparos {
        for i in 0..6 {
            let cola = suma(d.sitio, por(d.rumbo, i as f32 * -0.09));
            let resto = 1.0 - i as f32 / 6.0;
            malla.halo(camara, cola, 0.24 * resto, color, resto);
        }
        malla.halo(camara, d.sitio, 0.12, blanco, 1.0);
    }
    for d in &mundo.destellos {
        let parte = d.edad / TIEMPO_DESTELLO;
        let (radio, color) = if d.diana { (1.4, diana) } else { (0.5, color) };
        malla.halo(
            camara,
            d.sitio,
            radio * (0.3 + 0.7 * parte),
            color,
            1.0 - parte,
        );
        malla.halo(
            camara,
            d.sitio,
            radio * 0.4,
            blanco,
            (1.0 - 2.0 * parte).max(0.0),
        );
    }
    malla
}

/// Luces que caben en el shader.
const LUCES: usize = 8;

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
uniform vec3 u_lineas;
uniform float u_divisiones;
uniform float u_brillo;
uniform vec4 u_luces[8];
uniform vec3 u_colores[8];
uniform vec4 u_sombra;
out vec4 f_color;

// Parte del pixel que ocupan las lineas de una cuadricula.
float cuadricula(vec2 p, float grosor) {
    vec2 ancho = fwidth(p);
    vec2 lejos = 0.5 - abs(fract(p) - 0.5);
    vec2 linea = clamp((vec2(grosor) - lejos) / max(ancho, 1e-5) + 0.5, 0.0, 1.0);
    // A lo lejos las lineas se juntan: se van borrando en vez de hacer aguas.
    linea *= clamp(1.0 - ancho * 1.6, 0.0, 1.0);
    return max(linea.x, linea.y);
}

void main() {
    if (u_modo == 2) {
        float r = 1.0 - clamp(length(v_extra.xy), 0.0, 1.0);
        f_color = vec4(v_color.rgb * v_color.a * r * r, 0.0);
        return;
    }
    vec3 normal = normalize(v_normal);
    vec3 mirada = normalize(u_ojo - v_sitio);
    if (u_modo == 1) {
        // Cristal: la luz de dentro sale por las caras segun la carga que queda.
        float frontal = abs(dot(normal, mirada));
        float borde = 1.0 - frontal;
        float luz = 0.22 + 0.16 * max(normal.y, 0.0);
        vec3 color = v_color.rgb * (luz + u_brillo * (0.25 + 0.45 * frontal));
        float lado = min(v_extra.x, min(v_extra.y, v_extra.z));
        float arista = 1.0 - smoothstep(0.0, 0.02 + fwidth(lado), lado);
        vec3 claro = mix(v_color.rgb, vec3(1.0), 0.55);
        color = mix(color, claro * (0.4 + 0.6 * u_brillo), arista * 0.9);
        // Reflejo de la luz de arriba.
        float reflejo = pow(max(dot(reflect(-mirada, normal), normalize(vec3(0.4, 1.0, 0.3))), 0.0), 24.0);
        color += 0.35 * reflejo;
        f_color = vec4(color, clamp(0.30 + 0.30 * borde * borde + 0.5 * arista + 0.3 * reflejo, 0.0, 1.0));
        return;
    }
    vec3 color = v_color.rgb;
    if (v_extra.x > 0.5) {
        float finas = u_divisiones > 1.5 ? 0.35 * cuadricula(v_sitio.xz * u_divisiones, 0.02) : 0.0;
        color = mix(color, u_lineas, max(finas, cuadricula(v_sitio.xz, 0.012)));
    }
    float alto = 0.5 + 0.5 * dot(normal, normalize(vec3(0.35, 1.0, 0.55)));
    float luz = 0.30 + 0.55 * alto;
    if (v_extra.y > 0.5) luz += 0.45;
    if (normal.y > 0.5 && v_sitio.y < u_sombra.y + 0.01) {
        luz *= 1.0 - 0.45 * (1.0 - smoothstep(0.1, u_sombra.w, distance(v_sitio.xz, u_sombra.xz)));
    }
    vec3 total = color * luz;
    for (int i = 0; i < 8; i++) {
        if (u_luces[i].w <= 0.0) continue;
        vec3 hasta = u_luces[i].xyz - v_sitio;
        float d2 = dot(hasta, hasta);
        float cara = 0.25 + 0.75 * max(dot(normal, hasta) / sqrt(d2 + 1e-4), 0.0);
        if (dot(normal, hasta) <= 0.0) cara = 0.0;
        total += (color * 0.8 + 0.2) * u_colores[i] * u_luces[i].w * cara / (1.0 + 1.4 * d2);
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
            gl.shader_source(shader, &format!("{cabecera}{codigo}"));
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
    icosaedro: Malla,
    luz: Malla,
    brillo: f32,
    luces: [f32; LUCES * 4],
    colores: [f32; LUCES * 3],
    /// Sitio y radio de la sombra.
    sombra: [f32; 4],
}

struct Pintor {
    programa: glow::Program,
    tablero: Buffer,
    movil: Buffer,
    luz: Buffer,
    cielo: V3,
    lineas: V3,
    divisiones: f32,
}

impl Pintor {
    fn pintar(&mut self, gl: &glow::Context, imagen: &Imagen) {
        // SAFETY: llamadas de OpenGL con el contexto activo. Al terminar egui repone su
        // estado, salvo la profundidad y las caras ocultas, que se dejan como estaban.
        unsafe {
            let u = |nombre| gl.get_uniform_location(self.programa, nombre);
            let modo = |n| gl.uniform_1_i32(u("u_modo").as_ref(), n);
            gl.use_program(Some(self.programa));
            gl.uniform_matrix_4_f32_slice(u("u_matriz").as_ref(), false, &imagen.matriz);
            gl.uniform_3_f32_slice(u("u_ojo").as_ref(), &imagen.ojo);
            gl.uniform_3_f32_slice(u("u_lineas").as_ref(), &self.lineas);
            gl.uniform_1_f32(u("u_divisiones").as_ref(), self.divisiones);
            gl.uniform_1_f32(u("u_brillo").as_ref(), imagen.brillo);
            gl.uniform_4_f32_slice(u("u_luces").as_ref(), &imagen.luces);
            gl.uniform_3_f32_slice(u("u_colores").as_ref(), &imagen.colores);
            gl.uniform_4_f32_slice(u("u_sombra").as_ref(), &imagen.sombra);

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

            // Las caras de detrás del cristal, la luz de dentro y las caras de delante.
            gl.depth_mask(false);
            gl.enable(glow::BLEND);
            gl.blend_equation(glow::FUNC_ADD);
            self.movil.cargar(gl, &imagen.icosaedro);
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
            gl.disable(glow::CULL_FACE);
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
}

impl Escena {
    pub fn new(gl: &glow::Context, config: &Config, tablero: &Tablero) -> Result<Self, String> {
        let mut pintor = Pintor {
            programa: compilar(gl)?,
            tablero: Buffer::new(gl)?,
            movil: Buffer::new(gl)?,
            luz: Buffer::new(gl)?,
            cielo: rgb(config.color_cielo),
            lineas: rgb(config.color_lineas),
            divisiones: tablero.divisiones as f32,
        };
        pintor.tablero.cargar(gl, &malla_tablero(config, tablero));
        Ok(Self {
            pintor: Arc::new(Mutex::new(pintor)),
            color: rgb(config.color),
            color_dianas: rgb(config.color_dianas),
        })
    }

    pub fn dibujar(&self, ui: &egui::Ui, zona: Rect, mundo: &Mundo, camara: &Camara) {
        let (mut luces, mut colores) = ([0.0; LUCES * 4], [0.0; LUCES * 3]);
        let destello = |d: &mundo::Destello| {
            let fuerza = 1.0 - d.edad / TIEMPO_DESTELLO;
            if d.diana {
                (d.sitio, 1.6 * fuerza, self.color_dianas)
            } else {
                (d.sitio, 0.6 * fuerza, self.color)
            }
        };
        // La primera es la del icosaedro: su fuerza es la energía que le queda.
        let todas = std::iter::once((mundo.centro(), 1.1 * mundo.brillo(), self.color))
            .chain(mundo.disparos.iter().map(|d| (d.sitio, 0.7, self.color)))
            .chain(mundo.destellos.iter().map(destello));
        for (i, ([x, y, z], fuerza, color)) in todas.take(LUCES).enumerate() {
            luces[i * 4..][..4].copy_from_slice(&[x, y, z, fuerza]);
            colores[i * 3..][..3].copy_from_slice(&color);
        }
        let [x, z] = mundo.sitio;
        let suelo = mundo.tablero.altura(x, z).unwrap_or(0.0);
        let imagen = Imagen {
            matriz: camara.matriz(zona.aspect_ratio()),
            ojo: camara.ojo,
            dianas: malla_dianas(mundo, self.color_dianas),
            icosaedro: malla_icosaedro(mundo, self.color),
            luz: malla_luz(mundo, camara, self.color, self.color_dianas),
            brillo: mundo.brillo(),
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
    use eframe::egui::pos2;

    const ZONA: Rect = Rect {
        min: Pos2::ZERO,
        max: pos2(1280.0, 720.0),
    };

    fn mundo(mapa: &str) -> Mundo {
        let config = Config {
            columnas: 15,
            filas: 15,
            dianas: 0,
            ..Config::default()
        };
        Mundo::new(&config, Tablero::new(&config, Some(mapa)).unwrap())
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
                    let mut c = Camara::new();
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
        let mut c = Camara::new();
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
        let mut c = Camara::new();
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
        let mut c = Camara::new();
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
            let mut c = Camara::new();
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
        for v in malla.0.chunks_exact(POR_VERTICE) {
            let fuera = resta([v[0], v[1], v[2]], [0.5; 3]);
            assert!(escalar(fuera, [v[3], v[4], v[5]]) > 0.4);
        }
        let mut m = mundo("");
        m.dianas = vec![[3.5, 3.5]];
        for v in malla_dianas(&m, [1.0; 3]).0.chunks_exact(POR_VERTICE) {
            let fuera = resta([v[0], v[1], v[2]], [3.5, ALTURA_DIANA, 3.5]);
            assert!(escalar(fuera, [v[3], v[4], v[5]]) > 0.1);
        }
    }
}
