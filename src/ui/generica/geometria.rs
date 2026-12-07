use super::*;

impl GenericaDialog {
    pub fn from_project(project: &CaliffoProject) -> Self {
        let mut dlg = Self {
            gf: project.gf.clone(),
            ..Default::default()
        };
        let n_st = project.soll_stpf.len().min(NMAXFRZ);
        for k in 0..n_st {
            dlg.soll_stpf[k] = project.soll_stpf[k].clone();
        }
        let n_si = project.soll_sipf.len().min(NMAXFRZ);
        for k in 0..n_si {
            dlg.soll_sipf[k] = project.soll_sipf[k].clone();
        }
        let n_sle = project.soll_slepf.len().min(NMAXFRZ);
        for k in 0..n_sle {
            dlg.soll_slepf[k] = project.soll_slepf[k].clone();
        }
        dlg.ricalcola_geometria();
        dlg.zoom_estensione(435.0, 350.0);
        dlg
    }

    pub fn apply_to_project(&mut self, project: &mut CaliffoProject) {
        self.elimina_peduncolo();
        self.ricalcola_geometria();
        project.gf = self.gf.clone();
        project.gf.Bfond = self.geo.beff;
        project.gf.Lfond = self.geo.leff;
        project.gf.alfab = (self.geo.alfa - std::f32::consts::FRAC_PI_2) * 180.0 / std::f32::consts::PI;
        let n_st = project.soll_stpf.len().min(NMAXFRZ);
        for k in 0..n_st {
            project.soll_stpf[k] = self.soll_stpf[k].clone();
        }
        let n_si = project.soll_sipf.len().min(NMAXFRZ);
        for k in 0..n_si {
            project.soll_sipf[k] = self.soll_sipf[k].clone();
        }
        let n_sle = project.soll_slepf.len().min(NMAXFRZ);
        for k in 0..n_sle {
            project.soll_slepf[k] = self.soll_slepf[k].clone();
        }
    }

    pub fn ricalcola_geometria(&mut self) {
        let nv = (self.gf.numv.max(0) as usize).min(100);
        if nv < 3 {
            self.geo = CarattGeoIdeali::default();
            return;
        }
        let mut area2 = 0.0_f64;
        let mut sx = 0.0_f64;
        let mut sy = 0.0_f64;
        let mut jx0 = 0.0_f64;
        let mut jy0 = 0.0_f64;
        let mut jxy0 = 0.0_f64;

        for k in 0..nv {
            let kp1 = (k + 1) % nv;
            let x1 = self.gf.x[k] as f64;
            let y1 = self.gf.y[k] as f64;
            let x2 = self.gf.x[kp1] as f64;
            let y2 = self.gf.y[kp1] as f64;
            let cross = x1 * y2 - x2 * y1;
            area2 += cross;
            sx += (x1 + x2) * cross;
            sy += (y1 + y2) * cross;
            jx0 += (y1 * y1 + y1 * y2 + y2 * y2) * cross;
            jy0 += (x1 * x1 + x1 * x2 + x2 * x2) * cross;
            jxy0 += (x1 * y2 + 2.0 * x1 * y1 + 2.0 * x2 * y2 + x2 * y1) * cross;
        }

        let area = 0.5 * area2.abs();
        if area <= 1e-9 {
            self.geo = CarattGeoIdeali::default();
            return;
        }
        let sign = if area2 >= 0.0 { 1.0 } else { -1.0 };
        let xg = sx / (3.0 * area2);
        let yg = sy / (3.0 * area2);
        let jx = (jx0 * sign) / 12.0 - area * yg * yg;
        let jy = (jy0 * sign) / 12.0 - area * xg * xg;
        let jxy = (jxy0 * sign) / 24.0 - area * xg * yg;

        let avg = 0.5 * (jx + jy);
        let diff = 0.5 * (jx - jy);
        let rad = (diff * diff + jxy * jxy).sqrt();
        let ia = (avg + rad).max(0.0);
        let ib = (avg - rad).max(0.0);
        // Calcola angolo tra i lati
        let alfa = if diff.abs() < 1e-12 && jxy.abs() < 1e-12 {
            0.0
        } else {
            0.5 * (-2.0 * jxy).atan2(jx - jy)
        };

        let beff = if area > 0.0 && ia > 0.0 && ib / ia > 0.0 {
            (area * (ib / ia).sqrt()).sqrt()
        } else {
            0.0
        };
        let leff = if beff > 0.0 { area / beff } else { 0.0 };

        self.geo = CarattGeoIdeali {
            area: area as f32,
            xg: xg as f32,
            yg: yg as f32,
            ia: ia as f32,
            ib: ib as f32,
            alfa: alfa as f32,
            beff: beff as f32,
            leff: leff as f32,
        };
    }

