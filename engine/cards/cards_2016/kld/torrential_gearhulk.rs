// Generated from the card store by `just card header`: notes go below the end marker.
//! Torrential Gearhulk {4}{U}{U}
//! Artifact Creature — Construct, 5/6
//!
//! Flash
//! When this creature enters, you may cast target instant card from your graveyard without paying
//! its mana cost. If that spell would be put into your graveyard, exile it instead.
// End of the generated card header.
// Provisional (unread 23ea4232bd8b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TorrentialGearhulk
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::INSTANT), Filter::Whose(&Players::You)]),
        ))
        .effect(&may_cast_on(
            you(),
            target(),
            &const { CastTerms::FREE.exiled_instead() },
        ))])
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::It),
        (2, Reference::That(ReferenceNoun::Spell)),
        (3, Reference::It),
    ])])
    .card();
