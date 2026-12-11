// src/ui/funzione_ny.rs
// Traduzione fedele di FunzioneNy.cs / FunzioneNy.Designer.cs

use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, Sense, Stroke, Vec2};
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

static NY_ICONS: OnceLock<Mutex<HashMap<&'static str, egui::TextureHandle>>> = OnceLock::new();

fn ny_icon_tex(ctx: &egui::Context, name: &'static str, bytes: &'static [u8]) -> Option<egui::TextureId> {
    let lock = NY_ICONS.get_or_init(|| Mutex::new(HashMap::new()));
    let mut map = lock.lock().ok()?;
    if let Some(t) = map.get(name) {
        return Some(t.id());
    }
    let img = image::load_from_memory(bytes).ok()?.to_rgba8();
    let cimg = egui::ColorImage::from_rgba_unmultiplied(
        [img.width() as usize, img.height() as usize],
        img.as_raw(),
    );
    let tex = ctx.load_texture(name, cimg, egui::TextureOptions::NEAREST);
    let id = tex.id();
    map.insert(name, tex);
    Some(id)
}

fn ctx_menu_icon_btn(
    ui: &mut egui::Ui,
    label: &str,
    name: &'static str,
    bytes: &'static [u8],
) -> bool {
    let mut clicked = false;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        let (r, p) = ui.allocate_painter(Vec2::new(16.0, 16.0), Sense::hover());
        if let Some(tid) = ny_icon_tex(ui.ctx(), name, bytes) {
            p.image(
                tid,
                r.rect,
                Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                Color32::WHITE,
            );
        }
        if ui.button(label).clicked() {
            clicked = true;
        }
    });
    clicked
}

/// Curva standard Terzaghi (1943) / Kumbhojkar (1993) come default di ny1dflt
pub fn default_terzaghi_ny() -> Vec<(f32, f32)> {
    vec![
        (0.0_f32, 0.0_f32),
        (1.0_f32, 0.0968_f32),
        (2.0_f32, 0.1841_f32),
        (3.0_f32, 0.2714_f32),
        (4.0_f32, 0.3587_f32),
        (5.0_f32, 0.446_f32),
        (6.0_f32, 0.5333_f32),
        (7.0_f32, 0.6206_f32),
        (8.0_f32, 0.7079_f32),
        (9.0_f32, 0.7952_f32),
        (1e+01_f32, 0.8825_f32),
        (1.1e+01_f32, 1.035_f32),
        (1.2e+01_f32, 1.202_f32),
        (1.3e+01_f32, 1.369_f32),
        (1.4e+01_f32, 1.724_f32),
        (1.5e+01_f32, 2.14_f32),
        (1.6e+01_f32, 2.524_f32),
        (1.7e+01_f32, 2.898_f32),
        (1.8e+01_f32, 3.273_f32),
        (1.9e+01_f32, 3.913_f32),
        (2e+01_f32, 4.626_f32),
        (2.1e+01_f32, 5.486_f32),
        (2.2e+01_f32, 6.397_f32),
        (2.3e+01_f32, 7.503_f32),
        (2.4e+01_f32, 8.792_f32),
        (2.5e+01_f32, 10.28_f32),
        (2.6e+01_f32, 11.92_f32),
        (2.7e+01_f32, 13.75_f32),
        (2.8e+01_f32, 15.73_f32),
        (2.9e+01_f32, 17.93_f32),
        (3e+01_f32, 20.43_f32),
        (3.1e+01_f32, 23.39_f32),
        (3.2e+01_f32, 26.72_f32),
        (3.3e+01_f32, 31.14_f32),
        (3.4e+01_f32, 36.42_f32),
        (3.5e+01_f32, 42.54_f32),
        (3.6e+01_f32, 50.28_f32),
        (3.7e+01_f32, 60.53_f32),
        (3.8e+01_f32, 78.43_f32),
        (3.9e+01_f32, 100.0_f32),
        (4.4e+01_f32, 240.0_f32),
        (4.8e+01_f32, 760.0_f32),
    ]
}

pub fn default_martin_ny() -> Vec<(f32, f32)> {
    let d = crate::math_engine::nymrt_default();
    let n = (d.numpunti.max(0) as usize).min(100);
    (0..n).map(|i| (d.asc[i], d.ord[i])).collect()
}

