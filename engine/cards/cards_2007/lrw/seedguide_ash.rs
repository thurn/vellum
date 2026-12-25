// Generated from the card store by `just card header`: notes go below the end marker.
//! Seedguide Ash {4}{G}
//! Creature — Treefolk Druid, 4/4
//!
//! When this creature dies, you may search your library for up to three Forest cards, put them onto
//! the battlefield tapped, then shuffle.
// End of the generated card header.
// Provisional (unread 4814837787e0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SeedguideAsh
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&may(
        you(),
        &Effect::Search {
            player: Players::You,
            filter: Filter::Subtype(Subtype::Forest),
            count: Amount::Fixed(3),
            found: Found::OntoBattlefieldTapped,
        },
    ))])
    .card();
