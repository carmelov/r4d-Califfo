// src/math_engine.rs
// Motore matematico di CALIFFO - Traduzione da GlobalMembers.cs
// Usa f64 per i calcoli interni e f32 per input/output
// Mantenuti i nomi delle variabili il più possibile simili all'originale C#

#![allow(non_snake_case)]

use crate::constants::*;
use crate::models::*;
use std::f64::consts::PI;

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
    pub prof: bool,           // Limita fattori di profondità a 1.0
    pub ffvesic: bool,        // Usa Bv/Lv invece di Be/Le in Vesic
    pub mEC7: bool,           // Usa Bv/Lv invece di Be/Le in EC7
    pub profBH: bool,         // Usa Bv invece di Be in Brinch Hansen
    pub solltrsisma: bool,    // Teoria sismica globale attiva
    pub scorrBL: bool,        // Usa Bv/Lv per scorrimento
    pub multb: f64,           // Fattore moltiplicativo base (default 2.0)
    pub fattF: f64,           // Fattore parziale attrito (default 1.0)
    pub fattCst: f64,         // Fattore parziale coesione statica (default 0.8)
    pub fattGst: f64,         // Fattore parziale peso statico (default 1.0)
    pub fattCss: f64,         // Fattore parziale coesione sismica (default 0.0)
    pub fattGss: f64,         // Fattore parziale peso sismico (default 1.25)
    pub warnings: Vec<String>, // Raccolta magagne (avvisi)
    pub ny1grado: PuntiDiagramma,  // Tabella Ny Terzaghi 1° grado (42 punti)
    pub nymrt: PuntiDiagramma,     // Tabella Ny Martin
    pub nykbj: PuntiDiagramma,     // Tabella Ny Kumbhojkar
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

// ==========================================
// FUNZIONI DI BASE: Nc, Nq, Ny
// ==========================================

/// Coefficiente di spinta passiva Kp
pub fn Kp(fi: f64) -> f64 {
    (PI / 4.0 + fi / 2.0).tan().powi(2)
}

/// Fattore K per profondità
pub fn K(D: f64, B: f64) -> f64 {
    if D / B <= 1.0 {
        D / B
    } else {
        (D / B).atan()
    }
}

/// Fattore di capacità portante Nc
pub fn Nc(fi: f64, teoria: i32) -> f64 {
    if fi > 0.0 {
        // Condizioni drenate
        match teoria {
            TERZAGHI | MEYERHOF | BRINCH70 | VESIC | BRINCH61 | EC7 | RICHARDS | CUSTOM | GREEK => {
                (Nq(fi, teoria) - 1.0) / fi.tan()
            }
            ROCCIA => {
                5.0 * (PI / 4.0 + fi / 2.0).tan().powi(4)
            }
            _ => 0.0,
        }
    } else {
        // Condizioni non drenate
        match teoria {
            TERZAGHI => 1.5 * PI + 1.0,
            MEYERHOF | BRINCH70 | VESIC | BRINCH61 | EC7 | CUSTOM | GREEK => {
                PI + 2.0
            }
            RICHARDS => 6.0,
            ROCCIA => 1.0,
            _ => 0.0,
        }
    }
}

/// Fattore di capacità portante Nq
pub fn Nq(fi: f64, teoria: i32) -> f64 {
    if fi > 0.0 {
        // Condizioni drenate
        match teoria {
            TERZAGHI => {
                (2.0 * (0.75 * PI - fi / 2.0) * fi.tan()).exp()
                    / (2.0 * (PI / 4.0 + fi / 2.0).cos().powi(2))
            }
            MEYERHOF | BRINCH70 | VESIC | BRINCH61 | EC7 | CUSTOM | GREEK => {
                (PI * fi.tan()).exp() * Kp(fi)
            }
            RICHARDS => {
                KP(fi, 0.0, 0.0, 0) / KA(fi, 0.0, 0.0, 0)
            }
            ROCCIA => {
                (PI / 4.0 + fi / 2.0).tan().powi(6)
            }
            _ => 0.0,
        }
    } else {
        // Condizioni non drenate: Nq=1 per tutte le teorie
        1.0
    }
}

/// Fattore di capacità portante Ny
pub fn Ny(fi: f64, teoria: i32, subteoria: i32, ctx: &CalcContext) -> CalcResult<f64> {
    let mut result = CalcResult::new(0.0f64);

    if fi > 0.0 {
        // Condizioni drenate
        if subteoria == STANDARD {
            match teoria {
                TERZAGHI => {
                    let ny_res = ny_interpola(fi * 180.0 / PI, &ctx.ny1grado);
                    result.value = ny_res.value;
                    result.warnings.extend(ny_res.warnings);
                }
                MEYERHOF => {
                    result.value = (Nq(fi, teoria) - 1.0) * (1.4 * fi).tan();
                }
                BRINCH70 => {
                    result.value = 1.5 * (Nq(fi, teoria) - 1.0) * fi.tan();
                }
                VESIC => {
                    result.value = 2.0 * (Nq(fi, VESIC) + 1.0) * fi.tan();
                }
                EC7 | GREEK => {
                    result.value = 2.0 * (Nq(fi, teoria) - 1.0) * fi.tan();
                }
                BRINCH61 => {
                    result.value = 1.8 * (Nq(fi, teoria) - 1.0) * fi.tan();
                }
                RICHARDS => {
                    result.value = (Nq(fi, teoria) - 1.0) * RoA(fi, 0.0, 0.0, 0).tan();
                }
                ROCCIA => {
                    result.value = Nq(fi, teoria) + 1.0;
                }
                CUSTOM => {
                    result.value = (Nq(fi, teoria) - 0.6) * (1.33 * fi).tan();
                }
                _ => {}
            }
        } else {
            // Sub-teorie per Ny
            match subteoria {
                CHEN => {
                    result.value = 2.0 * (Nq(fi, VESIC) + 1.0) * fi.tan()
                        * (PI / 4.0 + 0.2 * fi).tan();
                }
                MICHALOW => {
                    result.value = fi.tan() * (0.66 + 5.11 * fi.tan()).exp();
                }
                HJIAJ => {
                    result.value = fi.tan().powf(2.0 * PI / 5.0)
                        * ((PI + 3.0 * PI.powi(2) * fi.tan()) / 6.0).exp();
                }
                SALGADO => {
                    result.value = (Nq(fi, VESIC) - 0.6) * (1.33 * fi).tan();
                }
                POULOS => {
                    result.value = 0.1045 * (9.6 * fi).exp();
                }
                SPANGLER => {
                    result.value = 1.1 * (Nq(fi, VESIC) - 1.0) * (1.3 * fi).tan();
                }
                FEDA => {
                    let fi_deg = fi * 180.0 / PI;
                    result.value = 0.01 * (0.25 * fi_deg).exp();
                }
                KRIZEK => {
                    let fi_deg = fi * 180.0 / PI;
                    if fi_deg > 35.0 {
                        result.value = 42.0;
                        result = result.with_warning("Krizek fornisce Ny a condizione che fi<=35°".to_string());
                    } else {
                        result.value = 1080.0 * fi / PI / (40.0 - fi_deg);
                    }
                }
                INGRA1 => {
                    let fi_deg = fi * 180.0 / PI;
                    result.value = (-1.646 + 0.173 * fi_deg).exp();
                }
                INGRA2 => {
                    let fi_deg = fi * 180.0 / PI;
                    result.value = (-2.046 + 0.173 * fi_deg).exp();
                }
                ZHU1 => {
                    result.value = (2.0 * Nq(fi, VESIC) + 1.0) * fi.tan().powf(1.35);
                }
                ZHU2 => {
                    result.value = (2.0 * Nq(fi, VESIC) + 1.0) * (1.07 * fi).tan();
                }
                ZHU3 => {
                    result.value = (2.0 * Nq(fi, VESIC) + 1.0) * fi.tan().powf(1.45);
                }
                MARTIN => {
                    let ny_res = ny_interpola(fi * 180.0 / PI, &ctx.nymrt);
                    result.value = ny_res.value;
                    result.warnings.extend(ny_res.warnings);
                }
                KUNBHO => {
                    let ny_res = ny_interpola(fi * 180.0 / PI, &ctx.nykbj);
                    result.value = ny_res.value;
                    result.warnings.extend(ny_res.warnings);
                }
                SUBTERZ => {
                    let ny_res = ny_interpola(fi * 180.0 / PI, &ctx.ny1grado);
                    result.value = ny_res.value;
                    result.warnings.extend(ny_res.warnings);
                }
                SUBBRC61 => {
                    result.value = 1.8 * (Nq(fi, BRINCH61) - 1.0) * fi.tan();
                }
                SUBMEY => {
                    result.value = (Nq(fi, MEYERHOF) - 1.0) * (1.4 * fi).tan();
                }
                SUBBRC70 => {
                    result.value = 1.5 * (Nq(fi, BRINCH70) - 1.0) * fi.tan();
                }
                SUBVESIC => {
                    result.value = 2.0 * (Nq(fi, VESIC) + 1.0) * fi.tan();
                }
                SUBEC7 => {
                    result.value = 2.0 * (Nq(fi, EC7) - 1.0) * fi.tan();
                }
                _ => {}
            }
        }
    }
    // Condizioni non drenate: Ny=0 per tutte le teorie

    result
}

/// Interpolazione lineare per Ny
pub fn ny_interpola(fi_deg: f64, ny_tab: &PuntiDiagramma) -> CalcResult<f64> {
    // Controllo di sicurezza: se la tabella è vuota, restituisci 0
    if ny_tab.numpunti < 2 {
        return CalcResult { value: 0.0, warnings: Vec::new() };
    }
    
    let mut result = CalcResult::new(0.0f64);

    if fi_deg < ny_tab.asc[0] as f64 || fi_deg > ny_tab.asc[ny_tab.numpunti as usize - 1] as f64 {
        result = result.with_warning("Angolo d'attrito fuori dai dati di interpolazione".to_string());
    }

    for k in 0..(ny_tab.numpunti as usize - 1) {
        if fi_deg > ny_tab.asc[k] as f64 && fi_deg <= ny_tab.asc[k + 1] as f64 {
            let ny = ny_tab.ord[k] as f64
                + (ny_tab.ord[k + 1] as f64 - ny_tab.ord[k] as f64)
                    * (fi_deg - ny_tab.asc[k] as f64)
                    / (ny_tab.asc[k + 1] as f64 - ny_tab.asc[k] as f64);
            result.value = ny;
        }
    }

    result
}

// ==========================================
// FATTORI DI FORMA: Sc, Sq, Sy
// ==========================================

