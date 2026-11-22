// src/ui/app.rs
/* ==========================================================================
 * Finestra principale progetto CALIFFO (Interfaccia Grafica)
 *
 * Scopo          : Gestire il layout principale, i pannelli di input e la
 *                  visualizzazione dei risultati di calcolo della capacita'
 *                  portante delle fondazioni superficiali.
 *
 * Implementazione: Traduzione da C# (WinForms) a Rust (egui/eframe).
 *                  Corrisponde al form "FrmMain" di CALIFFO 1.7.0.0.
 *
 * Layout         :
 *                  - SidePanel destro: Sezione/Stratigrafia + Risultati
 *                  - CentralPanel:
 *                    * In alto: Teoria statica di base (tutta la larghezza)
 *                    * Riga: Geometria (Grid 4 col) | Operazioni sui risultati
 *                    * Sotto: Terreno (Grid 9 col) + Falda (tutta la larghezza)
 *                  - Finestra modale: Combinazioni di carico (10 righe editabili)
 *
 * Note           : Uso egui::Grid per allineare label+input come WinForms.
 *
 * File C# di riferimento: FrmMain.cs, GlobalMembers.cs, MathEngine.cs.
 * Autore         : Adattamento per r4d-Califfo
 * ========================================================================== */

use eframe::egui;
use crate::models::CaliffoProject;
use crate::math_engine;
use crate::constants;

mod califfo_colors {
    use eframe::egui::Color32;
    pub const BG_MAIN: Color32 = Color32::from_rgb(212, 208, 200);
    pub const BG_PANEL: Color32 = Color32::from_rgb(240, 240, 240);
    pub const BORDER: Color32 = Color32::from_rgb(128, 128, 128);
    pub const TEXT: Color32 = Color32::from_rgb(0, 0, 0);
    pub const RESULT_OK: Color32 = Color32::from_rgb(0, 128, 0);
    pub const RESULT_WARN: Color32 = Color32::from_rgb(200, 0, 0);
    pub const INPUT_BG: Color32 = Color32::from_rgb(255, 255, 255);
    pub const TABLE_HEADER: Color32 = Color32::from_rgb(220, 220, 220);
    pub const TABLE_CELL: Color32 = Color32::from_rgb(255, 255, 255);
    pub const FORMULA_RED: Color32 = Color32::from_rgb(180, 0, 0);
    pub const HEADER_BEIGE: Color32 = Color32::from_rgb(220, 210, 180);
    pub const CELL_GREEN: Color32 = Color32::from_rgb(200, 230, 200);
    pub const CELL_EMPTY: Color32 = Color32::from_rgb(230, 230, 230);
    pub const BOX_AZZURRO: Color32 = Color32::from_rgb(180, 220, 240);
    pub const BOX_ARANCIONE: Color32 = Color32::from_rgb(250, 205, 160);
    pub const BOX_VERDE: Color32 = Color32::from_rgb(150, 220, 150);
    pub const BOX_ROSSO: Color32 = Color32::from_rgb(240, 150, 150);
}

/// Formatta un f64 con 2 decimali e virgola decimale (stile C#/italiano)
fn it2(v: f64) -> String { format!("{:.2}", v).replace('.', ",") }
/// Formatta un f64 con 3 decimali e virgola decimale
fn it3(v: f64) -> String { format!("{:.3}", v).replace('.', ",") }

pub struct CaliffoApp {
    pub project: CaliffoProject,
    pub selected_theory: usize,
    pub qult_result: f64,
    pub nc_val: f64, pub nq_val: f64, pub ny_val: f64,
    pub sc_val: f64, pub sq_val: f64, pub sy_val: f64,
    pub dc_val: f64, pub dq_val: f64, pub dy_val: f64,
    pub ic_val: f64, pub iq_val: f64, pub iy_val: f64,
    pub bc_val: f64, pub bq_val: f64, pub by_val: f64,
    pub gc_val: f64, pub gq_val: f64, pub gy_val: f64,
    pub pc_val: f64, pub pq_val: f64, pub py_val: f64,
    // Parametri strato equivalente
    pub eq_gamma2: f64,
    pub eq_fi: f64,
    pub eq_C: f64,
    pub eq_Eed: f64,
    pub eq_Dr: f64,
    pub eq_sigma: f64,
    pub ec_val: f64, pub eq_val: f64, pub ey_val: f64,
    pub rscorr_result: f64,
    pub inp_N: f64,
    pub inp_Vx: f64,
    pub inp_Vy: f64,
    pub inp_Be: f64,
    pub inp_Le: f64,
    pub be_val: f64, pub le_val: f64, pub qp_val: f64,
    dirty: bool,
    current_comb: usize,
    pub warnings: Vec<String>,
    pub current_file: String,
    pub sismiche_attive: bool,
    pub show_dati_sismici: bool,
    pub show_carichi_window: bool,
    pub prof: bool,  // Flag per status bar d>1.0 (default false = SI')
    pub active_canvas_tab: usize,
    pub show_sup_rot_window: bool, // Flag for surface of failure window
    pub surface_of_failure: Option<SurfaceOfFailure>, // Surface of failure data
}

impl CaliffoApp {
    pub fn new() -> Self {
        Self {
            project: CaliffoProject::default(),
            selected_theory: 0,
            qult_result: 0.0,
            nc_val: 0.0, nq_val: 0.0, ny_val: 0.0,
            sc_val: 1.0, sq_val: 1.0, sy_val: 1.0,
            dc_val: 1.0, dq_val: 1.0, dy_val: 1.0,
            ic_val: 1.0, iq_val: 1.0, iy_val: 1.0,
            bc_val: 1.0, bq_val: 1.0, by_val: 1.0,
            gc_val: 1.0, gq_val: 1.0, gy_val: 1.0,
            pc_val: 1.0, pq_val: 1.0, py_val: 1.0,
            eq_gamma2: 0.0,
            eq_fi: 0.0,
            eq_C: 0.0,
            eq_Eed: 0.0,
            eq_Dr: 0.0,
            eq_sigma: 0.0,
            ec_val: 1.0, eq_val: 1.0, ey_val: 1.0,
            rscorr_result: 0.0,
            inp_N: 0.0,
            inp_Vx: 0.0,
            inp_Vy: 0.0,
            inp_Be: 0.0,
            inp_Le: 0.0,
            be_val: 1.0, le_val: 2.0, qp_val: 9.0,
            dirty: true,
            current_comb: 0,
            warnings: Vec::new(),
            current_file: String::new(),
            sismiche_attive: false,
            show_dati_sismici: false,
            show_carichi_window: false,
            prof: false,
            active_canvas_tab: 0,
        }
    }

    fn load_file(&mut self, path: &std::path::Path) {
        match crate::models::CaliffoProject::load(path) {
            Ok(project) => {
                self.project = project;
                self.current_file = path.to_string_lossy().to_string();
                self.selected_theory = self.project.gf.teoria as usize;
                self.dirty = true;
                self.warnings.clear();
                self.warnings.push(format!("File caricato: {}", self.current_file));
            }
            Err(e) => self.warnings.push(format!("Errore caricamento: {}", e)),
        }
    }

    fn save_file(&mut self, path: &std::path::Path) {
        match self.project.save(path) {
            Ok(_) => {
                self.current_file = path.to_string_lossy().to_string();
                self.warnings.clear();
                self.warnings.push(format!("File salvato: {}", self.current_file));
            }
            Err(e) => self.warnings.push(format!("Errore salvataggio: {}", e)),
        }
    }

    fn open_dialog(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("File CALIFFO", &["clf"])
            .set_title("Apri progetto CALIFFO")
            .pick_file()
        { self.load_file(&path); }
    }

    fn save_dialog(&mut self) {
        let default_name = if self.current_file.is_empty() {
            "nuovo_progetto.clf".to_string()
        } else { self.current_file.clone() };
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("File CALIFFO", &["clf"])
            .set_file_name(&default_name)
            .set_title("Salva progetto CALIFFO")
            .save_file()
        { self.save_file(&path); }
    }

