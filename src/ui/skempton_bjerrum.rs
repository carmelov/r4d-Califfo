// src/ui/skempton_bjerrum.rs
// Calcolo del cedimento di consolidazione con il metodo di Skempton & Bjerrum (1957)
// Sc = mu_SB * S_ed, con mu_SB = A + alpha * (1 - A)

use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, Sense, Stroke, Vec2};
use std::f64::consts::PI;
use crate::constants::NMAXCOMB;
use crate::math_engine::pressione_z;
use crate::models::{CaliffoProject, UnitaMisura};
use crate::ui::cedimenti::sovrapressione_q;
use crate::ui::cedimenti_fox::determina_sezione_reagente;

#[derive(Debug, Clone)]
pub struct SkemptonBjerrumDialog {
    pub numcomb: usize,
    pub reag: usize,            // 0 = Totale, 1 = Centrata, 2 = Reagente
    pub forma_circolare: bool,  // true = Circolare equiv. (D_eq), false = Rettangolare B' x L'
    pub skempton_a: f64,        // Coefficiente di pressione interstiziale A (-0.5 .. 1.5)
    pub h_compressibile: f64,   // cm: spessore strato argilloso compressibile (0 = automatico fino a strato duro / 20% sigma'v0)
    pub qpress_meno_lito: bool,
    pub perc_limite_lito: f64,
    pub b1: f64,
    pub l1: f64,
}

