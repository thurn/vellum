use super::*;

fn select(
    checks: &[GateCheck],
    terms: &Allowance,
    closes: &[BTreeSet<CheckName>],
    paid: &BTreeSet<CheckName>,
) -> GatePlan {
    priced(
        &GateInput {
            checks,
            areas: &[AREA.to_owned()],
            unbuilt: &none(),
            paid,
            landing: None,
            deleted_inputs: &BTreeSet::new(),
            recent_product_catches: closes,
            billions_per_cpu_second: 1.0,
        },
        &gate(0.0, 1000.0),
        terms,
    )
}

fn allowance(total_cpu_s: f64) -> Allowance {
    Allowance {
        total_cpu_s,
        ..Allowance::default()
    }
}

#[test]
fn an_old_build_is_cold_but_a_cached_pass_and_a_current_product_are_free_of_builds() {
    let mut warm = likely("client:a", 1.0);
    warm.needs.push("client-tests".into());
    let mut cached = likely("client:b", 10.0);
    cached.needs = warm.needs.clone();
    cached.cached = true;
    let mut current = likely("native:c", 1.0);
    current.needs.push("native".into());
    let terms = Allowance {
        current: unbuilt("native"),
        ..allowance(1.0)
    };
    let plan = select(&[warm, cached, current], &terms, &[], &BTreeSet::new());
    assert_eq!(names(&plan.run), ["native:c"]);
    assert_eq!(names(&plan.cached), ["client:b"]);
    assert_eq!(left_names(&plan.cold), ["client:a"]);
    let price = plan.pricing.unwrap();
    assert_eq!(price.deferred_products, unbuilt("client-tests"));
    assert!(!price.overrun);
}

#[test]
fn a_package_build_does_not_admit_other_packages_sharing_the_same_product() {
    let mut inside = likely("rust:inside", 1.0);
    let mut outside = likely("rust:outside", 1.0);
    inside.needs.push("tests".to_owned());
    outside.needs = inside.needs.clone();
    let terms = Allowance {
        mandatory: unbuilt("tests"),
        outside: BTreeSet::from([outside.check.clone()]),
        ..allowance(20.0)
    };
    let plan = select(&[inside, outside], &terms, &[], &BTreeSet::new());
    assert_eq!(names(&plan.run), ["rust:inside"]);
    assert_eq!(left_names(&plan.cold), ["rust:outside"]);
}

#[test]
fn prepass_and_build_charges_leave_room_for_only_one_command_startup() {
    let mut always = likely("fast:already", 100.0);
    always.always = true;
    let mut a = likely("unit:a", 2.0);
    let mut b = likely("unit:b", 2.0);
    a.family_startup = Cost::Billions(4.0);
    b.family_startup = a.family_startup;
    let terms = Allowance {
        spent_cpu_s: 712.0,
        finished: BTreeSet::from([always.check.clone()]),
        ..allowance(720.0)
    };
    let plan = select(
        &[always, a, b, likely("unit:c", 3.0)],
        &terms,
        &[],
        &BTreeSet::new(),
    );
    assert_eq!(names(&plan.run), ["fast:already", "unit:a", "unit:b"]);
    assert_eq!(left_names(&plan.past_budget), ["unit:c"]);
    let price = plan.pricing.unwrap();
    assert!((price.estimated_cpu_s - 720.0).abs() < 1e-9);
    assert!(!price.overrun);
}

#[test]
fn a_retry_counts_a_previous_cached_selection_once() {
    let mut a = likely("unit:a", 5.0);
    a.cached = true;
    a.family_startup = Cost::Billions(1.0);
    let paid = BTreeSet::from([a.check.clone()]);
    let plan = select(
        &[a, likely("unit:b", 4.0), likely("unit:c", 5.0)],
        &allowance(10.0),
        &[],
        &paid,
    );
    assert_eq!(names(&plan.run), ["unit:b"]);
    assert_eq!(names(&plan.cached), ["unit:a"]);
    assert!((plan.paid_cost - 6.0).abs() < 1e-9);
    assert_eq!(left_names(&plan.past_budget), ["unit:c"]);
}

#[test]
fn edited_tests_precede_own_inputs_and_recent_catches_even_when_forced_over_budget() {
    let mut edited = likely("rust:edited", 7.0);
    edited.edited = true;
    let mut always = likely("source:a", 1.0);
    always.always = true;
    let mut own = likely("own:a", 2.0);
    own.inputs_changed = true;
    let checks = [own, edited, always, likely("recent:a", 1.0)];
    let closes = [BTreeSet::from([name("recent:a")])];
    let plan = select(&checks, &allowance(10.0), &closes, &BTreeSet::new());
    assert_eq!(names(&plan.run), ["source:a", "rust:edited", "own:a"]);
    assert_eq!(plan.pricing.unwrap().displaced_catches, [name("recent:a")]);
    let small = select(&checks, &allowance(5.0), &closes, &BTreeSet::new());
    assert_eq!(names(&small.run), ["source:a", "rust:edited"]);
    assert!(small.pricing.unwrap().overrun);
}

