// Generated from the card store by `just card header`: notes go below the end marker.
//! Felidar Sovereign {4}{W}{W}
//! Creature — Cat Beast, 4/6
//!
//! Vigilance (Attacking doesn't cause this creature to tap.)
//! Lifelink (Damage dealt by this creature also causes you to gain that much life.)
//! At the beginning of your upkeep, if you have 40 or more life, you win the game.
// End of the generated card header.
// Provisional (unread 1bfdd2d7f9a5, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FelidarSovereign
    .keywords(Keywords::LIFELINK.union(Keywords::VIGILANCE))
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .only_if(&Condition::Compare(
                Amount::Life(Players::You),
                Comparison::AtLeast,
                Amount::Fixed(40),
            ))
            .effect(&win_game(you())),
    ])
    .card();