    fn calculate(&mut self) {
        self.warnings.clear();
        let calc_ctx = math_engine::CalcContext::default();
        
        // Parametri M di default (fattori parziali = 1.0 per calcolo base)
        let m = [
            crate::models::ParametriM { mtanfi: 1.0, mcpk: 1.0, mcuk: 1.0, My: 1.0 },
            crate::models::ParametriM { mtanfi: 1.0, mcpk: 1.0, mcuk: 1.0, My: 1.0 },
        ];

        // CHIAMA IL MOTORE COMPLETO: calcola strato equivalente, sigma, q, proiezione sollecitazioni
        let inp = math_engine::riempi_input(
            &self.project.gf,
            &self.project.soll_st,
            self.current_comb,
            self.project.gf.teoria,
            &m,
            &mut self.warnings,
        );

        // Salva i parametri dello strato equivalente per la visualizzazione in UI
        self.eq_gamma2 = inp.gamma2;
        self.eq_fi = inp.fi;
        self.eq_C = inp.C;
        self.eq_Eed = inp.Eed;
        self.eq_Dr = inp.Dr;
        self.eq_sigma = inp.sigma;

        self.nc_val = math_engine::Nc(inp.fi, inp.teoria);
        self.nq_val = math_engine::Nq(inp.fi, inp.teoria);
        self.ny_val = math_engine::Ny(inp.fi, inp.teoria, constants::STANDARD, &calc_ctx).value;

        self.sc_val = math_engine::Sc(inp.Bv, inp.Lv, inp.Be, inp.Le, inp.D, inp.C, inp.fi, inp.Vx, inp.Vy, inp.N, inp.teoria, &calc_ctx);
        self.sq_val = math_engine::Sq(inp.Bv, inp.Lv, inp.Be, inp.Le, inp.D, inp.C, inp.fi, inp.Vx, inp.Vy, inp.N, inp.teoria, &calc_ctx);
        self.sy_val = math_engine::Sy(inp.Bv, inp.Lv, inp.Be, inp.Le, inp.C, inp.fi, inp.Vx, inp.Vy, inp.N, inp.eta, inp.teoria, &calc_ctx);

        self.dc_val = math_engine::Dc(inp.D, inp.Bv, inp.Lv, inp.Be, inp.fi, inp.teoria, calc_ctx.prof, &calc_ctx);
        self.dq_val = math_engine::Dq(inp.D, inp.Bv, inp.Lv, inp.Be, inp.fi, inp.teoria, calc_ctx.prof, &calc_ctx);
        self.dy_val = math_engine::Dy(inp.D, inp.Bv, inp.Lv, inp.fi, inp.teoria, calc_ctx.prof);

        self.ic_val = math_engine::Ic(inp.Bv, inp.Lv, inp.Be, inp.Le, inp.C, inp.fi, inp.Vx, inp.Vy, inp.N, inp.teoria, &calc_ctx);
        self.iq_val = math_engine::Iq(inp.Bv, inp.Lv, inp.Be, inp.Le, inp.C, inp.fi, inp.Vx, inp.Vy, inp.N, inp.teoria, &calc_ctx);
        self.iy_val = math_engine::Iy(inp.Bv, inp.Lv, inp.Be, inp.Le, inp.C, inp.fi, inp.Vx, inp.Vy, inp.N, inp.eta, inp.teoria, &calc_ctx);

        self.bc_val = math_engine::Bc(inp.eta, inp.fi, inp.teoria);
        self.bq_val = math_engine::Bq(inp.eta, inp.fi, inp.teoria);
        self.by_val = math_engine::By(inp.eta, inp.fi, inp.teoria);

        self.gc_val = math_engine::Gc(inp.beta, inp.fi, inp.teoria);
        self.gq_val = math_engine::Gq(inp.beta, inp.fi, inp.teoria);
        self.gy_val = math_engine::Gy(inp.beta, inp.fi, inp.teoria);

        // pc, pq, py verranno aggiornati dal risultato di Qlim
        // ec, eq, ey verranno aggiornati dal risultato di Qlim

        self.be_val = inp.Be / 100.0;
        self.le_val = inp.Le / 100.0;
        self.qp_val = inp.q * 100.0;

        let qlim_res = math_engine::Qlim(&inp, &calc_ctx);
        self.qult_result = qlim_res.qult;
        self.pc_val = qlim_res.pc;
        self.pq_val = qlim_res.pq;
        self.py_val = qlim_res.py;
        
        // I parametri eq_* sono già stati salvati correttamente alle righe 175-180 da riempi_input()
        self.ec_val = qlim_res.ec;
        self.eq_val = qlim_res.eq;
        self.ey_val = qlim_res.ey;
        self.rscorr_result = math_engine::calcola_rscorrimento(&inp, inp.sisma, 1.0, 1.0, 1.25, 0.8, 0.0, false) * 0.01;  // default C#: fattGst=1.0, fattCst=0.8; ×0.01 daN→kN
        self.inp_N = inp.N;
        self.inp_Vx = inp.Vx;
        self.inp_Vy = inp.Vy;
        self.inp_Be = inp.Be;
        self.inp_Le = inp.Le;

        self.dirty = false;
    }
}

impl eframe::App for CaliffoApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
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
        visuals.selection.bg_fill = califfo_colors::BG_PANEL;
        visuals.selection.stroke = egui::Stroke::new(1.0_f32, califfo_colors::TEXT);
        ctx.set_visuals(visuals);
        ctx.style_mut(|s| s.spacing.scroll.bar_width = 6.0);

        if self.dirty { self.calculate(); }

        egui::TopBottomPanel::top("menu_bar").show(ctx, |ui| {
            egui::menu::bar(ui, |ui| {
                ui.menu_button("File", |ui| {
                    if ui.button("Nuovo").clicked() { self.project = CaliffoProject::default(); self.current_file.clear(); self.dirty = true; }
                    if ui.button("Apri...").clicked() { self.open_dialog(); }
                    if ui.button("Salva").clicked() {
                        if self.current_file.is_empty() { self.save_dialog(); }
                        else { let p = self.current_file.clone(); self.save_file(std::path::Path::new(&p)); }
                    }
                    if ui.button("Salva con nome...").clicked() { self.save_dialog(); }
                    ui.separator();
                    if ui.button("Esci").clicked() { ctx.send_viewport_cmd(egui::ViewportCommand::Close); }
                });
                ui.menu_button("Carichi", |ui| {
                    if ui.button("Modifica combinazioni...").clicked() {
                        self.show_carichi_window = true;
                    }
                });
                ui.menu_button("Cedimenti", |ui| { let _ = ui.button("Calcola cedimenti..."); });
                ui.menu_button("Strumenti", |ui| { let _ = ui.button("Unita' di misura..."); let _ = ui.button("Limitazioni Ny..."); });
                ui.menu_button("Aiuto", |ui| { let _ = ui.button("Informazioni su r4d-Califfo..."); });
            });
        });

        egui::TopBottomPanel::bottom("status_bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(format!("d>1.0: {}", if !self.prof { "SI" } else { "NO" }));
                ui.separator();
                ui.label("s (Vesic) con B' ed L'");
                ui.separator();
                ui.label(format!("Vx, My sisma (teorie globali): {}", if self.project.gf.sisma > 0 { "SI" } else { "NO" }));
                ui.separator();
                if !self.current_file.is_empty() { ui.label(format!("File: {}", self.current_file)); }
                else { ui.label("Progetto nuovo (non salvato)"); }
            });
        });

        egui::SidePanel::right("right_panel").default_width(450.0).resizable(true)
            .resizable(false)
            .exact_width(500.0)
            .show_separator_line(false)
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().id_salt("right_scroll").auto_shrink([false, false]).show(ui, |ui| {
                    ui.push_id("section_panel", |ui| { self.section_canvas(ui); });
                    ui.separator();
                    ui.push_id("results_panel", |ui| { self.results_panel(ui); });
                    if !self.warnings.is_empty() {
                        ui.separator();
                        ui.push_id("warnings_panel", |ui| { self.warnings_panel(ui); });
                    }
                });
            });

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.push_id("theory_panel", |ui| { self.theory_panel(ui); });
            ui.separator();

            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.set_width(420.0);
                    self.geometry_panel(ui);
                });
                ui.separator();
                ui.vertical(|ui| {
                    self.operations_panel(ui);
                });
            });
            ui.separator();

            ui.push_id("soil_panel", |ui| { self.soil_panel(ui); });
            ui.separator();
            ui.push_id("strato_eq_panel", |ui| { self.strato_eq_panel(ui); });
            ui.separator();
            ui.push_id("water_panel", |ui| { self.water_table_panel(ui); });
        });

        if self.show_carichi_window {
            self.carichi_window(ctx);
        }
    }
}

impl CaliffoApp {
    fn carichi_window(&mut self, ctx: &egui::Context) {
        egui::Window::new("Combinazioni di carico")
            .open(&mut self.show_carichi_window)
            .resizable(true)
            .default_size([600.0, 400.0])
            .show(ctx, |ui| {
                ui.label("Modifica le 10 combinazioni di carico (N, Vx, Vy, Mx, My):");
                ui.add_space(10.0);
                
                egui::Frame::none().fill(califfo_colors::TABLE_HEADER).inner_margin(4.0).show(ui, |ui| {
                    ui.columns(7, |cols| {
                        cols[0].label(egui::RichText::new("Comb.").strong());
                        cols[1].label(egui::RichText::new("N (kN)").strong());
                        cols[2].label(egui::RichText::new("Vx (kN)").strong());
                        cols[3].label(egui::RichText::new("Vy (kN)").strong());
                        cols[4].label(egui::RichText::new("Mx (kN·m)").strong());
                        cols[5].label(egui::RichText::new("My (kN·m)").strong());
                        cols[6].label(egui::RichText::new("Attiva").strong());
                    });
                });
                
                for i in 0..10 {
                    let is_active = self.current_comb == i;
                    let bg = if is_active {
                        califfo_colors::TABLE_HEADER
                    } else {
                        califfo_colors::TABLE_CELL
                    };
                    
                    egui::Frame::none().fill(bg).inner_margin(4.0).show(ui, |ui| {
                        ui.columns(7, |cols| {
                            cols[0].label(format!("{}", i + 1));
                            
                            let mut n_kn = self.project.soll_st.N[i] as f64 / 100.0;
                            if cols[1].add(egui::DragValue::new(&mut n_kn).speed(1.0)).changed() {
                                self.project.soll_st.N[i] = (n_kn * 100.0) as f32;
                                self.dirty = true;
                            }
                            
                            let mut vx_kn = self.project.soll_st.Vx[i] as f64 / 100.0;
                            if cols[2].add(egui::DragValue::new(&mut vx_kn).speed(1.0)).changed() {
                                self.project.soll_st.Vx[i] = (vx_kn * 100.0) as f32;
                                self.dirty = true;
                            }
                            
                            let mut vy_kn = self.project.soll_st.Vy[i] as f64 / 100.0;
                            if cols[3].add(egui::DragValue::new(&mut vy_kn).speed(1.0)).changed() {
                                self.project.soll_st.Vy[i] = (vy_kn * 100.0) as f32;
                                self.dirty = true;
                            }
                            
                            let mut mx_knm = self.project.soll_st.Mx[i] as f64 / 10000.0;
                            if cols[4].add(egui::DragValue::new(&mut mx_knm).speed(0.1)).changed() {
                                self.project.soll_st.Mx[i] = (mx_knm * 10000.0) as f32;
                                self.dirty = true;
                            }
                            
                            let mut my_knm = self.project.soll_st.My[i] as f64 / 10000.0;
                            if cols[5].add(egui::DragValue::new(&mut my_knm).speed(0.1)).changed() {
                                self.project.soll_st.My[i] = (my_knm * 10000.0) as f32;
                                self.dirty = true;
                            }
                            
                            if cols[6].radio(is_active, "").clicked() {
                                self.current_comb = i;
                                self.dirty = true;
                            }
                        });
                    });
                }
                
                ui.add_space(10.0);
                ui.label(egui::RichText::new("Nota: i valori sono in kN e kN·m (conversione automatica da daN/daN·cm)").small());
            });
    }

