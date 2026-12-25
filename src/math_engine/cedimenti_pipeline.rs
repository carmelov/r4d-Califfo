use super::*;
use crate::constants::*;
use crate::models::*;
use std::f64::consts::PI;

// ==========================================
// cedimenti_pipeline.rs - Funzioni di cedimento e pipeline di calcolo
// (Fox, Steinbrenner, CedimentoBowles, inserisci_magagna,
//  stratigrafia_vera, determina_bl, definisci_prof, determina_gammafi,
//  pressione_z, riempi_input, calcola_rscorrimento,
//  ny1grado_default, nymrt_default, nykbj_default, QlimOutput)
// ==========================================

// ==========================================
// FUNZIONI DI CEDIMENTO
// ==========================================

// -------------------------------------------------------------------------------------
// Scopo funzione   : Calcola i cedimenti elastici immediati con il metodo di Fox (1948)
//                    Terreno idealizzato come semispazio elastico indefinito
// Parametri formali: B,L dimensioni (efficaci) fondazione
//                    D profondità di imposta fondazione , q=pressione litostatica a D
//                    E modulo di Young terreno, v coefficiente Poisson
// Implementazione  : 22/07/2014
// Autore           : Giuseppe De Mauro
// Ultima modifica  : 22/07/2014
// Motivazione      : Tradotta da VBA in C
// Autore           : Francesco Coppola
// -------------------------------------------------------------------------------------
pub fn Fox(B: f64, L: f64, D: f64, q: f64, E: f64, v: f64) -> f64 {
    let r4 = (B * B + L * L).sqrt();
    let Y1 = B * ((r4 + L) / B).ln() + L * ((r4 + B) / L).ln() - (r4.powi(3) - B.powi(3) - L.powi(3)) / (3.0 * B * L);

    if D == 0.0 {
        2.0 * q * (1.0 - v * v) * Y1 / (PI * E)
    } else {
        let b1 = 3.0 - 4.0 * v;
        let b2 = 5.0 - 12.0 * v + 8.0 * v * v;
        let b3 = -4.0 * v * (1.0 - 2.0 * v);
        let b4 = -1.0 + 4.0 * v - 8.0 * v * v;
        let b5 = -4.0 * (1.0 - 2.0 * v).powi(2);
        let r0 = 2.0 * D;
        let r1 = (B * B + r0 * r0).sqrt();
        let r2 = (L * L + r0 * r0).sqrt();
        let r3 = (B * B + L * L + r0 * r0).sqrt();

        let Y2 = B * ((r3 + L) / r1).ln() + L * ((r3 + B) / r2).ln()
            - (r3.powi(3) - r2.powi(3) - r1.powi(3) + r0.powi(3)) / (3.0 * B * L);
        let Y3 = r0 * r0 * ((L * r1 + r2 * r1) / (L * r0 + r3 * r0)).ln() / B
            + r0 * r0 * ((B * r2 + r1 * r2) / (B * r0 + r3 * r0)).ln() / L;
        let Y4 = r0 * r0 * (r1 + r2 - r3 - r0) / (B * L);
        let Y5 = r0 * (B * L / (r0 * r3)).atan();

        q * (1.0 + v) * (b1 * Y1 + b2 * Y2 + b3 * Y3 + b4 * Y4 + b5 * Y5) / (4.0 * PI * E * (1.0 - v))
    }
}

pub fn Steinbrenner(B: f64, L: f64, H: f64, v: f64) -> f64 {
    let m = L / B;
    let n = H / B;

    let A0 = m * ((1.0 + (m * m + 1.0).sqrt()) * (m * m + n * n).sqrt()).ln()
        - (m * (1.0 + (m * m + n * n + 1.0).sqrt())).ln();
    let A1 = ((m + (m * m + 1.0).sqrt()) * (1.0 + n * n).sqrt()).ln()
        - (m + (m * m + n * n + 1.0).sqrt()).ln();
    let A2 = m / (n * (m * m + n * n + 1.0).sqrt());

    let F1 = (A0 + A1) / PI;
    let F2 = n / (2.0 * PI) * A2.atan();

    F1 + (1.0 - 2.0 * v) / (1.0 - v) * F2
}

//---------------------------------------------------------------------------
pub fn CedimentoBowlesConIf(
    B_sub: f64,
    L_sub: f64,
    B_tot: f64,
    L_tot: f64,
    H: f64,
    qpress: f64,
    Es: f64,
    v: f64,
    Hfond: f64,
) -> f64 {
    let cedim_fox_piano_posa = Fox(B_tot, L_tot, Hfond, qpress, Es, v);
    let cedim_fox_piano_campagna = Fox(B_tot, L_tot, 0.0, qpress, Es, v);
    let cedim_fox_piano_campagna = if cedim_fox_piano_campagna == 0.0 {
        1.0
    } else {
        cedim_fox_piano_campagna
    };

    let ifox = cedim_fox_piano_posa / cedim_fox_piano_campagna;
    let isteinbrenner = Steinbrenner(B_sub, L_sub, H, v);

    qpress * B_sub * (1.0 - v * v) / Es * isteinbrenner * ifox
}

pub fn CedimentoBowles(B: f64, L: f64, H: f64, qpress: f64, Es: f64, v: f64, Hfond: f64) -> f64 {
    CedimentoBowlesConIf(B, L, B, L, H, qpress, Es, v, Hfond)
}

