//! Live PA — performance ao vivo com duas instâncias completas do
//! Reborn, uma de cada lado, em skin Clássica (Elton, 11/12/2026).
//! Sem interface de DJ: nada de Auto Mix, cue, EQ de deck, playlist ou
//! waveform. As duas instâncias tocam sincronizadas (mestre/escrava,
//! razão 0.5/1/2, entrada quantizada ao compasso), controladoras e
//! teclados MIDI atuam por instrumento pelo núcleo compartilhado
//! `orb_player::live` — o mesmo do standalone, pela regra de paridade —
//! e o MIDI Learn é funcional e persistente.
//!
//! Módulos: `performance` (as duas instâncias, áudio, sync, rig),
//! `instance` (modelo de instância e matemática do sync), `midi` (portas
//! com identidade + persistência versionada), `catalog` (catálogo
//! online com fallback Standard), `rec` (gravação neutra do mix,
//! nativa).

pub mod catalog;
pub mod instance;
pub mod midi;
pub mod performance;
#[cfg(not(target_arch = "wasm32"))]
pub mod rec;