    //---------------------------------------------------------------------------
    pub fn riordina_undo(&mut self) {
        for k in (0..199).rev() {
            self.un[k + 1] = self.un[k].clone();
        }
    }

    pub fn riordina_zoom(&mut self) {
        for k in (0..4).rev() {
            self.zp[k + 1] = self.zp[k];
        }
        self.zp[0] = ZoomState { xg: self.xg, yg: self.yg, magn: self.magn };
    }

    pub fn zoom_estensione(&mut self, lfg: f32, hfg: f32) {
        let nv = (self.gf.numv.max(0) as usize).min(100);
        let np = (self.gf.numpf.max(0) as usize).min(NMAXFRZ);
        if nv == 0 && np == 0 {
            return;
        }
        self.riordina_zoom();
        let mut xmin = 100000.0_f32;
        let mut ymin = 100000.0_f32;
        let mut xmax = -100000.0_f32;
        let mut ymax = -100000.0_f32;
        for k in 0..nv {
            xmin = xmin.min(self.gf.x[k]);
            xmax = xmax.max(self.gf.x[k]);
            ymin = ymin.min(self.gf.y[k]);
            ymax = ymax.max(self.gf.y[k]);
        }
        for k in 0..np {
            xmin = xmin.min(self.gf.xpf[k]);
            xmax = xmax.max(self.gf.xpf[k]);
            ymin = ymin.min(self.gf.ypf[k]);
            ymax = ymax.max(self.gf.ypf[k]);
        }
        let dx = (lfg - 24.0).max(10.0);
        let dy = (hfg - 24.0).max(10.0);
        // Quindi sposta tutti i vertici, i trefoli, le armature
        // Controlla che il mouse sia vicino alla retta
        // Individua le massime e minime coordinate del rettangolo del lato
        self.magn = if (xmax - xmin) / dx > (ymax - ymin) / dy {
            (xmax - xmin) / dx
        } else {
            (ymax - ymin) / dy
        };
        if self.magn <= 1e-4 {
            self.magn = 1.0;
        }
        self.xg = 12.0 - xmin / self.magn;
        self.yg = 12.0 + dy + ymin / self.magn;
    }

    //---------------------------------------------------------------------------
    pub fn controlla_presenza_forza(&self, x: f32, y: f32) -> bool {
        let np = (self.gf.numpf.max(0) as usize).min(NMAXFRZ);
        for k in 0..np {
            if (self.gf.xpf[k] - x).abs() < 1e-3 && (self.gf.ypf[k] - y).abs() < 1e-3 {
                return true;
            }
        }
        false
    }

