# ICO Adventures

Diriges un icosaedro de cristal verde que rueda sobre sus caras y dispara hacia el punto de
mira. El objetivo de cada nivel es eliminar a todos los enemigos del laberinto; se pierde al
quedarse sin vidas.

![Un combate: un octaedro y un hexaedro atacan al icosaedro](capturas/combate.jpg)

    cargo run

En la versión para repartir, se abre `ICO-Adventures.AppImage`.

## Controles

| Control | Qué hace |
|---|---|
| Ratón | Mueve la mira, que marca el frente; arriba y abajo llega casi a la vertical |
| Botón izquierdo | Dispara; apretado, dispara sin parar hasta soltarlo o quedarse sin energía |
| Rueda del ratón | Hacia abajo abre la cámara y se ve más; hacia arriba la cierra |
| ↑ o W | Rueda hacia la mira |
| ↓ o S | Rueda hacia atrás |
| ← → o A D | Rueda a los lados |
| Dos direcciones a la vez | Rueda en diagonal, a la misma velocidad |
| Avanzar de frente contra una pared | Trepa por ella; al dejar de avanzar, cae |
| Espacio | Salta |
| Tabulador | Pasa a la siguiente arma que se tenga |
| 1 a 4 | Elige un arma, si se tiene |
| Esc | Pausa y suelta el ratón; con sus botones se sigue, se empieza de nuevo, se guarda, se carga, se vuelve a la portada (MENU) o se cierra |

![El menú de pausa](capturas/pausa.jpg)

## Trepar

![El icosaedro sube por un muro: abajo, a media pared y ya encima](capturas/trepar.jpg)

El icosaedro sube rodando por los muros y por los bloques.

- Apunta a la pared y avanza contra ella, sin soltar la tecla. Sube a la mitad de lo que anda.
- En cuanto dejas de avanzar, cae. Caer no hace daño.
- De refilón no se sube: resbala a lo largo de la pared. Así no trepas sin querer al correr pegado a
  un muro.
- Trepando se puede disparar, pero no saltar.
- Por encima de los muros también se anda. Del borde del tablero no se sale.
- Si caes encima de un enemigo, te quedas apoyado en él hasta que uno de los dos se aparte.

Algunos ejemplos:

- **Atajar:** si el pasillo da mucho rodeo, sube el muro y déjate caer al otro lado.
- **Mirar desde arriba:** encima de un muro se ve el laberinto entero, pero también te ven a ti.
- **Escapar de un tetraedro o de un hexaedro:** no trepan. Al otro lado de un muro, tienen que rodearlo.
- **Escapar de un dodecaedro:** un muro ya no basta, porque sube detrás de ti. Dispárale mientras trepa,
  que va más despacio.

## La luz del suelo

![El icosaedro deja una estela verde al rodar](capturas/estela.jpg)

El icosaedro enciende con su color el suelo que tiene justo alrededor, con menos fuerza cuanto más
lejos. Al irse se va apagando en poco más de un segundo y deja una estela. Es solo un
adorno: los enemigos no la siguen, y no depende de la energía.

- Los enemigos también lo encienden, cada uno con su color, igual de lejos y más flojo. Su estela tarda en
  borrarse algo menos de dos segundos: por ella se sabe quién acaba de pasar. El jefe, que vuela, no.
- En el aire se alumbra menos, y la luz no pasa a través de los muros.
- El suelo es liso, sin cuadrícula. Con `cuadritos` se cambia lo precisa que es la forma de la luz:
  cuantos más por hueco, más se ajusta a los muros.

## Niveles

Hay once: diez con cada vez más enemigos, de 22 a 44, y el último, con el jefe final. Al superar uno
empieza una cuenta atrás de 5 segundos, en la que ya nada hace daño, y se pasa al siguiente con
todas las vidas y las caras. Las armas recogidas se conservan. Al perder, o con RESTART en la pausa,
se repite el nivel con las armas que se tenían al entrar en él. Después del último se gana la
partida, y PLAY AGAIN vuelve al primero, con las armas del principio.

Están en `levels/default`, y su ficha, con los enemigos y las características de cada uno, en
[levels/default/README.md](levels/default/README.md).

