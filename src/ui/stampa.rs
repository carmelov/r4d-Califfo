// src/ui/stampa.rs
// Traduzione fedele di Stampa.cs + Stampa_input / Stampa_verifiche / Stampa_dettaglio_sisma (CaliffoPrinc.cs)

use eframe::egui::{self, Color32, FontId, Stroke, Vec2};
use crate::constants::*;
use crate::math_engine::*;
use crate::models::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormatoStampa { Docx, Pdf, Stampante }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinguaTabulato { Italiano, Inglese }

#[derive(Debug, Clone)]
pub struct StampaDialog {
    pub formato: FormatoStampa,
    pub tutto: bool,
    pub input: bool,
    pub ver_tutto: bool,
    pub dettaglio: bool,
    pub cedimenti: bool,
    pub ced_edometrico: bool,
    pub ced_bowles: bool,
    pub ced_mayne_poulos: bool,
    pub ced_consolidazione: bool,
    pub ced_skempton: bool,
    pub ced_schmertmann: bool,
    pub ced_bulbo: bool,
    pub no_stp_scorr: bool,
    pub stp_stat_sism: bool,
    pub sup_rottura_rigate: bool,
    pub lingua: LinguaTabulato,
    pub didasc: String,
    pub has_soll: bool,
    pub has_sisma: bool,
    pub printer_info: String,
}

impl Default for StampaDialog {
    fn default() -> Self {
        Self {
            formato: FormatoStampa::Docx,
            tutto: false,
            input: false,
            ver_tutto: false,
            dettaglio: false,
            cedimenti: false,
            ced_edometrico: true,
            ced_bowles: true,
            ced_mayne_poulos: true,
            ced_consolidazione: true,
            ced_skempton: true,
            ced_schmertmann: true,
            ced_bulbo: true,
            no_stp_scorr: false,
            stp_stat_sism: false,
            sup_rottura_rigate: false,
            lingua: LinguaTabulato::Italiano,
            didasc: String::new(),
            has_soll: false,
            has_sisma: false,
            printer_info: String::new(),
        }
    }
}

impl StampaDialog {
    pub fn from_project(project: &CaliffoProject) -> Self {
        let has_soll = (project.soll_st.numsoll + project.soll_si.numsoll) > 0;
        let has_sisma = project.gf.sisma != 0;
        Self {
            has_soll,
            has_sisma,
            dettaglio: has_sisma,
            stp_stat_sism: has_sisma,
            ..Self::default()
        }
    }
    pub fn ok_enabled(&self) -> bool { self.input || self.ver_tutto || self.dettaglio || self.cedimenti }
    pub fn on_tutto_changed(&mut self) {
        if self.tutto {
            self.input = true;
            self.ver_tutto = self.has_soll;
            self.cedimenti = self.has_soll;
        } else if !self.has_soll {
            self.ver_tutto = false;
            self.cedimenti = false;
        }
    }
}

pub enum StampaDialogResult { None, Ok, Cancel }

pub fn show_stampa_dialog(ctx: &egui::Context, open: &mut bool, state: &mut StampaDialog) -> StampaDialogResult {
    let mut result = StampaDialogResult::None;
    let border = Stroke::new(1.0_f32, Color32::from_rgb(128, 128, 128));
    let font_sm = FontId::proportional(11.0);

    egui::Window::new("Stampa")
        .open(open)
        .resizable(false)
        .collapsible(false)
        .fixed_size([430.0, 358.0])
        .show(ctx, |ui| {
            let vis = ui.visuals_mut();
            vis.widgets.inactive.weak_bg_fill = Color32::from_rgb(242, 242, 242);
            vis.widgets.inactive.bg_stroke = border;

            egui::Frame::none().stroke(border).inner_margin(6.0).show(ui, |ui| {
                ui.vertical(|ui| {
                    ui.set_width(382.0);
                    ui.label(egui::RichText::new(crate::ui::language::tr("Stampa su")).small());
                    ui.horizontal(|ui| {
                        ui.radio_value(&mut state.formato, FormatoStampa::Docx, "Docx (Word)");
                        ui.add_space(10.0);
                        ui.radio_value(&mut state.formato, FormatoStampa::Pdf, "Pdf");
                        ui.add_space(16.0);
                        ui.radio_value(&mut state.formato, FormatoStampa::Stampante, crate::ui::language::tr("Stampante"));
                        ui.add_space(8.0);
                        if ui.add_enabled(state.formato == FormatoStampa::Stampante, egui::Button::new(crate::ui::language::tr("Imposta stampante...")).min_size(Vec2::new(121.0, 23.0))).clicked() {
                            state.printer_info = "Stampante predefinita".to_string();
                        }
                    });
                });
            });

            ui.add_space(4.0);
            egui::Frame::none().stroke(border).inner_margin(6.0).show(ui, |ui| {
                ui.vertical(|ui| {
                    ui.set_width(256.0);
                    ui.label(egui::RichText::new(crate::ui::language::tr("Cosa stampare")).small());
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.set_width(88.0);
                            if ui.checkbox(&mut state.tutto, crate::ui::language::tr("Tutto")).changed() { state.on_tutto_changed(); }
                            ui.add_enabled(!state.tutto, egui::Checkbox::new(&mut state.input, "Input"));
                        });
                        ui.vertical(|ui| {
                            ui.add_enabled(!state.tutto && state.has_soll, egui::Checkbox::new(&mut state.ver_tutto, crate::ui::language::tr("Tutte le verifiche")));
                            ui.checkbox(&mut state.dettaglio, crate::ui::language::tr("Dettaglio dati sismici"));
                            if ui.add_enabled(!state.tutto, egui::Checkbox::new(&mut state.cedimenti, "Cedimenti (seleziona i metodi da stampare):")).changed() && state.cedimenti && !(state.ced_edometrico || state.ced_bowles || state.ced_mayne_poulos || state.ced_consolidazione || state.ced_skempton || state.ced_schmertmann || state.ced_bulbo) {
                                state.ced_edometrico = true; state.ced_bowles = true; state.ced_mayne_poulos = true;
                                state.ced_consolidazione = true; state.ced_skempton = true; state.ced_schmertmann = true; state.ced_bulbo = true;
                            }
                            if state.cedimenti {
                                ui.indent("ced_sub_checks", |ui| {
                                    ui.horizontal_wrapped(|ui| {
                                        ui.checkbox(&mut state.ced_edometrico, "Edometrico/Es");
                                        ui.checkbox(&mut state.ced_bowles, "Bowles");
                                        ui.checkbox(&mut state.ced_mayne_poulos, "Mayne & Poulos");
                                        ui.checkbox(&mut state.ced_consolidazione, "Consolidazione");
                                        ui.checkbox(&mut state.ced_skempton, "Skempton-Bjerrum");
                                        ui.checkbox(&mut state.ced_schmertmann, "Schmertmann");
                                        ui.checkbox(&mut state.ced_bulbo, "Bulbo");
                                    });
                                });
                            }
                        });
                    });
                });
            });

            ui.add_space(4.0);
            egui::Frame::none().stroke(border).inner_margin(6.0).show(ui, |ui| {
                ui.vertical(|ui| {
                    ui.set_width(382.0);
                    ui.label(egui::RichText::new(crate::ui::language::tr("Opzioni")).small());
                    ui.checkbox(&mut state.no_stp_scorr, "Non stampare verifiche scorrimento");
                    ui.add_enabled(state.has_sisma, egui::Checkbox::new(&mut state.stp_stat_sism, crate::ui::language::tr("Stampa insieme verifiche STATICHE e SISMICHE")));
                    ui.checkbox(&mut state.sup_rottura_rigate, crate::ui::language::tr("Mostra superfici di rottura rigate"));
                    ui.horizontal(|ui| {
                        ui.label("Lingua tabulato:");
                        ui.add_space(10.0);
                        ui.radio_value(&mut state.lingua, LinguaTabulato::Italiano, crate::ui::language::tr("Italiano"));
                        ui.add_space(16.0);
                        ui.radio_value(&mut state.lingua, LinguaTabulato::Inglese, crate::ui::language::tr("Inglese"));
                    });
                });
            });

            ui.add_space(4.0);
            ui.label("Descrizione stampa:");
            ui.add_sized([394.0, 20.0], egui::TextEdit::singleline(&mut state.didasc).font(font_sm));

            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.add_space(236.0);
                if ui.add_enabled(state.ok_enabled(), egui::Button::new("OK").min_size(Vec2::new(75.0, 24.0))).clicked() { result = StampaDialogResult::Ok; }
                ui.add_space(6.0);
                if ui.add_sized([75.0, 24.0], egui::Button::new(crate::ui::language::tr("Annulla"))).clicked() { result = StampaDialogResult::Cancel; }
            });
        });

    result
}

struct RtfDoc {
    buf: String,
}

impl RtfDoc {
    fn new(titolo_header: &str, nome_file: &str) -> Self {
        let mut s = String::new();
        s.push_str("{\\rtf1\\ansi\\deff0{\\fonttbl{\\f0 Arial;}{\\f1 Arial Black;}{\\f2 Symbol;}{\\f3 Calibri;}}");
        s.push_str("{\\colortbl;\\red128\\green128\\blue128;\\red255\\green255\\blue255;\\red0\\green0\\blue0;}");
        s.push_str("\\paperw11906\\paperh16838\\margl1134\\margr1134\\margt1134\\margb1134\n");
        s.push_str(&format!("{{\\header\\pard\\plain\\f0\\fs16 {} - Stampa generale -\\par}}\n", Self::esc(titolo_header)));
        s.push_str(&format!("{{\\footer\\pard\\plain\\f0\\fs16 [{}] - Pagina {{\\field{{\\*\\fldinst PAGE}}}}/{{\\field{{\\*\\fldinst NUMPAGES}}}}\\par}}\n", Self::esc(nome_file)));
        Self { buf: s }
    }

    fn esc(t: &str) -> String {
        let mut out = String::with_capacity(t.len());
        for ch in t.chars() {
            match ch {
                '\\' => out.push_str("\\\\"),
                '{' => out.push_str("\\{"),
                '}' => out.push_str("\\}"),
                '\t' => out.push_str("\\tab "),
                '\r' | '\n' => out.push_str("\\par\n"),
                c if (c as u32) > 127 => out.push_str(&format!("\\u{}?", c as i32)),
                c => out.push(c),
            }
        }
        out
    }

    fn titolo(&mut self, t: &str) {
        self.buf.push_str(&format!("\\pard\\plain\\sb80\\sa40\\cbpat1\\f1\\fs16\\cf2 {}\\cf3\\par\n", Self::esc(t)));
    }

    fn para_style(&mut self, style_cmd: &str) {
        self.buf.push_str(&format!("\\pard\\plain\\f0\\fs16{} ", style_cmd));
    }

    fn txt(&mut self, t: &str) { self.buf.push_str(&Self::esc(t)); }
    fn bold(&mut self, t: &str) { self.buf.push_str(&format!("{{\\b {}}}", Self::esc(t))); }
    fn bold_sub(&mut self, t: &str) { self.buf.push_str(&format!("{{\\b\\sub {}}}", Self::esc(t))); }
    fn sub(&mut self, t: &str) { self.buf.push_str(&format!("{{\\sub {}}}", Self::esc(t))); }
    fn sup(&mut self, t: &str) { self.buf.push_str(&format!("{{\\super {}}}", Self::esc(t))); }
    fn sym(&mut self, t: &str) { self.buf.push_str(&format!("{{\\f2 {}}}", Self::esc(t))); }
    #[allow(dead_code)]
    fn sym_sub(&mut self, t: &str) { self.buf.push_str(&format!("{{\\f2\\sub {}}}", Self::esc(t))); }
    #[allow(dead_code)]
    fn sym_sup(&mut self, t: &str) { self.buf.push_str(&format!("{{\\f2\\super {}}}", Self::esc(t))); }

    fn line1(&mut self) {
        self.buf.push_str("\\par\\pard\\plain\\brdrb\\brdrs\\brdrw10\\brdrcf1\\fs4 \\par\\pard\\plain\\f0\\fs16 ");
    }

    fn page_break(&mut self) {
        self.buf.push_str("\\par\\page\\pard\\plain\\f0\\fs16 ");
    }

    fn finish(mut self) -> String {
        self.buf.push_str("\\par}");
        self.buf
    }
}

fn fmt_f(v: f64, dig: usize) -> String {
    format!("{:.*}", dig, v).replace('.', ",")
}

