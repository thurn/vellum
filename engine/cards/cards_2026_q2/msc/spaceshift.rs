// Generated from the card store by `just card header`: notes go below the end marker.
//! Spaceshift {1}{U}
//! Instant
//!
//! Exile target artifact or creature, then return that card to the battlefield under its owner's
//! control with a +1/+1 counter on it.
// End of the generated card header.
// Provisional (unread cfd68c3fa36b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::Spaceshift
    .abilities(&[Ability::spell()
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
    .wordings(&[Wording::of(0).joined(&[Join::Then]).refers(&[
        (0, Reference::That(ReferenceNoun::Card)),
        (1, Reference::It),
    ])])
    .card();