Hay otra serie, **theHunt**: seis niveles más duros, del estilo de los 6 a 11. Su ficha está en
[levels/theHunt/README.md](levels/theHunt/README.md).

### Elegir los niveles

![La portada, con START, LEVELS, LOAD y EXIT](capturas/portada.jpg)

En la portada, LEVELS enseña las series que hay: una por cada carpeta de `levels` que tenga mapas,
con el título de su fichero `.md` (la primera línea que empieza por `# `). Se pulsa una y luego
START. Para cambiar a mitad de partida, MENU en la pausa vuelve a la portada; lo que no se haya
guardado se pierde.

![La pantalla de LEVELS, con las dos series](capturas/series.jpg)

El juego recuerda la última que se eligió, en LEVELS o al cargar una partida, y la deja puesta al
abrirlo de nuevo. La primera vez, o si después se cambia `plantilla` en `icosaedro.conf`, está la que
diga `plantilla`. Lo que se pida con `--plantilla` al arrancar va siempre antes.

### Añadir niveles propios

1. Se hace una carpeta dentro de `levels`, por ejemplo `levels/mios`.
2. Se pone en ella un fichero `.txt` por nivel, escrito como explica «Mapas». Se juegan por orden de
   número: `mapa1.txt`, `mapa2.txt`… `mapa10.txt`. Los que no acaban en `.txt` no cuentan.
3. Se pone también un `README.md` cuya primera línea sea `# ` y el nombre de la serie: es el que sale
   en la portada. Sin él, sale el de la carpeta.
4. Si hace falta, un `serie.conf` con lo que esa serie cambie de la configuración.

Al abrir el juego, la serie ya sale en LEVELS. Si uno de sus mapas está mal, se avisa al elegirla, y
en la terminal se dice qué línea falla.

`plantilla` admite carpetas y mapas sueltos, separados por comas y en el orden en que se juegan:

    cargo run -- --plantilla levels/default,levels/mios
    cargo run -- --plantilla levels/default/mapa7.txt

### Configuración de cada serie

El fichero `serie.conf` de la carpeta de una serie manda sobre `icosaedro.conf`, pero solo en sus
niveles. Se escribe igual, y basta con poner lo que cambia:

    # Se empieza con el arma automática y 2000 disparos
    inicio-rapida = 2000

- Vale cualquier parámetro menos `plantilla`, `bloqueados`, `obstaculos`, `ancho`, `alto` y `volumen`,
  que solo van en `icosaedro.conf`, y `jefe`, que solo va en un mapa.
- `inicio-rapida`, `inicio-tridente` e `inicio-canon` son los disparos con los que se empieza. Se dan
  una vez, en el primer nivel, y tienen que durar toda la serie, con los que se recojan.
- theHunt lo usa para dar 2000 disparos de Rapid fire.

## Guardar la partida

Hay diez huecos. En la pausa, o al perder, SAVE los enseña: se pulsa uno y ahí queda. Si ya tenía
una partida, hay que pulsar otra vez para pisarla. LOAD, que también está en la portada, sigue la
que se elija.

- Se guarda el nivel y las armas con las que se entró en él. Al cargarla, el nivel empieza desde el
  principio, con todas las vidas: no se guarda por dónde iba.
- Durante la cuenta atrás se guarda ya el nivel siguiente, con las armas que se tengan.
- Las partidas están en `partidas.txt`, en la carpeta del juego. No se suben al repositorio.
- Se puede cargar una partida de cualquier serie, aunque no sea la elegida. Si se ha borrado su
  mapa, no.

## Ayudas y armas

Durante cada nivel van apareciendo dianas en sitios al azar, del color de lo que llevan dentro.
Se rompen de un disparo, y lo que daban queda flotando: se recoge al pasar por encima. También
vale rodar hasta la diana sin romperla. En el radar son rombos.

![De izquierda a derecha: salud, Rapid fire, triGun y una diana con el Cannon sin romper](capturas/ayudas.jpg)

De izquierda a derecha: salud, Rapid fire, triGun y una diana sin romper, la del Cannon.

- Salen cuatro por nivel (`ayudas`), una de cada clase y en orden al azar, y nunca hay más de dos
  a la vez (`ayudas-a-la-vez`), contando las que están sin recoger. Entre una y otra pasan unos
  15 segundos (`espera-ayudas`).
