// Generated from the card store by `just card header`: notes go below the end marker.
//! Cavern Stomper {4}{G}{G}
//! Creature — Dinosaur, 7/7
//!
//! When this creature enters, scry 2. (Look at the top two cards of your library, then put any
//! number of them on the bottom and the rest on top in any order.)
//! {3}{G}: This creature can't be blocked by creatures with power 2 or less this turn.
// End of the generated card header.
// Provisional (unread adfc2cfe4052, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CavernStomper
    .abilities(&[
        when_enters(&scry(you(), 2)),
        Ability::activated(Cost::mana(mana("{3}{G}"))).effect(&change_rule(
            &blocked_by(this(), BlockedBy::Matching(&power_at_most(2))),
            Duration::EndOfTurn,
        )),
    ])
    .card();
