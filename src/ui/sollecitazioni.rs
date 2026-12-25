use eframe::egui;
use crate::constants::NMAXCOMB;
use crate::models::{Sollecitazioni, UnitaMisura};

#[derive(Debug, Clone, Default)]
pub struct SollecitazioniDialogState {
    pub mode: usize, // 0=SLU statici, 1=Sismici, 2=Globali (CarSismGlobDialog), 3=SLE
    pub soll: Sollecitazioni,
    pub soll_st_ref: Sollecitazioni, // copia delle statiche per pulsante "Copia sollecitazioni da tabella statica"
    pub alfaprinc: f32,
    pub sis_khi: f32,
    pub selected_row: usize,
    pub confirm_copia_statici: bool,
}

pub enum SollecitazioniDialogResult {
    None,
    Ok,
    Cancel,
}

fn get_unit(unita: &[UnitaMisura; 5], idx: usize) -> (f64, String, usize) {
    let u = &unita[idx];
    let def = match idx {
        1 => (0.01, "kN", 2),
        2 => (0.0001, "kN·m", 2),
        _ => (0.01, "m", 2),
    };
    if u.descr.is_empty() || u.fattU <= 0.0 {
        (def.0, def.1.to_string(), def.2)
    } else {
        (u.fattU as f64, u.descr.clone(), u.digit.max(0) as usize)
    }
}

impl SollecitazioniDialogState {
    pub fn new(mode: usize, soll: &Sollecitazioni, soll_st: &Sollecitazioni, alfaprinc: f32, sis_khi: f32) -> Self {
        Self {
            mode,
            soll: *soll,
            soll_st_ref: *soll_st,
            alfaprinc,
            sis_khi,
            selected_row: 0,
            confirm_copia_statici: false,
        }
    }

    pub fn azzera_tutto(&mut self) {
        let app = self.soll.approccio;
        let vis = self.soll.visXYLB;
        self.soll = Sollecitazioni::default();
        self.soll.approccio = app;
        self.soll.visXYLB = vis;
        self.selected_row = 0;
    }

    pub fn inserisci_riga_prima(&mut self, riga: usize) {
        if riga >= NMAXCOMB { return; }
        for ns in (riga..NMAXCOMB - 1).rev() {
            self.soll.N[ns + 1] = self.soll.N[ns];
            self.soll.Mx[ns + 1] = self.soll.Mx[ns];
            self.soll.My[ns + 1] = self.soll.My[ns];
            self.soll.Vx[ns + 1] = self.soll.Vx[ns];
            self.soll.Vy[ns + 1] = self.soll.Vy[ns];
            self.soll.mb[ns + 1] = self.soll.mb[ns];
            self.soll.ml[ns + 1] = self.soll.ml[ns];
            self.soll.vl[ns + 1] = self.soll.vl[ns];
            self.soll.vb[ns + 1] = self.soll.vb[ns];
        }
        self.soll.N[riga] = 0.0;
        self.soll.Mx[riga] = 0.0;
        self.soll.My[riga] = 0.0;
        self.soll.Vx[riga] = 0.0;
        self.soll.Vy[riga] = 0.0;
        self.soll.mb[riga] = 0.0;
        self.soll.ml[riga] = 0.0;
        self.soll.vl[riga] = 0.0;
        self.soll.vb[riga] = 0.0;
    }

    pub fn copia_riga_sopra(&mut self, riga: usize) {
        if riga >= NMAXCOMB { return; }
        for ns in (riga..NMAXCOMB - 1).rev() {
            self.soll.N[ns + 1] = self.soll.N[ns];
            self.soll.Mx[ns + 1] = self.soll.Mx[ns];
            self.soll.My[ns + 1] = self.soll.My[ns];
            self.soll.Vx[ns + 1] = self.soll.Vx[ns];
            self.soll.Vy[ns + 1] = self.soll.Vy[ns];
            self.soll.mb[ns + 1] = self.soll.mb[ns];
            self.soll.ml[ns + 1] = self.soll.ml[ns];
            self.soll.vl[ns + 1] = self.soll.vl[ns];
            self.soll.vb[ns + 1] = self.soll.vb[ns];
        }
    }

    pub fn cancella_riga(&mut self, riga: usize) {
        if riga >= NMAXCOMB { return; }
        for ns in riga..NMAXCOMB - 1 {
            self.soll.N[ns] = self.soll.N[ns + 1];
            self.soll.Mx[ns] = self.soll.Mx[ns + 1];
            self.soll.My[ns] = self.soll.My[ns + 1];
            self.soll.Vx[ns] = self.soll.Vx[ns + 1];
            self.soll.Vy[ns] = self.soll.Vy[ns + 1];
            self.soll.mb[ns] = self.soll.mb[ns + 1];
            self.soll.ml[ns] = self.soll.ml[ns + 1];
            self.soll.vl[ns] = self.soll.vl[ns + 1];
            self.soll.vb[ns] = self.soll.vb[ns + 1];
        }
        let last = NMAXCOMB - 1;
        self.soll.N[last] = 0.0;
        self.soll.Mx[last] = 0.0;
        self.soll.My[last] = 0.0;
        self.soll.Vx[last] = 0.0;
        self.soll.Vy[last] = 0.0;
        self.soll.mb[last] = 0.0;
        self.soll.ml[last] = 0.0;
        self.soll.vl[last] = 0.0;
        self.soll.vb[last] = 0.0;
    }

