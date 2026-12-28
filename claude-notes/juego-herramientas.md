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

ICO Adventures, escenas para capturas (las del manual): `herramientas/ico-escenas.patch` se aplica con `patch -p1` a una **copia temporal** de `icosaedro` (`src levels examples Cargo.* logo.png` y el `.conf` con los trucos a 0), nunca al proyecto. Después, `cargo build --example captura` y ejecutar con estas variables:
- `ESCENA="hexa -1 -5;octa 1 -5;salud 0 -2 x;jefe -1 -12"`: qué hay y dónde, respecto al jugador (z negativa = delante; la `x` final, ayuda ya abierta; `jefe` solo en mapa11). `YO=dx,dz` mueve al jugador desde la salida; `QUIETOS=1` para a los enemigos.
- `GUION="0.4 start 0;0.5 start 1;0.6 start 0;0.8 raton 0 40;0.9 tecla 3 1;1.6 foto a;1.9 fin"`; `CAPTURAS=carpeta`.
- De una en una: varias ventanas a la vez dan fotos repetidas o se quedan en la portada.

El directorio temporal tiene cuota: si `cargo` falla al enlazar, mirar `df` y borrar compilaciones viejas propias.
