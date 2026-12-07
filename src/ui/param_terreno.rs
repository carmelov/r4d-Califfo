// Syncfusion.Windows.Forms.Grid.GridPrintDocument
// src/ui/param_terreno.rs
// Traduzione fedele di ParamTerreno.cs / ParamTerreno.Designer.cs

use eframe::egui::{self, Color32, FontId, Stroke, Vec2};
use crate::models::{CaliffoProject, UnitaMisura};

fn get_unit_4(unita: &[UnitaMisura; 5]) -> (f64, String, usize) {
    let u = &unita[4];
    if u.descr.is_empty() || u.fattU <= 0.0 {
        (10000.0, "daN/m³".to_string(), 0)
    } else {
        (u.fattU as f64, u.descr.clone(), u.digit.max(0) as usize)
    }
}

pub const GRAND_CONOSC_ITEMS: [&str; 14] = [
    "ys, yd (peso specifico grani, peso secco volume)",
    "ys, ysat (peso specifico grani, peso volume saturo)",
    "ys, wsat (peso specifico grani, contenuto d'acqua in condizioni di saturazione)",
    "ys, n (peso specifico grani, porosità)",
    "ys, e (peso specifico grani, indice vuoti)",
    "yd, ysat (peso secco volume, peso volume saturo)",
    "yd, wsat (peso secco volume, contenuto d'acqua in condizioni di saturazione)",
    "yd, n (peso secco volume, porosità)",
    "yd, e (peso secco volume, indice vuoti)",
    // Prosegue quindi calcolando tutte le altre grandezze
    // Comincia inserendo prima le formule
    "ysat, wsat (peso volume saturo, contenuto d'acqua in condizioni di saturazione)",
    "ysat, n (peso volume saturo, porosità)",
    "ysat, e (peso volume saturo, indice vuoti)",
    "wsat, n (contenuto d'acqua in condizioni di saturazione, porosità)",
    "wsat, e (contenuto d'acqua in condizioni di saturazione, indice vuoti)",
];

#[derive(Debug, Clone)]
pub struct ParamTerrenoDialog {
    pub show_stampa_fisici: bool,
    pub stampa_fisici: crate::ui::stampa_fisici::StampaFisiciDialog,
    pub grand_conosc: usize,
    pub modif_input3: usize,
    pub trasf_strato: usize, // 0=Nessuno strato, 1..=5=Strato 1..5
    pub input1_txt: String,
    pub input2_txt: String,
    pub input3_txt: String,
            lab_inp1: String,
    pub lab_inp2: String,
    pub lab_inp31: String,
    pub lab_inp32: String,
    // 10 righe tabella: [ys, yd, ysat, wsat, n, e, y', S, w, ynat]
    pub formule: [String; 10],
    pub valori: [f64; 10], // unità utente per i pesi, adim per gli altri
    pub status_msg: String,
}

impl Default for ParamTerrenoDialog {
    fn default() -> Self {
        let mut dlg = Self {
            grand_conosc: 0,
            modif_input3: 0,
            trasf_strato: 0,
            input1_txt: "21.0".to_string(),
            input2_txt: "19.0".to_string(),
            input3_txt: "0.000".to_string(),
            show_stampa_fisici: false,
            stampa_fisici: crate::ui::stampa_fisici::StampaFisiciDialog::default(),
            lab_inp1: "ys: peso grani (daN/m³):".to_string(),
            lab_inp2: "yd: peso secco (daN/m³):".to_string(),
            lab_inp31: "Grado di saturazione".to_string(),
            lab_inp32: "effettivo:".to_string(),
            formule: Default::default(),
            valori: [21.0, 19.0, 20.0, 0.05, 0.1, 0.11, 10.0, 1.0, 0.05, 20.0],
            status_msg: String::new(),
        };
        dlg.on_grand_conosc_changed(10000.0, 0);
        dlg.on_modif_input3_changed("daN/m³", 10000.0, 0);
        dlg
    }
}