pub fn Sc(Bv: f64, Lv: f64, Be: f64, Le: f64, D: f64, C: f64, fi: f64, Vx: f64, Vy: f64, N: f64, teoria: i32, ctx: &CalcContext) -> f64 {
    let mut Bv = Bv;
    let mut Lv = Lv;
    let mut Be = Be;
    let mut Le = Le;

    if Bv > Lv {
        std::mem::swap(&mut Bv, &mut Lv);
    }
    if Be > Le {
        std::mem::swap(&mut Be, &mut Le);
    }

    match teoria {
        TERZAGHI => {
            if Le / Be == 1.0 {
                1.3
            } else {
                1.0
            }
        }
        MEYERHOF => {
            1.0 + 0.2 * Kp(fi) * Be / Le
        }
        BRINCH70 => {
            if fi == 0.0 {
                if Vy == 0.0 {
                    0.2 * Be / Le
                } else {
                    0.2 * Ic(Bv, Lv, Be, Le, C, fi, Vx, Vy, N, teoria, ctx) * Be / Le
                }
            } else {
                let sq = Sq(Bv, Lv, Be, Le, D, C, fi, Vx, Vy, N, teoria, ctx);
                sq - (1.0 - sq) / (Nq(fi, teoria) - 1.0)
            }
        }
        VESIC => {
            if ctx.ffvesic == false {
                if fi == 0.0 {
                    1.0 + 0.2 * Be / Le
                } else {
                    1.0 + Nq(fi, teoria) * Be / (Nc(fi, teoria) * Le)
                }
            } else {
                if fi == 0.0 {
                    1.0 + 0.2 * Bv / Lv
                } else {
                    1.0 + Nq(fi, teoria) * Bv / (Nc(fi, teoria) * Lv)
                }
            }
        }
        BRINCH61 => {
            if fi == 0.0 {
                1.0 + 0.2 * Be / Le
            } else {
                1.0 + 0.2 * Kp(fi) * Be / Le
            }
        }
        EC7 => {
            if fi == 0.0 {
                if Bv == Lv {
                    1.2
                } else {
                    1.0 + 0.2 * Be / Le
                }
            } else {
                let sq = Sq(Bv, Lv, Be, Le, D, C, fi, Vx, Vy, N, teoria, ctx);
                (sq * Nq(fi, teoria) - 1.0) / (Nq(fi, teoria) - 1.0)
            }
        }
        RICHARDS => 1.0,
        ROCCIA => {
            if Nq(fi, teoria) == 1.0 {
                0.0
            } else {
                let sq = Sq(Bv, Lv, Be, Le, D, C, fi, Vx, Vy, N, teoria, ctx);
                sq - (1.0 - sq) / (Nq(fi, teoria) - 1.0)
            }
        }
        CUSTOM => {
            if fi == 0.0 {
                let c1 = (2.23 / 6.0 * (Be / Le).powi(2) - 3.1635 / 6.0 * Be / Le + 1.6835 / 6.0).min(0.19);
                let c2 = (-1.91 / 6.0 * (Be / Le).powi(2) + 3.2595 / 6.0 * Be / Le - 0.0355 / 6.0).max(0.0);
                1.0 + c1 * Be / Le + c2 * (D / Bv).sqrt()
            } else {
                let sq = Sq(Bv, Lv, Be, Le, D, C, fi, Vx, Vy, N, teoria, ctx);
                sq - (1.0 - sq) / (Nq(fi, teoria) - 1.0)
            }
        }
        GREEK => {
            if fi == 0.0 {
                1.0 + 0.2 * Be / Le
            } else {
                1.0 + Nq(fi, teoria) * Be / (Nc(fi, teoria) * Le)
            }
        }
        _ => 0.0,
    }
}

pub fn Sq(Bv: f64, Lv: f64, Be: f64, Le: f64, D: f64, C: f64, fi: f64, Vx: f64, Vy: f64, N: f64, teoria: i32, ctx: &CalcContext) -> f64 {
    let mut Bv = Bv;
    let mut Lv = Lv;
    let mut Be = Be;
    let mut Le = Le;

    if Bv > Lv {
        std::mem::swap(&mut Bv, &mut Lv);
    }
    if Be > Le {
        std::mem::swap(&mut Be, &mut Le);
    }

    match teoria {
        TERZAGHI => 1.0,
        MEYERHOF => {
            if fi == 0.0 {
                1.0
            } else {
                1.0 + 0.1 * Be * Kp(fi) / Le
            }
        }
        BRINCH70 => {
            if fi == 0.0 {
                1.0
            } else {
                1.0 + Iq(Bv, Lv, Be, Le, C, fi, Vx, Vy, N, teoria, ctx) * Be * fi.sin() / Le
            }
        }
        VESIC => {
            if ctx.ffvesic == false {
                if fi == 0.0 {
                    1.0
                } else {
                    1.0 + Be * fi.tan() / Le
                }
            } else {
                if fi == 0.0 {
                    1.0
                } else {
                    1.0 + Bv * fi.tan() / Lv
                }
            }
        }
        BRINCH61 => {
            if fi == 0.0 {
                1.0
            } else {
                1.0 + 0.1 * Be * Kp(fi) / Le
            }
        }
        EC7 => {
            if fi == 0.0 {
                1.0
            } else {
                if Bv != Lv {
                    1.0 + Be * fi.sin() / Le
                } else {
                    1.0 + fi.sin()
                }
            }
        }
        RICHARDS => 1.0,
        ROCCIA => 1.0 + Be * fi.sin() / Le,
        CUSTOM => {
            if fi == 0.0 {
                1.0
            } else {
                let fi_deg = fi * 180.0 / PI;
                1.0 + (0.098 * fi_deg - 1.64) * (D / Bv).powf(0.7 - 0.01 * fi_deg) * (Be / Le).powf(1.0 - 0.16 * D / Bv)
            }
        }
        GREEK => {
            if fi == 0.0 {
                1.0
            } else {
                1.0 + Be * fi.tan() / Le
            }
        }
        _ => 0.0,
    }
}

pub fn Sy(Bv: f64, Lv: f64, Be: f64, Le: f64, C: f64, fi: f64, Vx: f64, Vy: f64, N: f64, eta: f64, teoria: i32, ctx: &CalcContext) -> f64 {
    let mut Bv = Bv;
    let mut Lv = Lv;
    let mut Be = Be;
    let mut Le = Le;

    if Bv > Lv {
        std::mem::swap(&mut Bv, &mut Lv);
    }
    if Be > Le {
        std::mem::swap(&mut Be, &mut Le);
    }

    match teoria {
        TERZAGHI => {
            if Le / Be == 1.0 {
                0.8
            } else {
                1.0
            }
        }
        MEYERHOF => {
            if fi == 0.0 {
                1.0
            } else {
                1.0 + 0.1 * Be * Kp(fi) / Le
            }
        }
        BRINCH70 => {
            if fi == 0.0 {
                0.0
            } else {
                let iyl = IyL(Be, Le, C, fi, Vx, N);
                let iy_val = Iy(Bv, Lv, Be, Le, C, fi, Vx, Vy, N, eta, teoria, ctx);
                1.0 - 0.4 * iy_val * Be / (iyl * Le)
            }
        }
        VESIC => {
            if ctx.ffvesic == false {
                if fi == 0.0 {
                    0.0
                } else {
                    1.0 - 0.4 * Be / Le
                }
            } else {
                if fi == 0.0 {
                    0.0
                } else {
                    1.0 - 0.4 * Bv / Lv
                }
            }
        }
        BRINCH61 => {
            if fi == 0.0 {
                0.0
            } else {
                1.0 + 0.1 * Be * Kp(fi) / Le
            }
        }
        EC7 => {
            if fi == 0.0 {
                0.0
            } else {
                if Bv != Lv {
                    1.0 - 0.3 * Be / Le
                } else {
                    0.7
                }
            }
        }
        RICHARDS => {
            if fi == 0.0 {
                0.0
            } else {
                1.0
            }
        }
        ROCCIA => 1.0 - 0.4 * Be / Le,
        CUSTOM => {
            if fi == 0.0 {
                0.0
            } else {
                let fi_deg = fi * 180.0 / PI;
                1.0 + (0.0336 * fi_deg - 1.0) * Be / Le
            }
        }
        GREEK => {
            if fi == 0.0 {
                0.0
            } else {
                1.0 - 0.3 * Be / Le
            }
        }
        _ => 0.0,
    }
}

// ==========================================
// FATTORI DI PROFONDITÀ: Dc, Dq, Dy
// ==========================================

pub fn Dc(D: f64, Bv: f64, Lv: f64, Be: f64, fi: f64, teoria: i32, prof: bool, ctx: &CalcContext) -> f64 {
    let mut Bv = Bv;
    let Lv = Lv;

    if Bv > Lv {
        Bv = Lv;
    }

    let mut dc = match teoria {
        TERZAGHI => 1.0,
        MEYERHOF => {
            if fi == 0.0 {
                1.0 + 0.2 * D / Bv
            } else {
                1.0 + 0.2 * D * Kp(fi).sqrt() / Bv
            }
        }
        BRINCH70 => {
            if fi == 0.0 {
                if prof == false {
                    if ctx.profBH == false {
                        0.4 * K(D, Be)
                    } else {
                        0.4 * K(D, Bv)
                    }
                } else {
                    0.0
                }
            } else {
                let dq = Dq(D, Bv, Lv, Be, fi, teoria, prof, ctx);
                dq - (1.0 - dq) / (Nq(fi, teoria) - 1.0)
            }
        }
        VESIC => {
            if fi == 0.0 {
                if prof == false {
                    1.0 + 0.4 * K(D, Bv)
                } else {
                    1.0
                }
            } else {
                let dq = Dq(D, Bv, Lv, Be, fi, teoria, prof, ctx);
                dq - (1.0 - dq) / (Nq(fi, teoria) - 1.0)
            }
        }
        BRINCH61 => {
            if fi == 0.0 {
                1.0 + 0.4 * K(D, Bv)
            } else {
                let dq = Dq(D, Bv, Lv, Be, fi, teoria, prof, ctx);
                dq - (1.0 - dq) / (Nc(fi, teoria) * fi.tan())
            }
        }
        EC7 | RICHARDS | GREEK => 1.0,
        ROCCIA => {
            if Nq(fi, teoria) == 1.0 {
                0.0
            } else {
                let dq = Dq(D, Bv, Lv, Be, fi, teoria, prof, ctx);
                dq - (1.0 - dq) / (Nq(fi, teoria) - 1.0)
            }
        }
        CUSTOM => {
            if fi == 0.0 {
                1.0 + 0.27 * (D / Bv).sqrt()
            } else {
                let dq = Dq(D, Bv, Lv, Be, fi, teoria, prof, ctx);
                dq - (1.0 - dq) / (Nq(fi, teoria) - 1.0)
            }
        }
        _ => 0.0,
    };

    if prof && dc > 1.0 {
        dc = 1.0;
    }

    dc
}

pub fn Dq(D: f64, Bv: f64, Lv: f64, Be: f64, fi: f64, teoria: i32, prof: bool, ctx: &CalcContext) -> f64 {
    let mut Bv = Bv;
    let Lv = Lv;

    if Bv > Lv {
        Bv = Lv;
    }

    let mut dq = match teoria {
        TERZAGHI => 1.0,
        MEYERHOF => {
            if fi == 0.0 {
                1.0
            } else {
                1.0 + 0.1 * D * Kp(fi).sqrt() / Bv
            }
        }
        BRINCH70 => {
            if fi == 0.0 {
                1.0
            } else {
                if ctx.profBH == false {
                    1.0 + 2.0 * K(D, Be) * (1.0 - fi.sin()).powi(2) * fi.tan()
                } else {
                    1.0 + 2.0 * K(D, Bv) * (1.0 - fi.sin()).powi(2) * fi.tan()
                }
            }
        }
        VESIC | BRINCH61 => {
            if fi == 0.0 {
                1.0
            } else {
                1.0 + 2.0 * K(D, Bv) * (1.0 - fi.sin()).powi(2) * fi.tan()
            }
        }
        EC7 | RICHARDS | GREEK => 1.0,
        ROCCIA => 1.0 + 2.0 * K(D, Bv) * (1.0 - fi.sin()).powi(2) * fi.tan(),
        CUSTOM => {
            if fi == 0.0 {
                1.0
            } else {
                let fi_deg = fi * 180.0 / PI;
                1.0 + (0.0036 * fi_deg + 0.393) * (D / Be).powf(-0.27)
            }
        }
        _ => 0.0,
    };

    if prof && dq > 1.0 {
        dq = 1.0;
    }

    dq
}