fn stampa_ny_rtf(doc: &mut RtfDoc, ennegamma: i32, eng: bool) {
    doc.txt("N"); doc.sub("y");
    match ennegamma {
        STANDARD => doc.txt("=(Kp/Ka-1)·tan(roA)"),
        CHEN => { doc.txt("=2·(N"); doc.sub("q"); doc.txt("+1)·tan("); doc.sym("j"); doc.txt(")·tan("); doc.sym("p"); doc.txt("/4+0.2·"); doc.sym("j"); doc.txt(") - Chen (1975)"); }
        MICHALOW => { doc.txt("=tan("); doc.sym("j"); doc.txt(")·e"); doc.sup("0.66+5.11·tan(j)"); doc.txt(" - Michalowsky (1997)"); }
        HJIAJ => doc.txt("=(tan(j))^(2p/5)·exp((p+3p²·tan(j))/6) - Hjiaj (2005)"),
        SALGADO => { doc.txt("=(N"); doc.sub("q"); doc.txt("-0.6)·tan(1.33·"); doc.sym("j"); doc.txt(") - Loukidis & Salgado (2010)"); }
        POULOS => doc.txt("=0.1045·exp(9.6·j) - Poulos & altri (2001)"),
        SPANGLER => { doc.txt("=1.1·(N"); doc.sub("q"); doc.txt("-1)·tan(1.3·"); doc.sym("j"); doc.txt(") - Spangler & Handy (1982)"); }
        FEDA => doc.txt("=0.01·exp(0.25)·j - Feda (1961)"),
        KRIZEK => doc.txt("=6·j/(40-j) - Krizek (1965)"),
        INGRA1 => doc.txt("=exp(-1.646+0.173·j) - Ingra & Baecher (1983)"),
        INGRA2 => doc.txt("=exp(-2.046+0.173·j) - Ingra & Baecher (1983)"),
        ZHU1 => { doc.txt("=(2·N"); doc.sub("q"); doc.txt("+1)·tan("); doc.sym("j"); doc.txt(")"); doc.sup("1.35"); doc.txt(" - Zhu & altri (2001)"); }
        ZHU2 => { doc.txt("=(2·N"); doc.sub("q"); doc.txt("+1)·tan(1.07·"); doc.sym("j"); doc.txt(") - Zhu & altri (2001)"); }
        ZHU3 => { doc.txt("=(2·N"); doc.sub("q"); doc.txt("+1)·tan("); doc.sym("j"); doc.txt(")"); doc.sup("1.45"); doc.txt(" - Zhu & altri (2001)"); }
        MARTIN => doc.txt(if eng { "=Interpolation from Martin's values (2005)" } else { "=Interpolazione da valori di Martin (2005)" }),
        KUNBHO => doc.txt(if eng { "=Interpolation from Kunbhojkar's values (1993)" } else { "=Interpolazione da valori di Kunbhojkar (1993)" }),
        SUBTERZ => doc.txt(if eng { "=Interpolation from Terzaghi's diagram (1943)" } else { "=Interpolazione da grafico di Terzaghi (1943)" }),
        SUBBRC61 => { doc.txt("=1.8·(N"); doc.sub("q"); doc.txt("-1)·tan("); doc.sym("j"); doc.txt(") - Brinch Hansen (1961)"); }
        SUBMEY => { doc.txt("=(N"); doc.sub("q"); doc.txt("-1)·tan(1.4·"); doc.sym("j"); doc.txt(") - Meyerhof (1963)"); }
        SUBBRC70 => { doc.txt("=1.5·(N"); doc.sub("q"); doc.txt("-1)·tan("); doc.sym("j"); doc.txt(") - Brinch Hansen (1970)"); }
        SUBVESIC => { doc.txt("=2·(N"); doc.sub("q"); doc.txt("+1)·tan("); doc.sym("j"); doc.txt(") - Vesic (1975)"); }
        SUBEC7_2024 => { doc.txt("=2·(N"); doc.sub("q"); doc.txt("+1)·tan("); doc.sym("j"); doc.txt(") - EC7 (2024) [2a gen]"); }
        _ => { doc.txt("=2·(N"); doc.sub("q"); doc.txt("-1)·tan("); doc.sym("j"); doc.txt(") - EC7 (2004)"); }
    }
}

