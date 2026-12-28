import sys
M=sys.argv[1]; p=M+'/src/mundo.rs'; t=open(p).read(); i=t.rindex("}\n")
t=t[:i]+'''
    #[test]
    fn medir_atasco() {
        let turno = &std::sync::atomic::AtomicUsize::new(0);
        let malos = &std::sync::atomic::AtomicUsize::new(0);
        let hechos = &std::sync::atomic::AtomicUsize::new(0);
        let inicio = std::time::Instant::now();
        std::thread::scope(|s| { for _ in 0..8 { s.spawn(move || {
            let lista: Vec<String> = (3..=10).map(|n| format!("default/mapa{n}")).chain((1..=5).map(|n| format!("theHunt/mapa{n}"))).collect();
            while inicio.elapsed().as_secs() < 45 {
                let n = turno.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let mapa = std::env::var("MAPA").unwrap_or(lista[n % 13].clone());
                let mut args = vec!["--plantilla".to_owned(), format!("levels/{mapa}.txt")];
                args.extend(std::env::var("MAS").unwrap_or_default().split_whitespace().map(String::from));
                let (mut config, texto) = Config::leer("", &args, |m| std::fs::read_to_string(m).map_err(|e| e.to_string())).unwrap().remove(0);
                config = config.sin_enemigos();
                config.clases[Tipo::Ortoedro as usize].cuantos = 4;
                config.vision_enemigos = 1.0;
                let tablero = Tablero::new(&config, texto.as_deref()).unwrap();
                let mut m = Mundo::new(&config, tablero);
                let mut ancla: Vec<_> = m.enemigos.iter().map(|e| (e.cuerpo.sitio, 0.0)).collect();
                for paso in 0..(45.0 / DT) as usize {
                    m.mover_enemigos(DT);
                    let ahora = paso as f32 * DT;
                    for i in 0..m.enemigos.len() {
                        let e = &m.enemigos[i];
                        if separacion(ancla[i].0, e.cuerpo.sitio) > 0.6 { ancla[i] = (e.cuerpo.sitio, ahora); }
                        let q = ahora - ancla[i].1;
                        if (15.0..15.0 + DT * 0.9).contains(&q) {
                            malos.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                            let otros: Vec<_> = m.enemigos.iter().enumerate().filter(|(k, o)| *k != i && separacion(o.cuerpo.sitio, e.cuerpo.sitio) < 5.0).map(|(_, o)| o.cuerpo.sitios()).collect();
                            println!("ATASCO {mapa} t{ahora:.0} {} cuerpo {:.2?} otros {:.1?}", e.estado(), e.cuerpo.sitios(), otros);
                        }
                    }
                }
                hechos.fetch_add(4, std::sync::atomic::Ordering::Relaxed);
            }
        }); } });
        println!("TOTAL {malos:?} atascos en {hechos:?} ortoedros");
    }
}
'''
open(p,'w').write(t)
p=M+'/src/enemigos.rs'; t=open(p).read(); a="    /// Lo que le falta para llegar a un bloque."; assert t.count(a)==1
t=t.replace(a,'''    pub fn estado(&self) -> String {
        format!("pies {:.2} nivel {:.2} trabado {:.1} atascado {:.1} retro {} ruta {} {:.2?} azotea {:?} asom {} vuelo {} desc {:.1} rec {:.1} man {:.1}", self.cuerpo.pies, self.nivel, self.trabado, self.atascado, self.retrocede, self.ruta.len(), self.ruta.first(), self.azotea, self.asomado, self.vuelo.is_some(), self.descanso, self.recalcular, self.maniobra)
    }

'''+a); open(p,'w').write(t)
