use fsk_modulator::*;

#[test]
fn test_2fsk_constant_envelope() {
    let bits = vec![1, 0, 1, 1, 0, 0, 1];
    let config = FskConfig {
        baud_rate: 1000.0,
        sample_rate: 10000,
        freq_deviation_hz: 500.0,
        mode: FskMode::Fsk2,
        center_freq_hz: 0.0,
    };
    let iq = modulate_2fsk(&bits, &config);
    assert_eq!(iq.len(), 70);

    for (i, q) in iq {
        let mag = (i * i + q * q).sqrt();
        assert!((mag - 1.0).abs() < 1e-4);
    }
}

#[test]
fn test_4fsk_symbol_count() {
    let bits = vec![0, 1, 1, 0, 0, 0, 1, 1];
    let config = FskConfig {
        baud_rate: 1200.0,
        sample_rate: 9600,
        freq_deviation_hz: 1200.0,
        mode: FskMode::Fsk4,
        center_freq_hz: 0.0,
    };
    let iq = modulate_4fsk(&bits, &config);
    // 4 symbols * 8 samples_per_symbol = 32 samples
    assert_eq!(iq.len(), 32);
    for (i, q) in iq {
        let mag = (i * i + q * q).sqrt();
        assert!((mag - 1.0).abs() < 1e-4);
    }
}