    pub fn scambia_mx_my(&mut self) {
        for k in 0..NMAXCOMB {
            if self.soll.visXYLB == 0 {
                self.soll.Mx.swap(k, k);
                std::mem::swap(&mut self.soll.Mx[k], &mut self.soll.My[k]);
            } else {
                std::mem::swap(&mut self.soll.mb[k], &mut self.soll.ml[k]);
            }
        }
    }

    pub fn scambia_vx_vy(&mut self) {
        for k in 0..NMAXCOMB {
            if self.soll.visXYLB == 0 {
                std::mem::swap(&mut self.soll.Vx[k], &mut self.soll.Vy[k]);
            } else {
                std::mem::swap(&mut self.soll.vl[k], &mut self.soll.vb[k]);
            }
        }
    }
    pub fn cambia_assi(&mut self, to_lb: i32) {
        if self.soll.visXYLB == to_lb { return; }
        self.soll.visXYLB = to_lb;
        if to_lb == 0 {
            let ang = -(self.alfaprinc as f64) + std::f64::consts::FRAC_PI_2;
            let (c, s) = (ang.cos() as f32, ang.sin() as f32);
            for k in 0..NMAXCOMB {
                self.soll.Mx[k] = self.soll.mb[k] * c + self.soll.ml[k] * s;
                self.soll.My[k] = -self.soll.mb[k] * s + self.soll.ml[k] * c;
                self.soll.Vx[k] = self.soll.vl[k] * c + self.soll.vb[k] * s;
                self.soll.Vy[k] = -self.soll.vl[k] * s + self.soll.vb[k] * c;
            }
        } else {
            let ang = (self.alfaprinc as f64) - std::f64::consts::FRAC_PI_2;
            let (c, s) = (ang.cos() as f32, ang.sin() as f32);
            for k in 0..NMAXCOMB {
                self.soll.mb[k] = self.soll.Mx[k] * c + self.soll.My[k] * s;
                self.soll.ml[k] = -self.soll.Mx[k] * s + self.soll.My[k] * c;
                self.soll.vl[k] = self.soll.Vx[k] * c + self.soll.Vy[k] * s;
                self.soll.vb[k] = -self.soll.Vx[k] * s + self.soll.Vy[k] * c;
            }
        }
    }

    pub fn esegui_copia_statici(&mut self) {
        self.azzera_tutto();
        let n = (self.soll_st_ref.numsoll as usize).min(NMAXCOMB);
        for ns in 0..n {
            self.soll.N[ns] = self.soll_st_ref.N[ns];
            self.soll.Mx[ns] = self.soll_st_ref.Mx[ns];
            self.soll.My[ns] = self.soll_st_ref.My[ns];
            self.soll.Vx[ns] = self.soll_st_ref.Vx[ns];
            self.soll.Vy[ns] = self.soll_st_ref.Vy[ns];
            self.soll.mb[ns] = self.soll_st_ref.mb[ns];
            self.soll.ml[ns] = self.soll_st_ref.ml[ns];
            self.soll.vl[ns] = self.soll_st_ref.vl[ns];
            self.soll.vb[ns] = self.soll_st_ref.vb[ns];
        }
        self.soll.approccio = self.soll_st_ref.approccio;
    }

    pub fn copia_in_tsv(&self, ff: f64, mf: f64, fdig: usize, mdig: usize) -> String {
        let mut last = 1usize;
        for k in 0..NMAXCOMB {
            let s = self.soll.N[k].abs() + self.soll.Mx[k].abs() + self.soll.My[k].abs()
                + self.soll.Vx[k].abs() + self.soll.Vy[k].abs()
                + self.soll.mb[k].abs() + self.soll.ml[k].abs() + self.soll.vl[k].abs() + self.soll.vb[k].abs();
            if s > 0.0 { last = k + 1; }
        }
        let mut out = String::new();
        for k in 0..last {
            let c = if self.soll.visXYLB == 0 {
                [format!("{:.*}", fdig, self.soll.N[k] as f64 * ff), format!("{:.*}", mdig, self.soll.Mx[k] as f64 * mf),
                 format!("{:.*}", mdig, self.soll.My[k] as f64 * mf), format!("{:.*}", fdig, self.soll.Vx[k] as f64 * ff),
                 format!("{:.*}", fdig, self.soll.Vy[k] as f64 * ff)]
            } else {
                [format!("{:.*}", fdig, self.soll.N[k] as f64 * ff), format!("{:.*}", mdig, self.soll.mb[k] as f64 * mf),
                 format!("{:.*}", mdig, self.soll.ml[k] as f64 * mf), format!("{:.*}", fdig, self.soll.vl[k] as f64 * ff),
                 format!("{:.*}", fdig, self.soll.vb[k] as f64 * ff)]
            };
            out.push_str(&c.join("\t"));
            out.push('\n');
        }
        out
    }

