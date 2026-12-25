// Generated from the card store by `just card header`: notes go below the end marker.
//! Jenny, Generated Anomaly {2}{R}{W}
//! Legendary Creature — Time Lord Soldier, 2/3
//!
//! Double strike
//! Whenever Jenny deals combat damage to a player, it explores. (Reveal the top card of your
//! library. Put that card into your hand if it's a land. Otherwise, put a +1/+1 counter on this
//! creature, then put the card back or put it into your graveyard.)
// End of the generated card header.
// Provisional (unread b1bc961a17b5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JennyGeneratedAnomaly
    .keywords(Keywords::DOUBLE_STRIKE)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&explore(this())),
    ])
    .card();
