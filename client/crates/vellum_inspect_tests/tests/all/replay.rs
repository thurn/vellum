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
