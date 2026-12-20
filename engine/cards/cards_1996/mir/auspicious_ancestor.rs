// Generated from the card store by `just card header`: notes go below the end marker.
//! Auspicious Ancestor {3}{W}
//! Creature — Human Cleric, 2/3
//!
//! When this creature dies, you gain 3 life.
//! Whenever a player casts a white spell, you may pay {1}. If you do, you gain 1 life.
// End of the generated card header.
// Phase draft 65ea48b60deb: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AuspiciousAncestor
    .abilities(&[
        Ability::triggered(&Trigger::DIES).effect(&gain_life(you(), 3)),
        Ability::triggered(&Trigger::casts(
            each_player(),
            Filter::Colors(Colors::WHITE),
        ))
        .effect(&sequence(&[
            may_pay(you(), mana("{1}")),
            if_then(if_you_do(), &gain_life(you(), 1)),
        ])),
    ])
    .card();
