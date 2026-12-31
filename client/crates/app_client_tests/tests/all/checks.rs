//! The segment and step checks, the check times and checking a whole recording
//! (docs/vellum-3d.md, "Interface checks" and "Test speed"), on the three-beat script of the
//! script clock's tests, played by the test driver.

use super::flat_layer::prompt_button;
use super::prompts::deciding;
use crate::common::{MS, before, emerge, resolve, three_beats};
use app_client::Input;
use app_client::driver::{Checked, Mode, Page, Recording};
use game_play::play::record::{
    Cause, MotionRevision, MoveKey, Planted, ScriptRecord, SegmentRecord, StepRecord,
};
use game_play::verbs::Interval;
use game_probe::agent::steps::{crowded, no_jumps, rests_in_place};
use game_table::table::Table;
use glam::Vec3;
use kit_base::pose::{Curve, Pose, Segment};
use kit_probe::agent::{Context, Fault, Rule};
use kit_ui::input::{Insets, Size};
use vellum_card_records::{TokenMakers, fixture_message};
use vellum_protocol::ipc::FixtureMessage;
use vellum_protocol::prompt::{ButtonId, Purpose};
use vellum_protocol::protocol::{Side, Why, ZoneName};
use vellum_protocol::script::Verb;
use vellum_protocol::testing::{self, ViewBuilder};

const SIZE: Size = Size {
    width: 1440.0,
    height: 900.0,
};

/// The table before, then the three-beat script with its timings: the Plains flies from the hand
/// to the battlefield, a Soldier token appears, and the Angel's sickness wears off as the Island
/// taps. The script starts 400 ms in, when the recorded reply to the first view is given.
fn page() -> Page {
    page_with_flight_duration(420.0)
}

fn page_with_flight_duration(duration: f64) -> Page {
    let (start, cards) = before();
    let (mut after, mut timings) = three_beats(&start, cards);
    timings[0].duration = duration;
    after
        .view
        .script
        .as_mut()
        .expect("the three-beat view has a script")
        .timing = timings;
    let mut messages = vec![
        FixtureMessage::game_update(&start),
        FixtureMessage::game_update(&after),
    ];
    messages.insert(0, fixture_message(&messages, TokenMakers::NONE));
    let recording = Recording(messages);
    Page::new(crate::test_data::data(), recording.into(), Side::YOU, SIZE)
        .expect("the views can be read")
        .named("three-beats")
}

/// When the Plains is in the middle of its flight: 210 ms into the script.
const MID_FLIGHT: u64 = 610 * MS;

/// The faults `rule` found.
fn of(checked: &Checked, rule: Rule) -> Vec<&Fault> {
    checked
        .faults
        .iter()
        .filter(|fault| fault.rule == rule)
        .collect()
}

fn printed(fault: &Fault) -> String {
    game_probe::agent::print_fault(
        fault,
        "three-beats",
        Side::YOU,
        &Context {
            size_class: crate::REGULAR,
            audit: crate::test_data::data().audit,
            checks: crate::test_data::data()
                .profiles
                .for_size_class(crate::REGULAR)
                .checks,
            size: SIZE,
            safe_area: Insets::default(),
            at: fault.at,
        },
    )
}

/// The three-beat script with `kind` planted at `at`, checked at the check times.
fn planted(kind: Planted, at: u64) -> Checked {
    let mut page = page();
    page.plant(kind, at).expect("a script plays then");
    page.check_all(Mode::AtCheckTimes)
}

/// Each fault of `checked`, as the rule and the elements it names.
fn keys(checked: &Checked) -> Vec<(Rule, Vec<String>)> {
    checked
        .faults
        .iter()
        .map(|fault| {
            (
                fault.rule,
                fault.elements.iter().map(|e| e.locator.clone()).collect(),
            )
        })
        .collect()
}

