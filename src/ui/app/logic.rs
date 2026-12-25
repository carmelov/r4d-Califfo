use super::*;

impl CaliffoApp {
    pub(super) fn is_any_modal_open(&self) -> bool {
        self.show_avvisi_window || self.show_bowles_window || self.show_mayne_poulos_window || self.show_bulbo_window || self.show_consolidazione_window || self.show_skempton_window || self.show_schmertmann_window || self.show_carichi_window || self.show_cedimenti_window || self.show_confronto_window || self.show_dati_fond_window || self.show_dati_sismici || self.show_fox_window || self.show_funzione_ny_window || self.show_generica_window || self.show_help_window || self.show_info_window || self.updater.show_dialog || self.show_language_window || self.show_magagna_parametri || self.show_manuale_g_window || self.show_param_terreno_window || self.show_parametri_window || self.show_preferenze_window || self.show_simbologia_window || self.show_sisma_window || self.show_stampa_window || self.show_superficie_rottura_window || self.show_tabella_combinazioni_window || self.show_unita_window
    }

    pub fn new() -> Self {
        // Apre il file e se esiste carica in memoria tutte le stringhe in esso contenute
        // Crea un StreamWriter da FileStream
        let mut proj = CaliffoProject::default();
        // Comincia a scrivere i risultati nelle apposite caselle
        // Imposta la casella delle unità di volume
        // Imposta la casella delle unità di tensione
        // Imposta la casella delle unità di momento
        // Imposta la casella delle unità di forza
        // Imposta la casella delle unità di lunghezza
        // Imposta il fattore delle unità di volume
        // Imposta il fattore delle unità di tensione
        // Imposta il fattore delle unità di momento
        // Imposta il fattore delle unità di forza
        // Aggiusta i fattori di conversione delle unità di misura se non sono proprio
        // corretti, per problemi di precisione numerica
        // Comincia con il fattore delle unità di lunghezza
        // Carica unità di misura
        if proj.unita[0].descr.is_empty() || proj.unita[0].fattU <= 0.0 {
            // Ed infine il carico limite
            // Scrive dimensioni 'centrate' della fondazione
            // B' ed L'
            // E stampa i relativi dati
            // Inizializza le unità di misura in modo che se non esiste il file di configurazione....
            proj.unita[0] = crate::models::UnitaMisura { fattU: 0.01, descr: "m".into(), digit: 2 };
            proj.unita[1] = crate::models::UnitaMisura { fattU: 0.01, descr: "kN".into(), digit: 2 };
            proj.unita[2] = crate::models::UnitaMisura { fattU: 0.0001, descr: "kN·m".into(), digit: 2 };
            proj.unita[3] = crate::models::UnitaMisura { fattU: 100.0, descr: "kPa".into(), digit: 2 };
            proj.unita[4] = crate::models::UnitaMisura { fattU: 10000.0, descr: "kN/m³".into(), digit: 2 };
        }
        let unita_state = UnitaMisuraState::from_unita(&proj.unita);
        // Disegna l'ipotetica superficie di rottura sotto la fondazione
        let sel_th = proj.gf.teoria as usize;
        // Carica i parametri di normativa
        proj.m[0].mtanfi = 1.00;
        proj.m[1].mtanfi = 1.25;
        proj.m[0].mcpk = 1.00;
        proj.m[1].mcpk = 1.25;
        proj.m[0].mcuk = 1.00;
        proj.m[1].mcuk = 1.40;
        proj.m[0].My = 1.00;
        proj.m[1].My = 1.00;

        proj.r[0].R1 = 1.0;
        proj.r[0].R2 = 1.8;
        proj.r[0].R3 = 2.3;
        proj.r[1].R1 = 1.0;
        proj.r[1].R2 = 1.1;
        proj.r[1].R3 = 1.1;

        Self {
            project: proj, selected_theory: sel_th, qult_result: 0.0,
            nc_val: 0.0, nq_val: 0.0, ny_val: 0.0,
            sc_val: 1.0, sq_val: 1.0, sy_val: 1.0,
            dc_val: 1.0, dq_val: 1.0, dy_val: 1.0,
            ic_val: 1.0, iq_val: 1.0, iy_val: 1.0,
            bc_val: 1.0, bq_val: 1.0, by_val: 1.0,
            gc_val: 1.0, gq_val: 1.0, gy_val: 1.0,
            pc_val: 1.0, pq_val: 1.0, py_val: 1.0,
            eq_gamma2: 0.0, eq_fi: 0.0, eq_C: 0.0, eq_Eed: 0.0, eq_Dr: 0.0, eq_sigma: 0.0,
            ec_val: 1.0, eq_val: 1.0, ey_val: 1.0,
            rscorr_result: 0.0, inp_N: 0.0, inp_Vx: 0.0, inp_Vy: 0.0, inp_Be: 0.0, inp_Le: 0.0,
            be_val: 1.0, le_val: 2.0, qp_val: 9.0,
            min_qult_comb: 0, min_qult_val: 0.0, min_qult_tot: 0.0, min_qult_fs: f64::INFINITY,
            min_scorr_comb: 0, min_scorr_res: 0.0, min_scorr_fs: f64::INFINITY,
            dirty: true, current_comb: 0, warnings: Vec::new(), current_file: String::new(),
            recent_files: Vec::new(), sismiche_attive: false, show_dati_sismici: false,
            show_carichi_window: false, carichi_mode: 0, show_superficie_rottura_window: false,
            show_unita_window: false, show_info_window: false,
            show_stampa_window: false,
            show_avvisi_window: false,
            show_simbologia_window: false,
            // Prima azzera l'intera tabella
            avvisi_dialog: AvvisiDialog::default(),
            // FINESTRA DI STAMPA //
            stampa_dialog: StampaDialog::default(), status_msg: String::new(),
            // Salva solltrsisma - non soll trasv=1 - considera soll trasv=0
            // Salva profBH - fattori di profondità in Brinch Hansen con dim vere=1 dim efficaci 0
            // Salva prof - fattori di profondità si=1 no=0
            prof: false, ffvesic: false, solltrsisma: false, active_canvas_tab: 0,
            surface_of_failure: None,
            unita_dialog_state: unita_state,
            soll_dialog_state: SollecitazioniDialogState::default(),
            show_parametri_window: false,
            // Riempie tabella con parametri M
            parametri_dialog: ParametriDialog::default(),
            show_magagna_parametri: false,
            confronto_dialog: ConfrontoDialog::default(),
            show_confronto_window: false,
            show_preferenze_window: false,
            utente_dialog: UtenteDialog::default(),
            // Visualizza i dati dello strato equivalente in tabella
            // Prepara i dati per calcolare Ir e Ir_crit
            // Per prima cosa determinare inp.multb
            profmultb: false,
            calc_ctx: CalcContext::default(),
            show_cedimenti_window: false,
            // Riempie la casella di scelta delle combinazioni
            cedimenti_dialog: CedimentiDialog::default(),
            show_fox_window: false,
            fox_dialog: CedimentiFoxDialog::default(),
            show_bowles_window: false,
            // Inserisce le dimensioni scelte nelle label
            // Inizializza B ed L
            bowles_dialog: CedimentiBowlesDialog::default(),
            show_mayne_poulos_window: false,
            mayne_poulos_dialog: CedimentiMaynePoulosDialog::default(),
            show_bulbo_window: false,
            bulbo_dialog: BulboTensioniDialog::default(),
            show_consolidazione_window: false,
            show_skempton_window: false,
            show_schmertmann_window: false,
            schmertmann_dialog: crate::ui::schmertmann::SchmertmannDialog::default(),
            skempton_dialog: crate::ui::skempton_bjerrum::SkemptonBjerrumDialog::default(),
            consolidazione_dialog: ConsolidazioneDialog::default(),
            show_sisma_window: false,
            // FINESTRA DATI SISMICI //
            sisma_dialog: SismaDM2008Dialog::default(),
            show_generica_window: false, 
            generica_dialog: GenericaDialog::default(),
            show_funzione_ny_window: false,
            show_manuale_g_window: false,
            show_param_terreno_window: false,
            // Unità di misura
            // Valori iniziali di calcolo
            // Descrizione grandezze
            // Intestazioni tabella
            param_terreno_dialog: ParamTerrenoDialog::default(),
            // Se è attivo il segno di spunta inserisce i valori precedentemente manipolati
            manuale_g_dialog: ManualeGDialog::default(),
            funzione_ny_dialog: FunzioneNyDialog::default(),
            ny_points: crate::ui::funzione_ny::default_terzaghi_ny(),
            show_language_window: false,
            show_help_window: false,
            updater: crate::updater::UpdaterState::default(),
            help_dialog: crate::ui::help::HelpDialog::default(),
            show_dati_fond_window: false,
            dati_fond_dialog: crate::ui::dati_fond::DatiFondDialog::default(),
            // Linguautente1Click nei files in cpp era chiamato Colri1Click
            language_dialog: LanguageDialog::default(),
            translator: Translator::default(),
            ui_zoom: 1.0,
            cedimenti_stato_inizializzato: false,
            show_tabella_combinazioni_window: false,
            tabella_combinazioni_dialog: crate::ui::tabella_combinazioni::TabellaCombinazioniDialog::default(),
            applied_zoom: 0.0,
            applied_title: String::new(),
            export_rx: None,
            export_ctx: None,

        }
         
    }