pub fn Dy(D: f64, Bv: f64, Lv: f64, fi: f64, teoria: i32, prof: bool) -> f64 {
    let mut Bv = Bv;
    let Lv = Lv;

    if Bv > Lv {
        Bv = Lv;
    }

    let mut dy = match teoria {
        TERZAGHI | MEYERHOF => {
            if fi == 0.0 {
                1.0
            } else {
                1.0 + 0.1 * D * Kp(fi).sqrt() / Bv
            }
        }
        BRINCH70 | VESIC => {
            if fi == 0.0 {
                0.0
            } else {
                1.0
            }
        }
        BRINCH61 | EC7 | RICHARDS | ROCCIA | CUSTOM | GREEK => {
            if fi == 0.0 {
                0.0
            } else {
                1.0
            }
        }
        _ => 0.0,
    };

    if prof && dy > 1.0 {
        dy = 1.0;
    }

    dy
}

// ==========================================
// FATTORI DI INCLINAZIONE CARICHI: Ic, Iq, Iy
// ==========================================

pub fn Ic(Bv: f64, Lv: f64, Be: f64, Le: f64, C: f64, fi: f64, Vx: f64, Vy: f64, N: f64, teoria: i32, ctx: &CalcContext) -> f64 {
    let V = (Vx * Vx + Vy * Vy).sqrt();

    match teoria {
        TERZAGHI => 1.0,
        MEYERHOF => {
            if V == 0.0 {
                1.0
            } else {
                let teta = if N != 0.0 {
                    180.0 * (V / N).atan() / PI
                } else {
                    90.0
                };
                (1.0 - teta / 90.0).powi(2)
            }
        }
        BRINCH70 => {
            if fi == 0.0 {
                if Vy == 0.0 || C == 0.0 {
                    0.0
                } else {
                    0.5 - 0.5 * (1.0 - Vy / (Be * Le * C)).sqrt()
                }
            } else {
                let iq = Iq(Bv, Lv, Be, Le, C, fi, Vx, Vy, N, teoria, ctx);
                iq - (1.0 - iq) / (Nq(fi, teoria) - 1.0)
            }
        }
        VESIC => {
            let teta = if Vx == 0.0 {
                PI / 2.0
            } else {
                (Vy / Vx).atan()
            };
            let mb = (2.0 + Bv / Lv) / (1.0 + Bv / Lv);
            let ml = (2.0 + Lv / Bv) / (1.0 + Lv / Bv);
            let m = mb * teta.sin().powi(2) + ml * teta.cos().powi(2);

            if fi == 0.0 {
                if V == 0.0 || C == 0.0 {
                    1.0
                } else {
                    (1.0 - m * V / (Be * Le * C * Nc(fi, teoria))).max(0.0)
                }
            } else {
                let iq = Iq(Bv, Lv, Be, Le, C, fi, Vx, Vy, N, teoria, ctx);
                (iq - (1.0 - iq) / (Nq(fi, teoria) - 1.0)).max(0.0)
            }
        }
        BRINCH61 => {
            let m = (2.0 + Be / Le) / (1.0 + Be / Le);
            if fi == 0.0 {
                if V == 0.0 {
                    1.0
                } else {
                    1.0 - m * V / (Be * Le * C * Nc(fi, teoria))
                }
            } else {
                let iq = Iq(Bv, Lv, Be, Le, C, fi, Vx, Vy, N, teoria, ctx);
                iq - (1.0 - iq) / (Nq(fi, teoria) - 1.0)
            }
        }
        EC7 => {
            if fi == 0.0 {
                if V == 0.0 {
                    1.0
                } else if V > Be * Le * C || C == 0.0 {
                    0.0
                } else {
                    0.5 + 0.5 * (1.0 - V / (Be * Le * C)).sqrt()
                }
            } else {
                if V > N + Be * Le * C / fi.tan() {
                    0.0
                } else {
                    let iq = Iq(Bv, Lv, Be, Le, C, fi, Vx, Vy, N, teoria, ctx);
                    (iq * Nq(fi, teoria) - 1.0) / (Nq(fi, teoria) - 1.0)
                }
            }
        }
        RICHARDS => 1.0,
        ROCCIA => {
            if fi != 0.0 && V > N + Be * Le * C / fi.tan() {
                0.0
            } else if Nq(fi, teoria) == 1.0 {
                0.0
            } else {
                let iq = Iq(Bv, Lv, Be, Le, C, fi, Vx, Vy, N, teoria, ctx);
                iq - (1.0 - iq) / (Nq(fi, teoria) - 1.0)
            }
        }
        CUSTOM => {
            let teta = if Vx == 0.0 {
                PI / 2.0
            } else {
                (Vy / Vx).atan()
            };
            let mb = (2.0 + Be / Le) / (1.0 + Be / Le);
            let ml = (2.0 + Le / Be) / (1.0 + Le / Be);
            let m = mb * teta.sin().powi(2) + ml * teta.cos().powi(2);

            if fi == 0.0 {
                if V == 0.0 || C == 0.0 {
                    1.0
                } else {
                    (1.0 - 1.1 * m * V / (Be * Le * C * Nc(fi, teoria))).max(0.0)
                }
            } else {
                let iq = Iq(Bv, Lv, Be, Le, C, fi, Vx, Vy, N, teoria, ctx);
                (iq - (1.0 - iq) / (Nq(fi, teoria) - 1.0)).max(0.0)
            }
        }
        GREEK => {
            if fi == 0.0 {
                if Be * Le * C != 0.0 {
                    0.5 * (1.0 + (1.0 - V / (Be * Le * C)).sqrt())
                } else {
                    1.0
                }
            } else {
                let iq = Iq(Bv, Lv, Be, Le, C, fi, Vx, Vy, N, teoria, ctx);
                (iq * Nq(fi, teoria) - 1.0) / (Nq(fi, teoria) - 1.0)
            }
        }
        _ => 0.0,
    }
}

pub fn Iq(Bv: f64, Lv: f64, Be: f64, Le: f64, C: f64, fi: f64, Vx: f64, Vy: f64, N: f64, teoria: i32, ctx: &CalcContext) -> f64 {
    let V = (Vx * Vx + Vy * Vy).sqrt();

    match teoria {
        TERZAGHI => 1.0,
        MEYERHOF => {
            if fi == 0.0 {
                1.0
            } else if V == 0.0 {
                1.0
            } else {
                let teta = if N != 0.0 {
                    180.0 * (V / N).atan() / PI
                } else {
                    90.0
                };
                (1.0 - teta / 90.0).powi(2)
            }
        }
        BRINCH70 => {
            if fi == 0.0 {
                1.0
            } else if N + Be * Le * C / fi.tan() != 0.0 {
                (1.0 - 0.5 * Vy / (N + Be * Le * C / fi.tan())).powi(5)
            } else {
                1.0
            }
        }
        VESIC => {
            if fi == 0.0 {
                1.0
            } else {
                let V = V.min(N + Be * Le * C / fi.tan());
                let teta = if Vx == 0.0 {
                    PI / 2.0
                } else {
                    (Vy / Vx).atan()
                };
                let mb = (2.0 + Bv / Lv) / (1.0 + Bv / Lv);
                let ml = (2.0 + Lv / Bv) / (1.0 + Lv / Bv);
                let m = mb * teta.sin().powi(2) + ml * teta.cos().powi(2);

                if V != 0.0 {
                    (1.0 - V / (N + Be * Le * C / fi.tan())).powf(m)
                } else {
                    1.0
                }
            }
        }
        BRINCH61 => {
            let m = (2.0 + Be / Le) / (1.0 + Be / Le);
            if fi == 0.0 {
                1.0
            } else if V != 0.0 {
                (1.0 - V / (N + Be * Le * C / fi.tan())).powf(m)
            } else {
                1.0
            }
        }
        EC7 => {
            if fi == 0.0 {
                1.0
            } else {
                let V = V.min(N + Be * Le * C / fi.tan());
                let teta = if Vx == 0.0 {
                    PI / 2.0
                } else {
                    (Vy / Vx).atan()
                };
                let (mb, ml) = if ctx.mEC7 == false {
                    ((2.0 + Be / Le) / (1.0 + Be / Le), (2.0 + Le / Be) / (1.0 + Le / Be))
                } else {
                    ((2.0 + Bv / Lv) / (1.0 + Bv / Lv), (2.0 + Lv / Bv) / (1.0 + Lv / Bv))
                };
                let m = mb * teta.sin().powi(2) + ml * teta.cos().powi(2);

                if V != 0.0 {
                    (1.0 - V / (N + Be * Le * C / fi.tan())).powf(m)
                } else {
                    1.0
                }
            }
        }
        RICHARDS => 1.0,
        ROCCIA => {
            let V = if fi != 0.0 {
                V.min(N + Be * Le * C / fi.tan())
            } else {
                V
            };
            let teta = if Vx == 0.0 {
                PI / 2.0
            } else {
                (Vy / Vx).atan()
            };
            let mb = (2.0 + Be / Le) / (1.0 + Be / Le);
            let ml = (2.0 + Le / Be) / (1.0 + Le / Be);
            let m = mb * teta.sin().powi(2) + ml * teta.cos().powi(2);

            if V != 0.0 && fi != 0.0 {
                (1.0 - V / (N + Be * Le * C / fi.tan())).powf(m)
            } else {
                1.0
            }
        }
        CUSTOM => {
            if fi == 0.0 {
                1.0
            } else {
                let V = V.min(N + Be * Le * C / fi.tan());
                let teta = if Vx == 0.0 {
                    PI / 2.0
                } else {
                    (Vy / Vx).atan()
                };
                let mb = (2.0 + Be / Le) / (1.0 + Be / Le);
                let ml = (2.0 + Le / Be) / (1.0 + Le / Be);
                let m = mb * teta.sin().powi(2) + ml * teta.cos().powi(2);

                if V != 0.0 {
                    (1.0 - V / (N + Be * Le * C / fi.tan())).powf(m + 1.0)
                } else {
                    1.0
                }
            }
        }
        GREEK => {
            if fi == 0.0 {
                1.0
            } else {
                let Vx = Vx.min(N + Be * Le * C / fi.tan());
                let Vy = Vy.min((N + Be * Le * C / fi.tan()) / 0.7);
                let teta = if Vy == 0.0 {
                    PI / 2.0
                } else {
                    (Vx / Vy).atan()
                };

                if N + Be * Le * C / fi.tan() != 0.0 {
                    let iqb = (1.0 - 0.7 * Vy / (N + Be * Le * C / fi.tan())).powi(3);
                    let iql = 1.0 - Vx / (N + Be * Le * C / fi.tan());

                    if V != 0.0 {
                        iqb * (1.0 - 2.0 * teta / PI) + iql * 2.0 * teta / PI
                    } else {
                        1.0
                    }
                } else {
                    1.0
                }
            }
        }
        _ => 0.0,
    }
}

