// Generated from the card store by `just card header`: notes go below the end marker.
//! Disciple of Tevesh Szat {2}{B}{B}
//! Creature — Human Cleric, 3/1
//!
//! {T}: Target creature gets -1/-1 until end of turn.
//! {4}{B}{B}, {T}, Sacrifice this creature: Target creature gets -6/-6 until end of turn.
// End of the generated card header.
// Provisional (unread cd522ead13f8, rulings, ui): `just set debt` says what is left to settle.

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
