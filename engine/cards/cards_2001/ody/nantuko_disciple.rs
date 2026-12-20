// Generated from the card store by `just card header`: notes go below the end marker.
//! Nantuko Disciple {3}{G}
//! Creature — Insect Druid, 2/2
//!
//! {G}, {T}: Target creature gets +2/+2 until end of turn.
// End of the generated card header.
// Phase draft eca787052da1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NantukoDisciple
    .abilities(
        &[Ability::activated(Cost::of(mana("{G}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            ))],
    )
    .card();
