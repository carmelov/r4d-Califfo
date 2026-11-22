use eframe::egui::{self, Color32, Stroke, Painter, Rect};
use crate::math_engine::{Nq, Ny, Nc};
use crate::models::CaliffoProject;
use crate::constants::*;
use crate::math_engine::{Kp, K};

/// Struct to hold surface of failure data
#[derive(Debug, Clone)]
pub struct SurfaceOfFailure {
    pub theory: i32,
    pub b_fond: f64,
    pub h_fond: f64,
    pub fi: f64,
    pub c: f64,
    pub q0: f64,
    pub alfa_b: f64,
    pub alfa_p: f64,
}

impl Default for SurfaceOfFailure {
    fn default() -> Self {
        Self {
            theory: 0,
            b_fond: 1.0,
            h_fond: 1.0,
            fi: 30.0 * std::f64::consts::PI / 180.0,
            c: 10.0,
            q0: 0.0,
            alfa_b: 0.0,
            alfa_p: 0.0,
        }
    }
}

impl SurfaceOfFailure {
    pub fn new() -> Self {
        Self::default()
    }
}

/// Draw the surface of failure visualization
pub fn draw_surface_of_failure(
    painter: &Painter,
    rect: Rect,
    surface_data: &SurfaceOfFailure,
) {
    let center_x = rect.center().x;
    let center_y = rect.center().y;
    
    // Calculate scale factors based on dimensions
    let scale_x = 40.0;
    let scale_y = 40.0;
    
    // Calculate dimensions
    let b_pixels = surface_data.b_fond * scale_x;
    let h_pixels = surface_data.h_fond * scale_y;
    
    // Draw the ground surface
    let ground_y = center_y + h_pixels / 2.0;
    let ground_rect = Rect::from_min_size(
        egui::Pos2::new(center_x - b_pixels / 2.0, ground_y),
        egui::Vec2::new(b_pixels, h_pixels / 2.0)
    );
    
    painter.rect_filled(ground_rect, 0.0, Color32::from_rgb(139, 69, 19));
    
    // Draw foundation
    let foundation_rect = Rect::from_min_size(
        egui::Pos2::new(center_x - b_pixels / 2.0, ground_y - h_pixels),
        egui::Vec2::new(b_pixels, h_pixels / 2.0)
    );
    
    painter.rect_filled(foundation_rect, 0.0, Color32::from_rgb(128, 128, 128));
}

/// Draw the detailed surface of failure window
pub fn draw_surface_of_failure_window(
    ui: &mut egui::Ui,
    surface_data: &SurfaceOfFailure,
) {
    ui.heading("Dettaglio superficie rottura");
    
    // Create a canvas for the visualization
    let available_size = ui.available_size();
    let canvas_size = egui::Vec2::new(available_size.x - 20.0, available_size.y - 100.0);
    
    let (canvas_rect, painter) = ui.allocate_painter(canvas_size, egui::Sense::hover());
    
    // Draw the surface visualization
    draw_surface_of_failure(surface_data, canvas_size, &painter);
}