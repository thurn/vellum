// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghostly Flicker {2}{U}
//! Instant
//!
//! Exile two target artifacts, creatures, and/or lands you control, then return those cards to the
//! battlefield under your control.
// End of the generated card header.
// Provisional (unread 7babe2aa77fc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GhostlyFlicker
    .abilities(&[Ability::spell()
        .target(&TargetSpec::exactly(
            2,
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)]),
            ]),
        ))
        .effect(&sequence(&[
            exile(target()),
            put_onto_battlefield(&onto_battlefield_under(those(), you())),
        ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Then])
        .refers(&[(0, Reference::That(ReferenceNoun::Card))])])
    .card();
