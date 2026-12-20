// Generated from the card store by `just card header`: notes go below the end marker.
//! Drowner Initiate {U}
//! Creature — Merfolk Wizard, 1/1
//!
//! Whenever a player casts a blue spell, you may pay {1}. If you do, target player mills two cards.
// End of the generated card header.
// Phase draft 20e995171e70: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DrownerInitiate
    .abilities(&[
        Ability::triggered(&Trigger::casts(each_player(), Filter::Colors(Colors::BLUE)))
            .target(&TargetSpec::player())
            .effect(&sequence(&[
                may_pay(you(), mana("{1}")),
                if_then(if_you_do(), &mill(target_player(), 2)),
            ])),
    ])
    .card();
