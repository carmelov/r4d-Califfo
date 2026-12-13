// src/ui/cedimenti_fox.rs
// Traduzione fedele di CedimentiFoxDialog.cs / CedimentiFoxDialog.Designer.cs

use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, Sense, Shape, Stroke, Vec2};
use crate::constants::*;
use crate::math_engine::{determina_gammafi, pressione_z, Fox};
use crate::models::{CaliffoProject, QLimiteInput, UnitaMisura};

#[derive(Debug, Clone, Default)]
pub struct SezioneReagente {
    pub x: [f64; 6],
    pub y: [f64; 6],
    pub numv: usize,
    pub area: f64,
}

#[derive(Debug, Clone)]
pub struct CedimentiFoxDialog {
    // Legge la combinazione da considerare
    pub numcomb: usize,
    pub ocr: f64,
    pub fi: f64,  // in gradi
    pub a: f64,
    pub k0: f64,
    pub v: f64,
    pub eed: f64, // unità interne
    pub es: f64,  // unità interne
    pub b1: f64,  // unità interne
    pub l1: f64,  // unità interne
    pub reag: usize, // 0=AreaTot, 1=AreaCentr, 2=AreaReag
    pub qpress_meno_lito: bool,
    pub fond_rig: bool,
    pub mostra_descr_fox: bool,
}

impl Default for CedimentiFoxDialog {
    fn default() -> Self {
        Self {
            numcomb: 0,
            ocr: 1.0,
            fi: 25.0,
            a: 0.4226,
            k0: 0.5774,
            v: 0.3660,
            eed: 500.0,
            es: 288.6563,
            b1: 100.0,
            l1: 200.0,
            reag: 0,
            qpress_meno_lito: false,
            fond_rig: false,
            mostra_descr_fox: false,
        }
    }
}

fn get_unit(unita: &[UnitaMisura; 5], idx: usize) -> (f64, String, usize) {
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
        (u.fattU as f64, u.descr.clone(), u.digit.max(0) as usize)
    }
}

//---------------------------------------------------------------------------
/// Determina_sezionereagente(L, B, ex, ey) per rettangolo [0..L] x [0..B]
pub fn determina_sezione_reagente(l: f64, b: f64, ex: f64, ey: f64) -> SezioneReagente {
    let mut sez = SezioneReagente::default();
    if l <= 0.0 || b <= 0.0 {
        return sez;
    }
    let ex_a = ex.abs();
    let ey_a = ey.abs();

    // Punti del rettangolo [0, L] x [0, B] (quadrante compresso in alto a destra)
    let rect = [
        (0.0, 0.0),
        (l, 0.0),
        (l, b),
        (0.0, b),
    ];

    if ex_a <= 1e-9 && ey_a <= 1e-9 {
        for (i, &(px, py)) in rect.iter().enumerate() {
            sez.x[i] = px;
            sez.y[i] = py;
        }
        sez.numv = 4;
        sez.area = l * b;
        return sez;
    }

    // Trova per bisezione la posizione dell'asse neutro con baricentro di compressione in (L/2 + ex_a, B/2 + ey_a)
    let xc_target = 0.5 * l + ex_a.min(0.499 * l);
    let yc_target = 0.5 * b + ey_a.min(0.499 * b);

    // Direzione normale del taglio proporzionale all'eccentricità normalizzata
    let nx = ex_a / (l * l);
    let ny = ey_a / (b * b);
    let norm = (nx * nx + ny * ny).sqrt().max(1e-12);
    let (ux, uy) = (nx / norm, ny / norm);

    let clip_poly = |c_cut: f64| -> Vec<(f64, f64)> {
        let mut poly = rect.to_vec();
        let mut out = Vec::new();
        for i in 0..poly.len() {
            let p1 = poly[i];
            let p2 = poly[(i + 1) % poly.len()];
            let d1 = ux * p1.0 + uy * p1.1 - c_cut;
            let d2 = ux * p2.0 + uy * p2.1 - c_cut;
            if d1 >= 0.0 {
                out.push(p1);
            }
            if (d1 >= 0.0) != (d2 >= 0.0) {
                let t = d1 / (d1 - d2);
                out.push((p1.0 + t * (p2.0 - p1.0), p1.1 + t * (p2.1 - p1.1)));
            }
        }
        poly.clear();
        out
    };

    let poly_props = |poly: &[(f64, f64)]| -> (f64, f64, f64) {
        if poly.len() < 3 {
            return (0.0, 0.5 * l, 0.5 * b);
        }
        let mut a2 = 0.0;
        let mut cx = 0.0;
        let mut cy = 0.0;
        for i in 0..poly.len() {
            let (x1, y1) = poly[i];
            let (x2, y2) = poly[(i + 1) % poly.len()];
            let cross = x1 * y2 - x2 * y1;
            a2 += cross;
            cx += (x1 + x2) * cross;
            cy += (y1 + y2) * cross;
        }
        let area = 0.5 * a2.abs();
        if area <= 1e-12 {
            (0.0, 0.5 * l, 0.5 * b)
        } else {
            (area, cx / (3.0 * a2), cy / (3.0 * a2))
        }
    };

    let c_min = 0.0;
    let c_max = ux * l + uy * b;
    let mut lo = c_min;
    let mut hi = c_max;
    for _ in 0..45 {
        let mid = 0.5 * (lo + hi);
        let poly = clip_poly(mid);
        let (_, cx, cy) = poly_props(&poly);
        let err = ux * (cx - xc_target) + uy * (cy - yc_target);
        if err < 0.0 {
            lo = mid;
        } else {
            hi = mid;
        }
    }

    let final_poly = clip_poly(0.5 * (lo + hi));
    let (area, _, _) = poly_props(&final_poly);
    let nv = final_poly.len().min(6);
    for (i, &(px, py)) in final_poly.iter().take(nv).enumerate() {
        sez.x[i] = px;
        sez.y[i] = py;
    }
    sez.numv = nv;
    sez.area = area.max(0.0);
    sez
}

