// src/dxf_io.rs
// Parser universale per file ASCII .DXF (AutoCAD, LibreCAD, QCAD, BricsCAD)
// Estrae poligoni chiusi (LWPOLYLINE, POLYLINE+VERTEX, anelli LINE, CIRCLE, 3DFACE),
// punti di applicazione carichi (POINT) e bounding box per carichi adiacenti 3D

use std::f64::consts::PI;

#[derive(Debug, Clone, Default)]
pub struct DxfPolygon {
    pub layer: String,
    pub vertices: Vec<(f64, f64)>,
}

impl DxfPolygon {
    pub fn area(&self) -> f64 {
        let n = self.vertices.len();
        if n < 3 { return 0.0; }
        let mut s = 0.0;
        for i in 0..n {
            let (x0, y0) = self.vertices[i];
            let (x1, y1) = self.vertices[(i + 1) % n];
            s += x0 * y1 - x1 * y0;
        }
        0.5 * s.abs()
    }

    pub fn bounding_box(&self) -> (f64, f64, f64, f64) {
        let (mut xmin, mut xmax) = (f64::INFINITY, f64::NEG_INFINITY);
        let (mut ymin, mut ymax) = (f64::INFINITY, f64::NEG_INFINITY);
        for &(x, y) in &self.vertices {
            xmin = xmin.min(x); xmax = xmax.max(x);
            ymin = ymin.min(y); ymax = ymax.max(y);
        }
        (xmin, xmax, ymin, ymax)
    }

