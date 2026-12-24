// Generated from the card store by `just card header`: notes go below the end marker.
//! Duskworker {4}
//! Artifact Creature — Construct, 2/2
//!
//! Whenever this creature becomes blocked, regenerate it.
//! {3}: This creature gets +1/+0 until end of turn.
// End of the generated card header.
// Provisional (unread 9fa09c69ac5b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Duskworker
    .abilities(&[
        Ability::triggered(&Trigger::BECOMES_BLOCKED).effect(&regenerate(this())),
        Ability::activated(Cost::mana(mana("{3}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
