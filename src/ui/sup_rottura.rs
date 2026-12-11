use eframe::egui::{self, Align2, Color32, FontId, Painter, Pos2, Rect, Sense, Shape, Stroke, Vec2};
use crate::models::{CaliffoProject, UnitaMisura};

// Determina massimo ingombro x ed y della superficie di rottura per definire scala disegno
pub const TERZAGHI: i32 = 0;
pub const MEYERHOF: i32 = 1;
pub const BRINCH61: i32 = 2;
pub const BRINCH70: i32 = 3;
pub const VESIC: i32 = 4;
pub const EC7: i32 = 5;
pub const EC7_2024: i32 = 10;
pub const RICHARDS: i32 = 6;
pub const ROCCIA: i32 = 7;
pub const CUSTOM: i32 = 8;
pub const GREEK: i32 = 9;

#[derive(Debug, Clone, Default)]
pub struct DatiTriangolo {
    pub ltp: f64,
    pub stp: f64,
}

#[derive(Debug, Clone)]
pub struct SuperficieRottura {
    pub theory: i32,
    pub b_fond: f64,
    pub h_fond: f64,
    pub fi: f64,
    pub c: f64,
    pub q0: f64,
    pub alfa_b: f64,
    pub alfa_p: f64,
    pub sisma: i32,
    pub khk: f64,
    pub kv: f64,
    pub unita_len: UnitaMisura,
}

impl SuperficieRottura {
    pub fn from_project(project: &CaliffoProject, eq_fi_rad: f64, eq_c_int: f64) -> Self {
        let teoria = project.gf.teoria;
        let (eta, beta) = match teoria {
            // Imposta gli angoli base fondazione ed estradosso terre se la teoria li gestisce
            TERZAGHI | MEYERHOF | RICHARDS | GREEK => (0.0, 0.0),
            BRINCH61 | BRINCH70 | VESIC | ROCCIA | CUSTOM => (
                (project.gf.alfab as f64).to_radians(),
                (project.gf.alfap as f64).to_radians(),
            ),
            EC7 | EC7_2024 => ((project.gf.alfab as f64).to_radians(), 0.0),
            _ => (
                (project.gf.alfab as f64).to_radians(),
                (project.gf.alfap as f64).to_radians(),
            ),
        };

        Self {
            theory: teoria,
            b_fond: (project.gf.Bfond as f64).max(1.0),
            h_fond: project.gf.Hfond as f64,
            fi: eq_fi_rad,
            c: eq_c_int,
            q0: project.gf.q0 as f64,
            alfa_b: eta,
            alfa_p: beta,
            sisma: project.gf.sisma,
            khk: project.gf.sis.khk as f64,
            kv: project.gf.sis.kv as f64,
            unita_len: project.unita[0].clone(),
        }
    }
}

fn fmt_len(val_cm: f64, u: &UnitaMisura) -> String {
    if u.descr.is_empty() || u.fattU <= 0.0 {
        // Massima profondità superficie
        // Lunghezza lato 0-5
        // Superficie totale
        // Superficie triangolo passivo
        // Lunghezza tratto 0-5
        // Lunghezza tratto 4-5
        format!("{:.2} m", val_cm * 0.01)
    } else {
        let d = u.digit.max(0) as usize;
        // Lunghezza totale
        format!("{:.*} {}", d, val_cm * (u.fattU as f64), u.descr)
    }
}

fn fmt_area(val_cm2: f64, u: &UnitaMisura) -> String {
    if u.descr.is_empty() || u.fattU <= 0.0 {
        format!("{:.2} m²", val_cm2 / 10000.0)
    } else {
        let d = u.digit.max(0) as usize;
        let f = u.fattU as f64;
        format!("{:.*} {}²", d, val_cm2 * f * f, u.descr)
    }
}

fn ro_a(fi: f64, kh: f64, kv: f64, sisma: i32) -> f64 {
    if sisma == 0 || fi <= 0.0 {
        return std::f64::consts::FRAC_PI_4 + fi / 2.0;
    }
    let theta = (kh / (1.0 - kv).max(0.01)).atan();
    let diff = (fi - theta).max(0.01);
    let c1 = (diff.tan() * (diff.tan() + 1.0 / diff.tan()) * (1.0 + theta.tan() / diff.tan())).sqrt();
    let num = diff.tan() + c1;
    let den = 1.0 + theta.tan() * (diff.tan() + 1.0 / diff.tan());
    (num / den.max(1e-6)).atan().max(0.1)
}

fn ro_p(fi: f64, kh: f64, kv: f64, sisma: i32) -> f64 {
    if sisma == 0 || fi <= 0.0 {
        return std::f64::consts::FRAC_PI_4 - fi / 2.0;
    }
    let theta = (kh / (1.0 - kv).max(0.01)).atan();
    let diff = (fi - theta).max(0.01);
    let c2 = (diff.tan() * (diff.tan() + 1.0 / diff.tan()) * (1.0 - theta.tan() / diff.tan()).max(0.0)).sqrt();
    let num = c2 - diff.tan();
    let den = 1.0 - theta.tan() * (diff.tan() + 1.0 / diff.tan());
    (num / den.max(1e-6)).atan().max(0.1)
}