// Controllo per scorrimento, così iq=0.0
// Controlla lo scorrimento
// ==========================================================================
// INSERISCI_MAGAGNA - Sistema di avvisi (traduzione da GlobalMembers.cs)
// ==========================================================================
/// inserisci_magagna(int codice)
/// Replica esatta della funzione C# che popola l'array globale magagna[].
/// In Rust accumula i messaggi in warnings: &mut Vec<String>.
///
/// Scopo funzione   : Registra un inconveniente (magagna) riscontrato durante il calcolo
/// Parametri formali: codice = codice numerico dell'inconveniente (0-26)
///                    warnings = vettore di output per i messaggi
/// Implementazione  : 14/04/2007 (CAP 6.0.2.05)
/// Autore           : Francesco Coppola
/// ---------------------------------------------------------------------------
pub fn inserisci_magagna(codice: i32, warnings: &mut Vec<String>) {
    // Testo quota
    // Controlla se il codice è già presente (evita duplicati, come nel C#)
    let prefix = format!("codice {}:", codice);
    if warnings.iter().any(|w| w.starts_with(&prefix)) {
        return;
    }
    
    let msg = match codice {
        0  => "Dimensioni efficaci: Eccessiva eccentricità rende B' negativo → B'=0",
        1  => "Dimensioni efficaci: Eccessiva eccentricità rende L' negativo → L'=0",
        2  => "Dimensioni efficaci: Eccentricità infinita poichè N=0 → B'=B - L'=L",
        3  => "Ny con Krizek: Krizek fornisce Ny a condizione che fi<=35° → Ny=42.0",
        4  => "(*) Fattori forma sc, sq, sy: (*) Il valore di L è minore di B → (*) Scambiato B con L",
        5  => "(*) Fattori forma sc, sq, sy: (*) Il valore di L' è minore di B' → (*) Scambiato B' con L'",
        6  => "(*) Fattori prof. dc, dq, dy: (*) Il valore di B è maggiore di L → (*) B=L nelle formule",
        7  => "Fattori incl. ic, iq, iy: Il valore di cu è nullo (divisione per zero) → ic=0",
        8  => "Fattori incl. ic, iq, iy: Condizioni NON drenate: Il valore di Vy è nullo → ic=0",
        9  => "Fattori incl. ic, iq, iy: Condizioni drenate: Il valore di V è nullo → ic=1 - iq=1 - iy=1",
        10 => "Fattori incl. ic, iq, iy: Valore di V alto: si ha scorrimento → ic=0 - iq=0 - iy=0",
        11 => "Fattori incl. Ic, Iq, Iy: N=0 e c'=0 evitata divisione per zero → iq=1 - iy=1",
        12 => "Indice di rigidità: c'+sigma*tan(fi)==0: prevenuta una divisione per zero → Ir=1000",
        13 => "Fattori punz. pc, pq, py: Densità relativa superiore a 2/3 → pc=1 - pq=1 - py=1",
        14 => "Fattori punz. pc, pq, py: Indice di rigidità superiore a rigidità critica → pc=1 - pq=1 - py=1",
        15 => "Pressione q - strato equiv.: Spessore totale strati inferiore a quota calcolo di q → Approfondito ultimo strato",
        16 => "(*) qult: (*) Dimensione B' superiore ad L' → (*) B'=L'",
        17 => "qult sismico: kh maggiore di tan(fi) → kh=tan(fi)",
        18 => "qult sismico: N=0: il calcolo di khi determina una divisione per zero → khi=0",
        19 => "Dimensioni efficaci: B' o L' sono risultate nulle → Interruzione del calcolo",
        20 => "Ny con dati interpolati: Angolo d'attrito fuori dai dati di interpolazione → Valore di Ny indefinito",
        21 => "Fattori forma SyL B. H.: Syl è risultato inferiore a 0.6 → Syl=0.6",
        22 => "(*) Angoli [a], [b]: (*) La teoria scelta non gestisce angoli [a] e [b] → (*) [a]=0 - [b]=0",
        23 => "(*) Angolo [b]: (*) La teoria scelta non gestisce l'angolo [b] → (*) [b]=0",
        24 => "(*) Sollecitazioni: (*) La teoria scelta non gestisce momenti e tagli → (*) Mx=My=Vx=Vy=0",
        25 => "Lettura input: La approfondimento D del piano di posa risulta non inserita → D=0",
        26 => "Lettura input: La profondità della falda è maggiore di D+2*B → Falda non considerata",
        _  => "Errore generico",
    };
    warnings.push(format!("{} {}", prefix, msg));
}

// ==========================================================================
// PIPELINE DI CALCOLO END-TO-END
// Traduzione fedele da GlobalMembers.cs con commenti originali
// ==========================================================================

// ---------------------------------------------------------------------------
// Scopo funzione   : Ricostruisce gli strati tenendo conto della falda
// Parametri formali: str = strati originali, drenata = false se NON drenate
//                    pfalda = profondità falda
// Valore restituito: strV = strati modificati con eventuale split alla falda
// Implementazione  : Zax2013
// Autore           : Francesco Coppola
// ---------------------------------------------------------------------------
pub fn stratigrafia_vera(str: &Strati, drenata: bool, pfalda: f64) -> Strati {
    let mut str_v = Strati::default();
    let mut ip = 0i32;
    let mut hstrato = 0.0f64;
    
    // Se strato è uguale a str.nstrati, vuol dire che si è andati in profondità oltre l'input.
    // La parte di terreno che serve nel calcolo avrà caratteristiche pari all'ultimo strato di terreno inserito dall'utente
    // Per prima cosa ricostruisce gli strati tenendo conto della falda
    for k in 0..str.nstrati as usize {
        if hstrato + str.h[k] as f64 <= pfalda {
            // Strato terreno tutto fuori alla falda
            str_v.gamman[k + ip as usize] = str.gamman[k];
            str_v.fi[k + ip as usize] = str.fi[k];
            str_v.C[k + ip as usize] = str.C[k];
            str_v.cu[k + ip as usize] = str.cu[k];
            str_v.h[k + ip as usize] = str.h[k];
            str_v.Eed[k + ip as usize] = str.Eed[k];
            str_v.Dr[k + ip as usize] = str.Dr[k];
        }
        if hstrato < pfalda && hstrato + str.h[k] as f64 > pfalda {
            // Strato terreno parte dentro e fuori falda
            // Divide lo strato in due parti
            str_v.gamman[k + ip as usize] = str.gamman[k];
            str_v.fi[k + ip as usize] = str.fi[k];
            str_v.C[k + ip as usize] = str.C[k];
            str_v.cu[k + ip as usize] = str.cu[k];
            str_v.h[k + ip as usize] = (pfalda - hstrato) as f32;
            str_v.Eed[k + ip as usize] = str.Eed[k];
            str_v.Dr[k + ip as usize] = str.Dr[k];
            ip += 1;
            if !drenata {
                str_v.gamman[k + ip as usize] = str.gammas[k] - 0.001;
            } else {
                str_v.gamman[k + ip as usize] = str.gammas[k];
            }
            str_v.fi[k + ip as usize] = str.fi[k];
            str_v.C[k + ip as usize] = str.C[k];
            str_v.cu[k + ip as usize] = str.cu[k];
            str_v.h[k + ip as usize] = (hstrato + str.h[k] as f64 - pfalda) as f32;
            str_v.Eed[k + ip as usize] = str.Eed[k];
            str_v.Dr[k + ip as usize] = str.Dr[k];
        }
        if hstrato >= pfalda {
            // Strato terreno tutto interno alla falda
            if !drenata {
                str_v.gamman[k + ip as usize] = str.gammas[k] - 0.001;
            } else {
                str_v.gamman[k + ip as usize] = str.gammas[k];
            }
            str_v.fi[k + ip as usize] = str.fi[k];
            str_v.C[k + ip as usize] = str.C[k];
            str_v.cu[k + ip as usize] = str.cu[k];
            str_v.h[k + ip as usize] = str.h[k];
            str_v.Eed[k + ip as usize] = str.Eed[k];
            str_v.Dr[k + ip as usize] = str.Dr[k];
        }
        hstrato += str.h[k] as f64;
    }
    str_v.nstrati = str.nstrati + ip;
    str_v
}

