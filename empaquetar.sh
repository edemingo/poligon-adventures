#!/bin/bash
# Prepara la versión para repartir, en dist/: la carpeta ICO-Adventures, con el .AppImage y los
# niveles y la configuración a su lado, y la misma carpeta comprimida.
#
# Vale para Linux de 64 bits con una glibc igual o más nueva que la del equipo donde se compila.
set -euo pipefail
cd "$(dirname "$(readlink -f "$0")")"

HERRAMIENTAS=target/herramientas
MONTAJE=target/empaquetar
JUEGO=$MONTAJE/ICO-Adventures
VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)

# Descarga una herramienta oficial de AppImage, solo la primera vez, y comprueba que es la esperada.
traer() { # nombre, dirección, sha256
    local destino=$HERRAMIENTAS/$1
    if ! echo "$3  $destino" | sha256sum --check --status 2>/dev/null; then
        echo "Descargando $1..."
        curl -fsSL --retry 3 -o "$destino.tmp" "https://github.com/AppImage/$2"
        echo "$3  $destino.tmp" | sha256sum --check --quiet
        mv "$destino.tmp" "$destino"
    fi
    chmod +x "$destino"
}
mkdir -p $HERRAMIENTAS
traer appimagetool appimagetool/releases/download/1.9.1/appimagetool-x86_64.AppImage \
    ed4ce84f0d9caff66f50bcca6ff6f35aae54ce8135408b3fa33abfc3cb384eb0
traer runtime type2-runtime/releases/download/20251108/runtime-x86_64 \
    2fca8b443c92510f1483a883f60061ad09b46b978b2631c807cd873a47ec260d

# Sin las carpetas de este equipo en los mensajes de error del ejecutable.
export CARGO_ENCODED_RUSTFLAGS="--remap-path-prefix=$HOME=~"$'\x1f'"--remap-path-prefix=$PWD=."
cargo build --release --locked --target-dir target

# Lo que va dentro del .AppImage.
rm -rf $MONTAJE
mkdir -p $MONTAJE/AppDir/usr/bin $JUEGO
cp target/release/icosaedro $MONTAJE/AppDir/usr/bin/
cp empaquetar/icosaedro.desktop empaquetar/icosaedro.png $MONTAJE/AppDir/
ln -s icosaedro.png $MONTAJE/AppDir/.DirIcon
ln -s usr/bin/icosaedro $MONTAJE/AppDir/AppRun
ARCH=x86_64 $HERRAMIENTAS/appimagetool --appimage-extract-and-run --no-appstream \
    --runtime-file $HERRAMIENTAS/runtime $MONTAJE/AppDir $JUEGO/ICO-Adventures.AppImage

# Y lo que va a su lado. Los trucos, siempre apagados.
cp -r levels MANUAL.md capturas LICENSE $JUEGO/
python3 empaquetar/licencias.py > $JUEGO/LICENCIAS-DE-TERCEROS.txt
sed -E 's/^(godMode|AllWeapons|noReload) *=.*/\1 = 0/' icosaedro.conf > $JUEGO/icosaedro.conf

# En dist/ no se borra nada: ahí pueden estar las partidas de quien lo pruebe.
mkdir -p dist
cp -r --remove-destination $JUEGO dist/
tar czf "dist/ICO-Adventures-$VERSION-x86_64.tar.gz" -C $MONTAJE ICO-Adventures
echo
echo "Hecho:"
du -h dist/ICO-Adventures/ICO-Adventures.AppImage dist/*.tar.gz
