// src/ui/consolidazione.rs
// Calcolo della consolidazione primaria e secondaria nel tempo
// Curva edometrica di carico/ricarico (e0, Cc, Cr, sigma'_p / OCR), coefficiente cv,
// grado di consolidazione U(t) secondo Terzaghi 1D e creep secondario (C_alpha)

use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, Sense, Stroke, Vec2};
use std::f64::consts::PI;
use crate::constants::NMAXCOMB;
use crate::math_engine::pressione_z;
use crate::models::{CaliffoProject, UnitaMisura};
use crate::ui::cedimenti::sovrapressione_q;
use crate::ui::cedimenti_fox::determina_sezione_reagente;

#[derive(Debug, Clone, Copy)]
pub struct StratoConsolidazione {
    pub attivo: bool,
    pub e0: f64,       // Indice dei vuoti iniziale
    pub cc: f64,       // Indice di compressione (ramo vergine NC)
    pub cr: f64,       // Indice di ricompressione / rigonfiamento (ramo OC)
    pub ocr: f64,      // Grado di sovraconsolidazione OCR = sigma'_p / sigma'_v0
    pub cv: f64,       // Coefficiente di consolidazione verticale [cm^2/s]
    pub c_alpha: f64,  // Coefficiente di compressione secondaria [-]
}

impl Default for StratoConsolidazione {
    fn default() -> Self {
        Self {
            attivo: true,
            e0: 0.85,
            cc: 0.30,
            cr: 0.05,
            ocr: 1.50,
            cv: 0.0015,    // 1.5e-3 cm^2/s
            c_alpha: 0.012,
        }
    }
}

#[derive(Debug, Clone)]
pub struct ConsolidazioneDialog {
    pub numcomb: usize,
    pub reag: usize,              // 0 = Totale, 1 = Centrata, 2 = Reagente
    pub qpress_meno_lito: bool,
    pub doppio_drenaggio: bool,   // true = Hdr = H/2, false = Hdr = H
    pub usa_skempton_bjerrum: bool,
    pub skempton_a: f64,          // Parametro A di Skempton (0.3..1.0)
    pub tempo_anni: f64,          // Tempo di verifica [anni]
    pub asse_tempo_log: bool,     // Grafico S(t) con asse tempo logaritmico o lineare
    pub strato_grafico: usize,    // Indice strato (0..4) mostrato nella curva e - log(sigma')
    pub b1: f64,
    pub l1: f64,
    pub strati: [StratoConsolidazione; 5],
}

