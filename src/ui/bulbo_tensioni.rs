// src/ui/bulbo_tensioni.rs
// Calcolo e rappresentazione grafica 2D delle isobare di sovratensione verticale (bulbo delle tensioni)
// Modello 3D rettangolare (Boussinesq / Steinbrenner) + Modello piano trapezoidale (Afazio)
// Include zoom/pan interattivo, carichi 3D adiacenti e profilo verticale con calcolo cedimento edometrico

use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, Sense, Stroke, Vec2};
use std::f64::consts::PI;
use crate::constants::NMAXCOMB;
use crate::math_engine::pressione_z;
use crate::models::{CaliffoProject, UnitaMisura};
use crate::ui::cedimenti_fox::determina_sezione_reagente;

#[derive(Debug, Clone, Copy, Default)]
pub struct CaricoTrapezoidale {
    pub attivo: bool,
    pub xi: f64, // cm lungo B (rispetto all'asse fondazione)
    pub xf: f64, // cm lungo B
    pub yi: f64, // cm lungo L (rispetto all'asse fondazione)
    pub yf: f64, // cm lungo L
    pub qi: f64, // daN/cm^2
    pub qf: f64, // daN/cm^2
    pub zo: f64, // cm (profondita' piano di applicazione dal p.c.)
}

#[derive(Debug, Clone)]
pub struct PuntoMisuraBulbo {
    pub attivo: bool,
    pub nome: String,
    pub x_cm: f64,
    pub z_cm: f64,
}

#[derive(Debug, Clone)]
pub struct VerticaleIndagine {
    pub attivo: bool,
    pub nome: String,
    pub x_cm: f64,
    pub y_cm: f64,
}

fn verticale_color(idx: usize) -> Color32 {
    const PAL: [Color32; 6] = [
        Color32::from_rgb(210, 25, 25), Color32::from_rgb(20, 95, 210),
        Color32::from_rgb(15, 145, 65), Color32::from_rgb(160, 35, 175),
        Color32::from_rgb(215, 115, 10), Color32::from_rgb(20, 140, 155),
    ];
    PAL[idx % PAL.len()]
}

/// Cache della griglia di sovratensioni verticali (Boussinesq / trapezoidale).
/// Ricomputa solo quando i parametri di input cambiano (pan, zoom, geometria, carichi).
#[derive(Debug, Clone, Default)]
pub struct BulboGridCache {
    pub grid: Vec<Vec<f64>>,
    pub xs: Vec<f64>,
    pub zs: Vec<f64>,
    pub nx: usize,
    pub nz: usize,
    pub x_min: f64,
    pub x_max: f64,
    pub z_min: f64,
    pub z_max: f64,
    pub q_fond: f64,
    pub d_fond: f64,
    pub q_ref: f64,
    // Fingerprint dei parametri di input per validare la cache
    fingerprint: u64,
    pub valid: bool,
}

/// Calcola un fingerprint univoco dei parametri che influenzano la griglia.
/// Se il fingerprint non cambia, la griglia non viene ricalcolata.
fn compute_grid_fingerprint(
    x_min: f64, x_max: f64, z_min: f64, z_max: f64,
    nx: usize, nz: usize, q_fond: f64, d_fond: f64, q_ref: f64,
    modello_piano_trap: bool, sezione_lungo_l: bool,
    b1: f64, l1: f64, carichi_extra: &[CaricoTrapezoidale; 4],
) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    x_min.to_bits().hash(&mut hasher);
    x_max.to_bits().hash(&mut hasher);
    z_min.to_bits().hash(&mut hasher);
    z_max.to_bits().hash(&mut hasher);
    nx.hash(&mut hasher);
    nz.hash(&mut hasher);
    q_fond.to_bits().hash(&mut hasher);
    d_fond.to_bits().hash(&mut hasher);
    q_ref.to_bits().hash(&mut hasher);
    modello_piano_trap.hash(&mut hasher);
    sezione_lungo_l.hash(&mut hasher);
    b1.to_bits().hash(&mut hasher);
    l1.to_bits().hash(&mut hasher);
    for c in carichi_extra {
        c.attivo.hash(&mut hasher);
        c.xi.to_bits().hash(&mut hasher);
        c.xf.to_bits().hash(&mut hasher);
        c.yi.to_bits().hash(&mut hasher);
        c.yf.to_bits().hash(&mut hasher);
        c.qi.to_bits().hash(&mut hasher);
        c.qf.to_bits().hash(&mut hasher);
        c.zo.to_bits().hash(&mut hasher);
    }
    hasher.finish()
}

/// Restituisce la griglia calcolata, ricalcolandola solo se i parametri sono cambiati.
/// Prende in input i parametri di stato già estratti per evitare conflitti di borrow checker.
pub fn get_or_compute_grid(
    cache: &mut BulboGridCache,
    modello_piano_trap: bool,
    sezione_lungo_l: bool,
    b1: f64,
    l1: f64,
    carichi_extra: &[CaricoTrapezoidale; 4],
    x_min: f64, x_max: f64, z_min: f64, z_max: f64,
    nx: usize, nz: usize, q_fond: f64, d_fond: f64, q_ref: f64,
) {
    let fp = compute_grid_fingerprint(
        x_min, x_max, z_min, z_max, nx, nz, q_fond, d_fond, q_ref,
        modello_piano_trap, sezione_lungo_l,
        b1, l1, carichi_extra,
    );
    if cache.valid && cache.fingerprint == fp {
        return;
    }
    // Ricalcola la griglia
    cache.nx = nx;
    cache.nz = nz;
    cache.x_min = x_min;
    cache.x_max = x_max;
    cache.z_min = z_min;
    cache.z_max = z_max;
    cache.q_fond = q_fond;
    cache.d_fond = d_fond;
    cache.q_ref = q_ref;
    cache.xs = (0..nx).map(|i| x_min + (x_max - x_min) * (i as f64) / ((nx - 1) as f64)).collect();
    cache.zs = (0..nz).map(|j| z_min + (z_max - z_min) * (j as f64) / ((nz - 1) as f64)).collect();
    cache.grid = vec![vec![0.0_f64; nx]; nz];
    for j in 0..nz {
        for i in 0..nx {
            // Calcola la sovratensione verticale in (x, y, z) usando il modello scelto
            let x_cm = cache.xs[i];
            let z_from_pc = cache.zs[j];
            let z_base = z_from_pc - d_fond;
            let mut sig = if z_base >= 0.0 {
                if modello_piano_trap {
                    let s_c = if sezione_lungo_l { 0.0 } else { x_cm };
                    let w_s = if sezione_lungo_l { l1 } else { b1 };
                    sigmaz_q_trap(s_c, z_from_pc, -0.5 * w_s, 0.5 * w_s, q_fond, q_fond, d_fond)
                } else {
                    boussinesq_rect_stress(x_cm, 0.0, z_base, -0.5 * b1, 0.5 * b1, -0.5 * l1, 0.5 * l1, q_fond)
                }
            } else {
                0.0
            };

            for c in carichi_extra {
                if !c.attivo || z_from_pc < c.zo { continue; }
                if modello_piano_trap {
                    let (s_c, c1, c2) = if sezione_lungo_l { (0.0, c.yi, c.yf) } else { (x_cm, c.xi, c.xf) };
                    sig += sigmaz_q_trap(s_c, z_from_pc, c1, c2, c.qi, c.qf, c.zo);
                } else {
                    // Modello 3D rettangolare con dimensioni indipendenti [xi, xf] x [yi, yf]
                    sig += boussinesq_rect_stress(x_cm, 0.0, z_from_pc - c.zo, c.xi, c.xf, c.yi, c.yf, 0.5 * (c.qi + c.qf));
                }
            }
            cache.grid[j][i] = sig;
        }
    }
    cache.fingerprint = fp;
    cache.valid = true;
}

/// Invalida la cache (da chiamare quando cambiano i parametri di input).
pub fn invalidate_grid_cache(cache: &mut BulboGridCache) {
    cache.valid = false;
}



#[derive(Debug, Clone)]
pub struct BulboTensioniDialog {
    pub numcomb: usize,
    pub modello_piano_trap: bool, // false = 3D rettangolare B x L, true = piano nastriforme/trapezoidale
    pub vista_pianta: bool,       // false = sezione (x/y, z), true = pianta (x, y) impronte di carico
    pub sezione_lungo_l: bool,    // false = piano (B, z), true = piano (L, z)
    pub reag: usize,              // 0 = Totale, 1 = Centrata, 2 = Reagente
    pub qpress_meno_lito: bool,
    pub mostra_isobare: bool,
    pub mostra_mappa_colori: bool,
    pub mostra_strati: bool,
    pub n_livelli: usize,
    pub zoom_x: f64,
    pub zoom_z: f64,
    pub pan_x_cm: f64,
    pub pan_z_cm: f64,
    pub x_sonda: f64,             // cm: verticale di indagine x = xx
    pub perc_limite_lito: f64,    // % di sigma'_v0 oltre la quale si arresta l'integrazione (default 20%, 0 = nessun taglio)
    pub usa_elastico: bool,
    pub riduzione_3d: bool,
    pub b1: f64,
    pub l1: f64,
    pub carichi_extra: [CaricoTrapezoidale; 4],
    pub punti_misura: Vec<PuntoMisuraBulbo>,
    pub nuovo_pt_x_cm: f64,
    pub nuovo_pt_z_cm: f64,
    pub click_aggiunge_punto: bool,
    pub verticali_extra: Vec<VerticaleIndagine>,
    pub nuova_vert_x_cm: f64,
    pub nuova_vert_y_cm: f64,
    /// Cache della griglia di sovratensioni (ricalcola solo quando i parametri cambiano)
    pub grid_cache: BulboGridCache,
}

