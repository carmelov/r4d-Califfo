// src/ui/manuale_g.rs
// Traduzione fedele di ManualeG.cs / ManualeG.Designer.cs

use eframe::egui::{self, Color32, FontId, Stroke, Vec2};
use crate::models::{CaliffoProject, UnitaMisura};

fn get_unit_3(unita: &[UnitaMisura; 5]) -> (f64, String, usize) {
    let u = &unita[3];
    if u.descr.is_empty() || u.fattU <= 0.0 {
        (100.0, "kPa".to_string(), 2)
    } else {
        (u.fattU as f64, u.descr.clone(), u.digit.max(0) as usize)
    }
}

#[derive(Debug, Clone, Default)]
pub struct ManualeGDialog {
    pub manual_g: bool,
    pub auto_fi: f64,
    pub auto_eed: f64,
    pub auto_ocr: f64,
    pub auto_a: f64,
    pub auto_k0: f64,
    pub auto_v: f64,
    pub auto_es: f64,
    pub auto_g: f64,
    pub txt_fi: String,
    pub txt_eed: String,
    pub txt_ocr: String,
    pub txt_a: String,
    pub txt_k0: String,
    pub txt_v: String,
    pub txt_es: String,
    pub txt_g: String,
    pub base_fi: f64,
    pub base_eed: f64,
}

impl ManualeGDialog {
    pub fn from_project(project: &CaliffoProject, eq_fi_deg: f64, eq_eed_base: f64) -> Self {
        let (fatt, _, dig) = get_unit_3(&project.unita);
        let fi = if eq_fi_deg > 0.0 { eq_fi_deg } else { project.gf.str.fi[0].max(0.0) as f64 };
        let eed_b = if eq_eed_base > 0.0 { eq_eed_base } else { project.gf.str.Eed[0].max(0.0) as f64 };
        let eed_u = eed_b * fatt;

        let fi_rad = std::f64::consts::PI * fi / 180.0;
        let a = fi_rad.sin();
        let k0 = (1.0 - fi_rad.sin()) * 1.0_f64.powf(a);
        let v = k0 / (1.0 + k0);
        let v_safe = if (v - 1.0).abs() < 1e-9 { 0.99 } else { v };
        let es_u = eed_u * (1.0 - v_safe - 2.0 * v_safe * v_safe) / (1.0 - v_safe);
        let g_u = 0.5 * es_u / (1.0 + v_safe);

        let mut dlg = Self {
            manual_g: project.gf.manG.manual,
            auto_fi: fi,
            auto_eed: eed_u,
            auto_ocr: 1.0,
            auto_a: a,
            auto_k0: k0,
            auto_v: v,
            auto_es: es_u,
            auto_g: g_u,
            txt_fi: format!("{:.1}", fi),
            txt_eed: format!("{:.*}", dig, eed_u),
            txt_ocr: "1.00".to_string(),
            txt_a: format!("{:.3}", a),
            txt_k0: format!("{:.3}", k0),
            txt_v: format!("{:.3}", v),
            txt_es: format!("{:.*}", dig, es_u),
            txt_g: format!("{:.*}", dig, g_u),
            base_fi: fi,
            base_eed: eed_b,
        };

        if project.gf.manG.manual {
            dlg.txt_fi = format!("{:.1}", project.gf.manG.fi);
            dlg.txt_eed = format!("{:.*}", dig, (project.gf.manG.Eed as f64) * fatt);
            dlg.txt_ocr = format!("{:.2}", project.gf.manG.OCR);
            dlg.txt_a = format!("{:.3}", project.gf.manG.alfa);
            dlg.txt_k0 = format!("{:.3}", project.gf.manG.k0);
            dlg.txt_v = format!("{:.3}", project.gf.manG.ni);
            dlg.txt_es = format!("{:.*}", dig, (project.gf.manG.Es as f64) * fatt);
            dlg.txt_g = format!("{:.*}", dig, (project.gf.manG.G as f64) * fatt);
        }
        dlg
    }

    fn parse_f(s: &str) -> f64 {
        s.trim().replace(',', ".").parse::<f64>().unwrap_or(0.0)
    }

    pub fn on_fi_ocr_a_eed_changed(&mut self, dig: usize) {
        let fi = std::f64::consts::PI * Self::parse_f(&self.txt_fi) / 180.0;
        let eed_u = Self::parse_f(&self.txt_eed);
        let ocr = Self::parse_f(&self.txt_ocr);
        let mut a = Self::parse_f(&self.txt_a);
        if a == 0.0 { a = 0.000001; }
        let k0 = 1.0 - fi.sin() * ocr.powf(a);
        self.txt_k0 = format!("{:.3}", k0);
        let mut v = k0 / (1.0 + k0);
        self.txt_v = format!("{:.3}", v);
        if (v - 1.0).abs() < 1e-6 { v = 0.99; }
        let es_u = eed_u * (1.0 - v - 2.0 * v * v) / (1.0 - v);
        self.txt_es = format!("{:.*}", dig, es_u);
        self.txt_g = format!("{:.*}", dig, 0.5 * es_u / (1.0 + v));
    }

