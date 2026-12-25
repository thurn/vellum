// Generated from the card store by `just card header`: notes go below the end marker.
//! Faithful Pikemaster {3}{W}
//! Creature — Rhino Monk Soldier, 3/4
//!
//! When this creature enters, scry 2. (Look at the top two cards of your library, then put any
//! number of them on the bottom and the rest on top in any order.)
//! As long as it's your turn, this creature has first strike.
// End of the generated card header.
// Provisional (unread 0b92c69b64b4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FaithfulPikemaster
    .abilities(&[
        when_enters(&scry(you(), 2)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::TurnOf(Players::You)),
            modifications: &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
        }),
    ])
    .card();
