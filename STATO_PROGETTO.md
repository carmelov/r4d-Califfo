# STATO_PROGETTO.md — Riepilogo architettura e avanzamento r4d-Califfo

> Finestra di contesto condivisa. Aggiornato al 22/11/2026.
> Principio guida del porting: **fedeltà 1:1 al C# CALIFFO 1.7.0.0** (numeri, layout, unità).
> Regola d'oro: **mai inventare** — leggere il sorgente C# reale prima di scrivere codice Rust.

---

## 1. Architettura
Riscrittura in Rust (egui/eframe) dell'app geotecnica **CALIFFO 1.7.0.0** (C#/WinForms + Syncfusion Grid).

| File Rust | Ruolo | Controparte C# |
|---|---|---|
| `src/main.rs` | entry point, `NativeOptions`, titolo finestra | `Program.cs` + `FrmMain` ctor |
| `src/lib.rs` | moduli + test default vs `Azzera_dati()` | — |
| `src/models.rs` | struct dati (`Geometria`, `Sollecitazioni`, `QLimiteInput`, `ParametriR`…) | `GlobalMembers.cs` (dati) + `CaliffoPrinc_h.cs` |
| `src/math_engine.rs` | motore di calcolo (`Qlim`, `calcola_rscorrimento`, `riempi_input`, Nc/Nq/Ny, fattori…) | `GlobalMembers.cs` (metodi) |
| `src/constants.rs` | costanti teorie/criteri | `DefineConstants.cs` |
| `src/clf_io.rs` | I/O file `.clf` (con "bug storico" virgola iniziale) | `File_apri()`/`File_salva()` in `CaliffoPrinc.cs` |
| `src/ui/app.rs` | UI completa (`CaliffoApp`, pannelli, sezioni, dialog) | `CaliffoPrinc.cs` + `.Designer.cs` |

## 2. Crates (Cargo.toml)
- **`egui = "0.30"`** / **`eframe = "0.30"`** — GUI immediate mode.
  - **Perché 0.30 e non 0.37**: la 0.30 è la prima che ha il **testo ruotato** (`TextShape.angle`, `Galley`), indispensabile per l'etichetta verticale dell'altezza fondazione nella sezione. La 0.37 imporrebbe la migrazione `Frame::none()`→builder e `App::update`→`App::ui`, senza dare nulla di utile ora. Migrazione a 0.37 = commit isolato a fine progetto.
- **`rfd = "0.14"`** — file dialog nativi (indipendente da egui, nessun conflitto).
- **`egui_extras`**: **RIMOSSO** — non serve (i bordi sottili si fanno con `Grid`+`Frame`, non servono tratteggi).

