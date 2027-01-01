//! Every script of every recording, from both seats, replays to the table of the view it came
//! with (`vellum_protocol::script::replay::check`), played over the table the script before it
//! ended on, as the client plays it. The session checks each script it builds against its own
//! table in a debug build, but a recording is what a client receives, after whatever made it
//! (a spec moment's stand-in, a stress board) has changed the views.

use vellum_inspect::{pages, recordings};
use vellum_protocol::Seat;
use vellum_protocol::protocol::Side;
use vellum_protocol::script::{Table, replay};

#[test]
fn every_script_replays_to_its_view() {
    let mut failures = Vec::new();
    for (name, seat) in recordings::names().expect("the recordings pack is readable") {
        let side = if seat == Seat::P0 {
            Side::YOU
        } else {
            Side::OPPONENT
        };
        // A recording that could not be recorded fails the interface tests instead.
        let Ok(recording) = pages::uncached_recording(&name, side) else {
            continue;
        };
        let views = recording.views().expect("a recording's views are views");
        // The table the scripts so far leave, with their abilities' numbers. None before the
        // first script that resets.
        let mut followed: Option<Table> = None;
        for (at, update) in views.iter().enumerate() {
            let view = &update.view;
            let Some(script) = &view.script else {
                failures.push(format!("{name} {seat:?} view {at}: the view has no script"));
                break;
            };
            let after = Table::of(view);
            let before = match (followed.take(), &script.reset) {
                (_, Some(_)) => after.clone(),
                (Some(table), None) => table,
                (None, None) => {
                    failures.push(format!("{name} {seat:?} view {at}: no reset came before"));
                    break;
                }
            };
            if let Some(failure) = replay::check(before.clone(), script, &after) {
                failures.push(format!("{name} {seat:?} view {at}: {failure}"));
                break;
            }
            followed = replay::replay(before, script).ok();
        }
    }
    assert!(
        failures.is_empty(),
        "{} recordings have a script that does not replay:\n{}",
        failures.len(),
        failures.join("\n\n")
    );
}

/// A fixture listed in `client_end_presses` has the inspector press a control once its replay
/// has played every view. A press that sends a command the recording has no answer for panics,
/// and then the fixture cannot be listed, drawn or filmed from the first seat.
#[test]
fn every_end_press_is_answered_by_its_recording() {
    use app_client::driver::Page;
    use kit_base::data::profiles::SizeClass;
    use vellum_inspect::pages::Recorded;

    let text = vellum_test_files::read_to_string("data/client/fixtures.json")
        .expect("the fixture definitions are readable");
    let definitions: serde_json::Value = serde_json::from_str(&text).expect("they are JSON");
    let presses = definitions["client_end_presses"]
        .as_object()
        .expect("a map of end presses");
    let failed: Vec<&String> = presses
        .keys()
        .filter(|name| {
            std::panic::catch_unwind(|| {
                Page::fixture(name, Side::YOU, SizeClass::Regular).moments();
            })
            .is_err()
        })
        .collect();
    assert!(
        failed.is_empty(),
        "these end presses fail; each panic above says why: {failed:?}"
    );
}

/// The stress board starts many flights together. The runner normally filters out
/// their visibility faults, so compare the audits before that filter runs.
#[test]
fn overlapping_flights_keep_their_samples_and_fault_order() {
    use app_client::driver::{Mode, OVER_TIME, Page};
    use kit_base::data::profiles::SizeClass;
    use kit_probe::agent::Rule;
    use vellum_inspect::pages::Recorded;

    let mut page = Page::fixture("stress-verbs", Side::YOU, SizeClass::Regular);
    let (sparse, every) = page.check_over_time_both();
    let shown = sparse.judged.of(Rule::StepShown);
    assert!(shown.elements > 1);
    // A tick shared by several flights contributes one sample per visible subject.
    assert!(shown.frames > sparse.frames as u64);
    assert!(sparse.visibility_only_frames > 0);
    assert_eq!(shown, every.judged.of(Rule::StepShown));
    assert_eq!(every, page.check_over_time(Mode::EveryTick));

    let mut full = page.check_all(Mode::AtCheckTimes);
    full.faults.retain(|fault| OVER_TIME.contains(&fault.rule));
    assert_eq!(full.faults, sparse.faults);
    assert_eq!(full.frames, sparse.frames);
    assert_eq!(full.visibility_only_frames, sparse.visibility_only_frames);
    for rule in OVER_TIME {
        assert_eq!(full.judged.of(rule), sparse.judged.of(rule), "{rule:?}");
    }
}