//---------------------------------------------------------------------------
// ---------------------------------------------------------------------------
// Scopo funzione   : Determina B,L,D per la fondazione in base ai carichi
// Parametri formali: inp = input parziale (con teoria, sisma, trsisma già impostati)
//                    Bfond, Lfond, Hfond = geometria fondazione
//                    solltrsisma = flag per teoria sismica globale
// Valore restituito: inp modificato con Bv, Lv, D, Be, Le
// Implementazione  : Zax2013
// Autore           : Francesco Coppola
// ---------------------------------------------------------------------------
pub fn determina_bl(
    mut inp: QLimiteInput,
    Bfond: f64,
    Lfond: f64,
    Hfond: f64,
    solltrsisma: bool,
    warnings: &mut Vec<String>,
) -> QLimiteInput {
    inp.Bv = Bfond; //  / Math.Cos(inp.eta);
    inp.Lv = Lfond;
    inp.D = Hfond;
    
    if inp.sisma <= 1 {
        // Nessuna teoria sismica attiva, oppure teoria sismica cinematica
        if inp.teoria == TERZAGHI {
            inp.Be = inp.Bv;
            inp.Le = inp.Lv;
        } else {
            if inp.N != 0.0 {
                inp.Be = inp.Bv - 2.0 * inp.Mx / inp.N;
                inp.Le = inp.Lv - 2.0 * inp.My / inp.N;
                if inp.Be < 0.0 {
                    inp.Be = 0.0;
                    inserisci_magagna(0, warnings);
                }
                if inp.Le < 0.0 {
                    inp.Le = 0.0;
                    inserisci_magagna(1, warnings);
                }
            } else {
                inp.Be = inp.Bv;
                inp.Le = inp.Lv;
                inserisci_magagna(2, warnings);
            }
        }
    } else {
        // E' stata attivata una teoria sismica globale
        if inp.trsisma == INRZPAOLUCCI {
            inp.Be = inp.Bv;
        } else {
            if inp.N != 0.0 {
                inp.Be = inp.Bv - 2.0 * inp.Mx / inp.N;
            } else {
                inp.Be = inp.Bv;
                inserisci_magagna(2, warnings);
            }
        }
        if inp.N != 0.0 && !solltrsisma {
            inp.Le = inp.Lv - 2.0 * inp.My / inp.N;
            if inp.Le <= 0.0 {
                inp.Le = 0.0;
                inserisci_magagna(1, warnings);
            }
        } else {
            inp.Le = inp.Lv;
            inserisci_magagna(2, warnings);
        }
        if inp.trsisma == INRZREB {
            inp.Be = inp.Bv;
            inp.Le = inp.Lv;
        }
    }
    inp
}

// ---------------------------------------------------------------------------
// Scopo funzione   : Determina il fattore multB per la profondità di influenza
// Parametri formali: str = strati, multb = valore base, criterio = se applicare
//                    Bfond, Hfond = geometria
// Valore restituito: varmultB / Bfond
// Implementazione  : Zax2013
// Autore           : Francesco Coppola
// ---------------------------------------------------------------------------
pub fn definisci_prof(
    str: &Strati,
    multb: f64,
    criterio: bool,
    Bfond: f64,
    Hfond: f64,
) -> f64 {
    if !criterio {
        return multb;
    }
    
    let mut nstrato = 0i32;
    let mut prof = 0.0f64; // Dichiarazione necessaria per il calcolo dello spessore cumulato
        
    // Inizia vedendo lo strato in cui è posizionata la base fondazione
    for k in 0..str.nstrati as usize {
        prof += str.h[k] as f64;
        if Hfond < prof {
            nstrato = k as i32;
            break;
        }
    }
    
    // La base fondazione è dunque nello strato nstrato
    // E lo spessore residuo dello strato è prof-Hfond
    let mut spstrato = prof - Hfond;
    let mut B = Bfond;
#[allow(unused_assignments)]
    let mut h = B / 2.0 * (std::f64::consts::PI / 4.0 + std::f64::consts::PI * str.fi[nstrato as usize] as f64 / 360.0).tan();
    let mut varmultB = 0.0f64;
    let mut ns = nstrato;
    
    while h > spstrato && ns < str.nstrati {
        B *= (h - spstrato) / h;
        varmultB += spstrato;
        ns += 1;
        if ns < str.nstrati {
            #[allow(unused_assignments)]
            { prof += str.h[ns as usize] as f64; }
            spstrato = str.h[ns as usize] as f64;
            h = B / 2.0 * (std::f64::consts::PI / 4.0 + std::f64::consts::PI * str.fi[ns as usize] as f64 / 360.0).tan();
        } else {
            break;
        }
    }
    varmultB += h;
    varmultB / Bfond
}

//---------------------------------------------------------------------------
// ---------------------------------------------------------------------------
// Scopo funzione   : Determina fi del terreno sotto la fondazione (eventualmente stratificato)
//                    Calcola lo strato equivalente per profondità prof_infl
// Parametri formali: inp = input parziale, str = strati, drenata = flag
//                    Hfond, prof_infl = geometria, approccio = 0,1,2 per fattori parziali
//                    m = parametri M
// Valore restituito: inp modificato con gamma2, fi, C, Eed, Dr, Cscorr
// Implementazione  : Zax2013
// Autore           : Francesco Coppola
// ---------------------------------------------------------------------------
pub fn determina_gammafi(
    mut inp: QLimiteInput,
    str: &Strati,
    drenata: bool,
    Hfond: f64,
    prof_infl: f64,
    approccio: i32,
    m: &[ParametriM; 2],
    warnings: &mut Vec<String>,
) -> QLimiteInput {
    let str_v = stratigrafia_vera(str, drenata, 10000.0); // pfalda grande per non splitare
    
    let prof_infl = if prof_infl == 0.0 { 1.0 } else { prof_infl };
    
    // Azzera i parametri geotecnici dello strato equivalente
    inp.gamma2 = 0.0;
    inp.fi = 0.0;
    inp.C = 0.0;
    inp.Eed = 0.0;
    inp.Dr = 0.0;
    inp.Cscorr = 0.0;
    
    let mut profstrato = 0.0f64;
    let mut k_last = 0usize;
    
    for k in 0..str_v.nstrati as usize {
        k_last = k;
        let mut hi: f64;
        if Hfond + prof_infl > profstrato + str_v.h[k] as f64 {
            if k == 0 {
                hi = str_v.h[k] as f64 - Hfond;
            } else {
                hi = str_v.h[k] as f64;
            }
            if profstrato < Hfond {
                hi = profstrato + str_v.h[k] as f64 - Hfond;
            }
        } else {
            if k == 0 {
                hi = prof_infl - profstrato;
            } else {
                hi = Hfond + prof_infl - profstrato;
            }
        }
        if hi < 0.0 { hi = 0.0; }
        if hi > prof_infl { hi = prof_infl; }
        
        inp.gamma2 += str_v.gamman[k] as f64 * hi;
        inp.fi += (str_v.fi[k] as f64 * std::f64::consts::PI / 180.0).tan() * hi;
        if !drenata {
            inp.C += str_v.C[k] as f64 * hi;
        } else {
            inp.C += str_v.cu[k] as f64 * hi;
        }
        inp.Eed += str_v.Eed[k] as f64 * hi;
        inp.Dr += str_v.Dr[k] as f64 * hi;
        profstrato += str_v.h[k] as f64;
    }
    
    if profstrato < Hfond + prof_infl {
        if profstrato < Hfond {
            profstrato = Hfond;
        }
        let mut hi = Hfond + prof_infl - profstrato;
        if hi > prof_infl {
            hi = prof_infl;
        }
        inp.gamma2 += str_v.gamman[k_last] as f64 * hi;
        inp.fi += (str_v.fi[k_last] as f64 * std::f64::consts::PI / 180.0).tan() * hi;
        if !drenata {
            inp.C += str_v.C[k_last] as f64 * hi;
        } else {
            inp.C += str_v.cu[k_last] as f64 * hi;
        }
        inp.Eed += str_v.Eed[k_last] as f64 * hi;
        inp.Dr += str_v.Dr[k_last] as f64 * hi;
        inserisci_magagna(15, warnings);
    }
    
    inp.gamma2 /= prof_infl;
    inp.fi = (inp.fi / prof_infl).atan();
    inp.C /= prof_infl;
    inp.Eed /= prof_infl;
    inp.Dr /= prof_infl;
    
    if drenata {
        inp.fi = 0.0;
    }
    
    // Cerca il terreno dove si trova l'imposta fondazione per assegnare inp.Cscorr
    profstrato = 0.0;
    for k in 0..str_v.nstrati as usize {
        if Hfond >= profstrato + str_v.h[k] as f64 {
            profstrato += str_v.h[k] as f64;
            continue;
        }
        if !drenata {
            inp.Cscorr += str_v.C[k] as f64;
        } else {
            inp.Cscorr += str_v.cu[k] as f64;
        }
        break;
    }
    
    // Infine corregge i vari parametri in funzione dell'approccio normativo
    let (my, mtanfi, mcpk, mcuk) = match approccio {
        0 => (m[0].My as f64, m[0].mtanfi as f64, m[0].mcpk as f64, m[0].mcuk as f64),
        1 => (m[1].My as f64, m[1].mtanfi as f64, m[1].mcpk as f64, m[1].mcuk as f64),
        _ => (m[0].My as f64, m[0].mtanfi as f64, m[0].mcpk as f64, m[0].mcuk as f64),
    };
    
    inp.gamma2 /= my;
    inp.fi = (inp.fi.tan() / mtanfi).atan();
    if !drenata {
        inp.C /= mcpk;
        inp.Cscorr /= mcpk;
        inp.Eed /= mcpk;
    } else {
        inp.C /= mcuk;
        inp.Cscorr /= mcuk;
        inp.Eed /= mcpk;
    }
    
    inp
}

