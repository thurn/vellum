// Generated from the card store by `just card header`: notes go below the end marker.
//! Iron Star {1}
//! Artifact
//!
//! Whenever a player casts a red spell, you may pay {1}. If you do, you gain 1 life.
// End of the generated card header.
// Phase draft 4e1ede09fb89: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IronStar
    .abilities(&[
        Ability::triggered(&Trigger::casts(each_player(), Filter::Colors(Colors::RED))).effect(
            &sequence(&[
                may_pay(you(), mana("{1}")),
                if_then(if_you_do(), &gain_life(you(), 1)),
            ]),
        ),
    ])
    .card();
