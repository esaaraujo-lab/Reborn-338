//! DW-303 circuit-modeled TB-303 voice (mo0kid, GPL-3.0), vendored and
//! adapted as Reborn 338's main 303 engine. See `docs/dw303.md` for the
//! credit, the modifications and the engine-selection rules. The ReBirth
//! engine stays selectable for corpus/compatibility renders.

pub mod env;
pub mod osc;
pub mod vcf;
pub mod voice;

pub use voice::{Knobs, Voice, VoiceInput, decimator_latency_samples};
