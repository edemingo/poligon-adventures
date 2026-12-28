import sys
p=sys.argv[1]+'/src/mundo.rs'; t=open(p).read(); i=t.rindex("}\n")
t=t[:i]+'''
    #[test]
    fn medir_caza() {
        std::thread::scope(|s| { for modo in ["quieto", "bloque", "rueda", "corre"] { for n in [3, 5, 7, 8, 10] { s.spawn(move || {
            let mut args = vec!["--plantilla".to_owned(), format!("levels/default/mapa{n}.txt")];
            args.extend(std::env::var("MAS").unwrap_or_default().split_whitespace().map(String::from));
            let (mut config, texto) = Config::leer("", &args, |m| std::fs::read_to_string(m).map_err(|e| e.to_string())).unwrap().remove(0);
            for c in config.clases.iter_mut() { c.cuantos = 0; }
            config.clases[6].cuantos = 1; config.ayudas = 0; config.vidas = 99;
            let t = Tablero::new(&config, texto.as_deref()).unwrap();
            let total = [t.columnas, t.filas];
            let mut sitios: Vec<[f32; 2]> = if modo == "bloque" {
                (0..total[0] * total[1]).map(|i| [(i % total[0]) as f32 + 0.5, (i / total[0]) as f32 + 0.5]).filter(|s| t.altura(s[0], s[1]).is_some_and(|a| a > 3.0)).collect()
            } else { huecos(&t, 4.0) };
            let salto = (sitios.len() / 10).max(1);
            sitios = sitios.into_iter().step_by(salto).take(10).collect();
            let libres = huecos(&t, 0.0);
            let (mut tiempos, mut n_casos, mut tiros, mut caras, mut arriba, mut pasos) = (vec![], 0, 0, 0, 0, 0);
            for yo in sitios {
                let mut m = Mundo::new(&config, t.clone());
                let Some(e) = libres.iter().filter(|s| (6.0..9.0).contains(&separacion(**s, yo))).find_map(|s| Enemigo::largo(*s, &config, &t)) else { continue };
                m.enemigos = vec![e]; m.enemigos[0].ha_visto(yo);
                let alto = if modo == "bloque" { 3.2 } else { 0.0 };
                m.enemigos[0].peligro = Some([yo[0], alto + 0.4, yo[1]]);
                (m.cuerpo.sitio, m.cuerpo.pies) = (yo, alto);
                n_casos += 1;
                let mut primero = None;
                for i in 0..4800 {
                    if modo == "quieto" || modo == "bloque" { (m.cuerpo.sitio, m.cuerpo.pies) = (yo, alto); }
                    let (a, q) = (m.disparos.len(), m.cuerpo.solido.quedan());
                    let mover = if modo == "corre" || modo == "rueda" && i / 90 % 3 == 0 { [0.0, 1.0] } else { [0.0; 2] };
                    m.avanzar(DT, &Ordenes { mover, frente: (i / 270) as f32 * 1.7, ..Default::default() });
                    if m.disparos.len() >= a + 3 { primero.get_or_insert(m.reloj); tiros += 1; }
                    let ahora = m.cuerpo.solido.quedan();
                    if ahora < q { caras += q - ahora; m.cuerpo.solido.recuperar(); }
                    pasos += 1; arriba += m.enemigos.iter().filter(|e| e.cuerpo.pies > 2.0).count();
                }
                tiempos.extend(primero);
            }
            tiempos.sort_by(f32::total_cmp);
            println!("MIDE {modo} mapa{n}: ataca {}/{n_casos}, primer tiro {:.1?} s, {tiros} andanadas, {caras} caras, {}% arriba", tiempos.len(), tiempos.get(tiempos.len() / 2), arriba * 100 / pasos.max(1));
        }); } } });
    }
}
'''
open(p,'w').write(t)
