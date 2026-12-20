// Generated from the card store by `just card header`: notes go below the end marker.
//! Disciple of Tevesh Szat {2}{B}{B}
//! Creature — Human Cleric, 3/1
//!
//! {T}: Target creature gets -1/-1 until end of turn.
//! {4}{B}{B}, {T}, Sacrifice this creature: Target creature gets -6/-6 until end of turn.
// End of the generated card header.
// Phase draft cd522ead13f8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DiscipleOfTeveshSzat
    .abilities(&[
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(-1, -1)],
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::of(
            mana("{4}{B}{B}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(-6, -6)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
