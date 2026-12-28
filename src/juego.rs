//! La ventana: teclado, ratón, marcadores y pausa.

use crate::armas::{ARMAS, Arma, Arsenal, Premio};
use crate::config::Config;
use crate::escena::{Camara, Escena};
use crate::mundo::{self, Final, Mundo, Ordenes};
use crate::partidas::{self, HUECOS, Hueco, Partida, Partidas, recortado};
use crate::series::Series;
use crate::sonido::{Altavoz, Sonido, Suceso};
use crate::{Guion, Niveles};
use eframe::egui::{
    self, Align2, CentralPanel, Color32, CursorGrab, CursorIcon, Event, FontData, FontDefinitions,
    FontFamily, FontId, Frame, Key, MouseWheelUnit, PointerButton, Rect, Role, Sense, Stroke,
    TextureHandle, ViewportBuilder, ViewportCommand, WidgetInfo, vec2,
};

struct Juego {
    niveles: Niveles,
    /// El que se está jugando, desde 0, y su configuración.
    nivel: usize,
    config: Config,
    /// Segundos que faltan para pasar al siguiente, si ya se ha superado este.
    cuenta: Option<f32>,
    mundo: Mundo,
    /// Las armas con las que se empezó el nivel: al repetirlo se vuelve a tener esas.
    al_entrar: Arsenal,
    camara: Camara,
    escena: Option<Escena>,
    altavoz: Altavoz,
    logo: Option<TextureHandle>,
    guion: Option<Guion>,
    empezada: bool,
    /// Si el ratón está atrapado y mueve la mira. Si no, el juego está en pausa.
    jugando: bool,
    /// Si el botón se apretó jugando: el clic que quita la pausa no dispara.
    gatillo: bool,
    /// Segundos que lleva parado el juego.
    parado: f32,
    partidas: Partidas,
    /// La pantalla de las partidas guardadas, si está abierta.
    ranuras: Option<Ranuras>,
    /// Las series de niveles, y cuál se juega.
    series: Series,
    serie: usize,
    /// La pantalla para elegir serie, si está abierta.
    eligiendo: Option<Eligiendo>,
}

#[derive(Clone, Default)]
struct Eligiendo {
    pagina: usize,
    mensaje: String,
}

/// Lo que se está haciendo en la pantalla de las partidas guardadas.
#[derive(Clone, Default)]
struct Ranuras {
    /// Guardar o cargar.
    guardar: bool,
    /// El hueco lleno que se ha pulsado una vez: con otra se pisa.
    pisar: Option<usize>,
    mensaje: String,
}

/// Lo que se elige con los botones.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Opcion {
    Seguir,
    Otra,
    Guardar,
    Cargar,
    /// Elegir otra serie de niveles, y volver a la portada.
    Series,
    Portada,
    Cerrar,
}

/// Segundos que tardan en funcionar los botones al acabar una partida: quien está disparando
/// no los pulsa sin querer.
const SIN_QUERER: f32 = 0.6;
/// Segundos de la cuenta atrás entre un nivel y el siguiente.
const CUENTA: f32 = 5.0;

/// Nombre del juego, el del logo.
const NOMBRE: &str = "ICO Adventures";
/// La que dice `Cargo.toml`.
const VERSION: &str = concat!("v", env!("CARGO_PKG_VERSION"));
const LOGO: &[u8] = include_bytes!("../logo.png");
/// La letra de los títulos y los botones: la de «Adventures» en el logo, con el resto del alfabeto
/// dibujado igual. Solo tiene mayúsculas, que valen también por las minúsculas, cifras, «!» y «?».
const LETRA: &[u8] = include_bytes!("letra.ttf");
/// Lo que se inclina esa letra, y con ella los botones.
const INCLINA: f32 = 0.2;
/// Lo que se le corta a la esquina de un botón.
const ESQUINA: f32 = 11.0;

const OBJETIVO: &str = "Objective: destroy all the enemies in the maze";

/// El gran icosaedro estrellado.
const JEFE: &str = "GREAT STELLATED ICOSAHEDRON";
const OBJETIVO_JEFE: &str = "Objective: destroy the Great Stellated Icosahedron";

const AYUDA: &str = "\
Mouse: aim      Left button: shoot      Wheel: zoom
Arrows or W A S D: roll towards the crosshair, sideways or back
Space: jump      Tab or 1 - 4: change weapon      Esc: pause";

impl Juego {
    fn new(niveles: Niveles, mut series: Series, guion: Option<Guion>, partidas: Partidas) -> Self {
        let (config, tablero) = niveles[0].clone();
        let mundo = Mundo::new(&config, tablero);
        let serie = series.la_de(&niveles);
        let mut camara = Camara::new(config.apertura);
        camara.seguir(mundo.centro(), &mundo.tablero, 0.0);
        Self {
            niveles,
            nivel: 0,
            cuenta: None,
            config,
            al_entrar: mundo.arsenal.clone(),
            mundo,
            camara,
            escena: None,
            altavoz: Altavoz::mudo(),
            logo: None,
            guion,
            empezada: false,
            jugando: false,
            gatillo: false,
            parado: 0.0,
            partidas,
            ranuras: None,
            serie,
            series,
            eligiendo: None,
        }
    }

    /// Empieza un nivel desde el principio, con todas las vidas y las caras.
    fn empezar(&mut self, nivel: usize) {
        let (config, tablero) = self.niveles[nivel].clone();
        if let Some(escena) = &mut self.escena
            && (nivel != self.nivel || config.mapa != self.config.mapa)
        {
            escena.cambiar(&config, &tablero);
        }
        (self.nivel, self.cuenta, self.gatillo) = (nivel, None, false);
        self.mundo = Mundo::new(&config, tablero);
        self.mundo.arsenal = self.al_entrar.clone();
        self.config = config;
        // La cámara se queda como la haya dejado la rueda.
        self.camara = Camara::new(self.camara.apertura_pedida());
    }

    /// Cómo ha acabado la partida. Superar un nivel no la acaba si queda otro.
    fn fin(&self) -> Option<Final> {
        (self.mundo.fin()).filter(|fin| *fin == Final::Derrota || self.es_el_ultimo())
    }

    fn es_el_ultimo(&self) -> bool {
        self.nivel + 1 == self.niveles.len()
    }

    /// Al superar un nivel, cuenta los segundos y pasa al siguiente.
    fn contar(&mut self, segundos: f32) {
        self.cuenta = match self.cuenta {
            Some(falta) => Some(falta - segundos),
            None if self.es_el_ultimo() => None,
            None => (self.mundo.fin() == Some(Final::Victoria)).then_some(CUENTA),
        };
        if let Some(falta) = self.cuenta {
            // Un aviso en cada segundo; el primero es el de haber superado el nivel.
            let antes = falta + segundos;
            if falta == CUENTA {
                self.avisar(Sonido::Superado);
            } else if falta <= 0.0 {
                self.avisar(Sonido::Salida);
            } else if falta.ceil() < antes.ceil() && falta.ceil() < CUENTA {
                self.avisar(Sonido::Cuenta);
            }
        }
        if self.cuenta.is_some_and(|falta| falta <= 0.0) {
            // Las armas pasan de un nivel a otro.
            self.al_entrar = self.para_el_siguiente();
            self.empezar(self.nivel + 1);
        }
    }

    /// Hace sonar algo que no pasa en ningún sitio.
    fn avisar(&mut self, sonido: Sonido) {
        let sitio = self.mundo.centro();
        let suceso = Suceso {
            sonido,
            sitio,
            tono: 1.0,
        };
        self.altavoz.sonar(&[suceso], sitio, 0.0);
    }

    /// Las armas con las que se entra en el nivel siguiente: las de ahora. Si es de otra carpeta,
    /// también las que dé al empezar.
    fn para_el_siguiente(&self) -> Arsenal {
        let carpeta = |mapa: &str| mapa.rsplit_once('/').map(|(c, _)| c.to_owned());
        let siguiente = &self.niveles[self.nivel + 1].0;
        let mut arsenal = self.mundo.arsenal.clone();
        if carpeta(&siguiente.mapa) != carpeta(&self.config.mapa) {
            arsenal.asegurar(siguiente);
        }
        arsenal
    }

    /// Lo que se guardaría ahora: el nivel, desde el principio. Si ya se ha superado, el
    /// siguiente.
    fn por_guardar(&self) -> Partida {
        let (nivel, arsenal) = if self.cuenta.is_some() {
            (self.nivel + 1, self.para_el_siguiente())
        } else {
            (self.nivel, self.al_entrar.clone())
        };
        Partida::new(nivel, &self.niveles[nivel].0.mapa, &arsenal)
    }

    /// Cambia a otra serie de niveles y la deja en el primero. Si no se puede leer, sigue con la
    /// que estaba y devuelve lo que hay que decir.
    fn abrir_serie(&mut self, serie: usize) -> Result<(), String> {
        match self.series.leer(serie) {
            Ok(niveles) => {
                (self.niveles, self.serie) = (niveles, serie);
                let plantilla = &self.series.lista()[serie].plantilla;
                if let Err(e) = self.partidas.recordar(plantilla) {
                    eprintln!("aviso: {e}");
                }
                self.al_principio();
                Ok(())
            }
            Err(e) => {
                eprintln!("aviso: {e}");
                Err("These levels have a mistake: see the terminal".into())
            }
        }
    }

    /// Prepara el primer nivel, con las armas del principio.
    fn al_principio(&mut self) {
        self.al_entrar = Arsenal::inicial(&self.niveles[0].0);
        self.empezar(0);
    }

    /// Se ha pulsado un hueco de la pantalla de las partidas.
    fn pulsar_ranura(&mut self, ctx: &egui::Context, i: usize) {
        let Some(mut ranuras) = self.ranuras.take() else {
            return;
        };
        let hueco = self.partidas.huecos()[i].clone();
        if ranuras.guardar {
            if hueco != Hueco::Vacio && ranuras.pisar != Some(i) {
                (ranuras.pisar, ranuras.mensaje) = (Some(i), String::new());
            } else {
                ranuras.pisar = None;
                ranuras.mensaje = match self.partidas.guardar(i, self.por_guardar()) {
                    Ok(()) => format!("Game saved in slot {}", i + 1),
                    Err(e) => {
                        eprintln!("aviso: {e}");
                        "The game could not be saved".into()
                    }
                };
            }
        } else if let Hueco::Lleno(partida) = &hueco
            && let Some((serie, nivel)) = partida.donde(self.series.lista(), self.serie)
        {
            if serie != self.serie
                && let Err(mensaje) = self.abrir_serie(serie)
            {
                ranuras.mensaje = mensaje;
                self.ranuras = Some(ranuras);
                return;
            }
            // Al abrirla puede haber menos niveles que cuando se vio la lista.
            let nivel = nivel.min(self.niveles.len() - 1);
            self.al_entrar = partida.arsenal();
            self.al_entrar.completar(&self.niveles[nivel].0);
            self.empezar(nivel);
            self.jugar(ctx, true);
            return;
        }
        self.ranuras = Some(ranuras);
    }