impl CedimentiFoxDialog {
    pub fn carica_valori_default(&mut self, project: &CaliffoProject) {
        let mut warnings = Vec::new();
        let inp = determina_gammafi(
            QLimiteInput::default(),
            &project.gf.str,
            project.gf.drenata,
            project.gf.Hfond as f64,
            2.0 * (project.gf.Bfond as f64),
            project.soll_sle.approccio,
            &project.m,
            &mut warnings,
        );
        self.ocr = 1.0;
        self.fi = inp.fi * 180.0 / std::f64::consts::PI;
        self.eed = inp.Eed;
        self.aggiorna_da_ocr_o_fi();
        self.aggiorna_dimensioni_reagenti(project);
    }

    pub fn aggiorna_da_ocr_o_fi(&mut self) {
        let fi_rad = self.fi * std::f64::consts::PI / 180.0;
        self.a = fi_rad.sin();
        self.k0 = (1.0 - self.a) * self.ocr.max(0.01).powf(self.a);
        self.v = self.k0 / (1.0 + self.k0);
        self.es = self.eed * (1.0 - self.v - 2.0 * self.v * self.v) / (1.0 - self.v).max(1e-6);
    }

    pub fn aggiorna_da_a(&mut self) {
        let fi_rad = self.fi * std::f64::consts::PI / 180.0;
        self.k0 = (1.0 - fi_rad.sin()) * self.ocr.max(0.01).powf(self.a);
        self.v = self.k0 / (1.0 + self.k0);
        self.es = self.eed * (1.0 - self.v - 2.0 * self.v * self.v) / (1.0 - self.v).max(1e-6);
    }

    pub fn aggiorna_da_k0(&mut self) {
        self.v = self.k0 / (1.0 + self.k0).max(1e-6);
        self.es = self.eed * (1.0 - self.v - 2.0 * self.v * self.v) / (1.0 - self.v).max(1e-6);
    }

    pub fn aggiorna_da_v_o_eed(&mut self) {
        self.es = self.eed * (1.0 - self.v - 2.0 * self.v * self.v) / (1.0 - self.v).max(1e-6);
    }

