//! The plan of a gate that leaves checks to the landing's replay (see `crate::land::older_base`).

use std::collections::BTreeSet;

use ignite_core::ids::TicketId;
use ignite_core::score::Cost;

use super::*;
use crate::checks::Excused;
use crate::checks::landing_view::landing_view;
use crate::checks::plan::{GateCatches, GateView, scored_record};

/// The landing names the checks it leaves to the replay under its own ticket, which the plan
/// otherwise reads as checks the landing fixes and runs. None of them runs in the gate: not one
/// of the always set, not one whose file the change edits, and not one that another ticket holds.
#[test]
fn a_check_left_to_the_replay_is_not_planned_even_when_always_run_or_edited() {
    let manifest =
        Manifest::from_files(&[(PathBuf::from("checks/test.toml"), MANIFEST.to_owned())]).unwrap();
    let family = &manifest.families["unit"].family;
    let landing = TicketId::new("t.1").unwrap();
    let other = TicketId::new("t.2").unwrap();
    let record = |check: &str, regression: Option<&TicketId>| {
        let cost = Cost::Billions(1.0);
        let regression = regression.cloned();
        scored_record(
            &name(check),
            family,
            None,
            None,
            cost,
            regression,
            Some(&landing),
        )
        .unwrap()
    };
    let mut view = GateView::new(
        &[],
        &[],
        |_| None,
        &BTreeMap::new(),
        &[],
        BTreeSet::new(),
        &BTreeSet::new(),
        &BTreeMap::new(),
        GateCatches {
            areas: Vec::new(),
            records: Vec::new(),
            recent: BTreeSet::new(),
            closes: Vec::new(),
            regressions: BTreeMap::new(),
            history: std::sync::Arc::default(),
        },
        Some(&landing),
    );
    let mut always = record("unit:always", None);
    always.always = true;
    let mut edited = record("unit:edited", None);
    edited.edited = true;
    let mut held_elsewhere = record("unit:held-elsewhere", Some(&other));
    held_elsewhere.edited = true;
    let mut judged = record("unit:judged", None);
    judged.always = true;
    view.checks = vec![always, edited, held_elsewhere, judged];
    let left = ["unit:always", "unit:edited", "unit:held-elsewhere"];
    let excused: Excused = left.map(|check| (name(check), landing.clone())).into();

    let known = landing_view(&mut view, &excused);
    let plan = view.plan(&recent_catch_world().ctx.config.gate);

    assert_eq!(known, left.map(|check| (name(check), landing.clone())));
    let planned: Vec<&str> = plan
        .run
        .iter()
        .map(|planned| planned.check.as_str())
        .collect();
    assert_eq!(planned, ["unit:judged"]);
}