    pub(crate) fn get_u(&self, idx: usize) -> (f64, String, usize) {
        let u = &self.project.unita[idx];
        let def = match idx {
            0 => (0.01, "m", 2),
            1 => (0.01, "kN", 2),
            2 => (0.0001, "kN·m", 2),
            3 => (100.0, "kPa", 2),
            _ => (10000.0, "kN/m³", 2),
        };
        if u.descr.is_empty() || u.fattU <= 0.0 { (def.0, def.1.into(), def.2) }
        else { (u.fattU as f64, u.descr.clone(), u.digit.max(0) as usize) }
    }

    pub(crate) fn fmt_u(&self, val_int: f64, idx: usize) -> String {
        let (f, _, d) = self.get_u(idx);
        // Stampa dati relativi al punto in alto a destra
        // Stampa dati relativi al punto in basso a destra
        // Stampa dati relativi al punto in alto a sinistra
        // Stampa dati relativi al punto in basso a sinistra
        // Fattori generali Ac
        // Eventuali fattori di punzonamento pc
        // Seleziona il file corretto in funzione della lingua scelta dall'Utente
        // Memorizza sul file di impostazioni CLF-param.clx le unità scelte
        format!("{:.*}", d, val_int * f).replace('.', ",")
    }

    pub(super) fn ruota_fondazione_90(&mut self) {
        // definisce scala disegno
        std::mem::swap(&mut self.project.gf.Bfond, &mut self.project.gf.Lfond);
        for k in 0..self.project.soll_st.N.len() {
            std::mem::swap(&mut self.project.soll_st.Mx[k], &mut self.project.soll_st.My[k]);
            std::mem::swap(&mut self.project.soll_st.Vx[k], &mut self.project.soll_st.Vy[k]);
        }
        for k in 0..self.project.soll_si.N.len() {
            std::mem::swap(&mut self.project.soll_si.Mx[k], &mut self.project.soll_si.My[k]);
            std::mem::swap(&mut self.project.soll_si.Vx[k], &mut self.project.soll_si.Vy[k]);
        }
        self.dirty = true;
    }