impl ParamTerrenoDialog {
    pub fn from_project(project: &CaliffoProject) -> Self {
        let (fatt, descr, dig) = get_unit_4(&project.unita);
        let ys_u = 0.0021_f64 * fatt;
        let yd_u = 0.0019_f64 * fatt;
        let mut dlg = Self {
            grand_conosc: 0,
            modif_input3: 0,
            trasf_strato: 0,
            input1_txt: format!("{:.*}", dig, ys_u),
            input2_txt: format!("{:.*}", dig, yd_u),
            input3_txt: "0.000".to_string(),
            show_stampa_fisici: false,
            stampa_fisici: crate::ui::stampa_fisici::StampaFisiciDialog::default(),
            lab_inp1: format!("ys: peso grani ({}):", descr),
            lab_inp2: format!("yd: peso secco ({}):", descr),
            lab_inp31: "Grado di saturazione".to_string(),
            lab_inp32: "effettivo:".to_string(),
            formule: Default::default(),
            valori: [ys_u, yd_u, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0],
            status_msg: String::new(),
        };
        dlg.on_grand_conosc_changed(fatt, dig);
        dlg.on_modif_input3_changed(&descr, fatt, dig);
        dlg
    }

    fn parse_f(s: &str) -> f64 {
        s.trim().replace(',', ".").parse::<f64>().unwrap_or(0.0)
    }

    pub fn format_val(&self, row: usize, dig: usize) -> String {
        match row {
            0 | 1 | 2 | 6 | 9 => format!("{:.*}", dig, self.valori[row]),
            _ => format!("{:.3}", self.valori[row]),
        }
    }

