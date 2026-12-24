// Generated from the card store by `just card header`: notes go below the end marker.
//! Flowstone Hellion {4}{R}
//! Creature — Hellion Beast, 3/3
//!
//! Haste
//! {0}: This creature gets +1/-1 until end of turn.
// End of the generated card header.
// Provisional (unread 5d9b6141fe4d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlowstoneHellion
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::activated(Cost::mana(ManaCost::NONE)).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, -1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
