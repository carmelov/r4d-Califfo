// Size size;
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
use crate::ui::cedimenti_mayne_poulos::CedimentiMaynePoulosDialog;
use crate::ui::bulbo_tensioni::BulboTensioniDialog;
use crate::ui::consolidazione::ConsolidazioneDialog;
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
    // Inizia impostando le caratteristiche della bitmap
    // DISEGNO VISTA DALL'ALTO
    // DISEGNO SEZIONE/STRATIGRAFIA
    let cimg = egui::ColorImage::from_rgba_unmultiplied([img.width() as usize, img.height() as usize], img.as_raw());
    let tex = ctx.load_texture(name, cimg, egui::TextureOptions::NEAREST);
    let id = tex.id();
    map.insert(name, tex);
    Some(id)
}
// INIZIO: Preso dalla funzione del cpp Timer1Timer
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

// Salva il calcolo manuale di G
// salva i dati sismici
// Salva punti di applicazione forza sezione poligonale generica
// Salva vertici sezione poligonale generica
// Salva criteri profondità per medie ponderate parametri geotecnici terreni stratificati
// Salva i parametri M ed R di Normativa
// Salva unità di misura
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
    pub show_mayne_poulos_window: bool,
    pub mayne_poulos_dialog: CedimentiMaynePoulosDialog,
    pub show_bulbo_window: bool,
    pub bulbo_dialog: BulboTensioniDialog,
    pub show_consolidazione_window: bool,
    pub show_skempton_window: bool,
    pub show_schmertmann_window: bool,
    pub schmertmann_dialog: crate::ui::schmertmann::SchmertmannDialog,
    pub skempton_dialog: crate::ui::skempton_bjerrum::SkemptonBjerrumDialog,
    pub consolidazione_dialog: ConsolidazioneDialog,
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
    pub cedimenti_stato_inizializzato: bool,
    pub show_tabella_combinazioni_window: bool,
    pub tabella_combinazioni_dialog: crate::ui::tabella_combinazioni::TabellaCombinazioniDialog,
    /// Zoom dell'ultimo frame in cui è stato applicato il set_visuals/set_style (P2: one-shot).
    pub applied_zoom: f32,
    /// Titolo della finestra dell'ultimo frame in cui è stato inviato il comando (P3: one-shot).
    pub applied_title: String,
    /// Canale di comunicazione per l'esportazione/stampa in background (P4).
    pub export_rx: Option<std::sync::mpsc::Receiver<()>>,
    /// Contesto egui per request_repaint dal thread di export (P4).
    pub export_ctx: Option<egui::Context>,


}


mod logic;
mod update;
