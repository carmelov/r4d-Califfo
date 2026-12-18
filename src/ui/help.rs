// src/ui/help.rs
// Finestra Guida in linea di CALIFFO (testo + immagini inline da Califfo Help in linea.hnd)

#![allow(non_snake_case)]

use eframe::egui;
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use crate::ui::help_data::{HELP_KEYWORDS, HELP_TOPICS, HelpTopic};
use crate::ui::language::tr;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HelpTab {
    Contenuto,
    Indice,
}

#[derive(Debug, Clone)]
pub struct HelpDialog {
    pub active_tab: HelpTab,
    pub selected_id: String,
    pub search_query: String,
}

impl Default for HelpDialog {
    fn default() -> Self {
        Self {
            active_tab: HelpTab::Contenuto,
            selected_id: String::new(),
            search_query: String::new(),
        }
    }
}

static HELP_TEX_CACHE: OnceLock<Mutex<HashMap<String, Option<egui::TextureHandle>>>> = OnceLock::new();

fn get_help_image_texture(ctx: &egui::Context, img_id: &str) -> Option<egui::TextureHandle> {
    let cache = HELP_TEX_CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    let mut map = cache.lock().ok()?;
    if let Some(entry) = map.get(img_id) {
        return entry.clone();
    }

    let tex = crate::ui::help_data::get_embedded_help_image(img_id).and_then(|bytes| {
        image::load_from_memory(&bytes).ok().map(|dyn_img| {
            let rgba = dyn_img.to_rgba8();
            let size = [rgba.width() as usize, rgba.height() as usize];
            let color_image = egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
            ctx.load_texture(format!("help_img_{}", img_id), color_image, egui::TextureOptions::LINEAR)
        })
    });

    map.insert(img_id.to_string(), tex.clone());
    tex
}

fn visible_topics() -> Vec<(usize, &'static HelpTopic)> {
    let has_wrapper = HELP_TOPICS.first().map(|t| t.title == "Califfo Help in linea").unwrap_or(false);
    HELP_TOPICS
        .iter()
        .filter(|t| !(has_wrapper && t.title == "Califfo Help in linea"))
        .map(|t| (if has_wrapper { t.depth.saturating_sub(1) } else { t.depth }, t))
        .collect()
}

fn normalize_help_blocks(raw: &str) -> Vec<String> {
    let mut out = Vec::new();
    for para in raw.split("\n\n") {
        let mut cur = Vec::new();
        for l in para.lines() {
            let t = l.trim();
            if t.is_empty() || t.starts_with("StyleTemplateId") { continue; }
            if t.starts_with("[[IMG:") && t.ends_with("]]") {
                if !cur.is_empty() {
                    out.push(clean_inline(&cur.join(" ")));
                    cur.clear();
                }
                out.push(t.to_string());
            } else {
                cur.push(t.to_string());
            }
        }
        if !cur.is_empty() {
            out.push(clean_inline(&cur.join(" ")));
        }
    }
    out
}

fn clean_inline(s: &str) -> String {
    let mut r = s.replace("\"\"", "")
        .replace(") ) )", ")")
        .replace(") )", ")")
        .replace(" ,", ",")
        .replace(" .", ".")
        .replace(" ;", ";")
        .replace(" :", ":")
        .replace(" )", ")")
        .replace("( ", "(");
    while r.contains("  ") {
        r = r.replace("  ", " ");
    }
    r.trim().to_string()
}

