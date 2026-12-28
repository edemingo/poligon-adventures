# Uso: P=<carpeta icosaedro> S=<carpeta temporal> bash este-fichero [argumentos]
: "${P:?}" "${S:?}"; export P S
# Como ligero2.sh, pero va escribiendo el progreso en progreso.txt, que se ve con progreso.sh.
# Pruebas, y después clippy y las repeticiones (15, o las que se digan) a la vez, en 8 núcleos.
V=${1:-15}; L=$S/progreso.txt

renice -n 19 $$ >/dev/null; taskset -pc 8-15 $$ >/dev/null
di() { echo "$(date +%H:%M:%S)  $*" >> $L; }
barra() { local n=$(($1 * 20 / $2)); printf '%*s' $n '' | tr ' ' '#'; printf '%*s' $((20 - n)) '' | tr ' ' '.'; }
echo >> $L; di "=== COMPROBACIÓN NUEVA ==="; T0=$SECONDS; mal=0
cd $P; cargo fmt; rm -rf $S/limpio/src $S/limpio/levels; cp -r src levels Cargo.toml Cargo.lock $S/limpio/
sed -E 's/^(godMode|AllWeapons|noReload) = 1/\1 = 0/' icosaedro.conf > $S/limpio/icosaedro.conf
cd $S/limpio; export CARGO_TARGET_DIR=$S/tlimpio
di "1 de 3: compilando las pruebas"
if ! cargo test --lib --no-run > $S/compila.txt 2>&1; then di "NO COMPILA"; grep -A12 "^error" $S/compila.txt | tee -a $L; exit 1; fi
B=$(ls -t $S/tlimpio/debug/deps/icosaedro-* | grep -v '\.d$' | head -1)
total=$($B --list 2>/dev/null | grep -c ': test$'); n=0
di "1 de 3: $total pruebas"
$B 2>&1 | tee $S/pruebas.txt | while read -r l; do
  case "$l" in "test "*" ... "*) n=$((n+1))
    case "$l" in *FAILED*) di "   FALLA: $l";; esac
    if [ $((n % 20)) = 0 ] || [ $n = $total ]; then di "   [$(barra $n $total)] $n de $total"; fi;; esac
done
r=$(grep "test result" $S/pruebas.txt); di "   $r"; echo "$r"
case "$r" in *" 0 failed"*) ;; *) mal=1; grep -A6 "panicked at" $S/pruebas.txt | tee -a $L;; esac
di "2 de 3: clippy (a la vez que las repeticiones)"
( cd $P; if CARGO_TARGET_DIR=$S/tclip cargo clippy --all-targets -- -D warnings > $S/clippy.txt 2>&1; then di "2 de 3: clippy, sin avisos"; echo "clippy: bien"; else di "2 de 3: clippy, CON AVISOS"; grep -A8 "^error" $S/clippy.txt | tee -a $L; fi ) &
bien=0
for i in $(seq $V); do
  t=$SECONDS; timeout 200 $B ortoedro nadie_se_mete zona_segura en_la_zona al_descubrir trepa se_llega > $S/vuelta.txt 2>&1; c=$?
  if [ $c = 0 ]; then bien=$((bien+1)); e="bien"; else mal=1; e="FALLA (código $c)"; grep -A4 "panicked at" $S/vuelta.txt | tee -a $L; fi
  di "3 de 3: [$(barra $i $V)] repetición $i de $V: $e, $((SECONDS-t)) s"
done
wait; grep -q "^error" $S/clippy.txt && mal=1
di "=== TERMINADO en $((SECONDS-T0)) s: $bien de $V repeticiones bien, $([ $mal = 0 ] && echo TODO BIEN || echo HAY FALLOS) ==="
echo "repeticiones: $bien de $V"
