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

    let mut full = page.check_all(Mode::AtCheckTimes);
    full.faults.retain(|fault| OVER_TIME.contains(&fault.rule));
    assert_eq!(full.faults, sparse.faults);
    assert_eq!(full.frames, sparse.frames);
    assert_eq!(full.visibility_only_frames, sparse.visibility_only_frames);
    for rule in OVER_TIME {
        assert_eq!(full.judged.of(rule), sparse.judged.of(rule), "{rule:?}");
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
    assert_eq!(owned.judged, full.judged, "{name}: owned vs full judged");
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
