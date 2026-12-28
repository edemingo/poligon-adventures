//! El tablero: huecos partidos en cuadros, y lo que hay en cada cuadro.
//!
//! Un hueco mide 1 x 1. La columna crece hacia +x y la fila hacia +z.

use crate::barra::{MEDIO_ANCHO, SEPARADO};
use crate::config::Config;
use crate::cuerpo::TREPAR;
use crate::mates::Azar;
use crate::mundo::RADIO;
use std::ops::RangeInclusive;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cuadro {
    Libre,
    /// Se puede saltar por encima.
    Obstaculo,
    Muro,
    /// Alto, y se puede andar por encima.
    Bloque,
    /// La cuesta de ese número, para subir a un bloque.
    Rampa(u16),
}

/// Cuesta del suelo a lo alto de un bloque.
#[derive(Clone, Copy, Debug)]
pub struct Rampa {
    pub min: [f32; 2],
    pub max: [f32; 2],
    /// 0 si sube a lo ancho y 1 si sube a lo largo; y si lo hace hacia donde crece.
    pub eje: usize,
    pub crece: bool,
    alto: f32,
}

impl Rampa {
    fn largo(&self) -> f32 {
        self.max[self.eje] - self.min[self.eje]
    }

    /// Altura en el punto de la rampa más cercano a un sitio. Al final hay un rellano en el que
    /// cabe el icosaedro: así ya está arriba cuando toca el bloque.
    pub fn altura(&self, sitio: [f32; 2]) -> f32 {
        let i = self.eje;
        let n = if self.crece {
            sitio[i] - self.min[i]
        } else {
            self.max[i] - sitio[i]
        };
        self.alto * (n / (self.largo() - CUERPO)).clamp(0.0, 1.0)
    }

    /// Dónde acaba la cuesta y empieza el rellano, en su eje.
    pub fn rellano(&self) -> f32 {
        if self.crece {
            self.max[self.eje] - CUERPO
        } else {
            self.min[self.eje] + CUERPO
        }
    }
}

#[derive(Clone, Debug)]
pub struct Tablero {
    /// Tamaño en huecos.
    pub columnas: usize,
    pub filas: usize,
    /// Cuadros por lado de cada hueco.
    pub divisiones: usize,
    altura_muro: f32,
    pub altura_obstaculo: f32,
    altura_bloque: f32,
    rampas: Vec<Rampa>,
    /// Por cada cuadro, a qué altura se está encima de lo que haya, muros incluidos.
    cimas: Vec<f32>,
    /// Radio de la zona segura que hay en la salida; 0, si no hay o ya se ha abandonado.
    pub radio_seguro: f32,
    cuadros: Vec<Cuadro>,
    /// Altura a la que se está en cada cuadro; infinita si un muro lo impide.
    apoyos: Vec<f32>,
    /// Si en cada cuadro, a ras de suelo, cabe a lo ancho un ortoedro.
    anchos: Vec<bool>,
    techo: f32,
    /// Los bloques: sus dos esquinas opuestas.
    azoteas: Vec<[[f32; 2]; 2]>,
}

/// Lo que ocupa el icosaedro alrededor de su centro, en huecos.
pub const CUERPO: f32 = 0.3;
/// Lo más que se acerca al peligro quien busca refugio: más cerca, chocaría con él.
pub const PEGADO: f32 = 1.0;
/// Lo más empinada que puede ser una rampa: lo que sube por cada hueco.
const PENDIENTE: f32 = 0.75;

impl Tablero {
    /// Con un mapa, lo que diga; si no, muros y obstáculos al azar.
    pub fn new(config: &Config, mapa: Option<&str>) -> Result<Self, String> {
        let d = config.divisiones;
        let mut tablero = Self {
            columnas: config.columnas,
            filas: config.filas,
            divisiones: d,
            altura_muro: config.altura_muros,
            altura_obstaculo: config.altura_obstaculos,
            altura_bloque: 2.0 * RADIO * config.altura_bloques,
            rampas: Vec::new(),
            cuadros: vec![Cuadro::Libre; config.columnas * config.filas * d * d],
            radio_seguro: RADIO * config.zona_segura,
            apoyos: Vec::new(),
            cimas: Vec::new(),
            anchos: Vec::new(),
            techo: 0.0,
            azoteas: Vec::new(),
        };
        match mapa {
            Some(texto) => tablero
                .leer(texto, config.con_obstaculos)
                .map_err(|e| format!("{}, {e}", config.mapa))?,
            None => {
                let obstaculos = if config.con_obstaculos {
                    config.obstaculos
                } else {
                    0
                };
                tablero.sortear(config.bloqueados, obstaculos)
            }
        }
        if tablero.tope(tablero.inicio(), CUERPO) > 0.0 {
            let [x, z] = tablero.inicio();
            return Err(format!(
                "{}: el icosaedro empieza en el hueco {},{}, que tiene que quedar libre",
                config.mapa,
                x as usize + 1,
                z as usize + 1
            ));
        }
        let ancho = tablero.ancho();
        tablero.apoyos = (0..tablero.cuadros.len())
            .map(|i| tablero.apoyo(tablero.centro_de(i % ancho, i / ancho)))
            .collect();
        tablero.cimas = (0..tablero.cuadros.len())
            .map(|i| tablero.tope(tablero.centro_de(i % ancho, i / ancho), CUERPO))
            .collect();
        tablero.techo = (tablero.cuadros.iter())
            .filter(|c| matches!(c, Cuadro::Muro | Cuadro::Bloque))
            .map(|c| tablero.altura_de(*c, [0.0; 2]))
            .fold(0.0, f32::max);
        tablero.azoteas = tablero.buscar_azoteas();
        tablero.anchos = (0..tablero.cuadros.len())
            .map(|i| tablero.tope(tablero.centro_de(i % ancho, i / ancho), SEPARADO) == 0.0)
            .collect();
        Ok(tablero)
    }

    pub fn ancho(&self) -> usize {
        self.columnas * self.divisiones
    }

    pub fn largo(&self) -> usize {
        self.filas * self.divisiones
    }

    /// Centro del hueco del que se sale.
    pub fn inicio(&self) -> [f32; 2] {
        [
            (self.columnas / 2) as f32 + 0.5,
            (self.filas / 2) as f32 + 0.5,
        ]
    }

