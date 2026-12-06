// src/math_engine/mod.rs
// Motore matematico di CALIFFO - Traduzione da GlobalMembers.cs
// Usa f64 per i calcoli interni e f32 per input/output
// Mantenuti i nomi delle variabili il più possibile simili all'originale C#

pub mod fattori_base;
pub mod carichi_sisma;
pub mod cedimenti_pipeline;

use crate::models::*;

// Re-export dei tipi condivisi e delle funzioni dei sottomoduli
pub use fattori_base::*;
pub use carichi_sisma::*;
pub use cedimenti_pipeline::*;

/// Risultato di un calcolo con eventuali warning
#[derive(Debug, Clone)]
pub struct CalcResult<T> {
    pub value: T,
    pub warnings: Vec<String>,
}

impl<T> CalcResult<T> {
    pub fn new(value: T) -> Self {
        Self {
            value,
            warnings: Vec::new(),
        }
    }

    pub fn with_warning(mut self, warning: String) -> Self {
        self.warnings.push(warning);
        self
    }
}

// ==========================================================================
// CalcContext - Contesto di calcolo (sostituisce le variabili globali del C#)
// ==========================================================================
/// Contesto di calcolo che racchiude i flag e parametri globali
/// originariamente in GlobalMembers.cs (prof, ffvesic, mEC7, profBH, ecc.)
///
/// NOTA: nel C# originale questi erano variabili globali statiche.
/// In Rust li abbiamo raggruppati in un contesto passato per riferimento.
#[derive(Debug, Clone)]
pub struct CalcContext {
    pub prof: bool,           // Limita fattori di profondita a 1.0
    pub ffvesic: bool,        // Usa Bv/Lv invece di Be/Le in Vesic
    pub mEC7: bool,           // Usa Bv/Lv invece di Be/Le in EC7
    pub profBH: bool,          // Usa Bv invece di Be in Brinch Hansen
    pub solltrsisma: bool,    // Teoria sismica globale attiva
    pub scorrBL: bool,        // Usa Bv/Lv per scorrimento
    pub multb: f64,           // Fattore moltiplicativo base (default 2.0)
    pub fattF: f64,           // Fattore parziale attrito (default 1.0)
    pub fattCst: f64,         // Fattore parziale coesione statica (default 0.8)
    pub fattGst: f64,         // Fattore parziale peso statico (default 1.0)
    pub fattCss: f64,         // Fattore parziale coesione sismica (default 0.0)
    pub fattGss: f64,         // Fattore parziale peso sismico (default 1.25)
    pub warnings: Vec<String>, // Raccolta magagne (avvisi)
    pub ny1grado: PuntiDiagramma, // Tabella Ny Terzaghi 1 grado (42 punti)
    pub nymrt: PuntiDiagramma,   // Tabella Ny Martin
    pub nykbj: PuntiDiagramma,   // Tabella Ny Kumbhojkar
}

impl Default for CalcContext {
    fn default() -> Self {
        Self {
            prof: false,
            ffvesic: false,
            mEC7: false,
            profBH: false,
            solltrsisma: false,
            scorrBL: false,
            multb: 2.0,
            fattF: 1.0,
            fattCst: 0.8,
            fattGst: 1.0,
            fattCss: 0.0,
            fattGss: 1.25,
            warnings: Vec::new(),
            ny1grado: ny1grado_default(),
            nymrt: PuntiDiagramma::default(),
            nykbj: PuntiDiagramma::default(),
        }
    }
}