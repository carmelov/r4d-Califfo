// src/ui/canvas_sezione.rs
// Disegno grafico sezione stratigrafica e vista dall'alto con convenzioni

use eframe::egui;
use crate::ui::app::CaliffoApp;

impl CaliffoApp {
    pub(crate) fn section_canvas(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            // Titoli linguette finestra grafica
            if ui.selectable_label(self.active_canvas_tab == 0, &self.translator.tr("Sezione/Stratigrafia")).clicked() {
                self.active_canvas_tab = 0;
            }
            if ui.selectable_label(self.active_canvas_tab == 1, &self.translator.tr("Vista dall'alto")).clicked() {
                self.active_canvas_tab = 1;
            }
        });
        ui.separator();

        if self.active_canvas_tab == 0 {
            self.draw_sezione(ui);
        } else {
            self.draw_vista_alto(ui);
        }
    }

    fn draw_sezione(&self, ui: &mut egui::Ui) {
        let (fl, _, digl) = self.get_u(0);
        let (_, _, digv) = self.get_u(4);
        let (_, _, digs) = self.get_u(3);
        let canvas_size = egui::vec2(ui.available_width(), 182.0);
        let (response, painter) = ui.allocate_painter(canvas_size, egui::Sense::hover());
        let top = response.rect.top();
        let left = response.rect.left();
        let right = response.rect.right();
        let bottom = response.rect.bottom();

        painter.rect_filled(response.rect, 0.0, egui::Color32::from_rgb(250, 250, 250));

        let brown = egui::Color32::from_rgb(139, 69, 19);
        let red = egui::Color32::from_rgb(210, 40, 40);
        let grey = egui::Color32::from_rgb(190, 190, 190);
        let black = egui::Color32::from_rgb(0, 0, 0);

        let y_pc = top + 36.0;
        let mut total_h: f32 = 0.0;
        let mut n_str = 0usize;
        for i in 0..5 {
            if self.project.gf.str.h[i] > 0.0 {
                total_h += (self.project.gf.str.h[i] as f32) / 100.0;
                n_str = i + 1;
            }
        }
        if total_h < 0.5 { total_h = 6.0; n_str = 1; }

        let avail_h = (bottom - y_pc - 6.0).max(80.0);
        let scale = (avail_h / total_h).min(38.0);
        let terr_h = (total_h * scale).min(avail_h);

        // Disegna i singoli strati con sfumatura rosa/beige come nel C#
        let mut cur_y = y_pc;
        for i in 0..n_str {
            let h_m = (self.project.gf.str.h[i] as f32) / 100.0;
            if h_m <= 0.0 { continue; }
            let sh = (h_m * scale).min(y_pc + terr_h - cur_y);
            let shade = (240 - (i as u8) * 10, 206 - (i as u8) * 10, 200 - (i as u8) * 10);
            let r_str = egui::Rect::from_min_size(egui::pos2(left + 6.0, cur_y), egui::vec2(right - left - 12.0, sh));
            painter.rect_filled(r_str, 0.0, egui::Color32::from_rgb(shade.0, shade.1, shade.2));
            painter.rect_stroke(r_str, 0.0, egui::Stroke::new(1.0_f32, brown));
            // TerzaghiMouseUp(null, null); // richiamata dentro PunzMouseUp
            // Per ridisegnare la sezione
            painter.text(egui::pos2(left + 10.0, cur_y + sh - 2.0), egui::Align2::LEFT_BOTTOM, format!("{}", i + 1), egui::FontId::proportional(11.0), black);
            cur_y += sh;
        }
        painter.line_segment([egui::pos2(left + 6.0, y_pc), egui::pos2(right - 6.0, y_pc)], egui::Stroke::new(2.0_f32, brown));

        // Fondazione
        let b_px = ((self.project.gf.Bfond as f32) / 100.0) * scale;
        let d_px = ((self.project.gf.Hfond as f32) / 100.0) * scale;
        let fx = left + 26.0;
        let fond_rect = egui::Rect::from_min_size(egui::pos2(fx, y_pc), egui::vec2(b_px, d_px));
        painter.rect_filled(fond_rect, 0.0, grey);
        painter.rect_stroke(fond_rect, 0.0, egui::Stroke::new(2.0_f32, black));

        // Triangolo rosso Piano campagna
        let fcx = fx + b_px / 2.0;
        painter.add(egui::Shape::convex_polygon(vec![
            egui::pos2(fcx - 10.0, y_pc - 13.0),
            egui::pos2(fcx + 10.0, y_pc - 13.0),
            egui::pos2(fcx, y_pc - 1.0),
        ], red, egui::Stroke::new(1.0_f32, black)));
        painter.text(egui::pos2(fcx.max(left + 54.0), y_pc - 15.0), egui::Align2::CENTER_BOTTOM, "Piano campagna", egui::FontId::proportional(11.0), black);
        // Bulbo superficie di rottura (centrato sullo spigolo destro della fondazione, come nel C#)
        let fi = self.eq_fi.clamp(0.0, 45.0_f64.to_radians());
        let psi_a = if self.project.gf.teoria == 0 {
            (fi as f32).max(0.08)
        } else {
            (std::f64::consts::FRAC_PI_4 + fi / 2.0) as f32
        };
        let psi_p = (std::f64::consts::FRAC_PI_4 - fi / 2.0) as f32;
        let base_y = y_pc + d_px;
        let corner_r = egui::pos2(fx + b_px, base_y);
        let tip = egui::pos2(fcx, base_y + (b_px / 2.0) * psi_a.tan());
        let gray_pen = egui::Stroke::new(1.0_f32, egui::Color32::GRAY);

        // Triangolo attivo sotto la fondazione
        painter.line_segment([egui::pos2(fx, base_y), tip], gray_pen);
        painter.line_segment([tip, corner_r], gray_pen);

        // Spirale logaritmica da tip fino all'uscita passiva a base_y
        let k_tan = fi.tan() as f32;
        let r0 = (b_px / (2.0 * psi_a.cos())).max(2.0);
        let theta_tot = (std::f32::consts::PI - psi_a - psi_p).max(0.2);
        let mut spir_pts = Vec::with_capacity(17);
        for s in 0..=16 {
            let ang = ((s as f32) / 16.0) * theta_tot;
            let r = r0 * (ang * k_tan).exp();
            let phi_ang = psi_a + ang;
            spir_pts.push(egui::pos2(
                corner_r.x - r * phi_ang.cos(),
                corner_r.y + r * phi_ang.sin(),
            ));
        }
        if let Some(&p_end) = spir_pts.last() {
            let dy_out = (p_end.y - base_y).max(0.0);
            let dx_out = dy_out / psi_p.tan().max(0.2);
            let p_out = egui::pos2((p_end.x + dx_out).min(right - 14.0), base_y);
            spir_pts.push(p_out);
            painter.line_segment([corner_r, p_out], gray_pen);
        }
        painter.add(egui::Shape::line(spir_pts, gray_pen));

        // Falda
        let pfalda_m = (self.project.gf.pfalda as f32) / 100.0;
        if pfalda_m > 0.0 && pfalda_m < total_h {
            let fy = y_pc + pfalda_m * scale;
            painter.line_segment([egui::pos2(left + 6.0, fy), egui::pos2(right - 6.0, fy)], egui::Stroke::new(1.5_f32, egui::Color32::from_rgb(0, 140, 220)));
            // Profondità falda e metodo drenato/non drenato di calcolo
            painter.text(egui::pos2(right - 10.0, fy - 4.0), egui::Align2::RIGHT_BOTTOM, format!("Quota falda: -{:.*}", digl, (self.project.gf.pfalda as f64) * fl), egui::FontId::proportional(10.5), egui::Color32::from_rgb(0, 100, 200));
        }

        let q_pen = egui::Stroke::new(1.0_f32, black);
        let dash_h = |p: &egui::Painter, x: f32, y: f32| {
            p.line_segment([egui::pos2(x, y - 5.0), egui::pos2(x, y + 5.0)], q_pen);
            p.line_segment([egui::pos2(x + 3.5, y - 3.5), egui::pos2(x - 3.5, y + 3.5)], q_pen);
        };
        let dash_v = |p: &egui::Painter, x: f32, y: f32| {
            p.line_segment([egui::pos2(x - 5.0, y), egui::pos2(x + 5.0, y)], q_pen);
            p.line_segment([egui::pos2(x + 3.5, y - 3.5), egui::pos2(x - 3.5, y + 3.5)], q_pen);
        };
        let rot_txt = |p: &egui::Painter, s: String, cx: f32, cy: f32| {
            let g = p.layout_no_wrap(s, egui::FontId::proportional(11.0), black);
            let pos = egui::pos2(cx - g.rect.height() / 2.0, cy + g.rect.width() / 2.0);
            let mut ts = egui::epaint::TextShape::new(pos, g, black);
            ts.angle = -std::f32::consts::FRAC_PI_2;
            p.add(egui::Shape::Text(ts));
        };

        // Quota B (con lineette verticali + diagonali)
        let yb = base_y + 16.0;
        painter.line_segment([egui::pos2(fx, yb), egui::pos2(fx + b_px, yb)], q_pen);
        dash_h(&painter, fx, yb); dash_h(&painter, fx + b_px, yb);
        painter.text(egui::pos2(fcx, yb - 2.0), egui::Align2::CENTER_BOTTOM, format!("{:.*}", digl, (self.project.gf.Bfond as f64) * fl), egui::FontId::proportional(11.0), black);

        // Quota D (con lineette orizzontali + diagonali)
        let xd = fx + b_px + 18.0;
        painter.line_segment([egui::pos2(xd, y_pc), egui::pos2(xd, base_y)], q_pen);
        dash_v(&painter, xd, y_pc); dash_v(&painter, xd, base_y);
        rot_txt(&painter, format!("{:.*}", digl, (self.project.gf.Hfond as f64) * fl), xd - 8.0, y_pc + d_px / 2.0);

        // Quota altezza totale terreno a destra (con lineette orizzontali + diagonali)
        let xt = right - 14.0;
        painter.line_segment([egui::pos2(xt, y_pc), egui::pos2(xt, y_pc + terr_h)], q_pen);
        dash_v(&painter, xt, y_pc); dash_v(&painter, xt, y_pc + terr_h);
        rot_txt(&painter, format!("{:.*}", digl, (total_h as f64 * 100.0) * fl), xt - 8.0, y_pc + terr_h / 2.0);

        // Tooltip strato al passaggio del mouse
        if let Some(pos) = response.hover_pos() {
            if pos.y >= y_pc && pos.y <= y_pc + terr_h {
                let depth_m = (pos.y - y_pc) / scale;
                let mut acc = 0.0_f32;
                for i in 0..n_str {
                    let h_m = (self.project.gf.str.h[i] as f32) / 100.0;
                    if depth_m <= acc + h_m || i == n_str - 1 {
                        let (fv, dv, _) = self.get_u(4);
                        let (fs, ds, _) = self.get_u(3);
                        let tip = format!(
                            "ynat={:.*} ({})\nysat={:.*} ({})\nfi={:.1} (deg)\nc'={:.*} ({})\ncu={:.*} ({})",
                            digv, (self.project.gf.str.gamman[i] as f64) * fv, dv,
                            digv, (self.project.gf.str.gammas[i] as f64) * fv, dv,
                            self.project.gf.str.fi[i],
                            digs, (self.project.gf.str.C[i] as f64) * fs, ds,
                            digs, (self.project.gf.str.cu[i] as f64) * fs, ds,
                        );
                        egui::Area::new(egui::Id::new("strato_hover_tip"))
                            .order(egui::Order::Tooltip)
                            .fixed_pos(pos + egui::vec2(14.0, 14.0))
                            .interactable(false)
                            .show(ui.ctx(), |ui| {
                                egui::Frame::popup(ui.style()).show(ui, |ui| {
                                    ui.label(egui::RichText::new(tip).small());
                                });
                            });
                        break;
                    }
                    acc += h_m;
                }
            }
        }
    }

    fn draw_vista_alto(&self, ui: &mut egui::Ui) {
        let (fl, _, digl) = self.get_u(0);
        let canvas_size = egui::vec2(ui.available_width(), 182.0);
        let (response, painter) = ui.allocate_painter(canvas_size, egui::Sense::hover());
        let left = response.rect.left();
        let right = response.rect.right();
        let top = response.rect.top();
        let bottom = response.rect.bottom();
        let cx = (left + right) / 2.0;
        let cy = (top + bottom) / 2.0;

        painter.rect_filled(response.rect, 0.0, egui::Color32::from_rgb(250, 250, 250));

        let b_m = (self.project.gf.Bfond as f32) / 100.0;
        let l_m = (self.project.gf.Lfond as f32) / 100.0;
        let scale = ((response.rect.width() - 140.0) / l_m.max(0.2))
            .min((response.rect.height() - 95.0) / b_m.max(0.2))
            .clamp(15.0, 90.0);

        let b_px = b_m * scale;
        let l_px = l_m * scale;
        let rect_l = cx - l_px / 2.0;
        let rect_r = cx + l_px / 2.0;
        let rect_t = cy - b_px / 2.0;
        let rect_b = cy + b_px / 2.0;

        let green = egui::Color32::from_rgb(0, 128, 0);
        let brown = egui::Color32::from_rgb(139, 69, 19);
        let black = egui::Color32::BLACK;

        // Fondazioni e area reagente
        let fond_rect = egui::Rect::from_min_size(egui::pos2(rect_l, rect_t), egui::vec2(l_px, b_px));
        painter.rect_filled(fond_rect, 0.0, egui::Color32::from_rgb(192, 192, 192));
        let be_px = ((self.be_val as f32) / 100.0) * scale;
        let le_px = ((self.le_val as f32) / 100.0) * scale;
        let reag_rect = egui::Rect::from_center_size(egui::pos2(cx, cy), egui::vec2(le_px, be_px));
        painter.rect_filled(reag_rect, 0.0, egui::Color32::from_rgb(240, 206, 200));
        painter.rect_stroke(reag_rect, 0.0, egui::Stroke::new(2.0_f32, brown));
        painter.rect_stroke(fond_rect, 0.0, egui::Stroke::new(1.5_f32, black));
        painter.circle_filled(egui::pos2(cx, cy), 3.0, brown);

        // Assi tratteggiati
        let dash_st = egui::Stroke::new(1.0_f32, black);
        let mut x = left + 4.0;
        while x < right - 4.0 { painter.line_segment([egui::pos2(x, cy), egui::pos2((x + 4.0).min(right - 4.0), cy)], dash_st); x += 8.0; }
        let mut y = top + 4.0;
        while y < bottom - 4.0 { painter.line_segment([egui::pos2(cx, y), egui::pos2(cx, (y + 4.0).min(bottom - 4.0))], dash_st); y += 8.0; }

        // Etichette B, B', L, L'
        let f11 = egui::FontId::proportional(11.0);
        painter.text(egui::pos2(rect_l + 3.0, cy - 2.0), egui::Align2::LEFT_BOTTOM, "B", f11.clone(), black);
        painter.text(egui::pos2(reag_rect.right() - 3.0, cy - 2.0), egui::Align2::RIGHT_BOTTOM, "B'", f11.clone(), black);
        painter.text(egui::pos2(cx + 3.0, reag_rect.top() + 2.0), egui::Align2::LEFT_TOP, "L'", f11.clone(), black);
        painter.text(egui::pos2(cx + 3.0, rect_b - 2.0), egui::Align2::LEFT_BOTTOM, "L", f11.clone(), black);

        // Quota L (sopra) con lineette verticali + diagonali e Quota B (a destra) con lineette orizzontali + diagonali
        let q_pen = egui::Stroke::new(1.0_f32, black);
        let dash_h = |p: &egui::Painter, x: f32, y: f32| {
            p.line_segment([egui::pos2(x, y - 5.0), egui::pos2(x, y + 5.0)], q_pen);
            p.line_segment([egui::pos2(x + 3.5, y - 3.5), egui::pos2(x - 3.5, y + 3.5)], q_pen);
        };
        let dash_v = |p: &egui::Painter, x: f32, y: f32| {
            p.line_segment([egui::pos2(x - 5.0, y), egui::pos2(x + 5.0, y)], q_pen);
            p.line_segment([egui::pos2(x + 3.5, y - 3.5), egui::pos2(x - 3.5, y + 3.5)], q_pen);
        };
        let yl = rect_t - 14.0;
        painter.line_segment([egui::pos2(rect_l, yl), egui::pos2(rect_r, yl)], q_pen);
        dash_h(&painter, rect_l, yl); dash_h(&painter, rect_r, yl);
        painter.text(egui::pos2(cx, yl - 2.0), egui::Align2::CENTER_BOTTOM, format!("{:.*}", digl, (self.project.gf.Lfond as f64) * fl), f11.clone(), black);

        let xb = rect_r + 16.0;
        painter.line_segment([egui::pos2(xb, rect_t), egui::pos2(xb, rect_b)], q_pen);
        dash_v(&painter, xb, rect_t); dash_v(&painter, xb, rect_b);
        let g_b = painter.layout_no_wrap(format!("{:.*}", digl, (self.project.gf.Bfond as f64) * fl), f11.clone(), black);
        // Disegna blocco di fondazione
        let mut ts_b = egui::epaint::TextShape::new(egui::pos2(xb - 8.0 - g_b.rect.height() / 2.0, cy + g_b.rect.width() / 2.0), g_b, black);
        ts_b.angle = -std::f32::consts::FRAC_PI_2;
        painter.add(egui::Shape::Text(ts_b));

        // Frecce e archi ellittici convenzioni segni (Vx=Vl, My=Ml in alto; Mx=Mb, Vy=Vb a destra)
        let g_pen = egui::Stroke::new(1.5_f32, green);
        let vx_y = top + 30.0;
        painter.text(egui::pos2(cx - 24.0, vx_y), egui::Align2::RIGHT_CENTER, "Vx=Vl", f11.clone(), green);
        painter.line_segment([egui::pos2(cx - 20.0, vx_y), egui::pos2(cx + 20.0, vx_y)], g_pen);
        painter.line_segment([egui::pos2(cx + 20.0, vx_y), egui::pos2(cx + 14.0, vx_y - 4.0)], g_pen);
        painter.line_segment([egui::pos2(cx + 20.0, vx_y), egui::pos2(cx + 14.0, vx_y + 4.0)], g_pen);
        painter.text(egui::pos2(cx - 6.0, top + 10.0), egui::Align2::RIGHT_CENTER, "Y", f11.clone(), green);
        painter.text(egui::pos2(cx + 28.0, top + 14.0), egui::Align2::LEFT_CENTER, "My=Ml", f11.clone(), green);

        // Arco ellittico My=Ml attorno all'asse Y + punta allineata all'estremo dell'arco (verso Nord-Ovest)
        let (ya, yb_r, y_cy) = (24.0_f32, 10.0_f32, top + 16.0);
        let (ys, ye) = (5.0 * std::f32::consts::FRAC_PI_4, -std::f32::consts::FRAC_PI_4);
        for s in 0..24 {
            let t1 = ys - (s as f32) / 24.0 * (ys - ye);
            let t2 = ys - ((s + 1) as f32) / 24.0 * (ys - ye);
            // Ruota le sollecitazioni come la fondazione equivalente
            painter.line_segment([egui::pos2(cx + ya * t1.cos(), y_cy + yb_r * t1.sin()), egui::pos2(cx + ya * t2.cos(), y_cy + yb_r * t2.sin())], g_pen);
        }
        let draw_arrow_v = |p: &egui::Painter, tip: egui::Pos2, v1: egui::Vec2, v2: egui::Vec2, deg: f32| {
            let rot = |v: egui::Vec2, a: f32| egui::vec2(v.x * a.cos() - v.y * a.sin(), v.x * a.sin() + v.y * a.cos());
            let r = deg.to_radians();
            p.line_segment([tip, tip + rot(v1, r)], g_pen);
            p.line_segment([tip, tip + rot(v2, r)], g_pen);
        };

        let pey = egui::pos2(cx + ya * ye.cos(), y_cy + yb_r * ye.sin());
        draw_arrow_v(&painter, pey, egui::vec2(-2.0, 6.0), egui::vec2(6.0, 2.0), -30.0);

        // Freccia Vy=Vb (verso l'ALTO, spostata di 5 px a sinistra) e arco ellittico Mx=Mb a destra
        let vy_x = right - 31.0;
        painter.line_segment([egui::pos2(vy_x, cy - 18.0), egui::pos2(vy_x, cy + 18.0)], g_pen);
        painter.line_segment([egui::pos2(vy_x, cy - 18.0), egui::pos2(vy_x - 4.0, cy - 12.0)], g_pen);
        painter.line_segment([egui::pos2(vy_x, cy - 18.0), egui::pos2(vy_x + 4.0, cy - 12.0)], g_pen);
        painter.text(egui::pos2(right - 4.0, cy - 28.0), egui::Align2::RIGHT_BOTTOM, "Mx=Mb", f11.clone(), green);
        painter.text(egui::pos2(right - 4.0, cy + 28.0), egui::Align2::RIGHT_TOP, "Vy=Vb", f11.clone(), green);
        painter.text(egui::pos2(right - 10.0, cy + 6.0), egui::Align2::RIGHT_CENTER, "X", f11, green);

        let (ma, mb_r, m_cx) = (10.0_f32, 24.0_f32, right - 16.0);
        let (ms, me) = (3.0 * std::f32::consts::FRAC_PI_4, -3.0 * std::f32::consts::FRAC_PI_4);
        for s in 0..24 {
            let t1 = ms + (s as f32) / 24.0 * (me - ms);
            let t2 = ms + ((s + 1) as f32) / 24.0 * (me - ms);
            painter.line_segment([egui::pos2(m_cx + ma * t1.cos(), cy + mb_r * t1.sin()), egui::pos2(m_cx + ma * t2.cos(), cy + mb_r * t2.sin())], g_pen);
        }
        let pem = egui::pos2(m_cx + ma * me.cos(), cy + mb_r * me.sin());
        draw_arrow_v(&painter, pem, egui::vec2(6.0, 2.0), egui::vec2(2.0, -6.0), -30.0);
    }
}