pub fn Iy(Bv: f64, Lv: f64, Be: f64, Le: f64, C: f64, fi: f64, Vx: f64, Vy: f64, N: f64, eta: f64, teoria: i32, ctx: &CalcContext) -> f64 {
    let V = (Vx * Vx + Vy * Vy).sqrt();

    match teoria {
        TERZAGHI => 1.0,
        MEYERHOF => {
            if V == 0.0 {
                1.0
            } else {
                let teta = if N != 0.0 {
                    (V / N).atan()
                } else {
                    PI / 2.0
                };
                if fi == 0.0 {
                    0.0
                } else {
                    (1.0 - teta / fi).powi(2)
                }
            }
        }
        BRINCH70 => {
            if fi == 0.0 {
                0.0
            } else if N + Be * Le * C / fi.tan() != 0.0 {
                (1.0 - (0.7 - 180.0 * eta / (PI * 450.0)) * Vy / (N + Be * Le * C / fi.tan())).powi(5)
            } else {
                1.0
            }
        }
        VESIC => {
            if fi == 0.0 {
                0.0
            } else {
                let V = V.min(N + Be * Le * C / fi.tan());
                let teta = if Vx == 0.0 {
                    PI / 2.0
                } else {
                    (Vy / Vx).atan()
                };
                let mb = (2.0 + Bv / Lv) / (1.0 + Bv / Lv);
                let ml = (2.0 + Lv / Bv) / (1.0 + Lv / Bv);
                let m = mb * teta.sin().powi(2) + ml * teta.cos().powi(2);

                if V != 0.0 {
                    (1.0 - V / (N + Be * Le * C / fi.tan())).powf(m + 1.0)
                } else {
                    1.0
                }
            }
        }
        BRINCH61 => {
            let m = (2.0 + Be / Le) / (1.0 + Be / Le);
            if fi == 0.0 {
                0.0
            } else if V != 0.0 {
                (1.0 - V / (N + Be * Le * C / fi.tan())).powf(m + 1.0)
            } else {
                1.0
            }
        }
        EC7 => {
            if fi == 0.0 {
                0.0
            } else {
                let V = V.min(N + Be * Le * C / fi.tan());
                let teta = if Vx == 0.0 {
                    PI / 2.0
                } else {
                    (Vy / Vx).atan()
                };
                let (mb, ml) = if ctx.mEC7 == false {
                    ((2.0 + Be / Le) / (1.0 + Be / Le), (2.0 + Le / Be) / (1.0 + Le / Be))
                } else {
                    ((2.0 + Bv / Lv) / (1.0 + Bv / Lv), (2.0 + Lv / Bv) / (1.0 + Lv / Bv))
                };
                let m = mb * teta.sin().powi(2) + ml * teta.cos().powi(2);

                if V != 0.0 {
                    (1.0 - V / (N + Be * Le * C / fi.tan())).powf(m + 1.0)
                } else {
                    1.0
                }
            }
        }
        RICHARDS => {
            if fi == 0.0 {
                0.0
            } else {
                1.0
            }
        }
        ROCCIA => {
            let V = if fi != 0.0 {
                V.min(N + Be * Le * C / fi.tan())
            } else {
                V
            };
            let teta = if Vx == 0.0 {
                PI / 2.0
            } else {
                (Vy / Vx).atan()
            };
            let mb = (2.0 + Be / Le) / (1.0 + Be / Le);
            let ml = (2.0 + Le / Be) / (1.0 + Le / Be);
            let m = mb * teta.sin().powi(2) + ml * teta.cos().powi(2);

            if V != 0.0 && fi != 0.0 {
                (1.0 - V / (N + Be * Le * C / fi.tan())).powf(m + 1.0)
            } else {
                1.0
            }
        }
        CUSTOM => {
            if fi == 0.0 {
                0.0
            } else {
                let V = V.min(N + Be * Le * C / fi.tan());
                let teta = if Vx == 0.0 {
                    PI / 2.0
                } else {
                    (Vy / Vx).atan()
                };
                let mb = (2.0 + Be / Le) / (1.0 + Be / Le);
                let ml = (2.0 + Le / Be) / (1.0 + Le / Be);
                let m = mb * teta.sin().powi(2) + ml * teta.cos().powi(2);

                if V != 0.0 {
                    (1.0 - V / (N + Be * Le * C / fi.tan())).powf(m + 2.0)
                } else {
                    1.0
                }
            }
        }
        GREEK => {
            if fi == 0.0 {
                1.0
            } else {
                let Vx = Vx.min(N + Be * Le * C / fi.tan());
                let Vy = Vy.min(N + Be * Le * C / fi.tan());
                let teta = if Vy == 0.0 {
                    PI / 2.0
                } else {
                    (Vx / Vy).atan()
                };

                if N + Be * Le * C / fi.tan() != 0.0 {
                    let iyb = (1.0 - Vy / (N + Be * Le * C / fi.tan())).powi(3);
                    let iyl = 1.0 - Vx / (N + Be * Le * C / fi.tan());

                    if V != 0.0 {
                        iyb * (1.0 - 2.0 * teta / PI) + iyl * 2.0 * teta / PI
                    } else {
                        1.0
                    }
                } else {
                    1.0
                }
            }
        }
        _ => 0.0,
    }
}

// ==========================================
// FATTORI DI INCLINAZIONE BASE: Bc, Bq, By
// ==========================================

pub fn Bc(eta: f64, fi: f64, teoria: i32) -> f64 {
    match teoria {
        TERZAGHI | MEYERHOF | RICHARDS | GREEK => 1.0,
        BRINCH70 => {
            if fi == 0.0 {
                2.0 * eta / (PI + 2.0)
            } else {
                let bq = Bq(eta, fi, teoria);
                bq - (1.0 - bq) / (Nq(fi, teoria) - 1.0)
            }
        }
        VESIC => {
            if fi == 0.0 {
                1.0 - 2.0 * eta / (PI + 2.0)
            } else {
                let bq = Bq(eta, fi, teoria);
                bq - (1.0 - bq) / (Nq(fi, teoria) - 1.0)
            }
        }
        BRINCH61 | EC7 => {
            if fi == 0.0 {
                1.0 - 2.0 * eta / (PI + 2.0)
            } else {
                let bq = Bq(eta, fi, teoria);
                bq - (1.0 - bq) / (Nc(fi, teoria) * fi.tan())
            }
        }
        ROCCIA | CUSTOM => {
            if fi == 0.0 {
                1.0 - 2.0 * eta / (PI + 2.0)
            } else {
                let bq = Bq(eta, fi, teoria);
                bq - (1.0 - bq) / (Nq(fi, teoria) - 1.0)
            }
        }
        _ => 0.0,
    }
}

pub fn Bq(eta: f64, fi: f64, teoria: i32) -> f64 {
    match teoria {
        TERZAGHI | MEYERHOF | RICHARDS | GREEK => 1.0,
        BRINCH70 | VESIC | BRINCH61 | EC7 | ROCCIA | CUSTOM => {
            if fi == 0.0 {
                1.0
            } else {
                (1.0 - eta * fi.tan()).powi(2)
            }
        }
        _ => 0.0,
    }
}

pub fn By(eta: f64, fi: f64, teoria: i32) -> f64 {
    match teoria {
        TERZAGHI | MEYERHOF | RICHARDS | GREEK => 1.0,
        BRINCH70 => {
            if fi == 0.0 {
                0.0
            } else {
                (-2.7 * eta * fi.tan()).exp()
            }
        }
        VESIC | EC7 | ROCCIA | CUSTOM => {
            if fi == 0.0 {
                0.0
            } else {
                (1.0 - eta * fi.tan()).powi(2)
            }
        }
        BRINCH61 => {
            if fi == 0.0 {
                0.0
            } else {
                let bq = Bq(eta, fi, teoria);
                bq - (1.0 - bq) / (Nc(fi, teoria) * fi.tan())
            }
        }
        _ => 0.0,
    }
}

// ==========================================
// FATTORI DI INCLINAZIONE ESTRADOSSO: Gc, Gq, Gy
// ==========================================

pub fn Gc(beta: f64, fi: f64, teoria: i32) -> f64 {
    match teoria {
        TERZAGHI | MEYERHOF | EC7 | RICHARDS | GREEK => 1.0,
        BRINCH70 => {
            if fi == 0.0 {
                2.0 * beta / (PI + 2.0)
            } else {
                let gq = Gq(beta, fi, teoria);
                gq - (1.0 - gq) / (Nq(fi, teoria) - 1.0)
            }
        }
        VESIC => {
            if fi == 0.0 {
                1.0 - 2.0 * beta / (PI + 2.0)
            } else {
                let gq = Gq(beta, fi, teoria);
                gq - (1.0 - gq) / (Nq(fi, teoria) - 1.0)
            }
        }
        BRINCH61 => {
            if fi == 0.0 {
                1.0 - 2.0 * beta / (PI + 2.0)
            } else {
                let gq = Gq(beta, fi, teoria);
                gq - (1.0 - gq) / (Nc(fi, teoria) * fi.tan())
            }
        }
        ROCCIA | CUSTOM => {
            if fi == 0.0 {
                1.0 - 2.0 * beta / (PI + 2.0)
            } else {
                let gq = Gq(beta, fi, teoria);
                gq - (1.0 - gq) / (Nq(fi, teoria) - 1.0)
            }
        }
        _ => 0.0,
    }
}

pub fn Gq(beta: f64, fi: f64, teoria: i32) -> f64 {
    match teoria {
        TERZAGHI | MEYERHOF | EC7 | RICHARDS | GREEK => 1.0,
        BRINCH70 | VESIC | BRINCH61 | ROCCIA | CUSTOM => {
            if fi == 0.0 {
                1.0
            } else {
                (1.0 - beta.tan()).powi(2)
            }
        }
        _ => 0.0,
    }
}

pub fn Gy(beta: f64, fi: f64, teoria: i32) -> f64 {
    match teoria {
        TERZAGHI | MEYERHOF | EC7 | RICHARDS | GREEK => 1.0,
        BRINCH70 | VESIC | BRINCH61 | ROCCIA | CUSTOM => {
            if fi == 0.0 {
                0.0
            } else {
                (1.0 - beta.tan()).powi(2)
            }
        }
        _ => 0.0,
    }
}

// ==========================================
// FATTORI SISMICI: Ec, Eq, Ey
// ==========================================

pub fn Ec(Bv: f64, Be: f64, D: f64, gamma: f64, fi: f64, C: f64, kh: f64, kv: f64, khi: f64, N: f64, Mx: f64, teoria: i32, sisma: i32, trsisma: i32) -> f64 {
    if sisma == 0 || fi == 0.0 {
        return 1.0;
    }

    let kh = kh.min(fi.tan());

    match (sisma, trsisma) {
        (1, CINPSEUDO) | (1, CINMAUGERI) | (1, CINCASCONE) => 1.0,
        (1, CINPAOLUCCI) => 1.0 - 0.36 * kh,
        (2, INRZMAUGERI) => {
            let d0 = 70.06 * fi.tan().powi(3) - 171.07 * fi.tan().powi(2) + 129.90 * fi.tan() - 29.61;
            let e = 1.27 * fi.tan() - 1.07;
            d0 * khi.powi(2) + e * khi + 1.0
        }
        (2, INRZPAOLUCCI) => {
            if N == 0.0 {
                (1.0 - khi / fi.tan()).powf(0.35)
            } else {
                (1.0 - khi / 0.85).powi(3) * (1.0 - Mx / (0.5 * N * Bv)).powf(1.8) * (1.0 - kh / fi.tan()).powf(0.35)
            }
        }
        (2, INRZBUDHU) => {
            let h = 0.5 * Be / (PI / 4.0 + fi / 2.0).cos() * (PI / 2.0 * fi.tan()).exp() + D;
            let d = C / (gamma * h);
            (-4.3 * khi.powf(1.0 + d)).exp()
        }
        (2, INRZREB) => {
            (KP(fi, kh, kv, sisma) / KA(fi, kh, kv, sisma) - 1.0) / fi.tan() / Nc(fi, teoria)
        }
        _ => 1.0,
    }
}