// Quindi determina sovrappressione
//---------------------------------------------------------------------------
// ---------------------------------------------------------------------------
// Scopo funzione   : Calcola la pressione litostatica a profondità z
// Parametri formali: z = profondità, sigma0 = sovraccarico, drenata = flag
//                    approccio = 0,1,2, str = strati, pfalda = profondità falda
//                    m = parametri M
// Valore restituito: sigma + sigma0
// Implementazione  : Zax2013
// Autore           : Francesco Coppola
// ---------------------------------------------------------------------------
pub fn pressione_z(
    z: f64,
    sigma0: f64,
    drenata: bool,
    approccio: i32,
    str: &Strati,
    pfalda: f64,
    m: &[ParametriM; 2],
    warnings: &mut Vec<String>,
) -> f64 {
    let str_v = stratigrafia_vera(str, drenata, pfalda);
    let mut sigma = 0.0f64;
    let mut hstrato = 0.0f64;
    
    for k in 0..str_v.nstrati as usize {
        if hstrato + str_v.h[k] as f64 >= z {
            let my = match approccio {
                0 => m[0].My as f64,
                1 => m[1].My as f64,
                _ => m[0].My as f64,
            };
            sigma += (z - hstrato) * str_v.gamman[k] as f64 / my;
            hstrato += str_v.h[k] as f64;
            break;
        }
        let my = match approccio {
            0 => m[0].My as f64,
            1 => m[1].My as f64,
            _ => m[0].My as f64,
        };
        sigma += str_v.h[k] as f64 * str_v.gamman[k] as f64 / my;
        hstrato += str_v.h[k] as f64;
    }
    
    // Se Z > hstrato vuol dire che l'input è insufficiente, pertanto si 'allunga'
    // il terreno e l'ultima parte di sigma è pari al gamma dell'ultimo strato
    // per l'altezza residua
    if z > hstrato {
        let my = match approccio {
            0 => m[0].My as f64,
            1 => m[1].My as f64,
            _ => m[0].My as f64,
        };
        // Individuazione EedMedioPesato
        // Individuazione fiMedioPesato
        // Per prima cosa controlla in quale strato di terreno si è alla quota z
        sigma += (z - hstrato) * str_v.gamman[str_v.nstrati as usize - 1] as f64 / my;
        inserisci_magagna(15, warnings);
    }
    
    sigma + sigma0
}