pub fn default_kumbhojkar_ny() -> Vec<(f32, f32)> {
    let d = crate::math_engine::nykbj_default();
    let n = (d.numpunti.max(0) as usize).min(100);
    (0..n).map(|i| (d.asc[i], d.ord[i])).collect()
}

#[derive(Debug, Clone)]
pub struct FunzioneNyDialog {
    /// Tabella attiva: 0 = Terzaghi (1943), 1 = Martin (2005), 2 = Kumbhojkar (1993)
    pub tab_attiva: usize,
    /// 3 tabelle da 100 righe ciascuna: [Terzaghi, Martin, Kumbhojkar]
    pub tabelle: [Vec<(String, String)>; 3],
    /// Alias compatibile per la tabella correntemente visualizzata
    pub righe: Vec<(String, String)>,
    pub riga_corrente: usize,
}

impl Default for FunzioneNyDialog {
    fn default() -> Self {
        Self::from_all_points(&default_terzaghi_ny(), &default_martin_ny(), &default_kumbhojkar_ny())
    }
}

impl FunzioneNyDialog {
    fn fill_rows(pts: &[(f32, f32)]) -> Vec<(String, String)> {
        let mut rows = vec![(String::new(), String::new()); 100];
        for (k, &(x, y)) in pts.iter().take(100).enumerate() {
            rows[k].0 = format!("{:.2}", x);
            rows[k].1 = format!("{:.4}", y);
        }
        rows
    }

    fn parse_rows(rows: &[(String, String)]) -> Vec<(f32, f32)> {
        let mut out = Vec::new();
        for (k, (sx, sy)) in rows.iter().enumerate() {
            let x = sx.trim().replace(',', ".").parse::<f32>().unwrap_or(0.0);
            let y = sy.trim().replace(',', ".").parse::<f32>().unwrap_or(0.0);
            if x != 0.0 || y != 0.0 || k == 0 {
                out.push((x, y));
            }
        }
        out
    }

    pub fn from_points(pts: &[(f32, f32)]) -> Self {
        let t = if pts.is_empty() { default_terzaghi_ny() } else { pts.to_vec() };
        Self::from_all_points(&t, &default_martin_ny(), &default_kumbhojkar_ny())
    }

    pub fn from_all_points(terz: &[(f32, f32)], mart: &[(f32, f32)], kumb: &[(f32, f32)]) -> Self {
        let d0 = default_terzaghi_ny();
        let d1 = default_martin_ny();
        let d2 = default_kumbhojkar_ny();
        let t0 = Self::fill_rows(if terz.is_empty() { &d0 } else { terz });
        let t1 = Self::fill_rows(if mart.is_empty() { &d1 } else { mart });
        let t2 = Self::fill_rows(if kumb.is_empty() { &d2 } else { kumb });
        Self {
            tab_attiva: 0,
            righe: t0.clone(),
            tabelle: [t0, t1, t2],
            riga_corrente: 0,
        }
    }

    pub fn switch_tab(&mut self, new_tab: usize) {
        let cur = self.tab_attiva.min(2);
        self.tabelle[cur] = self.righe.clone();
        let next = new_tab.min(2);
        self.tab_attiva = next;
        self.righe = self.tabelle[next].clone();
        self.riga_corrente = 0;
    }

    pub fn to_all_points(&mut self) -> (Vec<(f32, f32)>, Vec<(f32, f32)>, Vec<(f32, f32)>) {
        let cur = self.tab_attiva.min(2);
        self.tabelle[cur] = self.righe.clone();
        (
            Self::parse_rows(&self.tabelle[0]),
            Self::parse_rows(&self.tabelle[1]),
            Self::parse_rows(&self.tabelle[2]),
        )
    }

    pub fn ripristina_default(&mut self, pts: &[(f32, f32)]) {
        for k in 0..100 {
            if k < pts.len() {
                self.righe[k].0 = format!("{:.2}", pts[k].0);
                self.righe[k].1 = format!("{:.4}", pts[k].1);
            } else {
                self.righe[k].0.clear();
                self.righe[k].1.clear();
            }
        }
    }

    pub fn azzera_tabella(&mut self) {
        for k in 0..100 {
            self.righe[k].0.clear();
            self.righe[k].1.clear();
        }
    }

