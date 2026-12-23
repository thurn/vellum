// Generated from the card store by `just card header`: notes go below the end marker.
//! Darkstar Augur {2}{B}
//! Creature — Bat Warlock, 2/3
//!
//! Offspring {B} (You may pay an additional {B} as you cast this spell. If you do, when this
//! creature enters, create a 1/1 token copy of it.)
//! Flying
//! At the beginning of your upkeep, reveal the top card of your library and put that card into your
//! hand. You lose life equal to its mana value.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DarkstarAugur
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::offspring(),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            reveal(top_of_library(&you(), 1)),
            return_to_hand(those()),
            Effect::LoseLife {
                player: you(),
                amount: Amount::ManaValue(those()),
            },
        ])),
    ])
    .casting(&[CastingOption::Offspring(mana("{B}"))])
    .excepts(&[CopyException::ONE_ONE])
    .card();
