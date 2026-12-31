// Generated from the card store by `just card header`: notes go below the end marker.
//! Soul Barrier {2}{U}
//! Enchantment
//!
//! Whenever an opponent casts a creature spell, this enchantment deals 2 damage to that player
//! unless they pay {2}.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoulBarrier
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::EachOpponent,
        Filter::Types(Types::CREATURE),
    ))
    .effect(&unless_pays(
        &deal_damage_to(that_player(), 2),
        that_player(),
        mana("{2}"),
    ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
