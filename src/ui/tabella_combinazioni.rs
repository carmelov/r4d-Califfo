use eframe::egui::{self, Color32, FontId, RichText, Stroke};
use crate::constants::*;
use crate::math_engine::{self, CalcContext, pressione_z};
use crate::models::{CaliffoProject, Sollecitazioni, UnitaMisura};
use crate::ui::app::califfo_colors;
use crate::ui::cedimenti::{CedimentiDialog, cedimento_edometrico};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FiltroGruppoComb {
    Tutte,
    SoloSle,
    SoloSlu,
    SoloSlv,
    SoloGlobale,
}

#[derive(Debug, Clone)]
pub struct TabellaCombinazioniDialog {
    pub filtro: FiltroGruppoComb,
    pub nascondi_vuote: bool,
    pub includi_intestazioni: bool,
    pub virgola_decimale: bool,
    pub feedback_copia: String,
}

impl Default for TabellaCombinazioniDialog {
    fn default() -> Self {
        Self {
            filtro: FiltroGruppoComb::Tutte,
            nascondi_vuote: false,
            includi_intestazioni: true,
            virgola_decimale: true,
            feedback_copia: String::new(),
        }
    }
}

#[derive(Debug, Clone)]
struct RigaRisultatoComb {
    gruppo: &'static str,
    tipo_codice: u8,
    num: usize,
    n_u: f64,
    mx_u: f64,
    my_u: f64,
    vx_u: f64,
    vy_u: f64,
    b_eff_u: f64,
    l_eff_u: f64,
    area_eff_u: f64,
    q_contatto_u: f64,
    q_netta_u: f64,
    q_ult_u: f64,
    q_tot_u: f64,
    fs_qult: f64,
    r_scorr_u: f64,
    fs_scorr: f64,
    ced_ed_u: f64,
    prof_attiva_u: f64,
}

fn get_unit(unita: &[UnitaMisura; 5], idx: usize) -> (f64, String, usize) {
    let u = &unita[idx];
    let def = match idx {
        1 => (0.01, "kN", 2),
        2 => (0.0001, "kN·m", 2),
        3 => (100.0, "kPa", 2),
        4 => (10000.0, "kN/m³", 2),
        _ => (0.01, "m", 2),
    };
    if u.descr.is_empty() || u.fattU <= 0.0 {
        (def.0, def.1.to_string(), def.2)
    } else {
        (u.fattU as f64, u.descr.clone(), u.digit.max(0) as usize)
    }
}

fn fmt_num(val: f64, digits: usize, virgola: bool) -> String {
    if !val.is_finite() {
        return "infinito".to_string();
    }
    let s = format!("{:.*}", digits, val);
    if virgola { s.replace('.', ",") } else { s }
}

