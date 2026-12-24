// Generated from the card store by `just card header`: notes go below the end marker.
//! Introduction to Annihilation {5}
//! Sorcery — Lesson
//!
//! Exile target nonland permanent. Its controller draws a card.
// End of the generated card header.
// Provisional (unread 6043781b7edc, rulings, ui): `just set debt` says what is left to settle.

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
