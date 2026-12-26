//! How a target prompt names the object whose ability asks for the target.

use crate::common::english;
use crate::play::asked;
use vellum_cards::names::{BOROS_CHALLENGER, LLANOWAR_ELVES, ORNITHOPTER};
use vellum_engine::DecisionKind;
use vellum_scenario::prelude::ME;
use vellum_scenario::{P0, Scenario};
use vellum_session::protocol::Status;

/// Mentor targets a creature "with power less than this creature's power". The prompt used to
/// say "this spell's power", as though a spell were asking.
#[test]
fn an_ability_calls_its_source_a_creature() {
    const ATTACK: Scenario = Scenario::new("mentor's question")
        .battlefield(P0, &[BOROS_CHALLENGER, ORNITHOPTER, LLANOWAR_ELVES])
        .actions(&[
            ME.attacks_with(BOROS_CHALLENGER),
            ME.attacks_with(ORNITHOPTER),
            ME.attacks_with(LLANOWAR_ELVES),
            ME.targets(LLANOWAR_ELVES),
        ]);
    let mut titles = Vec::new();
    vellum_scenario::visit(&vellum_cards::CARDS, &ATTACK, |table, state, decision| {
        if decision.kind == DecisionKind::Target
            && let Status::Deciding { decision } = asked(table, state, decision).status
        {
            titles.push(english(&decision.prompt.title));
        }
    })
    .unwrap();
    assert_eq!(
        titles,
        ["Target an attacking creature with power less than this creature's power."]
    );
}
