//! Slot orders must agree at every action, including the events between actions.

use super::{CARDS, L};
use vellum_scenario::{Action, P0, Permanent, Scenario, Slots, trace, trace_with};

#[test]
fn trace_equality_includes_each_position_and_its_mana_events() {
    const BEAR: &str = "Test Bear";
    const CAST: Scenario = Scenario::new("pay for a creature")
        .hand(P0, &[BEAR])
        .permanents(P0, &[Permanent::new(L), Permanent::new(L)])
        .actions(&[Action::cast(P0, BEAR), Action::Resolve]);

    let dealt = trace(&CARDS, &CAST).unwrap();
    let mut other = trace_with(&CARDS, &CAST, Slots::Reversed).unwrap();
    assert_eq!(dealt, other);

    // The main game's depth is omitted from the oracle dump.
    other[0].subgame_depth = 1;
    assert_ne!(dealt, other);
    other[0].subgame_depth = 0;
    assert_eq!(dealt, other);

    other[1].mana[1].restricted = true;
    assert_ne!(dealt, other);
}

#[test]
fn scenario_replays_reuse_only_the_same_decklists() {
    use vellum_engine::{Decision, GameTable, Layout, State};
    use vellum_scenario::{Assertion, DecisionVisitor, outcome, prelude::ME, visit_with_layout};

    const ORIGINAL: Scenario = Scenario::new("play a land")
        .hand(P0, &[L])
        .actions(&[ME.plays(L)]);
    const CHANGED: Scenario = ORIGINAL.life(P0, 16);
    const OTHER_DECK: Scenario = ORIGINAL.library(P0, &["Other Land"]);

    struct CompareTable<'a> {
        original: &'a GameTable,
        shared: bool,
    }
    impl DecisionVisitor for CompareTable<'_> {
        fn decision<L: Layout>(&mut self, table: &GameTable, _: &State<L>, _: &Decision<L>) {
            assert_eq!(std::ptr::eq(self.original, table), self.shared);
        }
    }
    struct CompareDecks;
    impl DecisionVisitor for CompareDecks {
        fn decision<L: Layout>(&mut self, table: &GameTable, _: &State<L>, _: &Decision<L>) {
            for (scenario, shared) in [(&CHANGED, true), (&OTHER_DECK, false)] {
                let mut visitor = CompareTable {
                    original: table,
                    shared,
                };
                visit_with_layout(&CARDS, scenario, &mut visitor).unwrap();
            }
        }
    }

    visit_with_layout(&CARDS, &ORIGINAL, &mut CompareDecks).unwrap();
    assert!(
        outcome(&CARDS, &CHANGED)
            .unwrap()
            .contains(&Assertion::Life {
                player: P0,
                life: 16
            })
    );
}