/// The board as it was before a priority's payments moved onto cards and life totals: a button
/// that answers with an option, above the one that passes.
#[test]
fn an_option_button_beside_pass_at_a_priority_is_a_fault() {
    let prompt = testing::prompt(
        Purpose::Priority,
        "",
        vec![
            prompt_button(ButtonId::Option { index: 0 }, "{W} End this effect", false),
            prompt_button(ButtonId::Decline, "Next", true),
        ],
        testing::one_pick(),
    );
    let Input::Update(update) = deciding(&ViewBuilder::new(), prompt, Vec::new()) else {
        unreachable!("deciding supplies an update")
    };
    let mut messages = vec![FixtureMessage::game_update(&update)];
    messages.insert(0, fixture_message(&messages, TokenMakers::NONE));
    let data = crate::test_data::data();
    let mut page = Page::new(data, Recording(messages).into(), Side::YOU, SIZE)
        .expect("the view can be read");

    let checked = page.check_all(Mode::AtCheckTimes);

    assert_eq!(of(&checked, Rule::BesidePass).len(), 1);
    assert!(checked.judged.of(Rule::BesidePass).elements >= 2);
}

#[test]
fn the_three_beat_script_has_no_fault() {
    let checked = page().check_all(Mode::AtCheckTimes);
    let printed: Vec<String> = checked.faults.iter().map(printed).collect();
    assert!(printed.is_empty(), "{}", printed.join("\n"));
}

#[test]
fn extending_a_flight_adds_visibility_samples_with_the_same_audit_work() {
    let short = page().check_all(Mode::AtCheckTimes);
    let mut long = page_with_flight_duration(1_429.0);
    let checked = long.check_all(Mode::AtCheckTimes);
    assert!(checked.visibility_only_frames > short.visibility_only_frames);
    assert_eq!(
        checked.frames - checked.visibility_only_frames,
        short.frames - short.visibility_only_frames
    );

    long.plant(Planted::Unseen, MID_FLIGHT)
        .expect("a flight plays then");
    let sparse = long.check_all(Mode::AtCheckTimes);
    let every = long.check_all(Mode::EveryTick);
    assert_eq!(of(&sparse, Rule::StepShown).len(), 1);
    assert_eq!(of(&sparse, Rule::StepShown), of(&every, Rule::StepShown));
}

#[test]
fn the_check_times_hold_each_segment_and_step_edge() {
    let times = page().check_times();
    // The script starts at 400 ms; the flight lasts 420 ms, so its start, apex and end.
    for t in [400, 610, 820] {
        assert!(
            times.contains(&(t * MS)),
            "{t} ms is a check time: {times:?}"
        );
    }
    // The token's appearance ends 300 ms after the flight, and the tap 150 ms after that.
    for t in [1120, 1270] {
        assert!(
            times.contains(&(t * MS)),
            "{t} ms is a check time: {times:?}"
        );
    }
    assert!(
        times.windows(2).all(|pair| pair[0] < pair[1]),
        "in order, each once"
    );
}

#[test]
fn a_planted_jump_fails_no_jumps() {
    let checked = planted(Planted::Jump, MID_FLIGHT);
    let jumps = of(&checked, Rule::Jump);
    assert!(!jumps.is_empty(), "the jump is found: {:?}", checked.faults);
    let jump = jumps[0];
    assert!(
        jump.elements[0].locator.contains("Plains"),
        "it names the card that jumped: {}",
        printed(jump)
    );
    assert_eq!(jump.at, MID_FLIGHT, "it names the moment of the jump");
    assert!(printed(jump).contains("t=610ms"), "{}", printed(jump));
}

#[test]
fn an_object_left_off_its_placement_fails_rest_equals_placement() {
    let checked = planted(Planted::OffPlacement, MID_FLIGHT);
    let faults = of(&checked, Rule::RestPlacement);
    assert_eq!(faults.len(), 1, "{:?}", checked.faults);
    assert!(
        faults[0].message.contains("Plains"),
        "{}",
        printed(faults[0])
    );
    // The script ends 870 ms after it starts.
    assert_eq!(faults[0].at, 1270 * MS, "{}", printed(faults[0]));
}

