// Generated from the card store by `just card header`: notes go below the end marker.
//! Warlord's Fury {R}
//! Sorcery
//!
//! Creatures you control gain first strike until end of turn.
//! Draw a card.
// End of the generated card header.
// Provisional (unread d45d800c9b50, rulings, ui): `just set debt` says what is left to settle.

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