impl Default for SkemptonBjerrumDialog {
    fn default() -> Self {
        Self {
            numcomb: 0,
            reag: 0,
            forma_circolare: false,
            skempton_a: 0.50,
            h_compressibile: 0.0,
            qpress_meno_lito: true,
            perc_limite_lito: 20.0,
            b1: 100.0,
            l1: 200.0,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct RisultatoSkemptonBjerrum {
    pub b_eff: f64,
    pub l_eff: f64,
    pub q_netta: f64,
    pub h_attivo: f64,
    pub h_su_b: f64,
    pub alpha: f64,
    pub mu_sb: f64,
    pub s_ed_cm: f64,
    pub s_sb_cm: f64,
}

/// Fattore geometrico alpha(H/B) secondo Skempton & Bjerrum (1957) per fondazione circolare e nastriforme/rettangolare
pub fn skempton_bjerrum_alpha(h_over_b: f64, circolare: bool, l_over_b: f64) -> f64 {
    let r = h_over_b.max(0.05);
    // Soluzione analitica di Boussinesq sotto l'asse di un'area circolare (Skempton & Bjerrum, 1957, Fig. 4)
    let u = r * 2.0; // z / R dove R = B / 2
    let u2 = u * u;
    let sq = (1.0 + u2).sqrt();
    // Integrale di d_sigma_1 e d_sigma_3 (con nu = 0.5 in condizioni non drenate)
    let int_s1 = u * (1.0 - u / sq);
    let int_s3 = 0.5 * u * (1.0 - (2.0 * u * u + 1.0) / (sq * (1.0 + u2)));
    let alpha_circ = if int_s1 > 1e-9 { (int_s3 / int_s1).clamp(0.05, 0.95) } else { 0.5 };

    if circolare {
        alpha_circ
    } else {
        // Interpolazione tra fondazione quadrata (~circolare) e nastriforme (L/B -> inf, alpha_strip ~ 1.35 * alpha_circ)
        let lb = l_over_b.max(1.0);
        let w_strip = ((lb - 1.0) / (lb + 2.0)).clamp(0.0, 1.0);
        let alpha_strip = (1.0 / (1.0 + 0.55 * r)).clamp(0.10, 0.96);
        (alpha_circ * (1.0 - w_strip) + alpha_strip * w_strip).clamp(0.05, 0.96)
    }
}

pub fn skempton_bjerrum_mu_completo(a_skempton: f64, h_over_b: f64, circolare: bool, l_over_b: f64) -> (f64, f64) {
    let alpha = skempton_bjerrum_alpha(h_over_b, circolare, l_over_b);
    let mu = (a_skempton + alpha * (1.0 - a_skempton)).clamp(0.10, 1.35);
    (alpha, mu)
}

impl SkemptonBjerrumDialog {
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

    pub fn calcola(&self, project: &CaliffoProject) -> RisultatoSkemptonBjerrum {
        let soll = &project.soll_sle;
        let idx = self.numcomb.min(NMAXCOMB - 1);
        let (eta, beta) = ((project.gf.alfab as f64).to_radians(), (project.gf.alfap as f64).to_radians());
        let n_val = ((soll.N[idx] as f64) * eta.cos() + (soll.Vy[idx] as f64) * eta.sin()).abs();
        let (b1, l1) = (self.b1.max(1.0), self.l1.max(1.0));
        let mut warn = Vec::new();
        let qlito = pressione_z(project.gf.Hfond as f64, project.gf.q0 as f64, false, soll.approccio, &project.gf.str, project.gf.pfalda as f64, &project.m, &mut warn) * beta.cos();
        let qp = n_val / (b1 * l1);
        let q = if self.qpress_meno_lito { (qp - qlito).max(0.0) } else { qp };
        let hfond = (project.gf.Hfond as f64).max(0.0);
        let steph = 10.0_f64;
        let incr = self.perc_limite_lito.max(0.0) / 100.0;
        let (mut z, mut s_ed) = (hfond, 0.0_f64);
        let z_stop = if self.h_compressibile > 1e-3 { hfond + self.h_compressibile } else { f64::INFINITY };
        for _ in 0..10000 {
            if z >= z_stop { break; }
            let z_mid = z + 0.5 * steph;
            let ds = sovrapressione_q(z_mid - hfond, q, b1, l1);
            let sv0 = pressione_z(z_mid, project.gf.q0 as f64, false, soll.approccio, &project.gf.str, project.gf.pfalda as f64, &project.m, &mut warn);
            if self.h_compressibile <= 1e-3 && ds < incr * sv0 && z > hfond { break; }
            let (mut h_cum, mut eed) = (0.0, project.gf.str.Eed[0] as f64);
            for k in 0..(project.gf.str.nstrati as usize) { h_cum += project.gf.str.h[k] as f64; eed = project.gf.str.Eed[k] as f64; if z_mid <= h_cum { break; } }
            if eed > 1e-6 { s_ed += (ds / eed) * steph; }
            z += steph;
        }
        let h_attivo = (z - hfond).max(1.0);
        let b_ref = if self.forma_circolare { (4.0 * b1 * l1 / PI).sqrt() } else { b1.min(l1) }.max(1.0);
        let l_su_b = (l1.max(b1) / b1.min(l1)).max(1.0);
        let h_su_b = h_attivo / b_ref;
        let (alpha, mu_sb) = skempton_bjerrum_mu_completo(self.skempton_a, h_su_b, self.forma_circolare, l_su_b);
        RisultatoSkemptonBjerrum { b_eff: b1, l_eff: l1, q_netta: q, h_attivo, h_su_b, alpha, mu_sb, s_ed_cm: s_ed, s_sb_cm: mu_sb * s_ed }
    }
}

fn get_unit(unita: &[UnitaMisura; 5], idx: usize) -> (f64, String, usize) {
    let u = &unita[idx];
    let def = match idx { 1 => (0.01, "kN", 2), 2 => (0.0001, "kN·m", 2), 3 => (100.0, "kPa", 2), _ => (0.01, "m", 2) };
    if u.descr.is_empty() || u.fattU <= 0.0 { (def.0, def.1.to_string(), def.2) } else { (u.fattU as f64, u.descr.clone(), u.digit.max(0) as usize) }
}

pub fn show_skempton_bjerrum_dialog(ctx: &egui::Context, open: &mut bool, state: &mut SkemptonBjerrumDialog, project: &CaliffoProject) {
    if !*open { return; }
    let (fl, ul, digl) = get_unit(&project.unita, 0);
    let (fp, up, digp) = get_unit(&project.unita, 3);
    let n_comb = (project.soll_sle.numsoll.max(1) as usize).min(NMAXCOMB);
    if state.numcomb >= n_comb { state.numcomb = 0; }
    let res = state.calcola(project);
    let mut win_open = *open;

    egui::Window::new("Cedimento di consolidazione — Metodo di Skempton & Bjerrum (1957)")
        .open(&mut win_open).resizable(true).collapsible(false).default_size([760.0, 470.0])
        .show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label("Comb. SLE:");
                egui::ComboBox::from_id_salt("SB_Comb").width(120.0).selected_text(format!("Comb. SLE {}", state.numcomb + 1)).show_ui(ui, |ui| {
                    for k in 0..n_comb { if ui.selectable_value(&mut state.numcomb, k, format!("Comb. SLE {}", k + 1)).changed() { state.aggiorna_dimensioni_reagenti(project); } }
                });
                ui.separator();
                if ui.radio_value(&mut state.reag, 0, "Totale").changed() { state.aggiorna_dimensioni_reagenti(project); }
                if ui.radio_value(&mut state.reag, 1, "Centrata").changed() { state.aggiorna_dimensioni_reagenti(project); }
                if ui.radio_value(&mut state.reag, 2, "Reagente").changed() { state.aggiorna_dimensioni_reagenti(project); }
                ui.separator();
                ui.checkbox(&mut state.qpress_meno_lito, "qnet = q - σv0");
            });
            ui.horizontal_wrapped(|ui| {
                ui.label(egui::RichText::new("Parametro interstiziale A di Skempton:").strong());
                ui.add(egui::DragValue::new(&mut state.skempton_a).speed(0.02).range(-0.5..=1.5).fixed_decimals(2));
                for (lbl, val) in [("Sensitive (1.0)", 1.0), ("Argilla NC (0.65)", 0.65), ("OCR 2-4 (0.35)", 0.35), ("OCR > 4 (0.15)", 0.15)] {
                    if ui.small_button(lbl).clicked() { state.skempton_a = val; }
                }
            });
            ui.horizontal_wrapped(|ui| {
                ui.radio_value(&mut state.forma_circolare, false, "Rettangolare (B'×L')");
                ui.radio_value(&mut state.forma_circolare, true, "Circolare equiv. (Deq)");
                ui.separator();
                ui.label(format!("Spessore H compressibile [{}] (0 = auto):", ul));
                let mut hu = state.h_compressibile * fl;
                if ui.add(egui::DragValue::new(&mut hu).speed(0.1).range(0.0..=500.0).fixed_decimals(digl)).changed() { state.h_compressibile = hu / fl; }
            });
            ui.separator();
            let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width().max(520.0), 215.0), Sense::hover());
            let p = ui.painter_at(rect);
            p.rect_filled(rect, 2.0, Color32::WHITE);
            p.rect_stroke(rect, 2.0, Stroke::new(1.0_f32, Color32::GRAY));
            let plot = Rect::from_min_max(Pos2::new(rect.left() + 48.0, rect.top() + 18.0), Pos2::new(rect.right() - 24.0, rect.bottom() - 28.0));
            p.rect_stroke(plot, 0.0, Stroke::new(1.0_f32, Color32::BLACK));
            let to_px = |hb: f64, mu: f64| -> Pos2 {
                Pos2::new(plot.left() + (((hb.clamp(0.1, 6.0) - 0.1) / 5.9) as f32) * plot.width(), plot.bottom() - (((mu.clamp(0.1, 1.2) - 0.1) / 1.1) as f32) * plot.height())
            };
            for (a_val, col, tag) in [(1.0, Color32::from_rgb(200, 30, 30), "A=1.0"), (0.7, Color32::from_rgb(210, 110, 10), "A=0.7"), (0.4, Color32::from_rgb(20, 130, 60), "A=0.4"), (0.2, Color32::from_rgb(20, 85, 195), "A=0.2")] {
                let mut prev = None;
                for i in 0..=40 {
                    let hb = 0.1 + 5.9 * (i as f64) / 40.0;
                    let (_, m) = skempton_bjerrum_mu_completo(a_val, hb, state.forma_circolare, (res.l_eff / res.b_eff).max(1.0));
                    let pt = to_px(hb, m);
                    if let Some(pp) = prev { p.line_segment([pp, pt], Stroke::new(1.2_f32, col)); }
                    prev = Some(pt);
                }
                if let Some(last) = prev { p.text(Pos2::new(last.x - 4.0, last.y - 3.0), Align2::RIGHT_BOTTOM, tag, FontId::proportional(9.5), col); }
            }
            let cur_pt = to_px(res.h_su_b, res.mu_sb);
            p.circle_filled(cur_pt, 5.0, Color32::from_rgb(220, 20, 20));
            p.circle_stroke(cur_pt, 5.0, Stroke::new(1.5_f32, Color32::BLACK));
            p.text(Pos2::new(cur_pt.x + 7.0, cur_pt.y), Align2::LEFT_CENTER, format!("H/B'={:.2}, μSB={:.3}", res.h_su_b, res.mu_sb), FontId::proportional(10.5), Color32::BLACK);
            p.text(Pos2::new(plot.center().x, plot.bottom() + 14.0), Align2::CENTER_TOP, "Rapporto H / B'", FontId::proportional(10.0), Color32::BLACK);
            p.text(Pos2::new(plot.left() - 6.0, plot.center().y), Align2::RIGHT_CENTER, "μSB", FontId::proportional(10.0), Color32::BLACK);
            ui.add_space(6.0);
            egui::Frame::none().fill(Color32::from_rgb(235, 235, 220)).stroke(Stroke::new(1.0_f32, Color32::GRAY)).inner_margin(6.0).show(ui, |ui| {
                ui.label(format!("B'×L' = {:.*}×{:.*} {} | q = {:.*} {} | H_att = {:.*} {} (H/B' = {:.2})", digl, res.b_eff * fl, digl, res.l_eff * fl, ul, digp, res.q_netta * fp, up, digl, res.h_attivo * fl, ul, res.h_su_b));
                ui.label(egui::RichText::new(format!("α = {:.3}   |   Coefficiente μSB = {:.3}   |   Cedimento edometrico Sed = {:.2} mm   |   Cedimento Skempton-Bjerrum Sc = {:.2} mm", res.alpha, res.mu_sb, res.s_ed_cm * 10.0, res.s_sb_cm * 10.0)).strong().color(Color32::from_rgb(0, 55, 130)));
            });
        });
    *open = win_open;
}
