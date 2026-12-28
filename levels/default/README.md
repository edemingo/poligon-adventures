# Default levels

Los once niveles que trae ICO Adventures. Se juegan por orden de número: diez con cada vez más
enemigos y más duros, y el último, con el jefe final.

## Objetivos

| Niveles | Objetivo | Se pierde |
|---|---|---|
| 1 a 10 | Eliminar a todos los enemigos del laberinto | Al quedarse sin las 3 vidas |
| 11 | Destruir al gran icosaedro estrellado, el jefe final | Al quedarse sin las 3 vidas |

- Al superar un nivel hay 5 segundos de cuenta atrás y se pasa al siguiente, con todas las vidas y
  las caras, y con las armas recogidas. Al perder, se repite.
- En todos se sale del centro, dentro de una zona segura: en ella no te ven, pero tampoco puedes
  disparar. Al salir de ella desaparece, y vuelve si pierdes una vida.
- En todos salen cuatro ayudas: salud, Rapid fire, triGun y Cannon.

## Características

El tamaño va en huecos. Cada bloque alto tiene una rampa para subir a él, de 3 huecos de ancho.

| Nivel | Nombre | Tamaño | Bloques | Cómo es |
|---|---|---|---|---|
| 1 | [Nueve zonas](mapa1.txt) | 60 x 60 | 8 | Nueve zonas iguales de 20 x 20 alrededor del centro, con un bloque en cada una menos en la tuya. Espacios amplios para aprender |
| 2 | [Pasillos](mapa2.txt) | 51 x 51 | 4 | El más pequeño: laberinto de pasillos estrechos, con los bloques hacia los bordes |
| 3 | [Ciudad](mapa3.txt) | 59 x 59 | 10 | Manzanas separadas por calles: pilares, patios y bloques. Se ve de lejos entre ellas |
| 4 | [Avenidas](mapa4.txt) | 53 x 53 | 3 | Avenidas anchas y muros largos, con pocos sitios donde cubrirse |
| 5 | [Pasillos con plazas](mapa5.txt) | 59 x 59 | 4 | Pasillos estrechos que dan a dos plazas grandes, cada una con un bloque en medio |
| 6 | [Ciudad alta](mapa6.txt) | 59 x 59 | 15 | Como la ciudad del 3, pero con bloques en más de la mitad de las manzanas: se lucha en altura |
| 7 | [Grandes avenidas](mapa7.txt) | 65 x 65 | 5 | Avenidas anchas en un mapa mayor, con dos plazas en esquinas opuestas |
| 8 | [Laberinto profundo](mapa8.txt) | 67 x 67 | 5 | Laberinto cerrado de pasillos estrechos, con muchas esquinas. Llega el primer dodecaedro estrellado |
| 9 | [Metrópolis](mapa9.txt) | 83 x 83 | 22 | La ciudad más grande: 49 manzanas y 22 bloques. Lo más difícil es encontrarlos a todos |
| 10 | [Fortalezas](mapa10.txt) | 77 x 77 | 6 | Avenidas con cuatro plazas fortificadas, cada una con su bloque y sus pilares. El que más enemigos tiene |
| 11 | [El gran laberinto, con el jefe final](mapa11.txt) | 83 x 83 | 7 | Un laberinto enorme con tres plazas. El jefe vuela por encima de los muros: los pasillos y los bloques son para esconderse de su foco |

## Enemigos

| Nivel | Tetraedros | Hexaedros | Octaedros | Dodecaedros | Dodecaedros estrellados | Ortoedros | Total |
|---|---|---|---|---|---|---|---|
| 1 | 7 | 7 | 5 | 3 | 0 | 0 | 22 |
| 2 | 7 | 7 | 6 | 3 | 0 | 0 | 23 |
| 3 | 7 | 8 | 6 | 4 | 0 | 1 | 26 |
| 4 | 8 | 8 | 6 | 4 | 0 | 1 | 27 |
| 5 | 8 | 9 | 7 | 4 | 0 | 1 | 29 |
| 6 | 9 | 8 | 7 | 6 | 0 | 2 | 32 |
| 7 | 9 | 7 | 8 | 7 | 0 | 2 | 33 |
| 8 | 9 | 7 | 9 | 8 | 1 | 2 | 36 |
| 9 | 10 | 6 | 9 | 10 | 2 | 3 | 40 |
| 10 | 10 | 6 | 10 | 12 | 3 | 3 | 44 |
| 11 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |

En el 11 solo está el jefe: aguanta 100 disparos normales, o 10 del cañón, y cada uno de los suyos
quita 5 caras.

| Enemigo | Color | Disparos para eliminarlo | Caras que quita | Qué hace |
|---|---|---|---|---|
| Tetraedro | Azul | 3 | 0 | Flota sobre una punta, patrulla y persigue. Sus disparos no quitan caras: te frenan a la mitad, y el segundo te deja parado. Si le disparas, huye y se esconde |
| Hexaedro | Naranja | 4 | 1 | Flota sobre un vértice, patrulla sin parar una zona y dispara a quien ve |
| Octaedro | Amarillo | 5 | 1 | Patrulla todo el mapa y persigue |
| Dodecaedro | Rojo | 7 | 2 | Patrulla todo el mapa. No dispara: si te ve se lanza contra ti, y cada golpe te aparta |
| Dodecaedro estrellado | Morado | 7 | 3 | Sabe siempre dónde estás y va a por ti |
| Ortoedro | Gris azulado | 43 | 1 cada uno, y lanza tres | Largo y rápido. Flota, se curva en las esquinas, se asoma a lo alto de los bloques y dispara de costado tres proyectiles a la vez, sin apuntar, cada 1,2 segundos |

Cómo reaccionan, y todo lo demás: [MANUAL.md](../../MANUAL.md).

## Cambiarlos

El tamaño y los enemigos están al principio del fichero de cada nivel, y se pueden cambiar ahí. Si
se cambian los enemigos, hay que cambiar también la tabla de arriba: una prueba comprueba que
coinciden. Para añadir niveles propios es mejor hacer otra carpeta dentro de `levels`: el manual
explica cómo.
