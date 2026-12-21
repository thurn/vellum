// Generated from the card store by `just card header`: notes go below the end marker.
//! Warlord's Fury {R}
//! Sorcery
//!
//! Creatures you control gain first strike until end of turn.
//! Draw a card.
// End of the generated card header.
// Phase draft d45d800c9b50: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WarlordsFury
    .abilities(&[Ability::spell().effect(&sequence(&[
        modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
            Duration::EndOfTurn,
        ),
        draw(you(), 1),
    ]))])
    .card();
