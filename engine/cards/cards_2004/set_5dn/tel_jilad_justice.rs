// Generated from the card store by `just card header`: notes go below the end marker.
//! Tel-Jilad Justice {1}{G}
//! Instant
//!
//! Destroy target artifact. Scry 2. (Look at the top two cards of your library, then put any number
//! of them on the bottom and the rest on top in any order.)
// End of the generated card header.
// Provisional (unread cc0499139de7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TelJiladJustice
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ARTIFACT),
        ))
        .effect(&sequence(&[destroy(target()), scry(you(), 2)]))])
    .card();