fn draw_dashed_line(painter: &Painter, p0: Pos2, p1: Pos2, stroke: Stroke) {
    let diff = p1 - p0;
    let len = diff.length();
    if len <= 1.0 {
        return;
    }
    let dir = diff / len;
    let mut d = 0.0_f32;
    while d < len {
        let end = (d + 4.0).min(len);
        painter.line_segment([p0 + dir * d, p0 + dir * end], stroke);
        d += 8.0;
    }
}

// -------------------------------------------------------------- //
// Scopo funzione   : disegna una linea di quota                  //
// Parametri formali: Canvas = Canvas in cui disegnare la quota   //
//                    x,y=coordinate iniziali liena quota         //
// Implementazione  : 30/03/1998 (CAP 3.0)                        //
// Autore           : Francesco Coppola                           //
// Modifica         : 14/06/2007 (CAP 6.0.2.07)                   //
// Motivazione      : Introdotto Handle Finestra                  //
// Autore           : Francesco Coppola                           //
// Ultima modifica  : 11/09/2019 (Califfo 1.2.6.1)                //
// Motivazione      : Tolto Handle Finestra e messo Canvas        //
// Autore           : Carmelo Viavattene                          //
// -------------------------------------------------------------- //
fn linea_quota(painter: &Painter, x: f32, y: f32, scala: f32, val_cm: f64, u: &UnitaMisura) {
    let stroke = Stroke::new(1.0_f32, Color32::BLACK);
    let len_px = scala * (val_cm as f32);
    painter.line_segment([Pos2::new(x, y), Pos2::new(x + len_px, y)], stroke);
    painter.line_segment([Pos2::new(x, y - 5.0), Pos2::new(x, y + 5.0)], stroke);
    painter.line_segment([Pos2::new(x + len_px, y - 5.0), Pos2::new(x + len_px, y + 5.0)], stroke);
    painter.line_segment([Pos2::new(x - 3.0, y + 3.0), Pos2::new(x + 3.0, y - 3.0)], stroke);
    painter.line_segment(
        [Pos2::new(x + len_px - 3.0, y + 3.0), Pos2::new(x + len_px + 3.0, y - 3.0)],
        stroke,
    );
    painter.text(
        Pos2::new(x + len_px / 2.0, y - 3.0),
        Align2::CENTER_BOTTOM,
        fmt_len(val_cm, u),
        FontId::proportional(11.0),
        Color32::BLACK,
    );
}

// -------------------------------------------------------------- //
// Scopo funzione   : disegna una linea di quota in verticale     //
// Parametri formali: Canvas = Canvas  in cui disegnare la quota  //
//                    x, y = coordinate iniziali linea quota      //
// Implementazione  : 23/07/2007 (CAP 6.0.2.07)                   //
// Autore           : Francesco Coppola                           //
// Modifica         : 11/09/2019 (Califfo 1.2.6.1)                //
// Autore           : Carmelo Viavattene                          //
// -------------------------------------------------------------- //
fn linea_quota_vert(painter: &Painter, x: f32, y: f32, scala: f32, val_cm: f64, u: &UnitaMisura) {
    if val_cm <= 0.0 {
        return;
    }
    let stroke = Stroke::new(1.0_f32, Color32::BLACK);
    let h_px = scala * (val_cm as f32);
    painter.line_segment([Pos2::new(x, y), Pos2::new(x, y - h_px)], stroke);
    painter.line_segment([Pos2::new(x - 5.0, y), Pos2::new(x + 5.0, y)], stroke);
    painter.line_segment([Pos2::new(x - 5.0, y - h_px), Pos2::new(x + 5.0, y - h_px)], stroke);
    painter.line_segment([Pos2::new(x - 3.0, y + 3.0), Pos2::new(x + 3.0, y - 3.0)], stroke);
    painter.line_segment(
        [Pos2::new(x - 3.0, y - h_px + 3.0), Pos2::new(x + 3.0, y - h_px - 3.0)],
        stroke,
    );
    painter.text(
        Pos2::new(x - 6.0, y - h_px / 2.0),
        Align2::RIGHT_CENTER,
        fmt_len(val_cm, u),
        FontId::proportional(11.0),
        Color32::BLACK,
    );
}

fn triangolo_attivo(
    painter: &Painter,
    scala_dis: f32,
    x0: f32,
    y0: f32,
    b_cm: f64,
    teta: f64,
    alfa: f64,
    flag: i32,
) {
    let b = b_cm as f32;
    // Lunghezza tratto 1-2
    let l = (b_cm / (2.0 * alfa.cos() * teta.cos())) as f32;
    let tan_a = alfa.tan() as f32;
    let cos_ta = (teta - alfa).cos() as f32;
    let sin_ta = (teta - alfa).sin() as f32;

    let p0 = Pos2::new(x0, y0);
    let p1 = Pos2::new(x0 - scala_dis * b, y0 + scala_dis * b * tan_a);
    let p2 = Pos2::new(
        x0 - scala_dis * (b - l * cos_ta),
        y0 + scala_dis * (b * tan_a + l * sin_ta),
    );

    let pen = Stroke::new(2.0_f32, Color32::from_rgb(128, 90, 18));
    let fill = Color32::from_rgb(220, 204, 172);
    painter.add(Shape::convex_polygon(vec![p0, p1, p2], fill, pen));

    let font = FontId::proportional(11.0);
    painter.text(Pos2::new(x0 + 3.0, y0 - 13.0), Align2::LEFT_TOP, "0", font.clone(), Color32::BLACK);
    painter.text(Pos2::new(p1.x - 8.0, p1.y), Align2::LEFT_TOP, "1", font.clone(), Color32::BLACK);
    painter.text(Pos2::new(p2.x - 8.0, p2.y), Align2::LEFT_TOP, "2", font, Color32::BLACK);

    if flag == 1 {
        let force_pen = Stroke::new(1.0_f32, Color32::from_rgb(220, 110, 0));
        let mut delta = 0.2_f32;
        while delta <= 0.9_f32 {
            let a1 = Pos2::new(
                x0 - scala_dis * (b - delta * l * cos_ta),
                y0 + scala_dis * (b * tan_a + delta * l * sin_ta),
            );
            let a2 = Pos2::new(
                x0 - scala_dis * (b - delta * b),
                y0 + scala_dis * (b * tan_a - delta * b * tan_a),
            );
            let a3 = Pos2::new(
                x0 - scala_dis * (b - l * cos_ta - delta * (b - l * cos_ta)),
                y0 + scala_dis * (b * tan_a + l * sin_ta - delta * (b * tan_a + l * sin_ta)),
            );
            painter.line_segment([a1, a2], force_pen);
            painter.line_segment([a2, a3], force_pen);
            delta += 0.2_f32;
        }
    }
}

