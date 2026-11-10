# fsk-modulator (Español)

[![Crates.io](https://img.shields.io/crates/v/fsk-modulator.svg)](https://crates.io/crates/fsk-modulator)
[![Documentation](https://docs.rs/fsk-modulator/badge.svg)](https://docs.rs/fsk-modulator)
[![Licencia: GPL-3.0](https://img.shields.io/badge/License-GPL--3.0-blue.svg)](LICENSE)

Modulador digital en banda base I/Q para Modulación por Desplazamiento de Frecuencia (FSK) y fase continua (CPFSK) en Rust para Radio Definida por Software (SDR).

## Características
- **Esquemas:** 2-FSK binario y 4-FSK con codificación Gray.
- **Fase Continua:** Acumulador de fase continua (CPFSK) que evita discontinuidades abruptas en el espectro RF.
- **CLI:** Herramienta de línea de comandos `fsk-cli`.
- **WebAssembly:** Soporte nativo para `wasm32-unknown-unknown`.

## Licencia
GPL-3.0-or-later. Desarrollado como parte de [Signals SDR](https://github.com/tcasaniv/signals-sdr).