    fn theory_panel(&mut self, ui: &mut egui::Ui) {
        ui.heading("Teoria statica di base");
        let theories = [
            "Terzaghi '43", "Meyerhof '63", "Brinch Hansen '70",
            "Vesic '75", "EC7-2004", "Roccia", "Richards '93",
            "Greek (EAK2000)", "Custom",
        ];
        ui.horizontal(|ui| {
            for &i in [0usize, 2, 4, 5].iter() {
                if ui.radio_value(&mut self.selected_theory, i, theories[i]).changed() {
                    self.project.gf.teoria = i as i32; self.dirty = true;
                }
            }
        });
        ui.horizontal(|ui| {
            for &i in [1usize, 3, 6, 7, 8].iter() {
                if ui.radio_value(&mut self.selected_theory, i, theories[i]).changed() {
                    self.project.gf.teoria = i as i32; self.dirty = true;
                }
            }
        });
        ui.horizontal(|ui| {
            ui.label("Sub-teoria per Ny:");
            egui::ComboBox::from_id_salt("subteoria_ny")
                .selected_text("Standard")
                .width(120.0)
                .show_ui(ui, |ui| {
                    let _ = ui.selectable_label(true, "Standard");
                });
            if ui.button("Limitazioni").clicked() {
                // TODO: aprire finestra limitazioni
            }
        });
        ui.label(egui::RichText::new("qlim=c'·Nc·sc+q·Nq+0.5γ2·B·Ny·sy")
            .strong().color(califfo_colors::FORMULA_RED));
        if ui.checkbox(&mut self.sismiche_attive, "Considera combinazioni sismiche per qlim, con:").changed() {
            if !self.sismiche_attive { self.project.gf.sisma = 0; }
            self.dirty = true;
        }

        if self.sismiche_attive {
            ui.indent("sisma_panel", |ui| {
                // 1) Soltanto Teoria di base (sisma = 0)
                let only_base = self.project.gf.sisma == 0;
                let txt_base = format!(
                    "Soltanto Teoria di base   khi={:.3}-khk={:.3}-kv=±{:.3}",
                    self.project.gf.sis.khi, self.project.gf.sis.khk, self.project.gf.sis.kv.abs()
                );
                if ui.radio(only_base, txt_base).clicked() {
                    self.project.gf.sisma = 0;
                    self.project.gf.trsisma = 0;
                    self.dirty = true;
                }

                // 2) Effetto cinematico + pulsante Dati sismici
                ui.horizontal(|ui| {
                    ui.label("Oltre alla teoria di base includi l'effetto cinematico con:");
                    if ui.button("Dati sismici").clicked() {
                        self.show_dati_sismici = !self.show_dati_sismici;
                    }
                });

                // 2b) Pannello dati sismici (toggle dal pulsante)
                if self.show_dati_sismici {
                    ui.indent("dati_sismici", |ui| {
                        egui::Grid::new("sisma_grid").num_columns(4).spacing([8.0, 4.0]).show(ui, |ui| {
                            ui.label("khk:");
                            if ui.add(egui::DragValue::new(&mut self.project.gf.sis.khk).speed(0.001).range(0.0..=1.0)).changed() { self.dirty = true; }
                            ui.label("kv:");
                            if ui.add(egui::DragValue::new(&mut self.project.gf.sis.kv).speed(0.001).range(0.0..=1.0)).changed() { self.dirty = true; }
                            ui.end_row();
                            ui.label("khi:");
                            if ui.add(egui::DragValue::new(&mut self.project.gf.sis.khi).speed(0.001).range(0.0..=1.0)).changed() { self.dirty = true; }
                            ui.end_row();
                        });
                    });
                }

                // 3) Radio teorie cinematiche (abilitate se NON globale)
                let trs = self.project.gf.trsisma;
                let cin_enabled = self.project.gf.sisma != 2;
                ui.horizontal(|ui| {
                    let a1 = cin_enabled && self.project.gf.sisma == 1 && trs == 1;
                    let a2 = cin_enabled && self.project.gf.sisma == 1 && trs == 2;
                    let a3 = cin_enabled && self.project.gf.sisma == 1 && trs == 3;
                    if ui.add_enabled(cin_enabled, egui::RadioButton::new(a1, "Maugeri & Novità")).clicked() {
                        self.project.gf.sisma = 1; self.project.gf.trsisma = 1; self.dirty = true;
                    }
                    if ui.add_enabled(cin_enabled, egui::RadioButton::new(a2, "Paolucci & Pecker")).clicked() {
                        self.project.gf.sisma = 1; self.project.gf.trsisma = 2; self.dirty = true;
                    }
                    if ui.add_enabled(cin_enabled, egui::RadioButton::new(a3, "Cascone & Altri")).clicked() {
                        self.project.gf.sisma = 1; self.project.gf.trsisma = 3; self.dirty = true;
                    }
                });

                // 4) Checkbox teorie globali
                let mut glob = self.project.gf.sisma == 2;
                if ui.checkbox(&mut glob, "In alternativa applica Teorie globali (effetti inerziali e cinematici)").changed() {
                    if glob { self.project.gf.sisma = 2; self.project.gf.trsisma = 0; }
                    else    { self.project.gf.sisma = 1; self.project.gf.trsisma = 1; }
                    self.dirty = true;
                }

                // 5) Radio teorie globali (visibili/attive se globale)
                if self.project.gf.sisma == 2 {
                    ui.horizontal(|ui| {
                        if ui.radio(trs == 0, "Maugeri & Novità").clicked() { self.project.gf.trsisma = 0; self.dirty = true; }
                        if ui.radio(trs == 1, "Paolucci & Pecker").clicked() { self.project.gf.trsisma = 1; self.dirty = true; }
                        if ui.radio(trs == 3, "Cascone & altri").clicked() { self.project.gf.trsisma = 3; self.dirty = true; }
                    });
                    ui.horizontal(|ui| {
                        if ui.radio(trs == 2, "Budhu & Al-Kami").clicked() { self.project.gf.trsisma = 2; self.dirty = true; }
                        if ui.radio(trs == 4, "Richards & altri").clicked() { self.project.gf.trsisma = 4; self.dirty = true; }
                    });
                }
            });
        }
    }

    fn geometry_panel(&mut self, ui: &mut egui::Ui) {
        ui.heading("Geometria fondazione-terreno");
        egui::Grid::new("geom_grid")
            .num_columns(4)
            .spacing([8.0, 4.0])
            .show(ui, |ui| {
                ui.label("Base [B] (m):");
                let mut b = self.project.gf.Bfond / 100.0;
                if ui.add_sized([60.0, 16.0], egui::DragValue::new(&mut b).speed(0.01).range(0.1..=100.0).custom_formatter(|n, _| format!("{:.2}", n))).changed() { self.project.gf.Bfond = b * 100.0; self.dirty = true; }
                ui.label("Lunghezza [L] (m):");
                let mut l = self.project.gf.Lfond / 100.0;
                if ui.add_sized([60.0, 16.0], egui::DragValue::new(&mut l).speed(0.1).range(0.1..=1000.0).custom_formatter(|n, _| format!("{:.2}", n))).changed() { self.project.gf.Lfond = l * 100.0; self.dirty = true; }
                ui.end_row();
                ui.label("Profondita' [D] (m):");
                let mut d = self.project.gf.Hfond / 100.0;
                if ui.add_sized([60.0, 16.0], egui::DragValue::new(&mut d).speed(0.01).range(0.0..=50.0).custom_formatter(|n, _| format!("{:.2}", n))).changed() { self.project.gf.Hfond = d * 100.0; self.dirty = true; }
                ui.label("Incl. base [α] (deg):");
                if ui.add_sized([60.0, 16.0], egui::DragValue::new(&mut self.project.gf.alfab).speed(0.1).range(-45.0..=45.0)).changed() { self.dirty = true; }
                ui.end_row();
                ui.label("Incl. pendio [β] (deg):");
                if ui.add_sized([60.0, 16.0], egui::DragValue::new(&mut self.project.gf.alfap).speed(0.1).range(-45.0..=45.0)).changed() { self.dirty = true; }
                ui.label("Perm [q0] (kPa):");
                if ui.add_sized([60.0, 16.0], egui::DragValue::new(&mut self.project.gf.q0).speed(1.0).range(0.0..=1000.0).custom_formatter(|n, _| format!("{:.2}", n).replace('.', ","))).changed() { self.dirty = true; }
                ui.end_row();
            });
    }

