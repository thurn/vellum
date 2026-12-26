// Generated from the card store by `just card header`: notes go below the end marker.
//! Aether Gust {1}{U}
//! Instant
//!
//! Choose target spell or permanent that's red or green. Its owner puts it on their choice of the
//! top or bottom of their library.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AetherGust
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::SpellOrPermanent,
            Filter::Colors(Colors::RED.union(Colors::GREEN)),
        ))
        .effect(&put_into_library(target(), LibraryPosition::TopOrBottom))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