    pub(super) fn sync_ny_tables_to_ctx(&mut self) {
        let to_pd = |pts: &[(f32, f32)]| -> crate::models::PuntiDiagramma {
            let mut pd = crate::models::PuntiDiagramma::default();
            let n = pts.len().min(100);
            pd.numpunti = n as i32;
            for i in 0..n {
                pd.asc[i] = pts[i].0;
                pd.ord[i] = pts[i].1;
            }
            pd
        };
        if !self.project.ny_terzaghi.is_empty() {
            self.ny_points = self.project.ny_terzaghi.clone();
            self.calc_ctx.ny1grado = to_pd(&self.project.ny_terzaghi);
        } else {
            self.calc_ctx.ny1grado = crate::math_engine::ny1grado_default();
        }
        if !self.project.ny_martin.is_empty() {
            self.calc_ctx.nymrt = to_pd(&self.project.ny_martin);
        } else {
            self.calc_ctx.nymrt = crate::math_engine::nymrt_default();
        }
        if !self.project.ny_kumbhojkar.is_empty() {
            self.calc_ctx.nykbj = to_pd(&self.project.ny_kumbhojkar);
        } else {
            self.calc_ctx.nykbj = crate::math_engine::nykbj_default();
        }
    }

    pub(super) fn sync_cedimenti_to_project(&mut self) {
        let mut cs = crate::models::CedimentiStatoSalvato::default();
        cs.presente = true;
        cs.ed_numcomb = self.cedimenti_dialog.numcomb;
        cs.ed_step_h_cm = self.cedimenti_dialog.step_h_cm;
        cs.ed_perc_incr = self.cedimenti_dialog.perc_incr;
        cs.ed_criterio = self.cedimenti_dialog.criterio;
        cs.ed_usa_elastico = self.cedimenti_dialog.usa_elastico;
        cs.ed_riduzione_3d = self.cedimenti_dialog.riduzione_3d;
        cs.fox_numcomb = self.fox_dialog.numcomb; cs.fox_ocr = self.fox_dialog.ocr; cs.fox_fi = self.fox_dialog.fi;
        cs.fox_a = self.fox_dialog.a; cs.fox_k0 = self.fox_dialog.k0; cs.fox_v = self.fox_dialog.v;
        cs.fox_eed = self.fox_dialog.eed; cs.fox_es = self.fox_dialog.es; cs.fox_b1 = self.fox_dialog.b1;
        cs.fox_l1 = self.fox_dialog.l1; cs.fox_reag = self.fox_dialog.reag;
        cs.fox_qpress_meno_lito = self.fox_dialog.qpress_meno_lito; cs.fox_fond_rig = self.fox_dialog.fond_rig;
        cs.bow_numcomb = self.bowles_dialog.numcomb; cs.bow_ocr = self.bowles_dialog.ocr; cs.bow_fi = self.bowles_dialog.fi;
        cs.bow_a = self.bowles_dialog.a; cs.bow_k0 = self.bowles_dialog.k0; cs.bow_v = self.bowles_dialog.v;
        cs.bow_eed = self.bowles_dialog.eed; cs.bow_es = self.bowles_dialog.es; cs.bow_h1 = self.bowles_dialog.h1;
        cs.bow_h_str_c = self.bowles_dialog.h_str_c; cs.bow_ocr2 = self.bowles_dialog.ocr2; cs.bow_fi2 = self.bowles_dialog.fi2;
        cs.bow_a2 = self.bowles_dialog.a2; cs.bow_k02 = self.bowles_dialog.k02; cs.bow_v2 = self.bowles_dialog.v2;
        cs.bow_eed2 = self.bowles_dialog.eed2; cs.bow_es2 = self.bowles_dialog.es2; cs.bow_h2 = self.bowles_dialog.h2;
        cs.bow_b1 = self.bowles_dialog.b1; cs.bow_l1 = self.bowles_dialog.l1; cs.bow_reag = self.bowles_dialog.reag;
        cs.bow_qpress_meno_lito = self.bowles_dialog.qpress_meno_lito; cs.bow_fond_rig = self.bowles_dialog.fond_rig;
        cs.mp_numcomb = self.mayne_poulos_dialog.numcomb; cs.mp_ocr = self.mayne_poulos_dialog.ocr; cs.mp_fi = self.mayne_poulos_dialog.fi;
        cs.mp_a = self.mayne_poulos_dialog.a; cs.mp_k0 = self.mayne_poulos_dialog.k0; cs.mp_v = self.mayne_poulos_dialog.v;
        cs.mp_eed = self.mayne_poulos_dialog.eed; cs.mp_e0 = self.mayne_poulos_dialog.e0; cs.mp_k_grad = self.mayne_poulos_dialog.k_grad;
        cs.mp_h_strato = self.mayne_poulos_dialog.h_strato; cs.mp_strato_rigido = self.mayne_poulos_dialog.strato_rigido;
        cs.mp_rigidezza_mode = self.mayne_poulos_dialog.rigidezza_mode; cs.mp_e_fond = self.mayne_poulos_dialog.e_fond;
        cs.mp_t_fond = self.mayne_poulos_dialog.t_fond; cs.mp_b1 = self.mayne_poulos_dialog.b1; cs.mp_l1 = self.mayne_poulos_dialog.l1;
        cs.mp_reag = self.mayne_poulos_dialog.reag; cs.mp_qpress_meno_lito = self.mayne_poulos_dialog.qpress_meno_lito;
        cs.bulbo_numcomb = self.bulbo_dialog.numcomb; cs.bulbo_modello_piano_trap = self.bulbo_dialog.modello_piano_trap;
        cs.bulbo_vista_pianta = self.bulbo_dialog.vista_pianta; cs.bulbo_sezione_lungo_l = self.bulbo_dialog.sezione_lungo_l;
        cs.bulbo_reag = self.bulbo_dialog.reag; cs.bulbo_qpress_meno_lito = self.bulbo_dialog.qpress_meno_lito;
        cs.bulbo_mostra_isobare = self.bulbo_dialog.mostra_isobare; cs.bulbo_mostra_mappa_colori = self.bulbo_dialog.mostra_mappa_colori;
        cs.bulbo_mostra_strati = self.bulbo_dialog.mostra_strati; cs.bulbo_n_livelli = self.bulbo_dialog.n_livelli;
        cs.bulbo_x_sonda = self.bulbo_dialog.x_sonda; cs.bulbo_perc_limite_lito = self.bulbo_dialog.perc_limite_lito;
        cs.bulbo_b1 = self.bulbo_dialog.b1; cs.bulbo_l1 = self.bulbo_dialog.l1;
        cs.bulbo_usa_elastico = self.bulbo_dialog.usa_elastico; cs.bulbo_riduzione_3d = self.bulbo_dialog.riduzione_3d;
        for k in 0..4 {
            let c = &self.bulbo_dialog.carichi_extra[k];
            cs.bulbo_carichi[k] = crate::models::CaricoBulboSalvato { attivo: c.attivo, xi: c.xi, xf: c.xf, yi: c.yi, yf: c.yf, qi: c.qi, qf: c.qf, zo: c.zo };
        }
        cs.bulbo_punti = self.bulbo_dialog.punti_misura.iter().map(|pt| crate::models::PuntoBulboSalvato { attivo: pt.attivo, nome: pt.nome.clone(), x_cm: pt.x_cm, z_cm: pt.z_cm }).collect();
        cs.bulbo_verticali = self.bulbo_dialog.verticali_extra.iter().map(|v| crate::models::VerticaleBulboSalvata { attivo: v.attivo, nome: v.nome.clone(), x_cm: v.x_cm, y_cm: v.y_cm }).collect();
        self.project.cedimenti_stato = cs;
    }

