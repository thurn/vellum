// Generated from the card store by `just card header`: notes go below the end marker.
//! Timbermare {3}{G}
//! Creature — Elemental Horse, 5/5
//!
//! Haste
//! Echo {5}{G} (At the beginning of your upkeep, if this came under your control since the
//! beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
//! When this creature enters, tap all other creatures.
// End of the generated card header.
// Provisional (unread c3e9577f1857, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Timbermare
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::echo(mana("{5}{G}")),
        when_enters(&Effect::Tap(Objects::Other(&permanents(Filter::Types(
            Types::CREATURE,
        ))))),
    ])
    .card();
