// Generated from the card store by `just card header`: notes go below the end marker.
//! Boomerang Basics {U}
//! Sorcery — Lesson
//!
//! Return target nonland permanent to its owner's hand. If you controlled that permanent, draw a
//! card.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BoomerangBasics
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Not(&Filter::Types(Types::LAND)),
        ))
        .effect(&sequence(&[
            return_to_hand(target()),
            if_then(
                Condition::WasControlledBy(those(), &Players::You),
                &draw(you(), 1),
            ),
        ]))])
    .card();
