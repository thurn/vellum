// Generated from the card store by `just card header`: notes go below the end marker.
//! Mirror Wall {3}{U}
//! Creature — Wall, 3/4
//!
//! Defender (This creature can't attack.)
//! {W}: This creature can attack this turn as though it didn't have defender.
// End of the generated card header.
// Provisional (unread 8dbe2bc2cb10, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MirrorWall
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{W}"))).effect(&Effect::ChangeRule {
            rule: &attack_despite_defender(Objects::This),
            duration: Duration::EndOfTurn,
        }),
    ])
    .card();
