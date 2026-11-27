// src/ui/preferenze_utente.rs
// Traduzione fedele di UtenteDialog.cs / UtenteDialog.Designer.cs

use eframe::egui::{self, Color32, FontId, Stroke, Vec2};
use crate::math_engine::CalcContext;

#[derive(Debug, Clone)]
pub struct UtenteDialog {
    pub prof: bool,
    pub ffvesic: bool,
    pub mEC7: bool,
    pub profBH: bool,
    pub solltrsisma: bool,
    pub profmultb: bool, // false = ProfMultB, true = ProfCuneoElast
    pub multb: f64,
    pub fattF: f64,
    pub fattGst: f64,
    pub fattCst: f64,
    pub fattGss: f64,
    pub fattCss: f64,
    pub scorrBL: bool,
    pub label1: String,
    pub mostra_info_cuneo: bool,
}

impl Default for UtenteDialog {
    fn default() -> Self {
        Self {
            prof: false,
            ffvesic: false,
            mEC7: false,
            profBH: false,
            solltrsisma: false,
            profmultb: false,
            multb: 2.0,
            fattF: 1.0,
            fattGst: 1.0,
            fattCst: 0.8,
            fattGss: 1.25,
            fattCss: 0.0,
            scorrBL: false,
            label1: String::new(),
            mostra_info_cuneo: false,
        }
    }
}

pub enum UtenteDialogResult {
    None,
    Ok,
    Cancel,
}

impl UtenteDialog {
    pub fn from_ctx(ctx: &CalcContext, profmultb: bool) -> Self {
        Self {
            prof: ctx.prof,
            ffvesic: ctx.ffvesic,
            mEC7: ctx.mEC7,
            profBH: ctx.profBH,
            solltrsisma: ctx.solltrsisma,
            profmultb,
            multb: ctx.multb,
            fattF: ctx.fattF,
            fattGst: ctx.fattGst,
            fattCst: ctx.fattCst,
            fattGss: ctx.fattGss,
            fattCss: ctx.fattCss,
            scorrBL: ctx.scorrBL,
            label1: String::new(),
            mostra_info_cuneo: false,
        }
    }

