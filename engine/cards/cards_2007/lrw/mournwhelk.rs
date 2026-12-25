// Generated from the card store by `just card header`: notes go below the end marker.
//! Mournwhelk {6}{B}
//! Creature — Elemental, 3/3
//!
//! When this creature enters, target player discards two cards.
//! Evoke {3}{B} (You may cast this spell for its evoke cost. If you do, it's sacrificed when it
//! enters.)
// End of the generated card header.
// Provisional (unread bbeba68dfd9e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Mournwhelk
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::player())
            .effect(&discard(target_player(), 2)),
        Ability::evoke(),
    ])
    .casting(&[CastingOption::Evoke {
        cost: mana("{3}{B}"),
        parts: &[],
    }])
    .card();
