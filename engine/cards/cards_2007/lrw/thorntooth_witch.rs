// Generated from the card store by `just card header`: notes go below the end marker.
//! Thorntooth Witch {5}{B}
//! Creature — Treefolk Shaman, 3/4
//!
//! Whenever you cast a Treefolk spell, you may have target creature get +3/-3 until end of turn.
// End of the generated card header.
// Provisional (unread 1ed42463685c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThorntoothWitch
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::Subtype(Subtype::Treefolk),
    ))
    .target(&TargetSpec::creature())
    .effect(&may(
        you(),
        &modify(
            target(),
            &[Modification::ModifyPt(3, -3)],
            Duration::EndOfTurn,
        ),
    ))])
    .card();