impl Default for BulboTensioniDialog {
    fn default() -> Self {
        Self {
            numcomb: 0,
            modello_piano_trap: false,
            vista_pianta: false,
            sezione_lungo_l: false,
            reag: 0,
            qpress_meno_lito: false,
            mostra_isobare: true,
            mostra_mappa_colori: true,
            mostra_strati: true,
            n_livelli: 9,
            zoom_x: 1.0,
            zoom_z: 1.0,
            pan_x_cm: 0.0,
            pan_z_cm: 0.0,
            x_sonda: 0.0,
            perc_limite_lito: 20.0,
            usa_elastico: false,
            riduzione_3d: false,
            b1: 100.0,
            l1: 200.0,
            carichi_extra: [CaricoTrapezoidale::default(); 4],
            punti_misura: Vec::new(),
            nuovo_pt_x_cm: 0.0,
            nuovo_pt_z_cm: 100.0,
            click_aggiunge_punto: false,
            verticali_extra: Vec::new(),
            nuova_vert_x_cm: 50.0,
            nuova_vert_y_cm: 0.0,
            grid_cache: BulboGridCache::default(),
        }
    }
}

fn get_unit(unita: &[UnitaMisura; 5], idx: usize) -> (f64, String, usize) {
    let u = &unita[idx];
    let def = match idx {
        1 => (0.01, "kN", 2),
        2 => (0.0001, "kN·m", 2),
        3 => (100.0, "kPa", 2),
        _ => (0.01, "m", 2),
    };
    if u.descr.is_empty() || u.fattU <= 0.0 {
        (def.0, def.1.to_string(), def.2)
    } else {
        (u.fattU as f64, u.descr.clone(), u.digit.max(0) as usize)
    }
}

/// Fattore di influenza I5 di Boussinesq sotto lo spigolo di un rettangolo carico b x l a profondita' z
pub fn boussinesq_corner_i5(b: f64, l: f64, z: f64) -> f64 {
    if b <= 1e-9 || l <= 1e-9 { return 0.0; }
    if z <= 1e-6 { return 0.25; }
    let (m, n) = (b / z, l / z);
    let (m2, n2) = (m * m, n * n);
    let rad = (m2 + n2 + 1.0).sqrt();
    let t1 = (2.0 * m * n * rad / (m2 + n2 + m2 * n2 + 1.0)) * ((m2 + n2 + 2.0) / (m2 + n2 + 1.0));
    let mut t2 = (2.0 * m * n * rad).atan2(m2 + n2 + 1.0 - m2 * n2);
    if t2 < 0.0 { t2 += PI; }
    (t1 + t2) / (4.0 * PI)
}

/// Sovratensione verticale d_sigma_z (daN/cm^2) in (x, y, z) per un rettangolo [x1, x2] x [y1, y2] carico con q
/// Normalizza automaticamente x1 <= x2 e y1 <= y2 (supporta coordinate negative in qualsiasi ordine)
pub fn boussinesq_rect_stress(x: f64, y: f64, z: f64, x1_raw: f64, x2_raw: f64, y1_raw: f64, y2_raw: f64, q: f64) -> f64 {
    let (x1, x2) = (x1_raw.min(x2_raw), x1_raw.max(x2_raw));
    let (y1, y2) = (y1_raw.min(y2_raw), y1_raw.max(y2_raw));
    if q.abs() <= 1e-12 || (x2 - x1) <= 1e-9 || (y2 - y1) <= 1e-9 { return 0.0; }
    if z <= 1e-4 {
        return if x >= x1 && x <= x2 && y >= y1 && y <= y2 { q } else { 0.0 };
    }
    let signed_corner = |dx: f64, dy: f64| -> f64 {
        let sx = if dx >= 0.0 { 1.0 } else { -1.0 };
        let sy = if dy >= 0.0 { 1.0 } else { -1.0 };
        sx * sy * boussinesq_corner_i5(dx.abs(), dy.abs(), z)
    };
    let i_tot = signed_corner(x2 - x, y2 - y)
        - signed_corner(x1 - x, y2 - y)
        - signed_corner(x2 - x, y1 - y)
        + signed_corner(x1 - x, y1 - y);
    q * i_tot.max(0.0)
}

/// Sovratensione verticale d_sigma_z per carico nastriforme trapezoidale [xi, xf] con pressioni qi -> qf a quota zo
/// Normalizza automaticamente xi <= xf scambiando qi e qf se xf < xi (risolve il bug sui carichi negativi a sinistra!)
pub fn sigmaz_q_trap(x: f64, z: f64, xi_raw: f64, xf_raw: f64, qi_raw: f64, qf_raw: f64, zo: f64) -> f64 {
    let (xi, xf, qi, qf) = if xf_raw >= xi_raw {
        (xi_raw, xf_raw, qi_raw, qf_raw)
    } else {
        (xf_raw, xi_raw, qf_raw, qi_raw)
    };
    let dx = xf - xi;
    if dx <= 1e-9 || (qi.abs() <= 1e-12 && qf.abs() <= 1e-12) { return 0.0; }
    let dz = z - zo;
    if dz <= 1e-4 {
        if dz.abs() <= 1e-4 && x >= xi && x <= xf {
            return qi + (qf - qi) * ((x - xi) / dx);
        }
        return 0.0;
    }
    let beta1 = ((x - xf) / dz).atan();
    let beta2 = ((x - xi) / dz).atan();
    let alfa = beta2 - beta1;
    let part_rect = qi * (alfa + alfa.sin() * (alfa + 2.0 * beta1).cos()) / PI;
    let part_tri = (qf - qi) * ((x - xi) * alfa / dx - 0.5 * (2.0 * beta1).sin()) / PI;
    (part_rect + part_tri).max(0.0)
}

fn stress_color(t_raw: f64) -> Color32 {
    let t = t_raw.clamp(0.0, 1.0);
    let stops: [(f64, (u8, u8, u8)); 6] = [
        (0.00, (130, 215, 110)),
        (0.20, (195, 235, 100)),
        (0.40, (255, 240, 85)),
        (0.60, (255, 180, 50)),
        (0.80, (235, 90, 35)),
        (1.00, (175, 20, 20)),
    ];
    for w in stops.windows(2) {
        let ((t0, c0), (t1, c1)) = (w[0], w[1]);
        if t >= t0 && t <= t1 {
            let u = ((t - t0) / (t1 - t0)).clamp(0.0, 1.0);
            return Color32::from_rgb(
                (c0.0 as f64 + u * (c1.0 as f64 - c0.0 as f64)).round() as u8,
                (c0.1 as f64 + u * (c1.1 as f64 - c0.1 as f64)).round() as u8,
                (c0.2 as f64 + u * (c1.2 as f64 - c0.2 as f64)).round() as u8,
            );
        }
    }
    Color32::from_rgb(175, 20, 20)
}

impl BulboTensioniDialog {
    pub fn aggiorna_dimensioni_reagenti(&mut self, project: &CaliffoProject) {
        let soll = &project.soll_sle;
        let idx = self.numcomb.min(NMAXCOMB - 1);
        let eta = (project.gf.alfab as f64).to_radians();
        let n_val = ((soll.N[idx] as f64) * eta.cos() + (soll.Vy[idx] as f64) * eta.sin()).abs();
        let mx_val = (soll.Mx[idx] as f64).abs();
        let my_val = (soll.My[idx] as f64).abs();
        let (bf, lf) = (project.gf.Bfond as f64, project.gf.Lfond as f64);

        match self.reag {
            1 => {
                if n_val > 1e-9 {
                    self.b1 = (bf - 2.0 * mx_val / n_val).max(1.0);
                    self.l1 = (lf - 2.0 * my_val / n_val).max(1.0);
                } else {
                    self.b1 = bf;
                    self.l1 = lf;
                }
            }
            2 => {
                let sez = if n_val > 1e-9 {
                    determina_sezione_reagente(lf, bf, my_val / n_val, mx_val / n_val)
                } else {
                    determina_sezione_reagente(lf, bf, 0.0, 0.0)
                };
                self.b1 = if lf > 0.0 { (sez.area * bf / lf).sqrt().max(1.0) } else { bf };
                self.l1 = if bf > 0.0 { (self.b1 * lf / bf).max(1.0) } else { lf };
            }
            _ => {
                self.b1 = bf;
                self.l1 = lf;
            }
        }
    }

