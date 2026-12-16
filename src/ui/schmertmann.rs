// src/ui/schmertmann.rs
// Calcolo del cedimento in terreni a grana grossa con il metodo di Schmertmann, Hartman & Brown (1978)
// w = C1 * C2 * dq * sum(Iz_i / Es_i * dz_i)

use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, Sense, Stroke, Vec2};
use crate::constants::NMAXCOMB;
use crate::math_engine::pressione_z;
use crate::models::{CaliffoProject, UnitaMisura};
use crate::ui::cedimenti_fox::determina_sezione_reagente;

#[derive(Debug, Clone)]
pub struct SchmertmannDialog {
    pub numcomb: usize,
    pub reag: usize,          // 0 = Totale, 1 = Centrata, 2 = Reagente
    pub tempo_anni: f64,      // Tempo per fattore C2 (default 0.1 anni => C2 = 1.0)
    pub usa_qc_cpt: bool,     // false = usa Es per strato; true = calcola Es = alpha_cpt * qc
    pub alpha_cpt_auto: bool, // true = 2.5 quadrata .. 3.5 nastriforme (Schmertmann 1978)
    pub alpha_cpt: f64,
    pub qc_strati: [f64; 5],  // resistenza punta CPT qc (stesse unità interne di pressione: kg/cm²)
    pub es_strati: [f64; 5],  // modulo elastico Es per strato (kg/cm²)
    pub b1: f64,
    pub l1: f64,
}

