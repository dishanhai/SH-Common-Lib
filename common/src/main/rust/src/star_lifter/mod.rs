//! Computation policies ported from the GTSH Star Lifter.

use crate::motion::{ErrorSample, damped_response, settle_error};

pub mod research;

const DRIVE_RESPONSE: f64 = 13.0;
const CLOSE_RESPONSE: f64 = 4.0;
const CHARGE_RESPONSE: f64 = 10.0;

/// Maps GTSH snapshot mode, charge and speed to its visual stage index.
pub fn stage(mode: u32, charge: f64, speed: f64) -> u32 {
    match mode {
        3 => 8,                                    // Emergency
        0 if charge > 0.008 || speed > 0.008 => 9, // Shutdown
        0 => 0,                                    // Standby
        _ if charge < 0.10 => 1,                   // Self-check
        _ if charge < 0.31 => 2,                   // Precharge
        _ if charge < 0.59 => 3,                   // Spin-up
        _ if charge < 0.81 => 4,                   // Field establishment
        _ if charge < 0.987 => 5,                  // Stellar capture
        2 => 7,                                    // Overload
        _ => 6,                                    // Active
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MotionSample {
    pub phase: f64,
    pub speed: f64,
    pub drive: f64,
}

/// Samples the rotor in ticks. Projection before an anchor is limited to one tick.
pub fn motion(elapsed: f64, phase: f64, speed: f64, drive: f64, target: f64) -> MotionSample {
    let sample = damped_response(speed, drive, target, elapsed.max(-1.0), DRIVE_RESPONSE);
    MotionSample {
        phase: phase + sample.integral,
        speed: sample.value,
        drive: sample.input,
    }
}

/// Samples the charge, protection or return-flow envelope in ticks.
/// The output indices `0..=4` select charge, excitation, protection, interlock and return flow.
pub fn envelope(elapsed: f64, value: f64, input: f64, target: f64, output: u32) -> f64 {
    let duration = if matches!(output, 2 | 3) {
        CLOSE_RESPONSE
    } else {
        CHARGE_RESPONSE
    };
    let sample = damped_response(value, input, target, elapsed.max(-1.0), duration);
    match output {
        4 => (sample.value - sample.input) * 3.0,
        1 | 3 => sample.input,
        _ => sample.value,
    }
    .clamp(0.0, 1.0)
}

/// Samples the phase and velocity correction after an anchor arrives.
pub fn reconcile(elapsed: f64, phase_error: f64, velocity_error: f64) -> ErrorSample {
    settle_error(phase_error, velocity_error, elapsed.max(0.0), 6.0)
}

pub fn target_speed(mode: u32, power: u32) -> f64 {
    let power = f64::from(power.min(16)) / 16.0;
    match mode {
        1 => 0.60 + 0.60 * power,
        2 => 0.96 + 0.24 * power,
        _ => 0.0,
    }
}

/// Moves the rotor rendering budget by at most one tier from a clamped previous tier.
pub fn budget(frame_ms: f64, cpu_ms: f64, gpu_ms: f64, previous: u32) -> u32 {
    let pressure = frame_ms.max(cpu_ms * 8.0).max(gpu_ms * 5.0);
    let degrade = [f64::INFINITY, 32.0, 23.0, 17.0, 13.0];
    let restore = [26.0, 18.5, 13.5, 10.0, 0.0];
    let tier = previous.min(4) as usize;
    if pressure > degrade[tier] {
        (tier - 1) as u32
    } else if tier < 4 && pressure < restore[tier] {
        (tier + 1) as u32
    } else {
        tier as u32
    }
}

pub fn detail(pixels: f64, radius_distance: f64, rank: u32, budget: u32) -> f64 {
    let coverage = ((pixels - 24.0) / 235.0).clamp(0.0, 1.0);
    let distance = ((4.3 - radius_distance) / 2.6).clamp(0.0, 1.0);
    let share = 1.0 / (1.0 + f64::from(rank) * 0.18);
    (f64::from(budget.min(4)) * coverage.min(distance) * share).clamp(0.0, 4.0)
}
