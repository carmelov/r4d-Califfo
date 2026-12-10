// src/ui/cedimenti_bowles.rs
// Traduzione fedele di CedimentiBowlesDialog.cs / CedimentiBowlesDialog.Designer.cs

use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, Sense, Shape, Stroke, Vec2};
use crate::constants::*;
use crate::math_engine::{determina_gammafi, pressione_z, CedimentoBowles, CedimentoBowlesConIf};
use crate::models::{CaliffoProject, QLimiteInput, UnitaMisura};
use crate::ui::cedimenti_fox::determina_sezione_reagente;

#[derive(Debug, Clone)]
pub struct CedimentiBowlesDialog {
    // Legge la combinazione da considerare
    pub numcomb: usize,
    // Strato 1 (con Eed ed Es mediati sotto appoggio fondazione)
    pub ocr: f64,
    pub fi: f64, // gradi
    pub a: f64,
    pub k0: f64,
    pub v: f64,
    pub eed: f64, // unità interne
    pub es: f64,  // unità interne
    pub h1: f64,  // unità interne (spessore sotto la fondazione)
    // da discorso con reversi: calcolare fi medio degli strati fra fondazione
    // e strato 2 con la formula 2.10 del manuale non limitandola a 2*B, ma
    // estendendo gli strati all'intera altezza dello strato compressibile
    // (5*B o fino allo strato "duro")
    pub h_str_c: f64, // unità interne (altezza strato compressibile)
    // Strato 2 (strato ipotizzato "duro")
    pub ocr2: f64,
    pub fi2: f64, // gradi
    pub a2: f64,
    pub k02: f64,
    pub v2: f64,
    pub eed2: f64, // unità interne
    pub es2: f64,  // unità interne
    pub h2: f64,   // unità interne (ulteriore profondità dopo strato fondazione)
    // Area fondazione e opzioni
    pub b1: f64, // unità interne
    pub l1: f64, // unità interne
    pub reag: usize, // 0=AreaTot, 1=AreaCentr, 2=AreaReag
    pub qpress_meno_lito: bool,
    pub fond_rig: bool,
    pub mostra_descr_bowles: bool,
}

