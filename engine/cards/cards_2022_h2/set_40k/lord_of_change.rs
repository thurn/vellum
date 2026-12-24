// Generated from the card store by `just card header`: notes go below the end marker.
//! Lord of Change {6}{U}
//! Creature — Demon, 6/6
//!
//! Flying, ward {3}
//! Architect of Deception — When this creature enters, draw three cards.
// End of the generated card header.
// Phase draft 412efec76deb: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LordOfChange
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::ward(Cost::mana(mana("{3}"))),
        when_enters(&draw(you(), 3)),
    ])
    .flavor_words(&[FlavorWord::new(1, "Architect of Deception")])
    .card();
