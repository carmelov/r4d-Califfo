// src/ui/avvisi.rs
// Traduzione fedele di Avvisi.cs / Avvisi.Designer.cs + GlobalMembers.Inserisci_magagna

use eframe::egui::{self, Color32, FontId, Stroke, Vec2};

#[derive(Debug, Clone, Default)]
pub struct RigaAvviso {
    pub scope: String,
    pub incon: String,
    pub azion: String,
}

impl RigaAvviso {
    pub fn from_warning_str(w: &str) -> Self {
        let wl = w.to_lowercase();
        if wl.contains("b'") && wl.contains("negativ") {
            Self { scope: crate::ui::language::tr("Dimensioni efficaci"), incon: "Eccessiva eccentricità rende B' negativo".into(), azion: "B'=0".into() }
        } else if wl.contains("l'") && wl.contains("negativ") {
            Self { scope: crate::ui::language::tr("Dimensioni efficaci"), incon: "Eccessiva eccentricità rende L' negativo".into(), azion: "L'=0".into() }
        } else if wl.contains("n=0") || wl.contains("n = 0") {
            Self { scope: crate::ui::language::tr("Dimensioni efficaci"), incon: "Eccentricità infinita poichè N=0".into(), azion: "B'=B - L'=L".into() }
        } else if wl.contains("krizek") {
            Self { scope: "Ny con Krizek".into(), incon: "Krizek fornisce Ny a condizione che fi<=35°".into(), azion: "Ny=42.0".into() }
        } else if wl.contains("l < b") || wl.contains("minore di b") {
            Self { scope: "(*) Fattori forma sc, sq, sy".into(), incon: "(*) Il valore di L è minore di B".into(), azion: "(*) Scambiato B con L".into() }
        } else if wl.contains("l' < b'") || wl.contains("minore di b'") {
            Self { scope: "(*) Fattori forma sc, sq, sy".into(), incon: "(*) Il valore di L' è minore di B'".into(), azion: "(*) Scambiato B' con L'".into() }
        } else if wl.contains("b > l") || wl.contains("maggiore di l") {
            Self { scope: "(*) Fattori prof. dc, dq, dy".into(), incon: "(*) Il valore di B è maggiore di L".into(), azion: "(*) B=L nelle formule".into() }
        } else if wl.contains("scorrimento") {
            Self { scope: "Fattori incl. ic, iq, iy".into(), incon: "Valore di V alto: si ha scorrimento".into(), azion: "ic=0 - iq=0 - iy=0".into() }
        } else if wl.contains("spessore totale") || wl.contains("ultimo strato") {
            Self { scope: "Pressione q - strato equiv.".into(), incon: "Spessore totale strati inferiore a quota calcolo di q".into(), azion: "Approfondito ultimo strato".into() }
        } else if wl.contains("b' > l'") || wl.contains("superiore ad l'") {
            Self { scope: "(*) qult".into(), incon: "(*) Dimensione B' superiore ad L'".into(), azion: "(*) B'=L'".into() }
        } else if wl.contains("kh") {
            Self { scope: "qult sismico".into(), incon: "kh maggiore di tan(fi)".into(), azion: "kh=tan(fi)".into() }
        } else if wl.contains("nulle") || wl.contains("interruzione") {
            Self { scope: crate::ui::language::tr("Dimensioni efficaci"), incon: "B' o L' sono risultate nulle".into(), azion: "Interruzione del calcolo".into() }
        } else if wl.contains("angoli") {
            Self { scope: "(*) Angoli [a], [b]".into(), incon: "(*) La teoria scelta non gestisce angoli [a] e [b]".into(), azion: "(*) [a]=0 - [b]=0".into() }
        } else if wl.contains("momenti e tagli") || wl.contains("terzaghi") {
            Self { scope: "(*) Sollecitazioni".into(), incon: "(*) La teoria scelta non gestisce momenti e tagli".into(), azion: "(*) Mx=My=Vx=Vy=0".into() }
        } else if wl.contains("profondità d della fondazione") || wl.contains("non inserita") {
            Self { scope: "Lettura input".into(), incon: "La approfondimento D del piano di posa risulta non inserita".into(), azion: "D=0".into() }
        } else if wl.contains("falda") {
            Self { scope: "Lettura input".into(), incon: "La profondità della falda è maggiore di D+2*B".into(), azion: "Falda non considerata".into() }
        } else {
            Self { scope: "Calcolo".into(), incon: w.to_string(), azion: "Correzione automatica".into() }
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct AvvisiDialog {
    pub righe: Vec<RigaAvviso>,
    pub show_comb_note: bool,
}

impl AvvisiDialog {
    pub fn from_warnings(warnings: &[String], show_comb_note: bool) -> Self {
        let mut righe = Vec::new();
        for w in warnings {
            let r = RigaAvviso::from_warning_str(w);
            if !righe.iter().any(|x: &RigaAvviso| x.incon == r.incon && x.scope == r.scope) {
                righe.push(r);
            }
        }
        Self { righe, show_comb_note }
    }
}

pub fn show_avvisi_dialog(ctx: &egui::Context, open: &mut bool, state: &AvvisiDialog) {
    let mut chiudi = false;
    let border = Stroke::new(1.0_f32, Color32::from_rgb(128, 128, 128));
    let hdr_bg = Color32::from_rgb(225, 222, 210);
    let navy = Color32::from_rgb(0, 0, 128);
    let font_sm = FontId::proportional(11.0);

    egui::Window::new("Avvisi sulle elaborazioni")
        .open(open)
        .resizable(false)
        .collapsible(false)
        .fixed_size([580.0, 286.0])
        .show(ctx, |ui| {
            let vis = ui.visuals_mut();
            vis.widgets.inactive.weak_bg_fill = Color32::from_rgb(242, 242, 242);
            vis.widgets.inactive.bg_stroke = border;

            ui.label(egui::RichText::new("Califfo ha riscontrato le seguenti lacune o incongruenze nell'input e nei risultati intervenendo in automatico a").small());
            ui.label(egui::RichText::new("correggerle senza interrompere le elaborazioni.").small());
            ui.add_space(4.0);

            // Tabella 40 righe x 4 colonne (37 + 140 + 255 + 123 = 555 px)
            egui::Frame::none().stroke(border).inner_margin(1.0).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 1.0;
                    for (w, txt) in [(32.0, "Comb"), (134.0, "Fase di calcolo:"), (268.0, "Inconveniente riscontrato"), (116.0, "Azione intrapresa")] {
                        egui::Frame::none().fill(hdr_bg).stroke(border).inner_margin(Vec2::new(3.0, 2.0)).show(ui, |ui| {
                            ui.add_sized([w, 15.0], egui::Label::new(egui::RichText::new(txt).font(font_sm.clone())));
                        });
                    }
                });

                egui::ScrollArea::vertical()
                    .id_salt("avvisi_tab_scroll")
                    .max_height(132.0)
                    .show(ui, |ui| {
                        for r in 0..40usize {
                            let row = state.righe.get(r);
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 1.0;
                                egui::Frame::none().fill(hdr_bg).stroke(border).inner_margin(Vec2::new(3.0, 1.0)).show(ui, |ui| {
                                    ui.add_sized([32.0, 15.0], egui::Label::new(egui::RichText::new(format!("{}", r + 1)).font(font_sm.clone())));
                                });
                                let c1 = row.map(|x| x.scope.as_str()).unwrap_or("");
                                let c2 = row.map(|x| x.incon.as_str()).unwrap_or("");
                                let c3 = row.map(|x| x.azion.as_str()).unwrap_or("");
                                for (w, val) in [(134.0, c1), (268.0, c2), (116.0, c3)] {
                                    egui::Frame::none().fill(Color32::WHITE).stroke(border).inner_margin(Vec2::new(3.0, 1.0)).show(ui, |ui| {
                                        ui.add_sized([w, 15.0], egui::Label::new(egui::RichText::new(val).font(font_sm.clone())));
                                    });
                                }
                            });
                        }
                    });
            });

            ui.add_space(4.0);
            ui.label(egui::RichText::new("N.B. I commenti preceduti da (*) non sono vere incongruenze, ma manipolazione dei dati di input applicate per").small());
            ui.label(egui::RichText::new("     tenere conto delle prescrizioni dei vari autori, o delle limitazioni delle varie teorie.").small());
            if state.show_comb_note {
                ui.label(egui::RichText::new("N.B. Gli avvisi qui riportati si riferiscono alla sola combinazione attiva").color(navy).small());
            }
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.add_space(245.0);
                if ui.add_sized([75.0, 24.0], egui::Button::new(&crate::ui::language::tr("Chiudi"))).clicked() {
                    chiudi = true;
                }
            });
        });

    if chiudi {
        *open = false;
    }
}