    /// Atrapa o suelta el ratón.
    fn jugar(&mut self, ctx: &egui::Context, jugando: bool) {
        self.jugando = jugando;
        self.empezada |= jugando;
        self.gatillo = false;
        self.parado = 0.0;
        if jugando {
            // Wayland sabe dejarlo quieto; X11, solo que no se salga de la ventana. Se piden
            // los dos, y se queda el último que se pueda.
            ctx.send_viewport_cmd(ViewportCommand::CursorGrab(CursorGrab::Confined));
            ctx.send_viewport_cmd(ViewportCommand::CursorGrab(CursorGrab::Locked));
        } else {
            ctx.send_viewport_cmd(ViewportCommand::CursorGrab(CursorGrab::None));
        }
        ctx.send_viewport_cmd(ViewportCommand::CursorVisible(!jugando));
    }

    fn ordenes(&mut self, ui: &egui::Ui) -> Ordenes {
        let (mover, saltar, raton, rueda, apretado, sigue) = ui.input(|i| {
            let alguna = |teclas: [Key; 2]| teclas.iter().any(|t| i.key_down(*t)) as i8 as f32;
            let mover = [
                alguna([Key::ArrowRight, Key::D]) - alguna([Key::ArrowLeft, Key::A]),
                alguna([Key::ArrowUp, Key::W]) - alguna([Key::ArrowDown, Key::S]),
            ];
            let raton = (i.events.iter())
                .filter_map(|e| {
                    if let Event::MouseMoved(d) = e {
                        Some(*d)
                    } else {
                        None
                    }
                })
                .fold(vec2(0.0, 0.0), |a, b| a + b);
            // Un paso de la rueda; un panel táctil la da en puntos.
            let rueda = (i.events.iter())
                .map(|e| match e {
                    Event::MouseWheel { unit, delta, .. } => match unit {
                        MouseWheelUnit::Point => delta.y / 50.0,
                        _ => delta.y,
                    },
                    _ => 0.0,
                })
                .sum::<f32>();
            // Solo cuenta la primera pulsación, no las repeticiones de dejarla apretada.
            let saltar = i.events.iter().any(|e| {
                matches!(
                    e,
                    Event::Key {
                        key: Key::Space,
                        pressed: true,
                        repeat: false,
                        ..
                    }
                )
            });
            let izquierdo = PointerButton::Primary;
            (
                mover,
                saltar,
                raton,
                rueda,
                i.pointer.button_pressed(izquierdo),
                i.pointer.button_down(izquierdo),
            )
        });
        let (otra_arma, arma) = ui.input(|i| {
            let pulsada = |tecla: Key| {
                (i.events.iter()).any(|e| {
                    matches!(e, Event::Key { key, pressed: true, repeat: false, .. } if *key == tecla)
                })
            };
            let numeros = [Key::Num1, Key::Num2, Key::Num3, Key::Num4];
            let arma = ARMAS.into_iter().zip(numeros).find(|(_, n)| pulsada(*n));
            (pulsada(Key::Tab), arma.map(|(arma, _)| arma))
        });
        if otra_arma {
            // En egui el tabulador pasa de un botón a otro: que no quede uno elegido en la pausa.
            ui.memory_mut(|m| m.move_focus(egui::FocusDirection::None));
        }
        self.camara.apuntar(raton, self.config.sensibilidad);
        self.camara.abrir(rueda);
        self.gatillo = apretado || (self.gatillo && sigue);
        Ordenes {
            mover,
            saltar,
            disparar: self.gatillo,
            otra_arma,
            arma,
            frente: self.camara.frente,
            mira: self.camara.mira_en(&self.mundo),
        }
    }

    fn mostrar(&mut self, ui: &mut egui::Ui) {
        let zona = ui.max_rect();
        let ctx = ui.ctx().clone();
        let (escape, foco, segundos) =
            ui.input(|i| (i.key_pressed(Key::Escape), i.focused, i.stable_dt.min(0.1)));
        if self.jugando && (escape || !foco || self.fin().is_some()) {
            self.jugar(&ctx, false);
            if self.fin() == Some(Final::Victoria) {
                self.avisar(Sonido::Victoria);
            }
        } else if !self.jugando {
            self.parado += segundos;
            if escape {
                (self.ranuras, self.eligiendo) = (None, None);
            }
        } else {
            let ordenes = self.ordenes(ui);
            self.mundo.avanzar(segundos, &ordenes);
            let sucesos = std::mem::take(&mut self.mundo.sucesos);
            let yo = self.mundo.centro();
            self.altavoz.sonar(&sucesos, yo, self.camara.frente);
            // Apretado dispara sin parar hasta quedarse sin energía. Para seguir hay que volver a
            // apretar.
            self.gatillo &= !self.mundo.agotado();
            self.contar(segundos);
        }
        self.camara
            .seguir(self.mundo.centro(), &self.mundo.tablero, segundos);
        if !self.empezada {
            let opcion = self.portada(ui, zona);
            self.elegir(&ctx, opcion);
            self.pantalla_ranuras(ui, zona);
            self.pantalla_series(ui, zona);
            return;
        }
        if let Some(escena) = &self.escena {
            escena.dibujar(ui, zona, &self.mundo, &self.camara);
        }
        self.marcadores(ui, zona);
        if self.jugando {
            if let Some(falta) = self.cuenta {
                self.anuncio(ui, zona, falta);
            }
            ctx.request_repaint();
        } else {
            if self.ranuras.is_none() {
                let opcion = self.cartel(ui, zona);
                self.elegir(&ctx, opcion);
            }
            self.pantalla_ranuras(ui, zona);
        }
    }

    fn elegir(&mut self, ctx: &egui::Context, opcion: Option<Opcion>) {
        match opcion {
            None => return,
            Some(Opcion::Cerrar) => ctx.send_viewport_cmd(ViewportCommand::Close),
            Some(Opcion::Seguir) => self.jugar(ctx, true),
            Some(o @ (Opcion::Guardar | Opcion::Cargar)) => {
                self.ranuras = Some(Ranuras {
                    guardar: o == Opcion::Guardar,
                    ..Default::default()
                });
            }
            Some(Opcion::Series) => self.eligiendo = Some(Eligiendo::default()),
            Some(Opcion::Portada) => {
                self.al_principio();
                self.empezada = false;
            }
            Some(Opcion::Otra) => {
                // Al perder se repite el nivel; después del último, se vuelve al primero.
                let ganada = self.fin() == Some(Final::Victoria);
                if ganada {
                    self.al_entrar = Arsenal::inicial(&self.niveles[0].0);
                }
                self.empezar(if ganada { 0 } else { self.nivel });
                self.jugar(ctx, true);
            }
        }
        ctx.request_repaint();
    }

    /// La mira, la energía, las vidas y lo que queda por eliminar.
    fn marcadores(&self, ui: &egui::Ui, zona: Rect) {
        let pintor = ui.painter();
        let verde = opaco(self.config.color);
        let arma = self.mundo.arsenal.actual;
        let color = if self.mundo.puede_disparar() {
            // La de siempre es blanca; las otras, del color de su arma.
            match arma {
                Arma::Normal => Color32::WHITE,
                _ => opaco(arma.color(&self.config)),
            }
        } else {
            Color32::from_rgb(230, 80, 70)
        };
        let mira = self.camara.mira(zona);
        let mira = if self.jugando {
            mira
        } else {
            egui::pos2(-100.0, -100.0)
        };
        reticula(pintor, mira, arma, color);

        // La barra, partida en los disparos que caben.
        let barra =
            Rect::from_center_size(zona.center_bottom() - vec2(0.0, 78.0), vec2(300.0, 14.0));
        pintor.rect_filled(barra.expand(3.0), 3.0, Color32::from_black_alpha(190));
        // Sobre el cielo negro, sin borde no se vería lo que falta por llenar.
        let borde = Stroke::new(1.0, Color32::from_gray(110));
        pintor.rect_stroke(barra.expand(3.0), 3.0, borde, egui::StrokeKind::Outside);
        let ancho = barra.width() * self.mundo.brillo();
        pintor.rect_filled(
            Rect::from_min_size(barra.min, vec2(ancho, barra.height())),
            1.0,
            verde,
        );
        for i in 1..self.config.disparos {
            let x = barra.left() + barra.width() * i as f32 / self.config.disparos as f32;
            pintor.vline(
                x,
                barra.y_range(),
                Stroke::new(3.0, Color32::from_black_alpha(220)),
            );
        }
        self.armas(pintor, zona);
        let mundo = &self.mundo;
        let mut lineas = Vec::new();
        if self.niveles.len() > 1 {
            lineas.push(format!(
                "Level: {} of {}",
                self.nivel + 1,
                self.niveles.len()
            ));
        }
        lineas.push(format!("Lives: {}", mundo.vidas));
        let solido = &mundo.cuerpo.solido;
        lineas.push(format!("Faces: {} of {}", solido.quedan(), solido.total()));
        if mundo.total_enemigos > 0 {
            lineas.push(format!(
                "Enemies: {} of {}",
                mundo.enemigos.len(),
                mundo.total_enemigos
            ));
        }
        if mundo.total_dianas > 0 {
            lineas.push(format!("Targets: {}", mundo.dianas.len()));
        }
        let trucos = [
            (self.config.sin_dano, "god mode"),
            (self.config.todas_las_armas, "all weapons"),
            (self.config.sin_gasto, "no reload"),
        ];
        let trucos: Vec<_> = (trucos.iter()).filter(|t| t.0).map(|t| t.1).collect();
        if !trucos.is_empty() {
            lineas.push(format!("Cheats: {}", trucos.join(", ")));
        }
        let esquina = zona.left_top() + vec2(16.0, 14.0);
        texto(pintor, esquina, Align2::LEFT_TOP, 20.0, &lineas.join("\n"));

        if self.config.radar > 0.0 {
            self.radar(pintor, zona);
        }
        self.barra_del_jefe(pintor, zona, 22.0 + 32.0 * lineas.len() as f32);

        // Al recibir un impacto, el borde de la ventana se pone rojo un instante.
        let golpe = 1.0 - mundo.herido / 0.35;
        if golpe > 0.0 {
            let rojo = Color32::from_rgba_unmultiplied(230, 40, 30, (golpe * 140.0) as u8);
            let trazo = Stroke::new(9.0, rojo);
            pintor.rect_stroke(zona, 0.0, trazo, egui::StrokeKind::Inside);
        }
    }

