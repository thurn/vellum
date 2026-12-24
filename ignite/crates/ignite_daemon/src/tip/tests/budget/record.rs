use super::*;
/// A record of `failures` in 20 runs after changes to `src`, at 100 billion a run.
pub(in crate::tip::tests) fn scored(text: &str, failures: u32) -> GateCheck {
    GateCheck {
        last_result: None,
        share: None,
        family_startup: ignite_core::score::Cost::Billions(0.0),
        check: name(text),
        always: false,
        edited: false,
        inputs_changed: false,
        digest_changed: false,
        rule_changed: false,
        cached: false,
        history: Some(History {
            areas: BTreeMap::from([("src".to_owned(), AreaRecord { runs: 20, failures })]),
            median_cost: Cost::Billions(100.0),
        }),
        family_rate: 0.01,
        family_median_cost: Cost::Billions(100.0),
        needs: Vec::new(),
        group: None,
        regression: None,
        held: false,
    }
}
