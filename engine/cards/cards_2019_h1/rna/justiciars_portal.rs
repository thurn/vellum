// Generated from the card store by `just card header`: notes go below the end marker.
//! Justiciar's Portal {1}{W}
//! Instant
//!
//! Exile target creature you control, then return that card to the battlefield under its owner's
//! control. It gains first strike until end of turn.
// End of the generated card header.
// Provisional (unread 93294bcc08ec, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JusticiarsPortal
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&sequence(&[
            exile(target()),
            put_onto_battlefield(&onto_battlefield(those())),
            modify(
                those(),
                &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
                Duration::EndOfTurn,
            ),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then, Join::Stop]).refers(&[
        (0, Reference::That(ReferenceNoun::Card)),
        (1, Reference::It),
    ])])
    .card();
