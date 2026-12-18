// src/ui/info.rs
// Traduzione fedele di Info.cs / Info.Designer.cs

use eframe::egui::{self, Color32, FontId, Pos2, Rect, Sense, Stroke, Vec2};
use std::sync::OnceLock;

static INFO_LOGO_TEX: OnceLock<Option<egui::TextureHandle>> = OnceLock::new();

fn info_logo_id(ctx: &egui::Context) -> Option<egui::TextureId> {
    let tex_opt = INFO_LOGO_TEX.get_or_init(|| {
        let bytes = include_bytes!("../../assets/csharp_icons/Info__Image1.Image.png");
        let img = image::load_from_memory(bytes).ok()?.to_rgba8();
        let cimg = egui::ColorImage::from_rgba_unmultiplied(
            [img.width() as usize, img.height() as usize],
            img.as_raw(),
        );
        Some(ctx.load_texture("info_califfo_logo", cimg, egui::TextureOptions::LINEAR))
    });
    tex_opt.as_ref().map(|t| t.id())
}

pub fn show_info_dialog(
    ctx: &egui::Context,
    open: &mut bool,
    versione: &str,
    data_app: &str,
) {
    let border = Stroke::new(1.0_f32, Color32::from_rgb(128, 128, 128));
    let link_blue = Color32::from_rgb(0, 102, 204);
    let font_mono = FontId::new(11.5, egui::FontFamily::Monospace);
    let font_title = FontId::new(13.0, egui::FontFamily::Monospace);
    let mut close_clicked = false;

    egui::Window::new("Informazioni su...")
        .open(open)
        .resizable(false)
        .collapsible(false)
        .fixed_size([346.0, 344.0])
        .show(ctx, |ui| {
            let vis = ui.visuals_mut();
            vis.widgets.inactive.weak_bg_fill = Color32::from_rgb(242, 242, 242);
            vis.widgets.inactive.bg_stroke = border;

            ui.vertical_centered(|ui| {
                let (r, p) = ui.allocate_painter(Vec2::new(235.0, 90.0), Sense::hover());
                if let Some(tid) = info_logo_id(ctx) {
                    p.image(
                        tid,
                        r.rect,
                        Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                        Color32::WHITE,
                    );
                }

                ui.label(egui::RichText::new("Carico limite delle fondazioni superficiali").font(font_title).strong());
                ui.add_space(4.0);
                ui.label(egui::RichText::new("Teorie trattate:").small());
                ui.label(egui::RichText::new("Terzaghi - Meyerof - Roccia - Brinch Hansen - Vesic - Richards - EC7").small());

                ui.add_space(6.0);
                ui.label(egui::RichText::new(format!("Versione {} - {}", versione, data_app)).font(font_mono.clone()).strong());

                ui.add_space(6.0);
                ui.label(egui::RichText::new("Autori:").small());
                ui.label(egui::RichText::new("zax2013 (traduzione in C# - Interfaccia Utente)").italics().small());
                ui.label(egui::RichText::new("Afazio (scrittura in VBA delle routine di calcolo)").italics().small());
                ui.label(egui::RichText::new("reversi (scrittura del manuale teorico)").italics().small());
                ui.label(egui::RichText::new("Carmelo Viavattene (routine di calcolo dal 2019 e traduzione in C# e rust)").italics().small());
                ui.label(egui::RichText::new("Ottimizzato con IA Qwen e Gemini").italics().small());

                ui.add_space(6.0);
                ui.label(egui::RichText::new("Ringraziamenti:").small());
                ui.label(egui::RichText::new("Lisa_Camayana (procedura per fondazioni non rettangolari)").italics().small());
                ui.label(egui::RichText::new("e tutti gli utenti di:").italics().small());

                let url = "https://bar-ingegneria.forumfree.it";
                let link_resp = ui.add(
                    egui::Label::new(
                        egui::RichText::new(url)
                            .font(font_mono.clone())
                            .color(link_blue)
                            .underline(),
                    )
                    .sense(Sense::click()),
                ).on_hover_text("Fai click per andare al forum");
                if link_resp.hovered() {
                    ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                if link_resp.clicked() {
                    let _ = std::process::Command::new("open").arg(url).spawn();
                }

                ui.label(egui::RichText::new("per suggerimenti, link, articoli, pubblicazioni").italics().small());

                ui.add_space(6.0);
                if ui.add_sized([75.0, 23.0], egui::Button::new("OK")).clicked() {
                    close_clicked = true;
                }
                ui.add_space(4.0);
                ui.label(egui::RichText::new("Distribuzione libera - vietata la vendita").font(font_mono).strong());
            });
        });
    if close_clicked { *open = false; }
}
