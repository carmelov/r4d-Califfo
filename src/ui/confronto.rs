// src/ui/confronto.rs
// Traduzione fedele di ConfrontoDialog.cs / ConfrontoDialog.Designer.cs

use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, Sense, Shape, Stroke, Vec2};
use crate::constants::*;
use crate::math_engine::{ny1grado_default, nykbj_default, nymrt_default, riempi_input, CalcContext, Qlim};
use crate::models::{CaliffoProject, Sollecitazioni, UnitaMisura};

#[derive(Debug, Clone)]
pub struct ConfrontoDialog {
    // Legge la combinazione da considerare
    pub numcomb: usize,
    pub tab_index: usize, // 0 = Teorie generali, 1 = Sub teorie con Ny
    pub qlim: [[f64; 22]; 9],
    // Disegna diagramma a barre delle varie teorie
    // Definisce la scala di rappresentazione
    pub qlim_maxd: f64,
    pub qlim_mind: f64,
    pub qlim_medd: f64,
    pub sqm: f64,
    pub qlim_maxnd: f64,
    pub qlim_minnd: f64,
    pub qlim_mednd: f64,
    pub sqmnd: f64,
    pub qlim_max_sub: f64,
    pub qlim_min_sub: f64,
    pub qlim_med_sub: f64,
    pub sqm_sub: f64,
    pub calcolo_valido: bool,
}

impl Default for ConfrontoDialog {
    fn default() -> Self {
        Self {
            numcomb: 0,
            tab_index: 0,
            qlim: [[0.0; 22]; 9],
            qlim_maxd: 0.0,
            qlim_mind: 0.0,
            qlim_medd: 0.0,
            sqm: 0.0,
            qlim_maxnd: 0.0,
            qlim_minnd: 0.0,
            qlim_mednd: 0.0,
            sqmnd: 0.0,
            qlim_max_sub: 0.0,
            qlim_min_sub: 0.0,
            qlim_med_sub: 0.0,
            sqm_sub: 0.0,
            calcolo_valido: true,
        }
    }
}