pub fn genera_tabulato_rtf(
    project: &CaliffoProject,
    opts: &StampaDialog,
    ctx: &CalcContext,
    nome_file: &str,
) -> String {
    let eng = opts.lingua == LinguaTabulato::Inglese;
    let mut doc = RtfDoc::new("CALIFFO 2.6.0", nome_file);

    let (u0_f, u0_d, u0_dig) = (project.unita[0].fattU as f64, &project.unita[0].descr, project.unita[0].digit.max(0) as usize);
    let (u1_f, u1_d, u1_dig) = (project.unita[1].fattU as f64, &project.unita[1].descr, project.unita[1].digit.max(0) as usize);
    let (u2_f, u2_d, u2_dig) = (project.unita[2].fattU as f64, &project.unita[2].descr, project.unita[2].digit.max(0) as usize);
    let (u3_f, u3_d, u3_dig) = (project.unita[3].fattU as f64, &project.unita[3].descr, project.unita[3].digit.max(0) as usize);
    let (u4_f, u4_d, u4_dig) = (project.unita[4].fattU as f64, &project.unita[4].descr, project.unita[4].digit.max(0) as usize);

    if !opts.didasc.trim().is_empty() {
        doc.buf.push_str(&format!("\\pard\\plain\\f3\\fs20 {}\\par\n", RtfDoc::esc(opts.didasc.trim())));
    }

    if opts.input {
        doc.titolo(if eng { " General input data" } else { " Dati di input generale e geometria fondazione" });
        doc.para_style("\\tx2551\\tqr\\tx5100\\tx5386\\tqr\\tx9071");
        let t_name = match project.gf.teoria {
            TERZAGHI => "TERZAGHI (1943)", MEYERHOF => "MEYERHOF (1963)", BRINCH70 => "BRINCH HANSEN (1970)",
            VESIC => "VESIC (1975)", EC7 => "EC7-2004", EC7_2024 => "EC7 (2024) [2a gen]", RICHARDS => "RICHARDS (1993)",
            ROCCIA => "ROCCE (1968)", CUSTOM => "CUSTOM", _ => "GREEK (EAK2000)",
        };
        doc.txt(if eng { "Static theory: " } else { "Teoria statica: " });
        doc.txt(t_name);
        if project.gf.sisma != 0 {
            doc.txt(if eng { "\tApply seismic loads:\tYES\tSeismic theory:\t" } else { "\tConsidera azioni sismiche:\tSI\tTeoria sismica:\t" });
            let ts = match (project.gf.sisma, project.gf.trsisma) {
                (1, CINPSEUDO) => if eng { "PSEUDOSTATIC" } else { "PSEUDOSTATICA" },
                (1, CINMAUGERI) => "MAUGERI & NOVITA' (cinematica)",
                (1, CINPAOLUCCI) => "PAOLUCCI & PECKER (cinematica)",
                (1, _) => "CASCONE & ALIAS (cinematica)",
                (_, INRZMAUGERI) => "MAUGERI & NOVITA' (globale)",
                (_, INRZPAOLUCCI) => "PAOLUCCI & PECKER (globale)",
                (_, INRZBUDHU) => "BUDHU & AL-KARNI (globale)",
                (_, INRZCASCONE) => "CASCONE & ALTRI (globale)",
                _ => "RICHARDS & ALTRI (globale)",
            };
            doc.txt(ts);
        }
        doc.txt(if eng { "\rFoundation geometry\t[B] Width (y axis):\t" } else { "\rGeometria fondazione\t[B] Larghezza (dir y):\t" });
        doc.txt(&format!("{} {}", fmt_f(project.gf.Bfond as f64 * u0_f, u0_dig), u0_d));
        doc.txt(if eng { "\t[L] Lenght (x axis):\t" } else { "\t[L] Lunghezza (dir x):\t" });
        doc.txt(&format!("{} {}", fmt_f(project.gf.Lfond as f64 * u0_f, u0_dig), u0_d));
        doc.txt(if eng { "\r\t\t\t[D] Depth (z axis):\t" } else { "\r\t\t\t[D] Profondità (dir z):\t" });
        doc.txt(&format!("{} {}", fmt_f(project.gf.Hfond as f64 * u0_f, u0_dig), u0_d));
        doc.txt("\r["); doc.sym("h");
        doc.txt(if eng { "] Base inclination (evaluated in B direction):\t" } else { "] Angolo di inclinazione del piano di posa nella direzione di B:\t" });
        doc.txt(&format!("{}°\t[", fmt_f(project.gf.alfab as f64, 1)));
        doc.sym("b");
        doc.txt(if eng { "] Slope inclination:\t" } else { "] Angolo di inclinazione del pendio:\t" });
        doc.txt(&format!("{}°", fmt_f(project.gf.alfap as f64, 1)));
        doc.txt(if eng { "\rUniform dead load at soil surface [q0]:\t" } else { "\rCarico permanente uniforme al piano campagna [q0]:\t" });
        doc.txt(&format!("{} {}", fmt_f(project.gf.q0 as f64 * u3_f, u3_dig), u3_d));
        doc.txt(if eng { "\tDepth of water table from soil surface:\t" } else { "\tProfondità falda dal piano di campagna:\t" });
        doc.txt(&format!("{} {}", fmt_f(-(project.gf.pfalda as f64) * u0_f, u0_dig), u0_d));
        doc.txt(if eng { "\rLocal or Punching failure applied criterion:\t\t" } else { "\rCriterio di punzonamento:\t\t" });
        if !project.gf.punz { doc.txt(if eng { "NO" } else { "NESSUNO" }); }
        else { doc.txt(match project.gf.critpunz { PUNZTERZA => "TERZAGHI", PUNZVESIC => "VESIC (sabbie)", _ => "VESIC (rigidezza)" }); }
        doc.txt(if eng { "\tDrainage condition:\t" } else { "\tCondizione di verifica:\t" });
        doc.txt(if !project.gf.drenata { if eng { "DRAINED" } else { "DRENATA" } } else { if eng { "NO DRAINED" } else { "NON DRENATA" } });
        doc.line1();

        doc.titolo(if eng { " Stratigraphy of soil" } else { " Stratigrafia del terreno" });
        doc.buf.push_str(&format!("\\pard\\plain\\qc {}\\par\n", render_stratigrafia_rtf(project, opts.sup_rottura_rigate)));
        doc.para_style("\\fs12\\tqr\\tx567\\tqr\\tx1134\\tqr\\tx1701\\tqr\\tx2266\\tqr\\tx2835\\tqr\\tx3399\\tqr\\tx3969\\tqr\\tx4535");
        doc.txt("N.\ty"); doc.sub("nat"); doc.txt("\ty"); doc.sub("sat"); doc.txt("\t"); doc.sym("j");
        doc.txt("\tc'\tc"); doc.sub("u"); doc.txt("\tH"); doc.sub("str"); doc.txt("\tE"); doc.sub("ed"); doc.txt("\tD"); doc.sub("r");
        doc.line1();
        for k in 0..NMAXSTR {
            doc.txt(&format!("{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}{}",
                k + 1, fmt_f(project.gf.str.gamman[k] as f64 * u4_f, u4_dig), fmt_f(project.gf.str.gammas[k] as f64 * u4_f, u4_dig),
                fmt_f(project.gf.str.fi[k] as f64, 1), fmt_f(project.gf.str.C[k] as f64 * u3_f, u3_dig),
                fmt_f(project.gf.str.cu[k] as f64 * u3_f, u3_dig), fmt_f(project.gf.str.h[k] as f64 * u0_f, u0_dig),
                fmt_f(project.gf.str.Eed[k] as f64 * u3_f, u3_dig), fmt_f(project.gf.str.Dr[k] as f64, 2),
                if k + 1 < NMAXSTR { "\r" } else { "" }));
        }
        doc.line1();
        doc.para_style("\\fs14\\tx567\\tx1134\\tx1701\\tx2266");
        doc.txt(if eng { "Table of symbols" } else { "Legenda" });
        doc.txt(if eng { "\rN.\t: Number of soil layer from surface to depth\ry" } else { "\rN.\t: Numero strato dal piano di campagna verso il basso\ry" });
        doc.sub("nat");
        doc.txt(&if eng { format!("\t: Specific weight of soil with natural water content ({})\ry", u4_d) } else { format!("\t: Peso specifico contenuto naturale d'acqua ({})\ry", u4_d) });
        doc.sub("sat");
        doc.txt(&if eng { format!("\t: Specific weight of saturated soil ({})\r", u4_d) } else { format!("\t: Peso specifico condizioni di saturazione d'acqua ({})\r", u4_d) });
        doc.sym("j");
        doc.txt(if eng { "\t: Internal friction angle (deg)\r" } else { "\t: angolo d'attrito interno (deg)\r" });
        doc.txt(&if eng { format!("c'\t: Drained cohesion ({})\rc", u3_d) } else { format!("c'\t: Coesione drenata ({})\rc", u3_d) });
        doc.sub("u");
        doc.txt(&if eng { format!("\t: Undrained cohesion ({})\rH", u3_d) } else { format!("\t: Coesione non drenata ({})\rH", u3_d) });
        doc.sub("str");
        doc.txt(&if eng { format!("\t: Thickness of layer ({})\rE", u0_d) } else { format!("\t: Spessore dello strato ({})\rE", u0_d) });
        doc.sub("ed");
        doc.txt(&if eng { format!("\t: Oedometric modulus ({})\rD", u3_d) } else { format!("\t: Modulo edometrico ({})\rD", u3_d) });
        doc.sub("r");
        doc.txt(if eng { "\t: Relative density\r" } else { "\t: Densità relativa\r" });

        doc.titolo(if eng { " Estimated geotechnical data of the equivalent layer" } else { " Dati geotecnici di calcolo strato equivalente" });
        doc.para_style("\\fs12\\tqr\\tx2835\\tqr\\tx3399\\tqr\\tx3969\\tqr\\tx4535\\tqr\\tx5100\\tqr\\tx5669\\tqr\\tx6236\\tqr\\tx6803");
        let soll_ref = match project.gf.sisma { 1 => &project.soll_si, 2 => &project.soll_sg, _ => &project.soll_st };
        let mut w_tmp = Vec::new();
        let inp0 = riempi_input(&project.gf, soll_ref, 0, project.gf.teoria, &project.m, &mut w_tmp);
        let d1 = fmt_f(project.gf.Hfond as f64 * u0_f, u0_dig); let d2 = fmt_f((project.gf.Hfond as f64 + 2.0 * project.gf.Bfond as f64) * u0_f, u0_dig);
        doc.txt(&if eng { format!("Weighted means between depth {} {} and {} {}", d1, u0_d, d2, u0_d) } else { format!("Medie ponderate svolte tra le quote {} {} e {} {}", d1, u0_d, d2, u0_d) });
        doc.txt("\ty\t\t"); doc.sym("j"); doc.txt("\tc'\tc"); doc.sub("u"); doc.txt("\t\tE"); doc.sub("ed"); doc.txt("\tD"); doc.sub("r");
        doc.line1();
        doc.txt(&format!("\t{}\t\t{}\t{}\t\t\t{}\t{}",
            fmt_f(inp0.gamma2 * u4_f, u4_dig), fmt_f(inp0.fi * 180.0 / std::f64::consts::PI, 1),
            fmt_f(inp0.C * u3_f, u3_dig), fmt_f(inp0.Eed * u3_f, u3_dig), fmt_f(inp0.Dr, 2)));
        doc.line1();

        doc.titolo(if eng { " Brief description of the applied theory" } else { " Descrizione sintetica della teoria utilizzata" });
        stampa_teoria_e_scorrimento(&mut doc, project, ctx, eng);
    }

    if opts.ver_tutto {
        let sisma_orig = project.gf.sisma;
        let modes: Vec<i32> = if opts.stp_stat_sism && sisma_orig != 0 { vec![0, sisma_orig] } else { vec![sisma_orig] };

        for (m_idx, &sis_mode) in modes.iter().enumerate() {
            if m_idx > 0 { doc.page_break(); }
            let mut gf_run = project.gf.clone();
            gf_run.sisma = sis_mode;
            let soll = match sis_mode { 1 => &project.soll_si, 2 => &project.soll_sg, _ => &project.soll_st };
            let mut w_tmp = Vec::new();
            let inp0 = riempi_input(&gf_run, soll, 0, gf_run.teoria, &project.m, &mut w_tmp);

            doc.titolo(if eng { " Numerical values of the data remaining constants with every loads combination" } else { " Valori numerici dei dati che non si modificano ad ogni combinazione di carico" });
            doc.para_style("\\tqr\\tx1700\\tx1984\\tx3118\\tqr\\tx4819\\tx5100\\tx6236\\tqr\\tx7938\\tx8220\\tqr\\tx9071");
            doc.txt("N"); doc.sub("c"); doc.txt(&format!("=\t{}\t\tN", fmt_f(Nc(inp0.fi, inp0.teoria), 3)));
            doc.sub("q"); doc.txt(&format!("=\t{}\t\tN", fmt_f(Nq(inp0.fi, inp0.teoria), 3)));
            doc.sub("y"); doc.txt(&format!("=\t{}\r", fmt_f(Ny(inp0.fi, inp0.teoria, inp0.ennegamma, ctx).value, 3)));
            doc.txt(if !gf_run.drenata { "c'=\t" } else { "cu=\t" });
            doc.txt(&format!("{}\t{}\tq=\t{}\t{}\ty=\t{}\t{}",
                fmt_f(inp0.C * u3_f, u3_dig), u3_d, fmt_f(inp0.q * u3_f, u3_dig), u3_d, fmt_f(inp0.gamma2 * u4_f, u4_dig), u4_d));
            doc.line1();
            doc.titolo(if eng { " Symbols and special options" } else { " Descrizione simbologia ed opzioni speciali" });
            doc.para_style("\\tqr\\tx1700\\tx1984\\tx3118\\tqr\\tx4819\\tx5100\\tx6236\\tqr\\tx7938\\tx8220\\tqr\\tx9071");
            doc.txt(if eng {
                "Global referencing system: X axis parallel to L, Y axis parallel to B, Z axis vertical\rLocal referencing system:   X axis parallel to L, Y axis parallel to B, Z axis normal to foundation base (if inclined)\r"
            } else {
                "Riferimento globale: asse X parallelo ad L, Y parallelo a B, asse Z verticale\rRiferimento locale:   asse X parallelo ad L, Y parallelo a B, asse Z ortogonale alla base fondazione (eventualmente inclinata)\r"
            });
            doc.line1();

            let nsoll = (soll.numsoll.max(1) as usize).min(NMAXCOMB);
            for ns in 0..nsoll {
                let inp = riempi_input(&gf_run, soll, ns, gf_run.teoria, &project.m, &mut w_tmp);
                let tipo_lbl = match sis_mode {
                    0 => if eng { "static" } else { "statica" },
                    1 => if eng { "seismic" } else { "sismica" },
                    _ => if eng { "glob.seismic" } else { "sism.glob" },
                };
                let be_s = fmt_f(inp.Be * u0_f, u0_dig); let le_s = fmt_f(inp.Le * u0_f, u0_dig);
                doc.titolo(&if eng { format!(" Load combination: {} - {}\tB'={} {}; L'={} {}", ns + 1, tipo_lbl, be_s, u0_d, le_s, u0_d) } else { format!(" Combinazione di carico: {} - {}\tB'={} {}; L'={} {}", ns + 1, tipo_lbl, be_s, u0_d, le_s, u0_d) });

                doc.para_style("\\tqr\\tx800\\tqr\\tx1760\\tqr\\tx2640\\tqr\\tx3520\\tqr\\tx4400\\tx4460\\tx6000");
                doc.txt(&format!("\tN ({})\tM", u1_d)); doc.sub("x"); doc.txt(&format!(" ({})\tM", u2_d)); doc.sub("y");
                doc.txt(&format!(" ({})\tV", u2_d)); doc.sub("x"); doc.txt(&format!(" ({})\tV", u1_d)); doc.sub("y"); doc.txt(&format!(" ({})\r", u1_d));
                doc.txt(&format!("\t{}\t{}\t{}\t{}\t{}\t{}\r",
                    fmt_f(soll.N[ns] as f64 * u1_f, u1_dig), fmt_f(soll.Mx[ns] as f64 * u2_f, u2_dig),
                    fmt_f(soll.My[ns] as f64 * u2_f, u2_dig), fmt_f(soll.Vx[ns] as f64 * u1_f, u1_dig),
                    fmt_f(soll.Vy[ns] as f64 * u1_f, u1_dig), if eng { "Global ref. system" } else { "Riferimento globale" }));
                doc.txt(&format!("\t{}\t{}\t{}\t{}\t{}\t{}\r",
                    fmt_f(inp.N * u1_f, u1_dig), fmt_f(inp.Mx * u2_f, u2_dig),
                    fmt_f(inp.My * u2_f, u2_dig), fmt_f(inp.Vx * u1_f, u1_dig),
                    fmt_f(inp.Vy * u1_f, u1_dig), if eng { "Local ref. system" } else { "Riferimento locale" }));
                doc.line1();
                doc.buf.push_str(&format!("\\pard\\plain\\qc {}\\par\n", render_pianta_rtf(project, &inp)));

                if inp.Be * inp.Le == 0.0 { continue; }
                let qres = Qlim(&inp, ctx);
                let mut qlim = qres.qult;
                if gf_run.teoria == ROCCIA { qlim *= (gf_run.rdq * gf_run.rdq) as f64; }
                let ntot = qlim * inp.Be * inp.Le;
                let r_req = match soll.approccio { 0 => project.r[0].R1 as f64, 1 => project.r[0].R2 as f64, _ => project.r[0].R3 as f64 };
                let r_lbl = match soll.approccio { 0 => "R1", 1 => "R2", _ => "R3" };

                doc.para_style("\\tqr\\tx860\\tqr\\tx1580\\tqr\\tx2300\\tqr\\tx3020\\tqr\\tx3740\\tqr\\tx4460\\tqr\\tx5180\\tqr\\tx5900");
                doc.txt(if eng { "\ts factors\td factors\ti factors\tb factors\tg factors\tp factors\te factors\tResults\r" } else { "\tFattori s\tFattori d\tFattori i\tFattori b\tFattori g\tFattori p\tFattori e\tGlobali\r" });
                doc.txt(&format!("c\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\r",
                    fmt_f(Sc(inp.Bv, inp.Lv, inp.Be, inp.Le, inp.D, inp.C, inp.fi, inp.Vx, inp.Vy, inp.N, inp.teoria, ctx), 3),
                    fmt_f(Dc(inp.D, inp.Bv, inp.Lv, inp.Be, inp.fi, inp.teoria, ctx.prof, ctx), 3),
                    fmt_f(Ic(inp.Bv, inp.Lv, inp.Be, inp.Le, inp.C, inp.fi, inp.Vx, inp.Vy, inp.N, inp.teoria, ctx), 3),
                    fmt_f(Bc(inp.eta, inp.fi, inp.teoria), 3), fmt_f(Gc(inp.beta, inp.fi, inp.teoria), 3),
                    fmt_f(qres.pc, 3), fmt_f(qres.ec, 3), fmt_f(Ac(&inp, ctx), 3)));
                doc.txt(&format!("q\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\r",
                    fmt_f(Sq(inp.Bv, inp.Lv, inp.Be, inp.Le, inp.D, inp.C, inp.fi, inp.Vx, inp.Vy, inp.N, inp.teoria, ctx), 3),
                    fmt_f(Dq(inp.D, inp.Bv, inp.Lv, inp.Be, inp.fi, inp.teoria, ctx.prof, ctx), 3),
                    fmt_f(Iq(inp.Bv, inp.Lv, inp.Be, inp.Le, inp.C, inp.fi, inp.Vx, inp.Vy, inp.N, inp.teoria, ctx), 3),
                    fmt_f(Bq(inp.eta, inp.fi, inp.teoria), 3), fmt_f(Gq(inp.beta, inp.fi, inp.teoria), 3),
                    fmt_f(qres.pq, 3), fmt_f(qres.eq, 3), fmt_f(Aq(&inp, ctx), 3)));
                doc.txt(&format!("y\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\r",
                    fmt_f(Sy(inp.Bv, inp.Lv, inp.Be, inp.Le, inp.C, inp.fi, inp.Vx, inp.Vy, inp.N, inp.eta, inp.teoria, ctx), 3),
                    fmt_f(Dy(inp.D, inp.Bv, inp.Lv, inp.fi, inp.teoria, ctx.prof), 3),
                    fmt_f(Iy(inp.Bv, inp.Lv, inp.Be, inp.Le, inp.C, inp.fi, inp.Vx, inp.Vy, inp.N, inp.eta, inp.teoria, ctx), 3),
                    fmt_f(By(inp.eta, inp.fi, inp.teoria), 3), fmt_f(Gy(inp.beta, inp.fi, inp.teoria), 3),
                    fmt_f(qres.py, 3), fmt_f(qres.ey, 3), fmt_f(Ay(&inp, ctx), 3)));
                doc.line1();

                doc.para_style("\\tx400\\tx1670\\tx2200\\tx3400\\tx5180");
                doc.bold("q"); doc.bold_sub("ult");
                doc.bold(&format!("=\t{} {}\tQ", fmt_f(qlim * u3_f, u3_dig), u3_d)); doc.bold_sub("ult");
                doc.bold(&format!("=\t{} {}", fmt_f(ntot * u1_f, u1_dig), u1_d));
                if inp.N > 0.0 {
                    let fs = ntot / inp.N;
                    doc.bold(&format!("\tR=Qult/N = {}\t{} {}={}\r", fmt_f(fs, 3), if fs < r_req { "<" } else { ">" }, r_lbl, fmt_f(r_req, 1)));
                } else {
                    doc.bold(&format!("\tR=Qult/N = Infinito\t> {}={}\r", r_lbl, fmt_f(r_req, 1)));
                }

                if !opts.no_stp_scorr {
                    let rscorr = calcola_rscorrimento(&inp, sis_mode, ctx.fattF, ctx.fattGst, ctx.fattGss, ctx.fattCst, ctx.fattCss, ctx.scorrBL);
                    let vy = (-(soll.N[ns] as f64) * inp.eta.sin() + (soll.Vy[ns] as f64) * inp.eta.cos()).abs();
                    let h = (inp.Vx * inp.Vx + vy * vy).sqrt();
                    let rs_req = match soll.approccio { 0 => project.r[1].R1 as f64, 1 => project.r[1].R2 as f64, _ => project.r[1].R3 as f64 };
                    doc.bold(&format!("H=\t{} {}\tR", fmt_f(h * u1_f, u1_dig), u1_d)); doc.bold_sub("scorr");
                    doc.bold(&format!("=\t{} {}", fmt_f(rscorr * u1_f, u1_dig), u1_d));
                    if h > 0.0 {
                        let fs_s = rscorr / h;
                        doc.bold(&format!("\tR=Rscorr/H= {}\t{} {}={}\r", fmt_f(fs_s, 3), if fs_s < rs_req { "<" } else { ">" }, r_lbl, fmt_f(rs_req, 1)));
                    } else {
                        doc.bold(&format!("\tR=Rscorr/H= Infinito\t> {}={}\r", r_lbl, fmt_f(rs_req, 1)));
                    }
                }
                doc.txt("\r");
            }
        }
    }

    if opts.dettaglio {
        doc.titolo(if eng { " Seismic data" } else { " Dati sismici" });
        doc.para_style("\\tqr\\tx2268\\tx2551\\tqr\\tx5100\\tx5386\\tqr\\tx9071");
        let cat_s = ["A", "B", "C", "D", "E"][(project.gf.sis.cat_terre.max(0) as usize).min(4)];
        let slu_s = ["SLO", "SLD", "SLV", "SLC"][(project.gf.sis.slu.max(0) as usize).min(3)];
        let cl_s = ["I", "II", "III", "IV"][(project.gf.sis.classe.max(0) as usize).min(3)];
        let cu = [0.7_f32, 1.0, 1.5, 2.0][(project.gf.sis.classe.max(0) as usize).min(3)];
        let (lat_s, lon_s, vn_s, cu_s, st_s, khk_s, kv_s, khi_s) = (
            fmt_f(project.gf.sis.latid as f64, 3), fmt_f(project.gf.sis.longit as f64, 3),
            fmt_f(project.gf.sis.vn as f64, 0), fmt_f(cu as f64, 2),
            fmt_f(project.gf.sis.st as f64, 2), fmt_f(project.gf.sis.khk as f64, 3),
            fmt_f(project.gf.sis.kv as f64, 3), fmt_f(project.gf.sis.khi as f64, 3),
        );
        doc.txt(&if eng {
            format!("Latitude (deg):\t{}\tLongitude (deg):\t{}\tSoil category:\t{}\rLimit state considered:\t{}\tDesign life (years):\t{}\rClass of use:\t{}\tcu:\t{}\tTopographic factor St:\t{}\rHor. seismic coeff. khk:\t{}\tVert. seismic coeff. kv:\t{}\tHor. seismic coeff. khi:\t{}\r", lat_s, lon_s, cat_s, slu_s, vn_s, cl_s, cu_s, st_s, khk_s, kv_s, khi_s)
        } else {
            format!("Latitudine (deg):\t{}\tLongitudine (deg):\t{}\tCategoria del terreno:\t{}\rStato limite:\t{}\tVita nominale (anni):\t{}\rClasse d'uso:\t{}\tcu:\t{}\tFattore topografico St:\t{}\rSisma orizz. khk:\t{}\tSisma vert. kv:\t{}\tSisma orizz. khi:\t{}\r", lat_s, lon_s, cat_s, slu_s, vn_s, cl_s, cu_s, st_s, khk_s, kv_s, khi_s)
        });
        doc.line1();
        let sdlg = crate::ui::sisma_dm2008::SismaDM2008Dialog::from_sis(&project.gf.sis);
        doc.titolo(if eng { " Closest grid nodes (INGV Seismic Grid)" } else { " Dati punti vicini al punto struttura (Reticolo INGV)" });
        doc.para_style("\\tqr\\tx700\\tqr\\tx1700\\tqr\\tx2700\\tqr\\tx3900\\tqr\\tx5100\\tqr\\tx6300\\tqr\\tx7500");
        doc.txt("ID\tLatid (deg)\tLongit (deg)\tT ritorno\tag (g/10)\tF0\tT*c\r");
        let tr_labels = ["T=30", "T=50", "T=72", "T=101", "T=140", "T=201", "T=475", "T=975", "T=2475"];
        for pt in [&sdlg.pbs, &sdlg.pas, &sdlg.pbd, &sdlg.pad] {
            if pt.ID > 0 {
                for (j, label) in tr_labels.iter().enumerate() {
                    if j == 0 {
                        doc.txt(&format!("{}\t{}\t{}\t{}\t{}\t{}\t{}\r",
                            pt.ID, fmt_f(pt.latid as f64, 3), fmt_f(pt.longit as f64, 3),
                            label, fmt_f(pt.ag[j] as f64, 3), fmt_f(pt.f0[j] as f64, 3), fmt_f(pt.Tc[j] as f64, 3)));
                    } else {
                        doc.txt(&format!("\t\t\t{}\t{}\t{}\t{}\r",
                            label, fmt_f(pt.ag[j] as f64, 3), fmt_f(pt.f0[j] as f64, 3), fmt_f(pt.Tc[j] as f64, 3)));
                    }
                }
                doc.txt(&format!("\tDati interpolati logaritmicamente a\t\tT={}\t{}\t{}\t{}\r",
                    fmt_f(sdlg.vn_ritorno as f64, 0), fmt_f(pt.agv as f64, 3), fmt_f(pt.f0v as f64, 3), fmt_f(pt.Tcv as f64, 3)));
            }
        }
        doc.line1();
        doc.titolo(if eng { " Final seismic parameters data" } else { " Dati definitivi sui parametri sismici" });
        doc.para_style("\\tqr\\tx5100\\tqr\\tx6300\\tqr\\tx7500");
        doc.txt(&format!("\t\t\tag (g/10)\tF0\tT*c\rInterpolazione nel punto struttura dalle distanze dei punti INGV\t\t\t{}\t{}\t{}\r",
            fmt_f(sdlg.aft.ag as f64, 3), fmt_f(sdlg.aft.f0 as f64, 3), fmt_f(sdlg.aft.Tc as f64, 3)));
        doc.txt(&format!("Amplif. stratigr. Ss:\t{}\t\tFattore riduzione b:\t{}\tConsidera fattore b:\t{}\r",
            fmt_f(sdlg.ss as f64, 2), fmt_f(sdlg.beta as f64, 2), if sdlg.no_beta { "NO" } else { "SI" }));
        doc.para_style("\\tqr\\tx1984\\tqr\\tx3118\\tqr\\tx4252\\tqr\\tx5669\\tqr\\tx7370\\tqr\\tx9073");
        doc.txt(&if eng { format!("Hor. seismic coeff. khk:\t{}\t\tVert. seismic coeff. kv:\t{}\tHor. seismic coeff. khi:\t{}\r", khk_s, kv_s, khi_s
        ) } else { format!("Sisma orizz. khk:\t{}\t\tSisma verticale kv:\t{}\tSisma orizzontale khi:\t{}\r", khk_s, kv_s, khi_s
        ) });
        doc.line1();
    }

    if opts.cedimenti {
        stampa_cedimenti_rtf(&mut doc, project, opts, eng);
    }

    doc.finish()
}

