use clap::{Parser, ValueEnum};
use fsk_modulator::{modulate_2fsk, modulate_2fsk_bytes, modulate_4fsk, modulate_4fsk_bytes, write_iq_raw_f32, write_iq_wav, FskConfig, FskMode};
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, ValueEnum)]
enum CliFskMode {
    Fsk2,
    Fsk4,
}

#[derive(Parser, Debug)]
#[command(
    name = "fsk-cli",
    version = "0.1.0",
    about = "Digital FSK and CPFSK I/Q baseband modulator for SDR"
)]
struct Args {
    #[arg(short = 'm', long = "mode", value_enum, default_value = "fsk2")]
    mode: CliFskMode,

    #[arg(short = 'b', long = "baud", default_value_t = 1200.0)]
    baud_rate: f32,

    #[arg(short = 'd', long = "dev", default_value_t = 1000.0)]
    freq_deviation: f32,

    #[arg(short = 'r', long = "rate", default_value_t = 48000)]
    sample_rate: u32,

    #[arg(long = "if-freq", default_value_t = 0.0)]
    center_freq_hz: f32,

    #[arg(short = 't', long = "text")]
    text_data: Option<String>,

    #[arg(long = "hex")]
    hex_data: Option<String>,

    #[arg(short = 'o', long = "output")]
    output: PathBuf,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();
    let mode = match args.mode {
        CliFskMode::Fsk2 => FskMode::Fsk2,
        CliFskMode::Fsk4 => FskMode::Fsk4,
    };

    let config = FskConfig {
        baud_rate: args.baud_rate,
        sample_rate: args.sample_rate,
        freq_deviation_hz: args.freq_deviation,
        mode,
        center_freq_hz: args.center_freq_hz,
    };

    let iq = if let Some(hex) = args.hex_data {
        let clean = hex.trim_start_matches("0x").replace(" ", "");
        let bytes: Vec<u8> = (0..clean.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&clean[i..i + 2], 16).unwrap_or(0))
            .collect();
        match mode {
            FskMode::Fsk2 => modulate_2fsk_bytes(&bytes, &config),
            FskMode::Fsk4 => modulate_4fsk_bytes(&bytes, &config),
        }
    } else if let Some(txt) = args.text_data {
        match mode {
            FskMode::Fsk2 => modulate_2fsk_bytes(txt.as_bytes(), &config),
            FskMode::Fsk4 => modulate_4fsk_bytes(txt.as_bytes(), &config),
        }
    } else {
        let bits = vec![1, 0, 1, 0, 1, 0, 1, 0];
        match mode {
            FskMode::Fsk2 => modulate_2fsk(&bits, &config),
            FskMode::Fsk4 => modulate_4fsk(&bits, &config),
        }
    };

    if args.output.extension().map_or(false, |ext| ext == "wav") {
        write_iq_wav(&args.output, &iq, args.sample_rate)?;
    } else {
        write_iq_raw_f32(&args.output, &iq)?;
    }
    println!("Wrote {} FSK IQ samples to {:?}", iq.len(), args.output);

    Ok(())
}