    pub(super) fn load_cedimenti_from_project(&mut self) {
        let cs = &self.project.cedimenti_stato;
        self.consolidazione_dialog.carica_da_progetto(&self.project);
        if !cs.presente {
            self.cedimenti_stato_inizializzato = false;
            return;
        }
        self.cedimenti_stato_inizializzato = true;
        self.cedimenti_dialog.numcomb = cs.ed_numcomb; self.cedimenti_dialog.step_h_cm = cs.ed_step_h_cm;
        self.cedimenti_dialog.perc_incr = cs.ed_perc_incr; self.cedimenti_dialog.criterio = cs.ed_criterio;
        self.cedimenti_dialog.usa_elastico = cs.ed_usa_elastico; self.cedimenti_dialog.riduzione_3d = cs.ed_riduzione_3d;
        self.fox_dialog.numcomb = cs.fox_numcomb; self.fox_dialog.ocr = cs.fox_ocr; self.fox_dialog.fi = cs.fox_fi;
        self.fox_dialog.a = cs.fox_a; self.fox_dialog.k0 = cs.fox_k0; self.fox_dialog.v = cs.fox_v;
        self.fox_dialog.eed = cs.fox_eed; self.fox_dialog.es = cs.fox_es; self.fox_dialog.b1 = cs.fox_b1;
        self.fox_dialog.l1 = cs.fox_l1; self.fox_dialog.reag = cs.fox_reag;
        self.fox_dialog.qpress_meno_lito = cs.fox_qpress_meno_lito; self.fox_dialog.fond_rig = cs.fox_fond_rig;
        self.bowles_dialog.numcomb = cs.bow_numcomb; self.bowles_dialog.ocr = cs.bow_ocr; self.bowles_dialog.fi = cs.bow_fi;
        self.bowles_dialog.a = cs.bow_a; self.bowles_dialog.k0 = cs.bow_k0; self.bowles_dialog.v = cs.bow_v;
        self.bowles_dialog.eed = cs.bow_eed; self.bowles_dialog.es = cs.bow_es; self.bowles_dialog.h1 = cs.bow_h1;
        self.bowles_dialog.h_str_c = cs.bow_h_str_c; self.bowles_dialog.ocr2 = cs.bow_ocr2; self.bowles_dialog.fi2 = cs.bow_fi2;
        self.bowles_dialog.a2 = cs.bow_a2; self.bowles_dialog.k02 = cs.bow_k02; self.bowles_dialog.v2 = cs.bow_v2;
        self.bowles_dialog.eed2 = cs.bow_eed2; self.bowles_dialog.es2 = cs.bow_es2; self.bowles_dialog.h2 = cs.bow_h2;
        self.bowles_dialog.b1 = cs.bow_b1; self.bowles_dialog.l1 = cs.bow_l1; self.bowles_dialog.reag = cs.bow_reag;
        self.bowles_dialog.qpress_meno_lito = cs.bow_qpress_meno_lito; self.bowles_dialog.fond_rig = cs.bow_fond_rig;
        self.mayne_poulos_dialog.numcomb = cs.mp_numcomb; self.mayne_poulos_dialog.ocr = cs.mp_ocr; self.mayne_poulos_dialog.fi = cs.mp_fi;
        self.mayne_poulos_dialog.a = cs.mp_a; self.mayne_poulos_dialog.k0 = cs.mp_k0; self.mayne_poulos_dialog.v = cs.mp_v;
        self.mayne_poulos_dialog.eed = cs.mp_eed; self.mayne_poulos_dialog.e0 = cs.mp_e0; self.mayne_poulos_dialog.k_grad = cs.mp_k_grad;
        self.mayne_poulos_dialog.h_strato = cs.mp_h_strato; self.mayne_poulos_dialog.strato_rigido = cs.mp_strato_rigido;
        self.mayne_poulos_dialog.rigidezza_mode = cs.mp_rigidezza_mode; self.mayne_poulos_dialog.e_fond = cs.mp_e_fond;
        self.mayne_poulos_dialog.t_fond = cs.mp_t_fond; self.mayne_poulos_dialog.b1 = cs.mp_b1; self.mayne_poulos_dialog.l1 = cs.mp_l1;
        self.mayne_poulos_dialog.reag = cs.mp_reag; self.mayne_poulos_dialog.qpress_meno_lito = cs.mp_qpress_meno_lito;
        self.bulbo_dialog.numcomb = cs.bulbo_numcomb; self.bulbo_dialog.modello_piano_trap = cs.bulbo_modello_piano_trap;
        self.bulbo_dialog.vista_pianta = cs.bulbo_vista_pianta; self.bulbo_dialog.sezione_lungo_l = cs.bulbo_sezione_lungo_l;
        self.bulbo_dialog.reag = cs.bulbo_reag; self.bulbo_dialog.qpress_meno_lito = cs.bulbo_qpress_meno_lito;
        self.bulbo_dialog.mostra_isobare = cs.bulbo_mostra_isobare; self.bulbo_dialog.mostra_mappa_colori = cs.bulbo_mostra_mappa_colori;
        self.bulbo_dialog.mostra_strati = cs.bulbo_mostra_strati; self.bulbo_dialog.n_livelli = cs.bulbo_n_livelli;
        self.bulbo_dialog.x_sonda = cs.bulbo_x_sonda; self.bulbo_dialog.perc_limite_lito = cs.bulbo_perc_limite_lito;
        self.bulbo_dialog.b1 = cs.bulbo_b1; self.bulbo_dialog.l1 = cs.bulbo_l1;
        self.bulbo_dialog.usa_elastico = cs.bulbo_usa_elastico; self.bulbo_dialog.riduzione_3d = cs.bulbo_riduzione_3d;
        for k in 0..4 {
            let c = &cs.bulbo_carichi[k];
            self.bulbo_dialog.carichi_extra[k] = crate::ui::bulbo_tensioni::CaricoTrapezoidale { attivo: c.attivo, xi: c.xi, xf: c.xf, yi: c.yi, yf: c.yf, qi: c.qi, qf: c.qf, zo: c.zo };
        }
        self.bulbo_dialog.punti_misura = cs.bulbo_punti.iter().map(|pt| crate::ui::bulbo_tensioni::PuntoMisuraBulbo { attivo: pt.attivo, nome: pt.nome.clone(), x_cm: pt.x_cm, z_cm: pt.z_cm }).collect();
        self.bulbo_dialog.verticali_extra = cs.bulbo_verticali.iter().map(|v| crate::ui::bulbo_tensioni::VerticaleIndagine { attivo: v.attivo, nome: v.nome.clone(), x_cm: v.x_cm, y_cm: v.y_cm }).collect();
    }

