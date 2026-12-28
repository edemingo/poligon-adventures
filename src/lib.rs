//! ICO Adventures: un icosaedro de cristal que rueda por un tablero y dispara hacia el punto de mira.

mod armas;
mod atencion;
mod config;
mod cuerpo;
mod enemigos;
mod escena;
mod huella;
mod jefe;
mod juego;
mod mates;
mod mundo;
mod partidas;
mod series;
mod solido;
mod sonido;
mod tablero;
mod torre;

use config::Config;
use eframe::egui;
use partidas::Partidas;
use series::Series;
use std::path::{Path, PathBuf};
use tablero::Tablero;

/// La configuración y el tablero de cada nivel, por orden.
type Niveles = Vec<(Config, Tablero)>;

/// Permite cambiar la entrada de cada fotograma, para manejar el juego desde un guion.
pub type Guion = Box<dyn FnMut(&egui::Context, &mut egui::RawInput)>;

/// Lee la configuración y los mapas, abre la ventana y no vuelve hasta que se cierra.
pub fn jugar(guion: Option<Guion>) -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    ir_a_la_carpeta_del_juego();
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

/// Los niveles, la configuración y las partidas están junto al ejecutable, se abra desde donde se
/// abra. Con `cargo run` no lo están, y valen los de la carpeta actual.
fn ir_a_la_carpeta_del_juego() {
    let variable = |nombre| std::env::var_os(nombre).map(PathBuf::from);
    let Ok(ejecutable) = std::env::current_exe() else {
        return;
    };
    if let Some(carpeta) = carpeta_del_juego(&ejecutable, variable("APPIMAGE"), variable("APPDIR"))
        && let Err(e) = std::env::set_current_dir(&carpeta)
    {
        eprintln!("aviso: no se puede entrar en {}: {e}", carpeta.display());
    }
}

/// Un .AppImage se monta en `appdir` para ejecutarse: lo que cuenta es dónde está él.
fn carpeta_del_juego(
    ejecutable: &Path,
    appimage: Option<PathBuf>,
    appdir: Option<PathBuf>,
) -> Option<PathBuf> {
    // Si no se está dentro de `appdir`, las variables son de otro programa que ha abierto este.
    let dentro = appdir.is_some_and(|a| ejecutable.starts_with(a.canonicalize().unwrap_or(a)));
    if let (true, Some(appimage)) = (dentro, appimage) {
        return Some(appimage.parent()?.to_owned());
    }
    let carpeta = ejecutable.parent()?;
    (carpeta.join(series::CARPETA).is_dir()).then(|| carpeta.to_owned())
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn los_niveles_se_buscan_junto_al_ejecutable() {
        let raiz = std::env::temp_dir().join(format!("ico-carpeta-{}", std::process::id()));
        std::fs::create_dir_all(raiz.join("juego/levels")).unwrap();
        let raiz = raiz.canonicalize().unwrap();
        let buscar = |ejecutable: &str, appdir: &str| {
            let appimage = raiz.join("descargas/ICO.AppImage");
            carpeta_del_juego(
                &raiz.join(ejecutable),
                Some(appimage),
                Some(raiz.join(appdir)),
            )
        };
        let montado = buscar("montado/usr/bin/icosaedro", "montado");
        let ajeno = buscar("juego/icosaedro", "montado");
        let de_cargo = buscar("target/debug/icosaedro", "montado");
        std::fs::remove_dir_all(&raiz).unwrap();
        assert_eq!(montado, Some(raiz.join("descargas")));
        assert_eq!(ajeno, Some(raiz.join("juego")));
        assert_eq!(de_cargo, None);
    }
}
