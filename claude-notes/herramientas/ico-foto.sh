# Uso: P=<carpeta icosaedro> S=<carpeta temporal> bash este-fichero [argumentos]
: "${P:?}" "${S:?}"; export P S
cd $S/fotos; o=out/$1; mkdir -p $o; g=$2; shift 2
CAPTURAS=$o GUION="$g" timeout 25 $S/tfotos/debug/examples/captura --volumen 0 "$@"
