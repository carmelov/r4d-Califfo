// src/constants.rs
// Costanti del progetto CALIFFO - Traduzione da DefineConstants.cs

// Teorie statiche di base
pub const TERZAGHI: i32 = 0;
pub const MEYERHOF: i32 = 1;
pub const BRINCH70: i32 = 2;
pub const VESIC: i32 = 3;
pub const EC7: i32 = 4;
pub const RICHARDS: i32 = 5;
pub const ROCCIA: i32 = 6;
pub const CUSTOM: i32 = 7;
pub const GREEK: i32 = 8;
pub const BRINCH61: i32 = 9;
pub const EC7_2024: i32 = 10;

// Teorie sismiche cinematiche
pub const CINPSEUDO: i32 = 0;
pub const CINMAUGERI: i32 = 1;
pub const CINPAOLUCCI: i32 = 2;
pub const CINCASCONE: i32 = 3;

// Teorie sismiche globali (inerziali)
pub const INRZMAUGERI: i32 = 0;
pub const INRZPAOLUCCI: i32 = 1;
pub const INRZBUDHU: i32 = 2;
pub const INRZCASCONE: i32 = 3;
pub const INRZREB: i32 = 4;

// Sub-teorie per Ny
pub const STANDARD: i32 = 0;
pub const CHEN: i32 = 1;
pub const MICHALOW: i32 = 2;
pub const HJIAJ: i32 = 3;
pub const SALGADO: i32 = 4;
pub const POULOS: i32 = 5;
pub const SPANGLER: i32 = 6;
pub const FEDA: i32 = 7;
pub const KRIZEK: i32 = 8;
pub const INGRA1: i32 = 9;
pub const INGRA2: i32 = 10;
pub const ZHU1: i32 = 11;
pub const ZHU2: i32 = 12;
pub const ZHU3: i32 = 13;
pub const MARTIN: i32 = 14;
pub const KUNBHO: i32 = 15;
pub const SUBTERZ: i32 = 16;
pub const SUBBRC61: i32 = 17;
pub const SUBMEY: i32 = 18;
pub const SUBBRC70: i32 = 19;
pub const SUBVESIC: i32 = 20;
pub const SUBEC7: i32 = 21;
pub const SUBEC7_2024: i32 = 22;

// Criteri di punzonamento
pub const PUNZTERZA: i32 = 0;
pub const PUNZVESIC: i32 = 1;
pub const PUNZRIGID: i32 = 2;

// Costanti dimensionali
pub const NMAXCOMB: usize = 500;
pub const NMAXSTR: usize = 5;
pub const NMAXFRZ: usize = 20;

// Lingue
pub const ITA: i32 = 0;
pub const ENG: i32 = 1;
pub const FRA: i32 = 2;

// Costanti matematiche
// Si usano le costanti esatte della libreria standard per garantire
// fedeltà bit-a-bit ai valori tabulati (evita l'errore `approx_constant`).
pub const M_PI: f64 = std::f64::consts::PI;
pub const M_PI_2: f64 = std::f64::consts::FRAC_PI_2;
pub const M_PI_4: f64 = std::f64::consts::FRAC_PI_4;