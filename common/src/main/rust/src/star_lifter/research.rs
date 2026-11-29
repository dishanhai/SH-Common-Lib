//! Research workspace camera, presentation and frame budget.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QualityPreset {
    Minimum,
    Low,
    Medium,
    High,
    Ultra,
    Auto,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BudgetSample {
    pub elapsed_ms: f64,
    pub cpu_ms: f64,
    /// A negative value indicates that the previous GPU measurement is unavailable.
    pub gpu_ms: f64,
    pub fps: u32,
    pub viewport: [u32; 2],
    pub background: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BudgetLimits {
    pub quality: usize,
    pub resolution: usize,
    /// Zero in both dimensions when the background is disabled.
    pub background_size: [u32; 2],
    pub motes: u32,
    pub soft_nodes: u32,
}

/// One adaptive quality controller per workspace. Fixed presets clear the auto history.
#[derive(Debug, Default)]
pub struct ResearchBudget {
    adaptive: Option<BudgetEstimate>,
}

impl ResearchBudget {
    pub fn update(&mut self, preset: QualityPreset, sample: BudgetSample) -> BudgetLimits {
        let target = (1000.0 / f64::from(sample.fps.max(10))).max(1000.0 / 60.0);
        let state = match preset {
            QualityPreset::Auto => {
                let state = self
                    .adaptive
                    .get_or_insert_with(|| BudgetEstimate::new(target, 3));
                state.sample(sample, target);
                *state
            }
            fixed => {
                self.adaptive = None;
                BudgetEstimate::new(target, fixed as usize)
            }
        };
        let background_size = if sample.background && state.quality > 0 {
            state.background_size(sample.viewport)
        } else {
            [0, 0]
        };
        BudgetLimits {
            quality: state.quality,
            resolution: state.resolution,
            background_size,
            motes: [12, 40, 68, 96, 124][state.quality],
            soft_nodes: [0, 0, 48, 112, 224][state.quality],
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct BudgetEstimate {
    frame: f64,
    cpu: f64,
    gpu: f64,
    quality: usize,
    resolution: usize,
    pressure: f64,
    recovery: f64,
}

impl BudgetEstimate {
    fn new(target: f64, tier: usize) -> Self {
        Self {
            frame: target,
            cpu: 0.0,
            gpu: 0.0,
            quality: tier,
            resolution: tier,
            pressure: 0.0,
            recovery: 0.0,
        }
    }

    fn sample(&mut self, sample: BudgetSample, target: f64) {
        let elapsed = sample.elapsed_ms;
        // Ignore time spent away from the workbench.
        if !(0.0 < elapsed && elapsed <= 250.0) {
            return;
        }
        let blend = 1.0 - (-elapsed / 380.0).exp();
        self.frame += (elapsed.min(target * 2.0) - self.frame) * blend;
        self.cpu += (sample.cpu_ms - self.cpu) * blend;
        if !sample.background {
            self.gpu = 0.0;
        } else if sample.gpu_ms >= 0.0 {
            self.gpu += (sample.gpu_ms - self.gpu) * 0.35;
        }
        if self.pressure < 0.0 {
            // Wait for the resized target and delayed GPU samples to reflect the new workload.
            self.pressure = (self.pressure + elapsed).min(0.0);
            return;
        }

        let cpu_bound = self.cpu > 5.0;
        let gpu_bound = sample.background && self.gpu > 2.6;
        let overloaded = self.frame > target * 1.17 || cpu_bound || gpu_bound;
        let headroom = self.frame < target * 1.07 && self.cpu < 3.5 && self.gpu < 1.7;
        self.pressure = if overloaded {
            self.pressure + elapsed.min(50.0)
        } else {
            0.0
        };
        self.recovery = if headroom {
            self.recovery + elapsed
        } else {
            0.0
        };
        if self.pressure >= 700.0 {
            if sample.background && !cpu_bound && self.resolution > 0 {
                self.resolution -= 1;
            } else if self.quality > 1 {
                self.quality -= 1;
            } else if sample.background && self.resolution > 0 {
                self.resolution -= 1;
            }
            self.pressure = -450.0;
        } else if self.recovery >= 2400.0 {
            if self.quality < 4 {
                self.quality += 1;
            } else if sample.background && self.resolution < 4 {
                self.resolution += 1;
            }
            self.recovery = 0.0;
            self.pressure = -450.0;
        }
    }

    fn background_size(self, [width, height]: [u32; 2]) -> [u32; 2] {
        const PIXEL_BUDGET: f64 = 2560.0 * 1440.0;
        let scale = [0.50_f64, 0.625, 0.75, 0.875, 1.0][self.resolution];
        let bounded = scale.min((PIXEL_BUDGET / (f64::from(width) * f64::from(height))).sqrt());
        // Floor both dimensions to keep very large or wide windows inside the pixel budget.
        [width, height].map(|length| (f64::from(length) * bounded).floor().max(1.0) as u32)
    }
}

pub fn zoom(scale: f64, wheel: f64) -> f64 {
    (scale * 1.17_f64.powf(wheel)).clamp(0.0001, 3.0)
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CameraPose {
    pub x: f64,
    pub y: f64,
    /// Positive viewport scale.
    pub scale: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CameraFrame {
    pub pose: CameraPose,
    pub velocity: [f64; 2],
    pub lod: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CameraMode {
    Free,
    PointerAnchored,
    ReducedMotion,
}

/// Advances the camera by up to 100 ms. Anchored zoom keeps `anchor` fixed on screen.
pub fn camera_frame(
    current: CameraFrame,
    target: CameraPose,
    anchor: [f64; 2],
    elapsed_seconds: f64,
    mode: CameraMode,
) -> CameraFrame {
    let elapsed = elapsed_seconds.clamp(0.0, 0.1);
    let reduced = mode == CameraMode::ReducedMotion;
    let (pose, velocity) = if reduced {
        (target, [0.0; 2])
    } else {
        let step = 1.0 - (-13.0 * elapsed).exp();
        let approach = |current: f64, target: f64| {
            let delta = target - current;
            if delta.abs() < 0.00001 {
                target
            } else {
                current + delta * step
            }
        };
        let damping = (-9.0 * elapsed).exp();
        let scale = approach(current.pose.scale, target.scale);
        let position = |current, target_position, velocity, anchor| {
            if mode == CameraMode::PointerAnchored {
                target_position + anchor * (1.0 / target.scale - 1.0 / scale)
            } else {
                approach(current, target_position) + velocity * (1.0 - damping) / 9.0
            }
        };
        let pose = CameraPose {
            x: position(current.pose.x, target.x, current.velocity[0], anchor[0]),
            y: position(current.pose.y, target.y, current.velocity[1], anchor[1]),
            scale,
        };
        let velocity = current.velocity.map(|v| {
            let v = v * damping;
            if v.abs() > 0.5 { v } else { 0.0 }
        });
        (pose, velocity)
    };
    CameraFrame {
        pose,
        velocity,
        lod: camera_lod(pose.scale, current.lod, elapsed, reduced),
    }
}

fn camera_lod(scale: f64, previous: f64, elapsed: f64, reduced: bool) -> f64 {
    let target = if scale < 0.45 {
        (scale / 0.45).clamp(0.0, 1.0)
    } else if scale < 0.98 {
        1.0 + (scale - 0.45) / 0.53
    } else {
        2.0 + ((scale - 0.98) / 0.7).clamp(0.0, 1.0)
    };
    if reduced || (previous - target).abs() < 0.015 {
        target
    } else {
        previous + (target - previous) * (1.0 - (-16.0 * elapsed).exp())
    }
}

fn timeline_progress(elapsed_ms: f64, kind: u32, strength: f64) -> f64 {
    let duration = [
        720.0, 1800.0, 5200.0, 2600.0, 3500.0, 8800.0, 2900.0, 1100.0,
    ][kind.min(7) as usize];
    (elapsed_ms / (duration * (0.5 + 0.5 * strength))).clamp(0.0, 1.0)
}

fn cue_progress(time: f64, start: f64, end: f64) -> f64 {
    ((time - start) / (end - start)).clamp(0.0, 1.0)
}

fn ease(value: f64) -> f64 {
    value * value * (3.0 - 2.0 * value)
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PresentationCues {
    pub progress: f64,
    pub phase: u8,
    pub phase_progress: f64,
    pub verified_roles: u32,
    /// The revealed stage, `-2` before reveal, or `-1` when no reveal is active.
    pub stage_reveal: i64,
    pub capacity_per_mille: u16,
    pub charge: f64,
    /// Reveal wave progress or `-1.0` when no wave is active.
    pub wave: f64,
    pub dim: f64,
    pub camera: u8,
    pub sound: u8,
}

/// Samples GTSH presentation cues. Phases run from acquisition through verification,
/// convergence, reveal, result and dialogue.
pub fn presentation_cues(
    elapsed_ms: f64,
    kind: u32,
    strength: f64,
    roles: u32,
    target: u32,
) -> PresentationCues {
    if strength.is_nan() || strength <= 0.0 {
        return PresentationCues {
            progress: if elapsed_ms < 3500.0 { 0.99 } else { 1.0 },
            phase: if (3..=5).contains(&kind) { 5 } else { 4 },
            phase_progress: 1.0,
            verified_roles: roles,
            stage_reveal: -1,
            capacity_per_mille: 1000,
            charge: 0.0,
            wave: -1.0,
            dim: 0.0,
            camera: 0,
            sound: 0,
        };
    }

    let complete = timeline_progress(elapsed_ms, kind, strength);
    let (verify, converge, reveal, result, dialogue) = match kind {
        1 | 6 => (0.06, 0.47, 0.59, 0.78, 1.0),
        2 => (0.07, 0.35, 0.59, 0.80, 1.0),
        3 => (0.12, 0.25, 0.43, 0.64, 0.70),
        4 => (0.12, 0.25, 0.44, 0.64, 0.73),
        5 => (0.10, 0.20, 0.63, 0.76, 0.85),
        _ => (0.04, 0.10, 0.30, 0.61, 1.0),
    };
    let boundaries = [0.0, verify, converge, reveal, result, dialogue, 1.0];
    let phase = (1..=5)
        .rev()
        .find(|&index| complete >= boundaries[index] && boundaries[index] < 1.0)
        .unwrap_or(0);
    let phase_progress = cue_progress(complete, boundaries[phase], boundaries[phase + 1]);
    let role = (cue_progress(complete, verify, converge) * f64::from(roles)).floor();
    let stages = if kind == 5 && complete < converge {
        -2
    } else if kind == 5 && complete < result {
        (cue_progress(complete, converge, reveal) * (f64::from(target) + 1.0))
            .floor()
            .min(f64::from(target)) as i64
    } else {
        -1
    };
    let fraction = if kind == 5 {
        cue_progress(complete, reveal, result)
    } else {
        cue_progress(complete, reveal, dialogue.min(result + 0.12))
    };
    let wave = if (reveal..result).contains(&complete) {
        cue_progress(complete, reveal, result)
    } else {
        -1.0
    };
    let peak = ease(cue_progress(complete, converge, reveal))
        * (1.0 - ease(cue_progress(complete, reveal, result)));
    let dim = if kind == 2 || kind == 5 { peak } else { 0.0 };
    let camera = match kind {
        1 | 2 | 6 if complete >= reveal => 2,
        1 | 2 | 5 | 6 if complete >= verify => 1,
        4 if complete >= converge => 1,
        _ => 0,
    };
    let sound = if phase == 5 {
        4
    } else if complete >= result {
        3
    } else if complete >= reveal {
        2
    } else if complete >= verify {
        1
    } else {
        0
    };
    PresentationCues {
        progress: complete,
        phase: phase as u8,
        phase_progress,
        verified_roles: role as u32,
        stage_reveal: stages,
        capacity_per_mille: (ease(fraction) * 1000.0).round() as u16,
        charge: peak,
        wave,
        dim,
        camera,
        sound,
    }
}
