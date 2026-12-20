// Generated from the card store by `just card header`: notes go below the end marker.
//! Tuknir Deathlock {R}{R}{G}{G}
//! Legendary Creature — Human Wizard, 2/2
//!
//! Flying
//! {R}{G}, {T}: Target creature gets +2/+2 until end of turn.
// End of the generated card header.
// Phase draft 710b9cbdffe3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TuknirDeathlock
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::of(mana("{R}{G}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
