use sh_common_lib_ulk::{geometry, motion, star_lifter};
use star_lifter::research::{
    self, BudgetLimits, BudgetSample, CameraFrame, CameraMode, CameraPose, QualityPreset,
    ResearchBudget,
};
use std::f64::consts::{FRAC_PI_2, PI};

#[test]
fn large_point_batches_round_trip_in_place() {
    let mut points = [[2.0, FRAC_PI_2]; 513];
    points[0] = [0.0, -PI];
    points[512] = [5.0, -PI / 4.0];
    geometry::polar_to_cartesian_in_place(&mut points);
    assert!(points[256][0].abs() < 1e-12);
    assert_eq!(points[256][1], 2.0);
    assert!((points[512][0] + points[512][1]).abs() < 1e-12);
    assert!(points[512][0] > 0.0);
    geometry::cartesian_to_polar_in_place(&mut points);
    assert_eq!(points[0], [0.0, 0.0]);
    assert_eq!(points[256], [2.0, FRAC_PI_2]);
    assert!((points[512][0] - 5.0).abs() < 1e-12);
    assert!((points[512][1] + PI / 4.0).abs() < 1e-12);
    assert!(geometry::cartesian_to_polar([1e200, 1e200])[0].is_finite());
    geometry::polar_to_cartesian_in_place(&mut []);
}

#[test]
fn damped_response_integral_matches_the_sampled_velocity() {
    let sample = |elapsed| motion::damped_response(1.0, 0.4, 2.0, elapsed, 3.0);
    let at_start = sample(0.0);
    assert!((at_start.value - 1.0).abs() < 1e-12);
    assert!((at_start.input - 0.4).abs() < 1e-12);
    assert_eq!(at_start.integral, 0.0);
    assert!((sample(-2.0).integral - sample(-1.0).integral).abs() > 1e-3);
    let h = 1e-4;
    let slope = (sample(2.0 + h).integral - sample(2.0 - h).integral) / (2.0 * h);
    assert!((slope - sample(2.0).value).abs() < 1e-9);
}

#[test]
fn retarget_preserves_motion_and_old_anchors_are_bounded() {
    let first = star_lifter::motion(22.0, 0.0, 0.0, 0.0, 1.2);
    let next = star_lifter::motion(0.0, first.phase, first.speed, first.drive, 0.0);
    assert_eq!(first.phase, next.phase);
    assert!((first.speed - next.speed).abs() < 1e-12);
    assert_eq!(first.drive - first.speed, next.drive - next.speed);
    let stopped = star_lifter::motion(130.0, next.phase, next.speed, next.drive, 0.0);
    assert!(stopped.speed < 0.001 && stopped.phase > next.phase);
    assert_eq!(
        star_lifter::motion(-10.0, first.phase, first.speed, first.drive, 0.0),
        star_lifter::motion(-1.0, first.phase, first.speed, first.drive, 0.0),
    );
}

#[test]
fn reconciliation_keeps_phase_and_velocity_and_return_flow_builds_continuously() {
    let start = star_lifter::reconcile(0.0, 2.0, -0.5);
    assert_eq!(start.error, 2.0);
    assert_eq!(start.velocity, -0.5);
    assert_eq!(star_lifter::reconcile(-1.0, 2.0, -0.5), start);
    assert!(star_lifter::reconcile(60.0, 2.0, -0.5).error.abs() < 0.001);
    let decay = (-2.0_f64).exp();
    let generic = motion::settle_error(2.0, -0.5, 6.0, 3.0);
    assert!((generic.error - 3.0 * decay).abs() < 1e-12);
    assert!((generic.velocity + 5.0 / 6.0 * decay).abs() < 1e-12);
    assert_eq!(star_lifter::envelope(0.0, 1.0, 1.0, 0.0, 4), 0.0);
    assert!(star_lifter::envelope(8.0, 1.0, 1.0, 0.0, 4) > 0.8);
}

#[test]
fn load_changes_preserve_capture_and_rotor_budget_has_hysteresis() {
    use star_lifter::{budget, detail, stage, target_speed};

    assert_eq!(stage(1, 1.0, 1.0), 6);
    assert_eq!(stage(2, 1.0, 1.0), 7);
    assert_eq!(stage(0, 0.0, 0.5), 9);
    assert_eq!(stage(3, 0.1, 0.5), 8);
    assert_eq!(target_speed(2, u32::MAX), target_speed(2, 16));
    assert_eq!(budget(17.5, 0.0, 0.0, 3), 2);
    assert_eq!(budget(16.0, 0.0, 0.0, 2), 2);
    assert_eq!(budget(13.0, 0.0, 0.0, 2), 3);
    assert!(detail(320.0, 1.4, 6, 4) < detail(320.0, 1.4, 0, 4));
}

fn update_budget(
    budget: &mut ResearchBudget,
    elapsed_ms: f64,
    cpu_ms: f64,
    gpu_ms: f64,
    count: usize,
) -> BudgetLimits {
    let sample = BudgetSample {
        elapsed_ms,
        cpu_ms,
        gpu_ms,
        fps: 60,
        viewport: [1920, 1080],
        background: true,
    };
    (0..count)
        .map(|_| budget.update(QualityPreset::Auto, sample))
        .last()
        .unwrap()
}

