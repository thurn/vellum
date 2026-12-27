// Generated from the card store by `just card header`: notes go below the end marker.
//! Vengevine {2}{G}{G}
//! Creature — Elemental, 4/3
//!
//! Haste
//! Whenever you cast a spell, if it's the second creature spell you cast this turn, you may return
//! this card from your graveyard to the battlefield.
// End of the generated card header.

use crate::prelude::*;
use vellum_card::CastNumber;

pub static CARD: CardDef = Printed::Vengevine
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::triggered(
        &const {
            Trigger::casts(Players::You, Filter::Types(Types::CREATURE))
                .numbered(CastNumber::ByCasterMatching(2))
        },
    )
    .in_graveyard()
    .effect(&may(you(), &return_to_battlefield(this())))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