// ---------------------------------------------------------------------------
// Scopo funzione   : Riempie la struttura QLimiteInput per il calcolo del qlim
// Parametri formali: gf = geometria, soll = sollecitazioni, numsoll = indice combinazione
//                    teoria = teoria di calcolo, m = parametri M
// Valore restituito: inp = QLimiteInput completo
// Implementazione  : Zax2013
// Autore           : Francesco Coppola
// ---------------------------------------------------------------------------
pub fn riempi_input(
    // Scopo funzione   : Inverte il senso di input del singolo poligono orario
    //                    in antiorario e viceversa
    // Parametri formali: polic il poligono da invertire
    // Valore restituito: il poligono invertito
    // Implementazione  : Luglio 2011
    // Autore           : Zax2010
    // Ultima modifica  : Ottobre 2012
    // Autore           : Zax2010
    gf: &Geometria,
    soll: &Sollecitazioni,
    numsoll: usize,
    teoria: i32,
    m: &[ParametriM; 2],
    warnings: &mut Vec<String>,
) -> QLimiteInput {
    let mut inp = QLimiteInput::default();
    
    // Comincia ad inizializzare la struttura dati di input per il calcolo del qlim
    inp.teoria = teoria;
    inp.ennegamma = gf.ennegamma;
    inp.punz = gf.punz;
    inp.critpunz = gf.critpunz;
    inp.sisma = gf.sisma;
    inp.trsisma = gf.trsisma;
    inp.khk = gf.sis.khk as f64;
    inp.kv = gf.sis.kv as f64;
    
    // Imposta gli angoli base fondazione ed estradosso terre se la teoria li gestisce
    match inp.teoria {
        TERZAGHI | MEYERHOF | RICHARDS | GREEK => {
            inp.eta = 0.0;
            inp.beta = 0.0;
            if gf.alfab + gf.alfap != 0.0 {
                inserisci_magagna(22, warnings);
            }
        }
        BRINCH70 | VESIC | BRINCH61 | ROCCIA | CUSTOM => {
            inp.eta = gf.alfab as f64 * std::f64::consts::PI / 180.0;
            inp.beta = gf.alfap as f64 * std::f64::consts::PI / 180.0;
        }
        EC7 | EC7_2024 => {
            inp.eta = gf.alfab as f64 * std::f64::consts::PI / 180.0;
            inp.beta = 0.0;
            if gf.alfab != 0.0 {
                inserisci_magagna(23, warnings);
            }
        }
        _ => {}
    }
    
    // Per prima cosa determinare inp.multb
    // Per prima cosa determinare inp.multB
    inp.multB = definisci_prof(&gf.str, 2.0, false, gf.Bfond as f64, gf.Hfond as f64);
    
    // Determina fi del terreno sotto la fondazione (eventualmente stratificato)
    inp = determina_gammafi(
        inp,
        &gf.str,
        gf.drenata,
        gf.Hfond as f64,
        inp.multB * gf.Bfond as f64,
        soll.approccio,
        m,
        warnings,
    );
    
    // Calcola pressione a D+B/2 nel terreno per possibile punzonamento
    inp.sigma = pressione_z(
        gf.Hfond as f64 + gf.Bfond as f64 / 2.0,
        gf.q0 as f64,
        gf.drenata,
        soll.approccio,
        &gf.str,
        gf.pfalda as f64,
        m,
        warnings,
    );
    inp.q = pressione_z(
        gf.Hfond as f64,
        gf.q0 as f64,
        gf.drenata,
        soll.approccio,
        &gf.str,
        gf.pfalda as f64,
        m,
        warnings,
    ) * inp.beta.cos();
    
    // Proietta le sollecitazioni lungo il piano di posa della fondazione
    inp.N = (soll.N[numsoll] as f64 * inp.eta.cos() + soll.Vy[numsoll] as f64 * inp.eta.sin()).abs();
    inp.Vx = soll.Vx[numsoll] as f64;
    inp.Vy = (-soll.N[numsoll] as f64 * inp.eta.sin() + soll.Vy[numsoll] as f64 * inp.eta.cos()).abs();
    inp.Mx = soll.Mx[numsoll] as f64;
    inp.My = soll.My[numsoll] as f64;
    
    // Se teoria sismica "globale" non considera inclinazione carichi lungo B
    if gf.sisma == 2 && false {
        inp.My = 0.0;
        inp.Vx = 0.0;
    }
    
    inp.khi = gf.sis.khi as f64;
    
    // Determina B,L,D per la fondazione in base ai carichi
    inp = determina_bl(inp, gf.Bfond as f64, gf.Lfond as f64, gf.Hfond as f64, false, warnings);
    
    // Se teoria Brinch Hansen fa delle scelte
    inp.setC = 0;
    inp.setY = 0;
    if inp.teoria == BRINCH70 && inp.Be * inp.Le != 0.0 {
        let ctx_def = CalcContext::default();
        let scb = Sc(inp.Bv, inp.Lv, inp.Be, inp.Le, inp.D, inp.C, inp.fi, inp.Vx, inp.Vy, inp.N, inp.teoria, &ctx_def);
        let dcb = Dc(inp.D, inp.Bv, inp.Lv, inp.Be, inp.fi, inp.teoria, false, &ctx_def);
        let icb = Ic(inp.Bv, inp.Lv, inp.Be, inp.Le, inp.C, inp.fi, inp.Vx, inp.Vy, inp.N, inp.teoria, &ctx_def);
        let iyb = Iy(inp.Bv, inp.Lv, inp.Be, inp.Le, inp.C, inp.fi, inp.Vx, inp.Vy, inp.N, inp.eta, inp.teoria, &ctx_def);
        let scl = ScL(inp.Be, inp.Le, inp.C, inp.fi, inp.Vx, inp.N);
        let dcl = DcL(inp.D, inp.Lv, inp.Le, inp.fi, false);
        let icl = IcL(inp.Be, inp.Le, inp.C, inp.fi, inp.Vx, inp.N);
        let iyl = IyL(inp.Be, inp.Le, inp.C, inp.fi, inp.Vx, inp.N);
        
        if inp.fi != 0.0 {
            // Situazione drenata
            if scb * dcb * icb <= scl * dcl * icl {
                inp.setC = 0;
            } else {
                inp.setC = 1;
            }
        } else {
            // Situazione NON drenata
            if 1.0 + scb + dcb - icb < 1.0 + scl + dcl - icl {
                inp.setC = 0;
            } else {
                inp.setC = 1;
            }
        }
        
        if inp.fi != 0.0 {
            if iyb * inp.Be <= iyl * inp.Le {
                inp.setY = 0;
            } else {
                inp.setY = 1;
            }
        }
    }
    
    inp
}

// ---------------------------------------------------------------------------
// Scopo funzione   : Calcola la resistenza a scorrimento
// Parametri formali: inp = QLimiteInput, sisma = flag sisma
//                    fattF, fattGst, fattGss, fattCst, fattCss = fattori parziali
//                    scorrBL = flag per dimensioni (false=Be/Le, true=Bv/Lv)
// Valore restituito: rscorr = resistenza a scorrimento
// Implementazione  : Zax2013
// Autore           : Francesco Coppola
// ---------------------------------------------------------------------------
pub fn calcola_rscorrimento(
    inp: &QLimiteInput,
    sisma: i32,
    fattF: f64,
    fattGst: f64,
    fattGss: f64,
    fattCst: f64,
    fattCss: f64,
    scorrBL: bool,
) -> f64 {
    let (b, l) = if !scorrBL {
        (inp.Be, inp.Le)
    } else {
        (inp.Bv, inp.Lv)
    };
    
    if sisma == 0 {
        inp.N * (inp.fi * fattF).tan() / fattGst + fattCst * inp.Cscorr * b * l
    } else {
        inp.N * (inp.fi * fattF).tan() / fattGss + fattCss * inp.Cscorr * b * l
    }
}

// ==========================================================================
// DATI DI INTERPOLAZIONE Ny - Tabella Terzaghi 1° grado (42 punti, 0°-41°)
// ==========================================================================
pub fn ny1grado_default() -> PuntiDiagramma {
    let mut pd = PuntiDiagramma::default();
    pd.numpunti = 42;
    pd.asc[0] = 0.0;  pd.ord[0] = 0.0000;
    pd.asc[1] = 1.0;  pd.ord[1] = 0.1400;
    pd.asc[2] = 2.0;  pd.ord[2] = 0.2800;
    pd.asc[3] = 3.0;  pd.ord[3] = 0.4200;
    pd.asc[4] = 4.0;  pd.ord[4] = 0.5600;
    pd.asc[5] = 5.0;  pd.ord[5] = 0.7000;
    pd.asc[6] = 6.0;  pd.ord[6] = 0.9200;
    pd.asc[7] = 7.0;  pd.ord[7] = 1.1400;
    pd.asc[8] = 8.0;  pd.ord[8] = 1.3600;
    pd.asc[9] = 9.0;  pd.ord[9] = 1.5800;
    pd.asc[10] = 10.0; pd.ord[10] = 1.8000;
    pd.asc[11] = 11.0; pd.ord[11] = 2.2400;
    pd.asc[12] = 12.0; pd.ord[12] = 2.6800;
    pd.asc[13] = 13.0; pd.ord[13] = 3.1200;
    pd.asc[14] = 14.0; pd.ord[14] = 3.5600;
    pd.asc[15] = 15.0; pd.ord[15] = 4.0000;
    pd.asc[16] = 16.0; pd.ord[16] = 4.7000;
    pd.asc[17] = 17.0; pd.ord[17] = 5.4000;
    pd.asc[18] = 18.0; pd.ord[18] = 6.1000;
    pd.asc[19] = 19.0; pd.ord[19] = 6.8000;
    pd.asc[20] = 20.0; pd.ord[20] = 7.5000;
    pd.asc[21] = 21.0; pd.ord[21] = 8.0560;
    pd.asc[22] = 22.0; pd.ord[22] = 8.6120;
    pd.asc[23] = 23.0; pd.ord[23] = 9.1680;
    pd.asc[24] = 24.0; pd.ord[24] = 9.7240;
    pd.asc[25] = 25.0; pd.ord[25] = 10.2800;
    pd.asc[26] = 26.0; pd.ord[26] = 11.8240;
    pd.asc[27] = 27.0; pd.ord[27] = 13.3680;
    pd.asc[28] = 28.0; pd.ord[28] = 14.9120;
    pd.asc[29] = 29.0; pd.ord[29] = 16.4560;
    pd.asc[30] = 30.0; pd.ord[30] = 18.0000;
    pd.asc[31] = 31.0; pd.ord[31] = 20.8000;
    pd.asc[32] = 32.0; pd.ord[32] = 23.6000;
    pd.asc[33] = 33.0; pd.ord[33] = 26.4000;
    pd.asc[34] = 34.0; pd.ord[34] = 29.2000;
    pd.asc[35] = 35.0; pd.ord[35] = 32.0000;
    pd.asc[36] = 36.0; pd.ord[36] = 36.8000;
    pd.asc[37] = 37.0; pd.ord[37] = 41.6000;
    pd.asc[38] = 38.0; pd.ord[38] = 46.4000;
    pd.asc[39] = 39.0; pd.ord[39] = 51.2000;
    pd.asc[40] = 40.0; pd.ord[40] = 56.0000;
    pd.asc[41] = 41.0; pd.ord[41] = 64.8000;
    pd
}

