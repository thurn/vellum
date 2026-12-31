// Generated from the card store by `just card header`: notes go below the end marker.
//! Sorceress Queen {1}{B}{B}
//! Creature — Human Wizard Sorcerer, 1/1
//!
//! {T}: Target creature other than this creature has base power and toughness 0/2 until end of
//! turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SorceressQueen
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::OneOf(&Objects::This)),
            ]),
        ))
        .effect(&modify(
            target(),
            &[Modification::SetBasePt(
                &Amount::Fixed(0),
                &Amount::Fixed(2),
            )],
            Duration::EndOfTurn,
        ))])
    .card();
