// src/ui/dati_fond.rs
// Traduzione da DatiFond.cs e DatiFond.Designer.cs (ClientSize = 319 x 217 px)
// Mantiene l'aspetto, la logica di composizione/rotazione delle sollecitazioni e i commenti in italiano.

#![allow(non_snake_case)]

use eframe::egui;
use crate::models::{CaliffoProject, Sollecitazioni};
use crate::ui::generica::CarattGeoIdeali;
use crate::ui::language::tr;
use crate::ui::stampa_fisici::{show_stampa_fisici_dialog, StampaFisiciDialog, StampaFisiciResult};

pub enum DatiFondResult {
    None,
    Ok,
    Cancel,
}

/// Stato della finestra DatiFondDialog ("Dati per calcolo sollecitazioni")
#[derive(Debug, Clone)]
pub struct DatiFondDialog {
    // Qui le routines se occorre salvare con il nome corretto e scegliendo se stampante, PDF o Word    <<<<========
    /// Peso specifico materiale fondazione (nell'unità di misura corrente unita[4])
    pub peso_f_txt: String,
    /// Spessore fondazione (nell'unità di misura corrente unita[0])
    pub spess_txt: String,
    /// Sotto-finestra StampaFisiciDialog ("Stampa dati fondazione generica e forze")
    pub show_stampa_fisici: bool,
    pub stampa_fisici: StampaFisiciDialog,
    pub last_export_msg: String,
}

impl Default for DatiFondDialog {
    fn default() -> Self {
        Self {
            peso_f_txt: "0.000".to_string(),
            spess_txt: "0.000".to_string(),
            show_stampa_fisici: false,
            // Linea di sottolineatura sotto titoli tabella
            // Inserisci l'intestazione di pagina di default
            stampa_fisici: StampaFisiciDialog::with_title("Stampa dati fondazione generica e forze"),
            last_export_msg: String::new(),
        }
    }
}

impl DatiFondDialog {
    pub fn from_project(project: &CaliffoProject) -> Self {
        let u0 = &project.unita[0];
        let u4 = &project.unita[4];
        let d0 = u0.digit.max(0) as usize;
        let d4 = u4.digit.max(0) as usize;
        // Default tipico calcestruzzo armato 25 kN/m³ (= 0.000025 kN/cm³) se ancora a zero
        let peso_val = 0.000025_f64 * (u4.fattU as f64);
        let spess_val = 0.0_f64.max(0.0) * (u0.fattU as f64);
        Self {
            peso_f_txt: format!("{:.*}", d4, peso_val),
            spess_txt: format!("{:.*}", d0, spess_val),
            ..Default::default()
        }
    }

