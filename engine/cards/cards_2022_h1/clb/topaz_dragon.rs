// Generated from the card store by `just card header`: notes go below the end marker.
//! Topaz Dragon {4}{B}{B}
//! Creature — Dragon, 4/4
//!
//! Flying, deathtouch
//!
//! Entropic Cloud {1}{B}
//! Instant — Adventure
//!
//! Creatures you control gain deathtouch until end of turn. (Then exile this card. You may cast the
//! creature later from exile.)
// End of the generated card header.
// Phase draft 6e55f489e8c7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::TopazDragon,
    PrintedShape::TopazDragon,
    &[
        Printed::TopazDragon.keywords(Keywords::DEATHTOUCH.union(Keywords::FLYING)),
        Printed::EntropicCloud.abilities(&[Ability::spell().effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
            Duration::EndOfTurn,
        ))]),
    ],
);
