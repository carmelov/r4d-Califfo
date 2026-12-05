use eframe::egui;
use crate::models::CaliffoProject;
use crate::math_engine;
use crate::constants;
use crate::ui::sup_rottura::SuperficieRottura;
use crate::ui::unita_misura::{UnitaDialogResult, UnitaMisuraState};
use crate::ui::sollecitazioni::{SollecitazioniDialogResult, SollecitazioniDialogState};
use crate::ui::parametri_normativi::{ParametriDialog, ParametriDialogResult};
use crate::ui::confronto::ConfrontoDialog;
use crate::ui::preferenze_utente::{UtenteDialog, UtenteDialogResult};
use crate::math_engine::CalcContext;
use crate::ui::cedimenti::CedimentiDialog;
use crate::ui::cedimenti_fox::CedimentiFoxDialog;
use crate::ui::cedimenti_bowles::CedimentiBowlesDialog;
use crate::ui::sisma_dm2008::{SismaDM2008Dialog, SismaDM2008Result};
use crate::ui::generica::{GenericaDialog, GenericaDialogResult};
use crate::ui::funzione_ny::{FunzioneNyDialog, FunzioneNyResult};
use crate::ui::manuale_g::ManualeGDialog;
use crate::ui::stampa::{StampaDialog, StampaDialogResult, FormatoStampa};
use crate::ui::avvisi::AvvisiDialog;
use crate::ui::param_terreno::{ParamTerrenoDialog, ParamTerrenoResult};
use crate::ui::language::{AppLanguage, LanguageDialog, LanguageDialogResult, Translator};


mod califfo_colors {
    use eframe::egui::Color32;
    pub const BG_MAIN: Color32 = Color32::from_rgb(212, 208, 200);
    pub const BG_PANEL: Color32 = Color32::from_rgb(240, 240, 240);
    pub const BG_TEORIA: Color32 = Color32::from_rgb(230, 240, 230);
    pub const BG_RISULTATI: Color32 = Color32::from_rgb(255, 239, 213); // PapayaWhip
    pub const BORDER: Color32 = Color32::from_rgb(128, 128, 128);
    pub const TEXT: Color32 = Color32::from_rgb(0, 0, 0);
    pub const RESULT_OK: Color32 = Color32::from_rgb(0, 128, 0);
    pub const RESULT_WARN: Color32 = Color32::from_rgb(200, 0, 0);
    pub const INPUT_BG: Color32 = Color32::from_rgb(255, 255, 255);
    #[allow(dead_code)]
    pub const TABLE_HEADER: Color32 = Color32::from_rgb(220, 220, 220);
    #[allow(dead_code)]
    pub const TABLE_CELL: Color32 = Color32::from_rgb(255, 255, 255);
    pub const FORMULA_NAVY: Color32 = Color32::from_rgb(0, 0, 128);
    pub const HEADER_BEIGE: Color32 = Color32::from_rgb(220, 210, 180);
    pub const CELL_GREEN: Color32 = Color32::from_rgb(200, 230, 200);
    pub const CELL_EMPTY: Color32 = Color32::from_rgb(230, 230, 230);
    pub const BOX_AZZURRO: Color32 = Color32::from_rgb(180, 220, 240);
    pub const BOX_ARANCIONE: Color32 = Color32::from_rgb(250, 205, 160);
    pub const BOX_VERDE: Color32 = Color32::from_rgb(150, 220, 150);
    pub const BOX_ROSSO: Color32 = Color32::from_rgb(240, 150, 150);
}

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
static APP_ICONS: OnceLock<Mutex<HashMap<&'static str, egui::TextureHandle>>> = OnceLock::new();
fn app_icon_tex(ctx: &egui::Context, name: &'static str, bytes: &'static [u8]) -> Option<egui::TextureId> {
    let lock = APP_ICONS.get_or_init(|| Mutex::new(HashMap::new()));
    let mut map = lock.lock().ok()?;
    if let Some(t) = map.get(name) { return Some(t.id()); }
    let img = image::load_from_memory(bytes).ok()?.to_rgba8();
    let cimg = egui::ColorImage::from_rgba_unmultiplied([img.width() as usize, img.height() as usize], img.as_raw());
    let tex = ctx.load_texture(name, cimg, egui::TextureOptions::NEAREST);
    let id = tex.id();
    map.insert(name, tex);
    Some(id)
}
fn menu_item_icon(ui: &mut egui::Ui, label: &str, name: &'static str, bytes: &'static [u8], enabled: bool) -> bool {
    let mut clicked = false;
    ui.add_enabled_ui(enabled, |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            let (r, p) = ui.allocate_painter(egui::vec2(16.0, 16.0), egui::Sense::hover());
            if let Some(tid) = app_icon_tex(ui.ctx(), name, bytes) {
                p.image(tid, r.rect, egui::Rect::from_min_max(egui::Pos2::ZERO, egui::Pos2::new(1.0, 1.0)), egui::Color32::WHITE);
            }
            if ui.button(label).clicked() { clicked = true; }
        });
    });
    clicked
}
fn menu_item_noicon(ui: &mut egui::Ui, label: &str, enabled: bool) -> bool {
    let mut clicked = false;
    ui.add_enabled_ui(enabled, |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            let _ = ui.allocate_painter(egui::vec2(16.0, 16.0), egui::Sense::hover());
            if ui.button(label).clicked() { clicked = true; }
        });
    });
    clicked
}

fn toolbar_icon_btn(ui: &mut egui::Ui, tip: &str, name: &'static str, bytes: &'static [u8]) -> bool {
    let (resp, p) = ui.allocate_painter(egui::vec2(26.0, 24.0), egui::Sense::click());
    let bg = if resp.hovered() { egui::Color32::from_rgb(230, 240, 252) } else { egui::Color32::from_rgb(240, 240, 240) };
    let strk = egui::Stroke::new(1.0_f32, if resp.hovered() { egui::Color32::from_rgb(60, 110, 180) } else { egui::Color32::from_rgb(160, 160, 160) });
    p.rect_filled(resp.rect, 2.0, bg);
    p.rect_stroke(resp.rect, 2.0, strk);
    if let Some(tid) = app_icon_tex(ui.ctx(), name, bytes) {
        p.image(tid, egui::Rect::from_center_size(resp.rect.center(), egui::vec2(18.0, 18.0)), egui::Rect::from_min_max(egui::Pos2::ZERO, egui::Pos2::new(1.0, 1.0)), egui::Color32::WHITE);
    }
    resp.on_hover_text(tip).clicked()
}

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
    pub eq_gamma2: f64, pub eq_fi: f64, pub eq_C: f64,
    pub eq_Eed: f64, pub eq_Dr: f64, pub eq_sigma: f64,
    pub ec_val: f64, pub eq_val: f64, pub ey_val: f64,
    pub rscorr_result: f64,
    pub inp_N: f64, pub inp_Vx: f64, pub inp_Vy: f64,
    pub inp_Be: f64, pub inp_Le: f64,
    pub be_val: f64, pub le_val: f64, pub qp_val: f64,
    pub min_qult_comb: usize, pub min_qult_val: f64,
    pub min_qult_tot: f64, pub min_qult_fs: f64,
    pub min_scorr_comb: usize, pub min_scorr_res: f64, pub min_scorr_fs: f64,
    dirty: bool,
    current_comb: usize,
    pub warnings: Vec<String>,
    pub current_file: String,
    pub recent_files: Vec<String>,
    pub sismiche_attive: bool,
    pub show_dati_sismici: bool,
    pub show_carichi_window: bool,
    pub carichi_mode: usize,
    pub show_superficie_rottura_window: bool,
    pub show_unita_window: bool,
    pub unita_dialog_state: UnitaMisuraState,
    pub show_info_window: bool,
    pub show_stampa_window: bool,
    pub show_avvisi_window: bool,
    pub show_simbologia_window: bool,
    pub avvisi_dialog: AvvisiDialog,
    pub stampa_dialog: StampaDialog,
    pub status_msg: String,
    pub prof: bool,
    pub ffvesic: bool,
    pub solltrsisma: bool,
    pub active_canvas_tab: usize,
    pub surface_of_failure: Option<SuperficieRottura>,
    pub soll_dialog_state: SollecitazioniDialogState,
    pub show_parametri_window: bool,
    pub parametri_dialog: ParametriDialog,
    pub show_magagna_parametri: bool,
    pub confronto_dialog: ConfrontoDialog,
    pub show_confronto_window: bool,
    pub show_preferenze_window: bool,
    pub utente_dialog: UtenteDialog,
    pub profmultb: bool,
    pub calc_ctx: CalcContext,
    pub show_cedimenti_window: bool,
    pub cedimenti_dialog: CedimentiDialog,
    pub show_fox_window: bool,
    pub fox_dialog: CedimentiFoxDialog,
    pub show_bowles_window: bool,
    pub bowles_dialog: CedimentiBowlesDialog,
    pub show_sisma_window: bool,
    pub sisma_dialog: SismaDM2008Dialog,
    pub show_generica_window: bool, 
    pub generica_dialog: GenericaDialog,
    pub show_funzione_ny_window: bool,
    pub show_manuale_g_window: bool,
    pub show_param_terreno_window: bool,
    pub param_terreno_dialog: ParamTerrenoDialog,
    pub manuale_g_dialog: ManualeGDialog,
    pub funzione_ny_dialog: FunzioneNyDialog,
    pub ny_points: Vec<(f32, f32)>,
    pub show_language_window: bool,
    pub show_help_window: bool,
    pub updater: crate::updater::UpdaterState,
    pub help_dialog: crate::ui::help::HelpDialog,
    pub show_dati_fond_window: bool,
    pub dati_fond_dialog: crate::ui::dati_fond::DatiFondDialog,
    pub language_dialog: LanguageDialog,
    pub translator: Translator,
    pub ui_zoom: f32,


}