- La salud, rosa, devuelve 5 caras (`caras-salud`). Con las 20 no se recoge: se queda ahí para
  cuando haga falta.

| Tecla | Arma | Color | Disparos | Por segundo | Qué hace |
|---|---|---|---|---|---|
| 1 | Blaster | Verde | Sin límite | 3 | La de siempre, con la barra de energía |
| 2 | Rapid fire | Turquesa | 100 | 10 | Dispara muy rápido mientras se aprieta |
| 3 | triGun | Lima | 50 | 3 | Tres proyectiles juntos, en triángulo alrededor de la mira |
| 4 | Cannon | Blanco | 10 | 1 | Cada disparo vale por 10 normales |

- Los cuatro huecos de abajo enseñan las que se tienen y lo que les queda; el del borde grueso es
  el arma que se lleva. Recoger un arma no cambia a ella, y repetida suma sus disparos.
- Solo la primera gasta energía: con las demás, la barra se va llenando.
- Un disparo de triGun gasta uno de los 50, aunque salgan tres. Cada proyectil hace el mismo daño que
  uno normal. Van tan juntos que, bien apuntados, aciertan los tres, de cerca o de lejos.
- Cada arma tiene su punto de mira, de su color. El del Blaster es blanco. Todos se ponen rojos cuando
  no se puede disparar.

![Los puntos de mira de Blaster, Rapid fire, triGun y Cannon](capturas/miras.jpg)

- El cañón elimina de un disparo a cualquier enemigo que esté activado, menos al ortoedro, al que le
  quita 3 caras.
- Al acabarse un arma se vuelve a la primera. Al perder una vida no se pierden las armas.

## Energía y brillo

- La barra da para cinco disparos seguidos. La mira se pone roja si no queda para uno entero.
  Si se vacía con el botón apretado, hay que soltarlo y volver a apretar.
- La recarga es automática y un 20 % más lenta que los disparos: se dispara a 3 por segundo
  y se recuperan 2,4 por segundo. Empieza en cuanto pasa el tiempo entre disparos.
- El icosaedro brilla en proporción a la barra: con la mitad de energía, la mitad de
  luz. Vacío, solo le queda la del suelo.

## Caras y vidas

- Las caras son la vida. Cada impacto arranca la cara que lo recibe, que salta en pedazos y
  queda oscura. El icosaedro tiene 20.
- Sin caras todavía se aguanta: hace falta un impacto más para eliminarlo. Un impacto que quite
  varias caras nunca elimina si quedaba alguna.
- Hay tres vidas. Al perder una se vuelve entero al punto de partida, con los enemigos tal como
  estaban.
- El círculo a franjas amarillas de la salida es una zona segura: dentro, los enemigos no te ven, no
  entran ni te arrollan, y sus disparos se deshacen en el borde. Desde ella tampoco se puede
  disparar: la mira se pone roja.
- En cuanto se sale de ella deja de proteger, y se borra en un segundo: no se puede volver a entrar.
  Al perder una vida se reaparece en ella, otra vez entera, y los enemigos que hubiera se apartan.
- Quieto 5 segundos y sin recibir daño, se empieza a recuperar una cara cada 2 segundos, hasta
  tener las 20. Moverse, saltar o recibir un impacto pone la cuenta a cero; disparar, no. Los
  enemigos no se curan.
- Con los enemigos pasa lo mismo, pero cada disparo tuyo les quita dos caras (`dano`). Para
  eliminar a un tetraedro hacen falta 3 disparos; a un hexaedro, 4; a un octaedro, 5; a un
  dodecaedro, 7; y a un ortoedro, 43.

![La zona segura: dentro, la mira roja; al salir se va borrando](capturas/zona.jpg)

## Enemigos

![Los seis enemigos que salen en los niveles](capturas/enemigos.jpg)

De izquierda a derecha: tetraedro, hexaedro, octaedro, dodecaedro y dodecaedro estrellado. Detrás, el
ortoedro.

