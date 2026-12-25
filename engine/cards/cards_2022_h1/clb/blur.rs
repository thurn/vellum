// Generated from the card store by `just card header`: notes go below the end marker.
//! Blur {2}{U}
//! Instant
//!
//! Exile target creature you control, then return that card to the battlefield under its owner's
//! control.
//! Draw a card.
// End of the generated card header.
// Provisional (unread b2df1758478d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Blur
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
