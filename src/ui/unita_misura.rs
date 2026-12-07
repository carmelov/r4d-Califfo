// Imposta la casella delle unità di lunghezza
use eframe::egui;
use crate::models::UnitaMisura;

#[derive(Debug, Clone)]
pub struct UnitaMisuraState {
    pub idx_lungh: usize,
    pub idx_forze: usize,
    pub idx_momenti: usize,
    pub idx_tensioni: usize,
    pub idx_volume: usize,
    pub digit_lungh: i32,
    pub digit_forze: i32,
    pub digit_momenti: i32,
    pub digit_tensioni: i32,
    pub digit_volume: i32,
}

const OPZ_LUNGH: [(&str, f32, &str); 3] = [
    ("mm", 10.0, "10.00"),
    ("cm", 1.0, "1.00"),
    ("m", 0.01, "0.01"),
];

const OPZ_FORZE: [(&str, f32, &str); 5] = [
    ("kg", 1.02, "1.02"),
    ("t", 0.00102, "0.00102"),
    ("N", 10.0, "10.00"),
    ("daN", 1.0, "1.00"),
    ("kN", 0.01, "0.01"),
];

const OPZ_MOMENTI: [(&str, f32, &str); 8] = [
    ("kgcm", 1.02, "1.02"),
    ("kgm", 0.0102, "0.0102"),
    ("tm", 0.0000102, "0.0000102"),
    ("Ncm", 10.0, "10.00"),
    ("daNcm", 1.0, "1.00"),
    ("Nm", 0.1, "0.1"),
    ("daNm", 0.01, "0.01"),
    ("kNm", 0.0001, "0.0001"),
];

const OPZ_TENSIONI: [(&str, f32, &str); 8] = [
    ("kg/cm²", 1.02, "1.02"),
    ("t/m²", 10.2, "10.20"),
    ("MPa", 0.1, "0.10"),
    ("kPa", 100.0, "100.00"),
    ("Pa", 100000.0, "100000.00"),
    ("daN/mm²", 0.01, "0.01"),
    ("daN/cm²", 1.0, "1.00"),
    ("daN/m²", 10000.0, "10000.00"),
];

const OPZ_VOLUME: [(&str, f32, &str); 7] = [
    ("kg/m³", 1020000.0, "1020000.00"),
    ("t/m³", 1020.0, "1020.00"),
    ("N/m³", 10000000.0, "10000000.00"),
    ("N/cm³", 10.0, "10.00"),
    ("daN/cm³", 1.0, "1.00"),
    ("daN/m³", 1000000.0, "1000000.00"),
    ("kN/m³", 10000.0, "10000.00"),
];

impl UnitaMisuraState {
    pub fn from_unita(unita: &[UnitaMisura; 5]) -> Self {
        // Imposta la casella delle unità di volume
        // Imposta la casella delle unità di tensione
        // Imposta la casella delle unità di momento
        // Imposta la casella delle unità di forza
        let f0 = unita[0].fattU;
        let idx_lungh = if (f0 - 10.0).abs() < 1e-3 { 0 }
            else if (f0 - 1.0).abs() < 1e-3 { 1 }
            else { 2 };

        let f1 = unita[1].fattU;
        let idx_forze = if (1.019..=1.021).contains(&f1) { 0 }
            else if (0.001019..=0.001021).contains(&f1) { 1 }
            else if (f1 - 10.0).abs() < 1e-3 { 2 }
            else if (f1 - 1.0).abs() < 1e-3 { 3 }
            else { 4 };

        let f2 = unita[2].fattU;
        let idx_momenti = if (1.019..=1.021).contains(&f2) { 0 }
            else if (0.01019..=0.01021).contains(&f2) { 1 }
            else if (0.00001019..=0.00001021).contains(&f2) { 2 }
            else if (f2 - 10.0).abs() < 1e-3 { 3 }
            else if (f2 - 1.0).abs() < 1e-3 { 4 }
            else if (0.09..=0.11).contains(&f2) { 5 }
            else if (0.009..=0.011).contains(&f2) { 6 }
            else { 7 };

        let f3 = unita[3].fattU;
        let idx_tensioni = if (1.019..=1.021).contains(&f3) { 0 }
            else if (f3 - 10.2).abs() < 1e-2 { 1 }
            else if (0.09..=0.11).contains(&f3) { 2 }
            else if (f3 - 100.0).abs() < 1e-1 { 3 }
            else if (f3 - 100000.0).abs() < 1.0 { 4 }
            else if (0.009..=0.011).contains(&f3) { 5 }
            else if (f3 - 1.0).abs() < 1e-3 { 6 }
            else { 7 };

        let f4 = unita[4].fattU;
        let idx_volume = if (1019000.0..=1021000.0).contains(&f4) { 0 }
            else if (1019.0..=1021.0).contains(&f4) { 1 }
            else if (9999999.0..=10000001.0).contains(&f4) { 2 }
            else if (f4 - 10.0).abs() < 1e-3 { 3 }
            else if (f4 - 1.0).abs() < 1e-3 { 4 }
            else if (999999.0..=1000001.0).contains(&f4) { 5 }
            else { 6 };

        Self {
            idx_lungh,
            idx_forze,
            idx_momenti,
            idx_tensioni,
            idx_volume,
            digit_lungh: unita[0].digit.clamp(0, 10),
            digit_forze: unita[1].digit.clamp(0, 10),
            digit_momenti: unita[2].digit.clamp(0, 10),
            digit_tensioni: unita[3].digit.clamp(0, 10),
            digit_volume: unita[4].digit.clamp(0, 10),
        }
    }

