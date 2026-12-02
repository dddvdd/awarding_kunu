use std::cell::RefCell;

use web_sys::{AudioContext, OscillatorType};

thread_local! {
    static AUDIO_CTX: RefCell<Option<AudioContext>> = const { RefCell::new(None) };
}

fn with_audio_ctx<F: FnOnce(&AudioContext)>(enabled: bool, f: F) {
    if !enabled {
        return;
    }
    AUDIO_CTX.with(|cell| {
        let mut opt = cell.borrow_mut();
        if opt.is_none() {
            if let Ok(ctx) = AudioContext::new() {
                *opt = Some(ctx);
            }
        }
        if let Some(ctx) = opt.as_ref() {
            let _ = ctx.resume();
            f(ctx);
        }
    });
}

/// Crisp wheel peg / raffle tick sound. `speed_norm` in [0.0, 1.0] shifts pitch subtly.
pub fn play_tick(enabled: bool, speed_norm: f32) {
    with_audio_ctx(enabled, |ctx| {
        let now = ctx.current_time();
        let Ok(osc) = ctx.create_oscillator() else {
            return;
        };
        let Ok(gain) = ctx.create_gain() else {
            return;
        };

        osc.set_type(OscillatorType::Triangle);
        let freq = 620.0 + speed_norm.clamp(0.0, 1.0) * 520.0;
        let _ = osc.frequency().set_value_at_time(freq, now);
        let _ = osc
            .frequency()
            .exponential_ramp_to_value_at_time(220.0, now + 0.032);

        let _ = gain.gain().set_value_at_time(0.0001, now);
        let _ = gain.gain().linear_ramp_to_value_at_time(0.14, now + 0.004);
        let _ = gain
            .gain()
            .exponential_ramp_to_value_at_time(0.0001, now + 0.038);

        let _ = osc.connect_with_audio_node(&gain);
        let _ = gain.connect_with_audio_node(&ctx.destination());

        let _ = osc.start_with_when(now);
        let _ = osc.stop_with_when(now + 0.045);
    });
}

/// Mechanical lock chime for 5×5 Slot Matrix columns (ascending pitch per column).
pub fn play_slot_lock(enabled: bool, col_index: usize) {
    with_audio_ctx(enabled, |ctx| {
        let now = ctx.current_time();
        let freqs = [440.0_f32, 523.25_f32, 587.33_f32, 659.25_f32, 783.99_f32];
        let base_freq = freqs[col_index.min(4)];

        for (harmonic, vol) in [(1.0_f32, 0.16_f32), (2.0_f32, 0.06_f32)] {
            let Ok(osc) = ctx.create_oscillator() else {
                continue;
            };
            let Ok(gain) = ctx.create_gain() else {
                continue;
            };
            osc.set_type(OscillatorType::Sine);
            let _ = osc.frequency().set_value_at_time(base_freq * harmonic, now);
            let _ = gain.gain().set_value_at_time(0.0001, now);
            let _ = gain.gain().linear_ramp_to_value_at_time(vol, now + 0.01);
            let _ = gain
                .gain()
                .exponential_ramp_to_value_at_time(0.0001, now + 0.24);
            let _ = osc.connect_with_audio_node(&gain);
            let _ = gain.connect_with_audio_node(&ctx.destination());
            let _ = osc.start_with_when(now);
            let _ = osc.stop_with_when(now + 0.26);
        }
    });
}

/// Starting horn for Cagayan River Derby.
pub fn play_horn(enabled: bool) {
    with_audio_ctx(enabled, |ctx| {
        let now = ctx.current_time();
        for (freq, delay, dur) in [(392.0_f32, 0.0, 0.16), (523.25_f32, 0.18, 0.38)] {
            let start = now + delay;
            let Ok(osc) = ctx.create_oscillator() else {
                continue;
            };
            let Ok(gain) = ctx.create_gain() else {
                continue;
            };
            osc.set_type(OscillatorType::Sawtooth);
            let _ = osc.frequency().set_value_at_time(freq, start);
            let _ = gain.gain().set_value_at_time(0.0001, start);
            let _ = gain.gain().linear_ramp_to_value_at_time(0.13, start + 0.02);
            let _ = gain
                .gain()
                .exponential_ramp_to_value_at_time(0.0001, start + dur);
            let _ = osc.connect_with_audio_node(&gain);
            let _ = gain.connect_with_audio_node(&ctx.destination());
            let _ = osc.start_with_when(start);
            let _ = osc.stop_with_when(start + dur + 0.04);
        }
    });
}