    /// La vida del jefe y lo que está haciendo, a la izquierda para no taparlo. Si ve al
    /// jugador, se avisa cerca de él.
    fn barra_del_jefe(&self, pintor: &egui::Painter, zona: Rect, y: f32) {
        let Some(jefe) = &self.mundo.jefe else { return };
        let esquina = zona.left_top() + vec2(16.0, y);
        texto(pintor, esquina, Align2::LEFT_TOP, 15.0, JEFE);
        let barra = Rect::from_min_size(esquina + vec2(3.0, 27.0), vec2(230.0, 12.0));
        pintor.rect_filled(barra.expand(3.0), 3.0, Color32::from_black_alpha(190));
        let borde = Stroke::new(1.0, Color32::from_gray(110));
        pintor.rect_stroke(barra.expand(3.0), 3.0, borde, egui::StrokeKind::Outside);
        let ancho = barra.width() * jefe.vida as f32 / jefe.total as f32;
        let llena = Rect::from_min_size(barra.min, vec2(ancho, barra.height()));
        pintor.rect_filled(llena, 1.0, opaco(jefe.color));
        let estado = match (jefe.ve, jefe.alerta()) {
            (true, _) => "Attacking",
            (_, true) => "Alert",
            _ => "Searching...",
        };
        let sitio = esquina + vec2(0.0, 47.0);
        texto(pintor, sitio, Align2::LEFT_TOP, 15.0, estado);
        if jefe.ve {
            let sitio = zona.center_bottom() - vec2(0.0, 146.0);
            let fondo = Rect::from_center_size(sitio, vec2(200.0, 36.0));
            pintor.rect_filled(fondo, 6.0, Color32::from_black_alpha(200));
            let borde = Stroke::new(2.0, opaco(jefe.color));
            pintor.rect_stroke(fondo, 6.0, borde, egui::StrokeKind::Inside);
            texto(pintor, sitio, Align2::CENTER_CENTER, 22.0, "IT SEES YOU!");
        }
    }

    /// Los cuatro huecos de las armas, y lo último que se ha recogido.
    fn armas(&self, pintor: &egui::Painter, zona: Rect) {
        let arsenal = &self.mundo.arsenal;
        for (i, arma) in ARMAS.into_iter().enumerate() {
            let sitio = hueco_arma(zona, i);
            let (tiene, actual) = (arsenal.tiene(arma), arsenal.actual == arma);
            let color = opaco(arma.color(&self.config));
            pintor.rect_filled(sitio, 5.0, Color32::from_black_alpha(190));
            let borde = match (actual, tiene) {
                (true, _) => Stroke::new(3.0, color),
                (_, true) => Stroke::new(1.0, Color32::from_gray(150)),
                _ => Stroke::new(1.0, Color32::from_gray(70)),
            };
            pintor.rect_stroke(sitio, 5.0, borde, egui::StrokeKind::Inside);
            let tinta = if tiene { color } else { Color32::from_gray(75) };
            icono(
                pintor,
                sitio.center() + vec2(0.0, -2.0),
                Premio::Arma(arma),
                tinta,
            );
            let letras = if tiene {
                Color32::WHITE
            } else {
                Color32::from_gray(110)
            };
            let numero = sitio.left_top() + vec2(6.0, 3.0);
            let letra = FontId::proportional(13.0);
            pintor.text(numero, Align2::LEFT_TOP, i + 1, letra.clone(), letras);
            let esquina = sitio.right_bottom() - vec2(6.0, 3.0);
            if arma != Arma::Normal && tiene {
                let quedan = arsenal.quedan(arma);
                pintor.text(esquina, Align2::RIGHT_BOTTOM, quedan, letra, letras);
            } else if tiene {
                // Un infinito.
                for lado in [-3.5, 3.5] {
                    let centro = esquina + vec2(-7.0 + lado, -5.0);
                    pintor.circle_stroke(centro, 3.0, Stroke::new(1.3, letras));
                }
            }
        }
        if let Some((premio, hace)) = self.mundo.recogido
            && hace < 2.0
        {
            let linea = match premio {
                Premio::Salud => format!("+{} faces", self.config.caras_salud),
                Premio::Arma(a) => format!("{} +{}", a.nombre(), a.municion(&self.config)),
            };
            let centro = zona.center_bottom() - vec2(0.0, 112.0);
            texto(pintor, centro, Align2::CENTER_CENTER, 18.0, &linea);
            let color = opaco(premio.color(&self.config));
            icono(pintor, centro - vec2(96.0, 0.0), premio, color);
        }
    }

    /// Los enemigos que hay alrededor, con el frente hacia arriba.
    fn radar(&self, pintor: &egui::Painter, zona: Rect) {
        const RADIO: f32 = 78.0;
        let centro = zona.right_top() + vec2(-RADIO - 16.0, RADIO + 16.0);
        let linea = Stroke::new(1.0, Color32::from_gray(70));
        pintor.circle_filled(centro, RADIO, Color32::from_black_alpha(170));
        pintor.circle_stroke(centro, RADIO / 2.0, linea);
        pintor.hline(centro.x - RADIO..=centro.x + RADIO, centro.y, linea);
        pintor.vline(centro.x, centro.y - RADIO..=centro.y + RADIO, linea);
        pintor.circle_stroke(centro, RADIO, Stroke::new(1.5, Color32::from_gray(130)));
        for e in &self.mundo.enemigos {
            let (sitio, cerca) = en_radar(
                self.mundo.cuerpo.sitio,
                self.camara.frente,
                self.config.radar,
                e.cuerpo.sitio,
            );
            let punto = centro + sitio * (RADIO - 6.0);
            // El que es largo, con su forma.
            if let (true, Some(barra)) = (cerca, &e.cuerpo.barra) {
                let en = |sitio| {
                    let (yo, frente) = (self.mundo.cuerpo.sitio, self.camara.frente);
                    centro + en_radar(yo, frente, self.config.radar, sitio).0 * (RADIO - 6.0)
                };
                let linea: Vec<_> = barra.linea().step_by(4).map(en).collect();
                for (grueso, color) in [(7.0, Color32::BLACK), (5.0, opaco(e.color))] {
                    pintor.line(linea.clone(), Stroke::new(grueso, color));
                }
                continue;
            }
            let radio = if cerca { 4.5 } else { 3.0 };
            pintor.circle_filled(punto, radio + 1.0, Color32::BLACK);
            pintor.circle_filled(punto, radio, opaco(e.color));
        }
        // El jefe, más grande y con el haz de su mirada.
        if let Some(jefe) = &self.mundo.jefe {
            let (yo, color) = (self.mundo.cuerpo.sitio, opaco(jefe.color));
            let en = |sitio| en_radar(yo, self.camara.frente, self.config.radar, sitio).0;
            let [x, z] = jefe.sitio();
            let desde = centro + en([x, z]) * (RADIO - 9.0);
            let angulo = jefe.foco[0].atan2(-jefe.foco[2]);
            let haz = [-0.28, 0.28].map(|lado| {
                let [dx, dz] = mundo::hacia(angulo + lado);
                centro + en([x + dx * 8.0, z + dz * 8.0]) * (RADIO - 2.0)
            });
            pintor.add(egui::Shape::convex_polygon(
                vec![desde, haz[0], haz[1]],
                color.gamma_multiply(0.45),
                Stroke::NONE,
            ));
            pintor.circle_filled(desde, 8.0, Color32::BLACK);
            pintor.circle_filled(desde, 7.0, color);
            pintor.circle_filled(desde, 2.5, Color32::BLACK);
        }
        // Las ayudas, un rombo.
        for a in &self.mundo.ayudas {
            let yo = self.mundo.cuerpo.sitio;
            let (sitio, _) = en_radar(yo, self.camara.frente, self.config.radar, a.sitio);
            let punto = centro + sitio * (RADIO - 7.0);
            let rombo = [(0.0, -6.0), (6.0, 0.0), (0.0, 6.0), (-6.0, 0.0)];
            pintor.add(egui::Shape::convex_polygon(
                rombo.map(|(x, y)| punto + vec2(x, y)).to_vec(),
                opaco(a.color),
                Stroke::new(1.5, Color32::BLACK),
            ));
        }
        // El icosaedro, una flecha hacia el frente.
        let flecha = [vec2(0.0, -7.0), vec2(5.0, 5.0), vec2(-5.0, 5.0)];
        let flecha = flecha.map(|v| centro + v).to_vec();
        let borde = Stroke::new(1.0, Color32::BLACK);
        pintor.add(egui::Shape::convex_polygon(
            flecha,
            opaco(self.config.color),
            borde,
        ));
    }

    /// La pantalla de inicio: el logo, que la llena entera, y debajo los botones y las
    /// instrucciones. Devuelve el botón que se ha pulsado.
    fn portada(&self, ui: &egui::Ui, zona: Rect) -> Option<Opcion> {
        let pintor = ui.painter_at(zona);
        pintor.rect_filled(zona, 0.0, Color32::BLACK);
        if let Some(logo) = &self.logo {
            let tamano = logo.resolution_vec2();
            let escala = (zona.width() / tamano.x).max(zona.height() / tamano.y);
            let sitio = Rect::from_center_size(zona.center(), tamano * escala);
            let entero = Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
            pintor.image(logo.id(), sitio, entero, Color32::WHITE);
        }
        let esquina = zona.right_bottom() - vec2(16.0, 12.0);
        texto(&pintor, esquina, Align2::RIGHT_BOTTOM, 15.0, VERSION);
        if self.ranuras.is_some() || self.eligiendo.is_some() {
            return None;
        }
        let abajo = zona.center_bottom();
        if self.mundo.hay_que_eliminar() {
            let sitio = abajo - vec2(0.0, 188.0);
            let objetivo = if self.config.jefe {
                OBJETIVO_JEFE
            } else {
                OBJETIVO
            };
            let serie = &self.series.lista()[self.serie].nombre;
            let linea = format!("{}  ·  {objetivo}", recortado(serie, 24));
            texto(&pintor, sitio, Align2::CENTER_CENTER, 18.0, &linea);
        }
        let ayuda = abajo - vec2(0.0, 104.0);
        texto(&pintor, ayuda, Align2::CENTER_TOP, 16.0, AYUDA);
        self.botones(ui, zona, &PORTADA, true)
    }