#[test]
fn a_verb_played_short_fails_the_step_time() {
    let checked = planted(Planted::Duration, MID_FLIGHT);
    let faults = of(&checked, Rule::StepTime);
    assert_eq!(faults.len(), 1, "{:?}", checked.faults);
    assert!(
        faults[0]
            .message
            .contains("moved for 210 ms in step:2.0.0 (fly), which lasts 420 ms"),
        "{}",
        printed(faults[0])
    );
}

#[test]
fn a_step_whose_subject_is_outside_the_window_fails_every_step_shown() {
    let checked = planted(Planted::Unseen, MID_FLIGHT);
    let faults = of(&checked, Rule::StepShown);
    assert_eq!(faults.len(), 1, "{:?}", checked.faults);
    let fault = faults[0];
    assert!(
        fault.message.contains("step:2.0.0 (fly)"),
        "{}",
        printed(fault)
    );
    assert_eq!(
        fault.at,
        400 * MS,
        "the moment the step begins: {}",
        printed(fault)
    );
}

#[test]
fn four_moves_beginning_at_once_fail_not_crowded() {
    let checked = planted(Planted::Crowded, MID_FLIGHT);
    let faults = of(&checked, Rule::Crowded);
    assert_eq!(faults.len(), 1, "{:?}", checked.faults);
    assert!(
        faults[0].message.contains("beat 1"),
        "{}",
        printed(faults[0])
    );
    assert_eq!(faults[0].at, 400 * MS);
}

/// A step of the first beat that starts at `from` milliseconds and flies a card in from `zone`.
fn flight(from: u64, zone: ZoneName, why: Why) -> StepRecord {
    StepRecord {
        view: 1,
        beat: 0,
        index: 0,
        verb: Verb::Fly,
        subject: None,
        from: from * MS,
        to: (from + 400) * MS,
        timed: 400 * MS,
        key: Some(MoveKey {
            verb: Verb::Fly,
            from: Some(zone),
            to: Some(ZoneName::Battlefield),
            why: Some(why),
        }),
        cues: [None, None],
    }
}

/// A script that started at 0, with `steps` and `segments`.
fn script(steps: Vec<StepRecord>, segments: Vec<SegmentRecord>) -> ScriptRecord {
    ScriptRecord {
        pauses: Vec::new(),
        start: Some(0),
        rate: 1,
        end: 1000 * MS,
        steps,
        segments,
        previous_motion: Vec::new(),
        finals: Vec::new(),
        effects: Vec::new(),
    }
}

#[test]
fn moves_of_one_kind_together_are_not_crowded_and_four_kinds_are() {
    let same: Vec<StepRecord> = (0..4)
        .map(|_| flight(0, ZoneName::Hand, Why::Play))
        .collect();
    assert!(
        crowded(&script(same, Vec::new()), crate::test_data::data().audit).is_empty(),
        "four of one move read as one"
    );
    let mixed = vec![
        flight(0, ZoneName::Hand, Why::Play),
        flight(20, ZoneName::Library, Why::Play),
        flight(40, ZoneName::Graveyard, Why::Play),
        flight(60, ZoneName::Exile, Why::Play),
    ];
    assert_eq!(
        crowded(
            &script(mixed.clone(), Vec::new()),
            crate::test_data::data().audit
        )
        .len(),
        1
    );
    let mut apart = mixed;
    apart[3].from = 200 * MS;
    assert!(
        crowded(&script(apart, Vec::new()), crate::test_data::data().audit).is_empty(),
        "the fourth begins 200 ms later"
    );
}