pub fn Eq(Bv: f64, fi: f64, kh: f64, kv: f64, khi: f64, N: f64, Mx: f64, teoria: i32, sisma: i32, trsisma: i32) -> f64 {
    if sisma == 0 || fi == 0.0 {
        return 1.0;
    }

    let kh = kh.min(fi.tan());

    match (sisma, trsisma) {
        (1, CINPSEUDO) => 1.0,
        (1, CINMAUGERI) => {
            let f = 43.29 * fi.tan().powi(3) - 105.80 * fi.tan().powi(2) + 81.09 * fi.tan() - 19.91;
            let g = -2.8 * fi.tan().powi(3) + 6.66 * fi.tan().powi(2) - 4.6 * fi.tan() + 0.35;
            f * kh.powi(2) + g * kh + 1.0
        }
        (1, CINPAOLUCCI) => (1.0 - kh / fi.tan()).powf(0.35),
        (1, CINCASCONE) => 1.0,
        (2, INRZMAUGERI) => {
            let h = 63.69 * fi.tan().powi(3) - 154.31 * fi.tan().powi(2) + 117.70 * fi.tan() - 26.34;
            let i = -4.49 * fi.tan().powi(3) + 10.58 * fi.tan().powi(2) - 8.48 * fi.tan() - 0.22;
            h * khi.powi(2) + i * khi + 1.0
        }
        (2, INRZPAOLUCCI) => {
            if N == 0.0 {
                (1.0 - khi / fi.tan()).powf(0.35)
            } else {
                (1.0 - khi / 0.85).powi(3) * (1.0 - Mx / (0.5 * N * Bv)).powf(1.8) * (1.0 - kh / fi.tan()).powf(0.35)
            }
        }
        (2, INRZBUDHU) => (1.0 - kv) * (-5.3 * khi.powf(1.2) / (1.0 - kv)).exp(),
        (2, INRZCASCONE) => 1.0,
        (2, INRZREB) => KP(fi, kh, kv, sisma) / KA(fi, kh, kv, sisma) / Nq(fi, teoria),
        _ => 1.0,
    }
}

pub fn Ey(Bv: f64, fi: f64, kh: f64, kv: f64, khi: f64, N: f64, Mx: f64, teoria: i32, ennegamma: i32, sisma: i32, trsisma: i32, ctx: &CalcContext) -> f64 {
    if sisma == 0 || fi == 0.0 {
        return 1.0;
    }

    let kh = kh.min(fi.tan());

    match (sisma, trsisma) {
        (1, CINPSEUDO) => 1.0,
        (1, CINMAUGERI) => {
            let a = 7.23 * fi.tan().powi(3) - 18.39 * fi.tan().powi(2) + 15.22 * fi.tan() - 5.39;
            a * kh + 1.0
        }
        (1, CINPAOLUCCI) => (1.0 - kh / fi.tan()).powf(0.35),
        (1, CINCASCONE) => (1.0 - kh / fi.tan()).powf(0.45),
        (2, INRZMAUGERI) => {
            let b = -70.51 * fi.tan().powi(3) + 143.84 * fi.tan().powi(2) - 98.79 * fi.tan() + 27.64;
            let c = 12.90 * fi.tan().powi(3) - 35.04 * fi.tan().powi(2) + 30.27 * fi.tan() - 12.48;
            b * khi.powi(2) + c * khi + 1.0
        }
        (2, INRZPAOLUCCI) => {
            if N == 0.0 {
                (1.0 - khi / fi.tan()).powf(0.35)
            } else {
                (1.0 - khi / 0.85).powi(3) * (1.0 - Mx / (0.5 * N * Bv)).powf(1.8) * (1.0 - kh / fi.tan()).powf(0.35)
            }
        }
        (2, INRZBUDHU) => (1.0 - 2.0 * kv / 3.0) * (-9.0 * khi.powf(1.1) / (1.0 - kv)).exp(),
        (2, INRZCASCONE) => (1.0 - kh / fi.tan()).powf(0.45) * (1.0 - 0.7 * khi).sqrt(),
        (2, INRZREB) => {
            let ny_res = Ny(fi, teoria, ennegamma, ctx);
            (KP(fi, kh, kv, sisma) / KA(fi, kh, kv, sisma) - 1.0) * RoA(fi, kh, kv, sisma).tan() / ny_res.value
        }
        _ => 1.0,
    }
}

// ==========================================
// FATTORI DI PUNZONAMENTO: Psic, Psiq, Psiy
// ==========================================

pub fn Psic(Bv: f64, Lv: f64, fi: f64, C: f64, sigma: f64, Eed: f64, dr: f64, teoria: i32, punz: bool, critpunz: i32, ctx: &CalcContext) -> f64 {
    if !punz {
        return 1.0;
    }

    match critpunz {
        PUNZTERZA => {
            if fi == 0.0 {
                1.0
            } else {
                let fi_rid = (2.0 * fi.tan() / 3.0).atan();
                2.0 * Nc(fi_rid, teoria) / (3.0 * Nc(fi, teoria))
            }
        }
        PUNZVESIC => {
            if fi == 0.0 {
                1.0
            } else if dr > 2.0 / 3.0 {
                1.0
            } else {
                0.0
            }
        }
        PUNZRIGID => {
            if fi == 0.0 {
                1.0
            } else {
                let rig = Ir(fi, C, sigma, Eed, ctx);
                let rig_crit = Ir_crit(Bv, Lv, fi);
                if rig < rig_crit {
                    let alfa = (0.6 * Bv / Lv - 4.4) * fi.tan() + (3.07 * fi.sin() * (2.0 * rig).log10()) / (1.0 + fi.sin());
                    alfa.exp()
                } else {
                    1.0
                }
            }
        }
        _ => 1.0,
    }
}

pub fn Psiq(Bv: f64, Lv: f64, fi: f64, C: f64, sigma: f64, Eed: f64, dr: f64, teoria: i32, punz: bool, critpunz: i32, ctx: &CalcContext) -> f64 {
    if !punz {
        return 1.0;
    }

    match critpunz {
        PUNZTERZA => {
            if fi == 0.0 {
                1.0
            } else {
                let fi_rid = (2.0 * fi.tan() / 3.0).atan();
                Nq(fi_rid, teoria) / Nq(fi, teoria)
            }
        }
        PUNZVESIC => {
            if fi == 0.0 {
                1.0
            } else {
                let fi_rid = ((2.0 / 3.0 + dr - 0.75 * dr * dr) * fi.tan()).atan();
                if dr > 2.0 / 3.0 {
                    1.0
                } else {
                    Nq(fi_rid, teoria) / Nq(fi, teoria)
                }
            }
        }
        PUNZRIGID => {
            if fi == 0.0 {
                1.0
            } else {
                let rig = Ir(fi, C, sigma, Eed, ctx);
                let rig_crit = Ir_crit(Bv, Lv, fi);
                if rig < rig_crit {
                    let alfa = (0.6 * Bv / Lv - 4.4) * fi.tan() + (3.07 * fi.sin() * (2.0 * rig).log10()) / (1.0 + fi.sin());
                    alfa.exp()
                } else {
                    1.0
                }
            }
        }
        _ => 1.0,
    }
}

pub fn Psiy(Bv: f64, Lv: f64, fi: f64, C: f64, sigma: f64, Eed: f64, dr: f64, teoria: i32, ennegamma: i32, punz: bool, critpunz: i32, ctx: &CalcContext) -> f64 {
    if !punz {
        return 1.0;
    }

    match critpunz {
        PUNZTERZA => {
            if fi == 0.0 {
                1.0
            } else {
                let fi_rid = (2.0 * fi.tan() / 3.0).atan();
                let ny_rid = Ny(fi_rid, teoria, ennegamma, ctx);
                let ny = Ny(fi, teoria, ennegamma, ctx);
                ny_rid.value / ny.value
            }
        }
        PUNZVESIC => {
            if fi == 0.0 {
                1.0
            } else {
                let fi_rid = ((2.0 / 3.0 + dr - 0.75 * dr * dr) * fi.tan()).atan();
                if dr > 2.0 / 3.0 {
                    1.0
                } else {
                    let ny_rid = Ny(fi_rid, teoria, ennegamma, ctx);
                    let ny = Ny(fi, teoria, ennegamma, ctx);
                    ny_rid.value / ny.value
                }
            }
        }
        PUNZRIGID => {
            if fi == 0.0 {
                1.0
            } else {
                let rig = Ir(fi, C, sigma, Eed, ctx);
                let rig_crit = Ir_crit(Bv, Lv, fi);
                if rig < rig_crit {
                    let alfa = (0.6 * Bv / Lv - 4.4) * fi.tan() + (3.07 * fi.sin() * (2.0 * rig).log10()) / (1.0 + fi.sin());
                    alfa.exp()
                } else {
                    1.0
                }
            }
        }
        _ => 1.0,
    }
}

// ==========================================
// FATTORI GLOBALI: Ac, Aq, Ay, A4
// ==========================================