impl CaliffoApp {
    fn is_any_modal_open(&self) -> bool {
        self.show_avvisi_window || self.show_bowles_window || self.show_carichi_window || self.show_cedimenti_window || self.show_confronto_window || self.show_dati_fond_window || self.show_dati_sismici || self.show_fox_window || self.show_funzione_ny_window || self.show_generica_window || self.show_help_window || self.show_info_window || self.updater.show_dialog || self.show_language_window || self.show_magagna_parametri || self.show_manuale_g_window || self.show_param_terreno_window || self.show_parametri_window || self.show_preferenze_window || self.show_simbologia_window || self.show_sisma_window || self.show_stampa_window || self.show_superficie_rottura_window || self.show_unita_window
    }

    pub fn new() -> Self {
        let mut proj = CaliffoProject::default();
        if proj.unita[0].descr.is_empty() || proj.unita[0].fattU <= 0.0 {
            proj.unita[0] = crate::models::UnitaMisura { fattU: 0.01, descr: "m".into(), digit: 2 };
            proj.unita[1] = crate::models::UnitaMisura { fattU: 0.01, descr: "kN".into(), digit: 2 };
            proj.unita[2] = crate::models::UnitaMisura { fattU: 0.0001, descr: "kN·m".into(), digit: 2 };
            proj.unita[3] = crate::models::UnitaMisura { fattU: 100.0, descr: "kPa".into(), digit: 2 };
            proj.unita[4] = crate::models::UnitaMisura { fattU: 10000.0, descr: "kN/m³".into(), digit: 2 };
        }
        let unita_state = UnitaMisuraState::from_unita(&proj.unita);
        let sel_th = proj.gf.teoria as usize;
        proj.m[0].mtanfi = 1.00;
        proj.m[1].mtanfi = 1.25;
        proj.m[0].mcpk = 1.00;
        proj.m[1].mcpk = 1.25;
        proj.m[0].mcuk = 1.00;
        proj.m[1].mcuk = 1.40;
        proj.m[0].My = 1.00;
        proj.m[1].My = 1.00;

        proj.r[0].R1 = 1.0;
        proj.r[0].R2 = 1.8;
        proj.r[0].R3 = 2.3;
        proj.r[1].R1 = 1.0;
        proj.r[1].R2 = 1.1;
        proj.r[1].R3 = 1.1;

        Self {
            project: proj, selected_theory: sel_th, qult_result: 0.0,
            nc_val: 0.0, nq_val: 0.0, ny_val: 0.0,
            sc_val: 1.0, sq_val: 1.0, sy_val: 1.0,
            dc_val: 1.0, dq_val: 1.0, dy_val: 1.0,
            ic_val: 1.0, iq_val: 1.0, iy_val: 1.0,
            bc_val: 1.0, bq_val: 1.0, by_val: 1.0,
            gc_val: 1.0, gq_val: 1.0, gy_val: 1.0,
            pc_val: 1.0, pq_val: 1.0, py_val: 1.0,
            eq_gamma2: 0.0, eq_fi: 0.0, eq_C: 0.0, eq_Eed: 0.0, eq_Dr: 0.0, eq_sigma: 0.0,
            ec_val: 1.0, eq_val: 1.0, ey_val: 1.0,
            rscorr_result: 0.0, inp_N: 0.0, inp_Vx: 0.0, inp_Vy: 0.0, inp_Be: 0.0, inp_Le: 0.0,
            be_val: 1.0, le_val: 2.0, qp_val: 9.0,
            min_qult_comb: 0, min_qult_val: 0.0, min_qult_tot: 0.0, min_qult_fs: f64::INFINITY,
            min_scorr_comb: 0, min_scorr_res: 0.0, min_scorr_fs: f64::INFINITY,
            dirty: true, current_comb: 0, warnings: Vec::new(), current_file: String::new(),
            recent_files: Vec::new(), sismiche_attive: false, show_dati_sismici: false,
            show_carichi_window: false, carichi_mode: 0, show_superficie_rottura_window: false,
            show_unita_window: false, show_info_window: false,
            show_stampa_window: false,
            show_avvisi_window: false,
            show_simbologia_window: false,
            avvisi_dialog: AvvisiDialog::default(),
            stampa_dialog: StampaDialog::default(), status_msg: String::new(),
            prof: false, ffvesic: false, solltrsisma: false, active_canvas_tab: 0,
            surface_of_failure: None,
            unita_dialog_state: unita_state,
            soll_dialog_state: SollecitazioniDialogState::default(),
            show_parametri_window: false,
            parametri_dialog: ParametriDialog::default(),
            show_magagna_parametri: false,
            confronto_dialog: ConfrontoDialog::default(),
            show_confronto_window: false,
            show_preferenze_window: false,
            utente_dialog: UtenteDialog::default(),
            profmultb: false,
            calc_ctx: CalcContext::default(),
            show_cedimenti_window: false,
            cedimenti_dialog: CedimentiDialog::default(),
            show_fox_window: false,
            fox_dialog: CedimentiFoxDialog::default(),
            show_bowles_window: false,
            bowles_dialog: CedimentiBowlesDialog::default(),
            show_sisma_window: false,
            sisma_dialog: SismaDM2008Dialog::default(),
            show_generica_window: false, 
            generica_dialog: GenericaDialog::default(),
            show_funzione_ny_window: false,
            show_manuale_g_window: false,
            show_param_terreno_window: false,
            param_terreno_dialog: ParamTerrenoDialog::default(),
            manuale_g_dialog: ManualeGDialog::default(),
            funzione_ny_dialog: FunzioneNyDialog::default(),
            ny_points: crate::ui::funzione_ny::default_terzaghi_ny(),
            show_language_window: false,
            show_help_window: false,
            updater: crate::updater::UpdaterState::default(),
            help_dialog: crate::ui::help::HelpDialog::default(),
            show_dati_fond_window: false,
            dati_fond_dialog: crate::ui::dati_fond::DatiFondDialog::default(),
            language_dialog: LanguageDialog::default(),
            translator: Translator::default(),
            ui_zoom: 1.0,

        }
         
    }

    fn get_u(&self, idx: usize) -> (f64, String, usize) {
        let u = &self.project.unita[idx];
        let def = match idx {
            0 => (0.01, "m", 2),
            1 => (0.01, "kN", 2),
            2 => (0.0001, "kN·m", 2),
            3 => (100.0, "kPa", 2),
            _ => (10000.0, "kN/m³", 2),
        };
        if u.descr.is_empty() || u.fattU <= 0.0 { (def.0, def.1.into(), def.2) }
        else { (u.fattU as f64, u.descr.clone(), u.digit.max(0) as usize) }
    }

    fn fmt_u(&self, val_int: f64, idx: usize) -> String {
        let (f, _, d) = self.get_u(idx);
        format!("{:.*}", d, val_int * f).replace('.', ",")
    }

    fn ruota_fondazione_90(&mut self) {
        std::mem::swap(&mut self.project.gf.Bfond, &mut self.project.gf.Lfond);
        for k in 0..self.project.soll_st.N.len() {
            std::mem::swap(&mut self.project.soll_st.Mx[k], &mut self.project.soll_st.My[k]);
            std::mem::swap(&mut self.project.soll_st.Vx[k], &mut self.project.soll_st.Vy[k]);
        }
        for k in 0..self.project.soll_si.N.len() {
            std::mem::swap(&mut self.project.soll_si.Mx[k], &mut self.project.soll_si.My[k]);
            std::mem::swap(&mut self.project.soll_si.Vx[k], &mut self.project.soll_si.Vy[k]);
        }
        self.dirty = true;
    }

    fn load_file(&mut self, path: &std::path::Path) {
        if let Ok(project) = crate::models::CaliffoProject::load(path) {
            self.project = project;
            self.current_file = path.to_string_lossy().to_string();
            if !self.recent_files.contains(&self.current_file) {
                self.recent_files.insert(0, self.current_file.clone());
                self.recent_files.truncate(10);
            }
            self.selected_theory = self.project.gf.teoria as usize;
            self.sismiche_attive = self.project.gf.sisma > 0;
            self.dirty = true;
            self.warnings.clear();
        }
    }

