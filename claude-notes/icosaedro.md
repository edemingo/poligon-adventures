---
name: icosaedro
description: Segundo juego (lab/icosaedro), icosaedro que rueda y dispara; decisiones tomadas y lo que falta por confirmar con el usuario
metadata:
  type: project
---

Proyecto Rust aparte, solo 3D, empezado el 2026-12-27; no depende de `cuadrado`. Pedido por el usuario: icosaedro verde semitransparente que rueda sobre sus caras, mira con el ratón que marca el frente, flechas o WASD, saltos, 5 disparos por barra (al principio 3) con recarga un 20 % más lenta, brillo proporcional a la energía, suelo gris suave y cielo negro.

Decisiones mías, sin confirmar: movimiento libre hacia la mira (no de cuadro en cuadro; los cuadros sirven para muros, obstáculos y líneas), cámara detrás, la recarga espera a que pase el tiempo entre disparos, ventana de tamaño fijo en vez de `tamano-hueco`.

**Why:** versión mínima jugable; el usuario irá pidiendo cambios de uno en uno, ver [[juego-forma-de-trabajo]].
**How to apply:** leer `icosaedro/MANUAL.md`. Para verlo sin manos: `CAPTURAS=carpeta cargo run --example captura -- [--parámetros]`.

El juego se llama «ICO Adventures» (nombre y logo del usuario: `icosaedro/logo.png`, no modificarlo; se ve en la portada). Carpeta, ejecutable y `.conf` siguen siendo `icosaedro`. Repositorio propio dentro de esa carpeta: https://github.com/edemingo/poligon-adventures (público, rama `main`); el de `lab` (game-test) lo ignora.

Enemigos (definidos por el usuario el 2026-12-27): tabla en `MANUAL.md`. Dianas y estrellados desactivados a petición suya; objetivo confirmado por el usuario (2026-12-27): eliminar a todos los enemigos del laberinto. Interpretaciones mías sin confirmar: el tetraedro lanza losas (no se lanza él), los enemigos atraviesan las barreras, octaedro y dodecaedro igual de lentos que el hexaedro, estrellados con 12 y 20 puntas como vida. El usuario pidió después zona segura en la salida (sustituye a la protección al reaparecer) y curación al estar quieto.

Ajustes de dificultad pedidos por el usuario tras jugar: como mucho 2 enemigos disparan a la vez, enemigos un 40 % más lentos, sus disparos quitan 2 caras, no se dispara desde la zona segura.

Mapa inicial (2026-12-27): el usuario pidió «como el triple»; lo interpreté como triple por lado (60 x 60) y lo aceptó, con bloques rosados de 4 veces la altura del personaje, dos rampas en cada uno y 18 enemigos.

Idioma (2026-12-27): los textos que se ven en la ventana van en inglés, a petición del usuario (START, EXIT, Lives…); manual, parámetros, comentarios y avisos de terminal siguen en español.

Niveles (2026-12-27): once mapas en `plantilla`, cuenta atrás de 5 s entre ellos. `mapa2`–`mapa11` salen de `herramientas/ico-niveles.py` (ejecutar desde `icosaedro/`; sobrescribe los mapas). Decisiones mías sin confirmar: vidas y caras completas en cada nivel, y al perder se repite el nivel.

El usuario pidió subir estas notas al repositorio de ICO Adventures, en `claude-notes/` (2026-12-27): es una copia y se actualiza en cada commit y push. Copiar todo menos `juego-laberinto.md`, que allí lleva una frase menos a propósito, y revisar antes que no haya nada privado, porque es público.