    pub fn cuadro(&self, x: usize, z: usize) -> Cuadro {
        self.cuadros[z * self.ancho() + x]
    }

    /// Altura de lo que hay en un cuadro, en el punto suyo más cercano a un sitio.
    pub fn altura_de(&self, cuadro: Cuadro, sitio: [f32; 2]) -> f32 {
        match cuadro {
            Cuadro::Libre => 0.0,
            Cuadro::Obstaculo => self.altura_obstaculo,
            Cuadro::Muro => self.altura_muro,
            Cuadro::Bloque => self.altura_bloque,
            Cuadro::Rampa(i) => self.rampas[i as usize].altura(sitio),
        }
    }

    /// Altura de lo que hay en un punto; `None` fuera del tablero.
    pub fn altura(&self, x: f32, z: f32) -> Option<f32> {
        let d = self.divisiones as f32;
        let (c, f) = ((x * d).floor(), (z * d).floor());
        let dentro = c >= 0.0 && f >= 0.0 && c < self.ancho() as f32 && f < self.largo() as f32;
        dentro.then(|| self.altura_de(self.cuadro(c as usize, f as usize), [x, z]))
    }

    pub fn rampas(&self) -> &[Rampa] {
        &self.rampas
    }

    /// Altura de lo más alto que toca un círculo. Fuera del tablero no se puede estar.
    pub fn tope(&self, sitio: [f32; 2], radio: f32) -> f32 {
        self.lo_mas_alto(sitio, radio).0
    }

    /// Altura a la que se está en un sitio; infinita si un muro lo impide.
    fn apoyo(&self, sitio: [f32; 2]) -> f32 {
        match self.lo_mas_alto(sitio, CUERPO) {
            (_, Cuadro::Muro) => f32::INFINITY,
            (altura, _) => altura,
        }
    }

    /// Lo más alto que toca un círculo: su altura y qué es.
    fn lo_mas_alto(&self, [x, z]: [f32; 2], radio: f32) -> (f32, Cuadro) {
        if x < radio
            || z < radio
            || x > self.columnas as f32 - radio
            || z > self.filas as f32 - radio
        {
            return (f32::INFINITY, Cuadro::Muro);
        }
        let d = self.divisiones as f32;
        let tramo = |c: f32, total: usize| {
            let hasta = (((c + radio) * d) as usize).min(total - 1);
            ((c - radio) * d) as usize..=hasta
        };
        let mut tope = (0f32, Cuadro::Libre);
        for f in tramo(z, self.largo()) {
            for c in tramo(x, self.ancho()) {
                let cerca = |n: f32, i: usize| n - n.clamp(i as f32 / d, (i + 1) as f32 / d);
                if cerca(x, c).hypot(cerca(z, f)) < radio - 1e-4 {
                    let cuadro = self.cuadro(c, f);
                    let altura = self.altura_de(cuadro, [x, z]);
                    if altura > tope.0 {
                        tope = (altura, cuadro);
                    }
                }
            }
        }
        tope
    }

    /// Lee las coordenadas de un mapa. Las líneas con '=' son parámetros de `Config`. Los
    /// obstáculos se comprueban siempre, aunque no se pongan.
    fn leer(&mut self, texto: &str, con_obstaculos: bool) -> Result<(), String> {
        let d = self.divisiones;
        for (i, linea) in texto.lines().enumerate() {
            if linea.trim_start().starts_with('#') || linea.contains('=') {
                continue;
            }
            for palabra in linea.split_whitespace() {
                let error = |motivo: String| format!("línea {}: '{palabra}' {motivo}", i + 1);
                // Una rampa se escribe con la flecha de hacia dónde sube.
                let cuesta = match palabra.as_bytes()[0] {
                    b'>' => Some((0, true)),
                    b'<' => Some((0, false)),
                    b'v' => Some((1, true)),
                    b'^' => Some((1, false)),
                    _ => None,
                };
                let (mut cuadro, resto) = match palabra.as_bytes()[0] {
                    _ if cuesta.is_some() => (Cuadro::Libre, &palabra[1..]),
                    b'o' => (Cuadro::Obstaculo, &palabra[1..]),
                    b'b' => (Cuadro::Bloque, &palabra[1..]),
                    _ => (Cuadro::Muro, palabra),
                };
                let (cols, fils) = (resto.split_once(','))
                    .and_then(|(c, f)| Some((leer_tramo(c, d)?, leer_tramo(f, d)?)))
                    .ok_or_else(|| {
                        error(format!(
                            "no es una coordenada columna,fila (cuadros de .1 a .{d})"
                        ))
                    })?;
                if *cols.end() >= self.ancho() || *fils.end() >= self.largo() {
                    return Err(error(format!(
                        "queda fuera del tablero de {}x{}",
                        self.columnas, self.filas
                    )));
                }
                if let Some((eje, crece)) = cuesta {
                    let en_huecos = |c: usize| c as f32 / d as f32;
                    let rampa = Rampa {
                        min: [en_huecos(*cols.start()), en_huecos(*fils.start())],
                        max: [en_huecos(cols.end() + 1), en_huecos(fils.end() + 1)],
                        eje,
                        crece,
                        alto: self.altura_bloque,
                    };
                    let minimo = self.altura_bloque / PENDIENTE + CUERPO;
                    if rampa.largo() < minimo {
                        return Err(error(format!(
                            "es una rampa demasiado empinada: tiene que medir {minimo:.1} huecos"
                        )));
                    }
                    cuadro = Cuadro::Rampa(self.rampas.len() as u16);
                    self.rampas.push(rampa);
                }
                if cuadro != Cuadro::Obstaculo || con_obstaculos {
                    self.poner(cols, fils, cuadro);
                }
            }
        }
        Ok(())
    }

    fn poner(&mut self, cols: RangeInclusive<usize>, fils: RangeInclusive<usize>, cuadro: Cuadro) {
        let ancho = self.ancho();
        for f in fils {
            self.cuadros[f * ancho + cols.start()..=f * ancho + cols.end()].fill(cuadro);
        }
    }

    fn poner_hueco(&mut self, (c, f): (usize, usize), cuadro: Cuadro) {
        let d = self.divisiones;
        self.poner(c * d..=(c + 1) * d - 1, f * d..=(f + 1) * d - 1, cuadro);
    }