    pub fn apply_to(&self, unita: &mut [UnitaMisura; 5]) {
        let (d0, f0, _) = OPZ_LUNGH[self.idx_lungh];
        unita[0] = UnitaMisura { fattU: f0, descr: d0.to_string(), digit: self.digit_lungh };

        let (d1, f1, _) = OPZ_FORZE[self.idx_forze];
        unita[1] = UnitaMisura { fattU: f1, descr: d1.to_string(), digit: self.digit_forze };

        let (d2, f2, _) = OPZ_MOMENTI[self.idx_momenti];
        unita[2] = UnitaMisura { fattU: f2, descr: d2.to_string(), digit: self.digit_momenti };

        let (d3, f3, _) = OPZ_TENSIONI[self.idx_tensioni];
        unita[3] = UnitaMisura { fattU: f3, descr: d3.to_string(), digit: self.digit_tensioni };

        let (d4, f4, _) = OPZ_VOLUME[self.idx_volume];
        unita[4] = UnitaMisura { fattU: f4, descr: d4.to_string(), digit: self.digit_volume };
    }
}
pub enum UnitaDialogResult {
    None,
    Ok,
    Cancel,
}

pub fn show_unita_misura_dialog(
    ctx: &egui::Context,
    open: &mut bool,
    state: &mut UnitaMisuraState,
) -> UnitaDialogResult {
    let mut result = UnitaDialogResult::None;
    let border = egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(128, 128, 128));

    egui::Window::new("Imposta unità di misura")
        .open(open)
        .resizable(false)
        .collapsible(false)
        .default_width(470.0)
        .show(ctx, |ui| {
            egui::Grid::new("unita_grid")
                .num_columns(5)
                .spacing([8.0, 5.0])
                .show(ui, |ui| {
                    // Intestazioni delle colonne (GroupBox1, GroupBox3, GroupBox2 del C#)
                    ui.label("");
                    ui.label(egui::RichText::new("Unità Utente").strong());
                    ui.label(egui::RichText::new("Cifre decimali").strong());
                    ui.label(egui::RichText::new("Fattore moltipl.").strong());
                    ui.label(egui::RichText::new("Unità interna").strong());
                    ui.end_row();

                    // 1. Lunghezze
                    ui.label("Lunghezze:");
                    egui::ComboBox::from_id_salt("u_lungh")
                        .width(78.0)
                        .selected_text(OPZ_LUNGH[state.idx_lungh].0)
                        .show_ui(ui, |ui| {
                            for (i, &(lbl, _, _)) in OPZ_LUNGH.iter().enumerate() {
                                ui.selectable_value(&mut state.idx_lungh, i, lbl);
                            }
                        });
                    ui.add_sized([56.0, 20.0], egui::DragValue::new(&mut state.digit_lungh).range(0..=10));
                    egui::Frame::none().fill(egui::Color32::WHITE).stroke(border).inner_margin(2.0).show(ui, |ui| {
                        ui.add_sized([76.0, 16.0], egui::Label::new(OPZ_LUNGH[state.idx_lungh].2));
                    });
                    ui.label("cm");
                    ui.end_row();

                    // 2. Forze
                    ui.label("Forze:");
                    egui::ComboBox::from_id_salt("u_forze")
                        .width(78.0)
                        .selected_text(OPZ_FORZE[state.idx_forze].0)
                        .show_ui(ui, |ui| {
                            for (i, &(lbl, _, _)) in OPZ_FORZE.iter().enumerate() {
                                ui.selectable_value(&mut state.idx_forze, i, lbl);
                            }
                        });
                    ui.add_sized([56.0, 20.0], egui::DragValue::new(&mut state.digit_forze).range(0..=10));
                    egui::Frame::none().fill(egui::Color32::WHITE).stroke(border).inner_margin(2.0).show(ui, |ui| {
                        ui.add_sized([76.0, 16.0], egui::Label::new(OPZ_FORZE[state.idx_forze].2));
                    });
                    ui.label("daN");
                    ui.end_row();

                    // 3. Momenti flettenti
                    ui.label("Momenti flettenti:");
                    egui::ComboBox::from_id_salt("u_momenti")
                        .width(78.0)
                        .selected_text(OPZ_MOMENTI[state.idx_momenti].0)
                        .show_ui(ui, |ui| {
                            for (i, &(lbl, _, _)) in OPZ_MOMENTI.iter().enumerate() {
                                ui.selectable_value(&mut state.idx_momenti, i, lbl);
                            }
                        });
                    ui.add_sized([56.0, 20.0], egui::DragValue::new(&mut state.digit_momenti).range(0..=10));
                    egui::Frame::none().fill(egui::Color32::WHITE).stroke(border).inner_margin(2.0).show(ui, |ui| {
                        ui.add_sized([76.0, 16.0], egui::Label::new(OPZ_MOMENTI[state.idx_momenti].2));
                    });
                    ui.label("daNcm");
                    ui.end_row();

                    // 4. Tensioni
                    ui.label("Tensioni:");
                    egui::ComboBox::from_id_salt("u_tensioni")
                        .width(78.0)
                        .selected_text(OPZ_TENSIONI[state.idx_tensioni].0)
                        .show_ui(ui, |ui| {
                            for (i, &(lbl, _, _)) in OPZ_TENSIONI.iter().enumerate() {
                                ui.selectable_value(&mut state.idx_tensioni, i, lbl);
                            }
                        });
                    ui.add_sized([56.0, 20.0], egui::DragValue::new(&mut state.digit_tensioni).range(0..=10));
                    egui::Frame::none().fill(egui::Color32::WHITE).stroke(border).inner_margin(2.0).show(ui, |ui| {
                        ui.add_sized([76.0, 16.0], egui::Label::new(OPZ_TENSIONI[state.idx_tensioni].2));
                    });
                    ui.label("daN/cm²");
                    ui.end_row();

                    // 5. Densità volume
                    ui.label("Densità volume:");
                    egui::ComboBox::from_id_salt("u_volume")
                        .width(78.0)
                        .selected_text(OPZ_VOLUME[state.idx_volume].0)
                        .show_ui(ui, |ui| {
                            for (i, &(lbl, _, _)) in OPZ_VOLUME.iter().enumerate() {
                                ui.selectable_value(&mut state.idx_volume, i, lbl);
                            }
                        });
                    ui.add_sized([56.0, 20.0], egui::DragValue::new(&mut state.digit_volume).range(0..=10));
                    egui::Frame::none().fill(egui::Color32::WHITE).stroke(border).inner_margin(2.0).show(ui, |ui| {
                        ui.add_sized([76.0, 16.0], egui::Label::new(OPZ_VOLUME[state.idx_volume].2));
                    });
                    ui.label("daN/cm³");
                    ui.end_row();
                });

            ui.add_space(8.0);
            ui.separator();
            ui.horizontal(|ui| {
                ui.add_space(150.0);
                if ui.add_sized([75.0, 24.0], egui::Button::new("OK")).clicked() {
                    result = UnitaDialogResult::Ok;
                }
                if ui.add_sized([75.0, 24.0], egui::Button::new(&crate::ui::language::tr("Annulla"))).clicked() {
                    result = UnitaDialogResult::Cancel;
                }
            });
        });

    result
}