fn triangolo_passivo(
    painter: &Painter,
    scala_dis: f32,
    x0: f32,
    y0: f32,
    l1_cm: f64,
    beta: f64,
    teta1: f64,
) -> DatiTriangolo {
    let l1 = l1_cm as f32;
    // Disegna il triangolo passivo
    let cos_t1 = teta1.cos() as f32;
    let sin_t1 = teta1.sin() as f32;
    // Pixel di origine di tutto il disegno
    let tan_b = beta.tan() as f32;
    let tan_t1 = teta1.tan() as f32;
    let denom = (tan_b + tan_t1).max(1e-5);

    let p0 = Pos2::new(x0, y0);
    let p1 = Pos2::new(x0 + scala_dis * l1 * cos_t1, y0 + scala_dis * l1 * sin_t1);
    let p2 = Pos2::new(
        x0 + 2.0 * scala_dis * l1 * (sin_t1 / denom),
        y0 + 2.0 * scala_dis * l1 * (sin_t1 * tan_b / denom),
    );

    let pen = Stroke::new(2.0_f32, Color32::from_rgb(128, 90, 18));
    let fill = Color32::from_rgb(204, 220, 172);
    painter.add(Shape::convex_polygon(vec![p0, p1, p2], fill, pen));

    let denom_d = (beta.tan() + teta1.tan()).max(1e-6);
    let x5_rel = 2.0 * l1_cm * teta1.sin() / denom_d;
    let y5_rel = 2.0 * l1_cm * teta1.sin() * beta.tan() / denom_d;
    let x4_rel = l1_cm * teta1.cos();
    let y4_rel = l1_cm * teta1.sin();

    let ltp = ((x5_rel - x4_rel).powi(2) + (y5_rel - y4_rel).powi(2)).sqrt();
    let stp = -x5_rel * y5_rel / 2.0 + (x5_rel - x4_rel) * (y5_rel + y4_rel) / 2.0 + x4_rel * y4_rel / 2.0;

    let font = FontId::proportional(11.0);
    painter.text(Pos2::new(p2.x, p2.y + 1.0), Align2::LEFT_TOP, "5", font.clone(), Color32::BLACK);
    painter.text(Pos2::new(p1.x, p1.y), Align2::LEFT_TOP, "4", font, Color32::BLACK);

    let force_pen = Stroke::new(1.0_f32, Color32::from_rgb(220, 110, 0));
    let mut delta = 0.2_f32;
    while delta <= 0.9_f32 {
        let f1 = Pos2::new(x0 + scala_dis * delta * l1 * cos_t1, y0 + scala_dis * delta * l1 * sin_t1);
        let f2 = Pos2::new(
            x0 + scala_dis * delta * 2.0 * l1 * sin_t1 / denom,
            y0 + scala_dis * delta * 2.0 * l1 * sin_t1 * tan_b / denom,
        );
        let f3 = Pos2::new(
            x0 + scala_dis * (l1 * cos_t1 + delta * (2.0 * l1 * sin_t1 / denom - l1 * cos_t1)),
            y0 + scala_dis * (l1 * sin_t1 + delta * (2.0 * l1 * sin_t1 * tan_b / denom - l1 * sin_t1)),
        );
        painter.line_segment([f1, f2], force_pen);
        painter.line_segment([f2, f3], force_pen);
        delta += 0.2_f32;
    }

    DatiTriangolo { ltp, stp }
}

fn draw_point_3(painter: &Painter, x: f32, y: f32) {
    let pen = Stroke::new(1.5_f32, Color32::from_rgb(255, 0, 255));
    painter.line_segment([Pos2::new(x + 4.0, y + 4.0), Pos2::new(x - 4.0, y - 4.0)], pen);
    painter.line_segment([Pos2::new(x + 4.0, y - 4.0), Pos2::new(x - 4.0, y + 4.0)], pen);
    painter.text(Pos2::new(x - 2.0, y + 4.0), Align2::LEFT_TOP, "3", FontId::proportional(11.0), Color32::BLACK);
}

