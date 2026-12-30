// Generated from the card store by `just card header`: notes go below the end marker.
//! Aether Barrier {2}{U}
//! Enchantment
//!
//! Whenever a player casts a creature spell, that player sacrifices a permanent of their choice
//! unless they pay {1}.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AetherBarrier
    .abilities(&[
        Ability::triggered(&Trigger::casts(each_player(), creature())).effect(&unless_pays(
            &sacrifice_chosen(that_player(), Filter::Any, 1),
            that_player(),
            mana("{1}"),
        )),
    ])
    .card();
