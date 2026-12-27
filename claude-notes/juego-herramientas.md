---
name: juego-herramientas
description: Guiones para capturar la ventana del juego y comprobar los manuales, y trampas conocidas al usarlos
metadata:
  type: reference
---

Copias en `herramientas/`, junto a esta nota (el original estaba en un directorio temporal):
- `keys.py` y `v20.py` (base), `v21.py`–`v33.py`: abren el juego y capturan la ventana. Copiar antes toda la carpeta a un directorio temporal `$S` (ahí leen sus piezas y dejan las capturas) y, desde `cuadrado`: `python3 $S/vNN.py $S $PWD/target/debug/cuadrado x 3d|2d`.
- `comprobar.py`: compara manual y programa; desde `cuadrado`, con `export S` apuntando a ese mismo directorio.
- `ed_base.py`: función `ed(fichero, [(viejo, nuevo[, veces])])` para editar.

Trampas: `cargo test` no recompila el ejecutable, hacer `cargo build` antes de capturar; en 2D la ventana cambia de identificador si el mapa siguiente tiene otro tamaño. Ver [[juego-laberinto]].
