// Generated from the card store by `just card header`: notes go below the end marker.
//! Game Preserve {2}{G}
//! Enchantment
//!
//! At the beginning of your upkeep, each player reveals the top card of their library. If all cards
//! revealed this way are creature cards, put those cards onto the battlefield under their owners'
//! control.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The top card of each player's library.
const TOPS: Objects = top_of_library(&Players::EachPlayer, 1);

pub static CARD: CardDef = Printed::GamePreserve
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            reveal(TOPS),
            if_then(
                Condition::Is(TOPS, Filter::Types(Types::CREATURE)),
                &put_onto_battlefield(&onto_battlefield(TOPS)),
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
