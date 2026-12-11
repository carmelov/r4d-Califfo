use super::*;

// ==========================================
//fattori_base.rs - Fattori base estratti da src/math_engine.rs
// (Kp, K, Nc, Nq, Ny, ny_interpola, Sc, Sq, Sy, Dc, Dq, Dy,
//  Bc, Bq, By, Gc, Gq, Gy, Ir, Ir_crit, RoA, RoP, KA, KP)
// ==========================================

use crate::constants::*;
use crate::models::*;
use std::f64::consts::PI;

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
            TERZAGHI | MEYERHOF | BRINCH70 | VESIC | BRINCH61 | EC7 | EC7_2024 | RICHARDS | CUSTOM | GREEK => {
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
            MEYERHOF | BRINCH70 | VESIC | BRINCH61 | EC7 | EC7_2024 | CUSTOM | GREEK => {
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
            MEYERHOF | BRINCH70 | VESIC | BRINCH61 | EC7 | EC7_2024 | CUSTOM | GREEK => {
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
                VESIC | EC7_2024 => {
                    result.value = 2.0 * (Nq(fi, teoria) + 1.0) * fi.tan();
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
                SUBEC7_2024 => {
                    result.value = 2.0 * (Nq(fi, EC7_2024) + 1.0) * fi.tan();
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

// Fattore correttivo di forma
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
        EC7 | EC7_2024 => {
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

// Fattore correttivo di forma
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

    // Nota: approfondire la questione delle dimensioni ridotte e nel caso necessarie
    // per la determinazione dei coefficienti correttivi, aggiungere i dati come nuovi parametri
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
        EC7 | EC7_2024 => {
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

// Fattore correttivo di forma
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

    // Nota: approfondire la questione delle dimensioni ridotte e nel caso necessarie
    // per la determinazione dei coefficienti correttivi, aggiungere i dati come nuovi parametri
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
        EC7 | EC7_2024 => {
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

// Fattore correttivo di profondità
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

// Fattore correttivo di profondità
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

// Fattore correttivo di profondità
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
// FATTORI DI INCLINAZIONE BASE: Bc, Bq, By
// ==========================================

// Fattore correttivo di inclinazione base di posa fondazione
pub fn Bc(eta: f64, fi: f64, teoria: i32) -> f64 {
    // NB: eta= inclinazione del piano di posa fondazione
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

// Fattore correttivo di inclinazione base di posa fondazione
pub fn Bq(eta: f64, fi: f64, teoria: i32) -> f64 {
    // NB: eta= inclinazione del piano di posa fondazione
    match teoria {
        TERZAGHI | MEYERHOF | RICHARDS | GREEK => 1.0,
        BRINCH70 | VESIC | BRINCH61 | EC7 | EC7_2024 | ROCCIA | CUSTOM => {
            if fi == 0.0 {
                1.0
            } else {
                (1.0 - eta * fi.tan()).powi(2)
            }
        }
        _ => 0.0,
    }
}

// Fattore correttivo di inclinazione base di posa fondazione
pub fn By(eta: f64, fi: f64, teoria: i32) -> f64 {
    // NB: eta= inclinazione del piano di posa fondazione
    match teoria {
        TERZAGHI | MEYERHOF | RICHARDS | GREEK => 1.0,
        BRINCH70 => {
            if fi == 0.0 {
                0.0
            } else {
                (-2.7 * eta * fi.tan()).exp()
            }
        }
        VESIC | EC7 | EC7_2024 | ROCCIA | CUSTOM => {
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

// Fattore correttivo di inclinazione estradosso terreno
pub fn Gc(beta: f64, fi: f64, teoria: i32) -> f64 {
    match teoria {
        TERZAGHI | MEYERHOF | EC7 | EC7_2024 | RICHARDS | GREEK => 1.0,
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

// Fattore correttivo di inclinazione estradosso terreno
pub fn Gq(beta: f64, fi: f64, teoria: i32) -> f64 {
    // NB: beta= inclinazione dell'estradosso terreno
    match teoria {
        TERZAGHI | MEYERHOF | EC7 | EC7_2024 | RICHARDS | GREEK => 1.0,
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

// Fattore correttivo di inclinazione estradosso terreno
pub fn Gy(beta: f64, fi: f64, teoria: i32) -> f64 {
    // NB: beta= inclinazione dell'estradosso terreno
    match teoria {
        TERZAGHI | MEYERHOF | EC7 | EC7_2024 | RICHARDS | GREEK => 1.0,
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
// FUNZIONI HELPER
// ==========================================

pub fn Ir(fi: f64, C: f64, sigma: f64, Eed: f64, _ctx: &CalcContext) -> f64 {
    // Questo per inizializzare al valore corretto la variabile globale
    // che altrimenti non viene mai modificata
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
    // Rivedere: B/L sempre inferiore ad 1?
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