#[test]
fn replay_arrows_match_separate_count_and_shape_checks() {
    use app_client::driver::{Duration, Mode, Page};
    use game_probe::agent::schedule;
    use kit_base::data::profiles::SizeClass;
    use kit_probe::agent::checks::{arrows_held, keep_arrows, lines_hold};
    use kit_probe::agent::{Count, Rule};
    use std::collections::BTreeSet;
    use vellum_inspect::pages::Recorded;

    for name in ["arrow-stacked", "arrow-target-leaves"] {
        let mut page = Page::fixture(name, Side::YOU, SizeClass::Regular);
        let tick = Duration::from_millis(16);
        page.set_tick(tick);
        let end = page.time_of(&"end".parse().unwrap()).unwrap();
        for (mode, times) in [
            (Mode::AtCheckTimes, page.check_times()),
            (Mode::EveryTick, schedule::every_tick(tick.0, end)),
        ] {
            let mut times = times.into_iter();
            let mut context = page.context();
            let mut kept = Vec::new();
            let mut count = Count::default();
            let mut faults = Vec::new();
            let mut seen = BTreeSet::new();
            let checked = page.check_observing(mode, |frame| {
                context.at = times.next().expect("each checked frame has a time");
                let held = arrows_held(&kept, frame);
                if held != 0 {
                    count.frames += 1;
                    count.elements += held as u64;
                    faults.extend(
                        lines_hold(&kept, frame, &context)
                            .into_iter()
                            .filter(|fault| seen.insert(fault.elements[0].locator.clone())),
                    );
                }
                keep_arrows(frame, &mut kept);
            });
            assert_eq!(times.next(), None, "{name} {mode:?}: unchecked time");
            assert!(count.frames > 0, "{name} {mode:?}: no shared arrows");
            assert_eq!(checked.line_pairs as u64, count.frames, "{name} {mode:?}");
            assert_eq!(checked.judged.of(Rule::LinesHold), count, "{name} {mode:?}");
            let reported: Vec<_> = checked
                .faults
                .into_iter()
                .filter(|fault| fault.rule == Rule::LinesHold)
                .collect();
            assert_eq!(reported, faults, "{name} {mode:?}");
        }
    }
}

/// Recordings with overlapping arrivals (`vellum-client-arrive`), prompts and overlapping
/// scripts play to the same end without building the moment list: the public schedule,
/// visibility samples, faults and `check_all_owned` match `check_all`, and the full named
/// replay still produces every view, prompt and step time.
#[test]
fn overlapping_arrivals_keep_schedule_samples_faults_and_named_times() {
    use app_client::driver::Page;
    use kit_base::data::profiles::SizeClass;
    use vellum_inspect::pages::Recorded;

    let size = Page::fixture("stress-verbs", Side::YOU, SizeClass::Regular).size();
    for name in [
        "story/game_play/undo-mid-flight",
        "pay-default",
        "stress-verbs",
    ] {
        assert_end_only_matches_full_replay(name, size);
    }
}