// ---- Ac(): da GlobalMembers.cs "public static float Ac(Q_limite_input inp)" ----
pub fn Ac(inp: &QLimiteInput, ctx: &CalcContext) -> f64 {
    let psic = if inp.punz {
        Psic(inp.Bv, inp.Lv, inp.fi, inp.C, inp.sigma, inp.Eed, inp.Dr, inp.teoria, inp.punz, inp.critpunz, ctx)
    } else {
        1.0
    };
    let ec = if inp.sisma >= 1 {
        Ec(inp.Bv, inp.Be, inp.D, inp.gamma2, inp.fi, inp.C, inp.khk, inp.kv, inp.khi, inp.N, inp.Mx, inp.teoria, inp.sisma, inp.trsisma)
    } else {
        1.0
    };

    match inp.teoria {
        TERZAGHI => Sc(inp.Bv, inp.Lv, inp.Be, inp.Le, inp.D, inp.C, inp.fi, inp.Vx, inp.Vy, inp.N, inp.teoria, ctx) * psic * ec,
        MEYERHOF => {
            if inp.Vy == 0.0 {
                Sc(inp.Bv, inp.Lv, inp.Be, inp.Le, inp.D, inp.C, inp.fi, inp.Vx, inp.Vy, inp.N, inp.teoria, ctx) * Dc(inp.D, inp.Bv, inp.Lv, inp.Be, inp.fi, inp.teoria, ctx.prof, ctx) * psic * ec
            } else {
                Sc(inp.Bv, inp.Lv, inp.Be, inp.Le, inp.D, inp.C, inp.fi, inp.Vx, inp.Vy, inp.N, inp.teoria, ctx) * Dc(inp.D, inp.Bv, inp.Lv, inp.Be, inp.fi, inp.teoria, ctx.prof, ctx) * Ic(inp.Bv, inp.Lv, inp.Be, inp.Le, inp.C, inp.fi, inp.Vx, inp.Vy, inp.N, inp.teoria, ctx) * psic * ec
            }
        }
        BRINCH70 => {
            if inp.fi == 0.0 {
                if inp.setC == 0 {
                    (1.0 + Sc(inp.Bv, inp.Lv, inp.Be, inp.Le, inp.D, inp.C, inp.fi, inp.Vx, inp.Vy, inp.N, inp.teoria, ctx) + Dc(inp.D, inp.Bv, inp.Lv, inp.Be, inp.fi, inp.teoria, ctx.prof, ctx) - Ic(inp.Bv, inp.Lv, inp.Be, inp.Le, inp.C, inp.fi, inp.Vx, inp.Vy, inp.N, inp.teoria, ctx) - Gc(inp.beta, inp.fi, inp.teoria) - Bc(inp.eta, inp.fi, inp.teoria)) * psic * ec
                } else {
                    (1.0 + ScL(inp.Be, inp.Le, inp.C, inp.fi, inp.Vx, inp.N) + DcL(inp.D, inp.Lv, inp.Le, inp.fi, ctx.profBH) - IcL(inp.Be, inp.Le, inp.C, inp.fi, inp.Vx, inp.N) - Gc(inp.beta, inp.fi, inp.teoria) - Bc(inp.eta, inp.fi, inp.teoria)) * psic * ec
                }
            } else {
                if inp.setC == 0 {
                    Sc(inp.Bv, inp.Lv, inp.Be, inp.Le, inp.D, inp.C, inp.fi, inp.Vx, inp.Vy, inp.N, inp.teoria, ctx) * Dc(inp.D, inp.Bv, inp.Lv, inp.Be, inp.fi, inp.teoria, ctx.prof, ctx) * Ic(inp.Bv, inp.Lv, inp.Be, inp.Le, inp.C, inp.fi, inp.Vx, inp.Vy, inp.N, inp.teoria, ctx) * Gc(inp.beta, inp.fi, inp.teoria) * Bc(inp.eta, inp.fi, inp.teoria) * psic * ec
                } else {
                    ScL(inp.Be, inp.Le, inp.C, inp.fi, inp.Vx, inp.N) * DcL(inp.D, inp.Lv, inp.Le, inp.fi, ctx.profBH) * IcL(inp.Be, inp.Le, inp.C, inp.fi, inp.Vx, inp.N) * Gc(inp.beta, inp.fi, inp.teoria) * Bc(inp.eta, inp.fi, inp.teoria) * psic * ec
                }
            }
        }
        VESIC | BRINCH61 | ROCCIA | CUSTOM => {
            Sc(inp.Bv, inp.Lv, inp.Be, inp.Le, inp.D, inp.C, inp.fi, inp.Vx, inp.Vy, inp.N, inp.teoria, ctx) * Dc(inp.D, inp.Bv, inp.Lv, inp.Be, inp.fi, inp.teoria, ctx.prof, ctx) * Ic(inp.Bv, inp.Lv, inp.Be, inp.Le, inp.C, inp.fi, inp.Vx, inp.Vy, inp.N, inp.teoria, ctx) * Gc(inp.beta, inp.fi, inp.teoria) * Bc(inp.eta, inp.fi, inp.teoria) * psic * ec
        }
        EC7 => {
            Sc(inp.Bv, inp.Lv, inp.Be, inp.Le, inp.D, inp.C, inp.fi, inp.Vx, inp.Vy, inp.N, inp.teoria, ctx) * Ic(inp.Bv, inp.Lv, inp.Be, inp.Le, inp.C, inp.fi, inp.Vx, inp.Vy, inp.N, inp.teoria, ctx) * Bc(inp.eta, inp.fi, inp.teoria) * psic * ec
        }
        RICHARDS => 1.0 * psic * ec,
        GREEK => {
            Sc(inp.Bv, inp.Lv, inp.Be, inp.Le, inp.D, inp.C, inp.fi, inp.Vx, inp.Vy, inp.N, inp.teoria, ctx) * Ic(inp.Bv, inp.Lv, inp.Be, inp.Le, inp.C, inp.fi, inp.Vx, inp.Vy, inp.N, inp.teoria, ctx) * psic * ec
        }
        _ => 0.0,
    }
}

// ---- Aq(): da "public static float Aq(Q_limite_input inp)" ----
pub fn Aq(inp: &QLimiteInput, ctx: &CalcContext) -> f64 {
    let psiq = if inp.punz {
        Psiq(inp.Bv, inp.Lv, inp.fi, inp.C, inp.sigma, inp.Eed, inp.Dr, inp.teoria, inp.punz, inp.critpunz, ctx)
    } else {
        1.0
    };
    let eq = if inp.sisma >= 1 {
        Eq(inp.Bv, inp.fi, inp.khk, inp.kv, inp.khi, inp.N, inp.Mx, inp.teoria, inp.sisma, inp.trsisma)
    } else {
        1.0
    };

    match inp.teoria {
        TERZAGHI | RICHARDS => 1.0 * psiq * eq,
        MEYERHOF => {
            if inp.Vy == 0.0 {
                Sq(inp.Bv, inp.Lv, inp.Be, inp.Le, inp.D, inp.C, inp.fi, inp.Vx, inp.Vy, inp.N, inp.teoria, ctx) * Dq(inp.D, inp.Bv, inp.Lv, inp.Be, inp.fi, inp.teoria, ctx.prof, ctx) * psiq * eq
            } else {
                Sq(inp.Bv, inp.Lv, inp.Be, inp.Le, inp.D, inp.C, inp.fi, inp.Vx, inp.Vy, inp.N, inp.teoria, ctx) * Dq(inp.D, inp.Bv, inp.Lv, inp.Be, inp.fi, inp.teoria, ctx.prof, ctx) * Iq(inp.Bv, inp.Lv, inp.Be, inp.Le, inp.C, inp.fi, inp.Vx, inp.Vy, inp.N, inp.teoria, ctx) * psiq * eq
            }
        }
        BRINCH70 => {
            if inp.fi == 0.0 {
                1.0 * psiq * eq
            } else {
                if inp.setC == 0 {
                    Sq(inp.Bv, inp.Lv, inp.Be, inp.Le, inp.D, inp.C, inp.fi, inp.Vx, inp.Vy, inp.N, inp.teoria, ctx) * Dq(inp.D, inp.Bv, inp.Lv, inp.Be, inp.fi, inp.teoria, ctx.prof, ctx) * Iq(inp.Bv, inp.Lv, inp.Be, inp.Le, inp.C, inp.fi, inp.Vx, inp.Vy, inp.N, inp.teoria, ctx) * Gq(inp.beta, inp.fi, inp.teoria) * Bq(inp.eta, inp.fi, inp.teoria) * psiq * eq
                } else {
                    SqL(inp.Be, inp.Le, inp.C, inp.fi, inp.Vx, inp.N) * DqL(inp.D, inp.Lv, inp.Le, inp.fi, ctx.profBH) * IqL(inp.Be, inp.Le, inp.C, inp.fi, inp.Vx, inp.N) * Gq(inp.beta, inp.fi, inp.teoria) * Bq(inp.eta, inp.fi, inp.teoria) * psiq * eq
                }
            }
        }
        VESIC | ROCCIA | CUSTOM => {
            Sq(inp.Bv, inp.Lv, inp.Be, inp.Le, inp.D, inp.C, inp.fi, inp.Vx, inp.Vy, inp.N, inp.teoria, ctx) * Dq(inp.D, inp.Bv, inp.Lv, inp.Be, inp.fi, inp.teoria, ctx.prof, ctx) * Iq(inp.Bv, inp.Lv, inp.Be, inp.Le, inp.C, inp.fi, inp.Vx, inp.Vy, inp.N, inp.teoria, ctx) * Gq(inp.beta, inp.fi, inp.teoria) * Bq(inp.eta, inp.fi, inp.teoria) * psiq * eq
        }
        BRINCH61 => {
            if inp.fi == 0.0 {
                1.0 * psiq * eq
            } else {
                Sq(inp.Bv, inp.Lv, inp.Be, inp.Le, inp.D, inp.C, inp.fi, inp.Vx, inp.Vy, inp.N, inp.teoria, ctx) * Dq(inp.D, inp.Bv, inp.Lv, inp.Be, inp.fi, inp.teoria, ctx.prof, ctx) * Iq(inp.Bv, inp.Lv, inp.Be, inp.Le, inp.C, inp.fi, inp.Vx, inp.Vy, inp.N, inp.teoria, ctx) * Gq(inp.beta, inp.fi, inp.teoria) * Bq(inp.eta, inp.fi, inp.teoria) * psiq * eq
            }
        }
        EC7 => {
            if inp.fi == 0.0 {
                1.0 * psiq * eq
            } else {
                Sq(inp.Bv, inp.Lv, inp.Be, inp.Le, inp.D, inp.C, inp.fi, inp.Vx, inp.Vy, inp.N, inp.teoria, ctx) * Iq(inp.Bv, inp.Lv, inp.Be, inp.Le, inp.C, inp.fi, inp.Vx, inp.Vy, inp.N, inp.teoria, ctx) * Bq(inp.eta, inp.fi, inp.teoria) * psiq * eq
            }
        }
        GREEK => {
            Sq(inp.Bv, inp.Lv, inp.Be, inp.Le, inp.D, inp.C, inp.fi, inp.Vx, inp.Vy, inp.N, inp.teoria, ctx) * Iq(inp.Bv, inp.Lv, inp.Be, inp.Le, inp.C, inp.fi, inp.Vx, inp.Vy, inp.N, inp.teoria, ctx) * psiq * eq
        }
        _ => 0.0,
    }
}

