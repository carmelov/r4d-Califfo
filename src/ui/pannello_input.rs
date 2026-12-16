// src/ui/pannello_input.rs
// Pannelli di input (teorie, geometria, strati terreno, strato equivalente, falda)

use eframe::egui;
use crate::constants;
use crate::ui::app::{CaliffoApp, califfo_colors, menu_item_icon, menu_item_noicon};
use crate::ui::sisma_dm2008::SismaDM2008Dialog;

impl CaliffoApp {
    pub(crate) fn theory_panel(&mut self, ui: &mut egui::Ui) {
        egui::Frame::none()
            .fill(califfo_colors::BG_TEORIA)
            .stroke(egui::Stroke::new(1.0_f32, califfo_colors::BORDER))
            .inner_margin(6.0)
            .show(ui, |ui| {
                ui.set_width(652.0);
                // Titoli teorie di base
                ui.label(egui::RichText::new(&self.translator.tr("Teoria statica di base")).strong());

                egui::Grid::new("teorie_grid")
                    .num_columns(5)
                    .min_col_width(112.0)
                    .spacing([4.0, 2.0])
                    .show(ui, |ui| {
                        for &(idx, lbl) in &[(0usize, "Terzaghi '43"), (3, "Brinch Hansen '70"), (5, "EC7-2004"), (10, "EC7 (2024) [2a gen]"), (7, &self.translator.tr("Roccia"))] {
                            if idx == 7 {
                                ui.horizontal(|ui| {
                                    if ui.radio(self.project.gf.teoria == 7, lbl).clicked() {
                                        self.project.gf.teoria = 7;
                                        self.selected_theory = 7;
                                        self.dirty = true;
                                    }
                                    if self.project.gf.teoria == constants::ROCCIA {
                                        ui.label("RQD:");
                                        if ui.add(egui::DragValue::new(&mut self.project.gf.rdq).speed(0.01).range(0.0..=1.0).fixed_decimals(2)).changed() {
                                            self.dirty = true;
                                        }
                                    }
                                });
                            } else if ui.radio(self.project.gf.teoria == idx as i32, lbl).clicked() {
                                self.project.gf.teoria = idx as i32;
                                self.selected_theory = idx;
                                self.dirty = true;
                            }
                        }
                        ui.end_row();

                        for &(idx, lbl) in &[(1usize, "Meyerhof '63"), (4, "Vesic '75"), (6, "Richards '93"), (9, "Greek (EAK2000)"), (8, "Custom")] {
                            if ui.radio(self.project.gf.teoria == idx as i32, lbl).clicked() {
                                self.project.gf.teoria = idx as i32;
                                self.selected_theory = idx;
                                self.dirty = true;
                            }
                        }
                        ui.end_row();
                    });

                let ny_names = [
                    "Standard", "Chen (1975)", "Michalowski (1997)", "Hjiaj & altri (2005)",
                    "Loukidis & Salgado (2010)", "Poulos & altri (2001)", "Spangler & Handy (1982)",
                    "Feda (1961)", "Krizek (1965)", "Ingra & Baecher (L/B=6)", "Ingra & Baecher (L/B=1)",
                    "Zhu & altri - Terzaghi", "Zhu & altri - altre teorie", "Zhu & altri - criterio minimo",
                    "Martin (2005)", "Kunbhojkar (1993)", "Terzaghi (1943)", "Brinch Hansen (1961)",
                    "Meyerhof (1963)", "Brinch Hansen (1970)", "Vesic (1975)", "EC7-2004", "EC7 (2024) [2a gen]",
                ];
                let cur_ny = (self.project.gf.ennegamma as usize).min(ny_names.len() - 1);
                ui.horizontal(|ui| {
                    ui.add_sized([112.0, 20.0], egui::Label::new(&self.translator.tr("Sub-teoria per Ny:")));
                    egui::ComboBox::from_id_salt("subteoria_ny")
                        .selected_text(ny_names[cur_ny])
                        .width(195.0)
                        .show_ui(ui, |ui| {
                            for (i, &name) in ny_names.iter().enumerate() {
                                if ui.selectable_label(cur_ny == i, name).clicked() {
                                    self.project.gf.ennegamma = i as i32;
                                    self.dirty = true;
                                }
                            }
                        });
                    ui.add_space(28.0);
                    // FINESTRA DELLE LIMITAZIONI TEORIE //
                    if ui.add_sized([92.0, 22.0], egui::Button::new(&self.translator.tr("Limitazioni"))).on_hover_text("Visualizza formula completa e limitazioni della teoria selezionata").clicked() {
                        self.show_simbologia_window = true;
                    }
                });
                if ui.checkbox(&mut self.sismiche_attive, &self.translator.tr("Considera combinazioni sismiche per qlim, con:")).changed() {
                    if !self.sismiche_attive { self.project.gf.sisma = 0; }
                    else if self.project.gf.sisma == 0 { self.project.gf.sisma = 1; }
                    self.dirty = true;
                }

                ui.add_enabled_ui(self.sismiche_attive, |ui| {
                    egui::Frame::none().stroke(egui::Stroke::new(1.0_f32, califfo_colors::BORDER)).inner_margin(4.0).show(ui, |ui| {
                        ui.set_width(636.0);
                        ui.horizontal(|ui| {
                            let is_pseudo = self.sismiche_attive && self.project.gf.sisma == 1 && self.project.gf.trsisma == 0;
                            if ui.radio(is_pseudo, &self.translator.tr("Soltanto Teoria di base")).clicked() {
                                self.project.gf.sisma = 1; self.project.gf.trsisma = 0; self.dirty = true;
                            }
                            ui.label(format!("khi={:.3}-khk={:.3}-kv=±{:.3}", self.project.gf.sis.khi, self.project.gf.sis.khk, self.project.gf.sis.kv.abs()));
                        });
                        ui.horizontal(|ui| {
                            ui.label(&self.translator.tr("Oltre alla teoria di base includi l'effetto cinematico con:"));
                            ui.add_space(24.0);
                            // Stampa i dati sismici se ci sono
                            if ui.add_sized([88.0, 20.0], egui::Button::new(&self.translator.tr("Dati sismici"))).on_hover_text("Calcola khk, khi e kv secondo NTC 2018 dal reticolo INGV").clicked() {
                                self.sisma_dialog = SismaDM2008Dialog::from_sis(&self.project.gf.sis);
                                self.show_sisma_window = true;
                            }
                        });
                        if self.show_dati_sismici {
                            ui.horizontal(|ui| {
                                ui.label("khk:");
                                if ui.add(egui::DragValue::new(&mut self.project.gf.sis.khk).speed(0.005).range(0.0..=1.0).fixed_decimals(3)).changed() { self.dirty = true; }
                                ui.label("kv:");
                                if ui.add(egui::DragValue::new(&mut self.project.gf.sis.kv).speed(0.005).range(0.0..=1.0).fixed_decimals(3)).changed() { self.dirty = true; }
                                ui.label("khi:");
                                if ui.add(egui::DragValue::new(&mut self.project.gf.sis.khi).speed(0.005).range(0.0..=1.0).fixed_decimals(3)).changed() { self.dirty = true; }
                            });
                        }
                        let cin_en = self.sismiche_attive && self.project.gf.sisma != 2;
                        egui::Grid::new("cin_grid").num_columns(3).min_col_width(142.0).show(ui, |ui| {
                            for &(code, lbl) in &[(1, "Maugeri & Novità"), (2, "Paolucci & Pecker"), (3, "Cascone & Altri")] {
                                let sel = cin_en && self.project.gf.sisma == 1 && self.project.gf.trsisma == code;
                                let rb = ui.add_enabled(cin_en, egui::RadioButton::new(sel, lbl));
                                if lbl.contains("Cascone") { rb.clone().on_hover_text("Teoria valida solamente per le sabbie"); }
                                if rb.clicked() {
                                    self.project.gf.sisma = 1; self.project.gf.trsisma = code; self.dirty = true;
                                }
                            }
                            ui.end_row();
                        });
                        let mut glob = self.project.gf.sisma == 2;
                        // Attenzione B=base vera della fondazione
                        if ui.checkbox(&mut glob, &self.translator.tr("In alternativa applica Teorie globali (effetti inerziali e cinematici)")).changed() {
                            self.project.gf.sisma = if glob { 2 } else { 1 };
                            self.project.gf.trsisma = 0;
                            self.dirty = true;
                        }
                        ui.add_enabled_ui(self.sismiche_attive && self.project.gf.sisma == 2, |ui| {
                            egui::Frame::none().stroke(egui::Stroke::new(1.0_f32, califfo_colors::BORDER)).inner_margin(4.0).show(ui, |ui| {
                                ui.set_width(620.0);
                                egui::Grid::new("glob_grid").num_columns(3).min_col_width(142.0).show(ui, |ui| {
                                    for &(code, lbl) in &[(0, "Maugeri & Novità"), (1, "Paolucci & Pecker"), (3, &self.translator.tr("Cascone & altri"))] {
                                        let sel = self.sismiche_attive && self.project.gf.sisma == 2 && self.project.gf.trsisma == code;
                                        let rb = ui.radio(sel, lbl);
                                        if code == 1 || code == 3 { rb.clone().on_hover_text("Teoria valida solamente per le sabbie"); }
                                        if rb.clicked() {
                                            self.project.gf.trsisma = code; self.dirty = true;
                                        }
                                    }
                                    ui.end_row();
                                    for &(code, lbl) in &[(2, "Budhu & Al-Karni"), (4, &self.translator.tr("Richards & altri"))] {
                                        let sel = self.sismiche_attive && self.project.gf.sisma == 2 && self.project.gf.trsisma == code;
                                        let rb = ui.radio(sel, lbl);
                                        if code == 1 || code == 3 { rb.clone().on_hover_text("Teoria valida solamente per le sabbie"); }
                                        if rb.clicked() {
                                            self.project.gf.trsisma = code; self.dirty = true;
                                        }
                                    }
                                    ui.end_row();
                                });
                            });
                        });
                    });
                });

                let formula = if !self.project.gf.drenata {
                    match self.project.gf.teoria {
                        0 => "qlim=c'·Nc·sc+q'·Nq+0.5·γ2·B·Ny·sy",
                        1 => "qlim=c'·Nc·sc·dc·ic+q'·Nq·sq·dq·iq+0.5·γ2·B'·Ny·sy·dy·iy",
                        5 => "qlim=c'·Nc·sc·ic·bc+q'·Nq·sq·iq·bq+0.5·γ2·B'·Ny·sy·iy·by",
                        10 => "qlim=c'·Nc·sc·dc·ic·bc+q'·Nq·sq·dq·iq·bq+0.5·γ2·B'·Ny·sy·dy·iy·by",
                        6 => "qlim=c'·Nc+q·Nq+0.5·γ2·B·Ny",
                        9 => "qlim=c'·Nc·sc·ic+q'·Nq·sq·iq+0.5·γ2·B'·Ny·sy·iy",
                        _ => "qlim=c'·Nc·sc·dc·ic·bc·gc+q'·Nq·sq·dq·iq·bq·gq+0.5·γ2·B'·Ny·sy·dy·iy·by·gy",
                    }
                } else {
                    match self.project.gf.teoria {
                        0 => "qlim=cu·Nc·sc+qtot",
                        1 => "qlim=cu·Nc·sc·dc·ic+qtot",
                        3 => "qlim=cu·Nc·(1+sc+dc-ic-bc-gc)+qtot",
                        4 => "qlim=cu·Nc·sc·dc·ic·bc·gc+qtot-γ2·B'·sen(β)",
                        5 => "qlim=cu·Nc·sc·ic·bc+qtot",
                        10 => "qlim=cu·Nc·sc·dc·ic·bc+qtot",
                        6 => "qlim=cu·Nc+qtot",
                        9 => "qlim=cu·Nc·sc·ic+qtot",
                        _ => "qlim=cu·Nc·sc·dc·ic·bc·gc+qtot",
                    }
                };
                ui.label(egui::RichText::new(formula).strong().color(califfo_colors::FORMULA_NAVY));
            });
    }

