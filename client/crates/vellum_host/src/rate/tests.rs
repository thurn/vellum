//! The rate rule on made-up runs of frames.

use super::*;

/// The thresholds in `data/client/frame-rate.json`, with no settling frames.
const THRESHOLDS: Thresholds = Thresholds {
    settle_frames: 0,
    late_intervals: 1.5,
    window: 240,
    misses: 60,
    room: 0.5,
    up_frames: 600,
    up_misses: 30,
    up_frames_most: 9600,
    lowest_hz: 30,
};

/// A frame arriving at `hz`, with `work_ms` of the app's own work, after a frame that took
/// `previous_ms` from its tick to its present call.
fn at(hz: f64, work_ms: f64, previous_ms: f64) -> Paced {
    Paced {
        gap: (1e9 / hz) as u64,
        work: (work_ms * 1e6) as u64,
        previous: (previous_ms * 1e6) as u64,
        previous_work: (work_ms * 1e6) as u64,
        gpu: None,
    }
}

/// A frame held to 60 Hz after a frame that took 12 ms: an explained miss at 120 Hz, and
/// too much work to fit 120 Hz.
fn held() -> Paced {
    at(60.0, 12.0, 12.0)
}

/// A frame on time at 60 Hz with 1 ms of work, after a 1 ms frame.
fn quick_60() -> Paced {
    at(60.0, 1.0, 1.0)
}

/// Feeds `frames` and returns every step with the index of the frame that caused it.
fn feed(rule: &mut RateRule, frames: impl IntoIterator<Item = Paced>) -> Vec<(usize, Step)> {
    frames
        .into_iter()
        .enumerate()
        .filter_map(|(index, paced)| rule.frame(paced).map(|step| (index, step)))
        .collect()
}

/// A rule for a 120 Hz display that has stepped down to 60 Hz.
fn at_60() -> RateRule {
    let mut rule = RateRule::new(120.0, f32::INFINITY, false, THRESHOLDS);
    assert_eq!(
        feed(&mut rule, (0..60).map(|_| held())),
        vec![(59, Step::Rate(60.0))]
    );
    rule
}

#[test]
fn thermal_pressure_drops_only_an_automatic_tier_once_and_keeps_the_rate() {
    for hot in [Thermal::Serious, Thermal::Critical] {
        let mut rule = RateRule::new(60.0, f32::INFINITY, true, THRESHOLDS);
        for state in [Thermal::Nominal, Thermal::Fair] {
            rule.set_thermal(state);
            assert!(!rule.thermal_drop());
        }
        rule.set_thermal(hot);
        assert!(rule.thermal_drop());
        assert!(!rule.thermal_drop());
        assert!((rule.hz() - 60.0).abs() < f32::EPSILON);
        let mut fixed = RateRule::new(60.0, f32::INFINITY, false, THRESHOLDS);
        fixed.set_thermal(hot);
        assert!(!fixed.thermal_drop());
    }
}

#[test]
fn frames_on_time_keep_the_display_rate() {
    let mut rule = RateRule::new(120.0, f32::INFINITY, false, THRESHOLDS);
    assert_eq!(
        feed(&mut rule, (0..1000).map(|_| at(120.0, 1.0, 1.0))),
        vec![]
    );
    assert!((rule.hz() - 120.0).abs() < f32::EPSILON);
}

#[test]
fn frames_while_the_window_settles_are_not_counted() {
    let thresholds = Thresholds {
        settle_frames: 120,
        ..THRESHOLDS
    };
    let mut rule = RateRule::new(120.0, f32::INFINITY, false, thresholds);
    assert_eq!(feed(&mut rule, (0..120).map(|_| held())), vec![]);
    assert_eq!(
        feed(&mut rule, (0..60).map(|_| held())),
        vec![(59, Step::Rate(60.0))]
    );
}

#[test]
fn scattered_late_ticks_after_short_frames_never_step() {
    let mut rule = RateRule::new(120.0, f32::INFINITY, false, THRESHOLDS);
    let frames = (0..10_000).map(|i| {
        if i % 60 < 3 {
            at(60.0, 1.0, 1.0)
        } else {
            at(120.0, 1.0, 1.0)
        }
    });
    assert_eq!(feed(&mut rule, frames), vec![]);
}

#[test]
fn a_display_held_to_60_with_little_work_does_not_step() {
    let mut rule = RateRule::new(120.0, f32::INFINITY, false, THRESHOLDS);
    assert_eq!(feed(&mut rule, (0..10_000).map(|_| quick_60())), vec![]);
}