    pub fn incolla_da_cella(&mut self, start_row: usize, start_col: usize, text: &str, ff: f64, mf: f64) {
        let mut row = start_row;
        for line in text.lines() {
            if row >= NMAXCOMB { break; }
            let t = line.trim();
            if t.is_empty() { continue; }
            let parts: Vec<&str> = if t.contains('\t') { t.split('\t').collect() }
                else if t.contains(';') { t.split(';').collect() }
                else { t.split_whitespace().collect() };
            let vals: Vec<f64> = parts.iter().filter_map(|p| p.trim().replace(',', ".").parse::<f64>().ok()).collect();
            if vals.is_empty() { continue; }
            for (dc, &v) in vals.iter().enumerate() {
                let c = start_col + dc;
                if c >= 5 { break; }
                match c {
                    0 => self.soll.N[row] = (v / ff) as f32,
                    1 => if self.soll.visXYLB == 0 { self.soll.Mx[row] = (v / mf) as f32; } else { self.soll.mb[row] = (v / mf) as f32; },
                    2 => if self.soll.visXYLB == 0 { self.soll.My[row] = (v / mf) as f32; } else { self.soll.ml[row] = (v / mf) as f32; },
                    3 => if self.soll.visXYLB == 0 { self.soll.Vx[row] = (v / ff) as f32; } else { self.soll.vl[row] = (v / ff) as f32; },
                    4 => if self.soll.visXYLB == 0 { self.soll.Vy[row] = (v / ff) as f32; } else { self.soll.vb[row] = (v / ff) as f32; },
                    _ => {}
                }
            }
            row += 1;
        }
    }

    pub fn incolla_da_testo(&mut self, text: &str, ff: f64, mf: f64) {
        // Trova la prima riga libera (come nel C# IncollaClipBoard_Click)
        let mut row = 0usize;
        while row < NMAXCOMB {
            let sum = self.soll.N[row].abs() + self.soll.Mx[row].abs() + self.soll.My[row].abs()
                + self.soll.Vx[row].abs() + self.soll.Vy[row].abs();
            if sum == 0.0 { break; }
            row += 1;
        }
        for line in text.lines() {
            if row >= NMAXCOMB { break; }
            let trimmed = line.trim();
            if trimmed.is_empty() { continue; }
            let parts: Vec<&str> = trimmed.split(&['\t', ';', ','][..]).collect();
            let vals: Vec<f64> = if parts.len() > 1 {
                parts.iter().filter_map(|p| p.trim().replace(',', ".").parse::<f64>().ok()).collect()
            } else {
                trimmed.split_whitespace().filter_map(|p| p.replace(',', ".").parse::<f64>().ok()).collect()
            };
            if vals.is_empty() { continue; }
            while row < NMAXCOMB {
                let sum = self.soll.N[row].abs() + self.soll.Mx[row].abs() + self.soll.My[row].abs()
                    + self.soll.Vx[row].abs() + self.soll.Vy[row].abs();
                if sum == 0.0 { break; }
                row += 1;
            }
            if row >= NMAXCOMB { break; }
            if let Some(&v) = vals.first() { self.soll.N[row] = (v / ff) as f32; }
            if let Some(&v) = vals.get(1) {
                if self.soll.visXYLB == 0 { self.soll.Mx[row] = (v / mf) as f32; } else { self.soll.mb[row] = (v / mf) as f32; }
            }
            if let Some(&v) = vals.get(2) {
                if self.soll.visXYLB == 0 { self.soll.My[row] = (v / mf) as f32; } else { self.soll.ml[row] = (v / mf) as f32; }
            }
            if let Some(&v) = vals.get(3) {
                if self.soll.visXYLB == 0 { self.soll.Vx[row] = (v / ff) as f32; } else { self.soll.vl[row] = (v / ff) as f32; }
            }
            if let Some(&v) = vals.get(4) {
                if self.soll.visXYLB == 0 { self.soll.Vy[row] = (v / ff) as f32; } else { self.soll.vb[row] = (v / ff) as f32; }
            }
            row += 1;
        }
    }

