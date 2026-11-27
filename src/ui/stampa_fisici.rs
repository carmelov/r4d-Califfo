// src/ui/stampa_fisici.rs
// Traduzione da Stampafisici.cs e Stampafisici.Designer.cs
// Mantiene l'aspetto (407x99 px), la logica del form WinForms e i commenti in italiano.

#![allow(non_snake_case)]

use eframe::egui;
use crate::ui::language::tr;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormatoStampaFisici {
    Docx,
    Pdf,
    Stampante,
}

pub enum StampaFisiciResult {
    None,
    Ok,
    Cancel,
}

/// Stato della finestra StampaFisiciDialog (ClientSize = 407 x 99 px)
#[derive(Debug, Clone)]
pub struct StampaFisiciDialog {
    /// Titolo finestra (Text = "Stampa tabella dati fisici terreno" o "Stampa dati fondazione generica e forze")
    pub title: String,
    /// RadioButton Docx / Pdf / Stampante (default: Docx = true)
    pub formato: FormatoStampaFisici,
    /// TextBox Didasc
    pub didasc: String,
}

impl Default for StampaFisiciDialog {
    fn default() -> Self {
        Self {
            title: "Stampa tabella dati fisici terreno".to_string(),
            formato: FormatoStampaFisici::Docx,
            didasc: String::new(),
        }
    }
}

impl StampaFisiciDialog {
    pub fn with_title(title: &str) -> Self {
        Self {
            title: title.to_string(),
            ..Default::default()
        }
    }
}

/// Disegna la finestra modale trascinabile StampaFisiciDialog (407 x 99 px)
pub fn show_stampa_fisici_dialog(
    ctx: &egui::Context,
    open: &mut bool,
    state: &mut StampaFisiciDialog,
) -> StampaFisiciResult {
    if !*open {
        return StampaFisiciResult::None;
    }

    let mut result = StampaFisiciResult::None;
    let mut window_open = *open;

    let win_frame = egui::Frame::window(&ctx.style())
        .fill(egui::Color32::from_rgb(240, 240, 240))
        .stroke(egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(120, 120, 120)));

    egui::Window::new(&state.title)
        .open(&mut window_open)
        .frame(win_frame)
        .collapsible(false)
        .resizable(false)
        .movable(true)
        .constrain(true)
        .default_pos([310.0, 250.0])
        .fixed_size([407.0, 108.0])
        .show(ctx, |ui| {
            // groupBox3: "Stampa su" (Size 392 x 38)
            egui::Frame::none()
                .stroke(egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(185, 185, 185)))
                .inner_margin(egui::Margin::symmetric(8.0, 5.0))
                .show(ui, |ui| {
                    ui.set_min_width(376.0);
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new(tr("Stampa su")).small());
                        ui.add_space(6.0);
                        ui.radio_value(&mut state.formato, FormatoStampaFisici::Docx, "Docx (Word)");
                        ui.radio_value(&mut state.formato, FormatoStampaFisici::Pdf, "Pdf");
                        ui.radio_value(&mut state.formato, FormatoStampaFisici::Stampante, tr("Stampante"));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.add_sized([113.0, 22.0], egui::Button::new(tr("Imposta stampante..."))).clicked() {
                                // button1_Click: printDialog1.ShowDialog()
                            }
                        });
                    });
                });

            ui.add_space(5.0);

            // label1 ("Didascalia:") e Didasc (Size 319 x 20)
            ui.horizontal(|ui| {
                ui.label("Didascalia:");
                ui.add_sized([322.0, 20.0], egui::TextEdit::singleline(&mut state.didasc));
            });

            ui.add_space(6.0);

            // BitBtn1 ("OK", 75x23) e BitBtn2 ("Annulla", 75x23)
            ui.horizontal(|ui| {
                ui.add_space(236.0);
                if ui.add_sized([75.0, 23.0], egui::Button::new("OK")).clicked() {
                    result = StampaFisiciResult::Ok;
                }
                ui.add_space(6.0);
                if ui.add_sized([75.0, 23.0], egui::Button::new(tr("Annulla"))).clicked() {
                    result = StampaFisiciResult::Cancel;
                }
            });
        });

    if matches!(result, StampaFisiciResult::None) {
        if ctx.input(|i| i.key_pressed(egui::Key::Enter)) {
            result = StampaFisiciResult::Ok;
        } else if ctx.input(|i| i.key_pressed(egui::Key::Escape)) || !window_open {
            result = StampaFisiciResult::Cancel;
        }
    }

    *open = window_open;
    result
}
