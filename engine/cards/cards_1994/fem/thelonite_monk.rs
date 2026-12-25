// Generated from the card store by `just card header`: notes go below the end marker.
//! Thelonite Monk {2}{G}{G}
//! Creature — Insect Monk Cleric, 1/2
//!
//! {T}, Sacrifice a green creature: Target land becomes a Forest. (This effect lasts indefinitely.)
// End of the generated card header.
// Provisional (unread 0ffded2722fb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheloniteMonk
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::sacrifice(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Colors(Colors::GREEN),
        ])),
    ]))
    .target(&TargetSpec::one(
        TargetKind::Permanent,
        Filter::Types(Types::LAND),
    ))
    .effect(&modify(
        target(),
        &[Modification::SetLandTypes(BasicLandTypes::FOREST)],
        Duration::Indefinite,
    ))])
    .card();