| Enemigo | Color | Caras | Velocidad | Daño | Qué hace |
|---|---|---|---|---|---|
| Tetraedro | Azul | 4 | −55 %; al huir, −25 % | 0 | Flota sobre una punta. Patrulla y persigue, y sus disparos no quitan caras: te frenan. Si le disparas, huye y se esconde |
| Hexaedro | Naranja | 6 | −52 % | 1 | Flota sobre un vértice. Patrulla sin parar una zona y no sale de ella; si te ve, se acerca y dispara |
| Octaedro | Amarillo | 8 | −52 % | 1 | Patrulla todo el mapa y persigue hasta perderte de vista |
| Dodecaedro | Rojo | 12 | −52 %; al embestir, −10 % | 2 | Patrulla todo el mapa. No dispara: en cuanto te ve intenta arrollarte |
| Dodecaedro estrellado | Morado | 12 puntas | −49 % | 3 | Sabe dónde estás y va a por ti |
| Gran dodecaedro estrellado | Morado | 20 puntas | −49 % | 3 | Lo mismo |
| Ortoedro | Gris azulado | 14 | −30 % | 1 por disparo, y lanza tres | Largo, y el más rápido cuando nadie huye ni embiste. Flota, se curva en las esquinas, se asoma a lo alto de los bloques y dispara de costado, sin apuntar |

Cuántos hay en cada nivel está en [su ficha](levels/default/README.md). Se cambian en el fichero de
cada mapa: los de `icosaedro.conf` solo valen para los mapas que no los digan.

- La velocidad es respecto a la tuya, y el daño, las caras que quita cada disparo o cada golpe.
- Los dodecaedros estrellados salen en los niveles 8 a 10 y en toda la serie theHunt, menos en su
  último nivel. El gran dodecaedro estrellado está desactivado: `grandes-estrellados` vale 0 en todos.
- Los ortoedros salen en los niveles 3 a 10 y en toda la serie theHunt, menos en su último nivel.

### Cuáles trepan

![Dos octaedros y un dodecaedro suben por un muro](capturas/trepan.jpg)

| Enemigo | Cómo se mueve | Muros y bloques |
|---|---|---|
| Octaedro, dodecaedro y estrellados | Ruedan | Trepan, a la mitad de su velocidad, y caen si no avanzan |
| Tetraedro y hexaedro | Flotan | No trepan: rodean los muros, y a los bloques suben por la rampa |
| Ortoedro | Flota | No trepa: se eleva junto al muro o al bloque en el que estés |

Los que trepan no siempre van por encima: comparan lo que tardarían en subir con el rodeo, y eligen lo
más rápido. Un muro largo lo cruzan; una esquina la doblan.

### Cómo ataca cada uno

**Tetraedro**

- Su primer disparo te deja a la mitad de velocidad durante 3,5 segundos. Si te da otro antes de que
  se te pase, no puedes moverte (`freno-tetraedros` y `tiempo-freno`).
- Parado sigues pudiendo apuntar, disparar y saltar en el sitio. Si estabas trepando, caes.
- Sin más disparos, a los 3,5 segundos vuelves a la mitad de velocidad, y a los otros 3,5, a la normal.
- Desde que te quedas parado hasta que se te pasa del todo, ningún tetraedro te dispara, y los disparos
  que ya vengan no te frenan. Después tienen que volver a cargar: te da tiempo a escapar.
- Los demás enemigos sí siguen atacando mientras estás parado.
- Mientras dura te rodea una descarga eléctrica, con rayos de tu mismo color, más gruesos si estás
  parado. Se te pasa si te eliminan.
- Si le disparas, o el disparo le pasa cerca, huye aunque te esté viendo (`lentitud-huida`) y se
  esconde detrás de lo que haya. No sale hasta que se le pasa la alerta, 20 segundos después del
  último disparo; si lo encuentras antes, busca otro escondite.
- Mientras huye no ataca, salvo que le sigas disparando: entonces te lanza un disparo de los que
  frenan y sigue huyendo.

![El tetraedro huye, con la señal amarilla, y el icosaedro echa rayos porque va frenado](capturas/huida.jpg)

**Hexaedro**

- Recorre sin descanso su zona, de 6 huecos a la redonda (`zona-hexaedros`). Solo se para un momento
  si otro le corta el paso.