    pub fn compatta_e_conta(&mut self) {
        let mut count = 0usize;
        for k in 0..NMAXCOMB {
            let sum = self.soll.N[k].abs() + self.soll.Mx[k].abs() + self.soll.My[k].abs()
                + self.soll.Vx[k].abs() + self.soll.Vy[k].abs()
                + self.soll.mb[k].abs() + self.soll.ml[k].abs() + self.soll.vl[k].abs() + self.soll.vb[k].abs();
            if sum > 0.0 {
                if count != k {
                    self.soll.N[count] = self.soll.N[k];
                    self.soll.Mx[count] = self.soll.Mx[k];
                    self.soll.My[count] = self.soll.My[k];
                    self.soll.Vx[count] = self.soll.Vx[k];
                    self.soll.Vy[count] = self.soll.Vy[k];
                    self.soll.mb[count] = self.soll.mb[k];
                    self.soll.ml[count] = self.soll.ml[k];
                    self.soll.vl[count] = self.soll.vl[k];
                    self.soll.vb[count] = self.soll.vb[k];
                    self.soll.N[k] = 0.0; self.soll.Mx[k] = 0.0; self.soll.My[k] = 0.0;
                    self.soll.Vx[k] = 0.0; self.soll.Vy[k] = 0.0;
                    self.soll.mb[k] = 0.0; self.soll.ml[k] = 0.0; self.soll.vl[k] = 0.0; self.soll.vb[k] = 0.0;
                }
                count += 1;
            }
        }
        self.soll.numsoll = (count.max(1)) as i32;
    }
}
fn draw_schema_sollecitazioni(ui: &mut egui::Ui) {
    let tex = ui.ctx().memory_mut(|mem| {
        mem.data.get_temp::<egui::TextureHandle>(egui::Id::new("schema_soll_tex"))
    });
    // Cache della texture in memoria; se il PNG non è leggibile si salta il disegno (niente panic)
    let texture = match tex {
        Some(t) => Some(t),
        None => {
            let bytes = include_bytes!("../../assets/schema_sollecitazioni.png");
            match image::load_from_memory(bytes) {
                Ok(img) => {
                    let size = [img.width() as usize, img.height() as usize];
                    let color_image = egui::ColorImage::from_rgba_unmultiplied(size, img.to_rgba8().as_raw());
                    let handle = ui.ctx().load_texture("schema_soll_tex", color_image, egui::TextureOptions::LINEAR);
                    ui.ctx().memory_mut(|mem| mem.data.insert_temp(egui::Id::new("schema_soll_tex"), handle.clone()));
                    Some(handle)
                }
                Err(_) => None,
            }
        }
    };
    if let Some(texture) = texture {
        ui.add(egui::Image::new(&texture).fit_to_exact_size(egui::vec2(198.0, 165.0)));
    }
}