    pub fn centroid(&self) -> (f64, f64) {
        let n = self.vertices.len();
        if n == 0 { return (0.0, 0.0); }
        let (mut cx, mut cy, mut a2) = (0.0, 0.0, 0.0);
        for i in 0..n {
            let (x0, y0) = self.vertices[i];
            let (x1, y1) = self.vertices[(i + 1) % n];
            let cross = x0 * y1 - x1 * y0;
            a2 += cross;
            cx += (x0 + x1) * cross;
            cy += (y0 + y1) * cross;
        }
        if a2.abs() < 1e-9 {
            let sx: f64 = self.vertices.iter().map(|p| p.0).sum();
            let sy: f64 = self.vertices.iter().map(|p| p.1).sum();
            (sx / (n as f64), sy / (n as f64))
        } else {
            (cx / (3.0 * a2), cy / (3.0 * a2))
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct DxfImportResult {
    pub polygons: Vec<DxfPolygon>,
    pub points: Vec<(f64, f64)>,
    pub insunits: i32, // DXF $INSUNITS: 1=in, 2=ft, 4=mm, 5=cm, 6=m
}

impl DxfImportResult {
    /// Fattore moltiplicativo per convertire le coordinate DXF in centimetri (unita' interna CALIFFO)
    pub fn scale_to_cm(&self) -> f64 {
        match self.insunits {
            1 => 2.54,
            2 => 30.48,
            4 => 0.1,
            5 => 1.0,
            6 => 100.0,
            _ => {
                // Euristica automatica: se la dimensione massima dell'ingombro e' < 80, il disegno e' in metri -> *100
                let mut max_dim = 0.0_f64;
                for p in &self.polygons {
                    let (x0, x1, y0, y1) = p.bounding_box();
                    max_dim = max_dim.max((x1 - x0).abs()).max((y1 - y0).abs());
                }
                if max_dim > 0.0 && max_dim < 80.0 { 100.0 } else { 1.0 }
            }
        }
    }
}

pub fn parse_dxf_str(txt: &str) -> DxfImportResult {
    let lines: Vec<&str> = txt.lines().map(|l| l.trim()).collect();
    let mut res = DxfImportResult::default();
    let mut i = 0;

    // 1. Legge eventuale $INSUNITS nell'HEADER
    while i + 3 < lines.len() {
        if lines[i] == "9" && lines[i + 1] == "$INSUNITS" && lines[i + 2] == "70" {
            if let Ok(u) = lines[i + 3].parse::<i32>() { res.insunits = u; }
            break;
        }
        if lines[i] == "2" && lines[i + 1].eq_ignore_ascii_case("ENTITIES") { break; }
        i += 2;
    }

    // Posizionati su ENTITIES se presente
    i = 0;
    while i + 1 < lines.len() {
        if lines[i] == "2" && lines[i + 1].eq_ignore_ascii_case("ENTITIES") { i += 2; break; }
        i += 1;
    }
    if i >= lines.len() { i = 0; }

    let mut segs: Vec<(String, (f64, f64), (f64, f64))> = Vec::new();

    while i + 1 < lines.len() {
        if lines[i] != "0" { i += 1; continue; }
        let etype = lines[i + 1].to_ascii_uppercase();
        i += 2;
        if etype == "ENDSEC" || etype == "EOF" { break; }

        if etype == "LWPOLYLINE" {
            let mut layer = String::from("0");
            let mut verts = Vec::new();
            let (mut cx, mut cy, mut hx, mut hy) = (0.0, 0.0, false, false);
            while i + 1 < lines.len() && lines[i] != "0" {
                let (c, v) = (lines[i], lines[i + 1]);
                if c == "8" { layer = v.to_string(); }
                else if c == "10" { if let Ok(x) = v.parse::<f64>() { cx = x; hx = true; } }
                else if c == "20" { if let Ok(y) = v.parse::<f64>() { cy = y; hy = true; } }
                if hx && hy { verts.push((cx, cy)); hx = false; hy = false; }
                i += 2;
            }
            if verts.len() >= 3 {
                if verts.first() == verts.last() { verts.pop(); }
                if verts.len() >= 3 { res.polygons.push(DxfPolygon { layer, vertices: verts }); }
            }
        } else if etype == "POLYLINE" {
            let mut layer = String::from("0");
            while i + 1 < lines.len() && lines[i] != "0" {
                if lines[i] == "8" { layer = lines[i + 1].to_string(); }
                i += 2;
            }
            let mut verts = Vec::new();
            while i + 1 < lines.len() && lines[i] == "0" {
                let sub = lines[i + 1].to_ascii_uppercase();
                i += 2;
                if sub == "SEQEND" { break; }
                if sub == "VERTEX" {
                    let (mut vx, mut vy, mut hx, mut hy) = (0.0, 0.0, false, false);
                    while i + 1 < lines.len() && lines[i] != "0" {
                        if lines[i] == "10" { if let Ok(x) = lines[i + 1].parse::<f64>() { vx = x; hx = true; } }
                        else if lines[i] == "20" { if let Ok(y) = lines[i + 1].parse::<f64>() { vy = y; hy = true; } }
                        i += 2;
                    }
                    if hx && hy { verts.push((vx, vy)); }
                }
            }
            if verts.len() >= 3 {
                if verts.first() == verts.last() { verts.pop(); }
                if verts.len() >= 3 { res.polygons.push(DxfPolygon { layer, vertices: verts }); }
            }
        } else if etype == "LINE" {
            let mut layer = String::from("0");
            let (mut x1, mut y1, mut x2, mut y2): (f64, f64, f64, f64) = (0.0, 0.0, 0.0, 0.0);
            while i + 1 < lines.len() && lines[i] != "0" {
                match lines[i] {
                    "8" => layer = lines[i + 1].to_string(),
                    "10" => { x1 = lines[i + 1].parse().unwrap_or(0.0); }
                    "20" => { y1 = lines[i + 1].parse().unwrap_or(0.0); }
                    "11" => { x2 = lines[i + 1].parse().unwrap_or(0.0); }
                    "21" => { y2 = lines[i + 1].parse().unwrap_or(0.0); }
                    _ => {}
                }
                i += 2;
            }
            if (x1 - x2).hypot(y1 - y2) > 1e-6 { segs.push((layer, (x1, y1), (x2, y2))); }
        } else if etype == "CIRCLE" {
            let mut layer = String::from("0");
            let (mut cx, mut cy, mut r) = (0.0, 0.0, 0.0);
            while i + 1 < lines.len() && lines[i] != "0" {
                match lines[i] {
                    "8" => layer = lines[i + 1].to_string(),
                    "10" => { cx = lines[i + 1].parse().unwrap_or(0.0); }
                    "20" => { cy = lines[i + 1].parse().unwrap_or(0.0); }
                    "40" => { r = lines[i + 1].parse().unwrap_or(0.0); }
                    _ => {}
                }
                i += 2;
            }
            if r > 1e-6 {
                let n = 36usize;
                let verts = (0..n).map(|k| {
                    let a = 2.0 * PI * (k as f64) / (n as f64);
                    (cx + r * a.cos(), cy + r * a.sin())
                }).collect();
                res.polygons.push(DxfPolygon { layer, vertices: verts });
            }
        } else if etype == "POINT" {
            let (mut px, mut py) = (0.0, 0.0);
            while i + 1 < lines.len() && lines[i] != "0" {
                if lines[i] == "10" { px = lines[i + 1].parse().unwrap_or(0.0); }
                else if lines[i] == "20" { py = lines[i + 1].parse().unwrap_or(0.0); }
                i += 2;
            }
            res.points.push((px, py));
        }
    }

    // Ricostruisce eventuali poligoni chiusi formati da singole entita' LINE
    let mut used = vec![false; segs.len()];
    for start in 0..segs.len() {
        if used[start] { continue; }
        used[start] = true;
        let layer = segs[start].0.clone();
        let mut chain = vec![segs[start].1, segs[start].2];
        loop {
            // chain ha sempre almeno 2 elementi (inizializzato con 2 punti): accesso indicizzato sicuro
            let tail = chain[chain.len() - 1];
            if chain.len() >= 4 && (tail.0 - chain[0].0).hypot(tail.1 - chain[0].1) < 1e-3 {
                chain.pop();
                res.polygons.push(DxfPolygon { layer, vertices: chain });
                break;
            }
            let mut found = None;
            for j in 0..segs.len() {
                if used[j] { continue; }
                let (_, a, b) = &segs[j];
                if (a.0 - tail.0).hypot(a.1 - tail.1) < 1e-3 { found = Some((j, *b)); break; }
                if (b.0 - tail.0).hypot(b.1 - tail.1) < 1e-3 { found = Some((j, *a)); break; }
            }
            if let Some((j, next_pt)) = found {
                used[j] = true;
                chain.push(next_pt);
            } else {
                break;
            }
        }
    }

    // Ordina per area decrescente: il contorno piu' grande e' la fondazione principale
    res.polygons.sort_by(|a, b| b.area().partial_cmp(&a.area()).unwrap_or(std::cmp::Ordering::Equal));
    res
}
