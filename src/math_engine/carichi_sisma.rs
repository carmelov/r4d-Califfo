use super::*;
use crate::constants::*;
use crate::models::*;
use std::f64::consts::PI;

// ==========================================
// FATTORI DI INCLINAZIONE CARICHI: Ic, Iq, Iy
// ==========================================

// Fattore correttivo di inclinazione dei carichi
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
        EC7 | EC7_2024 => {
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

// Fattore correttivo di inclinazione dei carichi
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
        EC7 | EC7_2024 => {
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

// Fattore correttivo di inclinazione dei carichi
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
        EC7 | EC7_2024 => {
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
// FATTORI SISMICI: Ec, Eq, Ey
// ==========================================

// Fattore correttivo per sisma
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

// Fattore correttivo per sisma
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

// Fattore correttivo per sisma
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
                    // Determina 40 punti superiori lungo il cerchio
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
        EC7 | EC7_2024 => {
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
        EC7 | EC7_2024 => {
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
        EC7 | EC7_2024 => {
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
        TERZAGHI | MEYERHOF | BRINCH70 | EC7 | EC7_2024 | RICHARDS | ROCCIA | CUSTOM | GREEK => 0.0,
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


//---------------------------------------------------------------------------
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