/// The sample costs more than the change's whole CPU limit, and neither it nor the check chosen
/// by score is left out.
#[test]
fn a_rule_sample_runs_past_the_cpu_limit_and_leaves_the_limit_to_the_other_checks() {
    let mut sampled = likely("ui:sampled", 500.0);
    sampled.rule_changed = true;
    let checks = [sampled, likely("unit:a", 4.0)];
    let plan = select(&checks, &allowance(5.0), &[], &BTreeSet::new());
    assert_eq!(names(&plan.run), ["ui:sampled", "unit:a"]);
    let price = plan.pricing.unwrap();
    assert!((price.estimated_cpu_s - 4.0).abs() < 1e-9);
    assert!(!price.overrun);
}

#[test]
fn one_witness_per_close_is_enough_and_unlisted_or_expensive_ones_reach_the_candidate() {
    let closes = [
        BTreeSet::from([name("cold:unlisted")]),
        BTreeSet::from([name("recent:first"), name("recent:second")]),
        BTreeSet::from([name("recent:large")]),
    ];
    let plan = select(
        &[
            likely("recent:first", 59.0),
            likely("recent:second", 61.0),
            likely("recent:large", 60.0),
        ],
        &allowance(60.0),
        &closes,
        &BTreeSet::new(),
    );
    assert_eq!(names(&plan.run), ["recent:first"]);
    assert_eq!(
        plan.pricing.unwrap().displaced_catches,
        [name("cold:unlisted"), name("recent:large")]
    );
    let ample = select(
        &[likely("recent:first", 59.0), likely("recent:large", 60.0)],
        &allowance(720.0),
        &closes,
        &BTreeSet::new(),
    );
    assert_eq!(names(&ample.run), ["recent:first"]);
    assert_eq!(
        ample.pricing.unwrap().displaced_catches,
        [name("cold:unlisted"), name("recent:large")]
    );
}

#[test]
fn a_new_test_gets_median_value_and_displaces_the_least_useful_check() {
    use crate::score::{BILLIONS_PER_CPU_SECOND, shares};
    let mut checks: Vec<_> = ["a", "b", "c", "new"]
        .into_iter()
        .map(|s| check(&format!("unit:{s}"), 0, 20, 0.05, BILLIONS_PER_CPU_SECOND))
        .collect();
    checks[3].history = None;
    checks[3].edited = true;
    checks[3].family_median_cost = checks[0].history.as_ref().unwrap().median_cost;
    let names = [name("unit:a"), name("unit:b")];
    let catches = std::collections::BTreeMap::from([(&names[0], 4), (&names[1], 1)]);
    shares::rank(
        &mut checks.iter_mut().collect::<Vec<_>>(),
        6.,
        Some(4.),
        &catches,
        1.,
    );
    assert_eq!(checks[3].share, checks[1].share);
    assert!((checks[0].share.unwrap().value - 2.5).abs() < 0.0001);
    let result = select(&checks, &allowance(500.), &[], &BTreeSet::new());
    assert_eq!(result.pricing.unwrap().nightly, [name("unit:c")]);
    assert!(result.run.iter().any(|p| p.check == name("unit:new")));
    let required = std::collections::HashSet::from([&checks[2].check]);
    let after = crate::tipround::nightly_overflow(&checks, &required);
    assert!(!after.contains(&checks[2].check));
    assert_eq!(after.len(), 1);
}

#[test]
fn a_check_whose_stage_keeps_it_out_of_the_gate_is_not_a_displaced_catch() {
    let mut nightly = likely("nightly:startup", 5.0);
    nightly.held = true;
    let displaced = |close: &[&str]| {
        let close = close.iter().map(|text| name(text)).collect();
        select(
            &[nightly.clone(), likely("recent:large", 60.0)],
            &allowance(10.0),
            &[close],
            &BTreeSet::new(),
        )
        .pricing
        .unwrap()
        .displaced_catches
    };
    assert!(displaced(&["nightly:startup"]).is_empty());
    assert_eq!(
        displaced(&["nightly:startup", "recent:large"]),
        [name("recent:large")]
    );
}

#[test]
fn displaced_catches_prefer_listed_checks_over_non_listed_ones_in_the_same_close() {
    let closes = [BTreeSet::from([name("a:non-listed"), name("recent:large")])];
    let plan = select(
        &[likely("recent:large", 60.0)],
        &allowance(10.0),
        &closes,
        &BTreeSet::new(),
    );
    assert_eq!(
        plan.pricing.unwrap().displaced_catches,
        [name("recent:large")]
    );
}
