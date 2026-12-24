// Generated from the card store by `just card header`: notes go below the end marker.
//! Web of Life and Destiny {6}{G}{G}
//! Enchantment
//!
//! Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell
//! pays for {1} or one mana of that creature's color.)
//! At the beginning of combat on your turn, look at the top five cards of your library. You may put
//! a creature card from among them onto the battlefield. Put the rest on the bottom of your library
//! in a random order.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WebOfLifeAndDestiny
    .keywords(Keywords::CONVOKE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).effect(
            &dig_choose(
                you(),
                5,
                &Choose {
                    count: 1,
                    up_to: true,
                    filter: Filter::Types(Types::CREATURE),
                    to: PutTo::Battlefield { tapped: false },
                    different: None,
                },
                LibraryRest::Bottom(LibraryOrder::Random),
            ),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