    /// Una fila de botones. Devuelve lo que se elige, si se pulsa alguno.
    fn botones(&self, ui: &egui::Ui, zona: Rect, fila: &Fila, activos: bool) -> Option<Opcion> {
        let (pintor, verde) = (ui.painter(), opaco(self.config.color));
        let mut elegida = None;
        for (i, (nombre, opcion)) in fila.botones.iter().enumerate() {
            let sitio = fila.sitio(zona, i);
            let sentido = if activos {
                Sense::click()
            } else {
                Sense::hover()
            };
            let boton = ui.interact(sitio, ui.scope_id().with(nombre), sentido);
            boton.widget_info(|| WidgetInfo::labeled(Role::Button, activos, *nombre));
            // Con el ratón encima se enciende.
            let encima = activos && (boton.hovered() || boton.has_focus());
            let (fondo, letras) = if encima {
                (verde, Color32::BLACK)
            } else {
                (Color32::from_black_alpha(200), Color32::WHITE)
            };
            placa(pintor, sitio, fondo, Stroke::new(2.0, verde));
            rotulo(pintor, sitio, nombre, letras);
            if boton.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                elegida = Some(*opcion);
            }
        }
        elegida
    }

    /// Las diez partidas guardadas, para cargar una o para guardar en ella.
    fn pantalla_ranuras(&mut self, ui: &egui::Ui, zona: Rect) {
        let Some(ranuras) = self.ranuras.clone() else {
            return;
        };
        let pintor = ui.painter();
        pintor.rect_filled(zona, 0.0, Color32::from_black_alpha(190));
        let titulo = if ranuras.guardar {
            "Save game"
        } else {
            "Load game"
        };
        let centro = zona.center();
        let sitio = centro - vec2(0.0, 240.0);
        titulo_en(pintor, sitio, 38.0, titulo);
        let sitio = centro - vec2(0.0, 196.0);
        let mensaje = if ranuras.mensaje.is_empty() {
            "Each game keeps its level, from the start, and your weapons"
        } else {
            &ranuras.mensaje
        };
        texto(pintor, sitio, Align2::CENTER_CENTER, 17.0, mensaje);
        let (mut pulsada, series) = (None, self.series.lista());
        for i in 0..=HUECOS {
            let volver = i == HUECOS;
            let (lineas, lleno, vale) = match self.partidas.huecos().get(i) {
                None => (["BACK".into(), String::new()], true, true),
                Some(Hueco::Vacio) => (["Empty".into(), String::new()], false, ranuras.guardar),
                Some(Hueco::Ilegible(_)) => {
                    let lineas = ["Unreadable".into(), partidas::FICHERO.into()];
                    (lineas, false, ranuras.guardar)
                }
                Some(Hueco::Lleno(p)) => {
                    let vale = ranuras.guardar || p.donde(series, self.serie).is_some();
                    (p.resumen(series, self.serie), true, vale)
                }
            };
            let lineas = if ranuras.pisar == Some(i) {
                ["Overwrite?".to_owned(), "Click again to confirm".to_owned()]
            } else {
                lineas
            };
            let numero = (!volver).then_some(i + 1);
            if self.casilla(ui, hueco_partida(zona, i), numero, &lineas, lleno, vale) {
                pulsada = Some(i);
            }
        }
        match pulsada {
            None => return,
            Some(HUECOS) => self.ranuras = None,
            Some(i) => self.pulsar_ranura(ui.ctx(), i),
        }
        ui.ctx().request_repaint();
    }

    /// Las series de niveles que hay, de diez en diez.
    fn pantalla_series(&mut self, ui: &egui::Ui, zona: Rect) {
        let Some(mut eligiendo) = self.eligiendo.clone() else {
            return;
        };
        let pintor = ui.painter();
        pintor.rect_filled(zona, 0.0, Color32::from_black_alpha(190));
        let centro = zona.center();
        let sitio = centro - vec2(0.0, 240.0);
        titulo_en(pintor, sitio, 38.0, "Choose levels");
        let mensaje = if eligiendo.mensaje.is_empty() {
            "Each one is a folder inside levels"
        } else {
            &eligiendo.mensaje
        };
        let sitio = centro - vec2(0.0, 196.0);
        texto(pintor, sitio, Align2::CENTER_CENTER, 17.0, mensaje);
        let series = self.series.lista();
        let desde = eligiendo.pagina * HUECOS;
        let mut elegida = None;
        for (i, serie) in series.iter().enumerate().skip(desde).take(HUECOS) {
            let cuantos = match serie.mapas.len() {
                1 => "1 level".to_owned(),
                n => format!("{n} levels"),
            };
            let actual = if i == self.serie {
                "  ·  selected"
            } else {
                ""
            };
            let lineas = [recortado(&serie.nombre, 30), cuantos + actual];
            if self.casilla(
                ui,
                hueco_partida(zona, i - desde),
                Some(i + 1),
                &lineas,
                true,
                true,
            ) {
                elegida = Some(i);
            }
        }
        let volver = hueco_partida(zona, HUECOS);
        let lineas = |nombre: &str| [nombre.to_owned(), String::new()];
        let sale = self.casilla(ui, volver, None, &lineas("BACK"), true, true);
        let mas = volver.translate(vec2(180.0, 0.0));
        let pasa =
            series.len() > HUECOS && self.casilla(ui, mas, None, &lineas("MORE"), true, true);
        if sale {
            self.eligiendo = None;
        } else if pasa {
            eligiendo.pagina = (eligiendo.pagina + 1) % series.len().div_ceil(HUECOS);
            self.eligiendo = Some(eligiendo);
        } else if let Some(i) = elegida {
            self.eligiendo = self.abrir_serie(i).err().map(|mensaje| Eligiendo {
                mensaje,
                ..eligiendo
            });
        } else {
            return;
        }
        ui.ctx().request_repaint();
    }

    /// Un recuadro que se puede pulsar, con su número y dos líneas, o con una en el centro.
    /// Devuelve si se ha pulsado.
    fn casilla(
        &self,
        ui: &egui::Ui,
        sitio: Rect,
        numero: Option<usize>,
        lineas: &[String; 2],
        lleno: bool,
        vale: bool,
    ) -> bool {
        let (pintor, verde) = (ui.painter(), opaco(self.config.color));
        let sentido = if vale { Sense::click() } else { Sense::hover() };
        let id = ui.scope_id().with(("casilla", numero, sitio.min.x as i32));
        let boton = ui.interact(sitio, id, sentido);
        let nombre = match numero {
            Some(n) => format!("{n}: {}", lineas[0]),
            None => lineas[0].clone(),
        };
        boton.widget_info(|| WidgetInfo::labeled(Role::Button, vale, nombre.clone()));
        let encima = vale && (boton.hovered() || boton.has_focus());
        let (fondo, letras) = if encima {
            (verde, Color32::BLACK)
        } else if lleno && vale {
            (Color32::from_black_alpha(200), Color32::WHITE)
        } else {
            (Color32::from_black_alpha(200), Color32::from_gray(150))
        };
        let borde = if vale {
            Stroke::new(2.0, verde)
        } else {
            Stroke::new(1.0, Color32::from_gray(90))
        };
        placa(pintor, sitio, fondo, borde);
        let pon = |sitio, ancla, tamano: FontId, linea: &str| {
            pintor.text(sitio, ancla, linea, tamano, letras);
        };
        if let Some(n) = numero {
            let izquierda = sitio.left_center();
            let centro = izquierda + vec2(26.0, 0.0);
            pon(centro, Align2::CENTER_CENTER, titular(24.0), &n.to_string());
            let alto = if lineas[1].is_empty() { 0.0 } else { -11.0 };
            let arriba = izquierda + vec2(54.0, alto);
            pon(
                arriba,
                Align2::LEFT_CENTER,
                FontId::proportional(18.0),
                &lineas[0],
            );
            let abajo = izquierda + vec2(54.0, 13.0);
            pon(
                abajo,
                Align2::LEFT_CENTER,
                FontId::proportional(13.0),
                &lineas[1],
            );
        } else {
            rotulo(pintor, sitio, &lineas[0], letras);
        }
        boton.on_hover_cursor(CursorIcon::PointingHand).clicked()
    }

    /// La cuenta atrás para el nivel siguiente. Mientras, se puede seguir rodando.
    fn anuncio(&self, ui: &egui::Ui, zona: Rect, falta: f32) {
        let (pintor, centro) = (ui.painter(), zona.center());
        let franja = Rect::from_center_size(centro - vec2(0.0, 130.0), vec2(zona.width(), 210.0));
        pintor.rect_filled(franja, 0.0, Color32::from_black_alpha(150));
        let segundos = falta.ceil().max(1.0);
        let siguiente = if self.niveles[self.nivel + 1].0.jefe {
            "The final boss awaits in".to_owned()
        } else {
            format!("Level {} starts in", self.nivel + 2)
        };
        let en = |alto| centro - vec2(0.0, alto);
        let completo = format!("Level {} complete!", self.nivel + 1);
        titulo_en(pintor, en(200.0), 40.0, &completo);
        texto(pintor, en(150.0), Align2::CENTER_CENTER, 20.0, &siguiente);
        titulo_en(pintor, en(85.0), 72.0, &format!("{segundos}"));
    }

    /// La pausa y los finales. Devuelve lo que se elige.
    fn cartel(&self, ui: &egui::Ui, zona: Rect) -> Option<Opcion> {
        let pintor = ui.painter();
        pintor.rect_filled(zona, 0.0, Color32::from_black_alpha(130));
        let fin = self.fin();
        let (titulo, fila) = match fin {
            Some(Final::Victoria) => ("Victory!", FINAL),
            Some(Final::Derrota) => ("Game over", DERROTA),
            None => ("Paused", PAUSA),
        };
        let centro = zona.center();
        if self.mundo.hay_que_eliminar() {
            let linea = match fin {
                Some(Final::Victoria) if self.niveles.len() > 1 => {
                    format!("You completed all {} levels", self.niveles.len())
                }
                Some(Final::Victoria) => "You destroyed all the enemies in the maze".into(),
                Some(Final::Derrota) => {
                    if self.config.jefe {
                        "The Great Stellated Icosahedron is still out there".to_owned()
                    } else {
                        format!("Enemies left: {}", self.mundo.enemigos.len())
                    }
                }
                None if self.config.jefe => OBJETIVO_JEFE.to_owned(),
                None => OBJETIVO.to_owned(),
            };
            let sitio = centro - vec2(0.0, 20.0);
            texto(pintor, sitio, Align2::CENTER_CENTER, 18.0, &linea);
        }
        titulo_en(pintor, centro - vec2(0.0, 120.0), 44.0, titulo);
        texto(
            pintor,
            centro + vec2(0.0, 110.0),
            Align2::CENTER_TOP,
            17.0,
            AYUDA,
        );
        let activos = fin.is_none() || self.parado > SIN_QUERER;
        if !activos {
            ui.ctx().request_repaint();
        }
        self.botones(ui, zona, &fila, activos)
    }
}

