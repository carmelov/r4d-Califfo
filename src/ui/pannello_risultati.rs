// src/ui/pannello_risultati.rs
// Pannello destro risultati, tabella coefficienti e fattori di sicurezza

use eframe::egui;
use crate::ui::app::{CaliffoApp, califfo_colors, app_icon_tex, it3};
use crate::ui::avvisi::AvvisiDialog;

impl CaliffoApp {
    pub(crate) fn results_panel(&mut self, ui: &mut egui::Ui) {
        let (_, dl, _) = self.get_u(0);
        let (_, df, _) = self.get_u(1);
        let (_, ds, _) = self.get_u(3);

        egui::Frame::none()
            .fill(califfo_colors::BG_RISULTATI)
            .stroke(egui::Stroke::new(1.0_f32, califfo_colors::BORDER))
            .inner_margin(6.0)
            .show(ui, |ui| {
                ui.label(egui::RichText::new(&self.translator.tr("Risultati")).strong());
                let comb_type = match self.project.gf.sisma {
                    1 => "Sismica",
                    2 => "Sism.glob",
                    _ => "Statica",
                };
                let max_c = if self.project.gf.sisma == 2 { 1 } else { 10 };
                // Verifica minima a scorrimento
                let labels: Vec<String> = (0..max_c).map(|i| format!("Combinazione {} - {}", i + 1, comb_type)).collect();
                if self.current_comb >= max_c { self.current_comb = 0; }

                ui.horizontal(|ui| {
                    egui::ComboBox::from_id_salt("comb_attiva")
                        .selected_text(&labels[self.current_comb])
                        .width(175.0)
                        .show_ui(ui, |ui| {
                            for (i, label) in labels.iter().enumerate() {
                                if ui.selectable_label(self.current_comb == i, label).clicked() {
                                    self.current_comb = i;
                                    self.dirty = true;
                                }
                            }
                        });
                    ui.label(egui::RichText::new("(proiezione alla base)").color(califfo_colors::RESULT_WARN).small());
                });

                let n_str = self.fmt_u(self.inp_N, 1);
                let vx_str = self.fmt_u(self.inp_Vx, 1);
                let vy_str = self.fmt_u(self.inp_Vy, 1);
                ui.label(egui::RichText::new(format!("N={} {} - HL={} {} - HB={} {}", n_str, df, vx_str, df, vy_str, df)).small());
                ui.add_space(4.0);

                let avail = ui.available_width();
                let w_left = avail * 0.69;
                let w_right = avail - w_left - 4.0;

                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    ui.allocate_ui_with_layout(egui::vec2(w_left, 224.0), egui::Layout::top_down(egui::Align::LEFT), |ui| {
                        let hdr_cols = |ui: &mut egui::Ui, c0: &str| {
                            egui::Frame::none().fill(califfo_colors::HEADER_BEIGE).inner_margin(2.0).show(ui, |ui| {
                                ui.columns(4, |c| {
                                    c[0].label(egui::RichText::new(c0).strong().small());
                                    c[1].label(egui::RichText::new("c").strong().small());
                                    c[2].label(egui::RichText::new("q").strong().small());
                                    c[3].label(egui::RichText::new("γ").strong().small());
                                });
                            });
                        };
                        hdr_cols(ui, "");
                        let teoria = self.project.gf.teoria;
                        let has_bg = matches!(teoria, 2 | 3 | 4 | 5 | 6 | 7 | 8 | 10);
                        let rows: [(&str, [bool; 3], [f64; 3]); 8] = [
                            ("Nc, Nq, Ny", [true, !self.project.gf.drenata, !self.project.gf.drenata], [self.nc_val, self.nq_val, self.ny_val]),
                            ("sc, sq, sy", [true, teoria != 0, !self.project.gf.drenata], [self.sc_val, self.sq_val, self.sy_val]),
                            ("dc, dq, dy", [teoria != 0 && teoria != 5, teoria != 0 && teoria != 5, !self.project.gf.drenata && teoria != 0 && teoria != 5], [self.dc_val, self.dq_val, self.dy_val]),
                            ("ic, iq, iy", [teoria != 0, teoria != 0, !self.project.gf.drenata && teoria != 0], [self.ic_val, self.iq_val, self.iy_val]),
                            ("bc, bq, by", [has_bg, has_bg && !self.project.gf.drenata, has_bg && !self.project.gf.drenata], [self.bc_val, self.bq_val, self.by_val]),
                            ("gc, gq, gy", [has_bg && teoria != 5 && teoria != 10, has_bg && teoria != 5 && teoria != 10 && !self.project.gf.drenata, has_bg && teoria != 5 && teoria != 10 && !self.project.gf.drenata], [self.gc_val, self.gq_val, self.gy_val]),
                            ("pc, pq, py", [self.project.gf.punz, self.project.gf.punz, self.project.gf.punz], [self.pc_val, self.pq_val, self.py_val]),
                            ("ec, eq, ey", [self.project.gf.sisma > 0, self.project.gf.sisma > 0, self.project.gf.sisma > 0], [self.ec_val, self.eq_val, self.ey_val]),
                        ];
                        for (r_idx, (lbl, vis, vals)) in rows.into_iter().enumerate() {
                            ui.columns(4, |c| {
                                egui::Frame::none().fill(califfo_colors::HEADER_BEIGE).inner_margin(1.5).show(&mut c[0], |ui| {
                                    ui.label(egui::RichText::new(lbl).small());
                                });
                                for j in 0..3 {
                                    let bg = if vis[j] { califfo_colors::CELL_GREEN } else { califfo_colors::CELL_EMPTY };
                                    let txt = if vis[j] { it3(vals[j]) } else { String::new() };
                                    let tip = crate::ui::output_tooltip::output_tab_tooltip(
                                        // Salva ffvesic - fattori di forma con dim. efficaci=0 dim. reali=1
                                        r_idx, j, &self.project.gf, self.ffvesic, self.calc_ctx.mEC7, self.prof,
                                    );
                                    let resp = egui::Frame::none().fill(bg).inner_margin(1.5).show(&mut c[j + 1], |ui| {
                                        ui.add_sized([ui.available_width(), 14.5], egui::Label::new(egui::RichText::new(txt).size(12.5)))
                                    });
                                    if !tip.is_empty() {
                                        resp.response.interact(egui::Sense::hover()).on_hover_text(tip);
                                    }
                                }
                            });
                        }
                    });
                    ui.allocate_ui_with_layout(egui::vec2(w_right, 224.0), egui::Layout::top_down(egui::Align::Center), |ui| {
                        egui::Frame::none().fill(califfo_colors::BG_PANEL).stroke(egui::Stroke::new(1.0_f32, califfo_colors::BORDER)).inner_margin(4.0).show(ui, |ui| {
                            ui.vertical_centered(|ui| {
                                ui.label(egui::RichText::new(&self.translator.tr("Dimensioni efficaci")).strong().small());
                                ui.label(egui::RichText::new(format!("B' ({}):", dl)).small());
                                egui::Frame::none().fill(califfo_colors::CELL_GREEN).inner_margin(2.0).show(ui, |ui| {
                                    ui.add_sized([88.0, 17.0], egui::Label::new(egui::RichText::new(self.fmt_u(self.be_val, 0)).size(12.5)));
                                }).response.interact(egui::Sense::hover()).on_hover_text("B'=B-2·Mx/N");
                                ui.label(egui::RichText::new(format!("L' ({}):", dl)).small());
                                egui::Frame::none().fill(califfo_colors::CELL_GREEN).inner_margin(2.0).show(ui, |ui| {
                                    ui.add_sized([88.0, 17.0], egui::Label::new(egui::RichText::new(self.fmt_u(self.le_val, 0)).size(12.5)));
                                }).response.interact(egui::Sense::hover()).on_hover_text("L'=L-2·My/N");
                            });
                        });
                        ui.add_space(4.0);
                        let q_lbl = if self.project.gf.drenata { format!("qtot ({}):", ds) } else { format!("q' ({}):", ds) };
                        ui.label(egui::RichText::new(q_lbl).small());
                        egui::Frame::none().fill(califfo_colors::CELL_GREEN).inner_margin(2.0).show(ui, |ui| {
                            ui.add_sized([88.0, 17.0], egui::Label::new(egui::RichText::new(self.fmt_u(self.qp_val, 3)).size(12.5)));
                        });
                        ui.add_space(6.0);
                        let has_w = !self.warnings.is_empty();
                        let txt_w = if has_w { format!("Avvisi ({})", self.warnings.len()) } else { self.translator.tr("Avvisi") };
                        let mut clicked_w = false;
                        ui.add_enabled_ui(has_w, |ui| {
                            let (resp, p) = ui.allocate_painter(egui::vec2(96.0, 24.0), egui::Sense::click());
                            let bg = if !has_w { egui::Color32::from_rgb(232, 232, 232) }
                                else if resp.hovered() { egui::Color32::from_rgb(235, 242, 252) }
                                else { egui::Color32::from_rgb(245, 245, 245) };
                            let strk = egui::Stroke::new(1.0_f32, if has_w { egui::Color32::from_rgb(60, 110, 180) } else { egui::Color32::from_rgb(160, 160, 160) });
                            p.rect_filled(resp.rect, 3.0, bg);
                            p.rect_stroke(resp.rect, 3.0, strk);
                            if let Some(tid) = app_icon_tex(ui.ctx(), "BtnAvvisi", include_bytes!("../../assets/csharp_icons/CaliffoPrinc__BtnAvvisi.Image.png")) {
                                let ir = egui::Rect::from_min_size(egui::pos2(resp.rect.left() + 4.0, resp.rect.center().y - 8.0), egui::vec2(16.0, 16.0));
                                p.image(tid, ir, egui::Rect::from_min_max(egui::Pos2::ZERO, egui::Pos2::new(1.0, 1.0)), egui::Color32::WHITE);
                            }
                            let tcol = if has_w { egui::Color32::BLACK } else { egui::Color32::from_rgb(140, 140, 140) };
                            p.text(egui::pos2(resp.rect.left() + 23.0, resp.rect.center().y), egui::Align2::LEFT_CENTER, txt_w, egui::FontId::proportional(11.5), tcol);
                            if resp.clicked() { clicked_w = true; }
                        });
                        if clicked_w {
                            self.avvisi_dialog = AvvisiDialog::from_warnings(&self.warnings, true);
                            self.show_avvisi_window = true;
                        }
                    });
                });

                ui.add_space(4.0);
                // Riga qult, Qult, R (combinazione attiva)
                let ntot_daN = self.qult_result * self.inp_Be * self.inp_Le;
                let fs_q = if self.inp_N > 0.0 { ntot_daN / self.inp_N } else { f64::INFINITY };
                let app_q = self.project.soll_st.approccio;
                let rq_lim = if app_q == 0 { self.project.r_qult.R1 } else if app_q == 1 { self.project.r_qult.R2 } else { self.project.r_qult.R3 };
                let box_rq = if fs_q.is_infinite() || fs_q >= rq_lim as f64 { califfo_colors::BOX_VERDE } else { califfo_colors::BOX_ROSSO };
                let txt_rq = if fs_q.is_infinite() { "infinito".into() } else { it3(fs_q) };

                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(format!("qult ({}):", ds)).small());
                    egui::Frame::none().fill(califfo_colors::BOX_AZZURRO).inner_margin(2.0).show(ui, |ui| { ui.add_sized([74.0, 18.0], egui::Label::new(egui::RichText::new(self.fmt_u(self.qult_result, 3)).size(12.5))); }).response.interact(egui::Sense::hover()).on_hover_text("Carico limite unitario ultimo (formula trinomia)");
                    ui.label(egui::RichText::new(format!("Qult ({}):", df)).small());
                    egui::Frame::none().fill(califfo_colors::BOX_AZZURRO).inner_margin(2.0).show(ui, |ui| { ui.add_sized([86.0, 18.0], egui::Label::new(egui::RichText::new(self.fmt_u(ntot_daN, 1)).size(12.5))); }).response.interact(egui::Sense::hover()).on_hover_text("Qult=qult·B'·L'");
                    ui.label(egui::RichText::new("R:").small());
                    egui::Frame::none().fill(box_rq).inner_margin(2.0).show(ui, |ui| { ui.add_sized([62.0, 18.0], egui::Label::new(egui::RichText::new(txt_rq).strong().size(12.5))); }).response.interact(egui::Sense::hover()).on_hover_text("Rapporto Qult/N");
                    ui.label(egui::RichText::new(format!("{} R{}={:.1}", if fs_q < rq_lim as f64 { "<" } else { ">" }, app_q + 1, rq_lim)).color(califfo_colors::RESULT_WARN).small());
                });

                // Riga Resistenza a scorrimento (combinazione attiva)
                let h_daN = (self.inp_Vx.powi(2) + self.inp_Vy.powi(2)).sqrt();
                let fs_s = if h_daN > 0.0 { self.rscorr_result / h_daN } else { f64::INFINITY };
                let app_s = self.project.soll_st.approccio;
                let rs_lim = if app_s == 0 { self.project.r_scorr.R1 } else if app_s == 1 { self.project.r_scorr.R2 } else { self.project.r_scorr.R3 };
                let box_rs = if fs_s.is_infinite() || fs_s >= rs_lim as f64 { califfo_colors::BOX_VERDE } else { califfo_colors::BOX_ROSSO };
                let txt_rs = if fs_s.is_infinite() { "infinito".into() } else { it3(fs_s) };

                ui.horizontal(|ui| {
                    // Per aggiornare le 2 label "Resistenza a scorrimento" con lingua ed unità di misura
                    // Descrizione per scorrimento
                    ui.label(egui::RichText::new(format!("Resistenza a scorrimento ({}):", df)).small());
                    // Azzera tutti i termini di output del calcolo
                    egui::Frame::none().fill(califfo_colors::BOX_ARANCIONE).inner_margin(2.0).show(ui, |ui| { ui.add_sized([86.0, 18.0], egui::Label::new(egui::RichText::new(self.fmt_u(self.rscorr_result, 1)).size(12.5))); }).response.interact(egui::Sense::hover()).on_hover_text("Rscorr=N·tan(fi)+alfa·c·B'·L'");
                    ui.label(egui::RichText::new("R:").small());
                    egui::Frame::none().fill(box_rs).inner_margin(2.0).show(ui, |ui| { ui.add_sized([62.0, 18.0], egui::Label::new(egui::RichText::new(txt_rs).strong().size(12.5))); }).response.interact(egui::Sense::hover()).on_hover_text("Rapporto Rscorr/V - V=radq(Vx²+Vy²)");
                    ui.label(egui::RichText::new(format!("{} R{}={:.1}", if fs_s < rs_lim as f64 { "<" } else { ">" }, app_s + 1, rs_lim)).color(califfo_colors::RESULT_WARN).small());
                });

                ui.add_space(4.0);
                // GroupBox5: Minimo fattore di sicurezza qult (tra tutte le combinazioni)
                egui::Frame::none().stroke(egui::Stroke::new(1.0_f32, califfo_colors::BORDER)).inner_margin(4.0).show(ui, |ui| {
                    ui.label(egui::RichText::new(&self.translator.tr("Minimo fattore di sicurezza qult (tra tutte le combinazioni)")).strong().small());
                    ui.label(egui::RichText::new(format!("Combinazione {} - {}", self.min_qult_comb + 1, comb_type)).small());
                    let b_mq = if self.min_qult_fs.is_infinite() || self.min_qult_fs >= rq_lim as f64 { califfo_colors::BOX_VERDE } else { califfo_colors::BOX_ROSSO };
                    let t_mq = if self.min_qult_fs.is_infinite() { "infinito".into() } else { it3(self.min_qult_fs) };
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new(format!("qult ({}):", ds)).small());
                        egui::Frame::none().fill(califfo_colors::BOX_AZZURRO).inner_margin(2.0).show(ui, |ui| { ui.add_sized([74.0, 18.0], egui::Label::new(egui::RichText::new(self.fmt_u(self.min_qult_val, 3)).size(12.5))); }).response.interact(egui::Sense::hover()).on_hover_text("Carico limite unitario ultimo (formula trinomia)");
                        ui.label(egui::RichText::new(format!("Qult ({}):", df)).small());
                        egui::Frame::none().fill(califfo_colors::BOX_AZZURRO).inner_margin(2.0).show(ui, |ui| { ui.add_sized([86.0, 18.0], egui::Label::new(egui::RichText::new(self.fmt_u(self.min_qult_tot, 1)).size(12.5))); }).response.interact(egui::Sense::hover()).on_hover_text("Qult=qult·B'·L'");
                        ui.label(egui::RichText::new("R:").small());
                        egui::Frame::none().fill(b_mq).inner_margin(2.0).show(ui, |ui| { ui.add_sized([62.0, 18.0], egui::Label::new(egui::RichText::new(t_mq).strong().size(12.5))); }).response.interact(egui::Sense::hover()).on_hover_text("Rapporto Qult/N");
                    });
                });

                ui.add_space(4.0);
                // GroupBox2: Minimo fattore di sicurezza a scorrimento (tra tutte le combinazioni)
                egui::Frame::none().stroke(egui::Stroke::new(1.0_f32, califfo_colors::BORDER)).inner_margin(4.0).show(ui, |ui| {
                    ui.label(egui::RichText::new(&self.translator.tr("Minimo fattore di sicurezza a scorrimento (tra tutte le combinazioni)")).strong().small());
                    ui.label(egui::RichText::new(format!("Combinazione {} - {}", self.min_scorr_comb + 1, comb_type)).small());
                    let b_ms = if self.min_scorr_fs.is_infinite() || self.min_scorr_fs >= rs_lim as f64 { califfo_colors::BOX_VERDE } else { califfo_colors::BOX_ROSSO };
                    let t_ms = if self.min_scorr_fs.is_infinite() { "infinito".into() } else { it3(self.min_scorr_fs) };
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new(format!("Resistenza a scorrimento ({}):", df)).small());
                        egui::Frame::none().fill(califfo_colors::BOX_ARANCIONE).inner_margin(2.0).show(ui, |ui| { ui.add_sized([86.0, 18.0], egui::Label::new(egui::RichText::new(self.fmt_u(self.min_scorr_res, 1)).size(12.5))); }).response.interact(egui::Sense::hover()).on_hover_text("Rscorr=alfa·c'+N·tan(fi)");
                        ui.label(egui::RichText::new("R:").small());
                        egui::Frame::none().fill(b_ms).inner_margin(2.0).show(ui, |ui| { ui.add_sized([62.0, 18.0], egui::Label::new(egui::RichText::new(t_ms).strong().size(12.5))); }).response.interact(egui::Sense::hover()).on_hover_text("Rapporto Rscorr/V - V=radq(Vx²+Vy²)");
                    });
                });
            });
    }

    #[allow(dead_code)]
    fn warnings_panel(&self, ui: &mut egui::Ui) {
        ui.heading(&self.translator.tr("Avvisi"));
        for w in &self.warnings { ui.colored_label(califfo_colors::RESULT_WARN, format!("! {}", w)); }
    }
}
