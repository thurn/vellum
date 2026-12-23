// Generated from the card store by `just card header`: notes go below the end marker.
//! Turtle-Duck {G}
//! Creature — Turtle Bird, 0/4
//!
//! {3}: Until end of turn, this creature has base power 4 and gains trample.
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TurtleDuck
    .abilities(
        &[Ability::activated(Cost::mana(mana("{3}"))).effect(&modify(
            this(),
            &[
                Modification::SetBasePower(&Amount::Fixed(4)),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
            Duration::EndOfTurn,
        ))],
    )
    .card();
