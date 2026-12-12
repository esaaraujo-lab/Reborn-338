//! Live PA — performance ao vivo com duas instâncias completas do
//! Reborn em skin Clássica, uma de cada lado, sincronizadas, com MIDI
//! por instrumento, MIDI Learn e tocar junto com os patterns. Sem
//! interface de DJ. A biblioteca é `orb-live-pa`; aqui fica a janela.
//! A rota web (`/live/`) entra por `web::start_live` e não promete
//! Web MIDI nem Rec.

pub mod app;
#[cfg(not(target_arch = "wasm32"))]
pub mod learn;

#[cfg(target_arch = "wasm32")]
pub mod web;
