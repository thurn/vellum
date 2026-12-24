// Generated from the card store by `just card header`: notes go below the end marker.
//! Nevermaker {3}{U}
//! Creature — Elemental, 2/3
//!
//! Flying
//! When this creature leaves the battlefield, put target nonland permanent on top of its owner's
//! library.
//! Evoke {3}{U} (You may cast this spell for its evoke cost. If you do, it's sacrificed when it
//! enters.)
// End of the generated card header.
// Provisional (unread 6426c5fea232, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Nevermaker
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::LEAVES)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Not(&Filter::Types(Types::LAND)),
            ))
            .effect(&put_into_library(target(), LibraryPosition::Top)),
        Ability::evoke(),
    ])
    .casting(&[CastingOption::Evoke {
        cost: mana("{3}{U}"),
        parts: &[],
    }])
    .card();