// ---- Ay(): da "public static float Ay(Q_limite_input inp)" ----
pub fn Ay(inp: &QLimiteInput, ctx: &CalcContext) -> f64 {
    let psiy = if inp.punz {
        Psiy(inp.Bv, inp.Lv, inp.fi, inp.C, inp.sigma, inp.Eed, inp.Dr, inp.teoria, inp.ennegamma, inp.punz, inp.critpunz, ctx)
    } else {
        1.0
    };
    let ey = if inp.sisma >= 1 {
        Ey(inp.Bv, inp.fi, inp.khk, inp.kv, inp.khi, inp.N, inp.Mx, inp.teoria, inp.ennegamma, inp.sisma, inp.trsisma, ctx)
    } else {
        1.0
    };

    match inp.teoria {
        TERZAGHI => Sy(inp.Bv, inp.Lv, inp.Be, inp.Le, inp.C, inp.fi, inp.Vx, inp.Vy, inp.N, inp.eta, inp.teoria, ctx) * psiy * ey,
        MEYERHOF => {
            if inp.Vy == 0.0 {
                Sy(inp.Bv, inp.Lv, inp.Be, inp.Le, inp.C, inp.fi, inp.Vx, inp.Vy, inp.N, inp.eta, inp.teoria, ctx) * Dy(inp.D, inp.Bv, inp.Lv, inp.fi, inp.teoria, ctx.prof) * psiy * ey
            } else {
                Sy(inp.Bv, inp.Lv, inp.Be, inp.Le, inp.C, inp.fi, inp.Vx, inp.Vy, inp.N, inp.eta, inp.teoria, ctx) * Dy(inp.D, inp.Bv, inp.Lv, inp.fi, inp.teoria, ctx.prof) * Iy(inp.Bv, inp.Lv, inp.Be, inp.Le, inp.C, inp.fi, inp.Vx, inp.Vy, inp.N, inp.eta, inp.teoria, ctx) * psiy * ey
            }
        }
        BRINCH70 => {
            if inp.fi == 0.0 {
                0.0
            } else {
                if inp.setY == 0 {
                    Sy(inp.Bv, inp.Lv, inp.Be, inp.Le, inp.C, inp.fi, inp.Vx, inp.Vy, inp.N, inp.eta, inp.teoria, ctx) * Dy(inp.D, inp.Bv, inp.Lv, inp.fi, inp.teoria, ctx.prof) * Iy(inp.Bv, inp.Lv, inp.Be, inp.Le, inp.C, inp.fi, inp.Vx, inp.Vy, inp.N, inp.eta, inp.teoria, ctx) * Gy(inp.beta, inp.fi, inp.teoria) * By(inp.eta, inp.fi, inp.teoria) * psiy * ey
                } else {
                    SyL(inp.Bv, inp.Lv, inp.Be, inp.Le, inp.C, inp.fi, inp.Vx, inp.Vy, inp.N, inp.eta, inp.teoria, ctx) * DyL(inp.fi) * IyL(inp.Be, inp.Le, inp.C, inp.fi, inp.Vx, inp.N) * Gy(inp.beta, inp.fi, inp.teoria) * By(inp.eta, inp.fi, inp.teoria) * psiy * ey
                }
            }
        }
        VESIC | BRINCH61 | ROCCIA | CUSTOM => {
            if inp.fi == 0.0 {
                0.0
            } else {
                Sy(inp.Bv, inp.Lv, inp.Be, inp.Le, inp.C, inp.fi, inp.Vx, inp.Vy, inp.N, inp.eta, inp.teoria, ctx) * Dy(inp.D, inp.Bv, inp.Lv, inp.fi, inp.teoria, ctx.prof) * Iy(inp.Bv, inp.Lv, inp.Be, inp.Le, inp.C, inp.fi, inp.Vx, inp.Vy, inp.N, inp.eta, inp.teoria, ctx) * Gy(inp.beta, inp.fi, inp.teoria) * By(inp.eta, inp.fi, inp.teoria) * psiy * ey
            }
        }
        EC7 => {
            if inp.fi == 0.0 {
                0.0
            } else {
                Sy(inp.Bv, inp.Lv, inp.Be, inp.Le, inp.C, inp.fi, inp.Vx, inp.Vy, inp.N, inp.eta, inp.teoria, ctx) * Iy(inp.Bv, inp.Lv, inp.Be, inp.Le, inp.C, inp.fi, inp.Vx, inp.Vy, inp.N, inp.eta, inp.teoria, ctx) * By(inp.eta, inp.fi, inp.teoria) * psiy * ey
            }
        }
        RICHARDS => {
            if inp.fi == 0.0 {
                0.0
            } else {
                1.0 * psiy * ey
            }
        }
        GREEK => {
            Sy(inp.Bv, inp.Lv, inp.Be, inp.Le, inp.C, inp.fi, inp.Vx, inp.Vy, inp.N, inp.eta, inp.teoria, ctx) * Iy(inp.Bv, inp.Lv, inp.Be, inp.Le, inp.C, inp.fi, inp.Vx, inp.Vy, inp.N, inp.eta, inp.teoria, ctx) * psiy * ey
        }
        _ => 0.0,
    }
}

pub fn A4(Be: f64, Le: f64, beta: f64, fi: f64, gamma: f64, teoria: i32) -> f64 {
    let (Be, Le) = if Be > Le { (Le, Be) } else { (Be, Le) };

    match teoria {
        TERZAGHI | MEYERHOF | BRINCH70 | EC7 | RICHARDS | ROCCIA | CUSTOM | GREEK => 0.0,
        VESIC => {
            if beta > 0.0 && fi == 0.0 {
                -gamma * Be * beta.sin()
            } else {
                0.0
            }
        }
        BRINCH61 => {
            if beta > 0.0 && fi == 0.0 {
                -2.0 * beta.sin() * (1.0 - 0.4 * Be / Le)
            } else {
                0.0
            }
        }
        _ => 0.0,
    }
}

// ==========================================
// FUNZIONI HELPER
// ==========================================

pub fn Ir(fi: f64, C: f64, sigma: f64, Eed: f64, _ctx: &CalcContext) -> f64 {
    let k0 = 1.0 - fi.sin();
    let ni = k0 / (1.0 + k0);
    let E = Eed * (1.0 - ni - 2.0 * ni * ni) / (1.0 - ni);
    let G = 0.5 * E / (1.0 + ni);

    if C + sigma * fi.tan() != 0.0 {
        G / (C + sigma * fi.tan())
    } else {
        1000.0
    }
}

pub fn Ir_crit(B: f64, L: f64, fi: f64) -> f64 {
    0.5 * ((3.3 - 0.45 * B / L) / (PI / 4.0 - fi / 2.0).tan()).exp()
}

pub fn RoA(fi: f64, kh: f64, kv: f64, sisma: i32) -> f64 {
    let delta = 0.5 * fi;
    let teta = if sisma >= 1 {
        (kh / (1.0 - kv)).atan()
    } else {
        0.0
    };

    let x = ((fi - teta).tan() * ((fi - teta).tan() + 1.0 / (fi - teta).tan()) * (1.0 + (delta + teta).tan() / (fi - teta).tan())).sqrt()
        - (fi - teta).tan();
    let x = x / (1.0 + (delta + teta).tan() * ((fi - teta).tan() + 1.0 / (fi - teta).tan()));

    fi - teta + x.atan()
}

pub fn RoP(fi: f64, kh: f64, kv: f64, sisma: i32) -> f64 {
    let delta = 0.5 * fi;
    let teta = if sisma >= 1 {
        (kh / (1.0 - kv)).atan()
    } else {
        0.0
    };

    let x = ((fi - teta).tan() * ((fi - teta).tan() + 1.0 / (fi - teta).tan()) * (1.0 + (delta + teta).tan() / (fi - teta).tan())).sqrt()
        + (fi - teta).tan();
    let x = x / (1.0 + (delta + teta).tan() * ((fi - teta).tan() + 1.0 / (fi - teta).tan()));

    teta - fi + x.atan()
}

pub fn KA(fi: f64, kh: f64, kv: f64, sisma: i32) -> f64 {
    let delta = 0.5 * fi;
    let teta = if sisma >= 1 {
        (kh / (1.0 - kv)).atan()
    } else {
        0.0
    };

    let x = teta.cos() * (delta + teta).cos() * (1.0 + ((fi + delta).sin() * (fi - teta).sin() / (delta + teta).cos()).sqrt()).powi(2);
    (fi - teta).cos().powi(2) / x
}

pub fn KP(fi: f64, kh: f64, kv: f64, sisma: i32) -> f64 {
    let delta = 0.5 * fi;
    let teta = if sisma >= 1 {
        (kh / (1.0 - kv)).atan()
    } else {
        0.0
    };

    let x = teta.cos() * (delta + teta).cos() * (1.0 - ((fi + delta).sin() * (fi - teta).sin() / (delta + teta).cos()).sqrt()).powi(2);
    (fi - teta).cos().powi(2) / x
}

// ==========================================
// FATTORI "L" PER BRINCH HANSEN
// ==========================================

pub fn ScL(Be: f64, Le: f64, C: f64, fi: f64, Vx: f64, N: f64) -> f64 {
    if fi == 0.0 {
        let icl = IcL(Be, Le, C, fi, Vx, N);
        let icl = if icl == 0.0 { 1.0 } else { icl };
        0.2 * icl * Le / Be
    } else {
        let sql = SqL(Be, Le, C, fi, Vx, N);
        sql - (1.0 - sql) / (Nq(fi, BRINCH70) - 1.0)
    }
}

pub fn SqL(Be: f64, Le: f64, C: f64, fi: f64, Vx: f64, N: f64) -> f64 {
    if fi == 0.0 {
        1.0
    } else {
        1.0 + IqL(Be, Le, C, fi, Vx, N) * Le / Be * fi.sin()
    }
}

pub fn SyL(Bv: f64, Lv: f64, Be: f64, Le: f64, C: f64, fi: f64, Vx: f64, Vy: f64, N: f64, eta: f64, teoria: i32, ctx: &CalcContext) -> f64 {
    if fi == 0.0 {
        0.0
    } else {
        let iyl = IyL(Be, Le, C, fi, Vx, N);
        let iy = Iy(Bv, Lv, Be, Le, C, fi, Vx, Vy, N, eta, teoria, ctx);
        let mut syl = 1.0 - 0.4 * iyl * Le / (iy * Be);
        if syl < 0.6 {
            syl = 0.6;
        }
        syl
    }
}

pub fn DcL(D: f64, Lv: f64, Le: f64, fi: f64, profBH: bool) -> f64 {
    let L = if !profBH { Le } else { Lv };
    if fi == 0.0 {
        0.4 * K(D, L)
    } else {
        let dql = DqL(D, Lv, Le, fi, profBH);
        let nq = Nq(fi, BRINCH70);
        dql - (1.0 - dql) / (nq - 1.0)
    }
}

pub fn DqL(D: f64, Lv: f64, Le: f64, fi: f64, profBH: bool) -> f64 {
    let L = if !profBH { Le } else { Lv };
    if fi == 0.0 {
        1.0
    } else {
        1.0 + 2.0 * K(D, L) * (1.0 - fi.sin()).powi(2) * fi.tan()
    }
}

pub fn DyL(fi: f64) -> f64 {
    if fi == 0.0 {
        0.0
    } else {
        1.0
    }
}

pub fn IcL(Be: f64, Le: f64, C: f64, fi: f64, Vx: f64, N: f64) -> f64 {
    if fi == 0.0 {
        if C == 0.0 {
            0.0
        } else {
            0.5 - 0.5 * (1.0 - Vx / (Be * Le * C)).sqrt()
        }
    } else {
        let iql = IqL(Be, Le, C, fi, Vx, N);
        iql - (1.0 - iql) / (Nq(fi, BRINCH70) - 1.0)
    }
}

pub fn IqL(Be: f64, Le: f64, C: f64, fi: f64, Vx: f64, N: f64) -> f64 {
    if fi == 0.0 {
        1.0
    } else if N + Be * Le * C / fi.tan() != 0.0 {
        (1.0 - 0.5 * Vx / (N + Be * Le * C / fi.tan())).powi(5)
    } else {
        1.0
    }
}

pub fn IyL(Be: f64, Le: f64, C: f64, fi: f64, Vx: f64, N: f64) -> f64 {
    if fi == 0.0 {
        0.0
    } else if N + Be * Le * C / fi.tan() != 0.0 {
        (1.0 - 0.7 * Vx / (N + Be * Le * C / fi.tan())).powi(5)
    } else {
        1.0
    }
}

// ==========================================
// CALCOLO Qlim
// ==========================================


