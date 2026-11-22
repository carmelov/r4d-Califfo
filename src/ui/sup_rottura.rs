use eframe::egui::{self, Color32, Stroke, Painter, Rect};
use crate::math_engine::{Nq, Ny, Nc};
use crate::models::CaliffoProject;
use crate::constants::*;

/// Struct per conteneri i dati della superficie rottura
#[derive(Debug, Clone)]
pub struct SuperficieRottura {
    pub theory: i32,
    pub b_fond: f64,
    pub h_fond: f64,
    pub fi: f64,
    pub c: f64,
    pub q0: f64,
    pub alfa_b: f64,
    pub alfa_p: f64,
}

impl Default for SuperficieRottura {
    fn default() -> Self {
        Self {
            theory: 0,
            b_fond: 1.0,
            h_fond: 1.0,
            fi: 30.0 * std::std::f64::consts::PI / 180.0,
            c: 10.0,
            q0: 0.0,
            alfa_b: 0.0,
            alfa_p: 0.0,
        }
    }
}

impl SuperficieRottura {
    pub fn new() -> Self {
        Self::default()
    }
}

/// Dessina la visualizzazione della superficie rottura
pub fn dessina_superficie_rottura(
    painter: &Painter,
    rect: Rect,
    surface_data: &SuperficieRottura,
) {
    let center_x = rect.center().x;
    let center_y = rect.center().y;

    // Calcola factores escala basati sulle dimensioni
    let scale_x = 40.0;
    let scale_y = 40.0;

    // Calcola dimensioni
    let b_pixels = surface_data.b_fond * scale_x;
    let h_pixels = surface_data.h_fond * scale_y;

    // Dessina superficie terreno
    let ground_y = center_y + h_pixels / 2.0;
    let ground_rect = Rect::from_min_size(
        egui::Pos2::new(center_x - b_pixels / 2.0, ground_y),
        egui::Vec2::new(b_pixels, h_pixels / 2.0)
    );

    painter.rect_filled(ground_rect, 0.0, Color32::from_rgb(139, 69, 19));

    // Dessina fondazione
    let foundation_rect = Rect::from_min_size(
        egui::Pos2::new(center_x - b_pixels / 2.0, ground_y - h_pixels),
        egui::Vec2::new(b_pixels, h_pixels / 2.0)
    );

    painter.rect_filled(foundation_rect, 0.0, Color32::from_rgb(128, 128, 128));
}

/// Dessina la finestra della visualizzazione della superficie rottura
pub fn dessina_fwindow_superficie_rottura(
    ui: &mut egui::Ui,
    surface_data: &SuperficieRottura,
) {
    ui.heading("Dettaglio superficie rottura");
}