#[test]
fn two_segments_that_do_not_meet_fail_no_jumps() {
    let pose = |x: f32| Pose {
        position: Vec3::new(x, 0.0, 0.0),
        ..Pose::default()
    };
    let segment = |start: u64, from: f32, to: f32| {
        Segment::between(
            pose(from),
            pose(to),
            Interval {
                from: start * MS,
                to: (start + 200) * MS,
            },
            Curve::LINEAR,
        )
    };
    let steps = vec![
        flight(0, ZoneName::Hand, Why::Play),
        flight(200, ZoneName::Hand, Why::Play),
    ];
    let record = |segment, step| SegmentRecord {
        slot: 3,
        cause: Cause::Verb(step),
        segment,
    };
    let meeting = script(
        steps.clone(),
        vec![
            record(segment(0, 0.0, 50.0), 0),
            record(segment(200, 50.0, 90.0), 1),
        ],
    );
    assert!(no_jumps(&meeting).is_empty());
    // A layout computed again leaves a resting pose a fraction of a millimetre off: no one sees
    // a jump, and a report would read "jumped 0 mm".
    let drifted = script(
        steps.clone(),
        vec![
            record(segment(0, 0.0, 50.0), 0),
            record(segment(200, 50.2, 90.0), 1),
        ],
    );
    assert!(no_jumps(&drifted).is_empty());
    let apart = script(
        steps,
        vec![
            record(segment(0, 0.0, 50.0), 0),
            record(segment(200, 60.0, 90.0), 1),
        ],
    );
    let found = no_jumps(&apart);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].slots, vec![3]);
    assert_eq!(found[0].at, 200 * MS);
    assert!(
        found[0]
            .message
            .contains("jumped 10 mm as step:1.0.0 (fly) began"),
        "{found:?}"
    );

    let mut after_jump = meeting.clone();
    after_jump.previous_motion.push(MotionRevision {
        until: 250 * MS,
        segments: apart.segments.clone(),
    });
    assert_eq!(
        no_jumps(&after_jump),
        found,
        "the earlier jump still counts"
    );

    let mut before_jump = apart;
    before_jump.previous_motion.push(MotionRevision {
        until: 150 * MS,
        segments: meeting.segments,
    });
    assert_eq!(no_jumps(&before_jump), found, "the later jump still counts");
}

#[test]
fn the_check_times_find_every_fault_that_every_tick_finds() {
    let mut frames = None;
    for kind in [
        Planted::Jump,
        Planted::OffPlacement,
        Planted::Duration,
        Planted::Unseen,
        Planted::Crowded,
    ] {
        for at in [450, MID_FLIGHT / MS, 900, 1200] {
            let mut page = page();
            page.plant(kind, at * MS).expect("a script plays then");
            let sparse = page.check_all(Mode::AtCheckTimes);
            let every = page.check_all(Mode::EveryTick);
            let found = keys(&sparse);
            for key in keys(&every) {
                assert!(
                    found.contains(&key),
                    "{kind:?} at {at} ms: every tick finds {key:?}, the check times do not: {:?}",
                    sparse.faults
                );
            }
            frames.get_or_insert((sparse.frames, every.frames));
        }
    }
    let (sparse, every) = frames.expect("checked");
    eprintln!(
        "frames evaluated on the three-beat script: {sparse} at the check times, {every} on every tick"
    );
}

#[test]
fn an_ability_that_goes_on_the_stack_and_resolves_has_no_fault() {
    // Rest equals placement and no duplicates hold for the ability's card at every check time.
    let (start, cards) = before();
    let (mut emerged, timings) = emerge(&start, cards, 5);
    emerged.view.script.as_mut().expect("a script").timing = timings;
    let (mut resolved, timings) = resolve(&emerged, 5);
    resolved.view.script.as_mut().expect("a script").timing = timings;
    let mut messages = vec![
        FixtureMessage::game_update(&start),
        FixtureMessage::game_update(&emerged),
        FixtureMessage::game_update(&resolved),
    ];
    messages.insert(0, fixture_message(&messages, TokenMakers::NONE));
    let mut page = Page::new(
        crate::test_data::data(),
        Recording(messages).into(),
        Side::YOU,
        SIZE,
    )
    .expect("the views can be read")
    .named("abilities");
    let checked = page.check_all(Mode::AtCheckTimes);
    let printed: Vec<String> = checked.faults.iter().map(printed).collect();
    assert!(printed.is_empty(), "{}", printed.join("\n"));
}