    pub fn apply_to_ctx(&self, ctx: &mut CalcContext, profmultb: &mut bool) {
        ctx.prof = self.prof;
        ctx.ffvesic = self.ffvesic;
        ctx.mEC7 = self.mEC7;
        ctx.profBH = self.profBH;
        ctx.solltrsisma = self.solltrsisma;
        *profmultb = self.profmultb;
        ctx.multb = self.multb;
        ctx.fattF = self.fattF;
        ctx.fattGst = self.fattGst;
        ctx.fattCst = self.fattCst;
        ctx.fattGss = self.fattGss;
        ctx.fattCss = self.fattCss;
        ctx.scorrBL = self.scorrBL;
    }
}
pub fn show_utente_dialog(
    ctx: &egui::Context,
    open: &mut bool,
    state: &mut UtenteDialog,
) -> UtenteDialogResult {
    let mut result = UtenteDialogResult::None;
    let border = Stroke::new(1.0_f32, Color32::from_rgb(128, 128, 128));
    let maroon = Color32::from_rgb(128, 0, 0);
    let beige = Color32::from_rgb(245, 245, 220);
    let font_sm = FontId::proportional(11.5);

    const DESC_PROF: &str = "Il terreno al di sopra del piano di posa della fondazione può derivare da reinterri o possedere scadenti caratteristiche meccaniche, rendendo non opportuno considerare fattori di profondità maggiori dell'unità. Attivando l'opzione essi saranno sempre pari ad 1.0";
    const DESC_FFVESIC: &str = "I vari testi, ed anche Vesic, lasciano parecchi dubbi sul modo di determinare i fattori di forma, se con le dimensioni reali della fondazione o con le dimensioni ridotte (efficaci) per eccentricità dei carichi. Attivando l'opzione si utilizzano le dimensioni geometriche.";
    const DESC_MEC7: &str = "In EC7 i fattori di inclinazione hanno la stessa formulazione che nella teoria di Vesic. Lo esponente m delle formule è determinato in Vesic con le dimensioni reali della fondazione, ma in EC7 m viene definito con le dimensioni efficaci. Attivando l'opzione si determinerà m come nella teoria di Vesic anche in EC7.";
    const DESC_PROFBH: &str = "Negli scritti di Brinch Hansen i fattori di profondità vengono determinati a partire dai rapporti D/B' o D/L'. Questo provoca un incremento dei coefficienti che non con i rapporti D/B o D/L. Attivando l'opzione si utilizzano questi ultimi per la teoria di Brinch Hansen.";
    const DESC_SOLLTR: &str = "Le teorie sismiche 'globali' gestiscono le sollecitazioni Vy e Mx con appositi coefficienti riduttivi. Le altre sollecitazioni vengono gestite secondo la teoria statica selezionata. Attivando l'opzione le sollecitazioni Vx ed My non vengono considerate.";
    const DESC_PROFMULTB: &str = "Nel caso di terreni stratificati il calcolo dei parametri geotecnici di calcolo viene svolto facendo la media ponderata dei parametri di tutti gli strati di terreno incontrati lungo la verticale al di sotto della imposta fondazione con profondità proporzionale alla larghezza della fondazione stessa.";
    const DESC_CUNEO: &str = "Nel caso di terreni stratificati il calcolo dei parametri geotecnici di calcolo viene svolto facendo la media ponderata dei parametri di tutti gli strati di terreno incontrati lungo la verticale al di sotto dell'imposta di fondazione con profondità pari all'altezza del cuneo elastico posto sotto la fondazione stessa.";
    const DESC_FATTFI: &str = "Lo scorrimento avviene tra la fondazione ed il terreno sottostante. L'angolo d'attrito è inferiore all'angolo d'attrito interno del terreno. Il vero angolo d'attrito viene ricavato dall'angolo di attrito interno del terreno tramite il presente fattore riduttivo.";
    const DESC_FATTADES: &str = "La 'adesione' viene ricavata dalla coesione tramite il presente fattore riduttivo. Nelle verifiche a scorrimento interviene nelle formule la coesione. In realtà si dovrebbe considerare la 'adesione' tra fondazione e terreno sottostante.";
    const DESC_FATTGAMMA: &str = "Il presente fattore, come quelli previsti per i materiali, permette il passaggio dal valore caratteristico al valore di calcolo del termine tan(b·fi). In EC7 vengono suggeriti alcuni valori per i casi statici. In EC8 altri per i casi sismici.";
    const DESC_SCORRBL: &str = "Il secondo termine della resistenza allo scorrimento viene determinata con le dimensioni ridotte della fondazione (effettive). Attivando l'opzione si utilizzano le dimensioni geometriche.";

    let w_box = 540.0_f32;
    let w_sub = 528.0_f32;

    egui::Window::new("Preferenze Utente")
        .open(open)
        .resizable(false)
        .collapsible(false)
        .default_width(545.0)
        .show(ctx, |ui| {
            // groupBox2: Carico Limite
            egui::Frame::none().stroke(border).inner_margin(6.0).show(ui, |ui| {
                ui.set_min_width(w_box);
                ui.set_max_width(w_box);
                ui.label(egui::RichText::new("Carico Limite").strong());

                if ui.checkbox(&mut state.prof, "Non considerare fattori di profondità >1.0 (per le teorie che li considerano)").hovered() {
                    state.label1 = DESC_PROF.to_string();
                }
                if ui.checkbox(&mut state.ffvesic, "Determina fattori di forma con dimensioni reali fondazione (Teoria di Vesic)").hovered() {
                    state.label1 = DESC_FFVESIC.to_string();
                }
                if ui.checkbox(&mut state.mEC7, "Determina esponente m fattori inclinazione con dimensioni reali fondazione (Teoria EC7)").hovered() {
                    state.label1 = DESC_MEC7.to_string();
                }
                if ui.checkbox(&mut state.profBH, "Determina fattori di profondità con dimensioni reali fondazione (Teoria di Brinch Hansen)").hovered() {
                    state.label1 = DESC_PROFBH.to_string();
                }
                if ui.checkbox(&mut state.solltrsisma, "Non considerare le sollecitazioni Vx ed My quando attivi le teorie sismiche \"globali\"").hovered() {
                    state.label1 = DESC_SOLLTR.to_string();
                }
            });

            ui.add_space(4.0);

            // groupBox5: Terreni stratificati
            egui::Frame::none().stroke(border).inner_margin(6.0).show(ui, |ui| {
                ui.set_min_width(w_box);
                ui.set_max_width(w_box);
                ui.label(egui::RichText::new("Terreni stratificati").strong());

                ui.horizontal(|ui| {
                    let mut is_multb = !state.profmultb;
                    let rb1 = ui.radio(is_multb, "Profondità di calcolo multipla della larghezza fondazione");
                    if rb1.clicked() { state.profmultb = false; is_multb = true; }
                    if rb1.hovered() { state.label1 = DESC_PROFMULTB.to_string(); }

                    ui.add_space(40.0);
                    ui.add_enabled_ui(is_multb, |ui| {
                        let mut txt_b = format!("{:.1}", state.multb);
                        let rb = ui.add_sized([34.0, 18.0], egui::TextEdit::singleline(&mut txt_b).horizontal_align(egui::Align::RIGHT).font(font_sm.clone()));
                        if rb.hovered() { state.label1 = DESC_PROFMULTB.to_string(); }
                        if rb.changed() {
                            if let Ok(v) = txt_b.replace(',', ".").parse::<f64>() { state.multb = v.clamp(0.1, 20.0); }
                        }
                        if ui.label("volte B fondazione").hovered() { state.label1 = DESC_PROFMULTB.to_string(); }
                    });
                });

                ui.horizontal(|ui| {
                    let rb2 = ui.radio(state.profmultb, "Profondità di calcolo pari al cuneo elastico al di sotto della fondazione");
                    if rb2.clicked() { state.profmultb = true; }
                    if rb2.hovered() { state.label1 = DESC_CUNEO.to_string(); }

                    ui.add_space(92.0);
                    let btn_q = ui.add_sized([25.0, 21.0], egui::Button::new("?"));
                    if btn_q.hovered() { state.label1 = DESC_CUNEO.to_string(); }
                    if btn_q.clicked() { state.mostra_info_cuneo = !state.mostra_info_cuneo; }
                });
            });

            ui.add_space(4.0);

            // groupBox1: Scorrimento
            egui::Frame::none().stroke(border).inner_margin(6.0).show(ui, |ui| {
                ui.set_min_width(w_box);
                ui.set_max_width(w_box);
                ui.label(egui::RichText::new("Scorrimento").strong());
                ui.label(egui::RichText::new("Rscorr=N·tan(b·fi)/Ym+a·c·B'·L'").color(maroon));

                // Helper compatto per una riga allineata: [etichetta a sinistra | casella f64 | nota]
                let mut riga_fatt = |ui: &mut egui::Ui, w_lbl: f32, lbl: &str, val: &mut f64, nota: &str, desc: &str| {
                    ui.horizontal(|ui| {
                        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                            ui.set_min_width(w_lbl);
                            ui.set_max_width(w_lbl);
                            if ui.label(lbl).hovered() {
                                state.label1 = desc.to_string();
                            }
                        });
                        let mut txt = format!("{:.2}", *val);
                        let resp = ui.add_sized(
                            [50.0, 18.0],
                            egui::TextEdit::singleline(&mut txt)
                                .horizontal_align(egui::Align::RIGHT)
                                .font(font_sm.clone()),
                        );
                        if resp.hovered() { state.label1 = desc.to_string(); }
                        if resp.changed() {
                            if let Ok(v) = txt.replace(',', ".").parse::<f64>() {
                                *val = v;
                            }
                        }
                        if ui.label(nota).hovered() { state.label1 = desc.to_string(); }
                    });
                };

                riga_fatt(ui, 196.0, "Fattore riduttivo angolo d'attrito [b]:", &mut state.fattF, "(generalmente compreso tra 2/3 ed 1.0)", DESC_FATTFI);
                ui.label(egui::RichText::new("In EC7 si suggerisce 1.0 per fondazioni in opera, 2/3 per fondazioni prefabbricate").italics());
                ui.add_space(3.0);

                // groupBox4: Per combinazioni di carico STATICHE
                egui::Frame::none().stroke(border).inner_margin(5.0).show(ui, |ui| {
                    ui.set_min_width(w_sub);
                    ui.set_max_width(w_sub);
                    ui.label(egui::RichText::new("Per combinazioni di carico STATICHE").strong());
                    riga_fatt(ui, 201.0, "Fattore Ym:", &mut state.fattGst, "(in EC7 1.0 o 1.1 in base approccio)", DESC_FATTGAMMA);
                    riga_fatt(ui, 201.0, "Fattore riduttivo coesione [a]:", &mut state.fattCst, "(generalmente compreso tra 0.6 ed 1.0)", DESC_FATTADES);
                });

                ui.add_space(3.0);

                // groupBox3: Per combinazioni di carico SISMICHE
                egui::Frame::none().stroke(border).inner_margin(5.0).show(ui, |ui| {
                    ui.set_min_width(w_sub);
                    ui.set_max_width(w_sub);
                    ui.label(egui::RichText::new("Per combinazioni di carico SISMICHE").strong());
                    riga_fatt(ui, 201.0, "Fattore Ym:", &mut state.fattGss, "(in EC8 viene imposto 1.25)", DESC_FATTGAMMA);
                    riga_fatt(ui, 201.0, "Fattore riduttivo coesione [a]:", &mut state.fattCss, "(in EC8 viene suggerito 0.0)", DESC_FATTADES);
                });
                ui.add_space(3.0);

                if ui.checkbox(&mut state.scorrBL, "Nel calcolo della forza resistente a scorrimento considera le dimensioni reali B, L").hovered() {
                    state.label1 = DESC_SCORRBL.to_string();
                }
            });

            ui.add_space(4.0);

            // panel1: Riquadro Beige di spiegazione dinamica al passaggio del mouse (label1)
            egui::Frame::none().fill(beige).stroke(border).inner_margin(6.0).show(ui, |ui| {
                ui.set_min_size(Vec2::new(w_box, 54.0));
                ui.set_max_width(w_box);
                ui.add(egui::Label::new(egui::RichText::new(&state.label1).small()).wrap());
            });

            ui.add_space(6.0);

            // button1 (OK) e button2 (Annulla)
            ui.horizontal(|ui| {
                ui.add_space(170.0);
                if ui.add_sized([75.0, 23.0], egui::Button::new("OK")).clicked() {
                    result = UtenteDialogResult::Ok;
                }
                ui.add_space(6.0);
                if ui.add_sized([75.0, 23.0], egui::Button::new(&crate::ui::language::tr("Annulla"))).clicked() {
                    result = UtenteDialogResult::Cancel;
                }
            });
        });

    if state.mostra_info_cuneo {
        egui::Window::new("Cuneo elastico sotto fondazione")
            .collapsible(false)
            .resizable(false)
            .show(ctx, |ui| {
                ui.label("La profondità del cuneo elastico al di sotto della fondazione viene calcolata a partire dalla semilarghezza B/2 e dall'angolo (45° + φ'/2) di ciascuno strato incontrato.");
                if ui.button("OK").clicked() {
                    state.mostra_info_cuneo = false;
                }
            });
    }

    result
}
