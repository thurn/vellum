// Generated from the card store by `just card header`: notes go below the end marker.
//! Nekrataal {2}{B}{B}
//! Creature — Human Assassin, 2/1
//!
//! First strike
//! When this creature enters, destroy target nonartifact, nonblack creature. That creature can't be
//! regenerated.
// End of the generated card header.
// Provisional (unread fd8c5bd5b42c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Nekrataal
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Types(Types::ARTIFACT)),
                Filter::Not(&Filter::Colors(Colors::BLACK)),
            ]),
        ))
        .effect(&destroy_without_regeneration(target()))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Creature))])])
    .card();
