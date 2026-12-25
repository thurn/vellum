// Generated from the card store by `just card header`: notes go below the end marker.
//! Planar Incision {1}{U}
//! Instant
//!
//! Exile target artifact or creature, then return it to the battlefield under its owner's control
//! with a +1/+1 counter on it.
// End of the generated card header.
// Provisional (unread 650c0b6bbee9, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::PlanarIncision
    .abilities(&[Ability::spell()
        .joined(&[vellum_card::Join::Then])
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
            ]),
        ))
        .effect(&sequence(&[
            exile(target()),
            put_onto_battlefield(&PutOnto {
                counters: &[(CounterKind::PlusOne, Amount::Fixed(1))],
                ..onto_battlefield(those())
            }),
        ]))])
    .card();
