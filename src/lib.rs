pub mod modulation;
pub mod output;

pub use modulation::{
    modulate_2fsk, modulate_2fsk_bytes, modulate_4fsk, modulate_4fsk_bytes, FskConfig, FskMode,
};
pub use output::{write_iq_raw_f32, write_iq_wav};

#[cfg(feature = "wasm")]
use wasm_bindgen::prelude::*;

#[cfg(feature = "wasm")]
#[wasm_bindgen]
pub fn modulate_2fsk_wasm(
    bits: &[u8],
    baud_rate: f32,
    freq_deviation: f32,
    sample_rate: u32,
) -> Vec<f32> {
    let config = FskConfig {
        baud_rate,
        sample_rate,
        freq_deviation_hz: freq_deviation,
        mode: FskMode::Fsk2,
        center_freq_hz: 0.0,
    };
    let iq = modulate_2fsk(bits, &config);
    let mut out = Vec::with_capacity(iq.len() * 2);
    for (i, q) in iq {
        out.push(i);
        out.push(q);
    }
    out
}