fn stampa_cedimenti_rtf(doc: &mut RtfDoc, project: &CaliffoProject, opts: &StampaDialog, eng: bool) {
    let (u0_f, u0_d, u0_dig) = (project.unita[0].fattU as f64, &project.unita[0].descr, project.unita[0].digit.max(0) as usize);
    let (u3_f, u3_d, u3_dig) = (project.unita[3].fattU as f64, &project.unita[3].descr, project.unita[3].digit.max(0) as usize);
    let soll = &project.soll_sle;
    let n_sle = (soll.numsoll.max(0) as usize).min(NMAXCOMB);

    doc.page_break();
    doc.titolo(if eng { " SETTLEMENT VERIFICATIONS (SLS)" } else { " VERIFICHE AI CEDIMENTI (SLE)" });
    if n_sle == 0 {
        doc.txt(if eng { "No SLS load combinations defined.\r" } else { "Nessuna combinazione di carico SLE inserita.\r" });
        return;
    }

    let d_fond = (project.gf.Hfond as f64).max(0.0);
    let eta = (project.gf.alfab as f64).to_radians();
    let beta = (project.gf.alfap as f64).to_radians();
    let mut warn = Vec::new();
    let qlito = pressione_z(d_fond, project.gf.q0 as f64, false, soll.approccio, &project.gf.str, project.gf.pfalda as f64, &project.m, &mut warn) * beta.cos();

    doc.titolo(if eng { " 1. Oedometric Settlement (cut-off Δσz / σ'v0 >= 20%)" } else { " 1. Cedimento Edometrico Classico (quota limite Δσz / σ'v0 >= 20%)" });
    doc.para_style("\\tqr\\tx800\\tqr\\tx2400\\tqr\\tx4100\\tqr\\tx5900\\tqr\\tx7700");
    doc.txt(&format!("Comb.\tqpress [{}]\tqnet [{}]\tz_lim [{}]\tw_ed [mm]\r", u3_d, u3_d, u0_d));

    let mut bulbo_ref = crate::ui::bulbo_tensioni::BulboTensioniDialog {
        perc_limite_lito: 20.0,
        ..Default::default()
    };
    let mut bowles_dlg = crate::ui::cedimenti_bowles::CedimentiBowlesDialog::default();
    let mut mp_dlg = crate::ui::cedimenti_mayne_poulos::CedimentiMaynePoulosDialog::default();
    let mut cons_dlg = crate::ui::consolidazione::ConsolidazioneDialog::default();
    cons_dlg.carica_da_progetto(project);

    if opts.ced_edometrico {
    for k in 0..n_sle {
        bulbo_ref.numcomb = k;
        bulbo_ref.aggiorna_dimensioni_reagenti(project);
        let n_val = ((soll.N[k] as f64) * eta.cos() + (soll.Vy[k] as f64) * eta.sin()).abs();
        let qpress = n_val / (bulbo_ref.b1 * bulbo_ref.l1).max(1e-6);
        let qnet = (qpress - qlito).max(0.0);
        let (w_ed_cm, z_lim_cm) = bulbo_ref.calcola_cedimento_verticale_edometrico(project, d_fond, qnet, bulbo_ref.b1 * 6.0);
        doc.txt(&format!("{}\t{}\t{}\t{}\t{}\r",
            k + 1, fmt_f(qpress * u3_f, u3_dig), fmt_f(qnet * u3_f, u3_dig),
            fmt_f(z_lim_cm * u0_f, u0_dig), fmt_f(w_ed_cm * 10.0, 2)));
    }
    doc.line1();

    }
    if opts.ced_bowles {
    doc.titolo(if eng { " 2. Elastic Settlement - Bowles (1996)" } else { " 2. Cedimento Elastico - Metodo di Bowles (1996)" });
    doc.para_style("\\tqr\\tx800\\tqr\\tx2600\\tqr\\tx4600\\tqr\\tx6600");
    doc.txt(&format!("Comb.\tqnet [{}]\tw_centro [mm]\tw_spigolo [mm]\r", u3_d));
    for k in 0..n_sle {
        bowles_dlg.numcomb = k;
        bowles_dlg.carica_valori_default(project);
        let n_val = ((soll.N[k] as f64) * eta.cos() + (soll.Vy[k] as f64) * eta.sin()).abs();
        let qpress = n_val / (bowles_dlg.b1 * bowles_dlg.l1).max(1e-6);
        let qnet = if bowles_dlg.qpress_meno_lito { (qpress - qlito).max(0.0) } else { qpress };
        let w_spig = CedimentoBowles(bowles_dlg.b1, bowles_dlg.l1, bowles_dlg.h_str_c, qnet, bowles_dlg.es, bowles_dlg.v, d_fond);
        let w_cent = 4.0 * CedimentoBowles(bowles_dlg.b1 * 0.5, bowles_dlg.l1 * 0.5, bowles_dlg.h_str_c, qnet, bowles_dlg.es, bowles_dlg.v, d_fond);
        doc.txt(&format!("{}\t{}\t{}\t{}\r",
            k + 1, fmt_f(qnet * u3_f, u3_dig), fmt_f(w_cent * 10.0, 2), fmt_f(w_spig * 10.0, 2)));
    }
    doc.line1();

    }
    if opts.ced_mayne_poulos {
    doc.titolo(if eng { " 3. Elastic Settlement - Mayne & Poulos (1999)" } else { " 3. Cedimento Elastico - Metodo di Mayne & Poulos (1999)" });
    doc.para_style("\\tqr\\tx800\\tqr\\tx2400\\tqr\\tx4000\\tqr\\tx5600\\tqr\\tx7200");
    doc.txt(&format!("Comb.\tqnet [{}]\tIG\tIF\tIE\tw_MP [mm]\r", u3_d));
    for k in 0..n_sle {
        mp_dlg.numcomb = k;
        mp_dlg.carica_valori_default(project);
        let n_val = ((soll.N[k] as f64) * eta.cos() + (soll.Vy[k] as f64) * eta.sin()).abs();
        let qpress = n_val / (mp_dlg.b1 * mp_dlg.l1).max(1e-6);
        let qnet = if mp_dlg.qpress_meno_lito { (qpress - qlito).max(0.0) } else { qpress };
        let h_eff = if mp_dlg.strato_rigido { mp_dlg.h_strato } else { 0.0 };
        let r_mp = MaynePoulos(mp_dlg.b1, mp_dlg.l1, d_fond, qnet, mp_dlg.e0, mp_dlg.k_grad, mp_dlg.v, h_eff, mp_dlg.rigidezza_mode, mp_dlg.e_fond, mp_dlg.t_fond);
        doc.txt(&format!("{}\t{}\t{}\t{}\t{}\t{}\r",
            k + 1, fmt_f(qnet * u3_f, u3_dig), fmt_f(r_mp.i_g, 3), fmt_f(r_mp.i_f, 3), fmt_f(r_mp.i_e, 3), fmt_f(r_mp.w * 10.0, 2)));
    }
    doc.line1();

    }
    if opts.ced_consolidazione {
    doc.titolo(if eng { " 4. Primary & Secondary Consolidation over Time (Terzaghi 1D)" } else { " 4. Consolidazione Primaria e Secondaria nel Tempo (Terzaghi 1D / e-log σ')" });
    doc.txt(&format!("Drenaggio: {} | Tempo verifica t = {} anni | Soglia Δσz/σ'v0 >= {}%\r",
        if cons_dlg.doppio_drenaggio { "Doppio (Hdr = H/2)" } else { "Singolo (Hdr = H)" },
        fmt_f(cons_dlg.tempo_anni, 2), fmt_f(cons_dlg.perc_limite_lito, 0)));
    doc.para_style("\\tqr\\tx800\\tqr\\tx2100\\tqr\\tx3500\\tqr\\tx4900\\tqr\\tx6300\\tqr\\tx7700");
    doc.txt("Comb.\tU(t) [%]\tSc(t) [mm]\tSc,fin [mm]\tSs(t) [mm]\tStot(t) [mm]\r");
    for k in 0..n_sle {
        cons_dlg.numcomb = k;
        cons_dlg.aggiorna_dimensioni_reagenti(project);
        let rc = cons_dlg.calcola(project, cons_dlg.tempo_anni);
        doc.txt(&format!("{}\t{}\t{}\t{}\t{}\t{}\r",
            k + 1, fmt_f(rc.u_medio * 100.0, 1), fmt_f(rc.sc_t * 10.0, 2),
            fmt_f(rc.sc_tot_finale * 10.0, 2), fmt_f(rc.ss_t * 10.0, 2), fmt_f(rc.s_tot_t * 10.0, 2)));
    }
    doc.line1();
    }
    if opts.ced_skempton {
    // 4b. Metodo di Skempton & Bjerrum (1957)
    let mut sb_dlg = crate::ui::skempton_bjerrum::SkemptonBjerrumDialog::default();
    sb_dlg.aggiorna_dimensioni_reagenti(project);
    let r_sb = sb_dlg.calcola(project);
    doc.bold(if eng { "Skempton & Bjerrum (1957) consolidation settlement (Comb. SLE 1):\r" } else { "Cedimento di consolidazione — Metodo di Skempton & Bjerrum (1957) (Comb. SLE 1):\r" });
    doc.txt(&format!("A = {} | H/B' = {} | α = {} | μSB = {} | Sed = {} mm | Sc = {} mm\r\r",
        fmt_f(sb_dlg.skempton_a, 2), fmt_f(r_sb.h_su_b, 2), fmt_f(r_sb.alpha, 3), fmt_f(r_sb.mu_sb, 3),
        fmt_f(r_sb.s_ed_cm * 10.0, 2), fmt_f(r_sb.s_sb_cm * 10.0, 2)));

    }
    if opts.ced_schmertmann {
    doc.titolo(if eng { " 4c. Coarse-Grained Soil Settlement - Schmertmann (1978)" } else { " 4c. Cedimento in Terreni a Grana Grossa - Metodo di Schmertmann (1978)" });
    let mut schm_dlg = crate::ui::schmertmann::SchmertmannDialog::default();
    schm_dlg.carica_da_progetto(project);
    doc.para_style("\\tqr\\tx800\\tqr\\tx2300\\tqr\\tx3600\\tqr\\tx4900\\tqr\\tx6200\\tqr\\tx7700");
    doc.txt(&format!("Comb.\tΔq [{}]\tIzp\tzmax [{}]\tC1·C2\tw [mm]\r", u3_d, u0_d));
    for k in 0..n_sle {
        schm_dlg.numcomb = k;
        schm_dlg.aggiorna_dimensioni_reagenti(project);
        let rs = schm_dlg.calcola(project);
        doc.txt(&format!("{}\t{}\t{}\t{}\t{}\t{}\r",
            k + 1, fmt_f(rs.dq_netta * u3_f, u3_dig), fmt_f(rs.izp, 3),
            fmt_f(rs.zmax_cm * u0_f, u0_dig), fmt_f(rs.c1 * rs.c2, 3), fmt_f(rs.w_tot_cm * 10.0, 2)));
    }
    doc.line1();
    }
    if opts.ced_bulbo {
    // 5. Bulbo delle tensioni (Isobare Δσz) e Verticali di Indagine
    let cs = &project.cedimenti_stato;
    let mut bulbo = crate::ui::bulbo_tensioni::BulboTensioniDialog::default();
    if cs.presente {
        bulbo.numcomb = cs.bulbo_numcomb;
        bulbo.modello_piano_trap = cs.bulbo_modello_piano_trap;
        bulbo.sezione_lungo_l = cs.bulbo_sezione_lungo_l;
        bulbo.reag = cs.bulbo_reag;
        bulbo.qpress_meno_lito = cs.bulbo_qpress_meno_lito;
        bulbo.x_sonda = cs.bulbo_x_sonda;
        bulbo.perc_limite_lito = cs.bulbo_perc_limite_lito;
        bulbo.b1 = cs.bulbo_b1;
        bulbo.l1 = cs.bulbo_l1;
        bulbo.usa_elastico = cs.bulbo_usa_elastico;
        bulbo.riduzione_3d = cs.bulbo_riduzione_3d;
        for k in 0..4 {
            let c = &cs.bulbo_carichi[k];
            bulbo.carichi_extra[k] = crate::ui::bulbo_tensioni::CaricoTrapezoidale {
                attivo: c.attivo, xi: c.xi, xf: c.xf, yi: c.yi, yf: c.yf, qi: c.qi, qf: c.qf, zo: c.zo
            };
        }
        bulbo.punti_misura = cs.bulbo_punti.iter().map(|pt| crate::ui::bulbo_tensioni::PuntoMisuraBulbo {
            attivo: pt.attivo, nome: pt.nome.clone(), x_cm: pt.x_cm, z_cm: pt.z_cm
        }).collect();
        bulbo.verticali_extra = cs.bulbo_verticali.iter().map(|v| crate::ui::bulbo_tensioni::VerticaleIndagine {
            attivo: v.attivo, nome: v.nome.clone(), x_cm: v.x_cm, y_cm: v.y_cm
        }).collect();
    } else {
        bulbo.aggiorna_dimensioni_reagenti(project);
    }

    let idx_b = bulbo.numcomb.min(n_sle.saturating_sub(1));
    let n_b = ((soll.N[idx_b] as f64) * eta.cos() + (soll.Vy[idx_b] as f64) * eta.sin()).abs();
    let qp_b = if bulbo.b1 * bulbo.l1 > 0.0 { n_b / (bulbo.b1 * bulbo.l1) } else { 0.0 };
    let q_b = if bulbo.qpress_meno_lito { (qp_b - qlito).max(0.0) } else { qp_b };
    let d_fond = (project.gf.Hfond as f64).max(0.0);
    let w_ref = if bulbo.sezione_lungo_l { bulbo.l1 } else { bulbo.b1 }.max(10.0);

    doc.titolo(if eng { " 5. Stress Bulb (Δσz Isobars) & Settlements along Investigation Verticals" } else { " 5. Bulbo delle Tensioni (Isobare Δσz) e Cedimenti lungo le Verticali di Indagine" });
    doc.txt(&format!("Comb. SLE {} | Modello: {} | B' = {} {} | L' = {} {} | q = {} {} | Soglia Δσz/σ'v0 >= {}%\r",
        idx_b + 1,
        if bulbo.modello_piano_trap { "Piano nastriforme/trapezoidale" } else { "3D rettangolare (Boussinesq)" },
        fmt_f(bulbo.b1 * u0_f, u0_dig), u0_d,
        fmt_f(bulbo.l1 * u0_f, u0_dig), u0_d,
        fmt_f(q_b * u3_f, u3_dig), u3_d,
        fmt_f(bulbo.perc_limite_lito, 0)));

    let att_c: Vec<_> = bulbo.carichi_extra.iter().enumerate().filter(|(_, c)| c.attivo).collect();
    if !att_c.is_empty() {
        doc.bold(if eng { "Adjacent loaded areas / foundations:\r" } else { "Carichi / fondazioni adiacenti attivi:\r" });
        for (ic, c) in att_c {
            doc.txt(&format!("  C{}: x=[{}, {}] {}, y=[{}, {}] {}, qi={} {}, qf={} {}, z0={} {}\r",
                ic + 1, fmt_f(c.xi * u0_f, u0_dig), fmt_f(c.xf * u0_f, u0_dig), u0_d,
                fmt_f(c.yi * u0_f, u0_dig), fmt_f(c.yf * u0_f, u0_dig), u0_d,
                fmt_f(c.qi * u3_f, u3_dig), u3_d, fmt_f(c.qf * u3_f, u3_dig), u3_d,
                fmt_f(c.zo * u0_f, u0_dig), u0_d));
        }
    }

    let mod_lbl = if bulbo.usa_elastico { if bulbo.riduzione_3d { "Modulo elastico Es con riduzione 3D: μ3D(z)=1-[2ν²/(1-ν)]·(1-Δσz/q)" } else { "Modulo elastico Es (1D)" } } else { "Modulo edometrico Eed" };
    doc.bold(&format!("Cedimenti lungo le verticali di indagine (x, y) — {}:\r", mod_lbl));
    doc.para_style("\\tqr\\tx1200\\tqr\\tx2700\\tqr\\tx4200\\tqr\\tx5900\\tqr\\tx7600");
    doc.txt(&format!("Verticale\tx [{}]\ty [{}]\tw_ed [mm]\tz_lim [{}]\r", u0_d, u0_d, u0_d));
    let mut verts = vec![("V1".to_string(), bulbo.x_sonda, 0.0)];
    for v in &bulbo.verticali_extra {
        if v.attivo { verts.push((v.nome.clone(), v.x_cm, v.y_cm)); }
    }
    for (vn, vx, vy) in &verts {
        let (wv, zlim) = bulbo.calcola_cedimento_verticale_xy(project, *vx, *vy, d_fond, q_b, w_ref * 6.0);
        doc.txt(&format!("{}\t{}\t{}\t{}\t{}\r",
            vn, fmt_f(*vx * u0_f, u0_dig), fmt_f(*vy * u0_f, u0_dig), fmt_f(wv * 10.0, 2), fmt_f(zlim * u0_f, u0_dig)));
    }

    let att_p: Vec<_> = bulbo.punti_misura.iter().filter(|pt| pt.attivo).collect();
    if !att_p.is_empty() {
        doc.bold(if eng { "\rStress measurement points on contour:\r" } else { "\rPunti di misura fisse sul diagramma contour:\r" });
        doc.para_style("\\tqr\\tx1200\\tqr\\tx2700\\tqr\\tx4200\\tqr\\tx6000");
        doc.txt(&format!("Punto\tx/y [{}]\tz [{}]\tΔσz [{}]\r", u0_d, u0_d, u3_d));
        for pt in att_p {
            let ds = bulbo.calcola_dsigma(pt.x_cm, pt.z_cm, d_fond, q_b);
            doc.txt(&format!("{}\t{}\t{}\t{}\r",
                pt.nome, fmt_f(pt.x_cm * u0_f, u0_dig), fmt_f(pt.z_cm * u0_f, u0_dig), fmt_f(ds * u3_f, u3_dig)));
        }
    }
    doc.line1();
    }
}

