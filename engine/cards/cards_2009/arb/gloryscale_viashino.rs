// Generated from the card store by `just card header`: notes go below the end marker.
//! Gloryscale Viashino {1}{R}{G}{W}
//! Creature — Lizard Soldier, 3/3
//!
//! Whenever you cast a multicolored spell, this creature gets +3/+3 until end of turn.
// End of the generated card header.
// Provisional (unread 87da5b1b0eff, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::GloryscaleViashino
        .abilities(&[
            Ability::triggered(&Trigger::casts(Players::You, Filter::Multicolored)).effect(
                &modify(this(), &[Modification::ModifyPt(3, 3)], Duration::EndOfTurn),
            ),
        ])
        .card();