pub fn nymrt_default() -> PuntiDiagramma {
    let mut pd = PuntiDiagramma::default();
    pd.numpunti = 61;
    pd.asc[0] = 0.0; pd.ord[0] = 0.0000;
    pd.asc[1] = 1.0; pd.ord[1] = 0.0118;
    pd.asc[2] = 2.0; pd.ord[2] = 0.0286;
    pd.asc[3] = 3.0; pd.ord[3] = 0.0506;
    pd.asc[4] = 4.0; pd.ord[4] = 0.0786;
    pd.asc[5] = 5.0; pd.ord[5] = 0.1134;
    pd.asc[6] = 6.0; pd.ord[6] = 0.1560;
    pd.asc[7] = 7.0; pd.ord[7] = 0.2078;
    pd.asc[8] = 8.0; pd.ord[8] = 0.2701;
    pd.asc[9] = 9.0; pd.ord[9] = 0.3445;
    pd.asc[10] = 10.0; pd.ord[10] = 0.4332;
    pd.asc[11] = 11.0; pd.ord[11] = 0.5382;
    pd.asc[12] = 12.0; pd.ord[12] = 0.6622;
    pd.asc[13] = 13.0; pd.ord[13] = 0.8083;
    pd.asc[14] = 14.0; pd.ord[14] = 0.9799;
    pd.asc[15] = 15.0; pd.ord[15] = 1.1814;
    pd.asc[16] = 16.0; pd.ord[16] = 1.4175;
    pd.asc[17] = 17.0; pd.ord[17] = 1.6939;
    pd.asc[18] = 18.0; pd.ord[18] = 2.0175;
    pd.asc[19] = 19.0; pd.ord[19] = 2.3960;
    pd.asc[20] = 20.0; pd.ord[20] = 2.8389;
    pd.asc[21] = 21.0; pd.ord[21] = 3.3574;
    pd.asc[22] = 22.0; pd.ord[22] = 3.9645;
    pd.asc[23] = 23.0; pd.ord[23] = 4.6760;
    pd.asc[24] = 24.0; pd.ord[24] = 5.5108;
    pd.asc[25] = 25.0; pd.ord[25] = 6.4913;
    pd.asc[26] = 26.0; pd.ord[26] = 7.6447;
    pd.asc[27] = 27.0; pd.ord[27] = 9.0036;
    pd.asc[28] = 28.0; pd.ord[28] = 10.6076;
    pd.asc[29] = 29.0; pd.ord[29] = 12.5050;
    pd.asc[30] = 30.0; pd.ord[30] = 14.7543;
    pd.asc[31] = 31.0; pd.ord[31] = 17.4275;
    pd.asc[32] = 32.0; pd.ord[32] = 20.6131;
    pd.asc[33] = 33.0; pd.ord[33] = 24.4203;
    pd.asc[34] = 34.0; pd.ord[34] = 28.9849;
    pd.asc[35] = 35.0; pd.ord[35] = 34.4761;
    pd.asc[36] = 36.0; pd.ord[36] = 41.1059;
    pd.asc[37] = 37.0; pd.ord[37] = 49.1416;
    pd.asc[38] = 38.0; pd.ord[38] = 58.9219;
    pd.asc[39] = 39.0; pd.ord[39] = 70.8787;
    pd.asc[40] = 40.0; pd.ord[40] = 85.5656;
    pd.asc[41] = 41.0; pd.ord[41] = 103.697;
    pd.asc[42] = 42.0; pd.ord[42] = 126.203;
    pd.asc[43] = 43.0; pd.ord[43] = 154.3;
    pd.asc[44] = 44.0; pd.ord[44] = 189.592;
    pd.asc[45] = 45.0; pd.ord[45] = 234.213;
    pd.asc[46] = 46.0; pd.ord[46] = 291.026;
    pd.asc[47] = 47.0; pd.ord[47] = 363.907;
    pd.asc[48] = 48.0; pd.ord[48] = 458.15;
    pd.asc[49] = 49.0; pd.ord[49] = 581.067;
    pd.asc[50] = 50.0; pd.ord[50] = 742.863;
    pd.asc[51] = 51.0; pd.ord[51] = 957.947;
    pd.asc[52] = 52.0; pd.ord[52] = 1246.92;
    pd.asc[53] = 53.0; pd.ord[53] = 1639.63;
    pd.asc[54] = 54.0; pd.ord[54] = 2179.93;
    pd.asc[55] = 55.0; pd.ord[55] = 2933.25;
    pd.asc[56] = 56.0; pd.ord[56] = 3998.85;
    pd.asc[57] = 57.0; pd.ord[57] = 5529.93;
    pd.asc[58] = 58.0; pd.ord[58] = 7767.58;
    pd.asc[59] = 59.0; pd.ord[59] = 11099.1;
    pd.asc[60] = 60.0; pd.ord[60] = 16161.0000;
    pd
}