    pub fn copia_riga_sopra_cursore(&mut self) {
        let riga = self.riga_corrente.min(99);
        for k in (riga..99).rev() {
            self.righe[k + 1] = self.righe[k].clone();
        }
    }

    pub fn cancella_riga_cursore(&mut self) {
        let riga = self.riga_corrente.min(99);
        for k in riga..99 {
            self.righe[k] = self.righe[k + 1].clone();
        }
        self.righe[99] = (String::new(), String::new());
    }

    pub fn to_points(&self) -> Vec<(f32, f32)> {
        let mut out = Vec::new();
        for (k, (sx, sy)) in self.righe.iter().enumerate() {
            let x = sx.trim().replace(',', ".").parse::<f32>().unwrap_or(0.0);
            let y = sy.trim().replace(',', ".").parse::<f32>().unwrap_or(0.0);
            if x != 0.0 || y != 0.0 || k == 0 {
                out.push((x, y));
            }
        }
        out
    }
}

pub enum FunzioneNyResult {
    None,
    Ok,
    Cancel,
}

pub fn show_funzione_ny_dialog(
    ctx: &egui::Context,
    open: &mut bool,
    state: &mut FunzioneNyDialog,
    default_pts: &[(f32, f32)],
) -> FunzioneNyResult {
    let mut result = FunzioneNyResult::None;
    let border = Stroke::new(1.0_f32, Color32::from_rgb(128, 128, 128));
    let maroon = Color32::from_rgb(128, 0, 0);
    let font_sm = FontId::proportional(11.0);

    egui::Window::new("Tabelle funzione Ny (Terzaghi, Martin, Kumbhojkar)")
        .open(open)
        .resizable(false)
        .collapsible(false)
        .fixed_size([724.0, 405.0])
        .show(ctx, |ui| {
            let vis = ui.visuals_mut();
            vis.widgets.inactive.weak_bg_fill = Color32::from_rgb(242, 242, 242);
            vis.widgets.inactive.bg_stroke = border;

            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("Curva Ny da visualizzare / modificare:").strong().small());
                for (idx, lbl) in [(0, "Terzaghi (1943)"), (1, "Martin (2005)"), (2, "Kumbhojkar (1993)")] {
                    if ui.selectable_label(state.tab_attiva == idx, lbl).clicked() && state.tab_attiva != idx {
                        state.switch_tab(idx);
                    }
                }
            });
            ui.separator();

            ui.horizontal_top(|ui| {
                // COLONNA SINISTRA: Punti diagramma (max 100) + TabFunz
                ui.vertical(|ui| {
                    ui.set_width(196.0);
                    ui.label("Punti diagramma (max 100)");

                    egui::Frame::none().stroke(border).inner_margin(2.0).show(ui, |ui| {
                        // Intestazione tabella
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 2.0;
                            ui.add_sized([54.0, 18.0], egui::Label::new(egui::RichText::new("Punto").strong().small()));
                            ui.add_sized([62.0, 18.0], egui::Label::new(egui::RichText::new("fi (deg)").strong().small()));
                            ui.add_sized([68.0, 18.0], egui::Label::new(egui::RichText::new("Ny (adim)").strong().small()));
                        });
                        ui.separator();

                        egui::ScrollArea::vertical()
                            .id_salt("funzione_ny_scroll")
                            .max_height(302.0)
                            .show(ui, |ui| {
                                for k in 0..100 {
                                    let is_cur = state.riga_corrente == k;
                                    let row_resp = ui.horizontal(|ui| {
                                        ui.spacing_mut().item_spacing.x = 2.0;
                                        let lbl = if is_cur {
                                            egui::RichText::new(format!("▶ {}", k + 1)).strong().small()
                                        } else {
                                            egui::RichText::new(format!("  {}", k + 1)).small()
                                        };
                                        if ui.add_sized([54.0, 18.0], egui::SelectableLabel::new(is_cur, lbl)).clicked() {
                                            state.riga_corrente = k;
                                        }

                                        let r1 = ui.add_sized(
                                            [62.0, 18.0],
                                            egui::TextEdit::singleline(&mut state.righe[k].0)
                                                .horizontal_align(egui::Align::RIGHT)
                                                .font(font_sm.clone()),
                                        );
                                        if r1.gained_focus() {
                                            state.riga_corrente = k;
                                        }
                                        if r1.lost_focus() {
                                            if let Ok(v) = state.righe[k].0.trim().replace(',', ".").parse::<f32>() {
                                                state.righe[k].0 = format!("{:.2}", v);
                                            }
                                        }

                                        let r2 = ui.add_sized(
                                            [68.0, 18.0],
                                            egui::TextEdit::singleline(&mut state.righe[k].1)
                                                .horizontal_align(egui::Align::RIGHT)
                                                .font(font_sm.clone()),
                                        );
                                        if r2.gained_focus() {
                                            state.riga_corrente = k;
                                        }
                                        if r2.lost_focus() {
                                            if let Ok(v) = state.righe[k].1.trim().replace(',', ".").parse::<f32>() {
                                                state.righe[k].1 = format!("{:.4}", v);
                                            }
                                        }
                                    });

                                    // Menu contestuale tasto destro con le 3 icone originali di FunzioneNy.resx
                                    row_resp.response.context_menu(|ui| {
                                        state.riga_corrente = k;
                                        if ctx_menu_icon_btn(
                                            ui,
                                            &crate::ui::language::tr("Azzera intera tabella"),
                                            "ny_azzera",
                                            include_bytes!("../../assets/csharp_icons/FunzioneNy__Azzeratabella1.Image.png"),
                                        ) {
                                            state.azzera_tabella();
                                            ui.close_menu();
                                        }
                                        ui.separator();
                                        if ctx_menu_icon_btn(
                                            ui,
                                            "Copia riga sopra il cursore",
                                            "ny_copia",
                                            include_bytes!("../../assets/csharp_icons/FunzioneNy__Copiarerigasoprailcursore1.Image.png"),
                                        ) {
                                            state.copia_riga_sopra_cursore();
                                            ui.close_menu();
                                        }
                                        if ctx_menu_icon_btn(
                                            ui,
                                            "Cancella riga del cursore",
                                            "ny_canc",
                                            include_bytes!("../../assets/csharp_icons/FunzioneNy__Cancellarigadelcursore1.Image.png"),
                                        ) {
                                            state.cancella_riga_cursore();
                                            ui.close_menu();
                                        }
                                    });
                                }
                            });
                    });
                });

                ui.add_space(6.0);

                // COLONNA DESTRA: Diagramma funzione Ny (500 x 300) + pulsanti inferiori
                ui.vertical(|ui| {
                    ui.set_width(500.0);
                    ui.label("Diagramma funzione Ny");

                    let (resp, p) = ui.allocate_painter(Vec2::new(500.0, 300.0), Sense::hover());
                    let ox = resp.rect.left();
                    let oy = resp.rect.top();

                    p.rect_filled(resp.rect, 5.0, Color32::WHITE);
                    p.rect_stroke(resp.rect, 5.0, Stroke::new(1.0_f32, Color32::BLACK));
                    let pc = p.with_clip_rect(resp.rect.shrink(1.0));

                    let x0 = ox + 34.0;
                    let y0 = oy + 278.0;
                    let x_right = ox + 490.0;
                    let y_top = oy + 12.0;

                    pc.line_segment([Pos2::new(x_right, y0), Pos2::new(x0, y0)], Stroke::new(1.0_f32, Color32::BLACK));
                    pc.line_segment([Pos2::new(x0, y0), Pos2::new(x0, y_top)], Stroke::new(1.0_f32, Color32::BLACK));
                    pc.text(Pos2::new(ox + 456.0, oy + 262.0), Align2::LEFT_TOP, "fi (deg)", FontId::proportional(10.5), Color32::BLACK);
                    pc.text(Pos2::new(x0 + 6.0, y_top), Align2::LEFT_TOP, "Ny", FontId::proportional(10.5), Color32::BLACK);

                    let pts = state.to_points();
                    let mut xmin = 1_000_000.0_f32;
                    let mut xmax = -1_000_000.0_f32;
                    let mut ymin = 1_000_000.0_f32;
                    let mut ymax = -1_000_000.0_f32;
                    for &(x, y) in &pts {
                        xmin = xmin.min(x);
                        xmax = xmax.max(x);
                        ymin = ymin.min(y);
                        ymax = ymax.max(y);
                    }
                    // Determina scala metrica in direzione X ed Y
                    let scx = if !pts.is_empty() && (xmax - xmin).abs() > 1e-6 { 442.0 / (xmax - xmin) } else { 1.0 };
                    let scy = if !pts.is_empty() && (ymax - ymin).abs() > 1e-6 { 248.0 / (ymax - ymin) } else { 1.0 };

                    // Disegna griglia orizzontale
                    let stepy = if !pts.is_empty() { ((ymax - ymin) / 8.0).floor().max(1.0) } else { 10.0 };
                    let grid_pen = Stroke::new(1.0_f32, Color32::from_rgb(192, 192, 192));
                    for k in 1..=8 {
                        let gy = y0 - scy * (k as f32) * stepy;
                        if gy >= y_top {
                            pc.line_segment([Pos2::new(x0, gy), Pos2::new(x_right, gy)], grid_pen);
                            pc.text(Pos2::new(x0 - 3.0, gy), Align2::RIGHT_CENTER, format!("{:.0}", (k as f32) * stepy), FontId::proportional(9.5), Color32::BLACK);
                        }
                    }

                    // Disegna griglia verticale
                    let stepx = if !pts.is_empty() { ((xmax - xmin) / 20.0).floor() + 1.0 } else { 5.0 };
                    pc.text(Pos2::new(x0 - 4.0, y0 + 2.0), Align2::LEFT_TOP, "0°", FontId::proportional(9.5), Color32::BLACK);
                    for k in 1..=16 {
                        let gx = x0 + scx * (k as f32) * stepx;
                        if gx <= x_right {
                            pc.line_segment([Pos2::new(gx, y0), Pos2::new(gx, y_top)], grid_pen);
                            pc.text(Pos2::new(gx - 6.0, y0 + 2.0), Align2::LEFT_TOP, format!("{:.0}°", (k as f32) * stepx), FontId::proportional(9.5), Color32::BLACK);
                        }
                    }

                    let cur_x = state.righe[state.riga_corrente.min(99)].0.trim().replace(',', ".").parse::<f32>().unwrap_or(0.0);
                    let gx_sel = x0 + scx * cur_x;
                    if gx_sel >= x0 && gx_sel <= x_right {
                        pc.line_segment([Pos2::new(gx_sel, y0), Pos2::new(gx_sel, y_top)], Stroke::new(2.0_f32, Color32::GRAY));
                    }

                    let red_pen = Stroke::new(1.3_f32, Color32::RED);
                    for (k, &(px, py)) in pts.iter().enumerate() {
                        let p_cur = Pos2::new(x0 + scx * px, y0 - scy * py);
                        let p_prev = if k == 0 { Pos2::new(x0, y0) } else { Pos2::new(x0 + scx * pts[k - 1].0, y0 - scy * pts[k - 1].1) };
                        pc.line_segment([p_prev, p_cur], red_pen);
                        pc.circle_filled(p_cur, 2.5, Color32::WHITE);
                        pc.circle_stroke(p_cur, 2.5, red_pen);
                    }

                    ui.add_space(6.0);

                    ui.horizontal(|ui| {
                        if ui.add_sized([153.0, 23.0], egui::Button::new("Ripristina valori di default")).clicked() {
                            let def = match state.tab_attiva {
                                1 => default_martin_ny(),
                                2 => default_kumbhojkar_ny(),
                                _ => if default_pts.is_empty() { default_terzaghi_ny() } else { default_pts.to_vec() },
                            };
                            state.ripristina_default(&def);
                        }
                        ui.add_space(4.0);
                        ui.vertical(|ui| {
                            ui.set_width(142.0);
                            ui.label(egui::RichText::new("Inserire in tabella i gradi in").color(maroon).small());
                            ui.label(egui::RichText::new("ordine sempre crescente").color(maroon).small());
                        });
                        if ui.add_sized([90.0, 23.0], egui::Button::new("OK")).clicked() { result = FunzioneNyResult::Ok; }
                        ui.add_space(6.0);
                        if ui.add_sized([90.0, 23.0], egui::Button::new(&crate::ui::language::tr("Annulla"))).clicked() { result = FunzioneNyResult::Cancel; }
                    });
                });
            });
        });

    result
}
