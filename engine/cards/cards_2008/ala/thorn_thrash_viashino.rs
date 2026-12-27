// Generated from the card store by `just card header`: notes go below the end marker.
//! Thorn-Thrash Viashino {3}{R}
//! Creature — Lizard Warrior, 2/2
//!
//! Devour 2 (As this creature enters, you may sacrifice any number of creatures. It enters with
//! twice that many +1/+1 counters on it.)
//! {G}: This creature gains trample until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThornThrashViashino
    .abilities(&[
        Ability::devour(2),
        Ability::activated(Cost::mana(mana("{G}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::TRAMPLE)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