fn stampa_teoria_e_scorrimento(doc: &mut RtfDoc, project: &CaliffoProject, ctx: &CalcContext, eng: bool) {
    let (u0_f, u0_d, u0_dig) = (project.unita[0].fattU as f64, &project.unita[0].descr, project.unita[0].digit.max(0) as usize);
    let (u3_f, u3_d, u3_dig) = (project.unita[3].fattU as f64, &project.unita[3].descr, project.unita[3].digit.max(0) as usize);
    let soll_ref = match project.gf.sisma { 1 => &project.soll_si, 2 => &project.soll_sg, _ => &project.soll_st };
    let mut w_tmp = Vec::new();
    let inp0 = riempi_input(&project.gf, soll_ref, 0, project.gf.teoria, &project.m, &mut w_tmp);

    doc.para_style("\\tqr\\tx3969\\tx4535\\tqr\\tx9071");
    match project.gf.teoria {
        TERZAGHI => {
            doc.txt("q"); doc.sub("ult"); doc.txt("=c'·N"); doc.sub("c"); doc.txt("·s"); doc.sub("c"); doc.txt("·p"); doc.sub("c");
            doc.txt("+q'·N"); doc.sub("q"); doc.txt("·p"); doc.sub("q");
            doc.txt("+0.5·B·y·N"); doc.sub("y"); doc.txt("·s"); doc.sub("y"); doc.txt("·p"); doc.sub("y");
            doc.txt("\t\t\tQ"); doc.sub("ult"); doc.txt("=q"); doc.sub("ult"); doc.txt("·B·L\r\r");
            doc.bold(if eng { "Bearing capacity factors\t\tShape factors\r" } else { "Fattori di capacità portante\t\tFattori di forma\r" });
            doc.txt("N"); doc.sub("c"); doc.txt("=(N"); doc.sub("q"); doc.txt("-1)/tan("); doc.sym("j"); doc.txt(")\t\ts"); doc.sub("c");
            doc.txt(if eng { "=\t1.0 strip foundation\r" } else { "=\t1.0 per fondazione nastriforme\r" });
            doc.txt("N"); doc.sub("q"); doc.txt("=exp(2·(3"); doc.sym("p"); doc.txt("/4-"); doc.sym("j"); doc.txt("/2)·tan("); doc.sym("j"); doc.txt("))/(2·cos²("); doc.sym("p"); doc.txt("/4+"); doc.sym("j");
            doc.txt(if eng { "/2))\t\t\t1.3 square foundation\r" } else { "/2))\t\t\t1.3 per fondazione quadrata\r" });
            stampa_ny_rtf(doc, project.gf.ennegamma, eng);
            doc.txt("\t\ts"); doc.sub("q"); doc.txt("=\t1.0\r");
        }
        MEYERHOF => {
            doc.txt("q"); doc.sub("ult"); doc.txt("=c'·N"); doc.sub("c"); doc.txt("·s"); doc.sub("c"); doc.txt("·d"); doc.sub("c"); doc.txt("·i"); doc.sub("c"); doc.txt("·p"); doc.sub("c"); doc.txt("·e"); doc.sub("c");
            doc.txt("+q'·N"); doc.sub("q"); doc.txt("·s"); doc.sub("q"); doc.txt("·d"); doc.sub("q"); doc.txt("·i"); doc.sub("q"); doc.txt("·p"); doc.sub("q"); doc.txt("·e"); doc.sub("q");
            doc.txt("+0.5·B·y·N"); doc.sub("y"); doc.txt("·s"); doc.sub("y"); doc.txt("·d"); doc.sub("y"); doc.txt("·i"); doc.sub("y"); doc.txt("·p"); doc.sub("y"); doc.txt("·e"); doc.sub("y");
            doc.txt("\t\tQ"); doc.sub("ult"); doc.txt("=q"); doc.sub("ult"); doc.txt("·B'·L'\r\r");
            doc.bold(if eng { "Bearing capacity factors\t\tShape factors\r" } else { "Fattori di capacità portante\t\tFattori di forma\r" });
            doc.txt("N"); doc.sub("c"); doc.txt("=(N"); doc.sub("q"); doc.txt("-1)/tan("); doc.sym("j"); doc.txt(")\t\ts"); doc.sub("c"); doc.txt("=\t1+0.2·B'/L'·tan²("); doc.sym("p"); doc.txt("/4+"); doc.sym("j"); doc.txt("/2)\r");
            doc.txt("N"); doc.sub("q"); doc.txt("=exp("); doc.sym("p"); doc.txt("·tan("); doc.sym("j"); doc.txt("))·tan²("); doc.sym("p"); doc.txt("/4+"); doc.sym("j"); doc.txt("/2)\t\ts"); doc.sub("q"); doc.txt("=\t1+0.1·B'/L'·tan²("); doc.sym("p"); doc.txt("/4+"); doc.sym("j"); doc.txt("/2)\r");
            stampa_ny_rtf(doc, project.gf.ennegamma, eng);
            doc.txt("\t\ts"); doc.sub("y"); doc.txt("=\t1+0.1·B'/L'·tan²("); doc.sym("p"); doc.txt("/4+"); doc.sym("j"); doc.txt("/2)\r\r");
            doc.bold(if eng { "Depth factors\t\tInclination factors\r" } else { "Fattori di profondità\t\tFattori di inclinazione dei carichi\r" });
            doc.txt("d"); doc.sub("c"); doc.txt("=1+0.2·D/B·tan("); doc.sym("p"); doc.txt("/4+"); doc.sym("j"); doc.txt("/2)\t\ti"); doc.sub("c"); doc.txt("=\t(1-2·"); doc.sym("q"); doc.txt("/"); doc.sym("p"); doc.txt(")²\r");
            doc.txt("d"); doc.sub("q"); doc.txt("=1+0.1·D/B·tan("); doc.sym("p"); doc.txt("/4+"); doc.sym("j"); doc.txt("/2)\t\ti"); doc.sub("q"); doc.txt("=\t(1-2·"); doc.sym("q"); doc.txt("/"); doc.sym("p"); doc.txt(")²\r");
            doc.txt("d"); doc.sub("y"); doc.txt("=1+0.1·D/B·tan("); doc.sym("p"); doc.txt("/4+"); doc.sym("j"); doc.txt("/2)\t\ti"); doc.sub("y"); doc.txt("=\t(1-"); doc.sym("q"); doc.txt("/"); doc.sym("p"); doc.txt(")²\r");
        }
        _ => {
            doc.txt("q"); doc.sub("ult"); doc.txt("=c'·N"); doc.sub("c"); doc.txt("·s"); doc.sub("c"); doc.txt("·d"); doc.sub("c"); doc.txt("·i"); doc.sub("c"); doc.txt("·b"); doc.sub("c"); doc.txt("·g"); doc.sub("c"); doc.txt("·p"); doc.sub("c"); doc.txt("·e"); doc.sub("c");
            doc.txt("+q'·N"); doc.sub("q"); doc.txt("·s"); doc.sub("q"); doc.txt("·d"); doc.sub("q"); doc.txt("·i"); doc.sub("q"); doc.txt("·b"); doc.sub("q"); doc.txt("·g"); doc.sub("q"); doc.txt("·p"); doc.sub("q"); doc.txt("·e"); doc.sub("q");
            doc.txt("+0.5·B·y·N"); doc.sub("y"); doc.txt("·s"); doc.sub("y"); doc.txt("·d"); doc.sub("y"); doc.txt("·i"); doc.sub("y"); doc.txt("·b"); doc.sub("y"); doc.txt("·g"); doc.sub("y"); doc.txt("·p"); doc.sub("y"); doc.txt("·e"); doc.sub("y");
            doc.txt("\tQ"); doc.sub("ult"); doc.txt("=q"); doc.sub("ult"); doc.txt("·B'·L'\r\r");
            stampa_ny_rtf(doc, project.gf.ennegamma, eng);
            doc.txt("\r");
        }
    }

    // Fattori di punzonamento + sisma
    doc.txt("\r");
    doc.bold(if eng { "Reduction factors for local or punching failure\r" } else { "Fattori di punzonamento\r" });
    if !project.gf.punz {
        doc.txt(if eng { "pc=1.0 (general failure)\rpq=1.0 (general failure)\rpy=1.0 (general failure)\r" } else { "pc=1.0 (punzonamento non ritenuto possibile)\rpq=1.0 (punzonamento non ritenuto possibile)\rpy=1.0 (punzonamento non ritenuto possibile)\r" });
    } else {
        doc.txt("pc, pq, py applicati secondo il criterio selezionato\r");
    }
    doc.bold(if eng { "Seismic reduction factors\r" } else { "Fattori riduttivi per sisma\r" });
    if project.gf.sisma == 0 {
        doc.txt(if eng { "ec=1.0 (no seismic effects)\req=1.0 (no seismic effects)\rey=1.0 (no seismic effects)\r" } else { "ec=1.0 (sisma non considerato)\req=1.0 (sisma non considerato)\rey=1.0 (sisma non considerato)\r" });
    } else {
        doc.txt("ec, eq, ey applicati secondo la teoria sismica selezionata\r");
    }
    let (hf_s, qp_s) = (fmt_f(project.gf.Hfond as f64 * u0_f, u0_dig), fmt_f(inp0.q * u3_f, u3_dig));
    doc.txt(&if eng {
        format!("q': soil pressure at depth D ({} {} below foundation surface): {} {}\r", hf_s, u0_d, qp_s, u3_d)
    } else {
        format!("q': pressione litostatica alla profondità D ({} {} di imposta fondazione): {} {}\r", hf_s, u0_d, qp_s, u3_d)
    });
    doc.txt(if eng {
        "B', L': Effective dimensions of foundation (B'=B-2·Mx/N - L'=L-2·My/N)\r"
    } else {
        "B', L': Dimensioni efficaci della fondazione (B'=B-2·Mx/N - L'=L-2·My/N) (se B'>L' le due dimensioni vengono scambiate tra loro)\r"
    });
    doc.line1();

    // Verifiche a scorrimento
    doc.titolo(if eng { " Safety against sliding" } else { " Verifiche a scorrimento" });
    doc.para_style("\\tqr\\tx3969\\tx4535\\tqr\\tx9071");
    doc.txt(if eng { "H=sqrt(Vx²+V'y²) - sliding force\t\tR" } else { "H=radq(Vx²+V'y²) - forza di scorrimento\t\tR" });
    doc.sub("scorr");
    let gm = if project.gf.sisma == 0 { ctx.fattGst } else { ctx.fattGss };
    let ad = if project.gf.sisma == 0 { ctx.fattCst } else { ctx.fattCss };
    let (ff_s, gm_s, ad_s) = (fmt_f(ctx.fattF, 2), fmt_f(gm, 2), fmt_f(ad, 2));
    doc.txt(&if eng {
        format!("=N'·tan(b·j)/gm+a·c'·B'·L' - sliding resistance\rb={} - b·j: foundation-soil friction angle\rgm={} - safety partial factor\ra={} - cohesion reduction factor\r", ff_s, gm_s, ad_s)
    } else {
        format!("=N'·tan(b·j)/gm+a·c'·B'·L'  -  resistenza allo scorrimento\rb={}  -  b·j: angolo di attrito fondazione-terreno\rgm={}  -  fattore parziale di sicurezza applicato a tan(b·j)\ra={}  -  fattore riduttivo della coesione per ottenere l'adesione terreno-fondazione\r", ff_s, gm_s, ad_s)
    });
    doc.line1();
}

