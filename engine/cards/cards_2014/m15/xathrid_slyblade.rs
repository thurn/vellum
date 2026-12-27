// Generated from the card store by `just card header`: notes go below the end marker.
//! Xathrid Slyblade {2}{B}
//! Creature — Human Assassin, 2/1
//!
//! Hexproof (This creature can't be the target of spells or abilities your opponents control.)
//! {3}{B}: Until end of turn, this creature loses hexproof and gains first strike and deathtouch.
//! (It deals combat damage before creatures without first strike. Any amount of damage it deals to
//! a creature is enough to destroy it.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::XathridSlyblade
    .keywords(Keywords::HEXPROOF)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{3}{B}"))).effect(&modify(
            this(),
            &[
                Modification::LoseKeywords(Keywords::HEXPROOF),
                Modification::AddKeywords(Keywords::FIRST_STRIKE.union(Keywords::DEATHTOUCH)),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();