/// Dramatic bass thud when a contender tile is eliminated in Spotlight Grid.
pub fn play_thud(enabled: bool) {
    with_audio_ctx(enabled, |ctx| {
        let now = ctx.current_time();
        let Ok(osc) = ctx.create_oscillator() else {
            return;
        };
        let Ok(gain) = ctx.create_gain() else {
            return;
        };
        osc.set_type(OscillatorType::Sine);
        let _ = osc.frequency().set_value_at_time(150.0, now);
        let _ = osc
            .frequency()
            .exponential_ramp_to_value_at_time(48.0, now + 0.16);
        let _ = gain.gain().set_value_at_time(0.0001, now);
        let _ = gain.gain().linear_ramp_to_value_at_time(0.24, now + 0.012);
        let _ = gain
            .gain()
            .exponential_ramp_to_value_at_time(0.0001, now + 0.2);
        let _ = osc.connect_with_audio_node(&gain);
        let _ = gain.connect_with_audio_node(&ctx.destination());
        let _ = osc.start_with_when(now);
        let _ = osc.stop_with_when(now + 0.22);
    });
}

/// Celebratory brass/chime fanfare chord for the Winner Stage Display.
pub fn play_fanfare(enabled: bool) {
    with_audio_ctx(enabled, |ctx| {
        let now = ctx.current_time();
        // Arpeggiated ceremonial brass lead: C5 -> E5 -> G5 -> C6
        let melody = [
            (523.25_f32, 0.00_f64, 0.22_f64, 0.14_f32),
            (659.25_f32, 0.10_f64, 0.22_f64, 0.14_f32),
            (783.99_f32, 0.20_f64, 0.26_f64, 0.15_f32),
            (1046.50_f32, 0.32_f64, 0.95_f64, 0.16_f32),
        ];

        for (freq, offset, dur, vol) in melody {
            let start = now + offset;
            let Ok(osc) = ctx.create_oscillator() else {
                continue;
            };
            let Ok(filter) = ctx.create_biquad_filter() else {
                continue;
            };
            let Ok(gain) = ctx.create_gain() else {
                continue;
            };

            osc.set_type(OscillatorType::Sawtooth);
            let _ = osc.frequency().set_value_at_time(freq, start);

            filter.set_type(web_sys::BiquadFilterType::Lowpass);
            let _ = filter.frequency().set_value_at_time(2400.0, start);
            let _ = filter
                .frequency()
                .exponential_ramp_to_value_at_time(900.0, start + dur);

            let _ = gain.gain().set_value_at_time(0.0001, start);
            let _ = gain.gain().linear_ramp_to_value_at_time(vol, start + 0.025);
            let _ = gain
                .gain()
                .exponential_ramp_to_value_at_time(0.0001, start + dur);

            let _ = osc.connect_with_audio_node(&filter);
            let _ = filter.connect_with_audio_node(&gain);
            let _ = gain.connect_with_audio_node(&ctx.destination());

            let _ = osc.start_with_when(start);
            let _ = osc.stop_with_when(start + dur + 0.04);
        }

        // Warm supporting C major triad chime bloom
        let chord = [261.63_f32, 329.63_f32, 392.00_f32, 523.25_f32];
        for freq in chord {
            let start = now + 0.32;
            let Ok(osc) = ctx.create_oscillator() else {
                continue;
            };
            let Ok(gain) = ctx.create_gain() else {
                continue;
            };
            osc.set_type(OscillatorType::Triangle);
            let _ = osc.frequency().set_value_at_time(freq, start);
            let _ = gain.gain().set_value_at_time(0.0001, start);
            let _ = gain.gain().linear_ramp_to_value_at_time(0.075, start + 0.05);
            let _ = gain
                .gain()
                .exponential_ramp_to_value_at_time(0.0001, start + 1.25);

            let _ = osc.connect_with_audio_node(&gain);
            let _ = gain.connect_with_audio_node(&ctx.destination());
            let _ = osc.start_with_when(start);
            let _ = osc.stop_with_when(start + 1.3);
        }
    });
}

