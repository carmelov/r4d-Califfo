// src/models.rs
/* ------------------------------------------------ /
/ Header file progetto CALIFFO 1.0                 /
/ Zax2013 05/12/2012                               /
/ ------------------------------------------------ */
// Traduzione da CaliffoPrinc_h.cs
// I nomi delle variabili sono mantenuti in PascalCase come nell'originale C#
// per facilitare la corrispondenza 1:1 con il codice sorgente.
//
// NOTA SUI TIPI:
// - f32 nelle struct di input/file .clf  -> corrisponde al "float" del C#
// - f64 in QLimiteInput                  -> calcoli interni in doppia precisione
//   (i valori vengono convertiti in f32 solo in lettura/scrittura file)
//
// NOTA SUI DEFAULT:
// - I valori di default sono allineati esattamente alla funzione Azzera_dati()
//   del C# originale (GlobalMembers.cs).

#![allow(non_snake_case)]

use crate::constants::*;

// ==========================================================================
// public class Unita_misura
// ==========================================================================
/// Unità di misura
/// // unita[0]=unità misura lunghezze
/// // unita[1]=unità misura forze
/// // unita[2]=unità misura momenti
/// // unita[3]=unità misura tensioni
/// // unita[4]=unità misura volumi
#[derive(Debug, Clone)]
pub struct UnitaMisura {
    pub fattU: f32,
    pub descr: String,
    pub digit: i32,
}

impl Default for UnitaMisura {
    fn default() -> Self {
        Self {
            fattU: 1.0,
            descr: String::new(),
            digit: 0,
        }
    }
}

// ==========================================================================
// public class Strati
// ==========================================================================
/// Strati del terreno
/// NMAXSTR + 1 perché serve nel caso di presenza di falda
#[derive(Debug, Clone, Copy)]
pub struct Strati {
    pub gamman: [f32; NMAXSTR + 1], // Peso specifico 'naturale' del terreno singolo strato
    pub gammas: [f32; NMAXSTR + 1], // Peso specifico 'saturo' del terreno singolo strato
    pub fi: [f32; NMAXSTR + 1],     // Angolo di attrito interno in condizioni drenate singolo strato
    pub C: [f32; NMAXSTR + 1],      // Coesione drenata singolo strato
    pub cu: [f32; NMAXSTR + 1],     // Coesione non drenata singolo strato
    pub h: [f32; NMAXSTR + 1],      // Spessore singolo strato
    pub Eed: [f32; NMAXSTR + 1],    // Modulo edometrico singolo strato
    pub Dr: [f32; NMAXSTR + 1],     // Densità relativa strato
    pub nstrati: i32,               // Numero di Strati di terreno
}

impl Default for Strati {
    fn default() -> Self {
        // Allineato a Azzera_dati() del C#
        let mut s = Self {
            gamman: [0.0; NMAXSTR + 1],
            gammas: [0.0; NMAXSTR + 1],
            fi: [0.0; NMAXSTR + 1],
            C: [0.0; NMAXSTR + 1],
            cu: [0.0; NMAXSTR + 1],
            h: [0.0; NMAXSTR + 1],
            Eed: [0.0; NMAXSTR + 1],
            Dr: [0.0; NMAXSTR + 1],
            nstrati: 1,
        };
        // Valori strato 0 da Azzera_dati()
        s.gamman[0] = 0.0018;
        s.gammas[0] = 0.0018;
        s.fi[0] = 25.0;
        s.C[0] = 0.2;
        s.cu[0] = 1.2;
        s.h[0] = 600.0;
        s.Eed[0] = 500.0;
        s.Dr[0] = 0.9;
        s
    }
}

// ==========================================================================
// public class dati_sismici  (classe nidificata in Geometria)
// ==========================================================================
/// Dati sismici del sito
#[derive(Debug, Clone, Copy)]
pub struct DatiSismici {
    pub latid: f32,
    pub longit: f32,
    pub cat_terre: i32,
    pub slu: i32,
    pub vn: f32,
    pub classe: i32,
    pub topog: i32,
    pub st: f32,
    pub khi: f32,      // Ss*St*ag_max/g
    pub khk: f32,      // Ss*St*Beta*ag_max/g
    pub kv: f32,
    pub nobeta: bool,
    pub azzkv: bool,
    pub scltkhi: i32,  // Scelta di khi, 0=quello calcolato, 1=rapporto Vy/N
}

impl Default for DatiSismici {
    fn default() -> Self {
        // Valori da GlobalMembers.Azzera_dati()
        Self {
            latid: 38.0,
            longit: 12.5,
            cat_terre: 0,
            slu: 2,
            vn: 50.0,
            classe: 1,
            topog: 0,
            st: 1.0,
            khi: 0.050,
            khk: 0.010,
            kv: 0.005,
            nobeta: false,
            azzkv: false,
            scltkhi: 0,
        }
    }
}

