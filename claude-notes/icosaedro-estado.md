---
name: icosaedro-estado
description: Punto en el que quedó ICO Adventures (icosaedro) al guardar la sesión; leer primero al retomarlo
metadata:
  type: project
---

A 2026-12-27 todo lo pedido está hecho y subido (rama `main`, poligon-adventures); 84 pruebas pasan. Dificultad subida a petición del usuario (2026-12-27): +1 de cada tipo en los niveles 1 a 5; en los 6 a 10, 1 a 5 hexaedros pasan a dodecaedros. Los enemigos del nivel 1 están ahora en `mapa1.txt`, no en el `.conf`. Ofrecido: +1 de cada tipo también en los 6 a 10, porque el 6 queda algo más fácil que el 5. No hay tareas a medias. `jefe = 1` solo se admite dentro de un mapa.

Para probar el combate final: `cargo run -- --plantilla mapa11.txt --godMode 1 --AllWeapons 1`. Los trucos van a 0 en el `.conf` del repositorio: comprobarlo antes de cada commit, por si el usuario los ha activado para jugar (los tenía a 1 en su carpeta el 2026-12-27; se sube el `.conf` con ellos a 0 sin tocar el suyo, y con ellos a 1 falla `lo_que_trae_el_programa_es_valido`).

Hecho: seis tipos de enemigo (estrellados y dianas desactivados), caras como vida, 3 vidas, zona segura, curación, bloques con rampas, muros altos rosados, radar, rueda para abrir la cámara, 5 disparos y automático hasta vaciar la barra, botones y textos en inglés, once niveles con cuenta atrás, ayudas en dianas (salud y armas 2 a 4, `src/armas.rs`) con cuatro huecos abajo, nivel 11 con jefe final volador que ve por un foco (`src/jefe.rs`), trucos `godMode`, `AllWeapons` y `noReload` en el `.conf`, sonidos fabricados por código (`src/sonido.rs`, `volumen`), jefe sin ojo a petición del usuario, saltito y alarma al descubrirte, y señales sobre enemigos y jefe (`src/atencion.rs`): ! blanca, ! roja mientras te ve, ¿? azul 5 s al perderte, ! amarilla 20 s a cubierto si le das sin que te vea (`alerta-enemigos`, `recibir` y `cubrirse` en `src/enemigos.rs`, `refugio` en `src/tablero.rs`; en alerta ve a 20 huecos y el agredido tiene preferencia de turno); pasitos al cambiar de cara de apoyo (`pisar` en `src/mundo.rs`, mínimo 0,095 s entre ellos). Obstáculos bajos desactivados con `con-obstaculos = 0`.

**Sin probar por mí:** ningún nivel jugado entero (dificultad de los niveles 2 a 11, y si las armas lo hacen demasiado fácil), ni ratón y rueda reales, ni los sonidos de oído (solo analizados); solo entrada simulada y capturas.

**Ofrecido y sin respuesta:** poner en inglés manual, parámetros y avisos de terminal; añadir a `claude-notes/` la frase omitida sobre licencias de texturas; confirmar que las vidas se reponen en cada nivel y que al perder se repite el nivel; y de las armas: se conservan entre niveles, recogerlas no cambia a ellas, sale una de cada por nivel; y del jefe: aguanta 100 impactos, vuela a 2,8, tarda 0,9 s en disparar al verte, se vuelve al recibir un disparo. Forma del jefe: la de 32 puntas («gran icosaedro estrellado»); el usuario probó la del gran dodecaedro estrellado, de 20, y prefirió volver a esta. Ideas ofrecidas: sonido al recoger ayudas, al ser visto por el jefe, en la cuenta atrás y en la victoria; estrellados en los niveles 8 a 10; guardar el progreso.

**Why:** la conversación es muy larga; esto permite seguir sin ella.
**How to apply:** leer también [[icosaedro]] y `icosaedro/MANUAL.md`. En cada cambio: parámetro en `icosaedro.conf` con el mismo valor que en `config.rs` (hay una prueba que lo exige), manual al día, `cargo test --lib`, `cargo clippy --all-targets`, `cargo fmt --check`, ver capturas, informar y preguntar por el commit ([[juego-forma-de-trabajo]]). Para capturar una situación concreta (colocar al jugador, forzar victoria o derrota), hacerlo en una copia temporal del proyecto, no en el código. `FOTOS=n` en el ejemplo `captura` se queda quieto y hace n fotos, una cada medio segundo.

Sonido: sin `alsa.pc` en este equipo, por eso no se usan `cpal` ni `rodio`; se carga `libasound.so.2` al arrancar. Para capturas, `--volumen 0`.