    pub(super) fn load_file(&mut self, path: &std::path::Path) {
        if let Ok(project) = crate::models::CaliffoProject::load(path) {
            self.project = project;
            self.sync_ny_tables_to_ctx();
            self.load_cedimenti_from_project();
            if let Some(a) = &self.project.utente_stato {
                self.utente_dialog.prof = a[0] != 0.0;
                self.utente_dialog.ffvesic = a[1] != 0.0;
                self.utente_dialog.mEC7 = a[2] != 0.0;
                self.utente_dialog.profBH = a[3] != 0.0;
                self.utente_dialog.solltrsisma = a[4] != 0.0;
                self.utente_dialog.profmultb = a[5] != 0.0;
                self.utente_dialog.multb = a[6];
                self.utente_dialog.fattF = a[7];
                self.utente_dialog.fattGst = a[8];
                self.utente_dialog.fattCst = a[9];
                self.utente_dialog.fattGss = a[10];
                self.utente_dialog.fattCss = a[11];
                self.utente_dialog.scorrBL = a[12] != 0.0;
                self.utente_dialog.apply_to_ctx(&mut self.calc_ctx, &mut self.profmultb);
            }
            self.current_file = path.to_string_lossy().to_string();
            if !self.recent_files.contains(&self.current_file) {
                self.recent_files.insert(0, self.current_file.clone());
                self.recent_files.truncate(10);
            }
            self.selected_theory = self.project.gf.teoria as usize;
            self.sismiche_attive = self.project.gf.sisma > 0;
            self.dirty = true;
            self.warnings.clear();
        }
    }