#[test]
fn a_flight_back_to_where_it_started_rests_in_place() {
    let pose = |x: f32| Pose {
        position: Vec3::new(x, 0.0, 0.0),
        ..Pose::default()
    };
    let leg = |start: u64, from: f32, to: f32| SegmentRecord {
        slot: 3,
        cause: Cause::Verb(0),
        segment: Segment::between(
            pose(from),
            pose(to),
            Interval {
                from: start * MS,
                to: (start + 200) * MS,
            },
            Curve::LINEAR,
        ),
    };
    let step = StepRecord {
        subject: Some(3),
        ..flight(0, ZoneName::Graveyard, Why::Exile)
    };
    let table = Table::new(
        crate::test_data::data(),
        game_table::table::Window::default(),
    );
    let camera = table.camera();
    let there_and_back = script(
        vec![step.clone()],
        vec![leg(0, 0.0, 50.0), leg(200, 50.0, 0.0)],
    );
    assert!(rests_in_place(
        &there_and_back,
        0,
        camera,
        crate::test_data::data().audit
    ));
    let away = script(vec![step], vec![leg(0, 0.0, 50.0)]);
    assert!(!rests_in_place(
        &away,
        0,
        camera,
        crate::test_data::data().audit
    ));
}

#[test]
fn shared_frame_check_reuse_matches_standalone_checks() {
    let mut page = page();
    let context = page.context();
    let mut standalone_faults = Vec::new();
    let mut observed = 0;
    let checked = page.check_observing(Mode::EveryTick, |frame| {
        observed += 1;
        standalone_faults.extend(game_probe::agent::check(frame, &context));
    });
    assert!(observed > 0);
    assert!(standalone_faults.is_empty(), "{standalone_faults:#?}");
    assert!(checked.faults.is_empty(), "{:#?}", checked.faults);

    // Consecutive `Page::frame` calls at a settled timestamp keep the exact same resolved tree.
    let mut settled = self::page();
    settled.still();
    let first = settled.frame().resolved.clone();
    let second = settled.frame().resolved.clone();
    assert_eq!(first, second);
}

/// The Plains flies for 400 ms. The discard starts with it or after the other
/// beats. A later draw starts after both sampling windows have closed.
fn visibility_page(together: bool, delay: f64, duration: f64) -> Page {
    let (start, cards) = before();
    let (mut after, mut timings) = three_beats(&start, cards);
    let mut script = after.view.script.take().expect("the three beats");
    timings[0].duration = 400.0;
    let (mut both, mut extra) = crate::common::discard(&after, cards);
    let discard = both.view.script.take().expect("a discard").beats.remove(0);
    extra[0].duration = duration;
    extra[0].delay = delay;
    if together {
        script.beats[0].extend(discard);
        timings.insert(1, extra.remove(0));
    } else {
        script.beats.push(discard);
        timings.extend(extra);
    }
    script.timing = timings;
    both.view.script = Some(script);
    let (mut draw, timings) = crate::common::draw(&both, cards);
    draw.view.script.as_mut().expect("a draw").timing = timings;
    let mut messages = Vec::from([&start, &both, &draw].map(FixtureMessage::game_update));
    messages.insert(0, fixture_message(&messages, TokenMakers::NONE));
    let mut page = Page::new(
        crate::test_data::data(),
        Recording(messages).into(),
        Side::YOU,
        SIZE,
    )
    .expect("the views can be read");
    page.set_tick(app_client::driver::Duration(50 * MS));
    page.plant(Planted::Unseen, 750 * MS)
        .expect("the Plains is flying");
    page
}

