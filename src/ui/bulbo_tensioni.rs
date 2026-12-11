// src/ui/bulbo_tensioni.rs
// Calcolo e rappresentazione grafica 2D delle isobare di sovratensione verticale (bulbo delle tensioni)
// secondo Boussinesq (sovrapposizione di aree rettangolari caricate)

use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, Sense, Stroke, Vec2};
use std::f64::consts::PI;
use crate::constants::NMAXCOMB;
use crate::math_engine::pressione_z;
use crate::models::{CaliffoProject, UnitaMisura};
use crate::ui::cedimenti_fox::determina_sezione_reagente;

#[derive(Debug, Clone, Copy, Default)]
pub struct CaricoAdiacente {
    pub attivo: bool,
    pub x1: f64, // cm rispetto all'asse della fondazione principale
    pub x2: f64, // cm
    pub q: f64,  // daN/cm^2
}

#[derive(Debug, Clone)]
pub struct BulboTensioniDialog {
    pub numcomb: usize,
    pub sezione_lungo_l: bool, // false = piano (B, z), true = piano (L, z)
    pub reag: usize,           // 0 = Totale, 1 = Centrata, 2 = Reagente
    pub qpress_meno_lito: bool,
    pub mostra_isobare: bool,
    pub mostra_mappa_colori: bool,
    pub mostra_strati: bool,
    pub n_livelli: usize,
    pub prof_max_mult: f64,    // moltiplicatore di B per profondita' massima (es. 3.0 * B)
    pub larg_max_mult: f64,    // moltiplicatore di B per semi-larghezza finestra (es. 2.0 * B)
    pub b1: f64,
    pub l1: f64,
    pub carichi_extra: [CaricoAdiacente; 3],
}

