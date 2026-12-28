---
name: juego-forma-de-trabajo
description: Cómo trabaja el usuario en el juego de laberinto - español, commits solo si los pide, ficheros suyos que no se tocan
metadata:
  type: feedback
---

- Responder en español. Pide los cambios de uno en uno, de forma incremental.
- Commit o push solo cuando lo pida; a veces pide solo commit.
- En ICO Adventures, cada vez que pida commit y push, actualizar también `claude-notes/` en el mismo push, sin preguntar (norma suya del 2026-12-27). Cómo copiarlas: [[icosaedro]].
- No se modifican `texturas/*`, `cuadrado/prototipo1.txt` ni `cuadrado/abierto1.txt`. `cuadrado.conf` lo edita también el usuario: conservar sus valores (lista de mapas, 15 enemigos).
- Lo ajustable suele quererlo como parámetro con nombre en `cuadrado.conf`.

**Why:** los commits sueltos los pidió siempre expresamente; los mapas y texturas son suyos. Lo de no tocarlos es un criterio adoptado al trabajar, no una orden literal.
**How to apply:** en cada cambio del [[juego-laberinto]]; mantener los dos manuales al día.

En cambios de aspecto (miras, iconos, formas), enseñar antes el diseño: una imagen con dos o tres propuestas sobre una captura del juego, abierta con `xdg-open`, y aplicar solo la elegida. **Why:** el 2026-12-28 rechazó unas miras ya publicadas y pidió «ver el diseño antes de aplicarlo». **How to apply:** no tocar el código hasta que elija.

Repetir las pruebas con azar 15 veces como mucho, salvo que sea imprescindible (pedido el 2026-12-28: primero bajó de 90 a 45, luego a 25 y luego a 15). **Why:** más le parece excesivo. **How to apply:** 15 en total, también al buscar un fallo raro. Una detrás de otra.

No cargar la CPU con pruebas, medidas y compilaciones. **Why:** el 2026-12-28 se quejó de que se la estaba comiendo. **How to apply:** todo seguido, no a la vez, con `nice -n 19 taskset -c 8-15` (8 de sus 16 núcleos, los que dijo).