- Si te ve, se acerca sin salir de ella, y sigue dando vueltas mientras te dispara.
- No se cubre si le das, aunque queda en alerta y te ve desde más lejos.

**Octaedro**

- Te sigue por todo el mapa y te dispara, trepando si hace falta. Si te pierde, va a buscarte adonde te
  vio.

**Dodecaedro**

- Al descubrirte da el saltito de la alarma y, a los 0,6 segundos, se lanza contra ti casi tan rápido
  como tú (`lentitud-embestida`). No espera turno: embisten todos los que te ven.
- Cada golpe quita 2 caras (`dano-dodecaedros`) y te desplaza la mitad de lo que mide el icosaedro
  (`empuje-dodecaedros`). No te mete en los muros, pero puede tirarte de un bloque.
- Después se queda parado y casi apagado 1,2 segundos, y vuelve a la carga: es el momento de alejarse
  o de dispararle.
- Si te pierde de vista, va a su paso normal adonde te vio. Un muro no lo para: trepa por él.

![El dodecaedro se lanza contra el icosaedro](capturas/embestida.jpg)

**Dodecaedros estrellados**

- Saben siempre dónde estás, aunque no te vean, y van a por ti por el camino más corto, también por encima de
  los muros. No se cubren.

**Ortoedro**

- Dispara como la batería de un barco de guerra: tres proyectiles a la vez, cada 1,2 segundos
  (`espera-ortoedros`). Cada uno quita una cara (`dano-ortoedros`).
- Sus cañones están fijos y no apuntan: los tres disparos salen en horizontal, a la par y derechos
  hacia fuera por uno de sus lados largos. Si está doblado, cada uno sale hacia donde mira su parte.
- Para darte tiene que ponerse a tu altura y de costado, contigo enfrente, y gira para
  seguirte. Apártate de la línea de sus cañones, quédate en el hueco entre dos o atácalo por una punta.
- Te busca por el suelo. Mide casi 4 huecos de largo, pero cabe por los pasillos de uno: se curva y el
  resto del cuerpo pasa por donde ha pasado la parte de delante.
- Solo se eleva cuando llega junto a un bloque, para mirar encima, y no necesita rampas. Si estás ahí,
  te ataca a tu altura; si no, baja enseguida y sigue buscando por el suelo. También sube a por ti si
  estás encima de un muro.
- Si te pierde, rastrea la zona durante medio minuto. Si no consigue ponerse de costado, se aparta y
  lo intenta de otra manera.
- No se cubre: si le disparas sin que te vea, va hacia donde salió el disparo.
- Es el más duro: hacen falta 3 disparos normales para quitarle cada cara (`dureza-ortoedros`), y no
  le afecta `dano`. Con sus 14 caras aguanta 42, y cae con uno más. Un disparo del cañón vale por 10.
  Pierde las caras que tiene más cerca de donde le das.

![El ortoedro lanza una andanada](capturas/andanada.jpg)

Aquí se ha elevado junto a un bloque para atacar al icosaedro, que está encima:

![El ortoedro, a la altura de un bloque, dispara al icosaedro que está encima](capturas/azotea.jpg)

Para hacerlo más fácil o más difícil, en `icosaedro.conf`:

    # Un ortoedro más lento, y que pierde una cara con cada disparo
    lentitud-ortoedros = 65
    dureza-ortoedros = 1

### Qué ven y cómo reaccionan

- Ven a 8 huecos si no hay un muro en medio (`vision-enemigos`), y los que disparan lo hacen una vez
  cada 3 segundos (`espera-enemigos`); el ortoedro, cada 1,2. Cuanto más brillan, menos les falta para el siguiente disparo.
- Llevan encima una señal que dice lo que saben de ti:

| Señal | Qué significa |
|---|---|
| Exclamación blanca | Te acaba de descubrir: da un saltito y suena una alarma corta, más grave cuanto mayor es |
| Exclamación roja | Te ve y te ataca: dispara o embiste |
| Dos interrogaciones azules, ¿? | Te ha perdido de vista. Durante 5 segundos va adonde te vio por última vez; el hexaedro sigue en su zona |
| Exclamación amarilla | Está en alerta 20 segundos porque le has disparado y no te ve: se pone a cubierto. El tetraedro la lleva también si te ve, mientras huye |
| Ninguna | No sabe nada de ti |