pub fn show_help_dialog(ctx: &egui::Context, open: &mut bool, state: &mut HelpDialog) {
    if !*open { return; }
    let topics = visible_topics();
    if state.selected_id.is_empty() {
        if let Some((_, first)) = topics.iter().find(|(_, t)| t.title == "Benvenuto").or_else(|| topics.first()) {
            state.selected_id = first.id.to_string();
        }
    }
    let cur_pos = topics.iter().position(|(_, t)| t.id == state.selected_id).unwrap_or(0);
    let mut window_open = *open;
    let mut close_clicked = false;
    let win_frame = egui::Frame::window(&ctx.style())
        .fill(egui::Color32::from_rgb(240, 240, 240))
        .stroke(egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(120, 120, 120)));

    egui::Window::new("Califfo Help in linea")
        .open(&mut window_open).frame(win_frame).collapsible(false).resizable(true).movable(true).constrain(true)
        .default_pos([120.0, 70.0]).default_size([900.0, 600.0])
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                if ui.button("⬅ Indietro").clicked() && cur_pos > 0 { state.selected_id = topics[cur_pos - 1].1.id.to_string(); }
                if ui.button("➡ Avanti").clicked() && cur_pos + 1 < topics.len() { state.selected_id = topics[cur_pos + 1].1.id.to_string(); }
                if ui.button("🏠 Home").clicked() {
                    if let Some((_, home)) = topics.iter().find(|(_, t)| t.title == "Benvenuto").or_else(|| topics.first()) {
                        state.selected_id = home.id.to_string();
                    }
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.add_sized([80.0, 22.0], egui::Button::new(tr("Chiudi"))).clicked() { close_clicked = true; }
                });
            });
            ui.separator();

            egui::SidePanel::left("califfo_help_left_panel")
                .resizable(true).default_width(255.0).min_width(200.0).max_width(400.0)
                .frame(egui::Frame::none().fill(egui::Color32::WHITE).stroke(egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(150, 150, 150))).inner_margin(4.0))
                .show_inside(ui, |ui| {
                    ui.horizontal(|ui| {
                        if ui.selectable_label(state.active_tab == HelpTab::Contenuto, tr("Contenuto")).clicked() { state.active_tab = HelpTab::Contenuto; }
                        if ui.selectable_label(state.active_tab == HelpTab::Indice, tr("Indice")).clicked() { state.active_tab = HelpTab::Indice; }
                    });
                    ui.separator();
                    match state.active_tab {
                        HelpTab::Contenuto => {
                            egui::ScrollArea::vertical().id_salt("help_cnt_scroll").show(ui, |ui| {
                                for (depth, topic) in &topics {
                                    ui.horizontal(|ui| {
                                        ui.add_space((*depth as f32) * 14.0);
                                        let icon = if topic.body.is_empty() { "📕" } else { "❓" };
                                        if ui.selectable_label(topic.id == state.selected_id, format!("{} {}", icon, topic.title)).clicked() {
                                            state.selected_id = topic.id.to_string();
                                        }
                                    });
                                }
                            });
                        }
                        HelpTab::Indice => {
                            ui.label(egui::RichText::new("Digita la parola chiave da cercare:").small());
                            ui.add_sized([ui.available_width(), 20.0], egui::TextEdit::singleline(&mut state.search_query));
                            ui.add_space(4.0);
                            let q = state.search_query.trim().to_lowercase();
                            egui::ScrollArea::vertical().id_salt("help_idx_scroll").show(ui, |ui| {
                                for kw in HELP_KEYWORDS {
                                    if q.is_empty() || kw.caption.to_lowercase().contains(&q) {
                                        if ui.selectable_label(kw.topic_id == state.selected_id, kw.caption).clicked() { state.selected_id = kw.topic_id.to_string(); }
                                    }
                                }
                                for (_, topic) in &topics {
                                    if (HELP_KEYWORDS.is_empty() || !q.is_empty()) && (q.is_empty() || topic.title.to_lowercase().contains(&q) || topic.body.to_lowercase().contains(&q)) {
                                        if ui.selectable_label(topic.id == state.selected_id, topic.title).clicked() { state.selected_id = topic.id.to_string(); }
                                    }
                                }
                            });
                        }
                    }
                });

            egui::CentralPanel::default()
                .frame(egui::Frame::none().fill(egui::Color32::WHITE).stroke(egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(150, 150, 150))).inner_margin(12.0))
                .show_inside(ui, |ui| {
                    if let Some((_, topic)) = topics.get(cur_pos) {
                        ui.heading(egui::RichText::new(topic.title).color(egui::Color32::from_rgb(0, 51, 153)));
                        ui.separator();
                        let max_img_w = (ui.available_width() - 18.0).max(160.0);
                        egui::ScrollArea::vertical().id_salt("help_body_scroll").show(ui, |ui| {
                            if topic.body.is_empty() {
                                ui.label(egui::RichText::new("Seleziona un argomento dall'albero a sinistra.").italics());
                            } else {
                                for block in normalize_help_blocks(topic.body) {
                                    if let Some(img_id) = block.strip_prefix("[[IMG:").and_then(|s| s.strip_suffix("]]")) {
                                        if let Some(tex) = get_help_image_texture(ctx, img_id) {
                                            let orig = tex.size_vec2();
                                            let scale = if orig.x > max_img_w { max_img_w / orig.x } else { 1.0 };
                                            ui.add_space(4.0);
                                            ui.image((tex.id(), orig * scale));
                                            ui.add_space(4.0);
                                        }
                                    } else if !block.is_empty() {
                                        ui.add(egui::Label::new(egui::RichText::new(block).size(13.0).color(egui::Color32::BLACK)).wrap());
                                        ui.add_space(6.0);
                                    }
                                }
                            }
                        });
                    }
                });
        });

    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) { close_clicked = true; }
    *open = window_open && !close_clicked;
}
