---
name: juego-forma-de-trabajo
description: Cómo trabaja el usuario en el juego de laberinto - español, commits solo si los pide, ficheros suyos que no se tocan
metadata:
  type: feedback
---

- Responder en español. Pide los cambios de uno en uno, de forma incremental.
- Commit o push solo cuando lo pida; a veces pide solo commit.
- No se modifican `texturas/*`, `cuadrado/prototipo1.txt` ni `cuadrado/abierto1.txt`. `cuadrado.conf` lo edita también el usuario: conservar sus valores (lista de mapas, 15 enemigos).
- Lo ajustable suele quererlo como parámetro con nombre en `cuadrado.conf`.

**Why:** los commits sueltos los pidió siempre expresamente; los mapas y texturas son suyos. Lo de no tocarlos es un criterio adoptado al trabajar, no una orden literal.
**How to apply:** en cada cambio del [[juego-laberinto]]; mantener los dos manuales al día.