// ==========================================================================
// public class modulo_G  (classe nidificata in Geometria)
// ==========================================================================
/// Determinazione manuale del modulo di taglio G
#[derive(Debug, Clone, Copy)]
pub struct ModuloG {
    pub fi: f32,
    pub Eed: f32,
    pub OCR: f32,
    pub alfa: f32,
    pub k0: f32,
    pub ni: f32,
    pub Es: f32,
    pub G: f32,
    pub manual: bool,
}

impl Default for ModuloG {
    fn default() -> Self {
        // Valori da GlobalMembers.Azzera_dati()
        Self {
            fi: 25.0,
            Eed: 500.0,
            OCR: 1.0,
            alfa: 0.423,
            k0: 0.577,
            ni: 0.366,
            Es: 288.6563,
            G: 105.6546,
            manual: false,
        }
    }
}

// ==========================================================================
// public class Geometria
// ==========================================================================
/// Geometria della fondazione e dati generali del terreno
#[derive(Debug, Clone)]
pub struct Geometria {
    pub teoria: i32,
    pub Bfond: f32,
    pub Lfond: f32,
    pub Hfond: f32,
    pub alfab: f32,     // inclinazione base rispetto orizzontale
    pub alfap: f32,     // inclinazione terre rispetto orizzontale
    pub q0: f32,        // Carico permanente uniforme su estradosso terreno
    pub str: Strati,    // Strati del terreno
    pub pfalda: f32,    // Profondità falda
    pub drenata: bool,  // 0=condizioni drenate 1=condizioni NON drenate
    pub punz: bool,     // 0=non considerare punzonamento 1=considerare punzonamento
    pub critpunz: i32,  // 0=Terzaghi - 1=Vesic (semplice) - 2=Vesic (rigid)
    pub x: [f32; 100],
    pub y: [f32; 100],
    pub selez: [i32; 100],
    pub numv: i32,
    pub xpf: [f32; NMAXFRZ],
    pub ypf: [f32; NMAXFRZ],
    pub selezpf: [i32; NMAXFRZ],
    pub numpf: i32,
    pub alfaprinc: f32, // Inclinazione assi principali fondazione equivalente rispetto ad assi X-Y
    pub ennegamma: i32,
    pub sisma: i32,     // 0=nessuna azione sismica 1=teoria sismica "cinematica" 2=teoria sismica "globale"
    pub trsisma: i32,   // teoria sismica
    pub rdq: f32,       // RDQ per teoria Roccia
    pub sis: DatiSismici,
    pub manG: ModuloG,
}

impl Default for Geometria {
    fn default() -> Self {
        // Allineato a Azzera_dati() del C#
        Self {
            teoria: TERZAGHI,
            ennegamma: STANDARD,
            sisma: 0,
            trsisma: CINPSEUDO,
            Bfond: 100.0,
            Lfond: 200.0,
            Hfond: 50.0,
            alfab: 0.0,
            alfap: 0.0,
            q0: 0.0,
            str: Strati::default(),
            pfalda: 1000.0,
            drenata: false,
            punz: false,
            critpunz: 0,
            x: [0.0; 100],
            y: [0.0; 100],
            selez: [0; 100],
            numv: 0,
            xpf: [0.0; NMAXFRZ],
            ypf: [0.0; NMAXFRZ],
            selezpf: [0; NMAXFRZ],
            numpf: 0,
            alfaprinc: 0.0,
            rdq: 0.55,
            sis: DatiSismici::default(),
            manG: ModuloG::default(),
        }
    }
}

// ==========================================================================
// public class Sollecitazioni
// ==========================================================================
/// Sollecitazioni (carichi) su intradosso fondazione
#[derive(Debug, Clone, Copy)]
pub struct Sollecitazioni {
    pub N: [f32; NMAXCOMB],
    pub Mx: [f32; NMAXCOMB],
    pub My: [f32; NMAXCOMB],
    pub Vx: [f32; NMAXCOMB],
    pub Vy: [f32; NMAXCOMB],
    pub numsoll: i32,
    pub approccio: i32,
    pub visXYLB: i32, // 0=visualizzazione secondo gli assi X-Y; 1=visualizzazione secondo gli assi L-B
    pub mb: [f32; NMAXCOMB],
    pub ml: [f32; NMAXCOMB],
    pub vl: [f32; NMAXCOMB],
    pub vb: [f32; NMAXCOMB],
}

impl Default for Sollecitazioni {
    fn default() -> Self {
        // Allineato a Azzera_dati() del C#
        Self {
            N: [0.0; NMAXCOMB],
            Mx: [0.0; NMAXCOMB],
            My: [0.0; NMAXCOMB],
            Vx: [0.0; NMAXCOMB],
            Vy: [0.0; NMAXCOMB],
            numsoll: 1,
            approccio: 2,
            visXYLB: 0,
            mb: [0.0; NMAXCOMB],
            ml: [0.0; NMAXCOMB],
            vl: [0.0; NMAXCOMB],
            vb: [0.0; NMAXCOMB],
        }
    }
}