    fn save_file(&mut self, path: &std::path::Path) {
        if self.project.save(path).is_ok() {
            self.current_file = path.to_string_lossy().to_string();
            self.status_msg = format!("Salvato: {}", self.current_file);
        }
    }

    fn open_dialog(&mut self) {
        if let Some(p) = rfd::FileDialog::new().add_filter("File CALIFFO", &["clf"]).pick_file() {
            self.load_file(&p);
        }
    }

    fn save_dialog(&mut self) {
        let name = if self.current_file.is_empty() { "Nuovo.clf".to_string() } else { self.current_file.clone() };
        if let Some(p) = rfd::FileDialog::new().add_filter("File CALIFFO", &["clf"]).set_file_name(&name).save_file() {
            self.save_file(&p);
        }
    }

        fn calculate(&mut self) {
        self.warnings.clear();
        let mut calc_ctx = math_engine::CalcContext::default();
        calc_ctx.prof = self.prof;
        calc_ctx.ffvesic = self.ffvesic;
        calc_ctx.solltrsisma = self.solltrsisma;

        let soll_ref = if self.project.gf.sisma == 1 { &self.project.soll_si }
        else if self.project.gf.sisma == 2 { &self.project.soll_sg }
        else { &self.project.soll_st };

        let inp = math_engine::riempi_input(
            &self.project.gf, soll_ref, self.current_comb,
            self.project.gf.teoria, &self.project.m, &mut self.warnings,
        );

        self.eq_gamma2 = inp.gamma2;
        self.eq_fi = inp.fi;
        self.eq_C = inp.C;
        self.eq_Eed = inp.Eed;
        self.eq_Dr = inp.Dr;
        self.eq_sigma = inp.sigma;

        self.nc_val = math_engine::Nc(inp.fi, inp.teoria);
        self.nq_val = math_engine::Nq(inp.fi, inp.teoria);
        self.ny_val = math_engine::Ny(inp.fi, inp.teoria, self.project.gf.ennegamma, &calc_ctx).value;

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

        self.be_val = inp.Be;
        self.le_val = inp.Le;
        self.qp_val = inp.q;

        let qlim_res = math_engine::Qlim(&inp, &calc_ctx);
        let mut qlim = qlim_res.qult;
        if inp.teoria == constants::ROCCIA { qlim *= (self.project.gf.rdq as f64).powi(2); }
        self.qult_result = qlim;
        self.pc_val = qlim_res.pc; self.pq_val = qlim_res.pq; self.py_val = qlim_res.py;
        self.ec_val = qlim_res.ec; self.eq_val = qlim_res.eq; self.ey_val = qlim_res.ey;

        self.rscorr_result = math_engine::calcola_rscorrimento(&inp, inp.sisma, 1.0, 1.0, 1.25, 0.8, 0.0, false);
        self.inp_N = inp.N; self.inp_Vx = inp.Vx; self.inp_Vy = inp.Vy;
        self.inp_Be = inp.Be; self.inp_Le = inp.Le;

        let n_comb = (soll_ref.numsoll as usize).clamp(1, 10);
        let (mut bq_fs, mut bq_idx, mut bq_v, mut bq_t) = (f64::INFINITY, 0, self.qult_result, self.qult_result * inp.Be * inp.Le);
        let (mut bs_fs, mut bs_idx, mut bs_r) = (f64::INFINITY, 0, self.rscorr_result);
        for k in 0..n_comb {
            let mut dw = Vec::new();
            let ik = math_engine::riempi_input(&self.project.gf, soll_ref, k, self.project.gf.teoria, &self.project.m, &mut dw);
            if ik.Be * ik.Le > 0.0 {
                let mut qk = math_engine::Qlim(&ik, &calc_ctx).qult;
                if ik.teoria == constants::ROCCIA { qk *= (self.project.gf.rdq as f64).powi(2); }
                let qtk = qk * ik.Be * ik.Le;
                let fsq = if ik.N > 0.0 { qtk / ik.N } else { f64::INFINITY };
                if fsq < bq_fs || (k == 0 && bq_fs.is_infinite()) { bq_fs = fsq; bq_idx = k; bq_v = qk; bq_t = qtk; }
                let rsk = math_engine::calcola_rscorrimento(&ik, ik.sisma, 1.0, 1.0, 1.25, 0.8, 0.0, false);
                let hk = (ik.Vx.powi(2) + ik.Vy.powi(2)).sqrt();
                let fss = if hk > 0.0 { rsk / hk } else { f64::INFINITY };
                if fss < bs_fs || (k == 0 && bs_fs.is_infinite()) { bs_fs = fss; bs_idx = k; bs_r = rsk; }
            }
        }
        self.min_qult_comb = bq_idx; self.min_qult_val = bq_v; self.min_qult_tot = bq_t; self.min_qult_fs = bq_fs;
        self.min_scorr_comb = bs_idx; self.min_scorr_res = bs_r; self.min_scorr_fs = bs_fs;
        if self.project.gf.Hfond == 0.0 {
            self.warnings.push("La profondità D della fondazione risulta non inserita".into());
        }
        if self.project.gf.Hfond + 2.0 * self.project.gf.Bfond < self.project.gf.pfalda {
            self.warnings.push("La profondità della falda è maggiore di D+2*B".into());
        }
        if self.project.gf.teoria == 0 && (inp.Mx + inp.My + inp.Vx + inp.Vy) != 0.0 {
            self.warnings.push("Terzaghi: la teoria scelta non gestisce momenti e tagli".into());
        }
        self.dirty = false;
    }
}

