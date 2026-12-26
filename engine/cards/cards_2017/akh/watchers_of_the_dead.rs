// Generated from the card store by `just card header`: notes go below the end marker.
//! Watchers of the Dead {2}
//! Artifact Creature — Cat, 2/2
//!
//! Exile this creature: Each opponent chooses two cards in their graveyard and exiles the rest.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WatchersOfTheDead
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::This(CostAction::Exile)])).effect(
            &Effect::Choice(ChoiceEffect::KeepInGraveyardExileRest {
                players: Players::EachOpponent,
                keep: 2,
            }),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
