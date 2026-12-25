// Generated from the card store by `just card header`: notes go below the end marker.
//! Fell Horseman {3}{B}
//! Creature — Zombie Knight, 3/3
//!
//! When this creature dies, put it on the bottom of its owner's library.
//!
//! Deathly Ride {1}{B}
//! Sorcery — Adventure
//!
//! Return target creature card from your graveyard to your hand. (Then exile this card. You may
//! cast the creature later from exile.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::FellHorseman,
    PrintedShape::FellHorseman,
    &[
        Printed::FellHorseman.abilities(&[Ability::triggered(&Trigger::DIES).effect(
            &put_into_library(
                Objects::TriggeredOnIn(Zone::Graveyard),
                LibraryPosition::Bottom,
            ),
        )]),
        Printed::DeathlyRide.abilities(&[Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&return_to_hand(target()))]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