fn rgba(r: u8, g: u8, b: u8, a: u8) -> [u8; 4] {
    let mut c = [0_u8; 4];
    c[0]=r;c[1]=g;c[2]=b;c[3]=a;
    c
}

fn glyph_5x7(ch: char) -> [u8; 7] {
    match ch {
        '0' => [0x0E, 0x11, 0x13, 0x15, 0x19, 0x11, 0x0E],
        '1' => [0x04, 0x0C, 0x04, 0x04, 0x04, 0x04, 0x0E],
        '2' => [0x0E, 0x11, 0x01, 0x02, 0x04, 0x08, 0x1F],
        '3' => [0x1F, 0x02, 0x04, 0x02, 0x01, 0x11, 0x0E],
        '4' => [0x02, 0x06, 0x0A, 0x12, 0x1F, 0x02, 0x02],
        '5' => [0x1F, 0x10, 0x1E, 0x01, 0x01, 0x11, 0x0E],
        '6' => [0x06, 0x08, 0x10, 0x1E, 0x11, 0x11, 0x0E],
        '7' => [0x1F, 0x01, 0x02, 0x04, 0x08, 0x08, 0x08],
        '8' => [0x0E, 0x11, 0x11, 0x0E, 0x11, 0x11, 0x0E],
        '9' => [0x0E, 0x11, 0x11, 0x0F, 0x01, 0x02, 0x0C],
        '.' => [0x00, 0x00, 0x00, 0x00, 0x00, 0x0C, 0x0C],
        ',' => [0x00, 0x00, 0x00, 0x00, 0x04, 0x04, 0x08],
        '-' => [0x00, 0x00, 0x00, 0x1F, 0x00, 0x00, 0x00],
        '=' => [0x00, 0x00, 0x1F, 0x00, 0x1F, 0x00, 0x00],
        ':' => [0x00, 0x0C, 0x0C, 0x00, 0x0C, 0x0C, 0x00],
        '\'' => [0x04, 0x04, 0x08, 0x00, 0x00, 0x00, 0x00],
        'B' => [0x1E, 0x11, 0x11, 0x1E, 0x11, 0x11, 0x1E],
        'L' => [0x10, 0x10, 0x10, 0x10, 0x10, 0x10, 0x1F],
        'M' => [0x11, 0x1B, 0x15, 0x15, 0x11, 0x11, 0x11],
        'P' => [0x1E, 0x11, 0x11, 0x1E, 0x10, 0x10, 0x10],
        'V' => [0x11, 0x11, 0x11, 0x11, 0x11, 0x0A, 0x04],
        'X' => [0x11, 0x11, 0x0A, 0x04, 0x0A, 0x11, 0x11],
        'Y' => [0x11, 0x11, 0x0A, 0x04, 0x04, 0x04, 0x04],
        'a' => [0x00, 0x00, 0x0E, 0x01, 0x0F, 0x11, 0x0F],
        'b' => [0x10, 0x10, 0x16, 0x19, 0x11, 0x11, 0x1E],
        'c' => [0x00, 0x00, 0x0E, 0x10, 0x10, 0x11, 0x0E],
        'g' => [0x00, 0x00, 0x0F, 0x11, 0x0F, 0x01, 0x0E],
        'i' => [0x04, 0x00, 0x0C, 0x04, 0x04, 0x04, 0x0E],
        'l' => [0x0C, 0x04, 0x04, 0x04, 0x04, 0x04, 0x0E],
        'm' => [0x00, 0x00, 0x1A, 0x15, 0x15, 0x11, 0x11],
        'n' => [0x00, 0x00, 0x16, 0x19, 0x11, 0x11, 0x11],
        'o' => [0x00, 0x00, 0x0E, 0x11, 0x11, 0x11, 0x0E],
        'p' => [0x00, 0x00, 0x1E, 0x11, 0x1E, 0x10, 0x10],
        'x' => [0x00, 0x00, 0x11, 0x0A, 0x04, 0x0A, 0x11],
        'y' => [0x00, 0x00, 0x11, 0x11, 0x0F, 0x01, 0x0E],
        _ => [0; 7],
    }
}