/// A frame held to 60 Hz after a frame of 0.3 ms of work that waited 16 ms for a drawable,
/// with the GPU's last sampled main pass taking `gpu_ms`.
fn waited_with_gpu(gpu_ms: f64) -> Paced {
    Paced {
        gpu: Some((gpu_ms * 1e6) as u64),
        ..at(60.0, 0.3, 16.3)
    }
}

#[test]
fn a_window_server_hold_with_room_on_the_gpu_does_not_step() {
    // The app's work and the GPU both fit 120 Hz, so the wait for a drawable was the
    // window server's: asking for 60 Hz would only keep the app there after the hold.
    let mut rule = RateRule::new(120.0, f32::INFINITY, false, THRESHOLDS);
    let frames = (0..10_000).map(|_| waited_with_gpu(1.3));
    assert_eq!(feed(&mut rule, frames), vec![]);
    assert!((rule.hz() - 120.0).abs() < f32::EPSILON);
}

#[test]
fn a_slow_gpu_still_steps_down() {
    // A 9 ms main pass does not fit 120 Hz's 8.3 ms: the GPU explains the wait.
    let mut rule = RateRule::new(120.0, f32::INFINITY, false, THRESHOLDS);
    let frames = (0..300).map(|_| waited_with_gpu(9.0));
    assert_eq!(feed(&mut rule, frames), vec![(59, Step::Rate(60.0))]);
}

#[test]
fn a_hold_with_a_gpu_pass_over_half_the_interval_does_not_step() {
    // A 6 ms main pass fits 8.3 ms, since the GPU draws while the CPU prepares the next
    // frame: the 120 Hz Apple laptop held 120 Hz with a 4.7 ms median main pass.
    let mut rule = RateRule::new(120.0, f32::INFINITY, true, THRESHOLDS);
    let frames = (0..10_000).map(|_| waited_with_gpu(6.0));
    assert_eq!(feed(&mut rule, frames), vec![]);
}

#[test]
fn slow_work_steps_the_rate_but_keeps_the_tier() {
    // 12 ms of the app's own work: Baseline would not shorten it, so only the rate steps.
    let mut rule = RateRule::new(120.0, f32::INFINITY, true, THRESHOLDS);
    let steps = feed(&mut rule, (0..200).map(|_| held()));
    assert_eq!(steps, vec![(59, Step::Rate(60.0))]);
}

#[test]
fn a_display_held_to_60_with_long_frames_steps_down_once() {
    let mut rule = RateRule::new(120.0, f32::INFINITY, false, THRESHOLDS);
    // Once at 60 Hz the frames are on time, and 12 ms of work leaves no room for 120 Hz.
    assert_eq!(
        feed(&mut rule, (0..10_000).map(|_| held())),
        vec![(59, Step::Rate(60.0))]
    );
}

#[test]
fn fewer_explained_misses_than_needed_in_a_window_do_not_step() {
    let mut rule = RateRule::new(120.0, f32::INFINITY, false, THRESHOLDS);
    // 59 explained misses in every 240 frames: no 240 frames in a row hold 60.
    let frames = (0..2400).map(|i| {
        if i % 240 < 59 {
            held()
        } else {
            at(120.0, 1.0, 1.0)
        }
    });
    assert_eq!(feed(&mut rule, frames), vec![]);
}

#[test]
fn steps_up_after_a_run_with_few_late_frames() {
    let mut rule = at_60();
    // 30 of 600 frames late at 60 Hz, each after a short frame.
    let frames = (0..600).map(|i| {
        if i % 20 == 0 {
            at(25.0, 1.0, 1.0)
        } else {
            quick_60()
        }
    });
    assert_eq!(feed(&mut rule, frames), vec![(599, Step::Rate(120.0))]);
}

#[test]
fn one_late_frame_too_many_restarts_the_run() {
    let mut rule = at_60();
    // The 31st late frame, at index 30, restarts the run, which then needs 600 more.
    let frames = (0..700).map(|i| {
        if i < 31 {
            at(25.0, 1.0, 1.0)
        } else {
            quick_60()
        }
    });
    assert_eq!(feed(&mut rule, frames), vec![(630, Step::Rate(120.0))]);
}

#[test]
fn frames_without_room_count_against_the_run() {
    let mut rule = at_60();
    // On time at 60 Hz, but 5 ms of work is more than half of 120 Hz's 8.3 ms, so every
    // 31st frame restarts the run, and the last of these leaves it empty.
    assert_eq!(
        feed(&mut rule, (0..31 * 60).map(|_| at(60.0, 5.0, 5.0))),
        vec![]
    );
    assert_eq!(
        feed(&mut rule, (0..600).map(|_| quick_60())),
        vec![(599, Step::Rate(120.0))]
    );
}