    pub fn on_grand_conosc_changed(&mut self, fatt: f64, dig: usize) {
        let u_str = match self.lab_inp1.split('(').nth(1) {
            Some(rest) => rest.trim_end_matches("):").to_string(),
            None => "daN/m³".to_string(),
        };
        let (l1, l2, f_arr, idx1, dig1, idx2, dig2) = match self.grand_conosc {
            0 => (format!("ys: peso grani ({}):", u_str), format!("yd: peso secco ({}):", u_str),
                  ["ys", "yd", "(1-yw/ys)·yd+yw", "(1/yd-1/ys)·yw", "1-yd/ys", "ys/yd-1", "ysat-yw", "S"], 0, dig, 1, dig),
            1 => (format!("ys: peso grani ({}):", u_str), format!("ysat: peso saturo ({}):", u_str),
                  ["ys", "ys·(ysat-yw)/(ys-yw)", "ysat", "yw/ys·(ys-ysat)/(ysat-yw)", "(ys-ysat)/(ys-yw)", "(ys-ysat)/(ysat-yw)", "ysat-yw", "S"], 0, dig, 2, dig),
            2 => (format!("ys: peso grani ({}):", u_str), "wsat: cont. acqua satur.:".to_string(),
                  ["ys", "ys·yw/(yw+wsat·ys)", "(1+wsat)/(yw+wsat·ys)·ys·yw", "wsat", "wsat·ys/(yw+wsat·ys)", "wsat·ys/yw", "ysat-yw", "S"], 0, dig, 3, 3),
            3 => (format!("ys: peso grani ({}):", u_str), "n: porosità".to_string(),
                  ["ys", "ys·(1-n)", "ys·(1-n)+n·yw", "n·yw/ys/(1-n)", "n", "n/(1-n)", "ysat-yw", "S"], 0, dig, 4, 3),
            4 => (format!("ys: peso grani ({}):", u_str), "e: indice dei vuoti".to_string(),
                  ["ys", "ys/(1+e)", "(ys+e·yw)/(1+e)", "e·yw/ys", "e/(1+e)", "e", "ysat-yw", "S"], 0, dig, 5, 3),
            5 => (format!("yd: peso secco ({}):", u_str), format!("ysat: peso saturo ({}):", u_str),
                  ["yd·yw/(yw+yd-ysat)", "yd", "ysat", "ysat/yd-1", "(ysat-yd)/yw", "(ysat-yd)/(yw+yd-ysat)", "ysat-yw", "S"], 1, dig, 2, dig),
            6 => (format!("yd: peso secco ({}):", u_str), "wsat: cont. acqua satur.:".to_string(),
                  ["yd·yw/(yw-wsat·yd)", "yd", "(1+wsat)·yd", "wsat", "wsat·yd/yw", "(wsat·yd)/(yw-wsat·yd)", "ysat-yw", "S"], 1, dig, 3, 3),
            7 => (format!("yd: peso secco ({}):", u_str), "n: porosità".to_string(),
                  ["yd/(1-n)", "yd", "yd+n·yw", "n·yw/yd", "n", "n/(1-n)", "ysat-yw", "S"], 1, dig, 4, 3),
            8 => (format!("yd: peso secco ({}):", u_str), "e: indice dei vuoti".to_string(),
                  ["(1+e)·yd", "yd", "e·yw/(1+e)+yd", "e/(1+e)·yw/yd", "e/(1+e)", "e", "ysat-yw", "S"], 1, dig, 5, 3),
            9 => (format!("ysat: peso saturo ({}):", u_str), "wsat: cont. acqua satur.:".to_string(),
                  ["ysat·yw/(yw-wsat·(ysat-yw))", "ysat/(1+wsat)", "ysat", "wsat", "wsat·ysat/((1+wsat)·yw)", "wsat·ysat/(yw-wsat·(ysat-yw))", "ysat-yw", "S"], 2, dig, 3, 3),
            10 => (format!("ysat: peso saturo ({}):", u_str), "n: porosità".to_string(),
                  ["(ysat-n·yw)/(1-n)", "ysat-n·yw", "ysat", "n·yw/(ysat-n·yw)", "n", "n/(1-n)", "ysat-yw", "S"], 2, dig, 4, 3),
            11 => (format!("ysat: peso saturo ({}):", u_str), "e: indice dei vuoti".to_string(),
                  ["(1+e)·ysat-e·yw", "ysat-e/(1+e)·yw", "ysat", "e·yw/(ysat+e·(ysat-yw))", "e/(1+e)", "e", "ysat-yw", "S"], 2, dig, 5, 3),
            12 => ("wsat: cont. acqua satur.:".to_string(), "n: porosità".to_string(),
                  ["n·yw/((1-n)·wsat)", "n·yw/wsat", "n·(1+wsat)·yw/wsat", "wsat", "n", "n/(1-n)", "ysat-yw", "S"], 3, 3, 4, 3),
            _ => ("wsat: cont. acqua satur.:".to_string(), "e: indice dei vuoti".to_string(),
                  ["e·yw/wsat", "e·yw/((1+e)·wsat)", "e·yw/wsat·(1+wsat)/(1+e)", "wsat", "e/(1+e)", "e", "ysat-yw", "S"], 3, 3, 5, 3),
        };
        self.lab_inp1 = l1;
        self.lab_inp2 = l2;
        for k in 0..8 { self.formule[k] = f_arr[k].to_string(); }
        self.input1_txt = format!("{:.*}", dig1, self.valori[idx1]);
        self.input2_txt = format!("{:.*}", dig2, self.valori[idx2]);
        self.ricalcola_12(fatt);
    }