fn show_carichi_globali_dialog(
    ctx: &egui::Context,
    open: &mut bool,
    state: &mut SollecitazioniDialogState,
    unita: &[UnitaMisura; 5],
) -> SollecitazioniDialogResult {
    let mut result = SollecitazioniDialogResult::None;
    let border = egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(128, 128, 128));
    let maroon = egui::Color32::from_rgb(128, 0, 0);
    let (ff, fd, fdig) = get_unit(unita, 1);
    let (mf, md, mdig) = get_unit(unita, 2);

    egui::Window::new("Sollecitazioni per teorie sismiche \"globali\"")
        .open(open)
        .resizable(false)
        .collapsible(false)
        .default_width(620.0)
        .show(ctx, |ui| {
            ui.label(egui::RichText::new("Le teorie sismiche \"globali\" prevedono, con opportuni fattori riduttivi, il calcolo del carico limite utilizzando azioni sismiche convenzionali derivanti dalla conoscenza dei fattori kh e kv della zona sismica in cui è ubicata la fondazione.").color(maroon).small());
            ui.add_space(4.0);
            ui.label(egui::RichText::new("A tale scopo la combinazione di carico con cui la fondazione viene verificata dovrà derivare da sole azioni verticali, senza considerare momenti e tagli derivanti da azioni sismiche o da altre azioni che con il sisma non devono sovrapporsi.").color(maroon).small());
            ui.add_space(4.0);
            ui.label(egui::RichText::new("Le sollecitazioni da inserire nei campi di input sottostanti deriveranno quindi da soli carichi verticali come previsto dalle combinazioni previste al paragrafo 2.6.0 dell'«Aggiornamento delle \"Norme tecniche delle costruzioni\"» di cui al D.M. 17/01/2018.").color(maroon).small());
            ui.add_space(6.0);

            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.set_width(395.0);
                    egui::Frame::none().stroke(border).inner_margin(6.0).show(ui, |ui| {
                        ui.set_width(385.0);
                        ui.label(egui::RichText::new("Sollecitazioni per soli carichi verticali").strong().small());
                        let k = 0usize;
                        egui::Grid::new("glob_soll_grid").num_columns(4).spacing([8.0, 4.0]).show(ui, |ui| {
                            ui.label(format!("N ({}):", fd));
                            let mut n = (state.soll.N[k] as f64) * ff;
                            if ui.add_sized([75.0, 18.0], egui::DragValue::new(&mut n).speed(1.0).fixed_decimals(fdig)).changed() {
                                state.soll.N[k] = (n / ff) as f32;
                            }
                            ui.label(""); ui.label("");
                            ui.end_row();

                            ui.label(format!("Mx ({}):", md));
                            let mut mx = (state.soll.Mx[k] as f64) * mf;
                            if ui.add_sized([75.0, 18.0], egui::DragValue::new(&mut mx).speed(0.5).fixed_decimals(mdig)).changed() {
                                state.soll.Mx[k] = (mx / mf) as f32;
                            }
                            ui.label(format!("My ({}):", md));
                            let mut my = (state.soll.My[k] as f64) * mf;
                            if ui.add_sized([75.0, 18.0], egui::DragValue::new(&mut my).speed(0.5).fixed_decimals(mdig)).changed() {
                                state.soll.My[k] = (my / mf) as f32;
                            }
                            ui.end_row();

                            ui.label(format!("Vx ({}):", fd));
                            let mut vx = (state.soll.Vx[k] as f64) * ff;
                            if ui.add_sized([75.0, 18.0], egui::DragValue::new(&mut vx).speed(1.0).fixed_decimals(fdig)).changed() {
                                state.soll.Vx[k] = (vx / ff) as f32;
                            }
                            ui.label(format!("Vy ({}):", fd));
                            let mut vy = (state.soll.Vy[k] as f64) * ff;
                            if ui.add_sized([75.0, 18.0], egui::DragValue::new(&mut vy).speed(1.0).fixed_decimals(fdig)).changed() {
                                state.soll.Vy[k] = (vy / ff) as f32;
                            }
                            ui.end_row();
                        });
                    });

                    ui.add_space(4.0);
                    egui::Frame::none().stroke(border).inner_margin(4.0).show(ui, |ui| {
                        ui.set_width(385.0);
                        ui.label(egui::RichText::new("Tipologia sollecitazioni in tabella").strong().small());
                        ui.horizontal(|ui| {
                            ui.radio_value(&mut state.soll.approccio, 0, "Appr.1-CC1");
                            ui.radio_value(&mut state.soll.approccio, 1, "Appr.1-CC2");
                            ui.radio_value(&mut state.soll.approccio, 2, "Approccio 2");
                        });
                    });

                    ui.add_space(4.0);
                    egui::Frame::none().stroke(border).inner_margin(4.0).show(ui, |ui| {
                        ui.set_width(385.0);
                        ui.label(egui::RichText::new("Convenzioni").strong().small());
                        ui.label(egui::RichText::new("N: Forza diretta lungo la verticale (positiva verso il basso)").small());
                        ui.label(egui::RichText::new("Mx (MB): positivo se comprime +Y | My (ML): positivo se comprime +X").small());
                        ui.label(egui::RichText::new("Vx (HL): positivo in +X | Vy (HB): positivo in +Y").small());
                    });
                });

                ui.vertical(|ui| {
                    egui::Frame::none().stroke(border).inner_margin(4.0).show(ui, |ui| {
                        ui.label(egui::RichText::new("Schema sollecitazioni").strong().small());
                        draw_schema_sollecitazioni(ui);
                    });
                    ui.add_space(12.0);
                    ui.horizontal(|ui| {
                        if ui.add_sized([96.0, 24.0], egui::Button::new("OK")).clicked() {
                            state.soll.numsoll = 1;
                            result = SollecitazioniDialogResult::Ok;
                        }
                        if ui.add_sized([96.0, 24.0], egui::Button::new(&crate::ui::language::tr("Annulla"))).clicked() {
                            result = SollecitazioniDialogResult::Cancel;
                        }
                    });
                });
            });
        });

    result
}
pub fn show_sollecitazioni_dialog(
    ctx: &egui::Context,
    open: &mut bool,
    state: &mut SollecitazioniDialogState,
    unita: &[UnitaMisura; 5],
) -> SollecitazioniDialogResult {
    if state.mode == 2 {
        return show_carichi_globali_dialog(ctx, open, state, unita);
    }

    let mut result = SollecitazioniDialogResult::None;
    let border = egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(128, 128, 128));
    let header_bg = egui::Color32::from_rgb(220, 210, 180);
    let cell_green = egui::Color32::from_rgb(200, 230, 200);
    let box_azzurro = egui::Color32::from_rgb(190, 215, 240);
    let maroon = egui::Color32::from_rgb(128, 0, 0);

    let (ff, fd, fdig) = get_unit(unita, 1);
    let (mf, md, mdig) = get_unit(unita, 2);

    let (title, win_bg) = match state.mode {
        1 => ("Sollecitazioni per combinazioni sismiche (SLV/SLD)", egui::Color32::from_rgb(255, 240, 245)),
        3 => ("Sollecitazioni per combinazioni (SLE per cedimenti)", egui::Color32::from_rgb(255, 248, 220)),
        _ => ("Sollecitazioni per combinazioni statiche (SLU)", egui::Color32::from_rgb(240, 240, 240)),
    };

    egui::Window::new(title)
        .open(open)
        .resizable(false)
        .collapsible(false)
        .frame(egui::Frame::window(&ctx.style()).fill(win_bg))
        .fixed_size([724.0, 565.0])
        .show(ctx, |ui| {
            ui.horizontal_top(|ui| {
                // COLONNA SINISTRA: Tabella + Mx<->My / Vx<->Vy + Approccio + Assi + OK/Annulla (max 505 px)
                ui.vertical(|ui| {
                    ui.set_width(505.0);
                    ui.set_max_width(505.0);
                    ui.label(egui::RichText::new("Tabella delle sollecitazioni (su intradosso fondazione)").small());

                    let (c2, c3, c4, c5) = if state.soll.visXYLB == 0 {
                        (format!("Mx ({})", md), format!("My ({})", md), format!("Vx ({})", fd), format!("Vy ({})", fd))
                    } else {
                        (format!("Mb ({})", md), format!("Ml ({})", md), format!("Vl ({})", fd), format!("Vb ({})", fd))
                    };

                    let font_sm = egui::FontId::proportional(11.0);
                    let w_comb = 36.0_f32;
                    let w_col = 64.0_f32;
                    let w_khi = 44.0_f32;

                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 2.0;
                        let hdr = |ui: &mut egui::Ui, txt: &str, w: f32| {
                            egui::Frame::none().fill(header_bg).inner_margin(2.0).show(ui, |ui| {
                                ui.add_sized([w - 4.0, 16.0], egui::Label::new(egui::RichText::new(txt).font(font_sm.clone()).strong()));
                            });
                        };
                        hdr(ui, "Comb.", w_comb);
                        hdr(ui, &format!("N ({})", fd), w_col);
                        hdr(ui, &c2, w_col);
                        hdr(ui, &c3, w_col);
                        hdr(ui, &c4, w_col);
                        hdr(ui, &c5, w_col);
                        if state.mode == 1 {
                            ui.add_space(4.0);
                            hdr(ui, "Vy/N", w_khi);
                            hdr(ui, "Scarto", w_khi);
                        }
                    });

                    let mut menu_action: Option<(usize, usize)> = None;
                    egui::ScrollArea::vertical()
                        .id_salt("soll_50_scroll")
                        .min_scrolled_height(412.0)
                        .max_height(412.0)
                        .show(ui, |ui| {
                            for i in 0..NMAXCOMB {
                                let is_sel = state.selected_row == i;
                                let row_bg = if is_sel { cell_green } else { egui::Color32::WHITE };
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 2.0;
                                    let r_lbl = egui::Frame::none().fill(header_bg).inner_margin(2.0).show(ui, |ui| {
                                        ui.add_sized([w_comb - 4.0, 16.0], egui::Label::new(egui::RichText::new(format!("{}", i + 1)).font(font_sm.clone()).strong()))
                                    }).inner.on_hover_text("Combinazione di carico\nClick con altro pulsante del mouse per menù contestuale");
                                    if r_lbl.clicked() { state.selected_row = i; }
                                    r_lbl.context_menu(|ui| {
                                        if ui.button(&crate::ui::language::tr("Azzera intera tabella")).clicked() { menu_action = Some((0, i)); ui.close_menu(); }
                                        ui.separator();
                                        if ui.button("Inserisce riga prima del cursore").clicked() { menu_action = Some((1, i)); ui.close_menu(); }
                                        if ui.button("Copia riga sopra il cursore").clicked() { menu_action = Some((2, i)); ui.close_menu(); }
                                        if ui.button("Cancella riga del cursore").clicked() { menu_action = Some((3, i)); ui.close_menu(); }
                                        ui.separator();
                                        if ui.button("Copia tabella negli appunti").clicked() { menu_action = Some((5, i)); ui.close_menu(); }
                                        if ui.button("Incolla da clipboard").clicked() { menu_action = Some((4, i)); ui.close_menu(); }
                                    });

                                    macro_rules! cell_s {
                                        ($arr:expr, $fatt:expr, $dig:expr, $tip:expr, $col_idx:expr) => {{
                                            let cell_id = ui.make_persistent_id(format!("soll_cell_{}_{}_{}", state.mode, i, $col_idx));
                                            let mut txt = format!("{:.*}", $dig, ($arr[i] as f64) * $fatt);
                                            let resp = ui.add_sized(
                                                [w_col, 17.0],
                                                egui::TextEdit::singleline(&mut txt).id(cell_id)
                                                    .horizontal_align(egui::Align::RIGHT)
                                                    .background_color(row_bg)
                                                    .font(font_sm.clone()),
                                            );
                                            if resp.gained_focus() { state.selected_row = i; }
                                            if resp.changed() {
                                                if let Ok(v) = txt.replace(',', ".").parse::<f64>() {
                                                    $arr[i] = (v / $fatt) as f32;
                                                }
                                            }
                                            let resp = resp.on_hover_text(format!("{}\nClick con altro pulsante del mouse per menù contestuale", $tip));
                                            resp.context_menu(|ui| {
                                                if ui.button(&crate::ui::language::tr("Azzera intera tabella")).clicked() { menu_action = Some((0, i)); ui.close_menu(); }
                                                ui.separator();
                                                if ui.button("Inserisce riga prima del cursore").clicked() { menu_action = Some((1, i)); ui.close_menu(); }
                                                if ui.button("Copia riga sopra il cursore").clicked() { menu_action = Some((2, i)); ui.close_menu(); }
                                                if ui.button("Cancella riga del cursore").clicked() { menu_action = Some((3, i)); ui.close_menu(); }
                                                ui.separator();
                                                if ui.button("Copia tabella negli appunti").clicked() { menu_action = Some((5, i)); ui.close_menu(); }
                                        if ui.button("Incolla da clipboard").clicked() { menu_action = Some((4, i)); ui.close_menu(); }
                                            });
                                        }};
                                    }

                                    cell_s!(state.soll.N, ff, fdig, format!("Sforzo normale N ({})", fd), 0);
                                    if state.soll.visXYLB == 0 {
                                        cell_s!(state.soll.Mx, mf, mdig, format!("Momento flettente asse X ({})", md), 1);
                                        cell_s!(state.soll.My, mf, mdig, format!("Momento flettente asse Y ({})", md), 2);
                                        cell_s!(state.soll.Vx, ff, fdig, format!("Sforzo di taglio in direzione X ({})", fd), 3);
                                        cell_s!(state.soll.Vy, ff, fdig, format!("Sforzo di taglio in direzione Y ({})", fd), 4);
                                    } else {
                                        cell_s!(state.soll.mb, mf, mdig, format!("Momento flettente Mb ({})", md), 1);
                                        cell_s!(state.soll.ml, mf, mdig, format!("Momento flettente Ml ({})", md), 2);
                                        cell_s!(state.soll.vl, ff, fdig, format!("Sforzo di taglio Vl ({})", fd), 3);
                                        cell_s!(state.soll.vb, ff, fdig, format!("Sforzo di taglio Vb ({})", fd), 4);
                                    }

                                    if state.mode == 1 {
                                        ui.add_space(4.0);
                                        let vy_v = if state.soll.visXYLB == 0 { state.soll.Vy[i] } else { state.soll.vb[i] };
                                        let vyn = if state.soll.N[i] != 0.0 { vy_v / state.soll.N[i] } else { 0.0 };
                                        let scarto = vyn - state.sis_khi;
                                        for (k_i, val) in [vyn, scarto].into_iter().enumerate() {
                                            let k_tip = if k_i == 0 {
                                                "Rapporto Vy/N che è possibile utilizzare come khi nelle teorie sismiche 'globali'"
                                            } else {
                                                "Scarto del rapporto Vy/N rispetto a khi calcolato nella finestra 'Dati sismici'"
                                            };
                                            egui::Frame::none().fill(egui::Color32::WHITE).stroke(border).inner_margin(1.5).show(ui, |ui| {
                                                ui.add_sized([w_khi - 3.0, 14.0], egui::Label::new(egui::RichText::new(format!("{:.3}", val)).font(font_sm.clone())));
                                            }).response.interact(egui::Sense::hover()).on_hover_text(k_tip);
                                        }
                                    }
                                });
                            }
                        });

                    if let Some((act, r_idx)) = menu_action {
                        match act {
                            0 => state.azzera_tutto(),
                            1 => state.inserisci_riga_prima(r_idx),
                            2 => state.copia_riga_sopra(r_idx),
                            3 => state.cancella_riga(r_idx),
                            4 => {
                                ui.data_mut(|d| d.insert_temp(ui.make_persistent_id("soll_paste_target"), (r_idx, 0usize)));
                                ui.ctx().send_viewport_cmd(egui::ViewportCommand::RequestPaste);
                            }
                            5 => ui.ctx().copy_text(state.copia_in_tsv(ff, mf, fdig, mdig)),
                            _ => {}
                        }
                    }

                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        ui.add_space(130.0);
                        if ui.add_sized([88.0, 21.0], egui::Button::new("Mx <---> My")).on_hover_text("Inverte la colonna Mx con My").clicked() {
                            state.scambia_mx_my();
                        }
                        if ui.add_sized([88.0, 21.0], egui::Button::new("Vx <---> Vy")).on_hover_text("Inverte la colonna Vx con Vy").clicked() {
                            state.scambia_vx_vy();
                        }
                    });

                    ui.add_space(4.0);
                    ui.horizontal_top(|ui| {
                        // Colonna A: Tipologia sollecitazioni + OK/Annulla (245 px)
                        ui.vertical(|ui| {
                            ui.set_width(245.0);
                            if state.mode != 3 {
                                egui::Frame::none().stroke(border).inner_margin(4.0).show(ui, |ui| {
                                    ui.set_width(235.0);
                                    ui.label(egui::RichText::new("Tipologia sollecitazioni in tabella").strong().small());
                                    ui.horizontal(|ui| {
                                        ui.radio_value(&mut state.soll.approccio, 0, "Appr.1-CC1");
                                        ui.radio_value(&mut state.soll.approccio, 1, "Appr.1-CC2");
                                        ui.radio_value(&mut state.soll.approccio, 2, "Approccio 2");
                                    });
                                });
                            }
                            ui.add_space(6.0);
                            ui.horizontal(|ui| {
                                if ui.add_sized([95.0, 24.0], egui::Button::new("OK")).clicked() {
                                    state.compatta_e_conta();
                                    result = SollecitazioniDialogResult::Ok;
                                }
                                if ui.add_sized([95.0, 24.0], egui::Button::new(&crate::ui::language::tr("Annulla"))).clicked() {
                                    result = SollecitazioniDialogResult::Cancel;
                                }
                            });
                        });

                        // Colonna B: Riquadro azzurro Visualizza sollecitazioni secondo
                        egui::Frame::none().fill(box_azzurro).stroke(border).inner_margin(4.0).show(ui, |ui| {
                            ui.vertical(|ui| {
                                ui.set_width(244.0);
                                ui.label(egui::RichText::new("Visualizza sollecitazioni secondo:").strong().small());
                                ui.horizontal(|ui| {
                                    let mut vis = state.soll.visXYLB;
                                    if ui.radio_value(&mut vis, 0, "Assi coordinati X-Y").changed() {
                                        state.cambia_assi(0);
                                    }
                                    if ui.radio_value(&mut vis, 1, "Assi principali L-B").changed() {
                                        state.cambia_assi(1);
                                    }
                                });
                                ui.add(
                                    egui::Label::new(
                                        egui::RichText::new("Le sollecitazioni secondo X-Y o L-B saranno diverse se la fondazione deriva da una geometria generica (Strumenti->Forma generica fondazione), altrimenti saranno identiche.")
                                            .color(maroon)
                                            .small(),
                                    )
                                    .wrap(),
                                );
                            });
                        });
                    });
                });
                // COLONNA DESTRA (205 px: Schema + Copia statici + Incolla + Convenzioni)
                ui.vertical(|ui| {
                    ui.set_width(205.0);
                    ui.set_max_width(205.0);
                    egui::Frame::none().stroke(border).inner_margin(4.0).show(ui, |ui| {
                        ui.label(egui::RichText::new("Schema sollecitazioni").strong().small());
                        draw_schema_sollecitazioni(ui);
                    });

                    ui.add_space(4.0);
                    if state.mode == 1 && ui.add_sized([204.0, 23.0], egui::Button::new("Copia sollecitazioni da tabella statica")).clicked() {
                        state.confirm_copia_statici = true;
                    }
                    if ui.add_sized([204.0, 23.0], egui::Button::new("Incolla da clipboard")).clicked() {
                        ui.ctx().send_viewport_cmd(egui::ViewportCommand::RequestPaste);
                    }
                    if ui.add_sized([204.0, 23.0], egui::Button::new("📂 Importa da file CSV / TXT...")).on_hover_text("Importa fino a 250 combinazioni (N, Mx, My, Vx, Vy) da CSV/TXT").clicked() {
                        if let Some(path) = rfd::FileDialog::new().add_filter("CSV / Testo", &["csv", "txt"]).pick_file() {
                            if let Ok(txt) = std::fs::read_to_string(path) {
                                state.incolla_da_testo(&txt, ff, mf);
                            }
                        }
                    }
                    let pasted = ui.input(|i| {
                        i.events.iter().find_map(|ev| {
                            if let egui::Event::Paste(s) = ev { Some(s.clone()) } else { None }
                        })
                    });
                    if ui.add_sized([204.0, 23.0], egui::Button::new("Copia tabella negli appunti")).clicked() {
                        ui.ctx().copy_text(state.copia_in_tsv(ff, mf, fdig, mdig));
                    }
                    if let Some(txt) = pasted {
                        let tid = ui.make_persistent_id("soll_paste_target");
                        let exp = ui.data_mut(|d| d.get_temp::<(usize, usize)>(tid));
                        if exp.is_some() { ui.data_mut(|d| d.remove::<(usize, usize)>(tid)); }
                        let mut foc = None;
                        for r in 0..NMAXCOMB {
                            for c in 0..5 {
                                if ui.memory(|m| m.has_focus(ui.make_persistent_id(format!("soll_cell_{}_{}_{}", state.mode, r, c)))) {
                                    foc = Some((r, c)); break;
                                }
                            }
                            if foc.is_some() { break; }
                        }
                        if let Some((sr, sc)) = exp { state.incolla_da_cella(sr, sc, &txt, ff, mf); }
                        else if let Some((sr, sc)) = foc {
                            if txt.contains('\t') || txt.contains(';') || txt.contains('\n') || sc == 0 {
                                state.incolla_da_cella(sr, sc, &txt, ff, mf);
                            }
                        } else { state.incolla_da_testo(&txt, ff, mf); }
                    }

                    ui.add_space(4.0);
                    egui::Frame::none().stroke(border).inner_margin(4.0).show(ui, |ui| {
                        ui.set_width(196.0);
                        ui.label(egui::RichText::new("Convenzioni").strong().small());
                        ui.label(egui::RichText::new("N: Forza diretta lungo la verticale").small());
                        ui.label(egui::RichText::new("   positiva se rivolta verso il basso").small());
                        ui.label(egui::RichText::new("Mx: Momento flettente asse X (MB)").small());
                        ui.label(egui::RichText::new("   positivo se comprime +Y").small());
                        ui.label(egui::RichText::new("My: Momento flettente asse Y (ML)").small());
                        ui.label(egui::RichText::new("   positivo se comprime +X").small());
                        ui.label(egui::RichText::new("Vx: Sforzo di taglio in direzione X").small());
                        ui.label(egui::RichText::new("   positivo in direzione +X (HL)").small());
                        ui.label(egui::RichText::new("Vy: Sforzo di taglio in direzione Y").small());
                        ui.label(egui::RichText::new("   positivo in direzione +Y").small());
                        ui.label(egui::RichText::new("   (HB se inclinazione fondazione=0)").small());
                    });
                    ui.label(egui::RichText::new("Click destro del mouse per menù opzioni").small());
                });
            });
        });

    if state.confirm_copia_statici {
        egui::Window::new("Conferma sostituzione")
            .collapsible(false)
            .resizable(false)
            .show(ctx, |ui| {
                ui.label("Tutte le sollecitazioni già introdotte in tabella verranno cancellate e sostituite con le sollecitazioni statiche.\nSi desidera continuare?");
                ui.horizontal(|ui| {
                    if ui.button("Sì").clicked() {
                        state.esegui_copia_statici();
                        state.confirm_copia_statici = false;
                    }
                    if ui.button("No").clicked() {
                        state.confirm_copia_statici = false;
                    }
                });
            });
    }

    result
}