    /// Compone e ruota le sollecitazioni globali (statiche, sismiche, SLE) esattamente come nel C#
    pub fn calcola_sollecitazioni_globali(
        &self,
        project: &CaliffoProject,
        // Calcola le caratteristiche geometriche della sezione
        geo_id: &CarattGeoIdeali,
    ) -> (Sollecitazioni, Sollecitazioni, Sollecitazioni) {
        let f0 = (project.unita[0].fattU as f64).max(1e-12);
        let f4 = (project.unita[4].fattU as f64).max(1e-12);
        let pesof = self.peso_f_txt.trim().replace(',', ".").parse::<f64>().unwrap_or(0.0) / f4;
        let spess = self.spess_txt.trim().replace(',', ".").parse::<f64>().unwrap_or(0.0) / f0;

        let mut soll_st = Sollecitazioni::default();
        let mut soll_si = Sollecitazioni::default();
        let mut soll_sle = Sollecitazioni::default();

        let numpf = (project.gf.numpf.max(0) as usize).min(project.soll_stpf.len());
        for k in 0..numpf {
            // Determina le combinazioni globali statiche
            // Riga finale
            // Per prima cosa riga della tabella delle combinazioni statiche
            // Stampa contemporaneamente tabella statica e sismica
            soll_st.numsoll = soll_st.numsoll.max(project.soll_stpf[k].numsoll);
            // Ruota le combinazioni sismiche come la fondazione equivalente
            // Determina le combinazioni globali sismiche
            // Poi riga della tabella delle combinazioni sismiche
            // Intestazione della tabella delle combinazioni sismiche
            soll_si.numsoll = soll_si.numsoll.max(project.soll_sipf[k].numsoll);
            // Ruota le combinazioni di esercizio come la fondazione equivalente
            // Determina le combinazioni globali di esercizio
            // Quindi stampa tabella di esercizio
            // Stampa combinazioni di carico statiche e sismiche per singolo punto di forza
            soll_sle.numsoll = soll_sle.numsoll.max(project.soll_slepf[k].numsoll);
        }

        let area = geo_id.area as f64;
        let xg = geo_id.xg as f64;
        let yg = geo_id.yg as f64;

        let componi = |dest: &mut Sollecitazioni, sorgenti: &[Sollecitazioni]| {
            let n_comb = (dest.numsoll.max(0) as usize).min(dest.N.len());
            for j in 0..n_comb {
                let mut n_tot = pesof * area * spess;
                let mut mx_tot = 0.0_f64;
                let mut my_tot = 0.0_f64;
                let mut vx_tot = 0.0_f64;
                let mut vy_tot = 0.0_f64;

                for k in 0..numpf {
                    if j < sorgenti[k].N.len() && (sorgenti[k].numsoll as usize) > j {
                        let nj = sorgenti[k].N[j] as f64;
                        let mxj = sorgenti[k].Mx[j] as f64;
                        let myj = sorgenti[k].My[j] as f64;
                        let vxj = sorgenti[k].Vx[j] as f64;
                        let vyj = sorgenti[k].Vy[j] as f64;
                        let xpf = project.gf.xpf[k] as f64;
                        let ypf = project.gf.ypf[k] as f64;

                        n_tot += nj;
                        mx_tot += mxj + nj * (ypf - yg) + vyj * spess;
                        my_tot += myj + nj * (xpf - xg) + vxj * spess;
                        vx_tot += vxj;
                        vy_tot += vyj;
                    }
                }
                dest.N[j] = n_tot as f32;
                dest.Mx[j] = mx_tot as f32;
                dest.My[j] = my_tot as f32;
                dest.Vx[j] = vx_tot as f32;
                dest.Vy[j] = vy_tot as f32;
            }
        };

        componi(&mut soll_st, &project.soll_stpf);
        componi(&mut soll_si, &project.soll_sipf);
        componi(&mut soll_sle, &project.soll_slepf);

        // Ruota le combinazioni statiche come la fondazione equivalente
        // Ruota le combinazioni secondo gli assi principali della fondazione (alfa - pi/2)
        let ang = (geo_id.alfa as f64) - std::f64::consts::FRAC_PI_2;
        let (s, c) = ang.sin_cos();
        let ruota = |dest: &mut Sollecitazioni| {
            let n_comb = (dest.numsoll.max(0) as usize).min(dest.N.len());
            for k in 0..n_comb {
                let mx = (dest.Mx[k] as f64) * c + (dest.My[k] as f64) * s;
                let my = -(dest.Mx[k] as f64) * s + (dest.My[k] as f64) * c;
                dest.Mx[k] = mx as f32;
                dest.My[k] = my as f32;
                let vx = (dest.Vx[k] as f64) * c + (dest.Vy[k] as f64) * s;
                let vy = -(dest.Vx[k] as f64) * s + (dest.Vy[k] as f64) * c;
                dest.Vx[k] = vx as f32;
                dest.Vy[k] = vy as f32;
            }
        };
        ruota(&mut soll_st);
        ruota(&mut soll_si);
        ruota(&mut soll_sle);

        // E per finire stampa le sollecitazioni globali ruotate secondo gli assi principali della fondazione
        // Continua con la stampa della tabella delle composizioni di tutte le singole combinazioni
        // Determina il numero sollecitazioni globali
        (soll_st, soll_si, soll_sle)
    }

    pub fn apply_to_project(&self, project: &mut CaliffoProject, geo_id: &CarattGeoIdeali) {
        let (st, si, sle) = self.calcola_sollecitazioni_globali(project, geo_id);
        if st.numsoll > 0 { project.soll_st = st; }
        if si.numsoll > 0 { project.soll_si = si; }
        if sle.numsoll > 0 { project.soll_sle = sle; }
    }
}