// ==========================================================================
// public class ParametriM
// ==========================================================================
/// Parametri M di normativa (fattori parziali sui materiali)
#[derive(Debug, Clone, Copy)]
pub struct ParametriM {
    pub mtanfi: f32,
    pub mcpk: f32,
    pub mcuk: f32,
    pub My: f32,
}

impl Default for ParametriM {
    fn default() -> Self {
        Self {
            mtanfi: 1.0,
            mcpk: 1.0,
            mcuk: 1.0,
            My: 1.0,
        }
    }
}

// ==========================================================================
// public class ParametriR
// ==========================================================================
/// Parametri R di normativa (fattori di sicurezza)
#[derive(Debug, Clone, Copy)]
pub struct ParametriR {
    pub R1: f32,
    pub R2: f32,
    pub R3: f32,
}

impl Default for ParametriR {
    fn default() -> Self {
        Self {
            R1: 1.0,
            R2: 1.0,
            R3: 1.0,
        }
    }
}

// ==========================================================================
// public class Q_limite_input
// ==========================================================================
/// Input per il calcolo del Qlim
/// (in Rust i campi sono f64 per la precisione dei calcoli intermedi)
#[derive(Debug, Clone, Copy)]
pub struct QLimiteInput {
    pub Bv: f64,        // Base vera della fondazione
    pub Lv: f64,        // Lunghezza vera della fondazione
    pub Be: f64,        // Base effettiva (per eccentricità) della fondazione
    pub Le: f64,        // Lunghezza effettiva (per eccentricità) della fondazione
    pub D: f64,         // Profondità fondazione
    pub q: f64,         // Pressione litostatica imposta fondazione
    pub gamma2: f64,    // Peso specifico terreno fondazione
    pub fi: f64,        // Angolo d'attrito interno terreno fondazione
    pub C: f64,         // Coesione (drenata o non drenata) terreno fondazione
    pub Eed: f64,       // Modulo edometrico fondazione
    pub Dr: f64,        // Densità relativa
    pub eta: f64,       // Inclinazione base fondazione
    pub beta: f64,      // Inclinazione estradosso terre
    pub N: f64,         // Sforzo normale
    pub Vx: f64,        // Sforzo di taglio parallelo ad L
    pub Vy: f64,        // Sforzo di taglio parallelo a B
    pub Mx: f64,        // Momento flettente asse x
    pub My: f64,        // Momento flettente asse y
    pub teoria: i32,    // Teoria di calcolo
    pub ennegamma: i32, // Sub teoria per Ny
    pub sigma: f64,     // Pressione a D+B/2 per controllo punzonamento
    pub punz: bool,     // Punzonamento: 0=disattivo 1=attivo
    pub critpunz: i32,  // 0=Terzaghi - 1=Vesic (semplice) - 2=Vesic (rigid)
    pub sisma: i32,     // Sisma: 0=disattivo 1=attivo
    pub trsisma: i32,   // Teoria sismica considerata
    pub khi: f64,
    pub khk: f64,       // Coefficiente sisma orizzontale
    pub kv: f64,        // Coefficiente sisma verticale
    pub setC: i32,      // Per BH70 - se direzione B vincente setC=0, altrimenti setC=1 - con altre teorie setC=0
    pub setY: i32,      // Per BH70 - se direzione B vincente setY=0, altrimenti setY=1 - con altre teorie setY=0
    pub Cscorr: f64,    // Coesione (drenata o non drenata) terreno imposta fondazione - per verifica a scorrimento
    pub multB: f64,     // Fattore moltiplicativo di B per definire profondità per media ponderata parametri geotecnici
}

impl Default for QLimiteInput {
    fn default() -> Self {
        Self {
            Bv: 0.0,
            Lv: 0.0,
            Be: 0.0,
            Le: 0.0,
            D: 0.0,
            q: 0.0,
            gamma2: 0.0,
            fi: 0.0,
            C: 0.0,
            Eed: 0.0,
            Dr: 0.0,
            eta: 0.0,
            beta: 0.0,
            N: 0.0,
            Vx: 0.0,
            Vy: 0.0,
            Mx: 0.0,
            My: 0.0,
            teoria: TERZAGHI,
            ennegamma: STANDARD,
            sigma: 0.0,
            punz: false,
            critpunz: 0,
            sisma: 0,
            trsisma: CINPSEUDO,
            khi: 0.0,
            khk: 0.0,
            kv: 0.0,
            setC: 0,
            setY: 0,
            Cscorr: 0.0,
            multB: 2.0,
        }
    }
}

