// Generated from the card store by `just card header`: notes go below the end marker.
//! Task Force {2}{W}
//! Creature — Human Rebel, 1/3
//!
//! Whenever this creature becomes the target of a spell or ability, it gets +0/+3 until end of
//! turn.
// End of the generated card header.
// Provisional (unread 3151f1d25b79, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TaskForce
    .abilities(&[
        Ability::triggered(&Trigger::BECOMES_TARGET_OF_SPELL_OR_ABILITY).effect(&modify(
            this(),
            &[Modification::ModifyPt(0, 3)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
