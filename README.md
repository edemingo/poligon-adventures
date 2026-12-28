# ICO Adventures

![ICO Adventures](logo.png)

Juego en 3D para Linux, hecho en Rust con IA: un icosaedro de cristal que rueda sobre sus
caras, trepa por las paredes y dispara hacia el punto de mira.

![Un combate: un octaedro y un hexaedro atacan al icosaedro](capturas/combate.jpg)

Para jugar sin compilarlo, descarga el `.tar.gz` de la
[última versión](https://github.com/edemingo/poligon-adventures/releases/latest), descomprímelo y abre
`ICO-Adventures.AppImage`. Necesita Ubuntu 26.04 o un Linux de 64 bits igual de reciente (glibc 2.43).

Desde el código:

    cargo run

Para preparar un `.AppImage` que se pueda repartir: `./empaquetar.sh`.

Controles, mapas y configuración: [MANUAL.md](MANUAL.md). Los niveles:
[levels/default](levels/default/README.md) y [levels/theHunt](levels/theHunt/README.md).

## Licencia

Todos los derechos reservados. Se puede descargar y jugar gratis, para uso personal. No se puede
redistribuir, vender, modificar ni reutilizar sin permiso por escrito: [LICENSE](LICENSE).

Las versiones hasta la 1.6.0 se publicaron con la licencia MIT y la conservan.