impl Default for BulboTensioniDialog {
    fn default() -> Self {
        Self {
            numcomb: 0,
            sezione_lungo_l: false,
            reag: 0,
            qpress_meno_lito: false,
            mostra_isobare: true,
            mostra_mappa_colori: true,
            mostra_strati: true,
            n_livelli: 9, // 10%, 20%, ..., 90%
            prof_max_mult: 3.0,
            larg_max_mult: 2.0,
            b1: 100.0,
            l1: 200.0,
            carichi_extra: [CaricoAdiacente::default(); 3],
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

/// Fattore di influenza I5 di Boussinesq sotto lo spigolo di un rettangolo carico b x l a profondita' z
pub fn boussinesq_corner_i5(b: f64, l: f64, z: f64) -> f64 {
    if b <= 1e-9 || l <= 1e-9 {
        return 0.0;
    }
    if z <= 1e-6 {
        return 0.25;
    }
    let m = b / z;
    let n = l / z;
    let m2 = m * m;
    let n2 = n * n;
    let rad = (m2 + n2 + 1.0).sqrt();
    let t1 = (2.0 * m * n * rad / (m2 + n2 + m2 * n2 + 1.0)) * ((m2 + n2 + 2.0) / (m2 + n2 + 1.0));
    let num = 2.0 * m * n * rad;
    let den = m2 + n2 + 1.0 - m2 * n2;
    let mut t2 = num.atan2(den);
    if t2 < 0.0 {
        t2 += PI;
    }
    (t1 + t2) / (4.0 * PI)
}

/// Sovratensione verticale d_sigma_z (daN/cm^2) in un punto (x, y, z) per un rettangolo [x1, x2] x [y1, y2] carico con pressione q
pub fn boussinesq_rect_stress(x: f64, y: f64, z: f64, x1: f64, x2: f64, y1: f64, y2: f64, q: f64) -> f64 {
    if q.abs() <= 1e-12 || x2 <= x1 || y2 <= y1 {
        return 0.0;
    }
    if z <= 1e-4 {
        return if x >= x1 && x <= x2 && y >= y1 && y <= y2 { q } else { 0.0 };
    }
    let signed_corner = |dx: f64, dy: f64| -> f64 {
        let sx = if dx >= 0.0 { 1.0 } else { -1.0 };
        let sy = if dy >= 0.0 { 1.0 } else { -1.0 };
        sx * sy * boussinesq_corner_i5(dx.abs(), dy.abs(), z)
    };
    let i_tot = signed_corner(x2 - x, y2 - y)
        - signed_corner(x1 - x, y2 - y)
        - signed_corner(x2 - x, y1 - y)
        + signed_corner(x1 - x, y1 - y);
    q * i_tot.max(0.0)
}

/// Scala cromatica continua verde -> giallo -> arancio -> rosso scuro (stile mappa tensionale)
fn stress_color(t_raw: f64) -> Color32 {
    let t = t_raw.clamp(0.0, 1.0);
    let stops: [(f64, (u8, u8, u8)); 6] = [
        (0.00, (130, 215, 110)), // verde chiaro
        (0.20, (195, 235, 100)), // verde-giallo
        (0.40, (255, 240, 85)),  // giallo
        (0.60, (255, 180, 50)),  // arancio
        (0.80, (235, 90, 35)),   // rosso-arancio
        (1.00, (175, 20, 20)),   // rosso intenso
    ];
    for w in stops.windows(2) {
        let (t0, c0) = w[0];
        let (t1, c1) = w[1];
        if t >= t0 && t <= t1 {
            let u = ((t - t0) / (t1 - t0)).clamp(0.0, 1.0);
            let r = (c0.0 as f64 + u * (c1.0 as f64 - c0.0 as f64)).round() as u8;
            let g = (c0.1 as f64 + u * (c1.1 as f64 - c0.1 as f64)).round() as u8;
            let b = (c0.2 as f64 + u * (c1.2 as f64 - c0.2 as f64)).round() as u8;
            return Color32::from_rgb(r, g, b);
        }
    }
    Color32::from_rgb(175, 20, 20)
}

impl BulboTensioniDialog {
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

    pub fn calcola_dsigma(&self, x: f64, z: f64, q_fond: f64) -> f64 {
        let (w_sez, w_out) = if self.sezione_lungo_l {
            (self.l1, self.b1)
        } else {
            (self.b1, self.l1)
        };
        let mut sig = boussinesq_rect_stress(
            x, 0.0, z,
            -0.5 * w_sez, 0.5 * w_sez,
            -0.5 * w_out, 0.5 * w_out,
            q_fond,
        );
        for c in &self.carichi_extra {
            if c.attivo && c.q.abs() > 1e-12 && c.x2 > c.x1 {
                sig += boussinesq_rect_stress(
                    x, 0.0, z,
                    c.x1, c.x2,
                    -0.5 * w_out, 0.5 * w_out,
                    c.q,
                );
            }
        }
        sig
    }
}

/// Estrae i segmenti di isolinea per soglia `level` su una griglia regolare 2D tramite Marching Squares
fn marching_squares_segments(grid: &[Vec<f64>], xs: &[f64], zs: &[f64], level: f64) -> Vec<((f64, f64), (f64, f64))> {
    let nz = zs.len();
    let nx = xs.len();
    let mut segs = Vec::new();
    if nz < 2 || nx < 2 {
        return segs;
    }
    let interp = |p1: (f64, f64), v1: f64, p2: (f64, f64), v2: f64| -> (f64, f64) {
        let dv = v2 - v1;
        let t = if dv.abs() < 1e-12 { 0.5 } else { ((level - v1) / dv).clamp(0.0, 1.0) };
        (p1.0 + t * (p2.0 - p1.0), p1.1 + t * (p2.1 - p1.1))
    };

    for j in 0..(nz - 1) {
        for i in 0..(nx - 1) {
            let v00 = grid[j][i];
            let v10 = grid[j][i + 1];
            let v11 = grid[j + 1][i + 1];
            let v01 = grid[j + 1][i];
            let mut idx = 0u8;
            if v00 >= level { idx |= 1; }
            if v10 >= level { idx |= 2; }
            if v11 >= level { idx |= 4; }
            if v01 >= level { idx |= 8; }
            if idx == 0 || idx == 15 {
                continue;
            }
            let p00 = (xs[i], zs[j]);
            let p10 = (xs[i + 1], zs[j]);
            let p11 = (xs[i + 1], zs[j + 1]);
            let p01 = (xs[i], zs[j + 1]);

            let top = interp(p00, v00, p10, v10);
            let right = interp(p10, v10, p11, v11);
            let bottom = interp(p01, v01, p11, v11);
            let left = interp(p00, v00, p01, v01);

            match idx {
                1 | 14 => segs.push((left, top)),
                2 | 13 => segs.push((top, right)),
                3 | 12 => segs.push((left, right)),
                4 | 11 => segs.push((right, bottom)),
                5 => { segs.push((left, top)); segs.push((right, bottom)); }
                6 | 9 => segs.push((top, bottom)),
                7 | 8 => segs.push((left, bottom)),
                10 => { segs.push((top, right)); segs.push((left, bottom)); }
                _ => {}
            }
        }
    }
    segs
}

pub fn show_bulbo_tensioni_dialog(
    ctx: &egui::Context,
    open: &mut bool,
    state: &mut BulboTensioniDialog,
    project: &CaliffoProject,
) {
    if !*open { return; }

    let (fl, ul, digl) = get_unit(&project.unita, 0);
    let (ff, uf, digf) = get_unit(&project.unita, 1);
    let (fp, up, digp) = get_unit(&project.unita, 3);

    let soll = &project.soll_sle;
    let n_comb = (soll.numsoll.max(0) as usize).min(NMAXCOMB);
    if state.numcomb >= n_comb { state.numcomb = 0; }
    let idx = state.numcomb;

    let eta = (project.gf.alfab as f64).to_radians();
    let beta = (project.gf.alfap as f64).to_radians();
    let n_val = if n_comb > 0 { ((soll.N[idx] as f64) * eta.cos() + (soll.Vy[idx] as f64) * eta.sin()).abs() } else { 0.0 };
    let area_cm2 = (state.b1 * state.l1).max(1e-6);
    let qpress = n_val / area_cm2;
    let mut warnings = Vec::new();
    let qlito = pressione_z(
        project.gf.Hfond as f64, project.gf.q0 as f64, false, soll.approccio,
        &project.gf.str, project.gf.pfalda as f64, &project.m, &mut warnings,
    ) * beta.cos();
    let q_fond = if state.qpress_meno_lito { (qpress - qlito).max(0.0) } else { qpress };

    let (mut close_clicked, mut win_open) = (false, *open);
    let border = Stroke::new(1.0_f32, Color32::from_rgb(130, 130, 130));
    let f_lbl = FontId::proportional(11.0);

    egui::Window::new("Bulbo delle tensioni — Isobare Δσz (Boussinesq)")
        .open(&mut win_open).resizable(false).collapsible(false).default_size([860.0, 565.0])
        .show(ctx, |ui| {
            let vis = ui.visuals_mut();
            vis.widgets.inactive.weak_bg_fill = Color32::from_rgb(242, 242, 242);
            vis.widgets.inactive.bg_stroke = border;

            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("Combinazione SLE:").font(f_lbl.clone()));
                let sel_lbl = if n_comb > 0 { format!("Comb. SLE {}", idx + 1) } else { "Nessuna combinazione SLE".to_string() };
                egui::ComboBox::from_id_salt("Bulbo_Comb").width(180.0).selected_text(&sel_lbl).show_ui(ui, |ui| {
                    for i in 0..n_comb.max(1) {
                        let lbl = if i < n_comb { format!("Comb. SLE {}", i + 1) } else { "Nessuna combinazione SLE".to_string() };
                        if ui.selectable_value(&mut state.numcomb, i, lbl).changed() { state.aggiorna_dimensioni_reagenti(project); }
                    }
                });
                ui.add_space(10.0);
                ui.label(egui::RichText::new(format!("N = {:.*} {} | q = {:.*} {}", digf, n_val * ff, uf, digp, q_fond * fp, up)).small());
                ui.add_space(10.0);
                ui.checkbox(&mut state.qpress_meno_lito, "qnet = q - σv0");
            });

            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("Piano sezione:").small());
                ui.radio_value(&mut state.sezione_lungo_l, false, "Trasversale (B, z)");
                ui.radio_value(&mut state.sezione_lungo_l, true, "Longitudinale (L, z)");
                ui.separator();
                ui.label(egui::RichText::new("Impronta:").small());
                if ui.radio_value(&mut state.reag, 0, "Totale").changed() { state.aggiorna_dimensioni_reagenti(project); }
                if ui.radio_value(&mut state.reag, 1, "Centrata").changed() { state.aggiorna_dimensioni_reagenti(project); }
                if ui.radio_value(&mut state.reag, 2, "Reagente").changed() { state.aggiorna_dimensioni_reagenti(project); }
                ui.separator();
                ui.checkbox(&mut state.mostra_mappa_colori, "Mappa colori");
                ui.checkbox(&mut state.mostra_isobare, "Isobare");
                ui.checkbox(&mut state.mostra_strati, "Strati");
            });

            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("Prof. max (×B):").small());
                ui.add(egui::DragValue::new(&mut state.prof_max_mult).speed(0.1).range(1.0..=8.0).fixed_decimals(1));
                ui.label(egui::RichText::new("Semi-largh. (×B):").small());
                ui.add(egui::DragValue::new(&mut state.larg_max_mult).speed(0.1).range(1.0..=6.0).fixed_decimals(1));
                ui.label(egui::RichText::new("N° isobare:").small());
                ui.add(egui::DragValue::new(&mut state.n_livelli).speed(1).range(3..=18));
            });

            // Carichi adiacenti opzionali (es. fondazioni vicine o rilevati)
            ui.collapsing("Carichi rettangolari adiacenti (opzionali)", |ui| {
                for i in 0..3 {
                    ui.horizontal(|ui| {
                        ui.checkbox(&mut state.carichi_extra[i].attivo, format!("Carico {}:", i + 1));
                        ui.label("x1:");
                        let mut x1u = state.carichi_extra[i].x1 * fl;
                        if ui.add(egui::DragValue::new(&mut x1u).speed(0.1).fixed_decimals(digl)).changed() { state.carichi_extra[i].x1 = x1u / fl; }
                        ui.label("x2:");
                        let mut x2u = state.carichi_extra[i].x2 * fl;
                        if ui.add(egui::DragValue::new(&mut x2u).speed(0.1).fixed_decimals(digl)).changed() { state.carichi_extra[i].x2 = x2u / fl; }
                        ui.label(&ul);
                        ui.label("q:");
                        let mut qu = state.carichi_extra[i].q * fp;
                        if ui.add(egui::DragValue::new(&mut qu).speed(5.0).fixed_decimals(digp)).changed() { state.carichi_extra[i].q = qu / fp; }
                        ui.label(&up);
                    });
                }
            });

            ui.add_space(4.0);
            let (canvas_rect, resp) = ui.allocate_exact_size(Vec2::new(835.0, 355.0), Sense::hover());
            let painter = ui.painter_at(canvas_rect);
            painter.rect_filled(canvas_rect, 0.0, Color32::WHITE);
            painter.rect_stroke(canvas_rect, 0.0, Stroke::new(1.0_f32, Color32::from_rgb(120, 120, 120)));

            let plot = Rect::from_min_max(
                Pos2::new(canvas_rect.left() + 48.0, canvas_rect.top() + 28.0),
                Pos2::new(canvas_rect.right() - 88.0, canvas_rect.bottom() - 24.0),
            );
            let w_sez = if state.sezione_lungo_l { state.l1 } else { state.b1 }.max(10.0);
            let d_fond = (project.gf.Hfond as f64).max(0.0);
            let x_half = (w_sez * state.larg_max_mult).max(w_sez * 0.75);
            let z_max = (w_sez * state.prof_max_mult).max(50.0);

            let to_px = |x: f64, z_from_pc: f64| -> Pos2 {
                let u = ((x + x_half) / (2.0 * x_half)).clamp(0.0, 1.0) as f32;
                let v = (z_from_pc / (d_fond + z_max)).clamp(0.0, 1.0) as f32;
                Pos2::new(plot.left() + u * plot.width(), plot.top() + v * plot.height())
            };

            let (nx, nz) = (84usize, 64usize);
            let xs: Vec<f64> = (0..nx).map(|i| -x_half + (2.0 * x_half) * (i as f64) / ((nx - 1) as f64)).collect();
            let zs: Vec<f64> = (0..nz).map(|j| z_max * (j as f64) / ((nz - 1) as f64)).collect();

            let mut q_max_ref = q_fond.abs();
            for c in &state.carichi_extra { if c.attivo { q_max_ref = q_max_ref.max(c.q.abs()); } }
            let q_ref = q_max_ref.max(1e-6);

            let mut grid = vec![vec![0.0_f64; nx]; nz];
            for j in 0..nz {
                for i in 0..nx {
                    grid[j][i] = state.calcola_dsigma(xs[i], zs[j], q_fond);
                }
            }

            if state.mostra_mappa_colori {
                for j in 0..(nz - 1) {
                    for i in 0..(nx - 1) {
                        let v_avg = 0.25 * (grid[j][i] + grid[j][i + 1] + grid[j + 1][i] + grid[j + 1][i + 1]);
                        let p0 = to_px(xs[i], d_fond + zs[j]);
                        let p1 = to_px(xs[i + 1], d_fond + zs[j + 1]);
                        painter.rect_filled(Rect::from_min_max(p0, p1), 0.0, stress_color(v_avg / q_ref));
                    }
                }
            }

            if state.mostra_isobare {
                let nl = state.n_livelli.max(1);
                for k in 1..=nl {
                    let frac = (k as f64) / ((nl + 1) as f64);
                    let lvl = frac * q_ref;
                    let segs = marching_squares_segments(&grid, &xs, &zs, lvl);
                    let col = if k % 2 == 0 { Color32::from_rgb(20, 20, 20) } else { Color32::from_rgb(55, 55, 55) };
                    let strk = Stroke::new(if k % 2 == 0 { 1.15_f32 } else { 0.75_f32 }, col);
                    for (idx_s, &(a, b)) in segs.iter().enumerate() {
                        let pa = to_px(a.0, d_fond + a.1);
                        let pb = to_px(b.0, d_fond + b.1);
                        painter.line_segment([pa, pb], strk);
                        if idx_s == segs.len() / 2 {
                            painter.text(pa, Align2::CENTER_CENTER, format!("{:.0}%", frac * 100.0), FontId::proportional(9.5), Color32::BLACK);
                        }
                    }
                }
            }

            // Strati terreno e falda
            if state.mostra_strati {
                let mut z_acc = 0.0_f64;
                let nstr = (project.gf.str.nstrati.max(0) as usize).min(5);
                for i in 0..nstr {
                    let hi = project.gf.str.h[i] as f64;
                    if hi <= 0.0 { continue; }
                    z_acc += hi;
                    if z_acc < d_fond + z_max {
                        let py = to_px(0.0, z_acc).y;
                        painter.line_segment([Pos2::new(plot.left(), py), Pos2::new(plot.right(), py)], Stroke::new(1.0_f32, Color32::from_rgb(110, 60, 20)));
                    }
                }
                let z_falda = project.gf.pfalda as f64;
                if z_falda > 0.0 && z_falda < d_fond + z_max {
                    let py = to_px(0.0, z_falda).y;
                    painter.line_segment([Pos2::new(plot.left(), py), Pos2::new(plot.right(), py)], Stroke::new(1.2_f32, Color32::from_rgb(20, 90, 210)));
                }
            }

            // Piano campagna e sagoma fondazione
            let y_pc = to_px(0.0, 0.0).y;
            painter.line_segment([Pos2::new(plot.left(), y_pc), Pos2::new(plot.right(), y_pc)], Stroke::new(1.5_f32, Color32::from_rgb(120, 70, 20)));
            let p_f0 = to_px(-0.5 * w_sez, 0.0);
            let p_f1 = to_px(0.5 * w_sez, d_fond.max(4.0));
            let r_f = Rect::from_min_max(p_f0, p_f1);
            painter.rect_filled(r_f, 0.0, Color32::from_rgb(190, 190, 190));
            painter.rect_stroke(r_f, 0.0, Stroke::new(1.6_f32, Color32::BLACK));
            painter.rect_stroke(plot, 0.0, Stroke::new(1.0_f32, Color32::BLACK));

            // Assi metrici X e Z
            for s in 0..=4 {
                let frac = (s as f64) / 4.0;
                let xv = -x_half + 2.0 * x_half * frac;
                let px = to_px(xv, 0.0).x;
                painter.line_segment([Pos2::new(px, plot.bottom()), Pos2::new(px, plot.bottom() + 4.0)], Stroke::new(1.0_f32, Color32::BLACK));
                painter.text(Pos2::new(px, plot.bottom() + 6.0), Align2::CENTER_TOP, format!("{:.*}", digl, xv * fl), FontId::proportional(9.5), Color32::BLACK);

                let zv = (d_fond + z_max) * frac;
                let py = to_px(0.0, zv).y;
                painter.line_segment([Pos2::new(plot.left() - 4.0, py), Pos2::new(plot.left(), py)], Stroke::new(1.0_f32, Color32::BLACK));
                painter.text(Pos2::new(plot.left() - 6.0, py), Align2::RIGHT_CENTER, format!("{:.*}", digl, zv * fl), FontId::proportional(9.5), Color32::BLACK);
            }

            // Barra legenda cromatica a destra
            let leg = Rect::from_min_max(Pos2::new(plot.right() + 14.0, plot.top()), Pos2::new(plot.right() + 30.0, plot.bottom()));
            for b in 0..40 {
                let t0 = 1.0 - (b as f64) / 40.0;
                let t1 = 1.0 - ((b + 1) as f64) / 40.0;
                let y0 = leg.top() + (b as f32 / 40.0) * leg.height();
                let y1 = leg.top() + ((b + 1) as f32 / 40.0) * leg.height();
                painter.rect_filled(Rect::from_min_max(Pos2::new(leg.left(), y0), Pos2::new(leg.right(), y1)), 0.0, stress_color(0.5 * (t0 + t1)));
            }
            painter.rect_stroke(leg, 0.0, Stroke::new(1.0_f32, Color32::BLACK));
            for s in 0..=5 {
                let frac = 1.0 - (s as f64) / 5.0;
                let py = leg.top() + (s as f32 / 5.0) * leg.height();
                painter.text(Pos2::new(leg.right() + 4.0, py), Align2::LEFT_CENTER, format!("{:.0} ({:.0}%)", frac * q_ref * fp, frac * 100.0), FontId::proportional(9.0), Color32::BLACK);
            }

            // Sonda interattiva al passaggio del mouse
            let mut probe_txt = format!("Unità: {} / {} — Passa il mouse sul bulbo per leggere Δσz(x, z)", ul, up);
            if let Some(mp) = resp.hover_pos() {
                if plot.contains(mp) {
                    let u = ((mp.x - plot.left()) / plot.width()).clamp(0.0, 1.0) as f64;
                    let v = ((mp.y - plot.top()) / plot.height()).clamp(0.0, 1.0) as f64;
                    let xm = -x_half + 2.0 * x_half * u;
                    let z_pc = (d_fond + z_max) * v;
                    let z_base = (z_pc - d_fond).max(0.0);
                    let ds = state.calcola_dsigma(xm, z_base, q_fond);
                    painter.circle_stroke(mp, 4.0, Stroke::new(1.5_f32, Color32::BLACK));
                    probe_txt = format!(
                        "Cursore: x = {:.*} {} | z (da p.c.) = {:.*} {} (z' da posa = {:.*} {})  →  Δσz = {:.*} {} ({:.1}% di q)",
                        digl, xm * fl, ul, digl, z_pc * fl, ul, digl, z_base * fl, ul, digp, ds * fp, up, (ds / q_ref) * 100.0
                    );
                }
            }

            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(probe_txt).small().strong().color(Color32::from_rgb(0, 60, 140)));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.add_sized([75.0, 23.0], egui::Button::new("Chiudi")).clicked() { close_clicked = true; }
                });
            });
        });

    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) { close_clicked = true; }
    *open = win_open && !close_clicked;
}
