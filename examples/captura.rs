//! Juega solo durante unos segundos y guarda capturas, para ver el juego sin tocar nada.
//!
//! CAPTURAS=carpeta cargo run --example captura -- [--nombre valor]...

use eframe::egui::{Context, Event, Key, Modifiers, PointerButton, ViewportCommand, pos2, vec2};
use std::time::Instant;

enum Paso {
    Tecla(Key, bool),
    Boton(bool),
    Raton(f32, f32),
    Foto(&'static str),
    Fin,
}

fn main() {
    let carpeta = std::env::var("CAPTURAS").unwrap_or_else(|_| ".".into());
    use Paso::*;
    let mut guion = vec![
        (0.5, Foto("0-inicio")),
        (0.55, Boton(false)),
        (0.7, Foto("01-sobre-start")),
        (0.8, Boton(true)),
        (0.9, Boton(false)),
        (1.3, Foto("1-lleno")),
        (1.4, Tecla(Key::W, true)),
        (1.7, Foto("2-rodando")),
        (1.75, Tecla(Key::Space, true)),
        (1.8, Tecla(Key::Space, false)),
        (2.0, Foto("3-saltando")),
        (2.3, Tecla(Key::W, false)),
        (3.0, Boton(true)),
        (3.06, Foto("4-un-disparo")),
        (3.75, Foto("5-sin-energia")),
        (3.76, Boton(false)),
        (4.4, Foto("6-recargando")),
        (4.5, Raton(500.0, -40.0)),
        (4.53, Foto("7-girando")),
        (5.5, Foto("8-girado")),
        (5.6, Raton(0.0, -200.0)),
        (5.7, Boton(true)),
        (5.75, Boton(false)),
        (5.9, Foto("91-hacia-arriba")),
        (6.0, Raton(0.0, -500.0)),
        (6.1, Boton(true)),
        (6.15, Boton(false)),
        (6.3, Foto("92-al-cielo")),
        (6.45, Foto("93-en-la-mira")),
        (6.5, Raton(0.0, 1100.0)),
        (6.9, Boton(true)),
        (6.93, Foto("94-hacia-abajo")),
        (6.95, Boton(false)),
        (7.2, Raton(0.0, -450.0)),
        (7.6, Boton(true)),
        (7.65, Boton(false)),
        (7.85, Foto("95-al-frente")),
        (8.0, Tecla(Key::Escape, true)),
        (8.3, Foto("96-pausa")),
        (8.8, Fin),
    ]
    .into_iter()
    .collect::<Vec<_>>();
    // Con FOTOS=n, en vez de eso se queda quieto y hace n fotos, cada medio segundo.
    if let Some(n) = (std::env::var("FOTOS").ok()).and_then(|n| n.parse::<usize>().ok()) {
        guion = vec![(0.4, Boton(false)), (0.5, Boton(true)), (0.6, Boton(false))];
        for i in 0..n {
            let nombre: &'static str = Box::leak(format!("f{i:02}").into_boxed_str());
            guion.push((1.0 + i as f32 / 2.0, Foto(nombre)));
        }
        guion.push((1.5 + n as f32 / 2.0, Fin));
    }
    let mut guion = guion.into_iter().peekable();
    let inicio = Instant::now();
    let guion = move |ctx: &Context, entrada: &mut eframe::egui::RawInput| {
        // Lo que se haga de verdad con el ratón o el teclado no cambia el guion.
        entrada.events.clear();
        entrada.focused = true;
        ctx.request_repaint();
        while guion
            .next_if(|(cuando, _)| *cuando <= inicio.elapsed().as_secs_f32())
            .map(|(_, paso)| match paso {
                Tecla(key, pressed) => entrada.events.push(Event::Key {
                    key,
                    physical_key: None,
                    pressed,
                    repeat: false,
                    modifiers: Modifiers::NONE,
                }),
                Boton(pressed) => {
                    // Donde está START en la portada; jugando da igual dónde sea.
                    let zona = ctx.viewport_rect();
                    let pos = pos2(zona.center().x - 231.0, zona.bottom() - 144.0);
                    entrada.events.push(Event::PointerMoved(pos));
                    entrada.events.push(Event::PointerButton {
                        pos,
                        button: PointerButton::Primary,
                        pressed,
                        modifiers: Modifiers::NONE,
                    });
                }
                Raton(x, y) => entrada.events.push(Event::MouseMoved(vec2(x, y))),
                Foto(nombre) => {
                    let fichero = format!("{carpeta}/{nombre}.png");
                    ctx.request_screenshot(move |imagen| guardar(&fichero, &imagen));
                }
                Fin => ctx.send_viewport_cmd(ViewportCommand::Close),
            })
            .is_some()
        {}
    };
    if let Err(error) = icosaedro::jugar(Some(Box::new(guion))) {
        eprintln!("{error}");
        std::process::exit(1);
    }
}

fn guardar(fichero: &str, imagen: &eframe::egui::ColorImage) {
    let [w, h] = imagen.resolution().map(|n| n as u32);
    image::save_buffer(fichero, imagen.as_raw(), w, h, image::ColorType::Rgba8)
        .unwrap_or_else(|e| panic!("{fichero}: {e}"));
}