#[test]
fn a_late_frame_after_a_step_up_is_not_a_failure() {
    let mut rule = at_60();
    feed(&mut rule, (0..600).map(|_| quick_60()));
    assert!((rule.hz() - 120.0).abs() < f32::EPSILON);
    let mut frames = vec![at(60.0, 1.0, 1.0)];
    frames.extend((0..700).map(|_| at(120.0, 1.0, 1.0)));
    assert_eq!(feed(&mut rule, frames), vec![]);
    assert_eq!(
        feed(&mut rule, (0..60).map(|_| held())),
        vec![(59, Step::Rate(60.0))]
    );
    assert_eq!(
        feed(&mut rule, (0..600).map(|_| quick_60())),
        vec![(599, Step::Rate(120.0))]
    );
}

#[test]
fn a_step_down_soon_after_a_step_up_doubles_the_next_run() {
    let mut rule = at_60();
    feed(&mut rule, (0..600).map(|_| quick_60()));
    assert_eq!(
        feed(&mut rule, (0..60).map(|_| held())),
        vec![(59, Step::Rate(60.0))]
    );
    assert_eq!(
        feed(&mut rule, (0..1200).map(|_| quick_60())),
        vec![(1199, Step::Rate(120.0))]
    );
}

#[test]
fn the_tier_drops_before_the_rate_when_the_gpu_is_slow() {
    let mut rule = RateRule::new(120.0, f32::INFINITY, true, THRESHOLDS);
    let steps = feed(&mut rule, (0..200).map(|_| waited_with_gpu(9.0)));
    assert_eq!(steps, vec![(59, Step::Baseline), (119, Step::Rate(60.0))]);
}

#[test]
fn frames_too_slow_for_60_step_down_to_40_and_30() {
    let mut rule = RateRule::new(120.0, f32::INFINITY, false, THRESHOLDS);
    let steps = feed(&mut rule, (0..400).map(|_| at(25.0, 20.0, 20.0)));
    assert_eq!(
        steps,
        vec![
            (59, Step::Rate(60.0)),
            (119, Step::Rate(40.0)),
            (179, Step::Rate(30.0))
        ]
    );
    // 30 Hz is the lowest: frames still late ask for nothing more.
    assert_eq!(
        feed(&mut rule, (0..400).map(|_| at(15.0, 40.0, 40.0))),
        vec![]
    );
}

#[test]
fn a_60_hz_display_steps_down_to_30_and_no_lower() {
    let mut rule = RateRule::new(60.0, f32::INFINITY, false, THRESHOLDS);
    let steps = feed(&mut rule, (0..400).map(|_| at(10.0, 90.0, 90.0)));
    assert_eq!(steps, vec![(59, Step::Rate(30.0))]);
}

#[test]
fn a_rate_that_fails_after_each_step_up_is_tried_less_often() {
    let mut rule = RateRule::new(120.0, f32::INFINITY, false, THRESHOLDS);
    // The window server holds every frame to 60 Hz whatever the app asks, so each frame
    // waits for a drawable, while the app's own work is small: the trap a naive rule falls
    // into, stepping up and down for ever.
    let mut ups = Vec::new();
    let mut downs = 0;
    for index in 0..60_000 {
        if let Some(step) = rule.frame(at(60.0, 1.0, 12.0)) {
            match step {
                Step::Rate(hz) if hz > 61.0 => ups.push(index),
                Step::Rate(_) => downs += 1,
                Step::Baseline => unreachable!(),
            }
        }
    }
    // Each failed step up doubles the wait for the next, up to 9600 frames.
    let waits: Vec<usize> = ups.windows(2).map(|pair| pair[1] - pair[0]).collect();
    assert_eq!(waits.first().copied(), Some(1260));
    assert!(waits.windows(2).all(|pair| pair[1] >= pair[0]), "{waits:?}");
    assert!(waits.iter().all(|&wait| wait <= 9600 + 60), "{waits:?}");
    assert!(downs <= ups.len() + 1);
    assert!(ups.len() <= 10, "{}", ups.len());
}

/// Feeds a long run of quick frames on time at the rule's own rate, then a run of slow
/// frames and quick ones again, and checks that no rate chosen is above `max_hz`.
fn never_above(display_hz: f32, max_hz: f32) -> RateRule {
    let mut rule = RateRule::new(display_hz, max_hz, false, THRESHOLDS);
    assert!(rule.hz() <= max_hz, "{} above {max_hz}", rule.hz());
    for _ in 0..3 {
        for _ in 0..10_000 {
            let paced = at(f64::from(rule.hz()), 0.1, 0.1);
            if let Some(Step::Rate(hz)) = rule.frame(paced) {
                assert!(hz <= max_hz, "{hz} above {max_hz}");
            }
        }
        for _ in 0..300 {
            let paced = at(f64::from(rule.hz()) / 3.0, 90.0, 90.0);
            if let Some(Step::Rate(hz)) = rule.frame(paced) {
                assert!(hz <= max_hz, "{hz} above {max_hz}");
            }
        }
    }
    rule
}

