# r4d-Califfo

Traduzione in Rust del software geotecnico CALIFFO per il calcolo della capacità portante delle fondazioni superficiali.

## Struttura del progetto

- `src/constants.rs` - Costanti (terraggi, teorie, ecc.)
- `src/models.rs` - Strutture dati (Geometria, Sollecitazioni, ecc.)
- `src/clf_io.rs` - Lettura/scrittura file .clf
- `src/math_engine.rs` - Motore matematico (da implementare)
- `tests/clf_test.rs` - Test di validazione con file .clf originali

## Come usare

```bash
cargo build
cargo test