- Si te encuentra mientras te busca, vuelve a la roja sin saltar ni dar la alarma.
- Cuando le das, reacciona hacia donde salió el disparo. Si te ve, te devuelve el ataque enseguida,
  menos el tetraedro, que huye. Mientras está en alerta ve a 20 huecos, no a 8. Quien acaba de
  recibir un disparo tiene preferencia para responder, y otro le cede el turno.
- Un disparo que le pasa cerca, a menos de 1,3 huecos y sin un muro en medio, cuenta igual que si
  le diera.
- Si no te ve, el octaedro o el dodecaedro busca el sitio más cercano que lo tape y se queda ahí 20
  segundos desde el último disparo (`alerta-enemigos`). Si te asomas, te ataca; si te pierde, vuelve
  a cubrirse. Sin nada detrás de lo que ponerse, se aleja.
- Solo dos pueden dispararte a la vez (`atacantes`). Los demás se acercan, pero esperan su turno
  casi apagados, hasta que uno de los dos cae o te pierde de vista. Los tetraedros van aparte: además
  de esos dos, pueden dispararte otros dos tetraedros (`atacantes-tetraedros`). Los dodecaedros no
  cuentan, porque no disparan.
- A los 5 segundos de perderte de vista se olvidan de ti y vuelven a su ronda, menos los estrellados.

## El jefe final

En el nivel 11 no hay más enemigo que el gran icosaedro estrellado. Vuela por encima de muros y
bloques y te busca, dando vueltas cerca de donde estás.

![El jefe final alumbra al icosaedro y le dispara](capturas/jefe.jpg)

- Solo ve lo que alumbra su luz, a 20 huecos como mucho (`foco-jefe` y `vision-jefe`). Los muros
  hacen sombra: en lo oscuro no te ve, ni aunque pase por encima.
- Lleva las mismas señales que los demás, pero por debajo: encima se saldrían de la pantalla.
- Si te alumbra, suena la alarma, aparece «IT SEES YOU!» y te sigue con la mirada. Dispara a los
  0,9 segundos y luego cada 2 (`espera-jefe`), y cada disparo quita 5 caras (`dano-jefe`). Los
  muros también paran sus disparos.
- Al perderte de vista vigila ese sitio unos 5 segundos. Si le aciertas, se vuelve hacia donde
  estabas al darle: conviene disparar y cambiar de sitio.
- Aguanta 100 disparos normales (`vida-jefe`), o 10 del cañón. Cada proyectil de triGun cuenta
  por uno. Va perdiendo sus 32 puntas, y su vida se ve arriba a la izquierda. No se cura.
- En la zona segura no te ve, pero desde ella tampoco se puede disparar.
- En el radar es el punto grande, con el haz de su mirada.

Sale en los mapas que llevan `jefe = 1`, y solo se puede poner ahí: en `icosaedro.conf` o en la
línea de comandos el juego avisa y no arranca, porque saldría en todos los niveles.

## Radar

Arriba a la derecha se ven los enemigos alrededor del icosaedro, cada uno de su color. Lo que
queda arriba en el radar es lo que hay delante, hacia la mira. Alcanza 20 huecos (`radar`): los
que están más lejos salen más pequeños en el borde, en la dirección en la que están. No enseña
los muros ni la altura. El ortoedro se ve con su forma.

## Muros, obstáculos y bloques

Los muros rosados paran los disparos, pero se puede trepar por ellos y por los bloques, como explica
«Trepar». Los enemigos que ruedan también lo hacen.

Los obstáculos bajos se saltan, o se sube uno a ellos rodando. Están desactivados: siguen en los
mapas, pero solo aparecen con `con-obstaculos = 1`.

Los bloques son del mismo color, pero más altos: cuatro veces lo que mide el icosaedro
(`altura-bloques`). Se sube a ellos por su rampa, que es lo más rápido, o
trepando, y se puede uno dejar caer desde arriba sin hacerse daño. Los enemigos también suben, bajan y se dejan caer, salvo que vigilen
una zona que no llegue. Los ortoedros no usan las rampas: se elevan junto al bloque.