    pub(super) fn save_file(&mut self, path: &std::path::Path) {
        self.sync_cedimenti_to_project();
        let u = &self.utente_dialog;
        self.project.utente_stato = Some([
            if u.prof {1.0} else {0.0}, if u.ffvesic {1.0} else {0.0}, if u.mEC7 {1.0} else {0.0},
            if u.profBH {1.0} else {0.0}, if u.solltrsisma {1.0} else {0.0}, if u.profmultb {1.0} else {0.0},
            u.multb, u.fattF, u.fattGst, u.fattCst, u.fattGss, u.fattCss, if u.scorrBL {1.0} else {0.0},
        ]);
        if self.project.save(path).is_ok() {
            self.current_file = path.to_string_lossy().to_string();
            self.status_msg = format!("Salvato: {}", self.current_file);
        }
    }

    pub(super) fn open_dialog(&mut self) {
        if let Some(p) = rfd::FileDialog::new().add_filter("File CALIFFO", &["clf"]).pick_file() {
            self.load_file(&p);
        }
    }

    pub(super) fn save_dialog(&mut self) {
        let name = if self.current_file.is_empty() { "Nuovo.clf".to_string() } else { self.current_file.clone() };
        if let Some(p) = rfd::FileDialog::new().add_filter("File CALIFFO", &["clf"]).set_file_name(&name).save_file() {
            self.save_file(&p);
        }
    }

