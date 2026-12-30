// Generated from the card store by `just card header`: notes go below the end marker.
//! Diviner Spirit {4}{U}
//! Creature — Spirit, 2/4
//!
//! Whenever this creature deals combat damage to a player, you and that player each draw that many
//! cards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DivinerSpirit
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            Effect::Draw {
                player: you(),
                count: Amount::Carried,
            },
            Effect::Draw {
                player: that_player(),
                count: Amount::Carried,
            },
        ])),
    ])
    .card();
