// Generated from the card store by `just card header`: notes go below the end marker.
//! Artisan's Sorrow {3}{G}
//! Instant
//!
//! Destroy target artifact or enchantment. Scry 2. (Look at the top two cards of your library, then
//! put any number of them on the bottom and the rest on top in any order.)
// End of the generated card header.
// Provisional (unread b4927914426d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArtisansSorrow
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::ENCHANTMENT),
            ]),
        ))
        .effect(&sequence(&[destroy(target()), scry(you(), 2)]))])
    .card();
