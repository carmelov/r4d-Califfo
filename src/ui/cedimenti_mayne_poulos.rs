// src/ui/cedimenti_mayne_poulos.rs
// Calcolo e interfaccia per il cedimento elastico con metodo di Mayne & Poulos (1999)

use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, Sense, Shape, Stroke, Vec2};
use crate::constants::NMAXCOMB;
use crate::math_engine::{determina_gammafi, pressione_z, MaynePoulos};
use crate::models::{CaliffoProject, QLimiteInput, UnitaMisura};
use crate::ui::cedimenti_fox::determina_sezione_reagente;

#[derive(Debug, Clone)]
pub struct CedimentiMaynePoulosDialog {
    pub numcomb: usize,
    pub ocr: f64,
    pub fi: f64,
    pub a: f64,
    pub k0: f64,
    pub v: f64,
    pub eed: f64,
    pub e0: f64,
    pub k_grad: f64,
    pub h_strato: f64,
    pub strato_rigido: bool,
    pub rigidezza_mode: usize,
    pub e_fond: f64,
    pub t_fond: f64,
    pub b1: f64,
    pub l1: f64,
    pub reag: usize,
    pub qpress_meno_lito: bool,
    pub mostra_descr: bool,
}

impl Default for CedimentiMaynePoulosDialog {
    fn default() -> Self {
        Self {
            numcomb: 0,
            ocr: 1.0,
            fi: 25.0,
            a: 0.4226,
            k0: 0.5774,
            v: 0.3660,
            eed: 500.0,
            e0: 288.6563,
            k_grad: 0.0,
            h_strato: 0.0,
            strato_rigido: false,
            rigidezza_mode: 1,
            e_fond: 300_000.0,
            t_fond: 50.0,
            b1: 100.0,
            l1: 200.0,
            reag: 0,
            qpress_meno_lito: false,
            mostra_descr: false,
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

impl CedimentiMaynePoulosDialog {
    pub fn ricalcola_k0(&mut self) {
        let sin_fi = self.fi.to_radians().sin();
        self.a = sin_fi;
        self.k0 = (1.0 - sin_fi) * self.ocr.max(0.01).powf(self.a);
    }

    pub fn ricalcola_v(&mut self) {
        let k = self.k0.max(0.0);
        self.v = k / (1.0 + k);
    }

    pub fn ricalcola_e0(&mut self) {
        let v = self.v.clamp(0.0, 0.499);
        self.e0 = self.eed * (1.0 + v) * (1.0 - 2.0 * v) / (1.0 - v);
    }

    pub fn ricalcola_tutto_elastico(&mut self) {
        self.ricalcola_k0();
        self.ricalcola_v();
        self.ricalcola_e0();
    }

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
        self.fi = inp.fi.to_degrees();
        if self.fi <= 0.0 { self.fi = 25.0; }
        self.eed = if inp.Eed > 0.0 { inp.Eed } else { 500.0 };
        self.k_grad = 0.0;
        self.t_fond = (project.gf.Hfond as f64).max(20.0);

        let mut sp_tot = 0.0_f64;
        let nstr = (project.gf.str.nstrati.max(0) as usize).min(5);
        for i in 0..nstr {
            let h_i = project.gf.str.h[i] as f64;
            if h_i > 0.0 { sp_tot += h_i; }
        }
        if sp_tot > project.gf.Hfond as f64 {
            self.h_strato = sp_tot - project.gf.Hfond as f64;
        }
        self.ricalcola_tutto_elastico();
        self.aggiorna_dimensioni_reagenti(project);
    }

    pub fn aggiorna_dimensioni_reagenti(&mut self, project: &CaliffoProject) {
        let soll = &project.soll_sle;
        let idx = self.numcomb.min(NMAXCOMB - 1);
        let eta = (project.gf.alfab as f64).to_radians();
        let n_val = ((soll.N[idx] as f64) * eta.cos() + (soll.Vy[idx] as f64) * eta.sin()).abs();
        let mx_val = (soll.Mx[idx] as f64).abs();
        let my_val = (soll.My[idx] as f64).abs();
        let (bf, lf) = (project.gf.Bfond as f64, project.gf.Lfond as f64);

        match self.reag {
            1 => {
                if n_val > 1e-9 {
                    self.b1 = (bf - 2.0 * mx_val / n_val).max(1.0);
                    self.l1 = (lf - 2.0 * my_val / n_val).max(1.0);
                } else {
                    self.b1 = bf;
                    self.l1 = lf;
                }
            }
            2 => {
                let sez = if n_val > 1e-9 {
                    determina_sezione_reagente(lf, bf, my_val / n_val, mx_val / n_val)
                } else {
                    determina_sezione_reagente(lf, bf, 0.0, 0.0)
                };
                self.b1 = if lf > 0.0 { (sez.area * bf / lf).sqrt().max(1.0) } else { bf };
                self.l1 = if bf > 0.0 { (self.b1 * lf / bf).max(1.0) } else { lf };
            }
            _ => {
                self.b1 = bf;
                self.l1 = lf;
            }
        }
    }
}

fn draw_mp_pianta(
    ui: &mut egui::Ui,
    state: &CedimentiMaynePoulosDialog,
    project: &CaliffoProject,
    n_val: f64,
    mx_val: f64,
    my_val: f64,
) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(315.0, 178.0), Sense::hover());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 0.0, Color32::WHITE);
    painter.rect_stroke(rect, 0.0, Stroke::new(1.0_f32, Color32::from_rgb(130, 130, 130)));

    let bf = (project.gf.Bfond as f64).max(1.0);
    let lf = (project.gf.Lfond as f64).max(1.0);
    let pad = 22.0_f32;
    let sc = ((rect.width() - 2.0 * pad) / lf as f32).min((rect.height() - 2.0 * pad) / bf as f32).max(0.01);
    let (w_px, h_px) = (lf as f32 * sc, bf as f32 * sc);
    let (cx, cy) = (rect.center().x, rect.center().y);
    let r_fond = Rect::from_center_size(Pos2::new(cx, cy), Vec2::new(w_px, h_px));

    let (ex, ey) = if n_val.abs() > 1e-9 { (my_val / n_val, mx_val / n_val) } else { (0.0, 0.0) };
    let sez = determina_sezione_reagente(lf, bf, ex, ey);
    if sez.numv >= 3 {
        let sx_sign = if ex >= 0.0 { 1.0 } else { -1.0 };
        let sy_sign = if ey >= 0.0 { 1.0 } else { -1.0 };
        let pts: Vec<Pos2> = (0..sez.numv)
            .map(|i| Pos2::new(cx + ((sez.x[i] - 0.5 * lf) * sx_sign) as f32 * sc, cy - ((sez.y[i] - 0.5 * bf) * sy_sign) as f32 * sc))
            .collect();
        painter.add(Shape::convex_polygon(pts, Color32::from_rgb(245, 210, 200), Stroke::new(1.0_f32, Color32::from_rgb(200, 90, 70))));
    }

    if state.reag > 0 {
        let rw = (state.l1 as f32 * sc).min(w_px);
        let rh = (state.b1 as f32 * sc).min(h_px);
        let rx = if ex >= 0.0 { r_fond.right() - rw } else { r_fond.left() };
        let ry = if ey >= 0.0 { r_fond.top() } else { r_fond.bottom() - rh };
        painter.rect_stroke(Rect::from_min_size(Pos2::new(rx, ry), Vec2::new(rw, rh)), 0.0, Stroke::new(1.2_f32, Color32::from_rgb(30, 110, 200)));
    }

    painter.rect_stroke(r_fond, 0.0, Stroke::new(1.5_f32, Color32::BLACK));
    painter.line_segment([Pos2::new(cx - w_px * 0.5 - 10.0, cy), Pos2::new(cx + w_px * 0.5 + 10.0, cy)], Stroke::new(0.8_f32, Color32::from_rgb(120, 120, 120)));
    painter.line_segment([Pos2::new(cx, cy - h_px * 0.5 - 10.0), Pos2::new(cx, cy + h_px * 0.5 + 10.0)], Stroke::new(0.8_f32, Color32::from_rgb(120, 120, 120)));

    let p_cx = cx + (ex.clamp(-0.5 * lf, 0.5 * lf) as f32) * sc;
    let p_cy = cy - (ey.clamp(-0.5 * bf, 0.5 * bf) as f32) * sc;
    painter.circle_filled(Pos2::new(p_cx, p_cy), 3.2, Color32::from_rgb(210, 30, 30));
    painter.text(Pos2::new(rect.left() + 6.0, rect.top() + 4.0), Align2::LEFT_TOP, "Impronta reagente (Mayne & Poulos)", FontId::proportional(10.0), Color32::DARK_GRAY);
}

