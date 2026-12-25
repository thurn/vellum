// Generated from the card store by `just card header`: notes go below the end marker.
//! Lunar Force {2}{U}
//! Enchantment
//!
//! When an opponent casts a spell, sacrifice this enchantment and counter that spell.
// End of the generated card header.
// Provisional (unread 1bf0a2fd8cc5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LunarForce
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::EachOpponent, Filter::Any)).effect(&sequence(
            &[sacrifice(this()), counter(Objects::TriggeredOn)],
        )),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
