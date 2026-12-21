// Generated from the card store by `just card header`: notes go below the end marker.
//! Sarcomite Myr {2}{U}
//! Artifact Creature — Phyrexian Myr, 2/1
//!
//! {2}: This creature gains flying until end of turn.
//! {2}, Sacrifice this creature: Draw a card.
// End of the generated card header.
// Phase draft 140b549da482: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SarcomiteMyr
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::SACRIFICE])).effect(&draw(you(), 1)),
    ])
    .card();
