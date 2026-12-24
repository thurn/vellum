// Generated from the card store by `just card header`: notes go below the end marker.
//! Nim Replica {3}
//! Artifact Creature — Zombie, 3/1
//!
//! {2}{B}, Sacrifice this creature: Target creature gets -1/-1 until end of turn.
// End of the generated card header.
// Provisional (unread 194306497426, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NimReplica
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{B}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(-1, -1)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