#[test]
fn a_limit_is_never_exceeded() {
    for display_hz in [120.0, 60.0] {
        for max_hz in [60.0, 30.0] {
            never_above(display_hz, max_hz);
        }
    }
}

#[test]
fn a_limit_holds_its_rate_over_clean_frames() {
    let mut rule = RateRule::new(120.0, 60.0, false, THRESHOLDS);
    assert!((rule.hz() - 60.0).abs() < f32::EPSILON);
    assert_eq!(
        feed(&mut rule, (0..20_000).map(|_| at(60.0, 0.1, 0.1))),
        vec![]
    );
    assert!((rule.hz() - 60.0).abs() < f32::EPSILON);
    let mut rule = RateRule::new(120.0, 30.0, false, THRESHOLDS);
    assert!((rule.hz() - 30.0).abs() < f32::EPSILON);
    assert_eq!(
        feed(&mut rule, (0..20_000).map(|_| at(30.0, 0.1, 0.1))),
        vec![]
    );
}

#[test]
fn a_limit_steps_down_below_it_and_back_up_to_it() {
    let mut rule = RateRule::new(120.0, 60.0, false, THRESHOLDS);
    let steps = feed(&mut rule, (0..400).map(|_| at(25.0, 20.0, 20.0)));
    assert_eq!(steps, vec![(59, Step::Rate(40.0)), (119, Step::Rate(30.0))]);
    let steps = feed(&mut rule, (0..5000).map(|_| at(30.0, 0.1, 0.1)));
    assert_eq!(steps.first().map(|step| step.1), Some(Step::Rate(40.0)));
    feed(&mut rule, (0..5000).map(|_| at(40.0, 0.1, 0.1)));
    assert!((rule.hz() - 60.0).abs() < f32::EPSILON);
}

#[test]
fn a_limit_that_does_not_divide_the_display_holds_the_rate_below_it() {
    // 144 / 3 = 48 is the highest rate at or below 60; 144 / 5 = 28.8 at or below 30.
    let rule = never_above(144.0, 60.0);
    assert!((RateRule::new(144.0, 60.0, false, THRESHOLDS).hz() - 48.0).abs() < 1e-4);
    assert!(rule.hz() <= 48.0 + 1e-4);
    never_above(144.0, 30.0);
    assert!((RateRule::new(144.0, 30.0, false, THRESHOLDS).hz() - 28.8).abs() < 1e-4);
}

#[test]
fn a_limit_above_the_display_holds_the_display_rate() {
    assert!((RateRule::new(60.0, 120.0, false, THRESHOLDS).hz() - 60.0).abs() < f32::EPSILON);
    assert!((RateRule::new(60.0, 60.0, false, THRESHOLDS).hz() - 60.0).abs() < f32::EPSILON);
    let mut rule = RateRule::new(59.94, 60.0, false, THRESHOLDS);
    assert!((rule.hz() - 59.94).abs() < f32::EPSILON);
    assert_eq!(rule.set_limit(f32::INFINITY), None);
}

#[test]
fn a_lower_limit_applies_at_once() {
    let mut rule = RateRule::new(120.0, f32::INFINITY, false, THRESHOLDS);
    assert_eq!(rule.set_limit(60.0), Some(Step::Rate(60.0)));
    assert_eq!(rule.set_limit(30.0), Some(Step::Rate(30.0)));
    assert_eq!(rule.set_limit(30.0), None);
    // A higher limit applies at once while the rule was held at the old one.
    assert_eq!(rule.set_limit(f32::INFINITY), Some(Step::Rate(120.0)));
}

#[test]
fn a_higher_limit_waits_for_a_rule_that_stepped_down() {
    let mut rule = RateRule::new(120.0, 60.0, false, THRESHOLDS);
    let steps = feed(&mut rule, (0..60).map(|_| at(25.0, 20.0, 20.0)));
    assert_eq!(steps, vec![(59, Step::Rate(40.0))]);
    assert_eq!(rule.set_limit(f32::INFINITY), None);
    assert!((rule.hz() - 40.0).abs() < f32::EPSILON);
    // A lower limit than the stepped-down rate still applies at once.
    assert_eq!(rule.set_limit(30.0), Some(Step::Rate(30.0)));
}
