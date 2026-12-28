# Uso: P=<carpeta icosaedro> S=<carpeta temporal> bash este-fichero [argumentos]
: "${P:?}" "${S:?}"; export P S
# varias.sh veces variante prueba
seq $1 | xargs -P 8 -I{} sh -c "RUST_BACKTRACE=0 timeout 60 $S/bv_$2 $3 2>&1 | grep -A1 'panicked at src\|test result'" > $f
echo "$2 $3: $(grep -c 'result: ok' $f) bien, $(grep -c FAILED $f) mal"; grep -A1 "panicked at" $f | sed "s/([0-9]*)//;s/thread.*src/src/" | grep -v "^--" | sort | uniq -c | sort -rn | head -${4:-6}
