# theHunt

Seis niveles nuevos del estilo de los 6 a 11 [por defecto](../default/README.md), pero más duros. Los
dodecaedros estrellados, que saben siempre dónde estás, salen desde el primero: aquí la presa eres
tú.

Se elige en la portada, con LEVELS, o al arrancar:

    cargo run -- --plantilla levels/theHunt

Para compensar, se empieza con el Rapid fire (tecla 2) y 2000 disparos, que tienen que durar los seis
niveles. Se cambian en [serie.conf](serie.conf), la configuración propia de esta serie.

## Objetivos

| Niveles | Objetivo | Se pierde |
|---|---|---|
| 1 a 5 | Eliminar a todos los enemigos del laberinto | Al quedarse sin las 3 vidas |
| 6 | Destruir al gran icosaedro estrellado, el jefe final | Al quedarse sin las 3 vidas |

## Características

El tamaño va en huecos. Cada bloque alto tiene una rampa para subir a él, de 3 huecos de ancho.

| Nivel | Nombre | Tamaño | Bloques | Inspirado en el | Cómo es |
|---|---|---|---|---|---|
| 1 | [Azoteas](mapa1.txt) | 59 x 59 | 17 | 6 | Ciudad con bloque en dos de cada tres manzanas: se caza de azotea en azotea, y desde el principio hay un dodecaedro estrellado buscándote |
| 2 | [La batida](mapa2.txt) | 65 x 65 | 5 | 7 | Avenidas anchas con tres plazas. Hay pocas esquinas, y te ven venir de lejos |
| 3 | [La madriguera](mapa3.txt) | 75 x 75 | 5 | 8 | Laberinto cerrado de pasillos estrechos, mayor que el original, con dos plazas grandes. Tres estrellados vienen a por ti entre las esquinas |
| 4 | [Coto de caza](mapa4.txt) | 83 x 83 | 24 | 9 | Ciudad enorme, de 49 manzanas, la mitad con bloque: hay que buscarlos a todos mientras cuatro te buscan a ti |
| 5 | [Las atalayas](mapa5.txt) | 77 x 77 | 6 | 10 | Avenidas con cinco plazas fortificadas, cada una con su bloque y sus pilares. La que más enemigos tiene |
| 6 | [La presa, con el jefe final](mapa6.txt) | 83 x 83 | 6 | 11 | Un laberinto enorme con cuatro plazas y el jefe final. Vuela por encima de los muros, y con él solo están las Torres |

## Enemigos

| Nivel | Tetraedros | Hexaedros | Octaedros | Dodecaedros | Dodecaedros estrellados | Torres | Total |
|---|---|---|---|---|---|---|---|
| 1 | 8 | 6 | 7 | 6 | 1 | 4 | 32 |
| 2 | 8 | 6 | 7 | 7 | 2 | 4 | 34 |
| 3 | 8 | 5 | 8 | 8 | 3 | 4 | 36 |
| 4 | 9 | 5 | 8 | 9 | 4 | 4 | 39 |
| 5 | 9 | 4 | 9 | 11 | 5 | 4 | 42 |
| 6 | 0 | 0 | 0 | 0 | 0 | 4 | 4 |

Qué hace cada uno está en la [ficha de los niveles por defecto](../default/README.md#enemigos). Una
prueba comprueba que esta tabla coincide con los mapas: si se cambian los enemigos en ellos, hay que
cambiarla también.