/// The check that a listed test runs finds its check times without drawing every tick. A badge
/// fades in from the first frame that finds its player the monarch or with the initiative, and a
/// prompt marks its cards from the first frame that finds the script ended while an effect still
/// plays, so a play-through that skipped those frames gave other check times.
#[test]
fn a_check_that_skips_frames_keeps_the_times_of_the_frames_that_start_a_motion() {
    use app_client::driver::Mode;
    use kit_probe::agent::Rule;
    use vellum_inspect::pages::Windows;
    use vellum_inspect::runner;

    for (recording, rest) in [
        (
            "palace-jailer/the-monarchs-draw-is-replaced-by-an-opponents-notion-thief",
            "you/852x393@3",
        ),
        (
            "caves-of-chaos-adventurer/taking-the-initiative-finishes-lost-mine-and-lets-caves-of-chaos-adventurer-cast-for-free-7",
            "you/1440x900",
        ),
        ("verbs-piles", "you/1920x1080"),
    ] {
        let name = format!("client:{recording}/{rest}");
        let tests = runner::tests(recording, Windows::All).expect("the tests are listed");
        let test = (tests.iter().find(|test| test.name() == name))
            .unwrap_or_else(|| panic!("no test is named {name}"));
        let mut page = test.page().expect("the recording opens");
        let full = page.check_all(Mode::AtCheckTimes);
        let quick = (test.page_for_checks().expect("the recording opens"))
            .check_all_owned(Mode::AtCheckTimes);
        assert_eq!(quick.faults, full.faults, "{name}: faults");
        assert_eq!(quick.frames, full.frames, "{name}: scheduled frames");
        assert_judged_alike(&name, &quick.judged, &full.judged);
        assert!(
            quick.judged.of(Rule::StepShown).frames < full.judged.of(Rule::StepShown).frames,
            "{name}: no sample was left out"
        );
    }
}

/// Asserts that a check that stops sampling a step once it is certain to pass judged as much as
/// one that takes every sample, other than those samples.
fn assert_judged_alike(
    name: &str,
    quick: &kit_probe::agent::Judged,
    full: &kit_probe::agent::Judged,
) {
    use kit_probe::agent::Rule;

    for rule in Rule::ALL {
        let (quick, full) = (quick.of(rule), full.of(rule));
        assert_eq!(quick.elements, full.elements, "{name}: {rule:?}");
        if rule == Rule::StepShown {
            assert!(quick.frames <= full.frames, "{name}: {rule:?}");
        } else {
            assert_eq!(quick.frames, full.frames, "{name}: {rule:?}");
        }
    }
}

fn open_replay_page(name: &str, size: kit_ui::input::Size) -> app_client::driver::Page {
    use app_client::settings::FontScale;
    use kit_base::data::profiles::SizeClass;
    use kit_ui::input::Tier;
    use vellum_inspect::locale::Locale;
    use vellum_inspect::scene::Scene;

    match Scene::open_with_settings(
        name,
        Side::YOU,
        Some(SizeClass::Regular),
        size,
        1.0,
        Tier::Baseline,
        Locale::English,
        FontScale::Normal,
    )
    .unwrap_or_else(|why| panic!("{name}: {why}"))
    {
        Scene::Recording(page) => *page,
        Scene::Story(_) => panic!("{name}: expected a recording scene"),
    }
}