    pub fn elimina_vertice(&mut self, idx: usize, tipo: usize) {
        if tipo == 0 {
            let nv = (self.gf.numv.max(0) as usize).min(100);
            if idx < nv {
                for k in idx..(nv - 1) {
                    self.gf.x[k] = self.gf.x[k + 1];
                    self.gf.y[k] = self.gf.y[k + 1];
                    self.selez[k] = self.selez[k + 1];
                }
                self.gf.numv -= 1;
                let last = self.gf.numv.max(0) as usize;
                self.gf.x[last] = 0.0;
                self.gf.y[last] = 0.0;
                self.selez[last] = false;
            }
        } else {
            let np = (self.gf.numpf.max(0) as usize).min(NMAXFRZ);
            if idx < np {
                for k in idx..(np - 1) {
                    self.gf.xpf[k] = self.gf.xpf[k + 1];
                    self.gf.ypf[k] = self.gf.ypf[k + 1];
                    self.selezpf[k] = self.selezpf[k + 1];
                    self.soll_stpf[k] = self.soll_stpf[k + 1].clone();
                    self.soll_sipf[k] = self.soll_sipf[k + 1].clone();
                    self.soll_slepf[k] = self.soll_slepf[k + 1].clone();
                }
                self.gf.numpf -= 1;
                let last = self.gf.numpf.max(0) as usize;
                self.gf.xpf[last] = 0.0;
                self.gf.ypf[last] = 0.0;
                self.selezpf[last] = false;
            }
        }
    }

    //---------------------------------------------------------------------------
    pub fn elimina_peduncolo(&mut self) {
        let mut changed = true;
        while changed {
            changed = false;
            let nv = (self.gf.numv.max(0) as usize).min(100);
            if nv < 3 {
                break;
            }
            for k in 0..nv {
                let km1 = if k == 0 { nv - 1 } else { k - 1 };
                let kp1 = (k + 1) % nv;
                if (self.gf.x[km1] - self.gf.x[kp1]).abs() < 1e-3
                    && (self.gf.y[km1] - self.gf.y[kp1]).abs() < 1e-3
                {
                    self.elimina_vertice(k, 0);
                    changed = true;
                    break;
                }
            }
        }
    }

    pub fn rotazione(&mut self, alfa: f32, xc: f32, yc: f32, modo: usize) {
        let ca = alfa.cos();
        let sa = alfa.sin();
        if modo == 0 || modo == 2 {
            for k in 0..(self.gf.numv.max(0) as usize).min(100) {
                let dx = self.gf.x[k] - xc;
                let dy = self.gf.y[k] - yc;
                self.gf.x[k] = xc + dx * ca - dy * sa;
                self.gf.y[k] = yc + dx * sa + dy * ca;
            }
        }
        if modo == 1 || modo == 2 {
            for k in 0..(self.gf.numpf.max(0) as usize).min(NMAXFRZ) {
                let dx = self.gf.xpf[k] - xc;
                let dy = self.gf.ypf[k] - yc;
                self.gf.xpf[k] = xc + dx * ca - dy * sa;
                self.gf.ypf[k] = yc + dx * sa + dy * ca;
            }
        }
    }

    // finalx e finaly sono in coordinate video, perché altrimenti non si cancella bene la linea elastica
    // origx, origy, finalx, finaly sono in coord video per zoom_wind
    // Determina l'azimuth dell'asse di specchiatura
    // Comando ZOOM FINESTRA - MouseMove
    // Comando PAN - MouseMove
    // Comando FINESTRA SELEZIONE ENTITA' - MouseMove
    // Se invece il Click è su altra regione dello schermo attiva finestra di selezione
    // Disegna i vertici dell'asse quando è attivo il comando "Specchia"
    pub fn specchiatura(&mut self, origx: f32, origy: f32, finalx: f32, finaly: f32) {
        // Disegna i vertici estremi quando è attivo il comando "Inserisci forze su una linea"
        let x1 = (origx - self.xg) * self.magn;
        let y1 = (self.yg - origy) * self.magn;
        let x2 = (finalx - self.xg) * self.magn;
        let y2 = (self.yg - finaly) * self.magn;
        let azm = azimuth_segmento(x1, y1, x2, y2);

        for k in 0..(self.gf.numv.max(0) as usize).min(100) {
            // Poi esegue l'operazione geometrica della specchiatura per i poligoni
            let mut azm1 = azimuth_segmento(x1, y1, self.gf.x[k], self.gf.y[k]);
            if azm1 < azm {
                azm1 += 2.0 * std::f32::consts::PI;
            }
            let azmb = 2.0 * azm - azm1;
            let dist = ((x1 - self.gf.x[k]).powi(2) + (y1 - self.gf.y[k]).powi(2)).sqrt();
            self.gf.x[k] = x1 + dist * azmb.sin();
            self.gf.y[k] = y1 + dist * azmb.cos();
        }
        for k in 0..(self.gf.numpf.max(0) as usize).min(NMAXFRZ) {
            // e per i punti di applicazione delle forze
            let mut azm1 = azimuth_segmento(x1, y1, self.gf.xpf[k], self.gf.ypf[k]);
            if azm1 < azm {
                azm1 += 2.0 * std::f32::consts::PI;
            }
            let azmb = 2.0 * azm - azm1;
            let dist = ((x1 - self.gf.xpf[k]).powi(2) + (y1 - self.gf.ypf[k]).powi(2)).sqrt();
            self.gf.xpf[k] = x1 + dist * azmb.sin();
            self.gf.ypf[k] = y1 + dist * azmb.cos();
        }
    }

