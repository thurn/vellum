// Generated from the card store by `just card header`: notes go below the end marker.
//! Geralf's Mindcrusher {4}{U}{U}
//! Creature — Zombie Horror, 5/5
//!
//! When this creature enters, target player mills five cards.
//! Undying (When this creature dies, if it had no +1/+1 counters on it, return it to the
//! battlefield under its owner's control with a +1/+1 counter on it.)
// End of the generated card header.
// Provisional (unread 6589a574ce00, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GeralfsMindcrusher
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::player())
            .effect(&mill(target_player(), 5)),
        Ability::undying(),
    ])
    .card();
