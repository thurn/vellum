// Generated from the card store by `just card header`: notes go below the end marker.
//! Acrobatic Maneuver {2}{W}
//! Instant
//!
//! Exile target creature you control, then return that card to the battlefield under its owner's
//! control.
//! Draw a card.
// End of the generated card header.
// Provisional (unread 9b12e2f94d12, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AcrobaticManeuver
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&sequence(&[
            exile(target()),
            put_onto_battlefield(&onto_battlefield(those())),
            draw(you(), 1),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then, Join::Stop]).refers(&[
        (0, Reference::That(ReferenceNoun::Card)),
        (1, Reference::It),
    ])])
    .card();