    pub fn scalatura(&mut self, scala: f32, xp: f32, yp: f32, modo: usize) {
        if modo == 0 || modo == 2 {
            for k in 0..(self.gf.numv.max(0) as usize).min(100) {
                self.gf.x[k] = xp * (1.0 - scala) + self.gf.x[k] * scala;
                self.gf.y[k] = yp * (1.0 - scala) + self.gf.y[k] * scala;
            }
        }
        if modo == 1 || modo == 2 {
            for k in 0..(self.gf.numpf.max(0) as usize).min(NMAXFRZ) {
                self.gf.xpf[k] = xp * (1.0 - scala) + self.gf.xpf[k] * scala;
                self.gf.ypf[k] = yp * (1.0 - scala) + self.gf.ypf[k] * scala;
            }
        }
    }
}
impl GenericaDialog {
    pub fn esegui_undo(&mut self) {
        if self.un[0].tipo == 0 {
            return;
        }
        let oper = self.un[0].operazione;
        loop {
            let u = self.un[0].clone();
            match u.tipo {
                1 => {
                    let nv = u.numero.min(100);
                    self.gf.numv = nv as i32;
                    for k in 0..nv {
                        self.gf.x[k] = u.x[k];
                        self.gf.y[k] = u.y[k];
                    }
                }
                2 => {
                    self.gf.numv = u.numero as i32;
                }
                3 => {
                    if u.numero < 100 {
                        self.gf.x[u.numero] = u.x[0];
                        self.gf.y[u.numero] = u.y[0];
                    }
                }
                4 => {
                    let nv = (self.gf.numv.max(0) as usize).min(99);
                    for k in (u.numero..nv).rev() {
                        self.gf.x[k + 1] = self.gf.x[k];
                        self.gf.y[k + 1] = self.gf.y[k];
                        self.selez[k + 1] = self.selez[k];
                    }
                    if u.numero < 100 {
                        self.gf.x[u.numero] = u.x[0];
                        self.gf.y[u.numero] = u.y[0];
                        self.gf.numv += 1;
                    }
                }
                5 => {
                    if u.numero < 100 {
                        self.gf.x[u.numero] = u.x[0];
                        self.gf.y[u.numero] = u.y[0];
                    }
                    self.gf.numv = (self.gf.numv - 2).max(0);
                    let nv = (self.gf.numv as usize).min(98);
                    for k in (u.numero + 1)..nv {
                        self.gf.x[k] = self.gf.x[k + 2];
                        self.gf.y[k] = self.gf.y[k + 2];
                        self.selez[k] = self.selez[k + 2];
                    }
                }
                6 => {
                    let nv = (self.gf.numv.max(0) as usize).min(100);
                    if nv > 0 {
                        for k in (u.numero + 1)..(nv - 1) {
                            self.gf.x[k] = self.gf.x[k + 1];
                            self.gf.y[k] = self.gf.y[k + 1];
                            self.selez[k] = self.selez[k + 1];
                        }
                        self.gf.numv -= 1;
                    }
                }
                7 => self.rotazione(u.param, u.x[0], u.y[0], 2),
                8 => self.scalatura(u.param, u.x[0], u.y[0], 2),
                9 => self.specchiatura(u.x[0], u.y[0], u.x[1], u.y[1]),
                10 => {
                    for k in 0..(self.gf.numv.max(0) as usize).min(100) {
                        self.gf.x[k] += u.x[0];
                        self.gf.y[k] += u.y[0];
                    }
                    for k in 0..(self.gf.numpf.max(0) as usize).min(NMAXFRZ) {
                        self.gf.xpf[k] += u.x[0];
                        self.gf.ypf[k] += u.y[0];
                    }
                }
                21 => self.gf.numpf = u.numero as i32,
                22 => {
                    let np = (self.gf.numpf.max(0) as usize).min(NMAXFRZ - 1);
                    for k in (u.numero..np).rev() {
                        self.gf.xpf[k + 1] = self.gf.xpf[k];
                        self.gf.ypf[k + 1] = self.gf.ypf[k];
                        self.selezpf[k + 1] = self.selezpf[k];
                    }
                    if u.numero < NMAXFRZ {
                        self.gf.xpf[u.numero] = u.x[0];
                        self.gf.ypf[u.numero] = u.y[0];
                        self.gf.numpf += 1;
                    }
                }
                23 => {
                    if u.numero < NMAXFRZ {
                        self.gf.xpf[u.numero] = u.x[0];
                        self.gf.ypf[u.numero] = u.y[0];
                    }
                }
                _ => {}
            }
            for k in 0..199 {
                self.un[k] = self.un[k + 1].clone();
            }
            self.un[199] = UndoStep::default();
            if !(self.un[0].step == 1 && self.un[0].operazione == oper) {
                break;
            }
        }
        self.ricalcola_geometria();
    }

