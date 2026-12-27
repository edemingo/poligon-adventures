//! ICO Adventures: un icosaedro de cristal que rueda por un tablero y dispara hacia el punto de mira.

mod barreras;
mod config;
mod cuerpo;
mod enemigos;
mod escena;
mod juego;
mod mates;
mod mundo;
mod solido;
mod tablero;

use config::Config;
use eframe::egui;
use tablero::Tablero;

/// Permite cambiar la entrada de cada fotograma, para manejar el juego desde un guion.
pub type Guion = Box<dyn FnMut(&egui::Context, &mut egui::RawInput)>;

/// Lee la configuración y el mapa, abre la ventana y no vuelve hasta que se cierra.
pub fn jugar(guion: Option<Guion>) -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let fichero = config::leer_fichero()?;
    let (config, mapa) = Config::leer(&fichero, &args, |nombre| {
        std::fs::read_to_string(nombre)
            .map_err(|e| format!("no se puede leer el mapa {nombre}: {e}"))
    })?;
    let tablero = Tablero::new(&config, mapa.as_deref())?;
    if tablero.aislados() {
        eprintln!("aviso: hay zonas del mapa a las que no se puede llegar");
    }
    // El juego no escribe texto: sin método de entrada (ibus) las teclas no se retrasan.
    // SAFETY: todavía no hay más hilos que puedan leer el entorno.
    unsafe { std::env::set_var("XMODIFIERS", "@im=none") };
    juego::abrir(config, tablero, guion)
}