impl Default for SchmertmannDialog {
    fn default() -> Self {
        Self {
            numcomb: 0,
            reag: 0,
            tempo_anni: 0.1,
            usa_qc_cpt: false,
            alpha_cpt_auto: true,
            alpha_cpt: 2.5,
            qc_strati: [100.0; 5],
            es_strati: [250.0; 5],
            b1: 100.0,
            l1: 200.0,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct PuntoProfiloSchmertmann {
    pub z_dal_piano_fond_cm: f64,
    pub iz: f64,
    pub es: f64,
    pub dw_cum_cm: f64,
}

#[derive(Debug, Clone, Default)]
pub struct RisultatoSchmertmann {
    pub b_eff: f64,
    pub l_eff: f64,
    pub l_su_b: f64,
    pub q_lorda: f64,
    pub sig_v0_d: f64,
    pub dq_netta: f64,
    pub sig_vp: f64,
    pub iz0: f64,
    pub izp: f64,
    pub zp_cm: f64,
    pub zmax_cm: f64,
    pub c1: f64,
    pub c2: f64,
    pub w_tot_cm: f64,
    pub profilo: Vec<PuntoProfiloSchmertmann>,
}

/// Interpolazione geometrica di Iz0, zp/B' e zmax/B' secondo Schmertmann, Hartman & Brown (1978)
pub fn parametri_geometrici_schmertmann(l_over_b: f64) -> (f64, f64, f64) {
    let r = l_over_b.clamp(1.0, 10.0);
    let t = (r - 1.0) / 9.0; // 0 per quadrata (L/B=1), 1 per nastriforme (L/B>=10)
    let iz0 = 0.1 + 0.1 * t;
    let zp_su_b = 0.5 + 0.5 * t;
    let zmax_su_b = 2.0 + 2.0 * t;
    (iz0, zp_su_b, zmax_su_b)
}

pub fn iz_schmertmann(z_rel: f64, iz0: f64, izp: f64, zp: f64, zmax: f64) -> f64 {
    if z_rel < 0.0 || z_rel > zmax {
        0.0
    } else if z_rel <= zp {
        iz0 + (izp - iz0) * (z_rel / zp.max(1e-6))
    } else {
        izp * ((zmax - z_rel) / (zmax - zp).max(1e-6))
    }
}

impl SchmertmannDialog {
    pub fn carica_da_progetto(&mut self, project: &CaliffoProject) {
        self.aggiorna_dimensioni_reagenti(project);
        for k in 0..5 {
            let nu = (project.gf.str.ni[k] as f64).clamp(0.0, 0.49);
            let es_p = project.gf.str.Es[k] as f64;
            let eed_p = project.gf.str.Eed[k] as f64;
            let es = if es_p > 1e-6 { es_p } else if eed_p > 1e-6 { eed_p * (1.0 + nu) * (1.0 - 2.0 * nu) / (1.0 - nu) } else { 250.0 };
            self.es_strati[k] = es;
            let alpha = self.alpha_ef();
            self.qc_strati[k] = if alpha > 0.0 { es / alpha } else { es / 2.5 };
        }
    }

    pub fn alpha_ef(&self) -> f64 {
        if self.alpha_cpt_auto {
            let r = (self.l1.max(self.b1) / self.b1.min(self.l1).max(1.0)).clamp(1.0, 10.0);
            2.5 + ((r - 1.0) / 9.0) * 1.0
        } else {
            self.alpha_cpt.max(0.1)
        }
    }

    pub fn aggiorna_dimensioni_reagenti(&mut self, project: &CaliffoProject) {
        let soll = &project.soll_sle;
        let idx = self.numcomb.min(NMAXCOMB - 1);
        let eta = (project.gf.alfab as f64).to_radians();
        let n_val = ((soll.N[idx] as f64) * eta.cos() + (soll.Vy[idx] as f64) * eta.sin()).abs();
        let (mx_val, my_val) = ((soll.Mx[idx] as f64).abs(), (soll.My[idx] as f64).abs());
        let (bf, lf) = (project.gf.Bfond as f64, project.gf.Lfond as f64);
        match self.reag {
            1 if n_val > 1e-9 => { self.b1 = (bf - 2.0 * mx_val / n_val).max(1.0); self.l1 = (lf - 2.0 * my_val / n_val).max(1.0); }
            2 => {
                let sez = if n_val > 1e-9 { determina_sezione_reagente(lf, bf, my_val / n_val, mx_val / n_val) } else { determina_sezione_reagente(lf, bf, 0.0, 0.0) };
                self.b1 = if lf > 0.0 { (sez.area * bf / lf).sqrt().max(1.0) } else { bf };
                self.l1 = if bf > 0.0 { (self.b1 * lf / bf).max(1.0) } else { lf };
            }
            _ => { self.b1 = bf; self.l1 = lf; }
        }
    }

    pub fn calcola(&self, project: &CaliffoProject) -> RisultatoSchmertmann {
        let soll = &project.soll_sle;
        let idx = self.numcomb.min(NMAXCOMB - 1);
        let (eta, beta) = ((project.gf.alfab as f64).to_radians(), (project.gf.alfap as f64).to_radians());
        let n_val = ((soll.N[idx] as f64) * eta.cos() + (soll.Vy[idx] as f64) * eta.sin()).abs();
        let (b1, l1) = (self.b1.max(1.0), self.l1.max(1.0));
        let (b_min, l_max) = (b1.min(l1), l1.max(b1));
        let l_su_b = (l_max / b_min).max(1.0);
        let mut warn = Vec::new();
        let hfond = (project.gf.Hfond as f64).max(0.0);
        let sig_v0_d = pressione_z(hfond, project.gf.q0 as f64, false, soll.approccio, &project.gf.str, project.gf.pfalda as f64, &project.m, &mut warn) * beta.cos();
        let q_lorda = n_val / (b1 * l1);
        let dq_netta = (q_lorda - sig_v0_d).max(0.0);
        let (iz0, zp_su_b, zmax_su_b) = parametri_geometrici_schmertmann(l_su_b);
        let (zp_cm, zmax_cm) = (zp_su_b * b_min, zmax_su_b * b_min);
        let sig_vp = pressione_z(hfond + zp_cm, project.gf.q0 as f64, false, soll.approccio, &project.gf.str, project.gf.pfalda as f64, &project.m, &mut warn).max(1e-4);
        let izp = 0.5 + 0.1 * (dq_netta / sig_vp).sqrt();
        let c1 = if dq_netta > 1e-9 { (1.0 - 0.5 * (sig_v0_d / dq_netta)).clamp(0.5, 1.0) } else { 1.0 };
        let c2 = 1.0 + 0.2 * (self.tempo_anni.max(0.1) / 0.1).log10();
        let n_step = 80usize;
        let dz = zmax_cm / (n_step as f64);
        let alpha = self.alpha_ef();
        let mut w_cum = 0.0;
        let mut profilo = Vec::with_capacity(n_step + 1);
        profilo.push(PuntoProfiloSchmertmann { z_dal_piano_fond_cm: 0.0, iz: iz0, es: self.es_strati[0].max(1.0), dw_cum_cm: 0.0 });
        for step in 0..n_step {
            let z_rel_mid = (step as f64 + 0.5) * dz;
            let z_abs = hfond + z_rel_mid;
            let iz = iz_schmertmann(z_rel_mid, iz0, izp, zp_cm, zmax_cm);
            let (mut h_cum, mut idx_s) = (0.0, 0usize);
            for k in 0..(project.gf.str.nstrati as usize) { h_cum += project.gf.str.h[k] as f64; idx_s = k; if z_abs <= h_cum { break; } }
            let es = if self.usa_qc_cpt { (alpha * self.qc_strati[idx_s]).max(1.0) } else { self.es_strati[idx_s].max(1.0) };
            w_cum += c1 * c2 * dq_netta * (iz / es) * dz;
            let z_next = (step as f64 + 1.0) * dz;
            profilo.push(PuntoProfiloSchmertmann { z_dal_piano_fond_cm: z_next, iz: iz_schmertmann(z_next, iz0, izp, zp_cm, zmax_cm), es, dw_cum_cm: w_cum });
        }
        RisultatoSchmertmann { b_eff: b1, l_eff: l1, l_su_b, q_lorda, sig_v0_d, dq_netta, sig_vp, iz0, izp, zp_cm, zmax_cm, c1, c2, w_tot_cm: w_cum, profilo }
    }
}

fn get_unit(unita: &[UnitaMisura; 5], idx: usize) -> (f64, String, usize) {
    let u = &unita[idx];
    let def = match idx { 1 => (0.01, "kN", 2), 2 => (0.0001, "kN·m", 2), 3 => (100.0, "kPa", 2), _ => (0.01, "m", 2) };
    if u.descr.is_empty() || u.fattU <= 0.0 { (def.0, def.1.to_string(), def.2) } else { (u.fattU as f64, u.descr.clone(), u.digit.max(0) as usize) }
}

pub fn show_schmertmann_dialog(ctx: &egui::Context, open: &mut bool, state: &mut SchmertmannDialog, project: &CaliffoProject) {
    if !*open { return; }
    let (fl, ul, digl) = get_unit(&project.unita, 0);
    let (fp, up, digp) = get_unit(&project.unita, 3);
    let n_comb = (project.soll_sle.numsoll.max(1) as usize).min(NMAXCOMB);
    if state.numcomb >= n_comb { state.numcomb = 0; }
    let res = state.calcola(project);
    let mut win_open = *open;
    let vp_id = egui::ViewportId::from_hash_of("schmertmann_viewport");
    let vp_builder = egui::ViewportBuilder::default().with_title("CALIFFO - Cedimenti in terreni a grana grossa (Schmertmann, 1978)").with_inner_size([880.0, 520.0]).with_min_inner_size([740.0, 440.0]).with_resizable(true);
    ctx.show_viewport_immediate(vp_id, vp_builder, |vp_ctx, _class| {
        if vp_ctx.input(|i| i.viewport().close_requested()) { win_open = false; }
        let mut shot_img: Option<std::sync::Arc<egui::ColorImage>> = None;
        vp_ctx.input(|i| { for ev in &i.events { if let egui::Event::Screenshot { image, .. } = ev { shot_img = Some(image.clone()); } } });
        if let Some(img) = shot_img {
            if let Some(path) = rfd::FileDialog::new().add_filter("PNG", &["png"]).set_file_name("cedimento_schmertmann.png").save_file() {
                let (w, h) = (img.width() as u32, img.height() as u32);
                let mut raw = Vec::with_capacity((w * h * 4) as usize);
                for px in &img.pixels { raw.extend_from_slice(&[px.r(), px.g(), px.b(), px.a()]); }
                if let Some(buf) = image::RgbaImage::from_raw(w, h, raw) { let _ = buf.save(&path); }
            }
        }
        egui::CentralPanel::default().frame(egui::Frame::central_panel(&vp_ctx.style()).fill(Color32::from_rgb(240, 240, 240)).inner_margin(8.0)).show(vp_ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label("Comb. SLE:");
                egui::ComboBox::from_id_salt("Schm_Comb").width(115.0).selected_text(format!("Comb. SLE {}", state.numcomb + 1)).show_ui(ui, |ui| {
                    for k in 0..n_comb { if ui.selectable_value(&mut state.numcomb, k, format!("Comb. SLE {}", k + 1)).changed() { state.aggiorna_dimensioni_reagenti(project); } }
                });
                if ui.radio_value(&mut state.reag, 0, "Totale").changed() { state.aggiorna_dimensioni_reagenti(project); }
                if ui.radio_value(&mut state.reag, 1, "Centrata").changed() { state.aggiorna_dimensioni_reagenti(project); }
                if ui.radio_value(&mut state.reag, 2, "Reagente").changed() { state.aggiorna_dimensioni_reagenti(project); }
                ui.separator();
                ui.label("Tempo t [anni] (C2):");
                ui.add(egui::DragValue::new(&mut state.tempo_anni).speed(0.1).range(0.1..=100.0).fixed_decimals(1));
                ui.separator();
                if ui.small_button("📸 PNG").clicked() { vp_ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(Default::default())); }
                if ui.small_button("Chiudi").clicked() { win_open = false; }
            });
            ui.horizontal_top(|ui| {
                ui.vertical(|ui| {
                    ui.set_width(290.0);
                    egui::Frame::none().fill(Color32::from_rgb(225, 238, 250)).stroke(Stroke::new(1.0_f32, Color32::GRAY)).inner_margin(6.0).show(ui, |ui| {
                        ui.label(egui::RichText::new("Rigidezza strati (Es oppure qc CPT)").strong());
                        ui.horizontal(|ui| {
                            ui.radio_value(&mut state.usa_qc_cpt, false, "Modulo Es diretto");
                            ui.radio_value(&mut state.usa_qc_cpt, true, "Da qc CPT (Es = α·qc)");
                        });
                        if state.usa_qc_cpt {
                            ui.horizontal(|ui| {
                                ui.checkbox(&mut state.alpha_cpt_auto, "α auto (2.5..3.5)");
                                if !state.alpha_cpt_auto { ui.add(egui::DragValue::new(&mut state.alpha_cpt).speed(0.1).range(0.5..=10.0).fixed_decimals(2)); }
                                else { ui.label(format!("α = {:.2}", state.alpha_ef())); }
                            });
                        }
                        if ui.small_button("Ricarica Es da tabella terreno").clicked() { state.carica_da_progetto(project); }
                        ui.separator();
                        let nstr = (project.gf.str.nstrati as usize).clamp(1, 5);
                        egui::Grid::new("schm_str_grid").striped(true).show(ui, |ui| {
                            ui.label("Str."); ui.label(format!("H [{}]", ul));
                            ui.label(if state.usa_qc_cpt { format!("qc [{}]", up) } else { format!("Es [{}]", up) });
                            ui.end_row();
                            for k in 0..nstr {
                                ui.label(format!("{}", k + 1));
                                ui.label(format!("{:.*}", digl, (project.gf.str.h[k] as f64) * fl));
                                if state.usa_qc_cpt {
                                    let mut v = state.qc_strati[k] * fp;
                                    if ui.add(egui::DragValue::new(&mut v).speed(10.0).range(0.0..=1e6).fixed_decimals(digp)).changed() { state.qc_strati[k] = v / fp; }
                                } else {
                                    let mut v = state.es_strati[k] * fp;
                                    if ui.add(egui::DragValue::new(&mut v).speed(10.0).range(0.0..=1e6).fixed_decimals(digp)).changed() { state.es_strati[k] = v / fp; }
                                }
                                ui.end_row();
                            }
                        });
                    });
                    ui.add_space(6.0);
                    egui::Frame::none().fill(Color32::from_rgb(245, 240, 220)).stroke(Stroke::new(1.0_f32, Color32::GRAY)).inner_margin(6.0).show(ui, |ui| {
                        ui.label(egui::RichText::new("Parametri Schmertmann (1978)").strong());
                        ui.label(format!("B'×L' = {:.*}×{:.*} {} (L'/B' = {:.2})", digl, res.b_eff * fl, digl, res.l_eff * fl, ul, res.l_su_b));
                        ui.label(format!("Δq = q - σ'v0,D = {:.*} {}", digp, res.dq_netta * fp, up));
                        ui.label(format!("Iz0 = {:.2} | Izp = {:.3} a zp = {:.*} {}", res.iz0, res.izp, digl, res.zp_cm * fl, ul));
                        ui.label(format!("Profondità attiva zmax = {:.*} {}", digl, res.zmax_cm * fl, ul));
                        ui.label(format!("C1 = {:.3} (approf.) | C2 = {:.3} (creep)", res.c1, res.c2));
                        ui.separator();
                        ui.label(egui::RichText::new(format!("Cedimento totale w = {:.2} mm", res.w_tot_cm * 10.0)).strong().size(14.0).color(Color32::from_rgb(0, 55, 130)));
                    });
                });
                let avail = ui.available_size();
                let (rect, _) = ui.allocate_exact_size(Vec2::new(avail.x.max(400.0), avail.y.max(360.0)), Sense::hover());
                let p = ui.painter_at(rect);
                p.rect_filled(rect, 2.0, Color32::WHITE);
                p.rect_stroke(rect, 2.0, Stroke::new(1.0_f32, Color32::GRAY));
                let mid_x = rect.center().x;
                let p1 = Rect::from_min_max(Pos2::new(rect.left() + 46.0, rect.top() + 26.0), Pos2::new(mid_x - 16.0, rect.bottom() - 24.0));
                let p2 = Rect::from_min_max(Pos2::new(mid_x + 36.0, rect.top() + 26.0), Pos2::new(rect.right() - 18.0, rect.bottom() - 24.0));
                p.rect_stroke(p1, 0.0, Stroke::new(1.0_f32, Color32::BLACK));
                p.rect_stroke(p2, 0.0, Stroke::new(1.0_f32, Color32::BLACK));
                p.text(Pos2::new(p1.center().x, rect.top() + 8.0), Align2::CENTER_TOP, "Fattore di influenza Iz(z)", FontId::proportional(11.0), Color32::from_rgb(0, 50, 130));
                p.text(Pos2::new(p2.center().x, rect.top() + 8.0), Align2::CENTER_TOP, "Cedimento cumulato w(z) [mm]", FontId::proportional(11.0), Color32::from_rgb(150, 30, 30));
                let zmax = res.zmax_cm.max(10.0);
                let iz_max = (res.izp * 1.15).max(0.6);
                let w_max = (res.w_tot_cm * 10.0 * 1.15).max(1.0);
                for k in 0..=4 {
                    let frac = (k as f32) / 4.0;
                    let y = p1.top() + frac * p1.height();
                    p.line_segment([Pos2::new(p1.left(), y), Pos2::new(p1.right(), y)], Stroke::new(0.5_f32, Color32::LIGHT_GRAY));
                    p.line_segment([Pos2::new(p2.left(), y), Pos2::new(p2.right(), y)], Stroke::new(0.5_f32, Color32::LIGHT_GRAY));
                    p.text(Pos2::new(p1.left() - 4.0, y), Align2::RIGHT_CENTER, format!("{:.*}", digl, (frac as f64) * zmax * fl), FontId::proportional(9.5), Color32::BLACK);
                }
                for w in res.profilo.windows(2) {
                    let y0 = p1.top() + ((w[0].z_dal_piano_fond_cm / zmax) as f32) * p1.height();
                    let y1 = p1.top() + ((w[1].z_dal_piano_fond_cm / zmax) as f32) * p1.height();
                    let x0_iz = p1.left() + ((w[0].iz / iz_max) as f32) * p1.width();
                    let x1_iz = p1.left() + ((w[1].iz / iz_max) as f32) * p1.width();
                    p.line_segment([Pos2::new(x0_iz, y0), Pos2::new(x1_iz, y1)], Stroke::new(2.2_f32, Color32::from_rgb(0, 90, 200)));
                    let x0_w = p2.left() + (((w[0].dw_cum_cm * 10.0) / w_max) as f32) * p2.width();
                    let x1_w = p2.left() + (((w[1].dw_cum_cm * 10.0) / w_max) as f32) * p2.width();
                    p.line_segment([Pos2::new(x0_w, y0), Pos2::new(x1_w, y1)], Stroke::new(2.2_f32, Color32::from_rgb(190, 30, 30)));
                }
                let y_zp = p1.top() + ((res.zp_cm / zmax) as f32) * p1.height();
                p.line_segment([Pos2::new(p1.left(), y_zp), Pos2::new(p1.right(), y_zp)], Stroke::new(1.0_f32, Color32::from_rgb(0, 140, 60)));
                p.text(Pos2::new(p1.right() - 3.0, y_zp - 2.0), Align2::RIGHT_BOTTOM, format!("zp (Izp={:.2})", res.izp), FontId::proportional(9.5), Color32::from_rgb(0, 120, 50));
                p.text(Pos2::new(p2.right() - 4.0, p2.bottom() - 4.0), Align2::RIGHT_BOTTOM, format!("w = {:.2} mm", res.w_tot_cm * 10.0), FontId::proportional(10.0), Color32::from_rgb(170, 20, 20));
            });
        });
    });
    *open = win_open;
}
