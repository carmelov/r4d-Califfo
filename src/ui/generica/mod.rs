// src/ui/generica.rs
// Traduzione fedele di GenericaDialog.cs / GenericaDialog.Designer.cs

use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, Sense, Shape, Stroke, Vec2};
use crate::constants::*;
use crate::models::{CaliffoProject, Geometria, Sollecitazioni, UnitaMisura};
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

static GENERICA_ICONS: OnceLock<Mutex<HashMap<&'static str, egui::TextureHandle>>> = OnceLock::new();


#[derive(Debug, Clone, Copy, Default)]
pub struct ZoomState {
    pub xg: f32,
    pub yg: f32,
    pub magn: f32,
}

#[derive(Debug, Clone, Copy)]
pub struct OggettoSnap {
    pub tipo: i32, // -1=nessuno, 0=vertice, 1=punto medio lato, 2=punto forza
    pub numogg: usize,
    pub numoggp1: usize,
    pub xogg: f32,
    pub yogg: f32,
}

impl Default for OggettoSnap {
    fn default() -> Self {
        Self {
            tipo: -1,
            numogg: 0,
            numoggp1: 0,
            xogg: 0.0,
            yogg: 0.0,
        }
    }
}

#[derive(Debug, Clone)]
pub struct UndoStep {
    pub tipo: i32,
    pub numero: usize,
    pub step: i32,
    pub operazione: i32,
    pub param: f32,
    pub x: Vec<f32>,
    pub y: Vec<f32>,
}