En los mapas del juego, cada bloque tiene una rampa de 3 huecos de ancho.

![La rampa de un bloque](capturas/rampa.jpg)

![La ciudad del nivel 6, vista desde lo alto de un bloque](capturas/bloques.jpg)

## Mapas

Un mapa es un fichero de texto que se añade a la lista de `plantilla` en `icosaedro.conf`:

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
| `o5,2.3` | Con una `o` delante, un obstáculo que se puede saltar, si están activados |
| `b8-13,8-13` | Con una `b`, un bloque alto |
| `>2-7,10-11` | Una rampa que sube hacia la derecha. También `<`, `^` (hacia arriba en el mapa) y `v` |

Por ejemplo, un bloque de 6 x 6 huecos con una rampa de 3 de ancho por la izquierda, y un muro detrás:

```text
b8-13,8-13 >3-7,9-11
15,6-15
```

Una rampa tiene que acabar pegada a su bloque y, con la altura normal, medir al menos 5 huecos.
Si a algún sitio no se puede llegar sin trepar, el juego avisa al empezar.

El icosaedro sale del hueco central, que tiene que quedar libre: en uno de 60 x 60, el
31,31. Ocupa tres cuadros, así que no cabe por pasos más estrechos. Los mapas de `cuadrado`
sirven si solo llevan coordenadas: hay que quitarles los parámetros que este juego no tiene.

## Sonido

Suenan los disparos, los impactos, las explosiones y la alarma de los enemigos al descubrirte.
Al rodar se oye un pasito cuando el icosaedro cambia de cara de apoyo, y otro al caer de un salto.

Los enemigos también se oyen moverse a menos de 9 huecos, por el lado en el que están y siempre más
flojo que tus pasitos. Cada tipo suena distinto, y con varios cerca solo se oyen los tres más próximos
de los que ruedan y dos de cada tipo de los que flotan:

| Enemigo | Cómo suena |
|---|---|
| Tetraedro | Un zumbido suave: flota |
| Hexaedro | Un zumbido eléctrico más grave, como el de un transformador: también flota |
| Ortoedro | Un ronroneo muy grave, como las máquinas de un barco: también flota |
| Octaedro | Un toque seco y agudo, como de uña en un cristal |
| Dodecaedro | Un golpe grave, de piedra |
| Dodecaedros estrellados | Dos puntas de metal seguidas |

El golpe de un dodecaedro al arrollarte suena como un choque grave. El disparo de un tetraedro, al
acertarte, como algo que se queda sin fuerza.

El jefe final zumba sin parar, grave y más fuerte, como un motor grande: por el oído se sabe por dónde
va y si se acerca.

También suenan las ayudas al recogerlas (las armas, tres notas que suben; la salud, dos más suaves),
cada segundo de la cuenta atrás, el nivel superado y la victoria. Los dodecaedros estrellados se
rompen con un estruendo de cristales.

Cada arma tiene su disparo, de más agudo y corto a más grave y largo: Rapid fire, Blaster, triGun y
Cannon. Los de los enemigos son más ásperos, y más graves cuanto mayor es el que dispara. Se oye más
fuerte lo que está cerca, y por el lado por el que está.

El volumen se cambia con `volumen` en `icosaedro.conf`, de 0 (mudo) a 100. Si el equipo no tiene
salida de audio, el juego avisa en la terminal y se juega en silencio.

## Trucos

Se activan en `icosaedro.conf` con un 1, y vienen todos a 0. Los que estén activos se ven arriba
a la izquierda.

| Truco | Qué hace |
|---|---|
| `godMode` | Nada te quita caras ni vidas, tampoco el jefe. Los tetraedros sí te frenan y los dodecaedros te apartan |
| `AllWeapons` | Empiezas la partida con las cuatro armas y su munición, que se gasta como siempre |
| `noReload` | No se gastan ni la munición ni la barra de energía. No da armas: hay que tenerlas |

También valen al arrancar: `cargo run -- --godMode 1 --AllWeapons 1 --noReload 1`.

## Configuración

Además de las ayudas, hay unas dianas de práctica, desactivadas: con `dianas = 8` aparecen ocho.
No hay que romperlas para ganar, salvo que se juegue sin enemigos.