fn assert_end_only_matches_full_replay(name: &str, size: kit_ui::input::Size) {
    use app_client::driver::{Mode, OVER_TIME};
    use app_client::settings::FontScale;
    use kit_probe::agent::Rule;
    use vellum_inspect::locale::Locale;
    use vellum_inspect::runner::Test;

    let mut page = open_replay_page(name, size);
    assert!(!page.has_moments(), "{name}: fresh page has no moments");

    let times = page.check_times();
    assert!(!page.has_moments(), "{name}: check_times built moments");
    let (scheduled_frames, vis_only) = page.scheduled_frame_counts();
    assert!(
        !page.has_moments(),
        "{name}: scheduled_frame_counts built moments"
    );

    let (sparse, every) = page.check_over_time_both();
    assert!(
        !page.has_moments(),
        "{name}: check_over_time_both built moments"
    );
    let full = page.check_all(Mode::AtCheckTimes);
    assert!(!page.has_moments(), "{name}: check_all built moments");

    let owned_page = if name.starts_with("story/") {
        open_replay_page(name, size)
    } else {
        Test {
            recording: name.to_owned(),
            seat: Side::YOU,
            size,
            scale: 1.0,
            profile: None,
            locale: Locale::English,
            font_scale: FontScale::Normal,
        }
        .page_for_checks()
        .unwrap_or_else(|why| panic!("{name}: {why}"))
    };
    assert!(!owned_page.has_moments(), "{name}: owned page has moments");
    let owned = owned_page.check_all_owned(Mode::AtCheckTimes);

    assert_eq!(owned.faults, full.faults, "{name}: owned vs full faults");
    assert_eq!(owned.frames, full.frames, "{name}: owned vs full frames");
    assert_eq!(
        owned.visibility_only_frames, full.visibility_only_frames,
        "{name}: owned vs full visibility_only_frames"
    );
    assert_eq!(
        owned.line_pairs, full.line_pairs,
        "{name}: owned vs full line_pairs"
    );
    assert_judged_alike(name, &owned.judged, &full.judged);
    assert_eq!(full.frames, scheduled_frames, "{name}: scheduled frames");
    assert_eq!(
        full.visibility_only_frames, vis_only,
        "{name}: scheduled visibility_only_frames"
    );

    let mut full_over_time = full.faults.clone();
    full_over_time.retain(|fault| OVER_TIME.contains(&fault.rule));
    assert_eq!(full_over_time, sparse.faults, "{name}: over-time faults");
    assert_eq!(full.frames, sparse.frames, "{name}: over-time frames");
    assert_eq!(
        full.visibility_only_frames, sparse.visibility_only_frames,
        "{name}: over-time visibility_only_frames"
    );
    assert_eq!(
        sparse.judged.of(Rule::StepShown),
        every.judged.of(Rule::StepShown),
        "{name}: visibility samples match every tick"
    );
    for rule in OVER_TIME {
        assert_eq!(
            full.judged.of(rule),
            sparse.judged.of(rule),
            "{name} {rule:?}"
        );
    }

    assert_named_moments_match_schedule(name, &mut page, &times);
}

fn assert_named_moments_match_schedule(
    name: &str,
    page: &mut app_client::driver::Page,
    times: &[u64],
) {
    use kit_probe::driver::Name;

    let moments = page.moments();
    assert!(page.has_moments(), "{name}: moments() builds moment list");
    assert_eq!(
        moments.first().map(|&(kind, at)| (kind, at.0)),
        Some((Name::Start, 0)),
        "{name}: starts at 0"
    );
    let Some(&(Name::End, end)) = moments.last() else {
        panic!("{name}: moments must end with Name::End");
    };
    assert!(!times.is_empty(), "{name}: schedule has check times");
    assert!(
        times.windows(2).all(|pair| pair[0] < pair[1]),
        "{name}: check times are strictly ordered"
    );
    assert!(
        times.last().copied().unwrap_or(0) <= end.0,
        "{name}: check times do not pass Name::End"
    );

    let named_steps: Vec<(Name, u64)> = moments
        .iter()
        .filter_map(|&(kind, at)| matches!(kind, Name::Step(..)).then_some((kind, at.0)))
        .collect();
    let listed_steps: Vec<(Name, u64)> = page
        .steps()
        .into_iter()
        .map(|step| (step.name, step.middle))
        .collect();
    assert_eq!(
        named_steps, listed_steps,
        "{name}: named step moments match Page::steps"
    );

    if name == "story/game_play/undo-mid-flight" {
        assert!(
            moments
                .iter()
                .any(|&(kind, _)| matches!(kind, Name::Prompt(_))),
            "{name}: includes prompt moments"
        );
        assert!(!named_steps.is_empty(), "{name}: includes step moments");
        let views = moments
            .iter()
            .filter(|&&(kind, _)| matches!(kind, Name::View(_)))
            .count();
        assert!(
            views >= 2,
            "{name}: has multiple views across the overlapping arrival"
        );
    }
}

fn test_resolved(
    id: u32,
    role: kit_frame::frame::Role,
    place: kit_frame::frame::Place,
    x: f32,
) -> kit_frame::frame::Resolved {
    kit_frame::frame::Resolved {
        id: kit_frame::frame::ElementId(id),
        parent: u32::MAX,
        role,
        name: kit_frame::frame::NameRef::default(),
        place,
        pose: None,
        corners: [
            glam::Vec2::new(x, 10.0),
            glam::Vec2::new(x + 63.0, 10.0),
            glam::Vec2::new(x + 63.0, 98.0),
            glam::Vec2::new(x, 98.0),
        ],
        depth: 0.0,
        opacity: 1.0,
        clip: None,
        interactive: false,
        state: kit_frame::frame::StateBits(0),
        face: None,
        count: 1,
        annotations: Default::default(),
    }
}

