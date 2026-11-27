// src/ui/language.rs
// Traduzione da LanguageDialog.cs e LanguageDialog.Designer.cs
// Mantiene l'aspetto (286x161 px), la trascinabilità, la logica del form WinForms e i commenti in italiano.

#![allow(non_snake_case)]

use eframe::egui;
use std::collections::HashMap;
use std::sync::{OnceLock, RwLock};

/// Lingue supportate dall'interfaccia di CALIFFO (corrispondenti a LanguageBox.Items)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppLanguage {
    Italiano = 0,
    Inglese = 1,
    Francese = 2,
}

impl AppLanguage {
    pub fn from_indice(indice: usize) -> Self {
        match indice {
            1 => AppLanguage::Inglese,
            2 => AppLanguage::Francese,
            _ => AppLanguage::Italiano,
        }
    }

    pub fn to_indice(self) -> usize {
        self as usize
    }
}

static CURRENT_LANG: OnceLock<RwLock<AppLanguage>> = OnceLock::new();
static GLOBAL_TRANS: OnceLock<Translator> = OnceLock::new();

pub fn set_global_language(lang: AppLanguage) {
    let lock = CURRENT_LANG.get_or_init(|| RwLock::new(AppLanguage::Italiano));
    if let Ok(mut g) = lock.write() {
        *g = lang;
    }
}

pub fn get_global_language() -> AppLanguage {
    let lock = CURRENT_LANG.get_or_init(|| RwLock::new(AppLanguage::Italiano));
    lock.read().map(|g| *g).unwrap_or(AppLanguage::Italiano)
}

/// Funzione di traduzione globale utilizzabile da qualsiasi finestra secondaria
pub fn tr(it_text: &str) -> String {
    let t = GLOBAL_TRANS.get_or_init(Translator::default);
    t.tr_with_lang(it_text, get_global_language())
}

/// Gestore delle traduzioni basato sui dizionari a coppie di righe (IT -> EN / FR)
pub struct Translator {
    pub lang: AppLanguage,
    en_map: HashMap<String, String>,
    fr_map: HashMap<String, String>,
}

impl Default for Translator {
    fn default() -> Self {
        Self {
            lang: AppLanguage::Italiano,
            en_map: Self::parse_dict(include_str!("../../assets/lang/en.txt")),
            fr_map: Self::parse_dict(include_str!("../../assets/lang/fr.txt")),
        }
    }
}

impl Translator {
    fn parse_dict(content: &str) -> HashMap<String, String> {
        let mut map = HashMap::new();
        let mut it = content.lines().map(|l| l.trim()).filter(|l| !l.is_empty());
        while let (Some(k), Some(v)) = (it.next(), it.next()) {
            map.insert(k.to_string(), v.to_string());
        }
        map
    }

    pub fn tr_with_lang(&self, it_text: &str, lang: AppLanguage) -> String {
        let key = it_text.trim();
        match lang {
            AppLanguage::Italiano => it_text.to_string(),
            AppLanguage::Inglese => self.en_map.get(key).cloned().unwrap_or_else(|| it_text.to_string()),
            AppLanguage::Francese => self.fr_map.get(key).cloned().unwrap_or_else(|| it_text.to_string()),
        }
    }

    pub fn tr(&self, it_text: &str) -> String {
        self.tr_with_lang(it_text, self.lang)
    }
}

pub enum LanguageDialogResult {
    None,
    Ok,
    Cancel,
}

/// Stato della finestra LanguageDialog (equivalente a public partial class LanguageDialog : Form)
#[derive(Debug, Clone, Default)]
pub struct LanguageDialog {
    pub indice: usize,
}

impl LanguageDialog {
    pub fn new(current_lang: AppLanguage) -> Self {
        Self { indice: current_lang.to_indice() }
    }
}

/// Disegna la finestra trascinabile "Lingua interfaccia" (ClientSize = 286 x 161 px)
pub fn show_language_dialog(
    ctx: &egui::Context,
    open: &mut bool,
    state: &mut LanguageDialog,
) -> LanguageDialogResult {
    if !*open {
        return LanguageDialogResult::None;
    }

    let mut result = LanguageDialogResult::None;
    let mut window_open = *open;

    // Voci originali di LanguageBox.Items
    let items = [
        "Italiano (IT)",
        "Inglese (EN) - Traduzione a cura di Zax, Reversi",
        "Francese (FR) - Traduzione a cura di TexItaliano64",
    ];

    let win_frame = egui::Frame::window(&ctx.style())
        .fill(egui::Color32::from_rgb(240, 240, 240))
        .stroke(egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(120, 120, 120)));

    egui::Window::new("Lingua interfaccia")
        .open(&mut window_open)
        .frame(win_frame)
        .collapsible(false)
        .resizable(false)
        .movable(true)
        .constrain(true)
        .default_pos([340.0, 220.0])
        .fixed_size([286.0, 161.0])
        .show(ctx, |ui| {
            ui.add_space(4.0);
            // Label1: Location(8, 21)
            ui.label("Seleziona la lingua dell'interfaccia del programma");
            ui.add_space(4.0);

            // LanguageBox: Location(11, 37), Size(263, 69)
            egui::Frame::none()
                .fill(egui::Color32::WHITE)
                .stroke(egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(128, 128, 128)))
                .inner_margin(1.0)
                .show(ui, |ui| {
                    ui.set_min_size(egui::vec2(263.0, 69.0));
                    ui.set_max_size(egui::vec2(263.0, 69.0));
                    ui.spacing_mut().item_spacing.y = 0.0;

                    for (idx, &item) in items.iter().enumerate() {
                        let selected = state.indice == idx;
                        let row_bg = if selected {
                            egui::Color32::from_rgb(0, 120, 215)
                        } else {
                            egui::Color32::WHITE
                        };
                        let row_fg = if selected {
                            egui::Color32::WHITE
                        } else {
                            egui::Color32::BLACK
                        };

                        let (rect, resp) = ui.allocate_exact_size(egui::vec2(261.0, 17.0), egui::Sense::click());
                        ui.painter().rect_filled(rect, 0.0, row_bg);
                        ui.painter().text(
                            egui::pos2(rect.left() + 3.0, rect.center().y),
                            egui::Align2::LEFT_CENTER,
                            item,
                            egui::FontId::proportional(11.5),
                            row_fg,
                        );

                        if resp.clicked() { state.indice = idx; }
                        if resp.double_clicked() {
                            state.indice = idx;
                            result = LanguageDialogResult::Ok;
                        }
                    }
                });

            ui.add_space(10.0);

            // Button1 ("OK", Size 75x25) e Button2 ("Annulla", Size 75x25)
            ui.horizontal(|ui| {
                ui.add_space(58.0);
                if ui.add_sized([75.0, 25.0], egui::Button::new("OK")).clicked() {
                    result = LanguageDialogResult::Ok;
                }
                ui.add_space(8.0);
                if ui.add_sized([75.0, 25.0], egui::Button::new("Annulla")).clicked() {
                    result = LanguageDialogResult::Cancel;
                }
            });
        });

    if matches!(result, LanguageDialogResult::None) {
        if ctx.input(|i| i.key_pressed(egui::Key::Enter)) {
            result = LanguageDialogResult::Ok;
        } else if ctx.input(|i| i.key_pressed(egui::Key::Escape)) || !window_open {
            result = LanguageDialogResult::Cancel;
        }
    }

    *open = window_open;
    result
}
