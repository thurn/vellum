// Generated from the card store by `just card header`: notes go below the end marker.
//! Ember Swallower {2}{R}{R}
//! Creature — Elemental, 4/5
//!
//! {5}{R}{R}: Monstrosity 3. (If this creature isn't monstrous, put three +1/+1 counters on it and
//! it becomes monstrous.)
//! When this creature becomes monstrous, each player sacrifices three lands of their choice.
// End of the generated card header.
// Provisional (unread a0a3a2d94d0f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EmberSwallower
    .abilities(&[
        Ability::activated(Cost::mana(mana("{5}{R}{R}"))).effect(&monstrosity(3)),
        Ability::triggered(&Trigger::BECOMES_MONSTROUS).effect(&sacrifice_chosen(
            each_player(),
            Filter::Types(Types::LAND),
            3,
        )),
    ])
    .card();
