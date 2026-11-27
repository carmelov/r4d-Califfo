#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

// src/main.rs
// Entry point dell'applicazione r4d-Califfo
// Replica fedele dell'interfaccia di CALIFFO 1.8.0.0

use eframe::egui;
use r4d_califfo::ui::CaliffoApp;

fn load_app_icon() -> Option<egui::IconData> {
    let bytes = include_bytes!("../assets/califfo_icon.png");
    let img = image::load_from_memory(bytes).ok()?.to_rgba8();
    let (width, height) = img.dimensions();
    Some(egui::IconData {
        rgba: img.into_raw(),
        width,
        height,
    })
}

fn main() -> Result<(), eframe::Error> {
    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size([1200.0, 800.0])
        .with_min_inner_size([800.0, 600.0])
        .with_title("CALIFFO 1.8.0.0 - [Nuovo.clf]");

    if let Some(icon) = load_app_icon() {
        viewport = viewport.with_icon(std::sync::Arc::new(icon));
    }

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "r4d-Califfo",
        options,
        Box::new(|_cc| Ok(Box::new(CaliffoApp::new()))),
    )
}
