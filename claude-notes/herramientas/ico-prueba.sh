# Uso: P=<carpeta icosaedro> S=<carpeta temporal> bash este-fichero [argumentos]
: "${P:?}" "${S:?}"; export P S
cd $P; cargo fmt
mkdir -p $S/limpio; rm -rf $S/limpio/src $S/limpio/levels; cp -r src levels examples logo.png Cargo.toml Cargo.lock $S/limpio/; sed -E 's/^(godMode|AllWeapons|noReload) = 1/\1 = 0/' icosaedro.conf > $S/limpio/icosaedro.conf
cd $S/limpio; CARGO_TARGET_DIR=$S/tlimpio cargo test --lib "$@" 2>&1 | grep -A14 "^error\|^warning\|panicked at\|test result\|^MIDE" | grep -v "RUST_BACKTRACE"
