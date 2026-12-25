// src/ui/cedimenti.rs
// Traduzione fedele di CedimentiDialog.cs / CedimentiDialog.Designer.cs

use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, Sense, Shape, Stroke, Vec2};
use crate::constants::*;
use crate::math_engine::pressione_z;
use crate::models::{CaliffoProject, ParametriM, Strati, UnitaMisura};

#[derive(Debug, Clone, Copy, Default)]
pub struct Cedimento {
    pub delta_w: f64,
    pub profmax: f64,
}

#[derive(Debug, Clone)]
pub struct CedimentiDialog {
    pub numcomb: usize,
    pub step_h_cm: f64,  // Step in profondità in cm (valore interno)
    pub perc_incr: f64,  // Percentuale limite delta_sigma / sigma'_v0 (default 20%)
    pub criterio: bool,  // true = Qlito ("del carico litostatico"), false = Qini ("del carico iniziale")
    pub usa_elastico: bool,
    pub riduzione_3d: bool,
    pub scala_diagrammi: f64,
}

impl Default for CedimentiDialog {
    fn default() -> Self {
        Self {
            numcomb: 0,
            // Legge il valore di fi nella tabella dei dati di calcolo
            // Legge il valore di Es2
            // Legge il valore di Es
            // Legge il valore di v
            // ulteriore spessore fino allo strato duro, inizializzato a 6 * b1
            // approfondimento del piano di posa
            // legge il contenuto della casella
            // Legge il contenuto della casella
            step_h_cm: 10.0, // 0.10 m = 10 cm (StepH.DoubleValue = 0.1D in m)
            perc_incr: 20.0, // 20% del carico litostatico (NTC 2018)
            criterio: true,  // Qlito.Checked = true
            usa_elastico: false,
            riduzione_3d: false,
            scala_diagrammi: 1.0,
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
/// Sovrapressione_q(z, q, B, L): metodo di Boussinesq (4 rettangoli B/2 x L/2)
pub fn sovrapressione_q(z: f64, q: f64, b: f64, l: f64) -> f64 {
    if z <= 0.0 || b <= 0.0 || l <= 0.0 {
        return q.max(0.0);
    }
    let m = (b * 0.5) / z;
    let n = (l * 0.5) / z;
    let m2 = m * m;
    let n2 = n * n;
    let rad = (m2 + n2 + 1.0).sqrt();
    let t1 = (2.0 * m * n * rad / (m2 + n2 + m2 * n2 + 1.0)) * ((m2 + n2 + 2.0) / (m2 + n2 + 1.0));
    let num = 2.0 * m * n * rad;
    let den = m2 + n2 + 1.0 - m2 * n2;
    let t2 = if den > 0.0 {
        (num / den).atan()
    } else if den < 0.0 {
        std::f64::consts::PI + (num / den).atan()
    } else {
        std::f64::consts::FRAC_PI_2
    };
    let i_sigma = (t1 + t2) / (2.0 * std::f64::consts::PI);
    4.0 * q * i_sigma
}

//---------------------------------------------------------------------------
/// Cedimento_edometrico: traduzione fedele da GlobalMembers.cs
pub fn cedimento_edometrico_opz(
    q: f64,
    q0: f64,
    b1: f64,
    l1: f64,
    hfond: f64,
    str: &Strati,
    pfalda: f64,
    approccio: i32,
    m: &[ParametriM; 2],
    steph: f64,
    incr: f64,
    criterio: bool,
    usa_elastico: bool,
    riduzione_3d: bool,
) -> Cedimento {
    let mut res = Cedimento::default();
    if q <= 0.0 || b1 <= 0.0 || l1 <= 0.0 || str.nstrati <= 0 {
        res.profmax = hfond;
        return res;
    }

    let mut warnings = Vec::new();
    let mut z = hfond;
    let mut delta_w = 0.0_f64;
    let max_iter = 20000usize;

    for _ in 0..max_iter {
        let z_mid = z + 0.5 * steph;
        let dz = z_mid - hfond;
        let d_sigma = sovrapressione_q(dz, q, b1, l1);
        let sigma_v0 = pressione_z(z_mid, q0, false, approccio, str, pfalda, m, &mut warnings);

        let soglia = if criterio {
            incr * sigma_v0
        } else {
            incr * q
        };
        if d_sigma < soglia && z > hfond {
            break;
        }

        // Trova modulo (Eed o Es) e coefficiente di Poisson dello strato alla quota z_mid
        let mut h_cum = 0.0_f64;
        let mut idx_s = 0usize;
        for k in 0..(str.nstrati as usize) {
            h_cum += str.h[k] as f64;
            idx_s = k;
            if z_mid <= h_cum {
                break;
            }
        }
        let nu = (str.ni[idx_s] as f64).clamp(0.0, 0.49);
        let e_mod = if usa_elastico {
            let es_v = str.Es[idx_s] as f64;
            if es_v > 0.0 { es_v } else {
                let eed_v = str.Eed[idx_s] as f64;
                eed_v * (1.0 + nu) * (1.0 - 2.0 * nu) / (1.0 - nu)
            }
        } else {
            str.Eed[idx_s] as f64
        };
        if e_mod > 0.0 {
            let fatt_3d = if usa_elastico && riduzione_3d {
                // Fattore correttivo per effetto 3D di deformazione laterale (teoria elastica su semispazio)
                let i_sig = (d_sigma / q).clamp(0.0, 1.0);
                let mu_3d = 1.0 - (2.0 * nu * nu / (1.0 - nu)) * (1.0 - i_sig);
                mu_3d.clamp(0.35, 1.0)
            } else {
                1.0
            };
            delta_w += fatt_3d * (d_sigma / e_mod) * steph;
        }
        z += steph;
    }

    res.delta_w = delta_w;
    res.profmax = z;
    res
}

pub fn cedimento_edometrico(
    q: f64, q0: f64, b1: f64, l1: f64, hfond: f64,
    str: &Strati, pfalda: f64, approccio: i32, m: &[ParametriM; 2],
    steph: f64, incr: f64, criterio: bool,
) -> Cedimento {
    cedimento_edometrico_opz(q, q0, b1, l1, hfond, str, pfalda, approccio, m, steph, incr, criterio, false, false)
}

fn draw_cedimenti_grafici(
    ui: &mut egui::Ui,
    project: &CaliffoProject,
    q: f64,
    b1: f64,
    l1: f64,
    steph: f64,
    cedim: Cedimento,
    scala_amp: f64,
) {
    let (resp, p) = ui.allocate_painter(Vec2::new(612.0, 242.0), Sense::hover());
    let ox = resp.rect.left();
    let oy = resp.rect.top();

    let black = Color32::BLACK;
    let maroon = Color32::from_rgb(128, 0, 0);
    let red = Color32::RED;
    let gray = Color32::GRAY;
    let silver = Color32::from_rgb(192, 192, 192);
    let aqua = Color32::from_rgb(0, 220, 240);
    let font = FontId::proportional(10.5);

    let (fl, _, digl) = get_unit(&project.unita, 0);
    let beta = (project.gf.alfap as f64) * std::f64::consts::PI / 180.0;
    let eta = (project.gf.alfab as f64) * std::f64::consts::PI / 180.0;
    let tan_b = beta.tan() as f32;
    let tan_e = eta.tan() as f32;
    let b_fond = project.gf.Bfond as f64;
    let h_fond = project.gf.Hfond as f64;

    // 3 riquadri bianchi arrotondati (200 x 238 px ciascuno)
    for nr in 0..3usize {
        let rx = ox + 2.0 + 204.0 * (nr as f32);
        let r = Rect::from_min_size(Pos2::new(rx, oy + 2.0), Vec2::new(200.0, 238.0));
        p.rect_filled(r, 5.0, Color32::WHITE);
        p.rect_stroke(r, 5.0, Stroke::new(1.0_f32, black));
    }

    // Scala di rappresentazione identica a CedimentiDialog_Paint
    let mut hstrato_tot = 0.0_f64;
    for k in 0..(project.gf.str.nstrati as usize) {
        hstrato_tot += project.gf.str.h[k] as f64;
    }
    let mut scala_dis = if hstrato_tot != 0.0 {
        (180.0 - 200.0 * beta.tan().abs()) / hstrato_tot
    } else {
        1.0
    };
    if cedim.profmax * scala_dis > 180.0 {
        scala_dis = 180.0 / cedim.profmax.max(1e-6);
    }
    if scala_dis > 1.0 {
        scala_dis = 1.0;
    }

    let mut warnings = Vec::new();
    let p_base = pressione_z(
        h_fond,
        project.gf.q0 as f64,
        false,
        project.soll_sle.approccio,
        &project.gf.str,
        project.gf.pfalda as f64,
        &project.m,
        &mut warnings,
    );
    let nmax = ((cedim.profmax / steph).ceil() as usize).min(2000);
    let mut sig_max_glob = (q + p_base).max(1e-6);
    for k in 0..=nmax {
        let z = (k as f64) * steph;
        let ql = pressione_z(z, project.gf.q0 as f64, false, project.soll_sle.approccio, &project.gf.str, project.gf.pfalda as f64, &project.m, &mut warnings);
        let qs = if z >= h_fond { sovrapressione_q(z - h_fond, q, b1, l1) } else { 0.0 };
        let qc = if z >= h_fond {
            pressione_z(z, project.gf.q0 as f64, project.gf.drenata, project.soll_sle.approccio, &project.gf.str, project.gf.pfalda as f64, &project.m, &mut warnings) + qs
        } else { 0.0 };
        sig_max_glob = sig_max_glob.max(ql).max(qs).max(qc);
    }
    let avail_w = (176.0 - scala_dis * (b_fond - b1 / 2.0)).max(36.0);
    let scq = (avail_w / (sig_max_glob * 80.0)) * scala_amp.clamp(0.15, 8.0);

    let sd = scala_dis as f32;
    let bf = b_fond as f32;
    let hf = h_fond as f32;
    let y0 = oy + 30.0;

    for nr in 0..3usize {
        let x0 = ox + 3.0 + 204.0 * (nr as f32);

        // Estradosso delle terre (marrone)
        p.line_segment(
            [Pos2::new(x0, y0), Pos2::new(x0 + 198.0, y0 + 198.0 * tan_b)],
            Stroke::new(2.5_f32, maroon),
        );

        // Triangolino rosso piano campagna + etichetta
        let px_pc = x0 + 23.0 + sd * bf / 2.0;
        let py_pc = y0 + (23.0 + sd * bf / 2.0) * tan_b;
        p.add(Shape::convex_polygon(
            vec![
                Pos2::new(px_pc, py_pc),
                Pos2::new(px_pc - 8.0, py_pc - 9.0),
                Pos2::new(px_pc + 8.0, py_pc - 9.0),
            ],
            red,
            Stroke::new(1.0_f32, black),
        ));
        p.text(Pos2::new(x0 + 3.0, y0 - 22.0 + 40.0 * tan_b), Align2::LEFT_TOP, "Piano campagna", font.clone(), black);

        // Stratigrafia del terreno + quote spessore
        let mut hstrato = 0.0_f32;
        for k in 0..(project.gf.str.nstrati as usize) {
            let hk = project.gf.str.h[k];
            let pts = vec![
                Pos2::new(x0, y0 + sd * hstrato),
                Pos2::new(x0 + 198.0, y0 + sd * hstrato + 198.0 * tan_b),
                Pos2::new(x0 + 198.0, y0 + sd * (hstrato + hk) + 198.0 * tan_b),
                Pos2::new(x0, y0 + sd * (hstrato + hk)),
            ];
            p.add(Shape::Path(egui::epaint::PathShape {
                points: pts,
                closed: true,
                fill: Color32::WHITE,
                stroke: Stroke::new(1.0_f32, maroon).into(),
            }));

            // Linea quota verticale a destra (x0 + 187)
            let qx = x0 + 187.0;
            let qy1 = y0 + sd * hstrato + 187.0 * tan_b;
            let qy2 = y0 + sd * (hstrato + hk) + 187.0 * tan_b;
            p.line_segment([Pos2::new(qx, qy1), Pos2::new(qx, qy2)], Stroke::new(1.0_f32, black));
            p.line_segment([Pos2::new(qx - 3.0, qy1), Pos2::new(qx + 3.0, qy1)], Stroke::new(1.0_f32, black));
            p.line_segment([Pos2::new(qx - 3.0, qy2), Pos2::new(qx + 3.0, qy2)], Stroke::new(1.0_f32, black));
            p.text(
                Pos2::new(qx - 3.0, (qy1 + qy2) * 0.5),
                Align2::RIGHT_CENTER,
                format!("{:.*}", digl, (hk as f64) * fl),
                FontId::proportional(9.5),
                black,
            );

            hstrato += hk;
        }

        // Fondazione dimensioni reali (riempimento bianco + contorno tratteggiato come DashStyle.Dot in C#)
        let f_reale = vec![
            Pos2::new(x0 + 23.0, y0 + 23.0 * tan_b),
            Pos2::new(x0 + 23.0 + sd * bf, y0 + (23.0 + sd * bf) * tan_b),
            Pos2::new(x0 + 23.0 + sd * bf, y0 + sd * hf + (23.0 + sd * bf) * tan_b),
            Pos2::new(x0 + 23.0, y0 + sd * hf + (23.0 + sd * bf) * tan_b + sd * bf * tan_e),
        ];
        p.add(Shape::convex_polygon(f_reale.clone(), Color32::WHITE, Stroke::NONE));
        for edge in 0..4 {
            let a = f_reale[edge];
            let b = f_reale[(edge + 1) % 4];
            let dist = a.distance(b);
            let steps = (dist / 3.0).ceil().max(1.0) as usize;
            for s in (0..steps).step_by(2) {
                let t1 = (s as f32) / (steps as f32);
                let t2 = ((s + 1).min(steps) as f32) / (steps as f32);
                p.line_segment([a.lerp(b, t1), a.lerp(b, t2)], Stroke::new(1.0_f32, black));
            }
        }

        // Fondazione dimensioni effettive reagente B1 (Silver nei riquadri 2 e 3)
        if nr >= 1 {
            let b1_f = b1 as f32;
            let f_eff = vec![
                Pos2::new(x0 + 23.0 + sd * (bf - b1_f), y0 + 23.0 * tan_b),
                Pos2::new(x0 + 23.0 + sd * bf, y0 + (23.0 + sd * bf) * tan_b),
                Pos2::new(x0 + 23.0 + sd * bf, y0 + sd * hf + (23.0 + sd * bf) * tan_b),
                Pos2::new(x0 + 23.0 + sd * (bf - b1_f), y0 + sd * hf + (23.0 + sd * bf) * tan_b + sd * bf * tan_e),
            ];
            p.add(Shape::Path(egui::epaint::PathShape {
                points: f_eff,
                closed: true,
                fill: silver,
                stroke: Stroke::new(1.0_f32, black).into(),
            }));
        }

        // Disegna quota falda
        let pfalda = project.gf.pfalda as f64;
        if pfalda <= 180.0 / scala_dis {
            let fy = y0 + (23.0 + sd * bf / 2.0) * tan_b + sd * (pfalda as f32);
            p.add(Shape::convex_polygon(
                vec![Pos2::new(x0 + 160.0, fy), Pos2::new(x0 + 152.0, fy - 8.0), Pos2::new(x0 + 168.0, fy - 8.0)],
                red,
                Stroke::new(1.0_f32, black),
            ));
            p.text(
                Pos2::new(x0 + 122.0, fy - 20.0),
                Align2::LEFT_TOP,
                format!("Q.f.: {:.*}", digl, -pfalda * fl),
                FontId::proportional(9.5),
                black,
            );
            p.line_segment([Pos2::new(x0, fy), Pos2::new(x0 + 197.0, fy)], Stroke::new(1.2_f32, aqua));
        }
    }

    // Helper per disegnare i 3 diagrammi di tensione con tratteggio orizzontale
    let draw_stress_poly = |x_base: f32, y_top: f32, pts_right: Vec<Pos2>| {
        if pts_right.len() < 2 { return; }
        let mut poly = pts_right.clone();
        let last_y = pts_right.last().map(|p| p.y).unwrap_or(y_top);
        poly.push(Pos2::new(x_base, last_y));
        poly.push(Pos2::new(x_base, y_top));
        p.add(Shape::Path(egui::epaint::PathShape {
            points: poly,
            closed: true,
            fill: Color32::from_rgba_unmultiplied(192, 192, 192, 175),
            stroke: Stroke::new(1.0_f32, gray).into(),
        }));
        // Tratteggio orizzontale in stile HatchStyle.Horizontal
        let mut hy = y_top + 4.0;
        while hy < last_y {
            // Interpola x sul profilo destro alla quota hy
            for w in pts_right.windows(2) {
                if (w[0].y <= hy && hy <= w[1].y) || (w[1].y <= hy && hy <= w[0].y) {
                    let dy = w[1].y - w[0].y;
                    let t = if dy.abs() > 1e-4 { (hy - w[0].y) / dy } else { 0.0 };
                    let hx = w[0].x + t * (w[1].x - w[0].x);
                    if hx > x_base + 1.0 {
                        p.line_segment([Pos2::new(x_base, hy), Pos2::new(hx, hy)], Stroke::new(0.8_f32, gray));
                    }
                    break;
                }
            }
            hy += 4.0;
        }
    };

    let (fs, ds, digs) = get_unit(&project.unita, 3);
    let x_offset = sd * ((b_fond - b1 / 2.0) as f32);
    let draw_scale_tag = |box_x0: f32, x_base: f32, y_tag: f32, val_kgcm2: f64, lbl: &str| {
        let x_end = (x_base + (80.0 * scq * val_kgcm2) as f32).min(box_x0 + 195.0);
        p.line_segment([Pos2::new(x_base, y_tag), Pos2::new(x_end, y_tag)], Stroke::new(1.2_f32, Color32::from_rgb(180, 0, 0)));
        p.text(
            Pos2::new((box_x0 + 195.0).min(x_end.max(x_base + 78.0)), y_tag - 2.0),
            Align2::RIGHT_BOTTOM,
            format!("{}={:.*} {}", lbl, digs, val_kgcm2 * fs, ds),
            FontId::proportional(9.2),
            Color32::from_rgb(150, 0, 0),
        );
    };

    // 1. Diagramma pressione litostatica
    let x_lito = ox + 26.0 + x_offset;
    let mut pts_lito = Vec::with_capacity(nmax + 1);
    let mut ql_max = 0.0_f64;
    let mut y_ql_max = y0;
    for k in 0..=nmax {
        let z = (k as f64) * steph;
        let ql = pressione_z(z, project.gf.q0 as f64, false, project.soll_sle.approccio, &project.gf.str, project.gf.pfalda as f64, &project.m, &mut warnings);
        let py = y0 + sd * (z as f32);
        if ql >= ql_max { ql_max = ql; y_ql_max = py; }
        pts_lito.push(Pos2::new((x_lito + (80.0 * scq * ql) as f32).min(ox + 200.0), py));
    }
    draw_stress_poly(x_lito, y0, pts_lito);
    if ql_max > 0.0 { draw_scale_tag(ox + 3.0, x_lito, y_ql_max, ql_max, "σ'v0"); }

    // 2. Diagramma sovrapressione per q (sotto Hfond)
    let x_sovra = ox + 230.0 + x_offset;
    let mut pts_sovra = Vec::new();
    let mut qs_max = 0.0_f64;
    let mut y_qs_max = y0 + sd * hf;
    for k in 0..=nmax {
        let z = (k as f64) * steph;
        if z < h_fond { continue; }
        let qs = sovrapressione_q(z - h_fond, q, b1, l1);
        let py = y0 + sd * (z as f32);
        if qs >= qs_max { qs_max = qs; y_qs_max = py; }
        pts_sovra.push(Pos2::new((x_sovra + (80.0 * scq * qs) as f32).min(ox + 404.0), py));
    }
    draw_stress_poly(x_sovra, y0 + sd * hf, pts_sovra);
    if qs_max > 0.0 { draw_scale_tag(ox + 207.0, x_sovra, y_qs_max, qs_max, "Δσz"); }

    // 3. Diagramma tensioni complessive (sotto Hfond)
    let x_comp = ox + 434.0 + x_offset;
    let mut pts_comp = Vec::new();
    let mut qc_max = 0.0_f64;
    let mut y_qc_max = y0 + sd * hf;
    for k in 0..=nmax {
        let z = (k as f64) * steph;
        if z < h_fond { continue; }
        let qc = pressione_z(z, project.gf.q0 as f64, project.gf.drenata, project.soll_sle.approccio, &project.gf.str, project.gf.pfalda as f64, &project.m, &mut warnings)
            + sovrapressione_q(z - h_fond, q, b1, l1);
        let py = y0 + sd * (z as f32);
        if qc >= qc_max { qc_max = qc; y_qc_max = py; }
        pts_comp.push(Pos2::new((x_comp + (80.0 * scq * qc) as f32).min(ox + 608.0), py));
    }
    draw_stress_poly(x_comp, y0 + sd * hf, pts_comp);
    if qc_max > 0.0 { draw_scale_tag(ox + 411.0, x_comp, y_qc_max, qc_max, "σtot"); }
}
pub fn show_cedimenti_dialog(
    ctx: &egui::Context,
    open: &mut bool,
    state: &mut CedimentiDialog,
    project: &CaliffoProject,
) {
    let mut chiudi = false;
    let border = Stroke::new(1.0_f32, Color32::from_rgb(128, 128, 128));
    let sky_blue = Color32::from_rgb(135, 206, 235);
    let beige = Color32::from_rgb(245, 245, 220);
    let box_peach = Color32::from_rgb(246, 214, 198);
    let navy = Color32::from_rgb(0, 0, 128);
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

    let (b1, l1) = if n_val != 0.0 {
        (
            ((project.gf.Bfond as f64) - 2.0 * mx_val / n_val).max(0.0),
            ((project.gf.Lfond as f64) - 2.0 * my_val / n_val).max(0.0),
        )
    } else {
        // definisce scala disegno
        (project.gf.Bfond as f64, project.gf.Lfond as f64)
    };

    let mut warnings = Vec::new();
    let p_base = pressione_z(
        project.gf.Hfond as f64,
        project.gf.q0 as f64,
        false,
        soll.approccio,
        &project.gf.str,
        project.gf.pfalda as f64,
        &project.m,
        &mut warnings,
    );
    let q = if b1 * l1 > 0.0 {
        n_val / (b1 * l1) - p_base * beta.cos()
    } else {
        0.0
    };

    let steph = if state.step_h_cm <= 0.0 { 1.0 } else { state.step_h_cm };
    let incr = state.perc_incr.max(0.0) / 100.0;
    let cedim = cedimento_edometrico_opz(
        q,
        project.gf.q0 as f64,
        b1,
        l1,
        project.gf.Hfond as f64,
        &project.gf.str,
        project.gf.pfalda as f64,
        soll.approccio,
        &project.m,
        steph,
        incr,
        state.criterio,
        state.usa_elastico,
        state.riduzione_3d,
    );

    let vp_id = egui::ViewportId::from_hash_of("cedimento_edometrico_viewport");
    let vp_builder = egui::ViewportBuilder::default()
        .with_title("CALIFFO - Cedimento con metodo edometrico")
        .with_inner_size([800.0, 410.0])
        .with_min_inner_size([760.0, 380.0])
        .with_resizable(true);

    ctx.show_viewport_immediate(vp_id, vp_builder, |vp_ctx, _class| {
        if vp_ctx.input(|i| i.viewport().close_requested()) {
            chiudi = true;
        }
        let mut shot_img: Option<std::sync::Arc<egui::ColorImage>> = None;
        vp_ctx.input(|i| {
            for ev in &i.events {
                if let egui::Event::Screenshot { image, .. } = ev {
                    shot_img = Some(image.clone());
                }
            }
        });
        if let Some(img) = shot_img {
            if let Some(path) = rfd::FileDialog::new()
                .add_filter("PNG", &["png"])
                .set_file_name("cedimento_edometrico.png")
                .save_file()
            {
                let (w, h) = (img.width() as u32, img.height() as u32);
                let mut raw = Vec::with_capacity((w * h * 4) as usize);
                for px in &img.pixels { raw.extend_from_slice(&[px.r(), px.g(), px.b(), px.a()]); }
                if let Some(buf) = image::RgbaImage::from_raw(w, h, raw) {
                    let _ = buf.save(&path);
                }
            }
        }
        egui::CentralPanel::default()
            .frame(egui::Frame::central_panel(&vp_ctx.style()).fill(Color32::from_rgb(240, 240, 240)).inner_margin(8.0))
            .show(vp_ctx, |ui| {
                // Mantiene DPI stabili senza oscillazioni al ridimensionamento
            // Riga superiore: CombAttiva + label3 con sollecitazioni SLE
            ui.horizontal(|ui| {
                egui::ComboBox::from_id_salt("Cedimenti_CombAttiva")
                    .width(130.0)
                    .selected_text(format!("Combinazione {} - SLE", state.numcomb + 1))
                    .show_ui(ui, |ui| {
                        for k in 0..n_comb {
                            ui.selectable_value(&mut state.numcomb, k, format!("Combinazione {} - SLE", k + 1));
                        }
                    });

                ui.add_space(10.0);
                ui.label(format!(
                    "N={:.*} {} - Mx={:.*} {} - My={:.*} {} - Vx={:.*} {} - Vy={:.*} {}",
                    fdig, (soll.N[idx] as f64) * ff, fd,
                    mdig, (soll.Mx[idx] as f64) * mf, md,
                    mdig, (soll.My[idx] as f64) * mf, md,
                    fdig, (soll.Vx[idx] as f64) * ff, fd,
                    fdig, (soll.Vy[idx] as f64) * ff, fd,
                ));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button("Amp. +").on_hover_text("Amplifica ampiezza orizzontale diagrammi").clicked() {
                        state.scala_diagrammi = (state.scala_diagrammi * 1.25).min(8.0);
                    }
                    if ui.small_button(&format!("Auto ({:.0}%)", state.scala_diagrammi * 100.0)).on_hover_text("Normalizza ampiezza diagrammi al riquadro").clicked() {
                        state.scala_diagrammi = 1.0;
                    }
                    if ui.small_button("Amp. -").on_hover_text("Riduce ampiezza orizzontale diagrammi").clicked() {
                        state.scala_diagrammi = (state.scala_diagrammi / 1.25).max(0.15);
                    }
                });
            });

            ui.add_space(4.0);

            ui.horizontal_top(|ui| {
                // COLONNA SINISTRA: groupBox1 ("Opzioni di calcolo", SkyBlue) + button1 (&crate::ui::language::tr("Chiudi"))
                ui.vertical(|ui| {
                    ui.set_width(154.0);
                    egui::Frame::none()
                        .fill(sky_blue)
                        .stroke(border)
                        .inner_margin(6.0)
                        .show(ui, |ui| {
                            ui.set_min_size(Vec2::new(140.0, 245.0));
                            ui.set_max_width(128.0);
                            ui.label(egui::RichText::new("Opzioni di calcolo").strong());
                            ui.add_space(4.0);

                            ui.label(format!("Step in profondità ({}):", dl));
                            let mut step_u = state.step_h_cm * fl;
                            let mut txt_step = format!("{:.*}", digl, step_u);
                            let resp_s = ui.add_sized(
                                [54.0, 18.0],
                                egui::TextEdit::singleline(&mut txt_step)
                                    .horizontal_align(egui::Align::RIGHT)
                                    .font(font_sm.clone()),
                            );
                            if resp_s.changed() {
                                if let Ok(v) = txt_step.replace(',', ".").parse::<f64>() {
                                    step_u = v.max(0.001);
                                    state.step_h_cm = step_u / fl;
                                }
                            }

                            ui.add_space(8.0);
                            ui.add(egui::Label::new("Ferma il calcolo quando la sovra tensione per i carichi è inferiore al").wrap());
                            ui.add_space(2.0);

                            ui.horizontal(|ui| {
                                ui.add(egui::DragValue::new(&mut state.perc_incr).speed(0.5).range(0.0..=100.0).fixed_decimals(1));
                                ui.label("%");
                                for &pv in &[10.0, 20.0] {
                                    if ui.small_button(format!("{:.0}%", pv)).clicked() { state.perc_incr = pv; }
                                }
                            });

                            ui.add_space(4.0);
                            ui.radio_value(&mut state.criterio, true, "del carico litostatico");
                            ui.radio_value(&mut state.criterio, false, "del carico iniziale");
                            ui.separator();
                            ui.label(egui::RichText::new("Deformazioni:").strong());
                            ui.radio_value(&mut state.usa_elastico, false, "Edometriche (Eed)");
                            ui.radio_value(&mut state.usa_elastico, true, "Elastiche (Es)");
                            if state.usa_elastico {
                                ui.checkbox(&mut state.riduzione_3d, "Riduzione effetto 3D");
                            }
                        });

                    ui.add_space(6.0);
                    if ui.add_sized([140.0, 26.0], egui::Button::new("📸 Screenshot PNG"))
                        .on_hover_text("Salva immagine ad alta risoluzione della finestra")
                        .clicked()
                    {
                        vp_ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(Default::default()));
                    }
                    ui.add_space(4.0);
                    if ui.add_sized([140.0, 28.0], egui::Button::new(&crate::ui::language::tr("Chiudi"))).clicked() {
                        chiudi = true;
                    }
                });
                // COLONNA DESTRA: 3 grafici + titoli Navy + panel1 Beige con i 3 risultati numerici
                ui.vertical(|ui| {
                    draw_cedimenti_grafici(ui, project, q, b1, l1, steph, cedim, state.scala_diagrammi);

                    // Titoli sotto i 3 diagrammi (label5, label6, label7)
                    ui.horizontal(|ui| {
                        ui.add_space(36.0);
                        ui.label(egui::RichText::new("Tensioni litostatiche").strong().color(navy));
                        ui.add_space(58.0);
                        ui.label(egui::RichText::new(format!("Sovratensioni per q={:.*} {}", digs, q * fs, ds)).strong().color(navy));
                        ui.add_space(48.0);
                        ui.label(egui::RichText::new("Tensioni complessive").strong().color(navy));
                    });

                    ui.add_space(4.0);

                    // panel1 Beige con ProfMax, Bcont, Cedim (sfondo pesca 246,214,198)
                    let res_box = |ui: &mut egui::Ui, txt: String, bold: bool| {
                        let (r, p) = ui.allocate_painter(Vec2::new(75.0, 20.0), Sense::hover());
                        p.rect_filled(r.rect, 0.0, box_peach);
                        p.rect_stroke(r.rect, 0.0, border);
                        let font = if bold {
                            FontId::new(11.5, egui::FontFamily::Proportional)
                        } else {
                            FontId::proportional(11.5)
                        };
                        p.text(
                            Pos2::new(r.rect.right() - 4.0, r.rect.center().y),
                            Align2::RIGHT_CENTER,
                            txt,
                            font,
                            Color32::BLACK,
                        );
                    };

                    egui::Frame::none().fill(beige).stroke(border).inner_margin(5.0).show(ui, |ui| {
                        ui.set_min_width(570.0);
                        ui.set_max_width(570.0);
                        ui.horizontal(|ui| {
                            ui.add_sized([242.0, 20.0], egui::Label::new(format!("Profondità di indagine (da piano campagna) ({}):", dl)));
                            res_box(ui, format!("{:.*}", digl, cedim.profmax * fl), false);
                            ui.add_space(46.0);
                            ui.add_sized([108.0, 20.0], egui::Label::new(egui::RichText::new("Cedimento (mm):").strong()));
                            res_box(ui, format!("{:.2}", cedim.delta_w * 10.0), true);
                        });
                        ui.horizontal(|ui| {
                            ui.add_sized([204.0, 20.0], egui::Label::new("Dimensioni fondazione reagente:"));
                            ui.add_sized([56.0, 20.0], egui::Label::new(format!("B' x L' ({}):", dl)));
                            res_box(
                                ui,
                                format!("{:.*}x{:.*}", digl, b1 * fl, digl, l1 * fl),
                                false,
                            );
                        });
                    });
                });
            });
        });
    });

    if chiudi {
        *open = false;
    }
}