impl Default for CedimentiBowlesDialog {
    fn default() -> Self {
        Self {
            numcomb: 0,
            ocr: 1.0,
            fi: 25.0,
            a: 0.423,
            k0: 0.577,
            v: 0.366,
            eed: 500.0,
            es: 288.66,
            h1: 550.0,
            h_str_c: 500.0,
            ocr2: 1.0,
            fi2: 25.0,
            a2: 0.423,
            k02: 0.577,
            v2: 0.366,
            eed2: 5000.05,
            es2: 2886.59,
            h2: 600.0,
            b1: 100.0,
            l1: 200.0,
            reag: 0,
            qpress_meno_lito: false,
            fond_rig: false,
            mostra_descr_bowles: false,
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

impl CedimentiBowlesDialog {
    pub fn aggiorna_da_ocr_o_fi(&mut self) {
        let fi_r = self.fi * std::f64::consts::PI / 180.0;
        let fi2_r = self.fi2 * std::f64::consts::PI / 180.0;
        self.a = fi_r.sin();
        self.a2 = fi2_r.sin();
        self.k0 = (1.0 - self.a) * self.ocr.max(0.01).powf(self.a);
        self.k02 = (1.0 - self.a2) * self.ocr2.max(0.01).powf(self.a2);
        self.v = self.k0 / (1.0 + self.k0);
        self.v2 = self.k02 / (1.0 + self.k02);
        self.es = self.eed * (1.0 - self.v - 2.0 * self.v * self.v) / (1.0 - self.v).max(1e-6);
        self.es2 = self.eed2 * (1.0 - self.v2 - 2.0 * self.v2 * self.v2) / (1.0 - self.v2).max(1e-6);
    }

    pub fn aggiorna_da_a(&mut self) {
        let fi_r = self.fi * std::f64::consts::PI / 180.0;
        let fi2_r = self.fi2 * std::f64::consts::PI / 180.0;
        self.k0 = (1.0 - fi_r.sin()) * self.ocr.max(0.01).powf(self.a);
        self.k02 = (1.0 - fi2_r.sin()) * self.ocr2.max(0.01).powf(self.a2);
        self.v = self.k0 / (1.0 + self.k0);
        self.v2 = self.k02 / (1.0 + self.k02);
        self.es = self.eed * (1.0 - self.v - 2.0 * self.v * self.v) / (1.0 - self.v).max(1e-6);
        self.es2 = self.eed2 * (1.0 - self.v2 - 2.0 * self.v2 * self.v2) / (1.0 - self.v2).max(1e-6);
    }

    pub fn aggiorna_da_k0(&mut self) {
        self.v = self.k0 / (1.0 + self.k0).max(1e-6);
        self.v2 = self.k02 / (1.0 + self.k02).max(1e-6);
        self.es = self.eed * (1.0 - self.v - 2.0 * self.v * self.v) / (1.0 - self.v).max(1e-6);
        self.es2 = self.eed2 * (1.0 - self.v2 - 2.0 * self.v2 * self.v2) / (1.0 - self.v2).max(1e-6);
    }

    pub fn aggiorna_da_v_o_eed(&mut self) {
        self.es = self.eed * (1.0 - self.v - 2.0 * self.v * self.v) / (1.0 - self.v).max(1e-6);
        self.es2 = self.eed2 * (1.0 - self.v2 - 2.0 * self.v2 * self.v2) / (1.0 - self.v2).max(1e-6);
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
        let ecc_x = if n_val != 0.0 { mx_val / n_val } else { 0.0 };
        let ecc_y = if n_val != 0.0 { my_val / n_val } else { 0.0 };

        match self.reag {
            1 => {
                if n_val != 0.0 {
                    self.b1 = (bf - 2.0 * ecc_y).max(0.0);
                    self.l1 = (lf - 2.0 * ecc_x).max(0.0);
                } else {
                    self.b1 = bf;
                    self.l1 = lf;
                }
            }
            2 => {
                let sez = determina_sezione_reagente(lf, bf, ecc_x, ecc_y);
                self.b1 = if lf > 0.0 { (sez.area * bf / lf).sqrt() } else { 0.0 };
                self.l1 = if bf > 0.0 { self.b1 * lf / bf } else { 0.0 };
            }
            _ => {
                self.b1 = bf;
                self.l1 = lf;
            }
        }
    }

    /// ButtonValoriDefault_Click: fedelissimo a CedimentiBowlesDialog.cs
    pub fn carica_valori_default(&mut self, project: &CaliffoProject) {
        self.aggiorna_dimensioni_reagenti(project);
        let b1 = self.b1;
        let str = &project.gf.str;
        let h_fond = project.gf.Hfond as f64;

        let mut warnings = Vec::new();
        let inp_eq = determina_gammafi(
            QLimiteInput::default(),
            str,
            project.gf.drenata,
            h_fond,
            2.0 * (project.gf.Bfond as f64),
            project.soll_sle.approccio,
            &project.m,
            &mut warnings,
        );

        // se Es dello strato duro è almeno 10 volte l'Es dello strato adiacente
        // essendo Es proporzionale ad Eed, la disuguaglianza vale anche per Eed:
        // se Eed dello strato duro è almeno 10 volte l'Eed dello strato adiacente
        // trova la profondità dello strato ove si trova inserita la fondazione
        let nstrati = (str.nstrati.max(1) as usize).min(NMAXSTR);
        let mut h_da_pc = 0.0;
        let mut k_raggiunto = 0usize;
        for k in 0..nstrati {
            k_raggiunto = k;
            h_da_pc += str.h[k] as f64;
            if h_da_pc >= h_fond {
                break;
            }
        }

        let h1 = (h_da_pc - h_fond).max(0.0);
        let h2 = 6.0 * b1;
        self.h1 = h1;
        self.h2 = h2;

        let mut h_str_c = 5.0 * b1;
        let h_fin_duro = h1 + h2;
        let mut h_fin_comp = h1 - (str.h[k_raggiunto] as f64);
        for k in k_raggiunto..nstrati {
            h_fin_comp += str.h[k] as f64;
            if k + 1 < nstrati && (str.Eed[k + 1] as f64) > 10.0 * (str.Eed[k] as f64) {
                h_str_c = h_fin_comp;
                break;
            }
        }
        if h_str_c > h_fin_duro {
            h_str_c = h_fin_duro;
        }
        if h_str_c <= 0.0 {
            h_str_c = 0.1;
        }

        self.ocr = 1.0;
        self.ocr2 = 1.0;

        let mut fi_deg = inp_eq.fi * 180.0 / std::f64::consts::PI;
        if h_str_c > 0.11 {
            let mut tan_fi = 0.0;
            let mut cum = 0.0;
            for k in k_raggiunto..nstrati {
                let mut hs = if k == k_raggiunto { h1 } else { str.h[k] as f64 };
                if cum + hs > h_str_c {
                    hs = (h_str_c - cum).max(0.0);
                }
                tan_fi += hs * ((str.fi[k] as f64) * std::f64::consts::PI / 180.0).tan();
                cum += hs;
                if cum >= h_str_c - 1e-6 {
                    break;
                }
            }
            if h_str_c > 0.0 {
                fi_deg = (tan_fi / h_str_c).atan() * 180.0 / std::f64::consts::PI;
            }
        }
        self.fi = fi_deg;
        self.fi2 = fi_deg;

        let fi_rad = fi_deg * std::f64::consts::PI / 180.0;
        let a = fi_rad.sin();
        self.a = a;
        self.a2 = a;
        let k0 = 1.0 - a;
        self.k0 = k0;
        self.k02 = k0;
        let v = k0 / (1.0 + k0);
        self.v = v;
        self.v2 = v;

        let mut eed = inp_eq.Eed;
        let eed2 = 10.0001 * eed;
        self.eed2 = eed2;
        self.es2 = eed2 * (1.0 - v - 2.0 * v * v) / (1.0 - v);

        if h_str_c > 0.11 {
            let mut eed_sum = 0.0;
            let mut cum = 0.0;
            for k in k_raggiunto..nstrati {
                let mut hs = if k == k_raggiunto { h1 } else { str.h[k] as f64 };
                if cum + hs > h_str_c {
                    hs = (h_str_c - cum).max(0.0);
                }
                eed_sum += hs * (str.Eed[k] as f64);
                cum += hs;
                if cum >= h_str_c - 1e-6 {
                    break;
                }
            }
            if h_str_c > 0.0 {
                eed = eed_sum / h_str_c;
            }
        }

        self.eed = eed;
        self.es = eed * (1.0 - v - 2.0 * v * v) / (1.0 - v);
        if self.es2 >= 10.0 * self.es && h_str_c > h_fin_duro {
            h_str_c = h_fin_duro;
        }
        self.h_str_c = h_str_c;
    }
}
fn draw_bowles_pianta(
    ui: &mut egui::Ui,
    state: &CedimentiBowlesDialog,
    project: &CaliffoProject,
    ecc_x: f64,
    ecc_y: f64,
) {
    let largh = 212.0_f32;
    let alt = 154.0_f32;
    // Legge l'opzione dell'area e disegna lo schema
    let (resp, p) = ui.allocate_painter(Vec2::new(largh, alt), Sense::hover());
    let ox = resp.rect.left();
    let oy = resp.rect.top();

    let black = Color32::BLACK;
    let maroon = Color32::from_rgb(128, 0, 0);
    let silver = Color32::from_rgb(192, 192, 192);
    let pink_reag = Color32::from_rgb(240, 206, 200);
    let font = FontId::proportional(10.5);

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

    let r_tot = Rect::from_min_size(
        Pos2::new(cx - lf * 0.5 * scala_dis, cy - bf * 0.5 * scala_dis),
        Vec2::new(lf * scala_dis, bf * scala_dis),
    );
    p.rect_filled(r_tot, 0.0, silver);
    p.rect_stroke(r_tot, 0.0, Stroke::new(2.0_f32, black));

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
                Pos2::new(cx + (lf * 0.5 - l1_f) * scala_dis, cy - bf * 0.5 * scala_dis),
                Vec2::new(l1_f * scala_dis, b1_f * scala_dis),
            );
            p.rect_filled(r_eff, 0.0, pink_reag);
            p.rect_stroke(r_eff, 0.0, stroke_reag);
        }
        2 => {
            let sez = determina_sezione_reagente(lf as f64, bf as f64, ecc_x, ecc_y);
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

    let pt_c = Pos2::new(
        cx + (ecc_x as f32) * scala_dis,
        cy - (ecc_y as f32) * scala_dis,
    );
    p.circle_filled(pt_c, 2.5, pink_reag);
    p.circle_stroke(pt_c, 2.5, Stroke::new(1.5_f32, maroon));

    p.text(Pos2::new(cx + 3.0 - lf * 0.5 * scala_dis, cy - 12.0), Align2::LEFT_TOP, "B", font.clone(), black);
    p.text(Pos2::new(cx + 3.0, cy + bf * 0.5 * scala_dis - 15.0), Align2::LEFT_TOP, "L", font.clone(), black);
    p.text(Pos2::new(cx - 10.0, oy + 2.0), Align2::LEFT_TOP, "Y", font.clone(), black);
    // Indica con X ed Y gli assi cartesiani
    // Scrive L
    // Scrive B
    p.text(Pos2::new(ox + largh - 15.0, cy + 2.0), Align2::LEFT_TOP, "X", font, black);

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
pub fn show_cedimenti_bowles_dialog(
    ctx: &egui::Context,
    open: &mut bool,
    state: &mut CedimentiBowlesDialog,
    project: &CaliffoProject,
) {
    let mut chiudi = false;
    let border = Stroke::new(1.0_f32, Color32::from_rgb(128, 128, 128));
    let box_green = Color32::from_rgb(192, 220, 192);
    let box_peach = Color32::from_rgb(255, 218, 185);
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
    let ecc_x = if n_val != 0.0 { mx_val / n_val } else { 0.0 };
    let ecc_y = if n_val != 0.0 { my_val / n_val } else { 0.0 };

    // Vincoli sullo spessore dello strato compressibile HStrC
    let mut h_str_c = 5.0 * state.b1;
    let h_str_duro = state.h1 + state.h2;
    if state.es2 >= 10.0 * state.es {
        if h_str_c > h_str_duro {
            h_str_c = h_str_duro;
        }
        if h_str_c <= 0.0 {
            h_str_c = 0.1;
        }
    }
    state.h_str_c = h_str_c;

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

    let mut qpress = qpress_raw;
    if state.qpress_meno_lito {
        qpress -= qlito;
    }

    let (mut deforms, mut deformc) = if state.es != 0.0 && state.b1 > 0.0 && state.l1 > 0.0 {
        let ds_spig = CedimentoBowles(state.b1, state.l1, h_str_c, qpress, state.es, state.v, project.gf.Hfond as f64);
        let b1 = state.b1;
        let l1 = state.l1;
        let dc = if ecc_x.abs() <= l1 * 0.5 && ecc_y.abs() <= b1 * 0.5 {
            CedimentoBowlesConIf(b1 * 0.5 - ecc_y, l1 * 0.5 - ecc_x, b1, l1, h_str_c, qpress, state.es, state.v, project.gf.Hfond as f64)
                + CedimentoBowlesConIf(b1 * 0.5 + ecc_y, l1 * 0.5 - ecc_x, b1, l1, h_str_c, qpress, state.es, state.v, project.gf.Hfond as f64)
                + CedimentoBowlesConIf(b1 * 0.5 + ecc_y, l1 * 0.5 + ecc_x, b1, l1, h_str_c, qpress, state.es, state.v, project.gf.Hfond as f64)
                + CedimentoBowlesConIf(b1 * 0.5 - ecc_y, l1 * 0.5 + ecc_x, b1, l1, h_str_c, qpress, state.es, state.v, project.gf.Hfond as f64)
        } else if ecc_x.abs() > l1 * 0.5 && ecc_y.abs() <= b1 * 0.5 {
            if ecc_x < 0.0 {
                CedimentoBowles(b1 * 0.5 - ecc_y, l1 * 0.5 - ecc_x, h_str_c, qpress, state.es, state.v, project.gf.Hfond as f64)
                    - CedimentoBowles(b1 * 0.5 - ecc_y, -l1 * 0.5 - ecc_x, h_str_c, qpress, state.es, state.v, project.gf.Hfond as f64)
            } else {
                CedimentoBowles(b1 * 0.5 - ecc_y, l1 * 0.5 + ecc_x, h_str_c, qpress, state.es, state.v, project.gf.Hfond as f64)
                    - CedimentoBowles(b1 * 0.5 - ecc_y, -l1 * 0.5 + ecc_x, h_str_c, qpress, state.es, state.v, project.gf.Hfond as f64)
            }
        } else if ecc_x.abs() <= l1 * 0.5 && ecc_y.abs() > b1 * 0.5 {
            if ecc_y < 0.0 {
                CedimentoBowles(b1 * 0.5 - ecc_y, l1 * 0.5 - ecc_x, h_str_c, qpress, state.es, state.v, project.gf.Hfond as f64)
                    - CedimentoBowles(-b1 * 0.5 - ecc_y, l1 * 0.5 - ecc_x, h_str_c, qpress, state.es, state.v, project.gf.Hfond as f64)
            } else {
                CedimentoBowles(b1 * 0.5 + ecc_y, l1 * 0.5 - ecc_x, h_str_c, qpress, state.es, state.v, project.gf.Hfond as f64)
                    - CedimentoBowles(-b1 * 0.5 + ecc_y, l1 * 0.5 - ecc_x, h_str_c, qpress, state.es, state.v, project.gf.Hfond as f64)
            }
        } else {
            CedimentoBowles(b1 * 0.5 - ecc_y, l1 * 0.5 - ecc_x, h_str_c, qpress, state.es, state.v, project.gf.Hfond as f64)
                - CedimentoBowles(b1 * 0.5 - ecc_y, -l1 * 0.5 - ecc_x, h_str_c, qpress, state.es, state.v, project.gf.Hfond as f64)
                - CedimentoBowles(-b1 * 0.5 - ecc_y, l1 * 0.5 - ecc_x, h_str_c, qpress, state.es, state.v, project.gf.Hfond as f64)
                + CedimentoBowles(-b1 * 0.5 - ecc_y, -l1 * 0.5 - ecc_x, h_str_c, qpress, state.es, state.v, project.gf.Hfond as f64)
        };
        (ds_spig, dc)
    } else {
        (0.0, 0.0)
    };

    if state.fond_rig {
        deforms *= 0.93;
        deformc *= 0.93;
    }

    let ro_box = |ui: &mut egui::Ui, w: f32, bg: Color32, txt: String| {
        let (r, p) = ui.allocate_painter(Vec2::new(w, 20.0), Sense::hover());
        p.rect_filled(r.rect, 0.0, bg);
        p.rect_stroke(r.rect, 0.0, border);
        p.text(r.rect.center(), Align2::CENTER_CENTER, txt, FontId::proportional(11.5), Color32::BLACK);
    };

    let bold_label = |ui: &mut egui::Ui, text: &str| {
        let gal = ui.painter().layout_no_wrap(text.to_string(), FontId::proportional(11.5), Color32::BLACK);
        let (resp, p) = ui.allocate_painter(gal.size(), Sense::hover());
        p.galley(resp.rect.min, gal.clone(), Color32::BLACK);
        p.galley(resp.rect.min + Vec2::new(0.45, 0.0), gal, Color32::BLACK);
    };

    egui::Window::new("Cedimento elastico (con formula di Bowles)")
        .open(open)
        .resizable(false)
        .collapsible(false)
        .fixed_size([1030.0, 386.0])
        .show(ctx, |ui| {
            // Riga superiore: CombAttiva + sollecitazioni SLE
            ui.horizontal(|ui| {
                let mut comb_changed = false;
                egui::ComboBox::from_id_salt("Bowles_CombAttiva")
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
                // COLONNA SINISTRA: groupBox1 ("Parametri di calcolo", 548 px)
                egui::Frame::none().stroke(border).inner_margin(6.0).show(ui, |ui| {
                    ui.vertical(|ui| {
                        ui.set_min_size(Vec2::new(540.0, 326.0));
                        ui.set_max_width(540.0);
                         bold_label(ui, "Parametri di calcolo");
                        ui.add_space(2.0);

                        // Intestazione delle due colonne
                        ui.horizontal(|ui| {
                            ui.add_sized([296.0, 16.0], egui::Label::new("Strato (con Eed ed Es mediati) sotto ad appoggio fondazione"));
                            ui.add_sized([240.0, 16.0], egui::Label::new("Strato ipotizzato \"duro\" sotto strato fondazione"));
                        });
                        ui.add_space(2.0);

                        macro_rules! pair_row {
                            ($lbl:expr, $tip:expr, $v1:expr, $v2:expr, $dig:expr, $scale:expr, $bold:expr, $on_chg:block) => {{
                                ui.horizontal(|ui| {
                                    ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                                        ui.set_min_width(148.0);
                                        ui.set_max_width(148.0);
                                        let l = ui.label($lbl);
                                        if !$tip.is_empty() { l.on_hover_text($tip); }
                                    });
                                    let fnt = if $bold { FontId::new(11.5, egui::FontFamily::Monospace) } else { font_sm.clone() };
                                    let tc = if $bold { Color32::from_rgb(0, 0, 95) } else { Color32::BLACK };
                                    let mut t1 = format!("{:.*}", $dig, $v1 * $scale);
                                    let r1 = ui.add_sized([78.0, 18.0], egui::TextEdit::singleline(&mut t1).horizontal_align(egui::Align::RIGHT).text_color(tc).font(fnt.clone()));
                                    let r1 = if !$tip.is_empty() { r1.on_hover_text($tip) } else { r1 };
                                    if r1.changed() {
                                        if let Ok(v) = t1.replace(',', ".").parse::<f64>() { $v1 = v / $scale; $on_chg }
                                    }
                                    ui.add_space(226.0);
                                    let mut t2 = format!("{:.*}", $dig, $v2 * $scale);
                                    let r2 = ui.add_sized([78.0, 18.0], egui::TextEdit::singleline(&mut t2).horizontal_align(egui::Align::RIGHT).text_color(tc).font(fnt));
                                    let r2 = if !$tip.is_empty() { r2.on_hover_text($tip) } else { r2 };
                                    if r2.changed() {
                                        if let Ok(v) = t2.replace(',', ".").parse::<f64>() { $v2 = v / $scale; $on_chg }
                                    }
                                });
                            }};
                        }

                        pair_row!("OCR:", "Fattore di sovraconsolidazione", state.ocr, state.ocr2, 1, 1.0, false, { state.aggiorna_da_ocr_o_fi(); });
                        pair_row!("fi:", "Angolo di attrito interno del terreno", state.fi, state.fi2, 1, 1.0, false, { state.aggiorna_da_ocr_o_fi(); });
                        pair_row!("a=sin(fi):", "", state.a, state.a2, 3, 1.0, false, { state.aggiorna_da_a(); });
                        pair_row!("k0=(1-sin(fi))·OCR^a:", "", state.k0, state.k02, 3, 1.0, false, { state.aggiorna_da_k0(); });
                        ui.separator();
                        pair_row!("ν=k0/(1+k0):", "Coefficiente di Poisson", state.v, state.v2, 3, 1.0, true, { state.aggiorna_da_v_o_eed(); });
                        pair_row!(&format!("Eed ({}):", ds), "Modulo edometrico", state.eed, state.eed2, digs, fs, false, { state.aggiorna_da_v_o_eed(); });

                        // Riga Es + Es2 + nota ("Duro" se Es >= 10 Es strato precedente)
                        ui.horizontal(|ui| {
                            ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                                ui.set_min_width(148.0);
                                ui.set_max_width(148.0);
                                ui.label("Es=Eed*(1-ν-2*ν²)/(1-ν):");
                            });
                            let fnt_b = FontId::new(11.5, egui::FontFamily::Monospace);
                            let tc_b = Color32::from_rgb(0, 0, 95);
                            let mut t1 = format!("{:.*}", digs, state.es * fs);
                            if ui.add_sized([78.0, 18.0], egui::TextEdit::singleline(&mut t1).horizontal_align(egui::Align::RIGHT).text_color(tc_b).font(fnt_b.clone())).on_hover_text("Modulo di Young").changed() {
                                if let Ok(v) = t1.replace(',', ".").parse::<f64>() { state.es = v / fs; }
                            }
                            ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                                ui.set_min_width(218.0);
                                ui.set_max_width(218.0);
                                ui.label(egui::RichText::new("(\"Duro\" se Es >= 10 Es strato precedente)").small());
                            });
                            let mut t2 = format!("{:.*}", digs, state.es2 * fs);
                            if ui.add_sized([78.0, 18.0], egui::TextEdit::singleline(&mut t2).horizontal_align(egui::Align::RIGHT).text_color(tc_b).font(fnt_b)).on_hover_text("Modulo di Young").changed() {
                                if let Ok(v) = t2.replace(',', ".").parse::<f64>() { state.es2 = v / fs; }
                            }
                        });

                        // Riga H1 e H2
                        ui.horizontal(|ui| {
                            ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                                ui.set_min_width(148.0);
                                ui.set_max_width(148.0);
                                ui.label(format!("Spessore sotto fond. ({}):", dl));
                            });
                            let mut th1 = format!("{:.*}", digl, state.h1 * fl);
                            if ui.add_sized([78.0, 18.0], egui::TextEdit::singleline(&mut th1).horizontal_align(egui::Align::RIGHT).font(font_sm.clone())).on_hover_text("H1 (spessore sotto la fondazione)").changed() {
                                if let Ok(v) = th1.replace(',', ".").parse::<f64>() { state.h1 = (v / fl).max(0.0); }
                            }
                            ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                                ui.set_min_width(218.0);
                                ui.set_max_width(218.0);
                                ui.label(egui::RichText::new(format!("Ulteriore profondità dopo strato fond. ({}):", dl)).small());
                            });
                            let mut th2 = format!("{:.*}", digl, state.h2 * fl);
                            if ui.add_sized([78.0, 18.0], egui::TextEdit::singleline(&mut th2).horizontal_align(egui::Align::RIGHT).font(font_sm.clone())).on_hover_text("H2 (spessore strato sottostante)").changed() {
                                if let Ok(v) = th2.replace(',', ".").parse::<f64>() { state.h2 = (v / fl).max(0.0); }
                            }
                        });

                        // Riga HStrC
                        ui.horizontal(|ui| {
                            ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                                ui.set_min_width(196.0);
                                ui.set_max_width(196.0);
                                ui.label(format!("Altezza strato compressibile ({}):", dl));
                            });
                            let mut thc = format!("{:.*}", digl, state.h_str_c * fl);
                            ui.add_sized([60.0, 18.0], egui::TextEdit::singleline(&mut thc).interactive(false).horizontal_align(egui::Align::RIGHT).font(font_sm.clone())).on_hover_text("Altezza strato compressibile");
                            ui.label(egui::RichText::new("(= 5*B, oppure fino allo strato \"duro\")").small());
                        });

                        ui.add_space(3.0);
                        ui.add(egui::Label::new(egui::RichText::new("I vari parametri sono interdipendenti secondo le varie formule. La variazione manuale di un parametro coinvolge soltanto i parametri successivi.").small()).wrap());
                        ui.add_space(3.0);

                        ui.horizontal(|ui| {
                            ui.add_space(130.0);
                            if ui.add_sized([130.0, 22.0], egui::Button::new("Valori di default")).clicked() {
                                state.carica_valori_default(project);
                            }
                        });

                        ui.add_space(2.0);
                        ui.add(egui::Label::new(egui::RichText::new("I valori di default sono i valori dei parametri geotecnici di calcolo del terreno equivalente (vedi schermata principale).").small()).wrap());
                    });
                });
                ui.add_space(6.0);
                // COLONNA DESTRA: Formula Bowles + Qpress/Qlito + groupBox2 + 2 Cedimenti + Chiudi
                ui.vertical(|ui| {
                    ui.set_width(464.0);
                    bold_label(ui, "w=q*b'*(1-ν^2)/Es*Is*If");
                    ui.add_space(3.0);

                    if ui.add_sized([185.0, 23.0], egui::Button::new("Descrizione formula di Bowles")).clicked() {
                        state.mostra_descr_bowles = !state.mostra_descr_bowles;
                    }
                    ui.add_space(4.0);

                    ui.horizontal(|ui| {
                        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                            ui.set_min_width(336.0);
                            ui.set_max_width(336.0);
                            ui.label("q: incremento pressione alla quota di imposta fondazione:");
                        });
                        ro_box(ui, 85.0, box_green, format!("{:.*}", digs, qpress_raw * fs)); ui.interact(ui.min_rect(), ui.id().with("qpress_tip"), Sense::hover()).on_hover_text("Sovrapressione alla quota di imposta fondazione");
                        ui.label(format!("({})", ds));
                    });
                    ui.horizontal(|ui| {
                        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                            ui.set_min_width(336.0);
                            ui.set_max_width(336.0);
                            ui.label("q0: pressione litostatica alla quota di imposta fondazione:");
                        });
                        ro_box(ui, 85.0, box_green, format!("{:.*}", digs, qlito * fs)); ui.interact(ui.min_rect(), ui.id().with("qlito_tip"), Sense::hover()).on_hover_text("Pressione litostatica alla quota di imposta fondazione");
                        ui.label(format!("({})", ds));
                    });

                    ui.add_space(2.0);
                    ui.horizontal(|ui| {
                        ui.label("ν: coefficiente di Poisson");
                        ui.add_space(24.0);
                        ui.label("Es: modulo di elasticità terreno");
                    });

                    ui.add_space(2.0);
                    ui.checkbox(&mut state.qpress_meno_lito, "Considerare q=N/A-q0 come pressione di contatto nella formula");
                    ui.checkbox(&mut state.fond_rig, "Fondazione rigida (w'=w*0.93)");
                    ui.add_space(4.0);

                    ui.horizontal(|ui| {
                        // groupBox2: Area fondazione
                        egui::Frame::none().stroke(border).inner_margin(6.0).show(ui, |ui| {
                            ui.vertical(|ui| {
                                bold_label(ui, "Area fondazione");
                                ui.horizontal_top(|ui| {
                                    ui.vertical(|ui| {
                                        ui.set_width(116.0);
                                        if ui.radio_value(&mut state.reag, 0, "Area totale").changed() { state.aggiorna_dimensioni_reagenti(project); }
                                        if ui.radio_value(&mut state.reag, 1, "Area efficace").changed() { state.aggiorna_dimensioni_reagenti(project); }
                                        if ui.radio_value(&mut state.reag, 2, "Area reagente").changed() { state.aggiorna_dimensioni_reagenti(project); }
                                        ui.add_space(4.0);

                                        ui.horizontal(|ui| {
                                            ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                                                ui.set_min_width(54.0);
                                                ui.set_max_width(54.0);
                                                ui.label(format!("B ({}):", dl));
                                            });
                                            let mut tb = format!("{:.*}", digl, state.b1 * fl);
                                            if ui.add_sized([58.0, 18.0], egui::TextEdit::singleline(&mut tb).horizontal_align(egui::Align::RIGHT).font(font_sm.clone())).on_hover_text("Base").changed() {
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
                                            if ui.add_sized([58.0, 18.0], egui::TextEdit::singleline(&mut tl).horizontal_align(egui::Align::RIGHT).font(font_sm.clone())).on_hover_text("Lunghezza").changed() {
                                                if let Ok(v) = tl.replace(',', ".").parse::<f64>() { state.l1 = (v / fl).max(0.0); }
                                            }
                                        });
                                        ui.horizontal(|ui| {
                                            ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                                                ui.set_min_width(54.0);
                                                ui.set_max_width(54.0);
                                                ui.label("Area (m²):");
                                            });
                                            ro_box(ui, 58.0, box_green, format!("{:.2}", state.b1 * state.l1 / 10000.0));
                                        });
                                    });

                                    draw_bowles_pianta(ui, state, project, ecc_x, ecc_y);
                                });
                            });
                        });

                        ui.add_space(6.0);

                        // Cedimenti (mm): allo spigolo + al punto di applicazione del carico + Chiudi
                        ui.vertical(|ui| {
                            ui.set_width(104.0);
                             bold_label(ui, "Cedimenti (mm):");
                            ui.label("allo spigolo:");
                            ro_box(ui, 102.0, box_peach, format!("{:.2}", deforms * 10.0));
                            ui.add_space(4.0);
                            ui.add(egui::Label::new("al punto di applicazione del carico:").wrap());
                            // Scrive il risultato nella finestra
                            ro_box(ui, 102.0, box_peach, format!("{:.2}", deformc * 10.0));
                            ui.add_space(6.0);
                            if ui.add_sized([102.0, 24.0], egui::Button::new(&crate::ui::language::tr("Chiudi"))).clicked() {
                                chiudi = true;
                            }
                        });
                    });
                });
            });
        });

    crate::ui::descr_bowles::show_descr_bowles_dialog(ctx, &mut state.mostra_descr_bowles);
    if false {
        egui::Window::new("Formula di Bowles")
            .collapsible(false)
            .resizable(false)
            .default_width(450.0)
            .show(ctx, |ui| {
                // Come discusso sul forum del bar ingegneria, conviene usare altro modo:
                // si calcola quale somma del contributo dei rettangoli originabili
                // nel centro di pressione se interno alla sezione
                ui.add(egui::Label::new("Il metodo di Bowles (1987) valuta il cedimento elastico immediato allo spigolo di un'area rettangolare flessibile caricata uniformemente su uno strato compressibile di spessore finito H mediante i fattori di forma Is e di profondità If di Steinbrenner / Fox.\n\nPer il cedimento in un punto generico (centro di pressione) la fondazione viene suddivisa nei quattro rettangoli aventi vertice in comune nel punto considerato.").wrap());
                ui.add_space(6.0);
                if ui.button("OK").clicked() {
                    state.mostra_descr_bowles = false;
                }
            });
    }

    if chiudi {
        *open = false;
    }
}