        pub(super) fn calculate(&mut self) {
        self.warnings.clear();
        let mut calc_ctx = math_engine::CalcContext::default();
        calc_ctx.prof = self.prof;
        calc_ctx.ffvesic = self.ffvesic;
        calc_ctx.solltrsisma = self.solltrsisma;

        // Inizializza tutte le variabili che non dipendono da una combinazione specifica
        let soll_ref = if self.project.gf.sisma == 1 { &self.project.soll_si }
        else if self.project.gf.sisma == 2 { &self.project.soll_sg }
        else { &self.project.soll_st };

        let inp = math_engine::riempi_input(
            &self.project.gf, soll_ref, self.current_comb,
            self.project.gf.teoria, &self.project.m, &mut self.warnings,
        );

        self.eq_gamma2 = inp.gamma2;
        self.eq_fi = inp.fi;
        self.eq_C = inp.C;
        self.eq_Eed = inp.Eed;
        self.eq_Dr = inp.Dr;
        self.eq_sigma = inp.sigma;

        // Comincia a determinare i vari coefficienti e li scrive in tabella
        // Se teoria Brinch Hansen fa delle scelte
        // Fattore di forma sc
        self.nc_val = math_engine::Nc(inp.fi, inp.teoria);
        self.nq_val = math_engine::Nq(inp.fi, inp.teoria);
        // Intanto memorizza TAG con il formato del file
        self.ny_val = math_engine::Ny(inp.fi, inp.teoria, self.project.gf.ennegamma, &calc_ctx).value;

        self.sc_val = math_engine::Sc(inp.Bv, inp.Lv, inp.Be, inp.Le, inp.D, inp.C, inp.fi, inp.Vx, inp.Vy, inp.N, inp.teoria, &calc_ctx);
        self.sq_val = math_engine::Sq(inp.Bv, inp.Lv, inp.Be, inp.Le, inp.D, inp.C, inp.fi, inp.Vx, inp.Vy, inp.N, inp.teoria, &calc_ctx);
        self.sy_val = math_engine::Sy(inp.Bv, inp.Lv, inp.Be, inp.Le, inp.C, inp.fi, inp.Vx, inp.Vy, inp.N, inp.eta, inp.teoria, &calc_ctx);

        self.dc_val = math_engine::Dc(inp.D, inp.Bv, inp.Lv, inp.Be, inp.fi, inp.teoria, calc_ctx.prof, &calc_ctx);
        self.dq_val = math_engine::Dq(inp.D, inp.Bv, inp.Lv, inp.Be, inp.fi, inp.teoria, calc_ctx.prof, &calc_ctx);
        self.dy_val = math_engine::Dy(inp.D, inp.Bv, inp.Lv, inp.fi, inp.teoria, calc_ctx.prof);

        self.ic_val = math_engine::Ic(inp.Bv, inp.Lv, inp.Be, inp.Le, inp.C, inp.fi, inp.Vx, inp.Vy, inp.N, inp.teoria, &calc_ctx);
        self.iq_val = math_engine::Iq(inp.Bv, inp.Lv, inp.Be, inp.Le, inp.C, inp.fi, inp.Vx, inp.Vy, inp.N, inp.teoria, &calc_ctx);
        self.iy_val = math_engine::Iy(inp.Bv, inp.Lv, inp.Be, inp.Le, inp.C, inp.fi, inp.Vx, inp.Vy, inp.N, inp.eta, inp.teoria, &calc_ctx);

        self.bc_val = math_engine::Bc(inp.eta, inp.fi, inp.teoria);
        self.bq_val = math_engine::Bq(inp.eta, inp.fi, inp.teoria);
        self.by_val = math_engine::By(inp.eta, inp.fi, inp.teoria);

        self.gc_val = math_engine::Gc(inp.beta, inp.fi, inp.teoria);
        self.gq_val = math_engine::Gq(inp.beta, inp.fi, inp.teoria);
        self.gy_val = math_engine::Gy(inp.beta, inp.fi, inp.teoria);

        self.be_val = inp.Be;
        self.le_val = inp.Le;
        self.qp_val = inp.q;

        let qlim_res = math_engine::Qlim(&inp, &calc_ctx);
        let mut qlim = qlim_res.qult;
        // Stampa qultimo
        if inp.teoria == constants::ROCCIA { qlim *= (self.project.gf.rdq as f64).powi(2); }
        self.qult_result = qlim;
        self.pc_val = qlim_res.pc; self.pq_val = qlim_res.pq; self.py_val = qlim_res.py;
        self.ec_val = qlim_res.ec; self.eq_val = qlim_res.eq; self.ey_val = qlim_res.ey;

        // RIGA DI VERIFICHE A SCORRIMENTO
        // Eventuali fattori per sisma ec
        // Determina fi del terreno sotto la fondazione (eventualmente stratificato)
        self.rscorr_result = math_engine::calcola_rscorrimento(&inp, inp.sisma, 1.0, 1.0, 1.25, 0.8, 0.0, false);
        self.inp_N = inp.N; self.inp_Vx = inp.Vx; self.inp_Vy = inp.Vy;
        self.inp_Be = inp.Be; self.inp_Le = inp.Le;

        let n_comb = (soll_ref.numsoll as usize).clamp(1, 10);
        let (mut bq_fs, mut bq_idx, mut bq_v, mut bq_t) = (f64::INFINITY, 0, self.qult_result, self.qult_result * inp.Be * inp.Le);
        let (mut bs_fs, mut bs_idx, mut bs_r) = (f64::INFINITY, 0, self.rscorr_result);
        for k in 0..n_comb {
            let mut dw = Vec::new();
            // Controlla per tutte le sollecitazioni alla ricerca del fattore di sicurezza minore a scorrimento
            // Qui c'era il bersaglio del goto (inviluppi) <<<===
            // Controlla per tutte le sollecitazioni alla ricerca del fattore di sicurezza minore per carico limite
            // inviluppi
            // Inserisce nella struttura inp tutti i dati di input per il calcolo di qult
            let ik = math_engine::riempi_input(&self.project.gf, soll_ref, k, self.project.gf.teoria, &self.project.m, &mut dw);
            if ik.Be * ik.Le > 0.0 {
                let mut qk = math_engine::Qlim(&ik, &calc_ctx).qult;
                if ik.teoria == constants::ROCCIA { qk *= (self.project.gf.rdq as f64).powi(2); }
                let qtk = qk * ik.Be * ik.Le;
                let fsq = if ik.N > 0.0 { qtk / ik.N } else { f64::INFINITY };
                if fsq < bq_fs || (k == 0 && bq_fs.is_infinite()) { bq_fs = fsq; bq_idx = k; bq_v = qk; bq_t = qtk; }
                let rsk = math_engine::calcola_rscorrimento(&ik, ik.sisma, 1.0, 1.0, 1.25, 0.8, 0.0, false);
                let hk = (ik.Vx.powi(2) + ik.Vy.powi(2)).sqrt();
                let fss = if hk > 0.0 { rsk / hk } else { f64::INFINITY };
                if fss < bs_fs || (k == 0 && bs_fs.is_infinite()) { bs_fs = fss; bs_idx = k; bs_r = rsk; }
            }
        }
        self.min_qult_comb = bq_idx; self.min_qult_val = bq_v; self.min_qult_tot = bq_t; self.min_qult_fs = bq_fs;
        self.min_scorr_comb = bs_idx; self.min_scorr_res = bs_r; self.min_scorr_fs = bs_fs;
        if self.project.gf.Hfond == 0.0 {
            self.warnings.push("La approfondimento D del piano di posa risulta non inserita".into());
        }
        if self.project.gf.Hfond + 2.0 * self.project.gf.Bfond < self.project.gf.pfalda {
            self.warnings.push("La profondità della falda è maggiore di D+2*B".into());
        }
        if self.project.gf.teoria == 0 && (inp.Mx + inp.My + inp.Vx + inp.Vy) != 0.0 {
            // Fattori di inclinazione dei carichi
            // Definisce l'ingombro in larghezza del disegno fondazione+sup rottura
            // Fattori inclinazione estradosso delle terre gy
            // Fattori inclinazione base fondazione by
            // Fattore di inclinazione dei carichi iy
            // Fattori di approfondimento Dy
            // Fattori inclinazione estradosso delle terre gq
            // Fattori inclinazione base fondazione bq
            // Fattore di inclinazione dei carichi iq
            // Fattore di approfondimento Dq
            // Fattori inclinazione estradosso delle terre gc
            // Fattore inclinazione base fondazione bc
            // Fattore di inclinazione dei carichi ic
            // Fattore di approfondimento Dc
            // Per evitare l'intervento di Cattura_input() prima di inizializzare tutti i dati
            self.warnings.push("Terzaghi: la teoria scelta non gestisce momenti e tagli".into());
        }
        self.dirty = false;
    }
}


