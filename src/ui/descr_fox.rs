// src/ui/descr_fox.rs
// Traduzione da DescrFox.cs e DescrFox.Designer.cs (ClientSize = 538 x 357 px)

#![allow(non_snake_case)]

use eframe::egui;
use crate::ui::language::tr;

/// Disegna la finestra descrittiva delle formule di Fox (1948)
pub fn show_descr_fox_dialog(ctx: &egui::Context, open: &mut bool) {
    if !*open {
        return;
    }

    let mut window_open = *open;
    let mut close_clicked = false;
    let win_frame = egui::Frame::window(&ctx.style())
        .fill(egui::Color32::from_rgb(240, 240, 240))
        .stroke(egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(120, 120, 120)));

    egui::Window::new("Descrizione formula di Fox (1948)")
        .open(&mut window_open)
        .frame(win_frame)
        .collapsible(false)
        .resizable(false)
        .movable(true)
        .constrain(true)
        .default_pos([250.0, 150.0])
        .fixed_size([538.0, 365.0])
        .show(ctx, |ui| {
            ui.add_space(2.0);
            ui.label(
                egui::RichText::new("cedim=q·(1+v)·(b1·Y1+b2·Y2+b3·Y3+b4·Y4+b5·Y5)/(4·pi·Es·(1-v))")
                    .strong()
                    .color(egui::Color32::BLACK),
            );
            ui.add_space(4.0);

            egui::Frame::none()
                .fill(egui::Color32::WHITE)
                .stroke(egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(140, 140, 140)))
                .inner_margin(6.0)
                .show(ui, |ui| {
                    ui.set_min_size(egui::vec2(520.0, 290.0));
                    ui.set_max_size(egui::vec2(520.0, 290.0));
                    ui.spacing_mut().item_spacing.y = 2.0;

                    let f = egui::FontId::proportional(11.0);
                    let row = |ui: &mut egui::Ui, c1: &str, c2: &str| {
                        ui.horizontal(|ui| {
                            ui.add_sized([330.0, 14.0], egui::Label::new(egui::RichText::new(c1).font(f.clone()).color(egui::Color32::BLACK)));
                            ui.label(egui::RichText::new(c2).font(f.clone()).color(egui::Color32::BLACK));
                        });
                    };

                    row(ui, "q: incremento pressione alla quota di imposta fondazione: N/A-q0", "N: sforzo normale sulla fondazione");
                    row(ui, "q0: pressione litostatica alla quota di imposta fondazione", "A: Area fondazione");
                    ui.label(egui::RichText::new("v: coefficiente di Poisson").font(f.clone()).color(egui::Color32::BLACK));
                    ui.label(egui::RichText::new("pi: valore di pi greco (3.14159....)").font(f.clone()).color(egui::Color32::BLACK));
                    ui.label(egui::RichText::new("Es: modulo di elasticità terreno").font(f.clone()).color(egui::Color32::BLACK));
                    ui.add_space(4.0);
                    ui.label(egui::RichText::new("Coefficienti:").italics().font(f.clone()).color(egui::Color32::BLACK));

                    let coeff = |ui: &mut egui::Ui, left: &str, right: &str| {
                        ui.horizontal(|ui| {
                            ui.add_sized([105.0, 14.0], egui::Label::new(egui::RichText::new(left).font(f.clone()).color(egui::Color32::BLACK)));
                            ui.label(egui::RichText::new(right).font(f.clone()).color(egui::Color32::BLACK));
                        });
                    };
                    coeff(ui, "b1: 3-4·v", "Y1: B·log((r4+L)/B)+L·log((r4+B)/L)-(r4³-B³-L³)/(3·B·L)");
                    coeff(ui, "b2: 5-12·v+8·v²", "Y2: B·log((r3+L)/r1)+L·log((r3+B)/r2)-(r3³-r2³-r1³+r0³)/(3·B·L)");
                    coeff(ui, "b3: -4·v·(1-2·v)", "Y3: r0²·log((L·r1+r2·r1)/(L·r0+r3·r0))/B+r0²·log((B·r2+r1·r2)/(B·r0+r3·r0))/L");
                    coeff(ui, "b4:-1+4·v-8·v²", "Y4: r0²·(r1+r2-r3-r0)/(B·L)");
                    coeff(ui, "b5:-4·(1-2·v)²", "Y5: r0·atan(B·L/(r0·r3))");

                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        ui.add_space(108.0);
                        ui.label(egui::RichText::new("dove:").italics().font(f.clone()).color(egui::Color32::BLACK));
                    });
                    let dove = |ui: &mut egui::Ui, c1: &str, c2: &str| {
                        ui.horizontal(|ui| {
                            ui.add_space(108.0);
                            ui.add_sized([125.0, 14.0], egui::Label::new(egui::RichText::new(c1).font(f.clone()).color(egui::Color32::BLACK)));
                            if !c2.is_empty() {
                                ui.label(egui::RichText::new(c2).font(f.clone()).color(egui::Color32::BLACK));
                            }
                        });
                    };
                    dove(ui, "r0: 2·D", "D: Profondità di posa fondazione");
                    dove(ui, "r1: radq(B²+r0²)", "B, L: Dimensioni fondazione");
                    dove(ui, "r2: radq(L²+r0²)", "");
                    dove(ui, "r3: radq(B²+L²+r0²)", "");
                    dove(ui, "r4: radq(B²+L²)", "");
                });

            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.add_space(212.0);
                if ui.add_sized([105.0, 23.0], egui::Button::new(tr("Chiudi"))).clicked()
                    || ctx.input(|i| i.key_pressed(egui::Key::Enter) || i.key_pressed(egui::Key::Escape))
                {
                    close_clicked = true;
                }
            });
        });

    *open = window_open && !close_clicked;
}