/// Pannello compatto sempre visibile nella schermata principale con riepilogo avvisi in tempo reale
pub fn show_avvisi_inline_panel(ui: &mut egui::Ui, state: &AvvisiDialog) -> bool {
    let mut open_full = false;
    let count = state.righe.len();
    let border = Stroke::new(1.0_f32, Color32::from_rgb(128, 128, 128));
    let title_color = if count > 0 {
        Color32::from_rgb(175, 45, 20)
    } else {
        Color32::from_rgb(40, 110, 50)
    };

    egui::Frame::none()
        .stroke(border)
        .fill(Color32::from_rgb(248, 248, 246))
        .inner_margin(Vec2::new(6.0, 2.0))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(format!("AVVISI ({}):", count))
                        .strong()
                        .size(11.5)
                        .color(title_color),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.add(egui::Button::new(egui::RichText::new("Dettagli...").small())).clicked() {
                        open_full = true;
                    }
                });
            });

            egui::ScrollArea::vertical()
                .id_salt("inline_avvisi_scroll")
                .max_height(24.0)
                .min_scrolled_height(16.0)
                .show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    if count == 0 {
                        ui.label(
                            egui::RichText::new("Nessuna anomalia rilevata.")
                                .small()
                                .color(Color32::DARK_GRAY),
                        );
                    } else {
                        for (i, r) in state.righe.iter().enumerate() {
                            ui.label(
                                egui::RichText::new(format!("{}. [{}] {} -> {}", i + 1, r.scope, r.incon, r.azion))
                                    .small()
                                    .color(Color32::from_rgb(35, 35, 35)),
                            );
                        }
                    }
                });
        });

    open_full
}
