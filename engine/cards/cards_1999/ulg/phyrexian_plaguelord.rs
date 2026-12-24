// Generated from the card store by `just card header`: notes go below the end marker.
//! Phyrexian Plaguelord {3}{B}{B}
//! Creature — Phyrexian Carrier, 4/4
//!
//! {T}, Sacrifice this creature: Target creature gets -4/-4 until end of turn.
//! Sacrifice a creature: Target creature gets -1/-1 until end of turn.
// End of the generated card header.
// Provisional (unread c32b137b6764, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PhyrexianPlaguelord
    .abilities(&[
        Ability::activated(tap_and_sacrifice())
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(-4, -4)],
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Types(
            Types::CREATURE,
        ))]))
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(-1, -1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