    /// Pone muros de un hueco sin cortar el paso a ninguna parte, y vallas en huecos libres.
    fn sortear(&mut self, muros: usize, obstaculos: usize) {
        let mut azar = Azar::new();
        let inicio = (self.columnas / 2, self.filas / 2);
        let mut huecos: Vec<_> = (0..self.columnas * self.filas)
            .map(|i| (i % self.columnas, i / self.columnas))
            .filter(|h| *h != inicio)
            .collect();
        azar.barajar(&mut huecos);
        let mut bloqueados = vec![false; self.columnas * self.filas];
        let mut puestos = 0;
        huecos.retain(|&(c, f)| {
            let i = f * self.columnas + c;
            if puestos < muros {
                bloqueados[i] = true;
                puestos += 1;
                if comunicados(&bloqueados, self.columnas, inicio) {
                    self.poner_hueco((c, f), Cuadro::Muro);
                    return false;
                }
                bloqueados[i] = false;
                puestos -= 1;
            }
            true
        });
        if puestos < muros {
            eprintln!("aviso: solo caben {puestos} muros de {muros}");
        }
        let d = self.divisiones;
        for &(c, f) in huecos.iter().take(obstaculos) {
            let (cols, fils) = (c * d..=(c + 1) * d - 1, f * d..=(f + 1) * d - 1);
            if azar.menor(2) == 0 {
                self.poner(cols, f * d + d / 2..=f * d + d / 2, Cuadro::Obstaculo);
            } else {
                self.poner(c * d + d / 2..=c * d + d / 2, fils, Cuadro::Obstaculo);
            }
        }
    }

    /// Por cada cuadro, si el icosaedro puede llegar a tener el centro ahí.
    pub fn alcanzables(&self) -> Vec<bool> {
        let (ancho, largo) = (self.ancho(), self.largo());
        let [x, z] = self.inicio().map(|c| (c * self.divisiones as f32) as usize);
        let mut vistos = vec![false; ancho * largo];
        vistos[z * ancho + x] = true;
        let mut pendientes = vec![(x, z)];
        while let Some((x, z)) = pendientes.pop() {
            for (c, f) in [
                (x.wrapping_sub(1), z),
                (x + 1, z),
                (x, z.wrapping_sub(1)),
                (x, z + 1),
            ] {
                if c < ancho && f < largo && !vistos[f * ancho + c] && self.sube((x, z), (c, f)) {
                    vistos[f * ancho + c] = true;
                    pendientes.push((c, f));
                }
            }
        }
        vistos
    }

    pub fn centro_de(&self, x: usize, z: usize) -> [f32; 2] {
        [x, z].map(|c| (c as f32 + 0.5) / self.divisiones as f32)
    }

    /// Altura a la que se está en un cuadro; infinita si un muro lo impide.
    fn apoyo_en(&self, x: usize, z: usize) -> f32 {
        self.apoyos[z * self.ancho() + x]
    }

    /// Las alturas de los cuadros en los que puede estar uno: los que trepan, también en los muros.
    fn apoyos_de(&self, trepa: bool) -> &[f32] {
        if trepa { &self.cimas } else { &self.apoyos }
    }

    fn cabe(&self, x: usize, z: usize) -> bool {
        self.apoyo_en(x, z).is_finite()
    }

    /// Si se puede pasar de un cuadro al de al lado: por una cuesta, de un salto o dejándose
    /// caer desde cualquier altura.
    fn sube(&self, desde: (usize, usize), hasta: (usize, usize)) -> bool {
        let sube = self.apoyo_en(hasta.0, hasta.1) - self.apoyo_en(desde.0, desde.1);
        sube <= self.altura_obstaculo + 1e-4
    }

    /// Si un enemigo puede estar en un sitio.
    pub fn cabe_en(&self, sitio: [f32; 2]) -> bool {
        self.apoyo(sitio).is_finite() && !self.a_salvo(sitio, CUERPO)
    }

    /// Si un sitio está en la zona segura, o a menos de cierta distancia de ella.
    pub fn a_salvo(&self, sitio: [f32; 2], margen: f32) -> bool {
        let inicio = self.inicio();
        self.radio_seguro > 0.0
            && (sitio[0] - inicio[0]).hypot(sitio[1] - inicio[1]) < self.radio_seguro + margen
    }

    /// Altura de lo que hay en un sitio para un enemigo, que no puede pisar la zona segura.
    pub fn tope_enemigo(&self, sitio: [f32; 2]) -> f32 {
        if self.a_salvo(sitio, CUERPO) {
            f32::INFINITY
        } else {
            self.tope(sitio, CUERPO)
        }
    }

    fn cabe_enemigo(&self, x: usize, z: usize, trepa: bool) -> bool {
        self.apoyos_de(trepa)[z * self.ancho() + x].is_finite()
            && !self.a_salvo(self.centro_de(x, z), CUERPO)
    }

    /// Si un punto de un ortoedro puede estar en un sitio. No sube a los bloques ni salta.
    pub fn cabe_ancho(&self, sitio: [f32; 2]) -> bool {
        self.tope(sitio, SEPARADO) == 0.0 && !self.a_salvo(sitio, SEPARADO)
    }

    /// Los cuadros por los que anda un ortoedro: la zona más grande de todas las que están
    /// comunicadas para uno tan ancho.
    pub fn anchurosos(&self) -> Vec<bool> {
        let (ancho, total) = (self.ancho(), self.cuadros.len());
        let vale = |i: usize| {
            self.anchos[i] && !self.a_salvo(self.centro_de(i % ancho, i / ancho), SEPARADO)
        };
        let mut visto = vec![false; total];
        let mut mejor = Vec::new();
        for desde in 0..total {
            if visto[desde] || !vale(desde) {
                continue;
            }
            visto[desde] = true;
            let mut zona = vec![desde];
            let mut n = 0;
            while let Some(&i) = zona.get(n) {
                n += 1;
                // Los del borde del tablero nunca valen, así que siempre hay vecinos.
                for otro in [i - 1, i + 1, i - ancho, i + ancho] {
                    if !visto[otro] && vale(otro) {
                        visto[otro] = true;
                        zona.push(otro);
                    }
                }
            }
            if zona.len() > mejor.len() {
                mejor = zona;
            }
        }
        let mut dentro = vec![false; total];
        mejor.into_iter().for_each(|i| dentro[i] = true);
        dentro
    }