Todos los parámetros están explicados en `icosaedro.conf`, y valen también dentro de un
mapa, salvo `plantilla`, `bloqueados` y `obstaculos`, y en la línea de comandos. Al revés, `jefe`
solo vale dentro de un mapa:

    cargo run -- --plantilla ninguna --bloqueados 60 --dianas 12

Los que más se suelen cambiar:

| Parámetro | Qué cambia | De serie |
|---|---|---|
| `sensibilidad` | Lo rápido que va la mira con el ratón | 1 |
| `apertura` | Lo abierta que empieza la cámara, en grados. Luego se cambia con la rueda | 75 |
| `volumen` | El volumen, de 0 a 100 | 70 |
| `ancho` y `alto` | El tamaño de la ventana | 1280 y 720 |
| `vidas` | Las vidas de cada nivel | 3 |
| `velocidad` | Los huecos por segundo que rueda el icosaedro. Los enemigos van en proporción; el jefe, no | 4 |
| `espera-curacion` y `ritmo-curacion` | Los segundos quieto para empezar a curarse, y los que tarda cada cara | 5 y 2 |
| `zona-segura` | El ancho de la zona segura, en veces lo que mide el icosaedro. Con 0 no hay | 1.95 |
| `borrado-zona` | Los segundos que tarda en borrarse la zona segura al salir de ella | 1 |
| `color` | El color del icosaedro. Lo siguen su luz del suelo y los rayos de cuando va frenado | verde |

Los colores se escriben por su nombre, como `verde` o `morado`, o con un código `RRGGBB`.

De menos a más prioridad: `icosaedro.conf`, el `serie.conf` de los niveles, el mapa y la línea de
comandos. Los niveles por defecto dicen cuántos enemigos tienen: para cambiarlos hay que hacerlo en su mapa.

## Pasar a una versión nueva

Se descomprime la versión nueva en otra carpeta y se copian a ella:

- `partidas.txt`, para conservar las partidas guardadas.
- Las carpetas de niveles propios, dentro de `levels`.

Es mejor no copiar el `icosaedro.conf` antiguo: el juego arranca, pero mandan sus valores y se pierden
los ajustes nuevos. Con uno anterior a la 1.6.0, por ejemplo, los hexaedros patrullan una zona más
pequeña. Lo mejor es repetir en el nuevo lo que se hubiera cambiado. `color-lineas`, el color de la
cuadrícula que tenía el suelo hasta la 1.7.2, ya no hace nada y se puede borrar. Lo mismo pasa con
`color-zona-trazos`, el rojo del borde que tenía la zona segura hasta la 1.8.6.

## Versión para repartir

    ./empaquetar.sh

Deja en `dist/` la carpeta `ICO-Adventures` y la misma carpeta comprimida, que es lo que se reparte:

    ICO-Adventures.AppImage   el juego
    icosaedro.conf            la configuración, con los trucos apagados
    levels/                   las series de niveles
    MANUAL.md
    capturas/                 las imágenes del manual
    LICENSE                   la licencia del juego: solo para uso personal
    LICENCIAS-DE-TERCEROS.txt las de las bibliotecas y tipos de letra que lleva dentro

- El juego busca `icosaedro.conf` y `levels` junto al `.AppImage`, se abra desde donde se abra, y deja
  ahí `partidas.txt`. Hay que mover la carpeta entera: sin `levels` al lado, sale un laberinto al azar.
- Las rutas de `--plantilla` cuentan también desde esa carpeta.
- Vale para Linux de 64 bits con la glibc del equipo donde se compila o más nueva. Hecho en Ubuntu
  26.04, pide la 2.43.
- La primera vez descarga las herramientas oficiales de AppImage en `target/`.
- Al repetirlo se actualizan los ficheros de `dist/ICO-Adventures`, sin tocar `partidas.txt` ni los
  niveles que se hayan añadido. El número de versión sale de `Cargo.toml`, y se ve en la portada, abajo
  a la derecha.

## Licencia

Todos los derechos reservados. Se puede descargar y jugar gratis, para uso personal. No se puede
redistribuir, vender, modificar ni reutilizar sin permiso por escrito: [LICENSE](LICENSE).
