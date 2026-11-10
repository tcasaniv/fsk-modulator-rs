# fsk-modulator

[![Crates.io](https://img.shields.io/crates/v/fsk-modulator.svg)](https://crates.io/crates/fsk-modulator)
[![Documentation](https://docs.rs/fsk-modulator/badge.svg)](https://docs.rs/fsk-modulator)
[![License: GPL-3.0](https://img.shields.io/badge/License-GPL--3.0-blue.svg)](LICENSE)

High-performance digital Frequency Shift Keying (FSK) and Continuous Phase FSK (CPFSK) baseband I/Q modulator in Rust for Software Defined Radio (SDR).

[Leer en Español](README_es.md)

## Features
- **Schemes:** Binary 2-FSK and 4-FSK with Gray coding.
- **Phase Continuity:** True CPFSK continuous phase accumulator for smooth spectral confinement without phase jumps.
- **Inputs:** Bit streams, ASCII strings, or hex sequences.
- **Outputs:** Constant envelope analytic $(I, Q)$ pairs, WAV I/Q, and raw float32 streams.
- **CLI Tool:** `fsk-cli` for generation directly from terminal.
- **WebAssembly:** Compatible with `wasm32-unknown-unknown`.

## CLI Usage

```bash
# Modulate ASCII string with 2-FSK at 1200 baud and 1000 Hz deviation
fsk-cli -m fsk2 -b 1200 -d 1000 -t "CQ CQ DE SDR" -o fsk2_test.wav

# Modulate 4-FSK
fsk-cli -m fsk4 -b 2400 -d 2400 --hex BEEF -o fsk4_test.wav
```

## License
GPL-3.0-or-later. Part of the [Signals SDR](https://github.com/tcasaniv/signals-sdr) suite.
