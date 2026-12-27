//! Las partidas guardadas: diez huecos en un fichero de texto, una línea cada uno.

use crate::armas::{ARMAS, Arma, Arsenal};
use crate::series::Serie;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

pub const HUECOS: usize = 10;
pub const FICHERO: &str = "partidas.txt";
const CABECERA: &str = "\
# Partidas guardadas de ICO Adventures. Las escribe el juego.
# hueco = nivel | disparos de las armas 2 a 4 | cuándo | mapa
# serie = la última elegida | la plantilla que había entonces en icosaedro.conf
";

/// Un nivel, que se juega desde el principio, y las armas con las que se entra en él.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Partida {
    /// Desde 1.
    nivel: usize,
    mapa: String,
    municion: [usize; 3],
    /// Segundos desde 1970.
    cuando: u64,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Hueco {
    Vacio,
    Lleno(Partida),
    /// Lo que no se entiende se conserva tal cual, por si se puede arreglar a mano.
    Ilegible(String),
}

pub struct Partidas {
    fichero: PathBuf,
    huecos: Vec<Hueco>,
    /// La última serie de niveles elegida, y la plantilla que había entonces en la configuración.
    serie: Option<(String, String)>,
    /// La plantilla que hay ahora.
    pub plantilla: String,
}

fn ahora() -> u64 {
    (SystemTime::now().duration_since(UNIX_EPOCH)).map_or(0, |d| d.as_secs())
}

impl Partida {
    pub fn new(nivel: usize, mapa: &str, arsenal: &Arsenal) -> Self {
        Self {
            nivel: nivel + 1,
            mapa: mapa.to_owned(),
            municion: [1, 2, 3].map(|i| arsenal.quedan(ARMAS[i])),
            cuando: ahora(),
        }
    }

    fn leer(texto: &str) -> Option<Self> {
        let mut partes = texto.splitn(4, '|').map(str::trim);
        let nivel = partes.next()?.parse().ok().filter(|n| *n > 0)?;
        let municion: Vec<usize> = (partes.next()?.split_whitespace())
            .map(|n| n.parse().ok().filter(|n| *n < 1_000_000))
            .collect::<Option<_>>()?;
        Some(Self {
            nivel,
            municion: municion.try_into().ok()?,
            cuando: partes.next()?.parse().ok()?,
            mapa: partes.next()?.to_owned(),
        })
    }

    fn escribir(&self) -> String {
        let [a, b, c] = self.municion;
        let (nivel, cuando, mapa) = (self.nivel, self.cuando, &self.mapa);
        format!("{nivel} | {a} {b} {c} | {cuando} | {mapa}")
    }

    /// En qué serie está y qué nivel es, los dos desde 0: la lista de mapas puede haber cambiado.
    /// Si está en varias, manda la que se está jugando.
    pub fn donde(&self, series: &[Serie], actual: usize) -> Option<(usize, usize)> {
        let en = |serie: usize| {
            let mapas = &series[serie].mapas;
            let es = |i: &usize| mapas.get(*i) == Some(&self.mapa);
            let nivel = Some(self.nivel - 1).filter(es);
            Some((serie, nivel.or_else(|| (0..mapas.len()).find(es))?))
        };
        en(actual).or_else(|| (0..series.len()).find_map(en))
    }

    pub fn arsenal(&self) -> Arsenal {
        let mut arsenal = Arsenal::new();
        for (arma, disparos) in ARMAS[1..].iter().zip(self.municion) {
            arsenal.recoger(*arma, disparos);
        }
        arsenal
    }

    /// Dos líneas para la pantalla.
    pub fn resumen(&self, series: &[Serie], actual: usize) -> [String; 2] {
        let donde = self.donde(series, actual);
        let nivel = match donde {
            Some((serie, i)) => {
                let cuando = hace(ahora().saturating_sub(self.cuando));
                format!(
                    "Level {} of {}  ·  {cuando}",
                    i + 1,
                    series[serie].mapas.len()
                )
            }
            None => {
                let nombre = self.mapa.rsplit('/').next().unwrap_or_default();
                format!("{nombre} is not in this game")
            }
        };
        let arsenal = self.arsenal();
        let armas = (ARMAS.iter())
            .filter(|a| **a != Arma::Normal && arsenal.tiene(**a))
            .map(|a| format!("{} {}", a.nombre(), arsenal.quedan(*a)));
        let serie = donde.map(|(serie, _)| recortado(&series[serie].nombre, 20));
        let detalles: Vec<_> = serie.into_iter().chain(armas).collect();
        [nivel, detalles.join("  ·  ")]
    }
}

