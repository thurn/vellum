// Generated from the card store by `just card header`: notes go below the end marker.
//! Leering Emblem {2}
//! Artifact — Equipment
//!
//! Whenever you cast a spell, equipped creature gets +2/+2 until end of turn.
//! Equip {2}
// End of the generated card header.
// Provisional (unread 7a6905e1164b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LeeringEmblem
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Any)).effect(&modify(
            Objects::AttachedTo,
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        )),
        Ability::equip(mana("{2}")),
    ])
    .card();
