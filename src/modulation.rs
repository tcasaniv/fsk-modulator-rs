use std::f32::consts::PI;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FskMode {
    /// 2-FSK (Binary FSK, Mark = +df, Space = -df)
    Fsk2,
    /// 4-FSK (Dibits: 00 -> -3df, 01 -> -df, 11 -> +df, 10 -> +3df)
    Fsk4,
}

#[derive(Debug, Clone)]
pub struct FskConfig {
    pub baud_rate: f32,
    pub sample_rate: u32,
    pub freq_deviation_hz: f32, // Desviación delta_f en Hz
    pub mode: FskMode,
    pub center_freq_hz: f32,    // Frecuencia portadora IF (0.0 = banda base)
}

impl Default for FskConfig {
    fn default() -> Self {
        Self {
            baud_rate: 1200.0,
            sample_rate: 48000,
            freq_deviation_hz: 1000.0,
            mode: FskMode::Fsk2,
            center_freq_hz: 0.0,
        }
    }
}

/// Modula un tren de bits en 2-FSK con fase continua (CPFSK)
pub fn modulate_2fsk(bits: &[u8], config: &FskConfig) -> Vec<(f32, f32)> {
    let samples_per_symbol = ((config.sample_rate as f32) / config.baud_rate).round().max(1.0) as usize;
    let total_samples = bits.len() * samples_per_symbol;
    let mut iq = Vec::with_capacity(total_samples);

    let two_pi_over_fs = 2.0 * PI / (config.sample_rate as f32);
    let mut phase = 0.0f32;

    for &b in bits {
        // Bit 1 = Mark (+df), Bit 0 = Space (-df)
        let f_inst = config.center_freq_hz + if b != 0 { config.freq_deviation_hz } else { -config.freq_deviation_hz };
        let phase_step = f_inst * two_pi_over_fs;

        for _ in 0..samples_per_symbol {
            phase += phase_step;
            if phase > PI {
                phase -= 2.0 * PI;
            } else if phase < -PI {
                phase += 2.0 * PI;
            }
            iq.push((phase.cos(), phase.sin()));
        }
    }
    iq
}

pub fn modulate_2fsk_bytes(bytes: &[u8], config: &FskConfig) -> Vec<(f32, f32)> {
    let mut bits = Vec::with_capacity(bytes.len() * 8);
    for &byte in bytes {
        for bit_idx in (0..8).rev() {
            bits.push((byte >> bit_idx) & 1);
        }
    }
    modulate_2fsk(&bits, config)
}

/// Modula en 4-FSK con codificación Gray y fase continua
pub fn modulate_4fsk(bits: &[u8], config: &FskConfig) -> Vec<(f32, f32)> {
    let samples_per_symbol = ((config.sample_rate as f32) / config.baud_rate).round().max(1.0) as usize;
    let num_symbols = (bits.len() + 1) / 2;
    let mut iq = Vec::with_capacity(num_symbols * samples_per_symbol);

    let two_pi_over_fs = 2.0 * PI / (config.sample_rate as f32);
    let mut phase = 0.0f32;

    for chunk in bits.chunks(2) {
        let dibit = if chunk.len() == 2 {
            (chunk[0] << 1) | chunk[1]
        } else {
            chunk[0] << 1
        };

        // Mapeo Gray estándar 4-FSK:
        // 01 -> +3 df, 00 -> +1 df, 10 -> -1 df, 11 -> -3 df
        let mult = match dibit {
            0b01 => 3.0,
            0b00 => 1.0,
            0b10 => -1.0,
            _ => -3.0,
        };

        let f_inst = config.center_freq_hz + mult * (config.freq_deviation_hz / 3.0);
        let phase_step = f_inst * two_pi_over_fs;

        for _ in 0..samples_per_symbol {
            phase += phase_step;
            if phase > PI {
                phase -= 2.0 * PI;
            } else if phase < -PI {
                phase += 2.0 * PI;
            }
            iq.push((phase.cos(), phase.sin()));
        }
    }
    iq
}

pub fn modulate_4fsk_bytes(bytes: &[u8], config: &FskConfig) -> Vec<(f32, f32)> {
    let mut bits = Vec::with_capacity(bytes.len() * 8);
    for &byte in bytes {
        for bit_idx in (0..8).rev() {
            bits.push((byte >> bit_idx) & 1);
        }
    }
    modulate_4fsk(&bits, config)
}
