// src/ui/simbologia.rs
// Traduzione fedele di Simbologia.cs / Simbologia.Designer.cs

use eframe::egui::{self, Color32, FontId, Stroke};
use crate::constants::*;

pub fn show_simbologia_dialog(ctx: &egui::Context, open: &mut bool, teoria: i32) {
    let mut chiudi = false;
    let border = Stroke::new(1.0_f32, Color32::from_rgb(128, 128, 128));
    let maroon = Color32::from_rgb(128, 0, 0);
    let navy = Color32::from_rgb(0, 0, 128);
    let font_sm = FontId::proportional(11.0);

    let (titolo, cd1, cd2, cd3, scd, dcd, icd, bcd, gcd, nd1, nd2, has_nd, snd, dnd, ind, bnd, gnd, lim1, lim2) = match teoria {
        TERZAGHI => (
            "Teoria: TERZAGHI (1943)",
            "qult=c'·Nc·sc+", "q'·Nq+", "0.5·y·B·Ny·sy",
            false, true, false, false, false,
            "qult=cu·Nc·sc+qtot", "",
            true, true, false, false, false, false,
            "Limitazioni: La teoria non considera inclinazione carichi,",
            "inclinazione base fondazione, inclinazione estradosso terre.",
        ),
        MEYERHOF => (
            "Teoria: MEYERHOF (1963)",
            "qult=c'·Nc·sc·dc·ic+", "q'·Nq·sq·dq·iq+", "0.5·y·B'·Ny·sy·dy·iy",
            true, true, true, false, false,
            "qult=cu·Nc·sc·dc·ic+qtot", "",
            true, true, true, true, false, false,
            "Limitazioni: La teoria non considera inclinazione base fondazione,",
            "inclinazione estradosso terre.",
        ),
        BRINCH70 => (
            "Teoria: BRINCH HANSEN (1970)",
            "qult=c'·Nc·sc·dc·ic·bc·gc+", "q'·Nq·sq·dq·iq·bq·gq+", "0.5·y·B'·Ny·sy·dy·iy·by·gy",
            true, true, true, true, true,
            "qult=cu·Nc·(1+sc+dc-ic-bc-gc)+qtot", "",
            true, true, true, true, true, true,
            "", "",
        ),
        VESIC => (
            "Teoria: VESIC (1975)",
            "qult=c'·Nc·sc·dc·ic·bc·gc+", "q'·Nq·sq·dq·iq·bq·gq+", "0.5·y·B'·Ny·sy·dy·iy·by·gy",
            true, true, true, true, true,
            "qult=cu·Nc·sc·dc·ic·bc·gc+qtot", "-y·B'·sen(beta)",
            true, true, true, true, true, true,
            "", "",
        ),
        BRINCH61 => (
            "Teoria: HANSEN (1961)",
            "qult=c'·Nc·sc·dc·ic·bc·gc+", "q'·Nq·sq·dq·iq·bq·gq+", "0.5·y·B'·Ny·sy·dy·iy·by·gy",
            true, true, true, true, true,
            "qult=cu·Nc·sc·dc·ic·bc·gc+qtot", "-2·sin(b)·(1-0.4·B/L)",
            true, true, true, true, true, true,
            "", "",
        ),
        EC7 | EC7_2024 => (
            "Teoria: EC7-2004 (2004)",
            "qult=c'·Nc·sc·ic·bc+", "q'·Nq·sq·iq·bq+", "0.5·y·B'·Ny·sy·iy·by",
            true, false, true, true, false,
            "qult=cu·Nc·sc·ic·bc+qtot", "",
            true, true, false, true, true, false,
            "Limitazioni: La teoria non considera inclinazione estradosso terre",
            "",
        ),
        RICHARDS => (
            "Teoria: RICHARDS (1993)",
            "qult=c'·Nc+", "q'·Nq+", "0.5·y·B·Ny",
            false, false, false, false, false,
            "qult=cu·Nc+qtot", "",
            true, false, false, false, false, false,
            "Limitazioni: La teoria non considera inclinazione carichi,",
            "inclinazione base fondazione, inclinazione estradosso terre.",
        ),
        ROCCIA => (
            "Teoria: STAGG & ZIENKIEWICZ (1968)",
            "qult=c'·Nc·sc·dc·ic·bc·gc+", "q'·Nq·sq·dq·iq·bq·gq+", "0.5·y·B'·Ny·sy·dy·iy·by·gy",
            true, true, true, true, true,
            "", "",
            false, false, false, false, false, false,
            "", "",
        ),
        CUSTOM => (
            "Teoria: CUSTOM",
            "qult=c'·Nc·sc·dc·ic·bc·gc+", "q'·Nq·sq·dq·iq·bq·gq+", "0.5·y·B'·Ny·sy·dy·iy·by·gy",
            true, true, true, true, true,
            "", "",
            false, false, false, false, false, false,
            "", "",
        ),
        _ => (
            "Teoria: GREEK (EAK2000)",
            "qult=c'·Nc·sc·ic+", "q'·Nq·sq·iq+", "0.5·y·B'·Ny·sy·iy",
            true, false, true, false, false,
            "qult=cu·Nc·sc·ic+qtot", "",
            true, true, false, true, false, false,
            "Limitazioni: La teoria non considera inclinazione base fondazione,",
            "inclinazione estradosso terre.",
        ),
    };

    egui::Window::new("Simbologia e limitazioni teoria")
        .open(open)
        .resizable(false)
        .collapsible(false)
        .fixed_size([406.0, 336.0])
        .show(ctx, |ui| {
            let vis = ui.visuals_mut();
            vis.widgets.inactive.weak_bg_fill = Color32::from_rgb(242, 242, 242);
            vis.widgets.inactive.bg_stroke = border;

            ui.label(egui::RichText::new(titolo).color(maroon).small());
            ui.add_space(2.0);
            ui.horizontal(|ui| {
                ui.add_space(40.0);
                ui.label(egui::RichText::new("- condizioni drenate -").small());
                ui.add_space(78.0);
                ui.label(egui::RichText::new("- condizioni NON drenate -").small());
            });

            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                egui::Frame::none().fill(Color32::WHITE).stroke(border).inner_margin(6.0).show(ui, |ui| {
                    ui.vertical(|ui| {
                    ui.set_min_size(egui::vec2(180.0, 174.0));
                    ui.set_max_size(egui::vec2(180.0, 174.0));
                    ui.label(egui::RichText::new(cd1).color(navy).font(font_sm.clone()));
                    ui.horizontal(|ui| { ui.add_space(24.0); ui.label(egui::RichText::new(cd2).color(navy).font(font_sm.clone())); });
                    ui.horizontal(|ui| { ui.add_space(24.0); ui.label(egui::RichText::new(cd3).color(navy).font(font_sm.clone())); });
                    ui.add_space(4.0);
                    ui.label(egui::RichText::new("q'=pressione litostatica effettiva alla").italics().font(font_sm.clone()));
                    ui.label(egui::RichText::new("quota di appoggio della fondazione").italics().font(font_sm.clone()));
                    ui.label(egui::RichText::new("y: peso terreno sotto la fondazione").italics().font(font_sm.clone()));
                    ui.add_space(2.0);
                    if scd { ui.label(egui::RichText::new("sc, sq, sy: fattori di forma").font(font_sm.clone())); }
                    if dcd { ui.label(egui::RichText::new("dc, dq, dy: fattori di profondità").font(font_sm.clone())); }
                    if icd { ui.label(egui::RichText::new("ic, iq, iy: fattori inclin. carichi").font(font_sm.clone())); }
                    if bcd { ui.label(egui::RichText::new("bc, bq, by: fattori inclin. base fond.").font(font_sm.clone())); }
                    if gcd { ui.label(egui::RichText::new("gc, gq, gy: fattori inc. estrad. terre").font(font_sm.clone())); }
                    });
                });

                egui::Frame::none().fill(Color32::WHITE).stroke(border).inner_margin(6.0).show(ui, |ui| {
                    ui.vertical(|ui| {
                    ui.set_min_size(egui::vec2(180.0, 174.0));
                    ui.set_max_size(egui::vec2(180.0, 174.0));
                    if !nd1.is_empty() { ui.label(egui::RichText::new(nd1).color(navy).font(font_sm.clone())); }
                    if !nd2.is_empty() {
                        ui.horizontal(|ui| { ui.add_space(24.0); ui.label(egui::RichText::new(nd2).color(navy).font(font_sm.clone())); });
                    } else {
                        ui.add_space(15.0);
                    }
                    ui.add_space(30.0);
                    if has_nd {
                        ui.label(egui::RichText::new("qtot=pressione litostatica totale alla").italics().font(font_sm.clone()));
                        ui.label(egui::RichText::new("quota di appoggio della fondazione").italics().font(font_sm.clone()));
                        ui.label(egui::RichText::new("y: peso terreno sotto la fondazione").italics().font(font_sm.clone()));
                        ui.add_space(2.0);
                        if snd { ui.label(egui::RichText::new("sc, sq: fattori di forma").font(font_sm.clone())); }
                        if dnd { ui.label(egui::RichText::new("dc, dq: fattori di profondità").font(font_sm.clone())); }
                        if ind { ui.label(egui::RichText::new("ic, iq: fattori inclin. carichi").font(font_sm.clone())); }
                        if bnd { ui.label(egui::RichText::new("bc, bq: fattori inclin. base fond.").font(font_sm.clone())); }
                        if gnd { ui.label(egui::RichText::new("gc, gq: fattori inc. estrad. terre").font(font_sm.clone())); }
                    }
                    });
                });
            });

            ui.add_space(2.0);
            if !lim1.is_empty() { ui.label(egui::RichText::new(lim1).color(maroon).font(font_sm.clone())); }
            else { ui.add_space(14.0); }
            if !lim2.is_empty() {
                ui.horizontal(|ui| {
                    ui.add_space(54.0);
                    ui.label(egui::RichText::new(lim2).color(maroon).font(font_sm.clone()));
                });
            } else { ui.add_space(14.0); }

            ui.separator();
            egui::Frame::none().fill(Color32::WHITE).inner_margin(4.0).show(ui, |ui| {
                ui.set_width(384.0);
                ui.label(egui::RichText::new("Staziona con il mouse sulla tabella dei coefficienti nella schermata principale per visualizzare le formule di ogni singolo coefficiente").font(font_sm));
            });

            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.add_space(158.0);
                if ui.add_sized([75.0, 24.0], egui::Button::new(&crate::ui::language::tr("Chiudi"))).clicked() { chiudi = true; }
            });
        });

    if chiudi { *open = false; }
}