impl eframe::App for CaliffoApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let nome_finestra = if self.current_file.is_empty() {
            "Nuovo.clf"
        } else {
            std::path::Path::new(&self.current_file)
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or(self.current_file.as_str())
        };
        ctx.send_viewport_cmd(egui::ViewportCommand::Title(format!("CALIFFO 1.8.5.0 - [{}]", nome_finestra)));

        self.updater.poll();
        ctx.set_zoom_factor(self.ui_zoom);
        ctx.style_mut(|s| {
            s.interaction.tooltip_delay = 0.25;
            s.text_styles.insert(egui::TextStyle::Small, egui::FontId::proportional(12.0));
            s.text_styles.insert(egui::TextStyle::Body, egui::FontId::proportional(13.0));
            s.text_styles.insert(egui::TextStyle::Button, egui::FontId::proportional(12.5));
        });
        let modal_open = self.is_any_modal_open();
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

        if self.dirty { self.calculate(); }

        egui::TopBottomPanel::top("menu_and_toolbar").show(ctx, |ui| {
            if modal_open { ui.disable(); }
            egui::menu::bar(ui, |ui| {
                ui.menu_button(&self.translator.tr("File"), |ui| {
                    if menu_item_icon(ui, &self.translator.tr("Nuovo"), "Nuovo1.Image", include_bytes!("../../assets/csharp_icons/CaliffoPrinc__Nuovo1.Image.png"), true) { *self = Self::new(); ui.close_menu(); }
                    if menu_item_icon(ui, &self.translator.tr("Apri..."), "Apri1.Image", include_bytes!("../../assets/csharp_icons/CaliffoPrinc__Apri1.Image.png"), true) { ui.close_menu(); self.open_dialog(); }
                    if menu_item_icon(ui, &self.translator.tr("Salva"), "salva1.Image", include_bytes!("../../assets/csharp_icons/CaliffoPrinc__salva1.Image.png"), !self.current_file.is_empty()) {
                        let p = self.current_file.clone(); ui.close_menu(); self.save_file(std::path::Path::new(&p));
                    }
                    if menu_item_icon(ui, &self.translator.tr("Salva con nome..."), "Salvaconnome1.Image", include_bytes!("../../assets/csharp_icons/CaliffoPrinc__Salvaconnome1.Image.png"), true) { ui.close_menu(); self.save_dialog(); }
                    ui.separator();
                    if menu_item_icon(ui, &self.translator.tr("Stampa"), "Stampa1.Image", include_bytes!("../../assets/csharp_icons/CaliffoPrinc__Stampa1.Image.png"), true) {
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
                    if menu_item_icon(ui, &self.translator.tr("Esci"), "Esci1.Image", include_bytes!("../../assets/csharp_icons/CaliffoPrinc__Esci1.Image.png"), true) { ctx.send_viewport_cmd(egui::ViewportCommand::Close); }
                });

                ui.menu_button(&self.translator.tr("Carichi"), |ui| {
                    if menu_item_icon(ui, &self.translator.tr("Combinazioni di carico statiche (SLU)"), "Inseriscicarichi1.Image", include_bytes!("../../assets/csharp_icons/CaliffoPrinc__Inseriscicarichi1.Image.png"), true) {
                        self.open_carichi_dialog(0);
                        ui.close_menu();
                    }
                    if menu_item_icon(ui, &self.translator.tr("Combinazioni di carico sismiche (SLV/SLD)"), "Combinazionidicaricosismiche1.Image", include_bytes!("../../assets/csharp_icons/CaliffoPrinc__Combinazionidicaricosismiche1.Image.png"), true) {
                        self.open_carichi_dialog(1);
                        ui.close_menu();
                    }
                    if menu_item_icon(ui, "Combinazione di carico statica per teorie \"globali\" (SLV/SLD)", "CombinazionedicaricosismicaperteorieglobaliSLVSLD1.Image", include_bytes!("../../assets/csharp_icons/CaliffoPrinc__CombinazionedicaricosismicaperteorieglobaliSLVSLD1.Image.png"), true) {
                        self.open_carichi_dialog(2);
                        ui.close_menu();
                    }
                    if menu_item_icon(ui, &self.translator.tr("Combinazioni di carico (SLE per cedimenti)"), "CombinazionidicaricoSLEpercedimenti1.Image", include_bytes!("../../assets/csharp_icons/CaliffoPrinc__CombinazionidicaricoSLEpercedimenti1.Image.png"), true) {
                        self.open_carichi_dialog(3);
                        ui.close_menu();
                    }
                });
                ui.menu_button(&self.translator.tr("Cedimenti"), |ui| {
                    if menu_item_icon(ui, &self.translator.tr("Cedimento edometrico (terreni coesivi)"), "Cedimentoedometricoterrenicoerenti1.Image", include_bytes!("../../assets/csharp_icons/CaliffoPrinc__Cedimentoedometricoterrenicoerenti1.Image.png"), true) {
                        self.cedimenti_dialog.numcomb = 0;
                        self.show_cedimenti_window = true;
                        ui.close_menu();
                    }
                    if menu_item_noicon(ui, &self.translator.tr("Cedimento elastico (formula di Fox)"), true) {
                        self.fox_dialog.numcomb = 0;
                        self.fox_dialog.carica_valori_default(&self.project);
                        self.show_fox_window = true;
                        ui.close_menu();
                    }
                    if menu_item_noicon(ui, &self.translator.tr("Cedimento elastico (formula di Bowles)"), true) {
                        self.bowles_dialog.numcomb = 0;
                        self.bowles_dialog.carica_valori_default(&self.project);
                        self.show_bowles_window = true;
                        ui.close_menu();
                    }
                });
                ui.menu_button(&self.translator.tr("Strumenti"), |ui| {
                    if menu_item_icon(ui, &self.translator.tr("Forma generica fondazione"), "Formagenericafondazione1.Image", include_bytes!("../../assets/csharp_icons/CaliffoPrinc__Formagenericafondazione1.Image.png"), true) {
                        self.generica_dialog = GenericaDialog::from_project(&self.project);
                        self.show_generica_window = true;
                        ui.close_menu();
                    }
                    if menu_item_icon(ui, &self.translator.tr("Parametri Normativi"), "ParametriNormativi1.Image", include_bytes!("../../assets/csharp_icons/CaliffoPrinc__ParametriNormativi1.Image.png"), true) {
                        self.parametri_dialog = ParametriDialog::from_project(&self.project.m, &self.project.r);
                        self.show_parametri_window = true;
                        ui.close_menu();
                    }
                    if menu_item_icon(ui, &self.translator.tr("Confronto tra teorie"), "Confrontotrateorie1.Image", include_bytes!("../../assets/csharp_icons/CaliffoPrinc__Confrontotrateorie1.Image.png"), true) {
                        self.confronto_dialog.numcomb = self.current_comb;
                        self.confronto_dialog.ricalcola(&self.project);
                        self.show_confronto_window = true;
                        ui.close_menu();
                    }
                    if menu_item_icon(ui, &self.translator.tr("Ruota fondazione di 90°"), "Ruotafondazionedi901.Image", include_bytes!("../../assets/csharp_icons/CaliffoPrinc__Ruotafondazionedi901.Image.png"), true) { self.ruota_fondazione_90(); ui.close_menu(); }
                    let _ = menu_item_icon(ui, &self.translator.tr("Fondazioni poligonali per torri"), "PoliTorri", include_bytes!("../../assets/csharp_icons/CaliffoPrinc__Fondazionipoligonalipertorri1.Image.png"), false);
                    ui.separator();
                    if menu_item_icon(ui, &self.translator.tr("Preferenze Utente"), "Preferenzeutente1.Image", include_bytes!("../../assets/csharp_icons/CaliffoPrinc__Preferenzeutente1.Image.png"), true) {
                        self.utente_dialog = UtenteDialog::from_ctx(&self.calc_ctx, self.profmultb);
                        self.show_preferenze_window = true;
                        ui.close_menu();
                    }
                    if menu_item_icon(ui, &self.translator.tr("Funzione Ny di Terzaghi"), "FunzNy", include_bytes!("../../assets/csharp_icons/CaliffoPrinc__FunzioneNydiTerzaghi1.Image.png"), true) {
                        self.funzione_ny_dialog = FunzioneNyDialog::from_points(&self.ny_points);
                        self.show_funzione_ny_window = true;
                        ui.close_menu();
                    }
                    if menu_item_icon(ui, &self.translator.tr("Determinazione manuale modulo di taglio G"), "ModG", include_bytes!("../../assets/csharp_icons/CaliffoPrinc__DeterminazionemanualemoduloditaglioG1.Image.png"), true) {
                        self.manuale_g_dialog = ManualeGDialog::from_project(&self.project, 0.0, 0.0);
                        self.show_manuale_g_window = true;
                        ui.close_menu();
                    }
                    if menu_item_icon(ui, &self.translator.tr("Parametri fisici terreno"), "ParamFis", include_bytes!("../../assets/csharp_icons/CaliffoPrinc__Parametrifisiciterreno1.Image.png"), true) {
                        self.param_terreno_dialog = ParamTerrenoDialog::from_project(&self.project);
                        self.show_param_terreno_window = true;
                        ui.close_menu();
                    }
                    ui.separator();
                    ui.menu_button(&self.translator.tr("Personalizza"), |ui| {
                        if menu_item_icon(ui, &self.translator.tr("Lingua utente"), "LinguaUtente.Image", include_bytes!("../../assets/csharp_icons/CaliffoPrinc__LinguaUtente.Image.png"), true) { self.language_dialog = LanguageDialog::new(self.translator.lang); self.show_language_window = true; ui.close_menu(); }
                        if menu_item_icon(ui, &self.translator.tr("Unità di misura"), "Unitdimisura1.Image", include_bytes!("../../assets/csharp_icons/CaliffoPrinc__Unitdimisura1.Image.png"), true) {
                            self.unita_dialog_state = UnitaMisuraState::from_unita(&self.project.unita);
                            self.show_unita_window = true;
                            ui.close_menu();
                        }
                    });
                });
                ui.menu_button(&self.translator.tr("Aiuto"), |ui| {
                    if menu_item_icon(ui, &self.translator.tr("Contenuto"), "Contenuto", include_bytes!("../../assets/csharp_icons/CaliffoPrinc__Contenuto1.Image.png"), true) {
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
                    if menu_item_icon(ui, &self.translator.tr("Informazioni su..."), "InfoSu", include_bytes!("../../assets/csharp_icons/CaliffoPrinc__Informazionisu1.Image.png"), true) {
                        self.show_info_window = true;
                        ui.close_menu();
                    }
                });
            });

            ui.separator();
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                let _sz = egui::vec2(26.0, 24.0);
                if toolbar_icon_btn(ui, "Nuovo file", "radioButton1.Image", include_bytes!("../../assets/csharp_icons/CaliffoPrinc__radioButton1.Image.png")) { *self = Self::new(); }
                if toolbar_icon_btn(ui, "Apri file", "radioButton2.Image", include_bytes!("../../assets/csharp_icons/CaliffoPrinc__radioButton2.Image.png")) { self.open_dialog(); }
                if toolbar_icon_btn(ui, "Salva file", "SpSalva.Image", include_bytes!("../../assets/csharp_icons/CaliffoPrinc__SpSalva.Image.png")) {
                    if self.current_file.is_empty() { self.save_dialog(); } else { let p = self.current_file.clone(); self.save_file(std::path::Path::new(&p)); }
                }
                if toolbar_icon_btn(ui, "Salva con nome", "SalvaCome.Image", include_bytes!("../../assets/csharp_icons/CaliffoPrinc__SalvaCome.Image.png")) { self.save_dialog(); }
                if toolbar_icon_btn(ui, &self.translator.tr("Stampa"), "radioButton5.Image", include_bytes!("../../assets/csharp_icons/CaliffoPrinc__radioButton5.Image.png")) {
                    self.stampa_dialog = StampaDialog::from_project(&self.project);
                    self.show_stampa_window = true;
                }
                ui.separator();
                if toolbar_icon_btn(ui, "Carichi esterni statici (SLU)", "radioButton6.Image", include_bytes!("../../assets/csharp_icons/CaliffoPrinc__radioButton6.Image.png")) {
                    self.open_carichi_dialog(0);
                }
                if toolbar_icon_btn(ui, "Carichi esterni sismici", "radioButton7.Image", include_bytes!("../../assets/csharp_icons/CaliffoPrinc__radioButton7.Image.png")) {
                    self.open_carichi_dialog(1);
                }
                if toolbar_icon_btn(ui, "Carichi statici per teorie globali", "radioButton8.Image", include_bytes!("../../assets/csharp_icons/CaliffoPrinc__radioButton8.Image.png")) {
                    self.open_carichi_dialog(2);
                }
                if toolbar_icon_btn(ui, "Carichi esterni di esercizio SLE", "radioButton9.Image", include_bytes!("../../assets/csharp_icons/CaliffoPrinc__radioButton9.Image.png")) {
                    self.open_carichi_dialog(3);
                }
                ui.separator();
                if toolbar_icon_btn(ui, "Fondazione di forma generica", "radioButton10.Image", include_bytes!("../../assets/csharp_icons/CaliffoPrinc__radioButton10.Image.png")) {
                    self.generica_dialog = GenericaDialog::from_project(&self.project);
                    self.show_generica_window = true;
                }
                if toolbar_icon_btn(ui, "Cedimenti edometrici", "radioButton11.Image", include_bytes!("../../assets/csharp_icons/CaliffoPrinc__radioButton11.Image.png")) { self.status_msg = "Cedimenti edometrici in preparazione".into(); }
                if toolbar_icon_btn(ui, &self.translator.tr("Parametri fisici terreno"), "radioButton12.Image", include_bytes!("../../assets/csharp_icons/CaliffoPrinc__radioButton12.Image.png")) {
                    self.param_terreno_dialog = ParamTerrenoDialog::from_project(&self.project);
                    self.show_param_terreno_window = true;
                }
                ui.separator();
                if toolbar_icon_btn(ui, &self.translator.tr("Esci"), "radioButton13.Image", include_bytes!("../../assets/csharp_icons/CaliffoPrinc__radioButton13.Image.png")) { ctx.send_viewport_cmd(egui::ViewportCommand::Close); }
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
                if !self.current_file.is_empty() { ui.label(egui::RichText::new(format!("[{}]", self.current_file)).small()); }
                else if !self.status_msg.is_empty() { ui.label(egui::RichText::new(&self.status_msg).small().color(califfo_colors::FORMULA_NAVY)); }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    for &(z, lbl) in &[(1.30_f32, "130%"), (1.15_f32, "115%"), (1.0_f32, "100%")] {
                        let sel = (self.ui_zoom - z).abs() < 0.01;
                        if ui.selectable_label(sel, egui::RichText::new(lbl).small()).on_hover_text("Scala ingrandimento interfaccia").clicked() {
                            self.ui_zoom = z;
                        }
                    }
                    ui.label(egui::RichText::new("Zoom:").small());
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
                    ui.add_space(4.0);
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
                    self.ny_points = self.funzione_ny_dialog.to_points();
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
            crate::ui::simbologia::show_simbologia_dialog(ctx, &mut open, self.project.gf.teoria);
            self.show_simbologia_window = open;
        }

        if self.show_avvisi_window {
            let mut open = self.show_avvisi_window;
            crate::ui::avvisi::show_avvisi_dialog(ctx, &mut open, &self.avvisi_dialog);
            self.show_avvisi_window = open;
        }

        if self.show_stampa_window {
            let mut open = self.show_stampa_window;
            match crate::ui::stampa::show_stampa_dialog(ctx, &mut open, &mut self.stampa_dialog) {
                StampaDialogResult::Ok => {
                    let nome_clf = if self.current_file.is_empty() {
                        "Nuovo.clf"
                    } else {
                        std::path::Path::new(&self.current_file)
                            .file_name()
                            .and_then(|s| s.to_str())
                            .unwrap_or(self.current_file.as_str())
                    };
                    let rtf = crate::ui::stampa::genera_tabulato_rtf(&self.project, &self.stampa_dialog, &self.calc_ctx, nome_clf);
                    match self.stampa_dialog.formato {
                        FormatoStampa::Docx => {
                            if let Some(path) = rfd::FileDialog::new().set_file_name("Relazione_Califfo.doc").save_file() {
                                let _ = std::fs::write(&path, rtf);
                                let _ = std::process::Command::new("open").arg(&path).spawn();
                            }
                        }
                        FormatoStampa::Pdf => {
                            if let Some(path) = rfd::FileDialog::new().set_file_name("Relazione_Califfo.pdf").save_file() {
                                let tmp_rtf = "/tmp/califfo_report.rtf";
                                let _ = std::fs::write(tmp_rtf, &rtf);
                                if let Ok(out) = std::process::Command::new("/usr/sbin/cupsfilter")
                                    .args(["-m", "application/pdf", tmp_rtf])
                                    .output()
                                {
                                    if !out.stdout.is_empty() {
                                        let _ = std::fs::write(&path, &out.stdout);
                                        let _ = std::process::Command::new("open").arg(&path).spawn();
                                    }
                                }
                            }
                        }
                        FormatoStampa::Stampante => {
                            let tmp_rtf = "/tmp/califfo_print.rtf";
                            let _ = std::fs::write(tmp_rtf, &rtf);
                            let _ = std::process::Command::new("open").args(["-a", "Preview", tmp_rtf]).spawn();
                        }
                    }
                    self.show_stampa_window = false;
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
            crate::ui::info::show_info_dialog(ctx, &mut open, "1.8.5.0", "Novembre 2026");
            self.show_info_window = open;
        }

        // fine di update
    }
}

impl CaliffoApp {

    fn open_carichi_dialog(&mut self, mode: usize) {
        self.carichi_mode = mode;
        let soll_src = match mode {
            1 => &self.project.soll_si,
            2 => &self.project.soll_sg,
            3 => &self.project.soll_sle,
            _ => &self.project.soll_st,
        };
        self.soll_dialog_state = SollecitazioniDialogState::new(
            mode,
            soll_src,
            &self.project.soll_st,
            self.project.gf.alfaprinc,
            self.project.gf.sis.khi,
        );
        self.show_carichi_window = true;
    }

    fn carichi_window(&mut self, ctx: &egui::Context) {
        let mut open = self.show_carichi_window;
        match crate::ui::sollecitazioni::show_sollecitazioni_dialog(
            ctx,
            &mut open,
            &mut self.soll_dialog_state,
            &self.project.unita,
        ) {
            SollecitazioniDialogResult::Ok => {
                match self.soll_dialog_state.mode {
                    1 => self.project.soll_si = self.soll_dialog_state.soll,
                    2 => self.project.soll_sg = self.soll_dialog_state.soll,
                    3 => self.project.soll_sle = self.soll_dialog_state.soll,
                    _ => self.project.soll_st = self.soll_dialog_state.soll,
                }
                self.current_comb = 0;
                self.show_carichi_window = false;
                self.dirty = true;
            }
            SollecitazioniDialogResult::Cancel => {
                self.show_carichi_window = false;
            }
            SollecitazioniDialogResult::None => {
                self.show_carichi_window = open;
            }
        }
    }

    fn superficie_rottura_window(&mut self, ctx: &egui::Context) {
        let surface_data = SuperficieRottura::from_project(&self.project, self.eq_fi, self.eq_C);
        egui::Window::new("Dettagli sulla superficie di rottura")
            .open(&mut self.show_superficie_rottura_window)
            .resizable(true)
            .default_size([760.0, 440.0])
            .show(ctx, |ui| {
                crate::ui::sup_rottura::draw_surface_of_failure_window(ui, &surface_data);
            });
    }
    fn theory_panel(&mut self, ui: &mut egui::Ui) {
        egui::Frame::none()
            .fill(califfo_colors::BG_TEORIA)
            .stroke(egui::Stroke::new(1.0_f32, califfo_colors::BORDER))
            .inner_margin(6.0)
            .show(ui, |ui| {
                ui.set_width(652.0);
                ui.label(egui::RichText::new(&self.translator.tr("Teoria statica di base")).strong());

                egui::Grid::new("teorie_grid")
                    .num_columns(5)
                    .min_col_width(112.0)
                    .spacing([4.0, 2.0])
                    .show(ui, |ui| {
                        for &(idx, lbl) in &[(0usize, "Terzaghi '43"), (3, "Brinch Hansen '70"), (5, "EC7-2004"), (7, &self.translator.tr("Roccia"))] {
                            if ui.radio(self.project.gf.teoria == idx as i32, lbl).clicked() {
                                self.project.gf.teoria = idx as i32;
                                self.selected_theory = idx;
                                self.dirty = true;
                            }
                        }
                        if self.project.gf.teoria == constants::ROCCIA {
                            ui.horizontal(|ui| {
                                ui.label("RQD:");
                                if ui.add(egui::DragValue::new(&mut self.project.gf.rdq).speed(0.01).range(0.0..=1.0).fixed_decimals(2)).changed() {
                                    self.dirty = true;
                                }
                            });
                        } else {
                            ui.label("");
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
                    "Meyerhof (1963)", "Brinch Hansen (1970)", "Vesic (1975)", "EC7-2004",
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
                        6 => "qlim=cu·Nc+qtot",
                        9 => "qlim=cu·Nc·sc·ic+qtot",
                        _ => "qlim=cu·Nc·sc·dc·ic·bc·gc+qtot",
                    }
                };
                ui.label(egui::RichText::new(formula).strong().color(califfo_colors::FORMULA_NAVY));
            });
    }
    fn geometry_panel(&mut self, ui: &mut egui::Ui) {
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

                        // Riga 2: Profondità [D] | Incl. base [a]
                        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                            ui.set_width(94.0);
                            ui.label(format!("Profondità [D] ({}):", dl)).on_hover_text("Profondità del piano di posa dal piano campagna");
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
                    });
            });
    }

    fn operations_panel(&mut self, ui: &mut egui::Ui) {
        egui::Frame::none()
            .fill(califfo_colors::BG_RISULTATI)
            .stroke(egui::Stroke::new(1.0_f32, califfo_colors::BORDER))
            .inner_margin(6.0)
            .show(ui, |ui| {
                ui.set_width(302.0);
                ui.set_min_size(egui::vec2(302.0, 86.0));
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
            });
    }

    fn soil_panel(&mut self, ui: &mut egui::Ui) {
        let (fl, dl, digl) = self.get_u(0);
        let (fs, ds, digs) = self.get_u(3);
        let (fv, dv, digv) = self.get_u(4);

        ui.label(egui::RichText::new(&self.translator.tr("Parametri caratteristici terreno (premi INVIO per confermare i dati)")).small());
        let col_w_str = 56.0_f32;
        let col_w = 72.0_f32;
        let font_small = egui::FontId::proportional(11.0);

        egui::Grid::new("soil_and_eq_grid").num_columns(9).spacing([2.0, 2.0]).show(ui, |ui| {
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
            hdr(ui, &format!("cu ({})", ds), "Coesione non drenata caratteristica cuk (condizioni non drenate)", col_w);
            hdr(ui, &format!("Hstr ({})", dl), "Spessore dello strato", col_w);
            hdr(ui, &format!("Eed ({})", ds), "Modulo edometrico del terreno", col_w);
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
                        let cell_linear_idx = i * 8 + $cid;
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
                                if ui.input(|inp| inp.key_pressed(egui::Key::Enter)) && cell_linear_idx + 1 < 40 {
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
                cell_f!(&mut self.project.gf.str.Dr[i], 1.0, 2, 0.0, 1.0, 7);
                ui.end_row();
            }
            if let Some((op, row_idx)) = soil_action {
                let s = &mut self.project.gf.str;
                match op {
                    0 => {
                        for k in 0..5 {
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

    fn strato_eq_panel(&mut self, ui: &mut egui::Ui) {
        let (fl, dl, digl) = self.get_u(0);
        let (_, ds, _digs) = self.get_u(3);
        let (_, dv, _digv) = self.get_u(4);
        let col_w_str = 56.0_f32;
        let col_w = 72.0_f32;
        let font_small = egui::FontId::proportional(11.0);

        let b_str = format!("{:.*}", digl, (self.project.gf.Bfond as f64) * fl).replace('.', ",");
        let d_str = format!("{:.*}", digl, (self.project.gf.Hfond as f64) * fl).replace('.', ",");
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

    fn water_table_panel(&mut self, ui: &mut egui::Ui) {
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
        let punz_en = !self.project.gf.drenata && self.project.gf.teoria != constants::ROCCIA;
        ui.add_enabled_ui(punz_en, |ui| {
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

    fn section_canvas(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            if ui.selectable_label(self.active_canvas_tab == 0, &self.translator.tr("Sezione/Stratigrafia")).clicked() {
                self.active_canvas_tab = 0;
            }
            if ui.selectable_label(self.active_canvas_tab == 1, &self.translator.tr("Vista dall'alto")).clicked() {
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
        let (fl, _, digl) = self.get_u(0);
        let (_, _, digv) = self.get_u(4);
        let (_, _, digs) = self.get_u(3);
        let canvas_size = egui::vec2(ui.available_width(), 225.0);
        let (response, painter) = ui.allocate_painter(canvas_size, egui::Sense::hover());
        let top = response.rect.top();
        let left = response.rect.left();
        let right = response.rect.right();
        let bottom = response.rect.bottom();

        painter.rect_filled(response.rect, 0.0, egui::Color32::from_rgb(250, 250, 250));

        let brown = egui::Color32::from_rgb(139, 69, 19);
        let red = egui::Color32::from_rgb(210, 40, 40);
        let grey = egui::Color32::from_rgb(190, 190, 190);
        let black = egui::Color32::from_rgb(0, 0, 0);

        let y_pc = top + 36.0;
        let mut total_h: f32 = 0.0;
        let mut n_str = 0usize;
        for i in 0..5 {
            if self.project.gf.str.h[i] > 0.0 {
                total_h += (self.project.gf.str.h[i] as f32) / 100.0;
                n_str = i + 1;
            }
        }
        if total_h < 0.5 { total_h = 6.0; n_str = 1; }

        let avail_h = (bottom - y_pc - 6.0).max(80.0);
        let scale = (avail_h / total_h).min(38.0);
        let terr_h = (total_h * scale).min(avail_h);

        // Disegna i singoli strati con sfumatura rosa/beige come nel C#
        let mut cur_y = y_pc;
        for i in 0..n_str {
            let h_m = (self.project.gf.str.h[i] as f32) / 100.0;
            if h_m <= 0.0 { continue; }
            let sh = (h_m * scale).min(y_pc + terr_h - cur_y);
            let shade = (240 - (i as u8) * 10, 206 - (i as u8) * 10, 200 - (i as u8) * 10);
            let r_str = egui::Rect::from_min_size(egui::pos2(left + 6.0, cur_y), egui::vec2(right - left - 12.0, sh));
            painter.rect_filled(r_str, 0.0, egui::Color32::from_rgb(shade.0, shade.1, shade.2));
            painter.rect_stroke(r_str, 0.0, egui::Stroke::new(1.0_f32, brown));
            painter.text(egui::pos2(left + 10.0, cur_y + sh - 2.0), egui::Align2::LEFT_BOTTOM, format!("{}", i + 1), egui::FontId::proportional(11.0), black);
            cur_y += sh;
        }
        painter.line_segment([egui::pos2(left + 6.0, y_pc), egui::pos2(right - 6.0, y_pc)], egui::Stroke::new(2.0_f32, brown));

        // Fondazione
        let b_px = ((self.project.gf.Bfond as f32) / 100.0) * scale;
        let d_px = ((self.project.gf.Hfond as f32) / 100.0) * scale;
        let fx = left + 26.0;
        let fond_rect = egui::Rect::from_min_size(egui::pos2(fx, y_pc), egui::vec2(b_px, d_px));
        painter.rect_filled(fond_rect, 0.0, grey);
        painter.rect_stroke(fond_rect, 0.0, egui::Stroke::new(2.0_f32, black));

        // Triangolo rosso Piano campagna
        let fcx = fx + b_px / 2.0;
        painter.add(egui::Shape::convex_polygon(vec![
            egui::pos2(fcx - 10.0, y_pc - 13.0),
            egui::pos2(fcx + 10.0, y_pc - 13.0),
            egui::pos2(fcx, y_pc - 1.0),
        ], red, egui::Stroke::new(1.0_f32, black)));
        painter.text(egui::pos2(fcx, y_pc - 15.0), egui::Align2::CENTER_BOTTOM, "Piano campagna", egui::FontId::proportional(11.0), black);
        // Bulbo superficie di rottura (centrato sullo spigolo destro della fondazione, come nel C#)
        let fi = self.eq_fi.clamp(0.0, 45.0_f64.to_radians());
        let psi_a = if self.project.gf.teoria == 0 {
            (fi as f32).max(0.08)
        } else {
            (std::f64::consts::FRAC_PI_4 + fi / 2.0) as f32
        };
        let psi_p = (std::f64::consts::FRAC_PI_4 - fi / 2.0) as f32;
        let base_y = y_pc + d_px;
        let corner_r = egui::pos2(fx + b_px, base_y);
        let tip = egui::pos2(fcx, base_y + (b_px / 2.0) * psi_a.tan());
        let gray_pen = egui::Stroke::new(1.0_f32, egui::Color32::GRAY);

        // Triangolo attivo sotto la fondazione
        painter.line_segment([egui::pos2(fx, base_y), tip], gray_pen);
        painter.line_segment([tip, corner_r], gray_pen);

        // Spirale logaritmica da tip fino all'uscita passiva a base_y
        let k_tan = fi.tan() as f32;
        let r0 = (b_px / (2.0 * psi_a.cos())).max(2.0);
        let theta_tot = (std::f32::consts::PI - psi_a - psi_p).max(0.2);
        let mut spir_pts = Vec::with_capacity(17);
        for s in 0..=16 {
            let ang = ((s as f32) / 16.0) * theta_tot;
            let r = r0 * (ang * k_tan).exp();
            let phi_ang = psi_a + ang;
            spir_pts.push(egui::pos2(
                corner_r.x - r * phi_ang.cos(),
                corner_r.y + r * phi_ang.sin(),
            ));
        }
        if let Some(&p_end) = spir_pts.last() {
            let dy_out = (p_end.y - base_y).max(0.0);
            let dx_out = dy_out / psi_p.tan().max(0.2);
            let p_out = egui::pos2((p_end.x + dx_out).min(right - 14.0), base_y);
            spir_pts.push(p_out);
            painter.line_segment([corner_r, p_out], gray_pen);
        }
        painter.add(egui::Shape::line(spir_pts, gray_pen));

        // Falda
        let pfalda_m = (self.project.gf.pfalda as f32) / 100.0;
        if pfalda_m > 0.0 && pfalda_m < total_h {
            let fy = y_pc + pfalda_m * scale;
            painter.line_segment([egui::pos2(left + 6.0, fy), egui::pos2(right - 6.0, fy)], egui::Stroke::new(1.5_f32, egui::Color32::from_rgb(0, 140, 220)));
            painter.text(egui::pos2(right - 10.0, fy - 4.0), egui::Align2::RIGHT_BOTTOM, format!("Quota falda: -{:.*}", digl, (self.project.gf.pfalda as f64) * fl), egui::FontId::proportional(10.5), egui::Color32::from_rgb(0, 100, 200));
        }

        let q_pen = egui::Stroke::new(1.0_f32, black);
        let dash_h = |p: &egui::Painter, x: f32, y: f32| {
            p.line_segment([egui::pos2(x, y - 5.0), egui::pos2(x, y + 5.0)], q_pen);
            p.line_segment([egui::pos2(x + 3.5, y - 3.5), egui::pos2(x - 3.5, y + 3.5)], q_pen);
        };
        let dash_v = |p: &egui::Painter, x: f32, y: f32| {
            p.line_segment([egui::pos2(x - 5.0, y), egui::pos2(x + 5.0, y)], q_pen);
            p.line_segment([egui::pos2(x + 3.5, y - 3.5), egui::pos2(x - 3.5, y + 3.5)], q_pen);
        };
        let rot_txt = |p: &egui::Painter, s: String, cx: f32, cy: f32| {
            let g = p.layout_no_wrap(s, egui::FontId::proportional(11.0), black);
            let pos = egui::pos2(cx - g.rect.height() / 2.0, cy + g.rect.width() / 2.0);
            let mut ts = egui::epaint::TextShape::new(pos, g, black);
            ts.angle = -std::f32::consts::FRAC_PI_2;
            p.add(egui::Shape::Text(ts));
        };

        // Quota B (con lineette verticali + diagonali)
        let yb = base_y + 16.0;
        painter.line_segment([egui::pos2(fx, yb), egui::pos2(fx + b_px, yb)], q_pen);
        dash_h(&painter, fx, yb); dash_h(&painter, fx + b_px, yb);
        painter.text(egui::pos2(fcx, yb - 2.0), egui::Align2::CENTER_BOTTOM, format!("{:.*}", digl, (self.project.gf.Bfond as f64) * fl), egui::FontId::proportional(11.0), black);

        // Quota D (con lineette orizzontali + diagonali)
        let xd = fx + b_px + 18.0;
        painter.line_segment([egui::pos2(xd, y_pc), egui::pos2(xd, base_y)], q_pen);
        dash_v(&painter, xd, y_pc); dash_v(&painter, xd, base_y);
        rot_txt(&painter, format!("{:.*}", digl, (self.project.gf.Hfond as f64) * fl), xd - 8.0, y_pc + d_px / 2.0);

        // Quota altezza totale terreno a destra (con lineette orizzontali + diagonali)
        let xt = right - 14.0;
        painter.line_segment([egui::pos2(xt, y_pc), egui::pos2(xt, y_pc + terr_h)], q_pen);
        dash_v(&painter, xt, y_pc); dash_v(&painter, xt, y_pc + terr_h);
        rot_txt(&painter, format!("{:.*}", digl, (total_h as f64 * 100.0) * fl), xt - 8.0, y_pc + terr_h / 2.0);

        // Tooltip strato al passaggio del mouse
        if let Some(pos) = response.hover_pos() {
            if pos.y >= y_pc && pos.y <= y_pc + terr_h {
                let depth_m = (pos.y - y_pc) / scale;
                let mut acc = 0.0_f32;
                for i in 0..n_str {
                    let h_m = (self.project.gf.str.h[i] as f32) / 100.0;
                    if depth_m <= acc + h_m || i == n_str - 1 {
                        let (fv, dv, _) = self.get_u(4);
                        let (fs, ds, _) = self.get_u(3);
                        let tip = format!(
                            "ynat={:.*} ({})\nysat={:.*} ({})\nfi={:.1} (deg)\nc'={:.*} ({})\ncu={:.*} ({})",
                            digv, (self.project.gf.str.gamman[i] as f64) * fv, dv,
                            digv, (self.project.gf.str.gammas[i] as f64) * fv, dv,
                            self.project.gf.str.fi[i],
                            digs, (self.project.gf.str.C[i] as f64) * fs, ds,
                            digs, (self.project.gf.str.cu[i] as f64) * fs, ds,
                        );
                        egui::Area::new(egui::Id::new("strato_hover_tip"))
                            .order(egui::Order::Tooltip)
                            .fixed_pos(pos + egui::vec2(14.0, 14.0))
                            .interactable(false)
                            .show(ui.ctx(), |ui| {
                                egui::Frame::popup(ui.style()).show(ui, |ui| {
                                    ui.label(egui::RichText::new(tip).small());
                                });
                            });
                        break;
                    }
                    acc += h_m;
                }
            }
        }
    }

    fn draw_vista_alto(&self, ui: &mut egui::Ui) {
        let (fl, _, digl) = self.get_u(0);
        let canvas_size = egui::vec2(ui.available_width(), 225.0);
        let (response, painter) = ui.allocate_painter(canvas_size, egui::Sense::hover());
        let left = response.rect.left();
        let right = response.rect.right();
        let top = response.rect.top();
        let bottom = response.rect.bottom();
        let cx = (left + right) / 2.0;
        let cy = (top + bottom) / 2.0;

        painter.rect_filled(response.rect, 0.0, egui::Color32::from_rgb(250, 250, 250));

        let b_m = (self.project.gf.Bfond as f32) / 100.0;
        let l_m = (self.project.gf.Lfond as f32) / 100.0;
        let scale = ((response.rect.width() - 140.0) / l_m.max(0.2))
            .min((response.rect.height() - 95.0) / b_m.max(0.2))
            .clamp(15.0, 90.0);

        let b_px = b_m * scale;
        let l_px = l_m * scale;
        let rect_l = cx - l_px / 2.0;
        let rect_r = cx + l_px / 2.0;
        let rect_t = cy - b_px / 2.0;
        let rect_b = cy + b_px / 2.0;

        let green = egui::Color32::from_rgb(0, 128, 0);
        let brown = egui::Color32::from_rgb(139, 69, 19);
        let black = egui::Color32::BLACK;

        // Fondazioni e area reagente
        let fond_rect = egui::Rect::from_min_size(egui::pos2(rect_l, rect_t), egui::vec2(l_px, b_px));
        painter.rect_filled(fond_rect, 0.0, egui::Color32::from_rgb(192, 192, 192));
        let be_px = ((self.be_val as f32) / 100.0) * scale;
        let le_px = ((self.le_val as f32) / 100.0) * scale;
        let reag_rect = egui::Rect::from_center_size(egui::pos2(cx, cy), egui::vec2(le_px, be_px));
        painter.rect_filled(reag_rect, 0.0, egui::Color32::from_rgb(240, 206, 200));
        painter.rect_stroke(reag_rect, 0.0, egui::Stroke::new(2.0_f32, brown));
        painter.rect_stroke(fond_rect, 0.0, egui::Stroke::new(1.5_f32, black));
        painter.circle_filled(egui::pos2(cx, cy), 3.0, brown);

        // Assi tratteggiati
        let dash_st = egui::Stroke::new(1.0_f32, black);
        let mut x = left + 4.0;
        while x < right - 4.0 { painter.line_segment([egui::pos2(x, cy), egui::pos2((x + 4.0).min(right - 4.0), cy)], dash_st); x += 8.0; }
        let mut y = top + 4.0;
        while y < bottom - 4.0 { painter.line_segment([egui::pos2(cx, y), egui::pos2(cx, (y + 4.0).min(bottom - 4.0))], dash_st); y += 8.0; }

        // Etichette B, B', L, L'
        let f11 = egui::FontId::proportional(11.0);
        painter.text(egui::pos2(rect_l + 3.0, cy - 2.0), egui::Align2::LEFT_BOTTOM, "B", f11.clone(), black);
        painter.text(egui::pos2(reag_rect.right() - 3.0, cy - 2.0), egui::Align2::RIGHT_BOTTOM, "B'", f11.clone(), black);
        painter.text(egui::pos2(cx + 3.0, reag_rect.top() + 2.0), egui::Align2::LEFT_TOP, "L'", f11.clone(), black);
        painter.text(egui::pos2(cx + 3.0, rect_b - 2.0), egui::Align2::LEFT_BOTTOM, "L", f11.clone(), black);

        // Quota L (sopra) con lineette verticali + diagonali e Quota B (a destra) con lineette orizzontali + diagonali
        let q_pen = egui::Stroke::new(1.0_f32, black);
        let dash_h = |p: &egui::Painter, x: f32, y: f32| {
            p.line_segment([egui::pos2(x, y - 5.0), egui::pos2(x, y + 5.0)], q_pen);
            p.line_segment([egui::pos2(x + 3.5, y - 3.5), egui::pos2(x - 3.5, y + 3.5)], q_pen);
        };
        let dash_v = |p: &egui::Painter, x: f32, y: f32| {
            p.line_segment([egui::pos2(x - 5.0, y), egui::pos2(x + 5.0, y)], q_pen);
            p.line_segment([egui::pos2(x + 3.5, y - 3.5), egui::pos2(x - 3.5, y + 3.5)], q_pen);
        };
        let yl = rect_t - 14.0;
        painter.line_segment([egui::pos2(rect_l, yl), egui::pos2(rect_r, yl)], q_pen);
        dash_h(&painter, rect_l, yl); dash_h(&painter, rect_r, yl);
        painter.text(egui::pos2(cx, yl - 2.0), egui::Align2::CENTER_BOTTOM, format!("{:.*}", digl, (self.project.gf.Lfond as f64) * fl), f11.clone(), black);

        let xb = rect_r + 16.0;
        painter.line_segment([egui::pos2(xb, rect_t), egui::pos2(xb, rect_b)], q_pen);
        dash_v(&painter, xb, rect_t); dash_v(&painter, xb, rect_b);
        let g_b = painter.layout_no_wrap(format!("{:.*}", digl, (self.project.gf.Bfond as f64) * fl), f11.clone(), black);
        let mut ts_b = egui::epaint::TextShape::new(egui::pos2(xb - 8.0 - g_b.rect.height() / 2.0, cy + g_b.rect.width() / 2.0), g_b, black);
        ts_b.angle = -std::f32::consts::FRAC_PI_2;
        painter.add(egui::Shape::Text(ts_b));

        // Frecce e archi ellittici convenzioni segni (Vx=Vl, My=Ml in alto; Mx=Mb, Vy=Vb a destra)
        let g_pen = egui::Stroke::new(1.5_f32, green);
        let vx_y = top + 30.0;
        painter.text(egui::pos2(cx - 24.0, vx_y), egui::Align2::RIGHT_CENTER, "Vx=Vl", f11.clone(), green);
        painter.line_segment([egui::pos2(cx - 20.0, vx_y), egui::pos2(cx + 20.0, vx_y)], g_pen);
        painter.line_segment([egui::pos2(cx + 20.0, vx_y), egui::pos2(cx + 14.0, vx_y - 4.0)], g_pen);
        painter.line_segment([egui::pos2(cx + 20.0, vx_y), egui::pos2(cx + 14.0, vx_y + 4.0)], g_pen);
        painter.text(egui::pos2(cx - 6.0, top + 10.0), egui::Align2::RIGHT_CENTER, "Y", f11.clone(), green);
        painter.text(egui::pos2(cx + 28.0, top + 14.0), egui::Align2::LEFT_CENTER, "My=Ml", f11.clone(), green);

        // Arco ellittico My=Ml attorno all'asse Y + punta allineata all'estremo dell'arco (verso Nord-Ovest)
        let (ya, yb_r, y_cy) = (24.0_f32, 10.0_f32, top + 16.0);
        let (ys, ye) = (5.0 * std::f32::consts::FRAC_PI_4, -std::f32::consts::FRAC_PI_4);
        for s in 0..24 {
            let t1 = ys - (s as f32) / 24.0 * (ys - ye);
            let t2 = ys - ((s + 1) as f32) / 24.0 * (ys - ye);
            painter.line_segment([egui::pos2(cx + ya * t1.cos(), y_cy + yb_r * t1.sin()), egui::pos2(cx + ya * t2.cos(), y_cy + yb_r * t2.sin())], g_pen);
        }
        let draw_arrow_v = |p: &egui::Painter, tip: egui::Pos2, v1: egui::Vec2, v2: egui::Vec2, deg: f32| {
            let rot = |v: egui::Vec2, a: f32| egui::vec2(v.x * a.cos() - v.y * a.sin(), v.x * a.sin() + v.y * a.cos());
            let r = deg.to_radians();
            p.line_segment([tip, tip + rot(v1, r)], g_pen);
            p.line_segment([tip, tip + rot(v2, r)], g_pen);
        };

        let pey = egui::pos2(cx + ya * ye.cos(), y_cy + yb_r * ye.sin());
        draw_arrow_v(&painter, pey, egui::vec2(-2.0, 6.0), egui::vec2(6.0, 2.0), -30.0);

        // Freccia Vy=Vb (verso l'ALTO, spostata di 5 px a sinistra) e arco ellittico Mx=Mb a destra
        let vy_x = right - 31.0;
        painter.line_segment([egui::pos2(vy_x, cy - 18.0), egui::pos2(vy_x, cy + 18.0)], g_pen);
        painter.line_segment([egui::pos2(vy_x, cy - 18.0), egui::pos2(vy_x - 4.0, cy - 12.0)], g_pen);
        painter.line_segment([egui::pos2(vy_x, cy - 18.0), egui::pos2(vy_x + 4.0, cy - 12.0)], g_pen);
        painter.text(egui::pos2(right - 4.0, cy - 28.0), egui::Align2::RIGHT_BOTTOM, "Mx=Mb", f11.clone(), green);
        painter.text(egui::pos2(right - 4.0, cy + 28.0), egui::Align2::RIGHT_TOP, "Vy=Vb", f11.clone(), green);
        painter.text(egui::pos2(right - 10.0, cy + 6.0), egui::Align2::RIGHT_CENTER, "X", f11, green);

        let (ma, mb_r, m_cx) = (10.0_f32, 24.0_f32, right - 16.0);
        let (ms, me) = (3.0 * std::f32::consts::FRAC_PI_4, -3.0 * std::f32::consts::FRAC_PI_4);
        for s in 0..24 {
            let t1 = ms + (s as f32) / 24.0 * (me - ms);
            let t2 = ms + ((s + 1) as f32) / 24.0 * (me - ms);
            painter.line_segment([egui::pos2(m_cx + ma * t1.cos(), cy + mb_r * t1.sin()), egui::pos2(m_cx + ma * t2.cos(), cy + mb_r * t2.sin())], g_pen);
        }
        let pem = egui::pos2(m_cx + ma * me.cos(), cy + mb_r * me.sin());
        draw_arrow_v(&painter, pem, egui::vec2(6.0, 2.0), egui::vec2(2.0, -6.0), -30.0);
    }


    fn results_panel(&mut self, ui: &mut egui::Ui) {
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
                        let has_bg = matches!(teoria, 2 | 3 | 4 | 5 | 6 | 7 | 8);
                        let rows: [(&str, [bool; 3], [f64; 3]); 8] = [
                            ("Nc, Nq, Ny", [true, !self.project.gf.drenata, !self.project.gf.drenata], [self.nc_val, self.nq_val, self.ny_val]),
                            ("sc, sq, sy", [true, teoria != 0, !self.project.gf.drenata], [self.sc_val, self.sq_val, self.sy_val]),
                            ("dc, dq, dy", [teoria != 0 && teoria != 5, teoria != 0 && teoria != 5, !self.project.gf.drenata && teoria != 0 && teoria != 5], [self.dc_val, self.dq_val, self.dy_val]),
                            ("ic, iq, iy", [teoria != 0, teoria != 0, !self.project.gf.drenata && teoria != 0], [self.ic_val, self.iq_val, self.iy_val]),
                            ("bc, bq, by", [has_bg, has_bg && !self.project.gf.drenata, has_bg && !self.project.gf.drenata], [self.bc_val, self.bq_val, self.by_val]),
                            ("gc, gq, gy", [has_bg && teoria != 5, has_bg && teoria != 5 && !self.project.gf.drenata, has_bg && teoria != 5 && !self.project.gf.drenata], [self.gc_val, self.gq_val, self.gy_val]),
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
                    ui.label(egui::RichText::new(format!("Resistenza a scorrimento ({}):", df)).small());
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