// ==========================================================================
// public class Punti_diagramma
// ==========================================================================
/// Punti di diagramma (per interpolazione Ny)
#[derive(Debug, Clone, Copy)]
pub struct PuntiDiagramma {
    pub asc: [f32; 100],
    pub ord: [f32; 100],
    pub numpunti: i32,
}

impl Default for PuntiDiagramma {
    fn default() -> Self {
        Self {
            asc: [0.0; 100],
            ord: [0.0; 100],
            numpunti: 0,
        }
    }
}

impl PuntiDiagramma {
    /// public void Assegna(int indice, float ascissa, float ordinata)
    pub fn assegna(&mut self, indice: usize, ascissa: f32, ordinata: f32) {
        self.asc[indice] = ascissa;
        self.ord[indice] = ordinata;
    }
}

// ==========================================================================
// public class Inconvenienti
// ==========================================================================
/// Inconvenienti (magagna) riscontrati durante il calcolo
#[derive(Debug, Clone)]
pub struct Inconvenienti {
    pub codice: i32,
    pub scope: String,
    pub incon: String,
    pub azion: String,
}

impl Default for Inconvenienti {
    fn default() -> Self {
        Self {
            codice: 0,
            scope: String::new(),
            incon: String::new(),
            azion: String::new(),
        }
    }
}

// ==========================================================================
// Struttura principale: stato completo di un progetto CALIFFO (file .clf)
// Corrisponde alle variabili globali di GlobalMembers.cs
// ==========================================================================
#[derive(Debug, Clone)]
pub struct CaliffoProject {
    pub gf: Geometria,
    pub r_qult: ParametriR,
    pub r_scorr: ParametriR,
    pub soll_st: Sollecitazioni,
    pub soll_si: Sollecitazioni,
    pub soll_sg: Sollecitazioni,
    pub soll_sle: Sollecitazioni,
    pub soll_stpf: [Sollecitazioni; NMAXFRZ],
    pub soll_sipf: [Sollecitazioni; NMAXFRZ],
    pub soll_slepf: [Sollecitazioni; NMAXFRZ],
    pub m: [ParametriM; 2],
    pub r: [ParametriR; 2],
    pub unita: [UnitaMisura; 5],
    pub ny_terzaghi: Vec<(f32, f32)>,
    pub ny_martin: Vec<(f32, f32)>,
    pub ny_kumbhojkar: Vec<(f32, f32)>,
    pub consolidazione: ConsolidazioneParams,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StratoConsolidazioneParams {
    pub attivo: bool,
    pub e0: f64,
    pub cc: f64,
    pub cr: f64,
    pub ocr: f64,
    pub cv: f64,
    pub c_alpha: f64,
}

impl Default for StratoConsolidazioneParams {
    fn default() -> Self {
        Self { attivo: true, e0: 0.85, cc: 0.30, cr: 0.05, ocr: 1.50, cv: 0.0015, c_alpha: 0.012 }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ConsolidazioneParams {
    pub doppio_drenaggio: bool,
    pub usa_skempton_bjerrum: bool,
    pub skempton_a: f64,
    pub tempo_anni: f64,
    pub asse_tempo_log: bool,
    pub qpress_meno_lito: bool,
    pub strati: [StratoConsolidazioneParams; 5],
}

impl Default for ConsolidazioneParams {
    fn default() -> Self {
        Self {
            doppio_drenaggio: true,
            usa_skempton_bjerrum: false,
            skempton_a: 0.50,
            tempo_anni: 5.0,
            asse_tempo_log: true,
            qpress_meno_lito: true,
            strati: [StratoConsolidazioneParams::default(); 5],
        }
    }
}


impl Default for CaliffoProject {
    fn default() -> Self {
        Self {
            gf: Geometria::default(),
            r_qult: ParametriR { R1: 1.0, R2: 1.8, R3: 2.3 },
            r_scorr: ParametriR { R1: 1.0, R2: 1.1, R3: 1.1 },
            soll_st: Sollecitazioni::default(),
            soll_si: Sollecitazioni::default(),
            soll_sg: Sollecitazioni::default(),
            soll_sle: Sollecitazioni::default(),
            soll_stpf: std::array::from_fn(|_| Sollecitazioni::default()),
            soll_sipf: std::array::from_fn(|_| Sollecitazioni::default()),
            soll_slepf: std::array::from_fn(|_| Sollecitazioni::default()),
            m: std::array::from_fn(|_| ParametriM::default()),
            r: std::array::from_fn(|_| ParametriR::default()),
            unita: std::array::from_fn(|_| UnitaMisura::default()),
            ny_terzaghi: Vec::new(),
            ny_martin: Vec::new(),
            ny_kumbhojkar: Vec::new(),
            consolidazione: ConsolidazioneParams::default(),
        }
    }
}