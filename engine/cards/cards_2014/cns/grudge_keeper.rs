// Generated from the card store by `just card header`: notes go below the end marker.
//! Grudge Keeper {1}{B}
//! Creature — Zombie Wizard, 2/1
//!
//! Whenever players finish voting, each opponent who voted for a choice you didn't vote for loses 2
//! life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GrudgeKeeper
    .abilities(&[
        Ability::triggered(&Trigger::voting_finished()).effect(&Effect::LoseLife {
            player: Players::VotingWithYou(false),
            amount: Amount::Fixed(2),
        }),
    ])
    .card();