    /// La altura del edificio más alto que hay: muros y bloques.
    pub fn techo(&self) -> f32 {
        self.techo
    }

    pub fn azoteas(&self) -> &[[[f32; 2]; 2]] {
        &self.azoteas
    }

    pub fn altura_bloque(&self) -> f32 {
        self.altura_bloque
    }

    /// Los bloques que hay, juntando los cuadros que se tocan.
    fn buscar_azoteas(&self) -> Vec<[[f32; 2]; 2]> {
        let (ancho, largo) = (self.ancho(), self.largo());
        let mut visto = vec![false; self.cuadros.len()];
        let mut azoteas = Vec::new();
        for desde in 0..visto.len() {
            let mut pendientes = vec![desde];
            let (mut min, mut max) = ([usize::MAX; 2], [0; 2]);
            while let Some(i) = pendientes.pop() {
                if visto[i] || self.cuadros[i] != Cuadro::Bloque {
                    continue;
                }
                visto[i] = true;
                let (c, f) = (i % ancho, i / ancho);
                for (e, n) in [c, f].into_iter().enumerate() {
                    min[e] = min[e].min(n);
                    max[e] = max[e].max(n + 1);
                }
                pendientes.extend((c > 0).then(|| i - 1));
                pendientes.extend((c + 1 < ancho).then_some(i + 1));
                pendientes.extend((f > 0).then(|| i - ancho));
                pendientes.extend((f + 1 < largo).then_some(i + ancho));
            }
            if max[0] > 0 {
                azoteas.push([min, max].map(|p| p.map(|n| n as f32 / self.divisiones as f32)));
            }
        }
        azoteas
    }

    /// Si un punto de un ortoedro cabe a una altura, con algo de holgura.
    pub fn cabe_a(&self, sitio: [f32; 2], altura: f32, holgura: f32) -> bool {
        self.tope(sitio, MEDIO_ANCHO + holgura) <= altura + 0.05 && !self.a_salvo(sitio, SEPARADO)
    }

    /// Si un punto de un ortoedro no toca nada con los lados.
    pub fn pasa_ancho(&self, sitio: [f32; 2]) -> bool {
        self.tope(sitio, MEDIO_ANCHO) == 0.0
    }

    /// Si un ortoedro puede llevar su parte delantera de un sitio a otro en línea recta.
    pub fn recto_ancho(&self, a: [f32; 2], b: [f32; 2]) -> bool {
        let pasos = ((a[0] - b[0]).hypot(a[1] - b[1]) / 0.1).ceil().max(1.0);
        (1..=pasos as usize)
            .all(|i| self.cabe_ancho([0, 1].map(|e| a[e] + (b[e] - a[e]) * i as f32 / pasos)))
    }

    /// El camino de la parte delantera de un ortoedro. Si el final está donde no cabe, lo más cerca
    /// que pueda. Vacío si no lo hay. `libre` dice por dónde no le estorba su propio cuerpo.
    pub fn camino_ancho(
        &self,
        desde: [f32; 2],
        hasta: [f32; 2],
        libre: impl Fn([f32; 2]) -> bool,
    ) -> Vec<[f32; 2]> {
        let d = self.divisiones as f32;
        let cabe = |sitio: [f32; 2]| {
            let [x, z] = sitio.map(|c| (c * d) as usize);
            self.anchos[z * self.ancho() + x] && !self.a_salvo(sitio, SEPARADO) && libre(sitio)
        };
        let cerca = |sitio: [f32; 2], alcance: isize| {
            let [x, z] = sitio.map(|c| (c * d) as isize);
            let filas = (z - alcance).max(0)..=(z + alcance).min(self.largo() as isize - 1);
            let columnas = (x - alcance).max(0)..=(x + alcance).min(self.ancho() as isize - 1);
            filas
                .flat_map(|f| columnas.clone().map(move |c| (c, f)))
                .map(|(c, f)| self.centro_de(c as usize, f as usize))
                .filter(|p| cabe(*p))
                .map(|p| ((p[0] - sitio[0]).hypot(p[1] - sitio[1]), p))
                .min_by(|a, b| a.0.total_cmp(&b.0))
                .map(|(_, p)| p)
        };
        match (cerca(desde, 3), cerca(hasta, 8)) {
            (Some(desde), Some(hasta)) => self.camino(desde, hasta, cabe),
            _ => Vec::new(),
        }
    }

    /// Si un enemigo puede ir de un sitio a otro en línea recta, sin trepar por el camino. Los que
    /// trepan pueden ir por encima de los muros.
    pub fn recto(&self, a: [f32; 2], b: [f32; 2], trepa: bool) -> bool {
        let pasos = ((a[0] - b[0]).hypot(a[1] - b[1]) / 0.1).ceil().max(1.0);
        let mut altura = self.tope(a, CUERPO);
        (1..=pasos as usize).all(|i| {
            let parte = i as f32 / pasos;
            let sitio = [0, 1].map(|e| a[e] + (b[e] - a[e]) * parte);
            let ahora = if trepa {
                self.tope(sitio, CUERPO)
            } else {
                self.apoyo(sitio)
            };
            let antes = std::mem::replace(&mut altura, ahora);
            altura - antes <= self.altura_obstaculo + 1e-4 && !self.a_salvo(sitio, CUERPO)
        })
    }

    /// El cuadro más cercano a un sitio en el que puede estar un enemigo, a ser posible a la
    /// misma altura.
    fn cuadro_cerca(&self, sitio: [f32; 2], trepa: bool) -> Option<(usize, usize)> {
        // Al que está en lo alto de un muro, los que no trepan se le acercan lo que pueden.
        (self.cuadro_a(sitio, 2, trepa)).or_else(|| self.cuadro_a(sitio, 6, trepa))
    }

