use eframe::egui;
use std::sync::mpsc::{self, Receiver};
use std::thread;

pub const CURRENT_VERSION: &str = "1.8.6.0";
const REPO_OWNER: &str = "carmelov";
const REPO_NAME: &str = "r4d-Califfo";

#[derive(Debug, Clone)]
pub struct ReleaseInfo {
    pub tag_name: String,
    pub version_clean: String,
    pub notes: String,
    pub html_url: String,
    pub asset_url: String,
    pub asset_name: String,
}

#[derive(Debug, Clone)]
pub enum UpdateStatus {
    Idle,
    Checking,
    UpToDate(String),
    Available(ReleaseInfo),
    Downloading,
    Error(String),
}

pub struct UpdaterState {
    pub show_dialog: bool,
    pub status: UpdateStatus,
    rx: Option<Receiver<Result<Option<ReleaseInfo>, String>>>,
    install_rx: Option<Receiver<Result<String, String>>>,
}

impl Default for UpdaterState {
    fn default() -> Self {
        Self {
            show_dialog: false,
            status: UpdateStatus::Idle,
            rx: None,
            install_rx: None,
        }
    }
}

impl UpdaterState {
    pub fn check_for_updates(&mut self, open_dialog_immediately: bool) {
        if open_dialog_immediately {
            self.show_dialog = true;
        }
        self.status = UpdateStatus::Checking;
        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);
        thread::spawn(move || { let _ = tx.send(fetch_latest_release()); });
    }

    pub fn poll(&mut self) {
        if let Some(rx) = &self.rx {
            if let Ok(result) = rx.try_recv() {
                self.rx = None;
                match result {
                    Ok(Some(info)) => {
                        self.status = UpdateStatus::Available(info);
                        self.show_dialog = true;
                    }
                    Ok(None) => self.status = UpdateStatus::UpToDate(CURRENT_VERSION.to_string()),
                    Err(e) => self.status = UpdateStatus::Error(e),
                }
            }
        }
        if let Some(irx) = &self.install_rx {
            if let Ok(res) = irx.try_recv() {
                self.install_rx = None;
                match res {
                    Ok(_) => std::process::exit(0),
                    Err(e) => self.status = UpdateStatus::Error(e),
                }
            }
        }
    }

    pub fn start_download_and_install(&mut self, info: ReleaseInfo) {
        self.status = UpdateStatus::Downloading;
        let (tx, rx) = mpsc::channel();
        self.install_rx = Some(rx);
        thread::spawn(move || { let _ = tx.send(perform_download_and_replace(&info)); });
    }
}

fn parse_ver_tuple(v: &str) -> Vec<u32> {
    v.trim_start_matches(['v', 'V', ' '])
        .split('.')
        .filter_map(|p| p.parse::<u32>().ok())
        .collect()
}

fn is_newer_version(remote: &str, local: &str) -> bool {
    let mut r = parse_ver_tuple(remote);
    let mut l = parse_ver_tuple(local);
    let len = r.len().max(l.len());
    r.resize(len, 0);
    l.resize(len, 0);
    r > l
}

fn extract_json_field(json: &str, key: &str) -> Option<String> {
    let needle = format!("\"{}\":", key);
    let idx = json.find(&needle)?;
    let rest = json[idx + needle.len()..].trim_start();
    if !rest.starts_with('"') { return None; }
    let mut out = String::new();
    let mut chars = rest[1..].chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            if let Some(esc) = chars.next() {
                match esc {
                    'n' => out.push('\n'),
                    'r' => {}
                    't' => out.push('\t'),
                    '"' => out.push('"'),
                    '\\' => out.push('\\'),
                    other => out.push(other),
                }
            }
        } else if c == '"' {
            return Some(out);
        } else {
            out.push(c);
        }
    }
    None
}

