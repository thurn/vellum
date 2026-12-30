// Generated from the card store by `just card header`: notes go below the end marker.
//! Cursed Rack {4}
//! Artifact
//!
//! As this artifact enters, choose an opponent.
//! The chosen player's maximum hand size is four.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CursedRack
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Opponent)),
        Ability::rule_change(&RuleChange {
            players: Players::Chosen,
            what: Governed::MaximumHandSize(HandSize::Set(4)),
            when: When::AsUsual,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