/// Un texto con un máximo de letras.
pub fn recortado(texto: &str, letras: usize) -> String {
    if texto.chars().count() <= letras {
        return texto.into();
    }
    let cabe: String = texto.chars().take(letras - 1).collect();
    format!("{}…", cabe.trim_end())
}

fn hace(segundos: u64) -> String {
    match segundos {
        0..60 => "just now".into(),
        60..3600 => format!("{} min ago", segundos / 60),
        3600..86_400 => format!("{} h ago", segundos / 3600),
        86_400..172_800 => "1 day ago".into(),
        _ => format!("{} days ago", segundos / 86_400),
    }
}

impl Partidas {
    /// Sin fichero, están todos vacíos.
    pub fn leer(fichero: PathBuf) -> Self {
        let (mut huecos, mut serie) = (vec![Hueco::Vacio; HUECOS], None);
        match std::fs::read_to_string(&fichero) {
            Ok(texto) => {
                for linea in texto.lines().filter(|l| !l.trim_start().starts_with('#')) {
                    let Some((numero, resto)) = linea.split_once('=') else {
                        continue;
                    };
                    if numero.trim() == "serie" {
                        serie = (resto.split_once('|'))
                            .map(|(a, b)| (a.trim().to_owned(), b.trim().to_owned()));
                    }
                    if let Ok(n @ 1..=HUECOS) = numero.trim().parse::<usize>() {
                        let resto = resto.trim();
                        huecos[n - 1] = Partida::leer(resto)
                            .map_or_else(|| Hueco::Ilegible(resto.into()), Hueco::Lleno);
                    }
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => eprintln!("aviso: no se puede leer {}: {e}", fichero.display()),
        }
        Self {
            fichero,
            huecos,
            serie,
            plantilla: String::new(),
        }
    }

    pub fn huecos(&self) -> &[Hueco] {
        &self.huecos
    }

    /// Guarda una partida en un hueco. Si no se puede escribir, no cambia nada.
    pub fn guardar(&mut self, hueco: usize, partida: Partida) -> Result<(), String> {
        let mut huecos = self.huecos.clone();
        huecos[hueco] = Hueco::Lleno(partida);
        self.escribir(&huecos, &self.serie)?;
        self.huecos = huecos;
        Ok(())
    }

    /// La última serie elegida. Si después se ha cambiado la plantilla en la configuración, manda
    /// la nueva.
    pub fn ultima_serie(&self) -> Option<&str> {
        let (serie, plantilla) = self.serie.as_ref()?;
        (*plantilla == self.plantilla).then_some(serie)
    }

    /// Apunta la serie que se acaba de elegir, para la próxima vez.
    pub fn recordar(&mut self, serie: &str) -> Result<(), String> {
        let serie = Some((serie.to_owned(), self.plantilla.clone()));
        if serie != self.serie {
            self.escribir(&self.huecos, &serie)?;
            self.serie = serie;
        }
        Ok(())
    }

    fn escribir(&self, huecos: &[Hueco], serie: &Option<(String, String)>) -> Result<(), String> {
        let mut texto = CABECERA.to_owned();
        if let Some((serie, plantilla)) = serie {
            texto += &format!("serie = {serie} | {plantilla}\n");
        }
        for (i, h) in huecos.iter().enumerate() {
            match h {
                Hueco::Vacio => {}
                Hueco::Lleno(p) => texto += &format!("{} = {}\n", i + 1, p.escribir()),
                Hueco::Ilegible(t) => texto += &format!("{} = {t}\n", i + 1),
            }
        }
        // Primero en otro fichero: si algo falla a medias, no se pierden las que había.
        let nuevo = self.fichero.with_extension("tmp");
        std::fs::write(&nuevo, texto)
            .and_then(|()| std::fs::rename(&nuevo, &self.fichero))
            .map_err(|e| format!("no se puede guardar en {}: {e}", self.fichero.display()))
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::series::tests::inventadas;

    /// Un fichero que no existe todavía, distinto cada vez.
    pub fn fichero_de_prueba() -> PathBuf {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static CUENTA: AtomicUsize = AtomicUsize::new(0);
        let n = CUENTA.fetch_add(1, Ordering::Relaxed);
        let fichero = format!("ico-partidas-{}-{n}.txt", std::process::id());
        std::env::temp_dir().join(fichero)
    }

    #[test]
    fn lo_guardado_se_vuelve_a_leer_y_lo_ilegible_no_se_pierde() {
        let fichero = fichero_de_prueba();
        let mut partidas = Partidas::leer(fichero.clone());
        assert!(partidas.huecos() == vec![Hueco::Vacio; HUECOS]);
        let mut arsenal = Arsenal::new();
        arsenal.recoger(Arma::Rapida, 100);
        arsenal.recoger(Arma::Canon, 7);
        let (una, otra) = (
            Partida::new(2, "mapa3.txt", &arsenal),
            Partida::new(0, "", &Arsenal::new()),
        );
        partidas.guardar(9, una.clone()).unwrap();
        partidas.guardar(0, otra.clone()).unwrap();
        let texto = std::fs::read_to_string(&fichero).unwrap() + "4 = a saber\n77 = 1 | 0 0 0\n";
        std::fs::write(&fichero, texto).unwrap();
        let mut partidas = Partidas::leer(fichero.clone());
        partidas.guardar(1, otra.clone()).unwrap();
        let leidas = Partidas::leer(fichero.clone());
        std::fs::remove_file(&fichero).unwrap();
        let hueco = |i: usize| leidas.huecos()[i].clone();
        assert_eq!(hueco(9), Hueco::Lleno(una.clone()));
        assert_eq!(
            [hueco(0), hueco(1)],
            [Hueco::Lleno(otra.clone()), Hueco::Lleno(otra)]
        );
        assert_eq!(hueco(3), Hueco::Ilegible("a saber".into()));
        assert_eq!(hueco(2), Hueco::Vacio);
        assert_eq!(una.arsenal(), arsenal);
        // Si no se puede escribir, se dice y no se cambia nada.
        let mut mala = Partidas::leer("/no/existe/partidas.txt".into());
        assert!(mala.guardar(0, una).is_err() && mala.huecos()[0] == Hueco::Vacio);
    }

    #[test]
    fn recuerda_la_serie_hasta_que_se_cambia_la_plantilla() {
        let fichero = fichero_de_prueba();
        let leer = |plantilla: &str| {
            let mut partidas = Partidas::leer(fichero.clone());
            partidas.plantilla = plantilla.into();
            partidas
        };
        let mut partidas = leer("levels/default");
        assert_eq!(partidas.ultima_serie(), None);
        partidas.recordar("levels/theHunt").unwrap();
        // Guardar una partida no la olvida, ni al revés.
        let partida = Partida::new(0, "a", &Arsenal::new());
        partidas.guardar(4, partida.clone()).unwrap();
        partidas.recordar("levels/mios").unwrap();
        let igual = leer("levels/default");
        let otra = leer("levels/otra");
        std::fs::remove_file(&fichero).unwrap();
        assert_eq!(igual.ultima_serie(), Some("levels/mios"));
        assert_eq!(igual.huecos()[4], Hueco::Lleno(partida));
        assert_eq!(otra.ultima_serie(), None);
    }

    #[test]
    fn encuentra_su_nivel_aunque_cambie_la_lista() {
        let partida = Partida::new(1, "b", &Arsenal::new());
        let donde =
            |series: &[(&str, &[&str])], actual| partida.donde(inventadas(series).lista(), actual);
        assert_eq!(donde(&[("una", &["a", "b", "b"])], 0), Some((0, 1)));
        assert_eq!(donde(&[("una", &["b"])], 0), Some((0, 0)));
        assert_eq!(donde(&[("una", &["a"])], 0), None);
        // La que se está jugando va antes que las demás.
        let dos: [(&str, &[&str]); 2] = [("una", &["b", "c"]), ("otra", &["a", "b"])];
        assert_eq!(donde(&dos, 1), Some((1, 1)));
        assert_eq!(donde(&[dos[0], ("otra", &["a"])], 1), Some((0, 0)));
        let [linea, armas] = partida.resumen(inventadas(&dos).lista(), 1);
        assert_eq!(
            (linea.as_str(), armas.as_str()),
            ("Level 2 of 2  ·  just now", "otra")
        );
        assert_eq!(
            [hace(125), hace(7300), hace(90_000)],
            ["2 min ago", "2 h ago", "1 day ago"]
        );
        assert_eq!(
            [recortado("ñandú", 5), recortado("ñandúes", 5)],
            ["ñandú", "ñand…"]
        );
    }
}
