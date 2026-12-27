# ICO Adventures

Diriges un icosaedro de cristal verde que rueda sobre sus caras y dispara hacia el punto de
mira. La partida se gana rompiendo todas las dianas. Todavía no hay forma de perder.

    cargo run

## Controles

| Control | Qué hace |
|---|---|
| Ratón | Mueve la mira, que marca el frente; arriba y abajo llega casi a la vertical |
| Botón izquierdo | Dispara; apretado, sigue disparando |
| ↑ o W | Rueda hacia la mira |
| ↓ o S | Rueda hacia atrás |
| ← → o A D | Rueda a los lados |
| Dos direcciones a la vez | Rueda en diagonal, a la misma velocidad |
| Espacio | Salta |
| Esc | Pausa y suelta el ratón; un clic sigue la partida |
| 1 y 2 (en pausa o al ganar) | Empezar de nuevo y cerrar |

## Energía y brillo

- La barra da para tres disparos seguidos. La mira se pone roja si no queda para uno entero.
- La recarga es automática y un 20 % más lenta que los disparos: se dispara a 3 por segundo
  y se recuperan 2,4 por segundo. Empieza en cuanto pasa el tiempo entre disparos.
- El icosaedro brilla en proporción a la barra: con dos tercios de energía, dos tercios de
  luz. Vacío, no ilumina nada.

## Muros y obstáculos

Los muros grises paran al icosaedro y a los disparos. Los obstáculos bajos se saltan, o se
puede uno subir a ellos.

## Mapas

Un mapa es un fichero de texto que se elige con `plantilla` en `icosaedro.conf`:

```text
# Un comentario
dianas = 5
3-8,2 5,3-6
o9,4
```

Las coordenadas son `columna,fila`, empezando en 1,1 arriba a la izquierda, separadas por
espacios o en líneas distintas:

| Se escribe | Qué pone |
|---|---|
| `5,2` | Un muro en el hueco entero |
| `3-8,2` o `5,1-4` | Un tramo de muro |
| `5.3,2` | Muro solo en el tercer cuadro, a lo ancho, del hueco 5 |
| `5.2-6.1,2.4` | Muro del segundo cuadro del hueco 5 al primero del 6 |
| `o5,2.3` | Con una `o` delante, un obstáculo que se puede saltar |

El icosaedro sale del hueco central, que tiene que quedar libre: en uno de 20 x 20, el
11,11. Ocupa tres cuadros, así que no cabe por pasos más estrechos. Los mapas de `cuadrado`
sirven si solo llevan coordenadas: hay que quitarles los parámetros que este juego no tiene.

## Configuración

Todos los parámetros están explicados en `icosaedro.conf`, y valen también dentro de un
mapa, salvo `plantilla`, `bloqueados` y `obstaculos`, y en la línea de comandos:

    cargo run -- --plantilla ninguna --bloqueados 60 --dianas 12

De menos a más prioridad: el fichero, el mapa y la línea de comandos.