/// Disegna la finestra "Dati per calcolo sollecitazioni" (ClientSize = 319 x 217 px)
pub fn show_dati_fond_dialog(
    ctx: &egui::Context,
    open: &mut bool,
    state: &mut DatiFondDialog,
    project: &CaliffoProject,
    geo_id: &CarattGeoIdeali,
) -> DatiFondResult {
    if !*open {
        return DatiFondResult::None;
    }

    let mut result = DatiFondResult::None;
    let mut window_open = *open;

    let win_frame = egui::Frame::window(&ctx.style())
        .fill(egui::Color32::from_rgb(240, 240, 240))
        .stroke(egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(120, 120, 120)));

    let beige = egui::Color32::from_rgb(245, 245, 220);
    let maroon = egui::Color32::from_rgb(128, 0, 0);

    egui::Window::new("Dati per calcolo sollecitazioni")
        .open(&mut window_open)
        .frame(win_frame)
        .collapsible(false)
        .resizable(false)
        .movable(true)
        .constrain(true)
        .default_pos([340.0, 220.0])
        .fixed_size([325.0, 232.0])
        .show(ctx, |ui| {
            // label1 + PesoF
            ui.horizontal(|ui| {
                ui.label(format!("Peso specifico materiale fondazione ({}):", project.unita[4].descr));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.add_sized([75.0, 20.0], egui::TextEdit::singleline(&mut state.peso_f_txt).horizontal_align(egui::Align::RIGHT));
                });
            });

            // panel2: BackColor = Beige, ForeColor = Maroon
            egui::Frame::none()
                .fill(beige)
                .stroke(egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(160, 160, 160)))
                .inner_margin(4.0)
                .show(ui, |ui| {
                    ui.set_min_width(305.0);
                    ui.label(
                        egui::RichText::new("Con questo dato è possibile determinare il peso complessivo della fondazione. Tale peso viene sommato a tutti i valori di sforzo normale dei singoli punti di applicazione.")
                            .small()
                            .color(maroon),
                    );
                });

            ui.add_space(4.0);

            // label2 + Spess
            ui.horizontal(|ui| {
                ui.label(format!("Spessore fondazione ({}):", project.unita[0].descr));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.add_sized([75.0, 20.0], egui::TextEdit::singleline(&mut state.spess_txt).horizontal_align(egui::Align::RIGHT));
                });
            });

            // panel1: BackColor = Beige, ForeColor = Maroon
            egui::Frame::none()
                .fill(beige)
                .stroke(egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(160, 160, 160)))
                .inner_margin(4.0)
                .show(ui, |ui| {
                    ui.set_min_width(305.0);
                    ui.label(
                        // Stampa punti di applicazione forze
                        egui::RichText::new("Con questo dato è possibile determinare il peso complessivo della fondazione. Inoltre, visto che i carichi dei punti di applicazione forza sono applicati all'estradosso della fondazione è possibile incrementare i momenti flettenti all'intradosso della fondazione considerando anche il 'trasporto' dei tagli.")
                            .small()
                            .color(maroon),
                    );
                });

            ui.add_space(6.0);

            // button3 ("Stampa elaborazioni"), button1 ("OK"), button2 ("Annulla")
            ui.horizontal(|ui| {
                if ui.add_sized([122.0, 23.0], egui::Button::new("Stampa elaborazioni")).clicked() {
                    state.stampa_fisici = StampaFisiciDialog::with_title("Stampa dati fondazione generica e forze");
                    state.show_stampa_fisici = true;
                }
                ui.add_space(24.0);
                if ui.add_sized([75.0, 23.0], egui::Button::new("OK")).clicked() {
                    result = DatiFondResult::Ok;
                }
                ui.add_space(4.0);
                if ui.add_sized([75.0, 23.0], egui::Button::new(tr("Annulla"))).clicked() {
                    result = DatiFondResult::Cancel;
                }
            });
        });

    if state.show_stampa_fisici {
        let mut s_open = state.show_stampa_fisici;
        match show_stampa_fisici_dialog(ctx, &mut s_open, &mut state.stampa_fisici) {
            StampaFisiciResult::Ok => {
                state.show_stampa_fisici = false;
                if let Some(path) = rfd::FileDialog::new()
                    .set_file_name("Dati_fondazione_generica.txt")
                    .save_file()
                {
                    let (st, si, sle) = state.calcola_sollecitazioni_globali(project, geo_id);
                    let mut out = String::new();
                    if !state.stampa_fisici.didasc.trim().is_empty() {
                        out.push_str(&format!("{}\n\n", state.stampa_fisici.didasc.trim()));
                    }
                    // Stampa la tabella delle caratteristiche geometriche della sezione
                    // INIZIA STAMPA NUMERICA
                    // Stampa geometria poligoni
                    out.push_str("=== TABELLA COORDINATE POLIGONO FONDAZIONE ===\n");
                    let u0 = &project.unita[0];
                    let d0 = u0.digit.max(0) as usize;
                    for k in 0..(project.gf.numv.max(0) as usize).min(100) {
                        out.push_str(&format!("V{:<3} x={:.*} {}   y={:.*} {}\n", k + 1, d0, project.gf.x[k] * u0.fattU, u0.descr, d0, project.gf.y[k] * u0.fattU, u0.descr));
                    }
                    out.push_str(&format!("\nBaricentro: xg={:.*} {}, yg={:.*} {} | Area={:.2} cm² | Alfa={:.5} rad\n", d0, geo_id.xg * u0.fattU, u0.descr, d0, geo_id.yg * u0.fattU, u0.descr, geo_id.area, geo_id.alfa));
                    out.push_str(&format!("Beff={:.*} {}, Leff={:.*} {}\n", d0, geo_id.beff * u0.fattU, u0.descr, d0, geo_id.leff * u0.fattU, u0.descr));
                    out.push_str(&format!("\nCombinazioni globali ruotate: Statiche={}, Sismiche={}, SLE={}\n", st.numsoll, si.numsoll, sle.numsoll));
                    let _ = std::fs::write(&path, out);
                    state.last_export_msg = format!("Esportato: {}", path.display());
                }
            }
            StampaFisiciResult::Cancel => state.show_stampa_fisici = false,
            StampaFisiciResult::None => state.show_stampa_fisici = s_open,
        }
    }

    if matches!(result, DatiFondResult::None) && !state.show_stampa_fisici {
        if ctx.input(|i| i.key_pressed(egui::Key::Enter)) {
            result = DatiFondResult::Ok;
        } else if ctx.input(|i| i.key_pressed(egui::Key::Escape)) || !window_open {
            result = DatiFondResult::Cancel;
        }
    }

    *open = window_open;
    result
}
