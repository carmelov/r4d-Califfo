// src/clf_io.rs
// Logica di lettura e scrittura dei file .clf
// Replica esatta dei metodi File_apri() e File_salva() da CaliffoPrinc.cs
//
// NOTA CRITICA DI FIDELITÀ: nel C# originale, per i punti di applicazione
// forza (soll_stpf/soll_sipf/soll_slepf) NON si legge né si scrive 'approccio'.
// Questo parser Rust riproduce esattamente questo comportamento.

use std::fs;
use std::io::{self, BufRead, Write, BufWriter};
use std::path::Path;
use crate::models::*;
use crate::constants::*;

impl CaliffoProject {
    // Implementazione  : 10/10/1995
    // Autore           : Francesco Coppola
    // Ultima modifica  : 21/01/1996
    // Autore           : Francesco Coppola
    /// Helper per parsare float gestendo il "bug storico" della virgola iniziale
    /// nelle vecchie versioni del programma (manG)
    fn parse_f32(line: &str, fix_comma_bug: bool) -> io::Result<f32> {
        let cleaned = if fix_comma_bug {
            let trimmed = line.trim();
            if trimmed.starts_with(',') {
                &trimmed[1..]
            } else {
                trimmed
            }
        } else {
            line.trim()
        };

        cleaned.parse::<f32>().map_err(|e| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                format!("Errore parsing float '{}': {}", cleaned, e)
            )
        })
    }

    /// Helper per parsare interi
    fn parse_i32(line: &str) -> io::Result<i32> {
        line.trim().parse::<i32>().map_err(|e| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                format!("Errore parsing int '{}': {}", line.trim(), e)
            )
        })
    }

    /// Helper per parsare booleani (il C# usa float.Parse(...)!=0 per drenata/punz,
    /// e int.Parse(...)!=0 per nobeta/azzkv/manual: qui accettiamo entrambi)
    fn parse_bool_float(line: &str) -> io::Result<bool> {
        let val = Self::parse_f32(line, false)?;
        Ok(val != 0.0)
    }

    fn parse_bool_int(line: &str) -> io::Result<bool> {
        Ok(Self::parse_i32(line)? != 0)
    }

    // Qui le routines se occorre salvare con il nome corretto e scegliendo se stampante, PDF o Word    <<<<========
    /// Verifica che ci siano abbastanza righe, altrimenti errore EOF esplicito
    fn check_range(lines: &[String], idx: usize, msg: &str) -> io::Result<()> {
        if idx >= lines.len() {
            Err(io::Error::new(io::ErrorKind::UnexpectedEof, format!("EOF prematuro: {}", msg)))
        } else {
            Ok(())
        }
    }

    // se ci sono punti di applicazione di forze determina sollecitazioni complessive
    /// Legge un blocco di sollecitazioni GLOBALE (statiche/sismiche/SLE/SismaGlobale)
    /// Struttura: numsoll, poi per ogni comb: n,mx,my,vx,vy, poi approccio
    fn leggi_sollecitazioni(lines: &[String], idx: &mut usize) -> io::Result<Sollecitazioni> {
        let mut soll = Sollecitazioni::default();
        Self::check_range(lines, *idx, "numsoll")?;
        // Stampa tabella riassuntiva con minimo fattore di sicurezza
        soll.numsoll = Self::parse_i32(&lines[*idx])?;
        *idx += 1;

        for k in 0..soll.numsoll as usize {
            // Azzera prima tutti i carichi in tabella
            // Compatta la struttura dati in modo da non avere righe con tutti 0
            if k < NMAXCOMB {
                for campo in 0..5 {
                    Self::check_range(lines, *idx, "valore sollecitazione")?;
                    let v = Self::parse_f32(&lines[*idx], false)?;
                    match campo {
                        0 => soll.N[k] = v,
                        1 => soll.Mx[k] = v,
                        2 => soll.My[k] = v,
                        3 => soll.Vx[k] = v,
                        _ => soll.Vy[k] = v,
                    }
                    *idx += 1;
                }
            }
        }
        Self::check_range(lines, *idx, "approccio")?;
        soll.approccio = Self::parse_i32(&lines[*idx])?;
        *idx += 1;
        Ok(soll)
    }

    /// Legge un blocco di sollecitazioni per PUNTO DI APPLICAZIONE FORZA.
    /// ATENZIONE: come nell'originale C#, qui NON c'è 'approccio'!
    fn leggi_sollecitazioni_pf(lines: &[String], idx: &mut usize) -> io::Result<Sollecitazioni> {
        let mut soll = Sollecitazioni::default();
        Self::check_range(lines, *idx, "numsoll_pf")?;
        soll.numsoll = Self::parse_i32(&lines[*idx])?;
        *idx += 1;

        for k in 0..soll.numsoll as usize {
            if k < NMAXCOMB {
                for campo in 0..5 {
                    Self::check_range(lines, *idx, "valore sollecitazione pf")?;
                    let v = Self::parse_f32(&lines[*idx], false)?;
                    match campo {
                        0 => soll.N[k] = v,
                        1 => soll.Mx[k] = v,
                        2 => soll.My[k] = v,
                        3 => soll.Vx[k] = v,
                        _ => soll.Vy[k] = v,
                    }
                    *idx += 1;
                }
            }
        }
        Ok(soll)
    }

    /// Scrive un blocco di sollecitazioni globale (con approccio)
    fn scrivi_sollecitazioni(writer: &mut BufWriter<fs::File>, soll: &Sollecitazioni) -> io::Result<()> {
        writeln!(writer, "{}", soll.numsoll)?;
        for k in 0..soll.numsoll as usize {
            if k < NMAXCOMB {
                writeln!(writer, "{:.6}", soll.N[k])?;
                writeln!(writer, "{:.6}", soll.Mx[k])?;
                writeln!(writer, "{:.6}", soll.My[k])?;
                writeln!(writer, "{:.6}", soll.Vx[k])?;
                writeln!(writer, "{:.6}", soll.Vy[k])?;
            }
        }
        writeln!(writer, "{}", soll.approccio)?;
        Ok(())
    }

    /// Scrive un blocco di sollecitazioni per punto forza (SENZA approccio, come C#)
    fn scrivi_sollecitazioni_pf(writer: &mut BufWriter<fs::File>, soll: &Sollecitazioni) -> io::Result<()> {
        writeln!(writer, "{}", soll.numsoll)?;
        for k in 0..soll.numsoll as usize {
            if k < NMAXCOMB {
                writeln!(writer, "{:.6}", soll.N[k])?;
                writeln!(writer, "{:.6}", soll.Mx[k])?;
                writeln!(writer, "{:.6}", soll.My[k])?;
                writeln!(writer, "{:.6}", soll.Vx[k])?;
                writeln!(writer, "{:.6}", soll.Vy[k])?;
            }
        }
        Ok(())
    }

    /// Legge un file .clf (Replica esatta di File_apri() da CaliffoPrinc.cs)
    pub fn load(path: &Path) -> io::Result<Self> {
        let file = fs::File::open(path)?;
        let reader = io::BufReader::new(file);
        let lines: Vec<String> = reader.lines().collect::<Result<_, _>>()?;

        let mut idx = 0;
        let mut project = CaliffoProject::default();

        // 1. Versione del file
        Self::check_range(&lines, idx, "versione")?;
        let versione = lines[idx].trim().to_string();
        idx += 1;
        let inc = match versione.as_str() {
            "CLF_1.1" => 1,
            "CLF_1.2" => 2,
            "CLF_1.3" => 3,
            _ => return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("Versione file non supportata: '{}'", versione)
            )),
        };

        // 2. Dati generali fondazione
        project.gf.teoria = Self::parse_i32(&lines[idx])?; idx += 1;
        project.gf.ennegamma = Self::parse_i32(&lines[idx])?; idx += 1;
        project.gf.sisma = Self::parse_i32(&lines[idx])?; idx += 1;
        project.gf.trsisma = Self::parse_i32(&lines[idx])?; idx += 1;
        project.gf.rdq = Self::parse_f32(&lines[idx], false)?; idx += 1;
        project.gf.Bfond = Self::parse_f32(&lines[idx], false)?; idx += 1;
        project.gf.Lfond = Self::parse_f32(&lines[idx], false)?; idx += 1;
        project.gf.Hfond = Self::parse_f32(&lines[idx], false)?; idx += 1;
        project.gf.alfap = Self::parse_f32(&lines[idx], false)?; idx += 1;
        project.gf.alfab = Self::parse_f32(&lines[idx], false)?; idx += 1;
        project.gf.q0 = Self::parse_f32(&lines[idx], false)?; idx += 1;

        // Linea di sottolineatura sotto titoli tabella
        // 3. Stratigrafia (5 strati fissi nel file)
        for k in 0..NMAXSTR {
            project.gf.str.gamman[k] = Self::parse_f32(&lines[idx], false)?; idx += 1;
            project.gf.str.gammas[k] = Self::parse_f32(&lines[idx], false)?; idx += 1;
            project.gf.str.fi[k] = Self::parse_f32(&lines[idx], false)?; idx += 1;
            project.gf.str.C[k] = Self::parse_f32(&lines[idx], false)?; idx += 1;
            project.gf.str.cu[k] = Self::parse_f32(&lines[idx], false)?; idx += 1;
            project.gf.str.h[k] = Self::parse_f32(&lines[idx], false)?; idx += 1;
            project.gf.str.Eed[k] = Self::parse_f32(&lines[idx], false)?; idx += 1;
            project.gf.str.Dr[k] = Self::parse_f32(&lines[idx], false)?; idx += 1;
        }

        // Per prima cosa definisce scala di rappresentazione
        project.gf.str.nstrati = Self::parse_i32(&lines[idx])?; idx += 1;
        project.gf.pfalda = Self::parse_f32(&lines[idx], false)?; idx += 1;
        project.gf.drenata = Self::parse_bool_float(&lines[idx])?; idx += 1;
        project.gf.punz = Self::parse_bool_float(&lines[idx])?; idx += 1;
        // Il C# legge critpunz con float.Parse(...): manteniamo la coerenza
        project.gf.critpunz = Self::parse_f32(&lines[idx], false)? as i32; idx += 1;

        // 4. Sollecitazioni Statiche
        project.soll_st = Self::leggi_sollecitazioni(&lines, &mut idx)?;
        // 5. Sollecitazioni Sismiche
        project.soll_si = Self::leggi_sollecitazioni(&lines, &mut idx)?;

        // 6. Sollecitazioni Sismiche Globali (da inc >= 3)
        if inc >= 3 {
            project.soll_sg = Self::leggi_sollecitazioni(&lines, &mut idx)?;
        }

        // 7. Sollecitazioni SLE (da inc >= 2)
        if inc >= 2 {
            project.soll_sle = Self::leggi_sollecitazioni(&lines, &mut idx)?;
        }

        // 8. Vertici poligono generico
        project.gf.numv = Self::parse_i32(&lines[idx])?; idx += 1;
        for k in 0..project.gf.numv as usize {
            if k < 100 {
                project.gf.x[k] = Self::parse_f32(&lines[idx], false)?; idx += 1;
                project.gf.y[k] = Self::parse_f32(&lines[idx], false)?; idx += 1;
            }
        }

        // 9. Punti di applicazione forza
        project.gf.numpf = Self::parse_i32(&lines[idx])?; idx += 1;
        for k in 0..project.gf.numpf as usize {
            if k < NMAXFRZ {
                project.gf.xpf[k] = Self::parse_f32(&lines[idx], false)?; idx += 1;
                project.gf.ypf[k] = Self::parse_f32(&lines[idx], false)?; idx += 1;

                // Con i relativi carichi statici
                // Carichi statici per punto (SENZA approccio!)
                project.soll_stpf[k] = Self::leggi_sollecitazioni_pf(&lines, &mut idx)?;
                // i carichi sismici
                // Carichi sismici per punto (SENZA approccio!)
                project.soll_sipf[k] = Self::leggi_sollecitazioni_pf(&lines, &mut idx)?;
                // Carichi SLE per punto (da inc >= 2, SENZA approccio!)
                if inc >= 2 {
                    // ed i carichi SLE
                    // Ed i carichi SLE
                    project.soll_slepf[k] = Self::leggi_sollecitazioni_pf(&lines, &mut idx)?;
                }
            }
        }

        // Carica i dati sismici
        // 10. Dati sismici sito
        project.gf.sis.latid = Self::parse_f32(&lines[idx], false)?; idx += 1;
        // Calcola parametri sismici di base
        // Controlla se il punto caricato è posizionato in alto a destra rispetto al punto struttura
        // Controlla se il punto caricato è posizionato in basso a destra rispetto al punto struttura
        // Controlla se il punto caricato è posizionato in alto a sinistra rispetto al punto struttura
        // Controlla se il punto caricato è posizionato in basso a sinistra rispetto al punto struttura
        // Carica l'intera riga del file dei punti
        // Valore restituito: ag2008=parametri ag, f0, Tc per costruzione spettro 2008     //
        // Implementazione  : 03/09/2009 (CAP 6.0.2.20)                                    //
        // Autore           : Francesco Coppola                                            //
        project.gf.sis.longit = Self::parse_f32(&lines[idx], false)?; idx += 1;
        // determina Beta
        // Determina Ss
        // Azzera tutti i dati sismici
        project.gf.sis.cat_terre = Self::parse_i32(&lines[idx])?; idx += 1;
        project.gf.sis.slu = Self::parse_i32(&lines[idx])?; idx += 1;
        project.gf.sis.vn = Self::parse_f32(&lines[idx], false)?; idx += 1;
        project.gf.sis.classe = Self::parse_i32(&lines[idx])?; idx += 1;
        project.gf.sis.topog = Self::parse_i32(&lines[idx])?; idx += 1;
        project.gf.sis.st = Self::parse_f32(&lines[idx], false)?; idx += 1;
        if inc >= 1 {
            project.gf.sis.khi = Self::parse_f32(&lines[idx], false)?; idx += 1;
        }
        project.gf.sis.khk = Self::parse_f32(&lines[idx], false)?; idx += 1;
        project.gf.sis.kv = Self::parse_f32(&lines[idx], false)?; idx += 1;
        project.gf.sis.nobeta = Self::parse_bool_int(&lines[idx])?; idx += 1;
        project.gf.sis.azzkv = Self::parse_bool_int(&lines[idx])?; idx += 1;
        if inc >= 1 {
            project.gf.sis.scltkhi = Self::parse_i32(&lines[idx])?; idx += 1;
        }

        // 11. Calcolo Manuale G (con il fix del bug della virgola!)
        project.gf.manG.fi = Self::parse_f32(&lines[idx], false)?; idx += 1;
        // Le prossime istruzioni per togliere la virgola prima del vero numero, in quanto le vecchie versioni del programma avevano questo errore
        // Azzera i dati manuali calcolo G
        project.gf.manG.Eed = Self::parse_f32(&lines[idx], true)?; idx += 1;
        project.gf.manG.OCR = Self::parse_f32(&lines[idx], true)?; idx += 1;
        project.gf.manG.alfa = Self::parse_f32(&lines[idx], true)?; idx += 1;
        project.gf.manG.k0 = Self::parse_f32(&lines[idx], true)?; idx += 1;
        project.gf.manG.ni = Self::parse_f32(&lines[idx], true)?; idx += 1;
        project.gf.manG.Es = Self::parse_f32(&lines[idx], true)?; idx += 1;
        project.gf.manG.G = Self::parse_f32(&lines[idx], true)?; idx += 1;
        if inc >= 1 && idx < lines.len() {
            project.gf.manG.manual = Self::parse_bool_int(&lines[idx])?;
            idx += 1;
        }
        // Supporto retro- e cross-compatibile per BLOCCO_NY_V2 (CLF_1.13):
        // i vecchi .clf terminano qui e vengono caricati al 100% senza errori.
        if idx < lines.len() && lines[idx].trim() == "BLOCCO_NY_V2" {
            idx += 1;
            let read_table = |lines: &[String], idx: &mut usize| -> io::Result<Vec<(f32, f32)>> {
                if *idx >= lines.len() { return Ok(Vec::new()); }
                let n = Self::parse_i32(&lines[*idx])?.max(0) as usize;
                *idx += 1;
                let mut pts = Vec::with_capacity(n);
                for _ in 0..n {
                    if *idx + 1 >= lines.len() { break; }
                    let x = Self::parse_f32(&lines[*idx], false)?;
                    let y = Self::parse_f32(&lines[*idx + 1], false)?;
                    *idx += 2;
                    pts.push((x, y));
                }
                Ok(pts)
            };
            project.ny_terzaghi = read_table(&lines, &mut idx)?;
            project.ny_martin = read_table(&lines, &mut idx)?;
            project.ny_kumbhojkar = read_table(&lines, &mut idx)?;
        }
        if idx < lines.len() && lines[idx].trim() == "BLOCCO_CONSOLIDAZIONE" {
            idx += 1;
            if idx + 5 < lines.len() {
                project.consolidazione.doppio_drenaggio = Self::parse_i32(&lines[idx])? != 0;
                project.consolidazione.usa_skempton_bjerrum = Self::parse_i32(&lines[idx + 1])? != 0;
                project.consolidazione.skempton_a = Self::parse_f32(&lines[idx + 2], false)? as f64;
                project.consolidazione.tempo_anni = Self::parse_f32(&lines[idx + 3], false)? as f64;
                project.consolidazione.asse_tempo_log = Self::parse_i32(&lines[idx + 4])? != 0;
                project.consolidazione.qpress_meno_lito = Self::parse_i32(&lines[idx + 5])? != 0;
                idx += 6;
                for i in 0..5 {
                    if idx + 6 >= lines.len() { break; }
                    project.consolidazione.strati[i].attivo = Self::parse_i32(&lines[idx])? != 0;
                    project.consolidazione.strati[i].e0 = Self::parse_f32(&lines[idx + 1], false)? as f64;
                    project.consolidazione.strati[i].cc = Self::parse_f32(&lines[idx + 2], false)? as f64;
                    project.consolidazione.strati[i].cr = Self::parse_f32(&lines[idx + 3], false)? as f64;
                    project.consolidazione.strati[i].ocr = Self::parse_f32(&lines[idx + 4], false)? as f64;
                    project.consolidazione.strati[i].cv = Self::parse_f32(&lines[idx + 5], false)? as f64;
                    project.consolidazione.strati[i].c_alpha = Self::parse_f32(&lines[idx + 6], false)? as f64;
                    idx += 7;
                }
            }
        }
        if idx + 5 < lines.len() && lines[idx].trim() == "BLOCCO_SISMA_RSL_V1" {
            idx += 1;
            project.gf.sis.imponi_ag_rsl = Self::parse_i32(&lines[idx])? != 0;
            project.gf.sis.ag_rsl = Self::parse_f32(&lines[idx + 1], false)?;
            project.gf.sis.f0_rsl = Self::parse_f32(&lines[idx + 2], false)?;
            project.gf.sis.tc_rsl = Self::parse_f32(&lines[idx + 3], false)?;
            project.gf.sis.kh_manuale = Self::parse_i32(&lines[idx + 4])? != 0;
            idx += 5;
        }
        if idx < lines.len() && lines[idx].trim() == "BLOCCO_CEDIMENTI_V1" {
            idx += 1;
            let mut cs = CedimentiStatoSalvato { presente: true, ..Default::default() };
            let nf = |l: &[String], i: &mut usize| -> io::Result<f64> {
                if *i >= l.len() { return Ok(0.0); }
                let v = Self::parse_f32(&l[*i], false)? as f64; *i += 1; Ok(v)
            };
            let ni = |l: &[String], i: &mut usize| -> io::Result<i32> {
                if *i >= l.len() { return Ok(0); }
                let v = Self::parse_i32(&l[*i])?; *i += 1; Ok(v)
            };
            cs.ed_numcomb = ni(&lines, &mut idx)?.max(0) as usize;
            cs.ed_step_h_cm = nf(&lines, &mut idx)?;
            cs.ed_perc_incr = nf(&lines, &mut idx)?;
            cs.ed_criterio = ni(&lines, &mut idx)? != 0;
            if idx + 1 < lines.len() && lines[idx].trim() == "ED_ELAST" {
                idx += 1;
                cs.ed_usa_elastico = ni(&lines, &mut idx)? != 0;
                cs.ed_riduzione_3d = ni(&lines, &mut idx)? != 0;
                for k in 0..NMAXSTR {
                    project.gf.str.Es[k] = nf(&lines, &mut idx)? as f32;
                    project.gf.str.ni[k] = nf(&lines, &mut idx)? as f32;
                }
            }
            cs.fox_numcomb = ni(&lines, &mut idx)?.max(0) as usize;
            cs.fox_ocr = nf(&lines, &mut idx)?; cs.fox_fi = nf(&lines, &mut idx)?;
            cs.fox_a = nf(&lines, &mut idx)?; cs.fox_k0 = nf(&lines, &mut idx)?;
            cs.fox_v = nf(&lines, &mut idx)?; cs.fox_eed = nf(&lines, &mut idx)?;
            cs.fox_es = nf(&lines, &mut idx)?; cs.fox_b1 = nf(&lines, &mut idx)?;
            cs.fox_l1 = nf(&lines, &mut idx)?; cs.fox_reag = ni(&lines, &mut idx)?.max(0) as usize;
            cs.fox_qpress_meno_lito = ni(&lines, &mut idx)? != 0;
            cs.fox_fond_rig = ni(&lines, &mut idx)? != 0;
            cs.bow_numcomb = ni(&lines, &mut idx)?.max(0) as usize;
            cs.bow_ocr = nf(&lines, &mut idx)?; cs.bow_fi = nf(&lines, &mut idx)?;
            cs.bow_a = nf(&lines, &mut idx)?; cs.bow_k0 = nf(&lines, &mut idx)?;
            cs.bow_v = nf(&lines, &mut idx)?; cs.bow_eed = nf(&lines, &mut idx)?;
            cs.bow_es = nf(&lines, &mut idx)?; cs.bow_h1 = nf(&lines, &mut idx)?;
            cs.bow_h_str_c = nf(&lines, &mut idx)?; cs.bow_ocr2 = nf(&lines, &mut idx)?;
            cs.bow_fi2 = nf(&lines, &mut idx)?; cs.bow_a2 = nf(&lines, &mut idx)?;
            cs.bow_k02 = nf(&lines, &mut idx)?; cs.bow_v2 = nf(&lines, &mut idx)?;
            cs.bow_eed2 = nf(&lines, &mut idx)?; cs.bow_es2 = nf(&lines, &mut idx)?;
            cs.bow_h2 = nf(&lines, &mut idx)?; cs.bow_b1 = nf(&lines, &mut idx)?;
            cs.bow_l1 = nf(&lines, &mut idx)?; cs.bow_reag = ni(&lines, &mut idx)?.max(0) as usize;
            cs.bow_qpress_meno_lito = ni(&lines, &mut idx)? != 0;
            cs.bow_fond_rig = ni(&lines, &mut idx)? != 0;
            cs.mp_numcomb = ni(&lines, &mut idx)?.max(0) as usize;
            cs.mp_ocr = nf(&lines, &mut idx)?; cs.mp_fi = nf(&lines, &mut idx)?;
            cs.mp_a = nf(&lines, &mut idx)?; cs.mp_k0 = nf(&lines, &mut idx)?;
            cs.mp_v = nf(&lines, &mut idx)?; cs.mp_eed = nf(&lines, &mut idx)?;
            cs.mp_e0 = nf(&lines, &mut idx)?; cs.mp_k_grad = nf(&lines, &mut idx)?;
            cs.mp_h_strato = nf(&lines, &mut idx)?; cs.mp_strato_rigido = ni(&lines, &mut idx)? != 0;
            cs.mp_rigidezza_mode = ni(&lines, &mut idx)?.max(0) as usize;
            cs.mp_e_fond = nf(&lines, &mut idx)?; cs.mp_t_fond = nf(&lines, &mut idx)?;
            cs.mp_b1 = nf(&lines, &mut idx)?; cs.mp_l1 = nf(&lines, &mut idx)?;
            cs.mp_reag = ni(&lines, &mut idx)?.max(0) as usize;
            cs.mp_qpress_meno_lito = ni(&lines, &mut idx)? != 0;
            cs.bulbo_numcomb = ni(&lines, &mut idx)?.max(0) as usize;
            cs.bulbo_modello_piano_trap = ni(&lines, &mut idx)? != 0;
            cs.bulbo_vista_pianta = ni(&lines, &mut idx)? != 0;
            cs.bulbo_sezione_lungo_l = ni(&lines, &mut idx)? != 0;
            cs.bulbo_reag = ni(&lines, &mut idx)?.max(0) as usize;
            cs.bulbo_qpress_meno_lito = ni(&lines, &mut idx)? != 0;
            cs.bulbo_mostra_isobare = ni(&lines, &mut idx)? != 0;
            cs.bulbo_mostra_mappa_colori = ni(&lines, &mut idx)? != 0;
            cs.bulbo_mostra_strati = ni(&lines, &mut idx)? != 0;
            cs.bulbo_n_livelli = ni(&lines, &mut idx)?.max(1) as usize;
            cs.bulbo_x_sonda = nf(&lines, &mut idx)?; cs.bulbo_perc_limite_lito = nf(&lines, &mut idx)?;
            cs.bulbo_b1 = nf(&lines, &mut idx)?; cs.bulbo_l1 = nf(&lines, &mut idx)?;
            if idx + 1 < lines.len() && lines[idx].trim() == "BULBO_ELAST" {
                idx += 1;
                cs.bulbo_usa_elastico = ni(&lines, &mut idx)? != 0;
                cs.bulbo_riduzione_3d = ni(&lines, &mut idx)? != 0;
            }
            for k in 0..4 {
                cs.bulbo_carichi[k].attivo = ni(&lines, &mut idx)? != 0;
                cs.bulbo_carichi[k].xi = nf(&lines, &mut idx)?; cs.bulbo_carichi[k].xf = nf(&lines, &mut idx)?;
                cs.bulbo_carichi[k].yi = nf(&lines, &mut idx)?; cs.bulbo_carichi[k].yf = nf(&lines, &mut idx)?;
                cs.bulbo_carichi[k].qi = nf(&lines, &mut idx)?; cs.bulbo_carichi[k].qf = nf(&lines, &mut idx)?;
                cs.bulbo_carichi[k].zo = nf(&lines, &mut idx)?;
            }
            let np = ni(&lines, &mut idx)?.max(0) as usize;
            for _ in 0..np {
                if idx + 3 >= lines.len() { break; }
                let att = ni(&lines, &mut idx)? != 0;
                let nome = lines[idx].trim().to_string(); idx += 1;
                cs.bulbo_punti.push(PuntoBulboSalvato { attivo: att, nome, x_cm: nf(&lines, &mut idx)?, z_cm: nf(&lines, &mut idx)? });
            }
            let nv = ni(&lines, &mut idx)?.max(0) as usize;
            for _ in 0..nv {
                if idx + 3 >= lines.len() { break; }
                let att = ni(&lines, &mut idx)? != 0;
                let nome = lines[idx].trim().to_string(); idx += 1;
                cs.bulbo_verticali.push(VerticaleBulboSalvata { attivo: att, nome, x_cm: nf(&lines, &mut idx)?, y_cm: nf(&lines, &mut idx)? });
            }
            project.cedimenti_stato = cs;
        }
        if idx + 13 < lines.len() && lines[idx].trim() == "BLOCCO_UTENTE_V1" {
            idx += 1;
            let mut arr = [0.0_f64; 13];
            for k in 0..13 { arr[k] = Self::parse_f32(&lines[idx + k], false)? as f64; }
            project.utente_stato = Some(arr);
        }
        Ok(project)
    }

    /// Scrive un file .clf (Replica esatta di File_salva() da CaliffoPrinc.cs)
    /// Salva sempre nella versione più recente (CLF_1.3)
    pub fn save(&self, path: &Path) -> io::Result<()> {
        let file = fs::File::create(path)?;
        let mut writer = BufWriter::new(file);

        writeln!(writer, "CLF_1.3")?;

        writeln!(writer, "{}", self.gf.teoria)?;
        writeln!(writer, "{}", self.gf.ennegamma)?;
        writeln!(writer, "{}", self.gf.sisma)?;
        writeln!(writer, "{}", self.gf.trsisma)?;
        writeln!(writer, "{:.6}", self.gf.rdq)?;
        writeln!(writer, "{:.6}", self.gf.Bfond)?;
        writeln!(writer, "{:.6}", self.gf.Lfond)?;
        writeln!(writer, "{:.6}", self.gf.Hfond)?;
        writeln!(writer, "{:.6}", self.gf.alfap)?;
        writeln!(writer, "{:.6}", self.gf.alfab)?;
        writeln!(writer, "{:.6}", self.gf.q0)?;

        for k in 0..NMAXSTR {
            writeln!(writer, "{:.6}", self.gf.str.gamman[k])?;
            writeln!(writer, "{:.6}", self.gf.str.gammas[k])?;
            writeln!(writer, "{:.6}", self.gf.str.fi[k])?;
            writeln!(writer, "{:.6}", self.gf.str.C[k])?;
            writeln!(writer, "{:.6}", self.gf.str.cu[k])?;
            writeln!(writer, "{:.6}", self.gf.str.h[k])?;
            writeln!(writer, "{:.6}", self.gf.str.Eed[k])?;
            writeln!(writer, "{:.6}", self.gf.str.Dr[k])?;
        }

        writeln!(writer, "{}", self.gf.str.nstrati)?;
        writeln!(writer, "{:.6}", self.gf.pfalda)?;
        writeln!(writer, "{:.6}", if self.gf.drenata { 1.0 } else { 0.0 })?;
        writeln!(writer, "{:.6}", if self.gf.punz { 1.0 } else { 0.0 })?;
        writeln!(writer, "{:.6}", self.gf.critpunz)?;

        Self::scrivi_sollecitazioni(&mut writer, &self.soll_st)?;
        Self::scrivi_sollecitazioni(&mut writer, &self.soll_si)?;
        Self::scrivi_sollecitazioni(&mut writer, &self.soll_sg)?;
        Self::scrivi_sollecitazioni(&mut writer, &self.soll_sle)?;

        writeln!(writer, "{}", self.gf.numv)?;
        for k in 0..self.gf.numv as usize {
            if k < 100 {
                writeln!(writer, "{:.6}", self.gf.x[k])?;
                writeln!(writer, "{:.6}", self.gf.y[k])?;
            }
        }

        writeln!(writer, "{}", self.gf.numpf)?;
        for k in 0..self.gf.numpf as usize {
            if k < NMAXFRZ {
                writeln!(writer, "{:.6}", self.gf.xpf[k])?;
                writeln!(writer, "{:.6}", self.gf.ypf[k])?;
                // SENZA approccio, come nell'originale C#
                Self::scrivi_sollecitazioni_pf(&mut writer, &self.soll_stpf[k])?;
                Self::scrivi_sollecitazioni_pf(&mut writer, &self.soll_sipf[k])?;
                Self::scrivi_sollecitazioni_pf(&mut writer, &self.soll_slepf[k])?;
            }
        }

        writeln!(writer, "{:.6}", self.gf.sis.latid)?;
        writeln!(writer, "{:.6}", self.gf.sis.longit)?;
        writeln!(writer, "{}", self.gf.sis.cat_terre)?;
        writeln!(writer, "{}", self.gf.sis.slu)?;
        writeln!(writer, "{:.6}", self.gf.sis.vn)?;
        writeln!(writer, "{}", self.gf.sis.classe)?;
        writeln!(writer, "{}", self.gf.sis.topog)?;
        writeln!(writer, "{:.6}", self.gf.sis.st)?;
        writeln!(writer, "{:.6}", self.gf.sis.khi)?;
        writeln!(writer, "{:.6}", self.gf.sis.khk)?;
        writeln!(writer, "{:.6}", self.gf.sis.kv)?;
        writeln!(writer, "{}", if self.gf.sis.nobeta { 1 } else { 0 })?;
        writeln!(writer, "{}", if self.gf.sis.azzkv { 1 } else { 0 })?;
        writeln!(writer, "{}", self.gf.sis.scltkhi)?;

        writeln!(writer, "{:.6}", self.gf.manG.fi)?;
        writeln!(writer, "{:.6}", self.gf.manG.Eed)?;
        writeln!(writer, "{:.6}", self.gf.manG.OCR)?;
        writeln!(writer, "{:.6}", self.gf.manG.alfa)?;
        writeln!(writer, "{:.6}", self.gf.manG.k0)?;
        writeln!(writer, "{:.6}", self.gf.manG.ni)?;
        writeln!(writer, "{:.6}", self.gf.manG.Es)?;
        writeln!(writer, "{:.6}", self.gf.manG.G)?;
        writeln!(writer, "{}", if self.gf.manG.manual { 1 } else { 0 })?;

        // Scrive BLOCCO_NY_V2 in coda (compatibile con CLF_1.13 e ignorato dai lettori legacy)
        let write_table = |writer: &mut BufWriter<fs::File>, pts: &[(f32, f32)]| -> io::Result<()> {
            writeln!(writer, "{}", pts.len())?;
            for &(x, y) in pts {
                writeln!(writer, "{:.6}", x)?;
                writeln!(writer, "{:.6}", y)?;
            }
            Ok(())
        };
        let t_pts = if self.ny_terzaghi.is_empty() {
            crate::ui::funzione_ny::default_terzaghi_ny()
        } else {
            self.ny_terzaghi.clone()
        };
        let m_pts = if self.ny_martin.is_empty() {
            crate::ui::funzione_ny::default_martin_ny()
        } else {
            self.ny_martin.clone()
        };
        let k_pts = if self.ny_kumbhojkar.is_empty() {
            crate::ui::funzione_ny::default_kumbhojkar_ny()
        } else {
            self.ny_kumbhojkar.clone()
        };
        writeln!(writer, "BLOCCO_NY_V2")?;
        write_table(&mut writer, &t_pts)?;
        write_table(&mut writer, &m_pts)?;
        write_table(&mut writer, &k_pts)?;

        writeln!(writer, "BLOCCO_CONSOLIDAZIONE")?;
        writeln!(writer, "{}", if self.consolidazione.doppio_drenaggio { 1 } else { 0 })?;
        writeln!(writer, "{}", if self.consolidazione.usa_skempton_bjerrum { 1 } else { 0 })?;
        writeln!(writer, "{:.6}", self.consolidazione.skempton_a)?;
        writeln!(writer, "{:.6}", self.consolidazione.tempo_anni)?;
        writeln!(writer, "{}", if self.consolidazione.asse_tempo_log { 1 } else { 0 })?;
        writeln!(writer, "{}", if self.consolidazione.qpress_meno_lito { 1 } else { 0 })?;
        for s in &self.consolidazione.strati {
            writeln!(writer, "{}", if s.attivo { 1 } else { 0 })?;
            writeln!(writer, "{:.6}", s.e0)?;
            writeln!(writer, "{:.6}", s.cc)?;
            writeln!(writer, "{:.6}", s.cr)?;
            writeln!(writer, "{:.6}", s.ocr)?;
            writeln!(writer, "{:.8}", s.cv)?;
            writeln!(writer, "{:.6}", s.c_alpha)?;
        }

        writeln!(writer, "BLOCCO_SISMA_RSL_V1")?;
        writeln!(writer, "{}", if self.gf.sis.imponi_ag_rsl { 1 } else { 0 })?;
        writeln!(writer, "{:.6}", self.gf.sis.ag_rsl)?;
        writeln!(writer, "{:.6}", self.gf.sis.f0_rsl)?;
        writeln!(writer, "{:.6}", self.gf.sis.tc_rsl)?;
        writeln!(writer, "{}", if self.gf.sis.kh_manuale { 1 } else { 0 })?;
        let cs = &self.cedimenti_stato;
        writeln!(writer, "BLOCCO_CEDIMENTI_V1")?;
        writeln!(writer, "{}", cs.ed_numcomb)?; writeln!(writer, "{:.6}", cs.ed_step_h_cm)?; writeln!(writer, "{:.6}", cs.ed_perc_incr)?; writeln!(writer, "{}", if cs.ed_criterio {1} else {0})?;
        writeln!(writer, "{}", cs.fox_numcomb)?;
        for f in [cs.fox_ocr, cs.fox_fi, cs.fox_a, cs.fox_k0, cs.fox_v, cs.fox_eed, cs.fox_es, cs.fox_b1, cs.fox_l1] { writeln!(writer, "{:.6}", f)?; }
        writeln!(writer, "{}", cs.fox_reag)?; writeln!(writer, "{}", if cs.fox_qpress_meno_lito {1} else {0})?; writeln!(writer, "{}", if cs.fox_fond_rig {1} else {0})?;
        writeln!(writer, "{}", cs.bow_numcomb)?;
        for f in [cs.bow_ocr, cs.bow_fi, cs.bow_a, cs.bow_k0, cs.bow_v, cs.bow_eed, cs.bow_es, cs.bow_h1, cs.bow_h_str_c, cs.bow_ocr2, cs.bow_fi2, cs.bow_a2, cs.bow_k02, cs.bow_v2, cs.bow_eed2, cs.bow_es2, cs.bow_h2, cs.bow_b1, cs.bow_l1] { writeln!(writer, "{:.6}", f)?; }
        writeln!(writer, "{}", cs.bow_reag)?; writeln!(writer, "{}", if cs.bow_qpress_meno_lito {1} else {0})?; writeln!(writer, "{}", if cs.bow_fond_rig {1} else {0})?;
        writeln!(writer, "{}", cs.mp_numcomb)?;
        for f in [cs.mp_ocr, cs.mp_fi, cs.mp_a, cs.mp_k0, cs.mp_v, cs.mp_eed, cs.mp_e0, cs.mp_k_grad, cs.mp_h_strato] { writeln!(writer, "{:.6}", f)?; }
        writeln!(writer, "{}", if cs.mp_strato_rigido {1} else {0})?; writeln!(writer, "{}", cs.mp_rigidezza_mode)?;
        for f in [cs.mp_e_fond, cs.mp_t_fond, cs.mp_b1, cs.mp_l1] { writeln!(writer, "{:.6}", f)?; }
        writeln!(writer, "{}", cs.mp_reag)?; writeln!(writer, "{}", if cs.mp_qpress_meno_lito {1} else {0})?;
        for i in [cs.bulbo_numcomb as i32, if cs.bulbo_modello_piano_trap {1} else {0}, if cs.bulbo_vista_pianta {1} else {0}, if cs.bulbo_sezione_lungo_l {1} else {0}, cs.bulbo_reag as i32, if cs.bulbo_qpress_meno_lito {1} else {0}, if cs.bulbo_mostra_isobare {1} else {0}, if cs.bulbo_mostra_mappa_colori {1} else {0}, if cs.bulbo_mostra_strati {1} else {0}, cs.bulbo_n_livelli as i32] { writeln!(writer, "{}", i)?; }
        for f in [cs.bulbo_x_sonda, cs.bulbo_perc_limite_lito, cs.bulbo_b1, cs.bulbo_l1] { writeln!(writer, "{:.6}", f)?; }
        writeln!(writer, "BULBO_ELAST")?;
        writeln!(writer, "{}", if cs.bulbo_usa_elastico {1} else {0})?;
        writeln!(writer, "{}", if cs.bulbo_riduzione_3d {1} else {0})?;
        for c in &cs.bulbo_carichi {
            writeln!(writer, "{}", if c.attivo {1} else {0})?;
            for f in [c.xi, c.xf, c.yi, c.yf, c.qi, c.qf, c.zo] { writeln!(writer, "{:.6}", f)?; }
        }
        writeln!(writer, "{}", cs.bulbo_punti.len())?;
        for pt in &cs.bulbo_punti { writeln!(writer, "{}", if pt.attivo {1} else {0})?; writeln!(writer, "{}", pt.nome.replace('\n', " "))?; writeln!(writer, "{:.6}", pt.x_cm)?; writeln!(writer, "{:.6}", pt.z_cm)?; }
        writeln!(writer, "{}", cs.bulbo_verticali.len())?;
        for v in &cs.bulbo_verticali { writeln!(writer, "{}", if v.attivo {1} else {0})?; writeln!(writer, "{}", v.nome.replace('\n', " "))?; writeln!(writer, "{:.6}", v.x_cm)?; writeln!(writer, "{:.6}", v.y_cm)?; }

        if let Some(arr) = &self.utente_stato {
            writeln!(writer, "BLOCCO_UTENTE_V1")?;
            for &v in arr { writeln!(writer, "{:.6}", v)?; }
        }
        Ok(())
    }
}