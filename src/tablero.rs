//! El tablero: huecos partidos en cuadros, y lo que hay en cada cuadro.
//!
//! Un hueco mide 1 x 1. La columna crece hacia +x y la fila hacia +z.

use crate::config::Config;
use crate::mates::Azar;
use crate::mundo::RADIO;
use std::ops::RangeInclusive;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cuadro {
    Libre,
    /// Se puede saltar por encima.
    Obstaculo,
    Muro,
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
    /// Medio lado de la zona segura que hay en la salida.
    pub medio_seguro: f32,
    cuadros: Vec<Cuadro>,
    /// Los cuadros en los que se puede estar: los muros no lo impiden.
    cabe: Vec<bool>,
}

/// Lo que ocupa el icosaedro alrededor de su centro, en huecos.
pub const CUERPO: f32 = 0.3;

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
            cuadros: vec![Cuadro::Libre; config.columnas * config.filas * d * d],
            medio_seguro: RADIO * config.zona_segura,
            cabe: Vec::new(),
        };
        match mapa {
            Some(texto) => tablero
                .leer(texto)
                .map_err(|e| format!("{}, {e}", config.mapa))?,
            None => tablero.sortear(config.bloqueados, config.obstaculos),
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
        tablero.cabe = (0..tablero.cuadros.len())
            .map(|i| tablero.se_puede_estar(tablero.centro_de(i % ancho, i / ancho)))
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

    pub fn altura_de(&self, cuadro: Cuadro) -> f32 {
        match cuadro {
            Cuadro::Libre => 0.0,
            Cuadro::Obstaculo => self.altura_obstaculo,
            Cuadro::Muro => self.altura_muro,
        }
    }

    /// Altura de lo que hay en un punto; `None` fuera del tablero.
    pub fn altura(&self, x: f32, z: f32) -> Option<f32> {
        let d = self.divisiones as f32;
        let (x, z) = ((x * d).floor(), (z * d).floor());
        let dentro = x >= 0.0 && z >= 0.0 && x < self.ancho() as f32 && z < self.largo() as f32;
        dentro.then(|| self.altura_de(self.cuadro(x as usize, z as usize)))
    }

    /// Altura de lo más alto que toca un círculo. Fuera del tablero no se puede estar.
    pub fn tope(&self, [x, z]: [f32; 2], radio: f32) -> f32 {
        if x < radio
            || z < radio
            || x > self.columnas as f32 - radio
            || z > self.filas as f32 - radio
        {
            return f32::INFINITY;
        }
        let d = self.divisiones as f32;
        let tramo = |c: f32, total: usize| {
            let hasta = (((c + radio) * d) as usize).min(total - 1);
            ((c - radio) * d) as usize..=hasta
        };
        let mut tope = 0f32;
        for f in tramo(z, self.largo()) {
            for c in tramo(x, self.ancho()) {
                let cerca = |n: f32, i: usize| n - n.clamp(i as f32 / d, (i + 1) as f32 / d);
                if cerca(x, c).hypot(cerca(z, f)) < radio - 1e-4 {
                    tope = tope.max(self.altura_de(self.cuadro(c, f)));
                }
            }
        }
        tope
    }

    /// Lee las coordenadas de un mapa. Las líneas con '=' son parámetros de `Config`.
    fn leer(&mut self, texto: &str) -> Result<(), String> {
        let d = self.divisiones;
        for (i, linea) in texto.lines().enumerate() {
            if linea.trim_start().starts_with('#') || linea.contains('=') {
                continue;
            }
            for palabra in linea.split_whitespace() {
                let error = |motivo: String| format!("línea {}: '{palabra}' {motivo}", i + 1);
                let (cuadro, resto) = match palabra.strip_prefix('o') {
                    Some(resto) => (Cuadro::Obstaculo, resto),
                    None => (Cuadro::Muro, palabra),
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
                self.poner(cols, fils, cuadro);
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
                if c < ancho && f < largo && !vistos[f * ancho + c] && self.cabe(c, f) {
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

    /// Si no hay muros que impidan estar en un sitio. Los obstáculos se saltan.
    fn se_puede_estar(&self, sitio: [f32; 2]) -> bool {
        self.tope(sitio, CUERPO) <= self.altura_obstaculo
    }

    fn cabe(&self, x: usize, z: usize) -> bool {
        self.cabe[z * self.ancho() + x]
    }

    /// Si un sitio está en la zona segura, o a menos de cierta distancia de ella.
    pub fn a_salvo(&self, sitio: [f32; 2], margen: f32) -> bool {
        let inicio = self.inicio();
        self.medio_seguro > 0.0
            && (0..2).all(|i| (sitio[i] - inicio[i]).abs() < self.medio_seguro + margen)
    }

    /// Altura de lo que hay en un sitio para un enemigo, que no puede pisar la zona segura.
    pub fn tope_enemigo(&self, sitio: [f32; 2]) -> f32 {
        if self.a_salvo(sitio, CUERPO) {
            f32::INFINITY
        } else {
            self.tope(sitio, CUERPO)
        }
    }

    fn cabe_enemigo(&self, x: usize, z: usize) -> bool {
        self.cabe(x, z) && !self.a_salvo(self.centro_de(x, z), CUERPO)
    }

    /// Si un enemigo puede ir de un sitio a otro en línea recta.
    pub fn recto(&self, a: [f32; 2], b: [f32; 2]) -> bool {
        let pasos = ((a[0] - b[0]).hypot(a[1] - b[1]) / 0.1).ceil().max(1.0);
        (1..=pasos as usize).all(|i| {
            let parte = i as f32 / pasos;
            let sitio = [0, 1].map(|e| a[e] + (b[e] - a[e]) * parte);
            self.tope_enemigo(sitio) <= self.altura_obstaculo
        })
    }

    /// El cuadro más cercano a un sitio en el que puede estar un enemigo.
    fn cuadro_cerca(&self, sitio: [f32; 2]) -> Option<(usize, usize)> {
        let [x, z] = sitio.map(|c| (c * self.divisiones as f32) as isize);
        let mut mejor: Option<(f32, (usize, usize))> = None;
        for f in (z - 2).max(0)..=(z + 2).min(self.largo() as isize - 1) {
            for c in (x - 2).max(0)..=(x + 2).min(self.ancho() as isize - 1) {
                let (c, f) = (c as usize, f as usize);
                let [a, b] = self.centro_de(c, f);
                let lejos = (a - sitio[0]).hypot(b - sitio[1]);
                if self.cabe_enemigo(c, f) && mejor.is_none_or(|(d, _)| lejos < d) {
                    mejor = Some((lejos, (c, f)));
                }
            }
        }
        mejor.map(|(_, cuadro)| cuadro)
    }

    /// El camino más corto de un enemigo de un sitio a otro, de cuadro en cuadro y sin salir de donde se
    /// permita. Vacío si no lo hay.
    pub fn camino(
        &self,
        desde: [f32; 2],
        hasta: [f32; 2],
        permitido: impl Fn([f32; 2]) -> bool,
    ) -> Vec<[f32; 2]> {
        let (Some(desde), Some(hasta)) = (self.cuadro_cerca(desde), self.cuadro_cerca(hasta))
        else {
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
                    && self.cabe_enemigo(c, f)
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
    fn el_azar_no_encierra_a_nadie() {
        for _ in 0..20 {
            let config = Config {
                columnas: 12,
                filas: 12,
                bloqueados: 50,
                obstaculos: 10,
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
        assert!(!t.recto(a, b) && t.recto(a, [1.5, 0.5]));
        let camino = t.camino(a, b, |_| true);
        assert!(camino.iter().any(|[x, z]| *x > 3.0 && *x < 4.0 && *z < 1.0));
        assert!(camino.iter().all(|p| t.se_puede_estar(*p)));
        assert_eq!(camino.last(), Some(&b));
        assert!(t.camino(a, b, |[x, _]| x < 5.0).is_empty());
        assert!(con("4,1-7").unwrap().camino(a, b, |_| true).is_empty());
    }

    #[test]
    fn los_enemigos_rodean_la_zona_segura() {
        let t = con("").unwrap();
        // Mide lo que el icosaedro y la mitad más, y un 30 % sobre eso: 0,8 x 1,5 x 1,3.
        assert!(t.a_salvo([5.27, 4.27], 0.0) && !t.a_salvo([5.29, 3.5], 0.0));
        let (a, b) = ([1.5, 3.5], [7.5, 3.5]);
        assert!(!t.recto(a, b));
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