fn get_soll_attiva(project: &CaliffoProject) -> &Sollecitazioni {
    match project.gf.sisma {
        1 => &project.soll_si,
        2 => &project.soll_sg,
        _ => &project.soll_st,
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

impl ConfrontoDialog {
    pub fn ricalcola(&mut self, project: &CaliffoProject) {
        let soll = get_soll_attiva(project);
        let n_comb = (soll.numsoll.max(1) as usize).min(NMAXCOMB);
        if self.numcomb >= n_comb {
            self.numcomb = 0;
        }

        let mut ctx = CalcContext::default();
        ctx.ny1grado = ny1grado_default();
        ctx.nymrt = nymrt_default();
        ctx.nykbj = nykbj_default();

        let mut warnings = Vec::new();
        self.qlim = [[0.0; 22]; 9];
        self.calcolo_valido = true;

        // 1. Calcolo del carico limite in condizioni DRENATE (teorie 0..=8 -> TER..GRE)
        let mut gf_dren = project.gf.clone();
        // Memorizza provvisoriamente gf.drenata per resettarlo alla fine
        // Esegue le stesse operazioni ma per la condizione NON drenata //
        gf_dren.drenata = false;
        gf_dren.ennegamma = STANDARD;

        self.qlim_maxd = 0.0;
        self.qlim_mind = 1000000.0;
        let mut qlim_somm = 0.0;

        // Scrive legenda ed imposta colore grafico
        // imposta colore grafico
        // E poi quindi le non drenate
        // Prima le drenate
        for teoria in 0..=8usize {
            let teoria_cod = if teoria == 8 { GREEK } else { teoria as i32 };
            let inp = riempi_input(&gf_dren, soll, self.numcomb, teoria_cod, &project.m, &mut warnings);
            if inp.Be * inp.Le == 0.0 {
                self.calcolo_valido = false;
                return;
            }
            let mut q = Qlim(&inp, &ctx).qult;
            if inp.teoria == ROCCIA {
                q *= (gf_dren.rdq as f64) * (gf_dren.rdq as f64);
            }
            self.qlim[teoria][0] = q;
            if q > self.qlim_maxd { self.qlim_maxd = q; }
            if q < self.qlim_mind { self.qlim_mind = q; }
            qlim_somm += q;
        }
        if self.qlim_mind == 1000000.0 { self.qlim_mind = 0.0; }
        self.qlim_medd = qlim_somm / 9.0;

        let mut sqm_somm = 0.0;
        for teoria in 0..=8usize {
            sqm_somm += (self.qlim[teoria][0] - self.qlim_medd).powi(2);
        }
        self.sqm = (sqm_somm / 8.0).sqrt();

        // 2. Calcolo del carico limite in condizioni NON DRENATE (escluse teoria 5=EC7 e 6=RICHARDS)
        let mut gf_nd = project.gf.clone();
        gf_nd.drenata = true;
        gf_nd.ennegamma = STANDARD;

        self.qlim_maxnd = 0.0;
        self.qlim_minnd = 1000000.0;
        qlim_somm = 0.0;

        for teoria in 0..=8usize {
            if teoria == 5 || teoria == 6 {
                continue;
            }
            let teoria_cod = if teoria == 8 { GREEK } else { teoria as i32 };
            let inp = riempi_input(&gf_nd, soll, self.numcomb, teoria_cod, &project.m, &mut warnings);
            if inp.Be * inp.Le == 0.0 {
                self.calcolo_valido = false;
                return;
            }
            let q = Qlim(&inp, &ctx).qult;
            self.qlim[teoria][1] = q;
            if q > self.qlim_maxnd { self.qlim_maxnd = q; }
            if q < self.qlim_minnd { self.qlim_minnd = q; }
            qlim_somm += q;
        }
        if self.qlim_minnd == 1000000.0 { self.qlim_minnd = 0.0; }
        self.qlim_mednd = qlim_somm / 7.0;

        sqm_somm = 0.0;
        for teoria in 0..=8usize {
            if teoria == 5 || teoria == 6 {
                continue;
            }
            sqm_somm += (self.qlim[teoria][1] - self.qlim_mednd).powi(2);
        }
        self.sqmnd = (sqm_somm / 6.0).sqrt();

        // 3. Calcolo per le 22 sub-teorie di Ny in condizioni DRENATE (TabPage2)
        self.qlim_max_sub = 0.0;
        self.qlim_min_sub = 1000000.0;
        qlim_somm = 0.0;

        for teoria in 0..=8usize {
            let teoria_cod = if teoria == 8 { GREEK } else { teoria as i32 };
            let mut inp = riempi_input(&gf_dren, soll, self.numcomb, teoria_cod, &project.m, &mut warnings);
            if inp.Be * inp.Le == 0.0 {
                self.calcolo_valido = false;
                return;
            }
            // Disegna le linee verticali del diagramma
            for subteoria in 0..=21usize {
                inp.ennegamma = subteoria as i32;
                let mut q = Qlim(&inp, &ctx).qult;
                if inp.teoria == ROCCIA {
                    q *= (gf_dren.rdq as f64) * (gf_dren.rdq as f64);
                }
                self.qlim[teoria][subteoria] = q;
                if q > self.qlim_max_sub { self.qlim_max_sub = q; }
                if q < self.qlim_min_sub { self.qlim_min_sub = q; }
                qlim_somm += q;
            }
        }
        if self.qlim_min_sub == 1000000.0 { self.qlim_min_sub = 0.0; }
        self.qlim_med_sub = qlim_somm / 198.0;

        sqm_somm = 0.0;
        for teoria in 0..=8usize {
            for subteoria in 0..=21usize {
                sqm_somm += (self.qlim[teoria][subteoria] - self.qlim_med_sub).powi(2);
            }
        }
        self.sqm_sub = (sqm_somm / 197.0).sqrt();
    }
}
fn draw_tab_page_1(ui: &mut egui::Ui, state: &ConfrontoDialog, unita: &[UnitaMisura; 5]) {
    let (resp, p) = ui.allocate_painter(Vec2::new(604.0, 214.0), Sense::hover());
    let r = resp.rect;
    let ox = r.left();
    let oy = r.top();
    // Disegna linee di massimo-minimo-media condizioni NON DRENATE
    let maroon = Color32::from_rgb(128, 0, 0);
    let font = FontId::proportional(10.5);
    let (fs, ds, digs) = get_unit(unita, 3);

    // Sfondo bianco arrotondato + assi
    p.rect_filled(Rect::from_min_size(Pos2::new(ox + 1.0, oy + 1.0), Vec2::new(599.0, 211.0)), 5.0, Color32::WHITE);
    p.rect_stroke(Rect::from_min_size(Pos2::new(ox + 1.0, oy + 1.0), Vec2::new(599.0, 211.0)), 5.0, Stroke::new(1.0_f32, Color32::BLACK));
    p.line_segment([Pos2::new(ox + 18.0, oy + 196.0), Pos2::new(ox + 583.0, oy + 196.0)], Stroke::new(1.0_f32, Color32::BLACK));
    p.line_segment([Pos2::new(ox + 18.0, oy + 196.0), Pos2::new(ox + 18.0, oy + 11.0)], Stroke::new(1.0_f32, Color32::BLACK));

    let sigle = ["TER", "MEY", "BHN70", "VES", "EC7", "RIC", "ROC", "CUS", "GRE"];
    for (i, &s) in sigle.iter().enumerate() {
        p.text(Pos2::new(ox + 40.0 + 60.0 * (i as f32), oy + 197.0), Align2::LEFT_TOP, s, font.clone(), maroon);
    }
    // Inserisce i dati massimo-minimo-media nelle caselle
    p.text(Pos2::new(ox + 8.0, oy + 2.0), Align2::LEFT_TOP, format!("qlim ({})", ds), font.clone(), maroon);

    if !state.calcolo_valido {
        return;
    }

    let max_val = state.qlim_maxd.max(state.qlim_maxnd).max(1e-6);
    let scala_dis = 162.0 / max_val;

    // Prima le condizioni drenate (barre azzurre)
    for teoria in 0..=8usize {
        let q = state.qlim[teoria][0];
        let alt = (scala_dis * q) as f32;
        let col = Color32::from_rgb(135, 206, (235usize.saturating_sub(teoria * 6)) as u8);
        let bar = Rect::from_min_size(Pos2::new(ox + 38.0 + 60.0 * (teoria as f32), oy + 196.0 - alt), Vec2::new(21.0, alt));
        p.rect_filled(bar, 0.0, col);
        p.rect_stroke(bar, 0.0, Stroke::new(1.0_f32, Color32::BLACK));
        p.text(
            Pos2::new(ox + 58.0 + 60.0 * (teoria as f32), oy + 194.0 - alt),
            Align2::RIGHT_BOTTOM,
            format!("{:.*}", digs, q * fs),
            FontId::proportional(9.5),
            maroon,
        );
    }

    // Poi le condizioni NON drenate (barre verde chiaro)
    for teoria in 0..=8usize {
        if teoria == 5 || teoria == 6 {
            continue;
        }
        let q = state.qlim[teoria][1];
        let alt = (scala_dis * q) as f32;
        let col = Color32::from_rgb(175, (238usize.saturating_sub(teoria * 6)) as u8, 175);
        let bar = Rect::from_min_size(Pos2::new(ox + 61.0 + 60.0 * (teoria as f32), oy + 196.0 - alt), Vec2::new(20.0, alt));
        p.rect_filled(bar, 0.0, col);
        p.rect_stroke(bar, 0.0, Stroke::new(1.0_f32, Color32::BLACK));
        p.text(
            Pos2::new(ox + 63.0 + 60.0 * (teoria as f32), oy + 194.0 - alt),
            Align2::LEFT_BOTTOM,
            format!("{:.*}", digs, q * fs),
            FontId::proportional(9.5),
            maroon,
        );
    }

    // Linee max, min, med (Drenate + Non drenate)
    let draw_hline = |val: f64, col: Color32, lbl: &str, dy_lbl: f32| {
        let y = oy + 196.0 - (scala_dis * val) as f32;
        let mut x = ox + 18.0;
        while x < ox + 596.0 {
            p.line_segment([Pos2::new(x, y), Pos2::new((x + 3.0).min(ox + 596.0), y)], Stroke::new(1.0_f32, col));
            x += 6.0;
        }
        p.text(Pos2::new(ox + 576.0, y + dy_lbl), Align2::LEFT_TOP, lbl, FontId::proportional(9.5), col);
    };

    draw_hline(state.qlim_maxd, Color32::RED, "max", -12.0);
    draw_hline(state.qlim_mind, Color32::RED, "min", 1.0);
    draw_hline(state.qlim_medd, Color32::BLUE, "med", -7.0);

    draw_hline(state.qlim_maxnd, maroon, "max", -12.0);
    draw_hline(state.qlim_minnd, maroon, "min", 1.0);
    draw_hline(state.qlim_mednd, Color32::from_rgb(0, 0, 128), "med", -7.0);
}

const COLORI_TEORIE: [Color32; 9] = [
    Color32::RED,                        // 0: Terzaghi
    Color32::from_rgb(0, 200, 0),        // 1: Meyerhof
    Color32::from_rgb(220, 0, 220),      // 2: Brinch Hansen
    Color32::BLUE,                       // 3: Vesic
    Color32::from_rgb(128, 0, 128),      // 4: EC7-2004
    Color32::from_rgb(0, 190, 210),      // 5: Richards
    Color32::from_rgb(0, 128, 0),        // 6: Roccia
    Color32::GRAY,                       // 7: Custom
    Color32::from_rgb(150, 150, 150),    // 8: Greek (EAK2000)
];

fn draw_tab_page_2(ui: &mut egui::Ui, state: &ConfrontoDialog, unita: &[UnitaMisura; 5]) {
    let (resp, p) = ui.allocate_painter(Vec2::new(604.0, 214.0), Sense::hover());
    let r = resp.rect;
    let ox = r.left();
    let oy = r.top();
    let maroon = Color32::from_rgb(128, 0, 0);
    let font = FontId::proportional(9.5);
    let (_, ds, _) = get_unit(unita, 3);

    p.rect_filled(Rect::from_min_size(Pos2::new(ox + 1.0, oy + 1.0), Vec2::new(599.0, 211.0)), 5.0, Color32::WHITE);
    p.rect_stroke(Rect::from_min_size(Pos2::new(ox + 1.0, oy + 1.0), Vec2::new(599.0, 211.0)), 5.0, Stroke::new(1.0_f32, Color32::BLACK));
    p.line_segment([Pos2::new(ox + 18.0, oy + 196.0), Pos2::new(ox + 583.0, oy + 196.0)], Stroke::new(1.0_f32, Color32::BLACK));
    p.line_segment([Pos2::new(ox + 18.0, oy + 196.0), Pos2::new(ox + 18.0, oy + 11.0)], Stroke::new(1.0_f32, Color32::BLACK));

    let sub_sigle = [
        "STD", "CHE", "MIC", "HJI", "LUO", "POU", "SPA", "FED", "KRI", "IN1", "IN2",
        "ZH1", "ZH2", "ZH3", "MAR", "KUN", "TER", "B61", "MEY", "B70", "VES", "EC7",
    ];
    for (i, &s) in sub_sigle.iter().enumerate() {
        p.text(Pos2::new(ox + 21.0 + 26.0 * (i as f32), oy + 197.0), Align2::LEFT_TOP, s, font.clone(), maroon);
    }
    p.text(Pos2::new(ox + 8.0, oy + 2.0), Align2::LEFT_TOP, format!("qlim ({})", ds), FontId::proportional(10.5), maroon);

    if !state.calcolo_valido {
        return;
    }

    let delta_q = (state.qlim_max_sub - state.qlim_min_sub).max(1e-6);
    let scala_dis = 155.0 / delta_q;

    // Griglia verticale grigia per le 22 sub-teorie
    for sub in 0..=21usize {
        let x = ox + 31.0 + 26.0 * (sub as f32);
        p.line_segment([Pos2::new(x, oy + 196.0), Pos2::new(x, oy + 16.0)], Stroke::new(1.0_f32, Color32::from_rgb(210, 210, 210)));
    }

    // 9 spezzate colorate
    for teoria in 0..=8usize {
        let col = COLORI_TEORIE[teoria];
        let pen = Stroke::new(1.8_f32, col);
        let mut pts = Vec::with_capacity(22);
        for sub in 0..=21usize {
            let x = ox + 31.0 + 26.0 * (sub as f32);
            let y = oy + 186.0 - (scala_dis * (state.qlim[teoria][sub] - state.qlim_min_sub)) as f32;
            pts.push(Pos2::new(x, y));
            p.circle_filled(Pos2::new(x, y), 2.2, col);
        }
        p.add(Shape::line(pts, pen));
    }

    // Linee max, min, med
    let draw_hline = |val: f64, col: Color32, lbl: &str, dy_lbl: f32| {
        let y = oy + 186.0 - (scala_dis * (val - state.qlim_min_sub)) as f32;
        let mut x = ox + 18.0;
        while x < ox + 543.0 {
            p.line_segment([Pos2::new(x, y), Pos2::new((x + 3.0).min(ox + 543.0), y)], Stroke::new(1.0_f32, col));
            x += 6.0;
        }
        p.text(Pos2::new(ox + 518.0, y + dy_lbl), Align2::LEFT_TOP, lbl, font.clone(), col);
    };

    draw_hline(state.qlim_max_sub, Color32::RED, "max", -12.0);
    draw_hline(state.qlim_min_sub, Color32::RED, "min", 1.0);
    draw_hline(state.qlim_med_sub, Color32::BLUE, "med", -7.0);
}
pub fn show_confronto_dialog(
    ctx: &egui::Context,
    open: &mut bool,
    state: &mut ConfrontoDialog,
    project: &CaliffoProject,
) {
    let mut chiudi = false;
    let border = Stroke::new(1.0_f32, Color32::from_rgb(128, 128, 128));
    let maroon = Color32::from_rgb(128, 0, 0);
    let box_gray = Color32::from_rgb(220, 220, 220);

    let (ff, fd, fdig) = get_unit(&project.unita, 1);
    let (mf, md, mdig) = get_unit(&project.unita, 2);
    let (fs, ds, digs) = get_unit(&project.unita, 3);

    let soll = get_soll_attiva(project);
    let n_comb = (soll.numsoll.max(1) as usize).min(NMAXCOMB);
    let tipo_comb = match project.gf.sisma {
        1 => "Sismica",
        2 => "Sism.glob",
        _ => "Statica",
    };

    egui::Window::new("Confronto tra teorie")
        .open(open)
        .resizable(false)
        .collapsible(false)
        .default_width(625.0)
        .show(ctx, |ui| {
            // Riga superiore: CombAttiva + label1 con valori sollecitazioni
            ui.horizontal(|ui| {
                let cur_txt = if project.gf.sisma == 2 {
                    "Combinazione 1 - Sism.glob".to_string()
                } else {
                    format!("Combinazione {} - {}", state.numcomb + 1, tipo_comb)
                };
                let mut changed = false;
                egui::ComboBox::from_id_salt("Confronto_CombAttiva")
                    .width(155.0)
                    .selected_text(cur_txt)
                    .show_ui(ui, |ui| {
                        for k in 0..n_comb {
                            let lbl = if project.gf.sisma == 2 {
                                "Combinazione 1 - Sism.glob".to_string()
                            } else {
                                format!("Combinazione {} - {}", k + 1, tipo_comb)
                            };
                            if ui.selectable_value(&mut state.numcomb, k, lbl).changed() {
                                changed = true;
                            }
                        }
                    });
                if changed {
                    state.ricalcola(project);
                }

                let idx = state.numcomb.min(NMAXCOMB - 1);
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

            // Schede Teorie: tabPage1 ("Teorie generali") e tabPage2 ("Sub teorie con Ny")
            ui.horizontal(|ui| {
                ui.selectable_value(&mut state.tab_index, 0, "Teorie generali");
                ui.selectable_value(&mut state.tab_index, 1, "Sub teorie con Ny");
            });

            if state.tab_index == 0 {
                draw_tab_page_1(ui, state, &project.unita);
            } else {
                draw_tab_page_2(ui, state, &project.unita);
            }

            ui.add_space(4.0);

            // Helper per caselle statistiche in stile TextBox grigio C#
            let stat_box = |ui: &mut egui::Ui, val: f64, col: Color32| {
                let txt = if state.calcolo_valido {
                    format!("{:.*}", digs, val * fs)
                } else {
                    "---".to_string()
                };
                egui::Frame::none().fill(box_gray).stroke(border).inner_margin(2.0).show(ui, |ui| {
                    ui.add_sized([62.0, 16.0], egui::Label::new(egui::RichText::new(txt).color(col)));
                });
            };

            // groupBox1: Valori statistici per condizioni drenate
            let (qmax_d, qmin_d, qmed_d, sqm_d) = if state.tab_index == 0 {
                // Comincia a considerare i dati di input per il calcolo del carico limite in condizioni DRENATE
                (state.qlim_maxd, state.qlim_mind, state.qlim_medd, state.sqm)
            } else {
                (state.qlim_max_sub, state.qlim_min_sub, state.qlim_med_sub, state.sqm_sub)
            };

            egui::Frame::none().fill(Color32::WHITE).stroke(border).inner_margin(6.0).show(ui, |ui| {
                ui.set_width(598.0);
                ui.label(egui::RichText::new("Valori statistici per condizioni drenate").strong());
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            ui.add_sized([92.0, 18.0], egui::Label::new(format!("qmax ({}):", ds)));
                            stat_box(ui, qmax_d, Color32::RED);
                        });
                        ui.horizontal(|ui| {
                            ui.add_sized([92.0, 18.0], egui::Label::new(format!("qmin ({}):", ds)));
                            stat_box(ui, qmin_d, Color32::RED);
                        });
                    });
                    ui.add_space(16.0);
                    ui.label(format!("qmedio ({}):", ds));
                    stat_box(ui, qmed_d, Color32::BLUE);
                    ui.add_space(24.0);
                    ui.label(format!("s.q.m. ({}):", ds));
                    stat_box(ui, sqm_d, Color32::BLACK);
                });
            });

            ui.add_space(4.0);

            // groupBox3 (tabPage1: NON drenate) oppure legenda (tabPage2: 9 colori)
            if state.tab_index == 0 {
                egui::Frame::none().fill(Color32::WHITE).stroke(border).inner_margin(6.0).show(ui, |ui| {
                    ui.set_width(598.0);
                    ui.label(egui::RichText::new("Valori statistici per condizioni NON drenate").strong());
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.horizontal(|ui| {
                                ui.add_sized([92.0, 18.0], egui::Label::new(format!("qmax ({}):", ds)));
                                stat_box(ui, state.qlim_maxnd, Color32::RED);
                            });
                            ui.horizontal(|ui| {
                                ui.add_sized([92.0, 18.0], egui::Label::new(format!("qmin ({}):", ds)));
                                stat_box(ui, state.qlim_minnd, Color32::RED);
                            });
                        });
                        ui.add_space(16.0);
                        ui.label(format!("qmedio ({}):", ds));
                        stat_box(ui, state.qlim_mednd, Color32::BLUE);
                        ui.add_space(24.0);
                        ui.label(format!("s.q.m. ({}):", ds));
                        stat_box(ui, state.sqmnd, Color32::BLACK);
                    });
                });
            } else {
                egui::Frame::none().fill(Color32::WHITE).stroke(border).inner_margin(6.0).show(ui, |ui| {
                    ui.set_width(598.0);
                    ui.label(egui::RichText::new("Legenda").strong());
                    let nomi = [
                        "Terzaghi", "Meyerhof", "Brinch Hansen",
                        "Vesic", "EC7-2004", "Richards",
                        "Roccia", "Custom", "Greek (EAK2000)",
                    ];
                    egui::Grid::new("confronto_legenda_grid").num_columns(3).min_col_width(190.0).show(ui, |ui| {
                        for idx in 0..9usize {
                            ui.horizontal(|ui| {
                                let (resp_l, pl) = ui.allocate_painter(Vec2::new(36.0, 12.0), Sense::hover());
                                let cy = resp_l.rect.center().y;
                                pl.line_segment(
                                    [Pos2::new(resp_l.rect.left(), cy), Pos2::new(resp_l.rect.right(), cy)],
                                    Stroke::new(2.0_f32, COLORI_TEORIE[idx]),
                                );
                                ui.label(egui::RichText::new(nomi[idx]).color(maroon));
                            });
                            if idx % 3 == 2 {
                                ui.end_row();
                            }
                        }
                    });
                });
            }

            ui.add_space(4.0);

            // groupBox2: Avvertenze! (testo esatto da ConfrontoDialog.resx)
            egui::Frame::none().stroke(border).inner_margin(6.0).show(ui, |ui| {
                ui.set_width(598.0);
                ui.label(egui::RichText::new("Avvertenze!").strong());
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(
                            "Non tutte le teorie trattate prevedono i casi di carichi eccentrici o inclinati, oppure estradosso delle terre e/o base della fondazione inclinate rispetto all'orizzontale. I valori di media ed s.q.m. potrebbero dunque non avere senso fisico."
                        )
                        .color(maroon),
                    )
                    .wrap(),
                );
            });

            ui.add_space(6.0);

            // Riga inferiore: label13, label14 + button1 (&crate::ui::language::tr("Chiudi"))
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.set_width(245.0);
                    if state.tab_index == 0 {
                        ui.label("Prima serie:       condizioni drenate");
                        ui.label("Seconda serie: condizioni NON drenate");
                    } else {
                        ui.label("qult sempre in condizioni drenate");
                        ui.label("");
                    }
                });
                if ui.add_sized([75.0, 23.0], egui::Button::new(&crate::ui::language::tr("Chiudi"))).clicked() {
                    chiudi = true;
                }
            });
        });

    if chiudi {
        *open = false;
    }
}