fn make_test_frame(elements: Vec<(&str, kit_frame::frame::Resolved)>) -> kit_frame::frame::Frame {
    let mut frame = kit_frame::frame::Frame::with_capacity(elements.len(), 0, 256);
    let mut builder = kit_frame::frame::FrameBuilder::new(
        &mut frame,
        kit_ui::input::Tier::Baseline,
        glam::Vec2::new(63.0, 88.0),
    );
    for (name, element) in elements {
        builder.resolved(name, element);
    }
    builder.finish();
    frame
}

fn visibility_audit() -> kit_base::data::Audit {
    kit_base::data::Audit {
        line_end_points: 1.0,
        line_reshape_points: 1.0,
        mark_points: 1.0,
        anchor_points: 1.0,
        step_ms: 100.0,
        step_points: 4.0,
        seen: 0.5,
        transparent: 0.05,
        crowded: 1.0,
    }
}

#[test]
fn visibility_samples_keep_the_coverage_boundary_and_pile_exceptions() {
    use game_probe::agent::steps::{Sample, Visibility, sample};
    use game_table::table::{Place, labels::OVERLAPPED};
    use kit_frame::frame::{Role, StateBits};
    use kit_scene::hit::{bounds, covered};
    use kit_ui::input::{Rect, Size};
    use vellum_protocol::protocol::ZoneName;

    let place = Place::SharedPile(ZoneName::Library).into();
    let card = test_resolved(1, Role::Card, place, 20.0);
    let top = test_resolved(2, Role::Card, place, 51.5);
    let mut clipped = test_resolved(3, Role::Card, place, 220.0);
    clipped.clip = Some(Rect {
        x: 230.0,
        y: 12.0,
        width: 25.0,
        height: 30.0,
    });
    let blocker = test_resolved(4, Role::Card, place, 246.0);
    let open = test_resolved(5, Role::Card, place, 400.0);
    let mut frame = make_test_frame(vec![
        ("copy", card),
        ("copy", top),
        ("clipped", clipped),
        ("blocker", blocker),
        ("open", open),
    ]);
    let size = Size {
        width: 1280.0,
        height: 720.0,
    };
    let audit = visibility_audit();
    let check = |frame: &kit_frame::frame::Frame, seen, hidden: Option<&'static str>| {
        let visibility = Visibility::new(frame);
        // Alternate the partially covered grids and an unobstructed card in one frame.
        for (slot, index) in [
            (1, Some(0)),
            (3, Some(2)),
            (5, Some(4)),
            (99, None),
            (1, Some(0)),
            (3, Some(2)),
        ] {
            let expected = index.map(|index| {
                let hidden = if index == 0 {
                    hidden
                } else {
                    (covered(frame, index) > 1.0 - seen).then_some("covered")
                };
                Sample {
                    t: 100,
                    rect: bounds(&frame.resolved[index as usize]),
                    seen: hidden.is_none(),
                    hidden,
                }
            });
            assert_eq!(
                sample(
                    &visibility,
                    slot,
                    100,
                    size,
                    kit_base::data::Audit { seen, ..audit }
                ),
                expected,
                "slot {slot}, seen threshold {seen}"
            );
        }
    };
    let fraction = covered(&frame, 0);
    assert_eq!(fraction.to_bits(), 0.5_f32.to_bits());
    for seen in [0.5_f32.next_down(), 0.5, 0.5_f32.next_up(), 0.8] {
        check(&frame, seen, (fraction > 1.0 - seen).then_some("covered"));
    }

    frame.resolved[1].corners = frame.resolved[0].corners;
    assert!(covered(&frame, 0) > 0.5);
    frame.resolved[0].count = 0;
    frame.resolved[0].state = StateBits(OVERLAPPED);
    frame.resolved[0].face = Some(7);
    frame.resolved[1].face = Some(7);
    check(&frame, 0.5, None);
    frame.resolved[1].face = Some(8);
    check(&frame, 0.5, Some("covered"));
    frame.resolved[0].count = 1;
    frame.resolved[0].state = StateBits(StateBits::MOVING);
    check(&frame, 0.5, Some("covered"));
    frame.resolved[1].state = StateBits(StateBits::MOVING);
    check(&frame, 0.5, None);
    frame.resolved[0].opacity = audit.transparent;
    check(&frame, 0.5, Some("transparent"));
}

