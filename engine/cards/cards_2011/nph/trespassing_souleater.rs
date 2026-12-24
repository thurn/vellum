// Generated from the card store by `just card header`: notes go below the end marker.
//! Trespassing Souleater {3}
//! Artifact Creature — Phyrexian Construct, 2/2
//!
//! {U/P}: This creature can't be blocked this turn. ({U/P} can be paid with either {U} or 2 life.)
// End of the generated card header.
// Provisional (unread 100ec2a0adb0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TrespassingSouleater
    .abilities(&[
        Ability::activated(Cost::mana(mana("{U/P}"))).effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::BeBlocked(this()),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        )),
    ])
    .card();
