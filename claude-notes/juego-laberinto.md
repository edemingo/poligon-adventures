---
name: juego-laberinto
description: Estado y forma de trabajo del juego de laberinto en Rust (cuadrado + editor laberinto); leer al retomar el desarrollo
metadata:
  type: project
---

Juego en `lab/cuadrado` (2D minifb y 3D eframe/glow) y editor de mapas en `lab/laberinto`. A 2026-12-27 todo lo pedido está hecho y subido (`518c406`, rama `main`, https://github.com/edemingo/game-test, público). No hay tareas pendientes. Las reglas del juego están en `cuadrado/MANUAL-JUEGO.md` y los parámetros en `cuadrado/MANUAL-CONFIGURACION.md`.

**Sin probar:** partida completa en los mapas reales (equilibrio de dificultad), botones de Game Over/Victoria con ratón real, giro de cámara con ratón, Z y X a la vez.

**Avisos ya dados:** El editor no tiene campos para enemigos, cofres ni comida: se escriben a mano en el mapa.

**Why:** la conversación original es muy larga; esto permite seguir sin ella.
**How to apply:** leer los manuales y `git log`, y seguir [[juego-forma-de-trabajo]] y [[juego-herramientas]].
