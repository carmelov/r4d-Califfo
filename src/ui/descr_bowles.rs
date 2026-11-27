// src/ui/descr_bowles.rs
// Traduzione da DescrBowles.cs e DescrBowles.Designer.cs (ClientSize = 594 x 431 px)

#![allow(non_snake_case)]

use eframe::egui;
use crate::ui::language::tr;

/// Disegna la finestra "Descrizione formula di Bowles (1987)"
pub fn show_descr_bowles_dialog(ctx: &egui::Context, open: &mut bool) {
    if !*open {
        return;
    }

    let mut window_open = *open;
    let mut close_clicked = false;
    let win_frame = egui::Frame::window(&ctx.style())
        .fill(egui::Color32::from_rgb(240, 240, 240))
        .stroke(egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(120, 120, 120)));

    egui::Window::new("Descrizione formula di Bowles (1987)")
        .open(&mut window_open)
        .frame(win_frame)
        .collapsible(false)
        .resizable(false)
        .movable(true)
        .constrain(true)
        .default_pos([230.0, 120.0])
        .fixed_size([594.0, 442.0])
        .show(ctx, |ui| {
            ui.add_space(2.0);
            ui.label(egui::RichText::new("cedimento w=q*b'*(1-v^2)/Es*Is*If").strong().color(egui::Color32::BLACK));
            ui.add_space(4.0);

            egui::Frame::none()
                .fill(egui::Color32::WHITE)
                .stroke(egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(140, 140, 140)))
                .inner_margin(6.0)
                .show(ui, |ui| {
                    ui.set_min_size(egui::vec2(584.0, 384.0));
                    ui.set_max_size(egui::vec2(584.0, 384.0));
                    ui.spacing_mut().item_spacing.y = 1.5;

                    let f = egui::FontId::proportional(10.8);
                    let row2 = |ui: &mut egui::Ui, c1: &str, c2: &str| {
                        ui.horizontal(|ui| {
                            ui.add_sized([355.0, 13.5], egui::Label::new(egui::RichText::new(c1).font(f.clone()).color(egui::Color32::BLACK)));
                            ui.label(egui::RichText::new(c2).font(f.clone()).color(egui::Color32::BLACK));
                        });
                    };
                    let row3 = |ui: &mut egui::Ui, c1: &str, c2: &str, c3: &str| {
                        ui.horizontal(|ui| {
                            ui.add_sized([105.0, 13.5], egui::Label::new(egui::RichText::new(c1).font(f.clone()).color(egui::Color32::BLACK)));
                            ui.add_sized([250.0, 13.5], egui::Label::new(egui::RichText::new(c2).font(f.clone()).color(egui::Color32::BLACK)));
                            ui.label(egui::RichText::new(c3).font(f.clone()).color(egui::Color32::BLACK));
                        });
                    };

                    row2(ui, "q: incremento pressione alla quota di imposta fondazione: N/A-q0", "N: sforzo normale sulla fondazione");
                    row2(ui, "q0: pressione litostatica alla quota di imposta fondazione", "A: Area fondazione");
                    row2(ui, "v: coefficiente di Poisson", "D: Profondità di posa fondazione");
                    row2(ui, "pi: valore di pi greco (3.14159....)", "B, L: Dimensioni fondazione");
                    ui.horizontal(|ui| {
                        ui.add_sized([168.0, 13.5], egui::Label::new(egui::RichText::new("Es: modulo di elasticità terreno").font(f.clone()).color(egui::Color32::BLACK)));
                        ui.add_sized([187.0, 13.5], egui::Label::new(egui::RichText::new("Is: coefficiente di Steinbrenner").font(f.clone()).color(egui::Color32::BLACK)));
                        ui.label(egui::RichText::new("If: coefficiente di influenza di Fox").font(f.clone()).color(egui::Color32::BLACK));
                    });

                    ui.label(egui::RichText::new("  Coefficienti:").italics().font(f.clone()).color(egui::Color32::BLACK));
                    row3(ui, "m = L' / B'", "L' = L/2 per calcolo al centro", "B' = B/2 per calcolo al centro");
                    row3(ui, "n= H / B'", "L' = L    per calcolo allo spigolo", "B' = B    per calcolo allo spigolo");

                    ui.label(egui::RichText::new("Calcolo effettuato quale somma dei 4 cedimenti allo spigolo dei 4 rettangoli di suddivisione dell'area di fondazione in corrispondenza del punto di applicazione dello sforzo normale  N").strong().font(f.clone()).color(egui::Color32::BLACK));
                    ui.label(egui::RichText::new("A0 = m * ln (( 1+sqrt(m²+1)*sqrt(m²+n²))/(m*(1+*sqrt(m²+n²+1))))").font(f.clone()).color(egui::Color32::BLACK));
                    row2(ui, "A1 =       ln ((m+sqrt(m²+1)*sqrt(  1+n²))/    (m+*sqrt(m²+n²+1)))", "A2 = m / (n * sqrt(m² + n² + 1))");
                    row3(ui, "F1=1/ pi * (A0+A1)", "F2=n/(2*pi)*atan (A2)", "Is=F1+(1-2*v)/(1-v)*F1");
                    row3(ui, "If = wc / w0", "wc = cedimento elastico con le formule di Fox alla quota del piano di posa", "");
                    row3(ui, "", "w0 = cedimento elastico con le formule di Fox estrapolato al piano campagna", "");
                    ui.label(egui::RichText::new("wf = cedimento elastico con le formule di Fox (1948)").font(f.clone()).color(egui::Color32::BLACK));
                    ui.label(egui::RichText::new("wf = q*(1+v)*(b1*Y1+b2*Y2+b3*Y3+b4*Y4+b5*Y5)/(4*pi*Es*(1-v))").font(f.clone()).color(egui::Color32::BLACK));

                    row3(ui, "b1: 3-4·v", "Y1: B·log((r4+L)/B)+L·log((r4+B)/L)-(r4³-B³-L³)/(3·B·L)", "");
                    row3(ui, "b2: 5-12·v+8·v²", "Y2: B·log((r3+L)/r1)+L·log((r3+B)/r2)-(r3³-r2³-r1³+r0³)/(3·B·L)", "");
                    row3(ui, "b3: -4·v·(1-2·v)", "Y3: r0²·log((L·r1+r2·r1)/(L·r0+r3·r0))/B+r0²·log((B·r2+r1·r2)/(B·r0+r3·r0))/L", "");
                    row3(ui, "b4:-1+4·v-8·v²", "Y4: r0²·(r1+r2-r3-r0)/(B·L)", "");
                    row3(ui, "b5:-4·(1-2·v)²", "Y5: r0·atan(B·L/(r0·r3))", "");

                    ui.horizontal(|ui| {
                        ui.add_sized([105.0, 13.5], egui::Label::new(egui::RichText::new("r0: 2·D").font(f.clone()).color(egui::Color32::BLACK)));
                        ui.add_sized([122.0, 13.5], egui::Label::new(egui::RichText::new("r1: radq(B²+r0²)").font(f.clone()).color(egui::Color32::BLACK)));
                        ui.add_sized([122.0, 13.5], egui::Label::new(egui::RichText::new("r2: radq(L²+r0²)").font(f.clone()).color(egui::Color32::BLACK)));
                        ui.add_sized([128.0, 13.5], egui::Label::new(egui::RichText::new("r3: radq(B²+L²+r0²)").font(f.clone()).color(egui::Color32::BLACK)));
                        ui.label(egui::RichText::new("r4: radq(B²+L²)").font(f.clone()).color(egui::Color32::BLACK));
                    });
                });

            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.add_space(240.0);
                if ui.add_sized([105.0, 23.0], egui::Button::new(tr("Chiudi"))).clicked()
                    || ctx.input(|i| i.key_pressed(egui::Key::Enter) || i.key_pressed(egui::Key::Escape))
                {
                    close_clicked = true;
                }
            });
        });

    *open = window_open && !close_clicked;
}
