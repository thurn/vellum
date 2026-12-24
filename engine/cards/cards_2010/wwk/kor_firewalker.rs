// Generated from the card store by `just card header`: notes go below the end marker.
//! Kor Firewalker {W}{W}
//! Creature — Kor Soldier, 2/2
//!
//! Protection from red
//! Whenever a player casts a red spell, you may gain 1 life.
// End of the generated card header.
// Phase draft ff7525b58ef0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KorFirewalker
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::Colors(Colors::RED))],
        }),
        Ability::triggered(&Trigger::casts(each_player(), Filter::Colors(Colors::RED)))
            .effect(&may(you(), &gain_life(you(), 1))),
    ])
    .card();
