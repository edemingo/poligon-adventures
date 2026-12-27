//! ICO Adventures: un icosaedro de cristal que rueda por un tablero y dispara hacia el punto de mira.

mod armas;
mod atencion;
mod barreras;
mod config;
mod cuerpo;
mod enemigos;
mod escena;
mod jefe;
mod juego;
mod mates;
mod mundo;
mod partidas;
mod series;
mod solido;
mod sonido;
mod tablero;

use config::Config;
use eframe::egui;
use partidas::Partidas;
use series::Series;
use tablero::Tablero;

/// La configuración y el tablero de cada nivel, por orden.
type Niveles = Vec<(Config, Tablero)>;

/// Permite cambiar la entrada de cada fotograma, para manejar el juego desde un guion.
pub type Guion = Box<dyn FnMut(&egui::Context, &mut egui::RawInput)>;

/// Lee la configuración y los mapas, abre la ventana y no vuelve hasta que se cierra.
pub fn jugar(guion: Option<Guion>) -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let fichero = config::leer_fichero()?;
    let mut partidas = Partidas::leer(partidas::FICHERO.into());
    partidas.plantilla = Config::plantilla_de(&fichero)?;
    let niveles = match partidas.ultima_serie() {
        // Lo que se pida en la línea de comandos va antes que lo de la última vez.
        Some(serie) if !args.iter().any(|a| a.starts_with("--plantilla")) => {
            leer_niveles(&fichero, &con_plantilla(&args, serie)).or_else(|e| {
                eprintln!("aviso: no se puede abrir la última serie elegida: {e}");
                leer_niveles(&fichero, &args)
            })?
        }
        _ => leer_niveles(&fichero, &args)?,
    };
    // Las demás se leen cuando se eligen: si una está mal, no estropea las otras.
    let series = Series::buscar(
        series::CARPETA,
        Box::new(move |plantilla| leer_niveles(&fichero, &con_plantilla(&args, plantilla))),
    );
    // El juego no escribe texto: sin método de entrada (ibus) las teclas no se retrasan.
    // SAFETY: todavía no hay más hilos que puedan leer el entorno.
    unsafe { std::env::set_var("XMODIFIERS", "@im=none") };
    juego::abrir(niveles, series, partidas, guion)
}

/// Los argumentos, con otra plantilla: manda la última.
fn con_plantilla(args: &[String], plantilla: &str) -> Vec<String> {
    let mut args = args.to_vec();
    args.extend(["--plantilla".into(), plantilla.into()]);
    args
}

/// Se leen todos al empezar: si uno está mal, se sabe antes de jugar.
fn leer_niveles(fichero: &str, args: &[String]) -> Result<Niveles, String> {
    let niveles = Config::leer(fichero, args, |nombre| {
        std::fs::read_to_string(nombre)
            .map_err(|e| format!("no se puede leer el mapa {nombre}: {e}"))
    })?;
    (niveles.into_iter())
        .map(|(config, mapa)| {
            let tablero = Tablero::new(&config, mapa.as_deref())?;
            if tablero.aislados() {
                let mapa = &config.mapa;
                eprintln!("aviso: hay zonas del mapa {mapa} a las que no se puede llegar");
            }
            Ok((config, tablero))
        })
        .collect()
}