/// Unos botones, uno al lado del otro.
struct Fila {
    botones: &'static [(&'static str, Opcion)],
    /// Lo que su centro está por encima del borde de abajo, o del centro de la ventana.
    desde_abajo: Option<f32>,
}

const PORTADA: Fila = Fila {
    botones: &[
        ("START", Opcion::Seguir),
        ("LEVELS", Opcion::Series),
        ("LOAD", Opcion::Cargar),
        ("EXIT", Opcion::Cerrar),
    ],
    desde_abajo: Some(144.0),
};
const PAUSA: Fila = Fila {
    botones: &[
        ("RESUME", Opcion::Seguir),
        ("RESTART", Opcion::Otra),
        ("SAVE", Opcion::Guardar),
        ("LOAD", Opcion::Cargar),
        ("MENU", Opcion::Portada),
        ("EXIT", Opcion::Cerrar),
    ],
    desde_abajo: None,
};
const FINAL: Fila = Fila {
    botones: &[
        ("PLAY AGAIN", Opcion::Otra),
        ("LOAD", Opcion::Cargar),
        ("MENU", Opcion::Portada),
        ("EXIT", Opcion::Cerrar),
    ],
    desde_abajo: None,
};
const DERROTA: Fila = Fila {
    botones: &[
        ("PLAY AGAIN", Opcion::Otra),
        ("SAVE", Opcion::Guardar),
        ("LOAD", Opcion::Cargar),
        ("MENU", Opcion::Portada),
        ("EXIT", Opcion::Cerrar),
    ],
    desde_abajo: None,
};

impl Fila {
    fn sitio(&self, zona: Rect, i: usize) -> Rect {
        let centro = match self.desde_abajo {
            Some(alto) => zona.center_bottom() - vec2(0.0, alto),
            None => zona.center() - vec2(0.0, 60.0),
        };
        let lado = i as f32 - (self.botones.len() - 1) as f32 / 2.0;
        // Si son muchos, más juntos: caben en la ventana más pequeña.
        let (entre, ancho) = match self.botones.len() {
            0..=3 => (180.0, 150.0),
            4..=5 => (154.0, 140.0),
            _ => (130.0, 120.0),
        };
        Rect::from_center_size(centro + vec2(lado * entre, 0.0), vec2(ancho, 42.0))
    }
}

/// Una de las partidas guardadas: dos columnas de cinco. Después de la última va el de volver.
fn hueco_partida(zona: Rect, i: usize) -> Rect {
    let centro = zona.center();
    if i == HUECOS {
        return Rect::from_center_size(centro + vec2(0.0, 235.0), vec2(150.0, 42.0));
    }
    let (columna, fila) = ((i / 5) as f32 - 0.5, (i % 5) as f32 - 2.0);
    let sitio = centro + vec2(columna * 392.0, fila * 70.0 + 10.0);
    Rect::from_center_size(sitio, vec2(370.0, 60.0))
}

/// El hueco de un arma, abajo en el centro.
fn hueco_arma(zona: Rect, i: usize) -> Rect {
    let centro = zona.center_bottom() + vec2((i as f32 - 1.5) * 76.0, -36.0);
    Rect::from_center_size(centro, vec2(70.0, 46.0))
}

/// El punto de mira de cada arma, con un borde oscuro para que se vea también sobre el suelo claro.
/// Todos son un anillo con marcas hacia el centro, y cada uno tiene un detalle de su arma.
fn reticula(pintor: &egui::Painter, mira: egui::Pos2, arma: Arma, color: Color32) {
    const CRUZ: [f32; 4] = [0.0, 90.0, 180.0, 270.0];
    const TRES: [f32; 3] = [90.0, 210.0, 330.0];
    let sombra = Color32::from_black_alpha(140);
    for (borde, color) in [(2.0, sombra), (0.0, color)] {
        let anillo = |radio: f32, grosor: f32| {
            pintor.circle_stroke(mira, radio, Stroke::new(grosor + borde, color));
        };
        // Una marca en cada ángulo, de una distancia del centro a otra. 90 es hacia arriba.
        let marcas = |angulos: &[f32], desde: f32, hasta: f32, grosor: f32| {
            for angulo in angulos {
                let (s, c) = angulo.to_radians().sin_cos();
                let puntos = [desde, hasta].map(|d| mira + vec2(c, -s) * d);
                pintor.line_segment(puntos, Stroke::new(grosor + borde, color));
            }
        };
        // El borde también se ve en las puntas de las marcas.
        let punta = borde / 2.0;
        match arma {
            Arma::Normal => {
                anillo(11.0, 2.0);
                marcas(&CRUZ, 7.0, 17.0, 2.0);
            }
            // Las marcas acaban en puntos, como una ráfaga.
            Arma::Rapida => {
                anillo(11.0, 2.0);
                for (desde, hasta) in [(7.0, 15.0), (17.5, 20.0), (22.5, 25.0)] {
                    marcas(&CRUZ, desde - punta, hasta + punta, 2.0);
                }
            }
            // Un proyectil en cada punta del triángulo, como salen.
            Arma::Tridente => {
                anillo(13.0, 2.0);
                marcas(&TRES, 9.0 - punta, 19.0 + punta, 2.0);
                for angulo in TRES {
                    let (s, c) = angulo.to_radians().sin_cos();
                    pintor.circle_filled(mira + vec2(c, -s) * 6.0, 2.2 + punta, color);
                }
            }
            // La boca de un cañón.
            Arma::Canon => {
                anillo(15.0, 4.0);
                anillo(8.0, 1.5);
                marcas(&CRUZ, 12.0 - punta, 23.0 + punta, 3.5);
            }
        }
    }
    let centro = match arma {
        Arma::Normal | Arma::Rapida => 1.8,
        Arma::Tridente => 1.2,
        Arma::Canon => 2.4,
    };
    pintor.circle_filled(mira, centro, color);
}

/// El icono de un arma o de la salud, de unos 34 puntos de ancho.
fn icono(pintor: &egui::Painter, centro: egui::Pos2, premio: Premio, color: Color32) {
    let linea = |a: (f32, f32), b: (f32, f32), grosor: f32| {
        let puntos = [centro + vec2(a.0, a.1), centro + vec2(b.0, b.1)];
        pintor.line_segment(puntos, Stroke::new(grosor, color));
    };
    let bola = |x: f32, y: f32, radio: f32| {
        pintor.circle_filled(centro + vec2(x, y), radio, color);
    };
    match premio {
        Premio::Salud => {
            linea((-10.0, 0.0), (10.0, 0.0), 7.0);
            linea((0.0, -10.0), (0.0, 10.0), 7.0);
        }
        // Una bala con su estela.
        Premio::Arma(Arma::Normal) => {
            linea((-13.0, 0.0), (6.0, 0.0), 3.0);
            bola(8.0, 0.0, 5.5);
        }
        // Una ráfaga.
        Premio::Arma(Arma::Rapida) => {
            for (x, y) in [(-4.0, -7.0), (4.0, 0.0), (-4.0, 7.0)] {
                linea((x - 11.0, y), (x - 6.0, y), 2.0);
                linea((x - 3.0, y), (x + 6.0, y), 3.0);
                bola(x + 8.0, y, 2.8);
            }
        }
        // Tres proyectiles en triángulo.
        Premio::Arma(Arma::Tridente) => {
            for (x, y) in [(0.0, -8.0), (-9.5, 7.5), (9.5, 7.5)] {
                bola(x, y, 4.6);
            }
            linea((0.0, -8.0), (-9.5, 7.5), 1.5);
            linea((-9.5, 7.5), (9.5, 7.5), 1.5);
            linea((9.5, 7.5), (0.0, -8.0), 1.5);
        }
        // Una bala enorme con su onda.
        Premio::Arma(Arma::Canon) => {
            bola(-1.0, 0.0, 9.0);
            pintor.circle_stroke(centro - vec2(1.0, 0.0), 13.0, Stroke::new(2.0, color));
        }
    }
}

fn opaco(color: u32) -> Color32 {
    let [_, r, g, b] = color.to_be_bytes();
    Color32::from_rgb(r, g, b)
}

/// Dónde sale en el radar algo que está en un sitio, de -1 a 1 y con el frente hacia arriba, y
/// si está a su alcance. Lo que no, queda en el borde.
fn en_radar(yo: [f32; 2], frente: f32, alcance: f32, sitio: [f32; 2]) -> (egui::Vec2, bool) {
    let (dx, dz) = (sitio[0] - yo[0], sitio[1] - yo[1]);
    let [fx, fz] = mundo::hacia(frente);
    // La derecha del frente (fx, fz) es (-fz, fx).
    let v = vec2(fx * dz - fz * dx, -(dx * fx + dz * fz)) / alcance;
    let largo = v.length();
    (v / largo.max(1.0), largo <= 1.0)
}

/// Texto blanco con sombra. Las líneas se alinean como el conjunto.
fn texto(pintor: &egui::Painter, sitio: egui::Pos2, ancla: Align2, tamano: f32, texto: &str) {
    for (i, linea) in texto.lines().enumerate() {
        let sitio = sitio + vec2(0.0, i as f32 * tamano * 1.6);
        con_sombra(pintor, sitio, ancla, FontId::proportional(tamano), linea);
    }
}