    pub fn ricalcola_12(&mut self, fatt: f64) {
        let yw = 0.001_f64;
        let v1 = Self::parse_f(&self.input1_txt);
        let v2 = Self::parse_f(&self.input2_txt);
        let (ys, yd, ysat, wsat, n, ev) = match self.grand_conosc {
            0 => {
                let (ys, yd) = (v1 / fatt, v2 / fatt);
                if ys * yd == 0.0 { return; }
                (ys, yd, (1.0 - yw / ys) * yd + yw, (1.0 / yd - 1.0 / ys) * yw, 1.0 - yd / ys, ys / yd - 1.0)
            }
            1 => {
                let (ys, ysat) = (v1 / fatt, v2 / fatt);
                if ys == 0.0 || ysat == yw || ys == yw { return; }
                (ys, ys * (ysat - yw) / (ys - yw), ysat, yw / ys * (ys - ysat) / (ysat - yw), (ys - ysat) / (ys - yw), (ys - ysat) / (ysat - yw))
            }
            2 => {
                let (ys, wsat) = (v1 / fatt, v2);
                if yw + wsat * ys == 0.0 { return; }
                (ys, (ys * yw) / (yw + wsat * ys), (1.0 + wsat) * ys * yw / (yw + wsat * ys), wsat, wsat * ys / (yw + wsat * ys), wsat * ys / yw)
            }
            3 => {
                let (ys, n) = (v1 / fatt, v2);
                if ys * (1.0 - n) == 0.0 || n == 1.0 { return; }
                (ys, ys * (1.0 - n), ys * (1.0 - n) + n * yw, n * yw / (ys * (1.0 - n)), n, n / (1.0 - n))
            }
            4 => {
                let (ys, ev) = (v1 / fatt, v2);
                if ev == -1.0 || ys == 0.0 { return; }
                (ys, ys / (1.0 + ev), (ys + ev * yw) / (1.0 + ev), ev * yw / ys, ev / (1.0 + ev), ev)
            }
            5 => {
                let (yd, ysat) = (v1 / fatt, v2 / fatt);
                if yw + yd - ysat == 0.0 || yd == 0.0 { return; }
                (yd * yw / (yw + yd - ysat), yd, ysat, ysat / yd - 1.0, (ysat - yd) / yw, (ysat - yd) / (yw + yd - ysat))
            }
            6 => {
                let (yd, wsat) = (v1 / fatt, v2);
                if yw - wsat * yd == 0.0 { return; }
                (yd * yw / (yw - wsat * yd), yd, (1.0 + wsat) * yd, wsat, wsat * yd / yw, wsat * yd / (yw - wsat * yd))
            }
            7 => {
                let (yd, n) = (v1 / fatt, v2);
                if yd == 0.0 || n == 1.0 { return; }
                (yd / (1.0 - n), yd, yd + n * yw, n * yw / yd, n, n / (1.0 - n))
            }
            8 => {
                let (yd, ev) = (v1 / fatt, v2);
                if ev == -1.0 { return; }
                ((1.0 + ev) * yd, yd, ev * yw / (1.0 + ev) + yd, ev / (1.0 + ev) * yw / yd, ev / (1.0 + ev), ev)
            }
            9 => {
                let (ysat, wsat) = (v1 / fatt, v2);
                if yw - wsat * (ysat - yw) == 0.0 || wsat == -1.0 { return; }
                (ysat * yw / (yw - wsat * (ysat - yw)), ysat / (1.0 + wsat), ysat, wsat, wsat * ysat / (1.0 + wsat) / yw, wsat * ysat / (yw - wsat * (ysat - yw)))
            }
            10 => {
                let (ysat, n) = (v1 / fatt, v2);
                if ysat - n * yw == 0.0 || n == 1.0 { return; }
                ((ysat - n * yw) / (1.0 - n), ysat - n * yw, ysat, n * yw / (ysat - n * yw), n, n / (1.0 - n))
            }
            11 => {
                let (ysat, ev) = (v1 / fatt, v2);
                if ysat + ev * (ysat - yw) == 0.0 || ev == -1.0 { return; }
                ((1.0 + ev) * ysat - ev * yw, ysat - ev * yw / (1.0 + ev), ysat, ev * yw / (ysat + ev * (ysat - yw)), ev / (1.0 + ev), ev)
            }
            12 => {
                let (wsat, n) = (v1, v2);
                if wsat == 0.0 || n == 1.0 { return; }
                (n * yw / (1.0 - n) / wsat, n * yw / wsat, n * (1.0 + wsat) * yw / wsat, wsat, n, n / (1.0 - n))
            }
            _ => {
                let (wsat, ev) = (v1, v2);
                if wsat == 0.0 || ev == -1.0 { return; }
                (ev * yw / wsat, ev / (1.0 + ev) * yw / wsat, ev * yw / wsat * (1.0 + wsat) / (1.0 + ev), wsat, ev / (1.0 + ev), ev)
            }
        };
        self.valori[0] = ys * fatt;
        self.valori[1] = yd * fatt;
        self.valori[2] = ysat * fatt;
        self.valori[3] = wsat;
        self.valori[4] = n;
        self.valori[5] = ev;
        self.valori[6] = (ysat - yw) * fatt;
        self.valori[7] = 1.0;
        self.ricalcola_3(fatt);
    }