    pub fn aggiorna_dimensioni_reagenti(&mut self, project: &CaliffoProject) {
        let soll = &project.soll_sle;
        let idx = self.numcomb.min(NMAXCOMB - 1);
        let eta = (project.gf.alfab as f64) * std::f64::consts::PI / 180.0;
        let n_val = ((soll.N[idx] as f64) * eta.cos() + (soll.Vy[idx] as f64) * eta.sin()).abs();
        let mx_val = (soll.Mx[idx] as f64).abs();
        let my_val = (soll.My[idx] as f64).abs();

        let bf = project.gf.Bfond as f64;
        let lf = project.gf.Lfond as f64;

        match self.reag {
            1 => {
                if n_val != 0.0 {
                    self.b1 = (bf - 2.0 * mx_val / n_val).max(0.0);
                    self.l1 = (lf - 2.0 * my_val / n_val).max(0.0);
                } else {
                    self.b1 = bf;
                    self.l1 = lf;
                }
            }
            2 => {
                let sez = if n_val != 0.0 {
                    determina_sezione_reagente(lf, bf, my_val / n_val, mx_val / n_val)
                } else {
                    determina_sezione_reagente(lf, bf, 0.0, 0.0)
                };
                self.b1 = if lf > 0.0 { (sez.area * bf / lf).sqrt() } else { 0.0 };
                self.l1 = if bf > 0.0 { self.b1 * lf / bf } else { 0.0 };
            }
            _ => {
                self.b1 = bf;
                self.l1 = lf;
            }
        }
    }
}
fn draw_fox_pianta(
    ui: &mut egui::Ui,
    state: &CedimentiFoxDialog,
    project: &CaliffoProject,
    n_val: f64,
    mx_val: f64,
    my_val: f64,
) {
    let largh = 212.0_f32;
    let alt = 154.0_f32;
    // Legge l'opzione dell'area e disegna lo schema
    let (resp, p) = ui.allocate_painter(Vec2::new(largh, alt), Sense::hover());
    let ox = resp.rect.left();
    let oy = resp.rect.top();

    let black = Color32::BLACK;
    // disegna fondazione reagente
    let maroon = Color32::from_rgb(128, 0, 0);
    let silver = Color32::from_rgb(192, 192, 192);
    let pink_reag = Color32::from_rgb(240, 206, 200);
    let font = FontId::proportional(10.5);

    // Sfondo bianco arrotondato
    let bg = Rect::from_min_size(Pos2::new(ox, oy), Vec2::new(largh - 1.0, alt - 1.0));
    p.rect_filled(bg, 5.0, Color32::WHITE);
    p.rect_stroke(bg, 5.0, Stroke::new(1.0_f32, black));

    let lf = (project.gf.Lfond as f32).max(1.0);
    let bf = (project.gf.Bfond as f32).max(1.0);
    let mut scala_dis = (largh - 40.0) / lf;
    if scala_dis * bf > alt - 40.0 {
        scala_dis = (alt - 40.0) / bf;
    }

    let cx = ox + largh * 0.5;
    let cy = oy + alt * 0.5;

    // Rettangolo fondazione totale (Silver)
    let r_tot = Rect::from_min_size(
        Pos2::new(cx - lf * 0.5 * scala_dis, cy - bf * 0.5 * scala_dis),
        Vec2::new(lf * scala_dis, bf * scala_dis),
    );
    p.rect_filled(r_tot, 0.0, silver);
    p.rect_stroke(r_tot, 0.0, Stroke::new(2.0_f32, black));

    // Area fondazione reagente (rosa 240,206,200 + bordo Maroon 3px)
    let stroke_reag = Stroke::new(2.5_f32, maroon);
    match state.reag {
        0 => {
            p.rect_filled(r_tot, 0.0, pink_reag);
            p.rect_stroke(r_tot, 0.0, stroke_reag);
        }
        1 => {
            let b1_f = state.b1 as f32;
            let l1_f = state.l1 as f32;
            let r_eff = Rect::from_min_size(
                Pos2::new(cx + (lf * 0.5 - l1_f) * scala_dis, cy + (bf * 0.5 - b1_f) * scala_dis),
                Vec2::new(l1_f * scala_dis, b1_f * scala_dis),
            );
            p.rect_filled(r_eff, 0.0, pink_reag);
            p.rect_stroke(r_eff, 0.0, stroke_reag);
        }
        2 => {
            let sez = if n_val != 0.0 {
                determina_sezione_reagente(lf as f64, bf as f64, my_val / n_val, mx_val / n_val)
            } else {
                determina_sezione_reagente(lf as f64, bf as f64, 0.0, 0.0)
            };
            if sez.numv >= 3 {
                let mut pts = Vec::with_capacity(sez.numv);
                for k in 0..sez.numv {
                    pts.push(Pos2::new(
                        cx - scala_dis * lf * 0.5 + scala_dis * (sez.x[k] as f32),
                        cy + scala_dis * bf * 0.5 - scala_dis * (sez.y[k] as f32),
                    ));
                }
                p.add(Shape::Path(egui::epaint::PathShape {
                    points: pts,
                    closed: true,
                    fill: pink_reag,
                    stroke: stroke_reag.into(),
                }));
            }
        }
        _ => {}
    }

    // Punto di applicazione del carico risultante
    let pt_c = if n_val != 0.0 {
        Pos2::new(
            cx + ((my_val / n_val) as f32) * scala_dis,
            cy - ((mx_val / n_val) as f32) * scala_dis,
        )
    } else {
        Pos2::new(cx, cy)
    };
    p.circle_filled(pt_c, 2.5, pink_reag);
    p.circle_stroke(pt_c, 2.5, Stroke::new(1.5_f32, maroon));

    // Etichette B, L e assi cartesiani X, Y tratteggiati
    p.text(Pos2::new(cx + 3.0 - lf * 0.5 * scala_dis, cy - 12.0), Align2::LEFT_TOP, "B", font.clone(), black);
    p.text(Pos2::new(cx + 3.0, cy + bf * 0.5 * scala_dis - 15.0), Align2::LEFT_TOP, "L", font.clone(), black);
    p.text(Pos2::new(cx - 10.0, oy + 2.0), Align2::LEFT_TOP, "Y", font.clone(), black);
    // Indica con X ed Y gli assi cartesiani
    // Scrive L
    // Scrive B
    p.text(Pos2::new(ox + largh - 15.0, cy + 2.0), Align2::LEFT_TOP, "X", font, black);

    // Assi tratteggiati
    let mut x = ox;
    while x < ox + largh {
        p.line_segment([Pos2::new(x, cy), Pos2::new((x + 3.0).min(ox + largh), cy)], Stroke::new(1.0_f32, black));
        x += 6.0;
    }
    let mut y = oy;
    while y < oy + alt {
        p.line_segment([Pos2::new(cx, y), Pos2::new(cx, (y + 3.0).min(oy + alt))], Stroke::new(1.0_f32, black));
        y += 6.0;
    }
}