struct RtfCanvas { w: u32, h: u32, img: image::RgbaImage }

impl RtfCanvas {
    fn new(w: u32, h: u32) -> Self {
        let mut img = image::RgbaImage::new(w, h);
        let bg = image::Rgba(rgba(250, 250, 250, 255));
        for p in img.pixels_mut() { *p = bg; }
        Self { w, h, img }
    }
    fn set_px(&mut self, x: i32, y: i32, c: [u8; 4]) {
        if x >= 0 && y >= 0 && (x as u32) < self.w && (y as u32) < self.h {
            self.img.put_pixel(x as u32, y as u32, image::Rgba(c));
        }
    }
    fn fill_rect(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, c: [u8; 4]) {
        for y in y0.min(y1)..=y0.max(y1) { for x in x0.min(x1)..=x0.max(x1) { self.set_px(x, y, c); } }
    }
    fn line(&mut self, mut x0: i32, mut y0: i32, x1: i32, y1: i32, c: [u8; 4], thick: i32) {
        let (dx, sx) = ((x1 - x0).abs(), if x0 < x1 { 1 } else { -1 });
        let (dy, sy) = (-(y1 - y0).abs(), if y0 < y1 { 1 } else { -1 });
        let mut err = dx + dy;
        loop {
            for ty in -(thick / 2)..=(thick / 2) { for tx in -(thick / 2)..=(thick / 2) { self.set_px(x0 + tx, y0 + ty, c); } }
            if x0 == x1 && y0 == y1 { break; }
            let e2 = 2 * err;
            if e2 >= dy { err += dy; x0 += sx; }
            if e2 <= dx { err += dx; y0 += sy; }
        }
    }
    fn rect_stroke(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, c: [u8; 4], thick: i32) {
        self.line(x0, y0, x1, y0, c, thick); self.line(x1, y0, x1, y1, c, thick);
        self.line(x1, y1, x0, y1, c, thick); self.line(x0, y1, x0, y0, c, thick);
    }
    fn circle_fill(&mut self, cx: i32, cy: i32, r: i32, c: [u8; 4]) {
        for dy in -r..=r { for dx in -r..=r { if dx * dx + dy * dy <= r * r { self.set_px(cx + dx, cy + dy, c); } } }
    }
    fn draw_text(&mut self, x: i32, y: i32, s: &str, c: [u8; 4]) {
        let mut cx = x;
        for ch in s.chars() {
            let g = glyph_5x7(ch);
            for (r, &bits) in g.iter().enumerate() {
                for col in 0..5 {
                    if (bits >> (4 - col)) & 1 == 1 { self.set_px(cx + col, y + r as i32, c); }
                }
            }
            cx += 6;
        }
    }
    fn draw_text_vert(&mut self, x: i32, y: i32, s: &str, c: [u8; 4]) {
        let mut cy = y;
        for ch in s.chars() {
            let g = glyph_5x7(ch);
            for (r, &bits) in g.iter().enumerate() {
                for col in 0..5 {
                    if (bits >> (4 - col)) & 1 == 1 { self.set_px(x + r as i32, cy - col, c); }
                }
            }
            cy -= 6;
        }
    }
    fn to_rtf_pict(&self) -> String {
        use image::ImageEncoder;
        let mut png_bytes = Vec::new();
        let _ = image::codecs::png::PngEncoder::new(&mut png_bytes)
            .write_image(self.img.as_raw(), self.w, self.h, image::ExtendedColorType::Rgba8);
        let mut hex = String::with_capacity(png_bytes.len() * 2);
        for b in &png_bytes { use std::fmt::Write; let _ = write!(&mut hex, "{:02x}", b); }
        format!("{{\\pict\\pngblip\\picw{}\\pich{}\\picwgoal{}\\pichgoal{} {}}}",
            self.w, self.h, self.w * 15, self.h * 15, hex)
    }
}

fn render_stratigrafia_rtf(project: &CaliffoProject, sup_rigate: bool) -> String {
    let (w, h) = (356_i32, 215_i32);
    let mut c = RtfCanvas::new(w as u32, h as u32);
    let (fl, _, digl) = (project.unita[0].fattU as f64, &project.unita[0].descr, project.unita[0].digit.max(0) as usize);
    let (brown, red, grey, black, gray) = (rgba(139, 69, 19, 255), rgba(210, 40, 40, 255), rgba(190, 190, 190, 255), rgba(0, 0, 0, 255), rgba(128, 128, 128, 255));
    let y_pc = 34_i32;
    let (mut total_h, mut n_str) = (0.0_f32, 0_usize);
    for i in 0..5 { if project.gf.str.h[i] > 0.0 { total_h += project.gf.str.h[i] / 100.0; n_str = i + 1; } }
    if total_h < 0.5 { total_h = 6.0; n_str = 1; }
    let avail_h = (h - y_pc - 8) as f32;
    let scale = (avail_h / total_h).min(36.0);
    let terr_h = ((total_h * scale).min(avail_h)).round() as i32;

    let mut cur_y = y_pc;
    for i in 0..n_str {
        let h_m = project.gf.str.h[i] / 100.0;
        if h_m <= 0.0 { continue; }
        let sh = ((h_m * scale).round() as i32).min(y_pc + terr_h - cur_y);
        let shade = rgba(240 - (i as u8) * 10, 206 - (i as u8) * 10, 200 - (i as u8) * 10, 255);
        c.fill_rect(6, cur_y, w - 6, cur_y + sh, shade);
        c.rect_stroke(6, cur_y, w - 6, cur_y + sh, brown, 1);
        c.draw_text(10, cur_y + sh - 10, &format!("{}", i + 1), black);
        cur_y += sh;
    }
    c.line(6, y_pc, w - 6, y_pc, brown, 2);

    let b_px = (((project.gf.Bfond / 100.0) * scale).round() as i32).max(16);
    let d_px = (((project.gf.Hfond / 100.0) * scale).round() as i32).max(6);
    let fx = 26_i32;
    let base_y = y_pc + d_px;
    c.fill_rect(fx, y_pc, fx + b_px, base_y, grey);
    c.rect_stroke(fx, y_pc, fx + b_px, base_y, black, 2);

    let fcx = fx + b_px / 2;
    for dy in 0..11 { c.line(fcx - dy, y_pc - 2 - dy, fcx + dy, y_pc - 2 - dy, red, 1); }
    c.line(fcx - 10, y_pc - 12, fcx + 10, y_pc - 12, black, 1);
    c.line(fcx - 10, y_pc - 12, fcx, y_pc - 1, black, 1);
    c.line(fcx + 10, y_pc - 12, fcx, y_pc - 1, black, 1);
    c.draw_text((fcx - 42).max(6), y_pc - 22, "Piano campagna", black);

    let soll_ref = match project.gf.sisma { 1 => &project.soll_si, 2 => &project.soll_sg, _ => &project.soll_st };
    let mut w_tmp = Vec::new();
    let inp0 = riempi_input(&project.gf, soll_ref, 0, project.gf.teoria, &project.m, &mut w_tmp);
    let fi = inp0.fi.clamp(0.0, 45.0_f64.to_radians());
    let psi_a = if project.gf.teoria == 0 { (fi as f32).max(0.08) } else { (std::f64::consts::FRAC_PI_4 + fi / 2.0) as f32 };
    let psi_p = (std::f64::consts::FRAC_PI_4 - fi / 2.0) as f32;
    let tip_x = fcx;
    let tip_y = base_y + ((b_px as f32 / 2.0) * psi_a.tan()).round() as i32;
    let k_tan = fi.tan() as f32;
    let r0 = ((b_px as f32) / (2.0 * psi_a.cos())).max(2.0);
    let theta_tot = (std::f32::consts::PI - psi_a - psi_p).max(0.2);

    let mut poly: Vec<(i32, i32)> = Vec::with_capacity(22);
    poly.push((fx, base_y));
    poly.push((tip_x, tip_y));
    let mut prev = (tip_x, tip_y);
    for s in 1..=16 {
        let ang = ((s as f32) / 16.0) * theta_tot;
        let r = r0 * (ang * k_tan).exp();
        let phi_ang = psi_a + ang;
        let pt = ((fx + b_px) - (r * phi_ang.cos()).round() as i32, base_y + (r * phi_ang.sin()).round() as i32);
        poly.push(pt);
        prev = pt;
    }
    let dy_out = (prev.1 - base_y).max(0) as f32;
    let dx_out = (dy_out / psi_p.tan().max(0.2)).round() as i32;
    let p_out_x = (prev.0 + dx_out).min(w - 14);
    poly.push((p_out_x, base_y));
    poly.push((fx + b_px, base_y));

    let surf_col = if sup_rigate { rgba(175, 35, 35, 255) } else { gray };
    if sup_rigate {
        // Campitura rigata diagonale (x + y = const) dentro il poligono della superficie di rottura
        let min_x = poly.iter().map(|p| p.0).min().unwrap_or(fx);
        let max_x = poly.iter().map(|p| p.0).max().unwrap_or(p_out_x);
        let min_y = base_y;
        let max_y = poly.iter().map(|p| p.1).max().unwrap_or(tip_y);
        let step = 5_i32;
        let mut s_diag = min_x + min_y;
        while s_diag <= max_x + max_y {
            let mut xs = Vec::new();
            for idx_e in 0..poly.len() {
                let (x1, y1) = poly[idx_e];
                let (x2, y2) = poly[(idx_e + 1) % poly.len()];
                let d1 = x1 + y1 - s_diag;
                let d2 = x2 + y2 - s_diag;
                if (d1 <= 0 && d2 > 0) || (d2 <= 0 && d1 > 0) {
                    let t = (-d1 as f32) / ((d2 - d1) as f32);
                    let xi = (x1 as f32 + t * ((x2 - x1) as f32)).round() as i32;
                    xs.push(xi);
                }
            }
            xs.sort_unstable();
            let mut p_idx = 0;
            while p_idx + 1 < xs.len() {
                let xa = xs[p_idx];
                let xb = xs[p_idx + 1];
                if xb > xa {
                    c.line(xa, s_diag - xa, xb, s_diag - xb, surf_col, 1);
                }
                p_idx += 2;
            }
            s_diag += step;
        }
    }
    for idx_e in 0..poly.len() {
        let p1 = poly[idx_e];
        let p2 = poly[(idx_e + 1) % poly.len()];
        c.line(p1.0, p1.1, p2.0, p2.1, surf_col, if sup_rigate { 2 } else { 1 });
    }

    let yb = base_y + 15;
    c.line(fx, yb, fx + b_px, yb, black, 1);
    c.line(fx, yb - 4, fx, yb + 4, black, 1); c.line(fx + 3, yb - 3, fx - 3, yb + 3, black, 1);
    c.line(fx + b_px, yb - 4, fx + b_px, yb + 4, black, 1); c.line(fx + b_px + 3, yb - 3, fx + b_px - 3, yb + 3, black, 1);
    c.draw_text(fcx - 10, yb - 9, &format!("{:.*}", digl, (project.gf.Bfond as f64) * fl), black);

    let xd = fx + b_px + 22;
    c.line(xd, y_pc, xd, base_y, black, 1);
    c.line(xd - 4, y_pc, xd + 4, y_pc, black, 1); c.line(xd + 3, y_pc - 3, xd - 3, y_pc + 3, black, 1);
    c.line(xd - 4, base_y, xd + 4, base_y, black, 1); c.line(xd + 3, base_y - 3, xd - 3, base_y + 3, black, 1);
    c.draw_text_vert(xd - 9, y_pc + d_px / 2 + 10, &format!("{:.*}", digl, (project.gf.Hfond as f64) * fl), black);

    let xt = w - 14;
    c.line(xt, y_pc, xt, y_pc + terr_h, black, 1);
    c.line(xt - 4, y_pc, xt + 4, y_pc, black, 1); c.line(xt + 3, y_pc - 3, xt - 3, y_pc + 3, black, 1);
    c.line(xt - 4, y_pc + terr_h, xt + 4, y_pc + terr_h, black, 1); c.line(xt + 3, y_pc + terr_h - 3, xt - 3, y_pc + terr_h + 3, black, 1);
    c.draw_text_vert(xt - 9, y_pc + terr_h / 2 + 10, &format!("{:.*}", digl, (total_h as f64 * 100.0) * fl), black);
    c.to_rtf_pict()
}

