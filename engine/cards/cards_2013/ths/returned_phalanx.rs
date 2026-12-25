// Generated from the card store by `just card header`: notes go below the end marker.
//! Returned Phalanx {1}{B}
//! Creature — Zombie Soldier, 3/3
//!
//! Defender
//! {1}{U}: This creature can attack this turn as though it didn't have defender.
// End of the generated card header.
// Provisional (unread 5c07c0d9d90a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReturnedPhalanx
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{U}"))).effect(&Effect::ChangeRule {
            rule: &attack_despite_defender(Objects::This),
            duration: Duration::EndOfTurn,
        }),
    ])
    .card();