    fn soil_panel(&mut self, ui: &mut egui::Ui) {
        ui.label(egui::RichText::new("Parametri caratteristici terreno (premi INVIO per confermare i dati)").small());
        
        // Fedeltà al C#: Font piccolo (11.0 ≈ 8.25pt) + colonne rigide 34/74
        let col_w_str = 60.0f32; // Aumentata per allineare "Strato eq."
        let col_w = 74.0f32;
        let font_small = egui::FontId::proportional(11.0);
        
        egui::Grid::new("soil_and_eq_grid")
            .num_columns(9)
            .spacing([2.0, 2.0])
            .show(ui, |ui| {
                // Header con sfondo beige (fedele al C#)
                let header_style = |ui: &mut egui::Ui, text: &str, w: f32| {
                    // Sottraiamo 4.0 (2 * inner_margin) per compensare l'espansione del Frame
                    // e far sì che la cella occupi esattamente w pixel, allineandosi con la tabella inferiore.
                    let content_w = w - 4.0;
                    egui::Frame::none().fill(califfo_colors::HEADER_BEIGE).inner_margin(2.0).show(ui, |ui| {
                        ui.add_sized([content_w, 16.0], egui::Label::new(egui::RichText::new(text).color(califfo_colors::TEXT).font(font_small.clone()).strong()));
                    });
                };
                header_style(ui, "Str.", col_w_str);
                header_style(ui, "ynat (kN/m³)", col_w);
                header_style(ui, "ysat (kN/m³)", col_w);
                header_style(ui, "fi (deg)", col_w);
                header_style(ui, "c' (kPa)", col_w);
                header_style(ui, "cu (kPa)", col_w);
                header_style(ui, "Hstr (m)", col_w);
                header_style(ui, "Eed (kPa)", col_w);
                header_style(ui, "Dr", col_w);
                ui.end_row();

                // Input layers 1 to 5 (fedele al C#: colonna Str. stretta con sfondo beige)
                for i in 0..5 {
                    // Colonna "Str." con sfondo beige e larghezza fissa compensata
                    egui::Frame::none().fill(califfo_colors::HEADER_BEIGE).inner_margin(2.0).show(ui, |ui| {
                        ui.add_sized([col_w_str - 4.0, 16.0], egui::Label::new(egui::RichText::new(format!("{}", i + 1)).font(font_small.clone()).strong()));
                    });
                    
                    // Macro per campi allineati a destra e larghezza fissa
                    // Usiamo TextEdit invece di DragValue perché DragValue in egui 0.30 non supporta l'allineamento a destra del testo.
                    macro_rules! add_field {
                        ($value:expr, $speed:expr, $range:expr, $formatter:expr, $parser:expr, $tooltip:expr) => {
                            {
                                let mut text = $formatter(*$value);
                                let mut response = ui.add_sized([col_w, 16.0],
                                    egui::TextEdit::singleline(&mut text)
                                        .horizontal_align(egui::Align::RIGHT)
                                        .font(font_small.clone())
                                );
                                
                                if response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                                    if let Some(new_val) = $parser(&text) {
                                        *$value = new_val.clamp(*$range.start(), *$range.end());
                                        response.mark_changed();
                                    }
                                }
                                
                                if response.hovered() {
                                    let scroll = ui.input(|i| i.raw_scroll_delta.y);
                                    if scroll != 0.0 {
                                        let mut new_val = *$value + scroll as f32 * $speed;
                                        new_val = new_val.clamp(*$range.start(), *$range.end());
                                        if new_val != *$value {
                                            *$value = new_val;
                                            response.mark_changed();
                                        }
                                    }
                                }

                                if response.changed() {
                                    self.dirty = true;
                                }
                                response.on_hover_text($tooltip)
                            }
                        };
                    }

                    add_field!(&mut self.project.gf.str.gamman[i], 0.000001, 0.0..=0.030, |n| format!("{:.2}", n * 10000.0), |s: &str| s.parse::<f32>().ok().map(|v| v / 10000.0), "Peso specifico naturale del terreno (γn)");
                        
                    add_field!(&mut self.project.gf.str.gammas[i], 0.000001, 0.0..=0.030, |n| format!("{:.2}", n * 10000.0), |s: &str| s.parse::<f32>().ok().map(|v| v / 10000.0), "Peso specifico saturo del terreno (γsat)");
                        
                    add_field!(&mut self.project.gf.str.fi[i], 0.1, 0.0..=50.0, |n| format!("{:.1}", n), |s: &str| s.parse::<f32>().ok(), "Angolo di resistenza a taglio efficace (φ)");
                        
                    add_field!(&mut self.project.gf.str.C[i], 0.001, 0.0..=5.0, |n| format!("{:.2}", n * 100.0), |s: &str| s.parse::<f32>().ok().map(|v| v / 100.0), "Coesione efficace del terreno (c')");
                        
                    add_field!(&mut self.project.gf.str.cu[i], 0.001, 0.0..=5.0, |n| format!("{:.2}", n * 100.0), |s: &str| s.parse::<f32>().ok().map(|v| v / 100.0), "Coesione non drenata del terreno (cu)");
                        
                    add_field!(&mut self.project.gf.str.h[i], 1.0, 0.0..=20000.0, |n| format!("{:.2}", n / 100.0), |s: &str| s.parse::<f32>().ok().map(|v| v * 100.0), "Spessore dello strato di terreno (h)");
                        
                    add_field!(&mut self.project.gf.str.Eed[i], 10.0, 0.0..=1000.0, |n| format!("{:.2}", n * 100.0), |s: &str| s.parse::<f32>().ok().map(|v| v / 100.0), "Modulo edometrico del terreno (Eed)");
                        
                    add_field!(&mut self.project.gf.str.Dr[i], 0.01, 0.0..=1.0, |n| format!("{:.2}", n), |s: &str| s.parse::<f32>().ok(), "Densità relativa (sabbie)");
                    
                    ui.end_row();
                }


            });
    }


    
    fn strato_eq_panel(&mut self, ui: &mut egui::Ui) {
        let col_w_str = 60.0f32; // Aumentata per allineare "Strato eq."
        let col_w = 74.0f32;
        let font_small = egui::FontId::proportional(11.0);
// Titolo dinamico fedele al C#: moltiplicatore col punto, B e D con la virgola
        let mult_str = "2.00".to_string(); // Costante teorica fissa per lo strato equivalente (2.00·B+D)
        let b_str = format!("{:.2}", self.project.gf.Bfond as f64 / 100.0).replace('.', ",");
        let d_str = format!("{:.2}", self.project.gf.Hfond as f64 / 100.0).replace('.', ",");
        ui.label(egui::RichText::new(format!("Parametri di calcolo dello strato equivalente (prof. {}·B+D={}+{} m)", mult_str, b_str, d_str)).small());
        egui::Grid::new("strato_eq_grid")
            .num_columns(9)
            .spacing([2.0, 2.0])
                        .show(ui, |ui| {
                ui.add_sized([col_w_str, 16.0], egui::Label::new(egui::RichText::new("Par.").color(califfo_colors::TEXT).font(font_small.clone()).strong()));
                ui.add_sized([col_w, 16.0], egui::Label::new(egui::RichText::new("γ (kN/m³)").color(califfo_colors::TEXT).font(font_small.clone()).strong()));
                ui.add_sized([col_w, 16.0], egui::Label::new(egui::RichText::new("B").color(califfo_colors::TEXT).font(font_small.clone()).strong()));
                ui.add_sized([col_w, 16.0], egui::Label::new(egui::RichText::new("fi (deg)").color(califfo_colors::TEXT).font(font_small.clone()).strong()));
                ui.add_sized([col_w, 16.0], egui::Label::new(egui::RichText::new("c' (kPa)").color(califfo_colors::TEXT).font(font_small.clone()).strong()));
                ui.add_sized([col_w, 16.0], egui::Label::new(egui::RichText::new("cu (kPa)").color(califfo_colors::TEXT).font(font_small.clone()).strong()));
                ui.add_sized([col_w, 16.0], egui::Label::new(egui::RichText::new("F").color(califfo_colors::TEXT).font(font_small.clone()).strong()));
                ui.add_sized([col_w, 16.0], egui::Label::new(egui::RichText::new("Eed (kPa)").color(califfo_colors::TEXT).font(font_small.clone()).strong()));
                ui.add_sized([col_w, 16.0], egui::Label::new(egui::RichText::new("Dr").color(califfo_colors::TEXT).font(font_small.clone()).strong()));
                ui.end_row();
                ui.add_sized([col_w_str, 16.0], egui::Label::new(egui::RichText::new("Strato eq.").color(califfo_colors::TEXT).font(font_small.clone())));
                let mut add_eq_label = |text: String| {
                    let mut buf = text;
                    ui.add_sized([col_w, 16.0],
                        egui::TextEdit::singleline(&mut buf)
                            .horizontal_align(egui::Align::RIGHT)
                            .text_color(califfo_colors::RESULT_OK)
                            .font(font_small.clone())
                    );
                };
                add_eq_label(format!("{:.2}", self.eq_gamma2 * 10000.0));
                add_eq_label("".to_string()); // B
                add_eq_label(format!("{:.1}", self.eq_fi * 180.0 / std::f64::consts::PI));
                add_eq_label(format!("{:.2}", self.eq_C * 100.0));
                add_eq_label("".to_string()); // cu
                add_eq_label("".to_string()); // F
                add_eq_label(format!("{:.2}", self.eq_Eed * 100.0));
                add_eq_label(format!("{:.2}", self.eq_Dr));
                ui.end_row();
            });
    }

    fn water_table_panel(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label("Profondità falda (m)");
            let mut pf = self.project.gf.pfalda / 100.0;
            if ui.add(egui::DragValue::new(&mut pf).speed(0.1).custom_formatter(|n, _| format!("{:.2}", n).replace('.', ","))).changed() { self.project.gf.pfalda = pf * 100.0; self.dirty = true; }
            ui.label("(dal piano di campagna)");
        });
        if ui.checkbox(&mut self.project.gf.drenata, "Calcola carico ultimo in Condizioni non drenate").changed() { self.dirty = true; }
        if ui.checkbox(&mut self.project.gf.punz, "Considera punzonamento").changed() { self.dirty = true; }
    }

    fn operations_panel(&mut self, ui: &mut egui::Ui) {
        egui::Frame::none().fill(egui::Color32::from_rgb(250, 240, 220)).inner_margin(8.0).show(ui, |ui| {
            ui.heading("Operazioni sui risultati");
            ui.add_space(10.0);
            ui.horizontal_wrapped(|ui| {
                let _ = ui.button("Dettaglio superficie rottura");
                let _ = ui.button("Copia grafico");
            });
        });
    }

    fn section_canvas(&mut self, ui: &mut egui::Ui) {
        // Tab selector
        ui.horizontal(|ui| {
            if ui.selectable_label(self.active_canvas_tab == 0, "Sezione/Stratigrafia").clicked() {
                self.active_canvas_tab = 0;
            }
            if ui.selectable_label(self.active_canvas_tab == 1, "Vista dall'alto").clicked() {
                self.active_canvas_tab = 1;
            }
        });
        ui.separator();

        if self.active_canvas_tab == 0 {
            self.draw_sezione(ui);
        } else {
            self.draw_vista_alto(ui);
        }
    }

    fn draw_sezione(&self, ui: &mut egui::Ui) {
        let canvas_size = egui::vec2(ui.available_width(), ui.available_height().min(220.0)); // Altezza compatta come C#
        let (response, painter) = ui.allocate_painter(canvas_size, egui::Sense::hover());
        let top = response.rect.top();
        let left = response.rect.left();
        let right = response.rect.right();
        let bottom = response.rect.bottom();

        // Sfondo quasi bianco (area fuori terra) come C#
        painter.rect_filled(response.rect, 0.0, egui::Color32::from_rgb(250, 250, 250));

        let _green = egui::Color32::from_rgb(0, 128, 0); // Riservato, non usato in questa funzione specifica
        let brown = egui::Color32::from_rgb(139, 69, 19);
        let brown_light = egui::Color32::from_rgb(220, 180, 180);
        let red = egui::Color32::from_rgb(210, 40, 40);
        let grey = egui::Color32::from_rgb(190, 190, 190);
        let black = egui::Color32::from_rgb(0, 0, 0);

        let y_pc = top + 40.0;  // piano campagna

        // Profondita' totale terreno
        let mut total_h: f32 = 0.0;
        for i in 0..self.project.gf.str.h.len() {
            if self.project.gf.str.h[i] > 0.0 {
                total_h += (self.project.gf.str.h[i] as f32) / 100.0;
            }
        }
        if total_h < 1.0 { total_h = 6.0; }

        let scale = 40.0_f32;
        let terr_h = (total_h * scale).min(bottom - y_pc);

        // Terreno rosa uniforme con bordo marrone scuro
        let terr_rect = egui::Rect::from_min_size(egui::pos2(left + 10.0, y_pc), egui::vec2(right - left - 20.0, terr_h));
        painter.rect_filled(terr_rect, 0.0, brown_light);
        painter.rect_stroke(terr_rect, 0.0, egui::Stroke::new(1.5_f32, brown));

        // Linea piano campagna
        painter.line_segment([egui::pos2(left + 10.0, y_pc), egui::pos2(right - 10.0, y_pc)], egui::Stroke::new(1.5_f32, brown));
        // (Piano campagna scritto dopo il triangolo, centrato sulla fondazione)

        // Fondazione (a sinistra, grigia con bordo nero)
        let b_pixels = ((self.project.gf.Bfond as f32) / 100.0) * scale;
        let d_pixels = ((self.project.gf.Hfond as f32) / 100.0) * scale;
        let fx = left + 40.0;
        let fond_rect = egui::Rect::from_min_size(egui::pos2(fx, y_pc), egui::vec2(b_pixels, d_pixels));
        painter.rect_filled(fond_rect, 0.0, grey);
        painter.rect_stroke(fond_rect, 0.0, egui::Stroke::new(2.0_f32, black));

        // Triangolo rosso piano campagna (punta verso il basso, centrato sulla fondazione)
        let fcx = fx + b_pixels / 2.0;
        painter.add(egui::Shape::convex_polygon(vec![
            egui::pos2(fcx - 12.0, y_pc - 16.0),
            egui::pos2(fcx + 12.0, y_pc - 16.0),
            egui::pos2(fcx, y_pc - 2.0),
        ], red, egui::Stroke::NONE));
        painter.text(egui::pos2(fcx, y_pc - 18.0), egui::Align2::CENTER_BOTTOM, "Piano campagna", egui::FontId::default(), califfo_colors::TEXT);

        // Falda (se presente)
        let pfalda_m = (self.project.gf.pfalda as f32) / 100.0;
        if pfalda_m > 0.0 && pfalda_m < total_h {
            let falda_y = y_pc + (pfalda_m * scale);
            painter.line_segment([egui::pos2(left + 10.0, falda_y), egui::pos2(right - 10.0, falda_y)],
                egui::Stroke::new(2.0_f32, egui::Color32::from_rgb(0, 100, 200)));
            painter.text(egui::pos2(right - 14.0, falda_y - 6.0), egui::Align2::RIGHT_CENTER,
                format!("Falda: {:.1}m", pfalda_m), egui::FontId::default(), egui::Color32::from_rgb(0, 100, 200));
        }

        // Numero strato in basso a sinistra
        painter.text(egui::pos2(left + 14.0, bottom - 10.0), egui::Align2::LEFT_BOTTOM, "1", egui::FontId::default(), califfo_colors::TEXT);

        // Helper lineetta diagonale NE-SO
        let dash = |painter: &egui::Painter, x: f32, y: f32| {
            painter.line_segment([egui::pos2(x + 4.0, y - 4.0), egui::pos2(x - 4.0, y + 4.0)], egui::Stroke::new(1.5_f32, califfo_colors::TEXT));
        };

        // Helper testo ruotato 90° antiorario centrato su (cx,cy)
        let rotated_text = |painter: &egui::Painter, s: String, cx: f32, cy: f32| {
            let galley = painter.layout_no_wrap(s, egui::FontId::proportional(14.0), califfo_colors::TEXT);
            let w = galley.rect.width();
            let h = galley.rect.height();
            let pos = egui::pos2(cx - h / 2.0, cy + w / 2.0);
            let mut t = egui::epaint::TextShape::new(pos, galley, califfo_colors::TEXT);
            t.angle = -std::f32::consts::FRAC_PI_2;
            painter.add(egui::Shape::Text(t));
        };

        // Quota B orizzontale sotto la fondazione + lineette diagonali
        let y_b = y_pc + d_pixels + 26.0;
        painter.line_segment([egui::pos2(fx, y_b), egui::pos2(fx + b_pixels, y_b)], egui::Stroke::new(1.5_f32, califfo_colors::TEXT));
        dash(&painter, fx, y_b);
        dash(&painter, fx + b_pixels, y_b);
        painter.line_segment([egui::pos2(fx, y_b - 5.0), egui::pos2(fx, y_b + 5.0)], egui::Stroke::new(1.5_f32, califfo_colors::TEXT));
        painter.line_segment([egui::pos2(fx + b_pixels, y_b - 5.0), egui::pos2(fx + b_pixels, y_b + 5.0)], egui::Stroke::new(1.5_f32, califfo_colors::TEXT));
        painter.text(egui::pos2(fcx, y_b - 4.0), egui::Align2::CENTER_BOTTOM, format!("{:.2}", (self.project.gf.Bfond as f32) / 100.0), egui::FontId::default(), califfo_colors::TEXT);

        // Quota D verticale a destra della fondazione + lineette diagonali + etichetta ruotata
        let x_d = fx + b_pixels + 31.0;
        painter.line_segment([egui::pos2(x_d, y_pc), egui::pos2(x_d, y_pc + d_pixels)], egui::Stroke::new(1.5_f32, califfo_colors::TEXT));
        dash(&painter, x_d, y_pc);
        dash(&painter, x_d, y_pc + d_pixels);
        painter.line_segment([egui::pos2(x_d - 5.0, y_pc), egui::pos2(x_d + 5.0, y_pc)], egui::Stroke::new(1.5_f32, califfo_colors::TEXT));
        painter.line_segment([egui::pos2(x_d - 5.0, y_pc + d_pixels), egui::pos2(x_d + 5.0, y_pc + d_pixels)], egui::Stroke::new(1.5_f32, califfo_colors::TEXT));
        rotated_text(&painter, format!("{:.2}", (self.project.gf.Hfond as f32) / 100.0), x_d - 15.0, y_pc + 15.0);

        // Quota totale verticale a destra del terreno + lineette diagonali + etichetta ruotata
        let x_tot = right - 20.0;  // dentro il terreno
        painter.line_segment([egui::pos2(x_tot, y_pc), egui::pos2(x_tot, y_pc + terr_h)], egui::Stroke::new(2.0_f32, califfo_colors::TEXT));
        dash(&painter, x_tot, y_pc);
        dash(&painter, x_tot, y_pc + terr_h);
        painter.line_segment([egui::pos2(x_tot - 5.0, y_pc), egui::pos2(x_tot + 5.0, y_pc)], egui::Stroke::new(1.5_f32, califfo_colors::TEXT));
        painter.line_segment([egui::pos2(x_tot - 5.0, y_pc + terr_h), egui::pos2(x_tot + 5.0, y_pc + terr_h)], egui::Stroke::new(1.5_f32, califfo_colors::TEXT));
        rotated_text(&painter, format!("{:.1}", total_h), x_tot - 14.0, y_pc + terr_h / 2.0);
    }

    fn draw_vista_alto(&self, ui: &mut egui::Ui) {
        let canvas_size = egui::vec2(480.0, 320.0);
        let (response, painter) = ui.allocate_painter(canvas_size, egui::Sense::hover());
        let top = response.rect.top();
        let left = response.rect.left();
        let right = response.rect.right();
        let bottom = response.rect.bottom();
        let center_x = (left + right) / 2.0;
        let center_y = (top + bottom) / 2.0;

        // Sfondo quasi bianco come C#
        painter.rect_filled(response.rect, 0.0, egui::Color32::from_rgb(250, 250, 250));

        let scale = 80.0_f32;
        let b_pixels = ((self.project.gf.Bfond as f32) / 100.0) * scale;
        let l_pixels = ((self.project.gf.Lfond as f32) / 100.0) * scale;
        let rect_left = center_x - l_pixels / 2.0;
        let rect_right = center_x + l_pixels / 2.0;
        let rect_top = center_y - b_pixels / 2.0;
        let rect_bottom = center_y + b_pixels / 2.0;

        let green = egui::Color32::from_rgb(0, 128, 0);
        let brown = egui::Color32::from_rgb(139, 69, 19);
        let brown_light = egui::Color32::from_rgb(230, 200, 200);

        // Assi cartesiani tratteggiati
        let dash_len = 6.0_f32;
        let gap_len = 4.0_f32;
        let dash_stroke = egui::Stroke::new(1.0_f32, califfo_colors::TEXT);
        // Asse orizzontale tratteggiato
        let mut x = left + 5.0;
        while x < right - 5.0 {
            let x_end = (x + dash_len).min(right - 5.0);
            painter.line_segment([egui::pos2(x, center_y), egui::pos2(x_end, center_y)], dash_stroke);
            x = x_end + gap_len;
        }
        // Asse verticale tratteggiato
        let mut y = top + 5.0;
        while y < bottom - 5.0 {
            let y_end = (y + dash_len).min(bottom - 5.0);
            painter.line_segment([egui::pos2(center_x, y), egui::pos2(center_x, y_end)], dash_stroke);
            y = y_end + gap_len;
        }

        // Rettangolo B x L
        let rect_fond = egui::Rect::from_min_size(egui::pos2(rect_left, rect_top), egui::vec2(l_pixels, b_pixels));
        painter.rect_filled(rect_fond, 0.0, brown_light);
        painter.rect_stroke(rect_fond, 0.0, egui::Stroke::new(2.0_f32, brown));
        painter.circle_filled(egui::pos2(center_x, center_y), 4.0, brown);

        // Assi tratteggiati dentro la sezione (come nel C#)
        let dash_len = 6.0_f32;
        let gap_len = 4.0_f32;
        let dash_color = califfo_colors::TEXT;
        let dash_stroke = egui::Stroke::new(1.0_f32, dash_color);
        // Asse orizzontale tratteggiato dentro la sezione
        let mut x = rect_left;
        while x < rect_right {
            let x_end = (x + dash_len).min(rect_right);
            painter.line_segment([egui::pos2(x, center_y), egui::pos2(x_end, center_y)], dash_stroke);
            x = x_end + gap_len;
        }
        // Asse verticale tratteggiato dentro la sezione
        let mut y = rect_top;
        while y < rect_bottom {
            let y_end = (y + dash_len).min(rect_bottom);
            painter.line_segment([egui::pos2(center_x, y), egui::pos2(center_x, y_end)], dash_stroke);
            y = y_end + gap_len;
        }

        // Etichette quasi aderenti ai bordi
        painter.text(egui::pos2(rect_left + 3.0, center_y - 3.0), egui::Align2::LEFT_BOTTOM, "B", egui::FontId::default(), califfo_colors::TEXT);
        painter.text(egui::pos2(rect_right - 3.0, center_y - 3.0), egui::Align2::RIGHT_BOTTOM, "B'", egui::FontId::default(), califfo_colors::TEXT);
        painter.text(egui::pos2(center_x + 3.0, rect_top + 3.0), egui::Align2::LEFT_TOP, "L'", egui::FontId::default(), califfo_colors::TEXT);
        painter.text(egui::pos2(center_x + 3.0, rect_bottom - 3.0), egui::Align2::LEFT_BOTTOM, "L", egui::FontId::default(), califfo_colors::TEXT);

        // Quota L (sopra) con lineette diagonali NE-SO agli incroci
        let y_dim_l = rect_top - 20.0;
        painter.line_segment([egui::pos2(rect_left, y_dim_l), egui::pos2(rect_right, y_dim_l)], egui::Stroke::new(1.5_f32, califfo_colors::TEXT));
        painter.line_segment([egui::pos2(rect_left, y_dim_l - 5.0), egui::pos2(rect_left, y_dim_l + 5.0)], egui::Stroke::new(1.5_f32, califfo_colors::TEXT));
        painter.line_segment([egui::pos2(rect_left + 4.0, y_dim_l - 4.0), egui::pos2(rect_left - 4.0, y_dim_l + 4.0)], egui::Stroke::new(1.5_f32, califfo_colors::TEXT));
        painter.line_segment([egui::pos2(rect_right, y_dim_l - 5.0), egui::pos2(rect_right, y_dim_l + 5.0)], egui::Stroke::new(1.5_f32, califfo_colors::TEXT));
        painter.line_segment([egui::pos2(rect_right + 4.0, y_dim_l - 4.0), egui::pos2(rect_right - 4.0, y_dim_l + 4.0)], egui::Stroke::new(1.5_f32, califfo_colors::TEXT));
        painter.text(egui::pos2(center_x, y_dim_l - 3.0), egui::Align2::CENTER_BOTTOM, format!("{:.2}", (self.project.gf.Lfond as f32) / 100.0), egui::FontId::default(), califfo_colors::TEXT);

        // Quota B (a destra) con lineette diagonali NE-SO agli incroci
        let x_dim_b = rect_right + 25.0;
        painter.line_segment([egui::pos2(x_dim_b, rect_top), egui::pos2(x_dim_b, rect_bottom)], egui::Stroke::new(1.5_f32, califfo_colors::TEXT));
        painter.line_segment([egui::pos2(x_dim_b - 5.0, rect_top), egui::pos2(x_dim_b + 5.0, rect_top)], egui::Stroke::new(1.5_f32, califfo_colors::TEXT));
        painter.line_segment([egui::pos2(x_dim_b + 4.0, rect_top - 4.0), egui::pos2(x_dim_b - 4.0, rect_top + 4.0)], egui::Stroke::new(1.5_f32, califfo_colors::TEXT));
        painter.line_segment([egui::pos2(x_dim_b - 5.0, rect_bottom), egui::pos2(x_dim_b + 5.0, rect_bottom)], egui::Stroke::new(1.5_f32, califfo_colors::TEXT));
        painter.line_segment([egui::pos2(x_dim_b + 4.0, rect_bottom - 4.0), egui::pos2(x_dim_b - 4.0, rect_bottom + 4.0)], egui::Stroke::new(1.5_f32, califfo_colors::TEXT));

        // Quota B ruotata 90° antiorario (TextShape.angle) centrata sull'asse orizzontale
        let b_val_str = format!("{:.2}", (self.project.gf.Bfond as f32) / 100.0);
        let font_id = egui::FontId::proportional(14.0);
        let galley = painter.layout_no_wrap(b_val_str, font_id, califfo_colors::TEXT);
        let w = galley.rect.width();
        let h = galley.rect.height();
        let b_cx = rect_right + 15.0;
        let b_pos = egui::pos2(b_cx - h / 2.0, center_y + w / 2.0);
        let mut b_text = egui::epaint::TextShape::new(b_pos, galley, califfo_colors::TEXT);
        b_text.angle = -std::f32::consts::FRAC_PI_2;
        painter.add(egui::Shape::Text(b_text));

        // Vx=Vl centrata sull'asse Y, freccia verso destra
        let vx_y = rect_top - 70.0;
        let vx_start_x = center_x - 25.0;
        let vx_end_x = center_x + 25.0;
        painter.text(egui::pos2(vx_start_x - 5.0, vx_y), egui::Align2::RIGHT_CENTER, "Vx=Vl", egui::FontId::default(), green);
        painter.line_segment([egui::pos2(vx_start_x, vx_y), egui::pos2(vx_end_x, vx_y)], egui::Stroke::new(2.0_f32, green));
        painter.line_segment([egui::pos2(vx_end_x, vx_y), egui::pos2(vx_end_x - 8.0, vx_y - 5.0)], egui::Stroke::new(2.0_f32, green));
        painter.line_segment([egui::pos2(vx_end_x, vx_y), egui::pos2(vx_end_x - 8.0, vx_y + 5.0)], egui::Stroke::new(2.0_f32, green));

        // Vy=Vb: freccia verticale centrata sull'asse orizzontale
        let vy_x = right - 45.0;
        let vy_start_y = center_y - 25.0;
        let vy_end_y = center_y + 25.0;
        painter.line_segment([egui::pos2(vy_x, vy_start_y), egui::pos2(vy_x, vy_end_y)], egui::Stroke::new(2.0_f32, green));
        painter.line_segment([egui::pos2(vy_x, vy_end_y), egui::pos2(vy_x - 5.0, vy_end_y - 8.0)], egui::Stroke::new(2.0_f32, green));
        painter.line_segment([egui::pos2(vy_x, vy_end_y), egui::pos2(vy_x + 5.0, vy_end_y - 8.0)], egui::Stroke::new(2.0_f32, green));
        // Scritta Vy=Vb giustificata a destra su fine asse, sotto arco
        painter.text(egui::pos2(right - 5.0, center_y + 37.0), egui::Align2::RIGHT_TOP, "Vy=Vb", egui::FontId::default(), green);

        // Mx=Mb: ellisse verticale a destra, gobba allineata con fine asse, arco 270°, punta in alto
        let mx_a = 18.0_f32;
        let mx_b = 35.0_f32;
        let mx_cx = right - 5.0 - mx_a;
        let mx_cy = center_y;
        let n = 40;
        let mx_start = 3.0 * std::f32::consts::FRAC_PI_4;
        let mx_end = -3.0 * std::f32::consts::FRAC_PI_4;
        let mx_span = mx_end - mx_start;
        for i in 0..n {
            let t1 = mx_start + (i as f32) / (n as f32) * mx_span;
            let t2 = mx_start + ((i + 1) as f32) / (n as f32) * mx_span;
            let p1 = egui::pos2(mx_cx + mx_a * t1.cos(), mx_cy + mx_b * t1.sin());
            let p2 = egui::pos2(mx_cx + mx_a * t2.cos(), mx_cy + mx_b * t2.sin());
            painter.line_segment([p1, p2], egui::Stroke::new(2.0_f32, green));
        }
        // Punta in alto (t=-3PI/4), tangente + rotazione 10° antiorario
        let t_em = -3.0 * std::f32::consts::FRAC_PI_4;
        let pe_mx_x = mx_cx + mx_a * t_em.cos();
        let pe_mx_y = mx_cy + mx_b * t_em.sin();
        let mdx = mx_a * t_em.sin();
        let mdy = -mx_b * t_em.cos();
        let mlen = (mdx * mdx + mdy * mdy).sqrt().max(1e-6);
        let mut mux = mdx / mlen;
        let mut muy = mdy / mlen;
        let am = 10.0_f32.to_radians();
        let cm = am.cos(); let sm = am.sin();
        let mrx = mux * cm - muy * sm;
        let mry = mux * sm + muy * cm;
        mux = mrx; muy = mry;
        let mnx = -muy; let mny = mux;
        painter.line_segment([egui::pos2(pe_mx_x, pe_mx_y), egui::pos2(pe_mx_x - 10.0 * mux + 5.0 * mnx, pe_mx_y - 10.0 * muy + 5.0 * mny)], egui::Stroke::new(2.0_f32, green));
        painter.line_segment([egui::pos2(pe_mx_x, pe_mx_y), egui::pos2(pe_mx_x - 10.0 * mux - 5.0 * mnx, pe_mx_y - 10.0 * muy - 5.0 * mny)], egui::Stroke::new(2.0_f32, green));
        painter.text(egui::pos2(right - 5.0, mx_cy - mx_b - 12.0), egui::Align2::RIGHT_BOTTOM, "Mx=Mb", egui::FontId::default(), green);

        // X scritta dentro ellisse in basso
        painter.text(egui::pos2(mx_cx + 5.0, center_y + 8.0), egui::Align2::LEFT_CENTER, "X", egui::FontId::default(), green);

        // Y: ellisse orizzontale in alto, arco 270° simmetrico asse verticale
        let y_cx = center_x;
        let y_cy = top + 23.0;
        let y_a = 35.0_f32;
        let y_b = 18.0_f32;
        let y_start = 5.0 * std::f32::consts::PI / 4.0;
        let y_end = -std::f32::consts::FRAC_PI_4;
        let y_span = y_start - y_end;
        for i in 0..n {
            let t1 = y_start - (i as f32) / (n as f32) * y_span;
            let t2 = y_start - ((i + 1) as f32) / (n as f32) * y_span;
            let p1 = egui::pos2(y_cx + y_a * t1.cos(), y_cy + y_b * t1.sin());
            let p2 = egui::pos2(y_cx + y_a * t2.cos(), y_cy + y_b * t2.sin());
            painter.line_segment([p1, p2], egui::Stroke::new(2.0_f32, green));
        }
        // Punta finale t=-PI/4 (alto-destra), tangente + rotazione 25° antiorario ATTORNO ALLA PUNTA
        let t_ey = -std::f32::consts::FRAC_PI_4;
        let pe_y_x = y_cx + y_a * t_ey.cos();
        let pe_y_y = y_cy + y_b * t_ey.sin();
        // arco decrescente -> direzione = -(dx/dt,dy/dt) = (a sin t, -b cos t)
        let edx = y_a * t_ey.sin();
        let edy = -y_b * t_ey.cos();
        let elen = (edx * edx + edy * edy).sqrt().max(1e-6);
        let ex_ = edx / elen;
        let ey_ = edy / elen;
        // ruoto ESATTAMENTE di 25° antiorario attorno alla punta
        let a10y = 10.0_f32.to_radians();
        let c10y = a10y.cos(); let s10y = a10y.sin();
        let rx = ex_ * c10y - ey_ * s10y;
        let ry = ex_ * s10y + ey_ * c10y;
        let nx = -ry; let ny = rx;
        painter.line_segment([egui::pos2(pe_y_x, pe_y_y), egui::pos2(pe_y_x - 10.0 * rx + 5.0 * nx, pe_y_y - 10.0 * ry + 5.0 * ny)], egui::Stroke::new(2.0_f32, green));
        painter.line_segment([egui::pos2(pe_y_x, pe_y_y), egui::pos2(pe_y_x - 10.0 * rx - 5.0 * nx, pe_y_y - 10.0 * ry - 5.0 * ny)], egui::Stroke::new(2.0_f32, green));
        painter.text(egui::pos2(y_cx - 8.0, y_cy - 5.0), egui::Align2::RIGHT_CENTER, "Y", egui::FontId::default(), green);
        painter.text(egui::pos2(y_cx + y_a + 15.0, y_cy), egui::Align2::LEFT_CENTER, "My=Ml", egui::FontId::default(), green);

        // Eccentricita'
        let ex = ((self.project.gf.Bfond as f32) / 100.0 - self.be_val as f32) / 2.0;
        let ey = ((self.project.gf.Lfond as f32) / 100.0 - self.le_val as f32) / 2.0;
        painter.text(egui::pos2(left + 10.0, bottom - 8.0), egui::Align2::LEFT_BOTTOM, format!("ex={:.3}m, ey={:.3}m", ex, ey), egui::FontId::default(), califfo_colors::TEXT);
    }

    fn results_panel(&mut self, ui: &mut egui::Ui) {
        ui.heading("Risultati");
        // ComboBox 'CombAttiva' fedele al C#: sotto il titolo Risultati
        let comb_type = if self.project.gf.sisma == 0 {
            "Statica"
        } else if self.project.gf.sisma == 1 {
            "Sismica"
        } else {
            "Sism.glob"
        };
        let labels: Vec<String> = (0..10).map(|i| format!("Combinazione {} - {}", i + 1, comb_type)).collect();
        egui::ComboBox::from_id_salt("comb_attiva")
            .selected_text(labels[self.current_comb].clone())
            .width(180.0)
            .show_ui(ui, |ui| {
                for (i, label) in labels.iter().enumerate() {
                    if ui.selectable_label(self.current_comb == i, label).clicked() {
                        self.current_comb = i;
                        self.dirty = true;
                    }
                }
            });
        let n_kn = self.inp_N * 0.01;
        let n_str = format!("{:.2}", n_kn).replace('.', ",");
        ui.horizontal(|ui| {
            ui.label("N =");
            ui.colored_label(califfo_colors::RESULT_OK, format!("{} kN", n_str));
        });
        ui.label(egui::RichText::new("(proiezione alla base)").color(egui::Color32::RED).small());
        ui.separator();

        // Rapporto colonne fedele al C#: OutputTab 249/343 = 0.72 a sx, 0.28 a dx
        let avail = ui.available_size();
        let w_left = avail.x * 0.72;
        let w_right = avail.x - w_left;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            ui.allocate_ui_with_layout(egui::vec2(w_left, avail.y), egui::Layout::top_down(egui::Align::LEFT), |ui| {
                ui.push_id("res_left", |ui| {
                    ui.push_id("res_N_hdr", |ui| {
                        egui::Frame::none().fill(califfo_colors::HEADER_BEIGE).inner_margin(4.0).show(ui, |ui| {
                            ui.columns(4, |c| {
                                c[0].label(egui::RichText::new("Nc, Nq, Ny").strong());
                                c[1].label(egui::RichText::new("c").strong());
                                c[2].label(egui::RichText::new("q").strong());
                                c[3].label(egui::RichText::new("γ").strong());
                            });
                        });
                    });
                    ui.push_id("res_N_val", |ui| {
                        egui::Frame::none().fill(califfo_colors::TABLE_CELL).inner_margin(4.0).show(ui, |ui| {
                            ui.columns(4, |c| {
                                c[0].label("");
                                c[1].label(it3(self.nc_val));
                                c[2].label(it3(self.nq_val));
                                c[3].label(it3(self.ny_val));
                            });
                        });
                    });
                    ui.separator();
                    ui.label(egui::RichText::new("Fattori correttivi:").strong());
                    ui.push_id("res_factors_hdr", |ui| {
                        egui::Frame::none().fill(califfo_colors::HEADER_BEIGE).inner_margin(4.0).show(ui, |ui| {
                            ui.columns(4, |c| {
                                c[0].label("");
                                c[1].label(egui::RichText::new("c").strong());
                                c[2].label(egui::RichText::new("q").strong());
                                c[3].label(egui::RichText::new("γ").strong());
                            });
                        });
                    });
                    let teoria = self.project.gf.teoria;
                    let has_base_inclination = matches!(teoria, 2 | 3 | 4 | 5 | 6 | 7);
                    let has_ground_inclination = has_base_inclination;
                    let show = [
                        [true, teoria != 0, true],
                        [teoria != 0, teoria != 0, teoria != 0],
                        [teoria != 0, teoria != 0, teoria != 0],
                        [has_base_inclination, has_base_inclination, has_base_inclination],
                        [has_ground_inclination, has_ground_inclination, has_ground_inclination],
                        [self.project.gf.punz, self.project.gf.punz, self.project.gf.punz],
                        [self.project.gf.sisma > 0, self.project.gf.sisma > 0, self.project.gf.sisma > 0],
                    ];
                    let rows = [
                        ("sc, sq, sy", self.sc_val, self.sq_val, self.sy_val),
                        ("dc, dq, dy", self.dc_val, self.dq_val, self.dy_val),
                        ("ic, iq, iy", self.ic_val, self.iq_val, self.iy_val),
                        ("bc, bq, by", self.bc_val, self.bq_val, self.by_val),
                        ("gc, gq, gy", self.gc_val, self.gq_val, self.gy_val),
                        ("pc, pq, py", self.pc_val, self.pq_val, self.py_val),
                        ("ec, eq, ey", self.ec_val, self.eq_val, self.ey_val),
                    ];
                    for (k, (label, vc, vq, vg)) in rows.iter().enumerate() {
                        let sc_str = if show[k][0] { it3(*vc) } else { String::new() };
                        let sq_str = if show[k][1] { it3(*vq) } else { String::new() };
                        let sg_str = if show[k][2] { it3(*vg) } else { String::new() };
                        ui.push_id(format!("res_row_{}", k), |ui| {
                            ui.columns(4, |c| {
                                egui::Frame::none().fill(califfo_colors::HEADER_BEIGE).inner_margin(2.0).show(&mut c[0], |ui| { ui.label(*label); });
                                egui::Frame::none().fill(if show[k][0] { califfo_colors::CELL_GREEN } else { califfo_colors::CELL_EMPTY }).inner_margin(2.0).show(&mut c[1], |ui| { ui.label(sc_str); });
                                egui::Frame::none().fill(if show[k][1] { califfo_colors::CELL_GREEN } else { califfo_colors::CELL_EMPTY }).inner_margin(2.0).show(&mut c[2], |ui| { ui.label(sq_str); });
                                egui::Frame::none().fill(if show[k][2] { califfo_colors::CELL_GREEN } else { califfo_colors::CELL_EMPTY }).inner_margin(2.0).show(&mut c[3], |ui| { ui.label(sg_str); });
                            });
                        });
                    }
                    ui.separator();
                    let qult_kpa = self.qult_result * 100.0;
                    let qult_kn = qult_kpa * (self.project.gf.Bfond as f64 / 100.0) * (self.project.gf.Lfond as f64 / 100.0);
                    let ntot_daN = self.qult_result * self.inp_Be * self.inp_Le;
                    let fs_qult = if self.inp_N > 0.0 { ntot_daN / self.inp_N } else { f64::INFINITY };
                    let app_q = self.project.soll_st.approccio;
                    let r_soglia_q = if app_q == 0 { self.project.r_qult.R1 } else if app_q == 1 { self.project.r_qult.R2 } else { self.project.r_qult.R3 };
                    let box_r_q = if fs_qult.is_infinite() || fs_qult >= r_soglia_q as f64 { califfo_colors::BOX_VERDE } else { califfo_colors::BOX_ROSSO };
                    let txt_r_q = if fs_qult.is_infinite() { "infinito".to_string() } else { format!("{:.3}", fs_qult) };
                    ui.horizontal(|ui| {
                        ui.label("qult (kPa):");
                        egui::Frame::none().fill(califfo_colors::BOX_AZZURRO).inner_margin(2.0).show(ui, |ui| { ui.colored_label(califfo_colors::TEXT, it2(qult_kpa)); });
                        ui.label("Qult (kN):");
                        egui::Frame::none().fill(califfo_colors::BOX_AZZURRO).inner_margin(2.0).show(ui, |ui| { ui.colored_label(califfo_colors::TEXT, it2(qult_kn)); });
                    });
                    ui.horizontal(|ui| {
                        ui.label("R:");
                        egui::Frame::none().fill(box_r_q).inner_margin(2.0).show(ui, |ui| { ui.colored_label(califfo_colors::TEXT, txt_r_q); });
                        ui.label(format!("{} R{}={:.1}", if fs_qult < r_soglia_q as f64 { "<" } else { ">" }, app_q + 1, r_soglia_q));
                    });
                    let h_daN = (self.inp_Vx.powi(2) + self.inp_Vy.powi(2)).sqrt();
                    let h_kN = h_daN * 0.01;
                    let fs_scorr = if h_kN > 0.0 { self.rscorr_result / h_kN } else { f64::INFINITY };
                    let app = self.project.soll_st.approccio;
                    let r_soglia_scorr = if app == 0 { self.project.r_scorr.R1 } else if app == 1 { self.project.r_scorr.R2 } else { self.project.r_scorr.R3 };
                    let box_r_s = if fs_scorr.is_infinite() || fs_scorr >= r_soglia_scorr as f64 { califfo_colors::BOX_VERDE } else { califfo_colors::BOX_ROSSO };
                    let txt_r_s = if fs_scorr.is_infinite() { "infinito".to_string() } else { format!("{:.3}", fs_scorr) };
                    ui.horizontal(|ui| {
                        ui.label("R scorr. (kN):");
                        egui::Frame::none().fill(califfo_colors::BOX_ARANCIONE).inner_margin(2.0).show(ui, |ui| { ui.colored_label(califfo_colors::TEXT, it2(self.rscorr_result)); });
                        ui.label("R:");
                        egui::Frame::none().fill(box_r_s).inner_margin(2.0).show(ui, |ui| { ui.colored_label(califfo_colors::TEXT, txt_r_s); });
                        ui.label(format!("{} R{}={:.1}", if fs_scorr < r_soglia_scorr as f64 { "<" } else { ">" }, app + 1, r_soglia_scorr));
                    });
                });
            });
            ui.allocate_ui_with_layout(egui::vec2(w_right, avail.y), egui::Layout::top_down(egui::Align::LEFT), |ui| {
                ui.push_id("res_right", |ui| {
                    ui.label(egui::RichText::new("Dimensioni efficaci").strong());
                    ui.add_space(4.0);
                    egui::Frame::none().fill(califfo_colors::CELL_GREEN).inner_margin(4.0).show(ui, |ui| { ui.label(egui::RichText::new(format!("B' (m): {:.2}", self.be_val)).strong()); });
                    ui.add_space(2.0);
                    egui::Frame::none().fill(califfo_colors::CELL_GREEN).inner_margin(4.0).show(ui, |ui| { ui.label(egui::RichText::new(format!("L' (m): {:.2}", self.le_val)).strong()); });
                    ui.add_space(2.0);
                    egui::Frame::none().fill(califfo_colors::CELL_GREEN).inner_margin(4.0).show(ui, |ui| { ui.label(egui::RichText::new(format!("q' (kPa): {:.2}", self.qp_val)).strong()); });
                    ui.add_space(12.0);
                    ui.separator();
                    ui.add_space(4.0);
                    ui.label(egui::RichText::new("Minimo F.S. qult").strong().small());
                    ui.label(format!("Comb. {} - Statica", self.current_comb + 1));
                    ui.add_space(12.0);
                    if ui.button(egui::RichText::new("🔔 Avvisi").color(egui::Color32::from_rgb(139, 69, 19)).strong()).clicked() {}
                });
            });
        });
    }

    fn warnings_panel(&self, ui: &mut egui::Ui) {
        ui.heading("Avvisi");
        for w in &self.warnings { ui.colored_label(califfo_colors::RESULT_WARN, format!("! {}", w)); }
    }
}