    pub fn calcola_dsigma_xy(&self, x_cm: f64, y_cm: f64, z_from_pc: f64, d_fond: f64, q_fond: f64) -> f64 {
        let z_base = z_from_pc - d_fond;
        let mut sig = if z_base >= 0.0 {
            if self.modello_piano_trap {
                let s_c = if self.sezione_lungo_l { y_cm } else { x_cm };
                let w_s = if self.sezione_lungo_l { self.l1 } else { self.b1 };
                sigmaz_q_trap(s_c, z_from_pc, -0.5 * w_s, 0.5 * w_s, q_fond, q_fond, d_fond)
            } else {
                boussinesq_rect_stress(x_cm, y_cm, z_base, -0.5 * self.b1, 0.5 * self.b1, -0.5 * self.l1, 0.5 * self.l1, q_fond)
            }
        } else { 0.0 };
        for c in &self.carichi_extra {
            if !c.attivo || z_from_pc < c.zo { continue; }
            if self.modello_piano_trap {
                let (s_c, c1, c2) = if self.sezione_lungo_l { (y_cm, c.yi, c.yf) } else { (x_cm, c.xi, c.xf) };
                sig += sigmaz_q_trap(s_c, z_from_pc, c1, c2, c.qi, c.qf, c.zo);
            } else {
                sig += boussinesq_rect_stress(x_cm, y_cm, z_from_pc - c.zo, c.xi, c.xf, c.yi, c.yf, 0.5 * (c.qi + c.qf));
            }
        }
        sig
    }

    pub fn calcola_cedimento_verticale_xy(&self, project: &CaliffoProject, x_cm: f64, y_cm: f64, d_fond: f64, q_fond: f64, z_max_prof: f64) -> (f64, f64) {
        let nstr = (project.gf.str.nstrati.max(0) as usize).min(5);
        if nstr == 0 { return (0.0, d_fond); }
        let (mut z_top, mut z_bot, mut z_cur) = ([0.0; 5], [0.0; 5], 0.0);
        for i in 0..nstr {
            z_top[i] = z_cur;
            let h = (project.gf.str.h[i] as f64).max(0.0);
            z_cur += if i == nstr - 1 && z_cur + h < d_fond + z_max_prof { (d_fond + z_max_prof - z_cur).max(h) } else { h };
            z_bot[i] = z_cur;
        }
        let z_end = (d_fond + z_max_prof).min(z_bot[nstr - 1]);
        if z_end <= d_fond + 1e-6 { return (0.0, d_fond); }
        let dz = (z_end - d_fond) / 120.0;
        let (mut w_tot, mut z_lim, mut warn) = (0.0, d_fond, Vec::new());
        let soglia = self.perc_limite_lito.max(0.0) / 100.0;
        for s in 0..120usize {
            let z_mid = d_fond + (s as f64 + 0.5) * dz;
            let ds = self.calcola_dsigma_xy(x_cm, y_cm, z_mid, d_fond, q_fond);
            if soglia > 0.0 && z_mid > d_fond + 10.0 {
                let sv0 = pressione_z(z_mid, project.gf.q0 as f64, false, project.soll_sle.approccio, &project.gf.str, project.gf.pfalda as f64, &project.m, &mut warn).max(1e-6);
                if ds < soglia * sv0 { break; }
            }
            z_lim = d_fond + ((s + 1) as f64) * dz;
            for i in 0..nstr {
                if z_mid >= z_top[i] && z_mid <= z_bot[i] {
                    let nu = (project.gf.str.ni[i] as f64).clamp(0.0, 0.49);
                    let e_mod = if self.usa_elastico {
                        let es_v = project.gf.str.Es[i] as f64;
                        if es_v > 1e-6 { es_v } else { (project.gf.str.Eed[i] as f64) * (1.0 + nu) * (1.0 - 2.0 * nu) / (1.0 - nu) }
                    } else {
                        project.gf.str.Eed[i] as f64
                    };
                    if e_mod > 1e-6 {
                        let f3d = if self.usa_elastico && self.riduzione_3d && q_fond > 1e-9 {
                            let i_sig = (ds / q_fond).clamp(0.0, 1.0);
                            (1.0 - (2.0 * nu * nu / (1.0 - nu)) * (1.0 - i_sig)).clamp(0.35, 1.0)
                        } else { 1.0 };
                        w_tot += f3d * (ds / e_mod) * dz;
                    }
                    break;
                }
            }
        }
        (w_tot, z_lim)
    }

    /// Calcola d_sigma_z (daN/cm^2) lungo il piano scelto (sezione_lungo_l = false -> piano B,z; true -> piano L,z)
    pub fn calcola_dsigma(&self, s_coord: f64, z_from_pc: f64, d_fond: f64, q_fond: f64) -> f64 {
        let (w_sez, w_out) = if self.sezione_lungo_l { (self.l1, self.b1) } else { (self.b1, self.l1) };
        let z_base = z_from_pc - d_fond;
        let mut sig = if z_base >= 0.0 {
            if self.modello_piano_trap {
                sigmaz_q_trap(s_coord, z_from_pc, -0.5 * w_sez, 0.5 * w_sez, q_fond, q_fond, d_fond)
            } else {
                boussinesq_rect_stress(s_coord, 0.0, z_base, -0.5 * w_sez, 0.5 * w_sez, -0.5 * w_out, 0.5 * w_out, q_fond)
            }
        } else {
            0.0
        };

        for c in &self.carichi_extra {
            if !c.attivo { continue; }
            let q_avg = 0.5 * (c.qi + c.qf);
            let dz_c = z_from_pc - c.zo;
            if dz_c < 0.0 { continue; }

            if self.modello_piano_trap {
                let (c1, c2) = if self.sezione_lungo_l { (c.yi, c.yf) } else { (c.xi, c.xf) };
                sig += sigmaz_q_trap(s_coord, z_from_pc, c1, c2, c.qi, c.qf, c.zo);
            } else {
                // Modello 3D rettangolare con dimensioni indipendenti [xi, xf] x [yi, yf]
                let (x_pt, y_pt) = if self.sezione_lungo_l { (0.0, s_coord) } else { (s_coord, 0.0) };
                sig += boussinesq_rect_stress(x_pt, y_pt, dz_c, c.xi, c.xf, c.yi, c.yf, q_avg);
            }
        }
        sig
    }

    /// Calcola (w_ed_cm, z_lim_from_pc_cm) lungo la verticale x = x_sonda arrestandosi dove d_sigma_z < perc_limite_lito% * sigma'_v0
    pub fn calcola_cedimento_verticale_edometrico(
        &self,
        project: &CaliffoProject,
        d_fond: f64,
        q_fond: f64,
        z_max_prof: f64,
    ) -> (f64, f64) {
        let nstr = (project.gf.str.nstrati.max(0) as usize).min(5);
        if nstr == 0 { return (0.0, d_fond); }

        let mut z_top = [0.0_f64; 5];
        let mut z_bot = [0.0_f64; 5];
        let mut z_cur = 0.0_f64;
        for i in 0..nstr {
            z_top[i] = z_cur;
            let h = (project.gf.str.h[i] as f64).max(0.0);
            z_cur += if i == nstr - 1 && z_cur + h < d_fond + z_max_prof {
                (d_fond + z_max_prof - z_cur).max(h)
            } else {
                h
            };
            z_bot[i] = z_cur;
        }

        let z_end = (d_fond + z_max_prof).min(z_bot[nstr - 1]);
        if z_end <= d_fond + 1e-6 { return (0.0, d_fond); }

        let n_sub = 120usize;
        let dz = (z_end - d_fond) / (n_sub as f64);
        let mut w_tot = 0.0_f64;
        let mut z_lim = d_fond;
        let mut warn = Vec::new();
        let soglia = (self.perc_limite_lito.max(0.0)) / 100.0;

        for s in 0..n_sub {
            let z_mid = d_fond + (s as f64 + 0.5) * dz;
            let ds = self.calcola_dsigma(self.x_sonda, z_mid, d_fond, q_fond);
            if soglia > 0.0 {
                let sv0 = pressione_z(z_mid, project.gf.q0 as f64, false, project.soll_sle.approccio, &project.gf.str, project.gf.pfalda as f64, &project.m, &mut warn).max(1e-6);
                if ds < soglia * sv0 && z_mid > d_fond + 10.0 {
                    break;
                }
            }
            z_lim = d_fond + ((s + 1) as f64) * dz;
            let mut eed = 0.0_f64;
            for i in 0..nstr {
                if z_mid >= z_top[i] && z_mid <= z_bot[i] {
                    eed = project.gf.str.Eed[i] as f64;
                    break;
                }
            }
            if eed > 1e-6 {
                w_tot += (ds / eed) * dz;
            }
        }
        (w_tot, z_lim)
    }
}