/// Curva Ny di Kumbhojkar (1993), ASCE J. Geotech. Engrg., Vol. 119, No. 3, Tables 3 & 4 (0°..53°, passo 0.5° oltre 35°)
pub fn nykbj_default() -> PuntiDiagramma {
    let mut pd = PuntiDiagramma::default();
    pd.numpunti = 72;
    pd.asc[0] = 0.0; pd.ord[0] = 0.000;
    pd.asc[1] = 1.0; pd.ord[1] = 0.014;
    pd.asc[2] = 2.0; pd.ord[2] = 0.035;
    pd.asc[3] = 3.0; pd.ord[3] = 0.063;
    pd.asc[4] = 4.0; pd.ord[4] = 0.099;
    pd.asc[5] = 5.0; pd.ord[5] = 0.144;
    pd.asc[6] = 6.0; pd.ord[6] = 0.200;
    pd.asc[7] = 7.0; pd.ord[7] = 0.267;
    pd.asc[8] = 8.0; pd.ord[8] = 0.348;
    pd.asc[9] = 9.0; pd.ord[9] = 0.444;
    pd.asc[10] = 10.0; pd.ord[10] = 0.559;
    pd.asc[11] = 11.0; pd.ord[11] = 0.694;
    pd.asc[12] = 12.0; pd.ord[12] = 0.854;
    pd.asc[13] = 13.0; pd.ord[13] = 1.041;
    pd.asc[14] = 14.0; pd.ord[14] = 1.262;
    pd.asc[15] = 15.0; pd.ord[15] = 1.520;
    pd.asc[16] = 16.0; pd.ord[16] = 1.822;
    pd.asc[17] = 17.0; pd.ord[17] = 2.175;
    pd.asc[18] = 18.0; pd.ord[18] = 2.589;
    pd.asc[19] = 19.0; pd.ord[19] = 3.074;
    pd.asc[20] = 20.0; pd.ord[20] = 3.641;
    pd.asc[21] = 21.0; pd.ord[21] = 4.305;
    pd.asc[22] = 22.0; pd.ord[22] = 5.085;
    pd.asc[23] = 23.0; pd.ord[23] = 6.000;
    pd.asc[24] = 24.0; pd.ord[24] = 7.076;
    pd.asc[25] = 25.0; pd.ord[25] = 8.342;
    pd.asc[26] = 26.0; pd.ord[26] = 9.836;
    pd.asc[27] = 27.0; pd.ord[27] = 11.602;
    pd.asc[28] = 28.0; pd.ord[28] = 13.693;
    pd.asc[29] = 29.0; pd.ord[29] = 16.175;
    pd.asc[30] = 30.0; pd.ord[30] = 19.129;
    pd.asc[31] = 31.0; pd.ord[31] = 22.653;
    pd.asc[32] = 32.0; pd.ord[32] = 26.871;
    pd.asc[33] = 33.0; pd.ord[33] = 31.935;
    pd.asc[34] = 34.0; pd.ord[34] = 38.035;
    pd.asc[35] = 35.0; pd.ord[35] = 45.410;
    pd.asc[36] = 35.5; pd.ord[36] = 49.666;
    pd.asc[37] = 36.0; pd.ord[37] = 54.360;
    pd.asc[38] = 36.5; pd.ord[38] = 59.541;
    pd.asc[39] = 37.0; pd.ord[39] = 65.266;
    pd.asc[40] = 37.5; pd.ord[40] = 71.599;
    pd.asc[41] = 38.0; pd.ord[41] = 78.614;
    pd.asc[42] = 38.5; pd.ord[42] = 86.392;
    pd.asc[43] = 39.0; pd.ord[43] = 95.028;
    pd.asc[44] = 39.5; pd.ord[44] = 104.627;
    pd.asc[45] = 40.0; pd.ord[45] = 115.311;
    pd.asc[46] = 40.5; pd.ord[46] = 127.219;
    pd.asc[47] = 41.0; pd.ord[47] = 140.509;
    pd.asc[48] = 41.5; pd.ord[48] = 155.363;
    pd.asc[49] = 42.0; pd.ord[49] = 171.990;
    pd.asc[50] = 42.5; pd.ord[50] = 190.628;
    pd.asc[51] = 43.0; pd.ord[51] = 211.556;
    pd.asc[52] = 43.5; pd.ord[52] = 235.091;
    pd.asc[53] = 44.0; pd.ord[53] = 261.603;
    pd.asc[54] = 44.5; pd.ord[54] = 291.521;
    pd.asc[55] = 45.0; pd.ord[55] = 325.342;
    pd.asc[56] = 45.5; pd.ord[56] = 363.647;
    pd.asc[57] = 46.0; pd.ord[57] = 407.113;
    pd.asc[58] = 46.5; pd.ord[58] = 456.532;
    pd.asc[59] = 47.0; pd.ord[59] = 512.836;
    pd.asc[60] = 47.5; pd.ord[60] = 577.119;
    pd.asc[61] = 48.0; pd.ord[61] = 650.673;
    pd.asc[62] = 48.5; pd.ord[62] = 735.026;
    pd.asc[63] = 49.0; pd.ord[63] = 831.990;
    pd.asc[64] = 49.5; pd.ord[64] = 943.723;
    pd.asc[65] = 50.0; pd.ord[65] = 1072.797;
    pd.asc[66] = 50.5; pd.ord[66] = 1222.294;
    pd.asc[67] = 51.0; pd.ord[67] = 1395.915;
    pd.asc[68] = 51.5; pd.ord[68] = 1598.12;
    pd.asc[69] = 52.0; pd.ord[69] = 1834.301;
    pd.asc[70] = 52.5; pd.ord[70] = 2111.003;
    pd.asc[71] = 53.0; pd.ord[71] = 2436.199;
    pd
}

pub struct QlimOutput {
    pub qult: f64,
    pub pc: f64,
    pub pq: f64,
    pub py: f64,
    pub ec: f64,
    pub eq: f64,
    pub ey: f64,
}

// ==========================================================================
// Cedimento elastico con metodo di Mayne & Poulos (1999)
// Rif.: Mayne P.W. & Poulos H.G. (1999), "Approximate Displacement Influence
// Factors for Elastic Shallow Foundations", ASCE J. Geotech. Geoenviron. Eng.,
// Vol. 125, No. 6, pp. 453-460.
// ==========================================================================

/// Risultato dettagliato del calcolo dei cedimenti secondo Mayne & Poulos (1999)
#[derive(Debug, Clone, Copy, Default)]
pub struct MaynePoulosOutput {
    /// Cedimento elastico verticale w (in cm)
    pub w: f64,
    /// Diametro equivalente della fondazione d_eq = sqrt(4 * B * L / pi) (in cm)
    pub d_eq: f64,
    /// Fattore di influenza di Gibson I_G (eterogeneita' E(z) = E0 + k*z e spessore finito H)
    pub i_g: f64,
    /// Fattore di rigidezza della fondazione I_F
    pub i_f: f64,
    /// Fattore di approfondimento (embedment) I_E
    pub i_e: f64,
    /// Fattore di rigidezza relativa K_F (0 = flessibile, inf = rigida)
    pub k_f: f64,
}

