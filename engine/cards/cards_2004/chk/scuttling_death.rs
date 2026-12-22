// Generated from the card store by `just card header`: notes go below the end marker.
//! Scuttling Death {4}{B}
//! Creature — Spirit, 4/2
//!
//! Sacrifice this creature: Target creature gets -1/-1 until end of turn.
//! Soulshift 4 (When this creature dies, you may return target Spirit card with mana value 4 or
//! less from your graveyard to your hand.)
// End of the generated card header.
// Phase draft dcbc83892642: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScuttlingDeath
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(-1, -1)],
                Duration::EndOfTurn,
            )),
        Ability::soulshift(4),
    ])
    .card();