fn marching_squares_segments(grid: &[Vec<f64>], xs: &[f64], zs: &[f64], level: f64) -> Vec<((f64, f64), (f64, f64))> {
    let (nz, nx) = (zs.len(), xs.len());
    let mut segs = Vec::new();
    if nz < 2 || nx < 2 { return segs; }
    let interp = |p1: (f64, f64), v1: f64, p2: (f64, f64), v2: f64| -> (f64, f64) {
        let dv = v2 - v1;
        let t = if dv.abs() < 1e-12 { 0.5 } else { ((level - v1) / dv).clamp(0.0, 1.0) };
        (p1.0 + t * (p2.0 - p1.0), p1.1 + t * (p2.1 - p1.1))
    };
    for j in 0..(nz - 1) {
        for i in 0..(nx - 1) {
            let (v00, v10, v11, v01) = (grid[j][i], grid[j][i + 1], grid[j + 1][i + 1], grid[j + 1][i]);
            let mut idx = 0u8;
            if v00 >= level { idx |= 1; }
            if v10 >= level { idx |= 2; }
            if v11 >= level { idx |= 4; }
            if v01 >= level { idx |= 8; }
            if idx == 0 || idx == 15 { continue; }
            let (p00, p10, p11, p01) = ((xs[i], zs[j]), (xs[i + 1], zs[j]), (xs[i + 1], zs[j + 1]), (xs[i], zs[j + 1]));
            let (top, right, bottom, left) = (interp(p00, v00, p10, v10), interp(p10, v10, p11, v11), interp(p01, v01, p11, v11), interp(p00, v00, p01, v01));
            match idx {
                1 | 14 => segs.push((left, top)),
                2 | 13 => segs.push((top, right)),
                3 | 12 => segs.push((left, right)),
                4 | 11 => segs.push((right, bottom)),
                5 => { segs.push((left, top)); segs.push((right, bottom)); }
                6 | 9 => segs.push((top, bottom)),
                7 | 8 => segs.push((left, bottom)),
                10 => { segs.push((top, right)); segs.push((left, bottom)); }
                _ => {}
            }
        }
    }
    segs
}

