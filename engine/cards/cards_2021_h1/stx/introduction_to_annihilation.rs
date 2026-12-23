// Generated from the card store by `just card header`: notes go below the end marker.
//! Introduction to Annihilation {5}
//! Sorcery — Lesson
//!
//! Exile target nonland permanent. Its controller draws a card.
// End of the generated card header.
// Phase draft 6043781b7edc: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IntroductionToAnnihilation
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Not(&Filter::Types(Types::LAND)),
        ))
        .effect(&sequence(&[
            exile(target()),
            draw(controller_of(target()), 1),
        ]))])
    .card();
