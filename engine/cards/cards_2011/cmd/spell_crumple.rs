// Generated from the card store by `just card header`: notes go below the end marker.
//! Spell Crumple {1}{U}{U}
//! Instant
//!
//! Counter target spell. If that spell is countered this way, put it on the bottom of its owner's
//! library instead of into that player's graveyard. Put Spell Crumple on the bottom of its owner's
//! library.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpellCrumple
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&sequence(&[
            counter_to_library_bottom(target()),
            put_into_library(this(), LibraryPosition::Bottom),
        ]))])
    .wordings(&[Wording::of(0).refers(&[
        (0, Reference::That(ReferenceNoun::Spell)),
        (1, Reference::It),
        (3, Reference::Name),
        (4, Reference::It),
    ])])
    .card();
