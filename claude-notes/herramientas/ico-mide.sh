# Uso: P=<carpeta icosaedro> S=<carpeta temporal> bash este-fichero [argumentos]
: "${P:?}" "${S:?}"; export P S
# mide.sh segundos variante… : compila cada copia m_<variante> con el aviso y cuenta los casos.
L=$S/progreso.txt; T=$1; shift
renice -n 19 $$ >/dev/null; taskset -pc 8-15 $$ >/dev/null; di() { echo "$(date +%H:%M:%S)  $*" >> $L; }
for v in "$@"; do cd $S/m_$v; touch src/*.rs; di "Compilando la medida de '$v'"
 B=$(CARGO_TARGET_DIR=$S/trel cargo test --release --lib --no-run 2>&1 | tee $S/c.txt | grep -o "/[^ ()]*deps/icosaedro-[0-9a-f]*" | tail -1); [ -n "$B" ] || { grep -A9 "^error" $S/c.txt; di "no compila"; exit 1; }; cp $B $S/bm_$v; done
for v in "$@"; do cd $S/m_$v; F=$((SECONDS+T)); n=0; : > $S/m_$v.txt
 while [ $SECONDS -lt $F ]; do n=$((n+1)); $S/bm_$v los_ortoedros_recorren --nocapture >> $S/m_$v.txt 2>&1; di "   midiendo '$v': vuelta $n, $(grep -c 'MIDE.* 0.5 ' $S/m_$v.txt) casos cerca del límite, $(grep -c 'MIDE.* 0.45' $S/m_$v.txt) pasados"; done
 echo "== $v: $n vueltas, $(grep -c 'result: ok' $S/m_$v.txt) bien"; grep -o "MIDE.*" $S/m_$v.txt | sort | uniq -c; done
