// Generated from the card store by `just card header`: notes go below the end marker.
//! Death Rattle {5}{B}
//! Instant
//!
//! Delve (Each card you exile from your graveyard while casting this spell pays for {1}.)
//! Destroy target nongreen creature. It can't be regenerated.
// End of the generated card header.
// Provisional (unread bbbc44b696f7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeathRattle
    .keywords(Keywords::DELVE)
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Colors(Colors::GREEN)),
            ]),
        ))
        .effect(&destroy_without_regeneration(target()))])
    .card();