fn render_pianta_rtf(project: &CaliffoProject, inp: &QLimiteInput) -> String {
    let (w, h) = (356_i32, 215_i32);
    let mut c = RtfCanvas::new(w as u32, h as u32);
    let (fl, _, digl) = (project.unita[0].fattU as f64, &project.unita[0].descr, project.unita[0].digit.max(0) as usize);
    let (cx, cy) = (w / 2, h / 2 + 4);
    let (b_m, l_m) = (project.gf.Bfond / 100.0, project.gf.Lfond / 100.0);
    let sc = ((w as f32 - 140.0) / l_m.max(0.2)).min((h as f32 - 90.0) / b_m.max(0.2)).clamp(15.0, 85.0);
    let (b_px, l_px) = ((b_m * sc).round() as i32, (l_m * sc).round() as i32);
    let (rl, rr, rt, rb) = (cx - l_px / 2, cx + l_px / 2, cy - b_px / 2, cy + b_px / 2);
    let (green, brown, black) = (rgba(0, 128, 0, 255), rgba(139, 69, 19, 255), rgba(0, 0, 0, 255));

    c.fill_rect(rl, rt, rr, rb, rgba(192, 192, 192, 255));
    let (be_px, le_px) = ((((inp.Be as f32) / 100.0) * sc).round() as i32, (((inp.Le as f32) / 100.0) * sc).round() as i32);
    c.fill_rect(cx - le_px / 2, cy - be_px / 2, cx + le_px / 2, cy + be_px / 2, rgba(240, 206, 200, 255));
    c.rect_stroke(cx - le_px / 2, cy - be_px / 2, cx + le_px / 2, cy + be_px / 2, brown, 2);
    c.rect_stroke(rl, rt, rr, rb, black, 1);
    c.circle_fill(cx, cy, 3, brown);

    let mut x = 8; while x < w - 8 { c.line(x, cy, (x + 4).min(w - 8), cy, black, 1); x += 8; }
    let mut y = 8; while y < h - 8 { c.line(cx, y, cx, (y + 4).min(h - 8), black, 1); y += 8; }

    c.draw_text(rl + 3, cy - 9, "B", black);
    c.draw_text(cx + le_px / 2 - 12, cy - 9, "B'", black);
    c.draw_text(cx + 3, cy - be_px / 2 + 2, "L'", black);
    c.draw_text(cx + 3, rb - 9, "L", black);

    let yl = rt - 14;
    c.line(rl, yl, rr, yl, black, 1);
    c.line(rl, yl - 4, rl, yl + 4, black, 1); c.line(rl + 3, yl - 3, rl - 3, yl + 3, black, 1);
    c.line(rr, yl - 4, rr, yl + 4, black, 1); c.line(rr + 3, yl - 3, rr - 3, yl + 3, black, 1);
    c.draw_text(cx - 10, yl - 9, &format!("{:.*}", digl, (project.gf.Lfond as f64) * fl), black);

    let xb = rr + 16;
    c.line(xb, rt, xb, rb, black, 1);
    c.line(xb - 4, rt, xb + 4, rt, black, 1); c.line(xb + 3, rt - 3, xb - 3, rt + 3, black, 1);
    c.line(xb - 4, rb, xb + 4, rb, black, 1); c.line(xb + 3, rb - 3, xb - 3, rb + 3, black, 1);
    c.draw_text_vert(xb - 9, cy + 10, &format!("{:.*}", digl, (project.gf.Bfond as f64) * fl), black);

    let vx_y = 28;
    c.draw_text(cx - 56, vx_y - 3, "Vx=Vl", green);
    c.line(cx - 18, vx_y, cx + 18, vx_y, green, 1);
    c.line(cx + 18, vx_y, cx + 12, vx_y - 4, green, 1);
    c.line(cx + 18, vx_y, cx + 12, vx_y + 4, green, 1);
    c.draw_text(cx - 10, 8, "Y", green);
    c.draw_text(cx + 26, 10, "My=Ml", green);

    let vy_x = w - 28;
    c.line(vy_x, cy - 16, vy_x, cy + 16, green, 1);
    c.line(vy_x, cy - 16, vy_x - 4, cy - 10, green, 1);
    c.line(vy_x, cy - 16, vy_x + 4, cy - 10, green, 1);
    c.draw_text(w - 36, cy - 30, "Mx=Mb", green);
    c.draw_text(w - 36, cy + 24, "Vy=Vb", green);
    c.draw_text(w - 14, cy + 3, "X", green);
    c.to_rtf_pict()
}

pub fn rtf_to_html_stampa(rtf: &str) -> String {
    let map_sym = |c: char| match c {
        'f' | 'j' => 'φ', 'g' => 'γ', 'd' => 'δ', 'b' => 'β',
        'y' => 'ψ', 'p' => 'π', 'D' => 'Δ', 's' => 'σ', 't' => 'τ',
        'a' => 'α', 'e' => 'ε', 'l' => 'λ', 'm' => 'μ', 'r' => 'ρ',
        'w' => 'ω', 'S' => 'Σ', 'W' => 'Ω', other => other,
    };
    let hesc = |s: &str| s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");

    fn hex_to_base64(hex: &str) -> String {
        const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
        let mut bytes = Vec::with_capacity(hex.len() / 2);
        let mut hi: Option<u8> = None;
        for b in hex.bytes() {
            let v = match b {
                b'0'..=b'9' => b - b'0',
                b'a'..=b'f' => b - b'a' + 10,
                b'A'..=b'F' => b - b'A' + 10,
                _ => continue,
            };
            if let Some(h) = hi {
                bytes.push((h << 4) | v);
                hi = None;
            } else {
                hi = Some(v);
            }
        }
        let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
        for chunk in bytes.chunks(3) {
            let b0 = chunk[0] as usize;
            let b1 = if chunk.len() > 1 { chunk[1] as usize } else { 0 };
            let b2 = if chunk.len() > 2 { chunk[2] as usize } else { 0 };
            out.push(B64[b0 >> 2] as char);
            out.push(B64[((b0 & 0x03) << 4) | (b1 >> 4)] as char);
            out.push(if chunk.len() > 1 { B64[((b1 & 0x0f) << 2) | (b2 >> 6)] as char } else { '=' });
            out.push(if chunk.len() > 2 { B64[b2 & 0x3f] as char } else { '=' });
        }
        out
    }

    let mut header_txt = String::from("CALIFFO - Stampa generale -");
    if let Some(hpos) = rtf.find("{\\header\\pard\\plain\\f0\\fs16 ") {
        let rest = &rtf[hpos + 26..];
        if let Some(end) = rest.find("\\par}") {
            header_txt = rest[..end].to_string();
        }
    }

    let body_start = if let Some(fpos) = rtf.find("NUMPAGES}}}}\\par}\n") {
        fpos + "NUMPAGES}}}}\\par}\n".len()
    } else {
        rtf.find("\\pard\\plain").unwrap_or(0)
    };
    let mut body = rtf[body_start..].to_string();
    if body.ends_with("\\par}") {
        body.truncate(body.len() - 5);
    }

    let mut decoded = String::with_capacity(body.len());
    let chars: Vec<char> = body.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '\\' && i + 1 < chars.len() && chars[i + 1] == 'u' {
            let mut j = i + 2;
            if j < chars.len() && chars[j] == '-' { j += 1; }
            let st = j;
            while j < chars.len() && chars[j].is_ascii_digit() { j += 1; }
            if j > st && j < chars.len() && chars[j] == '?' {
                if let Ok(code) = body[i + 2..j].parse::<i32>() {
                    let u = if code < 0 { (code + 65536) as u32 } else { code as u32 };
                    if let Some(ch) = char::from_u32(u) {
                        decoded.push(ch);
                        i = j + 1;
                        continue;
                    }
                }
            }
        }
        decoded.push(chars[i]);
        i += 1;
    }

    let mut html_body = String::new();
    for raw_line in decoded.lines() {
        if raw_line.contains("\\pict\\pngblip") {
            if let Some(ppos) = raw_line.find("\\pngblip") {
                let after = &raw_line[ppos + 8..];
                if let Some(sp) = after.find(' ') {
                    let hex_part = after[sp + 1..].trim_end_matches("}\\par").trim_end_matches('}');
                    let b64 = hex_to_base64(hex_part);
                    if !b64.is_empty() {
                        html_body.push_str(&format!("<div style='text-align:center;margin:6px 0'><img src='data:image/png;base64,{}' style='max-width:95%;height:auto'></div>\n", b64));
                    }
                }
            }
            continue;
        }
        if raw_line.contains("\\brdrb\\brdrs") {
            html_body.push_str("<hr style='border:none;border-top:1px solid #888;margin:5px 0'>\n");
            continue;
        }
        let is_title = raw_line.contains("\\cbpat1\\f1");
        let is_page = raw_line.contains("\\page");
        let mut line = raw_line.to_string();
        if line.starts_with("\\pard\\plain") {
            if let Some(sp) = line.find(' ') { line = line[sp + 1..].to_string(); }
        }
        line = line.replace("\\par\\page\\pard\\plain\\f0\\fs16 ", "")
            .replace("\\cf3\\par", "").replace("\\par", "")
            .replace("\\tab ", "&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;");

        let mut out = String::new();
        let mut k = 0;
        while k < line.len() {
            let rem = &line[k..];
            if let Some((tag_open, tag_close, off, sym)) = [
                ("{\\b\\sub ", "</b></sub>", 8, false),
                ("{\\b ", "</b>", 4, false),
                ("{\\sub ", "</sub>", 6, false),
                ("{\\super ", "</sup>", 8, false),
                ("{\\f2\\sub ", "</sub>", 9, true),
                ("{\\f2\\super ", "</sup>", 11, true),
                ("{\\f2 ", "", 5, true),
            ].iter().find_map(|&(p, cl, o, s)| rem.starts_with(p).then_some((p.replace("{\\b\\sub ", "<b><sub>").replace("{\\b ", "<b>").replace("{\\sub ", "<sub>").replace("{\\super ", "<sup>").replace("{\\f2\\sub ", "<sub>").replace("{\\f2\\super ", "<sup>").replace("{\\f2 ", ""), cl, o, s))) {
                if let Some(end) = rem[off..].find('}') {
                    let inner: String = if sym { rem[off..off + end].chars().map(map_sym).collect() } else { rem[off..off + end].to_string() };
                    out.push_str(&format!("{}{}{}", tag_open, hesc(&inner), tag_close));
                    k += off + end + 1;
                    continue;
                }
            }
            // Copia il prossimo carattere letterale; se il residuo è vuoto esce dal ciclo
            match rem.chars().next() {
                Some(ch) => {
                    out.push_str(&hesc(&ch.to_string()));
                    k += ch.len_utf8();
                }
                None => break,
            }
        }
        if is_page { html_body.push_str("<div style='page-break-before:always'></div>\n"); }
        else if is_title { html_body.push_str(&format!("<div style='background:#808080;color:#fff;font-weight:bold;padding:3px 6px;margin:8px 0 4px 0;-webkit-print-color-adjust:exact;print-color-adjust:exact'>{}</div>\n", out)); }
        else { html_body.push_str(&format!("<div style='white-space:pre-wrap;margin:1px 0'>{}</div>\n", out)); }
    }
    format!("<!DOCTYPE html><html><head><meta charset='utf-8'><style>@page{{size:A4 portrait;margin:16mm 15mm}}body{{font-family:Arial,sans-serif;font-size:8.5pt;line-height:1.32}}.hdr{{font-size:8pt;color:#444;border-bottom:1px solid #999;padding-bottom:3px;margin-bottom:8px}}</style></head><body><div class='hdr'>{}</div>{}</body></html>", hesc(&header_txt), html_body)
}
