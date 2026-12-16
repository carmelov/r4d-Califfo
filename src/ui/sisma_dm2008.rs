// Stabilisce periodo di riferimento per l'azione sismica
// src/ui/sisma_dm2008.rs
// Traduzione fedele di SismaDM2008Dialog.cs / SismaDM2008Dialog.Designer.cs
// e Parametri_punti_DM2008 da GlobalMembers.cs

use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, Sense, Stroke, Vec2};
use crate::models::DatiSismici;

const RETICOLO_INGV_CSV: &str = include_str!("../../CLF-Pnt_INGV.clx");

#[derive(Debug, Clone, Default)]
pub struct SismaDM2008 {
    pub ID: i32,
    pub longit: f32,
    pub latid: f32,
    pub ag: [f32; 9],
    pub f0: [f32; 9],
    pub Tc: [f32; 9],
    pub agv: f32,
    pub f0v: f32,
    pub Tcv: f32,
    pub delta_cc: f32,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct ParamAg2008 {
    pub ag: f32,
    pub f0: f32,
    pub Tc: f32,
    pub fuori_reticolo: bool,
}

#[derive(Debug, Clone)]
pub struct SismaDM2008Dialog {
    pub latid: f32,
    pub longit: f32,
    pub cat_terre_idx: usize,   // 0..=4 ("A: Rocce...", ..., "E: Terreni...")
    pub stato_lim_idx: usize,   // 0..=3 ("SLO", "SLD", "SLV", "SLC")
    pub vita_nom_idx: usize,    // 0->"10", 1->"50", 2->"100"
    pub classe_idx: usize,      // 0->"I", 1->"II", 2->"III", 3->"IV"
    pub topogr_idx: usize,      // 0..=3 ("T1", "T2", "T3", "T4")
    pub st_edit: f32,
    pub no_beta: bool,
    pub azz_kv: bool,
    pub imponi_ag_rsl: bool,
    pub kh_manuale: bool,
    // Valori calcolati
    pub cu: f32,
    pub vr: f32,
    pub vn_ritorno: f32,
    pub pbs: SismaDM2008,
    pub pas: SismaDM2008,
    pub pbd: SismaDM2008,
    pub pad: SismaDM2008,
    pub aft: ParamAg2008,
    pub ss: f32,
    pub st: f32,
    pub beta: f32,
    pub khi: f32,
    pub khk: f32,
    pub kv: f32,
    pub teta: f32,
}

pub enum SismaDM2008Result {
    None,
    Ok,
    Cancel,
}

const VITA_NOM_VALS: [f32; 3] = [10.0, 50.0, 100.0];
const CU_VALS: [f32; 4] = [0.7, 1.0, 1.5, 2.0];

// ------------------------------------------------------------------------------- //
// Scopo funzione   : Trova i punti del reticolo nazionale + vicini alla struttura //
// Parametri formali: latid,longit=coordinate punto struttura                      //
// Valore restituito: ag2008=parametri ag, f0, Tc per costruzione spettro 2008     //
// Implementazione  : 03/09/2009 (CAP 6.0.2.20)                                    //
// Autore           : Francesco Coppola                                            //
// ------------------------------------------------------------------------------- //
pub fn parametri_punti_dm2008(
    latid: f32,
    longit: f32,
    mut vn: f32,
) -> (ParamAg2008, SismaDM2008, SismaDM2008, SismaDM2008, SismaDM2008) {
    let mut aft = ParamAg2008::default();
    let mut pbs = SismaDM2008 { delta_cc: 10.0, ID: 0, ..Default::default() };
    let mut pas = SismaDM2008 { delta_cc: 15.0, ID: 0, ..Default::default() };
    let mut pbd = SismaDM2008 { delta_cc: 10.0, ID: 0, ..Default::default() };
    let mut pad = SismaDM2008 { delta_cc: 10.0, ID: 0, ..Default::default() };

    if vn < 30.0 { vn = 30.0; }
    if vn > 2475.0 { vn = 2475.0; }

    for line in RETICOLO_INGV_CSV.lines() {
        let parts: Vec<&str> = line.split(',').map(|s| s.trim()).filter(|s| !s.is_empty()).collect();
        if parts.len() < 30 {
            continue;
        }
        let mut pf = SismaDM2008::default();
        pf.ID = parts[0].parse().unwrap_or(0);
        pf.longit = parts[1].parse().unwrap_or(0.0);
        pf.latid = parts[2].parse().unwrap_or(0.0);
        for j in 0..9 {
            pf.ag[j] = parts[3 + j * 3].parse().unwrap_or(0.0);
            pf.f0[j] = parts[4 + j * 3].parse().unwrap_or(0.0);
            pf.Tc[j] = parts[5 + j * 3].parse().unwrap_or(0.0);
        }

        let delta_cc = ((pf.longit - longit).powi(2) + (pf.latid - latid).powi(2)).sqrt();

        // In basso a sinistra
        if pf.longit <= longit && pf.latid <= latid && delta_cc < pbs.delta_cc {
            pbs = pf.clone();
            pbs.delta_cc = delta_cc;
        }
        // In alto a sinistra
        if pf.longit <= longit && pf.latid > latid && delta_cc < pas.delta_cc {
            pas = pf.clone();
            pas.delta_cc = delta_cc;
        }
        // In basso a destra
        if pf.longit > longit && pf.latid <= latid && delta_cc < pbd.delta_cc {
            pbd = pf.clone();
            pbd.delta_cc = delta_cc;
        }
        // In alto a destra
        if pf.longit > longit && pf.latid > latid && delta_cc < pad.delta_cc {
            pad = pf;
            pad.delta_cc = delta_cc;
        }
    }

    let tr_steps: [(f32, f32); 8] = [
        (30.0, 50.0),
        (50.0, 72.0),
        (72.0, 101.0),
        (101.0, 140.0),
        (140.0, 201.0),
        (201.0, 475.0),
        (475.0, 975.0),
        (975.0, 2475.0),
    ];

    let interp_pt = |pt: &mut SismaDM2008, k: usize, ti: f32, tf: f32| {
        let r = (vn / ti).log10() / (tf / ti).log10();
        pt.agv = 10.0_f32.powf(pt.ag[k].log10() + (pt.ag[k + 1] / pt.ag[k]).log10() * r);
        pt.f0v = 10.0_f32.powf(pt.f0[k].log10() + (pt.f0[k + 1] / pt.f0[k]).log10() * r);
        pt.Tcv = 10.0_f32.powf(pt.Tc[k].log10() + (pt.Tc[k + 1] / pt.Tc[k]).log10() * r);
    };

    for (k, &(ti, tf)) in tr_steps.iter().enumerate() {
        if vn >= ti && vn <= tf {
            interp_pt(&mut pbs, k, ti, tf);
            interp_pt(&mut pas, k, ti, tf);
            interp_pt(&mut pbd, k, ti, tf);
            interp_pt(&mut pad, k, ti, tf);
        }
    }

    if pbs.ID == 0 || pas.ID == 0 || pbd.ID == 0 || pad.ID == 0 {
        aft.ag = 0.499;
        aft.f0 = 2.464;
        aft.Tc = 0.320;
        aft.fuori_reticolo = true;
        return (aft, pbs, pas, pbd, pad);
    }

    let w_bs = 1.0 / pbs.delta_cc.max(1e-6);
    let w_as = 1.0 / pas.delta_cc.max(1e-6);
    let w_bd = 1.0 / pbd.delta_cc.max(1e-6);
    let w_ad = 1.0 / pad.delta_cc.max(1e-6);
    let w_tot = w_bs + w_as + w_bd + w_ad;

    aft.ag = (pbs.agv * w_bs + pas.agv * w_as + pbd.agv * w_bd + pad.agv * w_ad) / w_tot;
    aft.f0 = (pbs.f0v * w_bs + pas.f0v * w_as + pbd.f0v * w_bd + pad.f0v * w_ad) / w_tot;
    aft.Tc = (pbs.Tcv * w_bs + pas.Tcv * w_as + pbd.Tcv * w_bd + pad.Tcv * w_ad) / w_tot;

    (aft, pbs, pas, pbd, pad)
}
impl Default for SismaDM2008Dialog {
    fn default() -> Self {
        let mut dlg = Self {
            imponi_ag_rsl: false,
            kh_manuale: false,
            latid: 38.0,
            longit: 12.5,
            cat_terre_idx: 0,
            stato_lim_idx: 2,
            vita_nom_idx: 1,
            classe_idx: 1,
            topogr_idx: 0,
            st_edit: 1.0,
            no_beta: false,
            azz_kv: false,
            cu: 1.0,
            vr: 50.0,
            vn_ritorno: 475.0,
            pbs: SismaDM2008::default(),
            pas: SismaDM2008::default(),
            pbd: SismaDM2008::default(),
            pad: SismaDM2008::default(),
            aft: ParamAg2008::default(),
            ss: 1.0,
            st: 1.0,
            beta: 0.24,
            khi: 0.050,
            khk: 0.010,
            kv: 0.005,
            teta: 0.0,
        };
        dlg.latid_exit();
        dlg
    }
}

impl SismaDM2008Dialog {
    pub fn from_sis(sis: &DatiSismici) -> Self {
        let vita_nom_idx = if (sis.vn - 10.0).abs() < 1.0 {
            0
        } else if (sis.vn - 100.0).abs() < 1.0 {
            2
        } else {
            1
        };
        let mut dlg = Self {
            latid: sis.latid,
            longit: sis.longit,
            cat_terre_idx: (sis.cat_terre.max(0) as usize).min(4),
            stato_lim_idx: (sis.slu.max(0) as usize).min(3),
            vita_nom_idx,
            classe_idx: (sis.classe.max(0) as usize).min(3),
            topogr_idx: (sis.topog.max(0) as usize).min(3),
            st_edit: if sis.st > 0.0 { sis.st } else { 1.0 },
            no_beta: sis.nobeta,
            azz_kv: sis.azzkv,
            imponi_ag_rsl: sis.imponi_ag_rsl,
            kh_manuale: sis.kh_manuale,
            ..Default::default()
        };
        if sis.imponi_ag_rsl {
            dlg.aft.ag = sis.ag_rsl * 10.0;
            dlg.aft.f0 = if sis.f0_rsl > 0.0 { sis.f0_rsl } else { 2.4 };
            dlg.aft.Tc = if sis.tc_rsl > 0.0 { sis.tc_rsl } else { 0.30 };
        }
        dlg.latid_exit();
        // Conserva i coefficienti khi, khk, kv salvati dall'utente (senza sovrascriverli)
        if sis.khi > 0.0 || sis.kh_manuale { dlg.khi = sis.khi; }
        if sis.khk > 0.0 || sis.kh_manuale { dlg.khk = sis.khk; }
        dlg.kv = sis.kv;
        dlg.teta = 180.0 * (dlg.khk / (1.0 - dlg.kv).max(1e-6)).atan() / std::f32::consts::PI;
        dlg
    }