    fn cuadro_a(&self, sitio: [f32; 2], radio: isize, trepa: bool) -> Option<(usize, usize)> {
        let [x, z] = sitio.map(|c| (c * self.divisiones as f32) as isize);
        let mut mejor: Option<(f32, (usize, usize))> = None;
        let altura = self.tope(sitio, CUERPO).min(self.altura_bloque);
        for f in (z - radio).max(0)..=(z + radio).min(self.largo() as isize - 1) {
            for c in (x - radio).max(0)..=(x + radio).min(self.ancho() as isize - 1) {
                let (c, f) = (c as usize, f as usize);
                let [a, b] = self.centro_de(c, f);
                let lejos = (a - sitio[0]).hypot(b - sitio[1])
                    + (self.apoyos_de(trepa)[f * self.ancho() + c] - altura).abs();
                if self.cabe_enemigo(c, f, trepa) && mejor.is_none_or(|(d, _)| lejos < d) {
                    mejor = Some((lejos, (c, f)));
                }
            }
        }
        mejor.map(|(_, cuadro)| cuadro)
    }

    /// El camino más corto de un enemigo de un sitio a otro, de cuadro en cuadro y sin salir de
    /// donde se permita. Vacío si no lo hay.
    pub fn camino(
        &self,
        desde: [f32; 2],
        hasta: [f32; 2],
        permitido: impl Fn([f32; 2]) -> bool,
    ) -> Vec<[f32; 2]> {
        let cerca = |sitio| self.cuadro_cerca(sitio, false);
        let (Some(desde), Some(hasta)) = (cerca(desde), cerca(hasta)) else {
            return Vec::new();
        };
        // Se busca desde el final, y así cada cuadro sabe cuál es el siguiente.
        let (ancho, largo) = (self.ancho(), self.largo());
        let indice = |(x, z): (usize, usize)| z * ancho + x;
        let mut siguiente = vec![usize::MAX; ancho * largo];
        siguiente[indice(hasta)] = indice(hasta);
        let mut pendientes = std::collections::VecDeque::from([hasta]);
        while let Some((x, z)) = pendientes.pop_front() {
            if (x, z) == desde {
                break;
            }
            for vecino in [
                (x.wrapping_sub(1), z),
                (x + 1, z),
                (x, z.wrapping_sub(1)),
                (x, z + 1),
            ] {
                let (c, f) = vecino;
                if c < ancho
                    && f < largo
                    && siguiente[indice(vecino)] == usize::MAX
                    && self.cabe_enemigo(c, f, false)
                    && self.sube(vecino, (x, z))
                    && permitido(self.centro_de(c, f))
                {
                    siguiente[indice(vecino)] = indice((x, z));
                    pendientes.push_back(vecino);
                }
            }
        }
        let mut camino = Vec::new();
        let mut i = indice(desde);
        while siguiente[i] != usize::MAX {
            camino.push(self.centro_de(i % ancho, i / ancho));
            if i == indice(hasta) {
                return camino;
            }
            i = siguiente[i];
        }
        Vec::new()
    }

