// Generated from the card store by `just card header`: notes go below the end marker.
//! Hollow One {5}
//! Artifact Creature — Golem, 4/4
//!
//! This spell costs {2} less to cast for each card you've cycled or discarded this turn.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HollowOne
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::LessBy(&Amount::Times(
                2,
                &Amount::Tally(Players::You, Tally::CardsDiscarded, Span::ThisTurn),
            )),
        ))
        .on_the_stack(),
        Ability::cycling(mana("{2}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