fn fetch_latest_release() -> Result<Option<ReleaseInfo>, String> {
    let api_url = format!("{}{}/repos/{}/{}/releases/latest", "https://", ["api", "github", "com"].join("."), REPO_OWNER, REPO_NAME);
    let output = std::process::Command::new("curl")
        .args(["-fsSL", "-H", "User-Agent: CALIFFO-Updater", "-H", "Accept: application/vnd.github+json", "--connect-timeout", "8", &api_url])
        .output()
        .map_err(|e| format!("Impossibile avviare curl: {}", e))?;

    if !output.status.success() {
        return Err("Nessuna release trovata o connessione assente.".to_string());
    }
    let body = String::from_utf8_lossy(&output.stdout);
    let tag = extract_json_field(&body, "tag_name").ok_or("Risposta GitHub non valida.")?;
    let ver_clean = tag.trim_start_matches(['v', 'V']).to_string();
    if !is_newer_version(&ver_clean, CURRENT_VERSION) {
        return Ok(None);
    }

    let notes = extract_json_field(&body, "body").unwrap_or_default();
    let html_url = extract_json_field(&body, "html_url")
        .unwrap_or_else(|| format!("https://github.com{}/{}/releases", REPO_OWNER, REPO_NAME));
    let target_suffix = if cfg!(target_os = "macos") { "-macOS.zip" } else { "-Windows.zip" };

    let mut asset_url = String::new();
    let mut asset_name = String::new();
    for line in body.split(',') {
        if line.contains("browser_download_url") && line.contains(target_suffix) {
            if let Some(u) = extract_json_field(line, "browser_download_url") {
                asset_name = u.rsplit('/').next().unwrap_or("CALIFFO-update.zip").to_string();
                asset_url = u;
                break;
            }
        }
    }

    Ok(Some(ReleaseInfo { tag_name: tag, version_clean: ver_clean, notes, html_url, asset_url, asset_name }))
}

fn perform_download_and_replace(info: &ReleaseInfo) -> Result<String, String> {
    if info.asset_url.is_empty() {
        if cfg!(target_os = "macos") {
            let _ = std::process::Command::new("open").arg(&info.html_url).spawn();
        } else {
            let _ = std::process::Command::new("cmd").args(["/C", "start", "", &info.html_url]).spawn();
        }
        return Ok("Aperto browser".to_string());
    }

    let tmp_dir = std::env::temp_dir().join("califfo_updater");
    let _ = std::fs::remove_dir_all(&tmp_dir);
    std::fs::create_dir_all(&tmp_dir).map_err(|e| e.to_string())?;
    let zip_path = tmp_dir.join(&info.asset_name);

    let dl = std::process::Command::new("curl")
        .args(["-fL", "-o", zip_path.to_str().unwrap_or(""), &info.asset_url])
        .status()
        .map_err(|e| format!("Errore download: {}", e))?;
    if !dl.success() { return Err("Download aggiornamento non riuscito.".to_string()); }

    let exe_path = std::env::current_exe().map_err(|e| e.to_string())?;

    #[cfg(target_os = "windows")]
    {
        let extract_dir = tmp_dir.join("extracted");
        let _ = std::fs::create_dir_all(&extract_dir);
        let ps_cmd = format!("Expand-Archive -LiteralPath '{}' -DestinationPath '{}' -Force", zip_path.display(), extract_dir.display());
        let st = std::process::Command::new("powershell").args(["-NoProfile", "-Command", &ps_cmd]).status().map_err(|e| e.to_string())?;
        if !st.success() { return Err("Estrazione ZIP non riuscita.".to_string()); }

        let install_dir = exe_path.parent().ok_or("Cartella installazione non trovata")?;
        let bat_path = tmp_dir.join("apply_update.bat");
        let bat_content = format!(
            "@echo off\r\ntimeout /t 2 /nobreak >nul\r\n\
             del /q \"{install}\\*.dll\" 2>nul\r\ndel /q \"{install}\\*.hlp\" 2>nul\r\n\
             del /q \"{install}\\*.chm\" 2>nul\r\ndel /q \"{install}\\*.cnt\" 2>nul\r\n\
             del /q \"{install}\\Lng_*.clx\" 2>nul\r\ndel /q \"{install}\\CLF-*.clx\" 2>nul\r\n\
             for /d %%D in (\"{extract}\\*\") do (xcopy \"%%D\\*\" \"{install}\\\" /E /Y /I /Q >nul)\r\n\
             if exist \"{extract}\\CALIFFO.exe\" xcopy \"{extract}\\*\" \"{install}\\\" /E /Y /I /Q >nul\r\n\
             start \"\" \"{install}\\CALIFFO.exe\"\r\ndel \"%~f0\" & exit\r\n",
            install = install_dir.display(), extract = extract_dir.display()
        );
        std::fs::write(&bat_path, bat_content).map_err(|e| e.to_string())?;
        std::process::Command::new("cmd").args(["/C", "start", "/min", "", bat_path.to_str().unwrap_or("")]).spawn().map_err(|e| e.to_string())?;
    }

    #[cfg(target_os = "macos")]
    {
        let extract_dir = tmp_dir.join("extracted");
        let _ = std::fs::create_dir_all(&extract_dir);
        let st = std::process::Command::new("ditto").args(["-x", "-k", zip_path.to_str().unwrap_or(""), extract_dir.to_str().unwrap_or("")]).status().map_err(|e| e.to_string())?;
        if !st.success() { return Err("Estrazione ZIP macOS non riuscita.".to_string()); }

        if let Some(app_bundle) = exe_path.parent().and_then(|p| p.parent()).and_then(|p| p.parent()) {
            if app_bundle.extension().and_then(|e| e.to_str()) == Some("app") {
                let sh_path = tmp_dir.join("apply_update.sh");
                let sh_content = format!(
                    "#!/bin/bash\nsleep 1\nNEW_APP=$(find \"{extract}\" -maxdepth 3 -name \"CALIFFO.app\" | head -n 1)\nif [ -n \"$NEW_APP\" ]; then\n  rm -rf \"{target}\"\n  ditto \"$NEW_APP\" \"{target}\"\n  open \"{target}\"\nfi\n",
                    extract = extract_dir.display(), target = app_bundle.display()
                );
                std::fs::write(&sh_path, sh_content).map_err(|e| e.to_string())?;
                std::process::Command::new("sh").arg(&sh_path).spawn().map_err(|e| e.to_string())?;
            }
        }
    }
    Ok("Aggiornamento avviato".to_string())
}