/// El título de una pantalla, centrado y con la letra del logo.
fn titulo_en(pintor: &egui::Painter, sitio: egui::Pos2, tamano: f32, titulo: &str) {
    con_sombra(
        pintor,
        sitio,
        Align2::CENTER_CENTER,
        titular(tamano),
        titulo,
    );
}

fn con_sombra(
    pintor: &egui::Painter,
    sitio: egui::Pos2,
    ancla: Align2,
    letra: FontId,
    linea: &str,
) {
    let sombra = sitio + vec2(1.5, 1.5);
    pintor.text(sombra, ancla, linea, letra.clone(), Color32::BLACK);
    pintor.text(sitio, ancla, linea, letra, Color32::WHITE);
}

/// La letra del logo.
fn titular(tamano: f32) -> FontId {
    FontId::new(tamano, FontFamily::Name("titulos".into()))
}

/// Añade la letra del logo a las que trae egui. Hay que hacerlo antes del primer fotograma.
fn poner_letras(ctx: &egui::Context) {
    let mut letras = FontDefinitions::default();
    let nuestra = FontData::from_static(LETRA);
    letras.font_data.insert("logo".into(), nuestra.into());
    // Lo que no tenga, con la de siempre.
    let mut familia = vec!["logo".to_owned()];
    familia.extend(letras.families[&FontFamily::Proportional].iter().cloned());
    (letras.families).insert(FontFamily::Name("titulos".into()), familia);
    ctx.set_fonts(letras);
}

/// El fondo de un botón: inclinado como la letra, y con una esquina cortada.
fn placa(pintor: &egui::Painter, sitio: Rect, fondo: Color32, borde: Stroke) {
    let sale = sitio.height() * INCLINA / 2.0;
    let puntos = vec![
        sitio.left_top() + vec2(sale, 0.0),
        sitio.right_top() + vec2(sale, 0.0),
        sitio.right_bottom() + vec2(ESQUINA * INCLINA - sale, -ESQUINA),
        sitio.right_bottom() - vec2(ESQUINA + sale, 0.0),
        sitio.left_bottom() - vec2(sale, 0.0),
    ];
    pintor.add(egui::Shape::convex_polygon(puntos, fondo, borde));
}

/// Lo que pone en un botón, más pequeño si no cabe.
fn rotulo(pintor: &egui::Painter, sitio: Rect, nombre: &str, color: Color32) {
    let largo = |tamano| {
        let linea = pintor.layout_no_wrap(nombre.to_owned(), titular(tamano), color);
        linea.size().x
    };
    let tamano = 22.0 * ((sitio.width() - 18.0) / largo(22.0)).min(1.0);
    let centro = sitio.center();
    pintor.text(
        centro,
        Align2::CENTER_CENTER,
        nombre,
        titular(tamano),
        color,
    );
}

impl eframe::App for Juego {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        CentralPanel::default()
            .frame(Frame::NONE)
            .show(ui, |ui| self.mostrar(ui));
    }

    fn raw_input_hook(&mut self, ctx: &egui::Context, entrada: &mut egui::RawInput) {
        if let Some(guion) = &mut self.guion {
            guion(ctx, entrada);
        }
    }
}

