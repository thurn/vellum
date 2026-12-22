// Generated from the card store by `just card header`: notes go below the end marker.
//! Tome of the Guildpact {5}
//! Artifact — Book
//!
//! Whenever you cast a multicolored spell, draw a card.
//! {T}: Add one mana of any color.
// End of the generated card header.
// Phase draft 86648c63d4d4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TomeOfTheGuildpact
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Multicolored))
            .effect(&draw(you(), 1)),
        Ability::tap_for_mana(ManaSet::any_color(1)),
    ])
    .card();