pub fn show_cedimenti_mayne_poulos_dialog(
    ctx: &egui::Context,
    open: &mut bool,
    state: &mut CedimentiMaynePoulosDialog,
    project: &CaliffoProject,
) {
    if !*open { return; }

    let (fl, ul, digl) = get_unit(&project.unita, 0);
    let (ff, uf, digf) = get_unit(&project.unita, 1);
    let (fp, up, digp) = get_unit(&project.unita, 3);
    let (fg, ug) = (fp / fl, format!("{}/{}", up, ul));

    let soll = &project.soll_sle;
    let n_comb = (soll.numsoll.max(0) as usize).min(NMAXCOMB);
    if state.numcomb >= n_comb { state.numcomb = 0; }
    let idx = state.numcomb;

    let eta = (project.gf.alfab as f64).to_radians();
    let beta = (project.gf.alfap as f64).to_radians();
    let n_val = if n_comb > 0 { ((soll.N[idx] as f64) * eta.cos() + (soll.Vy[idx] as f64) * eta.sin()).abs() } else { 0.0 };
    let mx_val = if n_comb > 0 { (soll.Mx[idx] as f64).abs() } else { 0.0 };
    let my_val = if n_comb > 0 { (soll.My[idx] as f64).abs() } else { 0.0 };
    let comb_nome = if n_comb > 0 {
        format!("Comb. SLE {}", idx + 1)
    } else {
        "Nessuna combinazione SLE".to_string()
    };

    let area_cm2 = (state.b1 * state.l1).max(1e-6);
    let qpress = n_val / area_cm2;
    let mut warnings = Vec::new();
    let qlito = pressione_z(
        project.gf.Hfond as f64, project.gf.q0 as f64, false, soll.approccio,
        &project.gf.str, project.gf.pfalda as f64, &project.m, &mut warnings,
    ) * beta.cos();

    let qpress_calc = if state.qpress_meno_lito { (qpress - qlito).max(0.0) } else { qpress };
    let h_eff = if state.strato_rigido { state.h_strato } else { 0.0 };
    let res = MaynePoulos(state.b1, state.l1, project.gf.Hfond as f64, qpress_calc, state.e0, state.k_grad, state.v, h_eff, state.rigidezza_mode, state.e_fond, state.t_fond);

    let border = Stroke::new(1.0_f32, Color32::from_rgb(130, 130, 130));
    let f_lbl = FontId::proportional(11.0);
    let (mut close_clicked, mut win_open) = (false, *open);

    egui::Window::new("Cedimento elastico (formula di Mayne & Poulos, 1999)")
        .open(&mut win_open).resizable(false).collapsible(false).default_size([740.0, 455.0])
        .show(ctx, |ui| {
            let vis = ui.visuals_mut();
            vis.widgets.inactive.weak_bg_fill = Color32::from_rgb(242, 242, 242);
            vis.widgets.inactive.bg_stroke = border;

            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("Combinazione SLE attiva:").font(f_lbl.clone()));
                egui::ComboBox::from_id_salt("MP_CombAttiva").width(230.0).selected_text(&comb_nome).show_ui(ui, |ui| {
                    for i in 0..n_comb.max(1) {
                        let lbl = if i < n_comb { format!("Comb. SLE {}", i + 1) } else { "Nessuna combinazione SLE".to_string() };
                        if ui.selectable_value(&mut state.numcomb, i, lbl).changed() { state.aggiorna_dimensioni_reagenti(project); }
                    }
                });
                ui.add_space(16.0);
                ui.label(egui::RichText::new(format!("(N = {:.*} {})", digf, n_val * ff, uf)).small().color(Color32::DARK_GRAY));
            });

            ui.add_space(4.0);
            ui.columns(2, |cols| {
                cols[0].group(|ui| {
                    ui.label(egui::RichText::new("Parametri elastici terreno E(z) = E₀ + k·z").strong().font(f_lbl.clone()));
                    egui::Grid::new("mp_soil_grid").num_columns(3).spacing([8.0, 3.0]).show(ui, |ui| {
                        ui.label("OCR:");
                        if ui.add(egui::DragValue::new(&mut state.ocr).speed(0.05).range(0.5..=20.0).fixed_decimals(2)).changed() { state.ricalcola_tutto_elastico(); }
                        ui.label("-"); ui.end_row();
                        ui.label("Angolo attrito φ:");
                        if ui.add(egui::DragValue::new(&mut state.fi).speed(0.1).range(0.0..=50.0).fixed_decimals(2)).changed() { state.ricalcola_tutto_elastico(); }
                        ui.label("°"); ui.end_row();
                        ui.label("Poisson ν:");
                        if ui.add(egui::DragValue::new(&mut state.v).speed(0.005).range(0.0..=0.495).fixed_decimals(4)).changed() { state.ricalcola_e0(); }
                        ui.label("-"); ui.end_row();
                        ui.label("Modulo edometrico Eed:");
                        let mut eed_u = state.eed * fp;
                        if ui.add(egui::DragValue::new(&mut eed_u).speed(100.0).range(1.0..=1e8).fixed_decimals(digp)).changed() { state.eed = eed_u / fp; state.ricalcola_e0(); }
                        ui.label(&up); ui.end_row();
                        ui.label("Modulo E₀ (piano posa):");
                        let mut e0_u = state.e0 * fp;
                        if ui.add(egui::DragValue::new(&mut e0_u).speed(100.0).range(1.0..=1e8).fixed_decimals(digp)).changed() { state.e0 = e0_u / fp; }
                        ui.label(&up); ui.end_row();
                        ui.label("Gradiente k = dE/dz:");
                        let mut k_u = state.k_grad * fg;
                        if ui.add(egui::DragValue::new(&mut k_u).speed(50.0).range(0.0..=1e8).fixed_decimals(2)).changed() { state.k_grad = (k_u / fg).max(0.0); }
                        ui.label(&ug); ui.end_row();
                    });
                    if ui.button("Ricalcola valori default dal terreno").clicked() { state.carica_valori_default(project); }
                });

                cols[0].add_space(4.0);
                cols[0].group(|ui| {
                    ui.label(egui::RichText::new("Rigidezza fondazione & Banco rigido").strong().font(f_lbl.clone()));
                    ui.horizontal(|ui| {
                        ui.radio_value(&mut state.rigidezza_mode, 0, "Flessibile");
                        ui.radio_value(&mut state.rigidezza_mode, 1, "Rigida");
                        ui.radio_value(&mut state.rigidezza_mode, 2, "Finita (t, Efond)");
                    });
                    if state.rigidezza_mode == 2 {
                        egui::Grid::new("mp_rig_grid").num_columns(3).spacing([8.0, 3.0]).show(ui, |ui| {
                            ui.label("Spessore t:");
                            let mut t_u = state.t_fond * fl;
                            if ui.add(egui::DragValue::new(&mut t_u).speed(0.05).range(0.01..=50.0).fixed_decimals(digl)).changed() { state.t_fond = t_u / fl; }
                            ui.label(&ul); ui.end_row();
                            ui.label("Modulo Efond:");
                            let mut ef_u = state.e_fond * fp;
                            if ui.add(egui::DragValue::new(&mut ef_u).speed(10000.0).range(100.0..=1e9).fixed_decimals(0)).changed() { state.e_fond = ef_u / fp; }
                            ui.label(&up); ui.end_row();
                        });
                    }
                    ui.separator();
                    ui.checkbox(&mut state.strato_rigido, "Presenza di banco rigido a profondità H");
                    if state.strato_rigido {
                        ui.horizontal(|ui| {
                            ui.label("Spessore strato H:");
                            let mut h_u = state.h_strato * fl;
                            if ui.add(egui::DragValue::new(&mut h_u).speed(0.1).range(0.05..=500.0).fixed_decimals(digl)).changed() { state.h_strato = h_u / fl; }
                            ui.label(&ul);
                        });
                    }
                });

                cols[1].group(|ui| {
                    if ui.button("Descrizione formula di Mayne & Poulos").clicked() { state.mostra_descr = !state.mostra_descr; }
                    ui.label(egui::RichText::new("Area di calcolo:").small());
                    ui.horizontal(|ui| {
                        if ui.radio_value(&mut state.reag, 0, "Totale").changed() { state.aggiorna_dimensioni_reagenti(project); }
                        if ui.radio_value(&mut state.reag, 1, "Centrata").changed() { state.aggiorna_dimensioni_reagenti(project); }
                        if ui.radio_value(&mut state.reag, 2, "Reagente").changed() { state.aggiorna_dimensioni_reagenti(project); }
                    });
                    ui.label(egui::RichText::new(format!("B' = {:.*} {}, L' = {:.*} {}, deq = {:.*} {}", digl, state.b1 * fl, ul, digl, state.l1 * fl, ul, digl, res.d_eq * fl, ul)).small());
                    ui.checkbox(&mut state.qpress_meno_lito, "Sottrai pressione litostatica (qnet = q - σv0)");
                    ui.label(egui::RichText::new(format!("q = {:.*} {} | σv0 = {:.*} {} | qnet = {:.*} {}", digp, qpress * fp, up, digp, qlito * fp, up, digp, qpress_calc * fp, up)).small());
                    ui.add_space(4.0);
                    draw_mp_pianta(ui, state, project, n_val, mx_val, my_val);
                });

                cols[1].add_space(4.0);
                cols[1].group(|ui| {
                    ui.label(egui::RichText::new(format!("Fattori: IG = {:.4} | IF = {:.4} | IE = {:.4}{}", res.i_g, res.i_f, res.i_e, if res.k_f.is_finite() && state.rigidezza_mode == 2 { format!(" (KF = {:.2})", res.k_f) } else { String::new() })).small());
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new("Cedimento elastico w:").strong().size(13.0));
                        ui.label(egui::RichText::new(format!("{:.*} {} ({:.2} mm)", digl + 2, res.w * fl, ul, res.w * 10.0)).strong().size(14.0).color(Color32::from_rgb(0, 70, 160)));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.add_sized([75.0, 24.0], egui::Button::new("Chiudi")).clicked() { close_clicked = true; }
                        });
                    });
                });
            });
        });

    if state.mostra_descr {
        let mut d_open = state.mostra_descr;
        egui::Window::new("Formula di Mayne & Poulos (1999)")
            .open(&mut d_open).resizable(false).collapsible(false).default_size([520.0, 290.0])
            .show(ctx, |ui| {
                ui.add(egui::Label::new("Mayne & Poulos (1999) — ASCE J. Geotech. Geoenviron. Eng., Vol. 125, No. 6:\n\nw = (q_net · d_eq · I_G · I_F · I_E / E₀) · (1 - ν²)\n\n• d_eq = √(4 · B' · L' / π): diametro equivalente;\n• I_G: fattore di Gibson per E(z) = E₀ + k·z e banco rigido a profondità H;\n• I_F = π/4 + 1/(4.6 + 10·K_F): fattore di rigidezza fondazione;\n• I_E: fattore di approfondimento del piano di posa D.").wrap());
                ui.add_space(8.0);
                if ui.button("Chiudi").clicked() { state.mostra_descr = false; }
            });
        state.mostra_descr = d_open;
    }

    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) { close_clicked = true; }
    *open = win_open && !close_clicked;
}
