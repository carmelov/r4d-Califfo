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


pub(crate) mod califfo_colors {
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
pub(crate) fn app_icon_tex(ctx: &egui::Context, name: &'static str, bytes: &'static [u8]) -> Option<egui::TextureId> {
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
pub(crate) fn menu_item_icon(ui: &mut egui::Ui, label: &str, name: &'static str, bytes: &'static [u8], enabled: bool) -> bool {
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
pub(crate) fn menu_item_noicon(ui: &mut egui::Ui, label: &str, enabled: bool) -> bool {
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

pub(crate) fn it3(v: f64) -> String { format!("{:.3}", v).replace('.', ",") }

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
    pub(crate) dirty: bool,
    pub(crate) current_comb: usize,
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

    pub(crate) fn get_u(&self, idx: usize) -> (f64, String, usize) {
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

    pub(crate) fn fmt_u(&self, val_int: f64, idx: usize) -> String {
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
        ctx.send_viewport_cmd(egui::ViewportCommand::Title(format!("CALIFFO 1.8.6.0 - [{}]", nome_finestra)));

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
            crate::ui::info::show_info_dialog(ctx, &mut open, "1.8.6.0", "Novembre 2026");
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










}