    pub fn on_modif_input3_changed(&mut self, descr: &str, fatt: f64, dig: usize) {
        match self.modif_input3 {
            0 => {
                self.lab_inp31 = "Grado di saturazione".to_string();
                self.lab_inp32 = "effettivo:".to_string();
                self.formule[7] = "S".to_string();
                self.formule[8] = "S·e/ys".to_string();
                self.formule[9] = "yd·(1+w)".to_string();
                self.input3_txt = format!("{:.3}", self.valori[7]);
            }
            1 => {
                self.lab_inp31 = "Contenuto d'acqua".to_string();
                self.lab_inp32 = "effettivo:".to_string();
                self.formule[7] = "w·ys/e".to_string();
                self.formule[8] = "w".to_string();
                self.formule[9] = "yd·(1+w)".to_string();
                self.input3_txt = format!("{:.3}", self.valori[8]);
            }
            _ => {
                self.lab_inp31 = "ynat: peso naturale".to_string();
                self.lab_inp32 = format!("terreno ({}):", descr);
                self.formule[7] = "w·ys/e".to_string();
                self.formule[8] = "ynat/yd-1".to_string();
                self.formule[9] = "ynat".to_string();
                self.input3_txt = format!("{:.*}", dig, self.valori[9]);
            }
        }
        self.ricalcola_3(fatt);
    }

    pub fn ricalcola_3(&mut self, fatt: f64) {
        let ev = self.valori[5];
        let ys = self.valori[0] / fatt;
        let yd = self.valori[1] / fatt;
        if ys == 0.0 || yd == 0.0 || ev == 0.0 { return; }
        let v3 = Self::parse_f(&self.input3_txt);
        match self.modif_input3 {
            0 => {
                let w = v3 * ev / ys / 1000.0;
                self.valori[7] = v3;
                self.valori[8] = w;
                self.valori[9] = yd * (1.0 + w) * fatt;
            }
            1 => {
                let satur = 1000.0 * v3 * ys / ev;
                self.valori[7] = satur;
                self.valori[8] = v3;
                self.valori[9] = yd * (1.0 + v3) * fatt;
            }
            _ => {
                let ynat = v3 / fatt;
                let w = ynat / yd - 1.0;
                self.valori[7] = 1000.0 * w * ys / ev;
                self.valori[8] = w;
                self.valori[9] = v3;
            }
        }
    }

    pub fn apply_to_project(&self, project: &mut CaliffoProject) {
        if self.trasf_strato >= 1 && self.trasf_strato <= 5 {
            let (fatt, _, _) = get_unit_4(&project.unita);
            let idx = self.trasf_strato - 1;
            project.gf.str.gamman[idx] = (self.valori[9] / fatt) as f32;
            project.gf.str.gammas[idx] = (self.valori[2] / fatt) as f32;
            if project.gf.str.nstrati < (self.trasf_strato as i32) {
                project.gf.str.nstrati = self.trasf_strato as i32;
            }
        }
    }
}

pub enum ParamTerrenoResult { None, Ok, Cancel }

