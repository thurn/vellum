// Generated from the card store by `just card header`: notes go below the end marker.
//! Cephalid Shrine {1}{U}{U}
//! Enchantment
//!
//! Whenever a player casts a spell, counter that spell unless that player pays {X}, where X is the
//! number of cards in all graveyards with the same name as the spell.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CephalidShrine
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::EachPlayer, Filter::Any))
            .where_x()
            .effect(&unless(
                &counter(Objects::TriggeredOn),
                that_player(),
                Cost::part(&CostPart::GenericFor(&Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::EachPlayer,
                    Filter::SameNameAs(&Objects::TriggeredOn),
                )))),
            )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
