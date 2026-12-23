//! Short flights must be judged over their motion, including their eased ends.

use game_play::play::record::StepRecord;
use game_probe::agent::steps::{Sample, settled, step_shown};
use kit_ui::input::Rect;
use vellum_protocol::script::Verb;

#[test]
fn short_eased_flight_passes_but_a_brief_move_still_fails() {
    let end = 240_000_000;
    let step = StepRecord {
        view: 1,
        beat: 0,
        index: 0,
        verb: Verb::Fly,
        subject: Some(1),
        from: 0,
        to: end,
        timed: end,
        key: None,
        cues: [None; 2],
    };
    let samples = |jump: bool| {
        (0..=24)
            .map(|i| {
                let u = i as f32 / 24.0;
                let progress = if jump {
                    if i < 12 { 0.0 } else { 1.0 }
                } else {
                    u * u * (3.0 - 2.0 * u)
                };
                Sample {
                    t: i * 10_000_000,
                    rect: Rect {
                        x: 4.1 * progress,
                        y: 0.0,
                        width: 14.0,
                        height: 10.0,
                    },
                    seen: true,
                    hidden: None,
                }
            })
            .collect::<Vec<_>>()
    };
    let audit = crate::test_data::data().audit;
    assert_eq!(step_shown(&step, 0, end, &samples(false), audit), None);
    assert!(step_shown(&step, 0, end, &samples(true), audit).is_some());
}

/// `frames` samples 10 ms apart of a card that moves as `x` says and is seen as `seen` says.
fn frames(frames: u64, x: impl Fn(f32) -> f32, seen: impl Fn(u64) -> bool) -> Vec<Sample> {
    (0..=frames)
        .map(|i| Sample {
            t: i * 10_000_000,
            rect: Rect {
                x: x(i as f32 / frames as f32),
                y: 0.0,
                width: 14.0,
                height: 10.0,
            },
            seen: seen(i),
            hidden: (!seen(i)).then_some("covered"),
        })
        .collect()
}

fn step(verb: Verb, to: u64) -> StepRecord {
    StepRecord {
        view: 1,
        beat: 0,
        index: 0,
        verb,
        subject: Some(1),
        from: 0,
        to,
        timed: to,
        key: None,
        cues: [None; 2],
    }
}

/// The check pass takes no more samples of a move once it is settled, but its last. Whatever the
/// frames left out would have shown, the full samples must then pass too.
#[test]
fn a_settled_move_passes_with_every_sample_and_with_only_its_last() {
    let audit = crate::test_data::data().audit;
    let count = 40;
    let to = count * 10_000_000;
    let step = step(Verb::Fly, to);
    let ease = |u: f32| u * u * (3.0 - 2.0 * u);
    let mut settled_early = 0;
    for distance in [0.0, 3.0, 9.0, 12.0, 300.0] {
        for hidden_from in [0, 10, 21, 30, count + 1] {
            for jump in [false, true] {
                let x = |u: f32| distance * if jump { u.round() } else { ease(u) };
                let samples = frames(count, x, |i| i < hidden_from);
                let ticks = samples.len();
                let Some(at) = (1..ticks)
                    .find(|&taken| settled(&step, (0, to), ticks, &samples[..taken], audit))
                else {
                    continue;
                };
                settled_early += 1;
                let mut taken = samples[..at].to_vec();
                taken.push(samples[ticks - 1]);
                if step_shown(&step, 0, to, &taken, audit).is_none() {
                    let every = step_shown(&step, 0, to, &samples, audit);
                    assert_eq!(every, None, "{distance} points, hidden from {hidden_from}");
                }
            }
        }
    }
    assert!(settled_early > 0, "no move settled before its last frame");
}

/// A move seen in under half its frames so far may still fail, and one that has barely moved may
/// never leave.
#[test]
fn a_move_that_may_still_fail_is_not_settled() {
    let audit = crate::test_data::data().audit;
    let step = step(Verb::Fly, 400_000_000);
    let settles = |samples: &[Sample]| settled(&step, (0, step.to), 41, samples, audit);
    let across = |u: f32| 300.0 * u;
    assert!(!settles(&frames(40, across, |i| i < 15)));
    assert!(!settles(&frames(40, |u| 2.0 * u, |_| true)));
    assert!(!settles(&frames(40, across, |_| true)[..10]));
    assert!(settles(&frames(40, across, |_| true)[..30]));
}

/// An appearance is judged once it is whole, so being seen before then settles nothing.
#[test]
fn an_appearance_settles_on_the_first_whole_frame_that_sees_it() {
    let audit = crate::test_data::data().audit;
    let step = step(Verb::Appear, 100_000_000);
    let settles = |samples: &[Sample]| settled(&step, (0, step.to), 11, samples, audit);
    let samples = frames(20, |_| 0.0, |i| i != 10);
    assert!(!settles(&samples[..11]));
    assert!(settles(&samples[..12]));
}
