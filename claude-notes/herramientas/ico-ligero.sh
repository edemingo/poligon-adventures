# Uso: P=<carpeta icosaedro> S=<carpeta temporal> bash este-fichero [argumentos]
: "${P:?}" "${S:?}"; export P S
# Todo seguido, en 8 núcleos y con la prioridad más baja.
renice -n 19 $$ >/dev/null; taskset -pc 8-15 $$ >/dev/null
cd $P
cargo fmt; bash $S/ico-prueba.sh | cut -c1-300
CARGO_TARGET_DIR=$S/tclip cargo clippy --all-targets -- -D warnings 2>&1 | grep -A12 "^error\|^warning"
B=$(ls -t $S/tlimpio/debug/deps/icosaedro-* | grep -v '\.d$' | head -1); cd $S/limpio
for i in $(seq 15); do timeout 200 $B ortoedro nadie_se_mete en_la_zona al_descubrir trepa se_llega 2>&1 | grep -A3 "panicked at src\|test result" | grep -v "RUST\|scoped\|^--"; done | cut -c1-300 | sed 's/([0-9]*)//;s/finished.*//' | sort | uniq -c | sort -rn | head
