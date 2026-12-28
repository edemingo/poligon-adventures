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

Escenas exactas de las capturas del manual (mejor de una en una: a la vez repiten fotogramas). `I="0.4 start 0;0.5 start 1;0.6 start 0"`; salvo aviso, `-resize 960x`, y siempre `-strip -interlace Plane -quality 88`:
- portada y series: `0.9 foto a;1.1 en 562 576 1;1.2 en 562 576 0;1.8 foto b;2 fin` (pulsa LEVELS). Pausa: `$I;1.6 tecla Esc 1;2.2 foto a;2.4 fin`.
- estela: `QUIETOS=1 ESCENA="hexa 1.4 -2.4;octa 4.2 -2.6;tetra 5.4 -1"`, `$I;0.8 tecla D 1;1.5 foto a;1.7 fin`.
- combate: `YO=0,-3.6 ESCENA="hexa -1.3 -4;octa 1.3 -4.6;dode 0 -7"`, `$I;0.75 raton 0 25;1.4 start 1;2.15 foto 3;2.7 start 0;2.8 fin`; repetir hasta que salga bien.
- andanada (la torre; 1920x1080, `-resize 960x`): `YO=4,-16 ESCENA="orto 0 0.55"` (lado de 0 a 3 y parte de 0 a 1), `$I;3 raton 0 -330;4.25 foto b;5 fin`, `mapa1.txt`, `I` a 2.4, 2.6 y 2.8.
- huida (recorte `640x340+330+180`): `YO=0,-3.6 ESCENA="tetra -1.7 -4.6;octa 1.2 -4.8;hexa -0.3 -5.6"`, `$I;0.75 raton 0 25;2.2 start 1;2.6 foto 2;3.3 start 0;3.5 fin`.
- embestida (mismo recorte): `YO=0,-2.5 ESCENA="dode -0.8 -6"`, foto a los 2.3 s.
- bloques: `YO=0,8 ESCENA="octa 2 -3;hexa -9 -21"`, `$I;0.8 raton 0 60;1.5 raton 250 0;2.0 foto b;2.2 fin --plantilla levels/default/mapa6.txt`. Jefe: `YO=7,23 ESCENA="jefe -1 -12"`, `raton 0 -200` a los 0.8 y foto a los 2.0, `mapa11.txt`.
- enemigos y ayudas (`--ancho 1920 --alto 1080`, recorte `800x400+560+330`, `QUIETOS=1`, `raton 0 -60`): `tetra -2.2 -2.6;hexa -1.1 -2.6;octa 0 -2.6;dode 1.1 -2.6;estre 2.2 -2.6` (recorte `800x400+556+270`), y `salud -1.8 -2.6 x;rapida -0.6 -2.6 x;tridente 0.6 -2.6 x;canon 1.8 -2.6`.
- trepar (v1.8.3, 1280x720; `I` a 2.4, 2.6 y 2.8; `VISTO=dx,dz` avisa a los enemigos de que está ahí): `YO=0,-7 ESCENA="octa 0 -24"`, `3 raton 0 40;3.2 tecla W 1`, fotos a 3.75, 4.2 y 4.9, `mapa1.txt`, recorte `420x470+430+150` y en fila.
- trepan: mapa de 25x25 con `1-25,7`, `VISTO=0,-12 YO=0,-1.6 ESCENA="octa -2 -3;dode 0.2 -2.8;octa 2.2 -3.2"`, `--vision-enemigos 1`, foto a 4.4, recorte `760x428+260+110`.
- rampa: `YO=3,19 ESCENA="octa 0 -9.5"`, `3 raton 0 60;3.2 tecla W 1;3.8 foto`, `mapa6.txt`.
- miras: `QUIETOS=1 YO=0,-3.6 ESCENA="dode 0 -5.2"`, `--AllWeapons 1`, tecla 2 a 4; recorte `160x120+560+226`, al 200 %, montadas en fila.

Para enseñar un efecto del icosaedro frenado sin combate: en la copia, que `Mundo::frenado` devuelva siempre `Some((1.5, 2.0))`.
- zona (1280x720): `ESCENA="octa 0 -30"`, `$I;3 raton 0 60;3.4 foto a;3.5 tecla S 1;4.0 foto b;4.3 foto c;4.8 fin`, `I` a 2.4, 2.6 y 2.8; recorte `400x375+440+200`, a 318x300 y en fila. En ayudas, la foto a los 4.6: giran y antes salen de canto.

- grietas (el ortoedro con daño; `herramientas/ico-grietas.sh`): como andanada, con una línea añadida en la copia a `Enemigo::danado` que lea `DANO` (0, 0.25, 0.5, 0.97); recorte `240x560+640+165` de cada una. Dejar 0,75 s entre la última foto y `fin`: con menos, a veces no se guarda.
- `/tmp` es memoria RAM: las compilaciones de prueba llegaron a 20 GB y el enlazador caía con «Bus error». Borrar las que sobren y usar `CARGO_INCREMENTAL=0`.