impl Default for UndoStep {
    fn default() -> Self {
        Self {
            tipo: 0,
            numero: 0,
            step: 0,
            operazione: 0,
            param: 0.0,
            x: vec![0.0; 100],
            y: vec![0.0; 100],
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct CarattGeoIdeali {
    pub area: f32,
    pub xg: f32,
    pub yg: f32,
    pub ia: f32,
    pub ib: f32,
    pub alfa: f32,
    pub beff: f32,
    pub leff: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SubDialogGenerica {
    None,
    SezRett,
    SezT,
    SezCR,
    SezTL,
    SezCirc,
    InsDelta { i: usize, ip1: usize },
    Cancella,
    Raccorda,
    ModificaCoord,
    InsRotaz,
    ScalaSezione,
    PassoForze,
    Carichi { tipo: usize, npf: usize }, // 0=SLU, 1=Sisma, 2=SLE
}

#[derive(Debug, Clone)]
pub struct GenericaDialog {
    pub gf: Geometria,
    pub soll_stpf: Vec<Sollecitazioni>,
    pub soll_sipf: Vec<Sollecitazioni>,
    pub soll_slepf: Vec<Sollecitazioni>,
    pub selez: [bool; 100],
    pub selezpf: [bool; NMAXFRZ],

    // Stato viewport CAD
    pub xg: f32,
    pub yg: f32,
    pub magn: f32,
    pub xp: f32,
    pub yp: f32,
    pub operazione: i32,
    pub ctrlform: i32,
    pub nn: usize,
    pub psp: bool,
    pub xsel: f32,
    pub ysel: f32,
    pub origx: f32,
    pub origy: f32,
    pub finalx: f32,
    pub finaly: f32,
    pub grid: bool,
    pub ortho: bool,
    pub numv_vis: bool,
    pub zp: [ZoomState; 5],
    pub ogg: [OggettoSnap; 2],
    pub un: Vec<UndoStep>,
    pub geo: CarattGeoIdeali,

    // Input testuale punti / distanza
    pub punto_txt: String,
    pub ins_punto_vis: bool,
    pub ins_punto_label: String,
    pub dist_info_txt: String,
    pub ins_dist_vis: bool,
    pub dist_da_txt: String,
    pub dist_a_txt: String,
    pub dist_val: f64,
    pub dist_dx: f64,
    pub dist_dy: f64,

    // Sotto-dialoghi modali
    pub sub_dlg: SubDialogGenerica,
    pub sub_b0: f64,
    pub sub_b1: f64,
    pub sub_h_tot: f64,
    pub sub_s_ala: f64,
    pub sub_x1: f64,
    pub sub_x2: f64,
    pub sub_y1: f64,
    pub sub_y2: f64,
    pub sub_raggio: f64,
    pub sub_dx: f64,
    pub sub_dy: f64,
    pub sub_fisso_modo: usize, // 0=FissoI, 1=FissoC, 2=FissoJ
    pub sub_modo_entita: usize, // 0=Vertici, 1=Forze, 2=Tutto
    pub sub_alfa_deg: f64,
    pub sub_fatt_scala: f64,
    pub sub_passo_cost: bool,
    pub sub_passo_val: f64,
    pub sub_n_barre: usize,
    pub sub_arm_vert: bool,
    pub coord_rows: Vec<(bool, usize, String, f64, f64)>,

    pub soll_pf_dlg: crate::ui::sollecitazioni::SollecitazioniDialogState,

}

pub enum GenericaDialogResult {
    None,
    Ok,
    Cancel,
}
impl Default for GenericaDialog {
    fn default() -> Self {
        Self {
            gf: Geometria::default(),
            soll_stpf: vec![Sollecitazioni::default(); NMAXFRZ],
            soll_sipf: vec![Sollecitazioni::default(); NMAXFRZ],
            soll_slepf: vec![Sollecitazioni::default(); NMAXFRZ],
            selez: [false; 100],
            selezpf: [false; NMAXFRZ],
            xg: 18.0,
            yg: 326.0,
            magn: 1.0,
            xp: 0.0,
            yp: 0.0,
            operazione: 1,
            ctrlform: 0,
            nn: 0,
            psp: false,
            xsel: 0.0,
            ysel: 0.0,
            origx: 0.0,
            origy: 0.0,
            finalx: 0.0,
            finaly: 0.0,
            grid: false,
            ortho: true,
            numv_vis: false,
            zp: [ZoomState::default(); 5],
            ogg: [OggettoSnap::default(); 2],
            un: vec![UndoStep::default(); 200],
            geo: CarattGeoIdeali::default(),
            punto_txt: String::new(),
            ins_punto_vis: false,
            ins_punto_label: "Punto:".to_string(),
            dist_info_txt: String::new(),
            ins_dist_vis: false,
            dist_da_txt: String::new(),
            dist_a_txt: String::new(),
            dist_val: 0.0,
            dist_dx: 0.0,
            dist_dy: 0.0,
            sub_dlg: SubDialogGenerica::None,
            sub_b0: 200.0,
            sub_b1: 100.0,
            sub_h_tot: 150.0,
            sub_s_ala: 50.0,
            sub_x1: 150.0,
            sub_x2: 100.0,
            sub_y1: 150.0,
            sub_y2: 100.0,
            sub_raggio: 25.0,
            sub_dx: 0.0,
            sub_dy: 0.0,
            sub_fisso_modo: 0,
            sub_modo_entita: 0,
            sub_alfa_deg: 0.0,
            sub_fatt_scala: 1.0,
            sub_passo_cost: true,
            sub_passo_val: 20.0,
            sub_n_barre: 3,
            sub_arm_vert: true,
            coord_rows: Vec::new(),
            soll_pf_dlg: crate::ui::sollecitazioni::SollecitazioniDialogState::default(),
        }
    }
}

//---------------------------------------------------------------------------
fn azimuth_segmento(x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
    let dx = x2 - x1;
    let dy = y2 - y1;
    if dx == 0.0 && dy == 0.0 {
        return 0.0;
    }
    let mut azm = dx.atan2(dy);
    if azm < 0.0 {
        azm += 2.0 * std::f32::consts::PI;
    }
    azm
}


pub mod geometria;
pub mod ui;

pub use ui::*;
