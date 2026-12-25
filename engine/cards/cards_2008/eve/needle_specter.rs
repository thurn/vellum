// Generated from the card store by `just card header`: notes go below the end marker.
//! Needle Specter {1}{B}{B}
//! Creature — Specter, 1/1
//!
//! Flying
//! Wither (This deals damage to creatures in the form of -1/-1 counters.)
//! Whenever this creature deals combat damage to a player, that player discards that many cards.
// End of the generated card header.
// Provisional (unread 365378d01d20, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NeedleSpecter
    .keywords(Keywords::FLYING.union(Keywords::WITHER))
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&Effect::Discard {
            player: that_player(),
            count: Amount::Carried,
        }),
    ])
    .card();
