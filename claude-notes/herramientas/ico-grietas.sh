# Hace falta $S (temporal), $P (proyecto) y $N (memoria); saca el ortoedro con seis niveles de daño.
rm -rf src examples levels; cp -r $P/src $P/examples $P/levels $P/Cargo.* .; patch -p1 < $N/herramientas/ico-escenas.patch | grep -v "^patching"
sed -i 's|    pub fn danado(&self) -> f32 {|&\n        if let Some(d) = std::env::var("DANO").ok().and_then(\|v\| v.parse().ok()) { return d; }|' src/enemigos.rs
CARGO_TARGET_DIR=$S/tfotos nice -n 19 cargo build --example captura 2>&1 | grep -A9 "^error" && exit 1
I="2.4 start 0;2.6 start 1;2.8 start 0"; rm -rf out/r*
for d in 0 0.03 0.25 0.5 0.75 0.97; do
DANO=$d ESCENA="orto 0 0.53" YO=4,-16 bash f.sh r$d "$I;3 raton 0 -330;4.25 foto b;5 fin" --ancho 1920 --alto 1080 --plantilla levels/default/mapa1.txt 2>&1 | grep -iE "panic|error"
done
DANO=0.5 ESCENA="orto 0 0.5;orto 2 0.4" YO=-4,-8 bash f.sh rl "$I;3 raton -60 -300;4 foto a;4.2 fin" --ancho 1920 --alto 1080 --plantilla levels/default/mapa1.txt >/dev/null 2>&1
python3 - <<'F'
from PIL import Image
h=Image.new('RGB',(1320,1290+560))
for i,d in enumerate(('0','0.03','0.25','0.5','0.75','0.97')): h.paste(Image.open(f'out/r{d}/b.png').convert('RGB').crop((590,150,1020,790)),((i%3)*440,(i//3)*645))
h.paste(Image.open('out/rl/a.png').convert('RGB').resize((990,557)),(0,1292)); h.save('out/r.png')
F
