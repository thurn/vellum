// Generated from the card store by `just card header`: notes go below the end marker.
//! Bloodstone Goblin {1}{R}
//! Creature — Goblin Warrior, 2/2
//!
//! Whenever you cast a spell, if that spell was kicked, this creature gets +1/+1 and gains menace
//! until end of turn. (It can't be blocked except by two or more creatures.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodstoneGoblin
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::WasKicked)).effect(&modify(
            this(),
            &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::MENACE),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();