    /// El camino más rápido de uno que trepa: puede pasar por encima de todo, pero subir por una pared
    /// le cuesta lo que tarda. Vacío si no lo hay.
    pub fn camino_trepando(&self, desde: [f32; 2], hasta: [f32; 2]) -> Vec<[f32; 2]> {
        let cerca = |sitio| self.cuadro_cerca(sitio, true);
        let (Some(desde), Some(hasta)) = (cerca(desde), cerca(hasta)) else {
            return Vec::new();
        };
        let (ancho, largo) = (self.ancho(), self.largo());
        let indice = |(x, z): (usize, usize)| z * ancho + x;
        // Lo que cuesta subir una altura, en cuadros.
        let cuesta = |sube: f32| {
            if sube <= self.altura_obstaculo + 1e-4 {
                1
            } else {
                1 + (sube * self.divisiones as f32 / TREPAR).ceil() as usize
            }
        };
        // Lo que como poco falta para llegar: así se mira primero hacia donde está.
        let lejos = |(x, z): (usize, usize)| x.abs_diff(desde.0) + z.abs_diff(desde.1);
        // Se busca desde el final. Los pendientes van por turnos, según lo que costaría en total.
        let turnos = cuesta(self.techo) + 2;
        let mut pendientes = vec![Vec::new(); turnos];
        let mut falta = vec![usize::MAX; ancho * largo];
        let mut siguiente = vec![usize::MAX; ancho * largo];
        (falta[indice(hasta)], siguiente[indice(hasta)]) = (0, indice(hasta));
        let (mut turno, mut quedan) = (lejos(hasta), 1);
        pendientes[turno % turnos].push(hasta);
        'busca: while quedan > 0 {
            // Los que se añaden a este turno también se miran en él.
            while let Some((x, z)) = pendientes[turno % turnos].pop() {
                quedan -= 1;
                let hecho = falta[indice((x, z))];
                if hecho + lejos((x, z)) != turno {
                    continue;
                }
                if (x, z) == desde {
                    break 'busca;
                }
                for vecino in [
                    (x.wrapping_sub(1), z),
                    (x + 1, z),
                    (x, z.wrapping_sub(1)),
                    (x, z + 1),
                ] {
                    let (c, f) = vecino;
                    if c >= ancho || f >= largo || !self.cabe_enemigo(c, f, true) {
                        continue;
                    }
                    let i = indice(vecino);
                    let nueva = hecho + cuesta(self.cimas[indice((x, z))] - self.cimas[i]);
                    if nueva < falta[i] {
                        (falta[i], siguiente[i]) = (nueva, indice((x, z)));
                        pendientes[(nueva + lejos(vecino)) % turnos].push(vecino);
                        quedan += 1;
                    }
                }
            }
            turno += 1;
        }
        let mut camino = Vec::new();
        let mut i = indice(desde);
        while siguiente[i] != usize::MAX {
            camino.push(self.centro_de(i % ancho, i / ancho));
            if i == indice(hasta) {
                return camino;
            }
            i = siguiente[i];
        }
        Vec::new()
    }

    /// El camino de un enemigo al sitio más cercano que lo oculte de un peligro, sin acercarse
    /// mucho a él si puede evitarlo. Si no hay ninguno, al más alejado del peligro.
    pub fn refugio(
        &self,
        desde: [f32; 2],
        peligro: [f32; 2],
        alcance: f32,
        trepa: bool,
        oculto: impl Fn([f32; 2]) -> bool,
    ) -> Vec<[f32; 2]> {
        let apoyos = self.apoyos_de(trepa);
        let Some(desde) = self.cuadro_cerca(desde, trepa) else {
            return Vec::new();
        };
        let (ancho, largo) = (self.ancho(), self.largo());
        let indice = |(x, z): (usize, usize)| z * ancho + x;
        let lejos = |(x, z): (usize, usize)| {
            let [a, b] = self.centro_de(x, z);
            (a - peligro[0]).hypot(b - peligro[1])
        };
        let alcance = (alcance * self.divisiones as f32) as usize;
        let prudente = lejos(desde) * 0.6;
        let mut anterior = vec![usize::MAX; ancho * largo];
        anterior[indice(desde)] = indice(desde);
        let mut pendientes = std::collections::VecDeque::from([(desde, 0)]);
        let (mut elegido, mut expuesto, mut ultimo) = (None, None, desde);
        while let Some(((x, z), pasos)) = pendientes.pop_front() {
            // Mirar si se ve es lento: basta con uno de cada cuatro cuadros.
            if x % 2 == 0 && z % 2 == 0 {
                let cerca = lejos((x, z)) < prudente;
                if !(cerca && expuesto.is_some()) && oculto(self.centro_de(x, z)) {
                    if !cerca {
                        elegido = Some((x, z));
                        break;
                    }
                    expuesto = Some((x, z));
                }
            }
            if lejos((x, z)) > lejos(ultimo) {
                ultimo = (x, z);
            }
            if pasos == alcance {
                continue;
            }
            for vecino in [
                (x.wrapping_sub(1), z),
                (x + 1, z),
                (x, z.wrapping_sub(1)),
                (x, z + 1),
            ] {
                let (c, f) = vecino;
                if c < ancho
                    && f < largo
                    && anterior[indice(vecino)] == usize::MAX
                    && self.cabe_enemigo(c, f, trepa)
                    && apoyos[indice(vecino)] - apoyos[indice((x, z))]
                        <= self.altura_obstaculo + 1e-4
                    && (lejos(vecino) > PEGADO || lejos(vecino) > lejos((x, z)))
                {
                    anterior[indice(vecino)] = indice((x, z));
                    pendientes.push_back((vecino, pasos + 1));
                }
            }
        }
        let mut i = indice(elegido.or(expuesto).unwrap_or(ultimo));
        let mut camino = Vec::new();
        while i != indice(desde) {
            camino.push(self.centro_de(i % ancho, i / ancho));
            i = anterior[i];
        }
        // Primero al centro de donde está: pegado a una esquina quizá no pueda ir recto al siguiente.
        camino.push(self.centro_de(desde.0, desde.1));
        camino.reverse();
        camino
    }

    /// Un paseo de un enemigo a un sitio al azar de los que alcanza sin salir de donde se permita, de
    /// los más alejados. Vacío si no puede ir a ninguno.
    pub fn paseo(
        &self,
        desde: [f32; 2],
        azar: &mut Azar,
        permitido: impl Fn([f32; 2]) -> bool,
    ) -> Vec<[f32; 2]> {
        let Some(desde) = self.cuadro_cerca(desde, false) else {
            return Vec::new();
        };
        let (ancho, largo) = (self.ancho(), self.largo());
        let mut anterior = std::collections::HashMap::from([(desde, desde)]);
        // Por orden de lo que se tarda en llegar.
        let mut vistos = vec![desde];
        let mut i = 0;
        while let Some(&(x, z)) = vistos.get(i) {
            i += 1;
            for vecino in [
                (x.wrapping_sub(1), z),
                (x + 1, z),
                (x, z.wrapping_sub(1)),
                (x, z + 1),
            ] {
                let (c, f) = vecino;
                if c < ancho
                    && f < largo
                    && !anterior.contains_key(&vecino)
                    && self.cabe_enemigo(c, f, false)
                    && self.sube((x, z), vecino)
                    && permitido(self.centro_de(c, f))
                {
                    anterior.insert(vecino, (x, z));
                    vistos.push(vecino);
                }
            }
        }
        // Uno de la mitad más lejana.
        let mitad = vistos.len() / 2;
        let elegido = mitad + (azar.parte() * (vistos.len() - mitad) as f32) as usize;
        let mut cuadro = vistos[elegido.min(vistos.len() - 1)];
        let mut camino = Vec::new();
        while cuadro != desde {
            camino.push(self.centro_de(cuadro.0, cuadro.1));
            cuadro = anterior[&cuadro];
        }
        let centro = self.centro_de(desde.0, desde.1);
        if !camino.is_empty() && permitido(centro) {
            camino.push(centro);
        }
        camino.reverse();
        camino
    }

    /// Si hay sitios donde cabría el icosaedro pero a los que no puede llegar.
    pub fn aislados(&self) -> bool {
        let vistos = self.alcanzables();
        (0..vistos.len()).any(|i| !vistos[i] && self.cabe(i % self.ancho(), i / self.ancho()))
    }
}

/// Lee "5", "3-8", "5.2" o "5.2-6.1" como un tramo de cuadros. "5" es el hueco 5 entero y
/// "5.2", el segundo cuadro del hueco 5.
fn leer_tramo(texto: &str, divisiones: usize) -> Option<RangeInclusive<usize>> {
    let leer = |texto: &str| {
        let (hueco, cuadro) = match texto.split_once('.') {
            Some((hueco, cuadro)) => (hueco, Some(cuadro.parse::<usize>().ok()?)),
            None => (texto, None),
        };
        let base = hueco
            .parse::<usize>()
            .ok()?
            .checked_sub(1)?
            .checked_mul(divisiones)?;
        match cuadro {
            None => Some((base, base + divisiones - 1)),
            Some(n) => (1..=divisiones)
                .contains(&n)
                .then(|| (base + n - 1, base + n - 1)),
        }
    };
    let (desde, hasta) = texto.split_once('-').unwrap_or((texto, texto));
    let (desde, hasta) = (leer(desde)?.0, leer(hasta)?.1);
    (desde <= hasta).then_some(desde..=hasta)
}

