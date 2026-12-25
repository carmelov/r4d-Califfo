use super::*;

impl eframe::App for CaliffoApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // P3: Invia il comando del titolo solo quando cambia rispetto al frame precedente.
        let nome_finestra = if self.current_file.is_empty() {
            "Nuovo.clf"
        } else {
            std::path::Path::new(&self.current_file)
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or(self.current_file.as_str())
        };
        let nuovo_titolo = format!("CALIFFO 2.6.0 - [{}]", nome_finestra);
        if nuovo_titolo != self.applied_title {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(nuovo_titolo.clone()));
            self.applied_title = nuovo_titolo;
        }

        // P5: request_repaint nel polling dell'updater per aggiornare la UI quando cambia lo stato.
        self.updater.poll();
        if self.updater.show_dialog || matches!(self.updater.status, crate::updater::UpdateStatus::Checking | crate::updater::UpdateStatus::Downloading) {
            ctx.request_repaint();
        }

        // P2: Applica style/visuals solo quando lo zoom cambia (one-shot), non a ogni frame.
        let zoom_cambiato = (self.ui_zoom - self.applied_zoom).abs() > 0.001;
        if zoom_cambiato {
            ctx.set_zoom_factor(self.ui_zoom);
            ctx.style_mut(|s| {
                s.interaction.tooltip_delay = 0.25;
                s.text_styles.insert(egui::TextStyle::Small, egui::FontId::proportional(12.0));
                s.text_styles.insert(egui::TextStyle::Body, egui::FontId::proportional(13.0));
                s.text_styles.insert(egui::TextStyle::Button, egui::FontId::proportional(12.5));
            });
            let mut visuals = egui::Visuals::light();
            visuals.panel_fill = califfo_colors::BG_MAIN;
            visuals.window_fill = califfo_colors::BG_PANEL;
            visuals.extreme_bg_color = califfo_colors::INPUT_BG;
            visuals.override_text_color = Some(califfo_colors::TEXT);
            visuals.widgets.noninteractive.bg_fill = califfo_colors::BG_PANEL;
            visuals.widgets.noninteractive.weak_bg_fill = califfo_colors::BG_PANEL;
            visuals.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0_f32, califfo_colors::BORDER);
            visuals.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0_f32, califfo_colors::TEXT);
            visuals.widgets.inactive.weak_bg_fill = califfo_colors::BG_PANEL;
            visuals.widgets.hovered.weak_bg_fill = califfo_colors::BG_PANEL;
            visuals.widgets.active.weak_bg_fill = califfo_colors::BG_PANEL;
            visuals.widgets.open.weak_bg_fill = califfo_colors::BG_PANEL;
            visuals.selection.bg_fill = califfo_colors::BOX_AZZURRO;
            visuals.selection.stroke = egui::Stroke::new(1.0_f32, califfo_colors::TEXT);
            ctx.set_visuals(visuals);
            ctx.style_mut(|s| s.spacing.scroll.bar_width = 6.0);
            self.applied_zoom = self.ui_zoom;
        }

        // P4: Polling non-bloccante del canale di export/stampa in background.
        // Se il job è terminato, sblocca l'interfaccia e ripete il frame per aggiornare la UI.
        let mut export_finito = false;
        if let Some(rx) = &self.export_rx {
            if rx.try_recv().is_ok() {
                export_finito = true;
            }
        }
        if export_finito {
            self.export_rx = None;
            if let Some(c) = &self.export_ctx {
                c.request_repaint();
            }
        }

        let modal_open = self.is_any_modal_open();

        if self.dirty { self.calculate(); }

        egui::TopBottomPanel::top("menu_and_toolbar").show(ctx, |ui| {
            if modal_open { ui.disable(); }
            egui::menu::bar(ui, |ui| {
                ui.menu_button(&self.translator.tr("File"), |ui| {
                    if menu_item_icon(ui, &self.translator.tr("Nuovo"), "Nuovo1.Image", include_bytes!("../../../assets/csharp_icons/CaliffoPrinc__Nuovo1.Image.png"), true) { *self = Self::new(); ui.close_menu(); }
                    if menu_item_icon(ui, &self.translator.tr("Apri..."), "Apri1.Image", include_bytes!("../../../assets/csharp_icons/CaliffoPrinc__Apri1.Image.png"), true) { ui.close_menu(); self.open_dialog(); }
                    if menu_item_icon(ui, &self.translator.tr("Salva"), "salva1.Image", include_bytes!("../../../assets/csharp_icons/CaliffoPrinc__salva1.Image.png"), !self.current_file.is_empty()) {
                        let p = self.current_file.clone(); ui.close_menu(); self.save_file(std::path::Path::new(&p));
                    }
                    if menu_item_icon(ui, &self.translator.tr("Salva con nome..."), "Salvaconnome1.Image", include_bytes!("../../../assets/csharp_icons/CaliffoPrinc__Salvaconnome1.Image.png"), true) { ui.close_menu(); self.save_dialog(); }
                    ui.separator();
                    // Inserisci l'intestazione di pagina di default
                    // Stampa kh
                    // Linea di sottolineatura sotto i titoli tabella
                    // Linea di sottolineatura sotto i titoli
                    // Linea di sottolineatura sotto il titolo
                    // Linee di sottolineatura finali
                    // Linee di sottolineatura sotto i titoli
                    // Stampa legenda delle grandezze
                    // Riga intestazione tabella
                    // Linea di sottolineatura finale
                    // Determina kh
                    if menu_item_icon(ui, &self.translator.tr("Stampa"), "Stampa1.Image", include_bytes!("../../../assets/csharp_icons/CaliffoPrinc__Stampa1.Image.png"), true) {
                        self.stampa_dialog = StampaDialog::from_project(&self.project);
                        self.show_stampa_window = true;
                        ui.close_menu();
                    }
                    ui.separator();
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;
                        let _ = ui.allocate_painter(egui::vec2(16.0, 16.0), egui::Sense::hover());
                        ui.menu_button("File recenti ...", |ui| {
                        if self.recent_files.is_empty() { ui.label("(Nessun file recente)"); }
                        else {
                            for path in self.recent_files.clone() {
                                if ui.button(&path).clicked() { ui.close_menu(); self.load_file(std::path::Path::new(&path)); }
                            }
                        }
                    })
                    });
                    ui.separator();
                    if menu_item_icon(ui, &self.translator.tr("Esci"), "Esci1.Image", include_bytes!("../../../assets/csharp_icons/CaliffoPrinc__Esci1.Image.png"), true) { ctx.send_viewport_cmd(egui::ViewportCommand::Close); }
                });

                ui.menu_button(&self.translator.tr("Carichi"), |ui| {
                    if menu_item_icon(ui, &self.translator.tr("Combinazioni di carico statiche (SLU)"), "Inseriscicarichi1.Image", include_bytes!("../../../assets/csharp_icons/CaliffoPrinc__Inseriscicarichi1.Image.png"), true) {
                        self.open_carichi_dialog(0);
                        ui.close_menu();
                    }
                    if menu_item_icon(ui, &self.translator.tr("Combinazioni di carico sismiche (SLV/SLD)"), "Combinazionidicaricosismiche1.Image", include_bytes!("../../../assets/csharp_icons/CaliffoPrinc__Combinazionidicaricosismiche1.Image.png"), true) {
                        self.open_carichi_dialog(1);
                        ui.close_menu();
                    }
                    if menu_item_icon(ui, "Combinazione di carico statica per teorie \"globali\" (SLV/SLD)", "CombinazionedicaricosismicaperteorieglobaliSLVSLD1.Image", include_bytes!("../../../assets/csharp_icons/CaliffoPrinc__CombinazionedicaricosismicaperteorieglobaliSLVSLD1.Image.png"), true) {
                        self.open_carichi_dialog(2);
                        ui.close_menu();
                    }
                    if menu_item_icon(ui, &self.translator.tr("Combinazioni di carico (SLE per cedimenti)"), "CombinazionidicaricoSLEpercedimenti1.Image", include_bytes!("../../../assets/csharp_icons/CaliffoPrinc__CombinazionidicaricoSLEpercedimenti1.Image.png"), true) {
                        self.open_carichi_dialog(3);
                        ui.close_menu();
                    }
                });
                ui.menu_button(&self.translator.tr("Cedimenti"), |ui| {
                    if menu_item_icon(ui, &self.translator.tr("Cedimento edometrico (terreni coesivi)"), "Cedimentoedometricoterrenicoerenti1.Image", include_bytes!("../../../assets/csharp_icons/CaliffoPrinc__Cedimentoedometricoterrenicoerenti1.Image.png"), true) {
                        self.show_cedimenti_window = true;
                        ui.close_menu();
                    }
                    if menu_item_noicon(ui, &self.translator.tr("Cedimento elastico (formula di Fox)"), true) {
                        if !self.cedimenti_stato_inizializzato { self.fox_dialog.carica_valori_default(&self.project); }
                        self.show_fox_window = true;
                        ui.close_menu();
                    }
                    if menu_item_noicon(ui, &self.translator.tr("Cedimento elastico (formula di Bowles)"), true) {
                        if !self.cedimenti_stato_inizializzato { self.bowles_dialog.carica_valori_default(&self.project); }
                        self.show_bowles_window = true;
                        ui.close_menu();
                    }
                    if menu_item_noicon(ui, &self.translator.tr("Cedimento in terreni a grana grossa (Schmertmann, 1978)"), true) {
                        self.schmertmann_dialog.carica_da_progetto(&self.project);
                        self.show_schmertmann_window = true;
                        ui.close_menu();
                    }
                    if menu_item_noicon(ui, &self.translator.tr("Cedimento elastico (formula di Mayne & Poulos)"), true) {
                        if !self.cedimenti_stato_inizializzato { self.mayne_poulos_dialog.carica_valori_default(&self.project); }
                        self.show_mayne_poulos_window = true;
                        ui.close_menu();
                    }
                    ui.separator();
                    if menu_item_noicon(ui, &self.translator.tr("Cedimento di consolidazione (Skempton & Bjerrum, 1957)"), true) {
                        self.skempton_dialog.aggiorna_dimensioni_reagenti(&self.project);
                        self.show_skempton_window = true;
                        ui.close_menu();
                    }
                    if menu_item_noicon(ui, &self.translator.tr("Consolidazione primaria e secondaria nel tempo"), true) {
                        self.consolidazione_dialog.carica_da_progetto(&self.project);
                        self.show_consolidazione_window = true;
                        ui.close_menu();
                    }
                    ui.separator();
                    if menu_item_noicon(ui, &self.translator.tr("Bulbo delle tensioni (Isobare Δσz)"), true) {
                        if !self.cedimenti_stato_inizializzato { self.bulbo_dialog.aggiorna_dimensioni_reagenti(&self.project); }
                        self.show_bulbo_window = true;
                        ui.close_menu();
                    }
                });
                ui.menu_button(&self.translator.tr("Strumenti"), |ui| {
                    if menu_item_icon(ui, &self.translator.tr("Forma generica fondazione"), "Formagenericafondazione1.Image", include_bytes!("../../../assets/csharp_icons/CaliffoPrinc__Formagenericafondazione1.Image.png"), true) {
                        self.generica_dialog = GenericaDialog::from_project(&self.project);
                        self.show_generica_window = true;
                        ui.close_menu();
                    }
                    if menu_item_icon(ui, &self.translator.tr("Parametri Normativi"), "ParametriNormativi1.Image", include_bytes!("../../../assets/csharp_icons/CaliffoPrinc__ParametriNormativi1.Image.png"), true) {
                        self.parametri_dialog = ParametriDialog::from_project(&self.project.m, &self.project.r);
                        self.show_parametri_window = true;
                        ui.close_menu();
                    }
                    if menu_item_icon(ui, &self.translator.tr("Confronto tra teorie"), "Confrontotrateorie1.Image", include_bytes!("../../../assets/csharp_icons/CaliffoPrinc__Confrontotrateorie1.Image.png"), true) {
                        self.confronto_dialog.numcomb = self.current_comb;
                        self.confronto_dialog.ricalcola(&self.project);
                        self.show_confronto_window = true;
                        ui.close_menu();
                    }
                    if menu_item_icon(ui, &self.translator.tr("Ruota fondazione di 90°"), "Ruotafondazionedi901.Image", include_bytes!("../../../assets/csharp_icons/CaliffoPrinc__Ruotafondazionedi901.Image.png"), true) { self.ruota_fondazione_90(); ui.close_menu(); }
                    let _ = menu_item_icon(ui, &self.translator.tr("Fondazioni poligonali per torri"), "PoliTorri", include_bytes!("../../../assets/csharp_icons/CaliffoPrinc__Fondazionipoligonalipertorri1.Image.png"), false);
                    ui.separator();
                    if menu_item_icon(ui, &self.translator.tr("Preferenze Utente"), "Preferenzeutente1.Image", include_bytes!("../../../assets/csharp_icons/CaliffoPrinc__Preferenzeutente1.Image.png"), true) {
                        self.utente_dialog = UtenteDialog::from_ctx(&self.calc_ctx, self.profmultb);
                        self.show_preferenze_window = true;
                        ui.close_menu();
                    }
                    if menu_item_icon(ui, &self.translator.tr("Funzione Ny di Terzaghi"), "FunzNy", include_bytes!("../../../assets/csharp_icons/CaliffoPrinc__FunzioneNydiTerzaghi1.Image.png"), true) {
                        self.funzione_ny_dialog = FunzioneNyDialog::from_all_points(&self.ny_points, &self.project.ny_martin, &self.project.ny_kumbhojkar);
                        self.show_funzione_ny_window = true;
                        ui.close_menu();
                    }
                    if menu_item_icon(ui, &self.translator.tr("Determinazione manuale modulo di taglio G"), "ModG", include_bytes!("../../../assets/csharp_icons/CaliffoPrinc__DeterminazionemanualemoduloditaglioG1.Image.png"), true) {
                        self.manuale_g_dialog = ManualeGDialog::from_project(&self.project, 0.0, 0.0);
                        self.show_manuale_g_window = true;
                        ui.close_menu();
                    }
                    // TerrenoTabTooltip (ex TerrenoTabMouseMove del cpp)
                    if menu_item_icon(ui, &self.translator.tr("Parametri fisici terreno"), "ParamFis", include_bytes!("../../../assets/csharp_icons/CaliffoPrinc__Parametrifisiciterreno1.Image.png"), true) {
                        self.param_terreno_dialog = ParamTerrenoDialog::from_project(&self.project);
                        self.show_param_terreno_window = true;
                        ui.close_menu();
                    }
                    ui.separator();
                    ui.menu_button(&self.translator.tr("Personalizza"), |ui| {
                        if menu_item_icon(ui, &self.translator.tr("Lingua utente"), "LinguaUtente.Image", include_bytes!("../../../assets/csharp_icons/CaliffoPrinc__LinguaUtente.Image.png"), true) { self.language_dialog = LanguageDialog::new(self.translator.lang); self.show_language_window = true; ui.close_menu(); }
                        if menu_item_icon(ui, &self.translator.tr("Unità di misura"), "Unitdimisura1.Image", include_bytes!("../../../assets/csharp_icons/CaliffoPrinc__Unitdimisura1.Image.png"), true) {
                            self.unita_dialog_state = UnitaMisuraState::from_unita(&self.project.unita);
                            self.show_unita_window = true;
                            ui.close_menu();
                        }
                    });
                });
                ui.menu_button(&self.translator.tr("Aiuto"), |ui| {
                    if menu_item_icon(ui, &self.translator.tr("Contenuto"), "Contenuto", include_bytes!("../../../assets/csharp_icons/CaliffoPrinc__Contenuto1.Image.png"), true) {
                        self.help_dialog.active_tab = crate::ui::help::HelpTab::Contenuto;
                        self.show_help_window = true;
                        ui.close_menu();
                    }
                    if menu_item_noicon(ui, &self.translator.tr("Indice"), true) {
                        self.help_dialog.active_tab = crate::ui::help::HelpTab::Indice;
                        self.show_help_window = true;
                        ui.close_menu();
                    }
                    ui.separator();
                    if menu_item_noicon(ui, &self.translator.tr("Controlla versione"), true) {
                        self.updater.check_for_updates(true);
                        ui.close_menu();
                    }
                    ui.separator();
                    if menu_item_icon(ui, &self.translator.tr("Informazioni su..."), "InfoSu", include_bytes!("../../../assets/csharp_icons/CaliffoPrinc__Informazionisu1.Image.png"), true) {
                        self.show_info_window = true;
                        ui.close_menu();
                    }
                });
            });

            ui.separator();
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                let _sz = egui::vec2(26.0, 24.0);
                // Icone sotto il menù
                // FINESTRA PRINCIPALE //
                if toolbar_icon_btn(ui, "Nuovo file", "radioButton1.Image", include_bytes!("../../../assets/csharp_icons/CaliffoPrinc__radioButton1.Image.png")) { *self = Self::new(); }
                if toolbar_icon_btn(ui, "Apri file", "radioButton2.Image", include_bytes!("../../../assets/csharp_icons/CaliffoPrinc__radioButton2.Image.png")) { self.open_dialog(); }
                if toolbar_icon_btn(ui, "Salva file", "SpSalva.Image", include_bytes!("../../../assets/csharp_icons/CaliffoPrinc__SpSalva.Image.png")) {
                    if self.current_file.is_empty() { self.save_dialog(); } else { let p = self.current_file.clone(); self.save_file(std::path::Path::new(&p)); }
                }
                if toolbar_icon_btn(ui, "Salva con nome", "SalvaCome.Image", include_bytes!("../../../assets/csharp_icons/CaliffoPrinc__SalvaCome.Image.png")) { self.save_dialog(); }
                if toolbar_icon_btn(ui, &self.translator.tr("Stampa"), "radioButton5.Image", include_bytes!("../../../assets/csharp_icons/CaliffoPrinc__radioButton5.Image.png")) {
                    self.stampa_dialog = StampaDialog::from_project(&self.project);
                    self.show_stampa_window = true;
                }
                ui.separator();
                if toolbar_icon_btn(ui, "Carichi esterni statici (SLU)", "radioButton6.Image", include_bytes!("../../../assets/csharp_icons/CaliffoPrinc__radioButton6.Image.png")) {
                    self.open_carichi_dialog(0);
                }
                if toolbar_icon_btn(ui, "Carichi esterni sismici", "radioButton7.Image", include_bytes!("../../../assets/csharp_icons/CaliffoPrinc__radioButton7.Image.png")) {
                    self.open_carichi_dialog(1);
                }
                if toolbar_icon_btn(ui, "Carichi statici per teorie globali", "radioButton8.Image", include_bytes!("../../../assets/csharp_icons/CaliffoPrinc__radioButton8.Image.png")) {
                    self.open_carichi_dialog(2);
                }
                if toolbar_icon_btn(ui, "Carichi esterni di esercizio SLE", "radioButton9.Image", include_bytes!("../../../assets/csharp_icons/CaliffoPrinc__radioButton9.Image.png")) {
                    self.open_carichi_dialog(3);
                }
                ui.separator();
                if toolbar_icon_btn(ui, "Fondazione di forma generica", "radioButton10.Image", include_bytes!("../../../assets/csharp_icons/CaliffoPrinc__radioButton10.Image.png")) {
                    self.generica_dialog = GenericaDialog::from_project(&self.project);
                    self.show_generica_window = true;
                }
                if toolbar_icon_btn(ui, "Cedimenti edometrici", "radioButton11.Image", include_bytes!("../../../assets/csharp_icons/CaliffoPrinc__radioButton11.Image.png")) {
                    // Legge la combinazione da considerare
                    self.cedimenti_dialog.numcomb = 0;
                    self.show_cedimenti_window = true;
                }
                if toolbar_icon_btn(ui, &self.translator.tr("Parametri fisici terreno"), "radioButton12.Image", include_bytes!("../../../assets/csharp_icons/CaliffoPrinc__radioButton12.Image.png")) {
                    self.param_terreno_dialog = ParamTerrenoDialog::from_project(&self.project);
                    self.show_param_terreno_window = true;
                }
                ui.separator();
                if toolbar_icon_btn(ui, &self.translator.tr("Esci"), "radioButton13.Image", include_bytes!("../../../assets/csharp_icons/CaliffoPrinc__radioButton13.Image.png")) { ctx.send_viewport_cmd(egui::ViewportCommand::Close); }
            });
        });

        egui::TopBottomPanel::bottom("status_bar").show(ctx, |ui| {
            if modal_open { ui.disable(); }
            ui.horizontal(|ui| {
                let box_st = |ui: &mut egui::Ui, txt: &str| {
                    egui::Frame::none().stroke(egui::Stroke::new(1.0_f32, califfo_colors::BORDER)).inner_margin(egui::Margin::symmetric(6.0, 2.0)).show(ui, |ui| {
                        ui.label(egui::RichText::new(txt).small());
                    });
                };
                let lbl_d = if !self.calc_ctx.prof { "d>1.0: SI" } else { "d>1.0: NO" };
                let lbl_s = if !self.calc_ctx.ffvesic { "s (Vesic) con B' ed L'" } else { "s (Vesic) con B ed L" };
                let lbl_tr = if !self.calc_ctx.solltrsisma { "Vx, My sisma (teorie globali): SI" } else { "Vx, My sisma (teorie globali): NO" };
                box_st(ui, lbl_d); box_st(ui, lbl_s); box_st(ui, lbl_tr);
                box_st(ui, if self.project.gf.manG.manual { "Mod. taglio G utente" } else { "Mod. taglio G automatico" });
                // Disegna prima lo Zoom a destra così resta sempre visibile anche con percorsi file molto lunghi
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    for &(z, lbl) in &[(1.30_f32, "130%"), (1.15_f32, "115%"), (1.0_f32, "100%")] {
                        let sel = (self.ui_zoom - z).abs() < 0.01;
                        if ui.selectable_label(sel, egui::RichText::new(lbl).small()).on_hover_text("Scala ingrandimento interfaccia").clicked() {
                            self.ui_zoom = z;
                        }
                    }
                    ui.label(egui::RichText::new("Zoom:").small());

                    // Fascia centrale a larghezza vincolata con scorrimento orizzontale e tooltip completo
                    let avail = (ui.available_width() - 8.0).max(40.0);
                    ui.allocate_ui_with_layout(
                        egui::vec2(avail, ui.available_height()),
                        egui::Layout::left_to_right(egui::Align::Center),

                        |ui| {
                            egui::ScrollArea::horizontal()
                                .id_salt("status_path_scroll")
                                .max_width(avail)
                                .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::VisibleWhenNeeded)
                                .show(ui, |ui| {
                                    if !self.current_file.is_empty() {
                                        let path_txt = format!("[{}]", self.current_file);
                                        ui.add(egui::Label::new(egui::RichText::new(&path_txt).small()).extend())
                                            .on_hover_text(&self.current_file);
                                    } else if !self.status_msg.is_empty() {
                                        ui.add(egui::Label::new(egui::RichText::new(&self.status_msg).small().color(califfo_colors::FORMULA_NAVY)).extend())
                                            .on_hover_text(&self.status_msg);
                                    }
                                });
                        },
                    );
                });
            });
        });

        egui::SidePanel::right("right_panel")
            .resizable(false)
            .exact_width(460.0)
            .show_separator_line(false)
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().id_salt("right_scroll").auto_shrink([false, false]).show(ui, |ui| {
                    ui.push_id("section_panel", |ui| { self.section_canvas(ui); });
                    ui.add_space(3.0);
                    ui.push_id("inline_avvisi_panel", |ui| {
                        let live_avvisi = crate::ui::avvisi::AvvisiDialog::from_warnings(&self.warnings, true);
                        if crate::ui::avvisi::show_avvisi_inline_panel(ui, &live_avvisi) {
                            self.avvisi_dialog = live_avvisi;
                            self.show_avvisi_window = true;
                        }
                    });
                    ui.add_space(3.0);
                    ui.push_id("results_panel", |ui| { self.results_panel(ui); });
                });
            });

        egui::CentralPanel::default().show(ctx, |ui| {
            if modal_open { ui.disable(); }
            egui::ScrollArea::vertical().id_salt("left_scroll").auto_shrink([false, false]).show(ui, |ui| {
                ui.push_id("theory_panel", |ui| { self.theory_panel(ui); });
                ui.add_space(4.0);

                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.set_width(326.0);
                        self.geometry_panel(ui);
                    });
                    ui.vertical(|ui| {
                        self.operations_panel(ui);
                    });
                });
                ui.add_space(4.0);

                ui.push_id("soil_panel", |ui| { self.soil_panel(ui); });
                ui.add_space(4.0);
                ui.push_id("strato_eq_panel", |ui| { self.strato_eq_panel(ui); });
                ui.add_space(4.0);
                ui.push_id("water_panel", |ui| { self.water_table_panel(ui); });
            });
        });

        if self.show_carichi_window {
            self.carichi_window(ctx);
        }
        if self.show_superficie_rottura_window {
            self.superficie_rottura_window(ctx);
        }
        if self.show_tabella_combinazioni_window {
            let mut open = self.show_tabella_combinazioni_window;
            crate::ui::tabella_combinazioni::show_tabella_combinazioni_window(
                ctx, &mut open, &mut self.tabella_combinazioni_dialog,
                &self.project, &self.calc_ctx, &self.cedimenti_dialog,
            );
            self.show_tabella_combinazioni_window = open;
        }
        if self.show_unita_window {
            let mut open = self.show_unita_window;
            match crate::ui::unita_misura::show_unita_misura_dialog(ctx, &mut open, &mut self.unita_dialog_state) {
                UnitaDialogResult::Ok => {
                    self.unita_dialog_state.apply_to(&mut self.project.unita);
                    self.show_unita_window = false;
                    self.dirty = true;
                }
                UnitaDialogResult::Cancel => {
                    self.show_unita_window = false;
                }
                UnitaDialogResult::None => {
                    self.show_unita_window = open;
                }
            }
        }

        if self.show_parametri_window {
            let mut open = self.show_parametri_window;
            match crate::ui::parametri_normativi::show_parametri_dialog(ctx, &mut open, &mut self.parametri_dialog) {
                ParametriDialogResult::Ok => {
                    if self.parametri_dialog.apply_to(&mut self.project.m, &mut self.project.r) {
                        self.show_parametri_window = false;
                        self.dirty = true;
                    } else {
                        self.show_magagna_parametri = true;
                    }
                }
                ParametriDialogResult::Cancel => {
                    self.show_parametri_window = false;
                }
                ParametriDialogResult::None => {
                    self.show_parametri_window = open;
                }
            }
        }

        if self.show_magagna_parametri {
            egui::Window::new("CALIFFO")
                .collapsible(false)
                .resizable(false)
                .show(ctx, |ui| {
                    // Stampa i dati che non si modificano ad ogni combinazione
                    ui.label("Nessuno dei parametri può essere nullo\nI parametri che erano nulli sono stati posti pari ad 1.0\nControlla nuovamente ed inserisci i valori corretti");
                    if ui.button("OK").clicked() {
                        self.show_magagna_parametri = false;
                    }
                });
        }

        if self.show_confronto_window {
            let mut open = self.show_confronto_window;
            crate::ui::confronto::show_confronto_dialog(ctx, &mut open, &mut self.confronto_dialog, &self.project);
            self.show_confronto_window = open;
        }

        if self.show_preferenze_window {
            let mut open = self.show_preferenze_window;
            match crate::ui::preferenze_utente::show_utente_dialog(ctx, &mut open, &mut self.utente_dialog) {
                UtenteDialogResult::Ok => {
                    self.utente_dialog.apply_to_ctx(&mut self.calc_ctx, &mut self.profmultb);
                    self.show_preferenze_window = false;
                    self.dirty = true;
                }
                UtenteDialogResult::Cancel => {
                    self.show_preferenze_window = false;
                }
                UtenteDialogResult::None => {
                    self.show_preferenze_window = open;
                }
            }
        }

        if self.show_cedimenti_window {
            let mut open = self.show_cedimenti_window;
            crate::ui::cedimenti::show_cedimenti_dialog(ctx, &mut open, &mut self.cedimenti_dialog, &self.project);
            self.show_cedimenti_window = open;
        }

        if self.show_fox_window {
            let mut open = self.show_fox_window;
            crate::ui::cedimenti_fox::show_cedimenti_fox_dialog(ctx, &mut open, &mut self.fox_dialog, &self.project);
            self.show_fox_window = open;
        }

        if self.show_bowles_window {
            let mut open = self.show_bowles_window;
            crate::ui::cedimenti_bowles::show_cedimenti_bowles_dialog(ctx, &mut open, &mut self.bowles_dialog, &self.project);
            self.show_bowles_window = open;
        }
        if self.show_mayne_poulos_window {
            let mut open = self.show_mayne_poulos_window;
            crate::ui::cedimenti_mayne_poulos::show_cedimenti_mayne_poulos_dialog(ctx, &mut open, &mut self.mayne_poulos_dialog, &self.project);
            self.show_mayne_poulos_window = open;
        }
        if self.show_bulbo_window {
            let mut open = self.show_bulbo_window;
            crate::ui::bulbo_tensioni::show_bulbo_tensioni_dialog(ctx, &mut open, &mut self.bulbo_dialog, &self.project);
            self.show_bulbo_window = open;
        }
        // Salvataggio screenshot PNG richiesto da moduli grafici (es. Consolidazione)
        let mut shot_img = None;
        ctx.input(|i| {
            for ev in &i.events {
                if let egui::Event::Screenshot { image, .. } = ev {
                    shot_img = Some(image.clone());
                }
            }
        });
        if let Some(img) = shot_img {
            if let Some(p) = rfd::FileDialog::new().add_filter("PNG", &["png"]).set_file_name("grafico_califfo.png").save_file() {
                let (w, h) = (img.width() as u32, img.height() as u32);
                let mut raw = Vec::with_capacity((w * h * 4) as usize);
                for px in &img.pixels { raw.extend_from_slice(&[px.r(), px.g(), px.b(), px.a()]); }
                if let Some(buf) = image::RgbaImage::from_raw(w, h, raw) {
                    let _ = buf.save(&p);
                    self.consolidazione_dialog.status_msg = format!("Salvato PNG: {}", p.display());
                }
            }
        }
        if self.show_schmertmann_window {
            let mut open = self.show_schmertmann_window;
            crate::ui::schmertmann::show_schmertmann_dialog(ctx, &mut open, &mut self.schmertmann_dialog, &self.project);
            self.show_schmertmann_window = open;
        }
        if self.show_skempton_window {
            let mut open = self.show_skempton_window;
            crate::ui::skempton_bjerrum::show_skempton_bjerrum_dialog(ctx, &mut open, &mut self.skempton_dialog, &self.project);
            self.show_skempton_window = open;
        }
        if self.show_consolidazione_window {
            let mut open = self.show_consolidazione_window;
            crate::ui::consolidazione::show_consolidazione_dialog(ctx, &mut open, &mut self.consolidazione_dialog, &mut self.project);
            self.show_consolidazione_window = open;
        }

        if self.show_sisma_window {
            let mut open = self.show_sisma_window;
            match crate::ui::sisma_dm2008::show_sisma_dm2008_dialog(ctx, &mut open, &mut self.sisma_dialog) {
                SismaDM2008Result::Ok => {
                    self.sisma_dialog.apply_to_sis(&mut self.project.gf.sis);
                    self.show_sisma_window = false;
                    self.dirty = true;
                }
                SismaDM2008Result::Cancel => {
                    self.show_sisma_window = false;
                }
                SismaDM2008Result::None => {
                    self.show_sisma_window = open;
                }
            }
        }

        if self.show_generica_window {
            let mut open = self.show_generica_window;
            match crate::ui::generica::show_generica_dialog(ctx, &mut open, &mut self.generica_dialog, &self.project) {
                GenericaDialogResult::Ok => {
                    self.generica_dialog.apply_to_project(&mut self.project);
                    self.show_generica_window = false;
                    self.dati_fond_dialog = crate::ui::dati_fond::DatiFondDialog::from_project(&self.project);
                    self.show_dati_fond_window = true;
                    self.dirty = true;
                }
                GenericaDialogResult::Cancel => {
                    self.show_generica_window = false;
                }
                GenericaDialogResult::None => {
                    self.show_generica_window = open;
                }
            }
        }             

        
        
        if self.show_param_terreno_window {
            let mut open = self.show_param_terreno_window;
            match crate::ui::param_terreno::show_param_terreno_dialog(ctx, &mut open, &mut self.param_terreno_dialog, &self.project.unita) {
                ParamTerrenoResult::Ok => {
                    self.param_terreno_dialog.apply_to_project(&mut self.project);
                    self.show_param_terreno_window = false;
                    self.dirty = true;
                }
                ParamTerrenoResult::Cancel => {
                    self.show_param_terreno_window = false;
                }
                ParamTerrenoResult::None => {
                    self.show_param_terreno_window = open;
                }
            }
        }

        if self.show_manuale_g_window {
            let mut open = self.show_manuale_g_window;
            if crate::ui::manuale_g::show_manuale_g_dialog(ctx, &mut open, &mut self.manuale_g_dialog, &self.project.unita) {
                self.manuale_g_dialog.apply_to_project(&mut self.project);
                self.show_manuale_g_window = false;
                self.dirty = true;
            } else {
                self.show_manuale_g_window = open;
            }
        }

        if self.show_funzione_ny_window {
            let mut open = self.show_funzione_ny_window;
            let def_pts = crate::ui::funzione_ny::default_terzaghi_ny();
            match crate::ui::funzione_ny::show_funzione_ny_dialog(ctx, &mut open, &mut self.funzione_ny_dialog, &def_pts) {
                FunzioneNyResult::Ok => {
                    let (t_pts, m_pts, k_pts) = self.funzione_ny_dialog.to_all_points();
                    self.ny_points = t_pts.clone();
                    self.project.ny_terzaghi = t_pts;
                    self.project.ny_martin = m_pts;
                    self.project.ny_kumbhojkar = k_pts;
                    self.sync_ny_tables_to_ctx();
                    self.show_funzione_ny_window = false;
                    self.dirty = true;
                }
                FunzioneNyResult::Cancel => {
                    self.show_funzione_ny_window = false;
                }
                FunzioneNyResult::None => {
                    self.show_funzione_ny_window = open;
                }
            }
        }

                if self.show_simbologia_window {
            let mut open = self.show_simbologia_window;
            // Stampa dati preferenze e piccola simbologia
            crate::ui::simbologia::show_simbologia_dialog(ctx, &mut open, self.project.gf.teoria);
            self.show_simbologia_window = open;
        }

        if self.show_avvisi_window {
            let mut open = self.show_avvisi_window;
            crate::ui::avvisi::show_avvisi_dialog(ctx, &mut open, &self.avvisi_dialog);
            self.show_avvisi_window = open;
        }

        if self.show_stampa_window {
            self.sync_cedimenti_to_project();
            let mut open = self.show_stampa_window;
            match crate::ui::stampa::show_stampa_dialog(ctx, &mut open, &mut self.stampa_dialog) {
                StampaDialogResult::Ok => {
                    // P4: guardia di non-rientranza — se un export è già in corso,
                    // non avviarne un altro; la richiesta viene ignorata.
                    if self.export_rx.is_some() {
                        self.show_stampa_window = false;
                    } else {
                    let nome_clf = if self.current_file.is_empty() {
                        "Nuovo.clf".to_string()
                    } else {
                        std::path::Path::new(&self.current_file)
                            .file_name()
                            .and_then(|s| s.to_str())
                            .unwrap_or(self.current_file.as_str())
                            .to_string()
                    };
                    // P4: i dialog rfd restano sul main thread; risolviamo il percorso
                    // di output qui, prima di passare il lavoro al worker.
                    let output_path = match self.stampa_dialog.formato {
                        FormatoStampa::Docx => rfd::FileDialog::new().set_file_name("Relazione_Califfo.doc").save_file(),
                        FormatoStampa::Pdf => rfd::FileDialog::new().set_file_name("Relazione_Califfo.pdf").save_file(),
                        FormatoStampa::Stampante => None,
                    };
                    // P4: sposta la generazione del tabulato e la scrittura dei file su un
                    // worker thread, così la UI non si blocca durante l'export.
                    let project = self.project.clone();
                    let stampa_dialog = self.stampa_dialog.clone();
                    let calc_ctx = self.calc_ctx.clone();
                    let (tx, rx) = std::sync::mpsc::channel();
                    std::thread::spawn(move || {
                    let rtf = crate::ui::stampa::genera_tabulato_rtf(&project, &stampa_dialog, &calc_ctx, &nome_clf);
                    // Setta la dimensione della pagina della sezione
                    match stampa_dialog.formato {
                        FormatoStampa::Docx => {
                            if let Some(path) = output_path {
                                let _ = std::fs::write(&path, rtf);
                                #[cfg(target_os = "macos")]
                                {
                                    let _ = std::process::Command::new("open").arg(&path).spawn();
                                }
                                #[cfg(target_os = "windows")]
                                {
                                    let _ = std::process::Command::new("cmd")
                                        .args(["/C", "start", "", path.to_str().unwrap_or("")])
                                        .spawn();
                                }
                            }
                        }
                        FormatoStampa::Pdf => {
                            if let Some(path) = output_path {
                                #[cfg(target_os = "macos")]
                                {
                                    let tmp_rtf = std::env::temp_dir().join("califfo_report.rtf");
                                    let _ = std::fs::write(&tmp_rtf, &rtf);
                                    if let Ok(out) = std::process::Command::new("/usr/sbin/cupsfilter")
                                        .args(["-m", "application/pdf", tmp_rtf.to_str().unwrap_or("")])
                                        .output()
                                    {
                                        if !out.stdout.is_empty() {
                                            let _ = std::fs::write(&path, &out.stdout);
                                            let _ = std::process::Command::new("open").arg(&path).spawn();
                                        }
                                    }
                                }
                                #[cfg(target_os = "windows")]
                                {
                                    use std::os::windows::process::CommandExt;
                                    let tmp_html = std::env::temp_dir().join("califfo_report.html");
                                    let _ = std::fs::write(&tmp_html, crate::ui::stampa::rtf_to_html_stampa(&rtf));
                                    let html_url = format!("file:///{}", tmp_html.to_string_lossy().replace('\\', "/"));
                                    let pf = std::env::var("ProgramFiles").unwrap_or_else(|_| r"C:\Program Files".into());
                                    let pf86 = std::env::var("ProgramFiles(x86)").unwrap_or_else(|_| r"C:\Program Files (x86)".into());
                                    let loc = std::env::var("LOCALAPPDATA").unwrap_or_default();
                                    let browsers = [
                                        format!(r"{}\Microsoft\Edge\Application\msedge.exe", pf86),
                                        format!(r"{}\Microsoft\Edge\Application\msedge.exe", pf),
                                        format!(r"{}\Microsoft\Edge\Application\msedge.exe", loc),
                                        format!(r"{}\Google\Chrome\Application\chrome.exe", pf),
                                        format!(r"{}\Google\Chrome\Application\chrome.exe", pf86),
                                    ];
                                    let _ = std::fs::remove_file(&path);
                                    let mut ok_pdf = false;
                                    for br in &browsers {
                                        if std::path::Path::new(br).exists() {
                                            let st = std::process::Command::new(br).creation_flags(0x08000000)
                                                .args(["--headless", "--disable-gpu", "--no-pdf-header-footer", &format!("--print-to-pdf={}", path.to_string_lossy()), &html_url])
                                                .status().map(|s| s.success()).unwrap_or(false);
                                            if st && path.exists() { ok_pdf = true; break; }
                                        }
                                    }
                                    if ok_pdf {
                                        let _ = std::process::Command::new("cmd").creation_flags(0x08000000).args(["/C", "start", "", path.to_str().unwrap_or("")]).spawn();
                                    } else {
                                        let _ = std::process::Command::new("cmd").creation_flags(0x08000000).args(["/C", "start", "", tmp_html.to_str().unwrap_or("")]).spawn();
                                    }
                                }
                            }
                        }
                        FormatoStampa::Stampante => {
                            let tmp_rtf = std::env::temp_dir().join("califfo_print.rtf");
                            let _ = std::fs::write(&tmp_rtf, &rtf);
                            #[cfg(target_os = "macos")]
                            { let _ = std::process::Command::new("open").args(["-a", "Preview", tmp_rtf.to_str().unwrap_or("")]).spawn(); }
                            #[cfg(target_os = "windows")]
                            {
                                use std::os::windows::process::CommandExt;
                                let ok_w = std::process::Command::new("write.exe").creation_flags(0x08000000).args(["/p", tmp_rtf.to_str().unwrap_or("")]).status().map(|s| s.success()).unwrap_or(false);
                                if !ok_w {
                                    let tmp_html = std::env::temp_dir().join("califfo_print.html");
                                    let html = crate::ui::stampa::rtf_to_html_stampa(&rtf).replace("</body>", "<script>window.onload=function(){window.print();};</script></body>");
                                    let _ = std::fs::write(&tmp_html, &html);
                                    let _ = std::process::Command::new("cmd").creation_flags(0x08000000).args(["/C", "start", "", tmp_html.to_str().unwrap_or("")]).spawn();
                                }
                            }
                        }
                    }
                    let _ = tx.send(());
                    });
                    self.export_rx = Some(rx);
                    self.export_ctx = Some(ctx.clone());
                    self.show_stampa_window = false;
                    }
                }
                StampaDialogResult::Cancel => { self.show_stampa_window = false; }
                StampaDialogResult::None => { self.show_stampa_window = open; }
            }
        }

        if self.show_dati_fond_window {
            let mut open = self.show_dati_fond_window;
            match crate::ui::dati_fond::show_dati_fond_dialog(ctx, &mut open, &mut self.dati_fond_dialog, &self.project, &self.generica_dialog.geo) {
                crate::ui::dati_fond::DatiFondResult::Ok => {
                    self.dati_fond_dialog.apply_to_project(&mut self.project, &self.generica_dialog.geo);
                    self.show_dati_fond_window = false;
                    self.dirty = true;
                }
                crate::ui::dati_fond::DatiFondResult::Cancel => {
                    self.show_dati_fond_window = false;
                }
                crate::ui::dati_fond::DatiFondResult::None => {
                    self.show_dati_fond_window = open;
                }
            }
        }

        crate::updater::show_updater_dialog(ctx, &mut self.updater);

        if self.show_help_window {
            let mut open = self.show_help_window;
            crate::ui::help::show_help_dialog(ctx, &mut open, &mut self.help_dialog);
            self.show_help_window = open;
        }

        if self.show_language_window {
            let mut open = self.show_language_window;
            match crate::ui::language::show_language_dialog(ctx, &mut open, &mut self.language_dialog) {
                LanguageDialogResult::Ok => { let new_lang = AppLanguage::from_indice(self.language_dialog.indice); self.translator.lang = new_lang; crate::ui::language::set_global_language(new_lang); self.show_language_window = false; }
                LanguageDialogResult::Cancel => { self.show_language_window = false; }
                LanguageDialogResult::None => { self.show_language_window = open; }
            }
        }

        if self.show_info_window {
            let mut open = self.show_info_window;
            crate::ui::info::show_info_dialog(ctx, &mut open, "2.6.0", "Dicembre 2026");
            self.show_info_window = open;
        }

        // fine di update
    }
}

