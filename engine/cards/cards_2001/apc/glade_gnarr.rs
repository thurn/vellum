// Generated from the card store by `just card header`: notes go below the end marker.
//! Glade Gnarr {5}{G}
//! Creature — Beast, 4/4
//!
//! Whenever a player casts a blue spell, this creature gets +2/+2 until end of turn.
// End of the generated card header.
// Provisional (unread 2a60d21b33bd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GladeGnarr
    .abilities(&[
        Ability::triggered(&Trigger::casts(each_player(), Filter::Colors(Colors::BLUE))).effect(
            &modify(this(), &[Modification::ModifyPt(2, 2)], Duration::EndOfTurn),
        ),
    ])
    .card();