fn bold_label(ui: &mut egui::Ui, text: &str) {
    let gal = ui.painter().layout_no_wrap(
        text.to_string(),
        FontId::proportional(11.5),
        Color32::BLACK,
    );
    let (resp, p) = ui.allocate_painter(gal.size(), Sense::hover());
    p.galley(resp.rect.min, gal.clone(), Color32::BLACK);
    p.galley(resp.rect.min + Vec2::new(0.45, 0.0), gal, Color32::BLACK);
}


pub fn show_cedimenti_fox_dialog(
    ctx: &egui::Context,
    open: &mut bool,
    state: &mut CedimentiFoxDialog,
    project: &CaliffoProject,
) {
    let mut chiudi = false;
    let border = Stroke::new(1.0_f32, Color32::from_rgb(128, 128, 128));
    let steel_blue = Color32::from_rgb(176, 196, 222);
    let box_green = Color32::from_rgb(192, 220, 192);
    let box_peach = Color32::from_rgb(246, 214, 198);
    let font_sm = FontId::proportional(11.5);

    let (fl, dl, digl) = get_unit(&project.unita, 0);
    let (ff, fd, fdig) = get_unit(&project.unita, 1);
    let (mf, md, mdig) = get_unit(&project.unita, 2);
    let (fs, ds, digs) = get_unit(&project.unita, 3);

    let soll = &project.soll_sle;
    let n_comb = (soll.numsoll.max(1) as usize).min(NMAXCOMB);
    if state.numcomb >= n_comb {
        state.numcomb = 0;
    }

    let idx = state.numcomb;
    let eta = (project.gf.alfab as f64) * std::f64::consts::PI / 180.0;
    let beta = (project.gf.alfap as f64) * std::f64::consts::PI / 180.0;
    let n_val = ((soll.N[idx] as f64) * eta.cos() + (soll.Vy[idx] as f64) * eta.sin()).abs();
    let mx_val = (soll.Mx[idx] as f64).abs();
    let my_val = (soll.My[idx] as f64).abs();

    let area_cm2 = state.b1 * state.l1;
    let qpress_raw = if area_cm2 > 0.0 { n_val / area_cm2 } else { 0.0 };
    let mut warnings = Vec::new();
    let qlito = pressione_z(
        project.gf.Hfond as f64,
        project.gf.q0 as f64,
        false,
        soll.approccio,
        &project.gf.str,
        project.gf.pfalda as f64,
        &project.m,
        &mut warnings,
    ) * beta.cos();

    let mut qpress_calc = qpress_raw;
    if state.qpress_meno_lito {
        qpress_calc -= qlito;
    }

    let mut deform = if state.es != 0.0 && state.b1 > 0.0 && state.l1 > 0.0 {
        Fox(state.b1, state.l1, project.gf.Hfond as f64, qpress_calc, state.es, state.v)
    } else {
        0.0
    };
    if state.fond_rig {
        deform *= 0.93;
    }

    // Helper per casella read-only colorata (verde chiaro o pesca)
    let ro_box = |ui: &mut egui::Ui, w: f32, bg: Color32, txt: String, bold: bool| {
        let (r, p) = ui.allocate_painter(Vec2::new(w, 20.0), Sense::hover());
        p.rect_filled(r.rect, 0.0, bg);
        p.rect_stroke(r.rect, 0.0, border);
        let f = FontId::proportional(11.5);
        p.text(r.rect.center(), Align2::CENTER_CENTER, &txt, f.clone(), Color32::BLACK);
        if bold {
            p.text(r.rect.center() + Vec2::new(0.5, 0.0), Align2::CENTER_CENTER, &txt, f, Color32::BLACK);
        }
    };

    egui::Window::new("Cedimento elastico (con formula di Fox)")
        .open(open)
        .resizable(false)
        .collapsible(false)
        .fixed_size([728.0, 380.0])
        .show(ctx, |ui| {
            // Riga superiore: CombAttiva + label3 con sollecitazioni SLE
            ui.horizontal(|ui| {
                let mut comb_changed = false;
                egui::ComboBox::from_id_salt("Fox_CombAttiva")
                    .width(130.0)
                    .selected_text(format!("Combinazione {} - SLE", state.numcomb + 1))
                    .show_ui(ui, |ui| {
                        for k in 0..n_comb {
                            if ui.selectable_value(&mut state.numcomb, k, format!("Combinazione {} - SLE", k + 1)).changed() {
                                comb_changed = true;
                            }
                        }
                    });
                if comb_changed {
                    state.aggiorna_dimensioni_reagenti(project);
                }

                ui.add_space(10.0);
                ui.label(format!(
                    "N={:.*} {} - Mx={:.*} {} - My={:.*} {} - Vx={:.*} {} - Vy={:.*} {}",
                    fdig, (soll.N[idx] as f64) * ff, fd,
                    mdig, (soll.Mx[idx] as f64) * mf, md,
                    mdig, (soll.My[idx] as f64) * mf, md,
                    fdig, (soll.Vx[idx] as f64) * ff, fd,
                    fdig, (soll.Vy[idx] as f64) * ff, fd,
                ));
            });

            ui.add_space(4.0);

            ui.horizontal_top(|ui| {
                // COLONNA SINISTRA: groupBox1 ("Parametri di calcolo", LightSteelBlue)
                egui::Frame::none()
                    .fill(steel_blue)
                    .stroke(border)
                    .inner_margin(6.0)
                    .show(ui, |ui| {
                        ui.vertical(|ui| {
                            ui.set_min_size(Vec2::new(212.0, 322.0));
                            ui.set_max_width(212.0);
                            ui.label(egui::RichText::new("Parametri di calcolo").strong());
                            ui.add_space(3.0);

                            macro_rules! param_row {
                                ($lbl:expr, $val:expr, $dig:expr, $scale:expr, $bold:expr, $tip:expr, $on_chg:block) => {{
                                    ui.horizontal(|ui| {
                                        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                                            ui.set_min_width(124.0);
                                            ui.set_max_width(124.0);
                                            ui.label($lbl).on_hover_text($tip);
                                        });
                                        let mut txt = format!("{:.*}", $dig, $val * $scale);
                                        let fnt = if $bold {
                                            FontId::new(11.5, egui::FontFamily::Monospace)
                                        } else {
                                            font_sm.clone()
                                        };
                                        let resp = ui.add_sized(
                                            [78.0, 18.0],
                                            egui::TextEdit::singleline(&mut txt)
                                                .horizontal_align(egui::Align::RIGHT)
                                                .text_color(if $bold { Color32::from_rgb(0, 0, 95) } else { Color32::BLACK })
                                                .font(fnt),
                                        ).on_hover_text($tip);
                                        if resp.changed() {
                                            if let Ok(v) = txt.replace(',', ".").parse::<f64>() {
                                                $val = v / $scale;
                                                $on_chg
                                            }
                                        }
                                    });
                                }};
                            }

                            param_row!("OCR:", state.ocr, 1, 1.0, false, "Fattore di sovraconsolidazione", { state.aggiorna_da_ocr_o_fi(); });
                            param_row!("fi:", state.fi, 1, 1.0, false, "Angolo di attrito interno del terreno", { state.aggiorna_da_ocr_o_fi(); });
                            param_row!("a=sin(fi):", state.a, 3, 1.0, false, "Esponente a", { state.aggiorna_da_a(); });
                            param_row!("k0=(1-sin(fi))·OCR^a:", state.k0, 3, 1.0, false, "Coefficiente di spinta a riposo", { state.aggiorna_da_k0(); });
                            param_row!("v=k0/(1+k0):", state.v, 3, 1.0, true, "Coefficiente di Poisson", { state.aggiorna_da_v_o_eed(); });
                            param_row!(&format!("Eed ({}):", ds), state.eed, digs, fs, false, "Modulo edometrico", { state.aggiorna_da_v_o_eed(); });
                            param_row!("Es=Eed·(1-v-2·v²)/(1-v):", state.es, digs, fs, true, "Modulo di Young", {});

                            ui.add_space(6.0);
                            ui.add(egui::Label::new(egui::RichText::new("I vari parametri sono interdipendenti secondo le varie formule. La variazione manuale di un parametro coinvolge soltanto i parametri successivi.").small()).wrap());
                            ui.add_space(6.0);

                            ui.horizontal(|ui| {
                                ui.add_space(36.0);
                                if ui.add_sized([130.0, 23.0], egui::Button::new("Valori di default")).clicked() {
                                    state.carica_valori_default(project);
                                }
                            });

                            ui.add_space(6.0);
                            ui.add(egui::Label::new(egui::RichText::new("I valori di default sono i valori dei parametri geotecnici di calcolo del terreno equivalente (vedi schermata principale).").small()).wrap());
                        });
                    });

                ui.add_space(6.0);
                // COLONNA DESTRA: Formula + Descrizione Fox + Qpress/Qlito + Checkbox + groupBox2 + Cedim/Chiudi
                ui.vertical(|ui| {
                    ui.set_width(486.0);
                    bold_label(ui, "w=q·(1+v)·(b1·Y1+b2·Y2+b3·Y3+b4·Y4+b5·Y5)/(4·pi·Es·(1-v))");
                    ui.add_space(3.0);

                    if ui.add_sized([185.0, 23.0], egui::Button::new("Descrizione formula di Fox")).clicked() {
                        state.mostra_descr_fox = !state.mostra_descr_fox;
                    }
                    ui.add_space(4.0);

                    ui.horizontal(|ui| {
                        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                            ui.set_min_width(336.0);
                            ui.set_max_width(336.0);
                            ui.label("q: incremento pressione alla quota di imposta fondazione:");
                        });
                        ro_box(ui, 85.0, box_green, format!("{:.*}", digs, qpress_raw * fs), false);
                        ui.label(format!("({})", ds));
                    });
                    ui.horizontal(|ui| {
                        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                            ui.set_min_width(336.0);
                            ui.set_max_width(336.0);
                            ui.label("q0: pressione litostatica alla quota di imposta fondazione:");
                        });
                        ro_box(ui, 85.0, box_green, format!("{:.*}", digs, qlito * fs), false);
                        ui.label(format!("({})", ds));
                    });

                    ui.add_space(2.0);
                    ui.horizontal(|ui| {
                        ui.label("v: coefficiente di Poisson");
                        ui.add_space(24.0);
                        ui.label("Es: modulo di elasticità terreno");
                    });

                    ui.add_space(2.0);
                    ui.checkbox(&mut state.qpress_meno_lito, "Considerare q=N/A-q0 come pressione di contatto nella formula");
                    ui.checkbox(&mut state.fond_rig, "Fondazione rigida (w'=w*0.93)");
                    ui.add_space(4.0);

                    ui.horizontal(|ui| {
                        // groupBox2: Area fondazione (con ui.vertical esplicito!)
                        egui::Frame::none().stroke(border).inner_margin(6.0).show(ui, |ui| {
                            ui.vertical(|ui| {
                                ui.label(egui::RichText::new("Area fondazione").strong());
                                ui.horizontal_top(|ui| {
                                    ui.vertical(|ui| {
                                        ui.set_width(116.0);
                                        if ui.radio_value(&mut state.reag, 0, "Area totale").changed() {
                                            state.aggiorna_dimensioni_reagenti(project);
                                        }
                                        if ui.radio_value(&mut state.reag, 1, "Area efficace").changed() {
                                            state.aggiorna_dimensioni_reagenti(project);
                                        }
                                        if ui.radio_value(&mut state.reag, 2, "Area reagente").changed() {
                                            state.aggiorna_dimensioni_reagenti(project);
                                        }
                                        ui.add_space(4.0);

                                        ui.horizontal(|ui| {
                                            ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                                                ui.set_min_width(54.0);
                                                ui.set_max_width(54.0);
                                                ui.label(format!("B ({}):", dl));
                                            });
                                            let mut tb = format!("{:.*}", digl, state.b1 * fl);
                                            if ui.add_sized([58.0, 18.0], egui::TextEdit::singleline(&mut tb).horizontal_align(egui::Align::RIGHT).font(font_sm.clone())).changed() {
                                                if let Ok(v) = tb.replace(',', ".").parse::<f64>() { state.b1 = (v / fl).max(0.0); }
                                            }
                                        });
                                        ui.horizontal(|ui| {
                                            ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                                                ui.set_min_width(54.0);
                                                ui.set_max_width(54.0);
                                                ui.label(format!("L ({}):", dl));
                                            });
                                            let mut tl = format!("{:.*}", digl, state.l1 * fl);
                                            if ui.add_sized([58.0, 18.0], egui::TextEdit::singleline(&mut tl).horizontal_align(egui::Align::RIGHT).font(font_sm.clone())).changed() {
                                                if let Ok(v) = tl.replace(',', ".").parse::<f64>() { state.l1 = (v / fl).max(0.0); }
                                            }
                                        });
                                        ui.horizontal(|ui| {
                                            ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                                                ui.set_min_width(54.0);
                                                ui.set_max_width(54.0);
                                                ui.label("Area (m²):");
                                            });
                                            ro_box(ui, 58.0, box_green, format!("{:.2}", state.b1 * state.l1 / 10000.0), false);
                                        });
                                    });

                                    draw_fox_pianta(ui, state, project, n_val, mx_val, my_val);
                                });
                            });
                        });

                        ui.add_space(6.0);

                        // Cedimento (mm) + pulsante Chiudi a destra (in basso, allineati al C#)
                        ui.vertical(|ui| {
                            ui.add_space(86.0);
                            bold_label(ui, "Cedimento (mm):");
                            // Scrive il risultato nella finestra
                            ro_box(ui, 102.0, box_peach, format!("{:.2}", deform * 10.0), true);
                            ui.add_space(10.0);
                            if ui.add_sized([102.0, 24.0], egui::Button::new(&crate::ui::language::tr("Chiudi"))).clicked() {
                                chiudi = true;
                            }
                        });
                    });
                });
            });
        });

    crate::ui::descr_fox::show_descr_fox_dialog(ctx, &mut state.mostra_descr_fox);
    if false {
        egui::Window::new("Formula di Fox (1948)")
            .collapsible(false)
            .resizable(false)
            .default_width(440.0)
            .show(ctx, |ui| {
                ui.add(egui::Label::new("Il metodo di Fox (1948) valuta il cedimento elastico medio di una fondazione rettangolare flessibile di dimensioni B x L posta alla approfondimento D all'interno di un semispazio elastico omogeneo ed isotropo caratterizzato dai parametri E (modulo di Young) e ν (coefficiente di Poisson).\n\nNel caso di fondazione rigida il cedimento medio viene ridotto mediante il fattore 0.93.").wrap());
                ui.add_space(6.0);
                if ui.button("OK").clicked() {
                    state.mostra_descr_fox = false;
                }
            });
    }

    if chiudi {
        *open = false;
    }
}