## 3. Convenzioni di naming
- Struct/enum: `PascalCase`; **campi**: `PascalCase` (via `#![allow(non_snake_case)]`) per mapping 1:1 col C#.
- Funzioni/metodi: `snake_case` (ma nomi variabili locali vicini al C#: `fattCst`, `inp_N`…).
- Costanti: `UPPER_SNAKE_CASE` (da `DefineConstants.cs`).
- **Unità interne = C#**: cm, daN, daN/cm², daN/cm³. Conversioni kN/kPa/m **solo** in UI (`*0.01`, `/100.0`, `*100.0`). La dialog Carichi salva in **daN** (kN×100), coerente con `riempi_input` (che NON moltiplica).

## 4. Regole di metodo (lezioni emerse — NON ripetere gli errori)
1. **Leggere il C# prima di scrivere.** Molti bug (sezione troppo alta, combobox nel posto sbagliato, larghezze hardcodate) venivano da layout "inventati".
2. **Font C# = `Microsoft Sans Serif 8.25F`** → in egui usare `FontId::proportional(11.0)` per far stare "120,00"/"50000,00" in 74px senza troncare.
3. **Colonne rigide**: `DefaultColWidth=74`, colonna 0 = `GridColWidth(0,34)`. In egui: `add_sized([w,16.0])` per cella, **niente** `min/max_col_width` uniforme sul Grid (sfora il contenitore → Dr tagliata).
4. **Compensare `inner_margin` del `Frame`**: un `Frame` con `inner_margin(M)` attorno a `add_sized([w])` occupa `w+2M`. Per allineare due Grid, usare `add_sized([w − 2M])` dentro il Frame.
5. **Layout a 2 colonne** nei Risultati: rapporto **0.72/0.28** (= `OutputTab` 249/343 nel C#), non colonna singola (causa scroll).
6. **Simbolo soglia `<`/`>` condizionale** (C# righe 14131-33): `if fs < soglia {"<"} else {">"}`; `infinito` ⇒ `>`.
7. **Virgola decimale** ovunque (helper `it2`/`it3`), come il C# italiano.
8. **`assert` in ogni patch Python** con messaggio esplicito; se fallisce, NON scrivere.
9. **Invarianti motore da ricontrollare dopo ogni fix UI**: `qult=709,69` / `Qult=1419,39` / `R scorr=32,00` / `Nc 25,135` / `Nq 12,720` / `Ny 10,280` / `B' 1,00` / `L' 2,00` / `q' 9,00` / `d>1.0: SI`.

## 5. Stato traduzione: Rust vs C#

| Area C# | Rust | Stato | Note |
|---|---|---|---|
| `CaliffoPrinc.cs` UI principale | `app.rs` | 🟢 **Completato** | Layout, box colorati, combobox, status bar, virgola. |
| `GlobalMembers.cs` dati | `models.rs` | 🟢 **Completato** | default = `Azzera_dati()`. |
| `GlobalMembers.cs` calcolo | `math_engine.rs` | 🟢 **Completato (core)** | Qlim, Rscorr, fattori, proiezione; unità daN/kN validate. |
| `DefineConstants.cs` | `constants.rs` | 🟢 **Completato** | |
| I/O `.clf` | `clf_io.rs` | 🟡 **Parziale** | da validare con file reali complessi. |
| `Carichi.cs` dialog | `app.rs::carichi_window` | 🟡 **Parziale** | tabella N/Vx/Vy/Mx/My + Attiva OK; **mancano** radio Approccio/Assi, Mx↔My, Vx↔Vy, Incolla, OK/Annulla. |
| Risultati (tabella+colonna dx) | `app.rs::results_panel` | 🟢 **Completato** | 2 colonne, fs qult+scorr con soglie C#, dimensioni efficaci verdi, Avvisi. |
| Sezione `TerrenoTab`+`TerCalcTab` | `soil_panel`+`strato_eq_panel` | 🟢 **Completato (Batch 2 pt.1)** | header beige, col 0 stretta compensata, allineamento verticale OK, Dr intera. |
| `SupRottura.cs` / disegno superficie rottura | `draw_sezione` | 🔴 **Da fare (Batch 2 pt.2)** | manca tratteggio + linee influenza. |
| `UnitaMisura.cs` | — | 🔴 **Da fare** | finestra unità/decimali. |
| `Cedimenti*.cs`, `Confronto.cs`, `PoliTorri.cs`, `Stampa.cs` | — | 🔴 **Da fare** | moduli secondari. |

## 6. Warning residui (stato onesto)
- `unused_assignments: prof` (`math_engine.rs:2390`): **non è un bug di calcolo** (i numeri sono giusti); è accumulo profondità non riletto dopo il ciclo `varmultB`. Da verificare nel C# se codice morto o se serve, poi `#[allow]` o rimozione. Task separato.
- `block v0.1.6 future-incompat`: dipendenza transitiva di eframe, innocua, non nostra.

## 7. Prossimi passi (priorità)
1. **Batch 2 pt.2 — Superficie di rottura nella Sezione**: leggere `Generica.cs`/`SupRottura.cs` (DashStyle/DrawCurve/Pen) e replicare tratteggio + linee di influenza in `draw_sezione`.
2. **Dialog Carichi fedele** (`Carichi.cs`/`.Designer.cs`): radio Approccio 1-CC1/CC2/Approccio 2, radio Assi X-Y/L-B, pulsanti Mx↔My / Vx↔Vy / Incolla, OK/Annulla → collegati a `soll_st.approccio`/`visXYLB`.
3. **Minimo F.S. qult tra tutte le combinazioni** (loop `numsoll`, C# `14420-14440`) → sostituisce il testo fisso "Comb. 1 - Statica".
4. **Finestra "Avvisi" funzionante** (pulsante 🔔 → popup con `self.warnings`).
5. **Validazione I/O `.clf`** reali (tutti i campi, bug virgola).
6. **`UnitaMisura.cs`** modale (kN/kPa/m + decimali) → collega formatter/parse a `unita[]`.
7. **Punzonamento** Terzaghi/Vesic/Vesic-rigid con `lr`/`lr_crit` (leggere funzioni `Ir`/`Ir_crit` C#).
8. Pulizia `prof` (punto 6) + eventuale migrazione 0.37 a fine progetto.

---
*Metodo: lettura diretta del sorgente C# prima di ogni modifica Rust. Zero invenzioni.*
