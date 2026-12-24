// Generated from the card store by `just card header`: notes go below the end marker.
//! Fell Specter {3}{B}
//! Creature — Specter, 1/3
//!
//! Flying
//! When this creature enters, target opponent discards a card.
//! Whenever an opponent discards a card, that player loses 2 life.
// End of the generated card header.
// Provisional (unread 10ed5b635be9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FellSpecter
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::opponent())
            .effect(&discard(target_player(), 1)),
        Ability::triggered(&Trigger::discards(each_opponent()))
            .effect(&lose_life(that_player(), 2)),
    ])
    .card();
