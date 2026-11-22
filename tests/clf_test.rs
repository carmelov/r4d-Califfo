// tests/clf_test.rs
use r4d_califfo::models::CaliffoProject;
use std::path::Path;

#[test]
fn test_caricamento_file_clf() {
    let path = Path::new("Esempi validazione/Val-TRZ_1a_DR.clf");
    
    if path.exists() {
        match CaliffoProject::load(path) {
            Ok(project) => {
                println!("File caricato con successo!");
                println!("Teoria: {}", project.gf.teoria);
                println!("Bfond: {:.6}", project.gf.Bfond);
                println!("Lfond: {:.6}", project.gf.Lfond);
                println!("Hfond: {:.6}", project.gf.Hfond);
                println!("Nstrati: {}", project.gf.str.nstrati);
                println!("Strato 1 - gamman: {:.6}", project.gf.str.gamman[0]);
                println!("Strato 1 - fi: {:.6}", project.gf.str.fi[0]);
                
                assert!(project.gf.Bfond > 0.0);
                assert!(project.gf.Lfond > 0.0);
            }
            Err(e) => {
                panic!("Errore nel caricamento del file: {}", e);
            }
        }
    } else {
        println!("File di test non trovato, skip del test");
        println!("Copia i file .clf nella cartella 'Esempi validazione/'");
    }
}

#[test]
fn test_scrittura_e_lettura() {
    let mut project = CaliffoProject::default();
    project.gf.Bfond = 1.5;
    project.gf.Lfond = 2.5;
    project.gf.Hfond = 0.8;
    project.gf.str.nstrati = 2;
    project.gf.str.gamman[0] = 18.0;
    project.gf.str.fi[0] = 25.0;
    
    let path = Path::new("test_output.clf");
    
    project.save(path).expect("Errore in scrittura");
    
    let project_letto = CaliffoProject::load(path).expect("Errore in lettura");
    
    assert_eq!(project_letto.gf.Bfond, 1.5);
    assert_eq!(project_letto.gf.Lfond, 2.5);
    assert_eq!(project_letto.gf.Hfond, 0.8);
    assert_eq!(project_letto.gf.str.nstrati, 2);
    assert_eq!(project_letto.gf.str.gamman[0], 18.0);
    assert_eq!(project_letto.gf.str.fi[0], 25.0);
    
    std::fs::remove_file(path).ok();
}