pub fn show_updater_dialog(ctx: &egui::Context, state: &mut UpdaterState) {
    if !state.show_dialog { return; }
    let mut window_open = state.show_dialog;
    let mut close_clicked = false;
    let win_frame = egui::Frame::window(&ctx.style()).fill(egui::Color32::from_rgb(240, 240, 240)).stroke(egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(120, 120, 120)));

    egui::Window::new("Aggiornamento CALIFFO").open(&mut window_open).frame(win_frame).collapsible(false).resizable(false).movable(true).constrain(true).default_pos([340.0, 220.0]).default_size([460.0, 240.0]).show(ctx, |ui| {
        ui.add_space(6.0);
        ui.label(egui::RichText::new(format!("Versione installata: {}", CURRENT_VERSION)).strong().color(egui::Color32::BLACK));
        ui.separator();
        match state.status.clone() {
            UpdateStatus::Idle | UpdateStatus::Checking => { ui.horizontal(|ui| { ui.spinner(); ui.label("Ricerca aggiornamenti su GitHub in corso..."); }); }
            UpdateStatus::UpToDate(v) => { ui.label(egui::RichText::new(format!("✅ CALIFFO {} è già aggiornato all'ultima versione disponibile.", v)).color(egui::Color32::from_rgb(0, 120, 0))); }
            UpdateStatus::Available(info) => {
                ui.label(egui::RichText::new(format!("🎉 Nuova versione disponibile: {}", info.version_clean)).strong().size(14.0).color(egui::Color32::from_rgb(0, 70, 160)));
                ui.add_space(4.0);
                if !info.notes.trim().is_empty() { egui::ScrollArea::vertical().max_height(100.0).show(ui, |ui| { ui.label(egui::RichText::new(info.notes.trim()).size(12.0)); }); }
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui.add_sized([180.0, 26.0], egui::Button::new("Scarica e installa ora")).clicked() { state.start_download_and_install(info); }
                    if ui.add_sized([90.0, 26.0], egui::Button::new("Più tardi")).clicked() { close_clicked = true; }
                });
            }
            UpdateStatus::Downloading => { ui.horizontal(|ui| { ui.spinner(); ui.label("Download e installazione in corso...\nL'applicazione si riavvierà automaticamente."); }); }
            UpdateStatus::Error(err) => { ui.label(egui::RichText::new(format!("⚠ {}", err)).color(egui::Color32::from_rgb(170, 40, 0))); }
        }
        ui.add_space(10.0);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.add_sized([80.0, 24.0], egui::Button::new("Chiudi")).clicked() { close_clicked = true; }
        });
    });

    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) { close_clicked = true; }
    state.show_dialog = window_open && !close_clicked;
}
