// Generated from the card store by `just card header`: notes go below the end marker.
//! Junkblade Bruiser {3}{R/G}{R/G}
//! Creature — Raccoon Berserker, 4/5
//!
//! Trample
//! Whenever you expend 4, this creature gets +2/+1 until end of turn. (You expend 4 as you spend
//! your fourth total mana to cast spells during a turn.)
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JunkbladeBruiser
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::expends(Players::You, 4)).effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