    pub fn apply_to_sis(&self, sis: &mut DatiSismici) {
        sis.latid = self.latid;
        sis.longit = self.longit;
        sis.cat_terre = self.cat_terre_idx as i32;
        sis.slu = self.stato_lim_idx as i32;
        sis.vn = VITA_NOM_VALS[self.vita_nom_idx.min(2)];
        sis.classe = self.classe_idx as i32;
        sis.topog = self.topogr_idx as i32;
        sis.st = self.st_edit;
        sis.khi = self.khi;
        sis.khk = self.khk;
        sis.kv = self.kv;
        sis.nobeta = self.no_beta;
        sis.azzkv = self.azz_kv;
        sis.imponi_ag_rsl = self.imponi_ag_rsl;
        sis.ag_rsl = self.aft.ag / 10.0;
        sis.f0_rsl = self.aft.f0;
        sis.tc_rsl = self.aft.Tc;
        sis.kh_manuale = self.kh_manuale;
    }

    pub fn topogr_e_st(&mut self) {
        self.st_edit = match self.topogr_idx {
            0 => 1.0,
            1 | 2 => 1.2,
            3 => 1.4,
            _ => 1.0,
        };
    }

    pub fn st_max_label(&self) -> &'static str {
        match self.topogr_idx {
            0 => "St-max: 1.00",
            1 | 2 => "St-max: 1.20",
            3 => "St-max: 1.40",
            _ => "St-max: 1.00",
        }
    }