impl CaliffoApp {

    pub(super) fn open_carichi_dialog(&mut self, mode: usize) {
        self.carichi_mode = mode;
        let soll_src = match mode {
            1 => &self.project.soll_si,
            2 => &self.project.soll_sg,
            // Determina il numero sollecitazioni globali
            3 => &self.project.soll_sle,
            _ => &self.project.soll_st,
        };
        self.soll_dialog_state = SollecitazioniDialogState::new(
            mode,
            soll_src,
            &self.project.soll_st,
            self.project.gf.alfaprinc,
            self.project.gf.sis.khi,
        );
        self.show_carichi_window = true;
    }

    pub(super) fn carichi_window(&mut self, ctx: &egui::Context) {
        let mut open = self.show_carichi_window;
        match crate::ui::sollecitazioni::show_sollecitazioni_dialog(
            ctx,
            &mut open,
            &mut self.soll_dialog_state,
            &self.project.unita,
        ) {
            SollecitazioniDialogResult::Ok => {
                match self.soll_dialog_state.mode {
                    1 => self.project.soll_si = self.soll_dialog_state.soll,
                    2 => self.project.soll_sg = self.soll_dialog_state.soll,
                    3 => self.project.soll_sle = self.soll_dialog_state.soll,
                    // Considera le combinazioni statiche o sismiche
                    _ => self.project.soll_st = self.soll_dialog_state.soll,
                }
                self.current_comb = 0;
                self.show_carichi_window = false;
                self.dirty = true;
            }
            // Disabilita la possibilità di modificare la cella, in modo che sembri ReadOnly
            SollecitazioniDialogResult::Cancel => {
                self.show_carichi_window = false;
            }
            SollecitazioniDialogResult::None => {
                self.show_carichi_window = open;
            }
        }
    }

    pub(super) fn superficie_rottura_window(&mut self, ctx: &egui::Context) {
        let surface_data = SuperficieRottura::from_project(&self.project, self.eq_fi, self.eq_C);
        egui::Window::new("Dettagli sulla superficie di rottura")
            .open(&mut self.show_superficie_rottura_window)
            .resizable(true)
            .default_size([760.0, 440.0])
            .show(ctx, |ui| {
                crate::ui::sup_rottura::draw_surface_of_failure_window(ui, &surface_data);
            });
    }










}