    pub fn on_k0_changed(&mut self, dig: usize) {
        let eed_u = Self::parse_f(&self.txt_eed);
        let k0 = Self::parse_f(&self.txt_k0);
        let mut v = k0 / (1.0 + k0);
        self.txt_v = format!("{:.3}", v);
        if (v - 1.0).abs() < 1e-6 { v = 0.99; }
        let es_u = eed_u * (1.0 - v - 2.0 * v * v) / (1.0 - v);
        self.txt_es = format!("{:.*}", dig, es_u);
        self.txt_g = format!("{:.*}", dig, 0.5 * es_u / (1.0 + v));
    }

    pub fn on_v_changed(&mut self, dig: usize) {
        let eed_u = Self::parse_f(&self.txt_eed);
        let mut v = Self::parse_f(&self.txt_v).abs();
        if (v - 1.0).abs() < 1e-6 { v = 0.99; }
        let es_u = eed_u * (1.0 - v - 2.0 * v * v) / (1.0 - v);
        self.txt_es = format!("{:.*}", dig, es_u);
        self.txt_g = format!("{:.*}", dig, 0.5 * es_u / (1.0 + v));
    }

    pub fn on_es_changed(&mut self, dig: usize) {
        let v = Self::parse_f(&self.txt_v).abs();
        let es_u = Self::parse_f(&self.txt_es);
        self.txt_g = format!("{:.*}", dig, 0.5 * es_u / (1.0 + v));
    }

    pub fn ripristina_da_principale(&mut self, fatt: f64, dig: usize) {
        let fi = self.base_fi;
        let eed_u = self.base_eed * fatt;
        self.txt_fi = format!("{:.1}", fi);
        self.txt_eed = format!("{:.*}", dig, eed_u);
        self.txt_ocr = "1.00".to_string();
        let fi_rad = std::f64::consts::PI * fi / 180.0;
        let a = fi_rad.sin();
        self.txt_a = format!("{:.3}", a);
        let k0 = (1.0 - fi_rad.sin()) * 1.0_f64.powf(a);
        self.txt_k0 = format!("{:.3}", k0);
        let v = k0 / (1.0 + k0);
        self.txt_v = format!("{:.3}", v);
        let es_u = eed_u * (1.0 - v - 2.0 * v * v) / (1.0 - v);
        self.txt_es = format!("{:.*}", dig, es_u);
        self.txt_g = format!("{:.*}", dig, 0.5 * es_u / (1.0 + v));
    }

    pub fn apply_to_project(&self, project: &mut CaliffoProject) {
        let (fatt, _, _) = get_unit_3(&project.unita);
        project.gf.manG.manual = self.manual_g;
        if self.manual_g {
            project.gf.manG.fi = Self::parse_f(&self.txt_fi) as f32;
            project.gf.manG.Eed = (Self::parse_f(&self.txt_eed) / fatt) as f32;
            project.gf.manG.OCR = Self::parse_f(&self.txt_ocr) as f32;
            project.gf.manG.alfa = Self::parse_f(&self.txt_a) as f32;
            project.gf.manG.k0 = Self::parse_f(&self.txt_k0) as f32;
            project.gf.manG.ni = Self::parse_f(&self.txt_v) as f32;
            project.gf.manG.Es = (Self::parse_f(&self.txt_es) / fatt) as f32;
            project.gf.manG.G = (Self::parse_f(&self.txt_g) / fatt) as f32;
        }
    }
}

