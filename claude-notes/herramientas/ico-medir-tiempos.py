import sys
p=sys.argv[1]+'/src/mundo.rs'; t=open(p).read(); i=t.rindex("}\n")
t=t[:i]+'''
    #[test]
    fn medir_tiempos() {
        for mapa in [1, 6, 8, 9, 10] {
            let args = ["--plantilla".to_owned(), format!("levels/default/mapa{mapa}.txt")];
            let (mut config, texto) = Config::leer("", &args, |m| std::fs::read_to_string(m).map_err(|e| e.to_string())).unwrap().remove(0);
            config.vision_enemigos = 20.0;
            let t = Tablero::new(&config, texto.as_deref()).unwrap();
            let mut m = Mundo::new(&config, t);
            m.config.sin_dano = true; m.cuerpo.sitio[0] += 2.0;
            let mut arriba = 0;
            let mut v: Vec<f32> = (0..2400).map(|_| { let a = std::time::Instant::now(); m.mover_enemigos(DT); let d = a.elapsed().as_secs_f32() * 1000.0; arriba += m.enemigos.iter().filter(|e| !e.tipo.frena() && !e.tipo.es_largo() && e.tipo != Tipo::Hexaedro && e.cuerpo.pies > 0.3).count(); d }).collect();
            v.sort_by(f32::total_cmp);
            let ruedan = m.enemigos.iter().filter(|e| !e.tipo.frena() && !e.tipo.es_largo() && e.tipo != Tipo::Hexaedro).count();
            println!("MIDE mapa{mapa}: mediana {:.2} ms p99 {:.2} peor {:.2}; en alto {:.0} %", v[1200], v[2376], v[2399], arriba as f32 / 24.0 / ruedan as f32);
        }
    }
}
'''
open(p,'w').write(t)