    // -------------------------------------------------------------------------
    // Scopo funzione   : Controlla che il mouse sia su una entità della sezione,
    //                    nel qual caso disegna un quadrato e imposta xsel ed
    //                    ysel (variabili globali) con le coordinate dell'entità
    //                    se questo accade imposta anche psp (var globale) ad 1
    // Parametri formali: X,Y coordinate schermo mouse, ncno = numero contorno da
    //                    bypassare (-1 nessun contorno viene saltato)
    // Implementazione  : 11/10/2009 CAP 7.0.0.0
    // Autore           : Francesco Coppola
    // -------------------------------------------------------------------------
    pub fn cattura_entita(&mut self, mx: f32, my: f32) -> OggettoSnap {
        let mut ogg = OggettoSnap::default();
        self.psp = false;
        let nv = (self.gf.numv.max(0) as usize).min(100);
        for k in 0..nv {
            let kp1 = (k + 1) % nv;
            let vx = self.xg + self.gf.x[k] / self.magn;
            let vy = self.yg - self.gf.y[k] / self.magn;
            if (mx - vx).abs() < 4.5 && (my - vy).abs() < 4.5 {
                self.psp = true;
                self.xsel = self.gf.x[k];
                self.ysel = self.gf.y[k];
                ogg = OggettoSnap { tipo: 0, numogg: k, numoggp1: kp1, xogg: self.xsel, yogg: self.ysel };
            }
            let mx_mid = self.xg + 0.5 * (self.gf.x[k] + self.gf.x[kp1]) / self.magn;
            let my_mid = self.yg - 0.5 * (self.gf.y[k] + self.gf.y[kp1]) / self.magn;
            if (mx - mx_mid).abs() < 4.5 && (my - my_mid).abs() < 4.5 {
                self.psp = true;
                self.xsel = 0.5 * (self.gf.x[k] + self.gf.x[kp1]);
                self.ysel = 0.5 * (self.gf.y[k] + self.gf.y[kp1]);
                ogg = OggettoSnap { tipo: 1, numogg: k, numoggp1: kp1, xogg: self.xsel, yogg: self.ysel };
            }
        }
        let np = (self.gf.numpf.max(0) as usize).min(NMAXFRZ);
        for k in 0..np {
            let fx = self.xg + self.gf.xpf[k] / self.magn;
            let fy = self.yg - self.gf.ypf[k] / self.magn;
            if (mx - fx).abs() < 4.5 && (my - fy).abs() < 4.5 {
                self.psp = true;
                self.xsel = self.gf.xpf[k];
                self.ysel = self.gf.ypf[k];
                ogg = OggettoSnap { tipo: 2, numogg: k, numoggp1: 0, xogg: self.xsel, yogg: self.ysel };
            }
        }
        ogg
    }