pub fn show_manuale_g_dialog(
    ctx: &egui::Context,
    open: &mut bool,
    state: &mut ManualeGDialog,
    unita: &[UnitaMisura; 5],
) -> bool {
    let mut closed_ok = false;
    let (fatt, descr_t, dig) = get_unit_3(unita);
    let border = Stroke::new(1.0_f32, Color32::from_rgb(128, 128, 128));
    let hdr_bg = Color32::from_rgb(225, 222, 210);
    let maroon = Color32::from_rgb(128, 0, 0);
    let font_sm = FontId::proportional(11.0);
    let font_bold = FontId::new(11.5, egui::FontFamily::Monospace);

    egui::Window::new("Determinazione manuale modulo di taglio G")
        .open(open)
        .resizable(false)
        .collapsible(false)
        .fixed_size([392.0, 296.0])
        .show(ctx, |ui| {
            let vis = ui.visuals_mut();
            vis.widgets.inactive.weak_bg_fill = Color32::from_rgb(242, 242, 242);
            vis.widgets.inactive.bg_stroke = border;

            egui::Frame::none().stroke(border).inner_margin(6.0).show(ui, |ui| {
                ui.vertical(|ui| {
                    ui.set_width(384.0);
                    ui.label(egui::RichText::new("Valori determinati da Califfo").strong().small());
                    ui.add_space(2.0);

                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 2.0;
                        egui::Frame::none().fill(hdr_bg).stroke(border).inner_margin(Vec2::new(4.0, 2.0)).show(ui, |ui| {
                            ui.add_sized([132.0, 14.0], egui::Label::new(egui::RichText::new("Formule/Dati").small()));
                        });
                        egui::Frame::none().fill(hdr_bg).stroke(border).inner_margin(Vec2::new(4.0, 2.0)).show(ui, |ui| {
                            ui.add_sized([68.0, 14.0], egui::Label::new(egui::RichText::new("Valori").small()));
                        });
                        egui::Frame::none().fill(Color32::from_rgb(240, 240, 240)).stroke(border).inner_margin(Vec2::new(4.0, 2.0)).show(ui, |ui| {
                            ui.add_sized([90.0, 14.0], egui::Label::new(egui::RichText::new("Valori modificabili").small()));
                        });
                    });

                    let auto_vals = [
                        ("Angolo d'attrito interno fi", format!("{:.1}", state.auto_fi), "deg", false),
                        ("Modulo edometrico Eed", format!("{:.*}", dig, state.auto_eed), descr_t.as_str(), false),
                        ("Valore OCR", format!("{:.2}", state.auto_ocr), "", true),
                        ("Esponente a=sin(fi)", format!("{:.3}", state.auto_a), "", false),
                        ("k0=(1-sin(fi))·(OCR)^a", format!("{:.3}", state.auto_k0), "", false),
                        ("v=k0/(1+k0)", format!("{:.3}", state.auto_v), "", false),
                        ("Es=Eed·(1-v-2·v²)/(1-v)", format!("{:.*}", dig, state.auto_es), descr_t.as_str(), false),
                        ("G=0.5·Es/(1+v)", format!("{:.*}", dig, state.auto_g), descr_t.as_str(), true),
                    ];

                    for (idx, (lbl, aval, um, bold)) in auto_vals.iter().enumerate() {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 2.0;
                            egui::Frame::none().fill(hdr_bg).stroke(border).inner_margin(Vec2::new(4.0, 1.0)).show(ui, |ui| {
                                ui.add_sized([132.0, 15.0], egui::Label::new(egui::RichText::new(*lbl).small()));
                            });
                            egui::Frame::none().fill(Color32::WHITE).stroke(border).inner_margin(Vec2::new(4.0, 1.0)).show(ui, |ui| {
                                ui.add_sized([68.0, 15.0], egui::Label::new(egui::RichText::new(aval).small()));
                            });
                            let txt_ref = match idx {
                                0 => &mut state.txt_fi, 1 => &mut state.txt_eed, 2 => &mut state.txt_ocr, 3 => &mut state.txt_a,
                                4 => &mut state.txt_k0, 5 => &mut state.txt_v, 6 => &mut state.txt_es, _ => &mut state.txt_g,
                            };
                            let fnt = if *bold { font_bold.clone() } else { font_sm.clone() };
                            let mut te = egui::TextEdit::singleline(txt_ref).horizontal_align(egui::Align::RIGHT).font(fnt);
                            if ui.add_sized([98.0, 19.0], te).changed() {
                                match idx {
                                    0 | 1 | 2 | 3 => state.on_fi_ocr_a_eed_changed(dig),
                                    4 => state.on_k0_changed(dig),
                                    5 => state.on_v_changed(dig),
                                    6 => state.on_es_changed(dig),
                                    _ => {}
                                }
                            }
                            if !um.is_empty() {
                                ui.label(egui::RichText::new(format!("({})", um)).small());
                            }
                        });
                    }
                });
            });

            ui.add_space(3.0);
            ui.checkbox(&mut state.manual_g, egui::RichText::new("Utilizza il valore di G modificato per le verifiche a punzonamento (Vesic - Ir)").small());
            ui.label(egui::RichText::new("(attivando il segno di spunta i valori modificati verranno memorizzati. Altrimenti, al prossimo richiamo, essi verranno inizializzati ai valori ricavati dall'input principale)").color(maroon).small());
            ui.add_space(4.0);

            ui.horizontal(|ui| {
                if ui.add_sized([185.0, 23.0], egui::Button::new("Ripristina valori dall'input principale")).clicked() {
                    state.ripristina_da_principale(fatt, dig);
                }
                ui.add_space(92.0);
                if ui.add_sized([75.0, 23.0], egui::Button::new(&crate::ui::language::tr("Chiudi"))).clicked() {
                    closed_ok = true;
                }
            });
        });

    closed_ok
}