#[test]
fn visibility_samples_each_flight_until_its_own_window_closes() {
    // With a 50 ms tick and a 150 ms tail, the two flights contribute 11 and
    // 9 samples. The final draw contributes 9 through the end of the recording.
    for (together, frames, visibility_only, ticks) in [(false, 37, 20, 48), (true, 29, 12, 42)] {
        let mut page = visibility_page(together, 0.0, 300.0);
        let sparse = page.check_all(Mode::AtCheckTimes);
        let every = page.check_all(Mode::EveryTick);
        assert_eq!(
            (sparse.frames, sparse.visibility_only_frames),
            (frames, visibility_only)
        );
        assert_eq!((every.frames, every.visibility_only_frames), (ticks, 0));
        for checked in [&sparse, &every] {
            let count = checked.judged.of(Rule::StepShown);
            assert_eq!((count.elements, count.frames), (3, 29));
            let faults = of(checked, Rule::StepShown);
            assert_eq!(faults.len(), 1);
            assert_eq!(faults[0].at, 400 * MS);
            assert_eq!(faults[0].elements[0].locator, "card \"Plains\" #5");
            assert!(faults[0].message.contains("was seen in 0 of 9 frames"));
        }
        assert_eq!(of(&sparse, Rule::StepShown), of(&every, Rule::StepShown));
        assert_eq!(
            page.check_over_time_both(),
            (
                page.check_over_time(Mode::AtCheckTimes),
                page.check_over_time(Mode::EveryTick)
            )
        );
    }
}

#[test]
fn a_flight_ending_on_its_only_tick_is_judged() {
    // The discard plays from 449 to 450 ms. Only the tick at its end can
    // qualify it for judging. Its tail includes 500 and 550 ms but excludes
    // 600 ms, even though the Plains still needs a sample then.
    let mut page = visibility_page(true, 49.0, 1.0);
    let discard = &page.steps()[1];
    assert_eq!((discard.from, discard.to), (449 * MS, 450 * MS));
    for mode in [Mode::AtCheckTimes, Mode::EveryTick] {
        let count = page.check_all(mode).judged.of(Rule::StepShown);
        assert_eq!((count.elements, count.frames), (3, 11 + 3 + 9));
    }
}

/// The previous unmerged `schedule::sampled` definition, returning both the exact set of
/// times and the number of `BTreeSet::insert` operations it performed.
fn previous_sampled(
    windows: &[(u64, u64)],
    tick: u64,
    end: u64,
) -> (std::collections::BTreeSet<u64>, usize) {
    let mut times = std::collections::BTreeSet::new();
    let mut inserts = 0;
    for &(from, until) in windows {
        let mut t = from.div_ceil(tick) * tick;
        while t < until && t <= end {
            times.insert(t);
            inserts += 1;
            t += tick;
        }
        if from <= end && end < until {
            times.insert(end);
            inserts += 1;
        }
    }
    (times, inserts)
}

/// The previous `CheckSchedule::visibility_only_frames` definition over `windows`.
fn previous_visibility_only_count(
    windows: &[(u64, u64)],
    sampled: &std::collections::BTreeSet<u64>,
    checked: &std::collections::BTreeSet<u64>,
    naming: &std::collections::BTreeSet<u64>,
    tick: u64,
    end: u64,
) -> usize {
    let all: std::collections::BTreeSet<u64> = checked
        .iter()
        .chain(naming)
        .chain(sampled)
        .copied()
        .collect();
    let mut sorted = windows.to_vec();
    sorted.sort_unstable();
    let mut iter = sorted.into_iter().peekable();
    let mut until = 0;
    all.into_iter()
        .filter(|&time| {
            while let Some((_, ends)) = iter.next_if(|&(from, _)| from <= time) {
                until = until.max(ends);
            }
            time < until
                && time <= end
                && (time.is_multiple_of(tick) || time == end)
                && sampled.contains(&time)
                && !checked.contains(&time)
                && !naming.contains(&time)
        })
        .count()
}

