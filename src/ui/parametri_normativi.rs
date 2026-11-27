// src/ui/parametri_normativi.rs
// Traduzione fedele di ParametriDialog.cs / ParametriDialog.Designer.cs

use eframe::egui;
use crate::models::{ParametriM, ParametriR};

#[derive(Debug, Clone, Default)]
pub struct ParametriDialog {
    pub m: [ParametriM; 2],
    pub r: [ParametriR; 2],
    pub mostra_avviso_magagna: bool,
}

pub enum ParametriDialogResult {
    None,
    Ok,
    Cancel,
}

impl ParametriDialog {
    pub fn from_project(m: &[ParametriM; 2], r: &[ParametriR; 2]) -> Self {
        Self {
            m: *m,
            r: *r,
            mostra_avviso_magagna: false,
        }
    }

    pub fn apply_to(&mut self, m_dest: &mut [ParametriM; 2], r_dest: &mut [ParametriR; 2]) -> bool {
        let mut magagna = false;

        for k in 0..=1 {
            if self.m[k].mtanfi == 0.0 {
                self.m[k].mtanfi = 1.0;
                magagna = true;
            }
            if self.m[k].mcpk == 0.0 {
                self.m[k].mcpk = 1.0;
                magagna = true;
            }
            if self.m[k].mcuk == 0.0 {
                self.m[k].mcuk = 1.0;
                magagna = true;
            }
            if self.m[k].My == 0.0 {
                self.m[k].My = 1.0;
                magagna = true;
            }
        }

        for k in 0..=1 {
            if self.r[k].R1 == 0.0 {
                self.r[k].R1 = 1.0;
                magagna = true;
            }
            if self.r[k].R2 == 0.0 {
                self.r[k].R2 = 1.0;
                magagna = true;
            }
            if self.r[k].R3 == 0.0 {
                self.r[k].R3 = 1.0;
                magagna = true;
            }
        }

        *m_dest = self.m;
        *r_dest = self.r;
        magagna
    }
}
pub fn show_parametri_dialog(
    ctx: &egui::Context,
    open: &mut bool,
    state: &mut ParametriDialog,
) -> ParametriDialogResult {
    let mut result = ParametriDialogResult::None;
    let maroon = egui::Color32::from_rgb(128, 0, 0);
    let border = egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(128, 128, 128));
    let header_bg = egui::Color32::from_rgb(220, 215, 200);
    let font_sm = egui::FontId::proportional(11.5);

    egui::Window::new("Parametri Normativi")
        .open(open)
        .resizable(false)
        .collapsible(false)
        .default_width(420.0)
        .show(ctx, |ui| {
            // label1
            ui.label(
                egui::RichText::new("Coefficienti parziali per i parametri geotecnici del terreno (Tab. 6.2.II):")
                    .color(maroon),
            );
            ui.add_space(3.0);

            // TabM (4 righe x 2 colonne: (M1), (M2))
            let w_desc_m = 286.0_f32;
            let w_val_m = 60.0_f32;
            egui::Grid::new("TabM_grid")
                .num_columns(3)
                .spacing([2.0, 2.0])
                .show(ui, |ui| {
                    let hdr = |ui: &mut egui::Ui, txt: &str, w: f32, left_align: bool| {
                        egui::Frame::none().fill(header_bg).inner_margin(3.0).show(ui, |ui| {
                            ui.set_min_width(w - 6.0);
                            ui.set_max_width(w - 6.0);
                            if left_align {
                                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                                    ui.label(egui::RichText::new(txt).font(font_sm.clone()));
                                });
                            } else {
                                ui.add_sized([w - 6.0, 16.0], egui::Label::new(egui::RichText::new(txt).font(font_sm.clone())));
                            }
                        });
                    };
                    hdr(ui, "Str.", w_desc_m, true);
                    hdr(ui, "(M1)", w_val_m, false);
                    hdr(ui, "(M2)", w_val_m, false);
                    ui.end_row();

                    let righe_m = [
                        "Tangente dell'angolo di resistenza al taglio tan(φ'k)",
                        "Coesione efficace (c'k)",
                        "Resistenza non drenata (cuk)",
                        "Peso dell'unità di volume (γ)",
                    ];

                    for (r_idx, &etichetta) in righe_m.iter().enumerate() {
                        egui::Frame::none().fill(header_bg).inner_margin(3.0).show(ui, |ui| {
                            ui.set_min_width(w_desc_m - 6.0);
                            ui.set_max_width(w_desc_m - 6.0);
                            ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                                ui.label(egui::RichText::new(etichetta).font(font_sm.clone()));
                            });
                        });

                        for k in 0..=1 {
                            let val_ref = match r_idx {
                                0 => &mut state.m[k].mtanfi,
                                1 => &mut state.m[k].mcpk,
                                2 => &mut state.m[k].mcuk,
                                _ => &mut state.m[k].My,
                            };
                            let mut txt = format!("{:.2}", *val_ref);
                            let resp = ui.add_sized(
                                [w_val_m, 18.0],
                                egui::TextEdit::singleline(&mut txt)
                                    .horizontal_align(egui::Align::RIGHT)
                                    .font(font_sm.clone()),
                            );
                            if resp.changed() {
                                if let Ok(v) = txt.replace(',', ".").parse::<f32>() {
                                    *val_ref = v;
                                }
                            }
                        }
                        ui.end_row();
                    }
                });

            ui.add_space(8.0);

            // label2
            ui.label(
                egui::RichText::new("Coefficienti parziali per le verifiche di fondazioni superficiali (Tab. 6.4.I):")
                    .color(maroon),
            );
            ui.add_space(3.0);

            // TabR (2 righe x 3 colonne: (R1), (R2), (R3))
            let w_desc_r = 224.0_f32;
            let w_val_r = 60.0_f32;
            egui::Grid::new("TabR_grid")
                .num_columns(4)
                .spacing([2.0, 2.0])
                .show(ui, |ui| {
                    let hdr = |ui: &mut egui::Ui, txt: &str, w: f32, left_align: bool| {
                        egui::Frame::none().fill(header_bg).inner_margin(3.0).show(ui, |ui| {
                            ui.set_min_width(w - 6.0);
                            ui.set_max_width(w - 6.0);
                            if left_align {
                                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                                    ui.label(egui::RichText::new(txt).font(font_sm.clone()));
                                });
                            } else {
                                ui.add_sized([w - 6.0, 16.0], egui::Label::new(egui::RichText::new(txt).font(font_sm.clone())));
                            }
                        });
                    };
                    hdr(ui, "Str.", w_desc_r, true);
                    hdr(ui, "(R1)", w_val_r, false);
                    hdr(ui, "(R2)", w_val_r, false);
                    hdr(ui, "(R3)", w_val_r, false);
                    ui.end_row();

                    let righe_r = ["Capacità portante", "Scorrimento"];
                    for (r_idx, &etichetta) in righe_r.iter().enumerate() {
                        egui::Frame::none().fill(header_bg).inner_margin(3.0).show(ui, |ui| {
                            ui.set_min_width(w_desc_r - 6.0);
                            ui.set_max_width(w_desc_r - 6.0);
                            ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                                ui.label(egui::RichText::new(etichetta).font(font_sm.clone()));
                            });
                        });

                        for col in 0..=2 {
                            let val_ref = match col {
                                0 => &mut state.r[r_idx].R1,
                                1 => &mut state.r[r_idx].R2,
                                _ => &mut state.r[r_idx].R3,
                            };
                            let mut txt = format!("{:.2}", *val_ref);
                            let resp = ui.add_sized(
                                [w_val_r, 18.0],
                                egui::TextEdit::singleline(&mut txt)
                                    .horizontal_align(egui::Align::RIGHT)
                                    .font(font_sm.clone()),
                            );
                            if resp.changed() {
                                if let Ok(v) = txt.replace(',', ".").parse::<f32>() {
                                    *val_ref = v;
                                }
                            }
                        }
                        ui.end_row();
                    }
                });

            ui.add_space(8.0);

            // groupBox1: Criteri normativi
            egui::Frame::none()
                .stroke(border)
                .inner_margin(6.0)
                .show(ui, |ui| {
                    ui.set_width(398.0);
                    ui.label(egui::RichText::new("Criteri normativi").strong());
                    ui.add_space(2.0);
                    egui::Grid::new("criteri_normativi_grid")
                        .num_columns(2)
                        .spacing([6.0, 2.0])
                        .show(ui, |ui| {
                            ui.label("   Approccio 1: Combinazione 1 -");
                            ui.label("(A1+M1+R1)");
                            ui.end_row();

                            ui.label("   Approccio 1: Combinazione 2 -");
                            ui.label("(A2+M2+R2)");
                            ui.end_row();

                            ui.label("   Approccio 2:");
                            ui.label("(A1+M1+R3)");
                            ui.end_row();
                        });
                });

            ui.add_space(8.0);

            // button1 (OK) e button2 (Annulla)
            ui.horizontal(|ui| {
                ui.add_space(122.0);
                if ui.add_sized([75.0, 23.0], egui::Button::new("OK")).clicked() {
                    result = ParametriDialogResult::Ok;
                }
                ui.add_space(6.0);
                if ui.add_sized([75.0, 23.0], egui::Button::new(&crate::ui::language::tr("Annulla"))).clicked() {
                    result = ParametriDialogResult::Cancel;
                }
            });
        });

    result
}
