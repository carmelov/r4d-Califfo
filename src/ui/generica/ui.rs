use super::*;

fn get_generica_icon(ctx: &egui::Context, name: &'static str, bytes: &'static [u8]) -> Option<egui::TextureId> {
    let map_lock = GENERICA_ICONS.get_or_init(|| Mutex::new(HashMap::new()));
    let mut map = map_lock.lock().ok()?;
    if let Some(tex) = map.get(name) {
        return Some(tex.id());
    }
    let img = image::load_from_memory(bytes).ok()?.to_rgba8();
    let size = [img.width() as usize, img.height() as usize];
    let color_img = egui::ColorImage::from_rgba_unmultiplied(size, img.as_raw());
    let tex = ctx.load_texture(name, color_img, egui::TextureOptions::NEAREST);
    let id = tex.id();
    map.insert(name, tex);
    Some(id)
}

fn csharp_icon_btn(
    ui: &mut egui::Ui,
    active: bool,
    tip: &str,
    name: &'static str,
    bytes: &'static [u8],
) -> egui::Response {
    let sz = Vec2::new(32.0, 28.0);
    let (resp, p) = ui.allocate_painter(sz, Sense::click());
    let bg = if active {
        Color32::from_rgb(205, 226, 252)
    } else if resp.hovered() {
        Color32::from_rgb(235, 242, 252)
    } else {
        Color32::from_rgb(245, 245, 245)
    };
    let strk = if active {
        Stroke::new(1.2_f32, Color32::from_rgb(40, 100, 180))
    } else {
        Stroke::new(1.0_f32, Color32::from_rgb(150, 150, 150))
    };
    p.rect_filled(resp.rect, 2.0, bg);
    p.rect_stroke(resp.rect, 2.0, strk);
    if let Some(tid) = get_generica_icon(ui.ctx(), name, bytes) {
        let img_rect = Rect::from_center_size(resp.rect.center(), Vec2::new(22.0, 22.0));
        p.image(tid, img_rect, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
    }
    resp.on_hover_text(tip)
}



fn get_unit(unita: &[UnitaMisura; 5], idx: usize) -> (f32, String, usize) {
    let u = &unita[idx];
    let def = match idx {
        1 => (0.01, "kN", 2),
        2 => (0.0001, "kN·m", 2),
        3 => (100.0, "kPa", 2),
        _ => (0.01, "m", 2),
    };
    if u.descr.is_empty() || u.fattU <= 0.0 {
        (def.0, def.1.to_string(), def.2)
    } else {
        (u.fattU, u.descr.clone(), u.digit.max(0) as usize)
    }
}

fn icon_btn(
    ui: &mut egui::Ui,
    active: bool,
    tip: &str,
    draw_icon: impl FnOnce(&egui::Painter, Rect),
) -> egui::Response {
    let sz = Vec2::new(32.0, 28.0);
    let (resp, p) = ui.allocate_painter(sz, Sense::click());
    let bg = if active {
        Color32::from_rgb(205, 226, 252)
    } else if resp.hovered() {
        Color32::from_rgb(235, 242, 252)
    } else {
        Color32::from_rgb(245, 245, 245)
    };
    let strk = if active {
        Stroke::new(1.2_f32, Color32::from_rgb(40, 100, 180))
    } else {
        Stroke::new(1.0_f32, Color32::from_rgb(150, 150, 150))
    };
    p.rect_filled(resp.rect, 2.0, bg);
    p.rect_stroke(resp.rect, 2.0, strk);
    draw_icon(&p, resp.rect);
    resp.on_hover_text(tip)
}

pub fn show_generica_dialog(
    ctx: &egui::Context,
    open: &mut bool,
    state: &mut GenericaDialog,
    project: &CaliffoProject,
) -> GenericaDialogResult {
    let mut result = GenericaDialogResult::None;
    let border = Stroke::new(1.0_f32, Color32::from_rgb(128, 128, 128));
    let maroon = Color32::from_rgb(128, 0, 0);
    let _orange_fill = Color32::from_rgb(242, 138, 72);
    let _orange_strk = Stroke::new(1.0_f32, Color32::from_rgb(180, 80, 20));
    let _teal = Color32::from_rgb(0, 128, 128);
    let font_sm = FontId::proportional(11.0);
    let (fl, dl, digl) = get_unit(&project.unita, 0);

    egui::Window::new("Fondazione di forma generica")
        .open(open)
        .resizable(false)
        .collapsible(false)
        .fixed_size([706.0, 412.0])
        .show(ctx, |ui| {
            let vis = ui.visuals_mut();
            vis.widgets.inactive.weak_bg_fill = Color32::from_rgb(242, 242, 242);
            vis.widgets.inactive.bg_stroke = border;
            vis.widgets.hovered.weak_bg_fill = Color32::from_rgb(230, 240, 252);
            vis.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(60, 110, 180));

            if ui.input(|i| i.key_pressed(egui::Key::F6)) { state.grid = !state.grid; }
            if ui.input(|i| i.key_pressed(egui::Key::F8)) { state.ortho = !state.ortho; }
            if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                // Comando COPIA TREFOLI (O LINEE GUIDA) SELEZIONATI - PuntoKeyDown
                // Comando INSERISCE FORZE SU LINEA - PuntoKeyDown
                // Comando MUOVI VERTICI SELEZIONATI - PuntoKeyDown
                // Comando SCALA CONTORNO - PuntoKeyDown
                // Comando SPECCHIA CONTORNO - PuntoKeyDown
                // Comando RUOTA CONTORNI - PuntoKeyDown
                // Comando INSERISCI VERTICI CONTORNO - PuntoKeyDown
                // Poi modifica punto origine sistema per fare zoom correttamente
                // Dapprima calcola le coordinate vere del punto in cui si trova il mouse
                // Comandi COPIA FORZE SELEZIONATE - MouseMove
                // Comando FORZE SU UNA LINEA - MouseMove
                // Comando INSERISCI FORZE - MouseMove
                // Comando DISTANZA - MouseMove
                // Comando MUOVI VERTICI SELEZIONATI - MouseMove
                // Comando SCALA CONTORNI - MouseMove
                // Comando SPECCHIA CONTORNI - MouseMove
                // Comando RUOTA CONTORNI - MouseMove
                // Comando AGGIUNGI VERTICE CONTORNO - MouseMove
                // Comando INSERISCI SEZIONE RICORRENTE - MouseMove
                // Comando INSERISCI VERTICI - MouseMove
                // Preme il tasto CANC e cancella quanto selezionato
                // Disegna l'ellisse centrale d'inerzia della sezione
                if state.ctrlform != 0 {
                    state.ctrlform = 0;
                    state.nn = 0;
                    state.ins_punto_vis = false;
                    state.ins_dist_vis = false;
                } else {
                    state.selez = [false; 100];
                    state.selezpf = [false; NMAXFRZ];
                }
            }

            ui.horizontal_top(|ui| {
                // COLONNA SINISTRA (190 px)
                ui.vertical(|ui| {
                    ui.set_width(190.0);

                    // Griglia 3x5 pulsanti con icone identiche al C#
                    egui::Frame::none().stroke(border).inner_margin(4.0).show(ui, |ui| {
                        ui.vertical(|ui| {
                            ui.set_width(180.0);
                            // Riga 1: Vertici, Forze, ForzeLinea, DXF, ImportaCLF
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 3.0;
                                if csharp_icon_btn(ui, state.ctrlform == 4, "Inserisce sezione generica per vertici", "SpInsertVert", include_bytes!("../../../assets/generica/SpInsertVert.Image.png")).clicked() {
                                    // Inserisce i dati nella struttura UNDO
                                    // dapprima prepara la struttura UNDO
                                    // Inizializza l'undo
                                    // Dapprima inserisce i dati "vecchi" nella struttura undo e cancella i vecchi dati
                                    // Comando AGGIUNGE VERTICE AL CONTORNO - PuntoKeyDown
                                    // Imposta struttura UNDO
                                    // Dapprima imposta la funzione di UNDO
                                    // Dapprima inserisce i dati per la struttura UNDO
                                    // Prepara per l'UNDO
                                    // Per prima cosa modifica la struttura UNDO
                                    // Prepara per la struttura di UNDO
                                    // Attiva la struttura UNDO
                                    state.riordina_undo();
                                    state.un[0].tipo = 2;
                                    state.un[0].numero = state.gf.numv.max(0) as usize;
                                    state.un[0].operazione = state.operazione;
                                    state.operazione += 1;
                                    state.ctrlform = 4;
                                    state.ins_punto_vis = true;
                                    state.ins_dist_vis = false;
                                    state.ins_punto_label = format!("Punto {}:", state.gf.numv + 1);
                                }
                                if csharp_icon_btn(ui, state.ctrlform == 21, "Inserisce punti di applicazione forze", "SpInsertForze", include_bytes!("../../../assets/generica/SpInsertForze.Image.png")).clicked() {
                                    state.riordina_undo();
                                    state.un[0].tipo = 21;
                                    state.un[0].numero = state.gf.numpf.max(0) as usize;
                                    state.un[0].operazione = state.operazione;
                                    state.operazione += 1;
                                    state.ctrlform = 21;
                                    state.ins_punto_vis = true;
                                    state.ins_dist_vis = false;
                                    state.ins_punto_label = format!("Forza {}:", state.gf.numpf + 1);
                                }
                                // Comandi relativi ai contorni
                                if csharp_icon_btn(ui, state.ctrlform == 22, "Inserisce punti forza su una linea", "SpInsertForzeLinea", include_bytes!("../../../assets/generica/SpInsertForzeLinea.Image.png")).clicked() {
                                    state.ctrlform = 22;
                                    state.nn = 0;
                                    state.ins_punto_vis = true;
                                    state.ins_dist_vis = false;
                                    state.ins_punto_label = "1° punto:".to_string();
                                }
                                if csharp_icon_btn(ui, false, "Importa poligono e punti forza da file .DXF", "SpImportDXF", include_bytes!("../../../assets/generica/SpImportDXF.Image.png")).clicked() {
                                    if let Some(path) = rfd::FileDialog::new().add_filter("DXF", &["dxf"]).pick_file() {
                                        if let Ok(txt) = std::fs::read_to_string(path) {
                                            let dxf = crate::dxf_io::parse_dxf_str(&txt);
                                            let scale = dxf.scale_to_cm() as f32;
                                            if let Some(poly) = dxf.polygons.first() {
                                                state.riordina_undo();
                                                state.un[0].tipo = 1;
                                                state.un[0].numero = state.gf.numv.max(0) as usize;
                                                for k in 0..state.un[0].numero {
                                                    state.un[0].x[k] = state.gf.x[k];
                                                    state.un[0].y[k] = state.gf.y[k];
                                                }
                                                state.un[0].operazione = state.operazione;
                                                state.operazione += 1;
                                                let nv = poly.vertices.len().min(100);
                                                for (k, &(vx, vy)) in poly.vertices.iter().take(nv).enumerate() {
                                                    state.gf.x[k] = (vx as f32) * scale;
                                                    state.gf.y[k] = (vy as f32) * scale;
                                                }
                                                state.gf.numv = nv as i32;
                                                if !dxf.points.is_empty() {
                                                    let np = dxf.points.len().min(NMAXFRZ);
                                                    for (k, &(px, py)) in dxf.points.iter().take(np).enumerate() {
                                                        state.gf.xpf[k] = (px as f32) * scale;
                                                        state.gf.ypf[k] = (py as f32) * scale;
                                                    }
                                                    state.gf.numpf = np as i32;
                                                }
                                                state.ricalcola_geometria();
                                                state.zoom_estensione(435.0, 342.0);
                                            }
                                        }
                                    }
                                }
                                if csharp_icon_btn(ui, false, "Importa sezione da file .CLF", "SpFileCP7", include_bytes!("../../../assets/generica/SpFileCP7.Image.png")).clicked() {
                                    if let Some(path) = rfd::FileDialog::new().add_filter("Califfo", &["clf"]).pick_file() {
                                        if let Ok(other) = CaliffoProject::load(&path) {
                                            *state = GenericaDialog::from_project(&other);
                                        }
                                    }
                                }
                            });

                            // Riga 2: Rett, T, Croce, L, Cerchio (forme arancioni identiche al C#)
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 3.0;
                                if csharp_icon_btn(ui, state.ctrlform == 5, "Sezione rettangolare", "SpRett", include_bytes!("../../../assets/generica/SpRett.Image.png")).clicked() { state.ctrlform = 5; state.ins_punto_vis = true; state.ins_dist_vis = false; state.ins_punto_label = "Punto inser:".to_string(); }
                                if csharp_icon_btn(ui, state.ctrlform == 6, "Sezione a T", "SpT", include_bytes!("../../../assets/generica/SpT.Image.png")).clicked() { state.ctrlform = 6; state.ins_punto_vis = true; state.ins_dist_vis = false; state.ins_punto_label = "Punto inser:".to_string(); }
                                if csharp_icon_btn(ui, state.ctrlform == 7, "Sezione a croce", "SpCR", include_bytes!("../../../assets/generica/SpCR.Image.png")).clicked() { state.ctrlform = 7; state.ins_punto_vis = true; state.ins_dist_vis = false; state.ins_punto_label = "Punto inser:".to_string(); }
                                if csharp_icon_btn(ui, state.ctrlform == 8, "Sezione ad L", "SpTL", include_bytes!("../../../assets/generica/SpTL.Image.png")).clicked() { state.ctrlform = 8; state.ins_punto_vis = true; state.ins_dist_vis = false; state.ins_punto_label = "Punto inser:".to_string(); }
                                if csharp_icon_btn(ui, state.ctrlform == 9, "Sezione circolare (16 lati)", "SpCirc", include_bytes!("../../../assets/generica/SpCirc.Image.png")).clicked() { state.ctrlform = 9; state.ins_punto_vis = true; state.ins_dist_vis = false; state.ins_punto_label = "Punto inser:".to_string(); }
                            });
                            // Riga 3: Canc, Ruota, Specchia, Scala, Origine (0;0)
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 3.0;
                                if csharp_icon_btn(ui, false, "Cancella vertici e/o forze", "SpCanc", include_bytes!("../../../assets/generica/SpCanc.Image.png")).clicked() { state.sub_dlg = SubDialogGenerica::Cancella; }
                                // Inserire centro di rotazione
                                if csharp_icon_btn(ui, state.ctrlform == 12, "Ruota contorni/forze", "SpRuota", include_bytes!("../../../assets/generica/SpRuota.Image.png")).clicked() { state.ctrlform = 12; state.ins_punto_vis = true; state.ins_punto_label = "Centro rotaz:".to_string(); }
                                // Inserire primo punto asse di simmetria
                                if csharp_icon_btn(ui, state.ctrlform == 13, "Specchia contorni/forze", "SpSpecchia", include_bytes!("../../../assets/generica/SpSpecchia.Image.png")).clicked() { state.ctrlform = 13; state.nn = 0; state.ins_punto_vis = true; state.ins_punto_label = "Asse 1 punto:".to_string(); }
                                // Inserire centro della scalatura
                                if csharp_icon_btn(ui, state.ctrlform == 14, "Scala contorni/forze", "SpScala", include_bytes!("../../../assets/generica/SpScala.Image.png")).clicked() { state.ctrlform = 14; state.ins_punto_vis = true; state.ins_punto_label = "Punto base:".to_string(); }
                                if csharp_icon_btn(ui, false, "Porta la sezione al punto (0;0)", "SpOrigine", include_bytes!("../../../assets/generica/SpOrigine.Image.png")).clicked() { state.porta_all_origine(); state.zoom_estensione(435.0, 342.0); }
                            });
                        });
                    });

                    ui.add_space(3.0);

                    // Determina inizialmente le coordinate del baricentro sezione omogenea
                    // panel3: Area, Baricentro, Ja-Jb, Inclinazione assi locali, Beff - Leff
                    let incl_rad = if state.geo.area > 0.0 {
                        state.geo.alfa - std::f32::consts::FRAC_PI_2
                    } else {
                        // Valore di default: -π/4 (inclinazione di 45°)
                        -std::f32::consts::FRAC_PI_4
                    };
                    egui::Frame::none().stroke(border).inner_margin(5.0).show(ui, |ui| {
                        ui.vertical(|ui| {
                            ui.set_width(178.0);
                            ui.label(egui::RichText::new(format!("Area (cm²): {:.2}", state.geo.area)).small());
                            ui.label(egui::RichText::new(format!("Baricentro ({}): {:.*} / {:.*}", dl, digl, state.geo.xg * fl, digl, state.geo.yg * fl)).small());
                            ui.label(egui::RichText::new(format!("Ja-Jb (cm4): {:.0} / {:.0}", state.geo.ia, state.geo.ib)).small());
                            ui.label(egui::RichText::new(format!("Inclinazione assi locali (rad): {:.4}", incl_rad)).small());
                            ui.label(egui::RichText::new(&crate::ui::language::tr("Dimensioni efficaci")).small());
                            ui.label(
                                egui::RichText::new(format!("Beff={:.*} ({}) - Leff={:.*} ({})", digl, state.geo.beff * fl, dl, digl, state.geo.leff * fl, dl))
                                    .color(maroon)
                                    .small(),
                            );
                        });
                    });

                    ui.add_space(3.0);

                    // panel1: InsPunto / InsDist (vuoto quando nessun comando attivo, come C#)
                    egui::Frame::none().stroke(border).inner_margin(5.0).show(ui, |ui| {
                        ui.vertical(|ui| {
                            ui.set_min_size(Vec2::new(178.0, 146.0));
                            ui.set_max_width(178.0);
                            if state.ins_punto_vis {
                                ui.horizontal(|ui| {
                                    ui.label(egui::RichText::new(&state.ins_punto_label).small());
                                    let r_pt = ui.add_sized([76.0, 18.0], egui::TextEdit::singleline(&mut state.punto_txt).font(font_sm.clone()));
                                    if r_pt.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                                        let buf = state.punto_txt.clone();
                                        state.punto_txt.clear();
                                        if state.interprete_punto(&buf, fl) {
                                            if state.ctrlform == 4 {
                                                let nv = (state.gf.numv.max(0) as usize).min(99);
                                                state.gf.x[nv] = state.xp;
                                                state.gf.y[nv] = state.yp;
                                                state.gf.numv += 1;
                                                state.ins_punto_label = format!("Punto {}:", state.gf.numv + 1);
                                                state.ricalcola_geometria();
                                            } else if state.ctrlform == 21 {
                                                let np = (state.gf.numpf.max(0) as usize).min(NMAXFRZ - 1);
                                                // Comando INSERISCI FORZE - PuntoKeyDown
                                                if !state.controlla_presenza_forza(state.xp, state.yp) {
                                                    state.gf.xpf[np] = state.xp;
                                                    state.gf.ypf[np] = state.yp;
                                                    state.gf.numpf += 1;
                                                    state.ins_punto_label = format!("Forza {}:", state.gf.numpf + 1);
                                                }
                                            } else if state.ctrlform == 5 { state.sub_dlg = SubDialogGenerica::SezRett; }
                                            else if state.ctrlform == 6 { state.sub_dlg = SubDialogGenerica::SezT; }
                                            else if state.ctrlform == 7 { state.sub_dlg = SubDialogGenerica::SezCR; }
                                            else if state.ctrlform == 8 { state.sub_dlg = SubDialogGenerica::SezTL; }
                                            else if state.ctrlform == 9 { state.sub_dlg = SubDialogGenerica::SezCirc; }
                                            else if state.ctrlform == 12 { state.sub_dlg = SubDialogGenerica::InsRotaz; }
                                            else if state.ctrlform == 14 { state.sub_dlg = SubDialogGenerica::ScalaSezione; }
                                        }
                                    }
                                });
                                ui.label(egui::RichText::new("Inserisci coordinate punto:").small());
                                ui.label(egui::RichText::new("xx,yy - coord. assolute").small());
                                ui.label(egui::RichText::new("@xx,yy - coord. relative").small());
                                ui.label(egui::RichText::new("d<ang - polari").small());
                                ui.label(egui::RichText::new("=n - vertice n sezione").small());
                                ui.label(egui::RichText::new("Premi INVIO per confermare").small());
                            } else if state.ins_dist_vis {
                                ui.label(egui::RichText::new("Misura distanza tra entità").small().strong());
                                ui.label(egui::RichText::new(format!("da: {}   a: {}", state.dist_da_txt, state.dist_a_txt)).color(maroon).small());
                                ui.label(egui::RichText::new(format!("Distanza ({}): {:.*}", dl, digl, state.dist_val * (fl as f64))).small());
                                ui.label(egui::RichText::new(format!("dX={:.*}  dY={:.*}", digl, state.dist_dx * (fl as f64), digl, state.dist_dy * (fl as f64))).small());
                                ui.label(egui::RichText::new("Uscita: ESC o tasto dx").small());
                            }
                        });
                    });
                });

                ui.add_space(4.0);

                // COLONNA CENTRALE (435 px): Area disegno CAD interattiva + coordinate + OK/Annulla
                ui.vertical(|ui| {
                    ui.set_width(435.0);
                    let lfg = 435.0_f32;
                    let hfg = 342.0_f32;
                    // Crea la limitazione ad una clip delimitata da una regione
                    let (resp, p) = ui.allocate_painter(Vec2::new(lfg, hfg), Sense::click_and_drag());
                    let ox = resp.rect.left();
                    let oy = resp.rect.top();

                    p.rect_filled(resp.rect, 5.0, Color32::WHITE);
                    p.rect_stroke(resp.rect, 5.0, Stroke::new(1.0_f32, Color32::BLACK));
                    let pc = p.with_clip_rect(resp.rect.shrink(1.0));

                    let (xg_v, yg_v, magn_v) = (state.xg, state.yg, state.magn);
                    let to_scr = |wx: f32, wy: f32| -> Pos2 {
                        Pos2::new(ox + xg_v + wx / magn_v, oy + yg_v - wy / magn_v)
                    };

                    if state.grid {
                        let grid_col = Color32::from_rgb(225, 225, 225);
                        let mut xw = 10.0 * ((-state.xg * state.magn) / 10.0).floor();
                        // Poi disegna le linee in orizzontale
                        // Prima disegna le linee in verticale
                        let xfin = (lfg - state.xg) * state.magn;
                        while xw < xfin {
                            let sx = ox + state.xg + xw / state.magn;
                            pc.line_segment([Pos2::new(sx, oy), Pos2::new(sx, oy + hfg)], Stroke::new(1.0_f32, grid_col));
                            xw += 10.0;
                        }
                        let mut yw = 10.0 * (((state.yg - hfg) * state.magn) / 10.0).floor();
                        let yfin = state.yg * state.magn;
                        while yw < yfin {
                            let sy = oy + state.yg - yw / state.magn;
                            pc.line_segment([Pos2::new(ox, sy), Pos2::new(ox + lfg, sy)], Stroke::new(1.0_f32, grid_col));
                            yw += 10.0;
                        }
                    }

                    let nv = (state.gf.numv.max(0) as usize).min(100);
                    if nv >= 2 {
                        let pts: Vec<Pos2> = (0..nv).map(|k| to_scr(state.gf.x[k], state.gf.y[k])).collect();
                        if nv >= 3 {
                            pc.add(Shape::Path(egui::epaint::PathShape {
                                // Disegna i contorni che costituiscono la sezione
                                points: pts,
                                closed: true,
                                fill: Color32::from_rgb(220, 254, 180),
                                stroke: Stroke::new(1.2_f32, Color32::BLACK).into(),
                            }));
                        } else {
                            pc.line_segment([pts[0], pts[1]], Stroke::new(1.2_f32, Color32::BLACK));
                        }
                    }

                    if state.geo.area > 0.0 && nv >= 3 {
                        let xg0 = state.geo.xg;
                        let yg0 = state.geo.yg;
                        let c = state.geo.alfa.cos();
                        let s = state.geo.alfa.sin();
                        let hb = state.geo.beff * 0.5;
                        let hl = state.geo.leff * 0.5;
                        let r_pts = vec![
                            to_scr(xg0 - hb * c - hl * s, yg0 - hb * s + hl * c),
                            to_scr(xg0 - hb * c + hl * s, yg0 - hb * s - hl * c),
                            to_scr(xg0 + hb * c + hl * s, yg0 + hb * s - hl * c),
                            to_scr(xg0 + hb * c - hl * s, yg0 + hb * s + hl * c),
                        ];
                        pc.add(Shape::Path(egui::epaint::PathShape {
                            points: r_pts,
                            closed: true,
                            fill: Color32::from_rgba_unmultiplied(135, 206, 235, 55),
                            stroke: Stroke::new(1.0_f32, Color32::from_rgb(0, 140, 0)).into(),
                        }));

                        let rox = (state.geo.ia / state.geo.area).abs().sqrt();
                        let roy = (state.geo.ib / state.geo.area).abs().sqrt();
                        let mut ell_pts = Vec::with_capacity(36);
                        for step in 0..36 {
                            let th = (step as f32) * std::f32::consts::TAU / 36.0;
                            let ex = roy * th.cos();
                            let ey = rox * th.sin();
                            ell_pts.push(to_scr(xg0 + ex * c - ey * s, yg0 + ex * s + ey * c));
                        }
                        pc.add(Shape::Path(egui::epaint::PathShape {
                            points: ell_pts,
                            closed: true,
                            fill: Color32::TRANSPARENT,
                            stroke: Stroke::new(1.0_f32, Color32::RED).into(),
                        }));

                        let pg = to_scr(xg0, yg0);
                        pc.line_segment([Pos2::new(pg.x - 4.0, pg.y), Pos2::new(pg.x + 4.0, pg.y)], Stroke::new(1.2_f32, Color32::BLUE));
                        pc.line_segment([Pos2::new(pg.x, pg.y - 4.0), Pos2::new(pg.x, pg.y + 4.0)], Stroke::new(1.2_f32, Color32::BLUE));
                        pc.text(Pos2::new(pg.x + 3.0, pg.y - 12.0), Align2::LEFT_TOP, "G", FontId::proportional(10.5), Color32::BLUE);
                    }

                    let np = (state.gf.numpf.max(0) as usize).min(NMAXFRZ);
                    for k in 0..np {
                        let pf = to_scr(state.gf.xpf[k], state.gf.ypf[k]);
                        pc.circle_filled(pf, 5.5, Color32::WHITE);
                        pc.line_segment([Pos2::new(pf.x - 6.0, pf.y), Pos2::new(pf.x + 6.0, pf.y)], Stroke::new(1.4_f32, Color32::BLACK));
                        pc.line_segment([Pos2::new(pf.x, pf.y - 6.0), Pos2::new(pf.x, pf.y + 6.0)], Stroke::new(1.4_f32, Color32::BLACK));
                        pc.circle_filled(pf, 3.8, if state.selezpf[k] { Color32::RED } else { Color32::from_rgb(0, 75, 200) });
                        if state.numv_vis {
                            pc.text(Pos2::new(pf.x - 7.0, pf.y - 13.0), Align2::RIGHT_TOP, format!("f{}", k + 1), FontId::proportional(10.0), Color32::from_rgb(0, 50, 160));
                        }
                    }
                    for k in 0..nv {
                        let pv = to_scr(state.gf.x[k], state.gf.y[k]);
                        if state.selez[k] {
                            pc.rect_filled(Rect::from_center_size(pv, Vec2::new(6.0, 6.0)), 0.0, Color32::RED);
                        }
                        if state.numv_vis {
                            pc.text(Pos2::new(pv.x - 4.0, pv.y - 12.0), Align2::RIGHT_TOP, format!("{}", k + 1), FontId::proportional(9.5), Color32::BLUE);
                        }
                    }

                    let p0 = to_scr(0.0, 0.0);
                    pc.line_segment([p0, Pos2::new(p0.x + 18.0, p0.y)], Stroke::new(1.2_f32, Color32::RED));
                    pc.text(Pos2::new(p0.x + 19.0, p0.y - 10.0), Align2::LEFT_TOP, "x", FontId::proportional(10.5), Color32::RED);
                    pc.line_segment([p0, Pos2::new(p0.x, p0.y - 22.0)], Stroke::new(1.2_f32, Color32::RED));
                    pc.text(Pos2::new(p0.x + 2.0, p0.y - 30.0), Align2::LEFT_TOP, "y", FontId::proportional(10.5), Color32::RED);
                    let mut coord_hover = format!("0.00, 0.00 [{}]", dl);
                    if let Some(pos) = resp.hover_pos() {
                        let mx = pos.x - ox;
                        let my = pos.y - oy;
                        let snap = state.cattura_entita(mx, my);
                        if state.psp {
                            let ps = to_scr(state.xsel, state.ysel);
                            pc.rect_stroke(Rect::from_center_size(ps, Vec2::new(8.0, 8.0)), 0.0, Stroke::new(1.5_f32, Color32::from_rgb(200, 0, 200)));
                        }
                        let wx = if state.psp { state.xsel } else { (mx - state.xg) * state.magn };
                        let wy = if state.psp { state.ysel } else { (state.yg - my) * state.magn };
                        coord_hover = format!("{:.*}, {:.*} [{}]", digl, wx * fl, digl, wy * fl, dl);

                        if state.ctrlform == 4 && nv > 0 {
                            let p_last = to_scr(state.gf.x[nv - 1], state.gf.y[nv - 1]);
                            let p_first = to_scr(state.gf.x[0], state.gf.y[0]);
                            let p_cur = to_scr(wx, wy);
                            pc.line_segment([p_last, p_cur], Stroke::new(1.0_f32, Color32::from_rgb(0, 180, 0)));
                            pc.line_segment([p_cur, p_first], Stroke::new(1.0_f32, Color32::from_rgb(0, 180, 0)));
                        }

                        let scroll = ui.input(|i| i.raw_scroll_delta.y);
                        if scroll.abs() > 0.1 {
                            let xi = (mx - state.xg) * state.magn;
                            let yi = (state.yg - my) * state.magn;
                            if scroll < 0.0 { state.magn += 0.1; }
                            else if state.magn > 0.2 { state.magn -= 0.1; }
                            else { state.magn = (state.magn - 0.01).max(0.02); }
                            state.xg = mx - xi / state.magn;
                            state.yg = my + yi / state.magn;
                        }

                        if resp.dragged_by(egui::PointerButton::Middle) {
                            let d = resp.drag_delta();
                            state.xg += d.x;
                            state.yg += d.y;
                        }

                        // Selezione rettangolare (Shift + trascinamento)
                        let box_id = ui.make_persistent_id("gen_sel_box_start");
                        if resp.drag_started() && ui.input(|i| i.modifiers.shift) {
                            ui.data_mut(|d| d.insert_temp(box_id, pos));
                        }
                        if let Some(p0) = ui.data_mut(|d| d.get_temp::<Pos2>(box_id)) {
                            let r_sel = Rect::from_two_pos(p0, pos);
                            pc.rect_stroke(r_sel, 0.0, Stroke::new(1.2_f32, Color32::from_rgb(0, 100, 220)));
                            if resp.drag_stopped() {
                                for k in 0..np { if r_sel.contains(to_scr(state.gf.xpf[k], state.gf.ypf[k])) { state.selezpf[k] = true; } }
                                for k in 0..nv { if r_sel.contains(to_scr(state.gf.x[k], state.gf.y[k])) { state.selez[k] = true; } }
                                ui.data_mut(|d| d.remove::<Pos2>(box_id));
                            }
                        }
                        // Doppio clic diretto su un punto di forza per inserire/modificare subito i carichi SLU
                        if resp.double_clicked() {
                            let tol = 10.0 * state.magn;
                            for k in 0..np {
                                if (state.gf.xpf[k] - wx).hypot(state.gf.ypf[k] - wy) <= tol {
                                    state.selezpf = [false; NMAXFRZ];
                                    state.selezpf[k] = true;
                                    state.soll_pf_dlg = crate::ui::sollecitazioni::SollecitazioniDialogState::new(0, &state.soll_stpf[k], &state.soll_stpf[k], state.gf.alfap, 0.0);
                                    state.sub_dlg = SubDialogGenerica::Carichi { tipo: 0, npf: k };
                                    break;
                                }
                            }
                        }
                        if resp.clicked_by(egui::PointerButton::Primary) {
                            let mut wx_c = wx;
                            let mut wy_c = wy;
                            if state.ctrlform == 4 {
                                if state.ortho && nv > 0 && !state.psp {
                                    if (wx_c - state.gf.x[nv - 1]).abs() > (wy_c - state.gf.y[nv - 1]).abs() {
                                        wy_c = state.gf.y[nv - 1];
                                    } else {
                                        wx_c = state.gf.x[nv - 1];
                                    }
                                }
                                if nv < 100 {
                                    state.gf.x[nv] = wx_c;
                                    state.gf.y[nv] = wy_c;
                                    state.gf.numv += 1;
                                    state.ins_punto_label = format!("Punto {}:", state.gf.numv + 1);
                                    state.ricalcola_geometria();
                                }
                            } else if state.ctrlform == 21 {
                                if np < NMAXFRZ && !state.controlla_presenza_forza(wx_c, wy_c) {
                                    state.gf.xpf[np] = wx_c;
                                    state.gf.ypf[np] = wy_c;
                                    state.gf.numpf += 1;
                                    state.ins_punto_label = format!("Forza {}:", state.gf.numpf + 1);
                                }
                            // Controlla se la stringa ha soltanto la X (in tal caso non contiene il carattere "," oppure il carattere "<")
                            } else if (5..=9).contains(&state.ctrlform) {
                                state.xp = wx_c;
                                state.yp = wy_c;
                                state.sub_dlg = match state.ctrlform {
                                    5 => SubDialogGenerica::SezRett,
                                    6 => SubDialogGenerica::SezT,
                                    7 => SubDialogGenerica::SezCR,
                                    8 => SubDialogGenerica::SezTL,
                                    _ => SubDialogGenerica::SezCirc,
                                };
                            } else if state.ctrlform == 16 && snap.tipo != -1 {
                                if state.nn == 0 {
                                    state.ogg[0] = snap;
                                    state.dist_da_txt = format!("ent. {}", snap.numogg + 1);
                                    state.nn = 1;
                                } else {
                                    state.ogg[1] = snap;
                                    state.dist_a_txt = format!("ent. {}", snap.numogg + 1);
                                    let dx = (state.ogg[1].xogg - state.ogg[0].xogg) as f64;
                                    let dy = (state.ogg[1].yogg - state.ogg[0].yogg) as f64;
                                    state.dist_dx = dx;
                                    state.dist_dy = dy;
                                    state.dist_val = (dx * dx + dy * dy).sqrt();
                                    state.nn = 0;
                                }
                            } else if state.ctrlform == 0 {
                                if snap.tipo == 0 { state.selez[snap.numogg] = !state.selez[snap.numogg]; }
                                else if snap.tipo == 2 { state.selezpf[snap.numogg] = !state.selezpf[snap.numogg]; }
                                else if snap.tipo == 1 {
                                    state.sub_dx = (state.gf.x[snap.numoggp1] - state.gf.x[snap.numogg]) as f64;
                                    state.sub_dy = (state.gf.y[snap.numoggp1] - state.gf.y[snap.numogg]) as f64;
                                    state.sub_dlg = SubDialogGenerica::InsDelta { i: snap.numogg, ip1: snap.numoggp1 };
                                }
                            }
                        }
                    }

                    resp.context_menu(|ui| {
                        state.ctrlform = 0;
                        state.ins_punto_vis = false;
                        state.ins_dist_vis = false;
                        let n_sv = state.selez.iter().filter(|&&b| b).count();
                        let n_sf = state.selezpf.iter().filter(|&&b| b).count();
                        if ui.add_enabled(n_sv + n_sf > 0, egui::Button::new("Cancella vertici/forze selezionati")).clicked() {
                            for k in (0..nv).rev() { if state.selez[k] { state.elimina_vertice(k, 0); } }
                            for k in (0..np).rev() { if state.selezpf[k] { state.elimina_vertice(k, 1); } }
                            state.ricalcola_geometria();
                            ui.close_menu();
                        }
                        if ui.add_enabled(n_sv + n_sf > 0, egui::Button::new("Modifica coordinate vertici/forze selezionati")).clicked() {
                            state.coord_rows.clear();
                            for k in 0..nv { if state.selez[k] { state.coord_rows.push((false, k, format!("{}", k + 1), state.gf.x[k] as f64, state.gf.y[k] as f64)); } }
                            for k in 0..np { if state.selezpf[k] { state.coord_rows.push((true, k, format!("f{}", k + 1), state.gf.xpf[k] as f64, state.gf.ypf[k] as f64)); } }
                            state.sub_dlg = SubDialogGenerica::ModificaCoord;
                            ui.close_menu();
                        }
                        if n_sf == 1 {
                            let idx_f = state.selezpf.iter().position(|&b| b).unwrap_or(0);
                            ui.separator();
                            if ui.button("Inserisci combinazioni di carico statiche (SLU)").clicked() {
                                // Con i relativi carichi statici
                                state.soll_pf_dlg.soll = state.soll_stpf[idx_f];
                                state.soll_pf_dlg.mode = 0;
                                state.sub_dlg = SubDialogGenerica::Carichi { tipo: 0, npf: idx_f };
                                ui.close_menu();
                            }
                            if ui.button("Inserisci combinazioni di carico sismiche (SLV/SLD)").clicked() {
                                // ed i carichi sismici
                                state.soll_pf_dlg.soll = state.soll_sipf[idx_f];
                                state.soll_pf_dlg.mode = 1;
                                state.sub_dlg = SubDialogGenerica::Carichi { tipo: 1, npf: idx_f };
                                ui.close_menu();
                            }
                            if ui.button("Inserisci combinazioni di carico (SLE per cedimenti)").clicked() {
                                state.soll_pf_dlg.soll = state.soll_slepf[idx_f];
                                state.soll_pf_dlg.mode = 2;
                                state.sub_dlg = SubDialogGenerica::Carichi { tipo: 2, npf: idx_f };
                                ui.close_menu();
                            }
                        }
                    });

                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        ui.add_sized([155.0, 20.0], egui::Label::new(egui::RichText::new(coord_hover).small()));
                        if ui.add_sized([195.0, 23.0], egui::Button::new("Modifica dati fondazione e carichi")).clicked() {
                            result = GenericaDialogResult::Ok;
                        }
                        if ui.add_sized([72.0, 23.0], egui::Button::new(&crate::ui::language::tr("Annulla"))).clicked() {
                            result = GenericaDialogResult::Cancel;
                        }
                    });
                });
                ui.add_space(4.0);

                // COLONNA DESTRA (42 px): Barra verticale comandi vista/selezione (panel2 con icone C#)
                egui::Frame::none().stroke(border).inner_margin(4.0).show(ui, |ui| {
                    ui.vertical(|ui| {
                        ui.set_width(34.0);
                        if csharp_icon_btn(ui, false, "Zoom estensione", "SpZoomEst", include_bytes!("../../../assets/generica/SpZoomEst.Image.png")).clicked() { state.zoom_estensione(435.0, 342.0); }

                        if csharp_icon_btn(ui, state.ctrlform == 15, "Zoom finestra", "SpZoomFin", include_bytes!("../../../assets/generica/SpZoomFin.Image.png")).clicked() {
                            state.ctrlform = 15;
                            state.nn = 0;
                        }

                        // Sezione generale menù
                        if csharp_icon_btn(ui, false, "Zoom precedente", "SpZoomPrec", include_bytes!("../../../assets/generica/SpZoomPrec.Image.png")).clicked() && state.zp[0].magn > 0.0 {
                            state.xg = state.zp[0].xg;
                            state.yg = state.zp[0].yg;
                            state.magn = state.zp[0].magn;
                            for k in 0..4 { state.zp[k] = state.zp[k + 1]; }
                            state.zp[4] = ZoomState::default();
                        }

                        ui.separator();

                        if csharp_icon_btn(ui, state.grid, "Griglia 10 cm (F6)", "SpGrid", include_bytes!("../../../assets/generica/SpGrid.Image.png")).clicked() { state.grid = !state.grid; }

                        if csharp_icon_btn(ui, state.ortho, "Ortho (F8)", "SpOrtho", include_bytes!("../../../assets/generica/SpOrtho.Image.png")).clicked() { state.ortho = !state.ortho; }
                        if icon_btn(ui, state.numv_vis, "Numera vertici e forze", |p, r| {
                            p.text(r.center(), Align2::CENTER_CENTER, "Num", FontId::proportional(10.0), Color32::BLACK);
                        }).clicked() { state.numv_vis = !state.numv_vis; }

                        if csharp_icon_btn(ui, false, "Annulla ultima operazione (Undo)", "SpUndo", include_bytes!("../../../assets/generica/SpUndo.Image.png")).clicked() { state.esegui_undo(); }

                        ui.separator();

                        if csharp_icon_btn(ui, state.ctrlform == 16, "Misura distanza tra entità", "SpDist", include_bytes!("../../../assets/generica/SpDist.Image.png")).clicked() {
                            state.ctrlform = 16;
                            state.nn = 0;
                            state.ins_punto_vis = false;
                            state.ins_dist_vis = true;
                        }

                        ui.separator();

                        if csharp_icon_btn(ui, false, "Seleziona tutto", "SpSelez", include_bytes!("../../../assets/generica/SpSelez.Image.png")).clicked() {
                            // Subito deseleziona il vertice
                            for k in 0..(state.gf.numv.max(0) as usize).min(100) { state.selez[k] = true; }
                            // ed i punti di applicazione forza selezionati
                            for k in 0..(state.gf.numpf.max(0) as usize).min(NMAXFRZ) { state.selezpf[k] = true; }
                        }

                        if csharp_icon_btn(ui, false, "Deseleziona tutto", "SpDeselez", include_bytes!("../../../assets/generica/SpDeselez.Image.png")).clicked() {
                            state.selez = [false; 100];
                            state.selezpf = [false; NMAXFRZ];
                        }
                    });
                });
            });
        });

    // Sotto-dialoghi modali CAD
    match state.sub_dlg {
        SubDialogGenerica::SezRett => {
            egui::Window::new("Sezione rettangolare").collapsible(false).resizable(false).show(ctx, |ui| {
                ui.horizontal(|ui| { ui.label(format!("Larghezza B ({}):", dl)); ui.add(egui::DragValue::new(&mut state.sub_b0).speed(1.0)); });
                ui.horizontal(|ui| { ui.label(format!("Altezza H ({}):", dl)); ui.add(egui::DragValue::new(&mut state.sub_b1).speed(1.0)); });
                ui.horizontal(|ui| {
                    if ui.button("OK").clicked() {
                        let nv = (state.gf.numv.max(0) as usize).min(96);
                        let (w, h) = (state.sub_b0 as f32, state.sub_b1 as f32);
                        state.gf.x[nv] = state.xp; state.gf.y[nv] = state.yp;
                        state.gf.x[nv + 1] = state.xp + w; state.gf.y[nv + 1] = state.yp;
                        state.gf.x[nv + 2] = state.xp + w; state.gf.y[nv + 2] = state.yp + h;
                        state.gf.x[nv + 3] = state.xp; state.gf.y[nv + 3] = state.yp + h;
                        state.gf.numv = (nv + 4) as i32;
                        state.ricalcola_geometria();
                        state.ctrlform = 0; state.ins_punto_vis = false; state.sub_dlg = SubDialogGenerica::None;
                    }
                    // DISATTIVA QUALSIASI COMANDO
                    // Comando COPIA FORZE SELEZIONATE - MouseDown
                    // Comando INSERISCI FORZE SU LINEA - MouseDown
                    // Comando INSERISCI FORZA - MouseDown
                    // Comando CALCOLA DISTANZA - MouseDown
                    // Comando MUOVE VERTICI SELEZIONATI - MouseDown
                    // Comando SCALA CONTORNI - MouseDown
                    // Comando SPECCHIA CONTORNI - MouseDown
                    // Comando RUOTA CONTORNI - MouseDown
                    // Comando AGGIUNGI VERTICE AL CONTORNO - MouseDown
                    // Comando INSERISCI SEZIONE PREDEFINITA - MouseDown
                    // Comando INSERISCI CONTORNO - MouseDown
                    // Comando ZOOM FINESTRA - MouseDown
                    // Click quando ctrlform = 1 chiude la finestra e seleziona i vertici all'interno
                    // Se si preme la rotellina si attiva il pan
                    if ui.button(&crate::ui::language::tr("Annulla")).clicked() { state.ctrlform = 0; state.ins_punto_vis = false; state.sub_dlg = SubDialogGenerica::None; }
                });
            });
        }
        SubDialogGenerica::SezCirc => {
            egui::Window::new("Sezione circolare").collapsible(false).resizable(false).show(ctx, |ui| {
                // Inizializza le giuste unità di misura
                ui.horizontal(|ui| { ui.label(format!("Raggio ({}):", dl)); ui.add(egui::DragValue::new(&mut state.sub_raggio).speed(1.0)); });
                ui.horizontal(|ui| {
                    if ui.button("OK").clicked() {
                        let mut nv = (state.gf.numv.max(0) as usize).min(84);
                        let r = state.sub_raggio as f32;
                        for step in 0..16 {
                            let a = (step as f32) * std::f32::consts::TAU / 16.0;
                            state.gf.x[nv] = state.xp + r * a.sin();
                            state.gf.y[nv] = state.yp + r * a.cos();
                            nv += 1;
                        }
                        state.gf.numv = nv as i32;
                        state.ricalcola_geometria();
                        state.ctrlform = 0; state.ins_punto_vis = false; state.sub_dlg = SubDialogGenerica::None;
                    }
                    if ui.button(&crate::ui::language::tr("Annulla")).clicked() { state.ctrlform = 0; state.ins_punto_vis = false; state.sub_dlg = SubDialogGenerica::None; }
                });
            });
        }
        SubDialogGenerica::Cancella => {
            egui::Window::new("Cancella").collapsible(false).resizable(false).show(ctx, |ui| {
                ui.radio_value(&mut state.sub_modo_entita, 0, "Vertici");
                ui.radio_value(&mut state.sub_modo_entita, 1, "Forze");
                ui.radio_value(&mut state.sub_modo_entita, 2, &crate::ui::language::tr("Tutto"));
                ui.horizontal(|ui| {
                    if ui.button("OK").clicked() {
                        if state.sub_modo_entita == 0 || state.sub_modo_entita == 2 {
                            state.gf.numv = 0; state.gf.x = [0.0; 100]; state.gf.y = [0.0; 100]; state.selez = [false; 100];
                        }
                        if state.sub_modo_entita == 1 || state.sub_modo_entita == 2 {
                            // Infine cancella il contorno selezionato azzerando i dati
                            // Evidenzia punti di applicazione forze
                            // Se il click è su un punto di applicazione forza lo seleziona/deseleziona
                            // UNDO già impostato nella funzione principale
                            state.gf.numpf = 0; state.gf.xpf = [0.0; NMAXFRZ]; state.gf.ypf = [0.0; NMAXFRZ]; state.selezpf = [false; NMAXFRZ];
                        }
                        state.ricalcola_geometria();
                        state.sub_dlg = SubDialogGenerica::None;
                    }
                    if ui.button(&crate::ui::language::tr("Annulla")).clicked() { state.sub_dlg = SubDialogGenerica::None; }
                });
            });
        }
        SubDialogGenerica::InsDelta { i, ip1 } => {
            egui::Window::new("Modifica spigolo").collapsible(false).resizable(false).show(ctx, |ui| {
                // Scopo funzione : visualizza parte della sezione ingrandendola
                // Implementazione: 26/01/2008 CAP 7.0.0.0
                // Autore         : Francesco Coppola
                ui.horizontal(|ui| { ui.label("DeltaX (cm):"); ui.add(egui::DragValue::new(&mut state.sub_dx).speed(1.0)); });
                ui.horizontal(|ui| { ui.label("DeltaY (cm):"); ui.add(egui::DragValue::new(&mut state.sub_dy).speed(1.0)); });
                ui.horizontal(|ui| {
                    if ui.button("OK").clicked() {
                        state.gf.x[ip1] = state.gf.x[i] + (state.sub_dx as f32);
                        state.gf.y[ip1] = state.gf.y[i] + (state.sub_dy as f32);
                        state.ricalcola_geometria();
                        state.sub_dlg = SubDialogGenerica::None;
                    }
                    if ui.button(&crate::ui::language::tr("Annulla")).clicked() { state.sub_dlg = SubDialogGenerica::None; }
                });
            });
        }
        SubDialogGenerica::ModificaCoord => {
            egui::Window::new("Modifica coordinate").collapsible(false).resizable(false).show(ctx, |ui| {
                egui::Grid::new("gen_coord_grid").striped(true).show(ui, |ui| {
                    ui.label("Vrt/Frz"); ui.label("X (cm)"); ui.label("Y (cm)"); ui.end_row();
                    for (_, _, lbl, x, y) in &mut state.coord_rows {
                        ui.label(lbl.as_str());
                        ui.add(egui::DragValue::new(x).speed(1.0));
                        ui.add(egui::DragValue::new(y).speed(1.0));
                        ui.end_row();
                    }
                });
                ui.horizontal(|ui| {
                    if ui.button("OK").clicked() {
                        for &(is_pf, idx, _, x, y) in &state.coord_rows {
                            if is_pf { state.gf.xpf[idx] = x as f32; state.gf.ypf[idx] = y as f32; }
                            else { state.gf.x[idx] = x as f32; state.gf.y[idx] = y as f32; }
                        }
                        state.ricalcola_geometria();
                        state.sub_dlg = SubDialogGenerica::None;
                    }
                    if ui.button(&crate::ui::language::tr("Annulla")).clicked() { state.sub_dlg = SubDialogGenerica::None; }
                });
            });
        }
        SubDialogGenerica::Carichi { tipo, npf } => {
            let mut open_c = true;
            crate::ui::sollecitazioni::show_sollecitazioni_dialog(
                ctx,
                &mut open_c,
                &mut state.soll_pf_dlg,
                &project.unita,
            );
            if !open_c {
                match tipo {
                    // Compatta la struttura dati in modo da non avere righe con tutti 0
                    0 => state.soll_stpf[npf] = state.soll_pf_dlg.soll,
                    1 => state.soll_sipf[npf] = state.soll_pf_dlg.soll,
                    _ => state.soll_slepf[npf] = state.soll_pf_dlg.soll,
                }
                state.sub_dlg = SubDialogGenerica::None;
            }
        }
        _ => {}
    }

    result
}