pub fn disegna_superficie_rottura(painter: &Painter, rect: Rect, data: &SuperficieRottura) {
    let pi = std::f64::consts::PI;
    let fi = data.fi;
    let eta = data.alfa_b;
    let beta = data.alfa_p;
    let b_fond = data.b_fond;
    let h_fond = data.h_fond;

    // Definisce scala del disegno
    let (xmax, ymax) = match data.theory {
        TERZAGHI => {
            let k = fi.tan();
            let r0 = b_fond / (2.0 * fi.cos());
            let l1 = r0 * ((3.0 * pi / 4.0 - fi / 2.0) * k).exp();
            // Determina punto di massima profondità
            (2.0 * l1 / (pi / 4.0 - fi / 2.0).cos(), r0 * ((pi / 2.0) * k).exp() * (pi / 2.0 + fi).sin())
        }
        MEYERHOF => {
            let teta = pi / 4.0 + fi / 2.0;
            let k = fi.tan();
            // Superficie spirale
            // Lunghezza lato 2-3-4
            let r0 = b_fond / (2.0 * teta.cos() * (teta * k).exp());
            let beta0 = (h_fond / (r0 * (pi * k).exp()).abs().max(1e-6)).atan();
            let ni = 0.5 * (pi / 4.0 - fi / 2.0);
            let ym = r0 * ((pi / 2.0 + fi) * k).exp() * (pi / 2.0 + fi).sin();
            let xm = if h_fond < r0 * (3.0 * pi / 2.0 * k).exp() {
                // Disegna triangolo passivo
                let x = r0 * ((pi + beta0 - ni) * k).exp() * (pi + beta0 - ni).cos();
                let y = r0 * ((pi + beta0 - ni) * k).exp() * (pi + beta0 - ni).sin();
                -x + (h_fond + y) / (pi / 2.0 - fi + beta0 - ni).tan().max(1e-5)
            } else {
                r0 * (pi * k).exp()
            };
            (xm, ym)
        }
        RICHARDS => {
            let tanroa = ro_a(fi, data.khk, data.kv, data.sisma).tan();
            let tanrop = ro_p(fi, data.khk, data.kv, data.sisma).tan().max(1e-5);
            (b_fond * tanroa / tanrop, b_fond * tanroa)
        }
        _ => {
            let k = fi.tan();
            let teta = pi / 4.0 + fi / 2.0;
            let r0 = b_fond / (2.0 * teta.cos() * eta.cos() * ((teta + eta) * k).exp());
            let l1 = r0 * ((3.0 * pi / 4.0 + fi / 2.0) * k).exp();
            (2.0 * l1 / (pi / 4.0 - fi / 2.0).cos(), r0 * ((pi / 2.0 + fi) * k).exp() * (pi / 2.0 + fi).sin())
        }
    };

    let leg_w = 215.0_f32;
    let _leg_h = 156.0_f32;

    let avail_w = (rect.width() - 20.0).max(200.0);
    let avail_h = (rect.height() - 20.0).max(180.0);
    // Riserva lo spazio per non sovrapporre il cuneo passivo (punto 5) al riquadro Legenda
    let eff_w = (avail_w - 50.0).min(avail_w - leg_w * 0.48);
    let mut scala_dis = (eff_w as f64) / (b_fond + xmax).max(1.0);
    if scala_dis * (h_fond + ymax) > (avail_h - 50.0) as f64 {
        scala_dis = ((avail_h - 50.0) as f64) / (h_fond + ymax).max(1.0);
    }
        if data.theory == MEYERHOF {
        scala_dis *= 0.78;
    }

    let sd = scala_dis as f32;
    let b_f = b_fond as f32;
    let h_f = h_fond as f32;
    let tan_b = beta.tan() as f32;
    let tan_e = eta.tan() as f32;

    let left = rect.left() + 10.0;
    let top = rect.top() + 10.0;
    let right = rect.right() - 10.0;
    let bottom = rect.bottom() - 10.0;

    let x0 = left + 40.0 + sd * b_f;
    let y0 = top + 30.0 + (40.0 + sd * b_f) * tan_b + sd * h_f;

    let bg_rect = Rect::from_min_max(Pos2::new(left, top), Pos2::new(right, bottom));
    painter.rect_filled(bg_rect, 5.0, Color32::WHITE);
    painter.rect_stroke(bg_rect, 5.0, Stroke::new(1.0_f32, Color32::BLACK));

    let left_wall_x = (x0 - sd * b_f - 30.0).max(left + 1.0);
    let terrain_pts = vec![
        Pos2::new(left_wall_x, top + 30.0),
        Pos2::new(x0 - sd * b_f, y0 - sd * (h_f + b_f * tan_b)),
        Pos2::new(x0 - sd * b_f, y0 + sd * b_f * tan_e),
        Pos2::new(x0, y0),
        Pos2::new(x0, y0 - sd * h_f),
        Pos2::new(right - 1.0, top + 30.0 + (right - left) * tan_b),
        Pos2::new(right - 1.0, bottom - 1.0),
        Pos2::new(left_wall_x, bottom - 1.0),
    ];
    painter.add(Shape::Path(egui::epaint::PathShape {
        // Piazza il triangolo piano di campagna
        points: terrain_pts,
        closed: true,
        fill: Color32::from_rgb(255, 218, 185),
        stroke: Stroke::new(2.0_f32, Color32::from_rgb(128, 0, 0)).into(),
    }));

    // Zona occupata dalla fondazione lasciata in bianco (come nel C#)
    let fond_pts = vec![
        Pos2::new(x0 - sd * b_f, y0 - sd * (h_f + b_f * tan_b)),
        Pos2::new(x0, y0 - sd * h_f),
        Pos2::new(x0, y0),
        Pos2::new(x0 - sd * b_f, y0 + sd * b_f * tan_e),
    ];
    painter.add(Shape::convex_polygon(
        fond_pts,
        Color32::WHITE,
        Stroke::new(1.2_f32, Color32::BLACK),
    ));

    let pc_x = x0 - sd * b_f / 2.0;
    let pc_y = y0 - sd * (h_f + (b_f / 2.0) * tan_b);
    painter.add(Shape::convex_polygon(
        vec![
            Pos2::new(pc_x, pc_y),
            Pos2::new(pc_x - 10.0, pc_y - 10.0),
            Pos2::new(pc_x + 10.0, pc_y - 10.0),
        ],
        Color32::RED,
        Stroke::new(1.0_f32, Color32::BLACK),
    ));
    painter.text(
        Pos2::new(pc_x, pc_y - 14.0),
        Align2::CENTER_BOTTOM,
        "Piano di campagna",
        FontId::proportional(11.0),
        Color32::from_rgb(128, 0, 0),
    );

    draw_dashed_line(
        painter,
        Pos2::new(x0 - sd * b_f, y0 - sd * (h_f + b_f * tan_b)),
        Pos2::new(x0, y0 - sd * h_f),
        Stroke::new(1.0_f32, Color32::BLACK),
    );

    linea_quota(painter, x0 - sd * b_f, y0 - 15.0, sd, b_fond, &data.unita_len);
    linea_quota_vert(painter, x0 - 15.0, y0, sd, h_fond, &data.unita_len);

    let (l_12, y3_pc, a_att): (f64, f64, f64);
    let (mut l_234, mut l_45, mut l_05, mut a_spir, mut a_pas) = (0.0_f64, 0.0_f64, 0.0_f64, 0.0_f64, 0.0_f64);
    let spir_pen = Stroke::new(2.0_f32, Color32::from_rgb(128, 90, 18));
    let spir_fill = Color32::from_rgb(220, 220, 172);
    let force_pen = Stroke::new(1.0_f32, Color32::from_rgb(220, 110, 0));

    match data.theory {
        TERZAGHI => {
            let teta = fi;
            // Disegna il triangolo attivo
            triangolo_attivo(painter, sd, x0, y0, b_fond, teta, eta, 0);
            l_12 = b_fond / (2.0 * teta.cos());
            // Superficie triangolo attivo
            a_att = b_fond * b_fond * teta.tan() / 4.0;

            let k = fi.tan();
            let r0 = b_fond / (2.0 * fi.cos());
            let l1 = r0 * ((3.0 * pi / 4.0 - fi / 2.0) * k).exp();
            let teta1 = pi / 4.0 - fi / 2.0;
            let tr = triangolo_passivo(painter, sd, x0, y0, l1, beta, teta1);
            l_45 = tr.ltp;
            l_05 = 2.0 * tr.ltp * (pi / 4.0 + fi / 2.0).sin();
            a_pas = tr.stp;

            // Disegna spirale logaritmica
            let step = (3.0 * pi / 4.0 + fi / 2.0 - teta) / 15.0;
            let mut pts = Vec::with_capacity(17);
            for idx in 0..=15 {
                let ang = (idx as f64) * step;
                let r = r0 * (ang * k).exp();
                pts.push(Pos2::new(
                    x0 - sd * ((r * (ang + teta).cos()) as f32),
                    y0 + sd * ((r * (ang + teta).sin()) as f32),
                ));
            }
            pts.push(Pos2::new(x0, y0));
            painter.add(Shape::Path(egui::epaint::PathShape {
                points: pts,
                closed: true,
                fill: spir_fill,
                stroke: spir_pen.into(),
            }));

            let d_ang = 3.0 * pi / 4.0 + fi / 2.0 - teta;
            if fi.abs() > 1e-6 {
                l_234 = r0 / k * ((d_ang * k).exp() - 1.0);
                a_spir = r0 * r0 / k * ((d_ang * 2.0 * k).exp() - 1.0) / 4.0;
            } else {
                l_234 = r0 * d_ang;
                a_spir = r0 * r0 * d_ang / 2.0;
            }

            let mut delta = 0.2_f64;
            while delta <= 0.9_f64 {
                let r0i = delta * b_fond / (2.0 * fi.cos());
                let mut p_prev = Pos2::new(
                    x0 - sd * ((r0i * teta.cos()) as f32),
                    y0 + sd * ((r0i * teta.sin()) as f32),
                );
                for idx in 1..=15 {
                    let ang = (idx as f64) * step;
                    let ri = r0i * (ang * k).exp();
                    let p_curr = Pos2::new(
                        x0 - sd * ((ri * (ang + teta).cos()) as f32),
                        y0 + sd * ((ri * (ang + teta).sin()) as f32),
                    );
                    painter.line_segment([p_prev, p_curr], force_pen);
                    p_prev = p_curr;
                }
                let ang_r = delta * d_ang;
                let rr = r0 * (ang_r * k).exp();
                painter.line_segment(
                    [
                        Pos2::new(x0, y0),
                        Pos2::new(
                            x0 - sd * ((rr * (ang_r + teta).cos()) as f32),
                            y0 + sd * ((rr * (ang_r + teta).sin()) as f32),
                        ),
                    ],
                    force_pen,
                );
                delta += 0.2;
            }

            let xm3 = r0 * ((pi / 2.0) * k).exp() * (pi / 2.0 + fi).cos();
            let ym3 = r0 * ((pi / 2.0) * k).exp() * (pi / 2.0 + fi).sin();
            draw_point_3(painter, x0 - sd * (xm3 as f32), y0 + sd * (ym3 as f32));
            y3_pc = ym3 + h_fond;
        }

        MEYERHOF => {
            let teta = pi / 4.0 + fi / 2.0;
            triangolo_attivo(painter, sd, x0, y0, b_fond, teta, eta, 1);
            l_12 = b_fond / (2.0 * teta.cos());
            a_att = b_fond * b_fond * teta.cos() / 4.0;

            let k = fi.tan();
            let r0 = b_fond / (2.0 * teta.cos() * (teta * k).exp());
            let beta0 = (h_fond / (r0 * (pi * k).exp()).abs().max(1e-6)).atan();
            let ni = 0.5 * (pi / 4.0 - fi / 2.0);
            let step = if h_fond > r0 * (3.0 * pi / 2.0 * k).exp() {
                (3.0 * pi / 2.0 - teta) / 15.0
            } else {
                (pi + beta0 - ni - teta) / 15.0
            };

            let mut pts = Vec::with_capacity(17);
            for idx in 0..=15 {
                let ang = teta + (idx as f64) * step;
                let r = r0 * (ang * k).exp();
                pts.push(Pos2::new(
                    x0 - sd * ((r * ang.cos()) as f32),
                    y0 + sd * ((r * ang.sin()) as f32),
                ));
            }
            pts.push(Pos2::new(x0, y0));
            painter.add(Shape::Path(egui::epaint::PathShape {
                points: pts,
                closed: true,
                fill: spir_fill,
                stroke: spir_pen.into(),
            }));

            let ang_end = step * 15.0 + teta;
            if fi.abs() > 1e-6 {
                l_234 = r0 / k * ((ang_end * k).exp() - (teta * k).exp());
                a_spir = r0 * r0 / k * ((ang_end * 2.0 * k).exp() - (teta * 2.0 * k).exp()) / 4.0;
            } else {
                l_234 = r0 * step * 15.0;
                a_spir = r0 * r0 * step * 7.5;
            }

            let mut delta = 0.2_f64;
            while delta <= 0.9_f64 {
                // Anche rette radiali
                let r0i = delta * b_fond / (2.0 * teta.cos() * (teta * k).exp());
                let mut p_prev = Pos2::new(
                    x0 - sd * ((r0i * (teta * k).exp() * teta.cos()) as f32),
                    y0 + sd * ((r0i * (teta * k).exp() * teta.sin()) as f32),
                );
                for idx in 1..=15 {
                    let ang = teta + (idx as f64) * step;
                    let ri = r0i * (ang * k).exp();
                    let p_curr = Pos2::new(
                        x0 - sd * ((ri * ang.cos()) as f32),
                        y0 + sd * ((ri * ang.sin()) as f32),
                    );
                    painter.line_segment([p_prev, p_curr], force_pen);
                    p_prev = p_curr;
                }
                let ang_r = teta + delta * step * 15.0;
                let rr = r0 * (ang_r * k).exp();
                painter.line_segment(
                    [
                        Pos2::new(x0, y0),
                        Pos2::new(x0 - sd * ((rr * ang_r.cos()) as f32), y0 + sd * ((rr * ang_r.sin()) as f32)),
                    ],
                    force_pen,
                );
                delta += 0.2;
            }

            let xm3 = r0 * ((pi / 2.0 + fi) * k).exp() * (pi / 2.0 + fi).cos();
            let ym3 = r0 * ((pi / 2.0 + fi) * k).exp() * (pi / 2.0 + fi).sin();
            draw_point_3(painter, x0 - sd * (xm3 as f32), y0 + sd * (ym3 as f32));
            y3_pc = ym3 + h_fond;

            if h_fond < r0 * (3.0 * pi / 2.0 * k).exp() {
                let xp = r0 * ((pi + beta0 - ni) * k).exp() * (pi + beta0 - ni).cos();
                let yp = r0 * ((pi + beta0 - ni) * k).exp() * (pi + beta0 - ni).sin();
                let tan_m = (pi / 2.0 - fi + beta0 - ni).tan().max(1e-5);
                let x5 = xp - (h_fond + yp) / tan_m;
                let p0 = Pos2::new(x0, y0);
                let p1 = Pos2::new(x0 - sd * (xp as f32), y0 + sd * (yp as f32));
                let p2 = Pos2::new(x0 - sd * (x5 as f32), y0 - sd * h_f);
                painter.add(Shape::convex_polygon(vec![p0, p1, p2], spir_fill, spir_pen));

                // Rigatura interna del triangolo 0-4-5 (come nel C#)
                let mut delta = 0.2_f32;
                while delta <= 0.9_f32 {
                    let f1 = p0 + (p1 - p0) * delta;
                    let f2 = p0 + (p2 - p0) * delta;
                    let f3 = p1 + (p2 - p1) * delta;
                    painter.line_segment([f1, f2], force_pen);
                    painter.line_segment([p0, f3], force_pen);
                    delta += 0.2_f32;
                }

                painter.text(Pos2::new(p2.x + 2.0, p2.y + 1.0), Align2::LEFT_TOP, "5", FontId::proportional(11.0), Color32::BLACK);
                painter.text(Pos2::new(p1.x + 2.0, p1.y), Align2::LEFT_TOP, "4", FontId::proportional(11.0), Color32::BLACK);

                l_45 = (((h_fond + yp) / tan_m).powi(2) + (h_fond + yp).powi(2)).sqrt();
                l_05 = x5.abs();
                a_pas = (((h_fond + yp) / tan_m - xp) * h_fond / 2.0
                    - ((h_fond + yp) / tan_m) * (h_fond - yp) / 2.0
                    - xp * yp / 2.0)
                    .abs();
            }
        }
        RICHARDS => {
            let tanroa = ro_a(fi, data.khk, data.kv, data.sisma).tan();
            let tanrop = ro_p(fi, data.khk, data.kv, data.sisma).tan().max(1e-5);
            let p0 = Pos2::new(x0, y0);
            let p1 = Pos2::new(x0 - sd * b_f, y0);
            let p2 = Pos2::new(x0, y0 + sd * b_f * (tanroa as f32));
            painter.add(Shape::convex_polygon(vec![p0, p1, p2], spir_fill, spir_pen));

            let p5 = Pos2::new(x0 + sd * ((b_fond * tanroa / tanrop) as f32), y0);
            painter.add(Shape::convex_polygon(vec![p0, p2, p5], spir_fill, spir_pen));

            // Rigatura interna dei due triangoli di Richards (come nel C#)
            let mut delta = 0.2_f32;
            while delta <= 0.9_f32 {
                // Triangolo attivo 0-1-2
                let a1 = p0 + (p1 - p0) * delta;
                let a2 = p0 + (p2 - p0) * delta;
                let a3 = p1 + (p2 - p1) * delta;
                painter.line_segment([a1, a2], force_pen);
                painter.line_segment([p0, a3], force_pen);

                // Triangolo passivo 0-2-5
                let b1 = p0 + (p2 - p0) * delta;
                let b2 = p0 + (p5 - p0) * delta;
                let b3 = p2 + (p5 - p2) * delta;
                painter.line_segment([b1, b2], force_pen);
                painter.line_segment([p0, b3], force_pen);
                delta += 0.2_f32;
            }

            let font = FontId::proportional(11.0);
            painter.text(Pos2::new(x0 + 3.0, y0 - 13.0), Align2::LEFT_TOP, "0", font.clone(), Color32::BLACK);
            painter.text(Pos2::new(p1.x - 8.0, y0), Align2::LEFT_TOP, "1", font.clone(), Color32::BLACK);
            painter.text(Pos2::new(x0 - 12.0, p2.y), Align2::LEFT_TOP, "2-3-4", font.clone(), Color32::BLACK);
            painter.text(Pos2::new(p5.x, y0 + 1.0), Align2::LEFT_TOP, "5", font, Color32::BLACK);

            l_12 = b_fond / tanroa.atan().cos();
            a_att = b_fond * b_fond * tanroa / 2.0;
            l_45 = b_fond * tanroa / tanrop.atan().sin();
            l_05 = b_fond * tanroa / tanrop;
            a_pas = b_fond * b_fond * tanroa * tanroa / (2.0 * tanrop);
            y3_pc = b_fond * tanroa + h_fond;
        }
        _ => {
            let teta = pi / 4.0 + fi / 2.0;
            triangolo_attivo(painter, sd, x0, y0, b_fond, teta, eta, 1);
            l_12 = b_fond / (2.0 * teta.cos());
            a_att = b_fond * b_fond * teta.tan() / 4.0;

            let k = fi.tan();
            let r0 = b_fond / (2.0 * teta.cos() * eta.cos() * ((teta + eta) * k).exp());
            let l1 = r0 * ((3.0 * pi / 4.0 + fi / 2.0) * k).exp();
            let teta1 = pi / 4.0 - fi / 2.0;
            let tr = triangolo_passivo(painter, sd, x0, y0, l1, beta, teta1);
            l_45 = tr.ltp;
            l_05 = 2.0 * tr.ltp * (pi / 4.0 + fi / 2.0).sin();
            a_pas = tr.stp;

            let step = (3.0 * pi / 4.0 + fi / 2.0 - teta - eta) / 15.0;
            let mut pts = Vec::with_capacity(17);
            for idx in 0..=15 {
                let ang = teta + eta + (idx as f64) * step;
                let r = r0 * (ang * k).exp();
                pts.push(Pos2::new(
                    x0 - sd * ((r * ang.cos()) as f32),
                    y0 + sd * ((r * ang.sin()) as f32),
                ));
            }
            pts.push(Pos2::new(x0, y0));
            painter.add(Shape::Path(egui::epaint::PathShape {
                points: pts,
                closed: true,
                fill: spir_fill,
                stroke: spir_pen.into(),
            }));

            let ang_end = 3.0 * pi / 4.0 + fi / 2.0;
            if fi.abs() > 1e-6 {
                l_234 = r0 / k * ((ang_end * k).exp() - ((teta + eta) * k).exp());
                a_spir = r0 * r0 / k * ((ang_end * 2.0 * k).exp() - ((teta + eta) * 2.0 * k).exp()) / 4.0;
            } else {
                l_234 = r0 * (3.0 * pi / 4.0 - teta - eta);
                a_spir = r0 * r0 * (3.0 * pi / 4.0 - teta - eta) / 2.0;
            }

            let mut delta = 0.2_f64;
            while delta <= 0.9_f64 {
                let r0i = delta * b_fond / (2.0 * teta.cos() * eta.cos() * ((teta + eta) * k).exp());
                let mut p_prev = Pos2::new(
                    x0 - sd * ((r0i * ((teta + eta) * k).exp() * (teta + eta).cos()) as f32),
                    y0 + sd * ((r0i * ((teta + eta) * k).exp() * (teta + eta).sin()) as f32),
                );
                for idx in 1..=15 {
                    let ang = teta + eta + (idx as f64) * step;
                    let ri = r0i * (ang * k).exp();
                    let p_curr = Pos2::new(
                        x0 - sd * ((ri * ang.cos()) as f32),
                        y0 + sd * ((ri * ang.sin()) as f32),
                    );
                    painter.line_segment([p_prev, p_curr], force_pen);
                    p_prev = p_curr;
                }
                let ang_r = teta + eta + delta * (ang_end - teta - eta);
                let rr = r0 * (ang_r * k).exp();
                painter.line_segment(
                    [
                        Pos2::new(x0, y0),
                        Pos2::new(x0 - sd * ((rr * ang_r.cos()) as f32), y0 + sd * ((rr * ang_r.sin()) as f32)),
                    ],
                    force_pen,
                );
                delta += 0.2;
            }

            let xm3 = r0 * ((pi / 2.0 + fi) * k).exp() * (pi / 2.0 + fi).cos();
            let ym3 = r0 * ((pi / 2.0 + fi) * k).exp() * (pi / 2.0 + fi).sin();
            draw_point_3(painter, x0 - sd * (xm3 as f32), y0 + sd * (ym3 as f32));
            y3_pc = ym3 + h_fond;
        }
    }

    let leg_w = 225.0_f32;
    let leg_h = 168.0_f32;
    let leg_rect = Rect::from_min_size(
        Pos2::new(right - leg_w - 6.0, bottom - leg_h - 6.0),
        Vec2::new(leg_w, leg_h),
    );
    painter.rect_filled(leg_rect, 2.0, Color32::from_rgb(255, 192, 203));
    painter.rect_stroke(leg_rect, 2.0, Stroke::new(1.0_f32, Color32::BLACK));

    let lx = leg_rect.left() + 6.0;
    let rx = leg_rect.right() - 6.0;
    let mut ly = leg_rect.top() + 4.0;
    let f_bold = FontId::proportional(11.0);
    let f_norm = FontId::proportional(10.5);

    painter.text(Pos2::new(leg_rect.center().x, ly), Align2::CENTER_TOP, "LEGENDA", f_bold.clone(), Color32::BLACK);
    ly += 14.0;
    painter.text(Pos2::new(lx, ly), Align2::LEFT_TOP, "Lunghezze", f_bold.clone(), Color32::BLACK);
    ly += 12.0;

    let rows_len = [
        ("Lato 1-2:", fmt_len(l_12, &data.unita_len)),
        ("Spirale 2-3-4:", fmt_len(l_234, &data.unita_len)),
        ("Lato 4-5:", fmt_len(l_45, &data.unita_len)),
        ("Lunghezza totale:", fmt_len(l_12 + l_234 + l_45, &data.unita_len)),
        ("Lato 0-5:", fmt_len(l_05, &data.unita_len)),
        ("y3 (da Piano campagna):", fmt_len(y3_pc, &data.unita_len)),
    ];
    for (lbl, val) in rows_len {
        painter.text(Pos2::new(lx + 4.0, ly), Align2::LEFT_TOP, lbl, f_norm.clone(), Color32::BLACK);
        painter.text(Pos2::new(rx, ly), Align2::RIGHT_TOP, val, f_norm.clone(), Color32::BLACK);
        ly += 12.0;
    }

    ly += 2.0;
    painter.text(Pos2::new(lx, ly), Align2::LEFT_TOP, "Superfici", f_bold, Color32::BLACK);
    ly += 12.0;

    let rows_area = [
        ("Cuneo attivo (0-1-2):", fmt_area(a_att, &data.unita_len)),
        ("Spirale (0-2-3-4):", fmt_area(a_spir, &data.unita_len)),
        ("Cuneo passivo (0-4-5):", fmt_area(a_pas, &data.unita_len)),
        ("Superficie totale:", fmt_area(a_att + a_spir + a_pas, &data.unita_len)),
    ];
    for (lbl, val) in rows_area {
        painter.text(Pos2::new(lx + 4.0, ly), Align2::LEFT_TOP, lbl, f_norm.clone(), Color32::BLACK);
        painter.text(Pos2::new(rx, ly), Align2::RIGHT_TOP, val, f_norm.clone(), Color32::BLACK);
        ly += 12.0;
    }
}

pub fn draw_surface_of_failure_window(ui: &mut egui::Ui, data: &SuperficieRottura) {
    let (response, painter) = ui.allocate_painter(
        Vec2::new(ui.available_width().max(650.0), ui.available_height().max(400.0)),
        Sense::hover(),
    );
    disegna_superficie_rottura(&painter, response.rect, data);
}