pub fn show_param_terreno_dialog(
    ctx: &egui::Context,
    open: &mut bool,
    state: &mut ParamTerrenoDialog,
    unita: &[UnitaMisura; 5],
) -> ParamTerrenoResult {
    let mut result = ParamTerrenoResult::None;
    let (fatt, descr_v, dig) = get_unit_4(unita);
    let border = Stroke::new(1.0_f32, Color32::from_rgb(128, 128, 128));
    let hdr_bg = Color32::from_rgb(225, 222, 210);
    let lemon = Color32::from_rgb(255, 250, 205);
    let maroon = Color32::from_rgb(128, 0, 0);
    let font_sm = FontId::proportional(11.0);
    let font_mono = FontId::new(11.5, egui::FontFamily::Monospace);

    egui::Window::new("Parametri fisici terreno")
        .open(open)
        .resizable(false)
        .collapsible(false)
        .fixed_size([562.0, 358.0])
        .show(ctx, |ui| {
            let vis = ui.visuals_mut();
            vis.widgets.inactive.weak_bg_fill = Color32::from_rgb(242, 242, 242);
            vis.widgets.inactive.bg_stroke = border;

            ui.label(egui::RichText::new("Grandezze fisiche conosciute (da cui ricavare le altre):").small());
            egui::ComboBox::from_id_salt("param_terr_grand")
                .width(552.0)
                .selected_text(GRAND_CONOSC_ITEMS[state.grand_conosc])
                .show_ui(ui, |ui| {
                    for (i, item) in GRAND_CONOSC_ITEMS.iter().enumerate() {
                        if ui.selectable_value(&mut state.grand_conosc, i, *item).changed() {
                            state.on_grand_conosc_changed(fatt, dig);
                        }
                    }
                });

            ui.add_space(4.0);
            ui.horizontal_top(|ui| {
                ui.vertical(|ui| {
                    ui.set_width(124.0);
                    ui.label(egui::RichText::new(&state.lab_inp1).small());
                    let te1 = egui::TextEdit::singleline(&mut state.input1_txt).background_color(lemon).horizontal_align(egui::Align::RIGHT).font(font_sm.clone());
                    if ui.add_sized([120.0, 20.0], te1).changed() { state.ricalcola_12(fatt); }

                    ui.add_space(4.0);
                    ui.label(egui::RichText::new(&state.lab_inp2).small());
                    let te2 = egui::TextEdit::singleline(&mut state.input2_txt).background_color(lemon).horizontal_align(egui::Align::RIGHT).font(font_sm.clone());
                    if ui.add_sized([120.0, 20.0], te2).changed() { state.ricalcola_12(fatt); }

                    ui.add_space(16.0);
                    let modif_labels = ["Modifica S", "Modifica w", "Modifica ynat"];
                    egui::ComboBox::from_id_salt("param_terr_mod3").width(120.0).selected_text(modif_labels[state.modif_input3]).show_ui(ui, |ui| {
                        for (i, lbl) in modif_labels.iter().enumerate() {
                            if ui.selectable_value(&mut state.modif_input3, i, *lbl).changed() {
                                state.on_modif_input3_changed(&descr_v, fatt, dig);
                            }
                        }
                    });
                    ui.label(egui::RichText::new(&state.lab_inp31).small());
                    ui.label(egui::RichText::new(&state.lab_inp32).small());
                    let te3 = egui::TextEdit::singleline(&mut state.input3_txt).horizontal_align(egui::Align::RIGHT).font(font_sm.clone());
                    if ui.add_sized([120.0, 20.0], te3).changed() { state.ricalcola_3(fatt); }

                    ui.add_space(10.0);
                    ui.label(egui::RichText::new("Trasferisci questi risultati").small());
                    ui.label(egui::RichText::new("allo strato:").small());
                    let strati_lbl = ["Nessuno strato", "Strato 1", "Strato 2", "Strato 3", "Strato 4", "Strato 5"];
                    egui::ComboBox::from_id_salt("param_terr_trasf").width(120.0).selected_text(egui::RichText::new(strati_lbl[state.trasf_strato]).font(font_mono.clone()).strong()).show_ui(ui, |ui| {
                        for (i, lbl) in strati_lbl.iter().enumerate() {
                            ui.selectable_value(&mut state.trasf_strato, i, *lbl);
                        }
                    });
                });

                ui.add_space(4.0);

                ui.vertical(|ui| {
                    ui.set_width(394.0);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 2.0;
                        for (w, txt) in [(152.0, "Grandezze"), (138.0, "Relazioni"), (54.0, "Valori"), (44.0, "u.m.")] {
                            egui::Frame::none().fill(hdr_bg).stroke(border).inner_margin(Vec2::new(3.0, 2.0)).show(ui, |ui| {
                                ui.add_sized([w, 15.0], egui::Label::new(egui::RichText::new(txt).small()));
                            });
                        }
                    });

                    let descrs = [
                        "ys: peso specifico grani", "yd: peso secco volume", "ysat: peso volume saturo",
                        "wsat: cont. acqua saturaz.", "n: porosità", "e: indice dei vuoti",
                        "y': peso terreno sommerso", "S: grado di saturazione", "w: contenuto d'acqua", "ynat: peso terreno naturale",
                    ];
                    let ums = [descr_v.as_str(), descr_v.as_str(), descr_v.as_str(), "adim", "adim", "adim", descr_v.as_str(), "adim", "adim", descr_v.as_str()];

                    for r in 0..10 {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 2.0;
                            egui::Frame::none().fill(hdr_bg).stroke(border).inner_margin(Vec2::new(3.0, 1.0)).show(ui, |ui| {
                                ui.set_width(152.0);
                                ui.set_height(15.0);
                                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                                    ui.label(egui::RichText::new(descrs[r]).small());
                                });
                            });
                            egui::Frame::none().fill(Color32::WHITE).stroke(border).inner_margin(Vec2::new(3.0, 1.0)).show(ui, |ui| {
                                ui.set_width(138.0);
                                ui.set_height(15.0);
                                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                                    ui.label(egui::RichText::new(&state.formule[r]).small());
                                });
                            });
                            egui::Frame::none().fill(Color32::WHITE).stroke(border).inner_margin(Vec2::new(3.0, 1.0)).show(ui, |ui| {
                                ui.set_width(54.0);
                                ui.set_height(15.0);
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    ui.label(egui::RichText::new(state.format_val(r, dig)).small());
                                });
                            });
                            egui::Frame::none().fill(Color32::WHITE).stroke(border).inner_margin(Vec2::new(3.0, 1.0)).show(ui, |ui| {
                                ui.add_sized([44.0, 15.0], egui::Label::new(egui::RichText::new(ums[r]).small()));
                            });
                        });
                    }

                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        if ui.add_sized([195.0, 23.0], egui::Button::new("Copia tabella in clipboard")).clicked() {
                            let mut tsv = String::from("Grandezze\tRelazioni\tValori\tu.m.\n");
                            for r in 0..10 { tsv.push_str(&format!("{}\t{}\t{}\t{}\n", descrs[r], state.formule[r], state.format_val(r, dig), ums[r])); }
                            ctx.copy_text(tsv);
                            state.status_msg = "Tabella copiata negli appunti".to_string();
                        }
                        if ui.add_sized([195.0, 23.0], egui::Button::new("Esporta tabella (.txt)")).clicked() {
                            if let Some(path) = rfd::FileDialog::new().set_file_name("Tabella_dati_fisici.txt").save_file() {
                                let mut txt = String::from("Tabella dati fisici terreno\n\n");
                                for r in 0..10 { txt.push_str(&format!("{:<28} {:<26} {:>10} {}\n", descrs[r], state.formule[r], state.format_val(r, dig), ums[r])); }
                                let _ = std::fs::write(path, txt);
                                state.status_msg = "Tabella esportata".to_string();
                            }
                        }
                    });
                });
            });

            ui.add_space(2.0);
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(format!("yw: peso di volume dell'acqua ({:.*})", dig, 0.001_f64 * fatt)).color(maroon).small());
                if !state.status_msg.is_empty() {
                    ui.label(egui::RichText::new(format!("  - {}", state.status_msg)).color(Color32::from_rgb(0, 110, 0)).small());
                }
            });
            ui.horizontal(|ui| {
                ui.add_space(176.0);
                if ui.add_sized([75.0, 23.0], egui::Button::new("OK")).clicked() { result = ParamTerrenoResult::Ok; }
                ui.add_space(6.0);
                if ui.add_sized([75.0, 23.0], egui::Button::new(&crate::ui::language::tr("Annulla"))).clicked() { result = ParamTerrenoResult::Cancel; }
            });
        });

    result
}