/// Si se puede ir de un hueco libre a todos los demás.
fn comunicados(bloqueados: &[bool], columnas: usize, inicio: (usize, usize)) -> bool {
    let filas = bloqueados.len() / columnas;
    let mut vistos = bloqueados.to_vec();
    vistos[inicio.1 * columnas + inicio.0] = true;
    let mut pendientes = vec![inicio];
    while let Some((x, z)) = pendientes.pop() {
        for (c, f) in [
            (x.wrapping_sub(1), z),
            (x + 1, z),
            (x, z.wrapping_sub(1)),
            (x, z + 1),
        ] {
            if c < columnas && f < filas && !vistos[f * columnas + c] {
                vistos[f * columnas + c] = true;
                pendientes.push((c, f));
            }
        }
    }
    vistos.iter().all(|v| *v)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn con(mapa: &str) -> Result<Tablero, String> {
        let config = Config {
            columnas: 9,
            filas: 7,
            con_obstaculos: true,
            ..Config::default()
        };
        Tablero::new(&config, Some(mapa))
    }

    #[test]
    fn lee_huecos_y_cuadros() {
        let t = con("# nota\nvelocidad = 3\n1-2,1 o9.2-9.4,7.3\n").unwrap();
        let cuenta = |que| {
            (0..45 * 35)
                .filter(|i| t.cuadro(i % 45, i / 45) == que)
                .count()
        };
        assert_eq!((cuenta(Cuadro::Muro), cuenta(Cuadro::Obstaculo)), (50, 3));
        assert_eq!(t.cuadro(9, 4), Cuadro::Muro);
        assert_eq!(t.cuadro(41, 32), Cuadro::Obstaculo);
    }

    #[test]
    fn rechaza_mapas_no_validos() {
        for mapa in [
            "10,1", "1,8", "0,1", "1", "3-2,1", "1.6,1", "1.0,1", "x1,1", "5,4", "o5.3,4.3",
        ] {
            assert!(con(mapa).is_err(), "{mapa}");
        }
        assert!(con("\n10,1").unwrap_err().contains("línea 2"));
    }

    #[test]
    fn sin_activarlos_no_hay_obstaculos_ni_en_el_mapa_ni_al_azar() {
        for mapa in [Some(include_str!("../levels/default/mapa1.txt")), None] {
            let cuantos = |con_obstaculos| {
                let config = Config {
                    columnas: 60,
                    filas: 60,
                    con_obstaculos,
                    ..Config::default()
                };
                let t = Tablero::new(&config, mapa).unwrap();
                assert!(!t.aislados());
                let hay = |que| t.cuadros.iter().filter(|c| **c == que).count();
                (hay(Cuadro::Obstaculo), hay(Cuadro::Muro))
            };
            let ((ninguno, muros), (varios, iguales)) = (cuantos(false), cuantos(true));
            assert!(ninguno == 0 && varios > 0 && muros == iguales && muros > 0);
        }
        assert!(!Config::default().con_obstaculos);
    }

    #[test]
    fn las_rampas_suben_hasta_el_bloque_sin_escalones() {
        for (mapa, desde, hasta) in [
            ("b7-9,1-7 >1-6,2-3", [0.5, 2.0], [7.5, 2.0]),
            ("b1-3,1-7 <4-9,2-3", [8.6, 2.0], [2.0, 2.0]),
        ] {
            let t = con(mapa).unwrap();
            // Cuatro veces lo que mide el icosaedro.
            assert!((t.tope(hasta, CUERPO) - 3.2).abs() < 1e-5);
            let mut antes = t.tope(desde, CUERPO);
            for i in 1..=200 {
                let x = desde[0] + (hasta[0] - desde[0]) * i as f32 / 200.0;
                let altura = t.tope([x, 2.0], CUERPO);
                assert!(altura >= antes && altura - antes < 0.04, "{mapa} {x}");
                antes = altura;
            }
            assert!(t.recto(desde, hasta, false) && !t.aislados());
            // Por la pared del bloque no se sube, pero sí se puede uno dejar caer.
            let abajo = [desde[0], 6.0];
            assert!(
                !t.recto(abajo, [hasta[0], 6.0], false) && t.recto([hasta[0], 6.0], abajo, false)
            );
            let camino = t.camino(abajo, [hasta[0], 6.0], |_| true);
            assert!(
                camino
                    .iter()
                    .any(|p| (1.0..3.0).contains(&t.tope(*p, CUERPO)))
            );
        }
        // Sin rampa no se llega arriba, y muy corta no vale.
        assert!(con("b7-9,1-7").unwrap().aislados());
        assert!(con("b7-9,1-7 >5-6,2").unwrap_err().contains("empinada"));
    }

    #[test]
    fn se_llega_a_todas_partes_en_todos_los_niveles_y_cada_bloque_tiene_una_rampa() {
        // Las pruebas se ejecutan en la carpeta del proyecto, donde están los mapas.
        for (serie, total) in [("levels/default", 11), ("levels/theHunt", 6)] {
            let args = ["--plantilla".to_owned(), serie.to_owned()];
            let niveles = Config::leer("", &args, |mapa| {
                std::fs::read_to_string(mapa).map_err(|e| format!("{mapa}: {e}"))
            });
            let niveles = niveles.unwrap();
            let ficha = std::fs::read_to_string(format!("{serie}/README.md")).unwrap();
            assert_eq!(niveles.len(), total);
            let mut antes = 0;
            for (i, (config, texto)) in niveles.into_iter().enumerate() {
                let (mapa, texto) = (&config.mapa, texto.unwrap());
                let t = Tablero::new(&config, Some(&texto)).unwrap();
                comprobar(mapa, &texto, &t);
                let clases = config.clases.each_ref().map(|c| c.cuantos);
                let cuantos = clases.iter().sum();
                // La ficha de los niveles dice los mismos.
                let [a, b, c, d, e, _, f] = clases;
                let fila = format!(
                    "| {} | {a} | {b} | {c} | {d} | {e} | {f} | {cuantos} |",
                    i + 1
                );
                assert!(ficha.contains(&fila), "{fila}");
                // Cada nivel tiene más enemigos que el anterior, y caben todos. El 6 de la
                // primera serie tiene menos, pero más duros: desde él hay hexaedros que pasan a
                // ser dodecaedros. En el último solo está el jefe.
                assert_eq!(config.jefe, i + 1 == total);
                assert!(
                    if config.jefe {
                        cuantos == 0
                    } else {
                        cuantos > antes || mapa == "levels/default/mapa6.txt"
                    },
                    "{mapa}"
                );
                antes = cuantos;
                assert_eq!(crate::mundo::Mundo::new(&config, t).total_enemigos, cuantos);
            }
        }
    }

    fn comprobar(mapa: &str, texto: &str, t: &Tablero) {
        assert!(!t.aislados(), "{mapa}");
        // De todas partes se puede volver a la salida: nadie se queda encerrado al caer.
        let inicio = t.inicio().map(|c| (c * t.divisiones as f32) as usize);
        let (ancho, largo) = (t.ancho(), t.largo());
        let mut vuelve = vec![false; ancho * largo];
        vuelve[inicio[1] * ancho + inicio[0]] = true;
        let mut pendientes = vec![(inicio[0], inicio[1])];
        while let Some((x, z)) = pendientes.pop() {
            for (c, f) in [(x - 1, z), (x + 1, z), (x, z - 1), (x, z + 1)] {
                if !vuelve[f * ancho + c] && t.cabe(c, f) && t.sube((c, f), (x, z)) {
                    vuelve[f * ancho + c] = true;
                    pendientes.push((c, f));
                }
            }
        }
        let encerrado = (0..vuelve.len()).any(|i| !vuelve[i] && t.cabe(i % ancho, i / ancho));
        assert!(!encerrado, "{mapa}");
        // Por cada bloque, las rampas que acaban en él.
        let bloques: Vec<_> = (texto.split_whitespace())
            .filter_map(|p| p.strip_prefix('b')?.split_once(','))
            .filter_map(|(c, f)| Some((leer_tramo(c, 1)?, leer_tramo(f, 1)?)))
            .collect();
        assert!(bloques.len() >= 3, "{mapa}");
        // Miden 3 huecos de ancho.
        for r in t.rampas() {
            assert_eq!(r.max[1 - r.eje] - r.min[1 - r.eje], 3.0, "{mapa}");
        }
        assert_eq!(t.rampas().len(), bloques.len());
        for (cols, fils) in bloques {
            let suyas = t.rampas().iter().filter(|r| {
                let mut fin = [0, 1].map(|i| (r.min[i] + r.max[i]) / 2.0);
                fin[r.eje] = if r.crece {
                    r.max[r.eje] + 0.5
                } else {
                    r.min[r.eje] - 0.5
                };
                cols.contains(&(fin[0] as usize)) && fils.contains(&(fin[1] as usize))
            });
            assert_eq!(suyas.count(), 1, "{mapa} {cols:?} {fils:?}");
        }
    }

    #[test]
    fn el_azar_no_encierra_a_nadie() {
        for _ in 0..20 {
            let config = Config {
                columnas: 12,
                filas: 12,
                bloqueados: 50,
                obstaculos: 10,
                con_obstaculos: true,
                ..Config::default()
            };
            let t = Tablero::new(&config, None).unwrap();
            assert!(!t.aislados());
            assert_eq!(
                t.cuadros.iter().filter(|c| **c == Cuadro::Muro).count(),
                50 * 25
            );
            assert_eq!(
                t.cuadros
                    .iter()
                    .filter(|c| **c == Cuadro::Obstaculo)
                    .count(),
                50
            );
        }
    }

    #[test]
    fn encuentra_el_camino_rodeando_los_muros() {
        let t = con("4,2-7").unwrap();
        let (a, b) = ([1.5, 5.5], [7.5, 5.5]);
        assert!(!t.recto(a, b, false) && t.recto(a, [1.5, 0.5], false));
        let camino = t.camino(a, b, |_| true);
        assert!(camino.iter().any(|[x, z]| *x > 3.0 && *x < 4.0 && *z < 1.0));
        assert!(camino.iter().all(|p| t.cabe_en(*p)));
        assert_eq!(camino.last(), Some(&b));
        assert!(t.camino(a, b, |[x, _]| x < 5.0).is_empty());
        assert!(con("4,1-7").unwrap().camino(a, b, |_| true).is_empty());
    }

    #[test]
    fn el_que_trepa_pasa_por_encima_si_le_compensa() {
        // Rodear el muro cuesta más que subirlo.
        let t = con("3,1-7").unwrap();
        let (a, b) = ([1.5, 3.5], [7.5, 3.5]);
        assert!(!t.recto(a, b, true));
        let camino = t.camino_trepando(a, b);
        assert!(camino.iter().any(|p| t.tope(*p, CUERPO) > 2.0));
        // Encima del muro puede andar, y bajar por el otro lado.
        assert!(t.recto([2.5, 1.5], [2.5, 5.5], true) && t.recto([2.5, 1.5], [7.5, 1.5], true));
        assert!(!t.recto([2.5, 1.5], [2.5, 5.5], false));
        // Si rodearlo es corto, lo rodea.
        let t = con("4,2-7").unwrap();
        let camino = t.camino_trepando([2.5, 1.5], [5.5, 1.5]);
        assert!(!camino.is_empty() && camino.iter().all(|p| t.tope(*p, CUERPO) == 0.0));
        // En la zona segura tampoco entra trepando.
        let t = con("").unwrap();
        let camino = t.camino_trepando(a, b);
        assert!(!camino.is_empty() && camino.iter().all(|p| !t.a_salvo(*p, CUERPO)));
    }

    #[test]
    fn los_enemigos_rodean_la_zona_segura() {
        let t = con("").unwrap();
        // Mide lo que el icosaedro y la mitad más, y un 30 % sobre eso: 0,8 x 1,5 x 1,3.
        assert!(t.a_salvo([5.27, 3.5], 0.0) && !t.a_salvo([5.29, 3.5], 0.0));
        // Es redonda.
        assert!(!t.a_salvo([5.1, 4.1], 0.0));
        let (a, b) = ([1.5, 3.5], [7.5, 3.5]);
        assert!(!t.recto(a, b, false));
        let camino = t.camino(a, b, |_| true);
        assert!(!camino.is_empty() && camino.iter().all(|p| !t.a_salvo(*p, CUERPO)));
        // Para el icosaedro no hay nada.
        assert_eq!(t.tope([4.5, 3.5], CUERPO), 0.0);
        assert!(!t.aislados());
    }

    #[test]
    fn avisa_de_zonas_cerradas() {
        assert!(con("2,1-7").unwrap().aislados());
        // Por un paso de dos cuadros no cabe; por uno de tres, sí.
        assert!(con("2,1-6 2,7.1-7.3").unwrap().aislados());
        assert!(!con("2,1-6 2,7.1-7.2").unwrap().aislados());
    }
}
