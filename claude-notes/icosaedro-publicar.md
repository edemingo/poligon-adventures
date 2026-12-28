---
name: icosaedro-publicar
description: Pasos exactos para comprobar, subir y publicar una versión de ICO Adventures; leer cuando pida commit, push o publicar
metadata:
  type: reference
---

Solo cuando el usuario lo pida ([[juego-forma-de-trabajo]]). `P` = carpeta `icosaedro`, `S` = carpeta temporal de la sesión; copiar antes a `S` los `herramientas/ico-*.sh`. Todo con `nice -n 19` y `taskset -c 8-15`, de uno en uno.

1. **Comprobar:** `ico-prueba.sh [filtro]` (fmt y pruebas en `$S/limpio`, con los trucos a 0); `ico-ligero.sh` añade clippy y 15 repeticiones de las pruebas con azar. Va escribiendo `$S/progreso.txt`: abrir antes la ventana con `ico-progreso.sh` ([[icosaedro-progreso-en-vivo]]). Las copias para medir necesitan `logo.png`. Si una prueba con azar falla aunque sea una vez, no publicar: medir con `ico-varias.sh veces variante prueba` (binario de pruebas `release` en `$S/bv_<variante>` y su copia en `$S/v_<variante>`) y con los `ico-medir-*.py <copia>`, que añaden una prueba de medida a una **copia**, nunca al proyecto (`medir_atasco`, `medir_caza`, `medir_tiempos`). En la v1.8.5 salieron así cuatro fallos de 1 entre 300 a 700.
2. **Versión:** `git fetch`, HEAD = origin/main; `Cargo.toml` y `cargo update -p icosaedro --offline`; `icosaedro-estado.md` al día.
3. **Portada y series** llevan el número de versión: copia en `$S/fotos` con `ico-escenas.patch`, `CARGO_TARGET_DIR=$S/tfotos cargo build --example captura`, `ico-foto.sh port "2.4 foto a;2.6 en 562 576 1;2.8 en 562 576 0;3.6 foto b;3.9 fin"`, y `convert -resize 960x -strip -interlace Plane -quality 88` a `capturas/`. Mirarlas.
4. **Paquete:** `./empaquetar.sh` (sin Docker); extraer `dist/ICO-Adventures-X-x86_64.tar.gz` en carpeta nueva y comparar levels, capturas, MANUAL, LICENSE, licencias y `.conf` (trucos a 0); abrir el AppImage 4 s (`timeout` da 124) y buscar rutas personales en el binario.
5. **Notas:** copiar a `claude-notes/` esta nota, `icosaedro-progreso-en-vivo.md`, `icosaedro-estado.md`, `juego-herramientas.md`, `juego-forma-de-trabajo.md`, `icosaedro.md`, `MEMORY.md` y `herramientas/ico-*`; nunca `juego-laberinto.md`. Buscar rutas, correos y claves antes de subir.
6. **Commits:** el del cambio y otro «Versión X». Si cambia el `.conf`, sube con los trucos a 0 sin tocar el del usuario: `git update-index --cacheinfo 100644,$(git hash-object -w $S/limpio/icosaedro.conf),icosaedro.conf`. Por eso `git status` siempre enseña ` M icosaedro.conf`.
7. **Publicar:** push, etiqueta anotada `vX`, `gh release create vX dist/… --verify-tag --latest --title "ICO Adventures X" --notes-file …` (novedades + `herramientas/ico-notas-version.md` con el número cambiado); descargar y comparar sha256.
