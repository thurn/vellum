// Generated from the card store by `just card header`: notes go below the end marker.
//! Burning Earth {3}{R}
//! Enchantment
//!
//! Whenever a player taps a nonbasic land for mana, this enchantment deals 1 damage to that player.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BurningEarth
    .abilities(&[Ability::triggered(&Trigger::tapped_for_mana(
        vellum_card::Subject::A(Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Not(&Filter::Supertypes(Supertypes::BASIC)),
        ])),
        Players::EachPlayer,
    ))
    .effect(&deal_damage_to(that_player(), 1))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