/// Calcola il cedimento elastico con la formula di Mayne & Poulos (1999):
///   w = (q_net * d_eq * I_G * I_F * I_E / E0) * (1 - v^2)
///
/// Parametri (unita' interne CALIFFO: cm, daN/cm^2, daN/cm^3):
/// - `b`, `l`: dimensioni dell'impronta reagente (cm)
/// - `d`: profondita' del piano di posa (cm)
/// - `q_net`: pressione netta agente alla base della fondazione (daN/cm^2)
/// - `e0`: modulo elastico di Young al piano di posa z = 0 (daN/cm^2)
/// - `k_grad`: gradiente lineare di incremento del modulo elastico con la profondita' dE/dz (daN/cm^3)
/// - `v`: coefficiente di Poisson (adimensionale)
/// - `h_strato`: spessore dello strato deformabile fino al banco rigido (cm); <= 0 indica semispazio infinito
/// - `rigidezza_mode`: 0 = Flessibile (K_F = 0), 1 = Rigida (K_F = inf -> I_F = pi/4), 2 = Rigidezza finita (da `e_fond` e `t_fond`)
/// - `e_fond`: modulo elastico del materiale della fondazione, es. calcestruzzo (daN/cm^2)
/// - `t_fond`: spessore della fondazione (cm)
#[allow(clippy::too_many_arguments)]
pub fn MaynePoulos(
    b: f64,
    l: f64,
    d: f64,
    q_net: f64,
    e0: f64,
    k_grad: f64,
    v: f64,
    h_strato: f64,
    rigidezza_mode: usize,
    e_fond: f64,
    t_fond: f64,
) -> MaynePoulosOutput {
    if b <= 0.0 || l <= 0.0 || e0 <= 0.0 {
        return MaynePoulosOutput::default();
    }

    // Diametro equivalente d_eq = sqrt(4 * Area / pi)
    let area = b * l;
    let d_eq = (4.0 * area / PI).sqrt().max(1e-6);

    // 1) Fattore di influenza di Gibson I_G dall'abaco di Mayne & Poulos (1999), Fig. 5
    //    (interpolazione bilineare su log10(beta) e h/d_eq)
    let k_pos = k_grad.max(0.0);
    let beta = if k_pos <= 1e-12 { 1.0e6 } else { (e0 / (k_pos * d_eq)).clamp(0.01, 1.0e6) };
    let h_ratio = if h_strato > 0.0 { (h_strato / d_eq).clamp(0.1, 1.0e4) } else { 1.0e4 };

    // Griglia log10(beta) per beta = [0.01, 0.02, 0.05, 0.1, 0.2, 0.5, 1, 2, 5, 10, 20, 50, 100, inf]
    // I nodi sono calcolati esattamente come log10(beta) (log10(2) e log10(5) esatti)
    // per evitare approssimazioni decimali tronche sui valori della griglia.
    let l2 = f64::log10(2.0);
    let l5 = f64::log10(5.0);
    let log_b = [
        -2.0, l2 - 2.0, l5 - 2.0, -1.0, l2 - 1.0, l5 - 1.0,
        0.0, l2, l5, 1.0, l2 + 1.0, l5 + 1.0, 2.0, 6.0,
    ];
    // Griglia h/d_eq = [0.1, 0.2, 0.5, 1.0, 1.45, 2.0, 3.0, 5.0, 10.0, inf]
    const H_R: [f64; 10] = [0.1, 0.2, 0.5, 1.0, 1.45, 2.0, 3.0, 5.0, 10.0, 1.0e4];
    // Valori I_G(h/d_eq, beta) da Mayne & Poulos (1999) Fig. 5 / Das & Sobhan Fig. 11.6
    const IG_TAB: [[f64; 14]; 10] = [
        // h/d = 0.1
        [0.048, 0.068, 0.095, 0.115, 0.130, 0.145, 0.152, 0.157, 0.160, 0.162, 0.163, 0.164, 0.165, 0.165],
        // h/d = 0.2
        [0.065, 0.098, 0.150, 0.195, 0.235, 0.275, 0.298, 0.312, 0.322, 0.326, 0.328, 0.330, 0.330, 0.331],
        // h/d = 0.5
        [0.082, 0.132, 0.220, 0.305, 0.390, 0.480, 0.535, 0.572, 0.598, 0.608, 0.614, 0.618, 0.620, 0.622],
        // h/d = 1.0
        [0.088, 0.142, 0.240, 0.335, 0.430, 0.535, 0.600, 0.645, 0.675, 0.686, 0.693, 0.698, 0.700, 0.702],
        // h/d = 1.45 (rif. Das & Sobhan Ex. 11.2: beta=13.04 -> 0.740; beta=inf -> 0.758)
        [0.090, 0.148, 0.254, 0.358, 0.462, 0.578, 0.648, 0.695, 0.728, 0.737, 0.745, 0.751, 0.754, 0.758],
        // h/d = 2.0
        [0.092, 0.154, 0.268, 0.382, 0.495, 0.620, 0.698, 0.750, 0.788, 0.800, 0.808, 0.814, 0.817, 0.820],
        // h/d = 3.0
        [0.094, 0.160, 0.285, 0.414, 0.548, 0.696, 0.788, 0.850, 0.894, 0.909, 0.918, 0.924, 0.927, 0.929],
        // h/d = 5.0
        [0.095, 0.162, 0.290, 0.422, 0.560, 0.714, 0.808, 0.872, 0.918, 0.934, 0.943, 0.950, 0.953, 0.955],
        // h/d = 10.0
        [0.095, 0.163, 0.293, 0.427, 0.568, 0.725, 0.822, 0.888, 0.935, 0.951, 0.961, 0.968, 0.971, 0.974],
        // h/d = inf (semispazio infinito)
        [0.096, 0.165, 0.296, 0.432, 0.576, 0.736, 0.835, 0.903, 0.952, 0.969, 0.980, 0.988, 0.992, 1.000],
    ];

    let lb = beta.log10().clamp(-2.0, 6.0);
    let mut ib = 0;
    while ib + 1 < log_b.len() - 1 && lb > log_b[ib + 1] { ib += 1; }
    let tb = ((lb - log_b[ib]) / (log_b[ib + 1] - log_b[ib])).clamp(0.0, 1.0);

    let mut ih = 0;
    while ih + 1 < H_R.len() - 1 && h_ratio > H_R[ih + 1] { ih += 1; }
    let th = ((h_ratio - H_R[ih]) / (H_R[ih + 1] - H_R[ih])).clamp(0.0, 1.0);

    let v00 = IG_TAB[ih][ib];
    let v01 = IG_TAB[ih][ib + 1];
    let v10 = IG_TAB[ih + 1][ib];
    let v11 = IG_TAB[ih + 1][ib + 1];
    let i_g = (1.0 - th) * ((1.0 - tb) * v00 + tb * v01) + th * ((1.0 - tb) * v10 + tb * v11);

    // 2) Fattore di rigidezza della fondazione I_F = pi/4 + 1 / (4.6 + 10 * K_F)
    let e0_av = e0 + k_pos * (0.5 * d_eq);
    let (k_f, i_f) = match rigidezza_mode {
        0 => {
            // Flessibile (K_F = 0 -> I_F = pi/4 + 1/4.6 ≈ 1.0028)
            (0.0, PI / 4.0 + 1.0 / 4.6)
        }
        1 => {
            // Perfettamente rigida (K_F -> inf -> I_F = pi/4 ≈ 0.7854)
            (f64::INFINITY, PI / 4.0)
        }
        _ => {
            // Rigidezza finita: K_F = (E_fond / E0_av) * (2 * t / d_eq)^3
            let kf = if t_fond > 0.0 && e_fond > 0.0 && e0_av > 0.0 {
                (e_fond / e0_av) * (2.0 * t_fond / d_eq).powi(3)
            } else {
                0.0
            };
            (kf, PI / 4.0 + 1.0 / (4.6 + 10.0 * kf))
        }
    };

    // 3) Fattore di approfondimento (embedment) I_E
    let i_e = if d > 0.0 {
        let denom = 3.5 * (1.22 * v - 0.4).exp() * (d_eq / d + 1.6);
        (1.0 - 1.0 / denom).clamp(0.1, 1.0)
    } else {
        1.0
    };

    let w = (q_net * d_eq * i_g * i_f * i_e / e0) * (1.0 - v * v);
    MaynePoulosOutput {
        w,
        d_eq,
        i_g,
        i_f,
        i_e,
        k_f,
    }
}