    pub(crate) fn geometry_panel(&mut self, ui: &mut egui::Ui) {
        let (fl, dl, digl) = self.get_u(0);
        let (fs, ds, digs) = self.get_u(3);
        let t = self.project.gf.teoria;
        let has_ab = !matches!(t, 0 | 1 | 6 | 9);
        let has_ap = !matches!(t, 0 | 1 | 5 | 6 | 9);
        let font = egui::FontId::proportional(11.5);

        egui::Frame::none()
            .stroke(egui::Stroke::new(1.0_f32, califfo_colors::BORDER))
            .inner_margin(6.0)
            .show(ui, |ui| {
                ui.set_min_size(egui::vec2(314.0, 86.0));
                // Dimensioni fondazione
                // Geometria fondazione
                ui.label(egui::RichText::new(&self.translator.tr("Geometria fondazione-terreno")).strong());
                egui::Grid::new("geom_grid")
                    .num_columns(4)
                    .min_col_width(10.0)
                    .spacing([4.0, 4.0])
                    .show(ui, |ui| {
                        // Riga 1: Base [B] | Lunghezza [L]
                        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                            ui.set_width(94.0);
                            ui.label(format!("Base [B] ({}):", dl)).on_hover_text("Lato minore della fondazione (direzione Y)");
                        });
                        let mut b_txt = format!("{:.*}", digl, (self.project.gf.Bfond as f64) * fl);
                        if ui.add_sized([48.0, 18.0], egui::TextEdit::singleline(&mut b_txt).horizontal_align(egui::Align::RIGHT).font(font.clone())).changed() {
                            if let Ok(v) = b_txt.replace(',', ".").parse::<f64>() {
                                self.project.gf.Bfond = ((v / fl) as f32).clamp(0.01, 10000.0);
                                self.dirty = true;
                            }
                        }

                        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                            ui.set_width(98.0);
                            ui.label(format!("Lunghezza [L] ({}):", dl)).on_hover_text("Lato maggiore della fondazione (direzione X, B ≤ L)");
                        });
                        let mut l_txt = format!("{:.*}", digl, (self.project.gf.Lfond as f64) * fl);
                        if ui.add_sized([48.0, 18.0], egui::TextEdit::singleline(&mut l_txt).horizontal_align(egui::Align::RIGHT).font(font.clone())).changed() {
                            if let Ok(v) = l_txt.replace(',', ".").parse::<f64>() {
                                self.project.gf.Lfond = ((v / fl) as f32).clamp(0.01, 100000.0);
                                self.dirty = true;
                            }
                        }
                        ui.end_row();

                        // Riga 2: Approfondimento [D] | Incl. base [a]
                        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                            ui.set_width(94.0);
                            ui.label(format!("Approfondimento [D] ({}):", dl)).on_hover_text("Profondità del piano di posa dal piano campagna");
                        });
                        let mut d_txt = format!("{:.*}", digl, (self.project.gf.Hfond as f64) * fl);
                        if ui.add_sized([48.0, 18.0], egui::TextEdit::singleline(&mut d_txt).horizontal_align(egui::Align::RIGHT).font(font.clone())).changed() {
                            if let Ok(v) = d_txt.replace(',', ".").parse::<f64>() {
                                self.project.gf.Hfond = ((v / fl) as f32).clamp(0.0, 5000.0);
                                self.dirty = true;
                            }
                        }

                        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                            ui.set_width(98.0);
                            // Linee di sottolineatura finale
                            ui.add_enabled(has_ab, egui::Label::new("Incl. base [a] (deg):")).on_hover_text("Inclinazione della base della fondazione sull'orizzontale");
                        });
                        let mut ab_txt = format!("{:.1}", self.project.gf.alfab);
                        if ui.add_enabled(has_ab, egui::TextEdit::singleline(&mut ab_txt).desired_width(48.0).horizontal_align(egui::Align::RIGHT).font(font.clone())).changed() {
                            if let Ok(v) = ab_txt.replace(',', ".").parse::<f32>() {
                                self.project.gf.alfab = v.clamp(-45.0, 45.0);
                                self.dirty = true;
                            }
                        }
                        ui.end_row();

                        // Riga 3: Incl. pendio [b] | Perm [q0]
                        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                            ui.set_width(94.0);
                            // ex FormMouseMove del cpp
                            ui.add_enabled(has_ap, egui::Label::new("Incl. pendio [b] (deg):")).on_hover_text("Inclinazione del piano campagna / estradosso terre");
                        });
                        let mut ap_txt = format!("{:.1}", self.project.gf.alfap);
                        if ui.add_enabled(has_ap, egui::TextEdit::singleline(&mut ap_txt).desired_width(48.0).horizontal_align(egui::Align::RIGHT).font(font.clone())).changed() {
                            if let Ok(v) = ap_txt.replace(',', ".").parse::<f32>() {
                                self.project.gf.alfap = v.clamp(-45.0, 45.0);
                                self.dirty = true;
                            }
                        }

                        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                            ui.set_width(98.0);
                            ui.label(format!("Perm [q0] ({}):", ds)).on_hover_text("Sovraccarico permanente agente sul piano campagna");
                        });
                        let mut q0_txt = format!("{:.*}", digs, (self.project.gf.q0 as f64) * fs);
                        if ui.add_sized([48.0, 18.0], egui::TextEdit::singleline(&mut q0_txt).horizontal_align(egui::Align::RIGHT).font(font)).changed() {
                            if let Ok(v) = q0_txt.replace(',', ".").parse::<f64>() {
                                self.project.gf.q0 = ((v / fs) as f32).clamp(0.0, 100000.0);
                                self.dirty = true;
                            }
                        }
                        ui.end_row();
                        if self.project.gf.teoria == constants::ROCCIA {
                            ui.horizontal(|ui| {
                                ui.label("RQD:");
                                if ui.add(egui::DragValue::new(&mut self.project.gf.rdq).speed(0.01).range(0.0..=1.0).fixed_decimals(2)).changed() {
                                    self.dirty = true;
                                }
                            });
                            ui.end_row();
                        }
                    });
            });
    }

    pub(crate) fn operations_panel(&mut self, ui: &mut egui::Ui) {
        egui::Frame::none()
            .fill(califfo_colors::BG_RISULTATI)
            .stroke(egui::Stroke::new(1.0_f32, califfo_colors::BORDER))
            .inner_margin(6.0)
            .show(ui, |ui| {
                ui.set_width(302.0);
                ui.set_min_size(egui::vec2(302.0, 86.0));
                // Risultati
                ui.label(egui::RichText::new("Operazioni sui risultati").strong());
                ui.add_space(18.0);
                ui.horizontal(|ui| {
                    if ui.button(&self.translator.tr("Dettaglio superficie rottura")).on_hover_text("Visualizza coordinate ed estensione del bulbo di rottura").clicked() {
                        self.show_superficie_rottura_window = true;
                    }
                    if ui.button(&self.translator.tr("Copia grafico")).on_hover_text("Copia lo schema grafico della sezione negli appunti").clicked() {
                        self.status_msg = "Grafico copiato negli appunti".into();
                    }
                });
                ui.add_space(4.0);
                if ui.button("Tabella combinazioni (SLU/SLV/SLE)...").on_hover_text("Visualizza e copia per Excel dimensioni reagenti, portanza e cedimenti per tutte le combinazioni").clicked() {
                    self.show_tabella_combinazioni_window = true;
                }
            });
    }

    pub(crate) fn soil_panel(&mut self, ui: &mut egui::Ui) {
        let (fl, dl, digl) = self.get_u(0);
        let (fs, ds, digs) = self.get_u(3);
        let (fv, dv, digv) = self.get_u(4);

        // Tabella con parametri geotecnici terreno
        ui.horizontal_wrapped(|ui| {
            ui.label(egui::RichText::new(&self.translator.tr("Parametri caratteristici terreno (premi INVIO per confermare i dati)")).small());
            ui.separator();
            if ui.small_button("Es ← da Eed").on_hover_text("Calcola Es = Eed · (1+ν)(1-2ν)/(1-ν) per tutti gli strati").clicked() {
                for k in 0..5 {
                    let nu = (self.project.gf.str.ni[k] as f64).clamp(0.0, 0.49);
                    let eed = self.project.gf.str.Eed[k] as f64;
                    if eed > 0.0 {
                        self.project.gf.str.Es[k] = (eed * (1.0 + nu) * (1.0 - 2.0 * nu) / (1.0 - nu)) as f32;
                    }
                }
                self.dirty = true;
            }
            if ui.small_button("Eed ← da Es").on_hover_text("Formula inversa: calcola Eed = Es · (1-ν)/((1+ν)(1-2ν)) per tutti gli strati").clicked() {
                for k in 0..5 {
                    let nu = (self.project.gf.str.ni[k] as f64).clamp(0.0, 0.49);
                    let es = self.project.gf.str.Es[k] as f64;
                    let den = (1.0 + nu) * (1.0 - 2.0 * nu);
                    if es > 0.0 && den > 1e-6 {
                        self.project.gf.str.Eed[k] = (es * (1.0 - nu) / den) as f32;
                    }
                }
                self.dirty = true;
            }
        });
        let col_w_str = 44.0_f32;
        let col_w = 56.0_f32;
        let font_small = egui::FontId::proportional(11.0);

        egui::Grid::new("soil_and_eq_grid").num_columns(11).spacing([2.0, 2.0]).show(ui, |ui| {
            let hdr = |ui: &mut egui::Ui, text: &str, tip: &str, w: f32| {
                let r = egui::Frame::none().fill(califfo_colors::HEADER_BEIGE).inner_margin(2.0).show(ui, |ui| {
                    ui.add_sized([w - 4.0, 16.0], egui::Label::new(egui::RichText::new(text).color(califfo_colors::TEXT).font(font_small.clone()).strong()));
                });
                if !tip.is_empty() { r.response.interact(egui::Sense::hover()).on_hover_text(tip); }
            };
            hdr(ui, "Str.", "Numero dello strato (dall'alto verso il basso)", col_w_str);
            hdr(ui, &format!("ynat ({})", dv), "Peso dell'unità di volume naturale", col_w);
            hdr(ui, &format!("ysat ({})", dv), "Peso dell'unità di volume saturo (sotto falda)", col_w);
            hdr(ui, "fi (deg)", "Angolo di resistenza al taglio caratteristico φ'k", col_w);
            hdr(ui, &format!("c' ({})", ds), "Coesione efficace caratteristica c'k (condizioni drenate)", col_w);
            // Fattori generali Ay
            // Eventuali fattori per sisma ey
            // Eventuali fattori di punzonamento py
            // Fattori generali Aq
            // Eventuali fattori per sisma eq
            // Eventuali fattori di punzonamento pq
            hdr(ui, &format!("cu ({})", ds), "Coesione non drenata caratteristica cuk (condizioni non drenate)", col_w);
            hdr(ui, &format!("Hstr ({})", dl), "Spessore dello strato", col_w);
            hdr(ui, &format!("Eed ({})", ds), "Modulo edometrico del terreno", col_w);
            hdr(ui, &format!("Es ({})", ds), "Modulo elastico drenato Es del terreno", col_w);
            hdr(ui, "ν", "Coefficiente di Poisson del terreno (0.00 - 0.49)", col_w);
            hdr(ui, "Dr", "Densità relativa (0.00 - 1.00) per riduzione punzonamento sabbie", col_w);
            ui.end_row();

            let mut soil_action: Option<(usize, usize)> = None;
            let focus_req_id = ui.make_persistent_id("soil_focus_next");
            let mut soil_focus_next: Option<usize> = ui.data_mut(|d| d.get_temp::<usize>(focus_req_id));
            if soil_focus_next.is_some() {
                ui.data_mut(|d| d.remove::<usize>(focus_req_id));
            }
            for i in 0..5 {
                let r_hdr = egui::Frame::none().fill(califfo_colors::HEADER_BEIGE).inner_margin(2.0).show(ui, |ui| {
                    ui.add_sized([col_w_str - 4.0, 16.0], egui::Label::new(egui::RichText::new(format!("{}", i + 1)).font(font_small.clone()).strong()));
                });
                let attach_soil_ctx = |resp: egui::Response, row_idx: usize, act: &mut Option<(usize, usize)>| {
                    let resp = resp.on_hover_text("Click con altro pulsante del mouse per menù contestuale");
                    resp.context_menu(|ui| {
                        // FINESTRA DEI CARICHI //
                        // FinPrinc->GroupBox8->Text=buffer; // Perché modificato direttamente in CombattivaChange()
                        if menu_item_icon(ui, "Azzera intera tabella", "CaliffoPrinc__Azzeratabella1.Image.png", include_bytes!("../../assets/csharp_icons/CaliffoPrinc__Azzeratabella1.Image.png"), true) { *act = Some((0, row_idx)); ui.close_menu(); }
                        if menu_item_icon(ui, "Inserisce strato prima del cursore", "CaliffoPrinc__Inseriscerigaprimadelcursore1.Image.png", include_bytes!("../../assets/csharp_icons/CaliffoPrinc__Inseriscerigaprimadelcursore1.Image.png"), true) { *act = Some((1, row_idx)); ui.close_menu(); }
                        if menu_item_icon(ui, "Copia strato sopra il cursore", "CaliffoPrinc__Copiarigasoprailcursore1.Image.png", include_bytes!("../../assets/csharp_icons/CaliffoPrinc__Copiarigasoprailcursore1.Image.png"), row_idx > 0) { *act = Some((2, row_idx)); ui.close_menu(); }
                        if menu_item_icon(ui, "Cancella strato del cursore", "CaliffoPrinc__Cancellarigadelcursore1.Image.png", include_bytes!("../../assets/csharp_icons/CaliffoPrinc__Cancellarigadelcursore1.Image.png"), true) { *act = Some((3, row_idx)); ui.close_menu(); }
                        ui.separator();
                        if menu_item_noicon(ui, "Copia tabella negli appunti", true) { *act = Some((4, row_idx)); ui.close_menu(); }
                        if menu_item_noicon(ui, "Incolla da Excel / clipboard", true) { *act = Some((5, row_idx)); ui.close_menu(); }
                    });
                };
                attach_soil_ctx(r_hdr.response.interact(egui::Sense::click()), i, &mut soil_action);

                macro_rules! cell_f {
                    ($val:expr, $fatt:expr, $dig:expr, $min:expr, $max:expr, $cid:expr) => {{
                        let cell_linear_idx = i * 10 + $cid;
                        let id = ui.make_persistent_id(format!("soil_{}_{}", i, $cid));
                        if soil_focus_next == Some(cell_linear_idx) {
                            ui.memory_mut(|m| m.request_focus(id));
                            soil_focus_next = None;
                        }
                        let mut txt = ui.data_mut(|d| d.get_temp::<String>(id))
                            .unwrap_or_else(|| format!("{:.*}", $dig, (*$val as f64) * $fatt));
                        let resp = ui.add_sized(
                            [col_w, 17.0],
                            egui::TextEdit::singleline(&mut txt)
                                .id(id)
                                .horizontal_align(egui::Align::RIGHT)
                                .font(font_small.clone()),
                        );
                        if resp.gained_focus() {
                            if let Some(mut state) = egui::TextEdit::load_state(ui.ctx(), id) {
                                let ccursor = egui::text::CCursor::new(txt.chars().count());
                                state.cursor.set_char_range(Some(egui::text::CCursorRange::two(
                                    egui::text::CCursor::new(0),
                                    ccursor,
                                )));
                                state.store(ui.ctx(), id);
                            }
                        }
                        if resp.has_focus() {
                            ui.data_mut(|d| d.insert_temp(id, txt.clone()));
                            if resp.changed() {
                                if let Ok(v) = txt.trim().replace(',', ".").parse::<f64>() {
                                    *$val = ((v / $fatt) as f32).clamp($min, $max);
                                    self.dirty = true;
                                }
                            }
                        } else {
                            if resp.lost_focus() {
                                if let Ok(v) = txt.trim().replace(',', ".").parse::<f64>() {
                                    *$val = ((v / $fatt) as f32).clamp($min, $max);
                                    self.dirty = true;
                                }
                                if ui.input(|inp| inp.key_pressed(egui::Key::Enter)) && cell_linear_idx + 1 < 50 {
                                    ui.data_mut(|d| d.insert_temp(focus_req_id, cell_linear_idx + 1));
                                    ui.ctx().request_repaint();
                                }
                            }
                            ui.data_mut(|d| d.remove::<String>(id));
                        }
                        attach_soil_ctx(resp, i, &mut soil_action);
                    }};
                }
                cell_f!(&mut self.project.gf.str.gamman[i], fv, digv, 0.0, 0.05, 0);
                cell_f!(&mut self.project.gf.str.gammas[i], fv, digv, 0.0, 0.05, 1);
                cell_f!(&mut self.project.gf.str.fi[i], 1.0, 1, 0.0, 60.0, 2);
                cell_f!(&mut self.project.gf.str.C[i], fs, digs, 0.0, 50.0, 3);
                cell_f!(&mut self.project.gf.str.cu[i], fs, digs, 0.0, 50.0, 4);
                cell_f!(&mut self.project.gf.str.h[i], fl, digl, 0.0, 50000.0, 5);
                cell_f!(&mut self.project.gf.str.Eed[i], fs, digs, 0.0, 5000.0, 6);
                cell_f!(&mut self.project.gf.str.Es[i], fs, digs, 0.0, 5000.0, 7);
                cell_f!(&mut self.project.gf.str.ni[i], 1.0, 3, 0.0, 0.49, 8);
                cell_f!(&mut self.project.gf.str.Dr[i], 1.0, 2, 0.0, 1.0, 9);
                ui.end_row();
            }
            if let Some((op, row_idx)) = soil_action {
                let s = &mut self.project.gf.str;
                match op {
                    0 => {
                        for k in 0..5 {
                            // se vi è un dato, va considerato strato
                            s.gamman[k] = 0.0; s.gammas[k] = 0.0; s.fi[k] = 0.0;
                            s.C[k] = 0.0; s.cu[k] = 0.0; s.h[k] = 0.0; s.Eed[k] = 0.0; s.Dr[k] = 0.0;
                        }
                    }
                    1 => {
                        for k in (row_idx + 1..5).rev() {
                            s.gamman[k] = s.gamman[k - 1]; s.gammas[k] = s.gammas[k - 1]; s.fi[k] = s.fi[k - 1];
                            s.C[k] = s.C[k - 1]; s.cu[k] = s.cu[k - 1]; s.h[k] = s.h[k - 1]; s.Eed[k] = s.Eed[k - 1]; s.Dr[k] = s.Dr[k - 1];
                        }
                        s.gamman[row_idx] = 0.0; s.gammas[row_idx] = 0.0; s.fi[row_idx] = 0.0;
                        s.C[row_idx] = 0.0; s.cu[row_idx] = 0.0; s.h[row_idx] = 0.0; s.Eed[row_idx] = 0.0; s.Dr[row_idx] = 0.0;
                    }
                    2 if row_idx > 0 => {
                        s.gamman[row_idx] = s.gamman[row_idx - 1]; s.gammas[row_idx] = s.gammas[row_idx - 1]; s.fi[row_idx] = s.fi[row_idx - 1];
                        s.C[row_idx] = s.C[row_idx - 1]; s.cu[row_idx] = s.cu[row_idx - 1]; s.h[row_idx] = s.h[row_idx - 1]; s.Eed[row_idx] = s.Eed[row_idx - 1]; s.Dr[row_idx] = s.Dr[row_idx - 1];
                    }
                    3 => {
                        for k in row_idx..4 {
                            s.gamman[k] = s.gamman[k + 1]; s.gammas[k] = s.gammas[k + 1]; s.fi[k] = s.fi[k + 1];
                            s.C[k] = s.C[k + 1]; s.cu[k] = s.cu[k + 1]; s.h[k] = s.h[k + 1]; s.Eed[k] = s.Eed[k + 1]; s.Dr[k] = s.Dr[k + 1];
                        }
                        s.gamman[4] = 0.0; s.gammas[4] = 0.0; s.fi[4] = 0.0;
                        s.C[4] = 0.0; s.cu[4] = 0.0; s.h[4] = 0.0; s.Eed[4] = 0.0; s.Dr[4] = 0.0;
                    }
                    4 => {
                        let mut tsv = String::new();
                        for k in 0..5 {
                            let row_vals = [
                                format!("{:.*}", digv, (s.gamman[k] as f64) * fv),
                                format!("{:.*}", digv, (s.gammas[k] as f64) * fv),
                                format!("{:.1}", s.fi[k]),
                                format!("{:.*}", digs, (s.C[k] as f64) * fs),
                                format!("{:.*}", digs, (s.cu[k] as f64) * fs),
                                format!("{:.*}", digl, (s.h[k] as f64) * fl),
                                format!("{:.*}", digs, (s.Eed[k] as f64) * fs),
                                format!("{:.2}", s.Dr[k]),
                            ];
                            tsv.push_str(&row_vals.join("\t"));
                            tsv.push('\n');
                        }
                        ui.ctx().copy_text(tsv);
                        self.status_msg = "Tabella parametri terreno copiata negli appunti (pronta per Excel).".into();
                    }
                    5 => {
                        ui.data_mut(|d| d.insert_temp(ui.make_persistent_id("soil_paste_target"), (row_idx, 0usize)));
                        ui.ctx().send_viewport_cmd(egui::ViewportCommand::RequestPaste);
                    }
                    _ => {}
                }
                self.dirty = true;
            }

            // Intercetta Ctrl+V / Cmd+V multilinea (o da menu contestuale) nella tabella terreno
            let paste_txt = ui.input(|inp| {
                inp.events.iter().find_map(|ev| {
                    if let egui::Event::Paste(t) = ev { Some(t.clone()) } else { None }
                })
            });
            if let Some(ptxt) = paste_txt {
                let target_id = ui.make_persistent_id("soil_paste_target");
                let mut start_rc: Option<(usize, usize)> = ui.data_mut(|d| d.get_temp::<(usize, usize)>(target_id));
                if start_rc.is_some() {
                    ui.data_mut(|d| d.remove::<(usize, usize)>(target_id));
                } else {
                    for r in 0..5 {
                        for c in 0..8 {
                            let cid = ui.make_persistent_id(format!("soil_{}_{}", r, c));
                            if ui.memory(|m| m.has_focus(cid)) {
                                start_rc = Some((r, c));
                                break;
                            }
                        }
                        if start_rc.is_some() { break; }
                    }
                }
                if let Some((sr, sc)) = start_rc {
                    if ptxt.contains('\t') || ptxt.contains('\n') || sc == 0 {
                        let s = &mut self.project.gf.str;
                        for (dr, line) in ptxt.lines().enumerate() {
                            let r = sr + dr;
                            if r >= 5 { break; }
                            let trimmed = line.trim();
                            if trimmed.is_empty() { continue; }
                            let cols: Vec<&str> = if trimmed.contains('\t') {
                                trimmed.split('\t').collect()
                            } else if trimmed.contains(';') {
                                trimmed.split(';').collect()
                            } else {
                                trimmed.split_whitespace().collect()
                            };
                            for (dc, raw) in cols.iter().enumerate() {
                                let c = sc + dc;
                                if c >= 8 { break; }
                                if let Ok(v) = raw.trim().replace(',', ".").parse::<f64>() {
                                    match c {
                                        0 => s.gamman[r] = ((v / fv) as f32).clamp(0.0, 0.05),
                                        1 => s.gammas[r] = ((v / fv) as f32).clamp(0.0, 0.05),
                                        2 => s.fi[r] = (v as f32).clamp(0.0, 60.0),
                                        3 => s.C[r] = ((v / fs) as f32).clamp(0.0, 50.0),
                                        4 => s.cu[r] = ((v / fs) as f32).clamp(0.0, 50.0),
                                        5 => s.h[r] = ((v / fl) as f32).clamp(0.0, 50000.0),
                                        6 => s.Eed[r] = ((v / fs) as f32).clamp(0.0, 5000.0),
                                        7 => s.Dr[r] = (v as f32).clamp(0.0, 1.0),
                                        _ => {}
                                    }
                                    let cid = ui.make_persistent_id(format!("soil_{}_{}", r, c));
                                    ui.data_mut(|d| d.remove::<String>(cid));
                                }
                            }
                        }
                        self.dirty = true;
                        self.status_msg = "Dati incollati nella tabella terreno.".into();
                    }
                }
            }
        });
    }

    pub(crate) fn strato_eq_panel(&mut self, ui: &mut egui::Ui) {
        let (fl, dl, digl) = self.get_u(0);
        let (_, ds, _digs) = self.get_u(3);
        let (_, dv, _digv) = self.get_u(4);
        let col_w_str = 56.0_f32;
        let col_w = 72.0_f32;
        let font_small = egui::FontId::proportional(11.0);

        let b_str = format!("{:.*}", digl, (self.project.gf.Bfond as f64) * fl).replace('.', ",");
        let d_str = format!("{:.*}", digl, (self.project.gf.Hfond as f64) * fl).replace('.', ",");
        // Stampa caratteristiche di calcolo geotecniche del terreno
        ui.label(egui::RichText::new(format!("Parametri di calcolo dello strato equivalente (prof. 2.00·B+D={}+{} {})", b_str, d_str, dl)).small());

        egui::Grid::new("strato_eq_grid").num_columns(9).spacing([2.0, 2.0]).show(ui, |ui| {
            for (idx, lbl) in ["Par.", &format!("y ({})", dv), "B", "fi (deg)", &format!("c' ({})", ds), &format!("cu ({})", ds), "F", &format!("Eed ({})", ds), "Dr"].iter().enumerate() {
                let w = if idx == 0 { col_w_str } else { col_w };
                ui.add_sized([w, 16.0], egui::Label::new(egui::RichText::new(*lbl).font(font_small.clone()).strong()));
            }
            ui.end_row();
            ui.add_sized([col_w_str, 16.0], egui::Label::new(egui::RichText::new("Strato eq.").font(font_small.clone())));
            let vals = [
                self.fmt_u(self.eq_gamma2, 4),
                String::new(),
                format!("{:.1}", self.eq_fi.to_degrees()),
                if !self.project.gf.drenata { self.fmt_u(self.eq_C, 3) } else { String::new() },
                if self.project.gf.drenata { self.fmt_u(self.eq_C, 3) } else { String::new() },
                String::new(),
                self.fmt_u(self.eq_Eed, 3),
                format!("{:.2}", self.eq_Dr),
            ];
            for mut v in vals {
                ui.add_sized([col_w, 16.0], egui::TextEdit::singleline(&mut v).horizontal_align(egui::Align::RIGHT).text_color(califfo_colors::RESULT_OK).font(font_small.clone()));
            }
            ui.end_row();
        });
    }

    pub(crate) fn water_table_panel(&mut self, ui: &mut egui::Ui) {
        let (fl, dl, digl) = self.get_u(0);
        ui.horizontal(|ui| {
            ui.label(format!("Profondità falda ({}):", dl));
            let mut pf = (self.project.gf.pfalda as f64) * fl;
            if ui.add_sized([60.0, 18.0], egui::DragValue::new(&mut pf).speed(0.1).fixed_decimals(digl)).changed() {
                self.project.gf.pfalda = (pf / fl) as f32; self.dirty = true;
            }
            ui.label(&self.translator.tr("(dal piano di campagna)"));
        });
        if ui.checkbox(&mut self.project.gf.drenata, &self.translator.tr("Calcola carico ultimo in Condizioni non drenate")).changed() { self.dirty = true; }
        // Fattori di forma Sy
        // Fattore di forma Sq
        let punz_en = !self.project.gf.drenata && self.project.gf.teoria != constants::ROCCIA;
        ui.add_enabled_ui(punz_en, |ui| {
            // Punzonamento
            if ui.checkbox(&mut self.project.gf.punz, &self.translator.tr("Considera punzonamento con il criterio di:")).changed() { self.dirty = true; }
            ui.add_enabled_ui(self.project.gf.punz, |ui| {
                ui.horizontal(|ui| {
                    if ui.radio_value(&mut self.project.gf.critpunz, 0, "Terzaghi").on_hover_text("Riduce fi e c' a 2/3").changed() { self.dirty = true; }
                    if ui.radio_value(&mut self.project.gf.critpunz, 1, "Vesic (sabbie)").on_hover_text("Riduce fi in funzione di dr - Vesic applica alle sole sabbie tale riduzione").changed() { self.dirty = true; }
                    if ui.radio_value(&mut self.project.gf.critpunz, 2, "Vesic (se Ir<Ir_crit)").on_hover_text("Fattori riduttivi in base a indice di rigidità (Ir<Ir_crit)").changed() { self.dirty = true; }
                });
                let ir_val = crate::math_engine::Ir(self.eq_fi, self.eq_C, self.eq_sigma, self.eq_Eed, &self.calc_ctx);
                let ir_crit_val = crate::math_engine::Ir_crit(self.inp_Be, self.inp_Le, self.eq_fi);
                let ir_txt = format!("Ir={:.2} - Ir_crit={:.2}", ir_val, ir_crit_val).replace('.', ",");
                let ir_col = if self.project.gf.punz && self.project.gf.critpunz == 2 && ir_val < ir_crit_val {
                    califfo_colors::RESULT_WARN
                } else {
                    egui::Color32::from_rgb(130, 130, 130)
                };
                ui.add_space(1.0);
                ui.horizontal(|ui| {
                    ui.add_space(195.0);
                    ui.label(egui::RichText::new(ir_txt).small().color(ir_col));
                });
            });
        });
    }
}