// ---- Qlim() (ramo B1/Brinch70 + assemblaggio finale, righe ~2096-2120) ----
pub fn Qlim(qinp: &QLimiteInput, ctx: &CalcContext) -> QlimOutput {
    let b1: f64;
    if qinp.teoria == BRINCH70 {
        let iy  = Iy(qinp.Bv, qinp.Lv, qinp.Be, qinp.Le, qinp.C, qinp.fi, qinp.Vx, qinp.Vy, qinp.N, qinp.eta, qinp.teoria, ctx);
        let iyl = IyL(qinp.Be, qinp.Le, qinp.C, qinp.fi, qinp.Vx, qinp.N);
        if iy * qinp.Be <= iyl * qinp.Le { 
            b1 = qinp.Be; 
        } else { 
            b1 = qinp.Le; 
            // // inserisci_magagna(16, ctx); 
        }
    } else if qinp.Be <= qinp.Le { 
        b1 = qinp.Be; 
    } else { 
        b1 = qinp.Le; 
        // // inserisci_magagna(16, ctx); 
    }
    
    // Calcoliamo i fattori di punzonamento direttamente qui per restituirli alla UI
    let pc = if qinp.punz {
        Psic(qinp.Bv, qinp.Lv, qinp.fi, qinp.C, qinp.sigma, qinp.Eed, qinp.Dr, qinp.teoria, qinp.punz, qinp.critpunz, ctx)
    } else { 1.0 };
    
    let pq = if qinp.punz {
        Psiq(qinp.Bv, qinp.Lv, qinp.fi, qinp.C, qinp.sigma, qinp.Eed, qinp.Dr, qinp.teoria, qinp.punz, qinp.critpunz, ctx)
    } else { 1.0 };
    
    let py = if qinp.punz {
        Psiy(qinp.Bv, qinp.Lv, qinp.fi, qinp.C, qinp.sigma, qinp.Eed, qinp.Dr, qinp.teoria, qinp.ennegamma, qinp.punz, qinp.critpunz, ctx)
    } else { 1.0 };

    // Calcoliamo i fattori sismici direttamente qui per restituirli alla UI
    let ec = if qinp.sisma > 0 {
        Ec(qinp.Bv, qinp.Be, qinp.D, qinp.gamma2, qinp.fi, qinp.C, qinp.khk, qinp.kv, qinp.khi, qinp.N, qinp.Mx, qinp.teoria, qinp.sisma, qinp.trsisma)
    } else { 1.0 };

    let eq = if qinp.sisma > 0 {
        Eq(qinp.Bv, qinp.fi, qinp.khk, qinp.kv, qinp.khi, qinp.N, qinp.Mx, qinp.teoria, qinp.sisma, qinp.trsisma)
    } else { 1.0 };

    let ey = if qinp.sisma > 0 {
        Ey(qinp.Bv, qinp.fi, qinp.khk, qinp.kv, qinp.khi, qinp.N, qinp.Mx, qinp.teoria, qinp.ennegamma, qinp.sisma, qinp.trsisma, ctx)
    } else { 1.0 };

    let ac = Ac(qinp, ctx);
    let aq = Aq(qinp, ctx);
    let ay = Ay(qinp, ctx);
    
    // Nota: qinp.beta è minuscolo, e Ny restituisce CalcResult, quindi usiamo .value
    let a4 = A4(qinp.Be, qinp.Le, qinp.beta, qinp.fi, qinp.gamma2, qinp.teoria);
    
    let qult = qinp.C * Nc(qinp.fi, qinp.teoria) * ac
        + qinp.q  * Nq(qinp.fi, qinp.teoria) * aq
        + 0.5 * qinp.gamma2 * b1 * Ny(qinp.fi, qinp.teoria, qinp.ennegamma, ctx).value * ay
        + a4;
        
    QlimOutput { qult, pc, pq, py, ec, eq, ey }
}

// ==========================================
// FUNZIONI DI CEDIMENTO
// ==========================================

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

    let F1 = ((A0 + A1) / PI) as i32 as f64;
    let F2 = n / (2.0 * PI) * A2.atan();

    F1 + (1.0 - 2.0 * v) / (1.0 - v) * F2
}

pub fn CedimentoBowles(B: f64, L: f64, H: f64, qpress: f64, Es: f64, v: f64, Hfond: f64) -> f64 {
    let cedim_fox_piano_posa = Fox(B, L, Hfond, qpress, Es, v);
    let cedim_fox_piano_campagna = Fox(B, L, 0.0, qpress, Es, v);
    let cedim_fox_piano_campagna = if cedim_fox_piano_campagna == 0.0 {
        1.0
    } else {
        cedim_fox_piano_campagna
    };

    let ifox = cedim_fox_piano_posa / cedim_fox_piano_campagna;
    let isteinbrenner = Steinbrenner(B, L, H, v);

    qpress * B * (1.0 - v * v) / Es * isteinbrenner * ifox
}

// ==========================================
// RESISTENZA A SCORRIMENTO
// ==========================================


// ---- Calcola_Rscorrimento() (righe ~2200-2208) ----
pub fn Calcola_Rscorrimento(inp: &QLimiteInput, sisma: i32, fattF: f64, fattGst: f64,
                            fattGss: f64, fattCst: f64, fattCss: f64, scorrBL: bool) -> f64 {
    let (b, l) = if !scorrBL { (inp.Be, inp.Le) } else { (inp.Bv, inp.Lv) };
    if sisma == 0 {
        inp.N * (inp.fi * fattF).tan() / fattGst + fattCst * inp.Cscorr * b * l
    } else {
        inp.N * (inp.fi * fattF).tan() / fattGss + fattCss * inp.Cscorr * b * l
    }
}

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
        25 => "Lettura input: La profondità D della fondazione risulta non inserita → D=0",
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
        EC7 => {
            inp.eta = gf.alfab as f64 * std::f64::consts::PI / 180.0;
            inp.beta = 0.0;
            if gf.alfab != 0.0 {
                inserisci_magagna(23, warnings);
            }
        }
        _ => {}
    }
    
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
    pd.asc[41] = 41.0; pd.ord[41] = 103.6970;
    pd.asc[42] = 42.0; pd.ord[42] = 126.2030;
    pd.asc[43] = 43.0; pd.ord[43] = 154.3000;
    pd.asc[44] = 44.0; pd.ord[44] = 189.5920;
    pd.asc[45] = 45.0; pd.ord[45] = 234.2130;
    pd.asc[46] = 46.0; pd.ord[46] = 291.0260;
    pd.asc[47] = 47.0; pd.ord[47] = 363.9070;
    pd.asc[48] = 48.0; pd.ord[48] = 458.1500;
    pd.asc[49] = 49.0; pd.ord[49] = 581.0670;
    pd.asc[50] = 50.0; pd.ord[50] = 742.8630;
    pd.asc[51] = 51.0; pd.ord[51] = 957.9470;
    pd.asc[52] = 52.0; pd.ord[52] = 1246.9200;
    pd.asc[53] = 53.0; pd.ord[53] = 1639.6300;
    pd.asc[54] = 54.0; pd.ord[54] = 2179.9300;
    pd.asc[55] = 55.0; pd.ord[55] = 2933.2500;
    pd.asc[56] = 56.0; pd.ord[56] = 3998.8500;
    pd.asc[57] = 57.0; pd.ord[57] = 5529.9300;
    pd.asc[58] = 58.0; pd.ord[58] = 7767.5800;
    pd.asc[59] = 59.0; pd.ord[59] = 11099.1000;
    pd.asc[60] = 60.0; pd.ord[60] = 16161.0000;
    pd
}

pub fn nykbj_default() -> PuntiDiagramma {
    let mut pd = PuntiDiagramma::default();
    pd.numpunti = 51;
    pd.asc[0] = 0.0; pd.ord[0] = 0.0000;
    pd.asc[1] = 1.0; pd.ord[1] = 0.0100;
    pd.asc[2] = 2.0; pd.ord[2] = 0.0400;
    pd.asc[3] = 3.0; pd.ord[3] = 0.0600;
    pd.asc[4] = 4.0; pd.ord[4] = 0.1000;
    pd.asc[5] = 5.0; pd.ord[5] = 0.1400;
    pd.asc[6] = 6.0; pd.ord[6] = 0.2000;
    pd.asc[7] = 7.0; pd.ord[7] = 0.2700;
    pd.asc[8] = 8.0; pd.ord[8] = 0.3500;
    pd.asc[9] = 9.0; pd.ord[9] = 0.4400;
    pd.asc[10] = 10.0; pd.ord[10] = 0.5600;
    pd.asc[11] = 11.0; pd.ord[11] = 0.6900;
    pd.asc[12] = 12.0; pd.ord[12] = 0.8500;
    pd.asc[13] = 13.0; pd.ord[13] = 1.0400;
    pd.asc[14] = 14.0; pd.ord[14] = 1.2600;
    pd.asc[15] = 15.0; pd.ord[15] = 1.5200;
    pd.asc[16] = 16.0; pd.ord[16] = 1.8200;
    pd.asc[17] = 17.0; pd.ord[17] = 2.1800;
    pd.asc[18] = 18.0; pd.ord[18] = 2.5900;
    pd.asc[19] = 19.0; pd.ord[19] = 3.0700;
    pd.asc[20] = 20.0; pd.ord[20] = 3.6400;
    pd.asc[21] = 21.0; pd.ord[21] = 4.3100;
    pd.asc[22] = 22.0; pd.ord[22] = 5.0900;
    pd.asc[23] = 23.0; pd.ord[23] = 6.0000;
    pd.asc[24] = 24.0; pd.ord[24] = 7.0800;
    pd.asc[25] = 25.0; pd.ord[25] = 8.3400;
    pd.asc[26] = 26.0; pd.ord[26] = 9.8400;
    pd.asc[27] = 27.0; pd.ord[27] = 11.6000;
    pd.asc[28] = 28.0; pd.ord[28] = 13.7000;
    pd.asc[29] = 29.0; pd.ord[29] = 16.1800;
    pd.asc[30] = 30.0; pd.ord[30] = 19.1300;
    pd.asc[31] = 31.0; pd.ord[31] = 22.6500;
    pd.asc[32] = 32.0; pd.ord[32] = 26.8700;
    pd.asc[33] = 33.0; pd.ord[33] = 31.9400;
    pd.asc[34] = 34.0; pd.ord[34] = 38.0400;
    pd.asc[35] = 35.0; pd.ord[35] = 45.4100;
    pd.asc[36] = 36.0; pd.ord[36] = 54.3600;
    pd.asc[37] = 37.0; pd.ord[37] = 65.2700;
    pd.asc[38] = 38.0; pd.ord[38] = 78.6100;
    pd.asc[39] = 39.0; pd.ord[39] = 95.0300;
    pd.asc[40] = 40.0; pd.ord[40] = 115.3100;
    pd.asc[41] = 41.0; pd.ord[41] = 140.5100;
    pd.asc[42] = 42.0; pd.ord[42] = 171.9900;
    pd.asc[43] = 43.0; pd.ord[43] = 211.5600;
    pd.asc[44] = 44.0; pd.ord[44] = 216.6000;
    pd.asc[45] = 45.0; pd.ord[45] = 325.3400;
    pd.asc[46] = 46.0; pd.ord[46] = 407.1100;
    pd.asc[47] = 47.0; pd.ord[47] = 512.8400;
    pd.asc[48] = 48.0; pd.ord[48] = 650.6700;
    pd.asc[49] = 49.0; pd.ord[49] = 831.9900;
    pd.asc[50] = 50.0; pd.ord[50] = 1072.8000;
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