#[test]
fn research_budget_sheds_cpu_or_background_load_and_recovers_independently() {
    let mut gpu = ResearchBudget::default();
    let mut cpu = ResearchBudget::default();
    update_budget(&mut gpu, 85.0, 3.0, 3.8, 1);
    let idle = update_budget(&mut gpu, 16.67, 2.5, 1.0, 30);
    assert_eq!((idle.quality, idle.resolution), (3, 3));

    let under_gpu = update_budget(&mut gpu, 35.0, 3.0, 3.8, 28);
    assert_eq!((under_gpu.quality, under_gpu.resolution), (3, 2));
    assert_eq!(under_gpu.background_size, [1440, 810]);
    let under_cpu = update_budget(&mut cpu, 35.0, 9.0, 0.6, 28);
    assert_eq!((under_cpu.quality, under_cpu.resolution), (2, 3));

    let wait = update_budget(&mut gpu, 16.7, 2.0, 1.0, 130);
    assert_eq!((wait.quality, wait.resolution), (3, 2));
    let first_recovery = update_budget(&mut gpu, 16.7, 2.0, 1.0, 115);
    assert_eq!((first_recovery.quality, first_recovery.resolution), (4, 2));
    let full_recovery = update_budget(&mut gpu, 16.7, 2.0, 1.0, 365);
    assert_eq!((full_recovery.quality, full_recovery.resolution), (4, 4));
    assert_eq!(update_budget(&mut cpu, 0.0, 0.0, -1.0, 1).quality, 2);

    let sample = BudgetSample {
        elapsed_ms: 0.0,
        cpu_ms: 0.0,
        gpu_ms: -1.0,
        fps: 60,
        viewport: [3840, 2160],
        background: true,
    };
    assert_eq!(
        gpu.update(QualityPreset::Ultra, sample).background_size,
        [2560, 1440]
    );
    assert_eq!(
        gpu.update(
            QualityPreset::Ultra,
            BudgetSample {
                viewport: [1440, 2560],
                ..sample
            }
        )
        .background_size,
        [1440, 2560]
    );
    assert_eq!(
        gpu.update(QualityPreset::Minimum, sample).background_size,
        [0, 0]
    );
    assert_eq!(gpu.update(QualityPreset::Auto, sample).quality, 3);
}

#[test]
fn camera_zoom_preserves_the_pointer_anchor_and_reduced_motion_snaps() {
    assert_eq!(research::zoom(1.0, -100.0), 0.0001);
    assert_eq!(research::zoom(1.0, 80.0), 3.0);
    assert!((research::zoom(research::zoom(1.0, 1.0), -1.0) - 1.0).abs() < 1e-12);
    let start = CameraFrame {
        pose: CameraPose {
            x: 0.0,
            y: 0.0,
            scale: 1.0,
        },
        velocity: [10.0; 2],
        lod: 1.5,
    };
    let target = CameraPose {
        x: 40.0,
        y: 20.0,
        scale: 2.0,
    };
    let anchored = research::camera_frame(
        start,
        target,
        [80.0, 40.0],
        0.016,
        CameraMode::PointerAnchored,
    );
    assert!((anchored.pose.x + 80.0 / anchored.pose.scale - 80.0).abs() < 1e-9);
    assert!((anchored.pose.y + 40.0 / anchored.pose.scale - 40.0).abs() < 1e-9);
    assert!(anchored.lod > 1.5);
    let reduced = research::camera_frame(start, target, [0.0; 2], 0.016, CameraMode::ReducedMotion);
    assert_eq!(
        reduced,
        CameraFrame {
            pose: target,
            velocity: [0.0; 2],
            lod: 3.0
        }
    );
}

#[test]
fn research_presentation_visits_every_role_and_stage_and_supports_reduced_motion() {
    let mut roles = [false; 8];
    let mut stages = [false; 15];
    let mut last_capacity = 0;
    for time in 0..8800 {
        let structural = research::presentation_cues(f64::from(time), 6, 1.0, 8, 12);
        if structural.phase == 1 {
            roles[structural.verified_roles as usize] = true;
        }
        let ascension = research::presentation_cues(f64::from(time), 5, 1.0, 0, 14);
        if ascension.stage_reveal >= 0 {
            stages[ascension.stage_reveal as usize] = true;
        }
        assert!(ascension.capacity_per_mille >= last_capacity);
        last_capacity = ascension.capacity_per_mille;
    }
    assert!(roles.into_iter().all(|seen| seen));
    assert!(stages.into_iter().all(|seen| seen));
    assert_eq!(last_capacity, 1000);
    assert_eq!(research::presentation_cues(100.0, 5, 0.0, 0, 14).phase, 5);
    assert_eq!(
        research::presentation_cues(3500.0, 2, 0.0, 8, 14).progress,
        1.0
    );
    assert_eq!(
        research::presentation_cues(6600.0, 5, 1.0, 0, u32::MAX).stage_reveal,
        i64::from(u32::MAX)
    );
}