impl Default for ConsolidazioneDialog {
    fn default() -> Self {
        Self {
            numcomb: 0,
            reag: 0,
            qpress_meno_lito: true,
            doppio_drenaggio: true,
            usa_skempton_bjerrum: false,
            skempton_a: 0.50,
            tempo_anni: 5.0,
            asse_tempo_log: true,
            strato_grafico: 0,
            b1: 100.0,
            l1: 200.0,
            strati: [StratoConsolidazione::default(); 5],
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

/// Grado di consolidazione medio U in [0, 1] secondo Terzaghi 1D in funzione del fattore tempo Tv
pub fn terzaghi_u_from_tv(tv: f64) -> f64 {
    if tv <= 0.0 {
        return 0.0;
    }
    let tv_60 = (PI / 4.0) * 0.36; // ~0.28274 per U = 0.60
    if tv <= tv_60 {
        ((4.0 * tv / PI).sqrt()).clamp(0.0, 1.0)
    } else {
        (1.0 - 10.0_f64.powf(-(tv + 0.085) / 0.933)).clamp(0.0, 1.0)
    }
}

/// Fattore tempo Tv in funzione del grado di consolidazione medio U in [0, 0.999]
pub fn terzaghi_tv_from_u(u_raw: f64) -> f64 {
    let u = u_raw.clamp(0.0, 0.999);
    if u <= 0.60 {
        (PI / 4.0) * u * u
    } else {
        -0.933 * (1.0 - u).log10() - 0.085
    }
}

/// Fattore correttivo mu_SB di Skempton & Bjerrum (1957)
pub fn skempton_bjerrum_mu(a_skempton: f64, h_over_b: f64) -> f64 {
    let a = a_skempton.clamp(0.0, 1.2);
    let r = h_over_b.clamp(0.1, 10.0);
    let alpha = 1.0 / (1.0 + 0.8 * r);
    (a + alpha * (1.0 - a)).clamp(0.2, 1.2)
}

#[derive(Debug, Clone, Default)]
pub struct RisultatoStratoCons {
    pub z_mid: f64,
    pub h_eff: f64,
    pub sig_v0: f64,
    pub sig_p: f64,
    pub d_sig: f64,
    pub sc_finale: f64, // cm
    pub t50_anni: f64,
    pub t90_anni: f64,
}

#[derive(Debug, Clone, Default)]
pub struct RisultatoConsolidazione {
    pub sc_tot_finale: f64, // cm
    pub sc_t: f64,          // cm al tempo t
    pub ss_t: f64,          // cm al tempo t
    pub s_tot_t: f64,       // cm al tempo t
    pub u_medio: f64,       // grado di consolidazione medio globale al tempo t
    pub t50_glob_anni: f64,
    pub t90_glob_anni: f64,
    pub per_strato: [RisultatoStratoCons; 5],
}

impl ConsolidazioneDialog {
    pub fn aggiorna_da_progetto(&mut self, project: &CaliffoProject) {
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

        // Pre-imposta attivi gli strati con coesione c' > 0 (o cu > 0) se tutti disattivi
        let nstr = (project.gf.str.nstrati.max(0) as usize).min(5);
        for i in 0..5 {
            if i >= nstr {
                self.strati[i].attivo = false;
            }
        }
    }

    /// Calcola cedimento primario finale, decorso temporale Sc(t), Ss(t) e risultati per strato
    pub fn calcola(&self, project: &CaliffoProject, tempo_anni_eval: f64) -> RisultatoConsolidazione {
        let mut out = RisultatoConsolidazione::default();
        let soll = &project.soll_sle;
        let n_comb = (soll.numsoll.max(0) as usize).min(NMAXCOMB);
        let idx = self.numcomb.min(NMAXCOMB - 1);
        let eta = (project.gf.alfab as f64).to_radians();
        let beta = (project.gf.alfap as f64).to_radians();
        let n_val = if n_comb > 0 { ((soll.N[idx] as f64) * eta.cos() + (soll.Vy[idx] as f64) * eta.sin()).abs() } else { 0.0 };
        let qpress = n_val / (self.b1 * self.l1).max(1e-6);

        let d_fond = (project.gf.Hfond as f64).max(0.0);
        let mut warn = Vec::new();
        let qlito = pressione_z(
            d_fond, project.gf.q0 as f64, false, soll.approccio,
            &project.gf.str, project.gf.pfalda as f64, &project.m, &mut warn,
        ) * beta.cos();
        let q_net = if self.qpress_meno_lito { (qpress - qlito).max(0.0) } else { qpress };

        let nstr = (project.gf.str.nstrati.max(0) as usize).min(5);
        let sec_per_anno = 365.25 * 86400.0;
        let t_sec = tempo_anni_eval.max(0.0) * sec_per_anno;

        let mut z_cur = 0.0_f64;
        let mut h_tot_cons = 0.0_f64;
        for i in 0..nstr {
            let h_i = (project.gf.str.h[i] as f64).max(0.0);
            let z_top = z_cur;
            let z_bot = z_cur + h_i;
            z_cur = z_bot;

            if !self.strati[i].attivo || z_bot <= d_fond + 1e-6 || h_i <= 1e-6 {
                continue;
            }
            let z_eff_top = z_top.max(d_fond);
            let h_eff = (z_bot - z_eff_top).max(0.0);
            if h_eff <= 1e-6 { continue; }
            h_tot_cons += h_eff;

            let st = self.strati[i];
            let z_mid = 0.5 * (z_eff_top + z_bot);
            let sig_v0 = pressione_z(
                z_mid, project.gf.q0 as f64, false, soll.approccio,
                &project.gf.str, project.gf.pfalda as f64, &project.m, &mut warn,
            ).max(1e-4);
            let sig_p = (sig_v0 * st.ocr.max(1.0)).max(sig_v0);
            let d_sig = sovrapressione_q(z_mid - d_fond, q_net, self.b1, self.l1).max(0.0);

            // Integrazione su 10 sottostrati per catturare con precisione il passaggio per sigma'_p
            let n_sub = 10usize;
            let dz = h_eff / (n_sub as f64);
            let mut sc_i = 0.0_f64;
            for k in 0..n_sub {
                let zk = z_eff_top + (k as f64 + 0.5) * dz;
                let sv0_k = pressione_z(
                    zk, project.gf.q0 as f64, false, soll.approccio,
                    &project.gf.str, project.gf.pfalda as f64, &project.m, &mut warn,
                ).max(1e-4);
                let sp_k = (sv0_k * st.ocr.max(1.0)).max(sv0_k);
                let ds_k = sovrapressione_q(zk - d_fond, q_net, self.b1, self.l1).max(0.0);
                let svf_k = sv0_k + ds_k;
                if svf_k > sv0_k {
                    let d_e = if sv0_k >= sp_k {
                        st.cc * (svf_k / sv0_k).log10()
                    } else if svf_k <= sp_k {
                        st.cr * (svf_k / sv0_k).log10()
                    } else {
                        st.cr * (sp_k / sv0_k).log10() + st.cc * (svf_k / sp_k).log10()
                    };
                    sc_i += (dz / (1.0 + st.e0.max(0.05))) * d_e.max(0.0);
                }
            }

            if self.usa_skempton_bjerrum {
                sc_i *= skempton_bjerrum_mu(self.skempton_a, h_eff / self.b1.max(1.0));
            }

            let hdr = if self.doppio_drenaggio { 0.5 * h_eff } else { h_eff };
            let cv = st.cv.max(1e-9);
            let tv_50 = terzaghi_tv_from_u(0.50);
            let tv_90 = terzaghi_tv_from_u(0.90);
            let t50_s = tv_50 * hdr * hdr / cv;
            let t90_s = tv_90 * hdr * hdr / cv;

            let tv = cv * t_sec / (hdr * hdr).max(1e-6);
            let u_i = terzaghi_u_from_tv(tv);
            let sc_i_t = u_i * sc_i;

            // Consolidazione secondaria per t > t90 (con e_p stimato a fine primaria)
            let d_e_tot = sc_i * (1.0 + st.e0.max(0.05)) / h_eff;
            let e_p = (st.e0 - d_e_tot).max(0.10);
            let ss_i_t = if t_sec > t90_s && t90_s > 0.0 && st.c_alpha > 0.0 {
                (h_eff / (1.0 + e_p)) * st.c_alpha * (t_sec / t90_s).log10()
            } else {
                0.0
            };

            out.per_strato[i] = RisultatoStratoCons {
                z_mid,
                h_eff,
                sig_v0,
                sig_p,
                d_sig,
                sc_finale: sc_i,
                t50_anni: t50_s / sec_per_anno,
                t90_anni: t90_s / sec_per_anno,
            };
            out.sc_tot_finale += sc_i;
            out.sc_t += sc_i_t;
            out.ss_t += ss_i_t;
            out.t50_glob_anni = out.t50_glob_anni.max(t50_s / sec_per_anno);
            out.t90_glob_anni = out.t90_glob_anni.max(t90_s / sec_per_anno);
        }

        let _ = h_tot_cons;
        out.s_tot_t = out.sc_t + out.ss_t;
        out.u_medio = if out.sc_tot_finale > 1e-9 { (out.sc_t / out.sc_tot_finale).clamp(0.0, 1.0) } else { 0.0 };
        out
    }
}

pub fn show_consolidazione_dialog(
    ctx: &egui::Context,
    open: &mut bool,
    state: &mut ConsolidazioneDialog,
    project: &CaliffoProject,
) {
    if !*open { return; }

    let (fl, ul, digl) = get_unit(&project.unita, 0);
    let (fp, up, digp) = get_unit(&project.unita, 3);
    let soll = &project.soll_sle;
    let n_comb = (soll.numsoll.max(0) as usize).min(NMAXCOMB);
    if state.numcomb >= n_comb { state.numcomb = 0; }
    let idx = state.numcomb;

    let res = state.calcola(project, state.tempo_anni);
    let (mut close_clicked, mut win_open) = (false, *open);
    let border = Stroke::new(1.0_f32, Color32::from_rgb(130, 130, 130));
    let f_lbl = FontId::proportional(11.0);

    egui::Window::new("Consolidazione primaria e secondaria nel tempo (Terzaghi 1D / e-log σ')")
        .open(&mut win_open).resizable(true).collapsible(false).default_size([1020.0, 660.0]).min_size([880.0, 540.0])
        .show(ctx, |ui| {
            let vis = ui.visuals_mut();
            vis.widgets.inactive.weak_bg_fill = Color32::from_rgb(242, 242, 242);
            vis.widgets.inactive.bg_stroke = border;

            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("Comb. SLE:").font(f_lbl.clone()));
                let sel_lbl = if n_comb > 0 { format!("Comb. SLE {}", idx + 1) } else { "Nessuna comb. SLE".to_string() };
                egui::ComboBox::from_id_salt("Cons_Comb").width(145.0).selected_text(&sel_lbl).show_ui(ui, |ui| {
                    for i in 0..n_comb.max(1) {
                        let lbl = if i < n_comb { format!("Comb. SLE {}", i + 1) } else { "Nessuna comb. SLE".to_string() };
                        if ui.selectable_value(&mut state.numcomb, i, lbl).changed() { state.aggiorna_da_progetto(project); }
                    }
                });
                ui.separator();
                if ui.radio_value(&mut state.reag, 0, "Totale").changed() { state.aggiorna_da_progetto(project); }
                if ui.radio_value(&mut state.reag, 1, "Centrata").changed() { state.aggiorna_da_progetto(project); }
                if ui.radio_value(&mut state.reag, 2, "Reagente").changed() { state.aggiorna_da_progetto(project); }
                ui.separator();
                ui.checkbox(&mut state.qpress_meno_lito, "qnet = q - σv0");
                ui.separator();
                ui.radio_value(&mut state.doppio_drenaggio, true, "Doppio drenaggio (H/2)");
                ui.radio_value(&mut state.doppio_drenaggio, false, "Drenaggio singolo (H)");
            });

            ui.horizontal(|ui| {
                ui.checkbox(&mut state.usa_skempton_bjerrum, "Corr. Skempton-Bjerrum (μSB), A =");
                ui.add(egui::DragValue::new(&mut state.skempton_a).speed(0.02).range(0.0..=1.2).fixed_decimals(2));
                ui.separator();
                ui.label(egui::RichText::new("Tempo verifica t [anni]:").strong());
                ui.add(egui::DragValue::new(&mut state.tempo_anni).speed(0.1).range(0.01..=200.0).fixed_decimals(2));
                for &(lbl_t, val_t) in &[("1 mese", 1.0 / 12.0), ("1 anno", 1.0), ("5 anni", 5.0), ("20 anni", 20.0), ("50 anni", 50.0)] {
                    if ui.small_button(lbl_t).clicked() { state.tempo_anni = val_t; }
                }
                ui.separator();
                ui.checkbox(&mut state.asse_tempo_log, "Asse tempo log10");
            });

            // Tabella parametri strati coesivi
            let nstr = (project.gf.str.nstrati.max(0) as usize).min(5);
            egui::Grid::new("cons_strati_grid").striped(true).spacing([6.0, 3.0]).show(ui, |ui| {
                for h in ["Strato", "Attivo", &format!("H [{}]", ul), "e0", "Cc", "Cr", "OCR", &format!("σ'p [{}]", up), "cv [cm²/s]", "Cα", &format!("Sc,fin [mm]"), "t90 [anni]"] {
                    ui.label(egui::RichText::new(h).small().strong());
                }
                ui.end_row();
                for i in 0..nstr {
                    let rs = &res.per_strato[i];
                    if ui.selectable_label(state.strato_grafico == i, format!("#{}", i + 1)).clicked() { state.strato_grafico = i; }
                    ui.checkbox(&mut state.strati[i].attivo, "");
                    ui.label(egui::RichText::new(format!("{:.*}", digl, rs.h_eff * fl)).small());
                    ui.add(egui::DragValue::new(&mut state.strati[i].e0).speed(0.01).range(0.1..=4.0).fixed_decimals(2));
                    ui.add(egui::DragValue::new(&mut state.strati[i].cc).speed(0.01).range(0.001..=2.0).fixed_decimals(3));
                    ui.add(egui::DragValue::new(&mut state.strati[i].cr).speed(0.005).range(0.0..=1.0).fixed_decimals(3));
                    if ui.add(egui::DragValue::new(&mut state.strati[i].ocr).speed(0.05).range(1.0..=20.0).fixed_decimals(2)).changed() {
                        state.strati[i].ocr = state.strati[i].ocr.max(1.0);
                    }
                    let mut sp_u = rs.sig_p * fp;
                    if ui.add(egui::DragValue::new(&mut sp_u).speed(5.0).range(1.0..=1e6).fixed_decimals(digp)).changed() && rs.sig_v0 > 1e-6 {
                        state.strati[i].ocr = ((sp_u / fp) / rs.sig_v0).max(1.0);
                    }
                    ui.add(egui::DragValue::new(&mut state.strati[i].cv).speed(0.0001).range(1e-6..=1.0).fixed_decimals(5));
                    ui.add(egui::DragValue::new(&mut state.strati[i].c_alpha).speed(0.001).range(0.0..=0.5).fixed_decimals(4));
                    ui.label(egui::RichText::new(format!("{:.2}", rs.sc_finale * 10.0)).small().strong());
                    ui.label(egui::RichText::new(format!("{:.2}", rs.t90_anni)).small());
                    ui.end_row();
                }
            });

            ui.add_space(4.0);
            let avail_w = ui.available_width().max(840.0);
            let avail_h = (ui.available_height() - 34.0).max(260.0);
            let (canvas_rect, resp) = ui.allocate_exact_size(Vec2::new(avail_w, avail_h), Sense::hover());
            let painter = ui.painter_at(canvas_rect);
            painter.rect_filled(canvas_rect, 0.0, Color32::WHITE);
            painter.rect_stroke(canvas_rect, 0.0, Stroke::new(1.0_f32, Color32::from_rgb(120, 120, 120)));

            let mid_x = canvas_rect.left() + canvas_rect.width() * 0.44;
            let plot_e = Rect::from_min_max(Pos2::new(canvas_rect.left() + 54.0, canvas_rect.top() + 26.0), Pos2::new(mid_x - 18.0, canvas_rect.bottom() - 30.0));
            let plot_t = Rect::from_min_max(Pos2::new(mid_x + 54.0, canvas_rect.top() + 26.0), Pos2::new(canvas_rect.right() - 20.0, canvas_rect.bottom() - 30.0));

            // 1) Grafico sinistro: Curva Edometrica e - log10(sigma'_v) dello strato selezionato
            let si = state.strato_grafico.min(4);
            let st_g = state.strati[si];
            let rs_g = &res.per_strato[si];
            painter.rect_stroke(plot_e, 0.0, Stroke::new(1.0_f32, Color32::BLACK));
            painter.text(Pos2::new(plot_e.center().x, plot_e.top() - 12.0), Align2::CENTER_BOTTOM, format!("Curva edometrica e - log σ'v (Strato #{})", si + 1), FontId::proportional(10.5), Color32::BLACK);
            painter.text(Pos2::new(plot_e.center().x, plot_e.bottom() + 16.0), Align2::CENTER_TOP, format!("σ'v [{}] (scala log10)", up), FontId::proportional(9.5), Color32::BLACK);
            painter.text(Pos2::new(plot_e.left() - 6.0, plot_e.top() - 12.0), Align2::RIGHT_BOTTOM, "e [-]", FontId::proportional(9.5), Color32::BLACK);

            let sv0 = rs_g.sig_v0.max(0.01);
            let svp = rs_g.sig_p.max(sv0);
            let svf = (sv0 + rs_g.d_sig).max(sv0 * 1.05);
            let s_min = (sv0 * 0.6).max(0.005);
            let s_max = (svf.max(svp) * 1.4).max(s_min * 2.0);
            let ep = st_g.e0 - st_g.cr * (svp / sv0).log10();
            let ef = if svf <= svp { st_g.e0 - st_g.cr * (svf / sv0).log10() } else { ep - st_g.cc * (svf / svp).log10() };
            let e_hi = (st_g.e0 + st_g.cr * (sv0 / s_min).log10() + 0.05).max(st_g.e0 + 0.05);
            let e_lo = (ef.min(ep - st_g.cc * (s_max / svp).log10()) - 0.05).max(0.05);

            let to_px_e = |sig: f64, e_val: f64| -> Pos2 {
                let u = ((sig.log10() - s_min.log10()) / (s_max.log10() - s_min.log10()).max(1e-6)).clamp(0.0, 1.0) as f32;
                let v = ((e_hi - e_val) / (e_hi - e_lo).max(1e-6)).clamp(0.0, 1.0) as f32;
                Pos2::new(plot_e.left() + u * plot_e.width(), plot_e.top() + v * plot_e.height())
            };

            let p_start = to_px_e(s_min, st_g.e0 + st_g.cr * (sv0 / s_min).log10());
            let p_v0 = to_px_e(sv0, st_g.e0);
            let p_vp = to_px_e(svp, ep);
            let p_end = to_px_e(s_max, ep - st_g.cc * (s_max / svp).log10());
            let p_vf = to_px_e(svf, ef);

            painter.line_segment([p_start, p_vp], Stroke::new(1.8_f32, Color32::from_rgb(30, 110, 210)));
            painter.line_segment([p_vp, p_end], Stroke::new(2.0_f32, Color32::from_rgb(200, 40, 40)));
            painter.circle_filled(p_v0, 4.0, Color32::from_rgb(20, 140, 50));
            painter.circle_filled(p_vp, 4.0, Color32::from_rgb(220, 130, 0));
            painter.circle_filled(p_vf, 4.5, Color32::from_rgb(200, 30, 30));
            painter.text(Pos2::new(plot_e.right() - 6.0, plot_e.top() + 8.0), Align2::RIGHT_TOP, format!("Verde: σ'v0={:.*} | Arancio: σ'p={:.*} | Rosso: σ'vf={:.*} {}", digp, sv0 * fp, digp, svp * fp, digp, svf * fp, up), FontId::proportional(9.0), Color32::BLACK);

            // 2) Grafico destro: Cedimento nel tempo Sc(t), Ss(t), Stot(t)
            painter.rect_stroke(plot_t, 0.0, Stroke::new(1.0_f32, Color32::BLACK));
            painter.text(Pos2::new(plot_t.center().x, plot_t.top() - 12.0), Align2::CENTER_BOTTOM, "Evoluzione cedimento nel tempo: Sc(t) [blu], Ss(t) [arancio], Stot(t) [rosso]", FontId::proportional(10.5), Color32::BLACK);
            painter.text(Pos2::new(plot_t.center().x, plot_t.bottom() + 16.0), Align2::CENTER_TOP, if state.asse_tempo_log { "Tempo t [anni] (scala log10)" } else { "Tempo t [anni] (scala lineare)" }, FontId::proportional(9.5), Color32::BLACK);
            painter.text(Pos2::new(plot_t.left() - 6.0, plot_t.top() - 12.0), Align2::RIGHT_BOTTOM, "S [mm]", FontId::proportional(9.5), Color32::BLACK);

            let t_min_a = 0.01_f64;
            let t_max_a = (state.tempo_anni.max(res.t90_glob_anni * 2.0)).max(1.0);
            let res_max = state.calcola(project, t_max_a);
            let s_max_mm = (res_max.s_tot_t * 10.0 * 1.12).max(1.0);

            let to_px_t = |ta: f64, smm: f64| -> Pos2 {
                let u = if state.asse_tempo_log {
                    ((ta.max(t_min_a).log10() - t_min_a.log10()) / (t_max_a.log10() - t_min_a.log10()).max(1e-6)).clamp(0.0, 1.0) as f32
                } else {
                    (ta / t_max_a).clamp(0.0, 1.0) as f32
                };
                let v = (smm / s_max_mm).clamp(0.0, 1.0) as f32;
                Pos2::new(plot_t.left() + u * plot_t.width(), plot_t.top() + v * plot_t.height())
            };

            let n_pts = 80usize;
            let (mut prev_c, mut prev_s, mut prev_tot) = (None, None, None);
            for k in 0..=n_pts {
                let frac = (k as f64) / (n_pts as f64);
                let tk = if state.asse_tempo_log {
                    10.0_f64.powf(t_min_a.log10() + frac * (t_max_a.log10() - t_min_a.log10()))
                } else {
                    frac * t_max_a
                };
                let rk = state.calcola(project, tk);
                let pc = to_px_t(tk, rk.sc_t * 10.0);
                let ps = to_px_t(tk, rk.ss_t * 10.0);
                let pt = to_px_t(tk, rk.s_tot_t * 10.0);
                if let Some(a) = prev_c { painter.line_segment([a, pc], Stroke::new(1.5_f32, Color32::from_rgb(30, 100, 210))); }
                if let Some(a) = prev_s { painter.line_segment([a, ps], Stroke::new(1.4_f32, Color32::from_rgb(230, 120, 20))); }
                if let Some(a) = prev_tot { painter.line_segment([a, pt], Stroke::new(2.0_f32, Color32::from_rgb(200, 30, 30))); }
                prev_c = Some(pc); prev_s = Some(ps); prev_tot = Some(pt);
            }

            // Linea verticale tempo di verifica t
            let px_tv = to_px_t(state.tempo_anni, 0.0).x;
            painter.line_segment([Pos2::new(px_tv, plot_t.top()), Pos2::new(px_tv, plot_t.bottom())], Stroke::new(1.2_f32, Color32::from_rgb(30, 150, 60)));

            for s in 0..=4 {
                let f = (s as f64) / 4.0;
                let tv_lbl = if state.asse_tempo_log { 10.0_f64.powf(t_min_a.log10() + f * (t_max_a.log10() - t_min_a.log10())) } else { f * t_max_a };
                let px = plot_t.left() + (f as f32) * plot_t.width();
                painter.text(Pos2::new(px, plot_t.bottom() + 4.0), Align2::CENTER_TOP, format!("{:.2}", tv_lbl), FontId::proportional(9.0), Color32::BLACK);
                let py = plot_t.top() + (f as f32) * plot_t.height();
                painter.text(Pos2::new(plot_t.left() - 5.0, py), Align2::RIGHT_CENTER, format!("{:.1}", f * s_max_mm), FontId::proportional(9.0), Color32::BLACK);
            }

            let mut summary = format!(
                "A t = {:.2} anni: U = {:.1}% | Sc(t) = {:.2} mm (Sc,fin = {:.2} mm) | Ss(t) = {:.2} mm | Stot(t) = {:.2} mm  (t50 = {:.2} a, t90 = {:.2} a)",
                state.tempo_anni, res.u_medio * 100.0, res.sc_t * 10.0, res.sc_tot_finale * 10.0, res.ss_t * 10.0, res.s_tot_t * 10.0, res.t50_glob_anni, res.t90_glob_anni
            );
            if let Some(mp) = resp.hover_pos() {
                if plot_t.contains(mp) {
                    let u = ((mp.x - plot_t.left()) / plot_t.width()).clamp(0.0, 1.0) as f64;
                    let th = if state.asse_tempo_log { 10.0_f64.powf(t_min_a.log10() + u * (t_max_a.log10() - t_min_a.log10())) } else { u * t_max_a };
                    let rh = state.calcola(project, th);
                    summary = format!("Cursore t = {:.2} anni → U = {:.1}% | Sc = {:.2} mm | Ss = {:.2} mm | Stot = {:.2} mm", th, rh.u_medio * 100.0, rh.sc_t * 10.0, rh.ss_t * 10.0, rh.s_tot_t * 10.0);
                }
            }

            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(summary).small().strong().color(Color32::from_rgb(0, 60, 140)));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.add_sized([75.0, 23.0], egui::Button::new("Chiudi")).clicked() { close_clicked = true; }
                });
            });
        });

    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) { close_clicked = true; }
    *open = win_open && !close_clicked;
}