struct ScheduleCase<'a> {
    name: &'a str,
    windows: &'a [(u64, u64)],
    tick: u64,
    end: u64,
    checked: &'a [u64],
    naming: &'a [u64],
}

#[test]
fn sampled_and_visibility_only_match_previous_definition() {
    use game_probe::agent::schedule::sampled;
    use std::collections::BTreeSet;

    let cases = [
        ScheduleCase {
            name: "nested windows with final partial tick",
            windows: &[(31, 40), (10, 30), (12, 18)],
            tick: 5,
            end: 34,
            checked: &[10],
            naming: &[15],
        },
        ScheduleCase {
            name: "touching windows ending at partial tick",
            windows: &[(0, 10), (10, 20), (20, 30)],
            tick: 5,
            end: 23,
            checked: &[0, 10],
            naming: &[15],
        },
        ScheduleCase {
            name: "touching windows right at on-grid end",
            windows: &[(10, 20), (20, 30)],
            tick: 5,
            end: 20,
            checked: &[10],
            naming: &[20],
        },
        ScheduleCase {
            name: "empty and inverted windows",
            windows: &[(10, 10), (25, 20), (40, 50)],
            tick: 5,
            end: 34,
            checked: &[10],
            naming: &[],
        },
        ScheduleCase {
            name: "window with no grid tick and partial end inside",
            windows: &[(11, 14)],
            tick: 5,
            end: 13,
            checked: &[],
            naming: &[],
        },
        ScheduleCase {
            name: "window with no grid tick and end after",
            windows: &[(11, 14)],
            tick: 5,
            end: 20,
            checked: &[],
            naming: &[],
        },
        ScheduleCase {
            name: "overlapping windows with named and checked frames",
            windows: &[(5, 35), (10, 25), (15, 45), (0, 12)],
            tick: 5,
            end: 42,
            checked: &[5, 15, 30, 42],
            naming: &[10, 20, 42],
        },
        ScheduleCase {
            name: "disjoint windows",
            windows: &[(0, 12), (20, 32), (45, 55)],
            tick: 5,
            end: 60,
            checked: &[0, 25],
            naming: &[50],
        },
    ];

    for case in cases {
        let (expected_times, _) = previous_sampled(case.windows, case.tick, case.end);
        let actual_times = sampled(case.windows.iter().copied(), case.tick, case.end);
        assert_eq!(actual_times, expected_times, "{}", case.name);

        let checked: BTreeSet<u64> = case.checked.iter().copied().collect();
        let naming: BTreeSet<u64> = case.naming.iter().copied().collect();
        let expected_vis = previous_visibility_only_count(
            case.windows,
            &expected_times,
            &checked,
            &naming,
            case.tick,
            case.end,
        );
        let actual_vis = actual_times
            .iter()
            .filter(|time| !checked.contains(time) && !naming.contains(time))
            .count();
        assert_eq!(actual_vis, expected_vis, "{}", case.name);
    }

    // Overlapping windows previously reinserted every shared tick once per window.
    let overlapping: Vec<(u64, u64)> = (0..10).map(|i| (i * 5, 100 - i * 5)).collect();
    let (overlap_times, prev_overlap_inserts) = previous_sampled(&overlapping, 5, 100);
    assert_eq!(sampled(overlapping.iter().copied(), 5, 100), overlap_times);
    assert!(overlap_times.len() < prev_overlap_inserts);

    // Disjoint windows produce identical times and insertion counts.
    let disjoint: Vec<(u64, u64)> = (0..5).map(|i| (i * 40, i * 40 + 20)).collect();
    let (disjoint_times, prev_disjoint_inserts) = previous_sampled(&disjoint, 5, 200);
    assert_eq!(sampled(disjoint.iter().copied(), 5, 200), disjoint_times);
    assert_eq!(disjoint_times.len(), prev_disjoint_inserts);
}