    pub fn latid_exit(&mut self) {
        let vitanom = VITA_NOM_VALS[self.vita_nom_idx.min(2)];
        let cu = CU_VALS[self.classe_idx.min(3)];
        self.cu = cu;
        self.vr = cu * vitanom;

        let p_vr = match self.stato_lim_idx {
            0 => 0.19_f32, // SLO: 81% -> 1 - 0.81 = 0.19
            1 => 0.37_f32, // SLD: 63% -> 1 - 0.63 = 0.37
            2 => 0.90_f32, // SLV: 10% -> 1 - 0.10 = 0.90
            _ => 0.95_f32, // SLC: 5%  -> 1 - 0.05 = 0.95
        };
        let mut vn = -cu * vitanom / p_vr.ln();
        if vn < 30.0 { vn = 30.0; }
        if vn > 2475.0 { vn = 2475.0; }
        self.vn_ritorno = vn;

        // calcola parametri sismici di base dal reticolo INGV (oppure conserva ag, F0, Tc* imposti da RSL)
        let (aft, pbs, pas, pbd, pad) = parametri_punti_dm2008(self.latid, self.longit, vn);
        if !self.imponi_ag_rsl {
            self.aft = aft;
        }
        self.pbs = pbs;
        self.pas = pas;
        self.pbd = pbd;
        self.pad = pad;

        // Determina Ss
        let ag_g = self.aft.ag / 10.0;
        let f0 = self.aft.f0;
        let ss = match self.cat_terre_idx {
            0 => 1.00,
            1 => (1.4 - 0.4 * f0 * ag_g).clamp(1.0, 1.2),
            2 => (1.7 - 0.6 * f0 * ag_g).clamp(1.0, 1.5),
            3 => (2.4 - 1.5 * f0 * ag_g).clamp(0.9, 1.8),
            4 => (2.0 - 1.1 * f0 * ag_g).clamp(1.0, 1.6),
            _ => 1.0,
        };
        self.ss = ss;

        let st = self.st_edit;
        self.st = st;

        // Determina Beta
        let mut beta = if self.cat_terre_idx == 0 {
            if ag_g > 0.2 && ag_g <= 0.4 {
                0.30
            } else if ag_g > 0.1 && ag_g <= 0.2 {
                0.27
            } else if ag_g <= 0.1 {
                0.20
            } else {
                0.30
            }
        } else if ag_g > 0.2 && ag_g <= 0.4 {
            0.28
        } else if ag_g > 0.1 && ag_g <= 0.2 {
            0.24
        } else if ag_g <= 0.1 {
            0.20
        } else {
            0.28
        };
        self.beta = beta;

        if self.no_beta {
            beta = 1.0;
        }
        // Ricalcola khi, khk, kv solo se non bloccati manualmente dall'utente
        if !self.kh_manuale {
            self.khi = ss * st * ag_g;
            self.khk = ss * st * beta * ag_g;
            self.kv = if self.azz_kv { 0.0 } else { 0.5 * ss * st * ag_g };
        } else if self.azz_kv {
            self.kv = 0.0;
        }
        self.teta = 180.0 * (self.khk / (1.0 - self.kv).max(1e-6)).atan() / std::f32::consts::PI;
    }
}
pub fn show_sisma_dm2008_dialog(
    ctx: &egui::Context,
    open: &mut bool,
    state: &mut SismaDM2008Dialog,
) -> SismaDM2008Result {
    let mut result = SismaDM2008Result::None;
    let border = Stroke::new(1.0_f32, Color32::from_rgb(128, 128, 128));
    let maroon = Color32::from_rgb(128, 0, 0);
    let box_green = Color32::from_rgb(192, 220, 192);
    let box_pink = Color32::from_rgb(254, 211, 226);
    let cornsilk = Color32::from_rgb(255, 248, 220);
    let sky_blue = Color32::from_rgb(135, 206, 250);
    let font_sm = FontId::proportional(11.5);

    let ro_center = |ui: &mut egui::Ui, w: f32, bg: Color32, txt: String| {
        let (r, p) = ui.allocate_painter(Vec2::new(w, 20.0), Sense::hover());
        p.rect_filled(r.rect, 0.0, bg);
        p.rect_stroke(r.rect, 0.0, border);
        p.text(r.rect.center(), Align2::CENTER_CENTER, txt, FontId::proportional(11.5), Color32::BLACK);
    };

    egui::Window::new("Dati sismici sito struttura")
        .open(open)
        .resizable(false)
        .collapsible(false)
        .fixed_size([420.0, 568.0])
        .show(ctx, |ui| {
            // Bordo nitido su ComboBox e CheckBox in stile Windows Forms
            let vis = ui.visuals_mut();
            vis.widgets.inactive.weak_bg_fill = Color32::WHITE;
            vis.widgets.inactive.bg_stroke = border;
            vis.widgets.hovered.weak_bg_fill = Color32::from_rgb(245, 248, 255);
            vis.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(60, 110, 180));

            // Latitudine / Longitudine ED50 (deg)
            ui.horizontal(|ui| {
                ui.add_sized([118.0, 18.0], egui::Label::new("Latitudine ED50 (deg):"));
                let mut t_lat = format!("{:.3}", state.latid);
                if ui.add_sized([66.0, 18.0], egui::TextEdit::singleline(&mut t_lat).horizontal_align(egui::Align::RIGHT).font(font_sm.clone())).changed() {
                    if let Ok(v) = t_lat.replace(',', ".").parse::<f32>() {
                        state.latid = v;
                        state.latid_exit();
                    }
                }
                ui.add_space(12.0);
                ui.add_sized([124.0, 18.0], egui::Label::new("Longitudine ED50 (deg):"));
                let mut t_lon = format!("{:.3}", state.longit);
                if ui.add_sized([54.0, 18.0], egui::TextEdit::singleline(&mut t_lon).horizontal_align(egui::Align::RIGHT).font(font_sm.clone())).changed() {
                    if let Ok(v) = t_lon.replace(',', ".").parse::<f32>() {
                        state.longit = v;
                        state.latid_exit();
                    }
                }
                if ui.small_button("🗺 Maps").on_hover_text("Apri posizione su Google Maps").clicked() {
                    let url = format!("https://google.com{:.6},{:.6}", state.latid, state.longit);
                    ui.ctx().open_url(egui::OpenUrl::new_tab(url));
                }
                if ui.small_button("🌍 Earth").on_hover_text("Apri posizione su Google Earth").clicked() {
                    let url = format!("https://google.com{:.6},{:.6}", state.latid, state.longit);
                    ui.ctx().open_url(egui::OpenUrl::new_tab(url));
                }
            });

            ui.add_space(4.0);

            // groupBox1: Stralcio punti reticolo nazionale
            let w_box = ui.available_width() - 14.0;
            egui::Frame::none().stroke(border).inner_margin(6.0).show(ui, |ui| {
                ui.vertical(|ui| {
                    ui.set_min_width(w_box);
                    ui.set_max_width(w_box);
                    ui.label(egui::RichText::new("Stralcio punti reticolo nazionale").strong());

                    let (resp, p) = ui.allocate_painter(Vec2::new(w_box, 86.0), Sense::hover());
                    let ox = resp.rect.left();
                    let oy = resp.rect.top();
                    let line_pen = Stroke::new(1.5_f32, Color32::from_rgb(100, 100, 100));
                    let x_left = ox + 58.0;
                    let x_right = ox + w_box - 58.0;

                    p.line_segment([Pos2::new(ox + 4.0, oy + 20.0), Pos2::new(ox + w_box - 4.0, oy + 20.0)], line_pen);
                    p.line_segment([Pos2::new(ox + 4.0, oy + 68.0), Pos2::new(ox + w_box - 4.0, oy + 68.0)], line_pen);
                    p.line_segment([Pos2::new(x_left, oy + 2.0), Pos2::new(x_left, oy + 84.0)], line_pen);
                    p.line_segment([Pos2::new(x_right, oy + 2.0), Pos2::new(x_right, oy + 84.0)], line_pen);

                    let draw_id_box = |cx: f32, cy: f32, id: i32| {
                        let r = Rect::from_center_size(Pos2::new(cx, cy), Vec2::new(60.0, 20.0));
                        p.rect_filled(r, 0.0, cornsilk);
                        p.rect_stroke(r, 0.0, border);
                        // Infine scrive il valore di teta
                        p.text(r.center(), Align2::CENTER_CENTER, format!("{}", id), FontId::proportional(11.5), Color32::BLACK);
                    };
                    draw_id_box(x_left, oy + 20.0, state.pas.ID);
                    draw_id_box(x_right, oy + 20.0, state.pad.ID);
                    draw_id_box(x_left, oy + 68.0, state.pbs.ID);
                    draw_id_box(x_right, oy + 68.0, state.pbd.ID);

                    let r_str = Rect::from_min_size(Pos2::new(ox + 108.0, oy + 34.0), Vec2::new(64.0, 20.0));
                    p.rect_filled(r_str, 0.0, sky_blue);
                    p.rect_stroke(r_str, 0.0, border);
                    p.text(r_str.center(), Align2::CENTER_CENTER, "Struttura", FontId::proportional(11.5), Color32::BLACK);

                    if state.aft.fuori_reticolo {
                        p.text(Pos2::new(ox + w_box * 0.62, oy + 44.0), Align2::CENTER_CENTER, "Fuori reticolo INGV!", FontId::proportional(10.5), Color32::RED);
                    }
                });
            });

            ui.add_space(4.0);

            // Categoria suolo di fondazione (allineata a sinistra e a destra come C#)
            let categ_items = [
                "A: Rocce con Vs>800 m/s",
                "B: Terreni a grana grossa con 360<Vs<800 m/s",
                "C: Terreni a grana fine con 180<Vs<360 m/s",
                "D: Terreni a grana fine non addensati con Vs<180 m/s",
                "E: Terreni tipo C o D su substrato con Vs>800 m/s",
            ];
            ui.horizontal(|ui| {
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    ui.set_min_width(178.0);
                    ui.set_max_width(178.0);
                    ui.label("Categoria suolo di fondazione:");
                });
                let mut chg = false;
                egui::ComboBox::from_id_salt("Sisma_CategTerreno")
                    .width(242.0)
                    .selected_text(categ_items[state.cat_terre_idx.min(4)])
                    .show_ui(ui, |ui| {
                        for (i, &it) in categ_items.iter().enumerate() {
                            if ui.selectable_value(&mut state.cat_terre_idx, i, it).changed() { chg = true; }
                        }
                    });
                if chg { state.latid_exit(); }
            });

            // Stato limite con azioni sismiche
            let sl_items = [
                // Stabilisce periodo di ritorno dell'azione sismica
                "SLO: Stato Limite di Operatività",
                "SLD: Stato Limite di Danno",
                "SLV: Stato Limite di salvaguardia Vita",
                "SLC: Stato Limite di Collasso",
            ];
            ui.horizontal(|ui| {
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    ui.set_min_width(178.0);
                    ui.set_max_width(178.0);
                    ui.label("Stato limite con azioni sismiche:");
                });
                let mut chg = false;
                egui::ComboBox::from_id_salt("Sisma_StatoLim")
                    .width(242.0)
                    .selected_text(sl_items[state.stato_lim_idx.min(3)])
                    .show_ui(ui, |ui| {
                        for (i, &it) in sl_items.iter().enumerate() {
                            if ui.selectable_value(&mut state.stato_lim_idx, i, it).changed() { chg = true; }
                        }
                    });
                if chg { state.latid_exit(); }
            });

            // Vita Nominale + Classe costruzione (allineate a sinistra e a destra)
            let vn_items = ["10", "50", "100"];
            let cl_items = ["I", "II", "III", "IV"];
            ui.horizontal(|ui| {
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    ui.set_min_width(178.0);
                    ui.set_max_width(178.0);
                    ui.label("Vita Nominale costruzione:");
                });
                let mut chg = false;
                egui::ComboBox::from_id_salt("Sisma_VitaNom")
                    .width(50.0)
                    .selected_text(vn_items[state.vita_nom_idx.min(2)])
                    .show_ui(ui, |ui| {
                        for (i, &it) in vn_items.iter().enumerate() {
                            if ui.selectable_value(&mut state.vita_nom_idx, i, it).changed() { chg = true; }
                        }
                    });
                ui.add_space(18.0);
                ui.add_sized([96.0, 18.0], egui::Label::new("Classe costruzione:"));
                egui::ComboBox::from_id_salt("Sisma_ClasseStru")
                    .width(52.0)
                    .selected_text(cl_items[state.classe_idx.min(3)])
                    .show_ui(ui, |ui| {
                        for (i, &it) in cl_items.iter().enumerate() {
                            if ui.selectable_value(&mut state.classe_idx, i, it).changed() { chg = true; }
                        }
                    });
                if chg { state.latid_exit(); }
            });

            // Topografia + St-max + StEdit (StEdit allineato a destra)
            let top_items = [
                "T1: Pianura o pendii con i<=15°",
                "T2: Pendii con i>15°",
                "T3: Rilievi con cresta 15°<i<=30°",
                "T4: Rilievi con cresta i>30°",
            ];
            ui.horizontal(|ui| {
                ui.label("Topografia:");
                let mut chg_top = false;
                egui::ComboBox::from_id_salt("Sisma_Topogr")
                    .width(184.0)
                    .selected_text(top_items[state.topogr_idx.min(3)])
                    .show_ui(ui, |ui| {
                        for (i, &it) in top_items.iter().enumerate() {
                            if ui.selectable_value(&mut state.topogr_idx, i, it).changed() { chg_top = true; }
                        }
                    });
                if chg_top {
                    state.topogr_e_st();
                    state.latid_exit();
                }
                ui.label(state.st_max_label());
                ui.label("St:");
                let mut t_st = format!("{:.2}", state.st_edit);
                if ui.add_sized([50.0, 18.0], egui::TextEdit::singleline(&mut t_st).horizontal_align(egui::Align::RIGHT).font(font_sm.clone())).changed() {
                    if let Ok(v) = t_st.replace(',', ".").parse::<f32>() {
                        state.st_edit = v;
                        state.latid_exit();
                    }
                }
            });

            ui.add_space(4.0);

            // groupBox2: Parametri spettro funzione del punto struttura
            egui::Frame::none().stroke(border).inner_margin(6.0).show(ui, |ui| {
                ui.vertical(|ui| {
                    ui.set_min_width(390.0);
                    ui.set_max_width(390.0);
                    ui.label(egui::RichText::new("Parametri spettro funzione del punto struttura").strong());

                    ui.horizontal(|ui| {
                        ui.add_sized([62.0, 18.0], egui::Label::new("Fattore Cu:"));
                        ro_center(ui, 58.0, box_green, format!("{:.2}", state.cu));
                        ui.add_space(48.0);
                        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                            ui.set_min_width(160.0);
                            ui.set_max_width(160.0);
                            ui.label("Periodo riferimento Vr (anni):");
                        });
                        ro_center(ui, 58.0, box_green, format!("{:.0}", state.vr));
                    });

                    ui.horizontal(|ui| {
                        ui.add_space(178.0);
                        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                            ui.set_min_width(160.0);
                            ui.set_max_width(160.0);
                            ui.label("Periodo di ritorno sisma (anni):");
                        });
                        ro_center(ui, 58.0, box_green, format!("{:.0}", state.vn_ritorno));
                    });

                    ui.horizontal(|ui| {
                        if ui.checkbox(&mut state.imponi_ag_rsl, "Imponi ag, F0, T*c manualmente (es. da RSL)")
                            .on_hover_text("Permette di inserire ag, F0 e Tc* da Risposta Sismica Locale e calcolare automaticamente khi, khk e kv")
                            .changed()
                        {
                            state.kh_manuale = false;
                            state.latid_exit();
                        }
                    });
                    ui.horizontal(|ui| {
                        ui.add_sized([54.0, 18.0], egui::Label::new("ag (g):"));
                        if state.imponi_ag_rsl {
                            let mut t_ag = format!("{:.3}", state.aft.ag / 10.0);
                            if ui.add_sized([56.0, 18.0], egui::TextEdit::singleline(&mut t_ag).horizontal_align(egui::Align::RIGHT).font(font_sm.clone())).changed() {
                                if let Ok(v) = t_ag.replace(',', ".").parse::<f32>() { state.aft.ag = v.max(0.0) * 10.0; state.latid_exit(); }
                            }
                        } else { ro_center(ui, 56.0, box_green, format!("{:.3}", state.aft.ag / 10.0)); }
                        ui.add_space(16.0);
                        ui.label("F0:");
                        if state.imponi_ag_rsl {
                            let mut t_f0 = format!("{:.3}", state.aft.f0);
                            if ui.add_sized([54.0, 18.0], egui::TextEdit::singleline(&mut t_f0).horizontal_align(egui::Align::RIGHT).font(font_sm.clone())).changed() {
                                if let Ok(v) = t_f0.replace(',', ".").parse::<f32>() { state.aft.f0 = v.max(0.1); state.latid_exit(); }
                            }
                        } else { ro_center(ui, 54.0, box_green, format!("{:.3}", state.aft.f0)); }
                        ui.add_space(16.0);
                        ui.label("T*c (s):");
                        if state.imponi_ag_rsl {
                            let mut t_tc = format!("{:.3}", state.aft.Tc);
                            if ui.add_sized([54.0, 18.0], egui::TextEdit::singleline(&mut t_tc).horizontal_align(egui::Align::RIGHT).font(font_sm.clone())).changed() {
                                if let Ok(v) = t_tc.replace(',', ".").parse::<f32>() { state.aft.Tc = v.max(0.01); state.latid_exit(); }
                            }
                        } else { ro_center(ui, 54.0, box_green, format!("{:.3}", state.aft.Tc)); }
                    });
                });
            });
            ui.add_space(4.0);

            // Spettro: Determinazione khi, khk e kv
            egui::Frame::none().stroke(border).inner_margin(6.0).show(ui, |ui| {
                ui.vertical(|ui| {
                    ui.set_min_width(400.0);
                    ui.set_max_width(400.0);
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new("Determinazione khi, khk e kv").strong());
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.checkbox(&mut state.kh_manuale, "Blocca manuali").on_hover_text("Conserva i valori khi, khk e kv imposti manualmente senza ricalcolarli dal sito").changed() && !state.kh_manuale {
                                state.latid_exit();
                            }
                        });
                    });
                    let font_pink = FontId::new(12.3, egui::FontFamily::Proportional);
                    let tc_pink = Color32::from_rgb(0, 0, 80);

                    // Riga 1: Ss + khi
                    ui.horizontal(|ui| {
                        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                            ui.set_min_width(62.0);
                            ui.set_max_width(62.0);
                            ui.label("Ss:");
                        });
                        ro_center(ui, 52.0, box_green, format!("{:.2}", state.ss));
                        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                            ui.set_min_width(218.0);
                            ui.set_max_width(218.0);
                            ui.label("khi=Ss·St·ag (sisma orizzontale):");
                        });
                        let mut t_khi = format!("{:.3}", state.khi);
                        if ui.add_sized([60.0, 18.0], egui::TextEdit::singleline(&mut t_khi).horizontal_align(egui::Align::RIGHT).background_color(box_pink).text_color(tc_pink).font(font_pink.clone())).changed() {
                            if let Ok(v) = t_khi.replace(',', ".").parse::<f32>() {
                                state.khi = v;
                                state.kh_manuale = true;
                                if !state.azz_kv { state.kv = 0.5 * v; }
                            }
                        }
                    });

                    // Riga 2: St + NoBeta (checkbox allineato a destra con 0.050 / 0.010)
                    ui.horizontal(|ui| {
                        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                            ui.set_min_width(62.0);
                            ui.set_max_width(62.0);
                            ui.label("St:");
                        });
                        ro_center(ui, 52.0, box_green, format!("{:.2}", state.st));
                        ui.add_space(86.0);
                        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                            ui.set_min_width(178.0);
                            ui.set_max_width(178.0);
                            ui.label("Non considerare Beta per khk");
                        });
                        if ui.add_sized([14.0, 14.0], egui::Checkbox::without_text(&mut state.no_beta)).changed() {
                            state.latid_exit();
                        }
                    });

                    // Riga 3: Beta + khk
                    ui.horizontal(|ui| {
                        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                            ui.set_min_width(62.0);
                            ui.set_max_width(62.0);
                            ui.label("Beta:");
                        });
                        ro_center(ui, 52.0, box_green, format!("{:.2}", state.beta));
                        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                            ui.set_min_width(218.0);
                            ui.set_max_width(218.0);
                            ui.label("khk=Ss·St·Beta·ag (sisma orizzontale):");
                        });
                        let mut t_khk = format!("{:.3}", state.khk);
                        if ui.add_sized([60.0, 18.0], egui::TextEdit::singleline(&mut t_khk).horizontal_align(egui::Align::RIGHT).background_color(box_pink).text_color(tc_pink).font(font_pink.clone())).changed() {
                            if let Ok(v) = t_khk.replace(',', ".").parse::<f32>() {
                                state.khk = v;
                                state.kh_manuale = true;
                            }
                        }
                    });

                    // Riga 4: teta + Azzkv (checkbox allineato a destra con 0.050 / 0.010)
                    ui.horizontal(|ui| {
                        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                            ui.set_min_width(62.0);
                            ui.set_max_width(62.0);
                            ui.label("teta (deg):");
                        });
                        ro_center(ui, 52.0, box_green, format!("{:.1}", state.teta));
                        ui.add_space(86.0);
                        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                            ui.set_min_width(178.0);
                            ui.set_max_width(178.0);
                            ui.label("Azzera kv (no sisma verticale)");
                        });
                        if ui.add_sized([14.0, 14.0], egui::Checkbox::without_text(&mut state.azz_kv)).changed() {
                            state.latid_exit();
                        }
                    });

                    // Riga 5: kv (0.005 allineato a destra con 0.050 e 0.010)
                    ui.horizontal(|ui| {
                        ui.add_space(130.0);
                        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                            ui.set_min_width(218.0);
                            ui.set_max_width(218.0);
                            ui.label("kv=±0.5·khi (sisma verticale):");
                        });
                        let mut t_kv = format!("{:.3}", state.kv);
                        if ui.add_sized([60.0, 18.0], egui::TextEdit::singleline(&mut t_kv).horizontal_align(egui::Align::RIGHT).background_color(box_pink).text_color(tc_pink).font(font_pink)).changed() {
                            if let Ok(v) = t_kv.replace(',', ".").parse::<f32>() {
                                state.kv = v;
                                state.kh_manuale = true;
                            }
                        }
                    });
                });
            });

            ui.add_space(3.0);

            // Nota Maroon (label18)
            ui.add(
                egui::Label::new(
                    egui::RichText::new("N.B.: I valori di khi, khk e kv sono editabili dall'utente. Però ogni variazione dell'input di altri dati fa ripristinare il loro valore a quello calcolato.")
                        .color(maroon)
                        .small(),
                )
                .wrap(),
            );

            ui.add_space(4.0);

            // OK / Annulla
            ui.horizontal(|ui| {
                ui.add_space(125.0);
                if ui.add_sized([75.0, 24.0], egui::Button::new("OK")).clicked() {
                    result = SismaDM2008Result::Ok;
                }
                ui.add_space(6.0);
                if ui.add_sized([75.0, 24.0], egui::Button::new(&crate::ui::language::tr("Annulla"))).clicked() {
                    result = SismaDM2008Result::Cancel;
                }
            });
        });

    result
}
