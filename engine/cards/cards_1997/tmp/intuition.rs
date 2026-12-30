// Generated from the card store by `just card header`: notes go below the end marker.
//! Intuition {2}{U}
//! Instant
//!
//! Search your library for three cards and reveal them. Target opponent chooses one. Put that card
//! into your hand and the rest into your graveyard. Then shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const FOUND: Objects = Objects::RevealedBy(&Players::You);

pub static CARD: CardDef = Printed::Intuition
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            Effect::Search {
                player: you(),
                filter: Filter::Any,
                count: Amount::Fixed(3),
                found: Found::KeepWithoutShuffle,
            },
            reveal(those()),
            choose(target_player(), FOUND, Prompt::new(Purpose::Choose).most(1)),
            return_to_hand(those()),
            put_into_graveyard(FOUND),
            shuffle(you()),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
