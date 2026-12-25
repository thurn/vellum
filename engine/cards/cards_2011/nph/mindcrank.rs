// Generated from the card store by `just card header`: notes go below the end marker.
//! Mindcrank {2}
//! Artifact
//!
//! Whenever an opponent loses life, that player mills that many cards. (Damage causes loss of
//! life.)
// End of the generated card header.
// Provisional (unread cf50e6cad5ba, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Mindcrank
    .abilities(&[
        Ability::triggered(&const { Trigger::loses_life(each_opponent()) }).effect(&Effect::Mill {
            player: that_player(),
            count: Amount::Carried,
        }),
    ])
    .card();