#[test]
fn visibility_reuses_card_lookups_equivalently_within_one_frame() {
    use game_probe::agent::steps::{Visibility, card_of, sample};
    use game_table::table::Place;
    use kit_frame::frame::{Place as FramePlace, Role};
    use kit_ui::input::Size;
    use vellum_protocol::protocol::{RowName, Side, ZoneName};

    let card_place: FramePlace = Place::Card {
        zone: ZoneName::Battlefield,
        side: Side::YOU,
        row: Some(RowName::Creatures),
    }
    .into();
    let shared_place: FramePlace = Place::SharedPile(ZoneName::Library).into();
    let non_card_place: FramePlace = Place::Layer.into();

    let frame1 = make_test_frame(vec![
        // Filtered out: matching id but wrong role.
        ("region-1", test_resolved(1, Role::Region, card_place, 0.0)),
        // Filtered out: Role::Card but neither Place::Card nor Place::SharedPile.
        ("zone-2", test_resolved(2, Role::Card, non_card_place, 0.0)),
        // First match for slot 1.
        (
            "card-1-first",
            test_resolved(1, Role::Card, card_place, 20.0),
        ),
        // Shared pile card for slot 3.
        (
            "shared-3",
            test_resolved(3, Role::Card, shared_place, 120.0),
        ),
        // Duplicate for slot 1 must not override the first match.
        (
            "card-1-second",
            test_resolved(1, Role::Card, card_place, 220.0),
        ),
        // Valid card for slot 2 after its filtered element.
        ("card-2", test_resolved(2, Role::Card, card_place, 320.0)),
    ]);

    let size = Size {
        width: 1280.0,
        height: 720.0,
    };
    let audit = visibility_audit();

    // First lookup (single-slot fast path) and repeated lookups (indexed path) must match
    // direct `card_of` and a fresh `Visibility` per slot.
    let shared = Visibility::new(&frame1);
    for slot in [1, 1, 2, 3, 99, usize::MAX, 1, 3, 99, 2] {
        let expected = card_of(&frame1, slot);
        assert_eq!(shared.card_of(slot), expected, "frame1 slot {slot}");
        let fresh = Visibility::new(&frame1);
        assert_eq!(
            sample(&shared, slot, 100, size, audit),
            sample(&fresh, slot, 100, size, audit),
            "frame1 sample slot {slot}"
        );
    }
    assert_eq!(shared.card_of(1), Some(2));
    assert_eq!(shared.card_of(2), Some(5));
    assert_eq!(shared.card_of(3), Some(3));
    assert_eq!(shared.card_of(99), None);
    assert_eq!(shared.card_of(usize::MAX), None);

    // A changed frame gets a fresh Visibility and never reuses indices from frame1.
    let frame2 = make_test_frame(vec![
        (
            "card-2-moved",
            test_resolved(2, Role::Card, card_place, 40.0),
        ),
        (
            "card-4-new",
            test_resolved(4, Role::Card, shared_place, 140.0),
        ),
    ]);
    let shared2 = Visibility::new(&frame2);
    for slot in [1, 2, 3, 4, 99] {
        assert_eq!(
            shared2.card_of(slot),
            card_of(&frame2, slot),
            "frame2 slot {slot}"
        );
    }
    assert_eq!(shared2.card_of(1), None);
    assert_eq!(shared2.card_of(2), Some(0));
    assert_eq!(shared2.card_of(3), None);
    assert_eq!(shared2.card_of(4), Some(1));
}
