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
    let niveles = leer_niveles(&fichero, &args)?;
    // Las demás se leen cuando se eligen: si una está mal, no estropea las otras.
    let series = Series::buscar(
        series::CARPETA,
        Box::new(move |plantilla| {
            let mut args = args.clone();
            args.extend(["--plantilla".into(), plantilla.into()]);
            leer_niveles(&fichero, &args)
        }),
    );
    // El juego no escribe texto: sin método de entrada (ibus) las teclas no se retrasan.
    // SAFETY: todavía no hay más hilos que puedan leer el entorno.
    unsafe { std::env::set_var("XMODIFIERS", "@im=none") };
    juego::abrir(niveles, series, guion)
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
