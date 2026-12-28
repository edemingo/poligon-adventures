# Uso: P=<carpeta icosaedro> S=<carpeta temporal> bash este-fichero [argumentos]
: "${P:?}" "${S:?}"; export P S
L=$S/progreso.txt; touch $L
echo "Progreso de las comprobaciones de ICO Adventures (cerrar esta ventana no las para)"
exec tail -n 30 -F $L