pub fn abrir(
    niveles: Niveles,
    series: Series,
    partidas: Partidas,
    guion: Option<Guion>,
) -> Result<(), String> {
    let config = &niveles[0].0;
    let opciones = eframe::NativeOptions {
        viewport: ViewportBuilder::default().with_inner_size([config.ancho, config.alto]),
        depth_buffer: 24,
        multisampling: 4,
        ..Default::default()
    };
    let mut juego = Juego::new(niveles, series, guion, partidas);
    eframe::run_native(
        NOMBRE,
        opciones,
        Box::new(move |cc| {
            let gl = cc.gl.as_ref().ok_or("no hay OpenGL")?;
            poner_letras(&cc.egui_ctx);
            juego.altavoz = Altavoz::new(juego.config.volumen / 100.0);
            juego.escena = Some(Escena::new(gl, &juego.config, &juego.mundo.tablero)?);
            let logo = image::load_from_memory(LOGO)?.into_rgba8();
            let tamano = [logo.width() as usize, logo.height() as usize];
            let logo = egui::ColorImage::from_rgba_unmultiplied(tamano, &logo);
            juego.logo = Some((cc.egui_ctx).load_texture("logo", logo, Default::default()));
            Ok(Box::new(juego))
        }),
    )
    .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::series::tests::{inventadas, nivel as nivel_de};
    use crate::tablero::Tablero;
    use eframe::egui::{Modifiers, RawInput, pos2};

    /// Pasa unos fotogramas. Devuelve si en alguno se ha pedido cerrar la ventana.
    fn pasar(ctx: &egui::Context, juego: &mut Juego, veces: usize, events: Vec<Event>) -> bool {
        let mut events = Some(events);
        let mut cierra = false;
        poner_letras(ctx);
        for _ in 0..veces {
            let entrada = RawInput {
                screen_rect: Some(Rect::from_min_size(Default::default(), vec2(800.0, 600.0))),
                events: events.take().unwrap_or_default(),
                predicted_dt: 1.0 / 60.0,
                ..Default::default()
            };
            let mut salida = ctx.run_ui(entrada, |ui| juego.mostrar(ui));
            salida.textures_delta.clear();
            cierra |= (salida.viewport_output.values())
                .any(|v| v.commands.contains(&ViewportCommand::Close));
        }
        cierra
    }

    fn tecla(key: Key, pressed: bool) -> Event {
        Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: Modifiers::NONE,
        }
    }

    fn boton(pressed: bool) -> Event {
        boton_en(pos2(400.0, 300.0), pressed)
    }

    /// Pulsa el botón de una fila que está en ese puesto.
    fn pulsar(ctx: &egui::Context, juego: &mut Juego, fila: &Fila, cual: usize) -> bool {
        let zona = Rect::from_min_size(Default::default(), vec2(800.0, 600.0));
        let pos = fila.sitio(zona, cual).center();
        pasar(ctx, juego, 2, vec![Event::PointerMoved(pos)]);
        pasar(ctx, juego, 1, vec![boton_en(pos, true)]);
        pasar(ctx, juego, 1, vec![boton_en(pos, false)])
    }

    /// Pulsa una casilla de la pantalla de las partidas o de la de las series.
    fn ranura(ctx: &egui::Context, j: &mut Juego, i: usize) {
        let zona = Rect::from_min_size(Default::default(), vec2(800.0, 600.0));
        let pos = hueco_partida(zona, i).center();
        pasar(ctx, j, 2, vec![Event::PointerMoved(pos)]);
        pasar(ctx, j, 1, vec![boton_en(pos, true)]);
        pasar(ctx, j, 1, vec![boton_en(pos, false)]);
    }

    fn boton_en(pos: egui::Pos2, pressed: bool) -> Event {
        let button = PointerButton::Primary;
        Event::PointerButton {
            pos,
            button,
            pressed,
            modifiers: Modifiers::NONE,
        }
    }

    fn sin_partidas() -> Partidas {
        Partidas::leer(partidas::tests::fichero_de_prueba())
    }

    fn juego() -> Juego {
        let config = Config {
            // Desde la zona segura no se dispara.
            zona_segura: 0.0,
            ..Config::default()
        }
        .sin_enemigos();
        let tablero = Tablero::new(&config, Some("")).unwrap();
        Juego::new(
            vec![(config, tablero)],
            inventadas(&[]),
            None,
            sin_partidas(),
        )
    }

    #[test]
    fn se_empieza_con_su_boton_que_no_dispara_y_el_siguiente_clic_si() {
        let (ctx, mut j) = (egui::Context::default(), juego());
        pasar(&ctx, &mut j, 3, vec![tecla(Key::W, true)]);
        assert_eq!(j.mundo.cuerpo.sitio, j.mundo.tablero.inicio());
        // Un clic en otro sitio no hace nada, y EXIT cierra.
        assert!(!pasar(&ctx, &mut j, 2, vec![boton(true), boton(false)]));
        assert!(pulsar(&ctx, &mut j, &PORTADA, 3));
        assert!(!j.jugando && !j.empezada);
        assert!(!pulsar(&ctx, &mut j, &PORTADA, 0));
        pasar(&ctx, &mut j, 5, vec![]);
        assert!(j.jugando && j.mundo.disparos.is_empty());
        // Un clic tan corto que cabe entero en un fotograma también cuenta.
        pasar(&ctx, &mut j, 1, vec![boton(true), boton(false)]);
        assert_eq!(j.mundo.disparos.len(), 1);
        pasar(&ctx, &mut j, 1, vec![tecla(Key::Escape, true)]);
        assert!(!j.jugando);
    }

    #[test]
    fn apretado_dispara_hasta_soltar_o_quedarse_sin_energia() {
        let (ctx, mut j) = (egui::Context::default(), juego());
        pulsar(&ctx, &mut j, &PORTADA, 0);
        pasar(&ctx, &mut j, 5, vec![]);
        // Cuenta los disparos que salen en unos fotogramas: cada uno gasta una parte de la barra.
        let salen = |j: &mut Juego, veces: usize| {
            let mut cuantos = 0;
            for _ in 0..veces {
                let antes = j.mundo.brillo();
                pasar(&ctx, j, 1, vec![]);
                cuantos += (j.mundo.brillo() < antes - 0.1) as usize;
            }
            cuantos
        };
        // Al soltar, para: en medio segundo le da tiempo a dos.
        pasar(&ctx, &mut j, 1, vec![boton(true)]);
        assert_eq!(salen(&mut j, 30), 1);
        pasar(&ctx, &mut j, 1, vec![boton(false)]);
        assert_eq!(salen(&mut j, 180), 0);
        assert_eq!(j.mundo.brillo(), 1.0);
        // Sin soltar, los cinco de la barra y ninguno más, aunque se recargue entera.
        pasar(&ctx, &mut j, 1, vec![boton(true)]);
        assert_eq!(salen(&mut j, 300), 4);
        assert_eq!(j.mundo.brillo(), 1.0);
        // Al volver a apretar, sigue.
        pasar(&ctx, &mut j, 1, vec![boton(false)]);
        pasar(&ctx, &mut j, 1, vec![boton(true)]);
        assert_eq!(salen(&mut j, 90), 4);
    }

    #[test]
    fn la_rueda_abre_la_camara_y_se_mantiene_en_otra_partida() {
        let (ctx, mut j) = (egui::Context::default(), juego());
        let rueda = |y| Event::MouseWheel {
            unit: MouseWheelUnit::Line,
            delta: vec2(0.0, y),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Unknown,
            modifiers: Modifiers::NONE,
        };
        pulsar(&ctx, &mut j, &PORTADA, 0);
        pasar(&ctx, &mut j, 1, vec![rueda(-1.0), rueda(-1.0)]);
        assert_eq!(j.camara.apertura_pedida(), 85.0);
        pasar(&ctx, &mut j, 5, vec![rueda(1.0)]);
        assert_eq!(j.camara.apertura_pedida(), 80.0);
        pasar(&ctx, &mut j, 1, vec![tecla(Key::Escape, true)]);
        pulsar(&ctx, &mut j, &PAUSA, 1);
        assert!(j.jugando && j.camara.apertura_pedida() == 80.0);
    }

    #[test]
    fn al_superar_un_nivel_cuenta_cinco_segundos_y_pasa_al_siguiente() {
        let nivel = |lado: usize| {
            let mut config = Config {
                columnas: lado,
                filas: lado,
                ..Config::default()
            }
            .sin_enemigos();
            config.clases[0].cuantos = lado - 10;
            let tablero = Tablero::new(&config, Some("")).unwrap();
            (config, tablero)
        };
        let ctx = egui::Context::default();
        let mut j = Juego::new(
            vec![nivel(11), nivel(13), nivel(15)],
            inventadas(&[]),
            None,
            sin_partidas(),
        );
        pulsar(&ctx, &mut j, &PORTADA, 0);
        for (i, lado) in [11, 13].into_iter().enumerate() {
            pasar(&ctx, &mut j, 60, vec![]);
            assert_eq!((j.nivel, j.mundo.tablero.columnas), (i, lado));
            assert_eq!((j.mundo.total_enemigos, j.cuenta), (lado - 10, None));
            j.mundo.vidas = 1;
            j.mundo.enemigos.clear();
            j.mundo.arsenal.recoger(Arma::Canon, 10);
            pasar(&ctx, &mut j, 1, vec![]);
            assert_eq!((j.cuenta, j.fin()), (Some(CUENTA), None));
            assert!(j.altavoz.historia.contains(&Sonido::Superado));
            j.altavoz.historia.clear();
            // La pausa detiene la cuenta, y mientras cuenta se puede rodar.
            pasar(&ctx, &mut j, 120, vec![]);
            pasar(&ctx, &mut j, 1, vec![tecla(Key::Escape, true)]);
            pasar(&ctx, &mut j, 1, vec![tecla(Key::Escape, false)]);
            let falta = j.cuenta.unwrap();
            assert!((falta - 3.0).abs() < 0.1, "{falta}");
            pasar(&ctx, &mut j, 60, vec![]);
            assert_eq!(j.cuenta, Some(falta));
            pulsar(&ctx, &mut j, &PAUSA, 0);
            pasar(&ctx, &mut j, 165, vec![tecla(Key::W, true)]);
            assert!(j.nivel == i && j.mundo.cuerpo.sitio != j.mundo.tablero.inicio());
            pasar(&ctx, &mut j, 30, vec![tecla(Key::W, false)]);
            assert!(j.nivel == i + 1 && j.jugando && j.mundo.vidas == 3);
            // Ha sonado cada segundo: 4, 3, 2, 1 y la salida.
            let suena = |s| j.altavoz.historia.iter().filter(|h| **h == s).count();
            assert_eq!([suena(Sonido::Cuenta), suena(Sonido::Salida)], [4, 1]);
            // Las armas se conservan.
            assert_eq!(j.mundo.arsenal.quedan(Arma::Canon), 10 * (i + 1));
        }
        // Al perder se repite el nivel; el último acaba la partida, y se vuelve al primero.
        j.empezar(1);
        j.mundo.enemigos.truncate(1);
        pasar(&ctx, &mut j, 1, vec![tecla(Key::Escape, true)]);
        pulsar(&ctx, &mut j, &PAUSA, 1);
        assert_eq!((j.nivel, j.mundo.enemigos.len()), (1, 3));
        j.empezar(2);
        j.mundo.enemigos.clear();
        pasar(&ctx, &mut j, 60, vec![tecla(Key::Escape, false)]);
        assert!(!j.jugando && j.fin() == Some(Final::Victoria));
        let suena = |s| j.altavoz.historia.iter().filter(|h| **h == s).count();
        assert_eq!([suena(Sonido::Victoria), suena(Sonido::Superado)], [1, 0]);
        pulsar(&ctx, &mut j, &FINAL, 0);
        assert!(j.jugando && j.nivel == 0);
    }

    #[test]
    fn se_guarda_en_un_hueco_y_se_sigue_en_otra_partida() {
        let nivel = |mapa: &str| {
            let mut config = Config {
                mapa: mapa.into(),
                ..Config::default()
            }
            .sin_enemigos();
            config.clases[0].cuantos = 1;
            let tablero = Tablero::new(&config, Some("")).unwrap();
            (config, tablero)
        };
        let niveles = || vec![nivel("a"), nivel("b"), nivel("c")];
        let fichero = partidas::tests::fichero_de_prueba();
        let nuevo = || {
            Juego::new(
                niveles(),
                inventadas(&[]),
                None,
                Partidas::leer(fichero.clone()),
            )
        };
        let lleno = |j: &Juego, i: usize| match &j.partidas.huecos()[i] {
            Hueco::Lleno(p) => p.donde(j.series.lista(), j.serie).map(|d| d.1),
            _ => None,
        };
        let (ctx, mut j) = (egui::Context::default(), nuevo());
        pulsar(&ctx, &mut j, &PORTADA, 0);
        // En la cuenta atrás se guarda el nivel siguiente, con las armas de ahora.
        j.mundo.enemigos.clear();
        j.mundo.arsenal.recoger(Arma::Canon, 7);
        pasar(&ctx, &mut j, 5, vec![]);
        pasar(&ctx, &mut j, 1, vec![tecla(Key::Escape, true)]);
        pasar(&ctx, &mut j, 1, vec![tecla(Key::Escape, false)]);
        pulsar(&ctx, &mut j, &PAUSA, 2);
        ranura(&ctx, &mut j, 9);
        assert!(
            !j.jugando && lleno(&j, 9) == Some(1),
            "{:?}",
            j.partidas.huecos()
        );
        // Uno lleno pide otra pulsación. Escape vuelve a la pausa.
        j.empezar(0);
        ranura(&ctx, &mut j, 9);
        assert_eq!(lleno(&j, 9), Some(1));
        ranura(&ctx, &mut j, 9);
        assert_eq!(lleno(&j, 9), Some(0));
        (j.nivel, j.al_entrar) = (1, j.mundo.arsenal.clone());
        j.al_entrar.recoger(Arma::Canon, 7);
        ranura(&ctx, &mut j, 3);
        assert_eq!(lleno(&j, 3), Some(1));
        pasar(&ctx, &mut j, 1, vec![tecla(Key::Escape, true)]);
        assert!(j.ranuras.is_none() && !j.jugando);

        // Otro día, desde la portada. Los vacíos no hacen nada, y BACK vuelve.
        let (ctx, mut j) = (egui::Context::default(), nuevo());
        pulsar(&ctx, &mut j, &PORTADA, 2);
        ranura(&ctx, &mut j, 0);
        assert!(!j.jugando && j.ranuras.is_some());
        ranura(&ctx, &mut j, HUECOS);
        assert!(!j.empezada && j.ranuras.is_none());
        pulsar(&ctx, &mut j, &PORTADA, 2);
        ranura(&ctx, &mut j, 3);
        assert!(j.jugando && j.ranuras.is_none() && j.nivel == 1);
        pasar(&ctx, &mut j, 3, vec![]);
        assert!(j.mundo.arsenal.quedan(Arma::Canon) == 7 && j.mundo.disparos.is_empty());
        std::fs::remove_file(fichero).unwrap();
        // Todo cabe en una ventana pequeña.
        let zona = Rect::from_min_size(Default::default(), vec2(800.0, 600.0));
        for i in 0..=HUECOS {
            let hueco = hueco_partida(zona, i);
            assert!(zona.contains_rect(hueco));
            assert!((0..i).all(|k| !hueco.intersects(hueco_partida(zona, k))));
        }
        assert!([PORTADA, PAUSA, FINAL, DERROTA].iter().all(|fila| {
            (0..fila.botones.len()).all(|i| zona.contains_rect(fila.sitio(zona, i)))
        }));
    }

    #[test]
    fn se_elige_la_serie_en_la_portada_y_load_abre_la_de_la_partida() {
        let fichero = partidas::tests::fichero_de_prueba();
        let series = || {
            inventadas(&[
                ("Una", &["a", "b"]),
                ("Otra", &["c", "d"]),
                ("Mal", &["roto"]),
            ])
        };
        let nuevo = || {
            let niveles = ["a", "b"].map(|m| nivel_de(m).unwrap()).into();
            Juego::new(niveles, series(), None, Partidas::leer(fichero.clone()))
        };
        let (ctx, mut j) = (egui::Context::default(), nuevo());
        assert_eq!((j.serie, j.series.lista().len()), (0, 3));
        // Una con errores no se abre, y se dice. BACK vuelve.
        pulsar(&ctx, &mut j, &PORTADA, 1);
        ranura(&ctx, &mut j, 2);
        assert!(j.serie == 0 && !j.eligiendo.as_ref().unwrap().mensaje.is_empty());
        ranura(&ctx, &mut j, HUECOS);
        assert!(j.eligiendo.is_none() && !j.empezada);
        pulsar(&ctx, &mut j, &PORTADA, 1);
        ranura(&ctx, &mut j, 1);
        assert!(j.eligiendo.is_none() && !j.empezada && j.serie == 1);
        assert_eq!((j.config.mapa.as_str(), j.niveles.len()), ("c", 2));
        assert_eq!(j.partidas.ultima_serie(), Some("c,d"));
        // Se juega, se guarda en su segundo nivel y se vuelve a la portada.
        pulsar(&ctx, &mut j, &PORTADA, 0);
        pasar(&ctx, &mut j, 5, vec![]);
        assert!(j.jugando);
        j.empezar(1);
        pasar(&ctx, &mut j, 1, vec![tecla(Key::Escape, true)]);
        pasar(&ctx, &mut j, 1, vec![tecla(Key::Escape, false)]);
        pulsar(&ctx, &mut j, &PAUSA, 2);
        ranura(&ctx, &mut j, 0);
        ranura(&ctx, &mut j, HUECOS);
        pulsar(&ctx, &mut j, &PAUSA, 4);
        assert!(!j.empezada && !j.jugando && (j.serie, j.nivel) == (1, 0));

        // Al abrir el juego está la primera; LOAD pasa a la otra.
        let (ctx, mut j) = (egui::Context::default(), nuevo());
        pulsar(&ctx, &mut j, &PORTADA, 2);
        ranura(&ctx, &mut j, 0);
        std::fs::remove_file(&fichero).unwrap();
        assert!(j.jugando && (j.serie, j.nivel) == (1, 1) && j.config.mapa == "d");
    }

    #[test]
    fn cada_serie_da_sus_armas_al_empezar_y_solo_entonces() {
        let nivel = |mapa: &str, rapida: usize| {
            let (mut config, tablero) = nivel_de(mapa).unwrap();
            config.inicio = [rapida, 0, 0];
            (config, tablero)
        };
        let niveles = vec![
            nivel("una/1", 0),
            nivel("otra/1", 2000),
            nivel("otra/2", 2000),
        ];
        let ctx = egui::Context::default();
        let mut j = Juego::new(niveles, inventadas(&[]), None, sin_partidas());
        pulsar(&ctx, &mut j, &PORTADA, 0);
        for (nivel, quedan, gasta) in [(0, 0, 0), (1, 2000, 500), (2, 1500, 0)] {
            assert_eq!(
                (j.nivel, j.mundo.arsenal.quedan(Arma::Rapida)),
                (nivel, quedan)
            );
            j.mundo.arsenal.elegir(Arma::Rapida);
            (0..gasta).for_each(|_| j.mundo.arsenal.gastar());
            j.mundo.enemigos.clear();
            pasar(&ctx, &mut j, 330, vec![]);
        }
        // Al repetir el nivel se tienen las que había al entrar.
        j.empezar(1);
        assert_eq!(j.mundo.arsenal.quedan(Arma::Rapida), 1500);
        assert_eq!(Arsenal::inicial(&j.niveles[1].0).quedan(Arma::Rapida), 2000);
    }

    #[test]
    fn con_muchas_series_hay_varias_paginas() {
        let nombres: Vec<_> = (0..12).map(|i| format!("m{i}")).collect();
        let mapas: Vec<[&str; 1]> = nombres.iter().map(|n| [n.as_str()]).collect();
        let lista: Vec<_> = (mapas.iter()).map(|m| (m[0], &m[..])).collect();
        let niveles = vec![nivel_de("m0").unwrap()];
        let (ctx, mut j) = (
            egui::Context::default(),
            Juego::new(niveles, inventadas(&lista), None, sin_partidas()),
        );
        pulsar(&ctx, &mut j, &PORTADA, 1);
        let zona = Rect::from_min_size(Default::default(), vec2(800.0, 600.0));
        let pos = hueco_partida(zona, HUECOS).center() + vec2(180.0, 0.0);
        pasar(&ctx, &mut j, 2, vec![Event::PointerMoved(pos)]);
        pasar(&ctx, &mut j, 1, vec![boton_en(pos, true)]);
        pasar(&ctx, &mut j, 1, vec![boton_en(pos, false)]);
        ranura(&ctx, &mut j, 1);
        assert_eq!((j.serie, j.config.mapa.as_str()), (11, "m11"));
    }

    #[test]
    fn se_cambia_de_arma_con_el_tabulador_y_los_numeros() {
        let (ctx, mut j) = (egui::Context::default(), juego());
        pulsar(&ctx, &mut j, &PORTADA, 0);
        let pulsa = |j: &mut Juego, key| {
            pasar(&ctx, j, 1, vec![tecla(key, true)]);
            pasar(&ctx, j, 1, vec![tecla(key, false)]);
            j.mundo.arsenal.actual
        };
        // Las que no se tienen no se pueden elegir.
        assert_eq!(pulsa(&mut j, Key::Num3), Arma::Normal);
        j.mundo.arsenal.recoger(Arma::Tridente, 50);
        j.mundo.arsenal.recoger(Arma::Canon, 10);
        assert_eq!(pulsa(&mut j, Key::Num3), Arma::Tridente);
        assert_eq!(pulsa(&mut j, Key::Num2), Arma::Tridente);
        assert_eq!(pulsa(&mut j, Key::Tab), Arma::Canon);
        assert_eq!(pulsa(&mut j, Key::Tab), Arma::Normal);
        assert_eq!(pulsa(&mut j, Key::Num4), Arma::Canon);
        assert_eq!(pulsa(&mut j, Key::Num1), Arma::Normal);
        // El tabulador no deja elegido ningún botón de la pausa.
        pulsa(&mut j, Key::Tab);
        pulsa(&mut j, Key::Escape);
        assert!(!j.jugando && ctx.memory(|m| m.focused()).is_none());
        // Al empezar de nuevo se tienen las armas con las que se entró.
        pulsar(&ctx, &mut j, &PAUSA, 1);
        assert!(j.jugando && !j.mundo.arsenal.tiene(Arma::Tridente));
    }

    #[test]
    fn los_huecos_de_las_armas_no_se_pisan_con_nada() {
        let zona = Rect::from_min_size(Default::default(), vec2(800.0, 600.0));
        let mira = Camara::new(75.0).mira(zona);
        for i in 0..4 {
            let hueco = hueco_arma(zona, i);
            assert!(zona.contains_rect(hueco) && !hueco.contains(mira));
            assert!((0..i).all(|k| !hueco.intersects(hueco_arma(zona, k))));
        }
    }

    #[test]
    fn los_botones_de_la_pausa_y_de_los_finales() {
        let (ctx, mut j) = (egui::Context::default(), juego());
        pulsar(&ctx, &mut j, &PORTADA, 0);
        let pausar = |j: &mut Juego| {
            pasar(&ctx, j, 1, vec![tecla(Key::Escape, true)]);
            pasar(&ctx, j, 1, vec![tecla(Key::Escape, false)]);
            assert!(!j.jugando);
        };
        // RESUME sigue la misma partida, sin disparar. Un clic en otro sitio, no.
        pasar(&ctx, &mut j, 5, vec![]);
        pausar(&mut j);
        let reloj = j.mundo.reloj;
        pasar(&ctx, &mut j, 2, vec![boton(true), boton(false)]);
        assert!(!j.jugando);
        pulsar(&ctx, &mut j, &PAUSA, 0);
        pasar(&ctx, &mut j, 2, vec![]);
        assert!(j.jugando && j.mundo.reloj > reloj && j.mundo.disparos.is_empty());
        // RESTART empieza otra, y EXIT cierra.
        pausar(&mut j);
        pulsar(&ctx, &mut j, &PAUSA, 1);
        assert!(j.jugando && j.mundo.reloj == 0.0);
        pausar(&mut j);
        assert!(pulsar(&ctx, &mut j, &PAUSA, 5) && !j.jugando);

        // Al acabar, los botones no hacen caso hasta pasado un momento.
        pulsar(&ctx, &mut j, &PAUSA, 0);
        (j.mundo.total_dianas, j.mundo.total_enemigos) = (1, 0);
        assert!(j.mundo.fin().is_some());
        pasar(&ctx, &mut j, 1, vec![]);
        pulsar(&ctx, &mut j, &FINAL, 0);
        assert!(!j.jugando && j.mundo.fin().is_some());
        pasar(&ctx, &mut j, 60, vec![]);
        assert!(pulsar(&ctx, &mut j, &FINAL, 3));
        pulsar(&ctx, &mut j, &FINAL, 0);
        assert!(j.jugando && j.mundo.fin().is_none());
    }

    #[test]
    fn el_radar_gira_con_la_mira_y_lo_lejano_queda_en_el_borde() {
        let cuarto = std::f32::consts::FRAC_PI_2;
        let cerca = |frente, sitio, (x, y): (f32, f32), dentro| {
            let (v, a_tiro) = en_radar([10.0, 10.0], frente, 20.0, sitio);
            assert!((v - vec2(x, y)).length() < 1e-4, "{v:?}");
            assert_eq!(a_tiro, dentro);
        };
        // Mirando al fondo (-z): lo de delante, arriba; lo de +x, a la derecha.
        cerca(0.0, [10.0, 0.0], (0.0, -0.5), true);
        cerca(0.0, [20.0, 10.0], (0.5, 0.0), true);
        cerca(0.0, [10.0, 20.0], (0.0, 0.5), true);
        // Mirando a la derecha, lo de +x queda delante, y lo del fondo, a la izquierda.
        cerca(cuarto, [20.0, 10.0], (0.0, -0.5), true);
        cerca(cuarto, [10.0, 0.0], (-0.5, 0.0), true);
        // Fuera del alcance.
        cerca(0.0, [60.0, 10.0], (1.0, 0.0), false);
        cerca(0.0, [10.0, 10.0], (0.0, 0.0), true);
    }

    #[test]
    fn las_flechas_y_wasd_hacen_lo_mismo_respecto_a_la_mira() {
        for (flecha, letra) in [
            (Key::ArrowUp, Key::W),
            (Key::ArrowLeft, Key::A),
            (Key::ArrowDown, Key::S),
            (Key::ArrowRight, Key::D),
        ] {
            let sitios = [flecha, letra].map(|t| {
                let (ctx, mut j) = (egui::Context::default(), juego());
                pulsar(&ctx, &mut j, &PORTADA, 0);
                // Un cuarto de vuelta a la derecha: delante pasa a ser +x.
                let cuarto = std::f32::consts::FRAC_PI_2 / 0.0022;
                let raton = Event::MouseMoved(vec2(cuarto, 0.0));
                pasar(&ctx, &mut j, 20, vec![raton, tecla(t, true)]);
                let [x, z] = j.mundo.tablero.inicio();
                [j.mundo.cuerpo.sitio[0] - x, j.mundo.cuerpo.sitio[1] - z]
            });
            let [x, z] = sitios[0];
            assert!((x - sitios[1][0]).abs() < 1e-3 && (z - sitios[1][1]).abs() < 1e-3);
            let bien = match letra {
                Key::W => x > 0.5 && z.abs() < 0.01,
                Key::S => x < -0.5 && z.abs() < 0.01,
                Key::D => z > 0.5 && x.abs() < 0.01,
                _ => z < -0.5 && x.abs() < 0.01,
            };
            assert!(bien, "{letra:?} {x} {z}");
        }
    }
}