    pub fn interprete_punto(&mut self, buf: &str, fatt_u: f32) -> bool {
        let s = buf.trim().replace(',', ".");
        if s.is_empty() {
            return false;
        }
        if let Some(rest) = s.strip_prefix('=') {
            if let Ok(idx1) = rest.trim().parse::<usize>() {
                let nv = (self.gf.numv.max(0) as usize).min(100);
                if idx1 >= 1 && idx1 <= nv {
                    self.xp = self.gf.x[idx1 - 1];
                    self.yp = self.gf.y[idx1 - 1];
                    return true;
                }
            }
            return false;
        }
        let (rel, body) = if let Some(r) = buf.trim().strip_prefix('@') {
            (true, r.trim())
        } else {
            (false, buf.trim())
        };
        if let Some((a, b)) = body.split_once(',') {
            if let (Ok(vx), Ok(vy)) = (a.trim().parse::<f32>(), b.trim().parse::<f32>()) {
                let x_cm = vx / fatt_u.max(1e-6);
                let y_cm = vy / fatt_u.max(1e-6);
                if rel {
                    self.xp += x_cm;
                    self.yp += y_cm;
                } else {
                    self.xp = x_cm;
                    self.yp = y_cm;
                }
                return true;
            }
        } else if let Some((a, b)) = body.split_once('<') {
            if let (Ok(d), Ok(ang_deg)) = (a.trim().parse::<f32>(), b.trim().parse::<f32>()) {
                let d_cm = d / fatt_u.max(1e-6);
                let rad = ang_deg * std::f32::consts::PI / 180.0;
                let dx = d_cm * rad.cos();
                let dy = d_cm * rad.sin();
                if rel {
                    self.xp += dx;
                    self.yp += dy;
                } else {
                    self.xp = dx;
                    self.yp = dy;
                }
                return true;
            }
        }
        false
    }

    pub fn porta_all_origine(&mut self) {
        let nv = (self.gf.numv.max(0) as usize).min(100);
        let np = (self.gf.numpf.max(0) as usize).min(NMAXFRZ);
        if nv == 0 && np == 0 {
            return;
        }
        let mut xmin = 100000.0_f32;
        let mut ymin = 100000.0_f32;
        for k in 0..nv {
            xmin = xmin.min(self.gf.x[k]);
            ymin = ymin.min(self.gf.y[k]);
        }
        for k in 0..np {
            xmin = xmin.min(self.gf.xpf[k]);
            ymin = ymin.min(self.gf.ypf[k]);
        }
        self.riordina_undo();
        self.un[0].tipo = 10;
        self.un[0].x[0] = xmin;
        self.un[0].y[0] = ymin;
        self.un[0].step = 0;
        self.un[0].operazione = self.operazione;
        self.operazione += 1;

        for k in 0..nv {
            self.gf.x[k] -= xmin;
            self.gf.y[k] -= ymin;
        }
        for k in 0..np {
            self.gf.xpf[k] -= xmin;
            self.gf.ypf[k] -= ymin;
        }
        self.ricalcola_geometria();
    }
}
