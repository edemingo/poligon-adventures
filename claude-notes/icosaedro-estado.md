---
name: icosaedro-estado
description: Punto en el que quedó ICO Adventures (icosaedro) al guardar la sesión; leer primero al retomarlo
metadata:
  type: project
---

A 2026-12-27 todo lo pedido está hecho y subido (`9625a6e`, rama `main`, poligon-adventures); 57 pruebas pasan. No hay tareas a medias.

Hecho: seis tipos de enemigo (estrellados y dianas desactivados), caras como vida, 3 vidas, zona segura, curación, bloques con rampas, muros altos rosados, radar, rueda para abrir la cámara, 5 disparos y automático hasta vaciar la barra, botones y textos en inglés, once niveles con cuenta atrás. Obstáculos bajos desactivados con `con-obstaculos = 0`.

**Sin probar por mí:** ningún nivel jugado entero (dificultad de los niveles 2 a 11), ni ratón y rueda reales; solo entrada simulada y capturas.

**Ofrecido y sin respuesta:** poner en inglés manual, parámetros y avisos de terminal; añadir a `claude-notes/` la frase omitida sobre licencias de texturas; confirmar que las vidas se reponen en cada nivel y que al perder se repite el nivel.

**Why:** la conversación es muy larga; esto permite seguir sin ella.
**How to apply:** leer también [[icosaedro]] y `icosaedro/MANUAL.md`. En cada cambio: parámetro en `icosaedro.conf` con el mismo valor que en `config.rs` (hay una prueba que lo exige), manual al día, `cargo test --lib`, `cargo clippy --all-targets`, `cargo fmt --check`, ver capturas, informar y preguntar por el commit ([[juego-forma-de-trabajo]]). Para capturar una situación concreta (colocar al jugador, forzar victoria o derrota), hacerlo en una copia temporal del proyecto, no en el código. `FOTOS=n` en el ejemplo `captura` se queda quieto y hace n fotos, una cada medio segundo.
