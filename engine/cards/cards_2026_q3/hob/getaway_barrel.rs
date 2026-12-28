// Generated from the card store by `just card header`: notes go below the end marker.
//! Getaway Barrel {3}{R}
//! Artifact
//!
//! When this artifact is put into a graveyard from the battlefield, reveal the top thirteen cards
//! of your library. Put a random creature card from among them onto the battlefield. Put the rest
//! on the bottom of your library in a random order.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GetawayBarrel
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&dig(
        you(),
        13,
        Taken::RandomRevealed {
            filter: Filter::Types(Types::CREATURE),
            to: PutTo::Battlefield { tapped: false },
        },
        LibraryOrder::Random,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
