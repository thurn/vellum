// Generated from the card store by `just card header`: notes go below the end marker.
//! Firemane Commando {3}{W}
//! Creature — Angel Soldier, 4/3
//!
//! Flying
//! Whenever you attack with two or more creatures, draw a card.
//! Whenever another player attacks with two or more creatures, they draw a card if none of those
//! creatures attacked you.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FiremaneCommando
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(
            &const { Trigger::attack_with(Players::You, creature(), Declared::at_least(2)) },
        )
        .effect(&draw(you(), 1)),
        // The "if" is part of the instruction, so the ability triggers whomever they attack.
        Ability::triggered(
            &const { Trigger::attack_with(Players::EachOpponent, creature(), Declared::at_least(2)) },
        )
        .effect(&if_then(
            Condition::Not(&Condition::AttackedYouThisCombat(Players::ThatPlayer)),
            &draw(that_player(), 1),
        )),
    ])
    .card();