fn calcola_gruppo(
    project: &CaliffoProject,
    soll: &Sollecitazioni,
    gruppo: &'static str,
    tipo_codice: u8,
    max_comb: usize,
    calc_ctx_base: &CalcContext,
    ced_cfg: &CedimentiDialog,
    nascondi_vuote: bool,
    righe: &mut Vec<RigaRisultatoComb>,
) {
    let (fl, _, _) = get_unit(&project.unita, 0);
    let (ff, _, _) = get_unit(&project.unita, 1);
    let (fm, _, _) = get_unit(&project.unita, 2);
    let (fs, _, _) = get_unit(&project.unita, 3);
    let fatt_ced = if project.unita[0].descr.trim() == "m" || project.unita[0].descr.is_empty() {
        fl * 1000.0
    } else {
        fl
    };
    let eta = (project.gf.alfab as f64) * std::f64::consts::PI / 180.0;
    let beta = (project.gf.alfap as f64) * std::f64::consts::PI / 180.0;
    let mut warn_tmp = Vec::new();
    let p_base = pressione_z(
        project.gf.Hfond as f64, project.gf.q0 as f64, false, soll.approccio,
        &project.gf.str, project.gf.pfalda as f64, &project.m, &mut warn_tmp,
    );
    let steph = if ced_cfg.step_h_cm <= 0.0 { 1.0 } else { ced_cfg.step_h_cm };
    let incr = ced_cfg.perc_incr.max(0.0) / 100.0;
    let mut gf_loc = project.gf.clone();
    gf_loc.sisma = match tipo_codice { 1 => 1, 2 => 2, _ => 0 };
    let n_iter = (soll.numsoll.max(1) as usize).min(max_comb).min(NMAXCOMB);

    for k in 0..n_iter {
        let (n_raw, mx_raw, my_raw, vx_raw, vy_raw) = (
            soll.N[k] as f64, soll.Mx[k] as f64, soll.My[k] as f64,
            soll.Vx[k] as f64, soll.Vy[k] as f64,
        );
        if nascondi_vuote && n_raw.abs() < 1e-9 && mx_raw.abs() < 1e-9 && my_raw.abs() < 1e-9 && vx_raw.abs() < 1e-9 && vy_raw.abs() < 1e-9 {
            continue;
        }
        let mut dw = Vec::new();
        let ik = math_engine::riempi_input(&gf_loc, soll, k, gf_loc.teoria, &project.m, &mut dw);
        let (be, le) = (ik.Be.max(0.0), ik.Le.max(0.0));
        let area_eff = be * le;
        let n_eff_norm = (n_raw * eta.cos() + vy_raw * eta.sin()).abs();
        let q_contatto = if area_eff > 0.0 { n_eff_norm / area_eff } else { 0.0 };
        let q_netta = if area_eff > 0.0 { (q_contatto - p_base * beta.cos()).max(0.0) } else { 0.0 };

        let (q_ult, q_tot, fs_q, r_scorr, fs_s) = if area_eff > 0.0 {
            let mut qk = math_engine::Qlim(&ik, calc_ctx_base).qult;
            if ik.teoria == ROCCIA { qk *= (gf_loc.rdq as f64).powi(2); }
            let qtk = qk * area_eff;
            let fsq = if ik.N > 0.0 { qtk / ik.N } else { f64::INFINITY };
            let rsk = math_engine::calcola_rscorrimento(&ik, ik.sisma, 1.0, 1.0, 1.25, 0.8, 0.0, false);
            let hk = (ik.Vx.powi(2) + ik.Vy.powi(2)).sqrt();
            let fss = if hk > 0.0 { rsk / hk } else { f64::INFINITY };
            (qk, qtk, fsq, rsk, fss)
        } else {
            (0.0, 0.0, f64::INFINITY, 0.0, f64::INFINITY)
        };

        let ced = if area_eff > 0.0 && q_netta > 0.0 {
            cedimento_edometrico(
                q_netta, project.gf.q0 as f64, be, le, project.gf.Hfond as f64,
                &project.gf.str, project.gf.pfalda as f64, soll.approccio,
                &project.m, steph, incr, ced_cfg.criterio,
            )
        } else {
            crate::ui::cedimenti::Cedimento { delta_w: 0.0, profmax: project.gf.Hfond as f64 }
        };

        righe.push(RigaRisultatoComb {
            gruppo, tipo_codice, num: k + 1,
            n_u: n_raw * ff, mx_u: mx_raw * fm, my_u: my_raw * fm, vx_u: vx_raw * ff, vy_u: vy_raw * ff,
            b_eff_u: be * fl, l_eff_u: le * fl, area_eff_u: area_eff * fl * fl,
            q_contatto_u: q_contatto * fs, q_netta_u: q_netta * fs,
            q_ult_u: q_ult * fs, q_tot_u: q_tot * ff, fs_qult: fs_q,
            r_scorr_u: r_scorr * ff, fs_scorr: fs_s,
            ced_ed_u: ced.delta_w * fatt_ced, prof_attiva_u: ced.profmax * fl,
        });
    }
}

