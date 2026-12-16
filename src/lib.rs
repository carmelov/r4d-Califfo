// src/lib.rs
// Libreria core di r4d-Califfo

#![allow(non_snake_case)]

pub mod ui;
pub mod constants;
pub mod models;
pub mod updater;
pub mod clf_io;
pub mod dxf_io;
pub mod math_engine;

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::PI;

    #[test]
    fn test_struttura_base() {
        // Verifica che i default siano allineati ad Azzera_dati() del C#
        let geom = models::Geometria::default();
        assert_eq!(geom.teoria, constants::TERZAGHI);
        // Valori da Azzera_dati(): Bfond=100, Lfond=200, Hfond=50 (cm)
        assert_eq!(geom.Bfond, 100.0);
        assert_eq!(geom.Lfond, 200.0);
        assert_eq!(geom.Hfond, 50.0);
    }

    #[test]
    fn test_costanti() {
        assert_eq!(constants::TERZAGHI, 0);
        assert_eq!(constants::MEYERHOF, 1);
        assert_eq!(constants::BRINCH70, 2);
        assert_eq!(constants::VESIC, 3);
        assert_eq!(constants::EC7, 4);
        assert_eq!(constants::NMAXSTR, 5);
        assert_eq!(constants::NMAXCOMB, 100);
    }

    #[test]
    fn test_nc_terzaghi_drenato() {
        // fi = 25° = 0.4363 rad
        let fi = 25.0 * PI / 180.0;
        let nc_val = math_engine::Nc(fi, constants::TERZAGHI);
        // Nc Terzaghi fi=25° = (Nq-1)/tan(fi) ≈ 25.13
        assert!((nc_val - 25.13).abs() < 0.1, "Nc Terzaghi fi=25°: {}", nc_val);
    }

    #[test]
    fn test_nq_terzaghi_drenato() {
        let fi = 25.0 * PI / 180.0;
        let nq_val = math_engine::Nq(fi, constants::TERZAGHI);
        // Nq Terzaghi fi=25° ≈ 12.72
        assert!((nq_val - 12.72).abs() < 0.1, "Nq Terzaghi fi=25°: {}", nq_val);
    }

    #[test]
    fn test_ny_terzaghi_drenato() {
        let fi = 25.0 * PI / 180.0;
        let ctx = math_engine::CalcContext::default();
        let ny_res = math_engine::Ny(fi, constants::TERZAGHI, constants::STANDARD, &ctx);
        // Ny Terzaghi fi=25° da interpolazione tabella ≈ 10.28
        assert!((ny_res.value - 10.28).abs() < 0.1, "Ny Terzaghi fi=25°: {}", ny_res.value);
        assert!(ny_res.warnings.is_empty());
    }

    #[test]
    fn test_nc_non_drenato() {
        let fi = 0.0;
        let nc_val = math_engine::Nc(fi, constants::TERZAGHI);
        // Nc Terzaghi non drenato = 1.5*PI + 1 = 5.71
        assert!((nc_val - 5.712).abs() < 0.01, "Nc Terzaghi non drenato: {}", nc_val);
    }

    #[test]
    fn test_qlim_terzaghi() {
        let ctx = math_engine::CalcContext::default();
        let mut inp = models::QLimiteInput::default();
        inp.teoria = constants::TERZAGHI;
        inp.Bv = 1.0;
        inp.Lv = 2.0;
        inp.Be = 1.0;
        inp.Le = 2.0;
        inp.D = 0.5;
        inp.q = 9.0;
        inp.gamma2 = 18.0;
        inp.fi = 25.0 * PI / 180.0;
        inp.C = 20.0;
        inp.N = 1000.0;

        let qlim_val = math_engine::Qlim(&inp, &ctx).qult;
        assert!(qlim_val > 0.0, "Qlim Terzaghi: {}", qlim_val);
    }


    #[test]
    fn test_validazione_csharp_terzaghi_25gradi() {
        use std::f64::consts::PI;
    
        // Valori di riferimento da CALIFFO 2.4.0.0 C# per Val-TRZ_1a_DR.clf
        let fi = 25.0 * PI / 180.0;
        let nc_ref = 25.135;
        let nq_ref = 12.720;
        let ny_ref = 10.280;

        let nc_val = math_engine::Nc(fi, constants::TERZAGHI);
        let nq_val = math_engine::Nq(fi, constants::TERZAGHI);
        let ctx = math_engine::CalcContext::default();
        let ny_res = math_engine::Ny(fi, constants::TERZAGHI, constants::STANDARD, &ctx);

        // Tolleranza di 0.001 (3 decimali) per validazione scientifica
        assert!(
            (nc_val - nc_ref).abs() < 0.001,
            "Nc: Rust={}, C#={}", nc_val, nc_ref
        );
        assert!(
            (nq_val - nq_ref).abs() < 0.001,
            "Nq: Rust={}, C#={}", nq_val, nq_ref
        );
        assert!(
            (ny_res.value - ny_ref).abs() < 0.001,
            "Ny: Rust={}, C#={}", ny_res.value, ny_ref
        );
        assert!(ny_res.warnings.is_empty());
    }

    #[test]
    fn test_qlim_terzaghi_nastriforme() {
        let ctx = math_engine::CalcContext::default();
        let mut inp = models::QLimiteInput::default();
    
        inp.teoria = constants::TERZAGHI;
        inp.ennegamma = constants::STANDARD;
        inp.punz = false;
        inp.sisma = 0;
    
        // Val-TRZ_1a_DR.clf (unità interne C#: cm, daN, daN/cm²)
        inp.Bv = 120.0;
        inp.Lv = 10000.0;
        inp.Be = 120.0;
        inp.Le = 10000.0;
        inp.D = 120.0;
    
        inp.fi = 25.0 * PI / 180.0;
        inp.C = 0.2;
        inp.gamma2 = 0.0018;
        inp.q = 0.0018 * 120.0;
        inp.N = 0.0;
        inp.Vx = 0.0;
        inp.Vy = 0.0;
        inp.Mx = 0.0;
        inp.My = 0.0;

        let qlim_val = math_engine::Qlim(&inp, &ctx).qult;
    
        // qult atteso: 888.48 kPa = 8.8848 daN/cm²
        let qult_ref = 8.8848;
    
        assert!(
            (qlim_val - qult_ref).abs() < 0.01,
            "qult: Rust={} daN/cm², C#=8.8848 daN/cm²",
            qlim_val
        );
    }

    #[test]
    fn test_pipeline_end_to_end_val_trz_1a_dr() {
        use crate::models::CaliffoProject;
        use std::path::Path;
        
        // Carica il file .clf di validazione
        let path = Path::new("Esempi validazione/Val-TRZ_1a_DR.clf");
        if !path.exists() {
            println!("File di test non trovato, skip del test");
            println!("Copia Val-TRZ_1a_DR.clf nella cartella 'Esempi validazione/'");
            return;
        }
        
        let project = CaliffoProject::load(path).expect("Errore caricamento file .clf");
        let mut warnings = Vec::new();
        
        // Prepara l'input con la pipeline completa (Riempi_input)
        let inp = math_engine::riempi_input(
            &project.gf,
            &project.soll_st,
            0, // prima combinazione (numsoll = 0)
            project.gf.teoria,
            &project.m,
            &mut warnings,
        );
        
        // Calcola Qlim con il motore Rust
        let ctx = math_engine::CalcContext::default();
        let qlim = math_engine::Qlim(&inp, &ctx).qult;
        
        // Valori di riferimento da CALIFFO 2.4.0.0 C# per Val-TRZ_1a_DR.clf
        // (fondazione nastriforme, Terzaghi, drenata, fi=25°, c=0.2 daN/cm², γ=0.0018 daN/cm³)
        // qult atteso: 888.48 kPa = 8.8848 daN/cm² (unità interne C#)
        let qult_ref = 8.8848;
        
        println!("=== Test Pipeline End-to-End ===");
        println!("File: Val-TRZ_1a_DR.clf");
        println!("Teoria: Terzaghi (drenata)");
        println!("Bfond={} cm, Lfond={} cm, Hfond={} cm", project.gf.Bfond, project.gf.Lfond, project.gf.Hfond);
        println!("gamman[0]={} daN/cm³, fi[0]={}°, c[0]={} daN/cm²", 
                project.gf.str.gamman[0], project.gf.str.fi[0], project.gf.str.C[0]);
        println!("qult calcolato (Rust): {} daN/cm²", qlim);
        println!("qult atteso (C#):      {} daN/cm²", qult_ref);
        println!("Differenza:            {} daN/cm²", (qlim - qult_ref).abs());
        if !warnings.is_empty() {
            println!("Warnings (magagne):");
            for w in &warnings {
                println!("  - {}", w);
            }
        }
        
        // Tolleranza: 0.1 daN/cm² (circa 10 kPa, ~1% del valore)
        assert!(
            (qlim - qult_ref).abs() < 0.1,
            "qult: Rust={} daN/cm², C#={} daN/cm², diff={}",
            qlim, qult_ref, (qlim - qult_ref).abs()
        );
        
        // Verifica anche i fattori Nc, Nq, Ny
        let fi = 25.0 * std::f64::consts::PI / 180.0;
        let nc = math_engine::Nc(fi, constants::TERZAGHI);
        let nq = math_engine::Nq(fi, constants::TERZAGHI);
        let ny_res = math_engine::Ny(fi, constants::TERZAGHI, constants::STANDARD, &ctx);
        
        println!("\nFattori capacità portante:");
        println!("Nc = {} (atteso: 25.135)", nc);
        println!("Nq = {} (atteso: 12.720)", nq);
        println!("Ny = {} (atteso: 10.280)", ny_res.value);
        
        assert!((nc - 25.135).abs() < 0.001, "Nc: {} vs 25.135", nc);
        assert!((nq - 12.720).abs() < 0.001, "Nq: {} vs 12.720", nq);
        assert!((ny_res.value - 10.280).abs() < 0.001, "Ny: {} vs 10.280", ny_res.value);
    }


    #[test]
    fn test_validazione_bowles_das_sobhan_ex11_1() {
        // Das & Sobhan (2018), Example 11.1 (pp. 395-396):
        // B = 1.0 m = 100 cm, L = 1.0 m = 100 cm, Df = 1.0 m = 100 cm
        // H = 5.0 m = 500 cm, q = 200 kPa = 2.0 daN/cm^2, Es = 8400 kPa = 84.0 daN/cm^2, v = 0.3
        let (b, l, df, h) = (100.0, 100.0, 100.0, 500.0);
        let (q, es, v) = (2.0, 84.0, 0.3);

        // Centro: somma di 4 quadranti B/2 x L/2 = 50 x 50 cm
        let wc_flex_cm = 4.0 * math_engine::CedimentoBowlesConIf(b * 0.5, l * 0.5, b, l, h, q, es, v, df);
        let wc_rig_cm = 0.93 * wc_flex_cm;
        // Spigolo: 1 rettangolo B x L = 100 x 100 cm
        let wv_flex_cm = math_engine::CedimentoBowles(b, l, h, q, es, v, df);

        assert!((wc_flex_cm * 10.0 - 14.278).abs() < 0.02, "wc_flex mm: {}", wc_flex_cm * 10.0);
        assert!((wc_rig_cm * 10.0 - 13.279).abs() < 0.02, "wc_rig mm: {}", wc_rig_cm * 10.0);
        assert!((wv_flex_cm * 10.0 - 6.402).abs() < 0.02, "wv_flex mm: {}", wv_flex_cm * 10.0);
    }

    #[test]
    fn test_validazione_mayne_poulos_das_sobhan_ex11_2() {
        // Das & Sobhan (2018), Example 11.2 (pp. 404-405):
        // B = 1.0 m = 100 cm, L = 1.5 m = 150 cm, Df = 1.0 m = 100 cm, t = 0.23 m = 23 cm
        // Ef = 15e6 kPa = 150000 daN/cm^2, q = 190 kPa = 1.90 daN/cm^2
        // h = 2.0 m = 200 cm, v = 0.3, E0 = 9000 kPa = 90 daN/cm^2, k = 500 kPa/m = 0.05 daN/cm^3
        let out = math_engine::MaynePoulos(
            100.0, 150.0, 100.0, 1.90, 90.0, 0.05, 0.3, 200.0, 2, 150_000.0, 23.0,
        );
        assert!((out.d_eq - 138.20).abs() < 0.2, "d_eq cm: {}", out.d_eq);
        assert!((out.i_g - 0.74).abs() < 0.02, "I_G: {}", out.i_g);
        assert!((out.i_f - 0.787).abs() < 0.005, "I_F: {}", out.i_f);
        assert!((out.i_e - 0.901).abs() < 0.005, "I_E: {}", out.i_e);
        assert!((out.w * 10.0 - 14.07).abs() < 0.2, "Se mm: {}", out.w * 10.0);
    }

    #[test]
    fn test_consolidazione_terzaghi_1d() {
        let u50 = ui::consolidazione::terzaghi_u_from_tv(0.197);
        let u90 = ui::consolidazione::terzaghi_u_from_tv(0.848);
        assert!((u50 - 0.50).abs() < 0.005, "U(0.197) = {}", u50);
        assert!((u90 - 0.90).abs() < 0.005, "U(0.848) = {}", u90);
        assert!((ui::consolidazione::terzaghi_tv_from_u(0.50) - 0.19635).abs() < 1e-4);
        assert!((ui::consolidazione::terzaghi_tv_from_u(0.90) - 0.848).abs() < 1e-3);
    }

    #[test]
    fn test_dxf_import_pianta_e_carichi() {
        let sample_dxf = concat!(
            "0\nSECTION\n2\nHEADER\n9\n$INSUNITS\n70\n6\n0\nENDSEC\n",
            "0\nSECTION\n2\nENTITIES\n",
            "0\nLWPOLYLINE\n8\nFONDAZIONE\n90\n4\n70\n1\n",
            "10\n-1.0\n20\n-1.5\n10\n1.0\n20\n-1.5\n10\n1.0\n20\n1.5\n10\n-1.0\n20\n1.5\n",
            "0\nLWPOLYLINE\n8\nADIACENTE\n90\n4\n70\n1\n",
            "10\n3.0\n20\n-1.0\n10\n4.0\n20\n-1.0\n10\n4.0\n20\n1.0\n10\n3.0\n20\n1.0\n",
            "0\nPOINT\n8\nPILASTRO\n10\n0.0\n20\n0.0\n0\nENDSEC\n0\nEOF\n"
        );
        let res = dxf_io::parse_dxf_str(sample_dxf);
        assert_eq!(res.polygons.len(), 2);
        assert_eq!(res.points.len(), 1);
        assert!((res.scale_to_cm() - 100.0).abs() < 1e-6);
        assert!((res.polygons[0].area() - 6.0).abs() < 1e-6);
        assert!((res.polygons[1].area() - 2.0).abs() < 1e-6);
    }
}