pub fn show_bulbo_tensioni_dialog(
    ctx: &egui::Context,
    open: &mut bool,
    state: &mut BulboTensioniDialog,
    project: &CaliffoProject,
) {
    if !*open { return; }

    let (fl, ul, digl) = get_unit(&project.unita, 0);
    let (ff, uf, digf) = get_unit(&project.unita, 1);
    let (fp, up, digp) = get_unit(&project.unita, 3);

    let soll = &project.soll_sle;
    let n_comb = (soll.numsoll.max(0) as usize).min(NMAXCOMB);
    if state.numcomb >= n_comb { state.numcomb = 0; }
    let idx = state.numcomb;

    let eta = (project.gf.alfab as f64).to_radians();
    let beta = (project.gf.alfap as f64).to_radians();
    let n_val = if n_comb > 0 { ((soll.N[idx] as f64) * eta.cos() + (soll.Vy[idx] as f64) * eta.sin()).abs() } else { 0.0 };
    let area_cm2 = (state.b1 * state.l1).max(1e-6);
    let qpress = n_val / area_cm2;
    let mut warnings = Vec::new();
    let qlito = pressione_z(
        project.gf.Hfond as f64, project.gf.q0 as f64, false, soll.approccio,
        &project.gf.str, project.gf.pfalda as f64, &project.m, &mut warnings,
    ) * beta.cos();
    let q_fond = if state.qpress_meno_lito { (qpress - qlito).max(0.0) } else { qpress };

    let (mut close_clicked, mut win_open) = (false, *open);
    let border = Stroke::new(1.0_f32, Color32::from_rgb(130, 130, 130));
    let f_lbl = FontId::proportional(11.0);

    let vp_id = egui::ViewportId::from_hash_of("bulbo_tensioni_viewport");
    let vp_builder = egui::ViewportBuilder::default()
        .with_title("CALIFFO - Bulbo delle tensioni (Isobare Δσz)")
        .with_inner_size([1040.0, 660.0])
        .with_min_inner_size([780.0, 480.0])
        .with_resizable(true);

    ctx.show_viewport_immediate(vp_id, vp_builder, |vp_ctx, _class| {
        if vp_ctx.input(|i| i.viewport().close_requested()) { win_open = false; }
        let mut shot_img: Option<std::sync::Arc<egui::ColorImage>> = None;
        vp_ctx.input(|i| {
            for ev in &i.events { if let egui::Event::Screenshot { image, .. } = ev { shot_img = Some(image.clone()); } }
        });
        if let Some(img) = shot_img {
            if let Some(path) = rfd::FileDialog::new().add_filter("PNG", &["png"]).set_file_name("bulbo_tensioni.png").save_file() {
                let (w, h) = (img.width() as u32, img.height() as u32);
                let mut raw = Vec::with_capacity((w * h * 4) as usize);
                for px in &img.pixels { raw.extend_from_slice(&[px.r(), px.g(), px.b(), px.a()]); }
                if let Some(buf) = image::RgbaImage::from_raw(w, h, raw) { let _ = buf.save(&path); }
            }
        }
        egui::CentralPanel::default()
            .frame(egui::Frame::central_panel(&vp_ctx.style()).fill(Color32::from_rgb(240, 240, 240)).inner_margin(8.0))
            .show(vp_ctx, |ui| {
            let vis = ui.visuals_mut();
            vis.widgets.inactive.weak_bg_fill = Color32::from_rgb(242, 242, 242);
            vis.widgets.inactive.bg_stroke = border;

            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("Comb. SLE:").font(f_lbl.clone()));
                let sel_lbl = if n_comb > 0 { format!("Comb. SLE {}", idx + 1) } else { "Nessuna comb. SLE".to_string() };
                egui::ComboBox::from_id_salt("Bulbo_Comb").width(145.0).selected_text(&sel_lbl).show_ui(ui, |ui| {
                    for i in 0..n_comb.max(1) {
                        let lbl = if i < n_comb { format!("Comb. SLE {}", i + 1) } else { "Nessuna comb. SLE".to_string() };
                        if ui.selectable_value(&mut state.numcomb, i, lbl).changed() { state.aggiorna_dimensioni_reagenti(project); }
                    }
                });
                ui.label(egui::RichText::new(format!("N = {:.*} {} | q = {:.*} {}", digf, n_val * ff, uf, digp, q_fond * fp, up)).small());
                ui.checkbox(&mut state.qpress_meno_lito, "qnet = q - σv0");
                ui.separator();
                ui.radio_value(&mut state.modello_piano_trap, false, "3D Rettangolare (B×L)");
                ui.radio_value(&mut state.modello_piano_trap, true, "Piano Nastriforme/Trap.");
            });

            ui.horizontal_wrapped(|ui| {
                ui.radio_value(&mut state.vista_pianta, false, "Sezione");
                ui.radio_value(&mut state.vista_pianta, true, "Pianta (x, y)");
                ui.separator();
                if !state.vista_pianta {
                    ui.radio_value(&mut state.sezione_lungo_l, false, "Trasv. (B, z)");
                    ui.radio_value(&mut state.sezione_lungo_l, true, "Longit. (L, z)");
                }
                ui.separator();
                if ui.radio_value(&mut state.reag, 0, "Totale").changed() { state.aggiorna_dimensioni_reagenti(project); }
                if ui.radio_value(&mut state.reag, 1, "Centrata").changed() { state.aggiorna_dimensioni_reagenti(project); }
                if ui.radio_value(&mut state.reag, 2, "Reagente").changed() { state.aggiorna_dimensioni_reagenti(project); }
                ui.separator();
                ui.checkbox(&mut state.mostra_mappa_colori, "Colori");
                ui.checkbox(&mut state.mostra_isobare, "Isobare");
                ui.checkbox(&mut state.mostra_strati, "Strati");
                ui.separator();
                if ui.button("Zoom +").clicked() { state.zoom_x = (state.zoom_x * 1.25).min(8.0); state.zoom_z = (state.zoom_z * 1.25).min(8.0); }
                if ui.button("Zoom -").clicked() { state.zoom_x = (state.zoom_x / 1.25).max(0.25); state.zoom_z = (state.zoom_z / 1.25).max(0.25); }
                if ui.button("Adatta").clicked() { state.zoom_x = 1.0; state.zoom_z = 1.0; state.pan_x_cm = 0.0; state.pan_z_cm = 0.0; }
                ui.separator();
                ui.label(egui::RichText::new("Isobare:").small());
                ui.add(egui::DragValue::new(&mut state.n_livelli).speed(1).range(3..=18));
                ui.label(egui::RichText::new("Verticale x =").small().color(Color32::from_rgb(190, 20, 20)));
                let mut xs_u = state.x_sonda * fl;
                if ui.add(egui::DragValue::new(&mut xs_u).speed(0.1).fixed_decimals(digl)).changed() { state.x_sonda = xs_u / fl; }
                ui.label(&ul);
                ui.separator();
                ui.label(egui::RichText::new("Δσz/σ'v0 ≥").small());
                ui.add(egui::DragValue::new(&mut state.perc_limite_lito).speed(0.5).range(0.0..=100.0).fixed_decimals(0));
                ui.label("%");
                ui.separator();
                ui.radio_value(&mut state.usa_elastico, false, "Eed");
                ui.radio_value(&mut state.usa_elastico, true, "Es");
                if state.usa_elastico {
                    ui.checkbox(&mut state.riduzione_3d, "Rid. 3D")
                        .on_hover_text("Riduzione deformazioni elastiche 3D: μ3D(z) = 1 - [2ν²/(1-ν)]·(1 - Δσz/q)");
                }
                if ui.small_button("📸 PNG").on_hover_text("Salva immagine ad alta risoluzione").clicked() {
                    vp_ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(Default::default()));
                }
            });

            ui.collapsing(format!("Verticali di indagine nello spazio x-y ({} totali)", 1 + state.verticali_extra.len()), |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.colored_label(verticale_color(0), "■ V1:");
                    ui.label(format!("x [{}]:", ul));
                    let mut v1x = state.x_sonda * fl;
                    if ui.add(egui::DragValue::new(&mut v1x).speed(0.1).fixed_decimals(digl)).changed() { state.x_sonda = v1x / fl; }
                    ui.label(format!("(y=0 {}) | Nuova — x:", ul));
                    let mut nvx = state.nuova_vert_x_cm * fl;
                    if ui.add(egui::DragValue::new(&mut nvx).speed(0.1).fixed_decimals(digl)).changed() { state.nuova_vert_x_cm = nvx / fl; }
                    ui.label("y:");
                    let mut nvy = state.nuova_vert_y_cm * fl;
                    if ui.add(egui::DragValue::new(&mut nvy).speed(0.1).fixed_decimals(digl)).changed() { state.nuova_vert_y_cm = nvy / fl; }
                    if ui.button("➕ Aggiungi verticale").clicked() {
                        let n = state.verticali_extra.len() + 2;
                        state.verticali_extra.push(VerticaleIndagine { attivo: true, nome: format!("V{}", n), x_cm: state.nuova_vert_x_cm, y_cm: state.nuova_vert_y_cm });
                    }
                    if !state.verticali_extra.is_empty() && ui.button("Svuota").clicked() { state.verticali_extra.clear(); }
                });
                let mut rm_v = None;
                for (iv, v) in state.verticali_extra.iter_mut().enumerate() {
                    ui.horizontal(|ui| {
                        ui.checkbox(&mut v.attivo, "");
                        ui.colored_label(verticale_color(iv + 1), "■");
                        ui.add(egui::TextEdit::singleline(&mut v.nome).desired_width(40.0));
                        ui.label("x:"); let mut vx = v.x_cm * fl;
                        if ui.add(egui::DragValue::new(&mut vx).speed(0.1).fixed_decimals(digl)).changed() { v.x_cm = vx / fl; }
                        ui.label("y:"); let mut vy = v.y_cm * fl;
                        if ui.add(egui::DragValue::new(&mut vy).speed(0.1).fixed_decimals(digl)).changed() { v.y_cm = vy / fl; }
                        ui.label(format!("[{}]", ul));
                        if ui.small_button("✖").clicked() { rm_v = Some(iv); }
                    });
                }
                if let Some(rm) = rm_v { state.verticali_extra.remove(rm); }
            });
            ui.collapsing(
                format!("Punti di misura / etichette fisse sul contour ({} inseriti)", state.punti_misura.len()),

                |ui| {
                    ui.horizontal_wrapped(|ui| {
                        let asse_lbl = if state.sezione_lungo_l { "y" } else { "x" };
                        ui.label(format!("Nuovo punto — {} [{}]:", asse_lbl, ul));
                        let mut nx_u = state.nuovo_pt_x_cm * fl;
                        if ui.add(egui::DragValue::new(&mut nx_u).speed(0.1).fixed_decimals(digl)).changed() {
                            state.nuovo_pt_x_cm = nx_u / fl;
                        }
                        ui.label(format!("z [{}]:", ul));
                        let mut nz_u = state.nuovo_pt_z_cm * fl;
                        if ui.add(egui::DragValue::new(&mut nz_u).speed(0.1).range(0.0..=10000.0).fixed_decimals(digl)).changed() {
                            state.nuovo_pt_z_cm = nz_u / fl;
                        }
                        if ui.button("➕ Aggiungi punto").clicked() {
                            let idx_p = state.punti_misura.len() + 1;
                            state.punti_misura.push(PuntoMisuraBulbo {
                                attivo: true,
                                nome: format!("P{}", idx_p),
                                x_cm: state.nuovo_pt_x_cm,
                                z_cm: state.nuovo_pt_z_cm.max(0.0),
                            });
                        }
                        ui.separator();
                        ui.checkbox(&mut state.click_aggiunge_punto, "Clic sul grafico aggiunge punto")
                            .on_hover_text("Se attivo, un clic sinistro sul diagramma inserisce direttamente un'etichetta nel punto cliccato");
                        if !state.punti_misura.is_empty() && ui.button("Svuota tutti").clicked() {
                            state.punti_misura.clear();
                        }
                    });

                    let mut da_rimuovere: Option<usize> = None;
                    for (idx_p, pt) in state.punti_misura.iter_mut().enumerate() {
                        ui.horizontal(|ui| {
                            ui.checkbox(&mut pt.attivo, "");
                            ui.add(egui::TextEdit::singleline(&mut pt.nome).desired_width(42.0));
                            let asse_lbl = if state.sezione_lungo_l { "y:" } else { "x:" };
                            ui.label(asse_lbl);
                            let mut px_u = pt.x_cm * fl;
                            if ui.add(egui::DragValue::new(&mut px_u).speed(0.05).fixed_decimals(digl)).changed() {
                                pt.x_cm = px_u / fl;
                            }
                            ui.label("z:");
                            let mut pz_u = pt.z_cm * fl;
                            if ui.add(egui::DragValue::new(&mut pz_u).speed(0.05).range(0.0..=10000.0).fixed_decimals(digl)).changed() {
                                pt.z_cm = pz_u / fl;
                            }
                            ui.label(format!("[{}]", ul));
                            if ui.small_button("✖").on_hover_text("Rimuovi punto").clicked() {
                                da_rimuovere = Some(idx_p);
                            }
                        });
                    }
                    if let Some(rm) = da_rimuovere {
                        state.punti_misura.remove(rm);
                    }
                },
            );

            ui.collapsing("Carichi / fondazioni adiacenti 3D (x1, x2 lungo B; y1, y2 lungo L; qi, qf, z0)", |ui| {
                ui.horizontal(|ui| {
                    if ui.button("📂 Importa aree caricate / fondazioni adiacenti da .DXF...").clicked() {
                        if let Some(path) = rfd::FileDialog::new().add_filter("DXF", &["dxf"]).pick_file() {
                            if let Ok(txt) = std::fs::read_to_string(path) {
                                let dxf = crate::dxf_io::parse_dxf_str(&txt);
                                let sc = dxf.scale_to_cm();
                                // Il poligono principale (index 0) centra l'origine; gli altri (1..=4) popolano i carichi adiacenti C1..C4
                                let (cx0, cy0) = dxf.polygons.first().map(|p| p.centroid()).unwrap_or((0.0, 0.0));
                                let sub_polys = if dxf.polygons.len() > 1 { &dxf.polygons[1..] } else { &dxf.polygons[..] };
                                for (k, poly) in sub_polys.iter().take(4).enumerate() {
                                    let (x0, x1, y0, y1) = poly.bounding_box();
                                    state.carichi_extra[k].attivo = true;
                                    state.carichi_extra[k].xi = (x0 - cx0) * sc;
                                    state.carichi_extra[k].xf = (x1 - cx0) * sc;
                                    state.carichi_extra[k].yi = (y0 - cy0) * sc;
                                    state.carichi_extra[k].yf = (y1 - cy0) * sc;
                                    if state.carichi_extra[k].qi <= 1e-6 {
                                        state.carichi_extra[k].qi = q_fond.max(0.5);
                                        state.carichi_extra[k].qf = state.carichi_extra[k].qi;
                                    }
                                    state.carichi_extra[k].zo = (project.gf.Hfond as f64).max(0.0);
                                }
                            }
                        }
                    }
                    ui.label(egui::RichText::new("(Rileva automaticamente LWPOLYLINE, POLYLINE, LINE chiuse e CIRCLE)").small());
                });
                for i in 0..4 {
                    ui.horizontal(|ui| {
                        ui.checkbox(&mut state.carichi_extra[i].attivo, format!("C{}:", i + 1));
                        for (lbl, val_ref, is_p) in [
                            ("x1:", &mut state.carichi_extra[i].xi, false), ("x2:", &mut state.carichi_extra[i].xf, false),
                            ("y1:", &mut state.carichi_extra[i].yi, false), ("y2:", &mut state.carichi_extra[i].yf, false),
                            ("qi:", &mut state.carichi_extra[i].qi, true),  ("qf:", &mut state.carichi_extra[i].qf, true),
                            ("z0:", &mut state.carichi_extra[i].zo, false),
                        ] {
                            ui.label(lbl);
                            let (f, d) = if is_p { (fp, digp) } else { (fl, digl) };
                            let mut u_val = *val_ref * f;
                            if ui.add(egui::DragValue::new(&mut u_val).speed(if is_p { 5.0 } else { 0.1 }).fixed_decimals(d)).changed() { *val_ref = u_val / f; }
                        }
                        ui.label(format!("[{}, {}]", ul, up));
                    });
                }
            });

            ui.add_space(4.0);
            let avail_w = ui.available_width().max(640.0);
            let avail_h = (ui.available_height() - 30.0).max(280.0);
            let (canvas_rect, resp) = ui.allocate_exact_size(Vec2::new(avail_w, avail_h), Sense::click_and_drag());
            let painter = ui.painter_at(canvas_rect);
            painter.rect_filled(canvas_rect, 0.0, Color32::WHITE);
            painter.rect_stroke(canvas_rect, 0.0, Stroke::new(1.0_f32, Color32::from_rgb(120, 120, 120)));

            if state.vista_pianta {
                let (avail_w, avail_h) = (ui.available_width().max(640.0), (ui.available_height() - 32.0).max(360.0));
                let (canvas_rect, resp) = ui.allocate_exact_size(Vec2::new(avail_w, avail_h), Sense::click_and_drag());
                let painter = ui.painter_at(canvas_rect);
                painter.rect_filled(canvas_rect, 0.0, Color32::WHITE);
                painter.rect_stroke(canvas_rect, 0.0, Stroke::new(1.0_f32, Color32::from_rgb(120, 120, 120)));

                let (mut xmin_p, mut xmax_p) = (-0.5 * state.b1.max(10.0), 0.5 * state.b1.max(10.0));
                let (mut ymin_p, mut ymax_p) = (-0.5 * state.l1.max(10.0), 0.5 * state.l1.max(10.0));
                for c in &state.carichi_extra {
                    if !c.attivo { continue; }
                    xmin_p = xmin_p.min(c.xi).min(c.xf); xmax_p = xmax_p.max(c.xi).max(c.xf);
                    ymin_p = ymin_p.min(c.yi).min(c.yf); ymax_p = ymax_p.max(c.yi).max(c.yf);
                }
                for v in &state.verticali_extra {
                    if v.attivo { xmin_p = xmin_p.min(v.x_cm); xmax_p = xmax_p.max(v.x_cm); ymin_p = ymin_p.min(v.y_cm); ymax_p = ymax_p.max(v.y_cm); }
                }
                xmin_p = xmin_p.min(state.x_sonda); xmax_p = xmax_p.max(state.x_sonda);
                let half_span = (xmax_p.abs().max(xmin_p.abs()).max(ymax_p.abs()).max(ymin_p.abs()) * 1.35 + 50.0) / state.zoom_x;

                if resp.dragged_by(egui::PointerButton::Middle) || resp.dragged_by(egui::PointerButton::Primary) {
                    let d = resp.drag_delta();
                    state.pan_x_cm -= (d.x as f64 / avail_w as f64) * 2.0 * half_span;
                    state.pan_z_cm += (d.y as f64 / avail_h as f64) * 2.0 * half_span;
                }
                if resp.hovered() {
                    let sy = ctx.input(|i| i.smooth_scroll_delta.y);
                    if sy.abs() > 0.5 { state.zoom_x = (state.zoom_x * if sy > 0.0 { 1.12 } else { 1.0 / 1.12 }).clamp(0.25, 8.0); }
                }

                let plot = Rect::from_min_max(Pos2::new(canvas_rect.left() + 58.0, canvas_rect.top() + 28.0), Pos2::new(canvas_rect.right() - 28.0, canvas_rect.bottom() - 34.0));
                let cx0 = state.pan_x_cm;
                let cy0 = state.pan_z_cm;
                let scale_px = (plot.width().min(plot.height()) as f64) / (2.0 * half_span).max(1e-6);
                let to_plan = |x: f64, y: f64| -> Pos2 {
                    Pos2::new(plot.center().x + ((x - cx0) * scale_px) as f32, plot.center().y - ((y - cy0) * scale_px) as f32)
                };

                let p_clip = painter.with_clip_rect(plot);
                // Assi x=0 e y=0
                let orig = to_plan(0.0, 0.0);
                p_clip.line_segment([Pos2::new(plot.left(), orig.y), Pos2::new(plot.right(), orig.y)], Stroke::new(0.8_f32, Color32::from_gray(195)));
                p_clip.line_segment([Pos2::new(orig.x, plot.top()), Pos2::new(orig.x, plot.bottom())], Stroke::new(0.8_f32, Color32::from_gray(195)));

                // Fondazione principale
                let rf = Rect::from_two_pos(to_plan(-0.5 * state.b1, -0.5 * state.l1), to_plan(0.5 * state.b1, 0.5 * state.l1));
                p_clip.rect_filled(rf, 0.0, Color32::from_rgba_unmultiplied(210, 210, 210, 200));
                p_clip.rect_stroke(rf, 0.0, Stroke::new(1.8_f32, Color32::BLACK));
                p_clip.text(rf.center(), Align2::CENTER_CENTER, format!("Fondazione
{:.*}×{:.*} {}
q = {:.*} {}", digl, state.b1 * fl, digl, state.l1 * fl, ul, digp, q_fond * fp, up), FontId::proportional(10.5), Color32::BLACK);

                // Impronte carichi adiacenti C1..C4
                for (ic, c) in state.carichi_extra.iter().enumerate() {
                    if !c.attivo { continue; }
                    let rc = Rect::from_two_pos(to_plan(c.xi, c.yi), to_plan(c.xf, c.yf));
                    p_clip.rect_filled(rc, 0.0, Color32::from_rgba_unmultiplied(180, 215, 250, 170));
                    p_clip.rect_stroke(rc, 0.0, Stroke::new(1.5_f32, Color32::from_rgb(25, 95, 200)));
                    p_clip.text(rc.center(), Align2::CENTER_CENTER, format!("C{}
q={:.*} {}", ic + 1, digp, 0.5 * (c.qi + c.qf) * fp, up), FontId::proportional(10.0), Color32::from_rgb(15, 65, 150));
                }

                // Verticali di indagine in pianta (x, y)
                let mut verts = vec![("V1".to_string(), state.x_sonda, 0.0, verticale_color(0))];
                for (iv, v) in state.verticali_extra.iter().enumerate() {
                    if v.attivo { verts.push((v.nome.clone(), v.x_cm, v.y_cm, verticale_color(iv + 1))); }
                }
                for (vn, vx, vy, vc) in &verts {
                    let pv = to_plan(*vx, *vy);
                    p_clip.circle_filled(pv, 4.5, *vc);
                    p_clip.circle_stroke(pv, 5.5, Stroke::new(1.2_f32, Color32::BLACK));
                    p_clip.text(Pos2::new(pv.x + 7.0, pv.y - 7.0), Align2::LEFT_BOTTOM, format!("{} ({:.*}, {:.*})", vn, digl, vx * fl, digl, vy * fl), FontId::proportional(10.0), *vc);
                }

                painter.rect_stroke(plot, 0.0, Stroke::new(1.0_f32, Color32::BLACK));
                painter.text(Pos2::new(plot.center().x, plot.bottom() + 18.0), Align2::CENTER_TOP, format!("x (lungo B) [{}]", ul), FontId::proportional(10.0), Color32::BLACK);
                painter.text(Pos2::new(plot.left() - 6.0, plot.top() - 12.0), Align2::RIGHT_BOTTOM, format!("y (lungo L) [{}]", ul), FontId::proportional(10.0), Color32::BLACK);

                let mut info_p = format!("Pianta impronte di carico: Fondazione {:.*}×{:.*} {} + {} carichi adiacenti attivi", digl, state.b1 * fl, digl, state.l1 * fl, ul, state.carichi_extra.iter().filter(|c| c.attivo).count());
                if let Some(mp) = resp.hover_pos() {
                    if plot.contains(mp) {
                        let xm = cx0 + ((mp.x - plot.center().x) as f64) / scale_px;
                        let ym = cy0 - ((mp.y - plot.center().y) as f64) / scale_px;
                        let z_ref_p = (project.gf.Hfond as f64).max(0.0) + 0.5 * state.b1.max(10.0);
                        let ds_p = state.calcola_dsigma_xy(xm, ym, z_ref_p, (project.gf.Hfond as f64).max(0.0), q_fond);
                        info_p = format!("Cursore pianta: x = {:.*} {} | y = {:.*} {}  →  Δσz(z=D+B'/2) = {:.*} {}", digl, xm * fl, ul, digl, ym * fl, ul, digp, ds_p * fp, up);
                    }
                }
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(info_p).small().strong().color(Color32::from_rgb(0, 60, 140)));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.add_sized([75.0, 23.0], egui::Button::new("Chiudi")).clicked() { close_clicked = true; }
                    });
                });
            } else {

            let w_sez = if state.sezione_lungo_l { state.l1 } else { state.b1 }.max(10.0);
            let d_fond = (project.gf.Hfond as f64).max(0.0);
            let (mut ext_left, mut ext_right) = (w_sez * 2.0, w_sez * 2.0);
            for c in &state.carichi_extra {
                if c.attivo {
                    let (a, b) = if state.sezione_lungo_l { (c.yi, c.yf) } else { (c.xi, c.xf) };
                    ext_left = ext_left.max((-a.min(b)) + 0.5 * w_sez);
                    ext_right = ext_right.max(a.max(b) + 0.5 * w_sez);
                }
            }
            let span_x = (2.0 * ext_left.max(ext_right)) / state.zoom_x;
            let span_z = (d_fond + w_sez * 3.0) / state.zoom_z;

            if resp.dragged_by(egui::PointerButton::Middle) || resp.dragged_by(egui::PointerButton::Primary) {
                let d = resp.drag_delta();
                state.pan_x_cm -= (d.x as f64 / (avail_w as f64 * 0.65)) * span_x;
                state.pan_z_cm -= (d.y as f64 / (avail_h as f64 * 0.85)) * span_z;
            }
            if resp.hovered() {
                let scroll_y = ctx.input(|i| i.smooth_scroll_delta.y);
                if scroll_y.abs() > 0.5 {
                    let fz = if scroll_y > 0.0 { 1.12 } else { 1.0 / 1.12 };
                    state.zoom_x = (state.zoom_x * fz).clamp(0.25, 8.0);
                    state.zoom_z = (state.zoom_z * fz).clamp(0.25, 8.0);
                }
            }

            let (x_min, x_max) = (state.pan_x_cm - 0.5 * span_x, state.pan_x_cm + 0.5 * span_x);
            let z_min = state.pan_z_cm.max(0.0);
            let z_max = z_min + span_z;
            let prof_w = 175.0_f32;
            let plot = Rect::from_min_max(Pos2::new(canvas_rect.left() + 56.0, canvas_rect.top() + 34.0), Pos2::new(canvas_rect.right() - 96.0 - prof_w, canvas_rect.bottom() - 32.0));
            let prof_rect = Rect::from_min_max(Pos2::new(canvas_rect.right() - prof_w + 18.0, plot.top()), Pos2::new(canvas_rect.right() - 16.0, plot.bottom()));

            let to_px = |x: f64, z_from_pc: f64| -> Pos2 {
                let u = ((x - x_min) / (x_max - x_min).max(1e-6)) as f32;
                let v = ((z_from_pc - z_min) / (z_max - z_min).max(1e-6)) as f32;
                Pos2::new(plot.left() + u * plot.width(), plot.top() + v * plot.height())
            };

            let (nx, nz) = (92usize, 72usize);
            let mut q_max_ref = q_fond.abs();
            for c in &state.carichi_extra { if c.attivo { q_max_ref = q_max_ref.max(c.qi.abs()).max(c.qf.abs()); } }
            let q_ref = q_max_ref.max(1e-6);

            // Usa la cache della griglia (ricalcola solo se i parametri sono cambiati)
            get_or_compute_grid(
                &mut state.grid_cache,
                state.modello_piano_trap,
                state.sezione_lungo_l,
                state.b1,
                state.l1,
                &state.carichi_extra,
                x_min, x_max, z_min, z_max,
                nx, nz, q_fond, d_fond, q_ref,
            );
            let grid = &state.grid_cache.grid;
            let xs = &state.grid_cache.xs;
            let zs = &state.grid_cache.zs;

            let p_clip = painter.with_clip_rect(plot);
            if state.mostra_mappa_colori {
                for j in 0..(nz - 1) {
                    for i in 0..(nx - 1) {
                        let v_avg = 0.25 * (grid[j][i] + grid[j][i + 1] + grid[j + 1][i] + grid[j + 1][i + 1]);
                        if v_avg > 1e-6 { p_clip.rect_filled(Rect::from_min_max(to_px(xs[i], zs[j]), to_px(xs[i + 1], zs[j + 1])), 0.0, stress_color(v_avg / q_ref)); }
                    }
                }
            }
            if state.mostra_isobare {
                let nl = state.n_livelli.max(1);
                for k in 1..=nl {
                    let frac = (k as f64) / ((nl + 1) as f64);
                    let segs = marching_squares_segments(grid, xs, zs, frac * q_ref);
                    let strk = Stroke::new(if k % 2 == 0 { 1.15_f32 } else { 0.75_f32 }, Color32::from_rgb(25, 25, 25));
                    for (idx_s, &(a, b)) in segs.iter().enumerate() {
                        let (pa, pb) = (to_px(a.0, a.1), to_px(b.0, b.1));
                        p_clip.line_segment([pa, pb], strk);
                        if idx_s == segs.len() / 2 { p_clip.text(pa, Align2::CENTER_CENTER, format!("{:.0}%", frac * 100.0), FontId::proportional(9.5), Color32::BLACK); }
                    }
                }
            }

            if state.mostra_strati {
                let mut z_acc = 0.0_f64;
                for i in 0..(project.gf.str.nstrati.max(0) as usize).min(5) {
                    let hi = project.gf.str.h[i] as f64;
                    if hi <= 0.0 { continue; }
                    z_acc += hi;
                    let py = to_px(0.0, z_acc).y;
                    p_clip.line_segment([Pos2::new(plot.left(), py), Pos2::new(plot.right(), py)], Stroke::new(1.0_f32, Color32::from_rgb(110, 60, 20)));
                }
                let z_falda = project.gf.pfalda as f64;
                if z_falda > 0.0 {
                    let py = to_px(0.0, z_falda).y;
                    p_clip.line_segment([Pos2::new(plot.left(), py), Pos2::new(plot.right(), py)], Stroke::new(1.2_f32, Color32::from_rgb(20, 90, 210)));
                }
            }

            let y_pc = to_px(0.0, 0.0).y;
            p_clip.line_segment([Pos2::new(plot.left(), y_pc), Pos2::new(plot.right(), y_pc)], Stroke::new(1.5_f32, Color32::from_rgb(120, 70, 20)));
            let r_f = Rect::from_min_max(to_px(-0.5 * w_sez, 0.0), to_px(0.5 * w_sez, d_fond.max(4.0)));
            p_clip.rect_filled(r_f, 0.0, Color32::from_rgb(190, 190, 190));
            p_clip.rect_stroke(r_f, 0.0, Stroke::new(1.6_f32, Color32::BLACK));

            for c in &state.carichi_extra {
                if !c.attivo { continue; }
                let (c1_r, c2_r) = if state.sezione_lungo_l { (c.yi, c.yf) } else { (c.xi, c.xf) };
                let (c1, c2, q1, q2) = if c2_r >= c1_r { (c1_r, c2_r, c.qi, c.qf) } else { (c2_r, c1_r, c.qf, c.qi) };
                if (c2 - c1) > 1e-6 {
                    let (p0, p1) = (to_px(c1, c.zo), to_px(c2, c.zo));
                    let h0 = ((q1 / q_ref).clamp(0.0, 1.0) * 22.0) as f32;
                    let h1 = ((q2 / q_ref).clamp(0.0, 1.0) * 22.0) as f32;
                    let (top0, top1) = (Pos2::new(p0.x, p0.y - h0.max(3.0)), Pos2::new(p1.x, p1.y - h1.max(3.0)));
                    let col_c = Color32::from_rgb(30, 100, 210);
                    p_clip.line_segment([p0, top0], Stroke::new(1.3_f32, col_c));
                    p_clip.line_segment([top0, top1], Stroke::new(1.6_f32, col_c));
                    p_clip.line_segment([top1, p1], Stroke::new(1.3_f32, col_c));
                    p_clip.line_segment([p0, p1], Stroke::new(1.2_f32, col_c));
                }
            }

            let mut lista_verticali = vec![("V1".to_string(), state.x_sonda, 0.0, verticale_color(0))];
            for (iv, v) in state.verticali_extra.iter().enumerate() {
                if v.attivo { lista_verticali.push((v.nome.clone(), v.x_cm, v.y_cm, verticale_color(iv + 1))); }
            }
            for (vn, vx, vy, vc) in &lista_verticali {
                let s_p = if state.sezione_lungo_l { *vy } else { *vx };
                let px_v = to_px(s_p, 0.0).x;
                p_clip.line_segment([Pos2::new(px_v, plot.top()), Pos2::new(px_v, plot.bottom())], Stroke::new(1.4_f32, *vc));
                p_clip.text(Pos2::new(px_v + 2.0, plot.top() + 3.0), Align2::LEFT_TOP, vn, FontId::proportional(9.5), *vc);
            }
            painter.rect_stroke(plot, 0.0, Stroke::new(1.0_f32, Color32::BLACK));

            let asse_x_lbl = if state.sezione_lungo_l { format!("y [{}]", ul) } else { format!("x [{}]", ul) };
            painter.text(Pos2::new(plot.center().x, plot.bottom() + 18.0), Align2::CENTER_TOP, asse_x_lbl, FontId::proportional(10.0), Color32::BLACK);
            painter.text(Pos2::new(plot.left() - 6.0, plot.top() - 14.0), Align2::RIGHT_BOTTOM, format!("z [{}]", ul), FontId::proportional(10.0), Color32::BLACK);
            for s in 0..=4 {
                let frac = (s as f64) / 4.0;
                let (xv, px) = (x_min + (x_max - x_min) * frac, plot.left() + (frac as f32) * plot.width());
                painter.line_segment([Pos2::new(px, plot.bottom()), Pos2::new(px, plot.bottom() + 4.0)], Stroke::new(1.0_f32, Color32::BLACK));
                painter.text(Pos2::new(px, plot.bottom() + 5.0), Align2::CENTER_TOP, format!("{:.*}", digl, xv * fl), FontId::proportional(9.5), Color32::BLACK);
                let (zv, py) = (z_min + (z_max - z_min) * frac, plot.top() + (frac as f32) * plot.height());
                painter.line_segment([Pos2::new(plot.left() - 4.0, py), Pos2::new(plot.left(), py)], Stroke::new(1.0_f32, Color32::BLACK));
                painter.text(Pos2::new(plot.left() - 6.0, py), Align2::RIGHT_CENTER, format!("{:.*}", digl, zv * fl), FontId::proportional(9.5), Color32::BLACK);
            }

            let leg = Rect::from_min_max(Pos2::new(plot.right() + 12.0, plot.top()), Pos2::new(plot.right() + 26.0, plot.bottom()));
            painter.text(Pos2::new(leg.left(), leg.top() - 14.0), Align2::LEFT_BOTTOM, format!("Δσz [{}]", up), FontId::proportional(10.0), Color32::BLACK);
            for b in 0..40 {
                let (t0, t1) = (1.0 - (b as f64) / 40.0, 1.0 - ((b + 1) as f64) / 40.0);
                let (y0, y1) = (leg.top() + (b as f32 / 40.0) * leg.height(), leg.top() + ((b + 1) as f32 / 40.0) * leg.height());
                painter.rect_filled(Rect::from_min_max(Pos2::new(leg.left(), y0), Pos2::new(leg.right(), y1)), 0.0, stress_color(0.5 * (t0 + t1)));
            }
            painter.rect_stroke(leg, 0.0, Stroke::new(1.0_f32, Color32::BLACK));
            for s in 0..=5 {
                let frac = 1.0 - (s as f64) / 5.0;
                painter.text(Pos2::new(leg.right() + 4.0, leg.top() + (s as f32 / 5.0) * leg.height()), Align2::LEFT_CENTER, format!("{:.0} ({:.0}%)", frac * q_ref * fp, frac * 100.0), FontId::proportional(9.0), Color32::BLACK);
            }

            painter.rect_stroke(prof_rect, 0.0, Stroke::new(1.0_f32, Color32::from_rgb(150, 150, 150)));
            painter.text(Pos2::new(prof_rect.center().x, prof_rect.top() - 14.0), Align2::CENTER_BOTTOM, format!("Profilo Δσz [{}]", up), FontId::proportional(10.0), Color32::from_rgb(190, 20, 20));
            let mut riep_v = Vec::new();
            for (vi, (vn, vx, vy, vc)) in lista_verticali.iter().enumerate() {
                let mut prev_pt: Option<Pos2> = None;
                for &z_val in zs.iter() {
                    let ds_v = state.calcola_dsigma_xy(*vx, *vy, z_val, d_fond, q_fond);
                    let u_p = (ds_v / q_ref).clamp(0.0, 1.25) as f32;
                    let v_p = ((z_val - z_min) / (z_max - z_min).max(1e-6)) as f32;
                    let cur_pt = Pos2::new(prof_rect.left() + (u_p / 1.25) * prof_rect.width(), prof_rect.top() + v_p * prof_rect.height());
                    if let Some(pp) = prev_pt { painter.line_segment([pp, cur_pt], Stroke::new(1.6_f32, *vc)); }
                    prev_pt = Some(cur_pt);
                }
                let (wv, _) = state.calcola_cedimento_verticale_xy(project, *vx, *vy, d_fond, q_fond, w_sez * 6.0);
                let ly = prof_rect.top() + 5.0 + (vi as f32) * 12.5;
                if ly + 11.0 < prof_rect.bottom() {
                    painter.text(Pos2::new(prof_rect.right() - 4.0, ly), Align2::RIGHT_TOP, format!("{}: w={:.1} mm", vn, wv * 10.0), FontId::proportional(9.5), *vc);
                }
                riep_v.push(format!("{}({:.2},{:.2}): w={:.2}mm", vn, vx * fl, vy * fl, wv * 10.0));
            }

            // Gestione clic sul grafico per aggiungere un punto di misura (con checkbox attivo o doppio clic)
            if (state.click_aggiunge_punto && resp.clicked_by(egui::PointerButton::Primary)) || resp.double_clicked() {
                if let Some(cp) = resp.interact_pointer_pos() {
                    if plot.contains(cp) {
                        let xm = x_min + (x_max - x_min) * (((cp.x - plot.left()) / plot.width()).clamp(0.0, 1.0) as f64);
                        let z_pc = z_min + (z_max - z_min) * (((cp.y - plot.top()) / plot.height()).clamp(0.0, 1.0) as f64);
                        let idx_p = state.punti_misura.len() + 1;
                        state.punti_misura.push(PuntoMisuraBulbo {
                            attivo: true,
                            nome: format!("P{}", idx_p),
                            x_cm: xm,
                            z_cm: z_pc.max(0.0),
                        });
                    }
                }
            }

            // Disegno punti/etichette fisse sul contour dei bulbi di pressione
            let font_pin = FontId::proportional(10.0);
            for pt in &state.punti_misura {
                if !pt.attivo { continue; }
                let pos = to_px(pt.x_cm, pt.z_cm);
                if !plot.contains(pos) { continue; }
                let ds = state.calcola_dsigma(pt.x_cm, pt.z_cm, d_fond, q_fond);
                let perc = (ds / q_ref) * 100.0;
                let asse_ch = if state.sezione_lungo_l { "y" } else { "x" };
                let lbl_txt = format!(
                    "{} ({}={:.*} {}, z={:.*} {}): Δσz={:.*} {} ({:.1}%)",
                    pt.nome, asse_ch, digl, pt.x_cm * fl, ul, digl, pt.z_cm * fl, ul, digp, ds * fp, up, perc
                );

                // Mirino sul punto
                p_clip.circle_filled(pos, 4.5, Color32::WHITE);
                p_clip.circle_stroke(pos, 4.5, Stroke::new(1.6_f32, Color32::from_rgb(0, 50, 150)));
                p_clip.circle_filled(pos, 1.8, Color32::from_rgb(200, 20, 20));

                // Box etichetta leggibile accanto al punto (spostato a sinistra se vicino al bordo destro)
                let galley = p_clip.layout_no_wrap(lbl_txt, font_pin.clone(), Color32::BLACK);
                let pad = Vec2::new(5.0, 2.5);
                let box_size = galley.size() + pad * 2.0;
                let mut box_min = Pos2::new(pos.x + 7.0, pos.y - box_size.y - 4.0);
                if box_min.x + box_size.x > plot.right() - 2.0 {
                    box_min.x = (pos.x - box_size.x - 7.0).max(plot.left() + 2.0);
                }
                if box_min.y < plot.top() + 2.0 {
                    box_min.y = (pos.y + 6.0).min(plot.bottom() - box_size.y - 2.0);
                }
                let box_rect = Rect::from_min_size(box_min, box_size);
                p_clip.rect_filled(box_rect, 3.0, Color32::from_rgba_unmultiplied(255, 255, 255, 238));
                p_clip.rect_stroke(box_rect, 3.0, Stroke::new(1.0_f32, Color32::from_rgb(0, 50, 150)));
                p_clip.galley(box_min + pad, galley, Color32::BLACK);
            }

            let (w_ed_cm, z_lim_cm) = state.calcola_cedimento_verticale_edometrico(project, d_fond, q_fond, w_sez * 6.0);
            let py_zlim = to_px(0.0, z_lim_cm).y;
            p_clip.line_segment([Pos2::new(plot.left(), py_zlim), Pos2::new(plot.right(), py_zlim)], Stroke::new(1.1_f32, Color32::from_rgb(180, 30, 140)));
            let mut probe_txt = if riep_v.len() > 1 { format!("Verticali (x,y): {}", riep_v.join(" | ")) } else { format!("Verticale V1 x = {:.*} {}: w_ed = {:.2} mm fino a z_lim = {:.*} {} (Δσz ≥ {:.0}% σ'v0)", digl, state.x_sonda * fl, ul, w_ed_cm * 10.0, digl, z_lim_cm * fl, ul, state.perc_limite_lito) };
            if let Some(mp) = resp.hover_pos() {
                if plot.contains(mp) {
                    let xm = x_min + (x_max - x_min) * (((mp.x - plot.left()) / plot.width()).clamp(0.0, 1.0) as f64);
                    let z_pc = z_min + (z_max - z_min) * (((mp.y - plot.top()) / plot.height()).clamp(0.0, 1.0) as f64);
                    let ds = state.calcola_dsigma(xm, z_pc, d_fond, q_fond);
                    painter.circle_stroke(mp, 4.0, Stroke::new(1.5_f32, Color32::BLACK));
                    probe_txt = format!("Cursore: x = {:.*} {} | z = {:.*} {}  →  Δσz = {:.*} {} ({:.1}% di q)  |  w_ed(z_lim={:.*} {}) = {:.2} mm", digl, xm * fl, ul, digl, z_pc * fl, ul, digp, ds * fp, up, (ds / q_ref) * 100.0, digl, z_lim_cm * fl, ul, w_ed_cm * 10.0);
                }
            }

            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(probe_txt).small().strong().color(Color32::from_rgb(0, 60, 140)));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.add_sized([75.0, 23.0], egui::Button::new("Chiudi")).clicked() { close_clicked = true; }
                });
            });
            }
        });
    });

    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) { close_clicked = true; }
    *open = win_open && !close_clicked;
}