fn riga_to_cols(r: &RigaRisultatoComb, digl: usize, digf: usize, digm: usize, digs: usize, virgola: bool) -> [String; 19] {
    [
        r.gruppo.to_string(),
        r.num.to_string(),
        fmt_num(r.n_u, digf, virgola),
        fmt_num(r.mx_u, digm, virgola),
        fmt_num(r.my_u, digm, virgola),
        fmt_num(r.vx_u, digf, virgola),
        fmt_num(r.vy_u, digf, virgola),
        fmt_num(r.b_eff_u, digl, virgola),
        fmt_num(r.l_eff_u, digl, virgola),
        fmt_num(r.area_eff_u, digl + 1, virgola),
        fmt_num(r.q_contatto_u, digs, virgola),
        fmt_num(r.q_netta_u, digs, virgola),
        fmt_num(r.q_ult_u, digs, virgola),
        fmt_num(r.q_tot_u, digf, virgola),
        fmt_num(r.fs_qult, 2, virgola),
        fmt_num(r.r_scorr_u, digf, virgola),
        fmt_num(r.fs_scorr, 2, virgola),
        fmt_num(r.ced_ed_u, 2, virgola),
        fmt_num(r.prof_attiva_u, digl, virgola),
    ]
}

pub fn show_tabella_combinazioni_window(
    ctx: &egui::Context,
    open: &mut bool,
    state: &mut TabellaCombinazioniDialog,
    project: &CaliffoProject,
    calc_ctx: &CalcContext,
    ced_cfg: &CedimentiDialog,
) {
    let (_, dl, digl) = get_unit(&project.unita, 0);
    let (_, df, digf) = get_unit(&project.unita, 1);
    let (_, dm, digm) = get_unit(&project.unita, 2);
    let (_, ds, digs) = get_unit(&project.unita, 3);
    let d_ced = if project.unita[0].descr.trim() == "m" || project.unita[0].descr.is_empty() { "mm".to_string() } else { dl.clone() };

    let mut righe: Vec<RigaRisultatoComb> = Vec::new();
    match state.filtro {
        FiltroGruppoComb::Tutte => {
            calcola_gruppo(project, &project.soll_sle, "SLE", 3, NMAXCOMB, calc_ctx, ced_cfg, state.nascondi_vuote, &mut righe);
            calcola_gruppo(project, &project.soll_st, "SLU", 0, NMAXCOMB, calc_ctx, ced_cfg, state.nascondi_vuote, &mut righe);
            calcola_gruppo(project, &project.soll_si, "SLV/SLD", 1, NMAXCOMB, calc_ctx, ced_cfg, state.nascondi_vuote, &mut righe);
            calcola_gruppo(project, &project.soll_sg, "Globale", 2, 1, calc_ctx, ced_cfg, state.nascondi_vuote, &mut righe);
        }
        FiltroGruppoComb::SoloSle => calcola_gruppo(project, &project.soll_sle, "SLE", 3, NMAXCOMB, calc_ctx, ced_cfg, state.nascondi_vuote, &mut righe),
        FiltroGruppoComb::SoloSlu => calcola_gruppo(project, &project.soll_st, "SLU", 0, NMAXCOMB, calc_ctx, ced_cfg, state.nascondi_vuote, &mut righe),
        FiltroGruppoComb::SoloSlv => calcola_gruppo(project, &project.soll_si, "SLV/SLD", 1, NMAXCOMB, calc_ctx, ced_cfg, state.nascondi_vuote, &mut righe),
        FiltroGruppoComb::SoloGlobale => calcola_gruppo(project, &project.soll_sg, "Globale", 2, 1, calc_ctx, ced_cfg, state.nascondi_vuote, &mut righe),
    }

    let headers = [
        "Tipo".to_string(), "Comb.".to_string(),
        format!("N ({})", df), format!("Mx ({})", dm), format!("My ({})", dm),
        format!("Vx ({})", df), format!("Vy ({})", df),
        format!("B' ({})", dl), format!("L' ({})", dl), format!("A' ({}²)", dl),
        format!("q ({})", ds), format!("q_netta ({})", ds),
        format!("q_ult ({})", ds), format!("Q_ult ({})", df), "R_port".to_string(),
        format!("R_scorr ({})", df), "R_scorr_fs".to_string(),
        format!("w_ed ({})", d_ced), format!("z_att ({})", dl),
    ];

    egui::Window::new("Riepilogo risultati per tutte le combinazioni (SLU / SLV / SLE)")
        .open(open)
        .resizable(true)
        .default_size([1120.0, 560.0])
        .frame(egui::Frame::window(&ctx.style()).fill(califfo_colors::BG_PANEL).stroke(Stroke::new(1.0_f32, califfo_colors::BORDER)))
        .show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("Filtra combinazioni:").strong());
                ui.radio_value(&mut state.filtro, FiltroGruppoComb::Tutte, "Tutte");
                ui.radio_value(&mut state.filtro, FiltroGruppoComb::SoloSle, "Solo SLE (cedimenti)");
                ui.radio_value(&mut state.filtro, FiltroGruppoComb::SoloSlu, "Solo SLU (statiche)");
                ui.radio_value(&mut state.filtro, FiltroGruppoComb::SoloSlv, "Solo SLV/SLD (sismiche)");
                ui.radio_value(&mut state.filtro, FiltroGruppoComb::SoloGlobale, "Globale");
            });
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.checkbox(&mut state.nascondi_vuote, "Nascondi combinazioni nulle");
                ui.separator();
                ui.checkbox(&mut state.includi_intestazioni, "Includi intestazioni");
                ui.checkbox(&mut state.virgola_decimale, "Virgola decimale (Excel IT)");
                ui.separator();
                if ui.button("Copia tabella negli appunti (Excel)").clicked() {
                    let mut out = String::new();
                    if state.includi_intestazioni { out.push_str(&headers.join("\t")); out.push('\n'); }
                    for r in &righe {
                        out.push_str(&riga_to_cols(r, digl, digf, digm, digs, state.virgola_decimale).join("\t"));
                        out.push('\n');
                    }
                    ui.ctx().copy_text(out);
                    state.feedback_copia = format!("Copiate {} righe negli appunti (pronte per Excel).", righe.len());
                }
                if ui.button("Esporta CSV...").clicked() {
                    if let Some(path) = rfd::FileDialog::new().set_file_name("riepilogo_combinazioni_califfo.csv").add_filter("CSV", &["csv"]).save_file() {
                        let sep = if state.virgola_decimale { ";" } else { "," };
                        let mut out = String::new();
                        if state.includi_intestazioni { out.push_str(&headers.join(sep)); out.push('\n'); }
                        for r in &righe {
                            out.push_str(&riga_to_cols(r, digl, digf, digm, digs, state.virgola_decimale).join(sep));
                            out.push('\n');
                        }
                        if std::fs::write(&path, out).is_ok() {
                            state.feedback_copia = format!("Esportato CSV: {}", path.display());
                        }
                    }
                }
            });
            if !state.feedback_copia.is_empty() {
                ui.label(RichText::new(&state.feedback_copia).color(califfo_colors::RESULT_OK).small());
            }
            ui.separator();
            let font_hdr = FontId::proportional(11.0);
            let font_cell = FontId::proportional(11.5);
            egui::ScrollArea::both().auto_shrink([false, false]).show(ui, |ui| {
                egui::Grid::new("tabella_riepilogo_combinazioni_grid").num_columns(headers.len()).striped(true).spacing([6.0, 3.0]).show(ui, |ui| {
                    for h in &headers {
                        egui::Frame::none().fill(califfo_colors::HEADER_BEIGE).inner_margin(egui::Margin::symmetric(5.0, 3.0)).show(ui, |ui| {
                            ui.label(RichText::new(h).font(font_hdr.clone()).strong().color(califfo_colors::TEXT));
                        });
                    }
                    ui.end_row();
                    for r in &righe {
                        let cols = riga_to_cols(r, digl, digf, digm, digs, true);
                        let badge_bg = match r.tipo_codice {
                            3 => Color32::from_rgb(205, 232, 250),
                            1 | 2 => Color32::from_rgb(252, 222, 195),
                            _ => Color32::from_rgb(215, 238, 210),
                        };
                        egui::Frame::none().fill(badge_bg).inner_margin(egui::Margin::symmetric(5.0, 2.0)).show(ui, |ui| {
                            ui.label(RichText::new(&cols[0]).font(font_cell.clone()).strong().color(Color32::BLACK));
                        });
                        for (idx, val) in cols.iter().enumerate().skip(1) {
                            let mut rt = RichText::new(val).font(font_cell.clone());
                            if idx == 7 || idx == 8 { rt = rt.strong().color(califfo_colors::FORMULA_NAVY); }
                            else if idx == 17 { rt = rt.strong().color(Color32::from_rgb(130, 0, 0)); }
                            ui.label(rt);
                        }
                        ui.end_row();
                    }
                });
            });
        });
}
